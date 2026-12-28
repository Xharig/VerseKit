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

//! What a game patch changed in the values, kept for good (`patch_changes.py` of 4.12), and how a changed value
//! is written (`_patch_number`, `_pc_pair`, `_pc_percent`, `_pc_direction`, `_pc_struct` of `pages.py`).
//!
//! Not to be mixed up with `patch_history`: that one says which **blueprints** a patch brought (own
//! observation), this one which **values** it changed (erkul's finished diffs).
//!
//! erkul keeps only the last ten patches. Each patch with changes is kept in a file of its own
//! (`Patches/patch-<version>.json`, compact), so the collection grows beyond the source. Patches without a
//! changed value (most hotfixes) are neither kept nor fetched: the summary in erkul's table of contents tells
//! them. ⚠ The path of a changelog needs the branch in front (`LIVE/changelog.….bin`), else the answer is
//! empty without any message.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::erkul_fetch::{self, Feed};
use crate::jsonio::{self, Map, Value};
use crate::language::{Arg, t, tf};
use crate::paths::Paths;

/// The subfolder of the patch files.
pub const FOLDER: &str = "Patches";
/// At most this many items are drawn at once (`_PATCH_MAX`).
pub const SHOWN_AT_MOST: usize = 60;
/// What the source says of a patch (`unchanged` is no content and not counted).
const COUNTER: [&str; 3] = ["added", "removed", "modified"];

/// The file name of a version: only digits, letters, dot and dash; anything else becomes `_` (the version
/// comes from the net and must not lead out of the folder).
pub fn safe_name(version: &str) -> String {
    let version = if version.is_empty() { "unbekannt" } else { version };
    version.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect()
}

/// The folder of the patch files: `Patches` in the data folder, flat in a data folder given by `VERSEKIT_HOME`.
pub fn folder(paths: &Paths) -> String {
    let base = paths.app_folder();
    if paths.host.var_set(crate::envvars::ENV_HOME).is_some() {
        return base;
    }
    let target = paths.host.flavor.join(&base, FOLDER);
    if jsonio::make_dirs(&target).is_err() {
        return base;
    }
    target
}

fn file(paths: &Paths, version: &str) -> String {
    paths.host.flavor.join(&folder(paths), &format!("patch-{}.json", safe_name(version)))
}

/// The start of the name of a patch file of erkul, and of a comparison of the own readers (`stand_diff`).
const ERKUL_PREFIX: &str = "patch-";
pub(crate) const OWN_PREFIX: &str = "eigen-";

/// The file of the own comparison that brought `version`.
pub(crate) fn own_file(paths: &Paths, version: &str) -> String {
    paths.host.flavor.join(&folder(paths), &format!("{OWN_PREFIX}{}.json", safe_name(version)))
}

/// The same patch: the same version, or the same number before the build and the same build number (erkul writes
/// `4.10.0-LIVE.12519617`, the game `4.10.0-live.12519617`).
pub fn same_version(a: &str, b: &str) -> bool {
    if a.eq_ignore_ascii_case(b) {
        return true;
    }
    let build = |v: &str| {
        v.rsplit('.').next().filter(|n| n.len() >= 5 && n.chars().all(|c| c.is_ascii_digit())).map(str::to_string)
    };
    let short = |v: &str| v.split('-').next().unwrap_or_default().to_string();
    short(a) == short(b) && build(a).is_some() && build(a) == build(b)
}

/// A number of a summary; anything else counts as 0 (`_number`).
fn count(value: Option<&Value>) -> i64 {
    match value {
        Some(Value::Int(text)) => text.parse().unwrap_or(0),
        Some(Value::Float(x)) if x.is_finite() => x.trunc() as i64,
        Some(Value::Bool(true)) => 1,
        Some(Value::Str(text)) => text.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

/// What a patch changed: new, gone, changed items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub added: i64,
    pub removed: i64,
    pub modified: i64,
}

impl Summary {
    /// The summary as erkul writes it (`{"added": 3, …}`); anything missing or not a number counts 0.
    pub fn of(value: Option<&Value>) -> Summary {
        let map = value.and_then(Value::as_object);
        let get = |key: &str| count(map.and_then(|m| m.iter().find(|(k, _)| k == key)).map(|(_, v)| v));
        Summary { added: get(COUNTER[0]), removed: get(COUNTER[1]), modified: get(COUNTER[2]) }
    }

    /// The patch changed something (`_has_content`).
    pub fn has_content(&self) -> bool {
        self.added != 0 || self.removed != 0 || self.modified != 0
    }
}

/// A patch erkul offers now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offered {
    pub version: String,
    /// `YYYY-MM-DD`.
    pub date: String,
    pub summary: Summary,
    pub path: String,
}

fn text(map: &Map, key: &str) -> String {
    map.iter().find(|(k, _)| k == key).and_then(|(_, v)| v.as_str()).unwrap_or("").to_string()
}

fn field<'a>(map: &'a Map, key: &str) -> Option<&'a Value> {
    map.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

/// Newest first, by the numbers of the version and then of the build.
fn newest_first<T>(list: &mut [T], version: impl Fn(&T) -> &str) {
    list.sort_by_key(|item| std::cmp::Reverse(crate::patch_history::build_order(version(item))));
}

