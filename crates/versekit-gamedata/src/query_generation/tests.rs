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

use super::{Generation, LOADOUT_WINDOW, LOADOUT_WORKERS, Wanted};

#[test]
fn the_loadouts_are_read_as_the_measurements_of_p4kx_suggest() {
    assert_eq!(LOADOUT_WINDOW, 32);
    assert_eq!(LOADOUT_WORKERS, 8);
}

#[test]
fn records_that_could_not_be_read_reach_the_error_log() {
    let logged = |unreadable_loadouts, unreadable_items| {
        let coverage = super::Coverage { unreadable_loadouts, unreadable_items, ..super::Coverage::default() };
        let ((), caught) = versekit_core::errors::captured(|| super::report_unreadable(&coverage));
        caught.into_iter().map(|line| line.text).collect::<Vec<_>>()
    };
    assert!(logged(0, 0).is_empty());
    assert_eq!(logged(2, 0), ["unreadable records: 2 in the loadouts, 0 in the items"]);
    assert_eq!(logged(0, 1), ["unreadable records: 0 in the loadouts, 1 in the items"]);
}

#[test]
fn the_wanted_parts_are_named() {
    assert_eq!(Wanted::ALL, Wanted { contracts: true, slots: true });
    assert_eq!(Wanted::CONTRACTS, Wanted { contracts: true, slots: false });
    assert_eq!(Wanted::SLOTS, Wanted { contracts: false, slots: true });
}

#[test]
fn the_slots_of_a_generation_are_taken_once() {
    let generation =
        Generation { slots: std::sync::Mutex::new(Some(serde_json::json!({"ships": []}))), ..Generation::default() };
    assert_eq!(generation.take_slots(), Some(serde_json::json!({"ships": []})));
    assert_eq!(generation.take_slots(), None);
}
