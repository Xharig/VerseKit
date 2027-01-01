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

//! What the tests on real data need from outside: a file or folder named by a variable, or an installed game. A
//! test whose need is not there says so and ends without checking; a named file that cannot be read still fails it.

#![allow(dead_code)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The value of `name`, or `None` with a line saying that the test is skipped.
pub fn var(name: &str) -> Option<OsString> {
    let value = std::env::var_os(name).filter(|value| !value.is_empty());
    if value.is_none() {
        eprintln!("SKIPPED: {name} is not set");
    }
    value
}

/// The channel folder `VERSEKIT_CHANNEL_FOLDER` names, else the one of the installed game.
pub fn game_folder() -> Option<PathBuf> {
    if let Some(folder) = std::env::var_os("VERSEKIT_CHANNEL_FOLDER").filter(|value| !value.is_empty()) {
        return Some(folder.into());
    }
    let folder =
        versekit_core::paths::global().archive_file().and_then(|file| Path::new(&file).parent().map(Into::into));
    if folder.is_none() {
        eprintln!("SKIPPED: VERSEKIT_CHANNEL_FOLDER is not set and no game is installed");
    }
    folder
}

/// The `Data.p4k` of `VERSEKIT_P4K`, which may name the file or its channel folder.
pub fn archive() -> Option<PathBuf> {
    var("VERSEKIT_P4K").map(|value| archive_in(value.into()))
}

pub fn archive_in(named: PathBuf) -> PathBuf {
    if named.is_dir() { named.join("Data.p4k") } else { named }
}
