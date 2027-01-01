// VerseKit — companion for Star Citizen.
// Copyright (C) 2026 Xharig
//
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! The game telemetry of Star Citizen (from 5.0): the game serves a gRPC stream on this computer, VerseKit reads it.
//!
//! Rules of this module: it connects only to `127.0.0.1` or to the computer of the home network the player names
//! ([`remote`]), reads the stream `TelemetryStream`, triggers only the game
//! actions of [`action::GameAction`] and only for a press of the player (never from a reading, a timer or the
//! anti-AFK; never self-destruction, ejecting, the emergency exit or firing), switches no setting of the game, writes
//! into it only a missing passphrase ([`passphrase`]), sends no value anywhere, and a missing server is the normal
//! state, not an error: nothing is logged or reported then.

pub mod action;
pub mod biometrics;
pub mod board;
pub mod catalog;
pub mod compass;
pub mod consent;
pub mod game_switch;
pub mod http2;
pub mod look;
pub mod passphrase;
pub mod preset_file;
pub mod remote;
pub mod sample;
pub mod unknown;
pub mod variable;
pub mod warnings;
pub mod wire;

use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::paths::Paths;
use catalog::{Entry, GaugePart, Reading, Source};
use passphrase::{Keeper, Offer, Passphrase};
use wire::Raw;

/// The setting "Spieltelemetrie": VerseKit reads the stream when the game serves it.
pub const SETTING: &str = "spieltelemetrie";

/// Whether VerseKit reads the telemetry; on unless the player turned it off.
pub fn enabled(paths: &Paths) -> bool {
    paths.setting_bool(SETTING, true)
}

/// The port the game serves the telemetry on.
pub const PORT: u16 = 2942;

/// The command of the `user.cfg` that moves the port of the telemetry (from 5.0).
pub const PORT_CVAR: &str = "grpc.client.server.port";

/// The port a `user.cfg` value names: a number from 1024 to 65535 (what the game accepts); `None` for anything else,
/// then the standard port stands.
pub fn port_in(value: Option<&str>) -> Option<u16> {
    value?.trim().parse::<u16>().ok().filter(|port| *port >= 1024)
}

/// The address of the game on this computer; the `user.cfg` can move its port ([`PORT_CVAR`]), the setting
/// [`remote::SETTING`] names another computer.
pub const ADDRESS: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, PORT));

/// How long a group of values stays valid after its last message. The game sends about 20 messages a second
/// and leaves out what is not there (the ship group on foot).
pub const FRESH: Duration = Duration::from_millis(1500);

/// Where the details of the tracked contract stand: the game sends them only when they change.
const CONTRACT_DETAILS: [u32; 4] = [6, 2, 7, 2];

/// The values read so far.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The bytes of each group of `TelemetryStreamResponse` by its field number, with the time they came.
    groups: [Option<(Vec<u8>, Instant)>; 10],
    events: [u32; 7],
    last_event: Option<u8>,
    messages: u64,
    /// The details of the tracked contract (`ActorState.tracked_contract.details`) with the revision they came with:
    /// the game sends them only when they change, otherwise just the revision.
    contract: Option<(u64, Vec<u8>)>,
    /// The fields `telemetry.proto` does not name, with the last value of each, where they are collected
    /// ([`Reader::collect_unknown`]).
    unknown: Option<std::collections::BTreeMap<String, String>>,
}

impl State {
    /// Takes one message of the stream; `false` when the bytes are no message.
    pub fn take(&mut self, message: &[u8], now: Instant) -> bool {
        let Some(fields) = wire::fields(message) else {
            return false;
        };
        for (number, raw) in fields {
            let Raw::Bytes(bytes) = raw else { continue };
            match number {
                5 => self.count_events(bytes),
                6 => {
                    self.keep_contract(bytes);
                    self.groups[6] = Some((bytes.to_vec(), now));
                }
                1 | 3 | 4 | 7 | 8 | 9 => self.groups[number as usize] = Some((bytes.to_vec(), now)),
                _ => {}
            }
        }
        if let Some(unknown) = &mut self.unknown {
            unknown.extend(unknown::fields_of(message));
        }
        self.messages += 1;
        true
    }