/// What erkul offers now, newest first (`offered`); `None` when its table of contents cannot be had.
pub fn offered(feed: &dyn Feed) -> Option<Vec<Offered>> {
    let catalog = erkul_fetch::ship_catalog(feed)?;
    let mut out: Vec<Offered> = match catalog.get("patches") {
        Some(Value::Array(patches)) => patches
            .iter()
            .filter_map(Value::as_object)
            .filter_map(|p| {
                let version = text(p, "dataVersion");
                (!version.is_empty()).then(|| Offered {
                    date: text(p, "generatedAt").chars().take(10).collect(),
                    summary: Summary::of(field(p, "summary")),
                    path: text(p, "path"),
                    version,
                })
            })
            .collect(),
        _ => Vec::new(),
    };
    newest_first(&mut out, |o| &o.version);
    Some(out)
}

fn read_file(file: &str) -> Option<Map> {
    match jsonio::read_json(file) {
        Ok(Value::Object(map)) => Some(map),
        _ => None,
    }
}

/// The file names of the files with `prefix`.
fn files_with(paths: &Paths, prefix: &str) -> Vec<String> {
    let folder = folder(paths);
    let Ok(entries) = std::fs::read_dir(&folder) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|name| name.starts_with(prefix) && name.ends_with(".json"))
        .collect();
    names.sort();
    names
}

/// The file names of the patch files: those of erkul first, then the own comparisons.
fn patch_files(paths: &Paths) -> Vec<String> {
    let mut names = files_with(paths, ERKUL_PREFIX);
    names.extend(files_with(paths, OWN_PREFIX));
    names
}

/// An own comparison is one of the program and of a channel the program is built for: a file of another channel
/// (copied in, or left by another build) is no patch of this one.
fn own_ok(data: &Map) -> bool {
    text(data, "quelle") == crate::stand_diff::SOURCE && crate::stands::built_in(&text(data, "kanal"))
}

/// The version of a file and whether it is an own comparison, or `None` for a file that is no patch.
fn read_patch(paths: &Paths, name: &str) -> Option<(String, bool, Map)> {
    let data = read_file(&paths.host.flavor.join(&folder(paths), name))?;
    let own = name.starts_with(OWN_PREFIX);
    let version = text(&data, "version");
    (!version.is_empty() && (!own || own_ok(&data))).then_some((version, own, data))
}

/// The versions kept here, newest first (`stored`); a version both sources have is listed once.
pub fn stored(paths: &Paths) -> Vec<String> {
    let mut versions: Vec<String> = Vec::new();
    for (version, ..) in patch_files(paths).iter().filter_map(|name| read_patch(paths, name)) {
        if !versions.iter().any(|known| same_version(known, &version)) {
            versions.push(version);
        }
    }
    newest_first(&mut versions, |v| v);
    versions
}

/// The versions of erkul's files kept here.
fn stored_erkul(paths: &Paths) -> Vec<String> {
    files_with(paths, ERKUL_PREFIX)
        .iter()
        .filter_map(|name| read_patch(paths, name))
        .map(|(version, ..)| version)
        .collect()
}

/// Name, size and time of every patch file: changes when one is added, goes or changes (`stamp`).
pub fn stamp(paths: &Paths) -> Vec<(String, u64, u128)> {
    let folder = folder(paths);
    patch_files(paths)
        .into_iter()
        .map(|name| {
            let meta = std::fs::metadata(paths.host.flavor.join(&folder, &name)).ok();
            let size = meta.as_ref().map_or(0, std::fs::Metadata::len);
            let time = meta
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_nanos());
            (name, size, time)
        })
        .collect()
}

/// The changelog kept of a version (`load`): the own comparison where there is one, else erkul's.
pub fn load(paths: &Paths, version: &str) -> Option<Map> {
    load_own(paths, version).or_else(|| load_erkul(paths, version))
}

/// The own comparison of a version.
pub fn load_own(paths: &Paths, version: &str) -> Option<Map> {
    let found = |data: Map| own_ok(&data).then_some(data);
    read_file(&own_file(paths, version)).and_then(found).or_else(|| {
        files_with(paths, OWN_PREFIX)
            .iter()
            .filter_map(|name| read_patch(paths, name))
            .find(|(v, ..)| same_version(v, version))
            .map(|(.., data)| data)
    })
}

/// The patch of erkul kept for a version.
pub fn load_erkul(paths: &Paths, version: &str) -> Option<Map> {
    read_file(&file(paths, version)).or_else(|| {
        files_with(paths, ERKUL_PREFIX)
            .iter()
            .filter_map(|name| read_patch(paths, name))
            .find(|(v, ..)| same_version(v, version))
            .map(|(.., data)| data)
    })
}

/// Why fetching did not work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unreachable {
    /// erkul's table of contents could not be had.
    Source,
}

/// Fetches what erkul offers and what is missing here, only patches with changes, and keeps them (`sync`).
/// The versions kept anew; an empty patch is not fetched, a patch whose changelog cannot be had is left for the
/// next time.
///
/// # Errors
///
/// [`Unreachable::Source`] when erkul's table of contents cannot be had (no net).
pub fn sync(paths: &Paths, feed: &dyn Feed) -> Result<Vec<String>, Unreachable> {
    let present: HashSet<String> = stored_erkul(paths).into_iter().collect();
    let offer = offered(feed).ok_or(Unreachable::Source)?;
    let mut new = Vec::new();
    for entry in offer {
        if present.contains(&entry.version) || !entry.summary.has_content() || entry.path.is_empty() {
            continue;
        }
        let Some(Value::Object(mut data)) =
            erkul_fetch::fetch(feed, &format!("{}/{}", erkul_fetch::BRANCH, entry.path))
        else {
            continue;
        };
        jsonio::map_set(&mut data, "version", Value::str(&entry.version));
        jsonio::map_set(&mut data, "datum", Value::str(&entry.date));
        jsonio::map_set(&mut data, "quelle", Value::str("erkul.games"));
        let target = file(paths, &entry.version);
        let written = jsonio::write_text_atomic(&target, &compact(&Value::Object(data)), jsonio::Newline::Keep);
        match written {
            Ok(()) => new.push(entry.version),
            Err(error) if crate::writeguard::refused(&error) => {}
            Err(error) => crate::errors::record("patch_changes._write", &error),
        }
    }
    Ok(new)
}

