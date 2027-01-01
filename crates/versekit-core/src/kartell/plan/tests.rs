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
use crate::kartell::compare::OwnShip;

fn entry(id: &str, acquisition: Acquisition, count: u32, names: &[&str]) -> WebEntry {
    WebEntry {
        id: id.into(),
        version: 7,
        ship_type: "17".into(),
        acquisition,
        count,
        names: names.iter().map(|n| (*n).to_string()).collect(),
        loaner: false,
    }
}

fn row(own: Option<(Acquisition, u32)>, web: Vec<WebEntry>, step: Step) -> Row {
    let own = own.map(|(acquisition, count)| OwnShip {
        index: 0,
        name: "300i".into(),
        maker: "Origin Jumpworks".into(),
        game_class: String::new(),
        count,
        acquisition,
        sent: true,
    });
    Row { type_id: "17".into(), name: "300i".into(), maker: "Origin Jumpworks".into(), own, web, step }
}

fn answered(own: u32, web: u32, choice: Choice) -> Answers {
    [("17".to_string(), Answer { own, web, entries: vec![("a".into(), 7)], choice })].into()
}

#[test]
fn a_question_does_nothing_without_an_answer_for_the_very_numbers() {
    let asks = row(Some((Acquisition::Pledge, 1)), vec![entry("a", Acquisition::Pledge, 3, &[])], Step::AskWeb);
    assert_eq!(todo(&asks, &Answers::new()), Todo::Nothing);
    assert_eq!(todo(&asks, &answered(1, 2, Choice::Follow)), Todo::Nothing, "the numbers changed since");
    assert_eq!(todo(&asks, &answered(0, 3, Choice::Follow)), Todo::Nothing);
    assert_eq!(todo(&asks, &answered(1, 3, Choice::Follow)), Todo::WebLess(2));
    let mut changed = asks.clone();
    changed.web[0].version = 8;
    assert_eq!(todo(&changed, &answered(1, 3, Choice::Follow)), Todo::Nothing, "the entry changed since");
    assert_eq!(todo(&asks, &answered(1, 3, Choice::Keep)), Todo::OwnMore(2));
    let asks = row(Some((Acquisition::Pledge, 3)), vec![entry("a", Acquisition::Pledge, 1, &[])], Step::AskOwn);
    assert_eq!(todo(&asks, &answered(3, 1, Choice::Follow)), Todo::OwnLess(2));
    assert_eq!(todo(&asks, &answered(3, 1, Choice::Keep)), Todo::WebMore(2));
    for step in [Step::Equal, Step::StaysHere, Step::LeftOut, Step::Refused] {
        assert_eq!(todo(&Row { step, ..asks.clone() }, &answered(3, 1, Choice::Follow)), Todo::Nothing, "{step:?}");
    }
}

/// The way of acquiring over there is never changed: more ships get an entry of their own.
#[test]
fn more_ships_go_into_the_entry_of_their_way_of_acquiring() {
    let known = row(Some((Acquisition::Pledge, 3)), vec![entry("a", Acquisition::Pledge, 1, &["Eins"])], Step::Equal);
    let set =
        |acquisition, count, version| Op::Set { ship_type: "17".into(), acquisition, count, version, names: None };
    assert_eq!(more(&known, 2), set(Acquisition::Pledge, 3, Some(7)));
    let unknown = row(Some((Acquisition::Pledge, 2)), vec![entry("a", Acquisition::Unknown, 1, &[])], Step::Equal);
    assert_eq!(more(&unknown, 1), set(Acquisition::Pledge, 1, None));
    let listed = row(Some((Acquisition::Unknown, 2)), vec![entry("a", Acquisition::Pledge, 1, &[])], Step::Equal);
    assert_eq!(more(&listed, 1), set(Acquisition::Unknown, 1, None));
}

#[test]
fn fewer_ships_take_the_entries_that_are_not_given_first_and_keep_the_oldest_names() {
    let web = vec![
        entry("p", Acquisition::Pledge, 3, &["Eins", "Zwei", "Drei"]),
        entry("i", Acquisition::InGame, 1, &[]),
        entry("u", Acquisition::Unknown, 1, &["Vier"]),
    ];
    let row = row(Some((Acquisition::Pledge, 2)), web, Step::AskWeb);
    let ops = less(&row, 3);
    let removed = |id: &str| Op::Remove { ship_type: "17".into(), id: id.into(), version: 7 };
    assert_eq!(ops[..2], [removed("u"), removed("i")]);
    assert_eq!(
        ops[2..],
        [Op::Set {
            ship_type: "17".into(),
            acquisition: Acquisition::Pledge,
            count: 2,
            version: Some(7),
            names: Some(vec!["Eins".into(), "Zwei".into()]),
        }]
    );
    let Op::Set { names, .. } = &less(&Row { web: vec![entry("p", Acquisition::Pledge, 3, &["Eins"])], ..row }, 1)[0]
    else {
        panic!("one ship goes, the entry stays")
    };
    assert_eq!(*names, None, "the names still fit and are left alone");
}

/// Everything that is ever sent, against the fixed list of the contract.
#[test]
fn a_request_holds_the_fields_of_the_contract_and_no_other() {
    let all = [
        Op::Set {
            ship_type: "17".into(),
            acquisition: Acquisition::Pledge,
            count: 2,
            version: None,
            names: Some(vec!["Eins".into()]),
        },
        Op::Remove { ship_type: "17".into(), id: "a".into(), version: 7 },
    ];
    let sent: Value = serde_json::from_slice(&body(&all, true)).unwrap();
    let keys = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<std::collections::BTreeSet<_>>();
    let these = |names: &[&str]| names.iter().map(|n| (*n).to_string()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(keys(&sent), these(&["confirmRemovals", "dryRun", "ops"]));
    assert_eq!(keys(&sent["ops"][0]), these(&["acquisition", "count", "names", "op", "shipTypeId", "version"]));
    assert_eq!(keys(&sent["ops"][1]), these(&["id", "op", "version"]));
}

#[test]
fn an_answer_that_misses_a_result_or_names_another_is_refused() {
    let result = |index: u64, result: &str| json!({"index": index, "result": result, "id": "a"});
    let good = json!({"results": [result(0, "applied"), result(1, "unchanged"), result(2, "conflict"),
                                  result(3, "unknown_type"), result(4, "not_allowed")]});
    use Outcome::{Conflict, Done, Refused};
    assert_eq!(outcomes(&good, 5).unwrap(), [Done, Done, Conflict, Refused, Refused]);
    assert!(outcomes(&good, 4).is_err() && outcomes(&json!({}), 0).is_err());
    assert!(outcomes(&json!({"results": [result(1, "applied")]}), 1).is_err());
    assert!(outcomes(&json!({"results": [result(0, "vielleicht")]}), 1).is_err());
}
