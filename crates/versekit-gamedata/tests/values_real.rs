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

//! The game values of a real build: the M5A Cannon S3 against its own records,
//! and the corrections VerseKit adds.
//!
//! Run with `cargo test -p versekit-gamedata --release --test values_real --
//! --ignored --nocapture`. Reading the archive over the network is slow:
//! with `VERSEKIT_DATAFORGE` and `VERSEKIT_GLOBAL_INI` the DataForge and the
//! English `global.ini` kept from it are read instead
//! (`GameData::dataforge_bytes`, `GameData::english_ini_bytes`); otherwise
//! `VERSEKIT_CHANNEL_FOLDER` or the installed game is opened.

#[path = "../src/test_needs.rs"]
mod needs;

use versekit_gamedata::corrections::{self, Outcome};
use versekit_gamedata::values::{GameValues, Stat};
use versekit_gamedata::{GameData, Language, Localization, quality, value_source, values_from_dataforge};

fn values() -> Option<GameValues> {
    if let (Some(dcb), Some(ini)) = (std::env::var_os("VERSEKIT_DATAFORGE"), std::env::var_os("VERSEKIT_GLOBAL_INI")) {
        let texts = Localization::from_files(Language::English, &std::fs::read(ini).unwrap(), None).unwrap();
        return Some(values_from_dataforge(&std::fs::read(dcb).unwrap(), &texts, None).unwrap());
    }
    let game = GameData::open(needs::game_folder()?).unwrap();
    let texts = game.localization(Language::English).unwrap();
    Some(game.values(&texts).unwrap())
}

fn close(value: Option<f64>, expected: f64) -> bool {
    value.is_some_and(|value| (value - expected).abs() < 1e-6 * expected.abs().max(1.0))
}

/// The `DataForge` of the same source as [`values`].
fn dataforge() -> Option<Vec<u8>> {
    if let Some(dcb) = std::env::var_os("VERSEKIT_DATAFORGE") {
        return Some(std::fs::read(dcb).unwrap());
    }
    Some(GameData::open(needs::game_folder()?).unwrap().dataforge_bytes().unwrap())
}

/// The number of the field `wanted` somewhere below `value`.
fn field_below(value: &p4kx_dataforge::Value<'_>, wanted: &str) -> Option<f64> {
    use p4kx_dataforge::Value;
    match value {
        Value::Struct(inner) => inner.fields().iter().find_map(|field| match field.value() {
            Value::Single(number) if field.name() == wanted => number.to_string().parse().ok(),
            below => field_below(below, wanted),
        }),
        Value::Array(items) => items.iter().find_map(|item| field_below(item, wanted)),
        _ => None,
    }
}

/// The energy damage of the round of the M5A Cannon S3, read from its ammunition record.
fn m5a_round_damage(dataforge: &[u8]) -> f64 {
    let forge = p4kx_dataforge::DataForge::open(dataforge).unwrap();
    let record = forge
        .records()
        .find(|record| {
            record.record_path().is_ok_and(|path| path.to_ascii_lowercase().ends_with(".behr_lasercannon_s3_ammo"))
        })
        .expect("the ammunition of the M5A Cannon");
    let mut builder = p4kx_dataforge::TreeBuilder::new();
    let tree = builder.build(&record).unwrap();
    field_below(&p4kx_dataforge::Value::Struct(tree.root().clone()), "DamageEnergy").expect("its energy damage")
}

