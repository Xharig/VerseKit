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

//! What "Deduct from stock" of the crafting page took, so that a wrong click
//! can be taken back, once per entry. Kept in [`FILE`], the last
//! [`MAX_ENTRIES`] of them.
//!
//! ⚠ Each taken amount keeps the whole stock entry it came from (place,
//! quality, stolen mark and whatever else it holds), so it goes back as it
//! was. The stock is written with [`stock::save`] like any booking, so the
//! sync with the Basetool sees it as one.

use crate::errors;
use crate::hangar;
use crate::jsonio::{self, Value, map_set};
use crate::notepad::{self, Note};
use crate::paths::Paths;
use crate::stock::{self, py_round};
use crate::stock_data::{StockData, text_of};

pub const FILE: &str = "lagerabzuege.json";
/// So many deductions are kept; the oldest go first.
pub const MAX_ENTRIES: usize = 50;

/// What one entry of the stock lost.
#[derive(Clone, Debug, PartialEq)]
pub struct Taken {
    /// The entry as it was before.
    pub entry: Value,
    /// Where it stood in the file.
    pub index: usize,
    pub amount: f64,
}

/// One click on "Deduct from stock".
#[derive(Clone, Debug, PartialEq)]
pub struct Deduction {
    /// Given by [`record`].
    pub id: i64,
    pub at: i64,
    pub blueprint: String,
    pub count: i64,
    pub taken: Vec<Taken>,
    /// The farm note the click lowered, with the count it took off it.
    pub note: Option<Note>,
    pub undone: bool,
}

/// Why a deduction could not be taken back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UndoError {
    /// No such deduction, or it was taken back already.
    Gone,
    /// The stock or the history could not be read or written.
    Failed,
}

/// What the entries lost between `before` and `after`; both are the same list
/// in the same order, the emptied entries still in `after`.
pub fn taken(before: &[Value], after: &[Value]) -> Vec<Taken> {
    before
        .iter()
        .zip(after)
        .enumerate()
        .filter_map(|(index, (old, new))| {
            let amount = py_round(stock::number_of(old, "menge") - stock::number_of(new, "menge"), 6);
            (amount > 1e-9).then(|| Taken { entry: old.clone(), index, amount })
        })
        .collect()
}

/// The deductions, oldest first; a missing or unreadable file holds none.
pub fn load(paths: &Paths) -> Vec<Deduction> {
    let Ok(data) = jsonio::read_json(&paths.app_file(FILE)) else { return Vec::new() };
    match data.get("abzuege") {
        Some(Value::Array(items)) => items.iter().filter_map(Deduction::from_value).collect(),
        _ => Vec::new(),
    }
}

/// Writes `deduction` down; false where the history could not be written.
pub fn record(paths: &Paths, mut deduction: Deduction) -> bool {
    let _lock = jsonio::lock_saves();
    let mut held = load(paths);
    deduction.id = held.iter().map(|d| d.id).max().unwrap_or(0) + 1;
    held.push(deduction);
    held.drain(..held.len().saturating_sub(MAX_ENTRIES));
    save(paths, &held)
}

/// Takes deduction `id` back: the amounts go into the stock again, the farm
/// note gets its count back.
pub fn undo(paths: &Paths, data: &StockData, id: i64) -> Result<(), UndoError> {
    let note = {
        let _stock = stock::lock();
        let _lock = jsonio::lock_saves();
        let mut held = load(paths);
        let at = held.iter().position(|d| d.id == id && !d.undone).ok_or(UndoError::Gone)?;
        let file = paths.app_file(stock::RAW_FILE);
        let mut entries = stock::load_checked(&file, "materials.load").ok_or(UndoError::Failed)?;
        put_back(&mut entries, data, &held[at].taken);
        // Marked before the stock is written: a history that cannot be written must not let an entry go back twice.
        held[at].undone = true;
        if !save(paths, &held) {
            return Err(UndoError::Failed);
        }
        if !stock::save(&file, &entries, "materials.save") {
            held[at].undone = false;
            save(paths, &held);
            return Err(UndoError::Failed);
        }
        held[at].note.clone()
    };
    if let Some(note) = note {
        let file = paths.app_file(NOTES_FILE);
        let _lock = hangar::lock();
        let mut held = hangar::load_held(&file);
        let there = notepad::count_of_item(&held.data, &note.name);
        if there > 0 {
            notepad::set_count(&mut held.data, &note.name, there + note.count);
        } else {
            notepad::restore(&mut held.data, &note);
        }
        // The goods are back either way; a note that cannot be written only stays lower.
        hangar::save_held(&file, &mut held);
    }
    Ok(())
}

/// The farm notes live in the hangar file.
const NOTES_FILE: &str = "hangar.json";

/// Everything of an entry but its amount: material, place, quality and whatever else it holds.
fn same_but_amount(a: &Value, b: &Value) -> bool {
    let rest = |v: &Value| match v {
        Value::Object(map) => map.iter().filter(|(k, _)| k != "menge").cloned().collect(),
        _ => Vec::new(),
    };
    rest(a) == rest(b)
}

