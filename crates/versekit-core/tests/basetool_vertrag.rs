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

mod contract;

use contract::{Contract, entries, file_name, pointed, read, root};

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
