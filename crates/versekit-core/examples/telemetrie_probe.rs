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

//! Reads the game telemetry on this computer for a few seconds and prints every value of the catalog that came, then
//! every field `telemetry.proto` does not name ("Unbekannte Felder"): its path of field numbers and its last value.
//! ⚠ An unknown field may hold a name or a place: read the output before passing it on.
//!
//! `cargo run -p versekit-core --example telemetrie_probe [seconds]`

use std::time::{Duration, Instant};

use versekit_core::paths::{Host, Paths};
use versekit_core::telemetry::{Reader, catalog, passphrase};

fn main() {
    let seconds: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    let reader = Reader::start(
        || passphrase::Offer { passphrase: passphrase::read(&Paths::new(Host::current()), None), ..Default::default() },
        || true,
        || {},
    );
    reader.collect_unknown();
    std::thread::sleep(Duration::from_secs(seconds));
    let (state, link) = reader.snapshot();
    let now = Instant::now();
    println!("link: {link:?}, messages: {}", state.messages());
    let mut shown = 0;
    for entry in catalog::CATALOG {
        if let Some(reading) = state.read(entry, now) {
            println!("{:<32} {}", entry.key, catalog::shown(entry, &reading));
            shown += 1;
        }
    }
    println!("{shown} of {} values came", catalog::CATALOG.len());
    let unknown = state.unknown();
    println!("\n== Unbekannte Felder ({}) ==", unknown.len());
    for (path, value) in unknown {
        println!("{path:<20} {value}");
    }
}
