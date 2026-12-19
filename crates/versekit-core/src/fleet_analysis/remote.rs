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

//! The data of the fleet analysis kept up to date: once a day VerseKit fetches `loops.json`, `ships.json` and
//! `included.json` of the Fleetmanifest (Maluh, MIT) from the `main` branch on GitHub, trims them to the form of the
//! bundled data and keeps them in [`CACHE`]. The newer of the bundled and the fetched data is the one in use
//! ([`super::data`]). A failed fetch, a garbled answer or a list that is too short changes nothing and says nothing:
//! the bundled data (or the last good fetch) stay.

use std::sync::atomic::{AtomicBool, Ordering};

use super::{Data, FETCHED, bundled};
use crate::errors;
use crate::jsonio::{self, Map, Value};
use crate::paths::Paths;
use crate::scmdb::FetchError;
use crate::stock_fetch::{Fetch, switched_off};
use crate::uex::{DAY, Store};

/// The folder of the three files on GitHub (branch `main`).
pub const BASE: &str = "https://raw.githubusercontent.com/MaluhTV/SC_Fleetmanifest/main/flottenmanifest/data";
/// The three files fetched from [`BASE`].
pub const FILES: [&str; 3] = ["loops.json", "ships.json", "included.json"];
/// The repository the data come from, as the page names it.
pub const REPOSITORY: &str = "https://github.com/MaluhTV/SC_Fleetmanifest";
/// The file in the data folder.
pub const CACHE: &str = "flottenmanifest.json";
/// The format number of [`CACHE`].
pub const FORMAT: i64 = 1;
/// Fewer ships than this is no list of the Fleetmanifest: it is not taken.
pub const LEAST_SHIPS: usize = 50;

const STORE: Store = Store::new(CACHE, FORMAT, DAY).unstamped();

fn array(value: Option<&Value>) -> &[Value] {
    match value {
        Some(Value::Array(items)) => items,
        _ => &[],
    }
}

/// The fields of `source` named in `keys`, in that order, where they are there.
fn picked(source: &Value, keys: &[&str]) -> Map {
    keys.iter().filter_map(|k| source.get(k).map(|v| (k.to_string(), v.clone()))).collect()
}

/// A ship of `ships.json` trimmed to the fields the analysis uses (as `tools/fleetmanifest_convert.py` does).
fn trimmed_ship(ship: &Value) -> Option<Value> {
    ship.get("name")?.as_str().filter(|n| !n.is_empty())?;
    let mut out = picked(ship, &["name"]);
    let filled = |key: &str| ship.get(key).is_some_and(|v| matches!(v, Value::Array(a) if !a.is_empty()));
    if filled("aliases") {
        out.extend(picked(ship, &["aliases"]));
    }
    out.extend(picked(ship, &["size", "status", "loops"]));
    if filled("motherships") {
        out.extend(picked(ship, &["motherships"]));
    }
    if ship.get("archetype").and_then(Value::as_str).is_some_and(|a| !a.is_empty()) {
        out.extend(picked(ship, &["archetype"]));
    }
    if matches!(ship.get("upgradeable"), Some(Value::Bool(false))) {
        out.push(("upgradeable".to_string(), Value::Bool(false)));
    }
    Some(Value::Object(out))
}

/// The three files as the root object of the bundled form (`source`, `loops`, `ships`, `included`), or `None` where
/// one of them does not have the shape.
pub fn convert(loops: &Value, ships: &Value, included: &Value) -> Option<Map> {
    let loops_out: Vec<Value> = array(loops.get("loops"))
        .iter()
        .filter(|l| l.get("id").and_then(Value::as_str).is_some_and(|id| !id.is_empty()))
        .map(|l| Value::Object(picked(l, &["id", "group", "de", "en"])))
        .collect();
    let ships_out: Vec<Value> = array(ships.get("ships")).iter().filter_map(trimmed_ship).collect();
    let parents: Map = match included.get("parents") {
        Some(Value::Object(items)) => {
            items.iter().filter(|(_, v)| matches!(v, Value::Array(_))).map(|(k, v)| (k.clone(), v.clone())).collect()
        }
        _ => return None,
    };
    if loops_out.is_empty() || ships_out.is_empty() {
        return None;
    }
    let updated = ships.get("meta")?.get("updated")?.as_str()?.to_string();
    let source = vec![
        ("repository".to_string(), Value::str(REPOSITORY)),
        ("commit".to_string(), Value::str("")),
        ("commit_date".to_string(), Value::str("")),
        ("ships_updated".to_string(), Value::str(updated)),
        ("license".to_string(), Value::str("MIT")),
    ];
    Some(vec![
        ("source".to_string(), Value::Object(source)),
        ("loops".to_string(), Value::Array(loops_out)),
        ("ships".to_string(), Value::Array(ships_out)),
        ("included".to_string(), Value::Object(parents)),
    ])
}

