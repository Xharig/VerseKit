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

//! The enemy ships of a contract, read from the ship spawn descriptions of the p4kx catalog (`shipSpawns` of a contract
//! entry, `contractShipSpawns` of the catalog).
//!
//! A contract names each description by a variable (`HostileShipSpawnDescriptions_BP`, `RecipientShip_BP`, …). Which
//! variable holds enemies and which holds ships to escort, defend, salvage or deliver to is not in the data: it is the
//! table [`side_of`] here, filled variable by variable. A variable that is in neither list is [`Side::Unclear`] and
//! counts as no enemy; the faction `Criminal` alone proves nothing about friend or foe, so no tag decides it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::Value as Json;
use versekit_core::contract_enemies::{ARCHETYPE, DISTORTION, Enemies, Mark, SERIES, SHIP_CLASS, Section, Slot, Wave};

use crate::sources::ShownKeys;

/// The prefix of the tag of a ship model.
const MODEL_TAG: &str = "Ship.Model.";
/// The prefix of the tag of a combat class.
const CLASS_TAG: &str = "AI.Ship.CombatClass.";
/// The prefix of the tag of a faction.
const FACTION_TAG: &str = "AI.Faction.";
/// The prefix of the tag of a family of ships.
const SERIES_TAG: &str = "Ship.Series.";
/// The prefix of the tag of a role and size.
const ARCHETYPE_TAG: &str = "Ship.Archetype.";
/// The prefix of the tag of a class of ships.
const SHIP_CLASS_TAG: &str = "AI.ShipClass.";
/// The tag of a ship with distortion weapons.
const DISTORTION_TAG: &str = "Missions.VehicleType.Ship.Distortion";

/// What a ship spawn variable of a contract holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Ships the player fights.
    Foe,
    /// Ships the player escorts, defends, salvages, delivers to or meets as an ally.
    Friend,
    /// The data do not say, or it is not in the table: not shown as enemies.
    Unclear,
}

/// The variables that hold the ships the player fights, by their name in the data.
const FOE_VARIABLES: &[&str] = &[
    "TargetSpawnDescriptions_BP",
    "AllEncounters_AcePilot_BP",
    "AcePilot_BP",
    "DefendingShips_BP",
    "ShipsToSpawn_BP",
    "HostileShipSpawnDescriptions_BP",
    "SupportAttackedShip_HostileShipSpawnDescriptions_BP",
    "ScoutsSpawnDescriptions_BP",
    "SearchAndDestroy_HostileObject_BP",
    "SearchAndDestroy_Reinforcements_BP",
    "KillShip_MissionTargets_BP",
    "Killship_MissionTargets_BP",
    "DefendEntities_BomberShips_BP",
    "BomberShips_BP",
    "WaveShips_BP",
    "FinalWaveWithTarget_BP",
    "DefendLocationWrapper_EnemyShips_BP",
    "ShipReinforcemenets_BP",
    "InitialEnemies_BP",
    "EscortReinforcementsWave01_BP",
    "EscortReinforcementsWave02_BP",
    "EscortReinforcementsWave03_BP",
    "EscortShipFromLandingArea_InitialEnemies_BP",
    "EscortShipFromLandingArea_InterdictionShips_BP",
    "EscortShipFromLandingArea_EscortReinforcementsWave01_BP",
    "EscortShipFromLandingArea_EscortReinforcementsWave02_BP",
    "EscortShipFromLandingArea_EscortReinforcementsWave03_BP",
    "EscortShipToLandingArea_InitialEnemies_BP",
    "EscortShipToLandingArea_EscortReinforcementsWave01_BP",
    "EscortShipToLandingArea_EscortReinforcementsWave02_BP",
    "EscortShipToLandingArea_EscortReinforcementsWave03_BP",
    "DropoffLocation1_ShipsToSpawn_BP",
    "DropoffLocation2_ShipsToSpawn_BP",
    "DropoffLocation3_ShipsToSpawn_BP",
    "DropoffLocation4_ShipsToSpawn_BP",
    "ReinforcementsSpawnDescription_BP",
    "PolarisAssaultWave_BP",
    "VanduulWarWave_BP",
    "Phase1_HostileShipSpawnDescriptions_BP",
    "Phase2_ShipWaves_BP",
    "Phase3_HostileShipSpawnDescriptions_BP",
    "Phase4_EscortReinforcementsWave01_BP",
    "Phase4_EscortReinforcementsWave02_BP",
    "Phase4_EscortReinforcementsWave03_BP",
    "Phase5_VanduulWaves_BP",
    "DefendShipBeat_HostileShips_BP",
    "DefendShipBeat_ReinforcementShips_BP",
    "FirstBeat_EnemyShips_BP",
    "HostileObject_BP",
    "EnemyWaves_BP",
    "MissionTargets_BP",
    "MissionTargets_BP1",
    "MissionTargets_BP2",
    "InvisibleTimer_MissionTargets_BP",
    "FinalBeat_MissionTargets_BP",
    "HijackerShips_BP",
    "AmbuscadeShips_BP",
    "Island1_DropShips_BP",
    "Island2_BossShips_BP",
    "AllEncounters_Polaris_BP",
];

