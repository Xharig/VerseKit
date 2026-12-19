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

//! The twelve pictures of the scanner of Star Citizen 5.0 (`tests/data/signatur-sc50-hud.HERKUNFT.txt`): the box
//! with the location symbol, the number with the thousands comma, 1,782 to 2,105. Nothing was read in the game
//! (value none), though the digits are clear: the new rocks of 5.0 state a second, smaller signature for a raw
//! material, which was not among the possible values, and a reading counts only where it hits a possible value.

use super::*;
use crate::mining_data::MiningData;

/// The raw materials with the signature of their older rock, as the mining data state them.
const ELEMENTS: &str = r#"{"format": 1, "elemente": {
    "a": {"name": "Gold (Ore)", "scanSignature": 3585, "rarity": "rare"},
    "b": {"name": "Bexalite (Raw)", "scanSignature": 3600, "rarity": "rare"},
    "c": {"name": "Hephaestanite (Raw)", "scanSignature": 4180, "rarity": "common"},
    "d": {"name": "Tin (Ore)", "scanSignature": 4195, "rarity": "common"},
    "e": {"name": "Quartz (Raw)", "scanSignature": 4210, "rarity": "common"},
    "f": {"name": "Copper (Ore)", "scanSignature": 4240, "rarity": "common"}}}"#;

/// The rocks of the game data that the pictures and their neighbours need: class, raw material, signature of one.
/// The older rocks and the new ones of 5.0 (`_v5`).
const ROCKS: &str = r#"{"format": 1, "steine": [
    {"klasse": "MineableRock_SurfaceRare_Gold", "name": "Gold (Ore)", "signatur": 3585.0},
    {"klasse": "MineableRock_SurfaceRare_Gold_v5", "name": "Gold (Ore)", "signatur": 1782.0},
    {"klasse": "MineableRock_SurfaceRare_Bexalite", "name": "Bexalite (Raw)", "signatur": 3600.0},
    {"klasse": "MineableRock_SurfaceRare_Bexalite_v5", "name": "Bexalite (Raw)", "signatur": 1800.0},
    {"klasse": "MineableRock_SurfaceCommon_Hephaestanite", "name": "Hephaestanite (R)", "signatur": 4180.0},
    {"klasse": "MineableRock_SurfaceCommon_Hephaestanite_v5", "name": "Hephaestanite (R)", "signatur": 2090.0},
    {"klasse": "MineableRock_SurfaceCommon_Tin", "name": "Tin (Ore)", "signatur": 4195.0},
    {"klasse": "MineableRock_SurfaceCommon_Tin_v5", "name": "Tin (Ore)", "signatur": 2098.0},
    {"klasse": "MineableRock_SurfaceCommon_Quartz", "name": "Quartz (Raw)", "signatur": 4210.0},
    {"klasse": "MineableRock_SurfaceCommon_Quartz_v5", "name": "Quartz (Raw)", "signatur": 2105.0},
    {"klasse": "MineableRock_SurfaceCommon_Copper", "name": "Copper (Ore)", "signatur": 4240.0},
    {"klasse": "MineableRock_SurfaceCommon_Copper_v5", "name": "Copper (Ore)", "signatur": 2120.0}]}"#;

/// The frames of the set: (the number the box shows, file name, the crops in both grey images).
fn hud_frames() -> Vec<(u64, String, Images)> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/signatur-sc50-hud");
    let mut out: Vec<(u64, String, Images)> = std::fs::read_dir(&folder)
        .expect("folder")
        .flatten()
        .map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let number = name.split('_').next().unwrap().parse().unwrap();
            let frame = crate::signature_watch::frame_of(&std::fs::read(entry.path()).unwrap()).expect("a frame");
            (number, name, frame.images)
        })
        .collect();
    out.sort_by(|a, b| a.1.cmp(&b.1));
    out
}

/// The mining data as they were before the game data were read.
fn without_rocks() -> MiningData {
    MiningData::of(&jsonio::loads(ELEMENTS).unwrap())
}

/// The same with the rocks of the game data read.
fn with_rocks() -> MiningData {
    let mut mining = without_rocks();
    mining.apply_rocks(&jsonio::loads(ROCKS).unwrap());
    mining
}

/// The twelve boxes are read as the number they show, with the possible values the program forms from the rocks
/// of the game data: each is the signature of one new rock of 5.0.
#[test]
fn the_twelve_boxes_of_5_0_are_read_when_the_new_rocks_are_among_the_values() {
    let (known, values) = (both(&shipped()), possible_values(&with_rocks()));
    for number in [1782, 1800, 2090, 2098, 2105, 2120] {
        assert!(values.contains(&number), "{number} is a possible value");
    }
    let frames = hud_frames();
    assert_eq!(frames.len(), 12);
    let wrong: Vec<String> = frames
        .iter()
        .filter_map(|(number, name, images)| {
            let found = read_variants(images, &known, &values);
            (found.reading.value != Some(*number))
                .then(|| format!("{name}: {:?} {:?}", found.reading.value, found.reading.reason))
        })
        .collect();
    assert!(wrong.is_empty(), "not read as the number the box shows: {wrong:?}");
}

/// Without the new rocks among the values (as before 5.0, and as long as they were left out) none of the twelve is
/// read right: the digits are there, no possible value is hit.
#[test]
fn without_the_new_rocks_none_of_the_twelve_boxes_is_read_right() {
    let (known, values) = (both(&shipped()), possible_values(&without_rocks()));
    let frames = hud_frames();
    let right: Vec<&str> = frames
        .iter()
        .filter(|(number, _, images)| read_variants(images, &known, &values).reading.value == Some(*number))
        .map(|(_, name, _)| name.as_str())
        .collect();
    assert!(right.is_empty(), "read right without the value among the possible ones: {right:?}");
}
