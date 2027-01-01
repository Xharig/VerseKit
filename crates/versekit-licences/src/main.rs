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

//! `versekit-licences <folder>` writes the list into the folder (created if need be). Ends with 1, and writes
//! nothing, if the list has gaps.

use std::path::PathBuf;
use std::process::ExitCode;

use versekit_licences::{FILE, LIBRARIES, PROBLEMS, TARGET, TEXT};

fn main() -> ExitCode {
    let Some(folder) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: versekit-licences <folder>");
        return ExitCode::FAILURE;
    };
    if !PROBLEMS.is_empty() {
        eprintln!("the list has gaps:\n{}", PROBLEMS.join("\n"));
        return ExitCode::FAILURE;
    }
    let file = folder.join(FILE);
    match std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&file, TEXT)) {
        Ok(()) => {
            println!("{}: {LIBRARIES} libraries for {TARGET}", file.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}: {error}", file.display());
            ExitCode::FAILURE
        }
    }
}
