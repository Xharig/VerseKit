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

use super::board::{Board, Kind, MOST, Preset, SIZES};
use super::catalog::{CATALOG, Group, Reading, shown_in};
use super::http2::{self, End};
use super::passphrase::{Offer, Passphrase};
use super::warnings::Limits;
use super::wire::{self, Raw, Writer};
use super::*;
use crate::jsonio::Value;
use crate::language::Lang;
use std::io::{self, Read, Write};

fn state_of(messages: &[Vec<u8>], now: Instant) -> State {
    let mut state = State::default();
    for message in messages {
        assert!(state.take(message, now));
    }
    state
}

fn number(state: &State, key: &str, now: Instant) -> f64 {
    state.read_key(key, now).and_then(|r| r.number()).unwrap_or_else(|| panic!("{key} has no number"))
}

#[test]
fn the_values_of_a_flight_come_out_of_the_message_with_their_meaning() {
    let now = Instant::now();
    let state = state_of(&sample::flying(), now);
    assert_eq!(state.read_key("konto", now), Some(Reading::Whole(sample::BALANCE)));
    assert!((number(&state, "tempo", now) - 122.6).abs() < 0.01);
    assert!((number(&state, "kurs", now) - 332.1).abs() < 0.01);
    assert!((number(&state, "zustand", now) - 0.98).abs() < 0.001);
    assert!((number(&state, "schilde", now) - 1.0).abs() < 0.001);
    assert!((number(&state, "g_kraft", now) - 6.37).abs() < 0.001);
    assert!((number(&state, "g_hoechst", now) - 7.13).abs() < 0.001);
    assert_eq!(state.read_key("waffen", now), Some(Reading::Whole(4)));
    let laser = "KLWE_LaserRepeater_S3";
    let cannon = "GATS_BallisticCannon_S3";
    assert_eq!(state.weapon_classes(now), [laser, laser, cannon, cannon], "without the number of the weapon");
    assert_eq!(state.read_key("taeuschkoerper", now), Some(Reading::Whole(48)));
    assert_eq!(state.read_key("stoerer", now), Some(Reading::Whole(5)));
    assert_eq!(state.read_key("modus", now), Some(Reading::Choice("tm_c_scm")));
    assert_eq!(state.read_key("fahrwerk", now), Some(Reading::Choice("tm_c_ausgefahren")));
    assert_eq!(state.read_key("fortbewegung", now), Some(Reading::Choice("tm_c_sitzend")));
    assert_eq!(state.read_key("ifcs_naehe", now), Some(Reading::Choice("tm_c_aus")));
    assert_eq!(state.read_key("ifcs_esp", now), Some(Reading::Choice("tm_c_an")));
    assert_eq!(state.read_key("strom_gravitation", now), Some(Reading::Flag(false)));
    assert_eq!(state.read_key("strom_kraftwerke", now), Some(Reading::Flag(true)));
    assert_eq!(state.read_key("schiff_klasse", now), Some(Reading::Text("ANVL_Lightning_F8C".into())));
    assert!((number(&state, "hunger", now) - 0.82).abs() < 0.001);
    assert!((number(&state, "koerpertemperatur", now) - 36.5).abs() < 0.001);
}

/// LIVE 4.10.3 sends no shields, health and master mode of the ship: they are not there, and the health is no 0 %.
/// The PTU of 5.0 sends them, also a health of 0 beside its shields.
#[test]
fn the_health_shields_and_mode_of_live_are_not_there_and_the_health_is_no_zero() {
    let now = Instant::now();
    let live = state_of(&sample::flying_live(), now);
    for key in ["zustand", "quantum", "schilde", "schild_schwaechste", "schild_seiten", "modus", "modus_bereit"] {
        assert_eq!(live.read_key(key, now), None, "{key} in LIVE");
    }
    assert!((number(&live, "tempo", now) - 122.6).abs() < 0.01, "the rest of the ship is there");
    assert!((number(&live, "wasserstoff", now) - 0.9992).abs() < 0.001, "the hydrogen comes right in LIVE");
    assert_eq!(live.read_key("schiff_klasse", now), Some(Reading::Text("ANVL_Lightning_F8C".into())));
    let ptu = state_of(&sample::flying(), now);
    assert!((number(&ptu, "zustand", now) - 0.98).abs() < 0.001);
    assert!((number(&ptu, "quantum", now) - 0.85).abs() < 0.001);
    // An empty quantum tank of 5.0 beside its shields is 0 %, not missing.
    let ship = Writer::new().text(2, "SHIP").message(10, Writer::new().float(1, 1.0));
    let ship = ship.message(8, Writer::new().message(3, Writer::new().float(3, 0.0)));
    let empty = Writer::new().message(3, Writer::new().message(2, ship)).finish();
    assert_eq!(state_of(&[empty], now).read_key("quantum", now), Some(Reading::Number(0.0)));
    // A wreck of 5.0: its health of 0 is not sent, but its shields are.
    let wreck = Writer::new()
        .message(3, Writer::new().message(2, Writer::new().text(2, "SHIP").message(10, Writer::new().float(1, 0.0))))
        .finish();
    assert_eq!(state_of(&[wreck], now).read_key("zustand", now), Some(Reading::Number(0.0)));
    // A value above 0 counts also without them.
    let whole =
        Writer::new().message(3, Writer::new().message(2, Writer::new().text(2, "SHIP").float(11, 0.5))).finish();
    assert_eq!(state_of(&[whole], now).read_key("zustand", now), Some(Reading::Number(0.5)));
}

/// The game sends the setting of the pilot in `enabled`: G-Safe switched off, a speed limiter not set and the
/// decoupled flight are "off", not "not fitted". `active` says whether it takes effect right now.
#[test]
fn a_setting_the_pilot_switched_off_is_off_and_not_missing() {
    let now = Instant::now();
    for (enabled, active, word) in
        [(false, false, "tm_c_aus"), (false, true, "tm_c_aus"), (true, false, "tm_c_an"), (true, true, "tm_c_an")]
    {
        let availability = Writer::new().flag(1, enabled).flag(2, active);
        let settings = Writer::new().message(1, availability);
        let settings = Writer::new().message(2, Writer::new().message(8, Writer::new().message(2, settings)));
        let message = Writer::new().message(3, settings).finish();
        let state = state_of(&[message], now);
        assert_eq!(state.read_key("ifcs_gekoppelt", now), Some(Reading::Choice(word)), "{enabled} {active}");
    }
}

#[test]
fn all_systems_are_on_without_the_gravity_generators_and_off_with_any_other_part_off() {
    let now = Instant::now();
    let read = |off: u32| {
        let power = (1..=9).fold(Writer::new(), |w, n| w.flag(n, n != off));
        let vehicle = Writer::new().message(2, Writer::new().message(9, power));
        let state = state_of(&[Writer::new().message(3, vehicle).finish()], now);
        state.read_key("strom_alle", now)
    };
    assert_eq!(read(0), Some(Reading::Flag(true)));
    assert_eq!(read(6), Some(Reading::Flag(true)), "gravity generators");
    for off in [1, 2, 3, 4, 5, 7, 8, 9] {
        assert_eq!(read(off), Some(Reading::Flag(false)), "{off}");
    }
}

/// The light amplification is the turret's while the frame of a turret comes, otherwise the ship's.
#[test]
fn the_light_amplification_is_read_from_the_turret_first_and_from_the_ship_otherwise() {
    let now = Instant::now();
    let ship = || {
        let settings = Writer::new().flag(19, true);
        let flight = Writer::new().message(2, Writer::new().message(8, Writer::new().message(2, settings)));
        Writer::new().message(3, flight)
    };
    let state = state_of(&[ship().finish()], now);
    assert_eq!(state.read_key("lichtverstaerkung", now), Some(Reading::Flag(true)));
    let turret = ship().message(8, Writer::new().flag(1, false)).finish();
    let state = state_of(&[turret], now);
    assert_eq!(state.read_key("lichtverstaerkung", now), Some(Reading::Flag(false)));
}

#[test]
fn what_the_game_does_not_send_is_none_and_not_zero() {
    let now = Instant::now();
    let state = state_of(&sample::flying(), now);
    // The largest float means: no ground below, no height.
    assert_eq!(state.read_key("hoehe", now), None);
    assert_eq!(state.read_key("radarhoehe", now), None);
    // A message missing on the way: G-Safe is not on this ship's list.
    assert_eq!(state.read_key("ifcs_gsafe", now), None);
    // An empty text is no text.
    assert_eq!(state.read_key("hersteller", now), None);
    // No event came yet: no last event, but counts of zero.
    assert_eq!(state.read_key("ereignis_letztes", now), None);
    assert_eq!(state.read_key("ereignis_tode", now), Some(Reading::Whole(0)));
    // Nothing came at all: nothing, not even a zero count.
    let empty = State::default();
    for entry in CATALOG {
        assert_eq!(empty.read(entry, now), None, "{} without any message", entry.key);
    }
}

#[test]
fn the_ship_values_go_when_the_ship_group_stops_coming() {
    let start = Instant::now();
    let mut state = state_of(&sample::flying(), start);
    assert!(state.has_group(3, start));
    let later = start + FRESH + Duration::from_millis(100);
    for message in sample::on_foot() {
        state.take(&message, later);
    }
    assert!(!state.has_group(3, later));
    assert_eq!(state.read_key("tempo", later), None);
    assert_eq!(state.read_key("waffen", later), None);
    assert_eq!(state.read_key("fortbewegung", later), Some(Reading::Choice("tm_c_zu_fuss")));
    assert_eq!(state.read_key("konto", later), Some(Reading::Whole(sample::BALANCE)));
}

#[test]
fn events_are_counted_in_their_order_and_a_dead_player_has_no_health() {
    let now = Instant::now();
    let state = state_of(&sample::crash(), now);
    assert_eq!(state.read_key("ereignis_tode", now), Some(Reading::Whole(1)));
    assert_eq!(state.read_key("ereignis_niedergestreckt", now), Some(Reading::Whole(1)));
    assert_eq!(state.read_key("ereignis_sitz_raus", now), Some(Reading::Whole(1)));
    assert_eq!(state.read_key("ereignis_letztes", now), Some(Reading::Choice("tm_c_ereignis_niedergestreckt")));
    assert_eq!(state.read_key("gesundheit", now), Some(Reading::Number(0.0)));
}

