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

//! The makers of all craftable items, from the game data and from scmdb.
//!
//! Run with `cargo test -p versekit-gamedata --test makers_real -- --ignored --nocapture`, with
//! `VERSEKIT_CHANNEL_FOLDER` for another game folder than the installed one. The files of scmdb are fetched.

#[path = "../src/test_needs.rs"]
mod needs;

use std::collections::HashMap;
use std::sync::Arc;

use versekit_core::blueprints;
use versekit_core::catalog_cache::{Blueprint, CatalogCache};
use versekit_core::paths::name_key;
use versekit_gamedata::craft_book::{CraftBook, complete_makers};
use versekit_gamedata::product_table::{self, Line};
use versekit_gamedata::values::GameValues;
use versekit_gamedata::{
    Catalog, GameData, Language, corrections, item_traits, list, scmdb, value_source, values_store,
};

const AGENT: &str = "VerseKit";

/// One line per craftable item: way, tag, name, the maker of the list, the first line of the value table.
fn print(way: &str, values: &GameValues) {
    let book = CraftBook::build(values);
    for item in &book.items {
        let recipe = book.recipe_of(values, item).unwrap();
        let first = values.product(recipe).map(|product| product_table::table(product, &Default::default()));
        let line = match first.as_deref().and_then(<[Line]>::first) {
            Some(Line::Info(text)) => text.clone(),
            _ => String::new(),
        };
        println!("MAKER\t{way}\t{}\t{}\t{}\t{line}", item.tag, item.name, item.manufacturer);
    }
}

#[test]
#[ignore = "reads the game data and fetches the files of scmdb"]
fn the_makers_of_all_craftable_items() {
    let Some(folder) = needs::game_folder() else { return };
    let game = GameData::open(folder).unwrap();
    let texts = game.localization(Language::English).unwrap();
    let mut own = game.values(&texts).unwrap();
    let wanted = game.scmdb_build();
    let theirs = wanted
        .and_then(|build| scmdb::fetch_values(&build, AGENT).ok())
        .unwrap_or_else(|| scmdb::fetch_values(&scmdb::current_build(AGENT).unwrap(), AGENT).unwrap());
    println!("game data {:?}, scmdb {:?}", own.build, theirs.build);
    print("own", &own);
    value_source::fill_gaps(&mut own, &theirs);
    for (way, mut values) in [("filled", own), ("scmdb", theirs)] {
        corrections::apply(&mut values, &corrections::built_in());
        complete_makers(&mut values);
        print(way, &values);
        check(way, &values);
        if way == "filled" {
            let catalog = game.blueprints_corrected(&texts, &corrections::built_in()).unwrap();
            sources(&catalog);
            let fixes = corrections::CatalogFixes::new(&corrections::built_in(), None);
            let forge = game.dataforge_bytes().unwrap();
            let traits = item_traits::from_dataforge(&forge, &texts, &fixes).unwrap();
            for (guid, traits) in &traits {
                println!("TRAIT\t{guid}\t{}", traits.maker);
            }
            let shops: HashMap<&str, &str> =
                traits.iter().map(|(guid, traits)| (guid.as_str(), traits.maker.as_str())).collect();
            blueprint_list(&values, &list::from_game(&catalog, "", None), &shops);
        }
    }
}

/// The products whose description names another maker than their record, with both.
fn sources(catalog: &Catalog) {
    for blueprint in &catalog.blueprints {
        let Some(item) = &blueprint.item else { continue };
        let record = item.manufacturer.as_ref().map_or("", |maker| maker.name.shown()).trim();
        if let Some(described) = item.described_manufacturer.as_deref().filter(|described| *described != record) {
            println!("SOURCE\t{}\t{}\t{described}\t{record}", item.guid, item.name.shown());
        }
    }
}