/// The variables that hold ships of the player's side or neutral ships (cargo, recipients, ships to escort, defend,
/// salvage or board).
const FRIEND_VARIABLES: &[&str] = &[
    "CargoShip_BP",
    "RecipientShip_BP",
    "RecipientShip2_BP",
    "RecipientShip3_BP",
    "RecipientShip4_BP",
    "RecipientShip5_BP",
    "RecipientShip6_BP",
    "EscortShip_BP",
    "EscortShipFromLandingArea_EscortShip_BP",
    "EscortShipToLandingArea_EscortShip_BP",
    "AttackedShipSpawnDescriptions_BP",
    "SupportAttackedShip_AttackedShipSpawnDescriptions_BP",
    "AlliedSpawnDescriptions_BP",
    "SearchAndDestroy_FriendlyObject_BP",
    "SearchAndDestroyBeat_FriendlyObject_BP",
    "FriendlyObject_BP",
    "SalvageSpawnDescription_BP",
    "FakeShip",
    "ShipToBoard_BP",
    "BoardedShip_BP",
    "Phase1_AttackedShipSpawnDescription_BP",
    "Phase4_EscortShip_BP",
    "DefendShipBeat_AttackedShip_BP",
    "DefendShipBeat_FriendlyShips_BP",
    "FinalBeat_FriendlySupport_BP",
    "FirstBeat_FriendlyShips_BP",
];

/// Names of groups that hold ships of the player's side even inside a variable of enemies.
const FRIEND_GROUPS: &[&str] = &[
    "RecipientShip",
    "ShipToDefend",
    "1st ShipToDefend",
    "2nd ShipToDefend",
    "FriendlyProbe",
    "FriendlyShip",
    "FriendlyShips",
    "Allies",
    "EscortShip",
    "SalvageableShip",
    "FakeShip",
];

/// What the variable `variable` holds.
pub fn side_of(variable: &str) -> Side {
    if FOE_VARIABLES.contains(&variable) {
        Side::Foe
    } else if FRIEND_VARIABLES.contains(&variable) {
        Side::Friend
    } else {
        Side::Unclear
    }
}

/// The value of a field that the catalog may state as it is or as `{state, value}`.
fn plain(value: &Json) -> &Json {
    match (value.get("state"), value.get("value")) {
        (Some(_), Some(inner)) => inner,
        _ => value,
    }
}

fn text<'a>(value: &'a Json, field: &str) -> Option<&'a str> {
    value.get(field).map(plain).and_then(Json::as_str)
}

/// The tag paths of an option field.
fn tags<'a>(option: &'a Json, field: &str) -> Vec<&'a str> {
    option.get(field).map(plain).and_then(Json::as_array).into_iter().flatten().filter_map(Json::as_str).collect()
}