#[test]
fn an_injured_player_has_the_health_the_game_shows_and_keeps_the_injury() {
    // As the game sent it for an injured player whose HUD showed 95 %: current and max of the health both 95.16.
    let gauge = |current: f32, most: f32| super::wire::Writer::new().float(1, current).float(2, most);
    let vitals = super::wire::Writer::new().message(1, gauge(95.161_285, 95.161_285)).message(2, gauge(1.0, 1.0));
    let message = super::wire::Writer::new().message(6, super::wire::Writer::new().message(1, vitals)).finish();
    let now = Instant::now();
    let state = state_of(&[message], now);
    let Some(Reading::Number(health)) = state.read_key("gesundheit", now) else { panic!("no health") };
    assert!((health - 0.951_612_85).abs() < 1e-6, "the share of 100, not of the sunken max: {health}");
    assert_eq!(state.read_key("sauerstoff", now), Some(Reading::Number(1.0)), "oxygen keeps its own max of 1");
    // The injury of the log stays while the health stands at 95 %.
    let mut body = super::biometrics::Body::default();
    body.step(Some(1.0), Some(0), Some(0));
    body.hurt(super::biometrics::Part::ALL[0], 3, Some(health));
    for _ in 0..3 {
        body.step(Some(health), Some(0), Some(0));
    }
    assert!(body.any(), "the injury stands while the health is not full");
}

/// The intoxication the game leaves out (as it did at 27 % drugs in the blood) is no value, not a level of 0: its
/// tile goes with the empty ones; a level the game sends above 0 is read.
#[test]
fn a_missing_intoxication_is_no_value_and_a_sent_level_is_read() {
    let gauge = |current: f32| Writer::new().float(1, current).float(2, 100.0);
    let vitals = |level: Option<i64>| {
        let base = Writer::new().message(1, gauge(100.0)).float(7, 60.0);
        match level {
            Some(l) => base.int(10, l),
            None => base,
        }
    };
    let now = Instant::now();
    let message = |level| Writer::new().message(6, Writer::new().message(1, vitals(level))).finish();
    assert_eq!(state_of(&[message(None)], now).read_key("rausch", now), None, "left out: no value");
    assert_eq!(state_of(&[message(Some(0))], now).read_key("rausch", now), None, "0: no value");
    assert_eq!(state_of(&[message(Some(2))], now).read_key("rausch", now), Some(Reading::Whole(2)), "a level is read");
    // Counter check: the pulse of the same message stands.
    assert!(state_of(&[message(None)], now).read_key("puls", now).is_some());
}

#[test]
fn a_negative_balance_and_broken_bytes_are_read_as_they_are() {
    let message = Writer::new().message(6, Writer::new().message(2, Writer::new().int(4, -1234))).finish();
    let now = Instant::now();
    let state = state_of(&[message], now);
    assert_eq!(state.read_key("konto", now), Some(Reading::Whole(-1234)));
    let mut broken = State::default();
    assert!(!broken.take(&[0x0A, 0x05, 0x01], now), "a length past the end is no message");
    assert!(!broken.take(&[0x07], now), "wire type 7 does not exist");
    assert_eq!(wire::varint(&[0xFF; 11], 0), None);
}

#[test]
fn packed_and_single_floats_are_both_read() {
    let packed = Writer::new().packed_floats(2, &[0.5, 0.25]).finish();
    let single = Writer::new().float(2, 0.5).float(2, 0.25).finish();
    for bytes in [packed, single] {
        let fields = wire::fields(&bytes).unwrap();
        assert_eq!(wire::floats(&fields, 2), vec![0.5, 0.25]);
    }
    let text = Writer::new().text(1, "a").finish();
    let fields = wire::fields(&text).unwrap();
    assert_eq!(wire::last(&fields, 1), Some(Raw::Bytes(b"a")));
}

#[test]
fn every_value_has_its_own_key_and_a_name_in_both_languages() {
    let mut keys = std::collections::HashSet::new();
    for entry in CATALOG {
        assert!(keys.insert(entry.key), "{} twice", entry.key);
        assert!(entry.key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "{}", entry.key);
        for lang in [Lang::De, Lang::En] {
            let name = crate::language::text_in(lang, &entry.text_key());
            assert!(name.is_some_and(|n| !n.trim().is_empty()), "{} has no name in {lang:?}", entry.key);
        }
    }
    for group in Group::ALL {
        assert!(catalog::of_group(group).next().is_some(), "{group:?} is empty");
        for lang in [Lang::De, Lang::En] {
            assert!(crate::language::text_in(lang, group.text_key()).is_some(), "{group:?}");
        }
    }
}

#[test]
fn every_named_state_and_word_has_a_text_in_both_languages() {
    let mut keys: Vec<&str> = vec!["tm_c_an", "tm_c_aus", "tm_c_ja", "tm_c_nein", "tm_c_nicht_da"];
    keys.extend(catalog::EVENT_NAMES.iter().filter(|k| !k.is_empty()));
    for entry in CATALOG {
        if let catalog::Source::Choice(_, names) = entry.source {
            keys.extend(names.iter().filter(|k| !k.is_empty()));
        }
    }
    for link in [Link::Off, Link::Waiting, Link::Reading] {
        keys.push(link.text_key());
    }
    for kind in [Kind::General, Kind::Flight, Kind::OnFoot, Kind::Own] {
        keys.push(kind.text_key());
    }
    for key in keys {
        for lang in [Lang::De, Lang::En] {
            assert!(crate::language::text_in(lang, key).is_some(), "{key} missing in {lang:?}");
        }
    }
}

#[test]
fn values_are_written_with_the_numbers_and_units_of_the_language() {
    let now = Instant::now();
    let state = state_of(&sample::flying(), now);
    let shown = |lang, key: &str| {
        let entry = catalog::entry(key).unwrap();
        shown_in(lang, entry, &state.read(entry, now).unwrap())
    };
    assert_eq!(shown(Lang::De, "konto"), "1.250.000 aUEC");
    assert_eq!(shown(Lang::En, "konto"), "1,250,000 aUEC");
    assert_eq!(shown(Lang::De, "zustand"), "98 %");
    assert_eq!(shown(Lang::De, "aussentemperatur"), "21,0 °C");
    assert_eq!(shown(Lang::En, "aussentemperatur"), "21.0 °C");
    assert_eq!(shown(Lang::De, "tempo"), "123 m/s");
    assert_eq!(shown(Lang::De, "g_kraft"), "6,37 g");
    assert_eq!(shown(Lang::De, "atemluft"), crate::language::t_in(Lang::De, "tm_c_ja"));
    assert_eq!(shown(Lang::En, "strom_waffen"), crate::language::t_in(Lang::En, "tm_c_an"));
}

/// A connection that answers with fixed bytes and keeps what the client writes.
struct Script {
    answer: io::Cursor<Vec<u8>>,
    written: Vec<u8>,
}

impl Read for Script {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        // Small pieces, so frames and messages arrive cut in the middle.
        let n = buf.len().min(7);
        self.answer.read(&mut buf[..n])
    }
}

