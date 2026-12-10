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

//! The copy of the exchange contract (`tools/basetool-vertrag/`) checked without the net: every example under
//! `valid/` fits its schema and every one under `invalid/` does not.
//!
//! The check knows the keywords of JSON Schema 2020-12 that the contract uses and fails on any other, so a new
//! contract cannot pass unread. `format` is checked for `uuid`, `date` and `date-time` only.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use versekit_core::jsonio::{self, Value};

/// Keywords that only describe.
const NOTES: [&str; 9] =
    ["$schema", "$id", "$defs", "$comment", "title", "description", "default", "readOnly", "examples"];

struct Contract {
    schemas: BTreeMap<String, Value>,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/basetool-vertrag/v1")
}

fn read(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    jsonio::loads(&text).unwrap_or_else(|e| panic!("{}: {e:?}", path.display()))
}

fn entries(path: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> =
        std::fs::read_dir(path).map(|dir| dir.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    found.sort();
    found
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// The part a JSON pointer names.
fn pointed<'a>(schema: &'a Value, pointer: &str) -> &'a Value {
    pointer
        .split('/')
        .filter(|part| !part.is_empty())
        .fold(schema, |at, part| at.get(part).unwrap_or_else(|| panic!("no part {pointer}")))
}

fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Int(text) => text.parse().ok(),
        Value::Float(x) => Some(*x),
        _ => None,
    }
}

fn is_type(value: &Value, wanted: &str) -> bool {
    match wanted {
        "null" => matches!(value, Value::Null),
        "boolean" => matches!(value, Value::Bool(_)),
        "integer" => matches!(value, Value::Int(_)) || matches!(value, Value::Float(x) if x.fract() == 0.0),
        "number" => number(value).is_some(),
        "string" => matches!(value, Value::Str(_)),
        "array" => matches!(value, Value::Array(_)),
        "object" => matches!(value, Value::Object(_)),
        other => panic!("unknown type {other}"),
    }
}

/// JSON equality: numbers by their value, objects without regard to the order of the keys.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, v)| b.iter().any(|(l, w)| k == l && same(v, w)))
        }
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(v, w)| same(v, w)),
        _ => match (number(a), number(b)) {
            (Some(x), Some(y)) => x == y,
            _ => a == b,
        },
    }
}

fn has_format(text: &str, format: &str) -> bool {
    let pattern = match format {
        "uuid" => r"^[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}$",
        "date" => r"^\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])$",
        "date-time" => {
            r"^\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])[Tt]([01]\d|2[0-3]):[0-5]\d:([0-5]\d|60)(\.\d+)?([Zz]|[+-]\d\d:\d\d)$"
        }
        "uri" | "uri-reference" => return true,
        other => panic!("unknown format {other}"),
    };
    regex::Regex::new(pattern).expect("pattern").is_match(text)
}

impl Contract {
    fn load() -> Contract {
        let schemas = entries(&root().join("schemas")).iter().map(|p| (file_name(p), read(p))).collect();
        Contract { schemas }
    }