#[test]
#[ignore = "reads the game data"]
fn the_m5a_cannon_shows_what_the_game_data_say() {
    let (Some(values), Some(dataforge)) = (values(), dataforge()) else { return };
    let damage = m5a_round_damage(&dataforge);
    assert!(damage > 0.0);
    println!("{} recipes, {} items, {} not readable", values.recipes.len(), values.items.len(), values.failed.len());
    let recipe = values.recipe("BP_CRAFT_BEHR_LaserCannon_S3").unwrap();
    let slots = &recipe.tiers[0].slots;
    let names: Vec<&str> = slots.iter().map(|slot| slot.name.as_str()).collect();
    assert_eq!(names, ["Frame", "Emitter", "Aperture Iris"]);
    assert_eq!(slots[0].modifiers[0].property_key, "health_maxhealth");
    assert_eq!((slots[0].modifiers[0].at_start, slots[0].modifiers[0].at_end), (0.9, 1.1));
    assert_eq!(slots[1].modifiers[0].property_key, "weapon_damage");
    assert_eq!((slots[2].modifiers[0].at_start, slots[2].modifiers[0].at_end), (0.95, 1.05));
    let item = values.product(recipe).unwrap();
    assert_eq!(item.name.as_deref(), Some("M5A Cannon"));
    let base = quality::summary(item);
    assert!(close(base.alpha, damage), "{base:?}, the round does {damage}");
    assert!(close(base.fire_rate, 100.0));
    assert!(close(base.range, 1184.0 * 2.03));
    assert!(close(base.health, 1024.0));
    let best = quality::summary(&quality::craft(item, recipe, |_, _| Some(1000.0)).made);
    assert!(close(best.alpha, damage * 1.1));
    assert!(close(best.dps, 100.0 / 60.0 * damage * 1.1));
    assert!(close(best.health, 1024.0 * 1.1));
    assert!(close(best.fire_rate, 100.0));
    assert!(close(best.range, 1184.0 * 2.03));
    // Bought parts and the factory loadout are read as well.
    let shields = values.items.values().filter(|item| item.stat(Stat::ShieldHealth).is_some()).count();
    let guns = values.items.values().filter(|item| item.attach_type.as_deref() == Some("WeaponGun")).count();
    println!("shields {shields}, ship weapons {guns}");
    assert!(shields > 61 && guns > 96);
}

/// The default is 15 seconds as well, so the value is held against the field of the data itself: a reader that
/// loses the float gives 0, and a changed value of the game shows here.
#[test]
#[ignore = "reads the game data"]
fn taking_apart_takes_the_seconds_the_game_data_state() {
    let (Some(values), Some(dataforge)) = (values(), dataforge()) else { return };
    let forge = p4kx_dataforge::DataForge::open(&dataforge).unwrap();
    let record = forge
        .records()
        .find(|record| {
            record.record_path().is_ok_and(|path| path.to_ascii_lowercase().contains("/crafting/blueprints/dismantle/"))
        })
        .expect("the dismantle blueprint");
    let mut builder = p4kx_dataforge::TreeBuilder::new();
    let tree = builder.build(&record).unwrap();
    let stated = field_below(&p4kx_dataforge::Value::Struct(tree.root().clone()), "seconds").expect("its seconds");
    println!("the data state {stated} seconds, read {}", values.dismantle.seconds);
    assert_eq!(stated, 15.0);
    assert_eq!(values.dismantle.seconds, 15);
}

#[test]
#[ignore = "reads the game data"]
fn every_craftable_cooler_power_plant_and_drive_has_its_own_values() {
    let Some(values) = values() else { return };
    for (attach_type, stats) in [
        ("Cooler", &[Stat::CoolingRate][..]),
        ("PowerPlant", &[Stat::PowerOutput][..]),
        ("QuantumDrive", &[Stat::DriveSpeed, Stat::QuantumFuelRequirement][..]),
    ] {
        let parts: Vec<_> = values
            .recipes
            .iter()
            .filter_map(|recipe| values.product(recipe))
            .filter(|item| item.attach_type.as_deref() == Some(attach_type))
            .collect();
        for stat in stats {
            let with: Vec<f64> = parts.iter().filter_map(|item| item.stat(*stat)).collect();
            let low = with.iter().copied().fold(f64::INFINITY, f64::min);
            let high = with.iter().copied().fold(0.0, f64::max);
            println!("{attach_type} {stat:?}: {} of {}, {low} to {high}", with.len(), parts.len());
            assert!(!parts.is_empty() && with.len() == parts.len() && low > 0.0, "{attach_type} {stat:?}");
        }
    }
}

