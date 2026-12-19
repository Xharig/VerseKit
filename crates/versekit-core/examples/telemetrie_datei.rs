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

//! Reads a recording of the game telemetry and prints, in the order they came, every value of the catalog that
//! changed, then every value that came at all and the fields `telemetry.proto` does not name:
//! `telemetrie_datei <file>`. A record of the file is the time (f64, seconds, little endian), the length of the
//! message (u32, little endian) and the message.
//! ⚠ The output may hold names and places: read it before passing it on.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use versekit_core::telemetry::{State, catalog};

fn main() {
    let file = std::env::args().nth(1).expect("the file of the recording");
    let bytes = std::fs::read(&file).expect("the recording");
    let mut state = State::collecting_unknown();
    let mut last: BTreeMap<&str, String> = BTreeMap::new();
    let mut came: BTreeSet<&str> = BTreeSet::new();
    let mut at = 0;
    let mut first = None;
    while at + 12 <= bytes.len() {
        let time = f64::from_le_bytes(bytes[at..at + 8].try_into().unwrap_or_default());
        let length = u32::from_le_bytes(bytes[at + 8..at + 12].try_into().unwrap_or_default()) as usize;
        at += 12;
        if at + length > bytes.len() {
            break;
        }
        let now = Instant::now();
        state.take(&bytes[at..at + length], now);
        at += length;
        let start = *first.get_or_insert(time);
        let mut lines = Vec::new();
        for entry in catalog::CATALOG {
            if let Some(reading) = state.read(entry, now) {
                let shown = catalog::shown(entry, &reading);
                came.insert(entry.key);
                if last.get(entry.key) != Some(&shown) {
                    lines.push(format!("{}={shown}", entry.key));
                    last.insert(entry.key, shown);
                }
            }
        }
        if !lines.is_empty() {
            println!("{:>7.1}s {}", time - start, lines.join(" | "));
        }
    }
    println!("\n== {} messages; {} of {} values came ==", state.messages(), came.len(), catalog::CATALOG.len());
    let missing: Vec<&str> = catalog::CATALOG.iter().map(|e| e.key).filter(|k| !came.contains(k)).collect();
    println!("never came: {}", missing.join(", "));
    let unknown = state.unknown();
    println!("\n== Unbekannte Felder ({}) ==", unknown.len());
    for (path, value) in unknown {
        println!("{path:<20} {value}");
    }
}