    /// Remembers the contract details of an actor frame: new details replace the old ones, the same revision without
    /// details keeps them, no contract or another revision without details drops them.
    fn keep_contract(&mut self, frame: &[u8]) {
        let contract = wire::fields(frame)
            .and_then(|f| match wire::last(&f, 2) {
                Some(Raw::Bytes(state)) => wire::fields(state),
                _ => None,
            })
            .and_then(|f| match wire::last(&f, 7) {
                Some(Raw::Bytes(contract)) => wire::fields(contract),
                _ => None,
            });
        let Some(contract) = contract else {
            self.contract = None;
            return;
        };
        let revision = match wire::last(&contract, 1) {
            Some(Raw::Varint(v)) => v,
            _ => 0,
        };
        match wire::last(&contract, 2) {
            Some(Raw::Bytes(details)) => self.contract = Some((revision, details.to_vec())),
            _ if self.contract.as_ref().is_some_and(|(kept, _)| *kept == revision) => {}
            _ => self.contract = None,
        }
    }

    fn count_events(&mut self, bytes: &[u8]) {
        let Some(fields) = wire::fields(bytes) else { return };
        for raw in wire::all(&fields, 1) {
            let Raw::Bytes(event) = raw else { continue };
            let kind = wire::fields(event)
                .and_then(|f| match wire::last(&f, 1) {
                    Some(Raw::Varint(v)) => Some(v),
                    _ => None,
                })
                .unwrap_or(0);
            if let Some(slot) = usize::try_from(kind).ok().filter(|k| (1..7).contains(k)) {
                self.events[slot] += 1;
                self.last_event = Some(slot as u8);
            }
        }
    }

    /// A state that keeps the fields `telemetry.proto` does not name ([`State::unknown`]), for reading a recording.
    pub fn collecting_unknown() -> Self {
        Self { unknown: Some(Default::default()), ..Self::default() }
    }

    /// The unknown fields seen so far: path of field numbers and last value; empty where none are collected.
    pub fn unknown(&self) -> Vec<(&str, &str)> {
        self.unknown.iter().flatten().map(|(path, value)| (path.as_str(), value.as_str())).collect()
    }

    /// How many messages came.
    pub fn messages(&self) -> u64 {
        self.messages
    }

    /// Whether a group of values is there at `now`: the ship group, for example, only while seated in one.
    pub fn has_group(&self, number: u32, now: Instant) -> bool {
        self.group(number, now).is_some()
    }

    /// Whether the debug values of the game group (`DebugInfo`) are in the stream at `now`.
    pub fn has_debug(&self, now: Instant) -> bool {
        self.message(&[9, 5], now).is_some()
    }

    fn group(&self, number: u32, now: Instant) -> Option<&[u8]> {
        let (bytes, at) = self.groups.get(number as usize)?.as_ref()?;
        (now.saturating_duration_since(*at) <= FRESH).then_some(bytes.as_slice())
    }

    /// Whether the stream is one of 5.0 at `now`: only that one carries a header.
    fn is_5_0(&self, now: Instant) -> bool {
        self.group(1, now).is_some()
    }

    /// The message at `path` below the group (the first number): `None` when a message on the way is missing.
    fn message(&self, path: &[u32], now: Instant) -> Option<Vec<(u32, Raw<'_>)>> {
        let (first, rest) = path.split_first()?;
        let group = self.group(*first, now)?;
        let (mut fields, rest) = match path.strip_prefix(&CONTRACT_DETAILS) {
            Some(tail) => (wire::fields(&self.contract.as_ref()?.1)?, tail),
            None => (wire::fields(group)?, rest),
        };
        for number in rest {
            let Some(Raw::Bytes(inner)) = wire::last(&fields, *number) else {
                return None;
            };
            fields = wire::fields(inner)?;
        }
        Some(fields)
    }