impl Write for Script {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.written.extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn server_answer(messages: &[Vec<u8>]) -> Vec<u8> {
    let data = sample::grpc_data(messages);
    let (first, second) = data.split_at(data.len() / 3);
    let mut out = http2::frame(4, 0, 0, &[0, 3, 0, 0, 0, 100]);
    out.extend(http2::frame(1, 0x4, 1, &[0x88]));
    out.extend(http2::frame(0, 0, 1, first));
    out.extend(http2::frame(6, 0, 0, &[1, 2, 3, 4, 5, 6, 7, 8]));
    let mut padded = vec![3u8];
    padded.extend_from_slice(second);
    padded.extend_from_slice(&[0, 0, 0]);
    out.extend(http2::frame(0, 0x8, 1, &padded));
    out.extend(http2::frame(1, 0x5, 1, &[0x88]));
    out
}

#[test]
fn the_client_reads_every_message_through_cut_and_padded_frames_and_answers_settings_and_ping() {
    let messages = [sample::on_foot(), sample::flying(), sample::crash()].concat();
    let mut link = Script { answer: io::Cursor::new(server_answer(&messages)), written: Vec::new() };
    let mut got = Vec::new();
    let end = http2::call(
        &mut link,
        "127.0.0.1:2942",
        None,
        &mut |m| {
            got.push(m.to_vec());
            true
        },
        &|| true,
    )
    .unwrap();
    assert_eq!(end, End::Closed);
    assert_eq!(got, messages);
    let written = &link.written;
    assert!(written.starts_with(b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n"));
    let has = |needle: &[u8]| written.windows(needle.len()).any(|w| w == needle);
    assert!(has(http2::STREAM_PATH.as_bytes()));
    assert!(has(&http2::frame(4, 1, 0, &[])), "settings acknowledged");
    assert!(has(&http2::frame(6, 1, 0, &[1, 2, 3, 4, 5, 6, 7, 8])), "ping answered");
    assert!(!has(b"Trigger") && !has(b"ListTriggerable"), "no other method is ever named");
}

#[test]
fn the_client_stops_when_asked_and_refuses_compressed_or_huge_messages() {
    let messages = [sample::flying(), sample::flying()].concat();
    let mut link = Script { answer: io::Cursor::new(server_answer(&messages)), written: Vec::new() };
    let mut count = 0;
    let end = http2::call(
        &mut link,
        "127.0.0.1:2942",
        None,
        &mut |_| {
            count += 1;
            false
        },
        &|| true,
    )
    .unwrap();
    assert_eq!((end, count), (End::Stopped, 1));
    let mut messages = http2::Messages::default();
    assert!(messages.push(&[1, 0, 0, 0, 1, 0]).is_err(), "compressed");
    let mut messages = http2::Messages::default();
    let huge = (http2::MOST_MESSAGE as u32 + 1).to_be_bytes();
    assert!(messages.push(&[0, huge[0], huge[1], huge[2], huge[3]]).is_err(), "too long");
}

#[test]
fn the_client_reads_the_stream_over_a_real_connection_on_this_computer() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let messages = [sample::on_foot(), sample::flying()].concat();
    let answer = server_answer(&messages);
    let server = std::thread::spawn(move || {
        let (mut peer, _) = listener.accept().unwrap();
        let mut preface = [0u8; 24];
        peer.read_exact(&mut preface).unwrap();
        peer.write_all(&answer).unwrap();
        let _ = io::copy(&mut peer, &mut io::sink());
        preface
    });
    let mut link = TcpStream::connect(address).unwrap();
    link.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut got = 0;
    let end = http2::call(
        &mut link,
        "127.0.0.1:2942",
        None,
        &mut |_| {
            got += 1;
            true
        },
        &|| true,
    )
    .unwrap();
    assert_eq!((end, got), (End::Closed, 2));
    drop(link);
    assert_eq!(&server.join().unwrap(), b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n");
}

#[test]
fn the_reader_connects_only_to_this_computer_and_stays_quiet_when_turned_off() {
    assert_eq!(ADDRESS.ip(), std::net::IpAddr::V4(Ipv4Addr::LOCALHOST));
    assert_eq!(ADDRESS.port(), 2942);
    let woken = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&woken);
    let reader = Reader::start(Offer::default, || false, move || flag.store(true, Ordering::Relaxed));
    let until = Instant::now() + Duration::from_secs(3);
    while reader.link() != Link::Off && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(reader.link(), Link::Off);
    assert!(woken.load(Ordering::Relaxed));
    let (state, _) = reader.snapshot();
    assert_eq!(state.messages(), 0);
}

#[test]
fn the_reader_connects_while_allowed_and_not_while_turned_off() {
    for allowed in [false, true] {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let reader = Reader::start_at(address, move || allowed, || {});
        let until = Instant::now() + Duration::from_secs(2);
        let mut came = false;
        while Instant::now() < until && !came {
            came = listener.accept().is_ok();
            std::thread::sleep(Duration::from_millis(20));
        }
        drop(reader);
        assert_eq!(came, allowed, "allowed {allowed}");
    }
}

#[test]
fn the_last_preset_is_never_removed() {
    let odd = crate::jsonio::loads(r#"[{"art": "eigen", "name": "A", "werte": ["tempo"]}]"#).unwrap();
    let mut board = Board::of_value(Some(&odd));
    assert!(!board.remove(0));
    assert_eq!(board.presets.len(), 1);
}

#[test]
fn the_sample_reader_holds_values_without_a_thread() {
    let reader = Reader::sample();
    let (state, link) = reader.snapshot();
    assert_eq!(link, Link::Reading);
    assert_eq!(state.read_key("konto", Instant::now()), Some(Reading::Whole(sample::BALANCE)));
}

#[test]
fn the_shipped_presets_are_lean_and_name_only_values_of_the_catalogue() {
    let board = Board::shipped();
    assert_eq!(board.presets.len(), 3);
    for preset in &board.presets {
        assert!((5..=14).contains(&preset.tiles.len()), "{:?}", preset.kind);
        for tile in &preset.tiles {
            assert!(tile.entry().is_some(), "{} not in the catalogue", tile.key);
        }
        assert!(preset.overlay);
        assert!(preset.is_shipped());
    }
    let keys = |kind: Kind| kind.shipped_values().to_vec();
    for key in ["straftat", "hoheitsgebiet", "schutzzone"] {
        assert!(keys(Kind::General).contains(&key), "general: {key}");
    }
    for key in ["warn_tafel", "taeuschkoerper", "stoerer", "quantum_status", "quantum_ankunft", "quantum_ziel"] {
        assert!(keys(Kind::Flight).contains(&key), "flight: {key}");
    }
    for key in ["strahlung", "atemluft"] {
        assert!(keys(Kind::OnFoot).contains(&key), "on foot: {key}");
    }
}

/// The presets as an earlier version saved them, unchanged by the player.
fn earlier_board() -> Value {
    crate::jsonio::loads(
        r#"[{"art": "generell", "name": "", "werte": ["konto", "gesundheit", "sauerstoff", "hunger", "durst", "aussentemperatur"], "overlay": true},
            {"art": "flug", "name": "", "werte": ["tempo", "radarhoehe", "zustand", "schilde", "wasserstoff", "quantum", "g_kraft", "modus"], "overlay": true},
            {"art": "zu_fuss", "name": "", "werte": ["gesundheit", "sauerstoff", "puls", "koerpertemperatur", "aussentemperatur", "druck", "atemluft"], "overlay": true}]"#,
    )
    .expect("json")
}

#[test]
fn a_shipped_preset_saved_unchanged_gets_the_new_values_and_loses_none() {
    let board = Board::of_value(Some(&earlier_board()));
    assert_eq!(board, Board::shipped(), "every untouched preset is as shipped now");
    let Value::Array(saved) = earlier_board() else { panic!("a list") };
    for (at, kind) in [Kind::General, Kind::Flight, Kind::OnFoot].into_iter().enumerate() {
        let now = board.presets.iter().find(|p| p.kind == kind).expect("preset");
        let Some(Value::Array(values)) = saved[at].get("werte").cloned() else { panic!("values") };
        for key in values.iter().filter_map(Value::as_str) {
            assert!(now.contains(key), "{kind:?}: {key} stays");
        }
    }
}

#[test]
fn a_preset_the_player_changed_keeps_exactly_what_he_set() {
    let changed = [
        // One value more.
        r#"{"art": "generell", "name": "", "werte": ["konto", "gesundheit", "sauerstoff", "hunger", "durst", "aussentemperatur", "puls"], "overlay": true}"#,
        // One value less.
        r#"{"art": "generell", "name": "", "werte": ["konto", "gesundheit", "sauerstoff", "hunger", "durst"], "overlay": true}"#,
        // Another order.
        r#"{"art": "generell", "name": "", "werte": ["gesundheit", "konto", "sauerstoff", "hunger", "durst", "aussentemperatur"], "overlay": true}"#,
        // A tile made wider.
        r#"{"art": "generell", "name": "", "werte": ["konto:breit", "gesundheit", "sauerstoff", "hunger", "durst", "aussentemperatur"], "overlay": true}"#,
        // A name of its own.
        r#"{"art": "generell", "name": "Mein", "werte": ["konto", "gesundheit", "sauerstoff", "hunger", "durst", "aussentemperatur"], "overlay": true}"#,
        // Out of the overlay.
        r#"{"art": "generell", "name": "", "werte": ["konto", "gesundheit", "sauerstoff", "hunger", "durst", "aussentemperatur"], "overlay": false}"#,
        // An own preset with the same values.
        r#"{"art": "eigen", "name": "", "werte": ["konto", "gesundheit", "sauerstoff", "hunger", "durst", "aussentemperatur"], "overlay": true}"#,
    ];
    for text in changed {
        let saved = crate::jsonio::loads(&format!("[{text}]")).expect("json");
        let board = Board::of_value(Some(&saved));
        assert_eq!(board.to_value(), saved, "{text}");
        assert!(!board.presets[0].contains("straftat"), "{text}");
    }
}

#[test]
fn the_symbol_follows_the_crimestat_and_the_jurisdiction() {
    use super::catalog::{entry, icon, icon_of};
    let crime = entry("straftat").expect("crimestat");
    assert_eq!(icon(crime), "cig-crimestat-0");
    assert_eq!(icon_of(crime, None), "cig-crimestat-0");
    for level in 0..=5 {
        assert_eq!(icon_of(crime, Some(&Reading::Whole(level))), format!("cig-crimestat-{level}"));
    }
    assert_eq!(icon_of(crime, Some(&Reading::Whole(7))), "cig-crimestat-5");
    let law = entry("hoheitsgebiet").expect("jurisdiction");
    assert_eq!(icon_of(law, Some(&Reading::Text("UEE".into()))), "cig-uee");
    assert_eq!(icon_of(law, Some(&Reading::Text("UEE Advocacy".into()))), "cig-advocacy");
    assert_eq!(icon_of(law, Some(&Reading::Text("Pyro".into()))), "landmark", "an unknown one keeps its symbol");
    // The values that take a symbol of the game, every one in the set.
    for (key, symbol) in [
        ("schutzzone", "cig-armistice"),
        ("gesundheit", "cig-health"),
        ("sauerstoff", "cig-oxygen"),
        ("hunger", "cig-hunger"),
        ("durst", "cig-thirst"),
        ("koerpertemperatur", "cig-temperature"),
        ("quantum", "cig-quantum"),
        ("quantum_status", "cig-quantum"),
        ("taeuschkoerper", "cig-countermeasures"),
        ("stoerer", "cig-countermeasures"),
        ("ort", "cig-location"),
        ("strahlung", "cig-radiation"),
        ("atemluft", "cig-suffocation"),
    ] {
        assert_eq!(icon(entry(key).expect("value")), symbol, "{key}");
    }
    for entry in CATALOG {
        let name = icon(entry);
        if name.starts_with("cig-") {
            assert!(crate::cig_icons::is_cig(name), "{}: {name}", entry.key);
        }
    }
}

#[test]
fn presets_are_saved_and_read_back_and_bad_entries_are_dropped() {
    let mut board = Board::shipped();
    board.presets[0].hide("hunger");
    board.presets[0].show("puls");
    board.presets[0].tiles[0].cells = SIZES[1].1;
    board.presets[0].tiles[1].cells = (4, 4);
    board.presets[0].tiles[2].cells = (3, 2);
    board.presets[1].move_tile(0, 3);
    board.presets[2].overlay = false;
    let own = board.add_own("Bergbau").unwrap();
    board.presets[own].show("tempo");
    let value = board.to_value();
    assert_eq!(Board::of_value(Some(&value)), board);

    let odd = crate::jsonio::loads(
        r#"[{"art": "eigen", "name": "A", "werte": ["tempo", "tempo", "gibt_es_nicht", "konto:riesig", 5,
            "puls:hoch", "durst:3x1", "druck:5x1", "hunger:3x"]},
            {"art": "unbekannt"}, 7]"#,
    )
    .unwrap();
    let read = Board::of_value(Some(&odd));
    assert_eq!(read.presets.len(), 1);
    let keys: Vec<(&str, (u8, u8))> = read.presets[0].tiles.iter().map(|t| (t.key.as_str(), t.cells)).collect();
    assert_eq!(
        keys,
        vec![
            ("tempo", (1, 1)),
            ("konto", (1, 1)),
            ("puls", (1, 2)),
            ("durst", (3, 1)),
            ("druck", (1, 1)),
            ("hunger", (1, 1))
        ],
        "named sizes, sizes in cells, and anything else as one cell"
    );
    assert_eq!(Board::of_value(Some(&Value::str("kaputt"))), Board::shipped());
    assert_eq!(Board::of_value(None), Board::shipped());
}

