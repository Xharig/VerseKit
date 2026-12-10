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

//! The version the program calls itself (`edition::VERSION`): that of the workspace; the test build takes the next
//! minor version with the mark `-dev`, the coming release it stands for.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let number = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or_default();
    let version = if std::env::var_os("CARGO_FEATURE_TEST_BUILD").is_some() {
        format!("{}.{}.0-dev", number("CARGO_PKG_VERSION_MAJOR"), number("CARGO_PKG_VERSION_MINOR") + 1)
    } else {
        std::env::var("CARGO_PKG_VERSION").unwrap_or_default()
    };
    println!("cargo:rustc-env=VERSEKIT_VERSION={version}");
}
