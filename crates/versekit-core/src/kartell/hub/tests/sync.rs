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

//! The sync in both directions against the made-up website.

use std::collections::BTreeSet;

use serde_json::Value;

use super::*;
use crate::kartell::compare::Step;
use crate::kartell::double::Entry;
use crate::kartell::double::RENTED;

const CHANGES: &str = "/me/hangar/changes";
/// A bought ship with everything the hangar keeps of one.
const RICH: &str = r#"{"name": "300i", "hersteller": "Origin Jumpworks", "herkunft": "pledge", "preis": "60",
    "gekauft": "2020-01-02", "paket": "Paket Geheim", "lti": true, "versicherung": 120, "kurz": "ORIG_300i",
    "belegung": {"hardpoint_x": {"name": "Eigenes Teil"}}, "eigenes_feld": "bleibt",
    "stuecke": [{"paket": "Paket Geheim", "lti": true, "preis": "60"}, {"paket": "Zweites", "gekauft": "2021"}]}"#;
const GLADIUS: &str = r#"{"name": "Gladius", "hersteller": "Aegis Dynamics", "herkunft": "ingame"}"#;

impl Bench {
    /// Runs a pass after the member started the sync.
    fn synced(self) -> Bench {
        self.start();
        self.hub.pass_now().unwrap();
        self
    }

    /// Reads both sides and starts the sync with that preview; the next pass begins it.
    fn start(&self) {
        self.hub.pass_now().unwrap();
        self.hub.start_sync(&self.hub.view().comparison.unwrap());
    }

    /// The copies of the own hangar whose name starts with `start`, by time.
    fn copies(&self, start: &str) -> Vec<String> {
        let file = self.paths.app_file(hangar::FILE);
        let all = std::fs::read_dir(std::path::Path::new(&file).parent().unwrap()).unwrap();
        let mut found: Vec<_> = all
            .map(|e| e.unwrap().path())
            .filter(|p| p.file_stem().unwrap().to_string_lossy().starts_with(start))
            .collect();
        // Behind the time of 15 characters stands the number of a further copy of the same second.
        found.sort_by_key(|p| {
            let rest = p.file_stem().unwrap().to_string_lossy()[start.len()..].to_string();
            (rest[..15].to_string(), rest.get(16..).map_or(1, |n| n.parse::<u32>().unwrap()))
        });
        found.iter().map(|p| std::fs::read_to_string(p).unwrap()).collect()
    }

    fn own(&self) -> Vec<Value> {
        let text = std::fs::read_to_string(self.paths.app_file(hangar::FILE)).unwrap();
        let data: Value = serde_json::from_str(&text).unwrap();
        data["schiffe"].as_array().unwrap().clone()
    }

    fn own_names(&self) -> Vec<String> {
        self.own().iter().map(|s| s["name"].as_str().unwrap().to_string()).collect()
    }

    /// `(ship type, way of acquiring, count)` of the website without the loaners.
    fn there(&self) -> Vec<(String, String, u64)> {
        let own = self.double.entries().into_iter().filter(|e| !e.loaner);
        let mut all: Vec<_> = own.map(|e| (e.ship_type, e.acquisition, e.count)).collect();
        all.sort();
        all
    }

    /// Answers what is in view now.
    fn answer(&self, ship_type: Option<&str>, choice: Choice) {
        self.hub.answer(&self.hub.view().comparison.unwrap(), ship_type, choice);
    }

    fn confirm(&self, yes: bool) {
        self.hub.confirm_removals(&self.hub.view().confirm.unwrap(), yes);
    }

    /// How many ships the website wants confirmed.
    fn to_confirm(&self) -> Option<u32> {
        self.hub.view().confirm.map(|removals| removals.ships)
    }

    fn step(&self, ship_type: &str) -> Option<Step> {
        self.hub.view().comparison?.rows.iter().find(|r| r.type_id == ship_type).map(|r| r.step)
    }
}

fn there(ship_type: &str, acquisition: &str, count: u64) -> (String, String, u64) {
    (ship_type.into(), acquisition.into(), count)
}

/// With many ship types, `t0` to `t29`.
fn wide(name: &str) -> Bench {
    let bench = bench(name);
    for n in 0..30 {
        let _ = bench.double.clone().with_type(&format!("t{n}"), &format!("Testschiff {n:02}"), "Testwerft", "");
    }
    bench.connected()
}

#[test]
fn nothing_is_changed_before_the_member_starts_the_sync() {
    let bench = bench("erst-vorschau").connected();
    bench.hangar(RICH);
    bench.double.put("30", "PLEDGE", 1, &[], false, false);
    bench.hub.pass_now().unwrap();
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.count(CHANGES), bench.own().len(), bench.there().len()), (0, 1, 1));
    assert!(!bench.hub.view().approved && bench.hub.view().may_write);
    let bench = bench.synced();
    assert!(bench.hub.view().approved && bench.hub.view().last_sync.is_some());
    assert_eq!(bench.own_names(), ["300i", "Gladius"]);
    assert_eq!(bench.there(), [there("17", "PLEDGE", 2), there("30", "PLEDGE", 1)]);
    assert_eq!((bench.step("17"), bench.step("30")), (Some(Step::Equal), Some(Step::Equal)));
    // The second pass finds nothing to do.
    let (sent, file) = (bench.count(CHANGES), bench.own());
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.count(CHANGES), bench.own()), (sent, file));
}

/// Only the fields of the contract leave, and none of what the hangar keeps besides.
#[test]
fn what_is_sent_holds_no_purchase_data_and_only_allowed_fields() {
    let bench = bench("felder").connected();
    let from_basetool = r#"{"name": "Gladius", "hersteller": "Aegis Dynamics", "herkunft": "basetool"}"#;
    bench.hangar(&format!("{RICH}, {from_basetool}"));
    let bench = bench.synced();
    let bodies = bench.double.bodies(CHANGES);
    assert!(!bodies.is_empty());
    let allowed: BTreeSet<&str> = ["op", "shipTypeId", "acquisition", "count", "version", "names", "id"].into();
    for body in &bodies {
        let outer: BTreeSet<&str> = body.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(outer, ["confirmRemovals", "dryRun", "ops"].into());
        for op in body["ops"].as_array().unwrap() {
            assert!(op.as_object().unwrap().keys().all(|k| allowed.contains(k.as_str())), "{op}");
        }
        let text = body.to_string();
        for secret in ["60", "2020", "2021", "Paket", "Zweites", "Eigenes", "bleibt", "ORIG", "lti"] {
            assert!(!text.contains(secret), "{secret}: {text}");
        }
    }
    assert_eq!(bench.there(), [there("17", "PLEDGE", 2)], "a ship known from the Basetool only stays here");
    assert_eq!(bench.step("30"), Some(Step::StaysHere));
}

