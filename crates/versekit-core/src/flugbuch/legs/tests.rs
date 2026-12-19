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

//! The places are made up: 11 and 12 are both Area18, 22 is Levski, 77 is a number nobody learned.

use super::*;
use crate::flugbuch::{Data, Summary};
use crate::jsonio::{Map, Value};
use crate::logtime::seconds;
use crate::mission_log;

fn start() -> i64 {
    seconds("2026-10-01T10:00:00").expect("a stamp")
}

fn place(at: i64, number: &str) -> Event {
    Event { at: start() + at, kind: Kind::Place, data: Data { place: Some(number.to_string()), ..Data::default() } }
}

fn plain(at: i64, kind: Kind) -> Event {
    Event { at: start() + at, kind, data: Data::default() }
}

/// A session of 1800 seconds with these events; they are put in time order.
fn session(mut events: Vec<Event>) -> Session {
    events.sort_by_key(|e| e.at);
    Session { start: start(), end: start() + 1800, account: String::new(), events }
}

fn book(sessions: Vec<Session>) -> Book {
    let mut book = Book::of_sessions(sessions);
    for (number, key) in [("11", "Stanton_Area18"), ("12", "Stanton_Area18"), ("22", "Nyx_Levski")] {
        book.learned.insert(number.to_string(), key.to_string());
    }
    book
}

/// A leg in short: what it is (with the names), from and to in seconds of the session, the jumps and the kinds of
/// its lines.
fn short(leg: &Leg) -> (String, i64, i64, usize, Vec<&'static str>) {
    let name = |stop: &Option<Stop>| stop.as_ref().map_or("?".to_string(), |s| s.name.clone().unwrap_or(s.key.clone()));
    let what = match &leg.stretch {
        Stretch::Opening => "anfang".to_string(),
        Stretch::Stay { at, .. } => format!("bei {}", at.name.clone().unwrap_or(at.key.clone())),
        Stretch::Travel { from, to } => format!("{} > {}", name(from), name(to)),
    };
    let kinds = leg
        .rows
        .iter()
        .map(|row| match &row.item {
            Item::Event(event) => event.kind.stored(),
            Item::Accepted { .. } => "angenommen",
            Item::Ended { .. } => "beendet",
            Item::Find { .. } => "fund",
        })
        .collect();
    (what, leg.from - start(), leg.to - start(), leg.jumps, kinds)
}

fn shorts(book: &Book, session: &Session) -> Vec<(String, i64, i64, usize, Vec<&'static str>)> {
    book.legs(session).iter().map(short).collect()
}

#[test]
fn every_on_the_way_one_after_the_other_is_one_way_that_ends_with_the_arrival() {
    let s = session(vec![
        place(100, "11"),
        place(200, "0"),
        place(250, "0"),
        plain(260, Kind::Jump),
        place(270, "0"),
        plain(280, Kind::Jump),
        place(300, "0"),
        place(400, "22"),
    ]);
    let b = book(vec![s.clone()]);
    assert_eq!(
        shorts(&b, &s),
        [
            ("bei Stanton Area18".to_string(), 100, 200, 0, vec![]),
            ("Stanton Area18 > Nyx Levski".to_string(), 200, 400, 2, vec!["sprung", "sprung"]),
            ("bei Nyx Levski".to_string(), 400, 1800, 0, vec![]),
        ],
        "four times on the way are one way; it ends with the arrival at Levski, the last stay with the session"
    );
}

#[test]
fn each_event_hangs_at_the_leg_it_happened_in() {
    let s = session(vec![
        plain(0, Kind::Start),
        place(100, "22"),
        plain(150, Kind::Injury),
        place(200, "0"),
        plain(210, Kind::Target),
        plain(300, Kind::Death),
        place(400, "77"),
        plain(1700, Kind::End),
    ]);
    let b = book(vec![s.clone()]);
    assert_eq!(
        shorts(&b, &s),
        [
            ("anfang".to_string(), 0, 100, 0, vec!["start"]),
            ("bei Nyx Levski".to_string(), 100, 200, 0, vec!["verletzung"]),
            ("Nyx Levski > 77".to_string(), 200, 400, 0, vec!["ziel", "tod"]),
            ("bei 77".to_string(), 400, 1800, 0, vec!["ende"]),
        ],
        "the start before the first place, the injury at Levski, the target and the death on the way, the end at the unknown place"
    );
    // The place nobody learned has no name; what tells it apart is its number.
    let legs = b.legs(&s);
    assert_eq!(legs[3].stretch, Stretch::Stay { at: Stop { key: "77".into(), name: None }, before: None });
}

