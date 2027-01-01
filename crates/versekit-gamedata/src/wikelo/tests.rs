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

use std::collections::HashMap;

use serde_json::Value as Json;

use super::*;
use crate::Language;

/// Real records of the generator, trimmed to what the reader looks at.
const FIXTURE: &str = include_str!("fixture.json");

struct Fixture {
    generator: Json,
    records: HashMap<String, Json>,
}

impl Records for Fixture {
    fn generator(&self) -> Option<Json> {
        Some(self.generator.clone())
    }
    fn record(&self, guid: &str) -> Option<Json> {
        self.records.get(guid).cloned()
    }
}

fn ini(value: &Json) -> Vec<u8> {
    let mut text = String::from("\u{feff}");
    for (key, line) in value.as_object().expect("texts") {
        text.push_str(&format!("{key}={}\r\n", line.as_str().unwrap_or_default().replace("\\\\n", "\\n")));
    }
    text.into_bytes()
}

fn load() -> (Fixture, Localization, Localization) {
    let root: Json = serde_json::from_str(FIXTURE).expect("fixture");
    let records = root["records"].as_object().expect("records").iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let english = Localization::from_files(Language::English, &ini(&root["ini_en"]), None).expect("english");
    let german =
        Localization::from_files(Language::German, &ini(&root["ini_en"]), Some(&ini(&root["ini_de"]))).expect("german");
    (Fixture { generator: root["generator"].clone(), records }, english, german)
}

fn read_all() -> Wikelo {
    let (records, english, german) = load();
    read(&records, "test", &english, &german)
}

fn offer<'a>(read: &'a Wikelo, name: &str) -> &'a Offer {
    read.offers.iter().find(|o| o.debug_name == name).unwrap_or_else(|| panic!("no offer {name}"))
}

fn demand<'a>(offer: &'a Offer, class: &str) -> &'a Demand {
    offer.demands.iter().find(|d| d.thing.class == class).unwrap_or_else(|| panic!("no demand {class}"))
}

#[test]
fn scorpius_asks_for_favors_serverblades_and_a_medal() {
    let read = read_all();
    let scorpius = offer(&read, "TheCollector_Vehicle_Medium_Scorpius");
    assert_eq!(scorpius.kind, "schiff");
    assert_eq!(scorpius.demands.len(), 3);
    assert_eq!(demand(scorpius, "Carryable_1H_CY_banu_favour_Wikelo").amount, Some(15));
    assert_eq!(demand(scorpius, "Carryable_1H_SQ_Pyro_Serverblade_5").amount, Some(4));
    assert_eq!(demand(scorpius, "Carryable_1H_CY_medal_1_pristine_c").amount, Some(1));
    assert_eq!(scorpius.reputation, Some(100));
    assert_eq!(scorpius.rewards.len(), 1);
    assert_eq!(scorpius.rewards[0].items[0].thing.name.en, "RSI Scorpius Wikelo Sneak Special");
    assert!(!scorpius.once);
}

#[test]
fn skull_gun_gives_the_rifle_and_batteries_together() {
    let read = read_all();
    let gun = offer(&read, "TheCollector_OrbVolt_KopSkull");
    assert_eq!(gun.kind, "waffe");
    assert_eq!(gun.title.en, "Fun Kopion Skull Gun");
    assert_eq!(gun.rewards.len(), 1);
    assert_eq!(gun.rewards[0].weight, None);
    let amounts: Vec<i64> = gun.rewards[0].items.iter().map(|r| r.amount).collect();
    assert_eq!(amounts, [1, 20]);
    assert_eq!(demand(gun, "Harvestable_Mineral_1H_Carinite").amount, Some(10));
    assert_eq!(demand(gun, "Harvestable_Trophy_1H_KopionHorn_Tundra").amount, Some(20));
}

#[test]
fn weighted_items_stay_separate_sets() {
    let read = read_all();
    let intro = offer(&read, "TheCollector_Intro");
    assert_eq!(intro.rewards.len(), 18);
    assert!(intro.rewards.iter().all(|set| set.weight.is_some()));
    assert_eq!(intro.kind, "gegenstand");
    assert!(intro.once);
    let rare = intro.rewards.iter().map(|set| set.weight.unwrap_or(0.0)).fold(f64::MAX, f64::min);
    assert!(rare < 0.001);
}

#[test]
fn goods_ask_for_scu_and_items_for_a_count() {
    let read = read_all();
    let polaris = offer(&read, "TheCollector_Favours_PolarisParts");
    assert_eq!(polaris.demands[0].amount, None);
    assert_eq!(polaris.demands[0].scu, Some((24, 24)));
    let caranite = offer(&read, "TheCollector_Favours_Caranite");
    assert_eq!(caranite.kind, "tausch");
    assert_eq!(caranite.demands[0].amount, Some(50));
    assert_eq!(caranite.demands[0].scu, None);
}

