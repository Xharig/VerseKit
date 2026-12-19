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

//! Which contracts of a mission log get a countdown, and how long, from the files given:
//! `cooldowns_mess <auftragsruf.json> <auftragslog.json> <global.ini>...`. Reads only.

use std::collections::BTreeMap;
use std::path::PathBuf;

use versekit_core::contract_cooldowns::{self, Cooldowns};
use versekit_core::jsonio::{self, Value};
use versekit_core::mission_log::{self, Mission};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [table, log, inis @ ..] = args.as_slice() else {
        eprintln!("usage: cooldowns_mess <auftragsruf.json> <auftragslog.json> <global.ini>...");
        std::process::exit(2);
    };
    let inis: Vec<PathBuf> = inis.iter().map(PathBuf::from).collect();
    let table = jsonio::read_json(table).expect("table");
    let log = jsonio::read_json(log).expect("log");
    let Some(Value::Array(entries)) = log.get("auftraege") else { panic!("no missions") };
    let missions: Vec<Mission> = entries.iter().filter_map(Value::as_object).map(Mission::of).collect();

    let started = std::time::Instant::now();
    let cooldowns = Cooldowns::of(&table, &inis);
    println!(
        "built in {:.1} s, longest wait {} min",
        started.elapsed().as_secs_f64(),
        cooldowns.longest_seconds() / 60
    );

    let mut by_state: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut titles: BTreeMap<String, (String, i64, i64, bool)> = BTreeMap::new();
    for mission in &missions {
        let counted = by_state.entry(mission.state.as_str()).or_default();
        counted.0 += 1;
        if let Some(available) = cooldowns.available_at(mission) {
            counted.1 += 1;
            let c = available.cooldown;
            titles.insert(mission_log::clean(&mission.name), (mission.state.clone(), c.least, c.most, c.approx));
            let _ = contract_cooldowns::label(c.seconds(), c.approx);
        }
    }
    let mut missing: BTreeMap<&str, usize> = BTreeMap::new();
    for mission in missions.iter().filter(|m| m.state == mission_log::COMPLETED) {
        if cooldowns.available_at(mission).is_none() {
            *missing.entry(mission.name.as_str()).or_default() += 1;
        }
    }
    let mut missing: Vec<_> = missing.into_iter().collect();
    missing.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    for (name, n) in missing.iter().take(25) {
        println!("NO COUNTDOWN x{n}: {name}");
    }
    for (state, (all, with)) in &by_state {
        println!("{state}: {all} contracts, {with} with a countdown");
    }
    for (title, (state, least, most, approx)) in &titles {
        println!("{title} [{state}]: {least}..{most} min approx={approx}");
    }
}