/// JSON without spaces between the parts (`separators=(',', ':')`): nobody reads the file by hand.
pub fn compact(value: &Value) -> String {
    let mut out = String::new();
    write_compact(&mut out, value);
    out
}

fn write_compact(out: &mut String, value: &Value) {
    match value {
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_compact(out, item);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            for (i, (key, item)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&jsonio::dumps(&Value::str(key), None, false));
                out.push(':');
                write_compact(out, item);
            }
            out.push('}');
        }
        other => out.push_str(&jsonio::dumps(other, None, false)),
    }
}

/// One patch of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Patch {
    pub version: String,
    /// The version without the build (`4.10.0`).
    pub short: String,
    pub date: String,
    pub summary: Summary,
    /// No value changed.
    pub empty: bool,
    /// erkul offers it now.
    pub at_source: bool,
    /// Kept here.
    pub kept: bool,
    /// The own readers made a comparison of it (a file `eigen-…`), which is shown before erkul's.
    pub own: bool,
    /// The comparison is of a test channel: confidential, never exported or copied.
    pub confidential: bool,
}

/// Everything there is to show, newest first (`overview`): what erkul offers and what is kept here, so a patch
/// erkul dropped stays, marked as not at the source.
pub fn overview(paths: &Paths, offered: &[Offered]) -> Vec<Patch> {
    // In the order they come, so that versions of the same rank keep it.
    let mut combined: Vec<Patch> = Vec::new();
    for entry in offered {
        let patch = Patch {
            version: entry.version.clone(),
            short: entry.version.split('-').next().unwrap_or_default().to_string(),
            date: entry.date.clone(),
            summary: entry.summary.clone(),
            empty: !entry.summary.has_content(),
            at_source: true,
            kept: false,
            own: false,
            confidential: false,
        };
        match combined.iter_mut().find(|p| p.version == entry.version) {
            Some(known) => *known = patch,
            None => combined.push(patch),
        }
    }
    for version in stored(paths) {
        let own = load_own(paths, &version);
        let confidential = own.as_ref().is_some_and(marked_confidential);
        if let Some(known) = combined.iter_mut().find(|p| same_version(&p.version, &version)) {
            known.kept = true;
            known.own = own.is_some();
            known.confidential = confidential;
            continue;
        }
        let data = load(paths, &version).unwrap_or_default();
        combined.push(Patch {
            short: version.split('-').next().unwrap_or_default().to_string(),
            date: text(&data, "datum"),
            summary: Summary::of(field(&data, "summary")),
            empty: false,
            at_source: false,
            kept: true,
            own: own.is_some(),
            confidential,
            version,
        });
    }
    newest_first(&mut combined, |p| &p.version);
    combined
}

/// What happened to an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    New,
    Gone,
    Changed,
}

/// One changed field: old and new value, each of which may be missing (and that is the news: a field that
/// went or came).
#[derive(Clone, Debug, PartialEq)]
pub struct FieldChange {
    pub path: String,
    pub old: Option<Value>,
    pub new: Option<Value>,
}

/// One item of a patch.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    /// The area of erkul (`ships`, `weapons` …).
    pub kind: String,
    pub fate: Fate,
    pub id: String,
    pub name: String,
    pub size: Option<Value>,
    pub fields: Vec<FieldChange>,
}

