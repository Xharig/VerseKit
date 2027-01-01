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
use crate::jsonio::{Value, loads};

fn own(ships: &str) -> Vec<OwnShip> {
    let text = format!(r#"{{"format": 2, "schiffe": [{ships}]}}"#);
    let Ok(Value::Object(data)) = loads(&text) else { panic!("{text}") };
    own_ships(&data)
}

fn kind(id: &str, name: &str, maker: &str, class: &str) -> ShipType {
    ShipType { id: id.into(), name: name.into(), maker: maker.into(), game_class: class.into() }
}

fn entry(ship_type: &str, acquisition: Acquisition, count: u32) -> WebEntry {
    WebEntry {
        id: format!("e-{ship_type}-{}", acquisition.code()),
        version: 1,
        ship_type: ship_type.into(),
        acquisition,
        count,
        names: Vec::new(),
        loaner: false,
    }
}

fn types() -> Vec<ShipType> {
    vec![
        kind("17", "300i", "Origin Jumpworks", ""),
        kind("20", "Carrack", "Anvil Aerospace", ""),
        kind("21", "Carrack Expedition", "Anvil Aerospace", ""),
        kind("30", "Gladius", "Aegis Dynamics", ""),
    ]
}

fn agreed(list: &[(&str, u32)]) -> BTreeMap<String, Agreed> {
    list.iter().map(|(id, count)| ((*id).to_string(), Agreed { count: *count, name: "x".into(), own: None })).collect()
}

const PLEDGE_300: &str = r#"{"name": "300i", "hersteller": "Origin Jumpworks", "herkunft": "pledge"}"#;

/// The same ship as a pledge here and without a way of acquiring there is one ship.
#[test]
fn another_way_of_acquiring_makes_no_second_ship() {
    for there in [Acquisition::Unknown, Acquisition::Pledge, Acquisition::InGame] {
        let found = compare(&own(PLEDGE_300), &[entry("17", there, 1)], &types(), &BTreeMap::new());
        assert_eq!(found.rows.len(), 1);
        assert_eq!(found.rows[0].step, Step::Equal, "{there:?}");
        assert_eq!(
            (found.counted(Group::ToOwn), found.counted(Group::ToWeb)),
            (Counted::default(), Counted::default())
        );
    }
}

#[test]
fn both_ways_of_acquiring_there_count_together() {
    let two = r#"{"name": "300i", "hersteller": "Origin Jumpworks", "herkunft": "pledge", "stuecke": [{}, {}]}"#;
    let web = [entry("17", Acquisition::Pledge, 1), entry("17", Acquisition::InGame, 1)];
    let found = compare(&own(two), &web, &types(), &BTreeMap::new());
    assert_eq!((found.rows[0].own_count(), found.rows[0].web_count()), (2, 2));
    assert_eq!(found.counted(Group::Equal), Counted { types: 1, ships: 2 });
}

#[test]
fn without_an_agreed_number_the_side_with_fewer_is_filled_up() {
    let web = [entry("30", Acquisition::Pledge, 2)];
    let found = compare(&own(PLEDGE_300), &web, &types(), &BTreeMap::new());
    assert_eq!(found.counted(Group::ToOwn), Counted { types: 1, ships: 2 });
    assert_eq!(found.counted(Group::ToWeb), Counted { types: 1, ships: 1 });
    assert_eq!(found.counted(Group::Questions), Counted::default());
}

/// Every way a number can go: what grew is carried over, what shrank is asked about.
#[test]
fn a_side_that_lost_ships_is_a_question_and_never_a_removal() {
    for (here, there, before, want) in [
        (0, 1, None, Step::ToOwn(1)),
        (1, 0, None, Step::ToWeb(1)),
        (0, 1, Some(1), Step::AskWeb),
        (1, 0, Some(1), Step::AskOwn),
        (1, 3, Some(2), Step::AskWeb),
        (3, 1, Some(2), Step::AskOwn),
        (2, 3, Some(2), Step::ToOwn(1)),
        (4, 2, Some(2), Step::ToWeb(2)),
        (0, 1, Some(0), Step::ToOwn(1)),
        (1, 1, Some(5), Step::Equal),
        (0, 0, Some(2), Step::Equal),
    ] {
        assert_eq!(step(here, there, before), want, "{here} {there} {before:?}");
    }
}

/// An empty list of the website against a remembered state: every ship is a question, none is removed or sent again.
#[test]
fn an_empty_website_asks_about_everything() {
    let found = compare(&own(PLEDGE_300), &[], &types(), &agreed(&[("17", 1)]));
    assert_eq!(found.rows[0].step, Step::AskOwn);
    assert_eq!(found.counted(Group::ToWeb), Counted::default());
}

#[test]
fn a_loaner_is_neither_taken_nor_counted() {
    let mut loaner = entry("30", Acquisition::Pledge, 1);
    loaner.loaner = true;
    let mut unknown = entry("999", Acquisition::Pledge, 1);
    unknown.loaner = true;
    let found = compare(&[], &[loaner, unknown], &types(), &BTreeMap::new());
    assert_eq!(found, Comparison::default());
}

/// A ship known from the Basetool only and a vehicle that comes with another ship never go out, and what the website
/// has of them brings no second one in.
#[test]
fn what_never_goes_out_stays_here_and_is_not_doubled() {
    for origin in ["basetool", "katalog"] {
        let ship = format!(r#"{{"name": "Gladius", "hersteller": "Aegis Dynamics", "herkunft": "{origin}"}}"#);
        let alone = compare(&own(&ship), &[], &types(), &BTreeMap::new());
        assert_eq!(alone.rows[0].step, Step::StaysHere, "{origin}");
        assert_eq!(alone.counted(Group::ToWeb), Counted::default());
        assert_eq!(alone.counted(Group::StaysHere), Counted { types: 1, ships: 1 });
        let both = compare(&own(&ship), &[entry("30", Acquisition::Pledge, 1)], &types(), &BTreeMap::new());
        assert_eq!(both.rows[0].step, Step::Equal, "{origin}");
    }
}

#[test]
fn a_ship_nobody_knows_is_listed_on_its_side() {
    let ship = r#"{"name": "Kruegerhund", "hersteller": "Nobody", "herkunft": "pledge"}"#;
    let found = compare(&own(ship), &[entry("999", Acquisition::Pledge, 2)], &types(), &BTreeMap::new());
    assert!(found.rows.is_empty());
    assert_eq!(found.own_unmatched[0].1, Unmatched::None);
    assert_eq!(found.web_unmatched.len(), 1);
    assert_eq!(found.unmatched(), Counted { types: 2, ships: 3 });
}

/// The internal name leads to a ship the website names otherwise; a name that fits another type counts more.
#[test]
fn the_internal_name_counts_where_the_shown_one_fits_no_other_type() {
    let kinds = [kind("1", "Alpha", "Aegis Dynamics", "AEGS_Gladius"), kind("2", "Sabre", "Aegis Dynamics", "")];
    for (name, type_id) in [("Gladius", "1"), ("Alpha", "1"), ("Sabre", "2")] {
        let ship = format!(
            r#"{{"name": "{name}", "hersteller": "Aegis Dynamics", "herkunft": "pledge", "kurz": "aegs_gladius"}}"#
        );
        let found = compare(&own(&ship), &[], &kinds, &BTreeMap::new());
        assert_eq!((found.rows.len(), found.rows[0].type_id.as_str()), (1, type_id), "{name}");
    }
}

/// Two types of the same name: neither is guessed, and nothing of either comes in.
#[test]
fn a_ship_that_fits_two_types_is_left_alone_with_both() {
    let kinds = [kind("1", "Gladius", "Aegis Dynamics", ""), kind("2", "Gladius", "Aegis Dynamics", "")];
    let ship = r#"{"name": "Gladius", "hersteller": "Aegis Dynamics", "herkunft": "pledge"}"#;
    let web = [entry("1", Acquisition::Pledge, 1)];
    let found = compare(&own(ship), &web, &kinds, &BTreeMap::new());
    assert!(found.rows.is_empty(), "{:?}", found.rows);
    assert_eq!(found.own_unmatched[0].1, Unmatched::Several);
}

#[test]
fn two_own_entries_of_one_type_are_left_alone() {
    let ships = r#"{"name": "Gladius", "hersteller": "Aegis Dynamics", "herkunft": "pledge"},
                   {"name": "Gladius", "hersteller": "Aegis Dynamics", "herkunft": "ingame"}"#;
    let found = compare(&own(ships), &[entry("30", Acquisition::Pledge, 1)], &types(), &BTreeMap::new());
    assert!(found.rows.is_empty());
    assert_eq!(found.own_unmatched.iter().map(|(_, why)| *why).collect::<Vec<_>>(), [Unmatched::Double; 2]);
}

/// A variant is a ship of its own.
#[test]
fn the_plain_ship_does_not_fit_its_variant() {
    let ship = r#"{"name": "Carrack", "hersteller": "Anvil Aerospace", "herkunft": "pledge"}"#;
    let found = compare(&own(ship), &[], &types(), &BTreeMap::new());
    assert_eq!(found.rows.len(), 1, "{found:?}");
    assert_eq!(found.rows[0].type_id, "20");
}

/// The ship types of the list the program brings along, with their real numbers and internal names.
fn listed_types() -> Vec<ShipType> {
    let list: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../daten/schiffe.json")).expect("the list of ships");
    let word = |ship: &serde_json::Value, key: &str| ship[key].as_str().unwrap_or_default().to_string();
    let ships = list["ships"].as_array().expect("ships");
    ships
        .iter()
        .filter(|ship| ship["removed"] != true)
        .map(|ship| ShipType {
            id: ship["id"].to_string(),
            name: word(ship, "name"),
            maker: word(ship, "manufacturer"),
            game_class: word(ship, "gameClass"),
        })
        .collect()
}

/// An own ship with the name and maker of `kind` and an internal name of its own.
fn exported(kind: &ShipType, class: &str) -> OwnShip {
    OwnShip {
        index: 0,
        name: kind.name.clone(),
        maker: kind.maker.clone(),
        game_class: class.into(),
        count: 1,
        acquisition: Acquisition::Pledge,
        sent: true,
    }
}

/// The ATLS GEO comes with the internal name of the plain ATLS out of some exports. Both are matched, each to its own
/// type, and neither counts as double.
#[test]
fn a_variant_with_the_internal_name_of_its_sister_is_matched_by_its_name() {
    let geo = r#"{"name": "ATLS GEO", "hersteller": "ARGO Astronautics", "kurz": "ARGO_ATLS", "herkunft": "pledge"}"#;
    let plain = r#"{"name": "ATLS", "hersteller": "Argo Astronautics", "kurz": "ARGO_ATLS", "herkunft": "pledge"}"#;
    let mut nameless = listed_types();
    for kind in &mut nameless {
        kind.game_class.clear();
    }
    for types in [listed_types(), nameless] {
        for ships in [format!("{geo}, {plain}"), format!("{plain}, {geo}")] {
            let found = compare(&own(&ships), &[], &types, &BTreeMap::new());
            assert_eq!(found.own_unmatched, [], "{ships}");
            let rows: Vec<_> = found.rows.iter().map(|r| (r.type_id.as_str(), r.name.as_str(), r.step)).collect();
            assert_eq!(rows, [("277", "ATLS", Step::ToWeb(1)), ("296", "ATLS GEO", Step::ToWeb(1))]);
        }
    }
}

/// Where name and maker fit several other types the ship stays without a match, and an own name that fits none leaves
/// the internal name to decide.
#[test]
fn a_name_that_fits_several_types_is_not_guessed() {
    let types = [
        kind("1", "ATLS", "Argo Astronautics", "ARGO_ATLS"),
        kind("2", "ATLS GEO", "Argo Astronautics", "ARGO_ATLS_GEO"),
        kind("3", "ATLS GEO", "Argo Astronautics", "ARGO_ATLS_GEO_NEW"),
    ];
    let ship = |name: &str| {
        format!(r#"{{"name": "{name}", "hersteller": "Argo", "kurz": "ARGO_ATLS", "herkunft": "pledge"}}"#)
    };
    let found = compare(&own(&ship("ATLS GEO")), &[], &types, &BTreeMap::new());
    assert_eq!(found.rows, []);
    assert_eq!(found.own_unmatched.iter().map(|(_, why)| *why).collect::<Vec<_>>(), [Unmatched::Several]);
    let found = compare(&own(&ship("Mein Lader")), &[], &types, &BTreeMap::new());
    assert_eq!(found.rows.iter().map(|r| r.type_id.as_str()).collect::<Vec<_>>(), ["1"]);
}

/// Every ship of the list is matched to its own type: with its own internal name, and with that of a plainer sister.
#[test]
fn every_listed_ship_is_matched_to_its_own_type() {
    let types = listed_types();
    assert!(types.len() > 200, "{}", types.len());
    let (mut wrong, mut sisters) = (Vec::new(), 0);
    for (at, kind) in types.iter().enumerate() {
        let class = kind.game_class.to_lowercase();
        let plainer = types.iter().map(|t| t.game_class.as_str()).filter(|other| {
            !other.is_empty() && class.strip_prefix(&other.to_lowercase()).is_some_and(|rest| rest.starts_with('_'))
        });
        for (n, given) in std::iter::once(kind.game_class.as_str()).chain(plainer).enumerate() {
            sisters += usize::from(n > 0);
            let found = candidates(&exported(kind, given), &types, &BTreeMap::new());
            if found != [at] {
                let found: Vec<&str> = found.iter().map(|i| types[*i].name.as_str()).collect();
                wrong.push(format!("{} with {given:?}: {found:?}", kind.name));
            }
        }
    }
    assert!(sisters > 20, "{sisters}");
    assert_eq!(wrong, Vec::<String>::new(), "{sisters} sisters");
}