/// The values an older version kept of the same build are read again once after the update and name the makers then.
#[test]
#[ignore = "reads the game data and fetches the files of scmdb; the game must be closed"]
fn values_kept_before_the_update_get_the_makers_without_a_patch() {
    let Some(folder) = needs::game_folder() else { return };
    let dir = std::env::temp_dir().join(format!("versekit-makers-{}", versekit_core::testdir::run_tag()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(values_store::CACHE_FILE).to_string_lossy().into_owned();
    let start = || values_store::start(Some(&folder), &file, Arc::new(values_store::Runtime::default()));
    assert!(start().rebuild.unwrap().run().is_some());
    let mut kept: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(kept["stamp"]["source"], "archive");
    kept["stamp"]["values_mark"] = 2.into();
    for recipe in kept["values"]["recipes"].as_array_mut().unwrap() {
        recipe.as_object_mut().unwrap().remove("manufacturer");
    }
    for item in kept["values"]["items"].as_object_mut().unwrap().values_mut() {
        if item["manufacturer"] == "Caldera" && item["manufacturer_record"].is_null() {
            item["manufacturer"] = serde_json::Value::Null;
        }
        if item["name"] == "Glacis" {
            item["manufacturer"] = "Origin Jumpworks".into();
        }
        item.as_object_mut().unwrap().remove("described_manufacturer");
    }
    std::fs::write(&file, serde_json::to_vec(&kept).unwrap()).unwrap();
    let makers = |values: &GameValues| {
        let book = CraftBook::build(values);
        ["Novikov Helmet", "Glacis"]
            .map(|name| book.items.iter().find(|item| item.basis == name).unwrap().manufacturer.clone())
    };
    let updated = start();
    assert_eq!(makers(&updated.values.unwrap()), ["", "Origin Jumpworks"], "the kept values are shown meanwhile");
    assert!(updated.rebuild.expect("read again").run().is_some());
    let after = start();
    let values = after.values.unwrap();
    assert_eq!(makers(&values), ["Caldera", "Basilisk"]);
    check("updated", &values);
    assert!(after.rebuild.is_none(), "only once");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Every craftable item against the blueprint list and the shops: all name the same maker, and the catalog of the
/// blueprint list names it by itself wherever it names one. `shops` has the makers by the GUID of the item.
fn blueprint_list(values: &GameValues, catalog: &CatalogCache, shops: &HashMap<&str, &str>) {
    let book = CraftBook::build(values);
    let makers = book.makers();
    let listed: HashMap<&str, &Blueprint> = catalog.blueprints.iter().map(|b| (b.key.as_str(), b)).collect();
    let (mut compared, mut in_shops, mut taken, mut different) = (0, 0, 0, Vec::new());
    for item in &book.items {
        let mut names = vec![("shops", shops.get(item.entity.to_lowercase().as_str()).copied().unwrap_or_default())];
        in_shops += usize::from(!names[0].1.is_empty());
        if let Some(blueprint) = listed.get(name_key(&item.basis).as_str()) {
            compared += 1;
            taken += usize::from(blueprint.maker.is_none() && !item.manufacturer.is_empty());
            names.push(("catalog", blueprint.maker.as_deref().unwrap_or_default()));
            let shown = blueprints::maker(blueprint, &makers).unwrap_or_default();
            if shown != item.manufacturer {
                different.push(format!("{}: {:?} in the list, {shown:?}", item.name, item.manufacturer));
            }
        }
        for (place, name) in names {
            if !name.is_empty() && name != item.manufacturer {
                different.push(format!("{}: {:?} in the list, {name:?} in the {place}", item.name, item.manufacturer));
            }
        }
    }
    println!(
        "{} blueprints in the list, {taken} take their maker from the crafting page; {} items, {compared} compared \
         with the list, {in_shops} with the shops",
        catalog.blueprints.len(),
        book.items.len()
    );
    for line in &different {
        println!("LIST\tother\t{line}");
    }
    assert!(book.items.len() > 1500 && compared > 1500 && in_shops > 1500);
    assert_eq!(different.len(), 0, "{different:#?}");
}

/// The list and the value table name the same maker, and the helmets whose product names none have theirs.
fn check(way: &str, values: &GameValues) {
    let book = CraftBook::build(values);
    let mut named = 0;
    for item in &book.items {
        let Some(product) = values.product(book.recipe_of(values, item).unwrap()) else { continue };
        let lines = product_table::table(product, &Default::default());
        let first = match lines.first() {
            Some(Line::Info(text)) => text.split(" · ").next().unwrap_or_default(),
            _ => "",
        };
        assert!(item.manufacturer.is_empty() || first == item.manufacturer, "{way}: {} shows {first}", item.name);
        let wanted = match item.basis.as_str() {
            "Novikov Helmet" | "Pembroke Helmet" => "Caldera",
            // The description names another maker than the record; scmdb has only the record.
            "Glacis" if way != "scmdb" => "Basilisk",
            name if name.starts_with("DustUp Helmet") => "Kastak Arms",
            _ => continue,
        };
        assert_eq!(item.manufacturer, wanted, "{way}: {}", item.name);
        named += 1;
    }
    assert!(named >= 3, "{way}: {named} helmets found");
}
