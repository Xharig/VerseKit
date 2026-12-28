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

//! Which contracts a game version brought, by the key of their title.
//!
//! A contract is new where the contract tables of a build name it and those of the build before do not, and the
//! English texts of the game got its title with that build. The second half keeps out contracts that only a newer
//! reader finds: their titles were in the game before. A contract whose title the texts do not hold at all cannot be
//! told either way and does not count.
//!
//! Two sources, joined by [`load`]: `daten/neue-auftraege.json`, shipped with the program, and the comparisons this
//! device made itself (`Patches/eigen-<build>.json`, field [`FIELD`]). Only LIVE builds count, all builds of one
//! version (`5.0.0`) are one, and a contract counts for the first version that has it.

use std::collections::{BTreeMap, BTreeSet};

use crate::jsonio::{self, Value};
use crate::patch_history::rank;
use crate::paths::Paths;
use crate::stands::Stand;

/// The field of an own comparison that lists the new contracts.
pub const FIELD: &str = "neue_auftraege";

/// The channel whose builds count.
const CHANNEL: &str = "LIVE";

/// The areas of a stand whose entries are contracts by the key of their title.
const AREAS: [&str; 4] = ["auftragsruf.angaben", "auftragsruf.auftraege", "auftragsruf.regionen", "katalog.missionen"];

/// The area of the English texts of a stand, by text key.
const TEXTS: &str = "texte.en";

const BUNDLED: &str = include_str!("../../../daten/neue-auftraege.json");

/// The new contracts by game version (`5.0.0`), each key in one version only.
pub type History = BTreeMap<String, BTreeSet<String>>;

/// A title key or text key as it is compared: without `@`, without the variant `,P`, in lower case.
pub fn key(raw: &str) -> String {
    let raw = raw.trim().trim_start_matches('@');
    raw.split_once(',').map_or(raw, |(name, _)| name).to_lowercase()
}

/// The keys of the entries of `areas`.
fn keys_of(stand: &Stand, areas: &[&str]) -> BTreeSet<String> {
    areas.iter().filter_map(|name| stand.areas.get(*name)).flat_map(|a| a.entries.keys()).map(|k| key(k)).collect()
}

/// The contracts `new` brought over `old`; `None` where one of the two has no English texts to tell by.
pub fn between(old: &Stand, new: &Stand) -> Option<BTreeSet<String>> {
    let (before, now) = (keys_of(old, &[TEXTS]), keys_of(new, &[TEXTS]));
    if before.is_empty() || now.is_empty() {
        return None;
    }
    let known = keys_of(old, &AREAS);
    // Without any contract before, every contract would read as new.
    if known.is_empty() {
        return None;
    }
    Some(
        keys_of(new, &AREAS)
            .into_iter()
            .filter(|k| !k.is_empty() && !known.contains(k) && now.contains(k) && !before.contains(k))
            .collect(),
    )
}

/// The version without channel and change number (`5.0.0` of `5.0.0-live.13486822`).
fn short(version: &str) -> &str {
    version.split('-').next().unwrap_or_default()
}

/// Adds the keys `found` of `version` to `into`.
fn add<'a>(into: &mut History, version: &str, found: impl IntoIterator<Item = &'a Value>) {
    let keys: Vec<String> = found.into_iter().filter_map(Value::as_str).map(key).filter(|k| !k.is_empty()).collect();
    if !version.is_empty() && !keys.is_empty() {
        into.entry(version.to_string()).or_default().extend(keys);
    }
}

/// Leaves each key in the lowest version that has it, and no version without one.
fn once(mut history: History) -> History {
    let mut versions: Vec<String> = history.keys().cloned().collect();
    versions.sort_by_key(|v| rank(v));
    let mut seen = BTreeSet::new();
    for version in versions {
        if let Some(keys) = history.get_mut(&version) {
            keys.retain(|k| seen.insert(k.clone()));
        }
    }
    history.retain(|_, keys| !keys.is_empty());
    history
}

fn read_shipped(text: &str) -> History {
    let mut found = History::new();
    let Ok(root) = jsonio::loads(text) else { return found };
    let Some(Value::Object(patches)) = root.get("patches") else { return found };
    for (version, entry) in patches {
        if let Some(Value::Array(keys)) = entry.get("neu") {
            add(&mut found, short(version), keys);
        }
    }
    found
}

/// Adds what the own comparisons of LIVE builds found.
fn read_own(paths: &Paths, into: &mut History) {
    let folder = crate::patch_changes::folder(paths);
    for (name, ..) in crate::patch_changes::stamp(paths) {
        if !name.starts_with(crate::patch_changes::OWN_PREFIX) {
            continue;
        }
        // Most comparisons list no contract; only one that does is read as JSON.
        let Ok(body) = std::fs::read_to_string(paths.host.flavor.join(&folder, &name)) else { continue };
        if !body.contains(FIELD) {
            continue;
        }
        let Ok(root) = jsonio::loads(&body) else { continue };
        let text = |field: &str| root.get(field).and_then(Value::as_str).unwrap_or_default();
        if text("quelle") != crate::stand_diff::SOURCE || !text("kanal").eq_ignore_ascii_case(CHANNEL) {
            continue;
        }
        if let Some(Value::Array(keys)) = root.get(FIELD) {
            add(into, short(text("version")), keys);
        }
    }
}

/// The new contracts by version: the shipped list and what this device compared itself.
pub fn load(paths: &Paths) -> History {
    let mut all = read_shipped(BUNDLED);
    read_own(paths, &mut all);
    once(all)
}

/// The shipped list alone.
pub fn shipped() -> History {
    once(read_shipped(BUNDLED))
}

/// The new contracts of `history` that are among `known`, the contracts there are, newest version first; a version
/// with none of them is left out. Every count of new contracts per version is the length of one of these sets.
pub fn by_version<'a>(history: &History, known: impl IntoIterator<Item = &'a str>) -> Vec<(String, BTreeSet<String>)> {
    let known: BTreeSet<&str> = known.into_iter().collect();
    let mut found: Vec<(String, BTreeSet<String>)> = history
        .iter()
        .map(|(version, keys)| {
            (version.clone(), keys.iter().filter(|k| known.contains(k.as_str())).cloned().collect::<BTreeSet<_>>())
        })
        .filter(|(_, keys)| !keys.is_empty())
        .collect();
    found.sort_by_key(|(version, _)| std::cmp::Reverse(rank(version)));
    found
}

#[cfg(test)]
mod tests;