/// The same ship as a pledge here and without a way of acquiring there is one ship.
#[test]
fn a_ship_not_given_over_there_makes_no_second_one() {
    let bench = bench("unbekannt").connected();
    bench.hangar(GLADIUS);
    bench.double.put("30", "UNKNOWN", 1, &["Brummer"], true, false);
    let before = bench.double.entries();
    let bench = bench.synced();
    assert_eq!(bench.count(CHANGES), 0);
    assert_eq!(bench.double.entries(), before);
    assert_eq!(bench.own()[0]["herkunft"], "ingame", "a known way of acquiring stays");
}

/// Everything else of an entry stays when ships of it are added or taken away.
#[test]
fn the_other_fields_of_the_own_entry_stay() {
    let bench = bench("behalten").connected();
    bench.hangar(RICH);
    bench.double.put("17", "PLEDGE", 4, &[], false, false);
    let before = bench.own()[0].clone();
    let bench = bench.synced();
    let after = bench.own()[0].clone();
    assert_eq!(after["stuecke"].as_array().unwrap().len(), 4);
    assert_eq!(after["stuecke"].as_array().unwrap()[..2], before["stuecke"].as_array().unwrap()[..]);
    let without = |entry: &Value| {
        let mut entry = entry.as_object().unwrap().clone();
        entry.remove("stuecke");
        entry
    };
    assert_eq!(without(&after), without(&before));
    // Two go again over there: the member says yes, and those without purchase data go.
    bench.double.put("17", "PLEDGE", 2, &[], false, false);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.step("17"), bench.own()[0].clone()), (Some(Step::AskOwn), after));
    bench.answer(None, Choice::Follow);
    bench.hub.pass_now().unwrap();
    assert_eq!(bench.own()[0], before);
    let copy = crate::jsonio::backup_name(&bench.paths.app_file(hangar::FILE));
    assert!(std::fs::read_to_string(copy).unwrap().contains("Paket Geheim"));
}

#[test]
fn a_ship_gone_here_is_gone_there_only_after_a_yes() {
    let bench = bench("weg-hier").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    let bench = bench.synced();
    bench.hangar(RICH);
    for _ in 0..2 {
        bench.hub.pass_now().unwrap();
        assert_eq!((bench.step("30"), bench.there().len()), (Some(Step::AskWeb), 2));
    }
    bench.answer(Some("17"), Choice::Follow);
    bench.hub.pass_now().unwrap();
    assert_eq!(bench.there().len(), 2, "the answer to another ship");
    bench.answer(Some("30"), Choice::Follow);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.there(), bench.own().len()), (vec![there("17", "PLEDGE", 2)], 1));
    assert_eq!(bench.step("30"), None);
    // Both forgot it: entered again it is a new ship, no question.
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    bench.hub.pass_now().unwrap();
    assert_eq!(bench.there(), [there("17", "PLEDGE", 2), there("30", "IN_GAME", 1)]);
}

#[test]
fn a_ship_to_keep_comes_back_where_it_is_gone() {
    let bench = bench("behalten-beide").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    let bench = bench.synced();
    bench.double.drop_type("30");
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.step("30"), bench.own().len()), (Some(Step::AskOwn), 2));
    bench.answer(None, Choice::Keep);
    bench.hub.pass_now().unwrap();
    assert_eq!(bench.there(), [there("17", "PLEDGE", 2), there("30", "IN_GAME", 1)]);
    bench.hangar(RICH);
    bench.hub.pass_now().unwrap();
    bench.answer(None, Choice::Keep);
    bench.hub.pass_now().unwrap();
    assert_eq!(bench.own_names(), ["300i", "Gladius"]);
}

/// An empty list is no order to delete: every ship becomes a question.
#[test]
fn an_empty_or_failed_answer_takes_no_ship_away() {
    let bench = bench("leer").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    let bench = bench.synced();
    let (file, there) = (bench.own(), bench.there());
    for fault in [
        Fault::Unsent,
        Fault::Answer(200, json!({}), None),
        Fault::Answer(500, json!({}), None),
        Fault::Answer(200, json!({"entries": [{"id": "x"}]}), None),
    ] {
        bench.double.fault("/me/hangar", fault);
        assert!(bench.hub.pass_now().is_err());
        assert_eq!((bench.own(), bench.there()), (file.clone(), there.clone()));
    }
    bench.double.fault("/me/hangar", Fault::Answer(200, json!({"entries": []}), None));
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.own(), bench.there()), (file, there));
    assert_eq!(bench.hub.view().comparison.unwrap().counted(Group::Questions).types, 2);
}

