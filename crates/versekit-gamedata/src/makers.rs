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

//! The one maker of an item that every display names: the list of the blueprints, the crafting page with its table
//! of values, and the shops.

use versekit_core::text::py_strip;

use crate::list::similarity;

/// The name of a maker's record: its English name (`name`), else its record name (`class_name`).
pub fn record_name(name: Option<&str>, class_name: &str) -> String {
    let name = py_strip(name.unwrap_or_default());
    if name.is_empty() { class_name } else { name }.to_string()
}

/// What a description states where its maker is not filled in.
const PLACEHOLDERS: [&str; 2] = ["placeholder", "unknown"];

/// The maker the player reads in the description of the item (`Manufacturer: …`, `described`); the one of its record
/// (`record`) where the description names none, has a placeholder or only spells the same maker differently.
pub fn shown(record: Option<&str>, described: Option<&str>) -> Option<String> {
    let clean = |name: Option<&str>| name.map(|name| py_strip(name).to_string()).filter(|name| !name.is_empty());
    let described = clean(described).filter(|name| !PLACEHOLDERS.contains(&name.to_lowercase().as_str()));
    match (clean(record), described) {
        (Some(record), Some(described)) if same(&record, &described) => Some(record),
        (record, described) => described.or(record),
    }
}

/// Only the ASCII letters and digits of a manufacturer name, lower case,
/// `&` read as `and`.
fn maker_key(name: &str) -> String {
    name.to_lowercase().replace('&', "and").chars().filter(char::is_ascii_alphanumeric).collect()
}

/// Whether two manufacturer names mean the same one, like 4.12
/// `same_maker`: equal or one inside the other, a short form made of the
/// initials, or spelled nearly alike.
fn same(a: &str, b: &str) -> bool {
    let (ka, kb) = (maker_key(a), maker_key(b));
    if ka.is_empty() || kb.is_empty() {
        return false;
    }
    if ka == kb || ka.contains(&kb) || kb.contains(&ka) {
        return true;
    }
    for (short, long) in [(a, b), (b, a)] {
        let initials: String = long
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter_map(|word| word.chars().next())
            .collect::<String>()
            .to_ascii_lowercase();
        let short = maker_key(short);
        if initials.len() >= 2 && short.len() >= 2 && short.starts_with(&initials) {
            return true;
        }
    }
    similarity(ka.as_bytes(), kb.as_bytes()) >= 0.85
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_description_counts_unless_it_only_spells_the_same_maker_differently() {
        let shown = |record, described| shown(record, described).unwrap_or_default();
        assert_eq!(shown(Some("Origin Jumpworks"), Some("Basilisk")), "Basilisk", "another maker");
        assert_eq!(shown(None, Some("Wen/Cassel ")), "Wen/Cassel", "no record");
        assert_eq!(shown(Some(" "), Some("Wen/Cassel")), "Wen/Cassel", "a record without a name");
        assert_eq!(shown(Some("Caldera "), None), "Caldera", "no description");
        assert_eq!(shown(Some("Roberts Space Industries"), Some("RSI")), "Roberts Space Industries", "initials");
        assert_eq!(shown(Some("Lightning Power Ltd."), Some("Lighting Power Ltd.")), "Lightning Power Ltd.");
        assert_eq!(shown(Some("Grey's Market"), Some("Unknown")), "Grey's Market", "a placeholder");
        assert_eq!(shown(None, Some("PLACEHOLDER")), "");
        assert_eq!(shown(None, None), "");
        assert_eq!(record_name(Some(" "), "LBCO"), "LBCO");
        assert_eq!(record_name(Some("Caldera "), "CLDA"), "Caldera");
    }
}