/// The one tail of the tags that begin with `prefix`: `None` where there is none or there are two different ones (the
/// data then do not say which).
fn tail_of(tags: &[&str], prefix: &str) -> Option<String> {
    let tails: BTreeSet<&str> = tags.iter().filter_map(|tag| tag.strip_prefix(prefix)).collect();
    match tails.into_iter().collect::<Vec<_>>().as_slice() {
        [one] => Some(one.rsplit('.').next().unwrap_or(*one).to_string()),
        _ => None,
    }
}

/// The mark of one option of a slot: its model and its combat class, each where one tag names it; with neither the
/// family, else the role, else the class of ship a tag asks for, else whether it is to carry distortion weapons.
fn mark_of(tags: &[&str]) -> Mark {
    let (ship, class) = (tail_of(tags, MODEL_TAG), tail_of(tags, CLASS_TAG));
    let kind = if ship.is_some() || class.is_some() {
        None
    } else {
        [(SERIES_TAG, SERIES), (ARCHETYPE_TAG, ARCHETYPE), (SHIP_CLASS_TAG, SHIP_CLASS)]
            .iter()
            .find_map(|(prefix, sort)| tail_of(tags, prefix).map(|tail| format!("{sort}:{tail}")))
            .or_else(|| tags.contains(&DISTORTION_TAG).then(|| DISTORTION.to_string()))
    };
    Mark { ship, class, kind }
}

/// The wave of one group, with the factions of its options added to `factions`; `None` for a group of friends or one
/// without a place.
fn wave_of(group: &Json, factions: &mut BTreeSet<String>) -> Option<Wave> {
    let name = text(group, "name").unwrap_or("").trim().to_string();
    if FRIEND_GROUPS.contains(&name.as_str()) {
        return None;
    }
    let mut slots = Vec::new();
    for slot in group.get("slots").and_then(Json::as_array).into_iter().flatten() {
        let options: Vec<&Json> = slot.get("options").and_then(Json::as_array).into_iter().flatten().collect();
        if options.is_empty() {
            continue;
        }
        let mut choices: Vec<Mark> = Vec::new();
        let (mut low, mut high) = (i64::MAX, i64::MIN);
        for option in options {
            let option_tags = tags(option, "tags");
            factions.extend(option_tags.iter().filter_map(|tag| tag.strip_prefix(FACTION_TAG)).map(str::to_string));
            let mark = mark_of(&option_tags);
            if !choices.contains(&mark) {
                choices.push(mark);
            }
            // A place always holds a ship: where the data state no amount it is one.
            let amount = option.get("concurrentAmount").map(plain).and_then(Json::as_i64).unwrap_or(1).max(0);
            (low, high) = (low.min(amount), high.max(amount));
        }
        slots.push(Slot { choices, low, high });
    }
    (!slots.is_empty()).then_some(Wave { name, slots })
}

/// The enemies of one contract entry; `None` where no variable of it clearly holds enemies.
fn enemies_of(contract: &Json, pools: &HashMap<String, &Json>) -> Option<Enemies> {
    let mut factions = BTreeSet::new();
    // The waves of each branch in the order the contract names their variables.
    let mut branches: Vec<(&str, Vec<Wave>)> = Vec::new();
    for link in contract.get("shipSpawns").map(plain).and_then(Json::as_array).into_iter().flatten() {
        let link = plain(link);
        let variable = text(link, "variable").unwrap_or("");
        if side_of(variable) != Side::Foe {
            continue;
        }
        let Some(pool) = text(link, "poolGuid").and_then(|guid| pools.get(&guid.to_ascii_lowercase())) else {
            continue;
        };
        let waves = pool.get("groups").and_then(Json::as_array).into_iter().flatten();
        let waves: Vec<Wave> = waves.filter_map(|group| wave_of(group, &mut factions)).collect();
        let branch = branch_of(variable);
        match branches.iter_mut().find(|(known, _)| *known == branch) {
            Some((_, found)) => found.extend(waves),
            None => branches.push((branch, waves)),
        }
    }
    let mut sections: Vec<Section> = Vec::new();
    for (_, waves) in branches {
        let section = Section { waves };
        if !section.waves.is_empty() && !sections.contains(&section) {
            sections.push(section);
        }
    }
    (!sections.is_empty()).then(|| Enemies { factions: factions.into_iter().collect(), sections })
}