/// Is this a list of the Fleetmanifest, not an empty or cut one?
fn usable(data: &Data) -> bool {
    data.ships.len() >= LEAST_SHIPS && !data.loops.is_empty() && !data.source.ships_updated.is_empty()
}

fn parse(bytes: &[u8]) -> Option<Value> {
    jsonio::loads(std::str::from_utf8(bytes).ok()?).ok()
}

/// Fetches the three files, trims them and writes [`CACHE`]; the data of it, or `None` where anything failed (the
/// file stays as it was). Fetching nothing because the net is off is no error; every other failure goes to the
/// error log only.
pub fn fetch_and_store(paths: &Paths, now: f64, fetch: Fetch<'_>) -> Option<Data> {
    let mut docs = Vec::with_capacity(FILES.len());
    for file in FILES {
        let url = format!("{BASE}/{file}");
        match fetch(&url) {
            Err(FetchError::Offline) => return None,
            Err(error) => {
                errors::record("fleet_analysis.fetch", &error);
                return None;
            }
            Ok(bytes) => match parse(&bytes) {
                Some(doc) => docs.push(doc),
                None => {
                    errors::record("fleet_analysis.fetch", &format!("unreadable answer for {file}"));
                    return None;
                }
            },
        }
    }
    let root = convert(&docs[0], &docs[1], &docs[2])?;
    let data = Data::from_root(&root);
    if !usable(&data) {
        errors::record("fleet_analysis.fetch", &"the fetched list is too short");
        return None;
    }
    STORE.save(paths, root, true, now).ok()?;
    Some(data)
}

/// Puts `data` in use where they are not older than the data in use.
pub fn install(data: Data) -> bool {
    if !usable(&data) {
        return false;
    }
    let mut slot = FETCHED.write().unwrap_or_else(|e| e.into_inner());
    let current: &Data = (*slot).unwrap_or_else(bundled);
    if data.source.ships_updated < current.source.ships_updated {
        return false;
    }
    *slot = Some(Box::leak(Box::new(data)));
    true
}

/// The data of [`CACHE`], or `None` without a usable file.
pub fn stored(paths: &Paths) -> Option<Data> {
    let Some(Value::Object(root)) = STORE.load(paths) else { return None };
    let data = Data::from_root(&root);
    usable(&data).then_some(data)
}

/// Puts the stored data in use, once per run; true where they were taken.
pub fn use_stored_once(paths: &Paths) -> bool {
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::SeqCst) {
        return false;
    }
    stored(paths).is_some_and(install)
}