    /// The fields of the message holding the leaf of `path`, and the number of the leaf.
    fn parent(&self, path: &[u32], now: Instant) -> Option<(Vec<(u32, Raw<'_>)>, u32)> {
        let (leaf, above) = path.split_last()?;
        Some((self.message(above, now)?, *leaf))
    }

    /// The value of `entry` at `now`; `None` when the game does not send it right now. Every reader of a value comes
    /// through here, so a correction made here holds everywhere.
    pub fn read(&self, entry: &Entry, now: Instant) -> Option<Reading> {
        let sent = self.sent(entry, now)?;
        Some(if entry.key == "warn_cool" { self.cooling_lamp(sent, now) } else { sent })
    }

    /// The cooling lamp: the game reports it as off while the coolers run. Off with the power switch of the coolers on
    /// reads as normal; a warning, and off without a switch that is on, stay as sent.
    fn cooling_lamp(&self, sent: Reading, now: Instant) -> Reading {
        let off = catalog::lamp_state(Some(&sent)) == 2;
        if off && self.read_key("strom_kuehler", now) == Some(Reading::Flag(true)) {
            Reading::Choice(catalog::ANNUNCIATOR[1])
        } else {
            sent
        }
    }

    /// The value of `entry` as the game sends it.
    fn sent(&self, entry: &Entry, now: Instant) -> Option<Reading> {
        match entry.source {
            Source::Float(path) => {
                let (fields, leaf) = self.parent(path, now)?;
                let value = match wire::last(&fields, leaf) {
                    Some(Raw::Fixed32(bits)) => f32::from_bits(bits),
                    None => 0.0,
                    Some(_) => return None,
                };
                (value.is_finite() && value.abs() < 1e30).then_some(Reading::Number(f64::from(value)))
            }
            Source::ShipFloat(path) => {
                let (fields, leaf) = self.parent(path, now)?;
                // 5.0 writes these only where it has them (`optional`): there a missing one is no 0.
                let value = match wire::last(&fields, leaf) {
                    Some(Raw::Fixed32(bits)) => f32::from_bits(bits),
                    None if self.is_5_0(now) => return None,
                    None => 0.0,
                    Some(_) => return None,
                };
                let ship = self.message(&[3, 2], now)?;
                let of_5_0 = self.is_5_0(now) || [10, 12].iter().any(|n| wire::last(&ship, *n).is_some());
                (value.is_finite() && value.abs() < 1e30 && (value > 0.0 || of_5_0))
                    .then_some(Reading::Number(f64::from(value)))
            }
            Source::OptFloat(path) => {
                let (fields, leaf) = self.parent(path, now)?;
                let value = match wire::last(&fields, leaf) {
                    Some(Raw::Fixed32(bits)) => f32::from_bits(bits),
                    None if self.is_5_0(now) => return None,
                    None => 0.0,
                    Some(_) => return None,
                };
                (value.is_finite() && value.abs() < 1e30).then_some(Reading::Number(f64::from(value)))
            }
            Source::Double(path) => {
                let (fields, leaf) = self.parent(path, now)?;
                let Some(Raw::Fixed64(bits)) = wire::last(&fields, leaf) else { return None };
                let value = f64::from_bits(bits);
                (value.is_finite() && value.abs() < 1e30).then_some(Reading::Number(value))
            }
            Source::IntFrom5(path) => {
                if !self.is_5_0(now) {
                    return None;
                }
                let (fields, leaf) = self.parent(path, now)?;
                match wire::last(&fields, leaf) {
                    Some(Raw::Varint(v)) => Some(Reading::Whole(v as i64)),
                    None => Some(Reading::Whole(0)),
                    Some(_) => None,
                }
            }
            Source::Names(path) => {
                let names: Vec<String> = wire::all(&self.message(path, now)?, 1)
                    .into_iter()
                    .filter_map(|raw| {
                        let Raw::Bytes(inner) = raw else { return None };
                        let fields = wire::fields(inner)?;
                        let Some(Raw::Bytes(name)) = wire::last(&fields, 2) else { return None };
                        (!name.is_empty()).then(|| String::from_utf8_lossy(name).into_owned())
                    })
                    .collect();
                (!names.is_empty()).then(|| Reading::Text(names.join(" › ")))
            }
            Source::Progress(path, done, total) => {
                let fields = self.message(path, now)?;
                let count = |n| match wire::last(&fields, n) {
                    Some(Raw::Varint(v)) => v,
                    _ => 0,
                };
                let (done, total) = (count(done), count(total));
                (total > 0).then(|| Reading::Text(format!("{done}/{total}")))
            }
            Source::Until(path) => {
                let (fields, leaf) = self.parent(path, now)?;
                let Some(Raw::Varint(end)) = wire::last(&fields, leaf) else { return None };
                let end = i64::try_from(end).ok().filter(|end| *end > 0)?;
                let today = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?;
                let left = end.saturating_sub(i64::try_from(today.as_millis()).ok()?);
                Some(Reading::Number((left.max(0) as f64) / 1000.0))
            }
            Source::Int(path) => {
                let (fields, leaf) = self.parent(path, now)?;
                match wire::last(&fields, leaf) {
                    Some(Raw::Varint(v)) => Some(Reading::Whole(v as i64)),
                    None => Some(Reading::Whole(0)),
                    Some(_) => None,
                }
            }
            Source::Level(path) => {
                let (fields, leaf) = self.parent(path, now)?;
                match wire::last(&fields, leaf) {
                    Some(Raw::Varint(v)) if v > 0 => Some(Reading::Whole(v as i64)),
                    _ => None,
                }
            }
            Source::Flag(path) => {
                let (fields, leaf) = self.parent(path, now)?;
                match wire::last(&fields, leaf) {
                    Some(Raw::Varint(v)) => Some(Reading::Flag(v != 0)),
                    None => Some(Reading::Flag(false)),
                    Some(_) => None,
                }
            }
            Source::AllFlags(path, numbers) => {
                let fields = self.message(path, now)?;
                let on = |n| matches!(wire::last(&fields, n), Some(Raw::Varint(v)) if v != 0);
                Some(Reading::Flag(numbers.iter().all(|n| on(*n))))
            }
            Source::LightAmp(turret, ship) => {
                let (frame, _) = turret.split_at(turret.len().saturating_sub(1));
                let path = if self.message(frame, now).is_some() { turret } else { ship };
                let (fields, leaf) = self.parent(path, now)?;
                Some(Reading::Flag(matches!(wire::last(&fields, leaf), Some(Raw::Varint(v)) if v != 0)))
            }
            Source::Text(path) => {
                let (fields, leaf) = self.parent(path, now)?;
                match wire::last(&fields, leaf) {
                    Some(Raw::Bytes(bytes)) if !bytes.is_empty() => {
                        let text = String::from_utf8_lossy(bytes);
                        // The game leaves placeholders in the texts of a contract.
                        let text = if entry.group == catalog::Group::Contract {
                            crate::text::without_placeholders(&text)
                        } else {
                            text.into_owned()
                        };
                        // A text that was nothing but placeholders counts as not sent.
                        (!text.is_empty()).then_some(Reading::Text(text))
                    }
                    _ => None,
                }
            }
            Source::FirstText(path, leaves) => {
                let fields = self.message(path, now)?;
                leaves.iter().find_map(|leaf| match wire::last(&fields, *leaf) {
                    Some(Raw::Bytes(bytes)) if !bytes.is_empty() => {
                        Some(Reading::Text(String::from_utf8_lossy(bytes).into_owned()))
                    }
                    _ => None,
                })
            }
            Source::Choice(path, names) => {
                let (fields, leaf) = self.parent(path, now)?;
                let Some(Raw::Varint(v)) = wire::last(&fields, leaf) else { return None };
                let name = names.get(usize::try_from(v).ok()?).copied().filter(|n| !n.is_empty())?;
                Some(Reading::Choice(name))
            }
            Source::Gauge(path, part) => {
                let fields = self.message(path, now)?;
                let float = |n| match wire::last(&fields, n) {
                    Some(Raw::Fixed32(bits)) => f32::from_bits(bits),
                    _ => 0.0,
                };
                let (current, most) = (f64::from(float(1)), f64::from(float(2)));
                if !current.is_finite() || !most.is_finite() || current.abs() >= 1e30 {
                    return None;
                }
                match part {
                    GaugePart::Current => Some(Reading::Number(current)),
                    GaugePart::Share => (most > 0.0).then(|| Reading::Number((current / most).clamp(0.0, 1.0))),
                    GaugePart::Hundredth => Some(Reading::Number((current / 100.0).clamp(0.0, 1.0))),
                }
            }
            Source::Availability(path) => {
                let fields = self.message(path, now)?;
                let on = |n| matches!(wire::last(&fields, n), Some(Raw::Varint(v)) if v != 0);
                Some(Reading::Choice(if on(1) { "tm_c_an" } else { "tm_c_aus" }))
            }
            Source::Landing => {
                let landed = matches!(self.read_key("gelandet", now), Some(Reading::Flag(true)));
                let number = |key| self.read_key(key, now).and_then(|reading| reading.number());
                catalog::Landing::of(landed, number("radarhoehe"), number("steigrate")).map(Reading::Landing)
            }
            Source::Lamps => {
                let states: Vec<Option<usize>> = catalog::LAMPS
                    .iter()
                    .map(|key| match self.read_key(key, now) {
                        Some(Reading::Choice(name)) => catalog::ANNUNCIATOR.iter().position(|state| *state == name),
                        _ => None,
                    })
                    .collect();
                states.iter().any(Option::is_some).then(|| {
                    Reading::Text(
                        states
                            .iter()
                            .map(|state| char::from_digit(state.unwrap_or(0) as u32, 10).unwrap_or('0'))
                            .collect(),
                    )
                })
            }
            Source::Count(path) => {
                let (fields, leaf) = self.parent(path, now)?;
                Some(Reading::Whole(wire::all(&fields, leaf).len() as i64))
            }
            Source::CountWhere(path, flag) => {
                let (fields, leaf) = self.parent(path, now)?;
                let set = wire::all(&fields, leaf)
                    .into_iter()
                    .filter(|raw| match raw {
                        Raw::Bytes(inner) => wire::fields(inner)
                            .is_some_and(|f| matches!(wire::last(&f, flag), Some(Raw::Varint(v)) if v != 0)),
                        _ => false,
                    })
                    .count();
                Some(Reading::Whole(set as i64))
            }
            Source::Countermeasure(kind) => {
                let fields = wire::fields(self.group(4, now)?)?;
                let mut sum = 0i64;
                for raw in wire::all(&fields, 5) {
                    let Raw::Bytes(inner) = raw else { continue };
                    let Some(f) = wire::fields(inner) else { continue };
                    let of_kind = matches!(wire::last(&f, 1), Some(Raw::Varint(v)) if v as i64 == kind);
                    if let (true, Some(Raw::Varint(amount))) = (of_kind, wire::last(&f, 2)) {
                        sum = sum.saturating_add(i64::try_from(amount).unwrap_or(i64::MAX));
                    }
                }
                Some(Reading::Whole(sum))
            }
            Source::SmallestFloat(path) => {
                let (fields, leaf) = self.parent(path, now)?;
                let floats = wire::floats(&fields, leaf);
                floats.into_iter().map(f64::from).reduce(f64::min).map(Reading::Number)
            }
            Source::NthFloat(path, at) => {
                let (fields, leaf) = self.parent(path, now)?;
                wire::floats(&fields, leaf).get(at).map(|v| Reading::Number(f64::from(*v)))
            }
            Source::FloatCount(path) => {
                let (fields, leaf) = self.parent(path, now)?;
                Some(Reading::Whole(wire::floats(&fields, leaf).len() as i64))
            }
            Source::LastEvent => {
                let kind = self.last_event?;
                Some(Reading::Choice(catalog::EVENT_NAMES[usize::from(kind)]))
            }
            Source::EventCount(kind) => {
                (self.messages > 0).then(|| Reading::Whole(i64::from(self.events[usize::from(kind)])))
            }
        }
    }

    /// The classes of the weapons of the ship in the order the game names them, without the number of the single
    /// weapon (`KLWE_LaserRepeater_S3_100000000002` → `KLWE_LaserRepeater_S3`).
    pub fn weapon_classes(&self, now: Instant) -> Vec<String> {
        let Some((fields, leaf)) = self.parent(&[4, 4], now) else { return Vec::new() };
        wire::all(&fields, leaf)
            .into_iter()
            .filter_map(|raw| {
                let Raw::Bytes(inner) = raw else { return None };
                let Some(Raw::Bytes(name)) = wire::last(&wire::fields(inner)?, 1) else { return None };
                let name = std::str::from_utf8(name).ok()?;
                // The number of the single weapon is long; a short one belongs to the class (`…_ballistic_01`).
                let class = match name.rsplit_once('_') {
                    Some((class, number)) if number.len() > 5 && number.bytes().all(|b| b.is_ascii_digit()) => class,
                    _ => name,
                };
                (!class.is_empty()).then(|| class.to_string())
            })
            .collect()
    }

    /// The value with this catalogue key.
    pub fn read_key(&self, key: &str, now: Instant) -> Option<Reading> {
        self.read(catalog::entry(key)?, now)
    }
}

/// Where the reading stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// The player turned the telemetry off in VerseKit.
    Off,
    /// No server answers: the game does not run or serves no telemetry. The normal state.
    Waiting,
    /// Connected; messages come.
    Reading,
    /// The game asks for a passphrase and there is none.
    NoPassphrase,
    /// The game refuses the passphrase sent.
    WrongPassphrase,
    /// The game locks calls out for a moment after too many wrong passphrases; it passes by itself.
    Locked,
    /// The game answers, but has no passphrase yet.
    NoPassphraseYet,
}