    /// Where `value` breaks `schema` (a part of the file `file`), or nothing.
    fn check(&self, file: &str, schema: &Value, value: &Value, at: &str) -> Option<String> {
        let keywords = match schema {
            Value::Bool(allowed) => return (!allowed).then(|| format!("{at}: nothing allowed")),
            Value::Object(keywords) => keywords,
            other => panic!("{file}: no schema: {other:?}"),
        };
        let broken = |what: &str| Some(format!("{at}: {what}"));
        let mut known: BTreeSet<&str> = NOTES.into_iter().collect();
        // Read together with another keyword.
        known.extend(["then", "else"]);
        for (keyword, rule) in keywords {
            let found = match keyword.as_str() {
                "$ref" => {
                    let target = rule.as_str().expect("$ref");
                    let (name, pointer) = target.split_once('#').unwrap_or((target, ""));
                    let name = if name.is_empty() { file } else { name };
                    let whole = self.schemas.get(name).unwrap_or_else(|| panic!("{file}: no schema {name}"));
                    self.check(name, pointed(whole, pointer), value, at)
                }
                "type" => {
                    let fits = match rule {
                        Value::Array(types) => types.iter().any(|t| is_type(value, t.as_str().expect("type"))),
                        other => is_type(value, other.as_str().expect("type")),
                    };
                    (!fits).then(|| format!("{at}: not of type {rule:?}"))
                }
                "const" => (!same(rule, value)).then(|| format!("{at}: not {rule:?}")),
                "enum" => match rule {
                    Value::Array(all) if all.iter().any(|one| same(one, value)) => None,
                    _ => broken("not in the enum"),
                },
                "required" => match (rule, value) {
                    (Value::Array(names), Value::Object(_)) => names
                        .iter()
                        .map(|n| n.as_str().expect("required"))
                        .find(|n| value.get(n).is_none())
                        .map(|n| format!("{at}: {n} is missing")),
                    _ => None,
                },
                "dependentRequired" => match (rule, value) {
                    (Value::Object(rules), Value::Object(_)) => rules
                        .iter()
                        .filter(|(name, _)| value.get(name).is_some())
                        .find_map(|(name, needed)| {
                            let Value::Array(needed) = needed else { panic!("{file}: dependentRequired") };
                            let missing = needed
                                .iter()
                                .map(|n| n.as_str().expect("dependentRequired"))
                                .find(|n| value.get(n).is_none())?;
                            Some(format!("{at}: {name} needs {missing}"))
                        }),
                    _ => None,
                },
                "properties" => match (rule, value) {
                    (Value::Object(properties), Value::Object(_)) => properties.iter().find_map(|(name, part)| {
                        let there = value.get(name)?;
                        self.check(file, part, there, &format!("{at}/{name}"))
                    }),
                    _ => None,
                },
                "additionalProperties" => match value {
                    Value::Object(map) => {
                        let named = schema.get("properties");
                        map.iter()
                            .filter(|(name, _)| named.and_then(|p| p.get(name)).is_none())
                            .find_map(|(name, there)| self.check(file, rule, there, &format!("{at}/{name}")))
                    }
                    _ => None,
                },
                "propertyNames" => match value {
                    Value::Object(map) => {
                        map.iter().find_map(|(name, _)| self.check(file, rule, &Value::str(name), at))
                    }
                    _ => None,
                },
                "maxProperties" => match value {
                    Value::Object(map) if map.len() as f64 > number(rule).expect("number") => broken("too many keys"),
                    _ => None,
                },
                "minProperties" => match value {
                    Value::Object(map) if (map.len() as f64) < number(rule).expect("number") => broken("too few keys"),
                    _ => None,
                },
                "items" => match value {
                    Value::Array(items) => {
                        items.iter().enumerate().find_map(|(i, item)| self.check(file, rule, item, &format!("{at}/{i}")))
                    }
                    _ => None,
                },
                "minItems" => match value {
                    Value::Array(items) if (items.len() as f64) < number(rule).expect("number") => broken("too short"),
                    _ => None,
                },
                "maxItems" => match value {
                    Value::Array(items) if items.len() as f64 > number(rule).expect("number") => broken("too long"),
                    _ => None,
                },
                "uniqueItems" => match value {
                    Value::Array(items)
                        if *rule == Value::Bool(true)
                            && items.iter().enumerate().any(|(i, a)| items[..i].iter().any(|b| same(a, b))) =>
                    {
                        broken("an item twice")
                    }
                    _ => None,
                },
                "minLength" => match value {
                    Value::Str(s) if (s.chars().count() as f64) < number(rule).expect("number") => broken("too short"),
                    _ => None,
                },
                "maxLength" => match value {
                    Value::Str(s) if s.chars().count() as f64 > number(rule).expect("number") => broken("too long"),
                    _ => None,
                },
                "pattern" => match value {
                    Value::Str(s) => {
                        let pattern = regex::Regex::new(rule.as_str().expect("pattern")).expect("pattern");
                        (!pattern.is_match(s)).then(|| format!("{at}: does not match {rule:?}"))
                    }
                    _ => None,
                },
                "format" => match value {
                    Value::Str(s) if !has_format(s, rule.as_str().expect("format")) => broken("wrong format"),
                    _ => None,
                },
                "minimum" => match number(value) {
                    Some(x) if x < number(rule).expect("number") => broken("below the minimum"),
                    _ => None,
                },
                "maximum" => match number(value) {
                    Some(x) if x > number(rule).expect("number") => broken("above the maximum"),
                    _ => None,
                },
                "exclusiveMinimum" => match number(value) {
                    Some(x) if x <= number(rule).expect("number") => broken("not above the minimum"),
                    _ => None,
                },
                "allOf" | "anyOf" | "oneOf" => {
                    let Value::Array(parts) = rule else { panic!("{file}: {keyword} without a list") };
                    let results: Vec<Option<String>> =
                        parts.iter().map(|part| self.check(file, part, value, at)).collect();
                    let fitting = results.iter().filter(|r| r.is_none()).count();
                    match keyword.as_str() {
                        "allOf" => results.into_iter().flatten().next(),
                        "anyOf" if fitting == 0 => broken("fits none of anyOf"),
                        "oneOf" if fitting != 1 => Some(format!("{at}: fits {fitting} of oneOf")),
                        _ => None,
                    }
                }
                "not" => self.check(file, rule, value, at).is_none().then(|| format!("{at}: fits what it must not")),
                "if" => {
                    let branch = if self.check(file, rule, value, at).is_none() { "then" } else { "else" };
                    schema.get(branch).and_then(|part| self.check(file, part, value, at))
                }
                note if known.contains(note) => None,
                other => panic!("{file}: the check does not know the keyword {other}"),
            };
            if found.is_some() {
                return found;
            }
        }
        None
    }
}

/// A folder `<format>` means `<format>.schema.json`, a folder `<format>--<part>` its `$defs/<part>`.
#[test]
fn every_example_of_the_contract_is_judged_as_its_folder_says() {
    let contract = Contract::load();
    let mut wrong: Vec<String> = Vec::new();
    let (mut valid, mut invalid) = (0, 0);
    for folder in entries(&root().join("beispiele")) {
        let name = file_name(&folder);
        let (format, part) = name.split_once("--").unwrap_or((name.as_str(), ""));
        let file = format!("{format}.schema.json");
        let whole = contract.schemas.get(&file).unwrap_or_else(|| panic!("no schema for {name}"));
        let schema = if part.is_empty() { whole } else { pointed(whole, &format!("$defs/{part}")) };
        for expected in ["valid", "invalid"] {
            for example in entries(&folder.join(expected)) {
                let found = contract.check(&file, schema, &read(&example), "");
                let label = format!("{name}/{expected}/{}", file_name(&example));
                match (expected, found) {
                    ("valid", Some(why)) => wrong.push(format!("{label} refused: {why}")),
                    ("invalid", None) => wrong.push(format!("{label} accepted")),
                    ("valid", None) => valid += 1,
                    _ => invalid += 1,
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
    println!("{valid} valid, {invalid} invalid");
    assert!(valid > 50 && invalid > 50, "the examples are there: {valid} valid, {invalid} invalid");
}
