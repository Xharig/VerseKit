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

//! The list of the open-source libraries inside the shipped program files, with their licence texts, as the build
//! script made it. The program shows it, the setup and the AppImage carry it as a file; all of them take it from here.

include!(concat!(env!("OUT_DIR"), "/facts.rs"));

/// The whole list.
pub const TEXT: &str = include_str!(concat!(env!("OUT_DIR"), "/licences.txt"));

/// The name of the list as a file beside the program.
pub const FILE: &str = "LIZENZEN-Bibliotheken.txt";