fn with_amount(entry: &Value, amount: f64) -> Value {
    let mut entry = entry.clone();
    if let Value::Object(map) = &mut entry {
        map_set(map, "menge", Value::Float(amount));
    }
    entry
}

/// Puts the amounts back. A crate that still stands as the deduction left it
/// is filled up again, pieces add onto an equal stack, everything else
/// becomes an entry of its own where it stood: crates are never put together.
fn put_back(entries: &mut Vec<Value>, data: &StockData, taken: &[Taken]) {
    let mut sorted: Vec<&Taken> = taken.iter().collect();
    sorted.sort_by_key(|t| t.index);
    for t in sorted {
        let left = py_round(stock::number_of(&t.entry, "menge") - t.amount, 6);
        let piece = data.is_piece(text_of(t.entry.get("material")));
        let found = entries.iter().position(|e| {
            same_but_amount(e, &t.entry)
                && (piece || (left > 1e-9 && (stock::number_of(e, "menge") - left).abs() < 1e-9))
        });
        match found {
            Some(i) => {
                let total = py_round(stock::number_of(&entries[i], "menge") + t.amount, 6);
                entries[i] = with_amount(&entries[i], total);
            }
            None => {
                let at = t.index.min(entries.len());
                entries.insert(at, with_amount(&t.entry, t.amount));
            }
        }
    }
}

fn save(paths: &Paths, held: &[Deduction]) -> bool {
    let list = Value::Array(held.iter().map(Deduction::to_value).collect());
    let data = Value::Object(vec![("abzuege".to_string(), list)]);
    match jsonio::save_json(&paths.app_file(FILE), &data, 1, false) {
        Ok(()) => true,
        Err(error) => {
            errors::record("stock_deductions.save", &error);
            false
        }
    }
}

