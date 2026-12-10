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

//! `versekit-parity rahmen <auszug> <ausgabe.json>`: for every title and description key a contract of the extract
//! names whose English text is one placeholder of the contractor (a frame), the keys the game shows in its place
//! ([`versekit_gamedata::contract_reputation::shown`]), all contracts of the extract, with blueprints or without.
//! Written as `{"titel": {key: [shown, ...]}, "texte": {key: [shown, ...]}}`, keys without `@` in lower case.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use versekit_gamedata::contract_reputation;

type Shown = BTreeMap<String, BTreeSet<String>>;

fn plain(key: &str) -> String {
    key.trim_start_matches('@').to_lowercase()
}

pub fn run(folder: &str, out: &str) -> Result<(), String> {
    let folder = Path::new(folder);
    let keys = crate::extract::shown_keys(folder)?;
    let file = folder.join("contracts.json");
    let bytes = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let contracts: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let named = |contract: &serde_json::Value, field: &str| {
        contract.get(field).and_then(|text| text.get("key")).and_then(serde_json::Value::as_str).map(plain)
    };
    let (mut titles, mut texts): (Shown, Shown) = (BTreeMap::new(), BTreeMap::new());
    for contract in contract_reputation::entries(&contracts) {
        let (shown_titles, shown_texts) = contract_reputation::shown(contract, &keys);
        for (field, shown, table) in [("title", shown_titles, &mut titles), ("description", shown_texts, &mut texts)] {
            let Some(name) = named(contract, field) else { continue };
            let shown: BTreeSet<String> = shown.into_iter().map(plain).filter(|key| *key != name).collect();
            if !shown.is_empty() {
                table.entry(name).or_default().extend(shown);
            }
        }
    }
    println!("{} Rahmen-Titel, {} Rahmen-Beschreibungen", titles.len(), texts.len());
    let value = serde_json::json!({ "titel": titles, "texte": texts });
    std::fs::write(out, serde_json::to_vec_pretty(&value).map_err(|e| e.to_string())?)
        .map_err(|e| format!("{out}: {e}"))
}
