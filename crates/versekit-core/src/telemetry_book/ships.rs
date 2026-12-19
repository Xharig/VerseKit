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

//! Which ship of the hangar a class name of the game stands for.
//!
//! The telemetry names the ship by its class (`ANVL_Lightning_F8C`), the hangar by its name (`F8C Lightning`).
//! They are the same ship when, after the maker code in front of the class, both consist of the same words in any
//! order. Nothing else is taken for a match: a name that differs in a word (`F7C-M Super Hornet Mk II` against
//! `ANVL_Hornet_F7CM_Mk2`) has no match, and a ship without a match is shown by the name of its class.

/// The words of a ship name or of a class without its maker code, for comparing: lower case, the dashes and dots
/// inside a word dropped, `Mk2` and `Mk II` both as `mk` and `2`, sorted.
fn sorted_words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for raw in text.split(|c: char| c.is_whitespace() || c == '_') {
        let word: String = raw.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect();
        if word.is_empty() {
            continue;
        }
        if let Some(number) = word.strip_prefix("mk").filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        {
            words.push("mk".to_string());
            words.push(number.to_string());
            continue;
        }
        let after_mk = words.last().is_some_and(|w| w == "mk");
        let roman = match word.as_str() {
            "ii" if after_mk => Some("2"),
            "iii" if after_mk => Some("3"),
            "iv" if after_mk => Some("4"),
            _ => None,
        };
        words.push(roman.map_or(word, str::to_string));
    }
    words.sort();
    words
}

/// The words of a class name: the maker code in front is left out. A class of one word has no maker code.
fn class_words(class: &str) -> Vec<String> {
    match class.split_once('_') {
        Some((_, rest)) => sorted_words(rest),
        None => sorted_words(class),
    }
}

/// Whether the ship of the hangar called `name` is the ship of the class `class`.
pub fn is_same(class: &str, name: &str) -> bool {
    let wanted = sorted_words(name);
    !wanted.is_empty() && class_words(class) == wanted
}

/// The classes among `classes` that are the ship called `name`.
pub fn classes_of<'a>(name: &str, classes: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    classes.into_iter().filter(|class| is_same(class, name)).collect()
}