impl Link {
    /// Whether nothing comes yet and the reader goes on trying.
    pub fn looks_again(self) -> bool {
        !matches!(self, Link::Off | Link::Reading)
    }

    /// The text key of the state, for the pages.
    pub fn text_key(self) -> &'static str {
        match self {
            Link::Off => "tm_status_aus",
            Link::Waiting => "tm_status_wartet",
            Link::Reading => "tm_status_liest",
            Link::NoPassphrase => "tm_status_kennwort_fehlt",
            Link::WrongPassphrase => "tm_status_kennwort_falsch",
            Link::Locked => "tm_status_gesperrt",
            Link::NoPassphraseYet => "tm_status_kennwort_noch_keins",
        }
    }
}

struct Shared {
    state: State,
    link: Link,
}

/// How long to wait before the next try when no server answers.
const RETRY: Duration = Duration::from_secs(3);

/// The waits between two tries after the game itself refused (locked out, no passphrase yet): one second, twice as
/// long each time up to [`Backoff::LAST`], and up to a fifth more at random so tries do not fall in step. Never
/// shorter than the base: the game locks out for up to one second.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Backoff {
    base: Duration,
}

impl Backoff {
    const FIRST: Duration = Duration::from_secs(1);
    const LAST: Duration = Duration::from_secs(30);
    const SPREAD: f64 = 0.2;

