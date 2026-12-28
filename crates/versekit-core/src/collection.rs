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

//! The user's own blueprint collection, the list of "which ones do I have"
//! (`bestand.json`).
//!
//! Every blueprint that shows up in the Game.log is recorded permanently:
//!
//! ```json
//! {"version": 3, "stand": "2026-08-24 02:31:00",
//!  "bauplaene": {"7ca 'nargun'": {"name": "7CA 'Nargun'", "quelle": "log",
//!                                 "zeit": "2026-08-24 02:31:00"}}}
//! ```
//!
//! The key is `paths::name_key` of the name. Sources: `log`, `nachlese`
//! (log backup), `launcher`, `import`, `start` (starter blueprint), `hand`
//! (ticked off manually) and `basetool`.
//!
//! ⚠ Stored strings stay German because they are in every user's files:
//! `bestand.json`, `bestand.bak.json`, `hochwasser.json`, the keys `version`,
//! `stand`, `bauplaene`, `name`, `quelle`, `zeit`, `ordner`, the source values
//! and `unbekannt` in `by_source`.
//!
//! The collection stays a JSON object (`jsonio::Map`) so that unknown fields
//! and values are preserved unchanged when saving.
//!
//! Gaps for components not yet ported: the catalog (`Catalog`) and the
//! original names from the `Data.p4k` (`phrases::ArchiveText`). The output
//! files come from `export::FileExports`.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io;
use std::sync::{LazyLock, OnceLock};

use regex::Regex;

use crate::errors;
use crate::jsonio::{self, Map, Value, map_set};
use crate::paths::{Paths, name_key, py_int};
use crate::phrases::{EnglishNames, unresolved_key};
use crate::text::{py_isspace, py_strip};

/// File format version. 3: `name_key` also normalizes the language of the
/// quantity label. 4: `name_key` drops a bracketed class code in front of the
/// name (`[CIV-S3-A] Kragen`). Older collections are migrated on load.
pub const FILE_VERSION: i64 = 4;

/// The copy of the collection kept before the migration to version 4 joins entries, written once.
pub const VERSION_BACKUP: &str = "bestand.vor-version-4.json";

/// Ranking of the sources: an entry is only upgraded, never downgraded.
///
/// ⚠ The log is at the top: `restorable` counts by this field what comes back
/// on its own after a reset. `basetool` (no proof in the game) is at the very
/// bottom.
pub const RANK: [(&str, i32); 8] = [
    ("basetool", 0),
    ("launcher", 1),
    ("import", 1),
    ("hand", 2),
    // Read at the crafting terminal by the blueprint scan: the player's own act, as one ticked by hand.
    ("scan", 2),
    ("start", 3),
    ("log", 4),
    ("nachlese", 4),
];

/// VerseKit rebuilds these sources on its own after a reset.
pub const RESTORABLE: [&str; 3] = ["log", "nachlese", "start"];

/// From this many words on, matching by word set is allowed.
pub const MIN_WORDS: usize = 2;

/// Names a blueprint was stored under that no other rule leads back to its catalog name: (old, catalog name).
const OLD_NAMES: [(&str, &str); 1] = [("parallax", "Parallax Energy Assault Rifle")];

/// The collection file in the app folder.
pub const FILE_NAME: &str = "bestand.json";

/// The start of the name of the copy kept before [`Collection::align`] merges two entries into one, followed by
/// the time and `.json`.
pub const MERGE_BACKUP: &str = "bestand.vor-zusammenfuehrung-";

/// The mark holding the highest blueprint count ever seen.
pub const HIGH_WATER_FILE: &str = "hochwasser.json";

/// Where the mark of the highest blueprint count lies: next to the second pointer, outside the data folder; with a
/// test channel followed in its own data area, so its blueprints are never held against those of LIVE.
pub fn high_water_path(paths: &Paths) -> String {
    let flavor = paths.host.flavor;
    if let Some(channel) = paths.test_channel() {
        return flavor.join(&paths.test_data_folder(channel), HIGH_WATER_FILE);
    }
    flavor.join(&flavor.dirname(&paths.second_pointer()), HIGH_WATER_FILE)
}

/// A trailing parenthesis at the end of the name.
static SUFFIX_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\s\x1c-\x1f]*\([^()]*\)[\s\x1c-\x1f]*\z").expect("fester Ausdruck"));

/// Rank of a source; anything unknown counts as 0.
pub fn rank(source: Option<&Value>) -> i32 {
    match source {
        Some(Value::Str(s)) => RANK.iter().find(|(name, _)| name == s).map_or(0, |(_, r)| *r),
        _ => 0,
    }
}

/// Local time as `YYYY-MM-DD HH:MM:SS`.
pub fn now_text() -> String {
    let (y, mo, d, h, mi, s) = jsonio::local_time();
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

// ------------------------------------------------------------ Interfaces

/// The blueprints the catalog knows: comparison key → display name (`n`), if
/// the entry has one.
#[derive(Clone, Default)]
pub struct Known {
    entries: HashMap<String, Option<String>>,
    words: OnceLock<Vec<(String, HashSet<String>)>>,
    loose: OnceLock<HashMap<String, String>>,
}

/// A comparison key without the quotes and with one blank between words: how a name reads when a tool took the
/// quotes out (`Yubarev "Igniter" Pistol` and `yubarev igniter pistol` have the same one).
pub fn loose_key(name: &str) -> String {
    let key: String = name_key(name).chars().filter(|c| *c != '\'').collect();
    key.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Known {
    pub fn new(entries: impl IntoIterator<Item = (String, Option<String>)>) -> Known {
        Known { entries: entries.into_iter().collect(), words: OnceLock::new(), loose: OnceLock::new() }
    }

    /// Like [`Known::get`], for a key as [`loose_key`] writes it: only where exactly one entry has it.
    pub fn get_loose(&self, loose: &str) -> Option<Option<&str>> {
        let index = self.loose.get_or_init(|| {
            let mut index: HashMap<String, String> = HashMap::new();
            let mut twice = HashSet::new();
            for key in self.entries.keys() {
                if index.insert(loose_key(key), key.clone()).is_some() {
                    twice.insert(loose_key(key));
                }
            }
            index.retain(|k, _| !twice.contains(k));
            index
        });
        index.get(loose).and_then(|key| self.get(key))
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn contains(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    /// The display name for a key: `None` if the key is missing;
    /// `Some(None)` if the entry carries no name.
    pub fn get(&self, key: &str) -> Option<Option<&str>> {
        self.entries.get(key).map(|n| n.as_deref().filter(|s| !s.is_empty()))
    }

    /// Each key with its word set, computed once.
    fn words(&self) -> &[(String, HashSet<String>)] {
        self.words.get_or_init(|| self.entries.keys().map(|k| (k.clone(), split_words(k))).collect())
    }
}

/// The catalog, counterpart to `catalog.load()['bauplaene']`.
///
/// ⚠ Gap: the catalog has not been ported yet. An error while loading means
/// "leave names unchanged".
pub trait Catalog {
    fn known(&self) -> Result<Known, String>;
}

/// No catalog: empty, like a missing catalog file.
pub struct NoCatalog;

impl Catalog for NoCatalog {
    fn known(&self) -> Result<Known, String> {
        Ok(Known::default())
    }
}

/// The output files (Basetool, scmdb, full backup, contract log), after every
/// save (`export::FileExports`).
pub trait Exports {
    fn archive(&self, data: &Map) -> Result<(), String>;
}

/// No output.
pub struct NoExports;

impl Exports for NoExports {
    fn archive(&self, _data: &Map) -> Result<(), String> {
        Ok(())
    }
}

/// Fewer blueprints than ever before: now, high-water mark, folder from back then.
#[derive(Clone, Debug, PartialEq)]
pub struct Shrinkage {
    pub now: usize,
    pub highest: i128,
    pub folder: Value,
}

impl Shrinkage {
    /// The folder from back then as text (`str()`); `None` where it is empty or missing.
    pub fn folder_text(&self) -> Option<String> {
        truthy(&self.folder).then(|| crate::basetool::error::py_str(&self.folder))
    }
}

// ------------------------------------------------------------ JSON helpers

fn get<'m>(map: &'m Map, key: &str) -> Option<&'m Value> {
    map.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn get_mut<'m>(map: &'m mut Map, key: &str) -> Option<&'m mut Value> {
    map.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v)
}

/// Like `dict.pop(key, None)`.
fn pop(map: &mut Map, key: &str) -> Option<Value> {
    let pos = map.iter().position(|(k, _)| k == key)?;
    Some(map.remove(pos).1)
}

/// Truth value as in Python.
pub(crate) fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Int(text) => text.trim_start_matches('-').bytes().any(|b| b != b'0'),
        Value::Float(x) => *x != 0.0,
        Value::Str(s) => !s.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

/// Like `str(value)` for the values that can occur in a collection.
///
/// ⚠ Python writes lists and objects with `repr`; here they appear as JSON.
pub(crate) fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Int(text) => text.clone(),
        Value::Float(x) if x.is_nan() => "nan".into(),
        Value::Float(x) if x.is_infinite() => if *x > 0.0 { "inf" } else { "-inf" }.into(),
        Value::Float(x) => jsonio::float_text(*x),
        Value::Str(s) => s.clone(),
        other => jsonio::dumps(other, None, false),
    }
}

/// Field of an entry; an entry that is not an object has no fields.
fn field<'v>(entry: &'v Value, key: &str) -> Option<&'v Value> {
    entry.as_object().and_then(|m| get(m, key))
}

/// `entry.get(key) or fallback` as text.
fn field_or(entry: &Value, key: &str, fallback: &str) -> String {
    field(entry, key).filter(|v| truthy(v)).map_or_else(|| fallback.to_string(), py_str)
}