#[test]
fn shipped_presets_are_reset_not_removed_and_own_ones_stop_at_the_limit() {
    let mut board = Board::shipped();
    board.presets[0].hide("konto");
    assert!(!board.remove(0));
    assert!(board.reset(0));
    assert!(board.presets[0].is_shipped());
    while board.presets.len() < MOST {
        assert!(board.add_own("x").is_some());
    }
    assert_eq!(board.add_own("zu viel"), None);
    assert!(board.remove(MOST - 1));
    assert!(!board.reset(MOST - 2), "an own preset has nothing to go back to");
    let preset = Preset::shipped(Kind::Own);
    assert!(preset.tiles.is_empty());
    assert_eq!(preset.hidden().len(), CATALOG.len());
    assert!(board.presets[0].show("puls"), "a hidden value comes onto the preset");
    assert!(board.presets[0].contains("puls"));
    assert!(!board.presets[0].show("puls"), "and only once");
    assert!(!board.presets[0].show("gibt_es_nicht"));
}

#[test]
fn the_stream_deck_gets_every_value_sent_short_and_nothing_without_telemetry() {
    let now = Instant::now();
    let state = state_of(&sample::flying(), now);
    let limits = super::warnings::Limits::default();
    let value = crate::streamdeck::telemetry_value(&state, now, Lang::De, &limits);
    // 1.25 million is written with one decimal, rounded half to even: 1,2M.
    assert_eq!(value["konto"]["kurz"], "1,2M");
    assert_eq!(value["konto"]["wert"], "1.250.000 aUEC");
    assert_eq!(value["zustand"]["anteil"].as_f64().map(|v| (v * 100.0).round()), Some(98.0));
    assert!(value["konto"]["anteil"].is_null());
    assert!(value.get("hoehe").is_none(), "what the game does not send is left out");
    assert!(crate::streamdeck::telemetry_value(&State::default(), now, Lang::De, &limits).is_null());
    // A supply carries its level, a value with a good middle its scale; the plugin reads both back.
    assert_eq!(value["zustand"]["stufe"], "akzent");
    assert!(value["konto"]["stufe"].is_null() && value["konto"]["skala"].is_null());
    let fields = serde_json::json!({ crate::streamdeck::FIELD_TELEMETRY: value.clone() });
    let deck = &crate::streamdeck::State { rev: 1, fields: fields.as_object().unwrap().clone() };
    use super::look::Tone;
    use crate::streamdeck::{TelemetryGauge, telemetry_gauge};
    assert_eq!(telemetry_gauge(deck, "zustand"), Some(TelemetryGauge::Level(Tone::Accent)));
    let Some(TelemetryGauge::Scale { at, stops }) = telemetry_gauge(deck, "druck") else { panic!("pressure scale") };
    assert!((at - 0.5).abs() < 1e-3, "1 atm stands in the middle: {at}");
    assert_eq!(stops.first().map(|s| s.1), Some(Tone::Red));
    assert_eq!(telemetry_gauge(deck, "konto"), None);
    // The heading carries its direction; the compass writes both.
    assert_eq!(value["kurs"]["richtung"], "NW");
    assert_eq!(value["kompass"]["wert"], "332° NW");
    assert!(value["tempo"]["richtung"].is_null());
    assert_eq!(crate::streamdeck::telemetry_direction(deck, "kompass").as_deref(), Some("NW"));
    let hungry = state_of(&sample::on_foot_with(100.0, 15.0, 64.0), now);
    let value = crate::streamdeck::telemetry_value(&hungry, now, Lang::De, &limits);
    assert_eq!(value["hunger"]["stufe"], "orange");
    assert_eq!(crate::streamdeck::turned(0, -1, 3), 2);
    assert_eq!(crate::streamdeck::turned(2, 1, 3), 0);
    assert_eq!(crate::streamdeck::turned(1, 7, 3), 2);
    assert_eq!(crate::streamdeck::turned(5, 1, 0), 0);
}

#[test]
fn every_value_says_what_it_shows_whether_live_sends_it_and_has_an_example() {
    for entry in CATALOG {
        for lang in [Lang::De, Lang::En] {
            let help = crate::language::text_in(lang, &entry.help_key());
            assert!(help.is_some_and(|text| text.trim().len() > 8), "{} has no sentence in {lang:?}", entry.key);
            assert!(crate::language::text_in(lang, entry.live().text_key()).is_some(), "{}", entry.key);
            let example = catalog::short_in(lang, entry, &catalog::usual(entry));
            assert!(!example.trim().is_empty(), "{} has no example in {lang:?}", entry.key);
        }
    }
    // What 5.0 brings is what the stream of LIVE does not carry: the sentence follows the data, not a list.
    let now = Instant::now();
    let live = state_of(&sample::flying_live(), now);
    let ptu = state_of(&sample::flying(), now);
    for entry in CATALOG {
        if entry.live() == catalog::Live::From5_0 {
            assert_eq!(live.read(entry, now), None, "{} is in LIVE", entry.key);
            assert!(ptu.read(entry, now).is_some(), "{} is not in the PTU", entry.key);
        }
    }
    for key in ["schilde", "schild_schwaechste", "schild_seiten", "zustand", "modus", "modus_bereit", "quantum"] {
        assert_eq!(catalog::entry(key).unwrap().live(), catalog::Live::From5_0, "{key}");
    }
    assert_eq!(catalog::entry("konto").unwrap().live(), catalog::Live::Sends);
    // Compared with the game in 5.0.0 LIVE: the place, the territory and the name of the player.
    for key in ["ort", "hoheitsgebiet", "spielername"] {
        assert_eq!(catalog::entry(key).unwrap().live(), catalog::Live::Sends, "{key}");
    }
    for key in ["hunger", "durst", "strahlung", "straftat"] {
        assert_ne!(
            catalog::entry(key).unwrap().live(),
            catalog::Live::Sends,
            "{key} is not compared with the game yet"
        );
    }
    assert_eq!(catalog::entry("hunger").unwrap().live(), catalog::Live::Unchecked);
}

/// The four sides of a shield come in the order of `VehicleShields.faces` (front, back, left, right); a ship that
/// sends fewer sides has no value for the missing ones, and LIVE without shields has none at all.
#[test]
fn the_four_sides_of_the_shield_are_read_from_the_faces_in_order() {
    let now = Instant::now();
    let shields = Writer::new().float(1, 0.7).float(2, 0.9).float(2, 0.8).float(2, 0.6).float(2, 0.4);
    let ship = Writer::new().text(2, "SHIP").message(10, shields);
    let four = Writer::new().message(3, Writer::new().message(2, ship)).finish();
    let state = state_of(&[four], now);
    for (key, want) in [("schild_vorn", 0.9), ("schild_hinten", 0.8), ("schild_links", 0.6), ("schild_rechts", 0.4)] {
        assert!((number(&state, key, now) - want).abs() < 0.001, "{key}");
    }
    assert!((number(&state, "schild_schwaechste", now) - 0.4).abs() < 0.001);
    let shields = Writer::new().float(1, 0.7).float(2, 0.9).float(2, 0.8);
    let ship = Writer::new().text(2, "SHIP").message(10, shields);
    let two = state_of(&[Writer::new().message(3, Writer::new().message(2, ship)).finish()], now);
    assert!((number(&two, "schild_hinten", now) - 0.8).abs() < 0.001);
    assert_eq!(two.read_key("schild_links", now), None, "a side the game does not send is no zero");
    let live = state_of(&sample::flying_live(), now);
    assert_eq!(live.read_key("schild_vorn", now), None);
}

/// The location is a path of names: its place is the last name, and the short form of a tile or a key is that place
/// without its filler words while the whole stays the path.
#[test]
fn a_path_of_names_shows_its_last_name_and_the_short_form_leaves_filler_words_out() {
    let entry = catalog::entry("ort").unwrap();
    let path = Reading::Text("Nyx System › Nyx › People's Service Station Alpha".into());
    assert_eq!(catalog::place_of(entry, &path).as_deref(), Some("People's Service Station Alpha"));
    assert_eq!(catalog::place_of(entry, &Reading::Text("Stanton".into())).as_deref(), Some("Stanton"));
    assert_eq!(catalog::place_of(entry, &Reading::Text(String::new())), None, "no name, no place");
    let other = catalog::entry("hersteller").unwrap();
    assert_eq!(catalog::place_of(other, &Reading::Text("A › B".into())), None, "only a path of names splits");
    for lang in [Lang::De, Lang::En] {
        assert_eq!(catalog::short_in(lang, entry, &path), "People's Station Alpha");
        assert_eq!(shown_in(lang, entry, &path), "Nyx System › Nyx › People's Service Station Alpha");
        assert_eq!(catalog::short_in(lang, other, &Reading::Text("A › B".into())), "A › B");
    }
}

