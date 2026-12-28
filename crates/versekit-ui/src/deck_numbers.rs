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

//! The figures of the key "Zahlen" of the Stream Deck: the revenue of the finance page and the count of the
//! blueprints. The overlay asks for them in a thread of its own, only while a key "Zahlen" is on a deck, and hands the
//! result to the Stream Deck interface only when it changed.
//!
//! Every part is worked out again only when its files changed (their time of change and size are looked at, nothing
//! is loaded for that): the money when the data folder changed, the blueprints when the collection file, the catalog
//! cache or the game archive changed. The blueprints are counted as the list counts them ([`ListData::have`]: every
//! entry of the collection), so the key and the page always show the same number; the catalog is loaded only for
//! the total and dropped at once: only the keys held and the total stay.

use std::collections::HashSet;
use std::fs;
use std::time::SystemTime;

use serde_json::{Map, Value, json};
use versekit_core::collection;
use versekit_core::finance::DeckFigure;
use versekit_core::paths::Paths;

use crate::blueprint_list::ListData;
use crate::finance_page::{self, Data};

/// How long the money may stand without a new working out although no file changed: the windows of "today" and of the
/// last seven days move with the time.
const MONEY_MAX_AGE: i64 = 600;

/// Time of change and size of a file or of the files of a folder: what tells that something changed.
type Stamp = (SystemTime, u64);

/// What the last working out knew, so that the next one reads only what changed.
#[derive(Clone, Debug, Default)]
pub struct Cache {
    money_stamp: Option<Stamp>,
    money_at: i64,
    money: Vec<DeckFigure>,
    /// The stamps of the collection, the catalog cache and the game archive at the last count.
    blueprint_stamp: Option<(Option<Stamp>, Option<Stamp>, Option<Stamp>)>,
    held: HashSet<String>,
    /// The blueprints held at the first count of this run: what is "new in this session" is counted from it.
    baseline: Option<HashSet<String>>,
    total: Option<usize>,
    /// The number of blueprints held, as [`ListData::held_count`] gives it.
    count: usize,
}

fn file_stamp(path: &str) -> Option<Stamp> {
    let meta = fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

/// The newest time of change and the sum of the sizes of the files directly in the folder.
fn folder_stamp(folder: &str) -> Option<Stamp> {
    let mut newest = SystemTime::UNIX_EPOCH;
    let mut size = 0u64;
    for entry in fs::read_dir(folder).ok()?.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() {
            continue;
        }
        if let Ok(modified) = meta.modified() {
            newest = newest.max(modified);
        }
        size = size.wrapping_add(meta.len());
    }
    Some((newest, size))
}

impl Cache {
    /// The field of the state for the Stream Deck ([`versekit_core::streamdeck::FIELD_NUMBERS`]), worked out from the
    /// files of the data folder; what did not change since the last time is taken from the cache.
    pub fn figures(&mut self, paths: &Paths, now: i64) -> Value {
        self.refresh_money(paths, now);
        self.refresh_blueprints(paths);
        let mut out = Map::new();
        for (id, amount, approx) in &self.money {
            out.insert((*id).to_string(), json!({"zahl": amount.round(), "ungefaehr": approx}));
        }
        if !self.held.is_empty() || self.total.is_some() {
            let new = self.baseline.as_ref().map_or(0, |start| self.held.difference(start).count());
            if let Some(total) = self.total {
                out.insert("bauplaene_gesamt".into(), json!({"zahl": self.count, "von": total}));
            }
            out.insert("bauplaene_neu".into(), json!({"zahl": new}));
        }
        if out.is_empty() { Value::Null } else { Value::Object(out) }
    }

    fn refresh_money(&mut self, paths: &Paths, now: i64) {
        let stamp = folder_stamp(&paths.app_folder());
        if self.money_stamp.is_some() && stamp == self.money_stamp && now - self.money_at < MONEY_MAX_AGE {
            return;
        }
        self.money = finance_page::deck_figures(&Data::load(paths));
        self.money_stamp = stamp;
        self.money_at = now;
    }

    fn refresh_blueprints(&mut self, paths: &Paths) {
        let stands = (
            file_stamp(&paths.app_file(collection::FILE_NAME)),
            file_stamp(&paths.app_file(versekit_gamedata::list::CACHE_FILE)),
            paths.archive_file().and_then(|file| file_stamp(&file)),
        );
        if self.blueprint_stamp == Some(stands) {
            return;
        }
        self.blueprint_stamp = Some(stands);
        // The catalog that stands (the cache, else the last build) is loaded for this one count and dropped at once;
        // the build that may be due is the window's to start, never this count's.
        if let Some(list) = versekit_gamedata::list::start_catalog(paths).catalog.map(|c| ListData::load_with(paths, c))
        {
            let (held, total) = count_blueprints(&list);
            if self.baseline.is_none() {
                self.baseline = Some(held.clone());
            }
            self.held = held;
            self.total = Some(total);
            self.count = list.held_count();
        }
    }
}

/// The blueprints held and the total of the catalog, as the list counts them.
pub fn count_blueprints(list: &ListData) -> (HashSet<String>, usize) {
    (list.have.clone(), list.count().of(list.catalog.blueprints.len()))
}

#[cfg(test)]
mod tests {
    use versekit_core::catalog_cache::{Blueprint, CatalogCache};

    use super::*;

    fn list(known: &[&str], held: &[&str]) -> ListData {
        let blueprints =
            known.iter().map(|k| Blueprint { key: (*k).into(), name: (*k).into(), ..Blueprint::default() });
        let catalog = CatalogCache { blueprints: blueprints.collect(), ..CatalogCache::default() };
        let have = held.iter().map(|k| (*k).to_string()).collect();
        ListData::new(catalog, have, HashSet::new(), HashSet::new())
    }

    #[test]
    fn the_key_counts_every_blueprint_held_like_the_page() {
        // Two of three blueprints held, and a key of the collection the catalog has no hit for.
        let list = list(&["arrow", "glacier", "tarantula"], &["arrow", "glacier", "gone_from_the_game"]);
        let (held, total) = count_blueprints(&list);
        // The one without an entry stands in both numbers, as on the page.
        assert_eq!((held.len(), total), (3, 4));
        assert_eq!(held.len(), list.held_count(), "the key and the page count the same entries");
    }

    #[test]
    fn new_in_this_session_counts_every_blueprint_gained() {
        let before = list(&["arrow", "glacier", "tarantula"], &["arrow"]);
        let mut cache = Cache::default();
        let (start, _) = count_blueprints(&before);
        cache.baseline = Some(start);
        // A key without a hit comes into the collection, and a known one: both are new.
        let after = list(&["arrow", "glacier", "tarantula"], &["arrow", "glacier", "unknown_one"]);
        let (held, _) = count_blueprints(&after);
        cache.held = held;
        let new = cache.baseline.as_ref().map_or(0, |start| cache.held.difference(start).count());
        assert_eq!(new, 2);
    }
}