/// The variables of a contract that play one after the other lie in one branch; the branches of a contract are
/// alternatives of each other (an escort from or to a landing area), so they are never added up. The branch of a
/// variable is its prefix where it begins with one of [`BRANCHES`], else the one branch of the contract.
const BRANCHES: &[&str] = &["EscortShipFromLandingArea_", "EscortShipToLandingArea_"];

fn branch_of(variable: &str) -> &'static str {
    BRANCHES.iter().find(|prefix| variable.starts_with(**prefix)).copied().unwrap_or("")
}

/// The ship spawn descriptions of a catalog by their identifier in lower case.
fn pools(catalog: &Json) -> HashMap<String, &Json> {
    catalog
        .get("contractShipSpawns")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
        .filter_map(|pool| Some((text(pool, "guid")?.to_ascii_lowercase(), pool)))
        .collect()
}

/// The enemies of every contract entry of `catalog` (a catalog of the contract generators), once for each title the
/// entry shows (`keys`, as [`crate::contract_reputation::terms`] reads them).
pub fn of_contracts(catalog: &Json, keys: &HashMap<String, ShownKeys>) -> Vec<(String, Option<Enemies>)> {
    let pools = pools(catalog);
    crate::contract_reputation::entries(catalog)
        .flat_map(|contract| {
            let enemies = enemies_of(contract, &pools);
            let (titles, _) = crate::contract_reputation::shown(contract, keys);
            titles.into_iter().map(|title| (title.to_string(), enemies.clone())).collect::<Vec<_>>()
        })
        .collect()
}

