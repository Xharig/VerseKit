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

//! The offers of the trader Wikelo, read from the contract generator `thecollector`: what each offer gives, what it
//! asks for, the reputation it credits and the rank it needs.
//!
//! The reader works on the records as JSON (`p4kx` writes a record as Record JSON), so that it is tested with real
//! records and does not depend on the tree API. [`Records`] gives the generator and the records it links to.
//!
//! - Asked for (`demands`): the hauling orders of the objective of the contract template plus, when the objective
//!   has a `HaulingOrder_Property`, the content of the property `HaulingOverride` (the contract's own value, else the
//!   one of its handler, else the default of the template). An order is an item class with a count
//!   (`minAmount`) or a good with a quantity in SCU (`minSCU`, `maxSCU`).
//! - Given (`rewards`): `ContractResult_Item` (one item class and an amount) and `ContractResult_ItemsWeighting`
//!   (sets of items, each with a weight; a contract with one set gives all of it, with several sets the game picks
//!   one by weight). Blueprint pools (`BlueprintRewards`) are kept apart.
//! - Offers the game marks `notForRelease` or `workInProgress`, and those whose name says `DO_NOT_USE`, are left out.
//!
//! ⚠ Only what the records state is kept; a value they lack stays empty.

use std::collections::{BTreeMap, HashMap};

use serde_json::Value as Json;
use versekit_core::jsonio::{self, Map, Value};

use crate::Localization;

/// The file in the data folder.
pub const CACHE_FILE: &str = "wikelo-spieldaten.json";
/// The layout of [`CACHE_FILE`].
pub const FORMAT: i64 = 2;
/// The part of the record path that selects the generator.
pub const GENERATOR_PATH: &str = "libs/foundry/records/contracts/contractgenerator/thecollector";
/// Fewer offers mean the generator was not understood: then nothing is kept.
pub const MINIMUM: usize = 10;

/// The kinds of an offer, by what it gives.
pub const KINDS: [&str; 6] = ["schiff", "ruestung", "waffe", "tausch", "gegenstand", "bauplan"];

/// The records the reader needs.
pub trait Records {
    /// The record of the generator as JSON.
    fn generator(&self) -> Option<Json>;
    /// The record with `guid` as JSON.
    fn record(&self, guid: &str) -> Option<Json>;
}

/// A text in both languages; the German one is the English one where the game has none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text {
    pub en: String,
    pub de: String,
}

/// A thing the offer gives or asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Thing {
    /// The record name of the entity class or of the good.
    pub class: String,
    pub name: Text,
    /// The record path below `entities/`, to tell ships from armor.
    pub path: String,
}

/// One piece of what an offer asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Demand {
    pub thing: Thing,
    /// The count of items; `None` for a good in SCU.
    pub amount: Option<i64>,
    /// The quantity of a good in SCU, least and most.
    pub scu: Option<(i64, i64)>,
}

/// One piece of what an offer gives.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reward {
    pub thing: Thing,
    pub amount: i64,
}

/// A set of rewards the game gives together, with its weight among the sets of the offer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RewardSet {
    pub weight: Option<f64>,
    pub items: Vec<Reward>,
}

/// A blueprint an offer can give.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Blueprint {
    /// The record name of the blueprint.
    pub class: String,
    pub guid: String,
    /// The record name of the pool that holds it.
    pub pool: String,
    /// The name of the item it makes, from the game texts (`item_Name_<class>`); `None` where the texts have none.
    pub name: Option<Text>,
}

/// A rank of the reputation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rank {
    pub name: Text,
    pub reputation: i64,
}

/// One offer of Wikelo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offer {
    /// The `id` of the contract.
    pub key: String,
    /// The record name of the contract, as the game data call it.
    pub debug_name: String,
    /// The handler of the generator it lies in.
    pub handler: String,
    pub title: Text,
    pub description: Text,
    pub kind: String,
    /// More than one set: the game gives one of them, by weight.
    pub rewards: Vec<RewardSet>,
    pub blueprints: Vec<Blueprint>,
    pub demands: Vec<Demand>,
    pub reputation: Option<i64>,
    pub rank_from: Option<Rank>,
    pub rank_to: Option<Rank>,
    pub once: bool,
}

