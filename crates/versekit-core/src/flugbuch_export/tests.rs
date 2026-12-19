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
use crate::flugbuch::{Data, Event};

const SHARD: &str = "pub_euw1b_12881860_420";
/// A moment of 2026-10-01 around 10:00 UTC.
const BASE: i64 = 1_790_848_800;

fn event(at: i64, kind: Kind, data: Data) -> Event {
    Event { at: BASE + at, kind, data }
}

/// A session that carries everything the file keeps, the secrets of the file included.
fn session() -> Session {
    let data = |f: &dyn Fn(&mut Data)| {
        let mut data = Data::default();
        f(&mut data);
        data
    };
    Session {
        start: BASE,
        end: BASE + 1800,
        account: "Xharig".to_string(),
        events: vec![
            event(0, Kind::Start, Data::default()),
            event(5, Kind::Shard, data(&|d| d.shard = Some(SHARD.to_string()))),
            event(10, Kind::Place, data(&|d| d.place = Some("5629".to_string()))),
            event(20, Kind::Target, data(&|d| d.target = Some("rs_ext_nyx-castra_jp1".to_string()))),
            event(
                30,
                Kind::Jump,
                data(&|d| {
                    d.ship = Some("RSI_Polaris".to_string());
                    d.target = Some("rs_ext_nyx-castra_jp1".to_string());
                }),
            ),
            event(40, Kind::Injury, data(&|d| d.severity = Some("schwer".to_string()))),
            event(50, Kind::Death, Data::default()),
            event(60, Kind::Place, data(&|d| d.place = Some("0".to_string()))),
            event(70, Kind::Loading, data(&|d| d.seconds = Some(25))),
            event(80, Kind::Ship, data(&|d| d.ship = Some("ANVL_Asgard".to_string()))),
        ],
    }
}

fn book_of(session: &Session) -> Book {
    Book::of_sessions(vec![session.clone()])
}

fn whats(sections: &[Section]) -> Vec<What> {
    sections.iter().flat_map(|s| s.lines.iter().map(|l| l.what)).collect()
}

#[test]
fn the_export_has_only_the_whitelist() {
    // The types hold nothing else: a new field makes this stop compiling and asks for a decision.
    let Line { at: _, what: _, place: _, ship: _, title: _, result: _ } = Line::of(0, What::Start);
    let Section { from: _, to: _, part: _, place: _, origin: _, jumps: _, lines: _ } =
        Section { from: 0, to: 0, part: Part::Opening, place: None, origin: None, jumps: 0, lines: Vec::new() };
    let session = session();
    let book = book_of(&session);
    let found = sections(&book, &session, Lang::En, Lens::All, true);
    let text = render_text(&found, &session, Lang::En);
    let json = render_json(&found, &session);
    for out in [&text, &json] {
        for secret in [SHARD, "12881860", "5629", "420", "Xharig", "35.241"] {
            assert!(!out.contains(secret), "{secret} stands in the export:\n{out}");
        }
    }
    let Ok(Value::Object(root)) = jsonio::loads(&json) else { panic!("an object") };
    let Some(Value::Array(legs)) = root.iter().find(|(k, _)| k == "legs").map(|(_, v)| v) else { panic!("legs") };
    assert!(!legs.is_empty());
    let mut events_seen = 0;
    for leg in legs {
        let Value::Object(leg) = leg else { panic!("an object") };
        for (key, value) in leg {
            assert!(["start", "end", "type", "from", "place", "jumps", "events"].contains(&key.as_str()), "{key}");
            let Value::Array(events) = value else { continue };
            for event in events {
                events_seen += 1;
                let Value::Object(map) = event else { panic!("an object") };
                for (key, _) in map {
                    assert!(["at", "type", "place", "ship", "title", "result"].contains(&key.as_str()), "{key}");
                }
            }
        }
    }
    assert!(events_seen > 0);
}

#[test]
fn the_export_follows_the_view_and_never_carries_a_ship_or_a_loading_screen() {
    let session = session();
    let book = book_of(&session);
    let danger = sections(&book, &session, Lang::En, Lens::Danger, false);
    assert_eq!(whats(&danger), [What::Injury, What::Death], "only the legs with a line of the view");
    assert_eq!(danger.len(), 1);
    let everything = sections(&book, &session, Lang::En, Lens::All, true);
    assert_eq!(
        whats(&everything),
        [What::Start, What::ShardChanged, What::Target, What::Jump, What::Injury, What::Death],
        "the changes of place make the legs; the ship and the loading screen are never in the export"
    );
    let plain = sections(&book, &session, Lang::En, Lens::All, false);
    assert!(!whats(&plain).contains(&What::ShardChanged), "the shard only on request");
    assert_eq!(
        plain.iter().map(|s| s.part).collect::<Vec<_>>(),
        [Part::Opening, Part::Stay, Part::Travel],
        "before the first place, the stay and the way that ended on the way"
    );
}

#[test]
fn a_place_without_a_name_is_no_number_and_the_shard_is_only_said_to_have_changed() {
    let session = session();
    let book = book_of(&session);
    let found = sections(&book, &session, Lang::De, Lens::All, true);
    let shard = found.iter().flat_map(|s| &s.lines).find(|l| l.what == What::ShardChanged).expect("a shard line");
    assert_eq!((shard.place.as_deref(), shard.title.as_deref()), (None, None));
    let stay = found.iter().find(|s| s.part == Part::Stay).expect("a stay");
    assert_eq!(
        stay.place.as_deref(),
        Some(t_in(Lang::De, "s_uv_ort_unbekannt").as_str()),
        "a number nobody learned is no name"
    );
    let text = render_text(&found, &session, Lang::De);
    assert!(text.contains(&t_in(Lang::De, "s_uv_ort_unbekannt")), "{text}");
    assert!(text.contains("Shard"), "{text}");
}

#[test]
fn the_text_and_the_json_have_the_legs_of_the_session_with_their_events_below() {
    let session = session();
    let book = book_of(&session);
    let found = sections(&book, &session, Lang::En, Lens::All, false);
    let json = render_json(&found, &session);
    assert!(json.contains("\"at\": \"2026-10-01T10:00:00Z\""), "{json}");
    assert!(json.contains("\"type\": \"jump\""), "{json}");
    assert!(json.contains("\"result\": \"severe\""), "{json}");
    assert!(json.contains("\"type\": \"travel\"") && json.contains("\"jumps\": 1"), "{json}");
    let text = render_text(&found, &session, Lang::En);
    let lines: Vec<&str> = text.lines().collect();
    // The head, then each leg with its span and its events indented below it.
    assert!(lines[0].contains("2026-10-01T10:00:00Z"), "{text}");
    let stay = lines.iter().position(|l| l.starts_with("2026-10-01T10:00:10Z")).expect("the stay");
    assert!(lines[stay].contains(&t_in(Lang::En, "s_uv_ort_unbekannt")), "{text}");
    assert!(lines[stay + 1].starts_with("    2026-10-01T10:00:20Z"), "the target below its leg: {text}");
    assert!(lines[stay + 2].starts_with("    2026-10-01T10:00:30Z"), "the jump below its leg: {text}");
    assert_eq!(line_count(&found), found.len() + whats(&found).len());
}