/// Words like Python's `str.split()`.
fn split_words(text: &str) -> HashSet<String> {
    text.split(py_isspace).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// The blueprints of a collection; empty if the field is missing.
pub fn blueprints(data: &Map) -> &[(String, Value)] {
    match get(data, "bauplaene") {
        Some(Value::Object(map)) => map,
        _ => &[],
    }
}

/// The blueprints for modification; if the field is missing, it is created.
fn blueprints_mut(data: &mut Map) -> &mut Map {
    if !matches!(get(data, "bauplaene"), Some(Value::Object(_))) {
        map_set(data, "bauplaene", Value::Object(Map::new()));
    }
    match get_mut(data, "bauplaene") {
        Some(Value::Object(map)) => map,
        _ => unreachable!("eben angelegt"),
    }
}

/// `data.get('version', 1) < FILE_VERSION`; `None` where Python would abort
/// with `TypeError` (text, list, object, `null`).
fn version_below(version: Option<&Value>) -> Option<bool> {
    match version {
        None => Some(true),
        Some(Value::Bool(_)) => Some(true),
        Some(Value::Int(text)) => {
            Some(text.parse::<i128>().map_or(text.starts_with('-'), |n| n < i128::from(FILE_VERSION)))
        }
        Some(Value::Float(x)) => Some(*x < FILE_VERSION as f64),
        Some(_) => None,
    }
}

// ------------------------------------------------------------ Stateless reading

/// Run stored keys through `name_key` again.
///
/// ⚠ Older collections carry keys with a class suffix (`xl-1 (mil/2/a)`), a
/// quantity word or a bracketed class code (`[civ-s3-a] kragen`); the list
/// would not find them. If two old keys map to the same new one, they become
/// one entry: see [`renew_keys_joining`]. True if a key changed.
pub fn renew_keys(data: &mut Map) -> bool {
    renew_keys_joining(data).0
}

/// [`renew_keys`], and how many entries became one with another. The joined entry keeps the entry already under
/// the new key (else the first), with the older time and the higher source by [`RANK`] of the two, and every
/// field only the other has.
pub fn renew_keys_joining(data: &mut Map) -> (bool, usize) {
    let old: Map = match get(data, "bauplaene") {
        Some(Value::Object(map)) => map.clone(),
        _ => Map::new(),
    };
    let mut fresh_map = Map::new();
    let mut changed = false;
    let mut joined = 0;
    for (key, entry) in old {
        let mut entry = if matches!(entry, Value::Object(_)) { entry } else { Value::Object(Map::new()) };
        // ⚠ Marks another tool wrote into the names of the game (`X <EM4>[BP]</EM4>`) are no part of the name.
        let shown = field_or(&entry, "name", &key);
        let plain = marks_removed(&shown);
        let renamed = plain != shown;
        if renamed && let Value::Object(map) = &mut entry {
            map_set(map, "name", Value::Str(plain.clone()));
        }
        let fresh = name_key(&plain);
        let settled = fresh == key && !renamed;
        if !settled {
            changed = true;
        }
        let Some(present) = get_mut(&mut fresh_map, &fresh) else {
            fresh_map.push((fresh, entry));
            continue;
        };
        joined += 1;
        let (mut base, other) = if settled { (entry, present.clone()) } else { (present.clone(), entry) };
        take_older_time(&mut base, &other);
        take_higher_source(&mut base, &other);
        if let (Value::Object(map), Value::Object(theirs)) = (&mut base, &other) {
            for (name, value) in theirs {
                if get(map, name).is_none() {
                    map.push((name.clone(), value.clone()));
                }
            }
        }
        *present = base;
    }
    if changed {
        map_set(data, "bauplaene", Value::Object(fresh_map));
    }
    (changed, joined)
}

/// `name` without the marks that a foreign text file put into the names of the game (`<EM4>[BP]</EM4>`, the block
/// of earlier versions, the reward of a contract title), by the cleaning of the contract titles; a name whose own
/// brackets stand outside such a mark stays as it is. A name that would be empty stays.
pub fn marks_removed(name: &str) -> String {
    let plain = crate::export::clean_title(name);
    if plain.is_empty() || plain == py_strip(name) { name.to_string() } else { plain }
}

/// Does a name of the collection carry such a mark (the collection is then cleaned once)?
fn has_marked_name(data: &Map) -> bool {
    blueprints(data).iter().any(|(key, entry)| {
        let name = field(entry, "name").and_then(Value::as_str).unwrap_or(key);
        marks_removed(name) != name
    })
}

/// Is a name in the collection still the raw text key of the game (`@Nozzle_FuelGiver_GRIN_NozzleSecure_Name`)?
fn has_raw_key(data: &Map) -> bool {
    blueprints(data).iter().any(|(key, entry)| {
        let name = field(entry, "name").and_then(Value::as_str).unwrap_or(key);
        unresolved_key(py_strip(name)).is_some()
    })
}

/// Remove a blueprint from the collection (untick it). True if it was in there.
pub fn remove(data: &mut Map, name: &str) -> bool {
    pop(blueprints_mut(data), &name_key(name)).is_some_and(|v| !matches!(v, Value::Null))
}

pub fn contains(data: &Map, name: &str) -> bool {
    let key = name_key(name);
    blueprints(data).iter().any(|(k, _)| *k == key)
}

/// All names in comparison form.
pub fn keys(data: &Map) -> BTreeSet<String> {
    blueprints(data).iter().map(|(k, _)| k.clone()).collect()
}

/// Like `keys`, but without what came only from the Basetool (such a
/// blueprint counts as a find as soon as it shows up in the Game.log).
pub fn keys_seen_in_game(data: &Map) -> BTreeSet<String> {
    blueprints(data)
        .iter()
        .filter(|(_, e)| field(e, "quelle").and_then(Value::as_str) != Some("basetool"))
        .map(|(k, _)| k.clone())
        .collect()
}

/// The names in their original spelling as found, alphabetical.
pub fn names(data: &Map) -> Vec<String> {
    let mut out: Vec<String> = blueprints(data).iter().map(|(k, e)| field_or(e, "name", k)).collect();
    out.sort();
    out
}

pub fn count(data: &Map) -> usize {
    blueprints(data).len()
}

/// How many blueprints come from where, in order of first appearance.
pub fn by_source(data: &Map) -> Vec<(String, usize)> {
    let mut counter: Vec<(String, usize)> = Vec::new();
    for (_, entry) in blueprints(data) {
        let source = field_or(entry, "quelle", "unbekannt");
        match counter.iter_mut().find(|(s, _)| *s == source) {
            Some((_, n)) => *n += 1,
            None => counter.push((source, 1)),
        }
    }
    counter
}

/// How many blueprints come back on their own after a reset.
pub fn restorable(data: &Map) -> usize {
    blueprints(data)
        .iter()
        .filter(|(_, e)| field(e, "quelle").and_then(Value::as_str).is_some_and(|q| RESTORABLE.contains(&q)))
        .count()
}

/// The entry `present` takes the time of `other` where that is older; an empty time counts as unknown.
fn take_older_time(present: &mut Value, other: &Value) {
    let time = |e: &Value| field(e, "zeit").filter(|v| truthy(v)).map(py_str).unwrap_or_default();
    let (mine, theirs) = (time(present), time(other));
    if !theirs.is_empty()
        && (mine.is_empty() || theirs < mine)
        && let Value::Object(map) = present
    {
        map_set(map, "zeit", Value::Str(theirs));
    }
}

/// The entry `present` takes the source of `other` where that ranks higher, as [`Collection::add`] does.
fn take_higher_source(present: &mut Value, other: &Value) {
    if rank(field(other, "quelle")) > rank(field(present, "quelle"))
        && let Some(source) = field(other, "quelle").cloned()
        && let Value::Object(map) = present
    {
        map_set(map, "quelle", source);
    }
}

/// An old name whose words are contained in exactly one catalog name,
/// otherwise the name unchanged.
///
/// ⚠ No guessing here: at least `MIN_WORDS` words, and exactly one catalog
/// entry must contain all of them. A wrongly matched blueprint is worse than
/// one openly listed as unmatched.
pub fn unique_match(name: &str, known: &Known) -> String {
    let words = split_words(&name_key(name));
    if words.len() < MIN_WORDS {
        return name.to_string();
    }
    let mut hits = known.words().iter().filter(|(_, w)| words.is_subset(w)).map(|(k, _)| k);
    match (hits.next(), hits.next()) {
        (Some(hit), None) => known.get(hit).flatten().unwrap_or(hit).to_string(),
        _ => name.to_string(),
    }
}

// ------------------------------------------------------------ Collection with storage

/// The collection with everything it needs from outside.
pub struct Collection<'a> {
    pub paths: &'a Paths,
    pub catalog: &'a dyn Catalog,
    pub names: &'a dyn EnglishNames,
    pub exports: &'a dyn Exports,
    /// Clock for `stand` and `zeit` (`now_text`, fixed in test runs).
    pub clock: fn() -> String,
}

