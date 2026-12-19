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

use super::*;
use crate::shard::{Joins, status_part};
use crate::telemetry::sample;

fn state_of(messages: &[Vec<u8>], now: Instant) -> State {
    let mut state = State::default();
    for message in messages {
        state.take(message, now);
    }
    state
}

fn scan() -> Reading {
    Reading { fps: 44.0, server: Some(12.5), players: Some(Players { shard: 482, server: Some(37) }) }
}

#[test]
fn the_telemetry_gives_frame_rates_ping_and_shard_and_no_players() {
    let now = Instant::now();
    let rates = Rates::of_telemetry(&state_of(&sample::flying(), now), now);
    assert_eq!(rates.fps.map(|(v, o)| (v.round(), o)), Some((61.0, Origin::Telemetry)));
    assert_eq!(rates.server.map(|(v, o)| (v.round(), o)), Some((28.0, Origin::Telemetry)));
    assert!(rates.ping.is_some_and(|ping| (ping - 38.5).abs() < 0.01));
    assert_eq!(rates.shard, Some(("ptu_use1b_13459838_010".to_string(), Origin::Telemetry)));
    assert_eq!(rates.players, None, "the game sends no count of players");
    // LIVE without these values: nothing, not zero.
    let live = Rates::of_telemetry(&state_of(&sample::flying_live(), now), now);
    assert_eq!((live.fps, live.server, live.ping, live.shard), (None, None, None, None));
}

#[test]
fn the_telemetry_comes_first_and_the_scan_fills_only_what_it_lacks() {
    let now = Instant::now();
    let telemetry = Rates::of_telemetry(&state_of(&sample::flying(), now), now);
    let both = telemetry.clone().or(Rates::of_scan(&scan()));
    assert_eq!(both.fps.map(|(_, o)| o), Some(Origin::Telemetry));
    assert_eq!(both.server.map(|(_, o)| o), Some(Origin::Telemetry));
    assert_eq!(both.players.map(|(_, o)| o), Some(Origin::Scan), "the players only from the picture");
    let line = status_part(&Joins::default(), Some(&both), Show::ALL, Lang::De).unwrap();
    assert_eq!(line, "PTU use1b · 010 · FPS 61 · Server-FPS 28,0 · Ping 38 ms · Shard 482 · Server 37");
    // Without the telemetry the scan gives all it read, as before.
    let alone = Rates::default().or(Rates::of_scan(&scan()));
    assert_eq!(alone.fps, Some((44.0, Origin::Scan)));
    assert_eq!(alone.server, Some((12.5, Origin::Scan)));
}

#[test]
fn the_picture_is_read_only_for_a_part_the_telemetry_does_not_send() {
    let now = Instant::now();
    let telemetry = Rates::of_telemetry(&state_of(&sample::flying(), now), now);
    let frame_rates = Show { own: true, server: true, players: false };
    assert!(!telemetry.needs_scan(frame_rates), "the telemetry sends both frame rates");
    assert!(telemetry.needs_scan(Show { players: true, ..Show::default() }), "the players need the picture");
    assert!(Rates::default().needs_scan(frame_rates), "without the telemetry the picture is read");
    assert!(!Rates::default().needs_scan(Show::default()), "nothing switched on reads nothing");
    let only_fps = Rates { fps: Some((60.0, Origin::Telemetry)), ..Rates::default() };
    assert!(only_fps.needs_scan(frame_rates), "a missing server frame rate still needs the picture");
    assert!(!only_fps.needs_scan(Show { own: true, ..Show::default() }));
}

#[test]
fn the_hint_and_the_trail_name_where_each_value_came_from() {
    let now = Instant::now();
    let telemetry = Rates::of_telemetry(&state_of(&sample::flying(), now), now);
    let both = telemetry.or(Rates::of_scan(&scan()));
    let hint = both.hint(Show::ALL, Lang::De).unwrap();
    assert!(hint.contains("FPS 61: aus der Telemetrie"), "{hint}");
    assert!(hint.contains("Shard 482 · Server 37: vom Bildschirm gelesen"), "{hint}");
    assert!(hint.contains("Shard: ptu_use1b_13459838_010: aus der Telemetrie"), "{hint}");
    let en = both.hint(Show::ALL, Lang::En).unwrap();
    assert!(en.contains("FPS 61: from the telemetry"), "{en}");
    assert_eq!(
        both.trail(Show::ALL).as_deref(),
        Some("Infoleiste: FPS Telemetrie · Server-FPS Telemetrie · Ping Telemetrie · Spieler Scan · Shard Telemetrie")
    );
    let scanned = Rates::of_scan(&scan()).trail(Show { own: true, ..Show::default() });
    assert_eq!(scanned.as_deref(), Some("Infoleiste: FPS Scan"));
    assert_eq!(Rates::default().hint(Show::ALL, Lang::De), None);
}

#[test]
fn the_shard_of_the_telemetry_stands_short_in_the_line_and_the_log_fills_in() {
    let mut joins = Joins::default();
    joins.take("<2026-10-30T16:00:00.000Z> <Join PU> shard[pub_euw1b_12881860_420]\n");
    let from_log = status_part(&joins, None, Show::default(), Lang::De);
    assert_eq!(from_log.as_deref(), Some("euw1b · 420"));
    let told = Rates { shard: Some(("ptu_use1b_13459838_010".into(), Origin::Telemetry)), ..Rates::default() };
    assert_eq!(status_part(&joins, Some(&told), Show::default(), Lang::De).as_deref(), Some("PTU use1b · 010"));
}