/// What a reading of the generator gives.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wikelo {
    pub build: String,
    pub offers: Vec<Offer>,
    /// Offers left out, counted by why (`nicht_veroeffentlicht`, `in_arbeit`, `nicht_benutzen`).
    pub left_out: BTreeMap<String, i64>,
    /// Things the reader did not know how to read, counted by their type.
    pub unknown: BTreeMap<String, i64>,
}

// ---------------------------------------------------------------- reading

fn string<'a>(value: &'a Json, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Json::as_str)
}

fn items<'a>(value: &'a Json, key: &str) -> &'a [Json] {
    value.get(key).and_then(Json::as_array).map_or(&[], Vec::as_slice)
}

fn whole(value: &Json, key: &str) -> Option<i64> {
    let number = value.get(key)?;
    number.as_i64().or_else(|| number.as_f64().filter(|x| x.fract() == 0.0).map(|x| x as i64))
}

fn guid_of(link: &Json) -> Option<String> {
    link.get("guid").and_then(Json::as_str).map(str::to_lowercase)
}

/// The record name without its type, `Carryable_1H_CY_banu_favour_Wikelo` for `EntityClassDefinition.Carryable_…`.
fn class_of(record: &Json) -> String {
    let name = string(record, "$name").unwrap_or_default();
    let kind = string(record, "$type").unwrap_or_default();
    name.strip_prefix(kind).and_then(|rest| rest.strip_prefix('.')).unwrap_or(name).to_string()
}

fn strip_at(key: &str) -> &str {
    key.strip_prefix('@').unwrap_or(key)
}

struct Names<'a> {
    en: &'a Localization,
    de: &'a Localization,
}

impl Names<'_> {
    /// The text of `key` in both languages; `None` for a key without a text or one that is a placeholder.
    fn text(&self, key: &str) -> Option<Text> {
        let key = strip_at(key);
        if key.is_empty() || key.starts_with("LOC_") {
            return None;
        }
        let en = self.en.english(key).filter(|t| !t.trim().is_empty())?;
        let de = self.de.get(key).filter(|t| !t.trim().is_empty()).unwrap_or_else(|| en.clone());
        Some(Text { en, de })
    }
}

struct Reader<'a> {
    records: &'a dyn Records,
    names: Names<'a>,
    cache: HashMap<String, Option<Json>>,
    unknown: BTreeMap<String, i64>,
}