/// The changes of a patch, flat (`changes`); with `wanted` only those of that area.
pub fn changes(paths: &Paths, version: &str, wanted: Option<&str>) -> Vec<Change> {
    let Some(data) = load(paths, version) else { return Vec::new() };
    let mut out = Vec::new();
    let Some(Value::Array(categories)) = field(&data, "categories") else { return out };
    for category in categories.iter().filter_map(Value::as_object) {
        let kind = text(category, "kind");
        if wanted.is_some_and(|w| !w.is_empty() && w != kind) {
            continue;
        }
        for (fate, key) in [(Fate::New, "added"), (Fate::Gone, "removed"), (Fate::Changed, "modified")] {
            // ⚠ `unchanged` is a number, the other three are lists.
            let Some(Value::Array(items)) = field(category, key) else { continue };
            for item in items.iter().filter_map(Value::as_object) {
                let fields = match field(item, "changes") {
                    Some(Value::Array(list)) => list
                        .iter()
                        .filter_map(Value::as_object)
                        .map(|change| FieldChange {
                            path: text(change, "path"),
                            old: field(change, "oldValue").cloned(),
                            new: field(change, "newValue").cloned(),
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                let first =
                    |keys: &[&str]| keys.iter().map(|k| text(item, k)).find(|v| !v.is_empty()).unwrap_or_default();
                out.push(Change {
                    kind: kind.clone(),
                    fate,
                    id: text(item, "id"),
                    name: first(&["name", "className", "id"]),
                    size: field(item, "size").filter(|v| !matches!(v, Value::Null)).cloned(),
                    fields,
                });
            }
        }
    }
    out
}

/// What only an own comparison says of one row: for how many entries it stands, which, and the kind of each field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowExtra {
    pub count: usize,
    pub examples: Vec<String>,
    /// The reader changed, not the game.
    pub reader_note: bool,
    /// The entries are only written differently by the reader; the row has no fields.
    pub respelled: bool,
    /// The kind of each field of the row by its path (`wert`, `text`, `form`).
    pub kinds: Vec<(String, String)>,
}

/// The numbers of an area in an own comparison.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AreaNumbers {
    pub area: String,
    pub old: i64,
    pub new: i64,
    pub added: i64,
    pub removed: i64,
    pub changed: i64,
}

/// The numbers per area group for the player: the tables of one group are summed, tables without use for the player
/// are left out; `area` of each row is the group ([`area_text`] names it).
pub fn grouped_numbers(counts: &[AreaNumbers]) -> Vec<AreaNumbers> {
    let mut out: Vec<AreaNumbers> = Vec::new();
    for count in counts {
        let Some(group) = area_group(&count.area) else { continue };
        match out.iter_mut().find(|row| row.area == group) {
            Some(row) => {
                row.old += count.old;
                row.new += count.new;
                row.added += count.added;
                row.removed += count.removed;
                row.changed += count.changed;
            }
            None => out.push(AreaNumbers { area: group, ..count.clone() }),
        }
    }
    out
}

/// A scale of an own comparison: levels and ceiling before and after (`None`: the scale was not there).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScaleNumbers {
    pub area: String,
    pub old: Option<(i64, Option<i64>)>,
    pub new: Option<(i64, Option<i64>)>,
}

/// A gap counter that grew.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GapWarning {
    pub name: String,
    pub old: i64,
    pub new: i64,
    /// `bricht`, `sieht_anders_aus` or `neu_oder_geaendert`.
    pub class: String,
}

/// What an own comparison has besides erkul's form (`stand_diff::to_patch`); empty for a patch of erkul.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnExtras {
    pub from: String,
    pub channel: String,
    pub reader_changed: bool,
    pub confidential: bool,
    pub counts: Vec<AreaNumbers>,
    pub scales: Vec<ScaleNumbers>,
    pub warnings: Vec<GapWarning>,
    /// By area, fate (`+`, `-`, `~`) and id.
    pub rows: BTreeMap<(String, char, String), RowExtra>,
}

/// An own comparison is confidential when it is marked so and its channel is one under an agreement. The channel
/// decides, not the file alone: a comparison of PTU kept while PTU was still marked is no longer.
fn marked_confidential(data: &Map) -> bool {
    matches!(field(data, "vertraulich"), Some(Value::Bool(true)))
        && crate::stands::is_confidential(&text(data, "kanal"))
}

fn whole(value: Option<&Value>) -> i64 {
    count(value)
}

fn scale_of(value: Option<&Value>) -> Option<(i64, Option<i64>)> {
    let map = value?.as_object()?;
    let ceiling = field(map, "decke").filter(|v| !matches!(v, Value::Null)).map(|v| count(Some(v)));
    Some((count(field(map, "stufen")), ceiling))
}

/// The own comparison of a version with what erkul's form has no place for; `None` where there is none.
pub fn own_extras(paths: &Paths, version: &str) -> Option<OwnExtras> {
    let data = load_own(paths, version)?;
    let list = |key: &str| match field(&data, key) {
        Some(Value::Array(items)) => items.iter().filter_map(Value::as_object).collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    let mut extras = OwnExtras {
        from: text(&data, "von"),
        channel: text(&data, "kanal"),
        reader_changed: matches!(field(&data, "leser_geaendert"), Some(Value::Bool(true))),
        confidential: marked_confidential(&data),
        ..OwnExtras::default()
    };
    for map in list("kennzahlen") {
        extras.counts.push(AreaNumbers {
            area: text(map, "bereich"),
            old: whole(field(map, "alt")),
            new: whole(field(map, "neu")),
            added: whole(field(map, "hinzu")),
            removed: whole(field(map, "weg")),
            changed: whole(field(map, "geaendert")),
        });
    }
    for map in list("skalen") {
        extras.scales.push(ScaleNumbers {
            area: text(map, "bereich"),
            old: scale_of(field(map, "alt")),
            new: scale_of(field(map, "neu")),
        });
    }
    for map in list("warnungen") {
        extras.warnings.push(GapWarning {
            name: text(map, "name"),
            old: whole(field(map, "alt")),
            new: whole(field(map, "neu")),
            class: text(map, "klasse"),
        });
    }
    for category in list("categories") {
        let area = text(category, "kind");
        for (mark, key) in [('+', "added"), ('-', "removed"), ('~', "modified")] {
            let Some(Value::Array(items)) = field(category, key) else { continue };
            for item in items.iter().filter_map(Value::as_object) {
                let examples = match field(item, "beispiele") {
                    Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).map(str::to_string).collect(),
                    _ => Vec::new(),
                };
                let kinds = match field(item, "changes") {
                    Some(Value::Array(list)) => list
                        .iter()
                        .filter_map(Value::as_object)
                        .map(|change| (text(change, "path"), text(change, "art")))
                        .collect(),
                    _ => Vec::new(),
                };
                let row = RowExtra {
                    count: usize::try_from(whole(field(item, "anzahl"))).unwrap_or(0).max(1),
                    examples,
                    reader_note: text(item, "hinweis") == "leser_geaendert",
                    respelled: text(item, "hinweis") == "nur_schreibweise",
                    kinds,
                };
                extras.rows.insert((area.clone(), mark, text(item, "id")), row);
            }
        }
    }
    Some(extras)
}