/// An own hangar that is broken or gone stops every pass, not the first one only: it is neither moved nor written nor
/// taken for an empty one, with and without a copy beside it.
#[test]
fn a_broken_or_lost_own_file_changes_nothing_in_any_pass() {
    for (name, broken, copy) in [
        ("kaputt", Some("{ kaputt"), true),
        ("kaputt-ohne", Some("{ kaputt"), false),
        ("fremd", Some(r#"{"format": 99, "schiffe": []}"#), true),
        ("weg", None, true),
        ("weg-ohne", None, false),
    ] {
        let bench = bench(name).connected();
        bench.hangar(&format!("{RICH}, {GLADIUS}"));
        let bench = bench.synced();
        let there = bench.there();
        let file = bench.paths.app_file(hangar::FILE);
        let beside = crate::jsonio::backup_name(&file);
        let _ = std::fs::remove_file(&beside);
        if copy {
            std::fs::copy(&file, &beside).unwrap();
        }
        match broken {
            Some(text) => std::fs::write(&file, text).unwrap(),
            None => std::fs::remove_file(&file).unwrap(),
        }
        for _ in 0..3 {
            assert_eq!(bench.hub.pass_now().unwrap_err().code, crate::kartell::E_FILE, "{name}");
            assert_eq!(std::fs::read_to_string(&file).ok().as_deref(), broken, "{name}: the file stays as it is");
            assert_eq!(bench.there(), there, "{name}");
        }
        // It is looked at again by itself.
        let wishes = lock(&bench.hub.engine.wishes);
        assert!(!wishes.halted && wishes.due() < (bench.hub.engine.clock)() + 3600.0, "{name}");
    }
}

/// Without a file and without anything agreed there is an empty hangar, unless a copy says there was one.
#[test]
fn a_hangar_never_written_is_empty_and_one_with_a_copy_is_not() {
    let first = bench("ohne-datei").connected();
    first.double.put("30", "PLEDGE", 1, &[], false, false);
    assert_eq!(first.synced().own_names(), ["Gladius"]);
    let second = bench("nur-kopie").connected();
    second.hangar(RICH);
    let file = second.paths.app_file(hangar::FILE);
    std::fs::rename(&file, crate::jsonio::backup_name(&file)).unwrap();
    assert_eq!(second.hub.pass_now().unwrap_err().code, crate::kartell::E_FILE);
    assert!(!std::path::Path::new(&file).exists());
}

/// Sent, and the pass breaks off before it reads again: a ship the member takes away then is a question, it does not
/// come back.
#[test]
fn what_was_sent_counts_also_when_the_pass_breaks_off() {
    let bench = bench("abbruch").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    bench.start();
    bench.double.fault("/me/hangar", Fault::Answer(200, json!({"entries": []}), None));
    bench.double.fault("/me/hangar", Fault::Unsent);
    assert!(bench.hub.pass_now().is_err());
    assert_eq!(bench.there().len(), 2, "it was sent");
    bench.hangar(RICH);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.own_names(), bench.step("30")), (vec!["300i".to_string()], Some(Step::AskWeb)));
}

/// The website gives a type another name under the same mark: it is still the same ship.
#[test]
fn a_renamed_ship_type_is_still_the_same_ship() {
    let bench = bench("umbenannt").connected();
    bench.hangar(RICH);
    let bench = bench.synced();
    let (own, there) = (bench.own(), bench.there());
    bench.double.drop_ship_type("17");
    let _ = bench.double.clone().with_type("17", "Origin Dreihundert", "Origin Jumpworks", "").with_type(
        "18",
        "300i",
        "Origin Jumpworks",
        "",
    );
    let mut state = state::load(&bench.paths, SITE).unwrap();
    state.types_at = None;
    state::save(&bench.paths, SITE, &state).unwrap();
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.step("17"), bench.step("18")), (Some(Step::Equal), None));
    assert_eq!((bench.own(), bench.there()), (own, there));
}

/// Changed over there between reading and removing: nothing goes, the member is asked anew.
#[test]
fn a_conflict_on_a_removal_removes_nothing() {
    let bench = bench("konflikt-weg").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    let bench = bench.synced();
    bench.hangar(RICH);
    bench.hub.pass_now().unwrap();
    bench.answer(Some("30"), Choice::Follow);
    bench.double.change_in_between("30", "IN_GAME", 3);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.there()[1].clone(), bench.step("30")), (there("30", "IN_GAME", 3), Some(Step::AskWeb)));
}

/// More removals than one request holds are one question, and the small rest does not slip through.
#[test]
fn many_removals_over_several_requests_wait_together() {
    let bench = bench("viele-pakete");
    let mut ships = Vec::new();
    for n in 0..230 {
        let _ = bench.double.clone().with_type(&format!("t{n}"), &format!("Testschiff {n:03}"), "Testwerft", "");
        ships.push(format!(r#"{{"name": "Testschiff {n:03}", "hersteller": "Testwerft", "herkunft": "pledge"}}"#));
    }
    let bench = bench.connected();
    bench.hangar(&ships.join(","));
    let bench = bench.synced();
    bench.hangar("");
    bench.hub.pass_now().unwrap();
    bench.answer(None, Choice::Follow);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.to_confirm(), bench.there().len()), (Some(230), 230));
    bench.confirm(true);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.to_confirm(), bench.there().len(), bench.own().len()), (None, 0, 0));
}

/// While the website waits for a yes, a ship can still be kept; "no" takes back only what was to go.
#[test]
fn a_ship_is_kept_while_many_removals_wait() {
    let bench = wide("viele-behalten");
    for n in 0..10 {
        bench.double.put(&format!("t{n}"), "PLEDGE", 1, &[], false, false);
    }
    bench.hangar("");
    let bench = bench.synced();
    bench.hangar("");
    bench.hub.pass_now().unwrap();
    bench.answer(None, Choice::Follow);
    bench.hub.pass_now().unwrap();
    assert_eq!(bench.to_confirm(), Some(10));
    bench.answer(Some("t3"), Choice::Keep);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.to_confirm(), bench.own_names()), (Some(9), vec!["Testschiff 03".to_string()]));
    bench.answer(Some("t4"), Choice::Keep);
    // Kept while a pass was under way that still noted it as one to confirm.
    lock(&bench.hub.engine.memory).asked.insert("t4".into());
    bench.confirm(false);
    bench.hub.pass_now().unwrap();
    assert_eq!(
        (bench.there().len(), bench.own_names()),
        (10, vec!["Testschiff 03".to_string(), "Testschiff 04".into()])
    );
    assert_eq!(bench.hub.view().comparison.unwrap().counted(Group::Questions).types, 8);
}

/// A way of acquiring of a later version stands beside "not given": both count, and it is never sent.
#[test]
fn an_unknown_way_of_acquiring_is_counted_and_never_sent() {
    let bench = bench("neue-erwerbsart").connected();
    bench.double.put("17", "UNKNOWN", 1, &[], false, false);
    bench.double.put("17", "GESCHENK", 1, &[], false, false);
    bench.hangar(RICH);
    let bench = bench.synced();
    assert_eq!((bench.step("17"), bench.count(CHANGES)), (Some(Step::Equal), 0));
    bench.double.put("17", "UNKNOWN", 2, &[], false, false);
    bench.hub.pass_now().unwrap();
    assert_eq!(bench.own()[0]["stuecke"].as_array().unwrap().len(), 3);
}