impl Reader<'_> {
    fn record(&mut self, guid: &str) -> Option<Json> {
        if let Some(known) = self.cache.get(guid) {
            return known.clone();
        }
        let found = self.records.record(guid);
        self.cache.insert(guid.to_string(), found.clone());
        found
    }

    fn unknown(&mut self, kind: &str) {
        *self.unknown.entry(kind.to_string()).or_default() += 1;
    }

    /// An entity class as a thing: its class, its name from `AttachDef.Localization.Name`, its record path below
    /// `entities/`.
    fn entity(&mut self, link: &Json) -> Option<Thing> {
        let guid = guid_of(link)?;
        let record = self.record(&guid)?;
        let class = class_of(&record);
        let key = items(&record, "Components")
            .iter()
            .find(|component| string(component, "$type") == Some("SAttachableComponentParams"))
            .and_then(|component| component.get("AttachDef"))
            .and_then(|attach| attach.get("Localization"))
            .and_then(|localization| string(localization, "Name"));
        let name =
            key.and_then(|key| self.names.text(key)).unwrap_or_else(|| Text { en: class.clone(), de: class.clone() });
        let path = string(&record, "$path").unwrap_or_default();
        let path = path.strip_prefix("libs/foundry/records/entities/").unwrap_or(path).to_string();
        Some(Thing { class, name, path })
    }

    /// A good (`ResourceType`) as a thing, named by its `displayName`.
    fn good(&mut self, link: &Json) -> Option<Thing> {
        let guid = guid_of(link)?;
        let record = self.record(&guid)?;
        let class = class_of(&record);
        let name = string(&record, "displayName")
            .and_then(|key| self.names.text(key))
            .unwrap_or_else(|| Text { en: class.clone(), de: class.clone() });
        Some(Thing { class, name, path: "ware".to_string() })
    }

    fn rank(&mut self, link: Option<&Json>) -> Option<Rank> {
        let record = self.record(&guid_of(link?)?)?;
        let name = string(&record, "displayName").and_then(|key| self.names.text(key))?;
        Some(Rank { name, reputation: whole(&record, "minReputation").unwrap_or_default() })
    }

    /// One order of a hauling list: `HaulingOrder_*` of an objective or `HaulingOrderContent_*` of an override.
    fn order(&mut self, order: &Json, into: &mut Vec<Demand>) {
        let kind = string(order, "$type").unwrap_or_default();
        match kind.rsplit('_').next().unwrap_or_default() {
            "EntityClass" => {
                let Some(thing) = order.get("entityClass").and_then(|link| self.entity(link)) else { return };
                into.push(Demand { thing, amount: whole(order, "minAmount"), scu: None });
            }
            "Resource" => {
                let Some(thing) = order.get("resource").and_then(|link| self.good(link)) else { return };
                let least = whole(order, "minSCU").unwrap_or_default();
                let most = whole(order, "maxSCU").unwrap_or(least);
                into.push(Demand { thing, amount: None, scu: Some((least, most)) });
            }
            // The objective takes the content of the property here; the caller adds it.
            "Property" => {}
            _ => self.unknown(kind),
        }
    }

    /// The content of the property `HaulingOverride`: the contract's, else the handler's, else the template's.
    fn override_content<'j>(layers: &[&'j Json]) -> Option<&'j [Json]> {
        layers.iter().find_map(|layer| {
            items(layer, "propertyOverrides")
                .iter()
                .find(|property| string(property, "missionVariableName") == Some("HaulingOverride"))
                .and_then(|property| property.get("value"))
                .filter(|value| string(value, "$type") == Some("MissionPropertyValue_HaulingOrders"))
                .map(|value| items(value, "haulingOrderContent"))
        })
    }

    fn demands(&mut self, contract: &Json, handler: &Json, template: Option<&Json>) -> Vec<Demand> {
        let mut found = Vec::new();
        let mut wants_property = false;
        for token in template.map_or(&[][..], |t| items(t, "objectiveTokens")) {
            let Some(handle) = token.get("objectiveHandler") else { continue };
            if string(handle, "$type") != Some("ObjectiveHandler_Hauling") {
                continue;
            }
            for order in items(handle, "haulingOrders") {
                wants_property |= string(order, "$type") == Some("HaulingOrder_Property");
                self.order(order, &mut found);
            }
        }
        if wants_property {
            let own = contract.get("paramOverrides");
            let shared = handler.get("contractParams");
            let defaults: Vec<Json> = template.map(|t| items(t, "contractProperties").to_vec()).unwrap_or_default();
            let default_layer =
                Json::Object([("propertyOverrides".to_string(), Json::Array(defaults))].into_iter().collect());
            let layers: Vec<&Json> = own.into_iter().chain(shared).chain(std::iter::once(&default_layer)).collect();
            for order in Self::override_content(&layers).unwrap_or_default() {
                self.order(order, &mut found);
            }
        }
        found
    }

    fn reward_set(&mut self, set: &Json) -> Option<RewardSet> {
        let mut out = RewardSet { weight: set.get("weighting").and_then(Json::as_f64), items: Vec::new() };
        for award in items(set, "awards") {
            if string(award, "$type") != Some("ItemAwardEntityClass") {
                self.unknown(string(award, "$type").unwrap_or("?"));
                continue;
            }
            let Some(thing) = award.get("entityClass").and_then(|link| self.entity(link)) else { continue };
            out.items.push(Reward { thing, amount: whole(award, "amountToAward").unwrap_or(1) });
        }
        (!out.items.is_empty()).then_some(out)
    }

    fn weighted(&mut self, sets: &[Json]) -> Vec<RewardSet> {
        let mut out = Vec::new();
        for set in sets {
            match string(set, "$type") {
                Some("ItemAwardWeightings") => out.extend(self.reward_set(set)),
                Some("ItemAwardWeightingsParams") => {
                    let linked = set.get("awardsRecord").and_then(guid_of).and_then(|guid| self.record(&guid));
                    for inner in linked.iter().flat_map(|record| items(record, "itemAwardStructure")) {
                        out.extend(self.reward_set(inner));
                    }
                }
                other => self.unknown(other.unwrap_or("?")),
            }
        }
        out
    }

    fn pool(&mut self, link: &Json, into: &mut Vec<Blueprint>) {
        let Some(record) = guid_of(link).and_then(|guid| self.record(&guid)) else { return };
        let pool = class_of(&record);
        for reward in items(&record, "blueprintRewards") {
            let Some(target) = reward.get("blueprintRecord") else { continue };
            let class = string(target, "path").and_then(|path| path.rsplit('/').next()).unwrap_or_default();
            let made =
                class.get(..9).filter(|head| head.eq_ignore_ascii_case("bp_craft_")).map_or(class, |_| &class[9..]);
            let name = self.names.text(&format!("item_Name_{made}"));
            into.push(Blueprint {
                class: class.to_string(),
                guid: guid_of(target).unwrap_or_default(),
                pool: pool.clone(),
                name,
            });
        }
    }
}

