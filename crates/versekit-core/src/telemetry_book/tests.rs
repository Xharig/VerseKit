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

//! The values and lines of these tests are made up; the line of the log has the shape of a real one.

use std::time::Instant;

use super::causes::{self, Destroyed, Killer};
use super::profit;
use super::record::{Recorder, Sample};
use super::service::{self, Step};
use super::ships;
use super::*;
use crate::finance::{Booking, Entry};
use crate::telemetry::wire::Writer;
use crate::telemetry::{Link, State};

fn on_foot(balance: i64) -> Sample {
    Sample { balance: Some(balance), ..Sample::default() }
}

fn in_ship(balance: i64, class: &str, landed: bool, speed: f64) -> Sample {
    Sample {
        balance: Some(balance),
        class: Some(class.to_string()),
        seated: true,
        landed: Some(landed),
        speed: Some(speed),
        health: Some(0.9),
        shields: Some(1.0),
        ..Sample::default()
    }
}

fn recorder() -> Recorder {
    let mut r = Recorder::new(Book::default());
    r.begin(1000);
    r
}

fn booking(time: i64, kind: Booking, amount: f64) -> Entry {
    Entry {
        time,
        kind,
        amount,
        balance: 0.0,
        quantity: 0,
        what: None,
        place: None,
        requested: false,
        approx: false,
        real: false,
        expected: None,
    }
}

#[test]
fn a_change_of_the_balance_is_written_with_its_time_and_the_first_reading_is_none() {
    let mut r = recorder();
    r.observe(&on_foot(5_000), 1001);
    assert!(r.book.changes.is_empty(), "the first reading is no change");
    r.observe(&on_foot(5_000), 1002);
    r.observe(&on_foot(4_000), 1003);
    r.observe(&on_foot(4_000), 1004);
    assert_eq!(r.book.changes, vec![Change { at: 1003, from: 5_000, to: 4_000, session: 1000, gap: false }]);
    assert_eq!(r.book.changes[0].delta(), -1_000);
    let session = &r.book.sessions[0];
    assert_eq!((session.balance_start, session.balance_end), (Some(5_000), Some(4_000)));
    assert_eq!(session.active_seconds(), 3);
}

#[test]
fn a_balance_of_zero_is_no_reading_and_starts_no_change() {
    let mut r = recorder();
    r.observe(&Sample { balance: None, ..Sample::default() }, 1001);
    r.observe(&on_foot(7_000), 1002);
    assert!(r.book.changes.is_empty());
    assert_eq!(r.book.sessions[0].balance_start, Some(7_000));
    let flagged = Sample::of(&state_with(0, "", false, false, 0.0, 0), Instant::now());
    assert_eq!(flagged.balance, None, "the stream sends 0 outside the game");
}

#[test]
fn a_balance_that_differs_from_the_end_of_the_last_session_is_a_gap_change() {
    let mut r = recorder();
    r.observe(&on_foot(5_000), 1001);
    r.end();
    r.begin(2000);
    r.observe(&on_foot(5_000), 2001);
    assert!(r.book.changes.is_empty(), "the same balance as before is no change");
    r.end();
    r.begin(3000);
    r.observe(&on_foot(9_000), 3001);
    assert_eq!(r.book.changes, vec![Change { at: 3001, from: 5_000, to: 9_000, session: 3000, gap: true }]);
}

#[test]
fn the_time_in_the_game_counts_only_where_a_balance_was_read() {
    let mut r = recorder();
    for at in 1001..=1010 {
        r.observe(&on_foot(100), at);
    }
    for at in 1011..=1030 {
        r.observe(&Sample::default(), at);
    }
    for at in 1031..=1040 {
        r.observe(&on_foot(100), at);
    }
    let session = &r.book.sessions[0];
    assert_eq!(session.active, vec![(1001, 1010), (1031, 1040)]);
    assert_eq!(r.book.active_seconds(1005, 1035), 5 + 4);
}