/// How often each variable of the ship spawns of `catalog` is of each side: what a count over all contracts shows, and
/// what the variables the table does not know are.
pub fn census(catalog: &Json) -> BTreeMap<String, (Side, usize)> {
    let mut found = BTreeMap::new();
    for contract in crate::contract_reputation::entries(catalog) {
        for link in contract.get("shipSpawns").map(plain).and_then(Json::as_array).into_iter().flatten() {
            let name = text(plain(link), "variable").unwrap_or("").to_string();
            let side = side_of(&name);
            found.entry(name).or_insert((side, 0)).1 += 1;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn option(tags: &[&str], amount: i64) -> Json {
        json!({"weight": 1.0, "concurrentAmount": amount, "tags": tags, "negativeTags": []})
    }

    fn catalog(links: Json, pools: Json) -> Json {
        json!({"contracts": [{"guid": "g", "subContractGuid": null, "title": {"key": "@t"}, "shipSpawns": links}],
               "contractShipSpawns": pools})
    }

    fn keys() -> HashMap<String, ShownKeys> {
        HashMap::new()
    }

    fn enemies(catalog: &Json) -> Option<Enemies> {
        of_contracts(catalog, &keys()).into_iter().next().and_then(|(_, enemies)| enemies)
    }

    #[test]
    fn ships_of_the_players_side_are_no_enemies_and_an_unknown_variable_is_left_out() {
        let pool = |guid: &str| {
            json!({"guid": guid, "groups": [{"name": "Wave1", "slots": [{"options": [
                option(&["AI.Faction.Criminal", "AI.Ship.CombatClass.Easy"], 2)]}]}]})
        };
        let links = json!([
            {"variable": "HostileShipSpawnDescriptions_BP", "token": null, "level": "contract", "poolGuid": "AA"},
            {"variable": "RecipientShip_BP", "token": null, "level": "contract", "poolGuid": "bb"},
            {"variable": "CargoShip_BP", "token": null, "level": "contract", "poolGuid": "bb"},
            {"variable": "SomethingNew_BP", "token": null, "level": "contract", "poolGuid": "bb"}
        ]);
        let found = enemies(&catalog(links, json!([pool("aa"), pool("bb")]))).expect("enemies");
        assert_eq!(found.sections.len(), 1, "only the hostile variable: {found:?}");
        assert_eq!(found.factions, ["Criminal"]);
        let census = census(&catalog(json!([{"variable": "SomethingNew_BP", "poolGuid": "bb"}]), json!([])));
        assert_eq!(census["SomethingNew_BP"].0, Side::Unclear);
    }

    #[test]
    fn criminal_alone_does_not_make_a_variable_hostile() {
        let pool = json!({"guid": "aa", "groups": [{"name": "", "slots": [{"options": [option(&["AI.Faction.Criminal"], 1)]}]}]});
        let links = json!([{"variable": "SomethingNew_BP", "token": null, "level": "contract", "poolGuid": "aa"}]);
        assert_eq!(enemies(&catalog(links, json!([pool]))), None);
    }

    /// The targets of a contract are fought; the ships that help, decoys, the ship a heist takes and the ships whose
    /// role the data do not settle are not counted.
    #[test]
    fn the_targets_of_a_contract_are_enemies_and_helpers_and_loot_are_not() {
        for variable in [
            "MissionTargets_BP",
            "MissionTargets_BP1",
            "MissionTargets_BP2",
            "InvisibleTimer_MissionTargets_BP",
            "FinalBeat_MissionTargets_BP",
            "HijackerShips_BP",
            "AmbuscadeShips_BP",
            "Island1_DropShips_BP",
            "Island2_BossShips_BP",
            "AllEncounters_Polaris_BP",
        ] {
            assert_eq!(side_of(variable), Side::Foe, "{variable}");
        }
        for variable in [
            "SupportShips_BP",
            "DefendEntities_SupportShips_BP",
            "DecoyProbe_BP",
            "SatelliteShip_BP",
            "EntitiesToSpawn_BP",
            "HeistShip_BP",
            "ChickenShipSpawnDescription_BP",
            "Dropship_SDS_BP",
            "Reinforcements_BP",
        ] {
            assert_eq!(side_of(variable), Side::Unclear, "{variable}");
        }
    }

    #[test]
    fn a_group_of_friends_inside_a_hostile_variable_is_left_out() {
        let pool = json!({"guid": "aa", "groups": [
            {"name": "Wave1", "slots": [{"options": [option(&["AI.Ship.CombatClass.Hard"], 1)]}]},
            {"name": "Allies", "slots": [{"options": [option(&["AI.Ship.CombatClass.Hard"], 5)]}]}]});
        let links = json!([{"variable": "WaveShips_BP", "token": null, "level": "contract", "poolGuid": "aa"}]);
        let found = enemies(&catalog(links, json!([pool]))).expect("enemies");
        assert_eq!(found.sections[0].waves.len(), 1);
        assert_eq!(found.sections[0].ships(), (1, 1));
    }

    #[test]
    fn a_model_wins_over_a_class_and_a_place_without_either_is_unknown() {
        let pool = json!({"guid": "aa", "groups": [{"name": "Wave1", "slots": [
            {"options": [option(&["Ship.Model.Cutlass_Black", "AI.Ship.CombatClass.Hard"], 1)]},
            {"options": [option(&["AI.Ship.CombatClass.Medium"], 2)]},
            {"options": [option(&["AI.Faction.Criminal"], 3)]},
            {"options": [option(&["Ship.Model.A", "Ship.Model.B", "AI.Ship.CombatClass.Easy"], 1)]}]}]});
        let links = json!([{"variable": "WaveShips_BP", "token": null, "level": "contract", "poolGuid": "aa"}]);
        let found = enemies(&catalog(links, json!([pool]))).expect("enemies");
        let marks: Vec<&Mark> = found.sections[0].waves[0].slots.iter().map(|slot| &slot.choices[0]).collect();
        let (black, medium, none, easy) = (
            Mark::new(Some("Cutlass_Black"), Some("Hard")),
            Mark::new(None, Some("Medium")),
            Mark::default(),
            Mark::new(None, Some("Easy")),
        );
        assert_eq!(marks, [&black, &medium, &none, &easy], "two different models say nothing: the class counts");
    }

    #[test]
    fn a_place_without_model_and_class_takes_the_kind_of_ship_its_tags_ask_for() {
        let pool = json!({"guid": "aa", "groups": [{"name": "Wave1", "slots": [
            {"options": [option(&["Ship.Series.Gladius", "Ship.Archetype.Light_Fighter"], 1)]},
            {"options": [option(&["Ship.Archetype.Heavy_Fighter", "AI.ShipClass.Fighter"], 1)]},
            {"options": [option(&["AI.ShipClass.Gunship", "Missions.VehicleType.Ship.Distortion"], 1)]},
            {"options": [option(&["Missions.VehicleType.Ship.Distortion"], 1)]},
            {"options": [option(&["AI.Ship.CombatClass.Hard", "Ship.Series.Aurora"], 1)]}]}]});
        let links = json!([{"variable": "WaveShips_BP", "token": null, "level": "contract", "poolGuid": "aa"}]);
        let found = enemies(&catalog(links, json!([pool]))).expect("enemies");
        let marks: Vec<Mark> = found.sections[0].waves[0].slots.iter().map(|slot| slot.choices[0].clone()).collect();
        assert_eq!(
            marks,
            [
                Mark::of_kind("Series:Gladius"),
                Mark::of_kind("Archetype:Heavy_Fighter"),
                Mark::of_kind("ShipClass:Gunship"),
                Mark::of_kind("Distortion"),
                Mark::new(None, Some("Hard")),
            ]
        );
    }

    #[test]
    fn alternatives_of_a_place_are_one_place_with_the_span_of_their_amounts_and_waves_are_kept_apart() {
        let pool = json!({"guid": "aa", "groups": [
            {"name": "Wave1", "slots": [{"options": [
                option(&["Ship.Model.Gladius"], 1), option(&["Ship.Model.Arrow"], 3), option(&["Ship.Model.Gladius"], 2)]}]},
            {"name": "Wave2", "slots": [{"options": [option(&["AI.Ship.CombatClass.Easy"], 4)]}]}]});
        let links = json!([
            {"variable": "WaveShips_BP", "token": null, "level": "contract", "poolGuid": "aa"},
            {"variable": "EscortShipToLandingArea_InitialEnemies_BP", "token": null, "level": "contract", "poolGuid": "aa"}
        ]);
        let found = enemies(&catalog(links, json!([pool]))).expect("enemies");
        assert_eq!(found.sections.len(), 1, "equal sections count once");
        let waves = &found.sections[0].waves;
        assert_eq!(waves.len(), 2);
        assert_eq!(waves[0].slots[0].choices, [Mark::new(Some("Gladius"), None), Mark::new(Some("Arrow"), None)]);
        assert_eq!((waves[0].slots[0].low, waves[0].slots[0].high), (1, 3), "alternatives are not added up");
        assert_eq!(found.sections[0].ships(), (5, 7));
    }

    #[test]
    fn a_state_wrapped_catalog_reads_like_a_plain_one() {
        let pool = json!({"guid": "aa", "groups": [{"name": {"state": "stated", "value": "Wave1"}, "slots": [{"options": [
            {"weight": 1.0, "concurrentAmount": {"state": "stated", "value": 2},
             "tags": {"state": "stated", "value": ["AI.Ship.CombatClass.Hard"]}}]}]}]});
        let links = json!({"state": "stated", "value": [
            {"variable": {"state": "stated", "value": "WaveShips_BP"}, "poolGuid": {"state": "stated", "value": "aa"}}]});
        let found = enemies(&catalog(links, json!([pool]))).expect("enemies");
        assert_eq!(found.sections[0].ships(), (2, 2));
    }
}