/// The forms of a place name run from the whole to the shortest; the last word that tells stations apart stays.
#[test]
fn the_forms_of_a_place_name_get_shorter_and_keep_the_last_word() {
    assert_eq!(catalog::place_forms("Lorville"), ["Lorville"]);
    assert_eq!(
        catalog::place_forms("People's Service Station Alpha"),
        ["People's Service Station Alpha", "People's Station Alpha"]
    );
    assert_eq!(
        catalog::place_forms("HUR-L3 Thundering Express Station"),
        ["HUR-L3 Thundering Express Station", "HUR-L3"]
    );
    assert_eq!(
        catalog::place_forms("Shubin Processing Facility SPMC-10"),
        ["Shubin Processing Facility SPMC-10", "Shubin Facility SPMC-10"]
    );
    assert_eq!(catalog::place_forms("Lazarus Transport Hub Tithonus-III")[1], "Lazarus Hub Tithonus-III");
    // The longest names of the list of places.
    for (name, forms) in [
        ("Dupree Industrial Manufacturing Facility", vec!["Dupree Industrial Facility"]),
        ("Greycat Stanton IV Production Complex-A", vec!["Greycat Stanton IV Complex-A"]),
        ("Covalex Distribution Centre S1DC06", vec!["Covalex Distribution S1DC06"]),
        ("Stanton-Pyro Jump Point Wreck Site", vec![]),
        ("Shubin Processing Facility SPAL-21", vec!["Shubin Facility SPAL-21"]),
        ("MIC-L1 Shallow Frontier Station", vec!["MIC-L1"]),
        ("Rayari Cantwell Research Outpost", vec!["Rayari Cantwell Outpost"]),
        ("Empire Health Services Medstation", vec![]),
    ] {
        assert_eq!(catalog::place_forms(name)[1..], forms, "{name}");
    }
    for name in ["Covalex Distribution Centre S4DC05", "Greycat Stanton IV Production Complex-A"] {
        let forms = catalog::place_forms(name);
        let last = name.split(' ').next_back().unwrap();
        assert!(forms.iter().all(|f| f.ends_with(last)), "{forms:?}");
        assert!(forms.windows(2).all(|w| w[1].chars().count() < w[0].chars().count()), "{forms:?}");
    }
}

#[test]
fn the_ten_warning_lamps_are_one_value_with_the_state_of_each() {
    let now = Instant::now();
    let flying = state_of(&sample::flying(), now);
    let reading = flying.read_key("warn_tafel", now).expect("the board of lamps");
    // The sample lights the weapons small and puts the coolers and the quantum drive out.
    assert_eq!(reading, Reading::Text("1411221111".into()));
    let Reading::Text(codes) = &reading else { unreachable!() };
    assert_eq!(catalog::lamp_states(codes), [1, 4, 1, 1, 2, 2, 1, 1, 1, 1]);
    let entry = catalog::entry("warn_tafel").unwrap();
    assert_eq!(shown_in(Lang::De, entry, &reading), "1 von 10 an");
    assert_eq!(shown_in(Lang::En, entry, &Reading::Text("1111111111".into())), "All quiet");
    // Each lamp stays a value of its own, as the Stream Deck reads them.
    assert_eq!(flying.read_key("warn_wpn", now), Some(Reading::Choice("tm_c_klein_an")));
    // Without a ship no lamp is sent, and then the board is no value.
    let on_foot = state_of(&sample::on_foot(), now);
    assert_eq!(on_foot.read_key("warn_tafel", now), None);
}

/// A ship with the cooling lamp in `lamp`; the power switch of the coolers is `switch`, or not sent without one.
/// The quantum drive is out and its switch on.
fn cooling(lamp: i64, switch: Option<bool>) -> State {
    let lamps = Writer::new().int(5, lamp).int(6, 2);
    let mut ship = Writer::new().message(7, lamps);
    if let Some(on) = switch {
        ship = ship.message(9, Writer::new().flag(4, on).flag(6, true));
    }
    let message = Writer::new().message(3, Writer::new().message(2, ship)).finish();
    state_of(&[message], Instant::now())
}

#[test]
fn a_cooling_lamp_that_is_off_with_the_coolers_switched_on_reads_as_normal() {
    let now = Instant::now();
    let lamp = |state: &State| catalog::lamp_state(state.read_key("warn_cool", now).as_ref());
    let on = cooling(2, Some(true));
    assert_eq!(lamp(&on), 1);
    // The board of all lamps and its count say the same; no other lamp is touched.
    let board = on.read_key("warn_tafel", now).expect("the board of lamps");
    assert_eq!(board, Reading::Text("0000120000".into()));
    assert_eq!(on.read_key("warn_qdrv", now), Some(Reading::Choice("tm_c_aus")));
    // Off stays off without a switch that is on.
    assert_eq!(lamp(&cooling(2, Some(false))), 2);
    assert_eq!(lamp(&cooling(2, None)), 2);
    // Normal and every warning stay as sent, whatever the switch says.
    for sent in [1, 3, 4, 5, 6] {
        for switch in [Some(true), Some(false), None] {
            assert_eq!(lamp(&cooling(sent, switch)), sent as u8, "lamp {sent}, switch {switch:?}");
        }
    }
    // No value stays no value.
    assert_eq!(cooling(0, Some(true)).read_key("warn_cool", now), None);
}

fn secret() -> Passphrase {
    Passphrase::new("open-sesame").expect("takes it")
}

fn holds(bytes: &[u8], needle: &[u8]) -> bool {
    bytes.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn the_call_carries_the_passphrase_only_where_there_is_one() {
    let without = http2::opening("127.0.0.1:2942", None);
    assert!(!holds(&without, b"authorization") && !holds(&without, b"Bearer"));
    let with = http2::opening("127.0.0.1:2942", Some(&secret()));
    assert!(holds(&with, b"\x10\x0dauthorization\x12Bearer open-sesame"));
    // The longest one: its length no longer fits the first byte (135 = 127 + 8).
    let long = Passphrase::new(&"k".repeat(128)).expect("takes it");
    let with = http2::opening("127.0.0.1:2942", Some(&long));
    assert!(holds(&with, format!("authorization\x7f\x08Bearer {}", "k".repeat(128)).as_bytes()));
    // The call itself sends what `opening` builds.
    let mut link = Script { answer: io::Cursor::new(Vec::new()), written: Vec::new() };
    http2::call(&mut link, "127.0.0.1:2942", Some(&secret()), &mut |_| true, &|| true).unwrap();
    assert!(holds(&link.written, b"Bearer open-sesame"));
}

#[test]
fn a_refusal_for_the_credentials_is_told_apart_from_a_closed_stream() {
    // ":status 200" from the fixed table, then the fields with literal names, plain or in the Huffman code.
    let plain = |status: &str| {
        let mut block = vec![0x88, 0x00, 11];
        block.extend_from_slice(b"grpc-status");
        block.push(status.len() as u8);
        block.extend_from_slice(status.as_bytes());
        block
    };
    let coded: Vec<u8> = vec![0x88, 0x40, 0x88, 0x9a, 0xca, 0xc8, 0xb2, 0x12, 0x34, 0xda, 0x8f, 0x82, 0x0b, 0x9f];
    let end = |flags: u8, block: Vec<u8>| {
        let mut link = Script { answer: io::Cursor::new(http2::frame(1, flags, 1, &block)), written: Vec::new() };
        http2::call(&mut link, "127.0.0.1:2942", None, &mut |_| true, &|| true).unwrap()
    };
    assert_eq!(end(0x5, plain("16")), End::Unauthenticated);
    assert_eq!(end(0x5, coded), End::Unauthenticated);
    let mut padded = vec![2];
    padded.extend(plain("16"));
    padded.extend([0, 0]);
    assert_eq!(end(0xD, padded), End::Unauthenticated);
    // The two other answers of the game that mean "wait": the lockout (8) and no passphrase yet (14).
    assert_eq!(end(0x5, plain("8")), End::Locked);
    assert_eq!(end(0x5, plain("14")), End::NotReady);
    let coded_status = |value: &[u8]| {
        let mut block =
            vec![0x88, 0x40, 0x88, 0x9a, 0xca, 0xc8, 0xb2, 0x12, 0x34, 0xda, 0x8f, 0x80 | value.len() as u8];
        block.extend_from_slice(value);
        block
    };
    assert_eq!(end(0x5, coded_status(&[0x7b])), End::Locked);
    assert_eq!(end(0x5, coded_status(&[0x0b, 0x5f])), End::NotReady);
    assert_eq!(end(0x5, plain("13")), End::Closed);
    assert_eq!(end(0x5, plain("0")), End::Closed);
    assert_eq!(end(0x5, vec![0x88]), End::Closed);
    assert_eq!(end(0x5, vec![0x00, 0x7f]), End::Closed, "a cut block");
    // The HTTP status itself, as a literal with the name of the fixed table, plain or coded, open or ended.
    assert_eq!(end(0x4, vec![0x08, 3, b'4', b'0', b'1']), End::Unauthenticated);
    assert_eq!(end(0x5, vec![0x48, 0x83, 0x68, 0x0C, 0xFF]), End::Unauthenticated);
    assert_eq!(end(0x5, vec![0x48, 0x82, 0x68, 0x01]), End::Unauthenticated);
    assert_eq!(end(0x5, vec![0x08, 3, b'5', b'0', b'3']), End::Closed);
}

#[test]
fn a_retry_after_a_refusal_by_the_game_doubles_up_to_thirty_seconds_with_a_fifth_of_chance() {
    let mut backoff = Backoff::new();
    let bases = [1u64, 2, 4, 8, 16, 30, 30];
    for base in bases {
        // The least is the base itself, the most a fifth above it, never over thirty seconds.
        let mut least = backoff;
        let mut most = backoff;
        assert_eq!(least.next(0.0), Duration::from_secs(base));
        assert_eq!(most.next(1.0), Duration::from_secs_f64((base as f64 * 1.2).min(30.0)));
        backoff.next(0.5);
    }
    let mut again = Backoff::new();
    again.next(0.0);
    assert_eq!(Backoff::new(), Backoff { base: Backoff::FIRST }, "a fresh one starts at a second");
    assert_ne!(again, Backoff::new());
    // The lockout of the game lasts up to a second: no try comes sooner.
    for _ in 0..50 {
        assert!(Backoff::new().next(unit_random()) >= Duration::from_secs(1));
        assert!((0.0..1.0).contains(&unit_random()));
    }
}

#[test]
fn the_other_statuses_of_the_game_have_their_own_words() {
    assert_eq!(Link::Locked.text_key(), "tm_status_gesperrt");
    assert_eq!(Link::NoPassphraseYet.text_key(), "tm_status_kennwort_noch_keins");
    for link in [Link::Locked, Link::NoPassphraseYet] {
        assert!(link.looks_again(), "{link:?}: the reader goes on trying");
        let (de, en) =
            (crate::language::text_in(Lang::De, link.text_key()), crate::language::text_in(Lang::En, link.text_key()));
        assert!(
            de.is_some_and(|text| !text.is_empty()) && en.is_some_and(|text| !text.is_empty()) && de != en,
            "{link:?}"
        );
    }
}

#[test]
fn a_passphrase_the_game_refused_is_not_sent_again_until_the_offer_changes() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = Arc::clone(&calls);
    let server = std::thread::spawn(move || {
        // Every connection is counted; one that sends a call is refused.
        for stream in listener.incoming() {
            let Ok(mut peer) = stream else { break };
            peer.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
            let mut preface = [0u8; 24];
            if peer.read_exact(&mut preface).is_ok() {
                counted.fetch_add(1, Ordering::Relaxed);
                let mut block = vec![0x88, 0x00, 11];
                block.extend_from_slice(b"grpc-status\x0216");
                let _ = peer.write_all(&http2::frame(1, 0x5, 1, &block));
                let _ = io::copy(&mut peer, &mut io::sink());
            }
        }
    });
    let offered = Arc::new(Mutex::new("pass-one"));
    let current = Arc::clone(&offered);
    let key = move || Offer { passphrase: Passphrase::new(&current.lock().unwrap()), ..Offer::default() };
    let reader = Reader::spawn(address, Box::new(key), || true, || {}, None);
    let wait_for = |wanted: usize| {
        let until = Instant::now() + Duration::from_secs(5);
        while calls.load(Ordering::Relaxed) < wanted && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    wait_for(1);
    assert_eq!(reader.link(), Link::WrongPassphrase);
    // More than two rounds of waiting later the same passphrase has still been sent once.
    std::thread::sleep(RETRY * 2 + Duration::from_millis(500));
    assert_eq!(calls.load(Ordering::Relaxed), 1, "the same refused passphrase is not tried again");
    *offered.lock().unwrap() = "pass-two";
    wait_for(2);
    assert_eq!(calls.load(Ordering::Relaxed), 2, "a new one is tried at once");
    drop(reader);
    drop(std::net::TcpStream::connect(address));
    let _ = server;
}

/// A server on this computer that counts the calls; `refuse` answers each with "unauthenticated", else the call
/// stays open and nothing comes back.
fn counting_server(refuse: bool) -> (SocketAddr, Arc<std::sync::atomic::AtomicUsize>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = Arc::clone(&calls);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut peer) = stream else { break };
            let counted = Arc::clone(&counted);
            std::thread::spawn(move || {
                let mut preface = [0u8; 24];
                if peer.read_exact(&mut preface).is_ok() {
                    counted.fetch_add(1, Ordering::Relaxed);
                    if refuse {
                        let mut block = vec![0x88, 0x00, 11];
                        block.extend_from_slice(b"grpc-status\x0216");
                        let _ = peer.write_all(&http2::frame(1, 0x5, 1, &block));
                    }
                    let _ = io::copy(&mut peer, &mut io::sink());
                }
            });
        }
    });
    (address, calls)
}

