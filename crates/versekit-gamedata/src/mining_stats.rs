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

//! The values of the mining equipment as the item `stats` of the catalog of format 2 held them, read from the
//! DataForge: `miningLaser` (`SEntityComponentMiningLaserParams`), `miningModifier` (the mining modifiers of
//! `EntityComponentAttachableModifierParams`) and, for a mining laser, `weapon.fireActions` (the fire actions of
//! `SCItemWeaponComponentParams`, sequences and parallel actions unfolded). The catalog rows of the items of p4kx 0.5
//! carry no such values; `ship_slots::mining_file` reads them from here.
//!
//! Each value is the authored one: a modifier is the `value` of its `FloatModifierMultiplicative`, a 32-bit float the
//! shortest decimal that gives it back ([`crate::fields::number`]).

use std::collections::HashMap;

use p4kx_dataforge::{DataForge, StructValue, TreeBuilder, Value};
use serde_json::{Map, Value as Json};

use crate::fields::{boolean, component, elements, integer, number, reference, structs, structure, text};

/// The record path part of the items whose values are read (the filter the catalog of the parts had).
const ITEMS: &str = "entities/scitem";

const LASER_MODIFIER: &str = "ItemMiningModifierParams";
const ROCK_MODIFIER: &str = "ItemMineableRockModifierParams";
const FILTER_MODIFIER: &str = "MiningFilterItemModifierParams";
const WEAPON_MODIFIER: &str = "ItemWeaponModifiersParams";

/// The fields of a damage struct, in the order of the catalog.
const DAMAGE_FIELDS: [(&str, &str); 6] = [
    ("physical", "DamagePhysical"),
    ("energy", "DamageEnergy"),
    ("distortion", "DamageDistortion"),
    ("thermal", "DamageThermal"),
    ("biochemical", "DamageBiochemical"),
    ("stun", "DamageStun"),
];

/// How deep a damage struct is searched below its field.
const DEPTH: usize = 16;

/// The `stats` of every item below [`ITEMS`] that is a mining laser or holds a mining modifier, by its GUID in lower
/// case.
pub fn read(forge: &DataForge<'_>) -> HashMap<String, Json> {
    let mut builder = TreeBuilder::new();
    let mut found = HashMap::new();
    for record in forge.records() {
        let (Ok("EntityClassDefinition"), Ok(path)) = (record.type_name(), record.record_path()) else { continue };
        if !path.to_ascii_lowercase().contains(ITEMS) {
            continue;
        }
        let Ok(tree) = builder.build(&record) else { continue };
        let laser = component(&tree, "SEntityComponentMiningLaserParams");
        let modifier = component(&tree, "EntityComponentAttachableModifierParams").and_then(modifier_block);
        if laser.is_none() && modifier.is_none() {
            continue;
        }
        let mut stats = Map::new();
        if let Some(laser) = laser {
            stats.insert("miningLaser".into(), laser_block(laser));
            if let Some(weapon) = component(&tree, "SCItemWeaponComponentParams") {
                let mut actions = Vec::new();
                for action in elements(Some(weapon), "fireActions") {
                    if let Value::Struct(action) = action {
                        collect(action, &mut actions);
                    }
                }
                let mut block = Map::new();
                block.insert("fireActions".into(), Json::Array(actions));
                stats.insert("weapon".into(), Json::Object(block));
            }
        }
        if let Some(modifier) = modifier {
            stats.insert("miningModifier".into(), modifier);
        }
        found.insert(tree.guid().to_string().to_ascii_lowercase(), Json::Object(stats));
    }
    found
}

fn json_number(value: Option<f64>) -> Json {
    value.map_or(Json::Null, Json::from)
}

/// The `value` of the `FloatModifierMultiplicative` the field `name` of `parent` holds.
fn modifier(parent: Option<&StructValue<'_>>, name: &str) -> Json {
    json_number(number(structure(parent, name), "value"))
}

