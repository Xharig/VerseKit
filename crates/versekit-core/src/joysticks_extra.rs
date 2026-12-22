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

//! The attributes a binding line carries besides its input (`activationMode="press"`, `multiTap="2"`): they are part
//! of the binding and must survive every writing that keeps or puts back the line.

use crate::joysticks_write::{Edit, apply, escape, is_element, parse};
use std::collections::BTreeMap;

/// The attributes of one line (`js1_button5`) of an action, without its input: (name, value).
pub type Attrs = Vec<(String, String)>;

fn key(action: &str, line: &str) -> (String, String) {
    (action.to_string(), line.trim().to_ascii_lowercase())
}

/// The attributes besides the input of every line that has any, by action and line.
pub fn of_text(text: &str) -> BTreeMap<(String, String), Attrs> {
    let mut out = BTreeMap::new();
    let Some(document) = parse(text) else { return out };
    for action in document.descendants().filter(|n| is_element(*n, "action")) {
        let name = action.attribute("name").unwrap_or("");
        for rebind in action.children().filter(|n| is_element(*n, "rebind")) {
            let attrs: Attrs = rebind
                .attributes()
                .filter(|a| a.name() != "input")
                .map(|a| (a.name().to_string(), a.value().to_string()))
                .collect();
            if !attrs.is_empty()
                && let Some(input) = rebind.attribute("input")
            {
                out.insert(key(name, input), attrs);
            }
        }
    }
    out
}

/// The attributes as they are written after the input (` activationMode="press"`).
fn written(attrs: &[(String, String)]) -> String {
    attrs.iter().map(|(name, value)| format!(" {name}=\"{}\"", escape(value))).collect()
}

/// The text with the attributes of `wanted` (by action and line) set on the lines that lack them; what a line holds
/// already stays. Where `section` is not empty only that `actionmap` is looked at.
pub fn put_map(text: &str, section: &str, wanted: &BTreeMap<(String, String), Attrs>) -> String {
    if wanted.is_empty() {
        return text.to_string();
    }
    let Some(document) = parse(text) else { return text.to_string() };
    let mut edits = Vec::new();
    for group in document.descendants().filter(|n| is_element(*n, "actionmap")) {
        if !section.is_empty() && group.attribute("name").unwrap_or("") != section {
            continue;
        }
        for action in group.children().filter(|n| is_element(*n, "action")) {
            let name = action.attribute("name").unwrap_or("");
            for rebind in action.children().filter(|n| is_element(*n, "rebind")) {
                let Some(input) = rebind.attribute_node("input") else { continue };
                let Some(attrs) = wanted.get(&key(name, input.value())) else { continue };
                let missing: Attrs =
                    attrs.iter().filter(|(n, _)| rebind.attribute(n.as_str()).is_none()).cloned().collect();
                if !missing.is_empty() {
                    let at = input.range().end;
                    edits.push(Edit { range: at..at, with: written(&missing) });
                }
            }
        }
    }
    apply(text, edits)
}

/// The text with `attrs` set on the line `line` (`js1_button5`) of `action` in `section`.
pub fn put_text(text: &str, action: &str, section: &str, line: &str, attrs: &[(String, String)]) -> String {
    let mut wanted = BTreeMap::new();
    if !attrs.is_empty() {
        wanted.insert(key(action, line), attrs.to_vec());
    }
    put_map(text, section, &wanted)
}

/// `new` with the attributes the lines had in `old` that are still there: a writing that moves or rewrites a line
/// must not lose what the player set on it.
pub fn keep(old: &str, new: &str) -> String {
    put_map(new, "", &of_text(old))
}

#[cfg(test)]
mod tests;