#[test]
fn the_same_place_again_and_a_way_back_without_a_jump_make_no_new_leg() {
    // Area18 under two numbers, out of the hangar and back in, then to Levski.
    let s = session(vec![
        place(100, "11"),
        place(150, "12"),
        place(200, "0"),
        plain(250, Kind::Death),
        place(300, "12"),
        place(500, "22"),
    ]);
    let b = book(vec![s.clone()]);
    assert_eq!(
        shorts(&b, &s),
        [
            ("bei Stanton Area18".to_string(), 100, 500, 0, vec!["tod"]),
            ("bei Nyx Levski".to_string(), 500, 1800, 0, vec![])
        ],
        "one stay at Area18 with what happened outside the door; the change to Levski without a way between is a new stay"
    );
    // With an own jump the way back is a journey of its own.
    let round = session(vec![place(100, "11"), place(200, "0"), plain(300, Kind::Jump), place(400, "11")]);
    let b = book(vec![round.clone()]);
    let found = shorts(&b, &round);
    assert_eq!(found.len(), 3, "{found:?}");
    assert_eq!(found[1], ("Stanton Area18 > Stanton Area18".to_string(), 200, 400, 1, vec!["sprung"]));
}

#[test]
fn a_session_begun_or_ended_on_the_way_says_so() {
    let s =
        session(vec![plain(0, Kind::Start), place(50, "0"), place(300, "22"), place(600, "0"), plain(700, Kind::Jump)]);
    let b = book(vec![s.clone()]);
    assert_eq!(
        shorts(&b, &s),
        [
            ("anfang".to_string(), 0, 50, 0, vec!["start"]),
            ("? > Nyx Levski".to_string(), 50, 300, 0, vec![]),
            ("bei Nyx Levski".to_string(), 300, 600, 0, vec![]),
            ("Nyx Levski > ?".to_string(), 600, 1800, 1, vec!["sprung"]),
        ]
    );
    // Without a change of place the whole session is the opening; without anything in it, there is no leg.
    let quiet = session(vec![plain(10, Kind::Death)]);
    assert_eq!(shorts(&b, &quiet), [("anfang".to_string(), 0, 1800, 0, vec!["tod"])]);
    assert!(b.legs(&session(Vec::new())).is_empty());
}

#[test]
fn a_stay_names_the_last_earlier_arrival_at_the_place() {
    let day = 86_400;
    let first = session(vec![place(100, "22"), place(200, "0")]);
    let mut second = session(vec![place(100, "11"), place(200, "0"), plain(250, Kind::Jump), place(300, "22")]);
    second.start += day;
    second.end += day;
    for event in &mut second.events {
        event.at += day;
    }
    let b = book(vec![second.clone(), first.clone()]);
    let before: Vec<Option<i64>> = b
        .legs(&second)
        .iter()
        .filter_map(|leg| match &leg.stretch {
            Stretch::Stay { before, .. } => Some(*before),
            _ => None,
        })
        .collect();
    assert_eq!(before, [None, Some(first.start + 100)], "Area18 is new, Levski was visited the day before");
}

fn contract(name: &str, when: &str, until: &str, state: &str, blueprints: &[&str]) -> mission_log::Mission {
    let map: Map = vec![
        ("name".into(), Value::str(name)),
        ("wann".into(), Value::str(when)),
        ("bis".into(), Value::str(until)),
        ("zustand".into(), Value::str(state)),
        ("bauplaene".into(), Value::Array(blueprints.iter().map(|b| Value::str(*b)).collect())),
    ];
    mission_log::Mission::of(&map)
}