/// More ships without a way of acquiring go into the entry "not given", not into one of a later version.
#[test]
fn more_ships_do_not_go_into_an_entry_of_an_unknown_way_of_acquiring() {
    let bench = bench("neue-erwerbsart-mehr").connected();
    bench.double.put("17", "GESCHENK", 1, &[], false, false);
    bench.double.put("17", "UNKNOWN", 1, &[], false, false);
    bench.hangar(r#"{"name": "300i", "hersteller": "Origin Jumpworks", "stuecke": [{}, {}, {}]}"#);
    let bench = bench.synced();
    assert_eq!(bench.there(), [there("17", "GESCHENK", 1), there("17", "UNKNOWN", 2)]);
}

/// Before every change of the own hangar a copy goes beside it; the one of before the first sync stays.
#[test]
fn the_hangar_of_before_is_kept() {
    let bench = bench("sicherung").connected();
    bench.hangar(RICH);
    let file = bench.paths.app_file(hangar::FILE);
    let before = std::fs::read_to_string(&file).unwrap();
    bench.double.put("30", "PLEDGE", 1, &[], false, false);
    let bench = bench.synced();
    assert_eq!(bench.copies(pass::FIRST_COPY).len(), 1);
    let second = std::fs::read_to_string(&file).unwrap();
    bench.double.put("30", "PLEDGE", 2, &[], false, false);
    bench.hub.pass_now().unwrap();
    assert_ne!(std::fs::read_to_string(&file).unwrap(), second);
    assert_eq!(std::fs::read_to_string(crate::jsonio::backup_name(&file)).unwrap(), second);
    assert_eq!(bench.copies(pass::FIRST_COPY), [before]);
    assert!(bench.copies(pass::REMOVAL_COPY).is_empty(), "nothing was taken away");
}

/// The newest copies stay whatever the clock says: several within a second, and one made after the clock went back. A
/// file somebody named alike is none of them.
#[test]
fn the_newest_copy_never_goes() {
    let bench = bench("kopien-uhr");
    let file = bench.paths.app_file(hangar::FILE);
    let copy = |stamp: &str, n: usize| {
        bench.hangar(&format!(r#"{{"name": "Schiff {n:02}"}}"#));
        assert!(pass::keep_copy(&file, pass::REMOVAL_COPY, stamp, 3));
        let copies = bench.copies(pass::REMOVAL_COPY);
        assert!(copies.contains(&std::fs::read_to_string(&file).unwrap()), "{n}: the copy just made is there");
        copies.len()
    };
    let counts: Vec<usize> = (0..12).map(|n| copy("20261025-025900", n)).collect();
    assert_eq!(counts[..4], [1, 2, 3, 3]);
    let all = bench.copies(pass::REMOVAL_COPY).join("");
    assert!([9, 10, 11].iter().all(|n| all.contains(&format!("Schiff {n:02}"))), "{all}");
    assert_eq!(copy("20261025-020000", 12), 3);
    // As long as a time.
    let alike = std::path::Path::new(&file).with_file_name(format!("{}vor-dem-umbau-1.json", pass::REMOVAL_COPY));
    std::fs::write(&alike, "").unwrap();
    assert!(pass::keep_copy(&file, pass::REMOVAL_COPY, "20261025-030000", 1) && alike.exists());
}

/// Every sync that takes ships out of the own hangar leaves a copy of its own, and the newest few stay.
#[test]
fn a_copy_stays_from_before_every_removal() {
    let bench = bench("vor-entfernen").connected();
    bench.hangar(RICH);
    bench.double.put("17", "PLEDGE", 12, &[], false, false);
    let bench = bench.synced();
    let file = bench.paths.app_file(hangar::FILE);
    let mut before = Vec::new();
    for count in (3..11).rev() {
        before.push(std::fs::read_to_string(&file).unwrap());
        bench.double.put("17", "PLEDGE", count, &[], false, false);
        bench.hub.pass_now().unwrap();
        bench.answer(None, Choice::Follow);
        bench.hub.pass_now().unwrap();
        assert_eq!(bench.own()[0]["stuecke"].as_array().unwrap().len() as u64, count);
        let newest = &before[before.len().saturating_sub(pass::REMOVAL_COPIES)..];
        assert_eq!(bench.copies(pass::REMOVAL_COPY), newest);
    }
    // An addition replaces the ordinary copy; the ones of before the removals stay.
    bench.double.put("17", "PLEDGE", 5, &[], false, false);
    bench.hub.pass_now().unwrap();
    assert_eq!(bench.copies(pass::REMOVAL_COPY), before[before.len() - pass::REMOVAL_COPIES..]);
}

#[test]
fn without_a_change_the_next_pass_comes_half_an_hour_later() {
    let bench = bench("takt").connected();
    bench.hangar(RICH);
    let start = (bench.hub.engine.clock)();
    let bench = bench.synced();
    let due = lock(&bench.hub.engine.wishes).due() - start;
    assert!((1800.0..1860.0).contains(&due), "{due}");
}

/// Check 12: the answer of a change gets lost; the same bytes go out with the same key and nothing is there twice.
#[test]
fn a_lost_answer_of_a_change_is_repeated_with_the_same_key() {
    let bench = bench("doppelt").connected();
    bench.hangar(RICH);
    bench.double.fault(CHANGES, Fault::AnswerLost);
    let bench = bench.synced();
    let sent: Vec<_> = bench.double.requests().into_iter().filter(|r| r.url.ends_with(CHANGES)).collect();
    let key = |n: usize| sent[n].headers.iter().find(|(name, _)| name == "Idempotency-Key").unwrap().1.clone();
    assert_eq!((sent.len(), key(0)), (2, key(1)));
    assert_eq!(sent[0].body, sent[1].body);
    assert_eq!(bench.there(), [there("17", "PLEDGE", 2)]);
}

/// Check 13: changed by the member between reading and sending.
#[test]
fn a_conflict_is_read_again_and_overwrites_nothing() {
    let bench = bench("konflikt").connected();
    bench.hangar(RICH);
    bench.double.put("17", "PLEDGE", 1, &[], false, false);
    bench.double.change_in_between("17", "PLEDGE", 5);
    let bench = bench.synced();
    assert_eq!(bench.there(), [there("17", "PLEDGE", 5)]);
    assert_eq!(bench.own()[0]["stuecke"].as_array().unwrap().len(), 5, "taken over after reading again");
    assert_eq!(bench.step("17"), Some(Step::Equal));
}

/// A removal the member agreed to, with the numbers changed meanwhile, is a new question.
#[test]
fn an_answer_holds_for_the_numbers_it_was_given_for_only() {
    let bench = bench("antwort-alt").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    let bench = bench.synced();
    bench.hangar(RICH);
    bench.hub.pass_now().unwrap();
    bench.answer(None, Choice::Follow);
    bench.double.put("30", "IN_GAME", 3, &[], false, false);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.there()[1].clone(), bench.step("30")), (there("30", "IN_GAME", 3), Some(Step::AskWeb)));
}

/// Check 14: many removals at once are confirmed by the member, with a new key.
#[test]
fn many_removals_wait_for_the_member() {
    let bench = wide("viele");
    for n in 0..20 {
        bench.double.put(&format!("t{n}"), "PLEDGE", 1, &[], false, false);
    }
    bench.hangar("");
    let bench = bench.synced();
    let all = bench.own();
    assert_eq!(all.len(), 20);
    let kept: Vec<String> = all[..10].iter().map(Value::to_string).collect();
    // Ten go here, and one new ship is to go out meanwhile.
    bench.hangar(&format!("{}, {GLADIUS}", kept.join(",")));
    bench.hub.pass_now().unwrap();
    bench.answer(None, Choice::Follow);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.to_confirm(), bench.there().len()), (Some(10), 21), "the new ship went out");
    // Without an answer nothing asks the website again and again.
    let sent = bench.count(CHANGES);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.to_confirm(), bench.count(CHANGES)), (Some(10), sent));
    bench.confirm(false);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.to_confirm(), bench.there().len()), (None, 21));
    assert_eq!(bench.hub.view().comparison.unwrap().counted(Group::Questions).types, 10, "asked again");
    bench.answer(None, Choice::Follow);
    bench.hub.pass_now().unwrap();
    bench.confirm(true);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.to_confirm(), bench.there().len(), bench.own().len()), (None, 11, 11));
    let confirmed: Vec<bool> =
        bench.double.bodies(CHANGES).iter().map(|b| b["confirmRemovals"].as_bool().unwrap()).collect();
    assert_eq!(confirmed.iter().filter(|c| **c).count(), 1, "only what the member confirmed: {confirmed:?}");
}

