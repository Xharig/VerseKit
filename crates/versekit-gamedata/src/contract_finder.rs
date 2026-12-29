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

//! Every contract the stored game data know, one per title key, for the contract finder: the terms and the
//! reputation of the reputation table (`auftragsruf.json`), the blueprints and the payout of the catalog (`missionen`)
//! and the title and description the game shows (`global.ini` that counts). A value the files do not state stays
//! `None`; nothing is filled in.
//!
//! [`arrange`] filters and sorts the contracts as a [`View`] says; [`Choices`] are the values the filters offer.

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::time::SystemTime;

use versekit_core::contract_enemies as enemies;
use versekit_core::contract_rewards::Rewards;
use versekit_core::injection::extra_rank::{self, ExtraRank};
use versekit_core::injection::reputation::{self, key};
use versekit_core::injection::terms::{self, GIVER, LADDER, Waits};
use versekit_core::injection::{self, form};
use versekit_core::jsonio::{self, Map, Value};
use versekit_core::new_contracts;
use versekit_core::patch_changes;
use versekit_core::paths::{Paths, name_key};

/// A reputation a contract gives or takes on success: whom, of which kind, and the amount, `low` to `high` where the
/// contracts of the title differ. `unknown` marks a gain whose amount the game data do not state (`low` and `high`
/// are zero then): the contract gives that reputation, how much is not known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gain {
    pub who: String,
    pub kind: String,
    pub low: i64,
    pub high: i64,
    pub unknown: bool,
}

/// A rank of a faction and the reputation it starts at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rank {
    /// Empty for a rank the game gives no name of its own.
    pub name: String,
    pub reputation: i64,
}

/// One contract, by the key of its title.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contract {
    /// The text key of the title, without `@`, in lower case.
    pub key: String,
    /// The title as the game shows it, placeholders the game fills in as `[NAME]`; `None` without a language file.
    pub title: Option<String>,
    /// The faction that gives the contract.
    pub giver: Option<String>,
    /// The reputation it gives; empty where the table names none.
    pub gains: Vec<Gain>,
    /// How long until it can be taken again, and whether it can.
    pub waits: Waits,
    /// Whether it can be shared in a party.
    pub shareable: Option<bool>,
    /// Where it plays, as the table writes it (`Stanton (Crusader, microTech), Pyro`).
    pub region: Option<String>,
    /// The star systems of [`Contract::region`].
    pub systems: Vec<String>,
    /// Where it is taken, written like [`Contract::region`], which also holds where it leads; `None` where the game
    /// data do not state it.
    pub accept: Option<String>,
    /// The lowest rank that gets it.
    pub rank: Option<Rank>,
    /// The highest rank that still gets it.
    pub rank_max: Option<Rank>,
    /// A rank it asks for that nobody can reach any more.
    pub rank_gone: Option<String>,
    /// Ranks it asks for on top of [`Contract::rank`], with a guild or on another scale.
    pub also: Vec<ExtraRank>,
    /// For a starter contract the number of titles it opens ([`terms::STARTER`]).
    pub starts: Option<u32>,
    /// The reputation scale its ranks are on, by the id of the scale.
    pub ladder: Option<String>,
    /// The blueprints it can award, by name; `None` without a catalog.
    pub blueprints: Option<Vec<String>>,
    /// Those blueprints by the star system that awards them, where the catalog tells them apart.
    pub by_system: Vec<(String, Vec<String>)>,
    /// What it pays in aUEC, where the terms or the catalog say.
    pub reward: Option<i64>,
    /// The reward is only approximate (a base value, or the lowest of several).
    pub reward_approx: bool,
    /// What it costs to take it in aUEC, `low` to `high`.
    pub buy_in: Option<(i64, i64)>,
    /// Its description as the game shows it, without what VerseKit added; placeholders still as `~mission(Name)`.
    pub description: Option<String>,
    /// The enemies the game data expect for it; `None` where they do not clearly state any.
    pub enemies: Option<enemies::Entry>,
    /// The game version that brought it (`5.0.0`, [`new_contracts`]); `None` where none is known to.
    pub new_in: Option<String>,
}

impl Contract {
    /// The gain the list shows: what the giver itself gives, else the first one of another party.
    pub fn shown_gain(&self) -> Option<&Gain> {
        givers_first(&self.gains, |gain| Some(&gain.who) == self.giver.as_ref())
    }

    /// The amount of [`Contract::shown_gain`], `None` without one or where it is not known.
    pub fn gain_value(&self) -> Option<i64> {
        self.shown_gain().filter(|gain| !gain.unknown).map(|gain| gain.high)
    }