#[test]
fn flight_time_starts_landings_and_top_speed_count_per_ship_with_the_landing_settled() {
    let mut r = recorder();
    let class = "ANVL_Lightning_F8C";
    for at in 1001..=1010 {
        r.observe(&in_ship(100, class, true, 0.0), at);
    }
    // A bounce of two looks does not count as a start.
    r.observe(&in_ship(100, class, false, 3.0), 1011);
    r.observe(&in_ship(100, class, false, 3.0), 1012);
    r.observe(&in_ship(100, class, true, 0.0), 1013);
    for at in 1014..=1030 {
        r.observe(&in_ship(100, class, false, 120.0 + (at - 1013) as f64), at);
    }
    for at in 1031..=1040 {
        r.observe(&in_ship(100, class, true, 1.0), at);
    }
    let ship = r.book.ship(class).expect("the ship");
    assert_eq!((ship.starts, ship.landings, ship.boardings), (1, 1, 1));
    assert_eq!(ship.top_speed, 137.0);
    assert_eq!(ship.seated, 40);
    assert_eq!(ship.flying, 17, "flying from the settled start (1016) to the settled landing (1033)");
    assert_eq!(ship.last, 1040);
    assert_eq!(r.book.current_class(1050), Some(class));
    assert_eq!(r.book.current_class(1040 + CURRENT_FRESH + 1), None, "an old sighting is no current ship");
}

#[test]
fn leaving_the_ship_clears_the_current_ship_and_a_new_boarding_counts() {
    let mut r = recorder();
    r.observe(&in_ship(100, "MISC_Prospector", true, 0.0), 1001);
    r.observe(&on_foot(100), 1002);
    assert_eq!(r.book.current, None);
    r.observe(&in_ship(100, "MISC_Prospector", true, 0.0), 1003);
    assert_eq!(r.book.ship("MISC_Prospector").map(|s| s.boardings), Some(2));
}

#[test]
fn a_death_takes_the_ship_and_its_state_of_the_last_look_and_none_on_foot() {
    let mut r = recorder();
    let mut flying = in_ship(100, "ANVL_Lightning_F8C", false, 200.0);
    flying.deaths = Some(0);
    r.observe(&flying, 1001);
    flying.health = Some(0.12);
    r.observe(&flying, 1002);
    let mut dead = on_foot(100);
    dead.deaths = Some(1);
    r.observe(&dead, 1003);
    assert_eq!(r.book.deaths.len(), 1);
    let death = &r.book.deaths[0];
    assert_eq!(
        (death.at, death.ship.as_deref(), death.health, death.session),
        (1003, Some("ANVL_Lightning_F8C"), Some(0.12), 1000)
    );
    assert_eq!(death.cause, None);
    // Dying again on foot, a minute later: no ship.
    dead.deaths = Some(2);
    r.observe(&dead, 1100);
    assert_eq!(r.book.deaths[1].ship, None);
    // The same count again adds nothing.
    r.observe(&dead, 1101);
    assert_eq!(r.book.deaths.len(), 2);
}

#[test]
fn deaths_that_stood_in_the_count_at_the_first_look_are_not_new() {
    let mut r = recorder();
    let mut first = on_foot(100);
    first.deaths = Some(3);
    r.observe(&first, 1001);
    assert!(r.book.deaths.is_empty());
}

#[test]
fn the_book_survives_the_file_with_everything_it_holds() {
    let dir = crate::testdir::Dir::new("telemetriebuch");
    let host = crate::paths::Host::new(
        crate::pypath::Flavor::native(),
        &[(crate::envvars::ENV_HOME, dir.path().to_str().expect("path"))],
        "/",
    );
    let paths = Paths::new(host);
    assert!(load(&paths).is_empty());
    let mut book = sample::book(1_800_000_000);
    book.current = Some(Current { class: "MISC_Prospector".into(), seen: 1_800_000_000 });
    assert!(save(&paths, &book));
    assert_eq!(load(&paths), book);
    let broken = Value::Object(vec![("konto".into(), Value::Array(vec![Value::Array(vec![Value::int(1)])]))]);
    let Value::Object(map) = broken else { unreachable!() };
    assert!(Book::from_map(&map).changes.is_empty(), "a broken entry is left out");
}

