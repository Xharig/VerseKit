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

//! Writes the list of the libraries with their licence texts (`src/collect.rs`) for the target of the build into
//! `OUT_DIR`. What is missing does not end the build: it is a warning, stands in `PROBLEMS`, and turns the test and
//! the writing of the shipped file red.

use std::path::{Path, PathBuf};
use std::{env, fs};

#[path = "src/collect.rs"]
mod collect;

fn main() {
    let variable = |name: &str| env::var(name).unwrap_or_default();
    let manifest = PathBuf::from(variable("CARGO_MANIFEST_DIR"));
    let root = manifest.ancestors().nth(2).unwrap_or(&manifest).to_path_buf();
    let target = variable("TARGET");
    for watched in ["Cargo.toml", "Cargo.lock", "crates/versekit-licences/texts", "crates/versekit-licences/src"] {
        println!("cargo:rerun-if-changed={}", root.join(watched).display());
    }
    for package in packages(&root.join("crates")).into_iter().chain(packages(&root.join("vendor"))) {
        println!("cargo:rerun-if-changed={}", package.join("Cargo.toml").display());
        let licence = package.join("LICENSE");
        if licence.is_file() {
            println!("cargo:rerun-if-changed={}", licence.display());
        }
    }

    let list = collect::collect(Path::new(&variable("CARGO")), Path::new(&variable("RUSTC")), &root, &target);
    for problem in &list.problems {
        println!("cargo:warning=licence list: {}", problem.replace('\n', " "));
    }
    let out = PathBuf::from(variable("OUT_DIR"));
    let code = format!(
        "/// The target the list was made for.\npub const TARGET: &str = {target:?};\n\
         /// How many libraries the list names.\npub const LIBRARIES: usize = {};\n\
         /// What is missing in the list; it may only be shipped without any.\npub const PROBLEMS: &[&str] = &{:?};\n",
        list.libraries.len(),
        list.problems
    );
    fs::write(out.join("licences.txt"), collect::written(&list, &target)).expect("the list is written");
    fs::write(out.join("facts.rs"), code).expect("the facts are written");
}

/// The folders under `folder` that hold a package.
fn packages(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().filter_map(Result::ok).map(|entry| entry.path());
    let mut found: Vec<PathBuf> = entries.filter(|path| path.join("Cargo.toml").is_file()).collect();
    found.sort();
    found
}