    /// The blueprints it can award in `system` (every one without a system), grouped by star system where the catalog
    /// tells them apart: `(system, names)`, the system `None` for blueprints no system is named for.
    pub fn blueprint_groups(&self, system: Option<&str>) -> Vec<(Option<&str>, Vec<&str>)> {
        let all = self.blueprints.iter().flatten().map(String::as_str);
        if self.by_system.is_empty() {
            let all: Vec<&str> = all.collect();
            return if all.is_empty() { Vec::new() } else { vec![(None, all)] };
        }
        let mut groups: Vec<(Option<&str>, Vec<&str>)> = self
            .by_system
            .iter()
            .filter(|(name, _)| system.is_none_or(|wanted| wanted == name))
            .map(|(name, names)| (Some(name.as_str()), names.iter().map(String::as_str).collect()))
            .collect();
        let placed: HashSet<&str> = self.by_system.iter().flat_map(|(_, n)| n.iter().map(String::as_str)).collect();
        let rest: Vec<&str> = all.filter(|name| !placed.contains(name)).collect();
        if !rest.is_empty() {
            groups.push((None, rest));
        }
        groups
    }

    /// The blueprints of [`Contract::blueprint_groups`], each once.
    pub fn blueprints_in(&self, system: Option<&str>) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        for name in self.blueprint_groups(system).into_iter().flat_map(|(_, names)| names) {
            if !found.contains(&name) {
                found.push(name);
            }
        }
        found
    }
}

/// Of the reputation a contract gives, the entry every display shows: the first of the giver, else the first one.
pub(crate) fn givers_first<T>(gains: &[T], is_givers: impl Fn(&T) -> bool) -> Option<&T> {
    gains.iter().find(|gain| is_givers(gain)).or_else(|| gains.first())
}

/// Whether the blueprint `name` is among `have` (the name keys of the collection).
pub fn owns(have: &HashSet<String>, name: &str) -> bool {
    have.contains(&name_key(name))
}

/// The contracts of the data folder, with what the files were when they were read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Finder {
    pub contracts: Vec<Contract>,
    /// The names of the ships of the game data by the tail of their model tag in lower case: what the enemy ships of
    /// [`Contract::enemies`] are called. Empty where no contract has enemies.
    pub ships: HashMap<String, String>,
    /// The reputation scales by their id, each rank in the order of the game.
    pub ladders: HashMap<String, Vec<Rank>>,
    /// The English names of the scales by their id; a scale the game does not name is missing.
    pub ladder_names: HashMap<String, String>,
    /// The game build of the reputation table, empty without one.
    pub version: String,
}

/// When the files the finder reads were written and how long they are: reputation table, catalog, language file,
/// and the comparisons of patches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamps([Option<(SystemTime, u64)>; 3], Vec<(String, u64, u128)>);

impl Stamps {
    /// The stamps of the files of `paths`.
    pub fn of(paths: &Paths) -> Stamps {
        let written = |path: Option<String>| {
            let meta = std::fs::metadata(path?).ok()?;
            Some((meta.modified().ok()?, meta.len()))
        };
        Stamps(
            [
                written(Some(paths.app_file(reputation::CACHE_FILE))),
                written(Some(versekit_core::catalog_cache::current_file(paths))),
                written(versekit_core::game_ini::ini_file(paths)),
            ],
            patch_changes::stamp(paths),
        )
    }
}

/// The contracts of the data folder of `paths` and the game folder it names.
pub fn load(paths: &Paths) -> Finder {
    let table = reputation::load(paths);
    let catalog = jsonio::read_json(&versekit_core::catalog_cache::current_file(paths)).ok();
    let missions = catalog.as_ref().map(versekit_core::mission_log::missions_of);
    let wanted = title_keys(&table, missions.as_ref());
    let entries = catalog.as_ref().map(catalog_entries).unwrap_or_default();
    let described = description_keys(&table, &entries);
    let ini = versekit_core::game_ini::ini_file(paths);
    let game_text = ini
        .as_ref()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| versekit_core::text::decode_ignore(&bytes))
        .unwrap_or_default();
    let titles = titles_of(&game_text, &wanted);
    let originals = ini.as_ref().map(|path| injection::load_origtext_for(paths, path)).unwrap_or_default();
    let texts = descriptions_of(&game_text, &described.values().cloned().collect(), &originals);
    let ships = if table.enemies.is_empty() { HashMap::new() } else { ship_names(paths) };
    let shown = catalog.as_ref().map(shown_titles).unwrap_or_default();
    let terms = jsonio::read_json(&paths.app_file(reputation::CACHE_FILE)).unwrap_or(Value::Null);
    let rewards = Rewards::of_sources(&terms, catalog.as_ref().unwrap_or(&Value::Null), &[]);
    let mut found = contracts(&table, missions.as_ref(), &titles);
    for contract in &mut found {
        // The same source finances and Stream Deck book from.
        if let Some(reward) = rewards.reward_of_key(&contract.key) {
            (contract.reward, contract.reward_approx) = (Some(reward.amount), reward.approx);
        }
        if let Some(entry) = entries.get(&contract.key) {
            contract.by_system = by_system(entry);
        }
        contract.description = described.get(&contract.key).and_then(|key| texts.get(key)).cloned();
    }
    let mut contracts = without_frames(found, &shown);
    mark_new(&mut contracts, &new_contracts::load(paths));
    let named = table.ladder_names.iter().filter_map(|(scale, name)| Some((scale.clone(), name.as_str()?.to_string())));
    Finder {
        contracts,
        version: table.version.clone(),
        ships,
        ladders: ladders_of(&table.ladders),
        ladder_names: named.collect(),
    }
}

