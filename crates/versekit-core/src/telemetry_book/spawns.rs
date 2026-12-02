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

//! The ships the game brought out at a fleet terminal (ASOP), from the `Game.log`: the probable reason of a change
//! of the balance downwards that no booking explains.
//!
//! A claim of the insurance and its expedite take money, but the log writes no line for them and no amount. LIVE
//! 4.10 and PTU 5.0 alike write `<OnRequestFetchVehicles>` when the terminal asks for the list (no ship named) and,
//! when a ship is brought out, `<CEntityComponentShipListProvider::SetVehicleSpawningInformations>
//! SetVehicleSpawningInformations - VehicleEntityId: [id], LandingArea: …`. The class of the ship stands in other
//! lines of the same log, in the name of the entity `<class>_<id>` (flight control, navigation, destruction).
//!
//! A change downwards without a booking within [`BEFORE`] seconds before to [`AFTER`] seconds after such a line is
//! *probably* that ship. Bringing a ship out without a claim costs nothing, yet the log cannot tell the two apart,
//! so the reason is never shown as sure. Each ship brought out explains one change at most, the closest in time.
//! Money that goes minutes before a ship comes (a claim with its full waiting time) stays without a reason: the log
//! holds nothing that ties the two together.

use super::Change;
use crate::logread;
use crate::logtime::{seconds, time_of};
use crate::paths::Paths;
use crate::play_stats;
use crate::text::decode_replace;

/// How long before the line of the ship brought out the money may go (seconds). Measured on LIVE 4.10 on
/// 29.11.2026: the balance of the telemetry fell 1.7 to 12.7 s before the line, five times out of five (Andromeda
/// −43,352, Talon −14,526 three times, Pulse −665); the window is about five times the longest of them.
pub const BEFORE: i64 = 60;
/// How long after the line the money may go (seconds): it never came later, a little room for a slow reading.
pub const AFTER: i64 = 15;

const MARK: &str = "SetVehicleSpawningInformations - VehicleEntityId: [";

/// A ship brought out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spawn {
    /// Seconds since 1970 (UTC).
    pub at: i64,
    /// The class of the ship, where another line of the log names its entity.
    pub class: Option<String>,
}

/// The id of the entity a line brings out, and the moment.
fn spawn_line(line: &str) -> Option<(i64, &str)> {
    let start = line.find(MARK)? + MARK.len();
    let rest = &line[start..];
    let id = &rest[..rest.find(']')?];
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((seconds(time_of(line))?, id))
}

/// The class in front of `_<id>` in a line: the name of the entity, made of letters, digits and underscores, with
/// no digit right after the id.
fn class_before(line: &str, id: &str) -> Option<String> {
    let needle = format!("_{id}");
    let mut from = 0;
    while let Some(found) = line[from..].find(&needle) {
        let at = from + found;
        let end = at + needle.len();
        from = end;
        if line[end..].bytes().next().is_some_and(|b| b.is_ascii_digit()) {
            continue;
        }
        let start = line[..at].rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(0, |i| i + 1);
        let class = &line[start..at];
        if class.bytes().next().is_some_and(|b| b.is_ascii_alphabetic()) {
            return Some(class.to_string());
        }
    }
    None
}

/// Reads one log piece by piece: the ships brought out so far, by the id of their entity, and the class once a
/// later line names it (the entity exists only from the moment it is brought out).
#[derive(Default)]
pub struct Reader {
    found: Vec<(i64, String, Option<String>)>,
}

impl Reader {
    /// Takes the next piece of the log, whole lines.
    pub fn feed(&mut self, text: &str) {
        for line in text.lines() {
            if let Some((at, id)) = spawn_line(line) {
                self.found.push((at, id.to_string(), None));
                continue;
            }
            for (_, id, class) in self.found.iter_mut().filter(|(_, _, c)| c.is_none()) {
                *class = class_before(line, id);
            }
        }
    }

    /// The ships brought out, in the order they stand.
    pub fn done(self) -> Vec<Spawn> {
        self.found.into_iter().map(|(at, _, class)| Spawn { at, class }).collect()
    }
}

/// The ships a text of a log brings out, in the order they stand, each with its class where the text names it.
pub fn spawns_in(text: &str) -> Vec<Spawn> {
    let mut reader = Reader::default();
    reader.feed(text);
    reader.done()
}

/// For each change of the balance the index of the ship brought out that probably explains it: only changes
/// downwards, not made while nothing was read, and without a booking (`booked`, from [`super::profit::explain`]).
pub fn explain(changes: &[Change], booked: &[Option<usize>], spawns: &[Spawn]) -> Vec<Option<usize>> {
    // Every change and ship within the window of each other, the closest pairs first: each side is taken once.
    let mut pairs: Vec<(i64, usize, usize)> = Vec::new();
    for (i, change) in changes.iter().enumerate() {
        if change.gap || change.delta() >= 0 || booked.get(i).copied().flatten().is_some() {
            continue;
        }
        for (k, spawn) in spawns.iter().enumerate() {
            if change.at >= spawn.at - BEFORE && change.at <= spawn.at + AFTER {
                pairs.push(((spawn.at - change.at).abs(), i, k));
            }
        }
    }
    pairs.sort_unstable();
    let mut out = vec![None; changes.len()];
    let mut used = vec![false; spawns.len()];
    for (_, i, k) in pairs {
        if out[i].is_none() && !used[k] {
            out[i] = Some(k);
            used[k] = true;
        }
    }
    out
}

/// How far back the logs are read for ships brought out, from now (seconds): the page reads them anew each time.
pub const LOOK_BACK: i64 = 30 * 86_400;

/// The moments of the changes a ship brought out could explain: downwards, not in a gap, without a booking, not
/// older than [`LOOK_BACK`] before `now`.
pub fn open(changes: &[Change], booked: &[Option<usize>], now: i64) -> Vec<i64> {
    changes
        .iter()
        .enumerate()
        .filter(|(i, c)| {
            !c.gap && c.delta() < 0 && booked.get(*i).copied().flatten().is_none() && c.at >= now - LOOK_BACK
        })
        .map(|(_, c)| c.at)
        .collect()
}

/// Whether a log written from `first` to `last` can hold a ship brought out for a change at one of `open`.
pub fn worth_reading(first: i64, last: i64, open: &[i64]) -> bool {
    open.iter().any(|at| *at >= first - AFTER && *at <= last + BEFORE)
}

fn unix(time: std::io::Result<std::time::SystemTime>) -> Option<i64> {
    let since = time.ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    i64::try_from(since.as_secs()).ok()
}

/// The ships brought out in the logs of the channel that were written while one of the changes `open` happened.
pub fn read_logs(paths: &Paths, open: &[i64]) -> Vec<Spawn> {
    let mut found = Vec::new();
    if open.is_empty() {
        return found;
    }
    for file in play_stats::log_files(paths) {
        let Ok(meta) = std::fs::metadata(&file) else { continue };
        let last = unix(meta.modified()).unwrap_or(i64::MAX);
        // Where the system keeps no time of making, the log counts as written from its start of time.
        let first = unix(meta.created()).unwrap_or(i64::MIN / 2).min(last);
        if !worth_reading(first, last, open) {
            continue;
        }
        let mut reader = Reader::default();
        let _ = logread::read_all(&file, |bytes| reader.feed(&decode_replace(bytes)));
        found.extend(reader.done());
    }
    found.sort_by_key(|s| s.at);
    found
}
