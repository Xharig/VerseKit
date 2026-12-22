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

//! Reads the game telemetry on this computer and prints, once a second, every value of the catalog that changed,
//! with the local time: `telemetrie_mitschnitt [minutes]`. Values that come or go are printed too.

use std::collections::BTreeMap;
use std::io::Write;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use versekit_core::paths::{Host, Paths};
use versekit_core::telemetry::{Reader, catalog, passphrase};

fn clock() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let day = secs % 86_400;
    format!("{:02}:{:02}:{:02}Z", day / 3600, day % 3600 / 60, day % 60)
}

fn main() {
    let minutes: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(20);
    let reader = Reader::start(
        || passphrase::Offer { passphrase: passphrase::read(&Paths::new(Host::current()), None), ..Default::default() },
        || true,
        || {},
    );
    let end = Instant::now() + Duration::from_secs(minutes * 60);
    let mut last: BTreeMap<&str, String> = BTreeMap::new();
    let mut out = std::io::stdout();
    while Instant::now() < end {
        std::thread::sleep(Duration::from_secs(1));
        let (state, link) = reader.snapshot();
        let now = Instant::now();
        let mut now_values: BTreeMap<&str, String> = BTreeMap::new();
        for entry in catalog::CATALOG {
            if let Some(reading) = state.read(entry, now) {
                now_values.insert(entry.key, catalog::shown(entry, &reading));
            }
        }
        let mut lines = Vec::new();
        for (key, value) in &now_values {
            if last.get(key) != Some(value) {
                lines.push(format!("{key}={value}"));
            }
        }
        for key in last.keys() {
            if !now_values.contains_key(key) {
                lines.push(format!("{key}=(weg)"));
            }
        }
        if !lines.is_empty() {
            let _ = writeln!(out, "{} [{link:?}, {} msgs] {}", clock(), state.messages(), lines.join(" | "));
            let _ = out.flush();
        }
        last = now_values;
    }
}
