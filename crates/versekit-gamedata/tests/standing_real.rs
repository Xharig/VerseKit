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

//! The ranks of every contract as VerseKit reads them from the game data, compared with scmdb's
//! `merged-<build>.json` of the same build: the lowest rank, the highest rank, every further rank and the starter
//! contracts.
//!
//! Run with `cargo test -p versekit-gamedata --release --test standing_real -- --ignored --nocapture`.
//! `VERSEKIT_SCMDB_MERGED` names the merged file, `VERSEKIT_CHANNEL_FOLDER` the channel folder to read (without it
//! the installed game). While the game runs, `VERSEKIT_TESTUMGEBUNG` and `VERSEKIT_P4K_TROTZ_SPIEL=1` let a copy of
//! the archive be read.

#[path = "../src/test_needs.rs"]
mod needs;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::{Value as Json, json};
use versekit_core::injection::terms::STARTER;
use versekit_gamedata::contract_reputation as reputation;
use versekit_gamedata::{GameData, Language, ShownKeys, contract_info};

/// Single contracts that differ for a known reason, as (`debugName`, reason). Every other difference that is accepted
/// follows one of the rules in [`compare`].
const EXPLAINED: &[(&str, &str)] = &[
    ("CFP_Pyro_RegionA_Lagrange_VLRT_DefendShip", "the game data name Applicant as highest rank, scmdb does not"),
    ("FoxwellEnforcement_Nyx_DefendShipNamed_E", "the game data name Contractor as highest rank, scmdb does not"),
    ("EckhartSecurity_Defend_Medium", "the game data name Lead Security Contractor as highest rank, scmdb none"),
];

/// A rank with a name, as (name, reputation).
type Rank = Option<(String, i64)>;
/// The further ranks, as (faction or guild, rank, reputation).
type Further = BTreeSet<(String, String, i64)>;

/// What VerseKit reads of one contract entry.
struct Ours {
    lowest: Rank,
    highest: Rank,
    further: Further,
    unknown: usize,
    gone: Option<String>,
    no_rank_listed: bool,
}

struct Catalogs {
    contracts: Json,
    factions: Json,
    reputation: Json,
    keys: HashMap<String, ShownKeys>,
    /// What each starter contract entry opens, by entry key.
    starters: HashMap<String, Vec<String>>,
}

/// The readings of the game and scmdb's file.
fn both() -> Option<(Catalogs, Json)> {
    let path = needs::var("VERSEKIT_SCMDB_MERGED")?;
    let folder = needs::game_folder()?;
    let scmdb = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    Some((read(folder), scmdb))
}

fn read(folder: std::path::PathBuf) -> Catalogs {
    let game = GameData::open(folder).unwrap();
    let parse = |bytes: Vec<u8>| -> Json { serde_json::from_slice(&bytes).unwrap() };
    let blueprints = game.blueprints(&game.localization(Language::English).unwrap()).unwrap();
    let contracts = game.contract_catalog().unwrap();
    // One catalog holds the faction reputations and the scales.
    let reputation = parse(game.reputation_catalog().unwrap());
    Catalogs {
        contracts: parse(reputation::with_listed_ranks(&contracts, &blueprints.listed_ranks()).unwrap()),
        keys: blueprints.shown_keys,
        starters: blueprints.starters,
        factions: reputation.clone(),
        reputation,
    }
}

/// The id scmdb knows a contract entry by.
fn id_of(contract: &Json) -> String {
    let of = |name: &str| contract.get(name).and_then(Json::as_str).filter(|id| !id.is_empty());
    of("subContractGuid").or_else(|| of("guid")).unwrap_or_default().to_ascii_lowercase()
}

fn scmdb_rank(rank: Option<&Json>) -> Rank {
    let rank = rank?;
    Some((rank.get("name")?.as_str()?.to_string(), rank.get("minReputation")?.as_i64()?))
}