#[test]
fn the_book_keeps_only_the_newest_entries_beyond_the_limit() {
    let mut book = Book::default();
    for at in 0..(MAX_CHANGES as i64 + 5) {
        book.changes.push(Change { at, from: 1, to: 2, session: 0, gap: false });
    }
    book.trim();
    assert_eq!(book.changes.len(), MAX_CHANGES);
    assert_eq!(book.changes[0].at, 5);
}

#[test]
fn ships_of_the_hangar_and_classes_of_the_game_meet_only_when_the_words_are_the_same() {
    assert!(ships::is_same("ANVL_Lightning_F8C", "F8C Lightning"));
    assert!(ships::is_same("MISC_Prospector", "Prospector"));
    assert!(ships::is_same("ARGO_MOLE", "MOLE"));
    assert!(ships::is_same("DRAK_Cutlass_Black", "cutlass black"));
    assert!(ships::is_same("ANVL_Hornet_F7C_Mk2", "F7C Hornet Mk II"));
    assert!(ships::is_same("ANVL_Hornet_F7CM_Mk2", "F7C-M Hornet Mk2"));
    assert!(
        !ships::is_same("ANVL_Hornet_F7CM_Mk2", "F7C-M Super Hornet Mk II"),
        "a different word is a different ship"
    );
    assert!(!ships::is_same("MISC_Prospector", "Prospector Mk2"));
    assert!(!ships::is_same("MISC_Prospector", ""));
    assert_eq!(ships::classes_of("Prospector", ["MISC_Prospector", "ARGO_MOLE"]), vec!["MISC_Prospector"]);
}

#[test]
fn the_hangar_ship_was_last_flown_when_its_class_was_last_sat_in() {
    let book = sample::book(1_800_000_000);
    assert_eq!(book.last_flown("Prospector"), Some(1_800_000_000 - 7000));
    assert_eq!(book.last_flown("Cutlass Black"), Some(1_800_000_000 - 3 * 86_400));
    assert_eq!(book.last_flown("Carrack"), None);
}

/// The line the game wrote when the Lightning of the player was destroyed by a collision.
const DESTROYED: &str = "<2026-11-24T17:00:20.689Z> [Notice] <Vehicle Destroyed> Vehicle 'ANVL_Lightning_F8C_878401390805' [878401390805] class 'ANVL_Lightning_F8C' (owner player [871428337387], driver [0]) destroyed: reason [Collision] level [0] -> [2] flags [4066] killer 'Xharig' [871428337387] authority [0] [Team_CGP4][Vehicle]";

#[test]
fn the_destruction_of_a_ship_is_read_from_the_line_of_the_log() {
    let found = causes::destroyed_in(DESTROYED).expect("a destruction");
    assert_eq!(found.class, "ANVL_Lightning_F8C");
    assert_eq!(found.reason, "Collision");
    assert_eq!(found.at, crate::logtime::seconds("2026-11-24T17:00:20").unwrap());
    let ai = DESTROYED.replace("owner player [871428337387]", "owner player [0]");
    assert_eq!(causes::destroyed_in(&ai), None, "a ship nobody owns is no ship of the player");
    assert_eq!(causes::destroyed_in("<2026-11-24T17:00:20.689Z> [Notice] <Vehicle Control Flow> x"), None);
    assert_eq!(causes::destroyed_all(&format!("{DESTROYED}\nnoise\n{DESTROYED}\n")).len(), 2);
}