/// Whether a result applies when the contract succeeds: the first of its `missionResults` flags is set; one without
/// flags applies.
fn on_success(result: &Json) -> bool {
    items(result, "missionResults").first().and_then(Json::as_bool).unwrap_or(true)
}

fn param<'a>(layer: Option<&'a Json>, name: &str) -> Option<&'a str> {
    items(layer?, "stringParamOverrides")
        .iter()
        .find(|param| string(param, "param") == Some(name))
        .and_then(|param| string(param, "value"))
}

fn kind_of(rewards: &[RewardSet], blueprints: &[Blueprint]) -> &'static str {
    let paths: Vec<&str> = rewards.iter().flat_map(|set| set.items.iter()).map(|r| r.thing.path.as_str()).collect();
    let classes: Vec<&str> = rewards.iter().flat_map(|set| set.items.iter()).map(|r| r.thing.class.as_str()).collect();
    let any = |test: &dyn Fn(&str) -> bool| paths.iter().any(|p| test(p));
    // Several weighted sets: the game picks one of them, so no single kind describes the offer.
    if rewards.len() > 1 && rewards.iter().all(|set| set.weight.is_some()) {
        "gegenstand"
    } else if any(&|p| p.starts_with("spaceships/") || p.starts_with("groundvehicles/")) {
        "schiff"
    } else if any(&|p| p.contains("/armor/") || p.contains("/starwear/") || p.contains("/backpack")) {
        "ruestung"
    } else if any(&|p| p.contains("/weapons/") || p.contains("/weapon/")) {
        "waffe"
    } else if classes.iter().any(|c| c.to_ascii_lowercase().contains("banu_favour")) {
        "tausch"
    } else if paths.is_empty() && !blueprints.is_empty() {
        "bauplan"
    } else {
        "gegenstand"
    }
}

/// Why the game data keep an offer from the player, if they do.
fn left_out(handler: &Json, contract: &Json) -> Option<&'static str> {
    let name = string(contract, "debugName").unwrap_or_default();
    let flag = |value: &Json, key: &str| value.get(key).and_then(Json::as_bool).unwrap_or(false);
    if name.contains("DO_NOT_USE") {
        Some("nicht_benutzen")
    } else if flag(contract, "notForRelease") || flag(handler, "notForRelease") {
        Some("nicht_veroeffentlicht")
    } else if flag(contract, "workInProgress") || flag(handler, "workInProgress") {
        Some("in_arbeit")
    } else {
        None
    }
}