/// Whether an entry of `additionalStandings` asks for a rank of the faction and scale of `minStanding`.
fn own_scale(contract: &Json, entry: &Json) -> bool {
    let main = &contract["minStanding"];
    main["factions"].as_array().into_iter().flatten().any(|f| f["name"] == entry["factionName"])
        && main["scopeGuid"].is_string()
        && main["scopeGuid"] == entry["scopeGuid"]
}

/// The lowest rank an scmdb contract can be taken with: `minStanding`, raised by a higher rank of its own scale.
fn scmdb_lowest(contract: &Json) -> Rank {
    let named = scmdb_rank(contract.get("minStanding"))?;
    let higher = contract["additionalStandings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| entry["exclude"].as_bool() != Some(true) && own_scale(contract, entry))
        .filter_map(|entry| scmdb_rank(entry.get("minStanding")))
        .filter(|rank| rank.1 > named.1)
        .max_by_key(|rank| rank.1);
    Some(higher.unwrap_or(named))
}

/// The further ranks of an scmdb contract: from `additionalStandings` those above 0 reputation that are not held with
/// its lowest rank already, the highest of each faction and scale.
fn scmdb_further(contract: &Json) -> Further {
    let lowest = scmdb_lowest(contract).map(|(_, points)| points);
    let mut found: HashMap<(String, String), (String, i64)> = HashMap::new();
    for entry in contract["additionalStandings"].as_array().into_iter().flatten() {
        let Some((rank, points)) = scmdb_rank(entry.get("minStanding")) else { continue };
        let who = entry["factionName"].as_str().unwrap_or_default().to_string();
        let scale = entry["scopeGuid"].as_str().unwrap_or_default().to_string();
        let already = own_scale(contract, entry) && lowest.is_some_and(|held| held >= points);
        if entry["exclude"].as_bool() == Some(true) || points <= 0 || already {
            continue;
        }
        let slot = found.entry((who, scale)).or_insert_with(|| (rank.clone(), points));
        if slot.1 < points {
            *slot = (rank, points);
        }
    }
    found.into_iter().map(|((who, _), (rank, points))| (who, rank, points)).collect()
}

/// Every difference between the two readings, one line each; also every condition VerseKit cannot read.
fn compare(catalogs: &Catalogs, scmdb: &Json) -> Vec<String> {
    let standings = reputation::standings(&catalogs.reputation);
    let scales = reputation::scales(&catalogs.reputation);
    let factions = reputation::names(&catalogs.factions, "factionReputations");
    let scopes = reputation::names(&catalogs.reputation, "reputationScopes");
    let extra = reputation::extra_ranks(&catalogs.contracts, &standings, &scales, &factions, &scopes);
    // The highest rank of every scale.
    let tops: Vec<(String, i64)> = scales
        .values()
        .filter_map(|scale| scale.iter().filter_map(|guid| standings.get(guid)).max_by_key(|(_, points)| *points))
        .cloned()
        .collect();
    let mut ours: HashMap<String, Ours> = HashMap::new();
    for contract in reputation::entries(&catalogs.contracts) {
        let one = json!({"contracts": [contract]});
        let terms = reputation::terms(&one, &HashMap::new(), &standings, &scales, &factions, &extra);
        let Some((_, terms)) = terms.into_iter().next() else { continue };
        let further = terms.also.iter().filter(|r| !r.unknown);
        let further = further.map(|r| (r.who.clone(), r.rank.clone(), r.reputation)).collect();
        let unknown = terms.also.iter().filter(|r| r.unknown).count();
        let no_rank_listed = contract["minStandingGuid"].is_null()
            && contract["standingRequirements"].as_array().is_none_or(Vec::is_empty);
        let row = Ours {
            lowest: terms.lowest,
            highest: terms.highest,
            further,
            unknown,
            gone: terms.rank_gone,
            no_rank_listed,
        };
        ours.insert(id_of(contract), row);
    }

    let (mut same, mut lines) = (0usize, Vec::new());
    // How often each rule accepted a difference.
    let (mut outside, mut at_top, mut unreachable) = (0usize, 0usize, 0usize);
    let mut unknown: BTreeSet<&String> = ours.iter().filter(|(_, row)| row.unknown > 0).map(|(id, _)| id).collect();
    println!("conditions VerseKit cannot read: {}", ours.values().map(|row| row.unknown).sum::<usize>());
    for part in ["contracts", "legacyContracts"] {
        for contract in scmdb[part].as_array().into_iter().flatten() {
            let name = contract["debugName"].as_str().unwrap_or_default();
            let title = contract["title"].as_str().unwrap_or_default();
            if EXPLAINED.iter().any(|(explained, _)| *explained == name) {
                continue;
            }
            let id = contract["id"].as_str().unwrap_or_default().to_ascii_lowercase();
            let mut further = scmdb_further(contract);
            let Some(mine) = ours.get(&id) else {
                if !further.is_empty() {
                    lines.push(format!("{title} [{name}]: scmdb asks {further:?}, not in the game data"));
                }
                continue;
            };
            let mut wrong = Vec::new();
            let their_lowest = scmdb_lowest(contract);
            if mine.lowest != their_lowest {
                // Rule: the contract catalog lists no rank at all for this entry; its rank stands in a prerequisite
                // only, which the finder does not read.
                if mine.lowest.is_none() && mine.no_rank_listed {
                    outside += 1;
                } else {
                    wrong.push(format!("lowest {:?}, scmdb {their_lowest:?}", mine.lowest));
                }
            }
            // Legacy contracts name no highest rank in scmdb's file.
            let their_highest = scmdb_rank(contract.get("maxStanding"));
            if part == "contracts" && mine.highest != their_highest {
                // Rule: scmdb names no highest rank where it is the top of its scale.
                if their_highest.is_none() && mine.highest.as_ref().is_some_and(|rank| tops.contains(rank)) {
                    at_top += 1;
                } else {
                    wrong.push(format!("highest {:?}, scmdb {their_highest:?}", mine.highest));
                }
            }
            // Rule: a rank off its scale is shown as one that cannot be reached.
            let listed = further.len();
            further.retain(|(_, rank, _)| mine.gone.as_ref() != Some(rank));
            unreachable += listed - further.len();
            if mine.further != further {
                wrong.push(format!("further {:?}, scmdb {further:?}", mine.further));
            }
            if mine.unknown > 0 {
                wrong.push(format!("{} condition(s) VerseKit cannot read", mine.unknown));
                unknown.remove(&id);
            }
            if wrong.is_empty() {
                same += 1;
            } else {
                lines.push(format!("{title} [{name}]: {}", wrong.join("; ")));
            }
        }
    }
    lines.extend(unknown.into_iter().map(|id| format!("{id}: condition VerseKit cannot read, not in scmdb")));
    println!(
        "compared: {same} the same, {} different; accepted by rule: {outside} without a rank in the catalog, \
         {at_top} at the top of a scale, {unreachable} shown as unreachable; {} explained by name",
        lines.len(),
        EXPLAINED.len()
    );
    lines
}

#[test]
#[ignore = "reads the game archive and scmdb's file"]
fn the_ranks_match_scmdb() {
    let Some((catalogs, scmdb)) = both() else { return };
    let lines = compare(&catalogs, &scmdb);
    for line in &lines {
        println!("  {line}");
    }
    assert!(lines.is_empty(), "{} differences", lines.len());
}

/// The starter contracts by title key: the number of titles each opens.
fn starter_counts(table: &versekit_core::jsonio::Map) -> BTreeMap<String, i64> {
    let count = |entry: &versekit_core::jsonio::Value| match entry {
        versekit_core::jsonio::Value::Object(fields) => fields.iter().find_map(|(name, value)| match value {
            versekit_core::jsonio::Value::Int(number) if name == STARTER => number.parse().ok(),
            _ => None,
        }),
        _ => None,
    };
    table.iter().filter_map(|(title, entry)| Some((title.clone(), count(entry)?))).collect()
}

#[test]
#[ignore = "reads the game archive and scmdb's file"]
fn the_starter_contracts_match_scmdb() {
    let Some((catalogs, scmdb)) = both() else { return };
    let standings = reputation::standings(&catalogs.reputation);
    let scales = reputation::scales(&catalogs.reputation);
    let factions = reputation::names(&catalogs.factions, "factionReputations");
    let terms = reputation::terms(&catalogs.contracts, &catalogs.keys, &standings, &scales, &factions, &HashMap::new());
    let mut table = versekit_core::injection::terms::summarize(&terms);
    let bytes = serde_json::to_vec(&catalogs.contracts).unwrap();
    reputation::mark_starters(&mut table, &bytes, &catalogs.keys, &catalogs.starters).unwrap();
    let ours = starter_counts(&table);
    let theirs = starter_counts(&contract_info::reputation(&scmdb, "", &[], "").terms);
    println!("starter titles: {} from the game data, {} from scmdb", ours.len(), theirs.len());
    // Two empty readings would agree: one known starter ("Setting a Trap" of the Headhunters) has to be there.
    assert!(!ours.is_empty() && !theirs.is_empty());
    let trap = ours.get("headhunters_shipambush_intro_title_001");
    assert!(trap.is_some_and(|opened| *opened >= 20), "Setting a Trap opens {trap:?}");
    let titles: BTreeSet<&String> = ours.keys().chain(theirs.keys()).collect();
    for title in titles {
        let (mine, other) = (ours.get(title), theirs.get(title));
        let mark = if mine == other { "same" } else { "differs" };
        println!("  {mark} {title}: {mine:?}, scmdb {other:?}");
    }
    // The one title the two name differently: the game data put the intro of Hockrow to missing persons in space
    // under Vaughn's title.
    let (here, there) = ("vaughn_searchbody_space_intro_title_001", "hockrow_searchbody_space_intro_title_001");
    let only: Vec<&String> = ours.keys().filter(|title| !theirs.contains_key(*title) && *title != here).collect();
    let missing: Vec<&String> = theirs.keys().filter(|title| !ours.contains_key(*title) && *title != there).collect();
    assert!(only.is_empty() && missing.is_empty(), "only here: {only:?}; only scmdb: {missing:?}");
    assert_eq!(ours.get(here), theirs.get(there));
    // Rule: the game data count more, never less: they keep the titles of variants scmdb joins, and every tag a
    // contract asks for where scmdb names one.
    let fewer: Vec<&String> =
        theirs.iter().filter(|(title, count)| ours.get(*title).is_some_and(|n| n < count)).map(|(t, _)| t).collect();
    assert!(fewer.is_empty(), "fewer than scmdb: {fewer:?}");
}

/// The comparison can fail: without the requirements of one contract that asks for a further rank, it differs.
#[test]
#[ignore = "reads the game archive and scmdb's file"]
fn a_dropped_requirement_is_found() {
    let Some((mut catalogs, scmdb)) = both() else { return };
    let asked: BTreeSet<String> = scmdb["contracts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|contract| !scmdb_further(contract).is_empty())
        .filter_map(|contract| Some(contract["id"].as_str()?.to_ascii_lowercase()))
        .collect();
    let before = compare(&catalogs, &scmdb).len();
    let contracts = catalogs.contracts["contracts"].as_array_mut().unwrap();
    let dropped = contracts
        .iter_mut()
        .find(|contract| asked.contains(&id_of(contract)) && contract["notForRelease"].as_bool() != Some(true))
        .expect("a contract with a further rank");
    dropped["standingRequirements"] = json!([]);
    assert!(compare(&catalogs, &scmdb).len() > before);
}