/// One pass: the stored data in use, and where the stored file is older than a day a fresh fetch, put in use too.
/// True where the data are as fresh as a day or were just fetched.
pub fn refresh(paths: &Paths, now: f64, fetch: Fetch<'_>) -> bool {
    use_stored_once(paths);
    if switched_off(&paths.host) {
        return false;
    }
    if !STORE.stale(paths, now) {
        return true;
    }
    match fetch_and_store(paths, now, fetch) {
        Some(data) => {
            install(data);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths_in(name: &str) -> (Paths, std::path::PathBuf) {
        let folder = std::env::temp_dir().join(format!("versekit-fleet-{name}-{}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let home = folder.to_string_lossy().into_owned();
        let host =
            crate::paths::Host::new(crate::pypath::Flavor::native(), &[(crate::envvars::ENV_HOME, &home)], &home);
        (Paths::new(host), folder)
    }

    fn loops_doc() -> String {
        r#"{"loops": [
            {"id": "fighter", "group": "combat", "de": "Jäger", "en": "Fighters", "icon": "x"},
            {"id": "cargo", "group": "supply", "de": "Fracht", "en": "Cargo"},
            {"id": "snub", "group": "multi", "de": "Snub", "en": "Snub"}]}"#
            .to_string()
    }

    fn ships_doc(count: usize, updated: &str) -> String {
        let ships: Vec<String> = (0..count)
            .map(|i| {
                format!(
                    r#"{{"name": "Ship {i}", "size": "S1", "status": "flight-ready", "loops": {{"fighter": "primary"}}, "crew": 2, "notes": "x", "aliases": [], "upgradeable": false}}"#
                )
            })
            .collect();
        format!(r#"{{"meta": {{"updated": "{updated}"}}, "ships": [{}]}}"#, ships.join(","))
    }

    fn included_doc() -> String {
        r#"{"checked": "2026-12-01", "parents": {"Ship 1": ["Ship 2"], "Broken": "no list"}}"#.to_string()
    }

    fn fetcher(loops: String, ships: String, included: String) -> impl Fn(&str) -> Result<Vec<u8>, FetchError> + Sync {
        move |url: &str| {
            let body = if url.ends_with("/loops.json") {
                &loops
            } else if url.ends_with("/ships.json") {
                &ships
            } else {
                &included
            };
            Ok(body.clone().into_bytes())
        }
    }

    #[test]
    fn the_three_files_become_the_bundled_form() {
        let docs = [loops_doc(), ships_doc(60, "2026-12-01"), included_doc()];
        let parsed: Vec<Value> = docs.iter().map(|d| parse(d.as_bytes()).unwrap()).collect();
        let root = convert(&parsed[0], &parsed[1], &parsed[2]).unwrap();
        let data = Data::from_root(&root);
        assert_eq!(data.ships.len(), 60);
        assert_eq!(data.loops.len(), 3);
        assert_eq!(data.source.ships_updated, "2026-12-01");
        assert!(data.find("Ship 7", "").is_some_and(|s| !s.upgradeable), "the flag of the ship stays");
        // only what the analysis uses is kept
        let text = jsonio::dumps(&Value::Object(root), None, false);
        assert!(!text.contains("notes") && !text.contains("crew") && !text.contains("icon"), "{text}");
        // a list that is no list in the parents stays out
        assert!(!text.contains("no list"));
    }

    #[test]
    fn a_fetch_is_kept_for_a_day_and_read_back() {
        let (paths, folder) = paths_in("keep");
        let fetch = fetcher(loops_doc(), ships_doc(60, "2026-12-01"), included_doc());
        let data = fetch_and_store(&paths, 1000.0, &fetch).expect("fetched");
        assert_eq!(data.ships.len(), 60);
        assert!(!STORE.stale(&paths, 1000.0 + DAY - 1.0));
        assert!(STORE.stale(&paths, 1000.0 + DAY + 1.0));
        let back = stored(&paths).expect("stored");
        assert_eq!(back.ships.len(), 60);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_failed_garbled_or_short_answer_changes_nothing() {
        let (paths, folder) = paths_in("bad");
        let offline = |_: &str| -> Result<Vec<u8>, FetchError> { Err(FetchError::Offline) };
        assert!(fetch_and_store(&paths, 1000.0, &offline).is_none());
        let failed = |_: &str| -> Result<Vec<u8>, FetchError> { Err(FetchError::Failed("503".into())) };
        assert!(fetch_and_store(&paths, 1000.0, &failed).is_none());
        let garbled = fetcher("<html>".into(), ships_doc(60, "2026-12-01"), included_doc());
        assert!(fetch_and_store(&paths, 1000.0, &garbled).is_none());
        let short = fetcher(loops_doc(), ships_doc(LEAST_SHIPS - 1, "2026-12-01"), included_doc());
        assert!(fetch_and_store(&paths, 1000.0, &short).is_none(), "too few ships");
        assert!(stored(&paths).is_none(), "nothing was written");
        assert!(!std::path::Path::new(&STORE.path(&paths)).exists());
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn data_older_than_the_data_in_use_are_not_taken() {
        let newer = {
            let docs = [loops_doc(), ships_doc(60, "9999-01-01"), included_doc()];
            let parsed: Vec<Value> = docs.iter().map(|d| parse(d.as_bytes()).unwrap()).collect();
            Data::from_root(&convert(&parsed[0], &parsed[1], &parsed[2]).unwrap())
        };
        let older = {
            let docs = [loops_doc(), ships_doc(60, "2000-01-01"), included_doc()];
            let parsed: Vec<Value> = docs.iter().map(|d| parse(d.as_bytes()).unwrap()).collect();
            Data::from_root(&convert(&parsed[0], &parsed[1], &parsed[2]).unwrap())
        };
        assert!(!install(older), "older than the bundled data");
        assert!(usable(&newer));
    }
}