/// The positions the quality belongs to: every slot of every tier has one, none is given twice within a recipe, and
/// the recipes whose slots share a name are counted.
#[test]
#[ignore = "reads the game data"]
fn every_recipe_slot_has_a_position_of_its_own() {
    let Some(values) = values() else { return };
    let (mut shared_names, mut below, mut several, mut tiers) = (Vec::new(), 0, 0, 0);
    for recipe in &values.recipes {
        let mut seen = std::collections::BTreeSet::new();
        let mut shared = false;
        tiers = tiers.max(recipe.tiers.len());
        for (index, tier) in recipe.tiers.iter().enumerate() {
            let mut names = std::collections::HashSet::new();
            for slot in &tier.slots {
                shared |= !names.insert(slot.name.as_str());
                assert!(!slot.positions.is_empty(), "{}: {}", recipe.tag, slot.name);
                several += usize::from(slot.positions.len() > 1);
                for position in &slot.positions {
                    assert_eq!(position.tier as usize, index, "{}", recipe.tag);
                    below += usize::from(position.options.len() > 1);
                    assert!(seen.insert(position), "{}: {position:?} twice", recipe.tag);
                }
            }
        }
        if shared {
            shared_names.push(recipe.tag.as_str());
        }
    }
    println!(
        "{} recipes, most tiers {tiers}; slot names shared in {} recipes; {below} positions below the slot's line, \
         {several} slots with several positions",
        values.recipes.len(),
        shared_names.len()
    );
    println!("{shared_names:?}");
}

#[test]
#[ignore = "reads the game data"]
fn the_corrections_of_versekit_apply() {
    let Some(mut values) = values() else { return };
    let report = corrections::apply(&mut values, &corrections::built_in());
    // The correction of the Polaris shield changes nothing where the game data are right themselves.
    assert!(matches!(report.outcomes[0].1, Outcome::Applied | Outcome::AlreadyRight), "{:?}", report.outcomes[0]);
    assert_eq!(report.outcomes[1].1, Outcome::Marked, "Pioneer cooler");
    let polaris = values.recipe("BP_CRAFT_SHLD_RSI_S04_Polaris_SCItem").expect("the Polaris shield blueprint");
    let shield = values.product(polaris).unwrap_or_else(|| {
        panic!("the meant product {:?} of the Polaris blueprint is no item of the game data", polaris.product)
    });
    assert_eq!(shield.class_name, "SHLD_RSI_S04_Polaris_SCItem");
    assert!(shield.stat(Stat::ShieldHealth).is_some());
    let pioneer = values.recipe("BP_CRAFT_COOL_S04_CNOU_Pioneer").unwrap();
    assert!(pioneer.product_missing);
    assert_eq!(pioneer.corrected[0].raw, "3cf6753c-d69c-4980-a45e-724151407096");
}

#[test]
#[ignore = "reads the game channel and fetches from the network"]
fn the_archive_comes_first_and_scmdb_checks_it() {
    let Some(folder) = needs::var("VERSEKIT_CHANNEL_FOLDER") else { return };
    let loaded = value_source::load(folder, "VerseKit/5.0.0-dev (+https://versekit.xharig.com)").unwrap();
    assert_eq!(loaded.source, value_source::Source::Archive);
    assert!(loaded.scmdb_error.is_none(), "{:?}", loaded.scmdb_error);
    let check = loaded.cross_check.unwrap();
    println!("{} products compared, {} differences: {}", check.products, check.differences(), check.summary());
    assert!(check.products > 1600);
    // scmdb reads the same build by rules of its own, so single values differ. A reading of VerseKit that broke shows
    // as many differences: more than two in a hundred products fail.
    assert!(check.differences() * 50 <= check.products, "{}", check.summary());
}