/// The areas of an own comparison that mean nothing to the player: tables of the reader itself.
const HIDDEN_AREAS: [&str; 2] = ["katalog.namen_fehlen", "werte.failed"];
/// The areas of an own comparison whose name begins so are no list for the player either.
const HIDDEN_PREFIXES: [&str; 3] = ["form.", "texte.", "stand_read."];
/// The groups an own area falls into, by its name in the player's language (`s_pa_bereich_<group>`). Anything
/// else of an own comparison is "sonstiges", never the name of a table.
pub const AREA_GROUPS: [&str; 9] =
    ["gegenstaende", "bauplaene", "herstellung", "auftraege", "wikelo", "schiffe", "ruf", "steuerung", "sonstiges"];

/// The group an own area (`file.table`) belongs to; `None` where the player has no use for it. An area of erkul
/// (no dot) is its own group, under its own name.
pub fn area_group(kind: &str) -> Option<String> {
    if HIDDEN_AREAS.contains(&kind) || HIDDEN_PREFIXES.iter().any(|p| kind.starts_with(p)) {
        return None;
    }
    if !kind.contains('.') {
        return Some(kind.to_string());
    }
    let file = kind.split('.').next().unwrap_or_default();
    let group = match (file, kind) {
        (_, "katalog.werte" | "werte.items" | "teile.teile" | "values.item_traits") => "gegenstaende",
        (_, "katalog.bauplaene") => "bauplaene",
        (_, "werte.recipes") => "herstellung",
        (_, "katalog.missionen") | ("auftragsruf", _) => "auftraege",
        ("wikelo", _) => "wikelo",
        ("schiffe", _) => "schiffe",
        ("rufstufen", _) => "ruf",
        ("aktionsnamen", _) => "steuerung",
        _ => "sonstiges",
    };
    Some(group.to_string())
}

/// The name of an area group for the player; an area of erkul keeps its own name.
pub fn area_text(group: &str) -> String {
    if AREA_GROUPS.contains(&group) { t(&format!("s_pa_bereich_{group}")) } else { group.to_string() }
}

/// The areas with changes and how many items each, the largest first (`categories`). Own areas are grouped
/// ([`area_group`]), those without use for the player are left out.
pub fn categories(changes: &[Change]) -> Vec<(String, usize)> {
    let mut counter: BTreeMap<String, usize> = BTreeMap::new();
    for change in changes {
        if let Some(group) = area_group(&change.kind) {
            *counter.entry(group).or_default() += 1;
        }
    }
    let mut out: Vec<(String, usize)> = counter.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

/// Whether an item fits a search: the text, upper or lower case alike, stands in its name, its internal key, its
/// area, or in a field it changed (the readable name of the field in the language in use, or its path). An empty
/// search fits everything.
pub fn matches(change: &Change, search: &str) -> bool {
    let needle = search.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    let has = |text: &str| text.to_lowercase().contains(&needle);
    has(&change.name)
        || has(&change.id)
        || has(&change.kind)
        || area_group(&change.kind).is_some_and(|group| has(&area_text(&group)))
        || change.fields.iter().any(|field| has(&crate::language::pa_field(&field.path)) || has(&field.path))
}

// ------------------------------------------------------------------ Writing a value

/// Python's `%g`: six significant digits, the exponent from 1e6 up and below 1e-4.
fn general(x: f64) -> String {
    if x == 0.0 {
        return if x.is_sign_negative() { "-0".into() } else { "0".into() };
    }
    if !x.is_finite() {
        return if x.is_nan() {
            "nan".into()
        } else if x > 0.0 {
            "inf".into()
        } else {
            "-inf".into()
        };
    }
    let scientific = format!("{x:.5e}");
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    if (-4..6).contains(&exponent) {
        let places = usize::try_from(5 - exponent).unwrap_or(0);
        strip_zeros(&format!("{x:.places$}"))
    } else {
        let mantissa = strip_zeros(mantissa);
        let sign = if exponent < 0 { '-' } else { '+' };
        format!("{mantissa}e{sign}{:02}", exponent.abs())
    }
}

fn strip_zeros(text: &str) -> String {
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text.to_string() }
}

/// Python's `round(x, places)`.
fn round_to(x: f64, places: usize) -> f64 {
    format!("{x:.places$}").parse().unwrap_or(x)
}

/// A value of the patch data as it is written (`_patch_number`): floats rounded to `places` without the
/// exponent below 0.0001, truth as yes or no, nested values as `…`.
pub fn number_text(value: Option<&Value>, places: usize) -> String {
    match value {
        None | Some(Value::Null) => "—".into(),
        Some(Value::Bool(on)) => t(if *on { "s_pa_ja" } else { "s_pa_nein" }),
        Some(Value::Float(x)) => {
            let rounded = round_to(*x, places);
            if rounded != 0.0 && rounded.abs() < 1e-4 {
                strip_zeros(&format!("{rounded:.places$}"))
            } else {
                general(rounded)
            }
        }
        Some(Value::Int(text) | Value::Str(text)) => text.clone(),
        Some(Value::Array(_) | Value::Object(_)) => "…".into(),
    }
}