/// The line of [`DESTROYED`] with another reason and killer; the names are made up.
fn destroyed_by(reason: &str, killer: &str, id: &str) -> Option<Killer> {
    let line = DESTROYED
        .replace("reason [Collision]", &format!("reason [{reason}]"))
        .replace("killer 'Xharig' [871428337387]", &format!("killer '{killer}' [{id}]"));
    causes::destroyed_in(&line).expect("a destruction").killer
}

#[test]
fn the_killer_is_another_player_a_group_of_the_game_or_another_ship_and_else_nobody() {
    assert_eq!(destroyed_by("Combat", "Moon_Raider-7", "555000111222"), Some(Killer::Player("Moon_Raider-7".into())));
    for (name, group) in [
        ("PU_Human-NineTails-Pilot-Male-Light_01_923456789012", "ninetails"),
        ("PU_Pilots-Human-Criminal-Pilot_Light_923456789012", "kriminelle"),
        ("PU_Pilots-Vanduul-Pilot_Light_923456789012", "vanduul"),
        ("PU_Human_Enemy_GroundCombat_NPC_Headhunters_Pilot_923456789012", "headhunters"),
        ("AIModule_Unmanned_PU_PDC_CRIM_923456789012", "pdc"),
        ("AIModule_Unmanned_PU_SecurityNetwork_OrbitalSentry_923456789012", "sicherheitsnetz"),
        ("AEGS_Retaliator_PU_AI_CRIM_923456789012", "kriminelle"),
    ] {
        assert_eq!(destroyed_by("Combat", name, "923456789012"), Some(Killer::Npc(group.into())), "{name}");
    }
    assert_eq!(
        destroyed_by("Combat", "PU_Pilots-Human-Unheard-Of_923456789012", "923456789012"),
        None,
        "an unknown group is left out"
    );
    assert_eq!(
        destroyed_by("Collision", "AEGS_Tiburon_932957187058", "932957187058"),
        Some(Killer::Ship("AEGS_Tiburon".into()))
    );
    // Nobody: none, the owner himself, the ship itself.
    assert_eq!(destroyed_by("Collision", "none", "0"), None);
    assert_eq!(destroyed_by("Combat", "none", "883327936433"), None);
    assert_eq!(destroyed_by("Collision", "Xharig", "871428337387"), None, "the owner crashed it");
    assert_eq!(
        destroyed_by("SelfDestruct", "ANVL_Lightning_F8C_878401390805", "878401390805"),
        None,
        "the ship itself"
    );
}

#[test]
fn the_killer_goes_to_the_death_and_survives_the_file() {
    let line = DESTROYED.replace("killer 'Xharig' [871428337387]", "killer 'Moon_Raider-7' [555000111222]");
    let found = causes::destroyed_all(&line);
    let at = found[0].at;
    let mut book = Book::default();
    book.deaths.push(Death {
        at: at + 2,
        ship: Some("ANVL_Lightning_F8C".into()),
        health: None,
        shields: None,
        cause: None,
        killer: None,
        checked: false,
        session: 0,
    });
    let destroyed = causes::cause_of(&book.deaths[0], &found).expect("its destruction").clone();
    book.deaths[0].cause = Some(destroyed.reason);
    book.deaths[0].killer = destroyed.killer;
    assert_eq!(book.deaths[0].killer, Some(Killer::Player("Moon_Raider-7".into())));
    let back = Book::from_map(&book.to_map());
    assert_eq!(back.deaths, book.deaths, "kind and name are kept");
    // The look into the logs files cause and killer with the death.
    let dir = crate::testdir::Dir::new("telemetriebuch-verursacher");
    let (home, game) = (dir.path().join("home"), dir.path().join("LIVE"));
    std::fs::create_dir_all(&home).expect("home");
    std::fs::create_dir_all(&game).expect("game");
    std::fs::write(game.join("Game.log"), format!("{line}\n")).expect("log");
    let host = crate::paths::Host::new(
        crate::pypath::Flavor::native(),
        &[
            (crate::envvars::ENV_HOME, home.to_str().expect("path")),
            (crate::paths::ENV_INSTALL_DIR, game.to_str().expect("path")),
        ],
        "/",
    );
    let paths = Paths::new(host);
    let mut open = book.clone();
    open.deaths[0].cause = None;
    open.deaths[0].killer = None;
    assert!(causes::resolve(&mut open, &paths, at + 100, true), "the log was looked at");
    assert_eq!(open.deaths[0].cause.as_deref(), Some("Collision"));
    assert_eq!(open.deaths[0].killer, Some(Killer::Player("Moon_Raider-7".into())), "resolve files the killer");
    assert_eq!(Killer::of_stored("unbekannt", "x"), None);
    assert_eq!(Killer::of_stored("npc", ""), None);
}