/// Gives each contract the version of `history` that brought it.
pub fn mark_new(contracts: &mut [Contract], history: &new_contracts::History) {
    let by_version = new_contracts::by_version(history, contracts.iter().map(|c| c.key.as_str()));
    for contract in contracts {
        contract.new_in =
            by_version.iter().find(|(_, keys)| keys.contains(&contract.key)).map(|(version, _)| version.clone());
    }
}

/// Title key → the entry of the contract in the catalog (`missionen`).
fn catalog_entries(catalog: &Value) -> HashMap<String, &Map> {
    let missions = catalog.as_object().and_then(|c| field(c, "missionen")).and_then(Value::as_object);
    missions.into_iter().flatten().filter_map(|(title, mission)| Some((key(title), mission.as_object()?))).collect()
}

/// The blueprints of a contract of the catalog by star system (`je_system`).
fn by_system(entry: &Map) -> Vec<(String, Vec<String>)> {
    let Some(Value::Object(systems)) = field(entry, "je_system") else { return Vec::new() };
    let mut found: Vec<(String, Vec<String>)> = systems
        .iter()
        .filter_map(|(system, names)| {
            let Value::Array(names) = names else { return None };
            let mut names: Vec<String> = names.iter().filter_map(Value::as_str).map(str::to_string).collect();
            names.sort_by_key(|name| name.to_lowercase());
            names.dedup();
            (!names.is_empty()).then(|| (system.clone(), names))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Title key → the key of the description shown for it: the first the table names (`texte`), else the one of the
/// catalog (`text_key`).
fn description_keys(table: &reputation::Table, entries: &HashMap<String, &Map>) -> HashMap<String, String> {
    let mut found: HashMap<String, String> =
        entries.iter().filter_map(|(title, entry)| Some((title.clone(), key(&text(entry, "text_key")?)))).collect();
    for (title, entry) in &table.terms {
        if let Some(Value::Array(texts)) = entry.as_object().and_then(|e| field(e, "texte"))
            && let Some(first) = texts.iter().find_map(Value::as_str)
        {
            found.insert(key(title), key(first));
        }
    }
    found
}

/// Description key → the text a `global.ini` gives it, for the keys of `wanted`: the stored original where VerseKit
/// wrote into the key (`originals`), else the text without VerseKit's additions, with line breaks and without the
/// emphasis tags. The first line of a key counts.
pub fn descriptions_of(ini: &str, wanted: &HashSet<String>, originals: &Map) -> HashMap<String, String> {
    let name_of = |raw: &str| key(raw.split_once(',').map_or(raw, |(name, _)| name).trim());
    let originals: HashMap<String, &str> =
        originals.iter().filter_map(|(raw, value)| Some((name_of(raw), value.as_str()?))).collect();
    let mut found = HashMap::new();
    for line in ini.lines() {
        let Some((raw, value)) = line.split_once('=') else { continue };
        let name = name_of(raw.trim_start_matches('\u{feff}'));
        if !wanted.contains(&name) || found.contains_key(&name) {
            continue;
        }
        let value = match originals.get(&name) {
            Some(original) => (*original).to_string(),
            None => form::strip_form(value, form::Fallback::Full),
        };
        let shown = readable(&value);
        if !shown.is_empty() {
            found.insert(name, shown);
        }
    }
    found
}

/// `text` of a `global.ini` with real line breaks and without the emphasis tags.
fn readable(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        let tag = rest[at..].find('>').map(|end| &rest[at..=at + end]);
        match tag {
            Some(tag) if tag.trim_start_matches(['<', '/', '~']).starts_with("EM") => rest = &rest[at + tag.len()..],
            _ => {
                out.push('<');
                rest = &rest[at + 1..];
            }
        }
    }
    out.push_str(rest);
    out.replace("\\n", "\n").trim().to_string()
}

/// `text` with every `~mission(Name|Other)` replaced by what `word` gives for `Name`.
pub fn fill_placeholders(text: &str, word: impl Fn(&str) -> String) -> String {
    const START: &str = "~mission(";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(START) {
        let after = &rest[at + START.len()..];
        let Some(end) = after.find(')') else { break };
        out.push_str(&rest[..at]);
        out.push_str(&word(after[..end].split('|').next().unwrap_or_default().trim()));
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// The scales of the table (`leitern`).
fn ladders_of(scales: &Map) -> HashMap<String, Vec<Rank>> {
    scales
        .iter()
        .filter_map(|(scale, ranks)| {
            let Value::Array(ranks) = ranks else { return None };
            let ranks = ranks
                .iter()
                .filter_map(|rank| {
                    let Value::Array(pair) = rank else { return None };
                    let name = pair.first()?.as_str()?.to_string();
                    Some(Rank { name, reputation: pair.get(1).and_then(number)? })
                })
                .collect();
            Some((scale.clone(), ranks))
        })
        .collect()
}

/// Title key → the title keys the catalog names as shown in its place
/// ([`versekit_core::catalog_cache::SHOWN_TITLES`]), all as [`key`] writes them.
fn shown_titles(catalog: &Value) -> HashMap<String, Vec<String>> {
    let missions = catalog.as_object().and_then(|c| field(c, "missionen")).and_then(Value::as_object);
    missions
        .into_iter()
        .flatten()
        .filter_map(|(title, mission)| {
            let Value::Array(shown) = field(mission.as_object()?, versekit_core::catalog_cache::SHOWN_TITLES)? else {
                return None;
            };
            Some((key(title), shown.iter().filter_map(Value::as_str).map(key).collect()))
        })
        .collect()
}

/// Whether `title` is nothing but placeholders the game fills in: `[CONTRACTOR]`, `[NAME]: [TARGET]`.
fn only_placeholders(title: &str) -> bool {
    let words = |text: &str| text.chars().any(char::is_alphanumeric);
    let mut rest = title;
    let mut found = false;
    while let Some((before, after)) = rest.split_once('[') {
        let Some((_, after)) = after.split_once(']') else { return false };
        if words(before) {
            return false;
        }
        found = true;
        rest = after;
    }
    found && !words(rest)
}

/// `contracts` without those whose title is only placeholders (frames the game fills with the title of another
/// contract). A frame stays, under its key, where the contracts `shown` names in its place do not carry all of its
/// blueprints, so none drops out of the list.
pub fn without_frames(mut contracts: Vec<Contract>, shown: &HashMap<String, Vec<String>>) -> Vec<Contract> {
    let is_frame = |contract: &Contract| contract.title.as_deref().is_some_and(only_placeholders);
    let carried: HashMap<String, HashSet<String>> = contracts
        .iter()
        .filter(|contract| !is_frame(contract))
        .map(|contract| (contract.key.clone(), contract.blueprints.iter().flatten().cloned().collect()))
        .collect();
    contracts.retain_mut(|contract| {
        if !is_frame(contract) {
            return true;
        }
        let targets: Vec<&HashSet<String>> =
            shown.get(&contract.key).into_iter().flatten().filter_map(|key| carried.get(key)).collect();
        let lost = contract.blueprints.iter().flatten().any(|name| !targets.iter().any(|names| names.contains(name)));
        if lost {
            contract.title = None;
        }
        lost
    });
    contracts
}

/// The names of the ships of the game data by the [`enemies::model_key`] of their model: the id of a ship without its
/// maker's code, the name as the program writes it ([`versekit_core::ships::maker_once`]). A ship also answers to its
/// id without the variant ending where no other ship has that id itself. A key two ships of different names share is
/// left out: it names none of them.
fn ship_names(paths: &Paths) -> HashMap<String, String> {
    #[derive(serde::Deserialize)]
    struct File {
        #[serde(default)]
        schiffe: HashMap<String, Ship>,
    }
    #[derive(serde::Deserialize)]
    struct Ship {
        id: Option<String>,
        name: Option<String>,
    }
    let Some(file) = std::fs::read(paths.app_file(versekit_core::erkul_slots::GAME_SHIPS_FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<File>(&bytes).ok())
    else {
        return HashMap::new();
    };
    let ships: Vec<(&str, String)> = file
        .schiffe
        .values()
        .filter_map(|ship| {
            let (Some(id), Some(name)) = (&ship.id, &ship.name) else { return None };
            let tail = id.split_once('_').map_or(id.as_str(), |(_, tail)| tail);
            Some((tail, versekit_core::ships::maker_once(name)))
        })
        .collect();
    let mut names = keyed(ships.iter().map(|(tail, name)| (enemies::model_key(tail), name)));
    let variants = keyed(ships.iter().filter_map(|(tail, name)| {
        let base = enemies::without_variant(tail);
        (base != *tail).then(|| (enemies::model_key(base), name))
    }));
    for (key, name) in variants {
        names.entry(key).or_insert(name);
    }
    names.into_iter().filter_map(|(key, name)| Some((key, name?))).collect()
}

/// Each key with its one name; `None` where two different names share it.
fn keyed<'a>(entries: impl Iterator<Item = (String, &'a String)>) -> HashMap<String, Option<String>> {
    let mut names: HashMap<String, Option<String>> = HashMap::new();
    for (key, name) in entries {
        match names.entry(key) {
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert(Some(name.clone()));
            }
            std::collections::hash_map::Entry::Occupied(mut slot) => {
                if slot.get().as_ref() != Some(name) {
                    slot.insert(None);
                }
            }
        }
    }
    names
}

/// The keys of every title the table or the catalog names, without `@`, in lower case.
fn title_keys(table: &reputation::Table, missions: Option<&HashMap<String, Vec<String>>>) -> HashSet<String> {
    let mut keys: HashSet<String> = table.terms.iter().chain(&table.contracts).map(|(k, _)| key(k)).collect();
    keys.extend(missions.into_iter().flat_map(|m| m.keys()).map(|k| key(k)));
    keys.retain(|k| !k.is_empty());
    keys
}

/// Title key (lower case, without `@` and without the variant `,P`) → the text a `global.ini` gives it, for the keys
/// of `wanted`: the marks of VerseKit and other tools taken out, each `~mission(Name)` as `[NAME]`. The first line of
/// a key counts.
pub fn titles_of(ini: &str, wanted: &HashSet<String>) -> HashMap<String, String> {
    let mut found = HashMap::new();
    for line in ini.lines() {
        let Some((raw, text)) = line.split_once('=') else { continue };
        let raw = raw.trim_start_matches('\u{feff}');
        let name = raw.split_once(',').map_or(raw, |(name, _)| name);
        let name = key(name.trim());
        if !wanted.contains(&name) || found.contains_key(&name) {
            continue;
        }
        let shown = placeholders(&versekit_core::mission_log::clean(text));
        if !shown.is_empty() {
            found.insert(name, shown);
        }
    }
    found
}

/// `text` with each `~mission(Name)` (or `~mission(Name|Other)`) as `[NAME]`.
fn placeholders(text: &str) -> String {
    fill_placeholders(text, |name| format!("[{}]", name.to_uppercase())).trim().to_string()
}

fn number(value: &Value) -> Option<i64> {
    match value {
        Value::Int(text) => text.parse().ok(),
        Value::Float(x) if x.is_finite() => Some(x.round() as i64),
        _ => None,
    }
}

/// A number or a list (`[low, high]`, or any other length) as `(least, most)`.
fn span(value: Option<&Value>) -> Option<(i64, i64)> {
    match value? {
        Value::Array(list) if !list.is_empty() => {
            let all: Option<Vec<i64>> = list.iter().map(number).collect();
            let all = all?;
            Some((all.iter().copied().min()?, all.iter().copied().max()?))
        }
        other => number(other).map(|n| (n, n)),
    }
}

fn field<'a>(entry: &'a Map, name: &str) -> Option<&'a Value> {
    entry.iter().find(|(k, _)| k == name).map(|(_, v)| v)
}