/// Check 15: hidden marks and loaners are as before after every sync.
#[test]
fn hidden_marks_and_loaners_are_never_touched() {
    let bench = bench("leihschiff").connected();
    bench.hangar(RICH);
    bench.double.put("17", "PLEDGE", 1, &["Brummer"], true, false);
    bench.double.put("30", "UNKNOWN", 1, &[], false, true);
    let loaner = |bench: &Bench| bench.double.entries().into_iter().find(|e| e.loaner).unwrap();
    let before = loaner(&bench);
    let bench = bench.synced();
    assert_eq!(bench.own_names(), ["300i"], "a loaner is no own ship");
    assert_eq!(loaner(&bench), before);
    let own: Entry = bench.double.entries().into_iter().find(|e| !e.loaner).unwrap();
    assert_eq!((own.count, own.hidden, own.names), (2, true, vec!["Brummer".to_string()]));
    // Bought as well: the own one is an entry beside the loaner.
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    bench.hub.pass_now().unwrap();
    assert_eq!((loaner(&bench), bench.there().len()), (before, 2));
}

/// Check 10: a connection that may only read shows the comparison and changes neither side.
#[test]
fn a_connection_that_may_only_read_changes_nothing() {
    let bench = bench("nur-lesen").connected();
    bench.double.set_scopes(&["hangar.read"]);
    bench.hangar(RICH);
    bench.double.put("30", "PLEDGE", 1, &[], false, false);
    let bench = bench.synced();
    assert_eq!((bench.count(CHANGES), bench.own().len(), bench.hub.view().may_write), (0, 1, false));
    assert!(bench.hub.view().comparison.is_some());
}

#[test]
fn a_ship_the_website_refuses_stays_here_and_stops_no_other() {
    let bench = bench("abgelehnt-typ").connected();
    bench.double.forbid("17");
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    let bench = bench.synced();
    assert_eq!(bench.there(), [there("30", "IN_GAME", 1)]);
    assert_eq!((bench.step("17"), bench.own().len()), (Some(Step::Refused), 2));
    let sent = bench.count(CHANGES);
    bench.hub.pass_now().unwrap();
    assert_eq!(bench.count(CHANGES), sent, "it is not offered again and again");
}

/// A rented ship may be missing over there: the member keeps it out, and it is neither sent nor asked about.
#[test]
fn a_ship_left_out_is_neither_sent_nor_taken_nor_asked_about() {
    let bench = bench("auslassen").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    bench.hub.pass_now().unwrap();
    bench.hub.leave_out("30", true);
    let bench = bench.synced();
    assert_eq!((bench.there(), bench.step("30")), (vec![there("17", "PLEDGE", 2)], Some(Step::LeftOut)));
    bench.hangar(RICH);
    bench.double.put("30", "PLEDGE", 1, &[], false, false);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.own().len(), bench.step("30")), (1, Some(Step::LeftOut)));
    bench.hub.leave_out("30", false);
    bench.hub.pass_now().unwrap();
    assert_eq!(bench.own_names(), ["300i", "Gladius"]);
}

/// Taken away here, left out and taken in again: the question is still there, the ship does not come back by itself.
#[test]
fn a_ship_taken_in_again_is_still_a_question() {
    let bench = bench("aufnehmen").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    let bench = bench.synced();
    bench.hangar(RICH);
    for (out, step) in [(true, Step::LeftOut), (false, Step::AskWeb)] {
        bench.hub.leave_out("30", out);
        bench.hub.pass_now().unwrap();
        assert_eq!((bench.step("30"), bench.own().len(), bench.there().len()), (Some(step), 1, 2));
    }
}