fn lifetime(parent: &StructValue<'_>) -> Json {
    json_number(number(structure(Some(parent), "modifierLifetime"), "lifetime"))
}

/// The changes of a mining modifier struct (`miningLaserModifiers`, `MiningLaserModifier`); `null` without one.
fn values(laser: Option<&StructValue<'_>>) -> Json {
    let Some(laser) = laser else { return Json::Null };
    let mut block = Map::new();
    for (key, field) in [
        ("instability", "laserInstability"),
        ("optimalChargeWindowSize", "optimalChargeWindowSizeModifier"),
        ("resistance", "resistanceModifier"),
        ("shatterDamage", "shatterdamageModifier"),
        ("clusterFactor", "clusterFactorModifier"),
        ("optimalChargeWindowRate", "optimalChargeWindowRateModifier"),
        ("catastrophicChargeWindowRate", "catastrophicChargeWindowRateModifier"),
    ] {
        block.insert(key.into(), modifier(Some(laser), field));
    }
    Json::Object(block)
}

fn optimal_rate(laser: Option<&StructValue<'_>>) -> Json {
    boolean(laser, "isOptimalRateGood").map_or(Json::Null, Json::from)
}

fn filter_value(parent: Option<&StructValue<'_>>) -> Json {
    modifier(structure(parent, "filterParams"), "filterModifier")
}

/// The mining laser block (`miningLaser`).
fn laser_block(laser: &StructValue<'_>) -> Json {
    let modifiers = structure(Some(laser), "miningLaserModifiers");
    let mut block = Map::new();
    block.insert("isOptimalRateGood".into(), optimal_rate(modifiers));
    block.insert("throttleLerpSpeed".into(), json_number(number(Some(laser), "throttleLerpSpeed")));
    block.insert("throttleMinimum".into(), json_number(number(Some(laser), "throttleMinimum")));
    block.insert("usesPowerThrottle".into(), boolean(Some(laser), "usesPowerThrottle").map_or(Json::Null, Json::from));
    block.insert(
        "globalParamsGuid".into(),
        reference(Some(laser), "globalParams").map_or(Json::Null, |guid| Json::from(guid.to_string())),
    );
    block.insert("modifiers".into(), values(modifiers));
    block.insert("filterModifier".into(), filter_value(Some(laser)));
    Json::Object(block)
}

fn effect(entry: &StructValue<'_>) -> Json {
    let laser = structure(Some(entry), "MiningLaserModifier");
    let mut block = Map::new();
    block.insert("lifetime".into(), lifetime(entry));
    block.insert("isOptimalRateGood".into(), optimal_rate(laser));
    block.insert("modifiers".into(), values(laser));
    Json::Object(block)
}

fn fire_action_modifier(entry: &StructValue<'_>) -> Json {
    let stats = structure(structure(Some(entry), "weaponModifier"), "weaponStats");
    let mut block = Map::new();
    block.insert("fireActionIndex".into(), integer(Some(entry), "fireActionIndex").map_or(Json::Null, Json::from));
    block.insert("lifetime".into(), lifetime(entry));
    block.insert("damageMultiplier".into(), json_number(number(stats, "damageMultiplier")));
    Json::Object(block)
}