fn text(entry: &Map, name: &str) -> Option<String> {
    field(entry, name).and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty()).map(str::to_string)
}

fn rank(entry: &Map, name: &str, reputation: &str) -> Option<Rank> {
    let name = text(entry, name)?;
    let name = terms::rank_name(&name).unwrap_or_default().to_string();
    Some(Rank { name, reputation: field(entry, reputation).and_then(number)? })
}

fn gains(rows: &Value) -> Vec<Gain> {
    let Value::Array(rows) = rows else { return Vec::new() };
    rows.iter()
        .filter_map(|row| {
            let row = row.as_object()?;
            // An amount the table does not know (`null`) is a gain of unknown size, not no gain.
            let unknown = matches!(field(row, "wieviel"), Some(Value::Null));
            let (low, high) = if unknown { (0, 0) } else { span(field(row, "wieviel"))? };
            let who = text(row, "wer").unwrap_or_default();
            let kind = text(row, "was").unwrap_or_default();
            (!who.is_empty() || !kind.is_empty()).then_some(Gain { who, kind, low, high, unknown })
        })
        .collect()
}

/// The star systems of a region as the table writes it, in its order.
pub fn systems_of(region: &str) -> Vec<String> {
    let mut systems = Vec::new();
    let mut depth = 0usize;
    let mut part = String::new();
    for c in region.chars().chain([',']) {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                let system = part.split('(').next().unwrap_or_default().trim().to_string();
                if !system.is_empty() && !systems.contains(&system) {
                    systems.push(system);
                }
                part.clear();
                continue;
            }
            _ => {}
        }
        part.push(c);
    }
    systems
}