/// A number that is not a truth value.
fn real(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::Int(text) => text.parse().ok(),
        Value::Float(x) => Some(*x),
        _ => None,
    }
}

/// Old and new written so that a difference shows (`_pc_pair`): the places grow until the two differ and
/// neither number reads as a zero it is not.
pub fn pair(old: Option<&Value>, new: Option<&Value>) -> (String, String) {
    let swallowed = |raw: Option<&Value>, shown: &str| shown == "0" && real(raw).is_some_and(|x| x != 0.0);
    for places in [4, 6, 8, 10, 12, 14] {
        let (before, after) = (number_text(old, places), number_text(new, places));
        if before != after && !swallowed(old, &before) && !swallowed(new, &after) {
            return (before, after);
        }
    }
    (number_text(old, 4), number_text(new, 4))
}

/// How much the value changed, as an addition (`_pc_percent`): `  (+9 %)`, from three times on `  (×3.5)`;
/// nothing without a base, for truth values and texts, and under half a percent.
pub fn percent(old: Option<&Value>, new: Option<&Value>) -> String {
    let (Some(a), Some(b)) = (real(old), real(new)) else { return String::new() };
    if a == 0.0 || a == b {
        return String::new();
    }
    let share = (b - a) / a.abs() * 100.0;
    if share.abs() < 0.5 {
        return String::new();
    }
    if share >= 200.0 {
        return format!("  (×{})", number_text(Some(&Value::Float(round_to(b / a.abs(), 1))), 4));
    }
    format!("  ({:+} %)", share.round_ties_even() as i64)
}

/// Whether the value rose (1), fell (-1) or neither (0) (`_pc_direction`); only numbers, not truth values.
pub fn direction(old: Option<&Value>, new: Option<&Value>) -> i8 {
    match (real(old), real(new)) {
        (Some(a), Some(b)) if b > a => 1,
        (Some(a), Some(b)) if b < a => -1,
        _ => 0,
    }
}

/// Every single value of a nested one, with its path (`_pc_leaves`).
fn leaves(value: &Value, path: &str, out: &mut Vec<(String, Value)>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                let below = if path.is_empty() { key.clone() } else { format!("{path}.{key}") };
                leaves(inner, &below, out);
            }
        }
        Value::Array(items) => {
            for (number, inner) in items.iter().enumerate() {
                leaves(inner, &format!("{path}[{number}]"), out);
            }
        }
        other => {
            if let Some(at) = out.iter().position(|(p, _)| p == path) {
                out[at].1 = other.clone();
            } else {
                out.push((path.to_string(), other.clone()));
            }
        }
    }
}

/// The speaking end of a leaf path, or its name in the field table (`_pc_short_path`).
fn short_path(path: &str) -> String {
    let readable = crate::language::pa_field(path);
    if readable != path {
        return readable;
    }
    path.rsplit('.').next().filter(|last| !last.is_empty()).unwrap_or(path).to_string()
}

/// What really differs between two nested values (`_pc_struct`): at most `at_most` leaves named, the rest
/// counted; „umgebaut, kein Wert anders“ when no leaf differs.
pub fn struct_diff(old: &Value, new: &Value, at_most: usize) -> String {
    let (mut a, mut b) = (Vec::new(), Vec::new());
    leaves(old, "", &mut a);
    leaves(new, "", &mut b);
    let get = |list: &[(String, Value)], key: &str| list.iter().find(|(p, _)| p == key).map(|(_, v)| v.clone());
    let keys: BTreeSet<&String> = a.iter().chain(b.iter()).map(|(p, _)| p).collect();
    let mut parts = Vec::new();
    for key in keys {
        let (x, y) = (get(&a, key), get(&b, key));
        if jsonio::py_eq(x.as_ref(), y.as_ref()) {
            continue;
        }
        let short = short_path(key);
        match (x, y) {
            (_, None) => parts.push(tf("s_pa_feld_weg", &[("feld", Arg::from(short))])),
            (None, Some(y)) => parts.push(tf(
                "s_pa_feld_neu",
                &[("feld", Arg::from(short)), ("wert", Arg::from(number_text(Some(&y), 4)))],
            )),
            (Some(x), Some(y)) => {
                parts.push(format!("{short} {} → {}", number_text(Some(&x), 4), number_text(Some(&y), 4)));
            }
        }
    }
    if parts.is_empty() {
        return t("s_pa_gleich");
    }
    if parts.len() > at_most {
        let rest = parts.len() - at_most;
        return format!("{}, {}", parts[..at_most].join(", "), tf("s_pa_mehr", &[("n", Arg::from(rest))]));
    }
    parts.join(", ")
}

/// Which way a field is better. erkul's changelog only says old and new; whether a rise is good depends on the
/// field: more damage or shield is good, more heat or fuel burn is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wish {
    /// A higher value is better (damage, shield points, range, speed, capacity).
    More,
    /// A lower value is better (heat, burn, signature, cooldown, delay, mass, recoil).
    Less,
    /// Not known, or not a matter of better or worse: no colour claims a judgement.
    Neutral,
}

/// What a change of a number means for the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Better,
    Worse,
    Neutral,
}

