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

//! Plain names for the entries of the changed game values: an entry of an own comparison that has no name field
//! is told by its text key (`item_Name_rrs_specialist_heavy_core_01_05_01`); the texts of the game say what it
//! is called. The names come from the stored original names (`namen-original.json`), else from the `global.ini`
//! that counts (read in a thread of its own, never the archive), keys compared without regard to case, the
//! addition after a comma left off.

use std::collections::HashMap;

use crate::jsonio::{self, Map, Value};
use crate::paths::Paths;
use crate::text::{decode_ignore, py_strip};

/// The names of the game texts: key in lower case → text.
#[derive(Clone, Debug, Default)]
pub struct Names {
    texts: HashMap<String, String>,
}

impl Names {
    /// The names of the text of a `global.ini`: `key=text` per line; the key without what follows a comma
    /// (`item_Name_x,P`), the first line of a key counts, a line without a text is none.
    pub fn parse(raw: &str) -> Names {
        let mut texts = HashMap::new();
        for line in raw.trim_start_matches('\u{feff}').lines() {
            let Some((key, text)) = line.split_once('=') else { continue };
            let key = key.split(',').next().unwrap_or_default().trim().trim_start_matches('@').to_lowercase();
            let text = text.trim();
            if key.is_empty() || text.is_empty() || key.starts_with(';') {
                continue;
            }
            texts.entry(key).or_insert_with(|| text.to_string());
        }
        Names { texts }
    }

    /// The English names the `Data.p4k` gave (`namen-original.json`, a flat key → name map): keys in lower case,
    /// empty names left out.
    pub fn from_stored(raw: &Map) -> Names {
        let texts = raw
            .iter()
            .filter_map(|(key, value)| match value {
                Value::Str(text) if !py_strip(text).is_empty() => {
                    Some((key.split(',').next().unwrap_or_default().trim().to_lowercase(), py_strip(text).to_string()))
                }
                _ => None,
            })
            .collect();
        Names { texts }
    }

    /// The names of this data folder: the stored original names first (they are there for everybody who plays),
    /// else the `global.ini` that counts, with the own additions of the program (star, emphasis tags) cut off.
    /// `None` where neither holds anything.
    pub fn load(paths: &Paths) -> Option<Names> {
        let mut names = match jsonio::read_json(&paths.app_file(crate::asop::NAMES_FILE)) {
            Ok(Value::Object(stored)) => Names::from_stored(&stored),
            _ => Names::default(),
        };
        // A key the stored names lack is looked up in the `global.ini` that counts.
        if let Some(bytes) = crate::game_ini::ini_file(paths).and_then(|path| std::fs::read(path).ok()) {
            for (key, text) in Names::parse(&decode_ignore(&bytes)).texts {
                let text = from_game(&text);
                if !text.is_empty() {
                    names.texts.entry(key).or_insert(text);
                }
            }
        }
        (!names.texts.is_empty()).then_some(names)
    }

    /// The name a text key stands for; `None` where the texts do not know it.
    pub fn resolve(&self, key: &str) -> Option<&str> {
        let key = key.split(',').next().unwrap_or_default().trim().trim_start_matches('@').to_lowercase();
        self.texts.get(&key).map(String::as_str)
    }

    pub fn is_empty(&self) -> bool {
        self.texts.is_empty()
    }
}

/// The name in a line of the `global.ini` that counts, without what this program writes behind a title.
fn from_game(text: &str) -> String {
    clean(&crate::injection::form::strip_form(text, crate::injection::form::Fallback::Full))
}

/// A text of the `global.ini` without the star in front and without tags of emphasis or colour (`<EM4>…</EM4>`).
fn clean(text: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in text.trim_start_matches(crate::asop::STAR).chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    py_strip(&out).to_string()
}

/// Whether the name of an entry of an own comparison (`area` has a dot) is a raw text key and no name: no blank in
/// it and the start of a text key of an item or a vehicle.
pub fn is_raw(area: &str, name: &str) -> bool {
    let key = name.trim_start_matches('@').to_lowercase();
    area.contains('.') && !name.contains(' ') && (key.starts_with("item_") || key.starts_with("vehicle_name"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INI: &str = "\u{feff}item_Name_rrs_specialist_heavy_core_01_05_01=Morozov-SH First Legion\n\
        item_Nameksar_pistol_energy_01_lr03,P=Arrowhead LR-3\n\
        ; a comment=not a key\n\
        empty_key=\n\
        item_Name_dup=First\n\
        item_Name_dup=Second\n";

    #[test]
    fn keys_resolve_without_regard_to_case_and_without_the_addition_after_the_comma() {
        let names = Names::parse(INI);
        assert_eq!(names.resolve("item_Name_RRS_specialist_heavy_core_01_05_01"), Some("Morozov-SH First Legion"));
        assert_eq!(names.resolve("item_Nameksar_pistol_energy_01_lr03"), Some("Arrowhead LR-3"));
        assert_eq!(names.resolve("@item_Nameksar_pistol_energy_01_lr03,P"), Some("Arrowhead LR-3"));
        assert_eq!(names.resolve("item_Name_dup"), Some("First"), "the first line of a key counts");
        assert_eq!(names.resolve("item_Name_unknown"), None);
        assert_eq!(names.resolve("empty_key"), None, "no text, no name");
    }

    #[test]
    fn a_title_of_the_game_loses_the_additions_of_this_program() {
        assert_eq!(from_game("Haul the Cargo <EM4>[+150 XP]</EM4>"), "Haul the Cargo");
        assert_eq!(from_game("Hunt <EM4>[BP +500 XP]</EM4>"), "Hunt");
        assert_eq!(from_game("Hunt <EM4>[BP]</EM4> <EM4>(+200/400 Ruf)</EM4>"), "Hunt");
        assert_eq!(from_game("Morozov [Mk2]"), "Morozov [Mk2]");
    }

    #[test]
    fn the_stored_names_are_read_by_key_without_case_and_empty_ones_are_none() {
        let mut stored = Map::new();
        jsonio::map_set(&mut stored, "item_Name_X_01,P", Value::Str(" Morozov ".into()));
        jsonio::map_set(&mut stored, "item_Name_empty", Value::Str("  ".into()));
        let names = Names::from_stored(&stored);
        assert_eq!(names.resolve("ITEM_name_x_01"), Some("Morozov"));
        assert_eq!(names.resolve("item_Name_empty"), None);
    }

    #[test]
    fn the_ini_texts_lose_the_star_and_the_tags() {
        assert_eq!(clean("*<EM4>Arrowhead</EM4> LR-3 "), "Arrowhead LR-3");
        assert_eq!(clean("Plain"), "Plain");
    }

    #[test]
    fn only_a_name_without_blank_and_with_underscore_of_an_own_area_is_a_raw_key() {
        assert!(is_raw("werte.items", "item_Name_x_01"));
        assert!(!is_raw("werte.items", "Morozov-SH First Legion"));
        assert!(!is_raw("werte.items", "Aurora"));
        assert!(!is_raw("weapons", "C788_Cannon"), "an area of erkul keeps its class names");
        assert!(!is_raw("schiffe.schiffe", "DRAK_Cutter"), "a class name is no text key");
    }
}