#[test]
fn the_cause_of_a_death_is_the_destruction_of_its_own_class_close_in_time() {
    let at = crate::logtime::seconds("2026-11-24T17:00:20").unwrap();
    let death = |class: Option<&str>, shift: i64| Death {
        at: at + shift,
        ship: class.map(str::to_string),
        health: None,
        shields: None,
        cause: None,
        killer: None,
        checked: false,
        session: 0,
    };
    let found = vec![
        Destroyed { at, class: "ANVL_Lightning_F8C".into(), reason: "Collision".into(), killer: None },
        Destroyed { at: at + 5, class: "MISC_Prospector".into(), reason: "Combat".into(), killer: None },
    ];
    assert_eq!(
        causes::cause_of(&death(Some("ANVL_Lightning_F8C"), 1), &found).map(|d| d.reason.as_str()),
        Some("Collision")
    );
    assert_eq!(causes::cause_of(&death(Some("MISC_Prospector"), 1), &found).map(|d| d.reason.as_str()), Some("Combat"));
    assert_eq!(causes::cause_of(&death(Some("ANVL_Lightning_F8C"), 61), &found), None, "too far in time");
    assert_eq!(causes::cause_of(&death(None, 1), &found), None, "a death on foot has no ship line");
    assert_eq!(causes::cause_of(&death(Some("RSI_Polaris"), 1), &found), None, "another class");
}

#[test]
fn a_change_gets_the_booking_with_the_same_amount_close_in_time_once() {
    let changes = vec![
        Change { at: 100, from: 0, to: 5_000, session: 0, gap: false },
        Change { at: 110, from: 5_000, to: 10_000, session: 0, gap: false },
        Change { at: 500, from: 10_000, to: 9_000, session: 0, gap: false },
        Change { at: 900, from: 9_000, to: 12_000, session: 0, gap: true },
    ];
    let bookings = vec![
        booking(95, Booking::GoodsSold, 5_000.0),
        booking(500, Booking::ItemBought, -1_000.0),
        booking(100, Booking::Check, 5_000.0),
    ];
    let reasons = profit::explain(&changes, &bookings);
    assert_eq!(
        reasons,
        vec![Some(0), None, Some(1), None],
        "one booking explains one change; a check and a gap explain none"
    );
}

/// A ship brought out at the fleet terminal, as LIVE 4.10 and PTU 5.0 write it (ids made up, no handle).
const SPAWNING: &str = "<2026-11-29T02:45:40.076Z> [Notice] <CEntityComponentShipListProvider::SetVehicleSpawningInformations> SetVehicleSpawningInformations - VehicleEntityId: [900000000001], LandingArea: Pilot's";
const SPAWNED: &str = "<2026-11-29T02:45:41.500Z> [Notice] <CEntityComponentShipListProvider::SetVehicleSpawnedInformations> SetVehicleSpawnedInformations - VehicleEntityId: [900000000001], LandingATCId: [900000000777], LandingArea: Pilot's";
/// A later line that names the entity: the class stands before its id.
const NAMED: &str = "<2026-11-29T02:46:10.000Z> [Notice] <Vehicle Control Flow> CVehicleMovementBase::ClearDriver: Local client node [100000000002] releasing control token for 'RSI_Perseus_900000000001' [900000000001] [Team_CGP4][Vehicle]";
/// Another entity whose id begins like the one of the ship.
const OTHER: &str = "<2026-11-29T02:45:50.000Z> [Notice] <CEntity::OnOwnerRemoved - entity attachment> Force detaching ENTITY ATTACHMENT name = UnattendedVehicleMarker_9000000000012 [Team_EntitySystemTech]";