    fn new() -> Backoff {
        Backoff { base: Backoff::FIRST }
    }

    /// The wait to use now, for a `random` in `0.0..1.0`; the next one is twice as long.
    fn next(&mut self, random: f64) -> Duration {
        let wait = self.base.mul_f64(1.0 + Backoff::SPREAD * random.clamp(0.0, 1.0)).min(Backoff::LAST);
        self.base = (self.base * 2).min(Backoff::LAST);
        wait
    }
}

/// A random number in `0.0..1.0` from the random seed of the standard library.
fn unit_random() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    let bits = std::collections::hash_map::RandomState::new().build_hasher().finish();
    (bits >> 11) as f64 / (1u64 << 53) as f64
}
/// How long a connection attempt may take; on this computer a refusal comes at once.
const CONNECT: Duration = Duration::from_millis(500);
/// The longest wait of a read before the stop flag is looked at again.
const READ_WAIT: Duration = Duration::from_millis(500);
/// The shortest time between two wake calls, so the stream does not redraw the window twenty times a second.
const WAKE_EVERY: Duration = Duration::from_millis(200);

/// What a reader started with [`Reader::start_watching`] calls after every message: the values and when it came.
type Watch = dyn Fn(&State, Instant) + Send;

/// Gives the passphrase of the game, asked anew before each try to connect.
type Key = dyn Fn() -> Offer + Send;