/// Parts of a field path that are never a matter of better or worse, whatever else the path says. Looked up first:
/// a resistance (a multiplier that can be read both ways), the crew or the dimensions of a ship say nothing about
/// "more is better". The radius of the penetration and the speed a quantum drive engages at are no matter of better
/// or worse that a name can tell.
const NEUTRAL_PARTS: &[&str] =
    &["resist", "dimension", "crew", "slot", "blueprint", "multiplier", "nearradius", "farradius", "engagespeed"];

/// Parts of a field path where less is better. Looked up before [`MORE_PARTS`], so that `regenDelay` (less) wins
/// over `regen` (more) and `burnRate` over `rate`.
const LESS_PARTS: &[&str] = &[
    "consume",
    "cooldown",
    "spoolup",
    "spooltime",
    "chargetime",
    "reloadtime",
    "delay",
    "interdiction",
    "burnrate",
    "usagepersecond",
    "consumption",
    "powerdraw",
    "heat",
    "temperature",
    "signature",
    "emission",
    "mass",
    "weight",
    "recoil",
    "spread",
    "dispersion",
    "windup",
    "penalty",
    "drag",
    "cost",
    "idle",
];

/// Parts of a field path where more is better.
const MORE_PARTS: &[&str] = &[
    "pitch",
    "roll",
    "yaw",
    "damage",
    "dps",
    "alpha",
    "impact",
    "penetration",
    "health",
    "shield",
    "armor",
    "regen",
    "cooling",
    "firerate",
    "rateoffire",
    "ammo",
    "magazine",
    "range",
    "speed",
    "lifetime",
    "capacity",
    "thrust",
    "accel",
    "output",
    "generation",
    "powersegment",
    "efficiency",
    "boost",
    "storage",
    "integrity",
];

/// Which way the field of an erkul path is better (the table of "better or worse" per field). The path is read in
/// lower case without its indices. The last name of the path decides, then the whole path; in each, neutral parts
/// decide first, then the limit before overheating, then the parts where less is better, then those where more is
/// better. A field no table names is [`Wish::Neutral`].
pub fn wish(path: &str) -> Wish {
    let mut plain = String::with_capacity(path.len());
    let mut inside = false;
    for c in path.chars() {
        match c {
            '[' => inside = true,
            ']' => inside = false,
            c if !inside => plain.extend(c.to_lowercase()),
            _ => {}
        }
    }
    // The last name says what the field is; the groups before it (`weapon.ammo.`, `shield.`) only when it says
    // nothing, else every field below `ammo` or `shield` would read "more is better".
    let last = plain.rsplit('.').next().unwrap_or_default();
    wish_of(last).or_else(|| wish_of(&plain)).unwrap_or(Wish::Neutral)
}

/// The wish a text names by the tables, `None` where it names none.
fn wish_of(text: &str) -> Option<Wish> {
    let has = |parts: &[&str]| parts.iter().any(|part| text.contains(part));
    // `hp` is short: only as a name or the start or end of one (`hp`, `maxHp`, `hpTotal`), never inside a longer
    // word (`searchPath`).
    let hp = text.split('.').any(|name| name.starts_with("hp") || name.ends_with("hp"));
    if has(NEUTRAL_PARTS) {
        Some(Wish::Neutral)
    } else if text.contains("overheat") {
        // The limit before overheating is better when higher; the time to recover from it, when lower.
        Some(if has(&["cooldown", "delay", "time", "recover", "fix"]) { Wish::Less } else { Wish::More })
    } else if text.contains("heatcapacity") {
        // How much heat a part takes before it is in trouble: the word `heat` of the less table would turn it around.
        Some(Wish::More)
    } else if has(LESS_PARTS) {
        Some(Wish::Less)
    } else if hp || has(MORE_PARTS) {
        Some(Wish::More)
    } else {
        None
    }
}

/// Whether a change of a number is for the better or the worse in a field; truth values, texts, nested values and an
/// unchanged number are neutral.
pub fn verdict(path: &str, old: Option<&Value>, new: Option<&Value>) -> Verdict {
    match (wish(path), direction(old, new)) {
        (Wish::More, 1) | (Wish::Less, -1) => Verdict::Better,
        (Wish::More, -1) | (Wish::Less, 1) => Verdict::Worse,
        _ => Verdict::Neutral,
    }
}

/// How a changed field reads: the text and its tone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tone {
    /// For the better (by [`wish`]).
    Better,
    /// For the worse.
    Worse,
    /// A field that came.
    Up,
    /// A field that went.
    Gone,
    /// The value the same.
    Same,
    Plain,
}

/// The text of one changed field and its tone (`_pc_field_row`).
pub fn field_text(change: &FieldChange) -> (String, Tone) {
    let (old, new) = (change.old.as_ref(), change.new.as_ref());
    match (old, new) {
        (Some(o), Some(n)) => {
            if matches!(o, Value::Array(_) | Value::Object(_)) || matches!(n, Value::Array(_) | Value::Object(_)) {
                return (struct_diff(o, n, 3), Tone::Plain);
            }
            let (before, after) = pair(old, new);
            if before == after {
                return (format!("{before} → {after}"), Tone::Same);
            }
            let tone = match verdict(&change.path, old, new) {
                Verdict::Better => Tone::Better,
                Verdict::Worse => Tone::Worse,
                Verdict::Neutral => Tone::Plain,
            };
            (format!("{before} → {after}{}", percent(old, new)), tone)
        }
        (Some(o), None) => (tf("s_pa_weggefallen", &[("alt", Arg::from(number_text(Some(o), 4)))]), Tone::Gone),
        (None, n) => (tf("s_pa_dazugekommen", &[("neu", Arg::from(number_text(n, 4)))]), Tone::Up),
    }
}