#[test]
fn the_head_of_a_session_counts_places_contracts_blueprints_and_deaths() {
    let s = session(vec![
        place(100, "11"),
        place(200, "0"),
        place(300, "12"),
        place(400, "22"),
        place(500, "0"),
        place(600, "11"),
        plain(700, Kind::Death),
        plain(800, Kind::Death),
    ]);
    let mut b = book(vec![s.clone()]);
    b.contracts = vec![
        contract("Done", "2026-10-01T10:05:00", "2026-10-01T10:10:00", mission_log::COMPLETED, &["Helm", "Arms"]),
        contract("Open", "2026-10-01T10:12:00", "", mission_log::RUNNING, &[]),
        contract("Lost", "2026-10-01T10:13:00", "2026-10-01T10:20:00", mission_log::FAILED, &[]),
        contract("Other day", "2026-10-02T10:05:00", "2026-10-02T10:10:00", mission_log::COMPLETED, &["Legs"]),
    ];
    let Summary { contracts, ended, finds, deaths, visited, places, .. } = b.summary(&s);
    assert_eq!(
        (visited, contracts, ended, finds, deaths, places),
        (2, 3, 2, 2, 2, 6),
        "two places (Area18 under two numbers is one), three contracts of this session, two of them ended, two blueprints"
    );
    // The lines of the contracts hang at the legs they happened in: the first accepted at the first stay at Area18,
    // ended with its blueprints after the way back from Levski.
    let legs = b.legs(&s);
    assert_eq!(legs.len(), 4, "{:?}", legs.iter().map(short).collect::<Vec<_>>());
    assert_eq!(short(&legs[0]).4, ["angenommen"]);
    assert_eq!(short(&legs[3]).4, ["beendet", "fund", "fund", "tod", "angenommen", "angenommen", "tod", "beendet"]);
}

#[test]
fn the_views_choose_the_lines_and_the_technical_ones_only_on_request() {
    for lens in Lens::ALL {
        assert_eq!(Lens::from_stored(lens.stored()), Some(lens));
        assert!(!lens.shows(Topic::Place, true), "a change of place makes the legs and is no line");
        for topic in [Topic::Connection, Topic::Shard, Topic::Loading, Topic::Ship] {
            assert!(!lens.shows(topic, false), "{lens:?} {topic:?} off");
            assert_eq!(lens.shows(topic, true), lens != Lens::Travel, "{lens:?} {topic:?} on request");
        }
    }
    assert!(Lens::All.shows(Topic::Contract, false) && Lens::All.shows(Topic::Death, false));
    assert!(Lens::Contracts.shows(Topic::Find, false) && !Lens::Contracts.shows(Topic::Death, false));
    assert!(Lens::Danger.shows(Topic::Injury, false) && !Lens::Danger.shows(Topic::Jump, false));
    // The travels show only the places: no line of any topic, not even on request.
    for topic in [Topic::Jump, Topic::Session, Topic::Target, Topic::Contract, Topic::Death, Topic::Ship] {
        assert!(!Lens::Travel.shows(topic, true), "{topic:?}: no line at all under the travels");
    }
    assert_eq!(Lens::ALL.map(Lens::keeps_quiet_legs), [true, true, false, false]);
    let travel = Stretch::Travel { from: None, to: None };
    let stay = Stretch::Stay { at: Stop { key: "a".into(), name: None }, before: None };
    assert!(!Lens::Travel.shows_leg(&travel) && Lens::Travel.shows_leg(&stay), "the travels show the stays only");
    assert!(Lens::All.shows_leg(&travel) && Lens::Contracts.shows_leg(&travel) && Lens::Danger.shows_leg(&travel));
}

#[test]
fn the_name_of_the_old_view_of_the_places_opens_the_travels_and_the_view_is_gone() {
    assert_eq!(Lens::from_stored("stationen"), Some(Lens::Travel), "kept by the version before");
    assert_eq!(Lens::from_stored("reisen"), Some(Lens::Travel));
    assert_eq!(Lens::ALL.len(), 4, "no view of its own for the places");
    assert!(Lens::ALL.into_iter().all(|lens| lens.stored() != "stationen"));
    assert_eq!(Lens::from_stored("unsinn"), None);
}
