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

//! Check run (not part of the app, reads only): a binding file (a copy) against the factory settings of two archives.
//! For each archive it prints how many own lines the game does not take (none: the check of the groups changes
//! nothing there), which actions would move to which group, and how the door actions resolve.
//!
//! `tuerpruefung <actionmaps.xml copy> <Data.p4k> [<Data.p4k> ...]`

use versekit_core::controls::{self, Profile};
use versekit_core::game_binding;
use versekit_gamedata::{GameData, control_profile};

const DOORS: [&str; 4] = ["v_toggle_all_doors", "v_toggle_all_doorlocks", "v_toggle_all_portlocks", "v_eject"];

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(file) = args.next() else {
        eprintln!("tuerpruefung <actionmaps.xml> <Data.p4k> ...");
        std::process::exit(2);
    };
    let text = std::fs::read_to_string(&file).expect("the binding file");
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_string();
    let own = versekit_core::joysticks::bindings_from_text(&text);
    let lines: usize = own.iter().map(|(_, list)| list.len()).sum();
    for archive in args {
        let game = GameData::open_file(&archive).expect("the archive");
        let xml = control_profile::profile_xml(&game).expect("the defaultProfile.xml");
        let profile = Profile::from_xml(&xml).expect("a profile");
        let counting = controls::counting(&own, &profile);
        let counted: usize = counting.iter().map(|(_, list)| list.len()).sum();
        let (_, moved) = versekit_core::joysticks_write::move_home_text(&text, &profile).expect("readable");
        // Every own line taken means the check of the groups changes nothing for this archive.
        let unchanged = counting == own;
        println!(
            "{{\"archive\":{:?},\"version\":{:?},\"own_lines\":{lines},\"taken\":{counted},\"not_taken\":{},\"moved_actions\":{},\"unchanged\":{unchanged}}}",
            archive,
            game.version(),
            lines - counted,
            moved.len()
        );
        for item in &moved {
            println!(
                "  move {} {} -> {} lines {:?} kept there {:?}",
                item.action, item.from, item.to, item.lines, item.kept_there
            );
        }
        for door in DOORS {
            let resolved = game_binding::resolve(door, &own, &profile);
            println!("  {door}: {:?} own {} group {}", resolved.how, resolved.own, resolved.group);
        }
    }
}