fn waited_for(calls: &std::sync::atomic::AtomicUsize, wanted: usize) -> usize {
    let until = Instant::now() + Duration::from_secs(8);
    while calls.load(Ordering::Relaxed) < wanted && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    calls.load(Ordering::Relaxed)
}

/// The address set by another process of the program (the main window, while the overlay reads: no
/// [`remote::changed`] in this process) ends the open connection, and the reader goes to the new address.
#[test]
fn an_address_set_by_another_process_ends_the_open_connection() {
    let root = std::env::temp_dir().join(format!("versekit-adresse-{}", crate::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&root);
    let paths = crate::paths::Paths::new(crate::paths::Host::current().contained(&root.to_string_lossy()));
    let (old, old_calls) = counting_server(false);
    let (new, new_calls) = counting_server(false);
    assert!(paths.set_setting(remote::SETTING, Value::str(format!("127.0.0.1:{}", old.port()))));
    let keeper = passphrase::Keeper::with_store(
        crate::paths::Paths::new(paths.host.clone()),
        Box::new(crate::basetool::secrets::MemorySecrets::default()),
    );
    let reader = Reader::spawn(ADDRESS, Box::new(move || keeper.offer()), || true, || {}, None);
    assert_eq!(waited_for(&old_calls, 1), 1, "connected to the first address");
    assert!(paths.set_setting(remote::SETTING, Value::str(format!("127.0.0.1:{}", new.port()))));
    assert_eq!(waited_for(&new_calls, 1), 1, "the new address is called");
    drop(reader);
    let _ = std::fs::remove_dir_all(&root);
}

/// A passphrase the game at one address refused is sent to another address.
#[test]
fn a_refused_passphrase_is_tried_again_at_a_new_address() {
    let (old, old_calls) = counting_server(true);
    let (new, new_calls) = counting_server(true);
    let port = Arc::new(Mutex::new(old.port()));
    let current = Arc::clone(&port);
    let key = move || Offer { passphrase: Some(secret()), port: Some(*current.lock().unwrap()), ..Offer::default() };
    let reader = Reader::spawn(ADDRESS, Box::new(key), || true, || {}, None);
    assert_eq!(waited_for(&old_calls, 1), 1);
    *port.lock().unwrap() = new.port();
    assert_eq!(waited_for(&new_calls, 1), 1, "the new address is called with the same passphrase");
    drop(reader);
}

#[test]
fn the_reader_says_that_the_game_refuses_and_asks_for_the_passphrase_each_time() {
    for (has, wanted) in [(false, Link::NoPassphrase), (true, Link::WrongPassphrase)] {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut peer, _) = listener.accept().unwrap();
            let mut block = vec![0x88, 0x00, 11];
            block.extend_from_slice(b"grpc-status\x0216");
            let mut preface = [0u8; 24];
            peer.read_exact(&mut preface).unwrap();
            peer.write_all(&http2::frame(1, 0x5, 1, &block)).unwrap();
            let _ = io::copy(&mut peer, &mut io::sink());
        });
        let asked = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&asked);
        let key = move || {
            flag.store(true, Ordering::Relaxed);
            Offer { passphrase: has.then(secret), ..Offer::default() }
        };
        let reader = Reader::spawn(address, Box::new(key), || true, || {}, None);
        let until = Instant::now() + Duration::from_secs(5);
        while reader.link() != wanted && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(reader.link(), wanted);
        assert!(asked.load(Ordering::Relaxed) && wanted.looks_again());
        let (state, link) = reader.snapshot();
        assert!(!format!("{state:?} {link:?}").contains("sesame"));
        drop(reader);
        server.join().unwrap();
    }
}

#[test]
fn after_a_refusal_the_passphrase_is_read_anew_and_sent() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let mut seen = Vec::new();
        for wanted in [&b"Bearer pass-one"[..], &b"Bearer pass-"[..]] {
            let (mut peer, _) = listener.accept().unwrap();
            peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            let mut sent = Vec::new();
            let mut part = [0u8; 4096];
            // The whole opening ends with the two window updates; the request frame stands before them.
            while !holds(&sent, wanted) {
                let n = peer.read(&mut part).unwrap();
                assert!(n > 0, "closed before the passphrase came");
                sent.extend_from_slice(&part[..n]);
            }
            let mut block = vec![0x88, 0x00, 11];
            block.extend_from_slice(b"grpc-status\x0216");
            peer.write_all(&http2::frame(1, 0x5, 1, &block)).unwrap();
            let _ = io::copy(&mut peer, &mut io::sink());
            seen.push(sent);
        }
        seen
    });
    let times = std::sync::atomic::AtomicUsize::new(0);
    let key = move || {
        let value = if times.fetch_add(1, Ordering::Relaxed) == 0 { "pass-one" } else { "pass-two" };
        Offer { passphrase: Passphrase::new(value), ..Offer::default() }
    };
    let reader = Reader::spawn(address, Box::new(key), || true, || {}, None);
    let seen = server.join().unwrap();
    drop(reader);
    assert!(holds(&seen[1], b"Bearer pass-two"), "the new one went out");
}

/// The new fields of 5.0 come out of a message with the field numbers of `telemetry.proto`.
#[test]
fn the_new_fields_of_5_0_come_out_of_the_message() {
    let now = Instant::now();
    let state = state_of(&sample::flying(), now);
    let text = |key: &str| match state.read_key(key, now) {
        Some(Reading::Text(text)) => text,
        other => panic!("{key}: {other:?}"),
    };
    assert_eq!(state.read_key("arbeitsmodus", now), Some(Reading::Choice("tm_c_am_flug")));
    assert_eq!(text("ort"), "Stanton › Hurston › Lorville");
    assert_eq!(text("hoheitsgebiet"), "Hurston Dynamics");
    assert_eq!(state.read_key("schutzzone", now), Some(Reading::Flag(true)));
    assert_eq!(state.read_key("straftat", now), Some(Reading::Whole(1)));
    assert_eq!(text("spielername"), "Pilot_Example");
    assert_eq!(state.read_key("quantum_status", now), Some(Reading::Choice("tm_c_q_reise")));
    assert!((number(&state, "quantum_aufladen", now) - 1.0).abs() < 0.001);
    assert!((number(&state, "quantum_kalibrierung", now) - 0.5).abs() < 0.001);
    assert_eq!(text("quantum_ziel"), "Crusader");
    assert!((number(&state, "quantum_ankunft", now) - 95.0).abs() < 0.001);
    assert!((number(&state, "quantum_strecke", now) - 12_500_000.0).abs() < 0.5);
    assert_eq!(text("auftrag"), "Cargo run");
    assert_eq!(text("auftrag_geber"), "Covalex");
    assert_eq!(text("auftrag_ziel"), "Deliver the boxes");
    assert_eq!(text("auftrag_fortschritt"), "2/5");
    assert!(number(&state, "auftrag_restzeit", now) > 3600.0);
    assert_eq!(state.read_key("spielzustand", now), Some(Reading::Choice("tm_c_spiel_im_spiel")));
    assert_eq!(text("spielmodus"), "SC_Default");
    assert_eq!(state.read_key("menue_offen", now), Some(Reading::Flag(false)));
    assert!((number(&state, "fps", now) - 61.0).abs() < 0.001);
    assert!((number(&state, "grafikzeit", now) - 12.3).abs() < 0.001);
    assert_eq!(state.read_key("vram", now), Some(Reading::Whole(7_800)));
    assert!((number(&state, "ping", now) - 38.5).abs() < 0.001);
    assert_eq!(state.read_key("netz_empfang", now), Some(Reading::Whole(480_000)));
    assert!((number(&state, "server_fps", now) - 28.0).abs() < 0.001);
    assert_eq!(state.read_key("server_ruckler", now), Some(Reading::Whole(2)));
    assert_eq!(text("shard"), "ptu_use1b_13459838_010");
    // The old values stay what they were beside the new ones.
    assert_eq!(state.read_key("fortbewegung", now), Some(Reading::Choice("tm_c_sitzend")));
    assert_eq!(state.read_key("konto", now), Some(Reading::Whole(sample::BALANCE)));
}