/// The contracts of `table`, `missions` (title key → blueprint names of the catalog; `None` without a catalog) and
/// `titles` (title key → shown title), one per title key, by key. [`load`] then takes out the frames with
/// [`without_frames`].
pub fn contracts(
    table: &reputation::Table,
    missions: Option<&HashMap<String, Vec<String>>>,
    titles: &HashMap<String, String>,
) -> Vec<Contract> {
    fn by_key(map: &Map) -> HashMap<String, &Value> {
        map.iter().map(|(k, v)| (key(k), v)).collect()
    }
    let (terms, parties, regions) = (by_key(&table.terms), by_key(&table.contracts), by_key(&table.regions));
    let (foes, accept) = (by_key(&table.enemies), by_key(&table.accept));
    let blueprints: Option<HashMap<String, &Vec<String>>> =
        missions.map(|m| m.iter().map(|(k, names)| (key(k), names)).collect());
    let keys: BTreeSet<String> = title_keys(table, missions).into_iter().collect();
    keys.into_iter()
        .map(|title_key| {
            let entry = terms.get(&title_key).and_then(|v| v.as_object());
            let region = regions
                .get(&title_key)
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|r| !r.is_empty())
                .map(str::to_string);
            Contract {
                title: titles.get(&title_key).cloned(),
                giver: entry.and_then(|e| text(e, GIVER)),
                gains: parties.get(&title_key).map(|rows| gains(rows)).unwrap_or_default(),
                waits: entry.map(Waits::of).unwrap_or_default(),
                ladder: entry.and_then(|e| text(e, LADDER)),
                buy_in: entry.and_then(|e| span(field(e, "buyin"))),
                shareable: entry.and_then(|e| match field(e, "teilbar") {
                    Some(Value::Bool(b)) => Some(*b),
                    _ => None,
                }),
                systems: region.as_deref().map(systems_of).unwrap_or_default(),
                region,
                accept: accept
                    .get(&title_key)
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|a| !a.is_empty())
                    .map(str::to_string),
                rank: entry.and_then(|e| rank(e, "rang", "rep")),
                rank_max: entry.and_then(|e| rank(e, "rang_max", "rep_max")),
                rank_gone: entry
                    .and_then(|e| text(e, terms::RANK_GONE))
                    .map(|gone| terms::rank_name(&gone).unwrap_or_default().to_string()),
                also: entry.map(|e| extra_rank::read(field(e, extra_rank::FIELD))).unwrap_or_default(),
                starts: entry.and_then(|e| match field(e, terms::STARTER) {
                    Some(Value::Int(number)) => number.parse().ok(),
                    _ => None,
                }),
                blueprints: blueprints.as_ref().map(|all| {
                    let mut names = all.get(&title_key).map(|names| (*names).clone()).unwrap_or_default();
                    names.sort_by_key(|name| name.to_lowercase());
                    names.dedup();
                    names
                }),
                enemies: foes.get(&title_key).and_then(|entry| enemies::entry_from(entry)),
                key: title_key,
                by_system: Vec::new(),
                reward: None,
                reward_approx: false,
                description: None,
                new_in: None,
            }
        })
        .collect()
}