/// Equal from the start, and sending another ship fails for good: taken away here it is a question all the same.
#[test]
fn what_was_equal_counts_also_when_sending_fails() {
    let bench = bench("gleich-abbruch").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    bench.double.put("30", "IN_GAME", 1, &[], false, false);
    bench.double.fault(CHANGES, Fault::Answer(500, json!({}), None));
    bench.start();
    assert!(bench.hub.pass_now().is_err());
    bench.hangar(RICH);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.step("30"), bench.own().len()), (Some(Step::AskWeb), 1));
}

/// The website did what it was sent and no answer ever came: the ship counts as agreed on, both ways.
#[test]
fn a_change_without_any_answer_counts_when_it_arrived() {
    let bench = bench("ohne-antwort").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    let lose = || (0..2).for_each(|_| bench.double.fault(CHANGES, Fault::AnswerLost));
    lose();
    bench.start();
    assert!(bench.hub.pass_now().is_err());
    assert_eq!(bench.there().len(), 2, "it arrived");
    bench.hangar(RICH);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.step("30"), bench.own().len()), (Some(Step::AskWeb), 1));
    bench.answer(None, Choice::Follow);
    lose();
    assert!(bench.hub.pass_now().is_err());
    assert_eq!(bench.there().len(), 1, "it is gone there");
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.there().len(), bench.step("30")), (2, Some(Step::Equal)), "entered again it is new");
}

/// Both tries of a change get lost: after the website worked them off, or before.
fn lose(bench: &Bench, fault: &Fault) {
    (0..2).for_each(|_| bench.double.fault(CHANGES, fault.clone()));
}

/// A removal arrived without an answer, then the member made the ship anew over there: the old yes is not for it.
#[test]
fn a_ship_made_anew_after_a_lost_removal_is_a_new_question() {
    let bench = bench("neu-nach-weg").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    let bench = bench.synced();
    bench.hangar(RICH);
    bench.hub.pass_now().unwrap();
    bench.answer(Some("30"), Choice::Follow);
    lose(&bench, &Fault::AnswerLost);
    assert!(bench.hub.pass_now().is_err());
    assert_eq!(bench.there().len(), 1, "it is gone there");
    bench.double.put("30", "IN_GAME", 1, &[], false, false);
    for _ in 0..2 {
        bench.hub.pass_now().unwrap();
        assert_eq!((bench.there().len(), bench.step("30")), (2, Some(Step::AskWeb)));
        assert_eq!(bench.own_names(), ["300i"]);
    }
}

/// A new ship arrived without an answer, then the member deleted it over there: it does not come back by itself.
#[test]
fn a_ship_deleted_there_after_a_lost_answer_is_a_question() {
    let bench = bench("weg-nach-neu").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    lose(&bench, &Fault::AnswerLost);
    bench.start();
    assert!(bench.hub.pass_now().is_err());
    bench.double.drop_type("30");
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.there(), bench.step("30")), (vec![there("17", "PLEDGE", 2)], Some(Step::AskOwn)));
    assert_eq!(bench.own().len(), 2);
}

/// The website no longer keeps the answer of the request that is open.
fn outlive_the_key(bench: &Bench) {
    let mut state = state::load(&bench.paths, SITE).unwrap();
    state.pending.as_mut().unwrap().at = 0.0;
    state::save(&bench.paths, SITE, &state).unwrap();
}

/// What never arrived goes out with the next pass and is no ship taken away over there: also when the key is too old
/// to clear it up, and when the website refuses the repeated request.
#[test]
fn a_change_that_never_arrived_is_done_later_and_never_a_removal() {
    for name in ["spaeter", "zu-spaet", "abgelehnt"] {
        let bench = bench(name).connected();
        bench.hangar(&format!("{RICH}, {GLADIUS}"));
        lose(&bench, &Fault::Unsent);
        bench.start();
        assert!(bench.hub.pass_now().is_err());
        assert!(bench.there().is_empty());
        match name {
            "zu-spaet" => outlive_the_key(&bench),
            "abgelehnt" => bench.double.fault(CHANGES, Fault::Answer(400, json!({"code": "INVALID"}), None)),
            _ => {}
        }
        if name != "spaeter" {
            // Sending fails once more, so that what the pass is about to do stays in view.
            bench.double.fault(CHANGES, Fault::Answer(500, json!({}), None));
            assert!(bench.hub.pass_now().is_err());
            assert_eq!((bench.step("30"), bench.own().len()), (Some(Step::ToWeb(1)), 2), "{name}");
        }
        bench.hub.pass_now().unwrap();
        assert_eq!((bench.step("30"), bench.there().len(), bench.own().len()), (Some(Step::Equal), 2, 2), "{name}");
    }
}

/// Too late to clear it up, and the website shows that it arrived: taken away here meanwhile it is a question.
#[test]
fn a_change_that_shows_over_there_counts_without_its_answer() {
    let bench = bench("zu-spaet-da").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    lose(&bench, &Fault::AnswerLost);
    bench.start();
    assert!(bench.hub.pass_now().is_err());
    outlive_the_key(&bench);
    bench.hangar(RICH);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.step("30"), bench.own().len(), bench.there().len()), (Some(Step::AskWeb), 1, 2));
}

/// A refusal that says nothing about the earlier try keeps the request open: what it did is still found out.
#[test]
fn a_refusal_of_the_pace_or_the_member_clears_nothing_up() {
    for (status, code) in [(429, "RATE_LIMITED"), (403, "MEMBER_NOT_ALLOWED")] {
        let bench = bench(&format!("offen-{status}")).connected();
        bench.hangar(&format!("{RICH}, {GLADIUS}"));
        lose(&bench, &Fault::AnswerLost);
        bench.start();
        assert!(bench.hub.pass_now().is_err());
        bench.double.drop_type("30");
        bench.double.fault(CHANGES, Fault::Answer(status, json!({"code": code}), None));
        assert!(bench.hub.pass_now().is_err());
        assert!(state::load(&bench.paths, SITE).unwrap().pending.is_some(), "{status}");
        bench.hub.pass_now().unwrap();
        assert_eq!((bench.step("30"), bench.there().len()), (Some(Step::AskOwn), 1), "{status}");
    }
}

