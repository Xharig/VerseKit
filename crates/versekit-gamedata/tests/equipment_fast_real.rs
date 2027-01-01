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

//! The items, ships and manufacturers of the fast (values-only) queries against those of the checked queries, on the
//! game data of `VERSEKIT_CHANNEL_FOLDER` or the installed game. The loadouts are compared by the program itself
//! (`slot_check`).
//!
//! ```text
//! cargo test --release -p versekit-gamedata --test equipment_fast_real -- --ignored --nocapture
//! ```

#[path = "../src/test_needs.rs"]
mod needs;

use std::collections::BTreeMap;

use serde_json::{Value, json};
use versekit_gamedata::GameData;

/// The rows of `list` by GUID, each with only the fields the readers of the slot files take.
fn rows(catalog: &Value, list: &str, fields: &[&str]) -> BTreeMap<String, Value> {
    catalog[list]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let mut taken = serde_json::Map::new();
            for field in fields {
                let value = match *field {
                    "name" => json!({"key": row["name"]["key"], "en": row["name"]["en"]}),
                    // A list without entries and none are the same to the readers.
                    "tags" => Value::from(row["tags"].as_array().cloned().unwrap_or_default()),
                    other => row[other].clone(),
                };
                taken.insert((*field).to_string(), value);
            }
            Some((row["guid"].as_str()?.to_string(), Value::Object(taken)))
        })
        .collect()
}

/// Every row only one side has and every row that differs, one line each.
fn differences(checked: &BTreeMap<String, Value>, fast: &BTreeMap<String, Value>) -> Vec<String> {
    let mut found: Vec<String> = checked
        .iter()
        .filter_map(|(guid, row)| match fast.get(guid) {
            None => Some(format!("{guid}: only in the checked reading: {row}")),
            Some(other) if other != row => Some(format!("{guid}: checked {row}, fast {other}")),
            Some(_) => None,
        })
        .collect();
    let extra = fast.iter().filter(|(guid, _)| !checked.contains_key(*guid));
    found.extend(extra.map(|(guid, row)| format!("{guid}: only in the fast reading: {row}")));
    found
}

#[test]
#[ignore = "reads the game data twice"]
fn the_fast_reading_gives_the_items_ships_and_manufacturers_of_the_checked_one() {
    let Some(folder) = needs::game_folder() else { return };
    let game = GameData::open(folder).unwrap();
    let checked = game.slot_catalog_one_at_a_time().unwrap();
    let fast = game.slot_catalog_side_by_side().unwrap();
    let lists: [(&str, &[&str]); 4] = [
        (
            "ships",
            &["className", "name", "manufacturerGuid", "playability", "cargoScu", "cargoGridsWithIssue", "insurance"],
        ),
        ("items", &["className", "name", "type", "subType", "size", "grade", "tags"]),
        ("manufacturers", &["name"]),
        ("shipStoreSlugs", &["storeName"]),
    ];
    let mut wrong = Vec::new();
    for (list, fields) in lists {
        // The store names are rows by the GUID of their ship.
        let key = |catalog: &Value| {
            let mut catalog = catalog.clone();
            for row in catalog["shipStoreSlugs"].as_array_mut().into_iter().flatten() {
                row["guid"] = row["shipGuid"].clone();
            }
            catalog
        };
        let (one, other) = (rows(&key(&checked), list, fields), rows(&key(&fast), list, fields));
        println!("{list}: {} checked, {} fast", one.len(), other.len());
        if one.is_empty() {
            wrong.push(format!("{list}: nothing read"));
        }
        let found = differences(&one, &other);
        println!("{list}: {} differences", found.len());
        wrong.extend(found.into_iter().take(20).map(|line| format!("{list} {line}")));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Counter-probe without the game data: a changed and a missing row are both named.
#[test]
fn a_changed_and_a_missing_row_are_named() {
    let checked = json!({"items": [{"guid": "a", "size": 2, "tags": []}, {"guid": "b", "size": 1}]});
    let same = json!({"items": [{"guid": "a", "size": 2}, {"guid": "b", "size": 1, "tags": []}]});
    let other = json!({"items": [{"guid": "a", "size": 3}]});
    let fields = ["size", "tags"];
    assert!(differences(&rows(&checked, "items", &fields), &rows(&same, "items", &fields)).is_empty());
    assert_eq!(differences(&rows(&checked, "items", &fields), &rows(&other, "items", &fields)).len(), 2);
}