/// What the list sorts by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Column {
    #[default]
    Title,
    Rank,
    Gain,
    Reward,
    Cooldown,
    Blueprints,
}

impl Column {
    pub const ALL: [Column; 6] =
        [Column::Title, Column::Rank, Column::Gain, Column::Reward, Column::Cooldown, Column::Blueprints];

    /// Whether the first click sorts from the smallest up: the reputation and the payout start with the most.
    fn starts_ascending(self) -> bool {
        !matches!(self, Column::Gain | Column::Reward)
    }
}

/// How the list is filtered and sorted. An empty filter lets every contract through.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// A part of the title, the key, the giver, the region, a party or a blueprint; capitals and umlauts alike.
    pub text: String,
    /// Only the contracts of this giver.
    pub giver: Option<String>,
    /// Only the contracts that play in this star system; their blueprints are those of the system.
    pub system: Option<String>,
    /// Only the contracts a holder of this rank can take: those on its scale whose lowest rank starts at no more
    /// reputation than this rank does and whose highest rank, where one is named, starts at no less. A contract without
    /// a known lowest rank does not pass.
    pub rank: Option<Rank>,
    /// The scale of [`View::rank`].
    pub ladder: Option<String>,
    /// Only the contracts that award a blueprint.
    pub with_blueprint: bool,
    /// Only the contracts that award a blueprint the collection lacks.
    pub missing: bool,
    /// Only the contracts that can be shared.
    pub shareable: bool,
    /// Only the starter contracts ([`Contract::starts`]).
    pub starters: bool,
    /// Only the contracts this game version brought ([`Contract::new_in`]).
    pub patch: Option<String>,
    pub sort: Column,
    /// Descending when false; a contract without the value sorted stands last either way.
    pub ascending: bool,
}

