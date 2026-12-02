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

//! The readings that save memory or a second reading give what the plain ones give: the slots read with the
//! DataForge bytes let go early (the ships, the parts and the mining equipment, every field of them), and the values
//! read with their DataForge kept for the readings after them.
//!
//! Run with `VERSEKIT_P4K=<Data.p4k> cargo test -p versekit-gamedata --release --test slots_memory_real -- --ignored`.

use versekit_core::jsonio::dumps;
use versekit_gamedata::{GameData, Language};

fn game() -> GameData {
    let path = std::env::var("VERSEKIT_P4K")
        .expect("VERSEKIT_P4K names no Data.p4k: this check reads the game data and proves nothing without them");
    GameData::open_file(&path).expect("a readable Data.p4k")
}

#[test]
#[ignore = "reads the Data.p4k of the installed game"]
fn the_values_read_with_their_dataforge_are_the_values_and_the_dataforge() {
    let game = game();
    let texts = game.localization(Language::English).expect("the texts");
    let (values, forge) = game.values_and_dataforge(&texts).expect("values and DataForge");
    assert!(values == game.values(&texts).expect("the values"), "the values differ");
    assert!(forge == game.dataforge_bytes().expect("the DataForge"), "the DataForge differs");
    assert!(!values.items.is_empty() && !values.recipes.is_empty() && forge.len() > 1 << 20);
}

#[test]
#[ignore = "reads the Data.p4k of the installed game"]
fn the_slots_with_the_bytes_let_go_early_are_the_same_files() {
    let game = game();
    let forge = game.dataforge_bytes().expect("the DataForge");
    let kept = game.slots_and_mining_with(&forge).expect("the slots with the bytes kept");
    let early = game.slots_and_mining_from(forge).expect("the slots with the bytes let go");
    for (name, a, b) in [("ships", &kept.0, &early.0), ("parts", &kept.1, &early.1), ("mining", &kept.2, &early.2)] {
        let (a, b) = (dumps(a, None, true), dumps(b, None, true));
        assert!(a.len() > 1000, "{name}: {} bytes only", a.len());
        assert!(a == b, "{name} differs");
    }
    let (ships, _) = game.ship_slots().expect("the ships");
    assert!(dumps(&ships, None, true) == dumps(&kept.0, None, true), "ship_slots differs");
}