/// Changed on either side after the preview: nothing is written anywhere, the new preview is shown and says so, and
/// the start with that one works.
#[test]
fn a_start_with_an_outdated_preview_changes_nothing() {
    for here in [false, true] {
        let bench = bench(if here { "vorschau-hier" } else { "vorschau-dort" }).connected();
        bench.hangar(RICH);
        bench.double.put("30", "PLEDGE", 1, &[], false, false);
        bench.start();
        if here {
            bench.hangar("");
        } else {
            bench.double.put("30", "PLEDGE", 3, &[], false, false);
        }
        let (own, there) = (bench.own(), bench.there());
        for _ in 0..2 {
            bench.hub.pass_now().unwrap();
            let view = bench.hub.view();
            assert!(view.preview_changed && !view.approved && view.last_sync.is_none(), "{here}");
            assert_eq!((bench.own(), bench.there(), bench.count(CHANGES)), (own.clone(), there.clone(), 0), "{here}");
            assert!(!state::load(&bench.paths, SITE).unwrap().approved, "{here}");
        }
        let expected = if here { ("17", None) } else { ("30", Some(Step::ToOwn(3))) };
        assert_eq!(bench.step(expected.0), expected.1, "the new preview");
        let bench = bench.synced();
        assert!(bench.hub.view().approved && !bench.hub.view().preview_changed);
        assert_ne!(bench.own(), own);
    }
}

/// Another mark or version of an entry over there is no other preview.
#[test]
fn a_start_does_not_mind_what_the_preview_does_not_show() {
    let bench = bench("vorschau-gleich").connected();
    bench.hangar(RICH);
    bench.double.put("30", "PLEDGE", 1, &[], false, false);
    bench.start();
    bench.double.put("30", "PLEDGE", 1, &["Brummer"], true, false);
    bench.hub.pass_now().unwrap();
    assert!(bench.hub.view().approved && !bench.hub.view().preview_changed);
    assert_eq!(bench.own_names(), ["300i", "Gladius"]);
}

/// A pass that could not do everything is no sync: the time of the last one stays and the failure is shown.
#[test]
fn a_sync_that_gets_nowhere_is_a_failure() {
    let bench = bench("kein-ende").connected();
    bench.hangar(RICH);
    let conflict = json!({"results": [{"index": 0, "result": "conflict", "id": "x"}]});
    (0..3).for_each(|_| bench.double.fault(CHANGES, Fault::Answer(200, conflict.clone(), None)));
    bench.start();
    assert_eq!(bench.hub.pass_now().unwrap_err().code, crate::kartell::E_UNFINISHED);
    let view = bench.hub.view();
    assert_eq!((view.last_sync, view.error.map(|e| e.code)), (None, Some(crate::kartell::E_UNFINISHED)));
    assert_eq!(bench.step("17"), Some(Step::ToWeb(2)));
    assert!(!lock(&bench.hub.engine.wishes).halted, "tried again by itself");
    bench.hub.pass_now().unwrap();
    assert!(bench.hub.view().last_sync.is_some() && bench.hub.view().error.is_none());
    // An open question is no failure.
    bench.hangar("");
    bench.hub.pass_now().unwrap();
    assert_eq!(bench.step("17"), Some(Step::AskWeb));
}

/// A website that wants lower counts confirmed as well gets the yes of the member; one that wants it for ships that
/// are only added is refused as wrong.
#[test]
fn a_confirmation_without_a_removal_runs_into_no_loop() {
    let refusal = || Fault::Answer(409, json!({"code": "CONFIRM_REMOVALS"}), None);
    let bench = bench("gesenkt").connected();
    bench.hangar(RICH);
    let bench = bench.synced();
    bench.hangar(r#"{"name": "300i", "hersteller": "Origin Jumpworks", "herkunft": "pledge"}"#);
    bench.hub.pass_now().unwrap();
    bench.answer(None, Choice::Follow);
    bench.double.fault(CHANGES, refusal());
    let sent = bench.count(CHANGES);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.to_confirm(), bench.count(CHANGES)), (Some(1), sent + 1));
    bench.confirm(true);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.to_confirm(), bench.there()), (None, vec![there("17", "PLEDGE", 1)]));
    assert_eq!(bench.double.bodies(CHANGES).last().unwrap()["confirmRemovals"], true);
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    bench.double.fault(CHANGES, refusal());
    assert_eq!(bench.hub.pass_now().unwrap_err().code, crate::kartell::E_REQUEST);
}

/// One empty list in between forgets nothing: the open question stays one, also after a removal that got lost.
#[test]
fn an_empty_list_in_between_brings_no_ship_back() {
    for lost in [false, true] {
        let bench = bench(if lost { "leer-verloren" } else { "leer-dazwischen" }).connected();
        bench.hangar(&format!("{RICH}, {GLADIUS}"));
        let bench = bench.synced();
        bench.hangar(RICH);
        bench.hub.pass_now().unwrap();
        if lost {
            bench.answer(Some("30"), Choice::Follow);
            lose(&bench, &Fault::Unsent);
            assert!(bench.hub.pass_now().is_err());
            // The program was started again: the answer is gone.
            lock(&bench.hub.engine.memory).answers.clear();
        }
        bench.double.fault("/me/hangar", Fault::Answer(200, json!({"entries": []}), None));
        bench.hub.pass_now().unwrap();
        bench.hub.pass_now().unwrap();
        assert_eq!((bench.own_names(), bench.step("30")), (vec!["300i".to_string()], Some(Step::AskWeb)), "{lost}");
        assert_eq!(bench.there().len(), 2);
    }
}

/// Two types of the website with the same name: a ship taken over keeps its type, and taken away it is a question.
#[test]
fn a_ship_taken_over_keeps_its_type_beside_one_of_the_same_name() {
    let bench = bench("zwilling").connected();
    let _ = bench.double.clone().with_type("30b", "Gladius", "Aegis Dynamics", "");
    bench.double.put("30b", "PLEDGE", 1, &[], false, false);
    bench.hangar(RICH);
    let bench = bench.synced();
    assert_eq!((bench.own_names().len(), bench.step("30b")), (2, Some(Step::Equal)));
    bench.hangar(RICH);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.own_names(), bench.step("30b")), (vec!["300i".to_string()], Some(Step::AskWeb)));
}