/// The offers of Wikelo in `records`, named in English and German.
pub fn read(records: &dyn Records, build: &str, english: &Localization, german: &Localization) -> Wikelo {
    let mut reader =
        Reader { records, names: Names { en: english, de: german }, cache: HashMap::new(), unknown: BTreeMap::new() };
    let mut out = Wikelo { build: build.to_string(), ..Wikelo::default() };
    let Some(generator) = records.generator() else { return out };
    let mut seen = std::collections::HashSet::new();
    for handler in items(&generator, "generators") {
        for contract in items(handler, "contracts") {
            let Some(key) = string(contract, "id").map(str::to_lowercase) else { continue };
            if !seen.insert(key.clone()) {
                continue;
            }
            if let Some(why) = left_out(handler, contract) {
                *out.left_out.entry(why.to_string()).or_default() += 1;
                continue;
            }
            let template = contract.get("template").and_then(guid_of).and_then(|guid| reader.record(&guid));
            let layers = [contract.get("paramOverrides"), handler.get("contractParams")];
            let text_of = |name: &str, reader: &Reader<'_>| {
                layers
                    .iter()
                    .find_map(|layer| param(*layer, name))
                    .and_then(|key| reader.names.text(key))
                    .unwrap_or_default()
            };
            let mut offer = Offer {
                key,
                debug_name: string(contract, "debugName").unwrap_or_default().trim().to_string(),
                handler: string(handler, "debugName").unwrap_or_default().to_string(),
                title: text_of("Title", &reader),
                description: text_of("Description", &reader),
                once: false,
                ..Offer::default()
            };
            offer.demands = reader.demands(contract, handler, template.as_ref());
            let results = items(contract.get("contractResults").unwrap_or(&Json::Null), "contractResults");
            for result in results.iter().filter(|result| on_success(result)) {
                match string(result, "$type").unwrap_or_default() {
                    "ContractResult_Item" => {
                        if let Some(thing) = result.get("entityClass").and_then(|link| reader.entity(link)) {
                            let reward = Reward { thing, amount: whole(result, "amount").unwrap_or(1) };
                            // Plain item results are all given together: one set.
                            match offer.rewards.iter_mut().find(|set| set.weight.is_none()) {
                                Some(set) => set.items.push(reward),
                                None => offer.rewards.push(RewardSet { weight: None, items: vec![reward] }),
                            }
                        }
                    }
                    "ContractResult_ItemsWeighting" => {
                        let sets = reader.weighted(items(result, "itemAwardStructure"));
                        offer.rewards.extend(sets);
                    }
                    "BlueprintRewards" => {
                        if let Some(link) = result.get("blueprintPool") {
                            reader.pool(link, &mut offer.blueprints);
                        }
                    }
                    "ContractResult_LegacyReputation" => {
                        let amount = result
                            .get("contractResultReputationAmounts")
                            .and_then(|amounts| amounts.get("reward"))
                            .and_then(guid_of)
                            .and_then(|guid| reader.record(&guid))
                            .and_then(|record| whole(&record, "reputationAmount"));
                        offer.reputation = amount.or(offer.reputation);
                    }
                    "ContractResult_CompletionTags" => {}
                    other => reader.unknown(other),
                }
            }
            // The contract's own switch, else the default of its handler.
            offer.once = contract
                .get("paramOverrides")
                .map(|p| items(p, "boolParamOverrides"))
                .and_then(|list| list.iter().find(|p| string(p, "param") == Some("OnceOnly")))
                .and_then(|p| p.get("value").and_then(Json::as_bool))
                .or_else(|| handler.get("defaultAvailability").and_then(|d| d.get("onceOnly")).and_then(Json::as_bool))
                .unwrap_or(false);
            for prerequisite in items(contract, "additionalPrerequisites") {
                if string(prerequisite, "$type") == Some("ContractPrerequisite_Reputation")
                    && !prerequisite.get("exclude").and_then(Json::as_bool).unwrap_or(false)
                {
                    offer.rank_from = reader.rank(prerequisite.get("minStanding"));
                    offer.rank_to = reader.rank(prerequisite.get("maxStanding"));
                }
            }
            offer.kind = kind_of(&offer.rewards, &offer.blueprints).to_string();
            out.offers.push(offer);
        }
    }
    out.unknown = reader.unknown;
    out
}