/// The source of the passphrase for a [`Reader`]: the pasted one or the channel VerseKit follows ([`Keeper`]).
pub fn passphrase_of(paths: Paths) -> impl Fn() -> Offer + Send + 'static {
    let keeper = Keeper::new(paths);
    move || keeper.offer()
}

/// Reads the stream in a thread of its own while it lives.
pub struct Reader {
    shared: Arc<Mutex<Shared>>,
    stop: Arc<AtomicBool>,
}

impl Reader {
    /// Starts reading. `allowed` is asked before each connection (the setting), `wake` is called when new values
    /// came, at most five times a second, `key` before each try for the passphrase ([`passphrase_of`]).
    pub fn start(
        key: impl Fn() -> Offer + Send + 'static,
        allowed: impl Fn() -> bool + Send + 'static,
        wake: impl Fn() + Send + 'static,
    ) -> Reader {
        Reader::spawn(ADDRESS, Box::new(key), allowed, wake, None)
    }

    /// Like [`Reader::start`], but `wake` is called only when the link changes, and `watch` gets the values after
    /// every message with the time it came; it decides itself whether the window is drawn again.
    pub fn start_watching(
        key: impl Fn() -> Offer + Send + 'static,
        allowed: impl Fn() -> bool + Send + 'static,
        wake: impl Fn() + Send + 'static,
        watch: impl Fn(&State, Instant) + Send + 'static,
    ) -> Reader {
        Reader::spawn(ADDRESS, Box::new(key), allowed, wake, Some(Box::new(watch)))
    }