impl Collection<'_> {
    pub fn path(&self) -> String {
        self.paths.app_file(FILE_NAME)
    }

    pub fn empty(&self) -> Map {
        vec![
            ("version".into(), Value::int(FILE_VERSION)),
            ("stand".into(), Value::Str((self.clock)())),
            ("bauplaene".into(), Value::Object(Map::new())),
        ]
    }

    /// Collection from disk. A broken file is reported and set aside, then
    /// the backup applies; if neither is usable, an empty collection (startup
    /// never fails because of this).
    ///
    /// ⚠ Migrate first, then raise the version, and write only if something
    /// actually changed. The check is against `FILE_VERSION`, not a fixed
    /// number.
    ///
    /// ⚠ If `version` holds text or a container, Python aborts with
    /// `TypeError`; here the collection stays unchanged in that case.
    pub fn load(&self) -> Map {
        let Some(mut data) = self.read_object() else {
            return self.empty();
        };
        if version_below(get(&data, "version")) == Some(true) {
            // The migration saves: it goes again from what is on disk under the write lock, so that a write of
            // another process in between is not overwritten.
            let _lock = jsonio::lock_saves();
            let Some(fresh) = self.read_object() else {
                return self.empty();
            };
            data = fresh;
            if version_below(get(&data, "version")) == Some(true) {
                let before = data.clone();
                let (changed, joined) = renew_keys_joining(&mut data);
                map_set(&mut data, "version", Value::int(FILE_VERSION));
                // Entries that become one: the collection as it was is kept beside it first, and the joined ones
                // were counted twice, not lost. Where the copy or the collection cannot be written, nothing
                // changes, and the next load tries again.
                if joined > 0 {
                    if let Err(e) = self.keep_before_version(&before) {
                        errors::record("collection.load", &e);
                        return self.heal_stored(before);
                    }
                    if !self.save(&mut data) {
                        return self.heal_stored(before);
                    }
                    let text = format!("{joined} entries joined on the way to version {FILE_VERSION}");
                    errors::note("collection.load", &text);
                    self.lower_high_water(joined);
                } else if changed {
                    self.save(&mut data);
                }
            }
        }
        if get(&data, "version").is_none() {
            data.push(("version".into(), Value::int(FILE_VERSION)));
        }
        let data = self.clear_marked_names(data);
        self.heal_stored(data)
    }

    /// Names with marks of a foreign text file (`X <EM4>[BP]</EM4>`) are cleaned once when the collection is
    /// loaded: `X` stands once, with the earlier time and the higher source of the entries that became one, and
    /// nothing is lost. The collection as it was is kept beside it first; where that or the saving fails,
    /// nothing changes and the next load tries again.
    fn clear_marked_names(&self, data: Map) -> Map {
        if !has_marked_name(&data) {
            return data;
        }
        let _lock = jsonio::lock_saves();
        let Some(before) = self.read_object() else { return data };
        let mut fresh = before.clone();
        let (_, joined) = renew_keys_joining(&mut fresh);
        if let Err(e) = self.keep_before_merge(&before) {
            errors::record("collection.load", &e);
            return data;
        }
        if !self.save(&mut fresh) {
            return data;
        }
        errors::note("collection.load", &format!("marks cleaned from the names, {joined} entries joined"));
        self.lower_high_water(joined);
        fresh
    }

    /// Names stored as a raw text key heal when the collection is loaded, and the healed collection is saved
    /// (again from what is on disk under the write lock). Without the original texts of the game nothing changes.
    fn heal_stored(&self, data: Map) -> Map {
        if !has_raw_key(&data) {
            return data;
        }
        let _lock = jsonio::lock_saves();
        let Some(mut fresh) = self.read_object() else { return data };
        if self.heal_raw_keys(&mut fresh) == 0 {
            return data;
        }
        self.save(&mut fresh);
        fresh
    }

    /// The file as a map with a `bauplaene` object, or `None`.
    fn read_object(&self) -> Option<Map> {
        let valid = |d: &Value| matches!(d, Value::Object(_));
        let Some(Value::Object(data)) = jsonio::load_json(&self.path(), Some(&valid), "collection.load") else {
            return None;
        };
        matches!(get(&data, "bauplaene"), Some(Value::Object(_))).then_some(data)
    }

    /// Writes the collection with a backup (`bestand.bak.json`) and without
    /// leaving partial files. A failure is reported; the output files follow
    /// afterwards.
    pub fn save(&self, data: &mut Map) -> bool {
        map_set(data, "version", Value::int(FILE_VERSION));
        map_set(data, "stand", Value::Str((self.clock)()));
        let target = self.path();
        let value = Value::Object(std::mem::take(data));
        let result = jsonio::save_json(&target, &value, 1, true);
        if let Value::Object(map) = value {
            *data = map;
        }
        match result {
            Ok(()) => {
                self.update_exports(data);
                true
            }
            Err(e) => {
                errors::record("collection.save", &e);
                false
            }
        }
    }

    /// Bring the output files up to date, silently (the collection is
    /// already safe on disk by then). An error is only reported.
    fn update_exports(&self, data: &Map) {
        if let Err(e) = self.exports.archive(data) {
            errors::record("collection.update_exports", &e);
        }
    }

    /// Where the highest blueprint count ever seen is stored: next to the
    /// second pointer, not in the data folder.
    pub fn high_water_file(&self) -> String {
        high_water_path(self.paths)
    }

    /// The stored mark: (high-water mark, folder). `Err` where Python raises
    /// an exception (not JSON, not an object, not a number).
    fn read_high_water(&self, mark: &str) -> Result<(i128, Value), ()> {
        let stored = jsonio::read_json(mark).map_err(|_| ())?;
        let map = stored.as_object().ok_or(())?;
        let highest = match get(map, "bauplaene").filter(|v| truthy(v)) {
            None => 0,
            Some(v) => py_int(v).ok_or(())?,
        };
        Ok((highest, get(map, "ordner").cloned().unwrap_or(Value::Null)))
    }

    /// Are there suddenly fewer blueprints than ever before? Then `Some`.
    ///
    /// ⚠ The check is against the high-water mark, not the last run: a
    /// collection never shrinks on its own. If it does, something is wrong
    /// with its location. A new high-water mark is remembered along with the
    /// folder.
    pub fn check_shrinkage(&self, data: &Map) -> Option<Shrinkage> {
        let now = count(data);
        let mark = self.high_water_file();
        let (highest, folder) = if crate::paths::is_file(&mark) {
            self.read_high_water(&mark).unwrap_or((0, Value::Null))
        } else {
            (0, Value::Null)
        };
        if now as i128 >= highest {
            let _ = self.write_high_water(now as i128, Value::Str(self.paths.app_folder()));
            return None;
        }
        Some(Shrinkage { now, highest, folder })
    }

    /// Writes the mark: `count` blueprints in `folder`, with the time of the clock.
    fn write_high_water(&self, count: i128, folder: Value) -> io::Result<()> {
        let flavor = self.paths.host.flavor;
        let mark = self.high_water_file();
        jsonio::make_dirs(&flavor.dirname(&mark))?;
        let temp = format!("{mark}.tmp");
        let value = Value::Object(vec![
            ("bauplaene".into(), Value::Int(count.to_string())),
            ("ordner".into(), folder),
            ("stand".into(), Value::Str((self.clock)())),
        ]);
        jsonio::write_new(&temp, &jsonio::file_bytes(&value, 2))?;
        jsonio::os_replace(&temp, &mark)
    }

    /// Lowers a stored mark by `merged` entries that became one with another: they were counted twice, not lost.
    /// A blueprint missing besides them still shows against the lowered mark.
    fn lower_high_water(&self, merged: usize) {
        let mark = self.high_water_file();
        if merged == 0 || !crate::paths::is_file(&mark) {
            return;
        }
        let Ok((highest, folder)) = self.read_high_water(&mark) else { return };
        if let Err(e) = self.write_high_water((highest - merged as i128).max(0), folder) {
            errors::record("collection.high_water", &e);
        }
    }

    /// Like `check_shrinkage`, but without changing the mark.
    pub fn shrinkage_state(&self) -> Option<Shrinkage> {
        let data = self.load();
        let now = count(&data);
        let mark = self.high_water_file();
        if !crate::paths::is_file(&mark) {
            return None;
        }
        let (highest, folder) = self.read_high_water(&mark).ok()?;
        if now as i128 >= highest {
            return None;
        }
        Some(Shrinkage { now, highest, folder })
    }

    /// Delete the mark, after a deliberate reset.
    pub fn reset_high_water(&self) {
        let _ = jsonio::remove_file(&self.high_water_file());
    }

    /// Remove the collection from disk, along with the high-water mark.
    ///
    /// ⚠ A file that is already missing counts as success: `None`. Otherwise
    /// the error.
    pub fn reset(&self) -> Option<io::Error> {
        self.reset_high_water();
        match jsonio::remove_file(&self.path()) {
            Ok(()) => None,
            Err(e) if jsonio::is_not_found(&e) => None,
            Err(e) => Some(e),
        }
    }

    /// The name as the catalog knows it, without appended details.
    ///
    /// ⚠ After unlocking, the game often writes `Balandin (S3 B Military)` to
    /// the log, because tools append class and size to the names. The
    /// parenthesis is only cut off if the full name is unknown and the
    /// shortened one is known (catalog names sometimes carry one themselves).
    /// After that: word set (`unique_match`), then the reverse lookup from the
    /// translation.
    ///
    /// ⚠ Pass `known` through when many names are processed in a row; without
    /// it, the function fetches the catalog itself every time.
    pub fn catalog_name(&self, name: &str, known: Option<&Known>) -> String {
        if name.is_empty() {
            return String::new();
        }
        let loaded;
        let known = match known {
            Some(k) => k,
            None => match self.catalog.known() {
                Ok(k) => {
                    loaded = k;
                    &loaded
                }
                Err(_) => return name.to_string(),
            },
        };
        if known.is_empty() || known.contains(&name_key(name)) {
            return name.to_string();
        }
        let short = py_strip(&SUFFIX_RE.replace(name, "")).to_string();
        if !short.is_empty() && short != name && known.contains(&name_key(&short)) {
            return short;
        }
        let old = name_key(if short.is_empty() { name } else { &short });
        if let Some((_, current)) = OLD_NAMES.iter().find(|(was, _)| *was == old)
            && let Some(listed) = known.get(&name_key(current))
        {
            return listed.unwrap_or(current).to_string();
        }
        let found = unique_match(name, known);
        if found != name {
            return found;
        }
        let back = self.translated_back(if short.is_empty() { name } else { &short }, known);
        back.filter(|b| !b.is_empty()).unwrap_or_else(|| name.to_string())
    }

    /// The catalog name for a translated item name, only if exactly one
    /// English name of the key is in the catalog.
    pub fn translated_back(&self, name: &str, known: &Known) -> Option<String> {
        let mut hits: Vec<(String, String)> = Vec::new();
        for english in self.names.english_names(name) {
            let key = name_key(&english);
            if let Some(n) = known.get(&key) {
                let value = n.map_or_else(|| english.clone(), String::from);
                match hits.iter_mut().find(|(k, _)| *k == key) {
                    Some(slot) => slot.1 = value,
                    None => hits.push((key, value)),
                }
            }
        }
        if hits.len() != 1 {
            return None;
        }
        hits.pop().map(|(_, v)| v)
    }

    /// The original texts of the game by key, in lower case, from the names the `Data.p4k` gave
    /// (`namen-original.json`); empty without them.
    fn original_texts(&self) -> HashMap<String, String> {
        match jsonio::read_json(&self.paths.app_file(crate::asop::NAMES_FILE)) {
            Ok(Value::Object(names)) => names
                .into_iter()
                .filter_map(|(key, value)| match value {
                    Value::Str(text) if !py_strip(&text).is_empty() => Some((key.to_lowercase(), text)),
                    _ => None,
                })
                .collect(),
            _ => HashMap::new(),
        }
    }

    /// The name for an unresolved text key (`@Nozzle_FuelGiver_GRIN_NozzleSecure_Name`), `None` where `name` is no
    /// such key or the game's texts do not have it.
    fn resolve_raw(&self, name: &str, texts: &HashMap<String, String>) -> Option<String> {
        let key = unresolved_key(py_strip(name))?;
        texts.get(&key.to_lowercase()).map(|text| py_strip(text).to_string())
    }

    /// Heals names that were stored as the raw text key (`@Nozzle_…_Name`) instead of the name of the item:
    /// the key is looked up in the game's own texts again. An entry whose key is not found stays as it is, for a
    /// later try; if the blueprint already exists under the right name, the entry of that name stays. Number of
    /// healed entries.
    pub fn heal_raw_keys(&self, data: &mut Map) -> usize {
        if !has_raw_key(data) {
            return 0;
        }
        let texts = self.original_texts();
        if texts.is_empty() {
            return 0;
        }
        let bp = blueprints_mut(data);
        let snapshot: Vec<String> = bp.iter().map(|(k, _)| k.clone()).collect();
        let mut healed = 0;
        for key in snapshot {
            let Some(entry) = get(bp, &key) else { continue };
            let old_name = field(entry, "name").and_then(Value::as_str).unwrap_or(&key).to_string();
            let Some(new_name) = self.resolve_raw(&old_name, &texts) else { continue };
            let new_key = name_key(&new_name);
            if new_key.is_empty() {
                continue;
            }
            let Some(mut entry) = pop(bp, &key) else { continue };
            if !bp.iter().any(|(k, _)| *k == new_key) {
                if let Value::Object(map) = &mut entry {
                    map_set(map, "name", Value::Str(new_name));
                }
                bp.push((new_key, entry));
            }
            healed += 1;
        }
        healed
    }

    /// Align stored names with the catalog. Number of corrected entries; 0
    /// means "nothing to do".
    ///
    /// ⚠ If the blueprint already exists under the correct name, the two become one: the existing entry stays
    /// with its name, takes the higher source by [`RANK`] and the older time of the two (`Helix II Bergbaulaser`
    /// from reading an old log with a German translation and `Helix II Mining Laser` are one blueprint). Before
    /// such a merge the
    /// collection as it was is kept beside it ([`MERGE_BACKUP`]) and the merge is noted; where that copy cannot
    /// be written, nothing changes.
    ///
    /// ⚠ A name that is not text is left as is; Python aborts there.
    pub fn align(&self, data: &mut Map) -> usize {
        let Ok(known) = self.catalog.known() else { return 0 };
        let before = data.clone();
        let bp = blueprints_mut(data);
        let snapshot: Vec<String> = bp.iter().map(|(k, _)| k.clone()).collect();
        let mut fixed = 0;
        let mut merged: Vec<(String, String)> = Vec::new();
        for key in snapshot {
            let Some(entry) = get(bp, &key) else { continue };
            let old_name = match field(entry, "name").filter(|v| truthy(v)) {
                None => key.clone(),
                Some(Value::Str(s)) => s.clone(),
                Some(_) => continue,
            };
            let new_name = self.catalog_name(&old_name, Some(&known));
            if new_name == old_name {
                continue;
            }
            let Some(mut entry) = pop(bp, &key) else { continue };
            let new_key = name_key(&new_name);
            match get_mut(bp, &new_key) {
                None => {
                    if let Value::Object(map) = &mut entry {
                        map_set(map, "name", Value::Str(new_name));
                    }
                    bp.push((new_key, entry));
                }
                Some(present) => {
                    take_older_time(present, &entry);
                    take_higher_source(present, &entry);
                    merged.push((old_name, new_name));
                }
            }
            fixed += 1;
        }
        if !merged.is_empty() {
            match self.keep_before_merge(&before) {
                Ok(copy) => {
                    let pairs: Vec<String> = merged.iter().map(|(from, to)| format!("{from} -> {to}")).collect();
                    let text = format!("merged into the catalog name: {}; before: {copy}", pairs.join(", "));
                    errors::note("collection.align", &text);
                    self.lower_high_water(merged.len());
                }
                Err(e) => {
                    errors::record("collection.align", &e);
                    *data = before;
                    return 0;
                }
            }
        }
        fixed
    }

    /// Keeps the collection as it was before the migration to [`FILE_VERSION`] beside the collection file
    /// ([`VERSION_BACKUP`]); a copy that is there already stays, it holds the older state.
    fn keep_before_version(&self, before: &Map) -> io::Result<()> {
        let flavor = self.paths.host.flavor;
        let folder = flavor.dirname(&self.path());
        let target = flavor.join(&folder, VERSION_BACKUP);
        if crate::paths::is_file(&target) {
            return Ok(());
        }
        jsonio::make_dirs(&folder)?;
        let text = jsonio::dumps(&Value::Object(before.clone()), Some(1), false);
        jsonio::write_text_atomic(&target, &text, jsonio::Newline::Keep)
    }

    /// Keeps the collection as it was before a merge beside the collection file; the path of the copy.
    fn keep_before_merge(&self, before: &Map) -> io::Result<String> {
        let flavor = self.paths.host.flavor;
        let folder = flavor.dirname(&self.path());
        let target = flavor.join(&folder, &format!("{MERGE_BACKUP}{}.json", jsonio::time_stamp()));
        jsonio::make_dirs(&folder)?;
        let text = jsonio::dumps(&Value::Object(before.clone()), Some(1), false);
        jsonio::write_text_atomic(&target, &text, jsonio::Newline::Keep)?;
        Ok(target)
    }

    /// Add a blueprint. True if it was not in there before or so far came
    /// only from the Basetool (first proof in the game).
    ///
    /// A known blueprint is not added twice; if the new source ranks higher,
    /// it is recorded. The name goes through `catalog_name` first.
    pub fn add(&self, data: &mut Map, name: &str, source: &str, when: Option<&str>) -> bool {
        // A raw text key (`@Nozzle_…_Name`) is named by the game's texts first, where it has them.
        let raw = unresolved_key(py_strip(name)).is_some();
        let resolved = if raw { self.resolve_raw(name, &self.original_texts()) } else { None };
        let name = marks_removed(&resolved.unwrap_or_else(|| name.to_string()));
        let name = self.catalog_name(&name, None);
        let key = name_key(&name);
        if key.is_empty() {
            return false;
        }
        let bp = blueprints_mut(data);
        match get_mut(bp, &key).filter(|v| !matches!(v, Value::Null)) {
            None => {
                let when = when.filter(|w| !w.is_empty()).map_or_else(|| (self.clock)(), String::from);
                let entry = Value::Object(vec![
                    ("name".into(), Value::str(py_strip(&name))),
                    ("quelle".into(), Value::str(source)),
                    ("zeit".into(), Value::Str(when)),
                ]);
                map_set(bp, &key, entry);
                true
            }
            Some(entry) => {
                let first_proof =
                    field(entry, "quelle").and_then(Value::as_str) == Some("basetool") && source != "basetool";
                if rank(Some(&Value::str(source))) > rank(field(entry, "quelle"))
                    && let Value::Object(map) = entry
                {
                    map_set(map, "quelle", Value::str(source));
                }
                first_proof
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::Host;
    use crate::pypath::Flavor;
    use std::cell::RefCell;
    use std::fs;

    const FIXED: &str = "2026-10-19 12:00:00";

    fn fixed() -> String {
        FIXED.to_string()
    }

    struct Names(Vec<(&'static str, Vec<&'static str>)>);

    impl EnglishNames for Names {
        fn english_names(&self, name: &str) -> Vec<String> {
            self.0
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| v.iter().map(|s| s.to_string()).collect())
                .unwrap_or_default()
        }
    }

    struct Fixed(Vec<(&'static str, Option<&'static str>)>);

    impl Catalog for Fixed {
        fn known(&self) -> Result<Known, String> {
            Ok(Known::new(self.0.iter().map(|(k, n)| (k.to_string(), n.map(String::from)))))
        }
    }

    struct Broken;

    impl Catalog for Broken {
        fn known(&self) -> Result<Known, String> {
            Err("kaputt".into())
        }
    }

    #[derive(Default)]
    struct Counting(RefCell<usize>);

    impl Exports for Counting {
        fn archive(&self, _data: &Map) -> Result<(), String> {
            *self.0.borrow_mut() += 1;
            Ok(())
        }
    }

    fn scratch(name: &str) -> String {
        let dir = std::env::temp_dir().join(format!("versekit-collection-{name}-{}", crate::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.to_string_lossy().into_owned()
    }

    fn paths_in(home: &str) -> Paths {
        let (appdata, config) = (Flavor::native().join(home, "appdata"), Flavor::native().join(home, "config"));
        let vars =
            [(crate::envvars::ENV_HOME, home), ("APPDATA", appdata.as_str()), ("XDG_CONFIG_HOME", config.as_str())];
        Paths::new(Host::new(Flavor::native(), &vars, home))
    }

    fn entry(name: &str, source: &str, time: &str) -> Value {
        Value::Object(vec![
            ("name".into(), Value::str(name)),
            ("quelle".into(), Value::str(source)),
            ("zeit".into(), Value::str(time)),
        ])
    }

    fn data_with(entries: Vec<(&str, Value)>) -> Map {
        vec![
            ("version".into(), Value::int(1)),
            ("bauplaene".into(), Value::Object(entries.into_iter().map(|(k, v)| (k.to_string(), v)).collect())),
        ]
    }

    #[test]
    fn name_key_cases() {
        assert_eq!(name_key("7MA \u{201e}Lorica\u{201c}"), "7ma 'lorica'");
        assert_eq!(name_key("XL-1 (Mil/2/A)"), "xl-1");
        assert_eq!(name_key("Ind/2/B Citadel"), "citadel");
        assert_eq!(name_key("Ind/2/B "), "ind/2/b");
        assert_eq!(name_key("Ravager-212 Magazine (16 Schuss)"), "ravager-212 magazine (16)");
        assert_eq!(name_key("Singe Cannon (S2)"), "singe cannon (s2)");
        assert_eq!(name_key("A\u{a0}B\u{fffd}C"), "a b c");
        assert_eq!(name_key("Rakete (IR1)"), "rakete");
        assert_eq!(name_key("x (mil/2/a)\n"), "x");
        assert_eq!(name_key("\u{1c}Helm\u{1f}"), "helm");
        assert_eq!(name_key("[CIV-S2-A] 7MA \"Lorica\""), "7ma 'lorica'");
        assert_eq!(name_key("[E-S1] FL-11 Cannon"), "fl-11 cannon");
        assert_eq!(name_key("[CIV-S3-A] Kragen"), "kragen");
        assert_eq!(name_key("[CIV.S2.C] Graupel"), "graupel");
        assert_eq!(name_key("[E.S1] FL-11 Cannon"), "fl-11 cannon");
        assert_eq!(name_key("[E-S1] "), "[e-s1]");
        assert_eq!(name_key("[Prototype] Helm"), "[prototype] helm");
    }

    #[test]
    fn renew_merges_duplicates_older_wins() {
        let mut data = data_with(vec![
            ("xl-1 (mil/2/a)", entry("XL-1 (Mil/2/A)", "launcher", "2026-08-02 10:00:00")),
            ("xl-1", entry("XL-1", "log", "2026-08-01 10:00:00")),
            ("mag (16 cap)", entry("Mag (16 cap)", "log", "")),
            (
                "mag (16 schuss)",
                Value::Object(vec![
                    ("name".into(), Value::str("Mag (16 Schuss)")),
                    ("zeit".into(), Value::str("2026-01-01 00:00:00")),
                ]),
            ),
            ("kaputt", Value::str("kein Objekt")),
        ]);
        assert!(renew_keys(&mut data));
        let bp = blueprints(&data);
        let keys: Vec<&str> = bp.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["xl-1", "mag (16)", "kaputt"]);
        // The entry under the new key stays, with the older time and the higher source, at the first position.
        assert_eq!(bp[0].1, entry("XL-1", "log", "2026-08-01 10:00:00"));
        // The older time comes over, the source of the existing entry stays.
        assert_eq!(field(&bp[1].1, "quelle"), Some(&Value::str("log")));
        assert_eq!(bp[2].1, Value::Object(Map::new()));
    }

    #[test]
    fn renew_rank_without_time() {
        let mut data = data_with(vec![
            ("a (bal)", entry("A (Bal)", "launcher", "")),
            ("a", Value::Object(vec![("name".into(), Value::str("A")), ("quelle".into(), Value::str("log"))])),
        ]);
        assert!(renew_keys(&mut data));
        assert_eq!(field(&blueprints(&data)[0].1, "quelle"), Some(&Value::str("log")));
        let mut same = data_with(vec![("a", entry("A", "log", "x"))]);
        assert!(!renew_keys(&mut same));
    }

    #[test]
    fn version_compare() {
        assert_eq!(version_below(None), Some(true));
        assert_eq!(version_below(Some(&Value::int(4))), Some(false));
        assert_eq!(version_below(Some(&Value::int(3))), Some(true), "version 3 joins the bracketed class codes");
        assert_eq!(version_below(Some(&Value::int(2))), Some(true));
        assert_eq!(version_below(Some(&Value::Int("-99999999999999999999999999999999999999999".into()))), Some(true));
        assert_eq!(version_below(Some(&Value::Int("99999999999999999999999999999999999999999".into()))), Some(false));
        assert_eq!(version_below(Some(&Value::Float(2.5))), Some(true));
        assert_eq!(version_below(Some(&Value::Float(f64::NAN))), Some(false));
        assert_eq!(version_below(Some(&Value::Bool(true))), Some(true));
        assert_eq!(version_below(Some(&Value::str("3"))), None);
    }

    #[test]
    fn catalog_name_rules() {
        let home = scratch("katalog");
        let paths = paths_in(&home);
        let catalog = Fixed(vec![
            ("balandin", Some("Balandin")),
            ("a03 sniper rifle magazine (15)", Some("A03 Sniper Rifle Magazine (15 cap)")),
            ("neutrino racing flight suit blackfire", Some("Neutrino Racing Flight Suit BlackFire")),
            ("parallax a", None),
            ("parallax b", None),
            ("helix ii mining laser", Some("Helix II Mining Laser")),
        ]);
        let names = Names(vec![
            ("Helix II Bergbaulaser", vec!["Helix II Mining Laser"]),
            ("Doppelt", vec!["Parallax A", "Parallax B"]),
        ]);
        let c = Collection { paths: &paths, catalog: &catalog, names: &names, exports: &NoExports, clock: fixed };
        assert_eq!(c.catalog_name("Balandin (S3 B Military)", None), "Balandin");
        assert_eq!(
            c.catalog_name("A03 Sniper Rifle Magazine (15 Schuss)", None),
            "A03 Sniper Rifle Magazine (15 Schuss)"
        );
        assert_eq!(c.catalog_name("BlackFire Racing Flight Suit", None), "Neutrino Racing Flight Suit BlackFire");
        // One word is not enough, and neither are multiple hits.
        assert_eq!(c.catalog_name("Parallax", None), "Parallax");
        assert_eq!(c.catalog_name("Helix II Bergbaulaser", None), "Helix II Mining Laser");
        assert_eq!(c.catalog_name("Helix II Bergbaulaser (S1)", None), "Helix II Mining Laser");
        assert_eq!(c.catalog_name("Doppelt", None), "Doppelt");
        assert_eq!(c.catalog_name("", None), "");
        let broken = Collection { paths: &paths, catalog: &Broken, names: &names, exports: &NoExports, clock: fixed };
        assert_eq!(broken.catalog_name("Balandin (S3 B Military)", None), "Balandin (S3 B Military)");
        let empty = Collection { paths: &paths, catalog: &NoCatalog, names: &names, exports: &NoExports, clock: fixed };
        assert_eq!(empty.catalog_name("Balandin (S3 B Military)", None), "Balandin (S3 B Military)");
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn a_german_find_of_a_blueprint_already_there_in_english_makes_no_second_entry() {
        let home = scratch("doppel-deutsch");
        let paths = paths_in(&home);
        let names = Names(vec![("Helix II Bergbaulaser", vec!["Helix II Mining Laser"])]);
        let catalog = Fixed(vec![("helix ii mining laser", Some("Helix II Mining Laser"))]);
        let c = Collection { paths: &paths, catalog: &catalog, names: &names, exports: &NoExports, clock: fixed };
        let mut data = data_with(vec![(
            "helix ii mining laser",
            entry("Helix II Mining Laser", "basetool", "2026-11-09 12:00:00"),
        )]);
        // The way of the reading of the logs: align, add the finds, align again.
        assert_eq!(c.align(&mut data), 0);
        assert!(c.add(&mut data, "Helix II Bergbaulaser", "nachlese", None), "the first proof of the Basetool entry");
        assert_eq!(c.align(&mut data), 0, "nothing left to merge");
        assert_eq!(count(&data), 1, "one blueprint: {:?}", keys(&data));
        let helix = entry_of(&data, "helix ii mining laser").expect("Helix");
        assert_eq!(field(helix, "quelle"), Some(&Value::str("nachlese")));
        // An unknown German name stays an entry of its own (the catalog cannot say what it is).
        assert!(c.add(&mut data, "Unbekanntes Ding", "nachlese", None));
        assert_eq!(count(&data), 2);
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn unique_match_takes_name_of_entry() {
        let known = Known::new([("x y z".to_string(), None), ("q r".to_string(), Some("Q R".to_string()))]);
        assert_eq!(unique_match("Z Y", &known), "x y z");
        assert_eq!(unique_match("r q", &known), "Q R");
        assert_eq!(unique_match("Z", &known), "Z");
    }

    #[test]
    fn add_ranks_and_first_proof() {
        let home = scratch("add");
        let paths = paths_in(&home);
        let names = Names(Vec::new());
        let c = Collection { paths: &paths, catalog: &NoCatalog, names: &names, exports: &NoExports, clock: fixed };
        let mut data = c.empty();
        assert!(c.add(&mut data, " Helm ", "basetool", None));
        assert_eq!(blueprints(&data)[0].1, entry("Helm", "basetool", FIXED));
        assert!(c.add(&mut data, "helm", "launcher", Some("")));
        assert!(!c.add(&mut data, "HELM", "log", None));
        assert_eq!(field(&blueprints(&data)[0].1, "quelle"), Some(&Value::str("log")));
        assert!(!c.add(&mut data, "Helm", "hand", None));
        assert_eq!(field(&blueprints(&data)[0].1, "quelle"), Some(&Value::str("log")));
        assert!(!c.add(&mut data, "   ", "log", None));
        assert!(c.add(&mut data, "Weste", "log", Some("2026-01-01 00:00:00")));
        assert_eq!(count(&data), 2);
        assert!(contains(&data, "WESTE"));
        assert!(remove(&mut data, "weste"));
        assert!(!remove(&mut data, "weste"));
        assert_eq!(by_source(&data), vec![("log".to_string(), 1)]);
        assert_eq!(restorable(&data), 1);
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn counting_helpers() {
        let data = data_with(vec![
            ("b", entry("B", "basetool", "")),
            ("a", Value::Object(vec![("name".into(), Value::str(""))])),
            ("c", entry("C", "start", "")),
        ]);
        assert_eq!(names(&data), ["B", "C", "a"]);
        assert_eq!(keys_seen_in_game(&data).into_iter().collect::<Vec<_>>(), ["a", "c"]);
        assert_eq!(by_source(&data), vec![("basetool".into(), 1), ("unbekannt".into(), 1), ("start".into(), 1)]);
        assert_eq!(restorable(&data), 1);
    }

    #[test]
    fn load_migrates_and_saves_once() {
        let home = scratch("laden");
        let paths = paths_in(&home);
        let names = Names(Vec::new());
        let exports = Counting::default();
        let c = Collection { paths: &paths, catalog: &NoCatalog, names: &names, exports: &exports, clock: fixed };
        // Missing file: empty collection, nothing written.
        assert_eq!(c.load(), c.empty());
        assert!(!fs::exists(c.path()).unwrap());
        let old = data_with(vec![("xl-1 (mil/2/a)", entry("XL-1 (Mil/2/A)", "log", "t"))]);
        fs::write(c.path(), jsonio::dumps(&Value::Object(old), Some(1), false)).unwrap();
        let data = c.load();
        assert_eq!(keys(&data).into_iter().collect::<Vec<_>>(), ["xl-1"]);
        assert_eq!(*exports.0.borrow(), 1);
        let written = fs::read_to_string(c.path()).unwrap();
        assert!(written.contains(&format!("\"version\": {FILE_VERSION}")), "{written}");
        // Already migrated: no second write.
        c.load();
        assert_eq!(*exports.0.borrow(), 1);
        // Old version without changes: version raised, not written.
        let plain = data_with(vec![("xl-1", entry("XL-1", "log", "t"))]);
        fs::write(c.path(), jsonio::dumps(&Value::Object(plain), Some(1), false)).unwrap();
        let data = c.load();
        assert_eq!(get(&data, "version"), Some(&Value::int(FILE_VERSION)));
        assert_eq!(*exports.0.borrow(), 1);
        // `bauplaene` is not an object: empty.
        fs::write(c.path(), "{\"bauplaene\": []}").unwrap();
        assert_eq!(c.load(), c.empty());
        let _ = fs::remove_dir_all(&home);
    }

    /// A collection of version 3 from before the GUID fix of the Basetool sync: blueprints found under a bracketed
    /// class code, and the same blueprints a second time from the Basetool under their catalogue name. The Arbor
    /// MHV is one blueprint for its two items (`_S0`, `_SV`); Helix I, Helix II and a bracket that is no class code
    /// are blueprints of their own.
    const OLD_DOUBLES: &str = r#"{"version": 3, "stand": "2026-11-20 10:00:00", "bauplaene": {
        "[civ-s3-a] kragen": {"name": "[CIV-S3-A] Kragen", "quelle": "log", "zeit": "2026-09-30 12:00:00"},
        "kragen": {"name": "Kragen", "quelle": "basetool", "zeit": "2026-10-02 08:00:00", "notiz": "behalten"},
        "[min-s0-a] arbor mhv mining laser":
            {"name": "[MIN-S0-A] Arbor MHV Mining Laser", "quelle": "nachlese", "zeit": "2026-10-05 20:00:00"},
        "arbor mhv mining laser":
            {"name": "Arbor MHV Mining Laser", "quelle": "basetool", "zeit": "2026-09-01 09:00:00"},
        "helix ii mining laser": {"name": "Helix II Mining Laser", "quelle": "log", "zeit": "2026-10-01 10:00:00"},
        "[min-s1-a] helix i mining laser":
            {"name": "[MIN-S1-A] Helix I Mining Laser", "quelle": "log", "zeit": "2026-10-03 10:00:00"},
        "[prototype] helm": {"name": "[Prototype] Helm", "quelle": "log", "zeit": "2026-09-01 10:00:00"},
        "helm": {"name": "Helm", "quelle": "hand", "zeit": "2026-09-02 10:00:00"}}}"#;

    #[test]
    fn version_four_joins_a_bracketed_class_code_with_the_catalogue_name_and_loses_nothing() {
        let home = scratch("version-vier");
        let paths = paths_in(&home);
        let names = Names(Vec::new());
        let exports = Counting::default();
        let c = Collection { paths: &paths, catalog: &NoCatalog, names: &names, exports: &exports, clock: fixed };
        fs::write(c.path(), OLD_DOUBLES).unwrap();
        c.write_high_water(8, Value::str(paths.app_folder())).unwrap();
        let data = c.load();
        let wanted = ["[prototype] helm", "arbor mhv mining laser", "helix i mining laser", "helix ii mining laser"];
        let mut wanted: BTreeSet<String> = wanted.iter().map(|k| k.to_string()).collect();
        wanted.extend(["helm".to_string(), "kragen".to_string()]);
        assert_eq!(keys(&data), wanted);
        // The earliest time, the higher source and every field stay; the name is the catalogue's.
        let kragen = entry_of(&data, "kragen").expect("Kragen");
        assert_eq!(field(kragen, "name"), Some(&Value::str("Kragen")));
        assert_eq!(field(kragen, "quelle"), Some(&Value::str("log")));
        assert_eq!(field(kragen, "zeit"), Some(&Value::str("2026-09-30 12:00:00")));
        assert_eq!(field(kragen, "notiz"), Some(&Value::str("behalten")));
        assert_eq!(
            entry_of(&data, "arbor mhv mining laser"),
            Some(&entry("Arbor MHV Mining Laser", "nachlese", "2026-09-01 09:00:00"))
        );
        assert_eq!(entry_of(&data, "helm"), Some(&entry("Helm", "hand", "2026-09-02 10:00:00")));
        // Written as version 4, the old state kept beside it, the mark lowered by the two joined.
        let written = fs::read_to_string(c.path()).unwrap();
        assert!(written.contains("\"version\": 4") && !written.contains("[civ-s3-a]"), "{written}");
        let kept = fs::read_to_string(Flavor::native().join(&Flavor::native().dirname(&c.path()), VERSION_BACKUP));
        assert!(kept.expect("the copy before the migration").contains("[civ-s3-a] kragen"));
        assert_eq!(c.check_shrinkage(&data), None, "joined entries are no loss");
        assert!(fs::read_to_string(c.high_water_file()).unwrap().contains("\"bauplaene\": 6"));
        // A second load changes nothing more.
        let writes = *exports.0.borrow();
        assert_eq!(keys(&c.load()), keys(&data));
        assert_eq!(*exports.0.borrow(), writes);
        assert_eq!(fs::read_to_string(c.path()).unwrap(), written);
        let _ = fs::remove_dir_all(&home);
    }

    /// Names a foreign text file marked (`X <EM4>[BP]</EM4>`) lose the mark once, join the entry of the clean name
    /// with the earlier time and the higher source, lose nothing, keep the copy before it, and names with their own
    /// brackets stay.
    #[test]
    fn marks_of_a_foreign_text_file_are_cleaned_from_the_names_once_and_nothing_is_lost() {
        let home = scratch("marken");
        let paths = paths_in(&home);
        let names = Names(Vec::new());
        let exports = Counting::default();
        let c = Collection { paths: &paths, catalog: &NoCatalog, names: &names, exports: &exports, clock: fixed };
        let text = r#"{"version": 4, "bauplaene": {
            "5ca 'akura' civilian c <em4>[bp]</em4>": {"name": "5CA 'Akura' Civilian C <EM4>[BP]</EM4>", "quelle": "log", "zeit": "2026-10-01 10:00:00"},
            "antium arms": {"name": "Antium Arms", "quelle": "basetool", "zeit": "2026-11-05 10:00:00"},
            "antium arms <em4>[bp]</em4>": {"name": "Antium Arms <EM4>[BP]</EM4>", "quelle": "log", "zeit": "2026-11-20 10:00:00", "notiz": "behalten"},
            "p6-lr sniper rifle [mk2]": {"name": "P6-LR Sniper Rifle [Mk2]", "quelle": "hand", "zeit": "2026-09-02 10:00:00"}}}"#;
        fs::write(c.path(), text).unwrap();
        c.write_high_water(4, Value::str(paths.app_folder())).unwrap();
        let data = c.load();
        let wanted = ["5ca 'akura' civilian c", "antium arms", "p6-lr sniper rifle [mk2]"];
        assert_eq!(keys(&data), wanted.iter().map(|k| (*k).to_string()).collect::<BTreeSet<_>>());
        let arms = entry_of(&data, "antium arms").expect("Antium Arms");
        assert_eq!(field(arms, "name"), Some(&Value::str("Antium Arms")));
        assert_eq!(field(arms, "quelle"), Some(&Value::str("log")), "the higher source");
        assert_eq!(field(arms, "zeit"), Some(&Value::str("2026-11-05 10:00:00")), "the earlier time");
        assert_eq!(field(arms, "notiz"), Some(&Value::str("behalten")), "every field");
        assert_eq!(
            field(entry_of(&data, "5ca 'akura' civilian c").expect("Akura"), "name"),
            Some(&Value::str("5CA 'Akura' Civilian C"))
        );
        assert_eq!(
            field(entry_of(&data, "p6-lr sniper rifle [mk2]").expect("Mk2"), "name"),
            Some(&Value::str("P6-LR Sniper Rifle [Mk2]")),
            "a name with brackets of its own stays"
        );
        assert!(!fs::read_to_string(c.path()).unwrap().contains("EM4"), "written clean");
        assert_eq!(c.check_shrinkage(&data), None, "the joined entry is no loss");
        let kept = fs::read_dir(Flavor::native().dirname(&c.path()))
            .unwrap()
            .flatten()
            .filter_map(|e| fs::read_to_string(e.path()).ok())
            .any(|text| text.contains("Antium Arms <EM4>[BP]</EM4>") && text.contains("\"version\": 4"));
        assert!(kept, "the collection as it was is kept beside it");
        // A second load changes nothing more.
        let written = fs::read_to_string(c.path()).unwrap();
        assert_eq!(keys(&c.load()), keys(&data));
        assert_eq!(fs::read_to_string(c.path()).unwrap(), written);
        // What the log brings with a mark is stored without.
        let mut fresh = c.load();
        assert!(c.add(&mut fresh, "Abrade Scraper Module <EM4>[BP]</EM4>", "log", None));
        assert!(contains(&fresh, "Abrade Scraper Module"));
        assert_eq!(
            field(entry_of(&fresh, "abrade scraper module").expect("added"), "name"),
            Some(&Value::str("Abrade Scraper Module"))
        );
        let _ = fs::remove_dir_all(&home);
    }

    /// A collection that cannot be written stays as it is, and so does the mark: the next load joins it.
    #[cfg(windows)]
    #[test]
    fn a_collection_that_cannot_be_written_is_joined_by_the_next_load() {
        let home = scratch("version-vier-schreibschutz");
        let paths = paths_in(&home);
        let names = Names(Vec::new());
        let c = Collection { paths: &paths, catalog: &NoCatalog, names: &names, exports: &NoExports, clock: fixed };
        fs::write(c.path(), OLD_DOUBLES).unwrap();
        c.write_high_water(8, Value::Null).unwrap();
        let read_only = |on: bool| {
            let mut permissions = fs::metadata(c.path()).unwrap().permissions();
            permissions.set_readonly(on);
            fs::set_permissions(c.path(), permissions).unwrap();
        };
        read_only(true);
        let data = c.load();
        assert_eq!(count(&data), 8, "nothing joined in memory either");
        assert_eq!(fs::read_to_string(c.path()).unwrap(), OLD_DOUBLES);
        assert!(fs::read_to_string(c.high_water_file()).unwrap().contains("\"bauplaene\": 8"));
        read_only(false);
        assert_eq!(count(&c.load()), 6);
        assert!(fs::read_to_string(c.high_water_file()).unwrap().contains("\"bauplaene\": 6"), "lowered once");
        let _ = fs::remove_dir_all(&home);
    }

    fn entry_of<'a>(data: &'a Map, key: &str) -> Option<&'a Value> {
        blueprints(data).iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// The old state: a collection of 09/2026 (version 3) with three fuel nozzles under the raw text key of the game.
    fn old_state_with_nozzles() -> Map {
        let raw = |key: &str| entry(&format!("@{key}"), "log", "2026-09-20 18:00:00");
        vec![
            ("version".into(), Value::int(3)),
            ("stand".into(), Value::str("2026-11-01 10:00:00")),
            (
                "bauplaene".into(),
                Value::Object(vec![
                    ("@nozzle_fuelgiver_grin_nozzlesecure_name".into(), raw("Nozzle_FuelGiver_GRIN_NozzleSecure_Name")),
                    ("helm".into(), entry("Helm", "log", "2026-09-01 10:00:00")),
                    (
                        "@nozzle_fuelgiver_shin_nozzleexpensivefast_name".into(),
                        raw("Nozzle_FuelGiver_SHIN_NozzleExpensiveFast_Name"),
                    ),
                    (
                        "@nozzle_fuelgiver_shin_nozzleunknown_name".into(),
                        raw("Nozzle_FuelGiver_SHIN_NozzleUnknown_Name"),
                    ),
                ]),
            ),
        ]
    }

    #[test]
    fn names_stored_as_a_raw_text_key_heal_when_the_collection_is_loaded() {
        let home = scratch("rohschluessel");
        let paths = paths_in(&home);
        let names = Names(Vec::new());
        let exports = Counting::default();
        let c = Collection { paths: &paths, catalog: &NoCatalog, names: &names, exports: &exports, clock: fixed };
        let write_old =
            || fs::write(c.path(), jsonio::dumps(&Value::Object(old_state_with_nozzles()), Some(1), false)).unwrap();
        write_old();
        // Without the original texts of the game nothing is guessed and nothing is written.
        let data = c.load();
        assert_eq!(count(&data), 4);
        assert!(has_raw_key(&data));
        assert_eq!(*exports.0.borrow(), 0);
        // The texts came from the Data.p4k (the key in any case, one key the game does not have).
        let texts = r#"{"nozzle_fuelgiver_grin_nozzlesecure_name": "Marlin",
                        "Nozzle_FuelGiver_SHIN_NozzleExpensiveFast_Name": "Lindstrom", "a_name": "A"}"#;
        fs::write(paths.app_file(crate::asop::NAMES_FILE), texts).unwrap();
        let data = c.load();
        assert_eq!(super::names(&data), ["@Nozzle_FuelGiver_SHIN_NozzleUnknown_Name", "Helm", "Lindstrom", "Marlin"]);
        let wanted = ["@nozzle_fuelgiver_shin_nozzleunknown_name", "helm", "lindstrom", "marlin"];
        assert_eq!(keys(&data), wanted.iter().map(|k| k.to_string()).collect::<BTreeSet<_>>());
        // The source and the time of the find stay with the healed entry.
        let marlin = entry_of(&data, "marlin").expect("Marlin");
        assert_eq!(field(marlin, "quelle"), Some(&Value::str("log")));
        assert_eq!(field(marlin, "zeit"), Some(&Value::str("2026-09-20 18:00:00")));
        // And it is saved: the next load needs no texts and changes nothing.
        assert_eq!(*exports.0.borrow(), 1);
        let written = fs::read_to_string(c.path()).unwrap();
        assert!(written.contains("Marlin") && !written.contains("@Nozzle_FuelGiver_GRIN"), "{written}");
        fs::remove_file(paths.app_file(crate::asop::NAMES_FILE)).unwrap();
        c.load();
        assert_eq!(*exports.0.borrow(), 1);
        // A blueprint that is already there under its name stays as it is; the raw one goes.
        let mut twice = old_state_with_nozzles();
        if let Some(Value::Object(bp)) = get_mut(&mut twice, "bauplaene") {
            bp.push(("marlin".into(), entry("Marlin", "hand", "2026-10-01 10:00:00")));
        }
        fs::write(c.path(), jsonio::dumps(&Value::Object(twice), Some(1), false)).unwrap();
        fs::write(paths.app_file(crate::asop::NAMES_FILE), texts).unwrap();
        let data = c.load();
        assert_eq!(count(&data), 4);
        assert_eq!(field(entry_of(&data, "marlin").unwrap(), "quelle"), Some(&Value::str("hand")));
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn a_new_blueprint_named_by_a_raw_text_key_is_added_under_its_name() {
        let home = scratch("rohschluessel-neu");
        let paths = paths_in(&home);
        let names = Names(Vec::new());
        let c = Collection { paths: &paths, catalog: &NoCatalog, names: &names, exports: &NoExports, clock: fixed };
        fs::write(paths.app_file(crate::asop::NAMES_FILE), r#"{"Nozzle_FuelGiver_GRIN_NozzleSecure_Name": "Marlin"}"#)
            .unwrap();
        let mut data = c.empty();
        assert!(c.add(&mut data, "@Nozzle_FuelGiver_GRIN_NozzleSecure_Name", "log", None));
        assert_eq!(super::names(&data), ["Marlin"]);
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn the_migration_goes_from_what_another_writer_wrote_while_it_waited_for_the_lock() {
        let home = scratch("laden-sperre");
        let paths = paths_in(&home);
        let names = Names(Vec::new());
        let c = Collection { paths: &paths, catalog: &NoCatalog, names: &names, exports: &NoExports, clock: fixed };
        let old = |entries: Vec<(&str, Value)>| jsonio::dumps(&Value::Object(data_with(entries)), Some(1), false);
        let path = c.path();
        fs::write(&path, old(vec![("xl-1 (mil/2/a)", entry("XL-1 (Mil/2/A)", "log", "t"))])).unwrap();
        let (held_tx, held_rx) = std::sync::mpsc::channel();
        let second =
            old(vec![("xl-1 (mil/2/a)", entry("XL-1 (Mil/2/A)", "log", "t")), ("zz-9", entry("ZZ-9", "hand", "t"))]);
        let writer = {
            let path = path.clone();
            std::thread::spawn(move || {
                let _lock = jsonio::lock_saves();
                held_tx.send(()).unwrap();
                // The loading reads the old file first, and waits for the lock before it migrates.
                std::thread::sleep(std::time::Duration::from_millis(400));
                fs::write(&path, second).unwrap();
            })
        };
        held_rx.recv().unwrap();
        let data = c.load();
        writer.join().unwrap();
        assert!(keys(&data).contains("zz-9"), "the entry written while it waited is lost: {:?}", keys(&data));
        let written = fs::read_to_string(&path).unwrap();
        assert!(written.contains("zz-9") && written.contains(&format!("\"version\": {FILE_VERSION}")), "{written}");
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn high_water_and_reset() {
        let home = scratch("hochwasser");
        let paths = paths_in(&home);
        let names = Names(Vec::new());
        let c = Collection { paths: &paths, catalog: &NoCatalog, names: &names, exports: &NoExports, clock: fixed };
        assert!(c.high_water_file().starts_with(&home));
        let mut data = c.empty();
        c.add(&mut data, "A", "log", None);
        c.add(&mut data, "B", "log", None);
        assert!(c.save(&mut data));
        assert_eq!(c.check_shrinkage(&data), None);
        assert!(fs::read_to_string(c.high_water_file()).unwrap().contains("\"bauplaene\": 2"));
        // The restore of a backup deletes the mark by this name: it must be the file the check wrote.
        assert_eq!(high_water_path(&paths), c.high_water_file());
        assert!(fs::metadata(high_water_path(&paths)).is_ok(), "the mark written by the check lies there");
        // A tie is not shrinkage.
        assert_eq!(c.check_shrinkage(&data), None);
        assert_eq!(c.shrinkage_state(), None);
        remove(&mut data, "a");
        let shrink = c.check_shrinkage(&data).expect("kleiner als zuvor");
        assert_eq!((shrink.now, shrink.highest), (1, 2));
        assert_eq!(shrink.folder, Value::str(paths.app_folder()));
        // The stored collection still has two: no shrinkage.
        assert_eq!(c.shrinkage_state(), None);
        assert!(c.save(&mut data));
        assert_eq!(c.shrinkage_state().map(|s| s.highest), Some(2));
        // A number as text counts as with `int()`; nonsense counts as 0.
        fs::write(c.high_water_file(), "{\"bauplaene\": \" 5 \", \"ordner\": 7}").unwrap();
        assert_eq!(c.shrinkage_state(), Some(Shrinkage { now: 1, highest: 5, folder: Value::int(7) }));
        fs::write(c.high_water_file(), "{\"bauplaene\": \"fünf\"}").unwrap();
        assert_eq!(c.shrinkage_state(), None);
        assert_eq!(c.check_shrinkage(&data), None);
        assert!(fs::read_to_string(c.high_water_file()).unwrap().contains("\"bauplaene\": 1"));
        // Reset: mark and file gone, no error even when done twice.
        assert!(c.reset().is_none());
        assert!(!fs::exists(c.high_water_file()).unwrap());
        assert!(!fs::exists(c.path()).unwrap());
        assert!(c.reset().is_none());
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn the_folder_of_the_mark_reads_as_python_prints_it() {
        let of = |folder: Value| Shrinkage { now: 1, highest: 2, folder }.folder_text();
        assert_eq!(of(Value::str("C:\\Daten")).as_deref(), Some("C:\\Daten"));
        assert_eq!(of(Value::int(7)).as_deref(), Some("7"));
        assert_eq!(of(Value::Bool(true)).as_deref(), Some("True"));
        for empty in [Value::Null, Value::str(""), Value::int(0), Value::Bool(false), Value::Array(Vec::new())] {
            assert_eq!(of(empty.clone()), None, "{empty:?}");
        }
    }

    /// The case of the report: reading an old log with a German translation that named the mining lasers in German
    /// put both in a second time, beside the entries under the English name.
    #[test]
    fn a_blueprint_read_under_its_translated_name_merges_into_the_entry_of_its_catalog_name() {
        let home = scratch("uebersetzt-doppelt");
        let paths = paths_in(&home);
        let names = Names(vec![
            ("arbor mhv bergbaulaser", vec!["Arbor MHV Mining Laser"]),
            ("helix ii bergbaulaser", vec!["Helix II Mining Laser"]),
            ("Lancet Heilstrahl", vec!["Lancet MH1 Healing Beam"]),
        ]);
        let catalog = Fixed(vec![
            ("arbor mhv mining laser", Some("Arbor MHV Mining Laser")),
            ("helix ii mining laser", Some("Helix II Mining Laser")),
            ("lancet mh1 healing beam", Some("Lancet MH1 Healing Beam")),
            ("helm", Some("Helm")),
        ]);
        let c = Collection { paths: &paths, catalog: &catalog, names: &names, exports: &NoExports, clock: fixed };
        let mut data = data_with(vec![
            ("arbor mhv mining laser", entry("Arbor MHV Mining Laser", "log", "2026-10-05 20:00:00")),
            ("helix ii mining laser", entry("Helix II Mining Laser", "basetool", "2026-11-09 12:00:00")),
            ("helm", entry("Helm", "log", "2026-09-01 10:00:00")),
            ("arbor mhv bergbaulaser", entry("arbor mhv bergbaulaser", "nachlese", "2026-11-14 15:54:00")),
            ("helix ii bergbaulaser", entry("helix ii bergbaulaser", "nachlese", "2026-11-14 15:54:00")),
            ("lancet heilstrahl", entry("Lancet Heilstrahl", "nachlese", "2026-08-01 09:00:00")),
        ]);
        assert_eq!(c.align(&mut data), 3);
        let wanted = ["arbor mhv mining laser", "helix ii mining laser", "helm", "lancet mh1 healing beam"];
        assert_eq!(keys(&data), wanted.iter().map(|k| k.to_string()).collect::<BTreeSet<_>>());
        // The entry of the catalog name stays, with the higher source and the older time of the two: the reading
        // of the log proves the Helix in the game, the Basetool did not.
        assert_eq!(
            entry_of(&data, "arbor mhv mining laser"),
            Some(&entry("Arbor MHV Mining Laser", "log", "2026-10-05 20:00:00"))
        );
        assert_eq!(
            entry_of(&data, "helix ii mining laser"),
            Some(&entry("Helix II Mining Laser", "nachlese", "2026-11-09 12:00:00"))
        );
        // A name the collection does not have yet comes in under its English name, with its own source and time.
        assert_eq!(
            entry_of(&data, "lancet mh1 healing beam"),
            Some(&entry("Lancet MH1 Healing Beam", "nachlese", "2026-08-01 09:00:00"))
        );
        // The collection as it was is kept beside it, with the entries that went.
        let copies = merge_copies(&c);
        assert_eq!(copies.len(), 1, "one copy before the merge");
        let kept = fs::read_to_string(&copies[0]).unwrap();
        assert!(kept.contains("helix ii bergbaulaser") && kept.contains("arbor mhv bergbaulaser"), "{kept}");
        // Once merged, there is nothing left to do: no second change, no second copy.
        assert_eq!(c.align(&mut data), 0);
        assert_eq!(merge_copies(&c).len(), 1);
        let _ = fs::remove_dir_all(&home);
    }

    /// The copies kept before a merge, beside the collection file.
    fn merge_copies(c: &Collection<'_>) -> Vec<std::path::PathBuf> {
        let file = std::path::PathBuf::from(c.path());
        let Ok(entries) = fs::read_dir(file.parent().unwrap()) else { return Vec::new() };
        entries
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with(MERGE_BACKUP))
            .map(|e| e.path())
            .collect()
    }

    #[test]
    fn a_translated_entry_older_than_the_entry_of_its_catalog_name_gives_it_its_time() {
        let home = scratch("uebersetzt-aelter");
        let paths = paths_in(&home);
        let names = Names(vec![("helix ii bergbaulaser", vec!["Helix II Mining Laser"])]);
        let catalog = Fixed(vec![("helix ii mining laser", Some("Helix II Mining Laser"))]);
        let c = Collection { paths: &paths, catalog: &catalog, names: &names, exports: &NoExports, clock: fixed };
        let mut data = data_with(vec![
            ("helix ii mining laser", entry("Helix II Mining Laser", "basetool", "2026-11-09 12:00:00")),
            ("helix ii bergbaulaser", entry("helix ii bergbaulaser", "nachlese", "2026-10-01 08:00:00")),
        ]);
        assert_eq!(c.align(&mut data), 1);
        let merged = entry("Helix II Mining Laser", "nachlese", "2026-10-01 08:00:00");
        assert_eq!(blueprints(&data), [("helix ii mining laser".to_string(), merged)]);
        let _ = fs::remove_dir_all(&home);
    }

    /// Two entries that became one were counted twice: the mark goes down by one, so no shrinkage is reported
    /// for them; a blueprint lost besides them still is.
    #[test]
    fn a_merge_lowers_the_high_water_mark_by_the_entries_it_joined() {
        let home = scratch("hochwasser-zusammen");
        let paths = paths_in(&home);
        let names = Names(vec![("helix ii bergbaulaser", vec!["Helix II Mining Laser"])]);
        let catalog = Fixed(vec![("helix ii mining laser", Some("Helix II Mining Laser"))]);
        let c = Collection { paths: &paths, catalog: &catalog, names: &names, exports: &NoExports, clock: fixed };
        let mut data = data_with(vec![
            ("helix ii mining laser", entry("Helix II Mining Laser", "log", "2026-11-09 12:00:00")),
            ("helix ii bergbaulaser", entry("helix ii bergbaulaser", "nachlese", "2026-10-01 08:00:00")),
            ("arclight pistol", entry("Arclight Pistol", "log", "2026-11-09 12:00:00")),
        ]);
        assert_eq!(c.check_shrinkage(&data), None, "three counted: the mark");
        assert_eq!(c.align(&mut data), 1);
        assert_eq!(c.check_shrinkage(&data), None, "two after the merge: nothing lost");
        let mark = fs::read_to_string(c.high_water_file()).expect("the mark");
        assert!(mark.contains("\"bauplaene\": 2"), "{mark}");
        assert!(remove(&mut data, "Arclight Pistol"));
        assert_eq!(c.check_shrinkage(&data).map(|s| (s.now, s.highest)), Some((1, 2)), "a real loss still shows");
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn a_name_without_a_way_back_stays_and_nothing_is_kept_aside() {
        let home = scratch("uebersetzt-unbekannt");
        let paths = paths_in(&home);
        let names = Names(Vec::new());
        let catalog = Fixed(vec![("helix ii mining laser", Some("Helix II Mining Laser"))]);
        let c = Collection { paths: &paths, catalog: &catalog, names: &names, exports: &NoExports, clock: fixed };
        let mut data = data_with(vec![
            ("helix ii mining laser", entry("Helix II Mining Laser", "log", "2026-11-09 12:00:00")),
            ("helix ii bergbaulaser", entry("helix ii bergbaulaser", "nachlese", "2026-11-14 15:54:00")),
        ]);
        let before = data.clone();
        assert_eq!(c.align(&mut data), 0);
        assert_eq!(data, before);
        assert!(merge_copies(&c).is_empty());
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn a_merge_whose_copy_cannot_be_written_changes_nothing() {
        let home = scratch("uebersetzt-ohne-kopie");
        let paths = paths_in(&home);
        let names = Names(vec![("helix ii bergbaulaser", vec!["Helix II Mining Laser"])]);
        let catalog = Fixed(vec![("helix ii mining laser", Some("Helix II Mining Laser"))]);
        // A file where the folder of the collection would be: the copy cannot go there.
        let c_blocked =
            Collection { paths: &paths, catalog: &catalog, names: &names, exports: &NoExports, clock: fixed };
        let file = std::path::PathBuf::from(c_blocked.path());
        let folder = file.parent().unwrap();
        let _ = fs::remove_dir_all(folder);
        fs::create_dir_all(folder.parent().unwrap()).unwrap();
        fs::write(folder, "kein Ordner").unwrap();
        let mut data = data_with(vec![
            ("helix ii mining laser", entry("Helix II Mining Laser", "log", "2026-11-09 12:00:00")),
            ("helix ii bergbaulaser", entry("helix ii bergbaulaser", "nachlese", "2026-11-14 15:54:00")),
        ]);
        let before = data.clone();
        assert_eq!(c_blocked.align(&mut data), 0);
        assert_eq!(data, before);
        let _ = fs::remove_dir_all(&home);
    }

    /// An old name is only led to its catalog name where the catalog holds that one; aligning then joins it with an
    /// entry already there, and keeps a copy of what stood before.
    #[test]
    fn an_old_name_leads_to_its_catalog_name_and_joins_the_entry_there() {
        let home = scratch("altname");
        let paths = paths_in(&home);
        let names = Names(Vec::new());
        let without = Fixed(vec![("balandin", Some("Balandin"))]);
        let c = Collection { paths: &paths, catalog: &without, names: &names, exports: &NoExports, clock: fixed };
        assert_eq!(c.catalog_name("Parallax", None), "Parallax", "the target is not in the catalog");
        let catalog = Fixed(vec![("parallax energy assault rifle", Some("Parallax Energy Assault Rifle"))]);
        let c = Collection { paths: &paths, catalog: &catalog, names: &names, exports: &NoExports, clock: fixed };
        assert_eq!(c.catalog_name("Parallax", None), "Parallax Energy Assault Rifle");
        assert_eq!(c.catalog_name("Parallax (S1)", None), "Parallax Energy Assault Rifle");
        assert_eq!(c.catalog_name("Energy", None), "Energy", "no guessing for other single words");
        let mut data = data_with(vec![
            ("parallax", entry("Parallax", "log", "2026-08-01 10:00:00")),
            ("parallax energy assault rifle", entry("Parallax Energy Assault Rifle", "log", "2026-09-01 10:00:00")),
        ]);
        assert_eq!(c.align(&mut data), 1);
        assert_eq!(keys(&data), BTreeSet::from(["parallax energy assault rifle".to_string()]));
        let copies = std::fs::read_dir(paths.app_folder())
            .expect("folder")
            .flatten()
            .filter(|f| f.file_name().to_string_lossy().starts_with(MERGE_BACKUP))
            .count();
        assert_eq!(copies, 1);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn align_keeps_existing_entry() {
        let home = scratch("angleichen");
        let paths = paths_in(&home);
        let names = Names(Vec::new());
        let catalog = Fixed(vec![("balandin", Some("Balandin")), ("glacis", Some("Glacis"))]);
        let c = Collection { paths: &paths, catalog: &catalog, names: &names, exports: &NoExports, clock: fixed };
        let mut data = data_with(vec![
            ("balandin", entry("Balandin", "log", "1")),
            ("balandin (s3 b military)", entry("Balandin (S3 B Military)", "log", "2")),
            ("glacis (x y)", entry("Glacis (X Y)", "hand", "3")),
            ("zahl", Value::Object(vec![("name".into(), Value::int(5))])),
        ]);
        assert_eq!(c.align(&mut data), 2);
        let bp = blueprints(&data);
        assert_eq!(bp.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["balandin", "zahl", "glacis"]);
        assert_eq!(field(&bp[0].1, "zeit"), Some(&Value::str("1")));
        assert_eq!(field(&bp[2].1, "name"), Some(&Value::str("Glacis")));
        let broken = Collection { paths: &paths, catalog: &Broken, names: &names, exports: &NoExports, clock: fixed };
        assert_eq!(broken.align(&mut data), 0);
        let _ = fs::remove_dir_all(&home);
    }
}