#[test]
#[ignore = "reads the game channel and fetches from the network"]
fn the_scmdb_error_list_is_fetched() {
    let Some(folder) = needs::game_folder() else { return };
    let build = GameData::open(folder).unwrap().scmdb_build().expect("the build of the game");
    match corrections::fetch_scmdb(&build, "VerseKit/5.0.0-dev (+https://versekit.xharig.com)") {
        Ok(list) => {
            println!("{} corrections for {build}", list.len());
            assert!(list.iter().all(|correction| correction.source == "scmdb"));
        }
        Err(versekit_core::scmdb::FetchError::Missing) => eprintln!("SKIPPED: scmdb has no error list for {build}"),
        Err(error) => panic!("{error:?}"),
    }
}

/// The old choice of a range: the one that holds the quality, else the last one.
fn old_hit<'m>(
    ranges: &[&'m versekit_gamedata::values::Modifier],
    quality: f64,
) -> Option<&'m versekit_gamedata::values::Modifier> {
    ranges
        .iter()
        .find(|range| range.start_quality <= quality && quality <= range.end_quality)
        .or(ranges.last())
        .copied()
}

/// Counts the recipes the quality formula treats differently from before; run before and after a change of
/// `quality::combined` and compare the lines.
#[test]
#[ignore = "reads the game data"]
fn census_of_the_recipes_for_the_quality_formula() {
    use versekit_gamedata::values::ModifierKind;
    let Some(values) = values() else { return };
    let (mut gaps, mut mixed, mut zero, mut duplicate, mut tiers, mut differs) = (0, 0, 0, 0, 0, 0);
    for recipe in &values.recipes {
        if recipe.tiers.len() > 1 {
            tiers += 1;
        }
        if quality::has_duplicate_slot_names(recipe) {
            duplicate += 1;
        }
        let Some(tier) = recipe.tiers.first() else { continue };
        let (mut has_gap, mut has_mixed, mut has_zero, mut has_diff) = (false, false, false, false);
        for slot in &tier.slots {
            let mut keys: Vec<&str> = slot.all_modifiers().map(|m| m.property_key.as_str()).collect();
            keys.sort_unstable();
            keys.dedup();
            for key in keys {
                let ranges: Vec<_> = slot.all_modifiers().filter(|m| m.property_key == key).collect();
                if ranges.iter().any(|r| r.kind != ranges[0].kind) {
                    has_mixed = true;
                }
                if ranges[0].kind == ModifierKind::Multiplier
                    && ranges.iter().any(|r| r.at_start == 0.0 || r.at_end == 0.0)
                {
                    has_zero = true;
                }
                let mut sorted = ranges.clone();
                sorted.sort_by(|a, b| a.start_quality.total_cmp(&b.start_quality));
                let covers = sorted.first().is_some_and(|r| r.start_quality <= 0.0)
                    && sorted.last().is_some_and(|r| r.end_quality >= 1000.0)
                    && sorted.windows(2).all(|w| w[0].end_quality >= w[1].start_quality);
                has_gap |= !covers;
                // Where the old and the new choice differ at some quality in steps of 10.
                for step in 0..=100 {
                    let q = f64::from(step) * 10.0;
                    let new = ranges
                        .iter()
                        .find(|r| r.start_quality <= q && q <= r.end_quality)
                        .or_else(|| ranges.iter().find(|r| q <= r.end_quality))
                        .or(ranges.last())
                        .copied();
                    if old_hit(&ranges, q).map(std::ptr::from_ref) != new.map(std::ptr::from_ref) {
                        has_diff = true;
                    }
                }
            }
        }
        gaps += usize::from(has_gap);
        mixed += usize::from(has_mixed);
        zero += usize::from(has_zero);
        differs += usize::from(has_diff);
    }
    println!(
        "recipes {}: gaps {gaps}, mixed kinds {mixed}, factor 0 {zero}, duplicate slot names {duplicate}, \
         more than one tier {tiers}, range choice differs {differs}",
        values.recipes.len()
    );
}