/// The mining modifier block (`miningModifier`); `None` when the component holds no mining modifier. Of each kind
/// of mining modifier the first one counts.
fn modifier_block(attachable: &StructValue<'_>) -> Option<Json> {
    let (mut laser, mut rock, mut filter) = (None, None, None);
    let mut fire_action_modifiers = Vec::new();
    for entry in structs(Some(attachable), "modifiers") {
        match entry.type_name() {
            LASER_MODIFIER => laser = laser.or_else(|| Some(effect(entry))),
            ROCK_MODIFIER => rock = rock.or_else(|| Some(effect(entry))),
            FILTER_MODIFIER => {
                filter = filter.or_else(|| {
                    let mut block = Map::new();
                    block.insert("lifetime".into(), lifetime(entry));
                    block.insert("filterModifier".into(), filter_value(Some(entry)));
                    Some(Json::Object(block))
                });
            }
            WEAPON_MODIFIER => fire_action_modifiers.push(fire_action_modifier(entry)),
            _ => {}
        }
    }
    if laser.is_none() && rock.is_none() && filter.is_none() {
        return None;
    }
    let mut block = Map::new();
    block.insert("activationMethod".into(), text(Some(attachable), "activationMethod").map_or(Json::Null, Json::from));
    block.insert("charges".into(), integer(Some(attachable), "charges").map_or(Json::Null, Json::from));
    block.insert("canInterrupt".into(), boolean(Some(attachable), "canInterrupt").map_or(Json::Null, Json::from));
    block.insert("isInterruptible".into(), boolean(Some(attachable), "isInterruptible").map_or(Json::Null, Json::from));
    block.insert("laser".into(), laser.unwrap_or(Json::Null));
    block.insert("rock".into(), rock.unwrap_or(Json::Null));
    block.insert("filter".into(), filter.unwrap_or(Json::Null));
    block.insert("fireActionModifiers".into(), Json::Array(fire_action_modifiers));
    Some(Json::Object(block))
}

/// The fire actions of `action`: a sequence or a set of parallel actions unfolded, else the action itself, with its
/// hit type, ranges and damage per second (of the action, else of its inner `weaponAction`).
fn collect(action: &StructValue<'_>, actions: &mut Vec<Json>) {
    if action.field("sequenceEntries").is_some() {
        for entry in elements(Some(action), "sequenceEntries") {
            if let Value::Struct(entry) = entry
                && let Some(inner) = structure(Some(entry), "weaponAction")
            {
                collect(inner, actions);
            }
        }
        return;
    }
    if action.field("weaponActions").is_some() {
        for entry in elements(Some(action), "weaponActions") {
            if let Value::Struct(entry) = entry {
                collect(entry, actions);
            }
        }
        return;
    }
    let inner = structure(Some(action), "weaponAction");
    let value = |name: &str| json_number(number(Some(action), name).or_else(|| number(inner, name)));
    let mut block = Map::new();
    block.insert("kind".into(), Json::from(action.type_name()));
    block.insert(
        "hitType".into(),
        text(Some(action), "hitType").or_else(|| text(inner, "hitType")).map_or(Json::Null, Json::from),
    );
    block.insert("fullDamageRange".into(), value("fullDamageRange"));
    block.insert("zeroDamageRange".into(), value("zeroDamageRange"));
    block.insert(
        "damagePerSecond".into(),
        damage(structure(Some(action), "damagePerSecond"))
            .or_else(|| damage(structure(inner, "damagePerSecond")))
            .unwrap_or(Json::Null),
    );
    actions.push(Json::Object(block));
}

/// The damage the first struct below `root` that states a damage type holds; `None` without one.
fn damage(root: Option<&StructValue<'_>>) -> Option<Json> {
    let owner = owner_of_any(root?, DEPTH)?;
    let mut block = Map::new();
    for (key, field) in DAMAGE_FIELDS {
        block.insert(key.into(), json_number(number(Some(owner), field)));
    }
    Some(Json::Object(block))
}

/// The first struct, `root` first and then depth first in stored order, that holds a damage field.
fn owner_of_any<'t, 'f>(root: &'t StructValue<'f>, depth: usize) -> Option<&'t StructValue<'f>> {
    if DAMAGE_FIELDS.iter().any(|(_, name)| root.field(name).is_some()) {
        return Some(root);
    }
    let depth = depth.checked_sub(1)?;
    root.fields().iter().find_map(|field| match field.value() {
        Value::Struct(inner) => owner_of_any(inner, depth),
        Value::Array(items) => items.iter().find_map(|item| match item {
            Value::Struct(inner) => owner_of_any(inner, depth),
            _ => None,
        }),
        _ => None,
    })
}