#[test]
fn a_ship_brought_out_is_read_with_the_class_a_later_piece_of_the_log_names() {
    let mut reader = spawns::Reader::default();
    reader.feed(&format!("{SPAWNING}\n{SPAWNED}\n{OTHER}"));
    reader.feed(NAMED);
    let at = crate::logtime::seconds(crate::logtime::time_of(SPAWNING)).expect("time");
    assert_eq!(
        reader.done(),
        vec![spawns::Spawn { at, class: Some("RSI_Perseus".into()) }],
        "one ship, the second line is the same"
    );
    // A ship no line names keeps no class; a log without the line brings nothing out.
    assert_eq!(spawns::spawns_in(SPAWNING), vec![spawns::Spawn { at, class: None }]);
    assert!(spawns::spawns_in(&format!("{SPAWNED}\n{NAMED}")).is_empty());
}

#[test]
fn a_change_downwards_without_a_booking_close_to_a_ship_brought_out_is_probably_that_ship_once() {
    let spawn = 10_000;
    let change = |at: i64, delta: i64, gap: bool| Change { at, from: 200_000, to: 200_000 + delta, session: 0, gap };
    let changes = vec![
        change(spawn - 20, -90_660, false),
        change(spawn - 10, -43_352, false),
        change(spawn - 5, 5_000, false),
        change(spawn + 10, -1_000, true),
        change(spawn - spawns::BEFORE - 1, -2_000, false),
        change(spawn + spawns::AFTER + 1, -3_000, false),
    ];
    let spawns = vec![spawns::Spawn { at: spawn, class: Some("RSI_Perseus".into()) }];
    let none: Vec<Option<usize>> = vec![None; changes.len()];
    assert_eq!(
        spawns::explain(&changes, &none, &spawns),
        vec![None, Some(0), None, None, None, None],
        "the closest change downwards, once; nothing upwards, in a gap or outside the window"
    );
    // A change a booking explains keeps its booking: the ship explains the next one.
    let mut booked = none.clone();
    booked[1] = Some(0);
    assert_eq!(spawns::explain(&changes, &booked, &spawns), vec![Some(0), None, None, None, None, None]);
    let now = spawn + 100;
    assert_eq!(
        spawns::open(&changes, &booked, now),
        vec![spawn - 20, spawn - spawns::BEFORE - 1, spawn + spawns::AFTER + 1]
    );
    assert!(spawns::open(&changes[2..4], &none[2..4], now).is_empty(), "upwards and in a gap nothing is open");
    assert!(spawns::open(&changes, &none, spawn + spawns::LOOK_BACK + spawns::BEFORE + 10).is_empty(), "too old");
    // A log is read only where it was written while an open change happened.
    assert!(spawns::worth_reading(spawn - 3600, spawn, &[spawn - 20]));
    assert!(spawns::worth_reading(spawn, spawn + 3600, &[spawn - spawns::AFTER]), "just before the log began");
    assert!(spawns::worth_reading(spawn - 3600, spawn, &[spawn + spawns::BEFORE]), "the ship came in the next log");
    assert!(!spawns::worth_reading(spawn, spawn + 3600, &[spawn - spawns::AFTER - 1]));
    assert!(!spawns::worth_reading(spawn - 3600, spawn, &[spawn + spawns::BEFORE + 1]));
}