    /// [`Reader::start`] against another address on this computer and without a passphrase, for the tests.
    #[cfg(test)]
    fn start_at(
        address: SocketAddr,
        allowed: impl Fn() -> bool + Send + 'static,
        wake: impl Fn() + Send + 'static,
    ) -> Reader {
        Reader::spawn(address, Box::new(Offer::default), allowed, wake, None)
    }

    fn spawn(
        address: SocketAddr,
        key: Box<Key>,
        allowed: impl Fn() -> bool + Send + 'static,
        wake: impl Fn() + Send + 'static,
        watch: Option<Box<Watch>>,
    ) -> Reader {
        let shared = Arc::new(Mutex::new(Shared { state: State::default(), link: Link::Waiting }));
        let stop = Arc::new(AtomicBool::new(false));
        let (own, halt) = (Arc::clone(&shared), Arc::clone(&stop));
        let guard = crate::writeguard::state();
        let _ = std::thread::Builder::new().name("telemetrie".into()).spawn(move || {
            crate::writeguard::adopt(&guard);
            run(address, &own, &halt, &*key, &allowed, &wake, watch.as_deref());
        });
        Reader { shared, stop }
    }

    /// A reader that only holds a state of the link and no values; it starts no thread.
    pub fn quiet(link: Link) -> Reader {
        Reader {
            shared: Arc::new(Mutex::new(Shared { state: State::default(), link })),
            stop: Arc::new(AtomicBool::new(true)),
        }
    }

    /// A reader that only holds the sample values (preview pages, tests); it starts no thread.
    pub fn sample() -> Reader {
        let mut state = State::default();
        let now = Instant::now();
        for message in sample::flying() {
            state.take(&message, now);
        }
        Reader {
            shared: Arc::new(Mutex::new(Shared { state, link: Link::Reading })),
            stop: Arc::new(AtomicBool::new(true)),
        }
    }