// ---------------------------------------------------------------- the file

fn text_value(text: &Text) -> Vec<(String, Value)> {
    vec![("en".into(), Value::str(&text.en)), ("de".into(), Value::str(&text.de))]
}

fn thing_fields(thing: &Thing, into: &mut Map) {
    into.push(("klasse".into(), Value::str(&thing.class)));
    into.push(("name".into(), Value::str(&thing.name.en)));
    into.push(("name_de".into(), Value::str(&thing.name.de)));
    into.push(("pfad".into(), Value::str(&thing.path)));
}

fn rank_value(rank: &Rank) -> Value {
    let mut map = text_value(&rank.name);
    map.push(("ruf".into(), Value::int(rank.reputation)));
    Value::Object(map)
}

/// The offers as the file keeps them (`angebote`): one object per offer, keyed by the `id` of the contract.
pub fn offers_value(offers: &[Offer]) -> Value {
    Value::Array(
        offers
            .iter()
            .map(|offer| {
                let mut map: Map = vec![
                    ("key".into(), Value::str(&offer.key)),
                    ("intern".into(), Value::str(&offer.debug_name)),
                    ("gruppe".into(), Value::str(&offer.handler)),
                    ("art".into(), Value::str(&offer.kind)),
                    ("titel".into(), Value::str(&offer.title.en)),
                    ("titel_de".into(), Value::str(&offer.title.de)),
                    ("text".into(), Value::str(&offer.description.en)),
                    ("text_de".into(), Value::str(&offer.description.de)),
                    ("einmalig".into(), Value::Bool(offer.once)),
                ];
                if let Some(reputation) = offer.reputation {
                    map.push(("ruf".into(), Value::int(reputation)));
                }
                if let Some(rank) = &offer.rank_from {
                    map.push(("rang_ab".into(), rank_value(rank)));
                }
                if let Some(rank) = &offer.rank_to {
                    map.push(("rang_bis".into(), rank_value(rank)));
                }
                map.push((
                    "belohnung".into(),
                    Value::Array(
                        offer
                            .rewards
                            .iter()
                            .map(|set| {
                                let mut entry: Map = Vec::new();
                                if let Some(weight) = set.weight {
                                    entry.push(("gewicht".into(), Value::Float(weight)));
                                }
                                let things = set.items.iter().map(|reward| {
                                    let mut item: Map = Vec::new();
                                    thing_fields(&reward.thing, &mut item);
                                    item.push(("menge".into(), Value::int(reward.amount)));
                                    Value::Object(item)
                                });
                                entry.push(("teile".into(), Value::Array(things.collect())));
                                Value::Object(entry)
                            })
                            .collect(),
                    ),
                ));
                map.push((
                    "bauplaene".into(),
                    Value::Array(
                        offer
                            .blueprints
                            .iter()
                            .map(|bp| {
                                Value::Object(vec![
                                    ("klasse".into(), Value::str(&bp.class)),
                                    ("guid".into(), Value::str(&bp.guid)),
                                    ("pool".into(), Value::str(&bp.pool)),
                                    ("name".into(), Value::str(bp.name.as_ref().map_or("", |name| name.en.as_str()))),
                                    (
                                        "name_de".into(),
                                        Value::str(bp.name.as_ref().map_or("", |name| name.de.as_str())),
                                    ),
                                ])
                            })
                            .collect(),
                    ),
                ));
                map.push((
                    "abgaben".into(),
                    Value::Array(
                        offer
                            .demands
                            .iter()
                            .map(|demand| {
                                let mut item: Map = Vec::new();
                                thing_fields(&demand.thing, &mut item);
                                if let Some(amount) = demand.amount {
                                    item.push(("menge".into(), Value::int(amount)));
                                }
                                if let Some((least, most)) = demand.scu {
                                    item.push(("scu_von".into(), Value::int(least)));
                                    item.push(("scu_bis".into(), Value::int(most)));
                                }
                                Value::Object(item)
                            })
                            .collect(),
                    ),
                ));
                Value::Object(map)
            })
            .collect(),
    )
}

