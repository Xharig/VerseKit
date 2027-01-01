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

//! The emotes the game has switched off, as the game data say it (`versekit_gamedata::emotes` keeps the file).

use std::collections::BTreeSet;

use crate::jsonio::{self, Value};
use crate::paths::Paths;

/// The file in the data folder.
pub const FILE: &str = "emotes-spieldaten.json";
/// Its field with the actions of the emotes switched off.
pub const FIELD_OFF: &str = "aus";

/// The actions of the game (`emote_bow`) whose emote is switched off; none while the game data are not read.
pub fn switched_off(paths: &Paths) -> BTreeSet<String> {
    let Ok(read) = jsonio::read_json(&paths.app_file(FILE)) else { return BTreeSet::new() };
    match read.get(FIELD_OFF) {
        Some(Value::Array(names)) => names.iter().filter_map(|n| n.as_str().map(String::from)).collect(),
        _ => BTreeSet::new(),
    }
}
