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

//! A count of the enemies the real game data expect for the contracts.
//!
//! Run with `VERSEKIT_CHANNEL_FOLDER=<LIVE folder> cargo test -p versekit-gamedata --release --test enemies_real --
//! --ignored --nocapture`; the game must not run. Reads the archive only.

use std::collections::{BTreeMap, HashMap};

use versekit_core::contract_enemies::{self as stored, Entry};
use versekit_gamedata::GameData;
use versekit_gamedata::contract_enemies::{self, Side};

#[test]
#[ignore = "reads the game data"]
fn census_of_the_enemies_of_the_contracts() {
    let game = match std::env::var_os("VERSEKIT_CHANNEL_FOLDER") {
        Some(folder) => GameData::open(folder).unwrap(),
        None => GameData::open_installed().unwrap(),
    };
    let catalog: serde_json::Value = serde_json::from_slice(&game.contract_catalog().unwrap()).unwrap();
    let census = contract_enemies::census(&catalog);
    let mut by_side: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (name, (side, count)) in &census {
        let entry = by_side.entry(format!("{side:?}")).or_default();
        *entry = (entry.0 + 1, entry.1 + count);
        if *side == Side::Unclear {
            println!("unclear: {name} ({count})");
        }
    }
    println!("variables by side (variables, links): {by_side:?}");
    let per_title = contract_enemies::of_contracts(&catalog, &HashMap::new());
    let with: Vec<_> = per_title.iter().filter(|(_, enemies)| enemies.is_some()).collect();
    println!("contract titles: {}, with enemies: {}", per_title.len(), with.len());
    let (mut ships, mut classes, mut unknown, mut places, mut groups_max, mut sections_many) = (0, 0, 0, 0, 0, 0);
    for (_, enemies) in &with {
        let enemies = enemies.as_ref().unwrap();
        sections_many += usize::from(enemies.sections.len() > 1);
        for section in &enemies.sections {
            groups_max = groups_max.max(section.waves.len());
            for slot in section.waves.iter().flat_map(|wave| &wave.slots) {
                places += 1;
                let named = slot.choices.iter().all(|mark| mark.ship.is_some());
                let strong = slot.choices.iter().all(|mark| mark.ship.is_some() || mark.class.is_some());
                match (named, strong) {
                    (true, _) => ships += 1,
                    (_, true) => classes += 1,
                    _ => unknown += 1,
                }
            }
        }
    }
    println!(
        "places: {places} (all choices with a model: {ships}, with a model or a class: {classes}, some unknown: {unknown})"
    );
    println!("titles with several sections: {sections_many}, most groups in a section: {groups_max}");
    let table = stored::table(&per_title);
    let spread =
        table.iter().filter(|(_, value)| matches!(stored::entry_from(value), Some(Entry::Spread { .. }))).count();
    println!("table rows: {}, of them spans between contracts of a title: {spread}", table.len());
    assert!(!with.is_empty(), "no enemies read");
    assert!(
        census.values().any(|(side, _)| *side == Side::Foe) && census.values().any(|(side, _)| *side == Side::Friend)
    );
}
