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

//! Reads the storage locations from the installed game's `Data.p4k`. Only reads.
//!
//! Run with `cargo test -p versekit-gamedata --release --test storage_places_real -- --ignored --nocapture`.

#[path = "../src/test_needs.rs"]
mod needs;

use p4kx_dataforge::DataForge;
use versekit_gamedata::{GameData, Language, storage_places};

#[test]
#[ignore = "reads the installed game"]
fn the_storage_locations_of_the_game_are_read_by_name() {
    let Some(folder) = needs::game_folder() else { return };
    let game = GameData::open(folder).unwrap();
    let bytes = game.dataforge_bytes().unwrap();
    let forge = DataForge::open(&bytes).unwrap();
    for language in [Language::English, Language::German] {
        let texts = game.localization(language).unwrap();
        let names = storage_places::extract(&forge, &texts);
        println!("{language:?}: {} places", names.len());
        for name in &names {
            println!("  {name}");
        }
        assert!(names.len() >= 100, "the lists of the game name hundreds of places");
        for wanted in ["Lorville", "Area18"] {
            assert!(names.iter().any(|name| name == wanted), "{wanted} in {language:?}");
        }
    }
}
