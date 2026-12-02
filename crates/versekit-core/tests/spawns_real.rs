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

//! The ships brought out at a fleet terminal in real logs, with the class each one is read with: to hold a change of
//! the balance against them. Reads only.
//!
//! Run with `VERSEKIT_LOGS=<log>|<log>… cargo test -p versekit-core --test spawns_real -- --ignored --nocapture`.

use versekit_core::telemetry_book::spawns::Reader;

#[test]
#[ignore = "reads real logs"]
fn the_ships_brought_out_in_real_logs_are_listed_with_their_class() {
    let Ok(list) = std::env::var("VERSEKIT_LOGS") else { return };
    let mut all = 0;
    let mut named = 0;
    for file in list.split('|').filter(|f| !f.is_empty()) {
        let mut reader = Reader::default();
        versekit_core::logread::read_all(file, |bytes| reader.feed(&versekit_core::text::decode_replace(bytes)))
            .expect("the log");
        for spawn in reader.done() {
            all += 1;
            named += usize::from(spawn.class.is_some());
            println!("{} {}", spawn.at, spawn.class.as_deref().unwrap_or("-"));
        }
    }
    println!("{all} ships brought out, {named} with a class");
    assert!(all == 0 || named > 0, "a class is found for the ships brought out");
}