#[test]
fn rank_window_and_once_come_from_the_contract() {
    let read = read_all();
    let wolf = offer(&read, "TheCollector_Vehicle_Small_Kruger_Wolf_Unique");
    assert!(wolf.once);
    assert_eq!(wolf.rank_from.as_ref().map(|r| r.reputation), Some(340));
    assert_eq!(wolf.rank_to.as_ref().map(|r| r.reputation), Some(999));
    assert_eq!(wolf.rewards[0].items.len(), 6);
    let scorpius = offer(&read, "TheCollector_Vehicle_Medium_Scorpius");
    assert!(scorpius.rank_from.is_none());
}

#[test]
fn blueprint_pool_is_kept_apart_from_items() {
    let read = read_all();
    let suit = offer(&read, "TheCollector_vglFlightsuit");
    assert_eq!(suit.blueprints.len(), 2);
    assert!(suit.blueprints.iter().all(|b| b.pool.starts_with("BP_REWARD_")));
    assert_eq!(suit.demands.len(), 4);
}

/// A blueprint is named by the item it makes: the text `item_Name_<class>` of the game, not its record name.
#[test]
fn blueprints_carry_the_name_of_the_item_they_make() {
    let read = read_all();
    let suit = offer(&read, "TheCollector_vglFlightsuit");
    let mut names: Vec<&str> = suit.blueprints.iter().filter_map(|b| b.name.as_ref()).map(|n| n.en.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["Tailwind Flight Helmet Dominion Camo", "Tailwind Flight Suit Dominion Camo"]);
    // The names survive the file.
    let back = offers_from_file(&file_value(&read));
    let again = back.iter().find(|o| o.debug_name == "TheCollector_vglFlightsuit").expect("offer");
    assert_eq!(again.blueprints, suit.blueprints);
}

#[test]
fn unreleased_and_unusable_offers_are_left_out() {
    let read = read_all();
    assert_eq!(read.offers.len(), 8);
    assert_eq!(read.left_out.get("nicht_benutzen"), Some(&1));
    assert_eq!(read.left_out.get("nicht_veroeffentlicht"), Some(&1));
    assert!(
        read.offers
            .iter()
            .all(|o| !o.debug_name.contains("DO_NOT_USE") && o.debug_name != "CollectorBlueprintFlowTest")
    );
    assert!(read.unknown.is_empty());
}

#[test]
fn names_come_in_both_languages() {
    let read = read_all();
    let wolf = offer(&read, "TheCollector_Vehicle_Small_Kruger_Wolf_Unique");
    let rank = wolf.rank_from.as_ref().expect("rank");
    assert_eq!(rank.name.en, "Very Good Customer");
    assert_eq!(rank.name.de, "Sehr guter Kunde [ab 340]");
    assert!(wolf.description.de.contains("Handelspartner"));
    assert!(wolf.description.en.contains("very good customer"));
}

#[test]
fn file_round_trip_keeps_every_offer() {
    let read = read_all();
    let value = file_value(&read);
    let back = offers_from_file(&value);
    assert_eq!(back, read.offers);
}

#[test]
fn a_reading_of_a_missing_generator_is_empty() {
    struct Nothing;
    impl Records for Nothing {
        fn generator(&self) -> Option<Json> {
            None
        }
        fn record(&self, _: &str) -> Option<Json> {
            None
        }
    }
    let (_, english, german) = load();
    assert!(read(&Nothing, "x", &english, &german).offers.is_empty());
}

/// Reads `Game2.dcb` and `global.ini` of the folder in `VERSEKIT_WIKELO_EXTRACT`.
#[test]
#[ignore = "needs an extract of the game data (Game2.dcb, global.ini)"]
fn real_game_data_give_the_offers() {
    let Some(folder) = crate::test_needs::var("VERSEKIT_WIKELO_EXTRACT") else { return };
    let folder = std::path::PathBuf::from(folder);
    let bytes = std::fs::read(folder.join("Game2.dcb")).expect("Game2.dcb");
    let ini = std::fs::read(folder.join("global.ini")).expect("global.ini");
    let english = Localization::from_files(Language::English, &ini, None).expect("english");
    let forge = p4kx_dataforge::DataForge::open(&bytes).expect("forge");
    let read = read_forge(&forge, "real", &english, &english);
    println!("offers {} left out {:?} unknown {:?}", read.offers.len(), read.left_out, read.unknown);
    for kind in KINDS {
        println!("{kind}: {}", read.offers.iter().filter(|o| o.kind == kind).count());
    }
    assert!(read.offers.len() >= 60, "only {} offers", read.offers.len());
    assert!(read.unknown.is_empty());
    let scorpius = read.offers.iter().find(|o| o.debug_name.ends_with("Scorpius")).expect("Scorpius");
    assert_eq!(
        scorpius.demands.iter().find(|d| d.thing.class.ends_with("banu_favour_Wikelo")).and_then(|d| d.amount),
        Some(15)
    );
    let nameless = read.offers.iter().filter(|o| o.title.en.is_empty()).count();
    println!("without title {nameless}");
    let unnamed: Vec<&str> = read
        .offers
        .iter()
        .flat_map(|o| o.demands.iter().map(|d| &d.thing))
        .filter(|t| t.name.en.is_empty())
        .map(|t| t.class.as_str())
        .collect();
    println!("unnamed things {unnamed:?}");
}
