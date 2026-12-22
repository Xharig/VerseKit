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

//! The profiles of edition 5 as the tests of that edition saw them, kept as files in
//! `streamdeck-plugin/profiles-ausgabe5`. The tests that hold the old layout read these; the new layout has tests of
//! its own.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The file of a profile as a test reads it: the name and the path.
pub(super) struct ProfileFile {
    name: OsString,
    path: PathBuf,
}

impl ProfileFile {
    pub(super) fn file_name(&self) -> OsString {
        self.name.clone()
    }

    pub(super) fn path(&self) -> PathBuf {
        self.path.clone()
    }
}

/// The folder of the profiles of edition 5, beside the folder of the shipped ones.
fn frozen_folder(folder: &Path) -> PathBuf {
    folder.join("../profiles-ausgabe5")
}

/// The profiles as edition 5 shipped them.
pub(super) fn old_profiles(folder: &Path) -> Vec<ProfileFile> {
    std::fs::read_dir(frozen_folder(folder))
        .expect("frozen profiles")
        .flatten()
        .map(|e| ProfileFile { name: e.file_name(), path: e.path() })
        .collect()
}

/// The path of a profile file as edition 5 shipped it.
pub(super) fn old_profile_path(folder: &Path, file: &str) -> PathBuf {
    frozen_folder(folder).join(file)
}