/// How many items of a kept patch stayed the same: the `unchanged` of its summary, else the sum of its areas;
/// `None` when the file says neither.
pub fn unchanged(paths: &Paths, version: &str) -> Option<i64> {
    let data = load(paths, version)?;
    let said = |value: Option<&Value>| value.filter(|v| !matches!(v, Value::Null)).map(|v| count(Some(v)));
    let from_summary = field(&data, "summary").and_then(Value::as_object).and_then(|s| said(field(s, "unchanged")));
    if from_summary.is_some() {
        return from_summary;
    }
    // The sum of the areas only when every area says it: a part would read as the whole.
    let Some(Value::Array(categories)) = field(&data, "categories") else { return None };
    let numbers: Option<Vec<i64>> =
        categories.iter().filter_map(Value::as_object).map(|c| said(field(c, "unchanged"))).collect();
    numbers.filter(|n| !n.is_empty()).map(|n| n.iter().sum())
}

/// One number of a patch that rose or fell, with how much in percent of the old value.
#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    pub kind: String,
    pub name: String,
    pub path: String,
    pub old: Value,
    pub new: Value,
    /// `(new - old) / old * 100`, the old value above 0.
    pub share: f64,
    /// For the better or the worse, by the table of [`wish`].
    pub verdict: Verdict,
}

/// The numbers of the changed items that rose most and that fell most, each at most `at_most`, the largest first.
/// Only numbers with an old value above 0 count (a share of a negative base reads wrong), and only a change of half
/// a percent and more (what [`percent`] writes); truth values, texts, nested values and new items do not.
pub fn largest_moves(changes: &[Change], at_most: usize) -> (Vec<Move>, Vec<Move>) {
    let mut moves: Vec<Move> = Vec::new();
    for change in changes.iter().filter(|c| c.fate == Fate::Changed) {
        for field in &change.fields {
            let (Some(a), Some(b)) = (real(field.old.as_ref()), real(field.new.as_ref())) else { continue };
            if a <= 0.0 || !b.is_finite() {
                continue;
            }
            let share = (b - a) / a * 100.0;
            // A tiny base can make the share endless; it has no length a bar could show.
            if !share.is_finite() || share.abs() < 0.5 {
                continue;
            }
            let (Some(old), Some(new)) = (field.old.clone(), field.new.clone()) else { continue };
            moves.push(Move {
                kind: change.kind.clone(),
                name: change.name.clone(),
                path: field.path.clone(),
                old,
                new,
                share,
                verdict: verdict(&field.path, field.old.as_ref(), field.new.as_ref()),
            });
        }
    }
    // A stable sort: of two equal moves the one listed first stays first.
    moves.sort_by(|x, y| y.share.abs().total_cmp(&x.share.abs()));
    let (mut rises, mut falls): (Vec<Move>, Vec<Move>) = moves.into_iter().partition(|m| m.share > 0.0);
    rises.truncate(at_most);
    falls.truncate(at_most);
    (rises, falls)
}

/// How much a value changed, as a short text: `+20 %`, from three times on `×3.5`; empty as with [`percent`].
pub fn share_text(old: Option<&Value>, new: Option<&Value>) -> String {
    percent(old, new).trim().trim_start_matches('(').trim_end_matches(')').to_string()
}

/// The file of the patches already looked at.
pub const SEEN_FILE: &str = "patches-gelesen.json";

fn seen_file(paths: &Paths) -> String {
    paths.host.flavor.join(&paths.app_folder(), SEEN_FILE)
}

/// Whether the file of the patches looked at is there, read or not.
pub fn seen_exists(paths: &Paths) -> bool {
    std::path::Path::new(&seen_file(paths)).exists()
}

/// The versions already looked at; `None` before the page was ever opened with patches in its list, or when the
/// file cannot be read.
pub fn seen(paths: &Paths) -> Option<BTreeSet<String>> {
    let map = read_file(&seen_file(paths))?;
    let versions = match field(&map, "gelesen") {
        Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        _ => BTreeSet::new(),
    };
    Some(versions)
}

/// Keeps the versions looked at.
///
/// # Errors
///
/// When the file cannot be written.
pub fn set_seen(paths: &Paths, versions: &BTreeSet<String>) -> std::io::Result<()> {
    let list = versions.iter().map(|v| Value::str(v.as_str())).collect();
    let mut map = Map::new();
    jsonio::map_set(&mut map, "gelesen", Value::Array(list));
    let text = jsonio::dumps(&Value::Object(map), Some(2), false);
    jsonio::write_text_atomic(&seen_file(paths), &text, jsonio::Newline::Keep)
}

/// The patches of the list with changes that were not looked at yet, newest first.
pub fn unread(list: &[Patch], seen: &BTreeSet<String>) -> Vec<String> {
    list.iter().filter(|p| !p.empty && !seen.contains(&p.version)).map(|p| p.version.clone()).collect()
}

/// The counter of a patch: „3 neu · 0 weg · 12 geändert“.
pub fn counter_text(summary: &Summary) -> String {
    tf(
        "s_pa_zaehler",
        &[
            ("plus", Arg::from(summary.added)),
            ("minus", Arg::from(summary.removed)),
            ("tilde", Arg::from(summary.modified)),
        ],
    )
}

#[cfg(test)]
mod tests;