/// A click answers what the member had in view: a question that came up behind it stays open.
#[test]
fn an_answer_to_an_older_view_leaves_the_newer_question() {
    let bench = bench("alte-ansicht").connected();
    bench.hangar(&format!("{RICH}, {GLADIUS}"));
    let bench = bench.synced();
    bench.hangar(RICH);
    bench.hub.pass_now().unwrap();
    let seen = bench.hub.view().comparison.unwrap();
    bench.hangar("");
    bench.hub.pass_now().unwrap();
    bench.hub.answer(&seen, None, Choice::Follow);
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.there(), bench.step("17")), (vec![there("17", "PLEDGE", 2)], Some(Step::AskWeb)));
    // The same for the many removals the website asks about.
    lock(&bench.hub.engine.memory).asked = ["17".to_string(), "99".into()].into();
    bench.hub.confirm_removals(&Removals { ships: 1, types: ["99".to_string()].into() }, true);
    let memory = lock(&bench.hub.engine.memory);
    assert_eq!((memory.asked.len(), memory.confirmed.len()), (1, 1));
    assert!(memory.asked.contains("17"));
}

/// A ship rented in the game is never read: it is no ship that is gone over there, it is neither taken over nor asked
/// about, and it stays on the website, also beside an own ship of the same type.
#[test]
fn a_rented_ship_is_never_missed_nor_touched() {
    let bench = bench("gemietet").connected();
    bench.hangar(RICH);
    bench.double.put("30", RENTED, 1, &["Leihgabe"], false, false);
    bench.double.put("17", RENTED, 1, &[], false, false);
    bench.double.put("17", "PLEDGE", 2, &[], false, false);
    let rented = |bench: &Bench| {
        let all = bench.double.entries().into_iter();
        all.filter(|e| e.acquisition == RENTED).collect::<Vec<_>>()
    };
    let before = rented(&bench);
    let bench = bench.synced();
    for _ in 0..3 {
        bench.hub.pass_now().unwrap();
        let comparison = bench.hub.view().comparison.unwrap();
        assert_eq!(comparison.counted(Group::Questions), Counted::default());
        assert_eq!((bench.step("17"), bench.step("30")), (Some(Step::Equal), None));
        assert_eq!((bench.own_names(), rented(&bench)), (vec!["300i".to_string()], before.clone()));
    }
    assert_eq!(bench.count(CHANGES), 0);
}

/// A ship both sides had that the member enters as rented over there is no longer read. That looks like one removed
/// there: it is a question, and without an answer nothing goes on either side.
#[test]
fn a_ship_that_becomes_a_rented_one_goes_nowhere_without_an_answer() {
    let bench = bench("wird-gemietet").connected();
    bench.hangar(RICH);
    let bench = bench.synced();
    bench.double.drop_type("17");
    bench.double.put("17", RENTED, 2, &[], false, false);
    bench.double.put("30", "PLEDGE", 1, &[], false, false);
    bench.double.forget_requests();
    for _ in 0..2 {
        bench.hub.pass_now().unwrap();
        assert_eq!(bench.step("17"), Some(Step::AskOwn));
        assert_eq!((bench.own_names(), bench.count(CHANGES)), (vec!["300i".into(), "Gladius".into()], 0));
    }
    assert_eq!(bench.there(), [there("17", RENTED, 2), there("30", "PLEDGE", 1)]);
}

/// More than one request holds goes out in several, and all arrive.
#[test]
fn more_than_two_hundred_ships_go_in_several_requests() {
    let bench = bench("mehr-als-200");
    let mut ships = Vec::new();
    for n in 0..230 {
        let _ = bench.double.clone().with_type(&format!("t{n}"), &format!("Testschiff {n:03}"), "Testwerft", "");
        ships.push(format!(r#"{{"name": "Testschiff {n:03}", "hersteller": "Testwerft", "herkunft": "pledge"}}"#));
    }
    let bench = bench.connected();
    bench.hangar(&ships.join(","));
    let bench = bench.synced();
    let sizes: Vec<usize> = bench.double.bodies(CHANGES).iter().map(|b| b["ops"].as_array().unwrap().len()).collect();
    assert_eq!((sizes, bench.there().len()), (vec![200, 30], 230));
    // Connecting, the preview and the first sync together stay below what the website takes in a minute.
    assert!(bench.double.requests().len() <= 12, "{}", bench.double.requests().len());
}

/// Disconnecting leaves the ships on both sides; the next connection starts with the preview.
#[test]
fn after_disconnecting_the_preview_comes_first_again() {
    let bench = bench("neu-verbinden").connected();
    bench.hangar(RICH);
    let bench = bench.synced();
    let (own, there) = (bench.own(), bench.there());
    bench.hub.disconnect_now();
    assert_eq!((bench.own(), bench.there()), (own, there));
    bench.double.set_token(TOKEN);
    let bench = bench.connected();
    bench.hangar("");
    bench.hub.pass_now().unwrap();
    assert!(!bench.hub.view().approved && bench.own().is_empty());
    assert_eq!(bench.step("17"), Some(Step::ToOwn(2)));
}

/// A change of the hangar starts a pass a minute later, a pass's own write does not.
#[test]
fn a_change_of_the_own_hangar_is_taken_along_a_minute_later() {
    let bench = bench("melder").connected();
    lock(&SAVED).push((data_folder(&bench.paths), Arc::downgrade(&bench.hub.engine)));
    let changed = || lock(&bench.hub.engine.wishes).changed;
    let file = bench.paths.app_file(hangar::FILE);
    bench.double.put("30", "PLEDGE", 1, &[], false, false);
    bench.start();
    bench.hub.pass_now().unwrap();
    assert_eq!((bench.own_names(), changed()), (vec!["Gladius".to_string()], None), "written by the pass");
    let mut data = hangar::load(&file);
    assert!(hangar::add_ship(&mut data, "300i", "Origin Jumpworks", hangar::PLEDGE, &Default::default()));
    assert!(hangar::save(&file, &mut data));
    let first = changed().expect("noted");
    std::thread::sleep(Duration::from_millis(5));
    assert!(hangar::save(&file, &mut data));
    assert_eq!(changed(), Some(first), "collected from the first change on");
    let due = lock(&bench.hub.engine.wishes).due();
    assert!((due - first - AFTER_CHANGE).abs() < 0.001, "{due} {first}");
    bench.hub.pass_now().unwrap();
    assert_eq!((changed(), bench.there().len()), (None, 2));
    store_saved(&bench.paths.app_file("lager.json"));
    assert_eq!(changed(), None, "another file");
}