/// What LIVE does not send is not there: no CrimeStat of 0, no place, no contract, no game group. And a stream of 5.0
/// that leaves the new messages out (on foot, no contract) has no value for them either.
#[test]
fn the_new_fields_are_missing_and_not_zero_where_the_game_sends_none() {
    let now = Instant::now();
    let new = [
        "arbeitsmodus",
        "ort",
        "hoheitsgebiet",
        "schutzzone",
        "straftat",
        "spielername",
        "quantum_status",
        "quantum_aufladen",
        "quantum_ankunft",
        "quantum_strecke",
        "auftrag",
        "auftrag_fortschritt",
        "auftrag_restzeit",
        "spielzustand",
        "menue_offen",
        "fps",
        "vram",
        "ping",
    ];
    for messages in [sample::flying_live(), sample::on_foot()] {
        let state = state_of(&messages, now);
        for key in new {
            assert_eq!(state.read_key(key, now), None, "{key}");
        }
    }
    // 5.0 with a header and next to nothing: CrimeStat 0 is a value there, a missing health or height is not.
    let header = Writer::new().int(1, 1);
    let actor = Writer::new().message(2, Writer::new().int(1, 1));
    let ship = Writer::new().text(2, "SHIP").message(8, Writer::new().message(3, Writer::new().float(1, 10.0)));
    let bare = Writer::new().message(1, header).message(3, Writer::new().message(2, ship)).message(6, actor).finish();
    let state = state_of(&[bare], now);
    assert_eq!(state.read_key("straftat", now), Some(Reading::Whole(0)));
    for key in ["zustand", "quantum", "hoehe", "quantum_status", "quantum_aufladen", "ort", "auftrag"] {
        assert_eq!(state.read_key(key, now), None, "{key} not sent by 5.0");
    }
    // 5.0 writes a health of 0 where the ship has none left.
    let wreck = Writer::new()
        .message(1, Writer::new().int(1, 2))
        .message(3, Writer::new().message(2, Writer::new().float(11, 0.0)))
        .finish();
    assert_eq!(state_of(&[wreck], now).read_key("zustand", now), Some(Reading::Number(0.0)));
}

#[test]
fn times_distances_and_rates_of_5_0_are_written_for_people() {
    let now = Instant::now();
    let state = state_of(&sample::flying(), now);
    let shown = |key: &str| {
        let entry = catalog::entry(key).unwrap();
        shown_in(Lang::De, entry, &state.read(entry, now).unwrap())
    };
    assert_eq!(shown("quantum_ankunft"), "1:35 min");
    assert_eq!(shown("quantum_strecke"), "12.500 km");
    assert_eq!(shown("ping"), "38,5 ms");
    assert_eq!(shown("paketverlust"), "0,4 %");
    assert_eq!(shown("fps"), "61 FPS");
    assert_eq!(shown("vram"), "7.800 MB");
    assert_eq!(shown("netz_empfang"), "480 kbit/s");
}

/// An actor frame as the game sends it: the revision of the tracked contract, with details only when they changed.
fn contract_frame(revision: i64, title: Option<&str>) -> Vec<u8> {
    let mut contract = Writer::new().int(1, revision);
    if let Some(title) = title {
        contract = contract.message(2, Writer::new().text(2, title).text(3, "Covalex"));
    }
    Writer::new().message(6, Writer::new().message(2, Writer::new().message(7, contract))).finish()
}

fn title_of(state: &State, now: Instant) -> Option<Reading> {
    state.read_key("auftrag", now)
}

#[test]
fn the_tracked_contract_stays_while_the_game_sends_only_its_revision() {
    let now = Instant::now();
    let mut state = State::default();
    assert!(state.take(&contract_frame(1, Some("Cargo run")), now));
    assert!(state.take(&contract_frame(1, None), now));
    assert_eq!(title_of(&state, now), Some(Reading::Text("Cargo run".into())));
    assert_eq!(state.read_key("auftrag_geber", now), Some(Reading::Text("Covalex".into())));
    // New details replace the old ones.
    assert!(state.take(&contract_frame(2, Some("Bounty")), now));
    assert!(state.take(&contract_frame(2, None), now));
    assert_eq!(title_of(&state, now), Some(Reading::Text("Bounty".into())));
    // Another revision without details: the game dropped or changed it, the old text must not stay.
    assert!(state.take(&contract_frame(3, None), now));
    assert_eq!(title_of(&state, now), None);
    // Details again, then no contract at all.
    assert!(state.take(&contract_frame(4, Some("Haul")), now));
    let no_contract = Writer::new().message(6, Writer::new().message(2, Writer::new().int(1, 0))).finish();
    assert!(state.take(&no_contract, now));
    assert_eq!(title_of(&state, now), None);
    // The memory follows the freshness of the group: a stale frame shows no contract.
    assert!(state.take(&contract_frame(5, Some("Haul")), now));
    assert_eq!(title_of(&state, now + FRESH + Duration::from_millis(1)), None);
}

/// The game leaves placeholders in the texts of the contract: every display reads them without, and a text that
/// is only a placeholder counts as not sent.
#[test]
fn the_contract_texts_are_read_without_unfilled_placeholders() {
    let now = Instant::now();
    let details = Writer::new()
        .text(2, "Wellen %ls abwehren")
        .text(3, "~mission(Contractor)")
        .message(4, Writer::new().text(1, "Besiegte Wellen: %ls"));
    let contract = Writer::new().int(1, 1).message(2, details);
    let frame = Writer::new().message(6, Writer::new().message(2, Writer::new().message(7, contract))).finish();
    let mut state = State::default();
    assert!(state.take(&frame, now));
    let text = |key: &str| state.read_key(key, now);
    assert_eq!(text("auftrag_ziel"), Some(Reading::Text("Besiegte Wellen".into())));
    assert_eq!(text("auftrag"), Some(Reading::Text("Wellen abwehren".into())));
    assert_eq!(text("auftrag_geber"), None, "nothing is left of it");
}

#[test]
fn the_shard_is_the_name_where_the_game_sends_one_else_the_id() {
    let now = Instant::now();
    let frame = |debug: Writer| Writer::new().message(9, Writer::new().message(5, debug)).finish();
    let mut state = State::default();
    state.take(&frame(Writer::new().text(10, "ptu_use1b_13459838_010")), now);
    assert_eq!(state.read_key("shard", now), Some(Reading::Text("ptu_use1b_13459838_010".into())));
    state.take(&frame(Writer::new().text(10, "ptu_use1b_13459838_010").text(11, "Name")), now);
    assert_eq!(state.read_key("shard", now), Some(Reading::Text("Name".into())));
    assert!(state.has_debug(now));
    assert!(!State::default().has_debug(now));
}

/// The universe time comes from field 9.5.9 (milliseconds since 1970) and stands as date and time of the game, the
/// same in both languages; it is a value to pick, in no preset.
#[test]
fn the_universe_time_is_the_date_and_time_of_the_game() {
    let now = Instant::now();
    let frame = |millis: i64| Writer::new().message(9, Writer::new().message(5, Writer::new().int(9, millis))).finish();
    let mut state = State::default();
    state.take(&frame(32_244_566_100_000), now);
    assert_eq!(state.read_key("universumszeit", now), Some(Reading::Whole(32_244_566_100_000)));
    let entry = catalog::entry("universumszeit").unwrap();
    let shown = |millis: i64| shown_in(Lang::En, entry, &Reading::Whole(millis));
    for lang in [Lang::De, Lang::En] {
        assert_eq!(shown_in(lang, entry, &Reading::Whole(32_244_566_100_000)), "2991-10-15 23:55");
    }
    assert_eq!(shown(0), "1970-01-01 00:00");
    assert_eq!(shown(951_825_600_000), "2000-02-29 12:00", "a leap day");
    assert_eq!(shown(-60_000), "1969-12-31 23:59", "a moment before 1970");
    assert_eq!(catalog::icon_of(entry, None), "calendar-clock");
    assert_eq!(catalog::short_in(Lang::De, entry, &catalog::usual(entry)), "2991-10-15 23:55");
    for preset in Board::default().presets {
        assert!(preset.tiles.iter().all(|tile| tile.entry().is_none_or(|e| e.key != "universumszeit")), "{preset:?}");
    }
}

/// The shard stands as the first line of the overlay writes it, on every tile and key; the reading itself keeps the
/// whole name, which the hint shows.
#[test]
fn the_shard_is_shown_short_and_kept_whole() {
    let entry = catalog::entry("shard").unwrap();
    let whole = Reading::Text("ptu_use1b_13459838_010".into());
    for lang in [Lang::De, Lang::En] {
        assert_eq!(shown_in(lang, entry, &whole), "PTU use1b · 010");
        assert_eq!(catalog::short_in(lang, entry, &whole), "PTU use1b · 010");
    }
    assert_eq!(shown_in(Lang::De, entry, &Reading::Text("pub_euw1b_12881860_420".into())), "euw1b · 420");
    assert_eq!(catalog::whole_text(entry, &whole).as_deref(), Some("ptu_use1b_13459838_010"));
    // A name of the game without parts stays as it is and needs no hint.
    let name = Reading::Text("Name".into());
    assert_eq!(shown_in(Lang::De, entry, &name), "Name");
    assert_eq!(catalog::whole_text(entry, &name), None);
    // Another value of text is not cut.
    let place = catalog::entry("ort").unwrap();
    let text = Reading::Text("pub_euw1b_1_2".into());
    assert_eq!(shown_in(Lang::De, place, &text), "pub_euw1b_1_2");
    assert_eq!(catalog::whole_text(place, &text), None);
}