/// The day the window is measured on (LIVE 4.10, 29.11.2026), in seconds from the first change at 12:20:12 UTC:
/// every change of the balance of the telemetry and every ship brought out in the log, the amounts as they were.
#[test]
fn on_the_measured_day_the_money_that_went_seconds_before_a_ship_came_is_that_ship_and_the_rest_stays_open() {
    let change = |at: i64, delta: i64| Change { at, from: 1_000_000, to: 1_000_000 + delta, session: 0, gap: false };
    let changes = vec![
        change(0, -43_352),      // 12:20:12, the Andromeda the player names
        change(1417, -27_232),   // 12:43:49
        change(4519, -52_520),   // 13:35:31
        change(9653, -14_526),   // 15:01:05
        change(11_715, -665),    // 15:35:27
        change(12_863, -14_526), // 15:54:35
        change(17_848, -14_526), // 17:17:40
    ];
    let ship = |at: i64, class: &str| spawns::Spawn { at, class: Some(class.to_string()) };
    let found = vec![
        ship(-521, "ANVL_Lightning_F8C"),
        ship(5, "RSI_Constellation_Andromeda_GS"),
        ship(1936, "ORIG_m80"),
        ship(3748, "MRAI_Pulse"),
        ship(4726, "RSI_Apollo_Medivac"),
        ship(7753, "RSI_Ursa_Medivac"),
        ship(9656, "ESPR_Talon"),
        ship(11_513, "RSI_Ursa_Medivac"),
        ship(11_716, "MRAI_Pulse"),
        ship(12_870, "ESPR_Talon"),
        ship(17_860, "ESPR_Talon"),
        ship(23_199, "ARGO_MOLE"),
    ];
    let reasons = spawns::explain(&changes, &vec![None; changes.len()], &found);
    let named: Vec<Option<&str>> = reasons.iter().map(|r| r.and_then(|k| found[k].class.as_deref())).collect();
    assert_eq!(
        named,
        vec![
            Some("RSI_Constellation_Andromeda_GS"),
            None, // 8.7 minutes before the M80
            None, // 3.5 minutes before the Apollo
            Some("ESPR_Talon"),
            Some("MRAI_Pulse"),
            Some("ESPR_Talon"),
            Some("ESPR_Talon"),
        ]
    );
}

#[test]
fn the_profit_counts_per_stretch_and_session_and_the_hour_needs_enough_play_time() {
    let mut book = Book::default();
    book.sessions.push(Session {
        start: 0,
        end: 7200,
        balance_start: Some(0),
        balance_end: Some(0),
        active: vec![(0, 3600)],
    });
    book.changes = vec![
        Change { at: 10, from: 0, to: 3_000, session: 0, gap: false },
        Change { at: 20, from: 3_000, to: 2_000, session: 0, gap: false },
        Change { at: 30, from: 2_000, to: 2_500, session: 0, gap: false },
        Change { at: 9_000, from: 2_500, to: 99_000, session: 0, gap: false },
    ];
    let all = profit::profit(&book, 0, 8_000);
    assert_eq!((all.income, all.spent, all.net()), (3_500, 1_000, 2_500));
    assert_eq!(all.active, 3600);
    assert_eq!(all.per_hour(), Some(2_500.0));
    let short = profit::profit(&book, 0, 100);
    assert_eq!(short.per_hour(), None, "100 seconds of play are too few for an hour");
    let none = profit::profit(&book, 7_000, 8_000);
    assert_eq!(none.per_hour(), None, "no play time in the stretch");
    let sessions = profit::per_session(&book);
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].2.net(), 2_500 + 96_500);
    book.changes.push(Change { at: 40, from: 0, to: 1_000_000, session: 0, gap: true });
    assert_eq!(profit::profit(&book, 0, 8_000).net(), 2_500, "a change while nothing was read is no profit");
}