    /// From now on the fields `telemetry.proto` does not name are kept ([`State::unknown`]), for the probe.
    pub fn collect_unknown(&self) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.state.unknown.get_or_insert_default();
        }
    }

    /// A copy of the values and the state of the link.
    pub fn snapshot(&self) -> (State, Link) {
        match self.shared.lock() {
            Ok(shared) => (shared.state.clone(), shared.link),
            Err(_) => (State::default(), Link::Waiting),
        }
    }

    /// The state of the link.
    pub fn link(&self) -> Link {
        self.shared.lock().map(|s| s.link).unwrap_or(Link::Waiting)
    }

    /// Keeps the sample values fresh (preview pages): takes them again with the time `now`.
    pub fn refresh_sample(&self, now: Instant) {
        if let Ok(mut shared) = self.shared.lock() {
            for message in sample::flying() {
                shared.state.take(&message, now);
            }
        }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn set_link(shared: &Mutex<Shared>, link: Link) {
    if let Ok(mut s) = shared.lock() {
        s.link = link;
        if link != Link::Reading {
            // What the probe collected stays when the connection ends.
            s.state = State { unknown: s.state.unknown.take(), ..State::default() };
        }
    }
}

fn pause(stop: &AtomicBool, time: Duration) {
    let until = Instant::now() + time;
    while !stop.load(Ordering::Relaxed) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// The time between two looks at the setting while connected.
const ASK_EVERY: Duration = Duration::from_secs(1);

fn tell(shared: &Mutex<Shared>, told: &mut Link, link: Link, wake: &dyn Fn()) {
    if link != *told {
        *told = link;
        set_link(shared, link);
        wake();
    }
}

/// How one connection went.
struct Outcome {
    /// Whether any message came.
    any: bool,
    /// Set where the game refused the call.
    refused: Option<Link>,
}

/// Reads one connection until it ends.
#[allow(clippy::too_many_arguments)]
fn read_one<L: std::io::Read + std::io::Write>(
    link: &mut L,
    address: &SocketAddr,
    passphrase: Option<&Passphrase>,
    shared: &Mutex<Shared>,
    stop: &AtomicBool,
    allowed: &dyn Fn() -> bool,
    wake: &dyn Fn(),
    watch: Option<&Watch>,
) -> Outcome {
    let mut last_wake: Option<Instant> = None;
    let mut last_ask = Instant::now();
    let mut still = true;
    let mut any = false;
    let end = http2::call(
        link,
        &address.to_string(),
        passphrase,
        &mut |message| {
            let now = Instant::now();
            if let Ok(mut s) = shared.lock() {
                s.state.take(message, now);
                s.link = Link::Reading;
                if let Some(watch) = watch {
                    watch(&s.state, now);
                }
            }
            any = true;
            if watch.is_none() && last_wake.is_none_or(|at| now.duration_since(at) >= WAKE_EVERY) {
                last_wake = Some(now);
                wake();
            }
            if now.duration_since(last_ask) >= ASK_EVERY {
                last_ask = now;
                still = allowed();
            }
            still && !stop.load(Ordering::Relaxed)
        },
        &|| !stop.load(Ordering::Relaxed) && allowed(),
    );
    let refused = match end {
        Ok(http2::End::Unauthenticated) => {
            Some(if passphrase.is_some() { Link::WrongPassphrase } else { Link::NoPassphrase })
        }
        Ok(http2::End::Locked) => Some(Link::Locked),
        Ok(http2::End::NotReady) => Some(Link::NoPassphraseYet),
        _ => None,
    };
    Outcome { any, refused }
}

fn run(
    address: SocketAddr,
    shared: &Mutex<Shared>,
    stop: &AtomicBool,
    key: &Key,
    allowed: &dyn Fn() -> bool,
    wake: &dyn Fn(),
    watch: Option<&Watch>,
) {
    let mut told = Link::Waiting;
    let mut backoff = Backoff::new();
    // Where and with which passphrase (or none) the game refused as wrong: it is not sent there again while the
    // offer stays the same.
    let mut refused_with: Option<(SocketAddr, Option<Passphrase>)> = None;
    while !stop.load(Ordering::Relaxed) {
        if !allowed() {
            tell(shared, &mut told, Link::Off, wake);
            pause(stop, Duration::from_secs(1));
            continue;
        }
        // Anew before each connection: after a refusal or a lost connection a new one of the game counts at once.
        // ⚠ The count of the changes is taken before the offer: a change between the two ends the connection too.
        let generation = remote::generation();
        let offer = key();
        let ip = match offer.host {
            remote::Host::Here => address.ip(),
            remote::Host::Other(ip) => ip,
            remote::Host::Nowhere => {
                tell(shared, &mut told, Link::Waiting, wake);
                pause(stop, RETRY);
                continue;
            }
        };
        let address = SocketAddr::new(ip, offer.port.unwrap_or(address.port()));
        let Ok(mut link) = TcpStream::connect_timeout(&address, CONNECT) else {
            // No server: the game is gone, so a start of it later may hold something else.
            refused_with = None;
            backoff = Backoff::new();
            tell(shared, &mut told, Link::Waiting, wake);
            pause(stop, RETRY);
            continue;
        };
        if refused_with.as_ref() == Some(&(address, offer.passphrase.clone())) {
            // The server is there, but this passphrase was refused: no call, only a look whether it is still there.
            drop(link);
            pause(stop, RETRY);
            continue;
        }
        let _ = link.set_nodelay(true);
        let _ = link.set_read_timeout(Some(READ_WAIT));
        // A new address of the game ends the connection to the old one.
        let stays = || allowed() && remote::generation() == generation && offer.stands.holds();
        let outcome = read_one(&mut link, &address, offer.passphrase.as_ref(), shared, stop, &stays, wake, watch);
        if outcome.any {
            told = Link::Reading;
            backoff = Backoff::new();
        }
        // Turned off while connected: the state says so at once.
        if !allowed() {
            continue;
        }
        let wait = match outcome.refused {
            Some(Link::WrongPassphrase | Link::NoPassphrase) => {
                refused_with = Some((address, offer.passphrase.clone()));
                RETRY
            }
            Some(Link::Locked | Link::NoPassphraseYet) => backoff.next(unit_random()),
            _ => RETRY,
        };
        tell(shared, &mut told, outcome.refused.unwrap_or(Link::Waiting), wake);
        pause(stop, wait);
    }
}

#[cfg(test)]
mod fields_tests;
#[cfg(test)]
mod tests;