impl View {
    /// The usual view: every contract, by title.
    pub fn new() -> View {
        View { ascending: true, ..View::default() }
    }

    /// Sorts by `column`; the column sorted already turns its direction.
    pub fn sort_by(&mut self, column: Column) {
        if self.sort == column {
            self.ascending = !self.ascending;
        } else {
            self.sort = column;
            self.ascending = column.starts_ascending();
        }
    }
}

/// Lower case with `ß` as `ss` and the umlauts as `ae`, `oe`, `ue`.
fn fold(text: &str) -> String {
    text.to_lowercase().replace('ß', "ss").replace('ä', "ae").replace('ö', "oe").replace('ü', "ue")
}

fn matches_text(contract: &Contract, wanted: &str) -> bool {
    let has = |text: &str| fold(text).contains(wanted);
    has(&contract.key)
        || contract.title.as_deref().is_some_and(has)
        || contract.giver.as_deref().is_some_and(has)
        || contract.region.as_deref().is_some_and(has)
        // Names a planet where the region names the whole system.
        || contract.accept.as_deref().is_some_and(has)
        || contract.gains.iter().any(|gain| has(&gain.who))
        || contract.blueprints.iter().flatten().any(|name| has(name))
}

/// Whether a holder of the rank `held` on the scale `ladder` can take `contract`; `false` where the contract's lowest
/// rank is unknown, and where its ranks are on another scale.
pub fn takes(contract: &Contract, held: &Rank, ladder: Option<&str>) -> bool {
    let other = ladder.zip(contract.ladder.as_deref()).is_some_and(|(held, asked)| held != asked);
    !other
        && contract.rank.as_ref().is_some_and(|lowest| lowest.reputation <= held.reputation)
        && contract.rank_max.as_ref().is_none_or(|highest| highest.reputation >= held.reputation)
}

/// Whether `contract` passes the filters of `view`; `have` holds the name keys of the blueprints of the collection.
pub fn passes(contract: &Contract, view: &View, have: &HashSet<String>) -> bool {
    let wanted = fold(view.text.trim());
    let system = view.system.as_deref();
    (wanted.is_empty() || matches_text(contract, &wanted))
        && view.giver.as_ref().is_none_or(|giver| contract.giver.as_ref() == Some(giver))
        && view.system.as_ref().is_none_or(|system| contract.systems.contains(system))
        && view.rank.as_ref().is_none_or(|held| takes(contract, held, view.ladder.as_deref()))
        && (!view.with_blueprint || !contract.blueprints_in(system).is_empty())
        && (!view.missing || contract.blueprints_in(system).iter().any(|name| !owns(have, name)))
        && (!view.shareable || contract.shareable == Some(true))
        && (!view.starters || contract.starts.is_some())
        && view.patch.as_ref().is_none_or(|patch| contract.new_in.as_ref() == Some(patch))
}

/// How many contracts pass every filter of `view` but its rank, yet name no lowest rank, so that a rank filter leaves
/// them out.
pub fn without_rank(contracts: &[Contract], view: &View, have: &HashSet<String>) -> usize {
    let other = View { rank: None, ..view.clone() };
    contracts.iter().filter(|contract| contract.rank.is_none() && passes(contract, &other, have)).count()
}

/// What a contract sorts by: a number and a text that breaks a tie; `None` sorts last.
type SortValue = Option<(i64, String)>;

/// The value of `column` a contract sorts by; `None` sorts last. A contract without a personal cooldown counts as 0
/// minutes.
fn sort_value(contract: &Contract, column: Column, system: Option<&str>) -> SortValue {
    let number = |value: i64| Some((value, String::new()));
    match column {
        Column::Title => Some((0, fold(contract.title.as_deref().unwrap_or(&contract.key)))),
        Column::Gain => contract.gain_value().and_then(number),
        Column::Reward => contract.reward.and_then(number),
        Column::Cooldown => match contract.waits.cooldown {
            Some((low, _)) => number(low),
            None if contract.waits.none || contract.waits.abandoned.is_some() => number(0),
            None => None,
        },
        Column::Rank => contract.rank.as_ref().and_then(|rank| number(rank.reputation)),
        Column::Blueprints => {
            contract.blueprints.as_ref().and_then(|_| number(contract.blueprints_in(system).len() as i64))
        }
    }
}