fn state_with(balance: i64, class: &str, seated: bool, landed: bool, speed: f32, deaths: usize) -> State {
    let mut actor = Writer::new().int(1, if seated { 3 } else { 1 });
    if balance != 0 {
        actor = actor.int(4, balance);
    }
    let mut message = Writer::new().message(6, Writer::new().message(2, actor));
    if !class.is_empty() {
        let instruments = Writer::new().float(1, speed);
        let flight = Writer::new().message(1, Writer::new().flag(1, landed)).message(3, instruments);
        let vehicle = Writer::new().text(2, class).message(8, flight).float(11, 0.5);
        message = message.message(3, Writer::new().message(2, vehicle));
    }
    if deaths > 0 {
        let mut events = Writer::new();
        for _ in 0..deaths {
            events = events.message(1, Writer::new().int(1, 2));
        }
        message = message.message(5, events);
    }
    let mut state = State::default();
    assert!(state.take(&message.finish(), Instant::now()));
    state
}

/// A death in a ship of LIVE 4.10.3, which sends no health: the death keeps its ship and no health, not 0 %.
#[test]
fn a_death_in_a_ship_of_live_has_no_health() {
    let now = Instant::now();
    let read = |messages: Vec<Vec<u8>>| {
        let mut state = State::default();
        for message in messages {
            assert!(state.take(&message, now));
        }
        Sample::of(&state, now)
    };
    let mut flying = read(crate::telemetry::sample::flying_live());
    assert_eq!((flying.class.as_deref(), flying.health), (Some("ANVL_Lightning_F8C"), None));
    assert_eq!(flying.shields, None);
    assert_eq!(read(crate::telemetry::sample::flying()).health.map(|h| (h * 100.0).round()), Some(98.0));
    let mut r = recorder();
    flying.deaths = Some(0);
    r.observe(&flying, 1001);
    let mut dead = on_foot(100);
    dead.deaths = Some(1);
    r.observe(&dead, 1003);
    let death = &r.book.deaths[0];
    assert_eq!((death.ship.as_deref(), death.health), (Some("ANVL_Lightning_F8C"), None));
}

#[test]
fn the_sample_of_a_state_holds_the_values_the_book_needs() {
    let now = Instant::now();
    let state = state_with(12_345, "ANVL_Lightning_F8C", true, false, 250.0, 1);
    let sample = Sample::of(&state, now);
    assert_eq!(sample.balance, Some(12_345));
    assert_eq!(sample.class.as_deref(), Some("ANVL_Lightning_F8C"));
    assert!(sample.seated);
    assert_eq!(sample.landed, Some(false));
    assert_eq!(sample.speed, Some(250.0));
    assert_eq!(sample.health, Some(0.5));
    assert_eq!(sample.deaths, Some(1));
    let foot = Sample::of(&state_with(500, "", false, false, 0.0, 0), now);
    assert_eq!((foot.class, foot.seated, foot.landed), (None, false, None));
}

#[test]
fn a_look_begins_the_session_with_the_first_message_and_ends_it_when_the_stream_stops() {
    let mut r = Recorder::new(Book::default());
    let now = Instant::now();
    let state = state_with(1_000, "", false, false, 0.0, 0);
    assert_eq!(service::step(&mut r, &State::default(), Link::Reading, 10, now), Step::Nothing, "no message yet");
    assert_eq!(service::step(&mut r, &state, Link::Waiting, 10, now), Step::Nothing, "no server: nothing is written");
    assert!(r.book.is_empty());
    assert_eq!(service::step(&mut r, &state, Link::Reading, 11, now), Step::Began);
    assert_eq!(service::step(&mut r, &state, Link::Reading, 12, now), Step::Nothing);
    assert_eq!(service::step(&mut r, &state, Link::Waiting, 13, now), Step::Ended);
    assert_eq!(r.book.sessions.len(), 1);
    assert_eq!((r.book.sessions[0].start, r.book.sessions[0].end), (11, 12));
}