#[test]
fn the_port_is_a_number_the_game_accepts() {
    for (value, wanted) in [("2942", Some(2942)), (" 4000 ", Some(4000)), ("1024", Some(1024)), ("65535", Some(65535))]
    {
        assert_eq!(port_in(Some(value)), wanted, "{value}");
    }
    for value in ["1023", "0", "65536", "-1", "abc", ""] {
        assert_eq!(port_in(Some(value)), None, "{value}");
    }
    assert_eq!(port_in(None), None);
}

#[test]
fn the_reader_connects_to_the_port_of_the_offer_and_waits_at_least_a_second_between_tries() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    // The address of the reader is another port; the offer moves it, on this computer only.
    let key = move || Offer { port: Some(port), ..Offer::default() };
    let reader = Reader::spawn(ADDRESS, Box::new(key), || true, || {}, None);
    let until = Instant::now() + Duration::from_secs(2);
    let mut came = false;
    while Instant::now() < until && !came {
        came = listener.accept().is_ok();
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(reader);
    assert!(came, "the offer's port was used");
    // The game locks out a wrong passphrase for one second.
    assert!(RETRY >= Duration::from_secs(1));
}

/// A ship in flight at `height` metres over ground with the vertical speed `vertical` (upwards positive).
fn coming_down(height: f32, vertical: f32, landed: bool) -> Vec<Vec<u8>> {
    let flight = Writer::new()
        .message(1, Writer::new().flag(1, landed))
        .message(3, Writer::new().float(7, height).float(8, vertical));
    let ship = Writer::new().int(4, 1).message(8, flight);
    vec![Writer::new().message(3, Writer::new().message(2, ship)).finish()]
}

#[test]
fn the_landing_aid_works_out_the_time_to_the_ground_from_height_and_sink_speed() {
    use super::catalog::{Landing, entry, landing_lines, row_text, shown, whole_text};
    use super::look::{Tone, gauge};
    use crate::language::{Choice, set_thread_language};
    set_thread_language(Choice::De);
    let now = Instant::now();
    let aid = entry("landehilfe").unwrap();
    let read = |height, vertical, landed| state_of(&coming_down(height, vertical, landed), now).read(aid, now);
    let down = read(96.0, -12.0, false).unwrap();
    assert_eq!(down, Reading::Landing(Landing::Sinking { distance: 96.0, speed: 12.0 }));
    assert_eq!((down.number(), shown(aid, &down).as_str()), (Some(8.0), "8 s"));
    // The height and the speed are written as their own tiles write them.
    let height = shown(entry("radarhoehe").unwrap(), &Reading::Number(96.0));
    let speed = shown(entry("steigrate").unwrap(), &Reading::Number(-12.0));
    let lines = landing_lines(Lang::De, aid, &down).unwrap();
    assert_eq!(lines, ["Boden in 8 s".to_string(), format!("Abstand {height}"), format!("Sinkrate {speed}")]);
    assert_eq!(row_text(aid, &down), Some(format!("{height} · 8 s")));
    assert_eq!(whole_text(aid, &down), Some(lines.join(" · ")));
    for (vertical, what) in [(3.0, "climbing"), (-0.3, "hovering")] {
        let level = read(96.0, vertical, false).unwrap();
        assert_eq!((level.number(), shown(aid, &level).as_str()), (None, "–"), "{what}");
        assert_eq!(row_text(aid, &level), None);
    }
    assert_eq!(read(0.4, 0.0, true), Some(Reading::Landing(Landing::Landed)));
    assert_eq!(shown(aid, &Reading::Landing(Landing::Landed)), "Gelandet");
    assert_eq!(read(f32::MAX, -12.0, false), None, "no ground below");
    assert_eq!(state_of(&sample::on_foot(), now).read(aid, now), None, "no ship");
    let tone = |seconds: f64| {
        let reading = Reading::Landing(Landing::Sinking { distance: seconds * 10.0, speed: 10.0 });
        gauge(aid, &reading, &Limits::default()).unwrap().tone()
    };
    assert_eq!([tone(4.9), tone(5.0), tone(9.9), tone(10.0)], [Tone::Red, Tone::Yellow, Tone::Yellow, Tone::Accent]);
}

#[test]
fn a_tile_appears_when_the_player_chose() {
    use super::board::{Tile, When, stands};
    let now = Instant::now();
    let limits = Limits::default();
    let down = state_of(&coming_down(40.0, -10.0, false), now);
    let high = state_of(&coming_down(400.0, -10.0, false), now);
    let level = state_of(&coming_down(40.0, 2.0, false), now);
    let landed = state_of(&coming_down(0.0, -10.0, true), now);
    let tile = |key: &str, when| Tile { when, ..Tile::new(key) };
    let sinking = tile("radarhoehe", When::Sinking);
    assert!(stands(&sinking, &down, now, &limits, true));
    assert!(!stands(&sinking, &level, now, &limits, true));
    assert!(!stands(&sinking, &landed, now, &limits, true));
    let warning = tile("landehilfe", When::Warning);
    assert!(stands(&warning, &down, now, &limits, true), "4 seconds to the ground");
    assert!(!stands(&warning, &high, now, &limits, true), "40 seconds");
    let health = tile("gesundheit", When::Warning);
    assert!(stands(&health, &state_of(&sample::on_foot_with(20.0, 80.0, 80.0), now), now, &limits, true));
    assert!(!stands(&health, &state_of(&sample::on_foot_with(100.0, 80.0, 80.0), now), now, &limits, true));
    // Without a value the switch of the empty tiles still decides for a tile that always stands.
    let always = tile("gesundheit", When::Always);
    assert!(!stands(&always, &down, now, &limits, true) && stands(&always, &down, now, &limits, false));
    let offered = |key: &str| When::choices(super::catalog::entry(key).unwrap()).collect::<Vec<_>>();
    assert_eq!(offered("tempo"), [When::Always, When::Sinking], "a speed never warns");
    assert_eq!(offered("landehilfe"), When::ALL);
}

#[test]
fn when_a_tile_appears_is_saved_beside_the_values() {
    use super::board::When;
    let mut board = Board::shipped();
    assert!(!crate::jsonio::dumps(&board.to_value(), None, false).contains("wann"), "as before without a choice");
    board.presets[1].tiles[1].when = When::Sinking;
    let read = Board::of_value(Some(&board.to_value()));
    assert_eq!(read.presets, board.presets);
}

#[test]
fn a_preset_goes_into_a_file_and_comes_back_as_a_new_one() {
    use super::board::{Tile, When};
    use super::preset_file::{EXTENSION, file_name, of_text, to_text};
    use crate::language::{Choice, set_thread_language};
    set_thread_language(Choice::De);
    let mut preset = Preset::shipped(Kind::Flight);
    preset.tiles[1] = Tile { cells: (2, 1), when: When::Sinking, ..Tile::new("landehilfe") };
    let text = to_text(&preset);
    for private in ["overlay", "art", "Xharig", "C:"] {
        assert!(!text.contains(private), "{private} in {text}");
    }
    let opened = of_text(&text).unwrap();
    assert!(opened.skipped.is_empty(), "{:?}", opened.skipped);
    assert_eq!((opened.preset.kind, opened.preset.name.clone()), (Kind::Own, preset.title()));
    assert_eq!(opened.preset.tiles, preset.tiles);
    let mut board = Board::shipped();
    let before = board.presets.clone();
    assert_eq!(board.add(opened.preset.clone()), Some(3));
    assert_eq!(board.presets[..3], before[..], "nothing there is replaced");
    while board.presets.len() < MOST {
        board.add(opened.preset.clone());
    }
    assert_eq!(board.add(opened.preset), None);
    preset.name = "Anflug: tief / schnell".into();
    assert_eq!(file_name(&preset), format!("anflug-tief-schnell.{EXTENSION}"));
    preset.name = "..//".into();
    assert_eq!(file_name(&preset), format!("preset.{EXTENSION}"));
}

#[test]
fn a_file_of_someone_else_is_read_with_care() {
    use super::board::When;
    use super::preset_file::{MOST_BYTES, MOST_NAME, Refused, of_text, open};
    let long = "a".repeat(200);
    let text = format!(
        r#"{{"versekit_preset": 1, "name": "An\u202eflug\n{long}", "werte": ["tempo:9x9", "warpkern", 7, "tempo",
            "radarhoehe"], "wann": {{"tempo": "warnung", "radarhoehe": "montags", "warpkern": "immer"}}}}"#
    );
    let opened = of_text(&text).unwrap();
    assert_eq!(opened.preset.name.chars().count(), MOST_NAME);
    assert!(opened.preset.name.starts_with("Anflugaaa"), "{}", opened.preset.name);
    let keys: Vec<&str> = opened.preset.tiles.iter().map(|t| t.key.as_str()).collect();
    assert_eq!(keys, ["tempo", "radarhoehe"]);
    assert!(opened.preset.tiles.iter().all(|t| t.when == When::Always));
    assert_eq!(opened.skipped, ["tempo:9x9", "warpkern", "?", "warnung", "montags"]);
    assert_eq!(of_text(r#"{"versekit_preset": 2, "werte": []}"#), Err(Refused::Newer));
    for wrong in ["", "[]", "{}", r#"{"versekit_preset": 1}"#, r#"{"versekit_preset": "1", "werte": []}"#, "null"] {
        assert_eq!(of_text(wrong), Err(Refused::NotAPreset), "{wrong}");
    }
    assert_eq!(of_text(&"[".repeat(60_000)), Err(Refused::NotAPreset), "deeply nested");
    let folder = crate::testdir::Dir::new("preset-datei");
    let big = folder.path().join("big.json");
    std::fs::write(&big, vec![b' '; MOST_BYTES as usize + 1]).unwrap();
    assert_eq!(open(&big), Err(Refused::TooLarge));
    std::fs::write(&big, [0xff, 0xfe, 0x00]).unwrap();
    assert_eq!(open(&big), Err(Refused::NotAPreset));
    assert_eq!(open(&folder.path().join("none.json")), Err(Refused::Unreadable));
}