fn pairs(list: Vec<(&str, Value)>) -> Value {
    Value::Object(list.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

impl Deduction {
    fn to_value(&self) -> Value {
        let taken = self
            .taken
            .iter()
            .map(|t| {
                pairs(vec![
                    ("posten", t.entry.clone()),
                    ("stelle", Value::int(t.index as i64)),
                    ("menge", Value::Float(t.amount)),
                ])
            })
            .collect();
        let mut list = vec![
            ("id", Value::int(self.id)),
            ("zeit", Value::int(self.at)),
            ("bauplan", Value::str(self.blueprint.clone())),
            ("anzahl", Value::int(self.count)),
            ("waren", Value::Array(taken)),
            ("zurueck", Value::Bool(self.undone)),
        ];
        if let Some(note) = &self.note {
            list.push((
                "vormerkung",
                pairs(vec![
                    ("name", Value::str(note.name.clone())),
                    ("ref", Value::str(note.reference.clone())),
                    ("anzahl", Value::int(note.count)),
                    ("weg", Value::str(note.way.clone())),
                    ("erledigt", Value::Bool(note.done)),
                ]),
            ));
        }
        pairs(list)
    }

    fn from_value(value: &Value) -> Option<Deduction> {
        let int = |v: &Value, key: &str| stock::number_of(v, key) as i64;
        let text = |v: &Value, key: &str| text_of(v.get(key)).to_string();
        let flag = |v: &Value, key: &str| v.get(key) == Some(&Value::Bool(true));
        let Some(Value::Array(goods)) = value.get("waren") else { return None };
        let taken = goods
            .iter()
            .filter_map(|g| {
                let entry = g.get("posten").filter(|e| matches!(e, Value::Object(_)))?.clone();
                Some(Taken { entry, index: int(g, "stelle").max(0) as usize, amount: stock::number_of(g, "menge") })
            })
            .collect();
        let note = value.get("vormerkung").map(|n| Note {
            name: text(n, "name"),
            reference: text(n, "ref"),
            count: int(n, "anzahl"),
            way: text(n, "weg"),
            done: flag(n, "erledigt"),
        });
        Some(Deduction {
            id: int(value, "id"),
            at: int(value, "zeit"),
            blueprint: text(value, "bauplan"),
            count: int(value, "anzahl"),
            taken,
            note,
            undone: flag(value, "zurueck"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonio::loads;
    use crate::paths::Host;
    use crate::pypath::Flavor;
    use std::path::Path;

    fn paths(dir: &Path) -> Paths {
        let text = dir.to_string_lossy().into_owned();
        Paths::new(Host::new(Flavor::native(), &[(crate::envvars::ENV_HOME, &text)], &text))
    }

    fn entries(text: &str) -> Vec<Value> {
        match loads(text).unwrap() {
            Value::Array(items) => items,
            _ => panic!("array expected"),
        }
    }

    const BEFORE: &str = r#"[{"material":"Iron","menge":2.0,"qualitaet":700,"ort":"Levski"},
        {"material":"Gold","menge":0.2,"qualitaet":810,"ort":"Area18","gestohlen":true},
        {"material":"Iron","menge":1.0,"qualitaet":500,"ort":"Lorville"}]"#;
    const AFTER: &str = r#"[{"material":"Iron","menge":1.5,"qualitaet":700,"ort":"Levski"},
        {"material":"Gold","menge":0.0,"qualitaet":810,"ort":"Area18","gestohlen":true},
        {"material":"Iron","menge":1.0,"qualitaet":500,"ort":"Lorville"}]"#;

    /// Books the deduction from [`BEFORE`] to [`AFTER`] into the files of `dir`.
    fn deducted(dir: &Path) -> (Paths, String) {
        let paths = paths(dir);
        let file = paths.app_file(stock::RAW_FILE);
        let (before, after) = (entries(BEFORE), entries(AFTER));
        let left: Vec<Value> = after.iter().filter(|e| stock::number_of(e, "menge") > 0.0).cloned().collect();
        assert!(stock::save(&file, &left, "test"));
        let deduction = Deduction {
            id: 0,
            at: 1_800_000_000,
            blueprint: "Frostline".into(),
            count: 1,
            taken: taken(&before, &after),
            note: None,
            undone: false,
        };
        assert!(record(&paths, deduction));
        (paths, file)
    }

    #[test]
    fn undo_gives_the_old_stock_back_and_only_once() {
        let dir = crate::testdir::fresh("abzug-zurueck");
        let (paths, file) = deducted(&dir);
        let held = load(&paths);
        assert_eq!(held.len(), 1, "read again from the file");
        assert_eq!((held[0].blueprint.as_str(), held[0].count, held[0].at), ("Frostline", 1, 1_800_000_000));
        let id = held[0].id;
        assert_eq!(undo(&paths, &StockData::default(), id), Ok(()));
        assert_eq!(stock::load(&file, "test"), entries(BEFORE));
        assert!(load(&paths)[0].undone);
        assert_eq!(undo(&paths, &StockData::default(), id), Err(UndoError::Gone));
        assert_eq!(stock::load(&file, "test"), entries(BEFORE), "nothing is put back twice");
    }

    /// What was booked since stays; a crate that is not as the deduction left it is not touched.
    #[test]
    fn undo_keeps_what_was_booked_since() {
        let dir = crate::testdir::fresh("abzug-seither");
        let (paths, file) = deducted(&dir);
        let mut now = stock::load(&file, "test");
        stock::push_raw(&mut now, "Copper", 4.0, Some(500), "Levski");
        map_set_amount(&mut now[0], 0.3);
        assert!(stock::save(&file, &now, "test"));
        assert_eq!(undo(&paths, &StockData::default(), load(&paths)[0].id), Ok(()));
        let after = stock::load(&file, "test");
        let amounts: Vec<f64> = after.iter().map(|e| stock::number_of(e, "menge")).collect();
        let total: f64 = amounts.iter().sum();
        // 0.3 + 1.0 + 4.0 there, 0.5 + 0.2 come back.
        assert!((total - 6.0).abs() < 1e-9, "{after:?}");
        assert!(amounts.contains(&0.3) && amounts.contains(&0.5) && amounts.contains(&0.2), "{after:?}");
    }

    /// Gems add up over a stack: what comes back goes onto the stack that is there, an emptied one comes back.
    #[test]
    fn pieces_go_back_onto_their_stack() {
        let mut data = StockData::default();
        data.add_recipe_materials([("Hadanite".to_string(), true, 5.0, 1.0)]);
        let before = entries(r#"[{"material":"Hadanite","menge":3.0,"qualitaet":800,"ort":"Levski"}]"#);
        let after = entries(r#"[{"material":"Hadanite","menge":1.0,"qualitaet":800,"ort":"Levski"}]"#);
        let mut now = entries(r#"[{"material":"Hadanite","menge":4.0,"qualitaet":800,"ort":"Levski"}]"#);
        put_back(&mut now, &data, &taken(&before, &after));
        assert_eq!(now.len(), 1);
        assert_eq!(stock::number_of(&now[0], "menge"), 6.0);
        let mut empty = Vec::new();
        put_back(&mut empty, &data, &taken(&before, &after));
        assert_eq!(stock::number_of(&empty[0], "menge"), 2.0);
    }

    #[test]
    fn only_the_last_entries_are_kept_and_each_has_its_own_number() {
        let dir = crate::testdir::fresh("abzug-grenze");
        let paths = paths(&dir);
        for n in 0..MAX_ENTRIES as i64 + 3 {
            let deduction = Deduction {
                id: 0,
                at: n,
                blueprint: "Helm".into(),
                count: 1,
                taken: Vec::new(),
                note: None,
                undone: false,
            };
            assert!(record(&paths, deduction));
        }
        let held = load(&paths);
        assert_eq!(held.len(), MAX_ENTRIES);
        assert_eq!((held[0].at, held[MAX_ENTRIES - 1].at), (3, MAX_ENTRIES as i64 + 2));
        let ids: std::collections::HashSet<i64> = held.iter().map(|d| d.id).collect();
        assert_eq!(ids.len(), MAX_ENTRIES);
    }

    fn map_set_amount(entry: &mut Value, amount: f64) {
        if let Value::Object(map) = entry {
            map_set(map, "menge", Value::Float(amount));
        }
    }
}