/// The whole file: the header and the offers.
pub fn file_value(read: &Wikelo) -> Value {
    let counted = |map: &BTreeMap<String, i64>| {
        Value::Object(map.iter().map(|(key, count)| (key.clone(), Value::int(*count))).collect())
    };
    Value::Object(vec![
        ("format".into(), Value::int(FORMAT)),
        ("version".into(), Value::str(&read.build)),
        ("angebote".into(), offers_value(&read.offers)),
        // Counts of what the reader met, not content of the game: under a header key, so no stand area is made of them.
        (
            "datenfehler".into(),
            Value::Object(vec![
                ("ausgeblendet".into(), counted(&read.left_out)),
                ("unbekannt".into(), counted(&read.unknown)),
            ]),
        ),
    ])
}

/// The offers of a file written by [`file_value`]; empty for a file of another layout.
pub fn offers_from_file(root: &Value) -> Vec<Offer> {
    let format = match root.get("format") {
        Some(Value::Int(text)) => text.parse().unwrap_or(0),
        _ => 0,
    };
    if format != FORMAT {
        return Vec::new();
    }
    let Some(Value::Array(list)) = root.get("angebote") else { return Vec::new() };
    list.iter().filter_map(offer_from_value).collect()
}

fn text_from(value: Option<&Value>, en: &str, de: &str) -> Text {
    let get = |key: &str| value.and_then(|v| v.get(key)).and_then(Value::as_str).unwrap_or_default().to_string();
    Text { en: get(en), de: get(de) }
}

fn int_of(value: &Value, key: &str) -> Option<i64> {
    match value.get(key)? {
        Value::Int(text) => text.parse().ok(),
        Value::Float(x) => Some(*x as i64),
        _ => None,
    }
}

fn thing_from(value: &Value) -> Thing {
    Thing {
        class: value.get("klasse").and_then(Value::as_str).unwrap_or_default().to_string(),
        name: text_from(Some(value), "name", "name_de"),
        path: value.get("pfad").and_then(Value::as_str).unwrap_or_default().to_string(),
    }
}

fn rank_from(value: Option<&Value>) -> Option<Rank> {
    let value = value?;
    Some(Rank { name: text_from(Some(value), "en", "de"), reputation: int_of(value, "ruf")? })
}

fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    match value.get(key) {
        Some(Value::Array(items)) => items,
        _ => &[],
    }
}

fn offer_from_value(value: &Value) -> Option<Offer> {
    let text = |key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    let key = text("key");
    if key.is_empty() {
        return None;
    }
    Some(Offer {
        key,
        debug_name: text("intern"),
        handler: text("gruppe"),
        kind: text("art"),
        title: Text { en: text("titel"), de: text("titel_de") },
        description: Text { en: text("text"), de: text("text_de") },
        once: matches!(value.get("einmalig"), Some(Value::Bool(true))),
        reputation: int_of(value, "ruf"),
        rank_from: rank_from(value.get("rang_ab")),
        rank_to: rank_from(value.get("rang_bis")),
        rewards: list(value, "belohnung")
            .iter()
            .map(|set| RewardSet {
                weight: match set.get("gewicht") {
                    Some(Value::Float(x)) => Some(*x),
                    Some(Value::Int(text)) => text.parse().ok(),
                    _ => None,
                },
                items: list(set, "teile")
                    .iter()
                    .map(|item| Reward { thing: thing_from(item), amount: int_of(item, "menge").unwrap_or(1) })
                    .collect(),
            })
            .collect(),
        blueprints: list(value, "bauplaene")
            .iter()
            .map(|bp| Blueprint {
                class: bp.get("klasse").and_then(Value::as_str).unwrap_or_default().to_string(),
                guid: bp.get("guid").and_then(Value::as_str).unwrap_or_default().to_string(),
                pool: bp.get("pool").and_then(Value::as_str).unwrap_or_default().to_string(),
                name: Some(text_from(Some(bp), "name", "name_de")).filter(|name| !name.en.is_empty()),
            })
            .collect(),
        demands: list(value, "abgaben")
            .iter()
            .map(|item| Demand {
                thing: thing_from(item),
                amount: int_of(item, "menge"),
                scu: int_of(item, "scu_von").zip(int_of(item, "scu_bis")),
            })
            .collect(),
    })
}