/// The places in `contracts` of those `view` lets through, in its order; contracts equal in the column sorted stand
/// by title.
pub fn arrange(contracts: &[Contract], view: &View, have: &HashSet<String>) -> Vec<usize> {
    let mut shown: Vec<(usize, SortValue, String)> = contracts
        .iter()
        .enumerate()
        .filter(|(_, contract)| passes(contract, view, have))
        .map(|(at, contract)| {
            let value = sort_value(contract, view.sort, view.system.as_deref());
            (at, value, fold(contract.title.as_deref().unwrap_or(&contract.key)))
        })
        .collect();
    shown.sort_by(|(_, a, a_title), (_, b, b_title)| {
        let order = match (a, b) {
            (Some(a), Some(b)) => {
                let order = a.cmp(b);
                if view.ascending { order } else { order.reverse() }
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };
        order.then_with(|| a_title.cmp(b_title))
    });
    shown.into_iter().map(|(at, ..)| at).collect()
}

/// The values the filters offer: every giver and star system the contracts name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choices {
    /// In alphabetical order.
    pub givers: Vec<String>,
    /// In alphabetical order.
    pub systems: Vec<String>,
    /// The versions that brought contracts and how many each, the newest first.
    pub patches: Vec<(String, usize)>,
}

impl Choices {
    pub fn of(contracts: &[Contract]) -> Choices {
        let mut brought: HashMap<&str, usize> = HashMap::new();
        for version in contracts.iter().filter_map(|c| c.new_in.as_deref()) {
            *brought.entry(version).or_default() += 1;
        }
        let mut patches: Vec<(String, usize)> = brought.into_iter().map(|(v, n)| (v.to_string(), n)).collect();
        patches.sort_by_key(|(version, _)| std::cmp::Reverse(versekit_core::patch_history::rank(version)));
        let givers: BTreeSet<&str> = contracts.iter().filter_map(|c| c.giver.as_deref()).collect();
        let systems: BTreeSet<&str> = contracts.iter().flat_map(|c| c.systems.iter().map(String::as_str)).collect();
        Choices {
            givers: givers.into_iter().map(str::to_string).collect(),
            systems: systems.into_iter().map(str::to_string).collect(),
            patches,
        }
    }
}

impl Finder {
    /// The ranks a player can hold with `giver`, each with its scale: every rank of the scales its contracts are on,
    /// in the order of the game, scale by scale, the scale of the most contracts first. Without the scales (an older
    /// table) the lowest ranks its contracts name, by reputation.
    pub fn ranks_of(&self, giver: &str) -> Vec<(Option<String>, Rank)> {
        let mine = || self.contracts.iter().filter(|c| c.giver.as_deref() == Some(giver));
        let scales: BTreeSet<&str> =
            mine().filter_map(|c| c.ladder.as_deref()).filter(|s| self.ladders.contains_key(*s)).collect();
        if !scales.is_empty() {
            let used = |scale: &str| mine().filter(|c| c.ladder.as_deref() == Some(scale)).count();
            let mut scales: Vec<&str> = scales.into_iter().collect();
            scales.sort_by_key(|scale| std::cmp::Reverse(used(scale)));
            return scales
                .into_iter()
                .flat_map(|scale| {
                    self.ladders.get(scale).into_iter().flatten().map(move |r| (Some(scale.to_string()), r.clone()))
                })
                .collect();
        }
        let mut ranks: Vec<Rank> = Vec::new();
        for rank in mine().filter_map(|c| c.rank.as_ref()) {
            if !ranks.iter().any(|known| known == rank) {
                ranks.push(rank.clone());
            }
        }
        ranks.sort_by(|a, b| a.reputation.cmp(&b.reputation).then_with(|| fold(&a.name).cmp(&fold(&b.name))));
        ranks.into_iter().map(|rank| (None, rank)).collect()
    }

    /// How many contracts of `giver` are on the scale `ladder`.
    pub fn on_ladder(&self, giver: &str, ladder: &str) -> usize {
        let on = |c: &&Contract| c.giver.as_deref() == Some(giver) && c.ladder.as_deref() == Some(ladder);
        self.contracts.iter().filter(on).count()
    }
}

#[cfg(test)]
mod tests;