/// The offers of the file in the data folder; empty without one.
pub fn load(paths: &versekit_core::paths::Paths) -> Vec<Offer> {
    jsonio::read_json(&paths.app_file(CACHE_FILE)).map(|root| offers_from_file(&root)).unwrap_or_default()
}

/// Whether the file `file` was written in another layout than [`FORMAT`]. False for a missing or unreadable file.
pub fn behind_file(file: &str) -> bool {
    jsonio::read_json(file).ok().and_then(|root| int_of(&root, "format")).is_some_and(|format| format != FORMAT)
}

/// Keeps `read` in the data folder. A reading with fewer than [`MINIMUM`] offers is no reading: a file that holds
/// offers stays; without one the reading is written, so that the next start does not read the game data again.
pub fn save(paths: &versekit_core::paths::Paths, read: &Wikelo) -> bool {
    if read.offers.len() < MINIMUM && !load(paths).is_empty() {
        return false;
    }
    let text = jsonio::dumps(&file_value(read), Some(1), false);
    match jsonio::write_text_atomic(&paths.app_file(CACHE_FILE), &text, jsonio::Newline::Keep) {
        Ok(()) => true,
        Err(error) => {
            versekit_core::errors::record("wikelo.save", &error);
            false
        }
    }
}

// ---------------------------------------------------------------- the game data

/// The records of a DataForge as Record JSON.
struct ForgeRecords<'f, 'a> {
    forge: &'f p4kx_dataforge::DataForge<'a>,
    builder: std::cell::RefCell<p4kx_dataforge::TreeBuilder<'f>>,
    writer: std::cell::RefCell<p4kx_dataforge::RecordJson>,
}

impl<'f> ForgeRecords<'f, '_> {
    fn json(&self, record: &p4kx_dataforge::Record<'f>) -> Option<Json> {
        let tree = self.builder.borrow_mut().build(record).ok()?;
        let mut bytes = Vec::new();
        self.writer.borrow_mut().write(&tree, &mut bytes).ok()?;
        serde_json::from_slice(&bytes).ok()
    }
}

impl Records for ForgeRecords<'_, '_> {
    fn generator(&self) -> Option<Json> {
        let record = self.forge.records_at_path(GENERATOR_PATH).next()?;
        self.json(&record)
    }

    fn record(&self, guid: &str) -> Option<Json> {
        let guid: p4kx_dataforge::Guid = guid.parse().ok()?;
        let record = self.forge.record_by_guid(guid)?;
        self.json(&record)
    }
}

/// The offers of Wikelo in the game data `forge`.
pub fn read_forge(
    forge: &p4kx_dataforge::DataForge<'_>,
    build: &str,
    english: &Localization,
    german: &Localization,
) -> Wikelo {
    let records = ForgeRecords {
        forge,
        builder: std::cell::RefCell::new(p4kx_dataforge::TreeBuilder::new()),
        writer: std::cell::RefCell::new(p4kx_dataforge::RecordJson::new(p4kx_dataforge::JsonLayout::Compact)),
    };
    read(&records, build, english, german)
}

#[cfg(test)]
mod tests;
