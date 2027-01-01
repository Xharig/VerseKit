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

//! The bounties of the Bounty Hunters Guild in Nyx and the blueprints of their reward pool, through the list the
//! program builds, on the game data of `VERSEKIT_CHANNEL_FOLDER`. The find line is put together here; it is not a
//! line of a recorded log.
//!
//! ```text
//! cargo test --release -p versekit-gamedata --test nyx_bounties_real -- --ignored --nocapture
//! ```

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use versekit_core::logscan::names_from_text;
use versekit_core::logsource::LogSource;
use versekit_core::mission_log::{ContractBlueprints, contract_definitions};
use versekit_core::paths::{Host, Paths, name_key};
use versekit_core::phrases::pattern;
use versekit_core::pypath::Flavor;
use versekit_gamedata::list::{self, CACHE_FILE, Offline};

/// The contracts `BountyHuntersGuild_Bounty_Nyx_*`: very easy to super, and the rehire.
const CONTRACTS: [&str; 7] = [
    "8794972a-d90e-4549-8dfb-aaf80592231a",
    "27804bcd-eadd-4b75-ad00-ce4fd5450ec8",
    "d925834f-cacf-4445-bf91-cc5fc08cf6f8",
    "539de750-ba46-4986-b4f4-9780c45f6f07",
    "44616d84-c549-4c9f-b967-573b035c3c3e",
    "44d85e9e-b93a-4488-9273-61c3445ab4aa",
    "b7e2fdb1-cb2b-4608-ac51-f396d7b62814",
];

/// The reward pool `BP_MISSIONREWARD_RDC_Generic`.
const BLUEPRINTS: [&str; 10] = [
    "Monde Arms",
    "Monde Arms Hiro",
    "Monde Core",
    "Monde Core Hiro",
    "Monde Helmet",
    "Monde Helmet Hiro",
    "Monde Legs",
    "Monde Legs Hiro",
    "R97 Shotgun",
    "R97 Shotgun Magazine (18 cap)",
];

#[test]
#[ignore = "builds the list from the game data"]
fn the_nyx_bounties_name_their_blueprints() {
    let Some(folder) = std::env::var_os("VERSEKIT_CHANNEL_FOLDER").map(PathBuf::from) else {
        eprintln!("SKIPPED: VERSEKIT_CHANNEL_FOLDER is not set");
        return;
    };
    let dir = versekit_core::testdir::Dir::new("nyx-bounties");
    let data = dir.path().to_string_lossy().replace('\\', "/");
    let host = Host::new(
        Flavor::native(),
        &[(versekit_core::envvars::ENV_HOME, data.as_str()), (versekit_core::envvars::ENV_NO_NET, "1")],
        &data,
    );
    let paths = Paths::new(host);
    let cache = paths.app_file(CACHE_FILE);
    let catalog = list::list_catalog_with(&paths, Some(&folder), &cache, Arc::new(Offline)).expect("a catalog");

    // The „Where from?“ button, also of an entry on the watch list, shows these ways.
    for name in BLUEPRINTS {
        let blueprint = catalog.blueprints.iter().find(|b| b.name == name).unwrap_or_else(|| panic!("{name}"));
        assert!(
            blueprint
                .ways
                .iter()
                .any(|w| w.faction == "Bounty Hunters Guild" && w.place.as_ref().is_some_and(|p| p.system == "Nyx")),
            "{name}: {:?}",
            blueprint.ways
        );
    }

    // The contract page.
    let finder = versekit_gamedata::contract_finder::load(&paths);
    for key in ["bhg_bounty_title_gen_001", "bhg_bounty_title_shatteredblade_001"] {
        let contract = finder.contracts.iter().find(|c| c.key == key).unwrap_or_else(|| panic!("{key}"));
        assert!(contract.systems.iter().any(|s| s == "Nyx"), "{key}: {:?}", contract.systems);
        let given: BTreeSet<&str> = contract.blueprints.iter().flatten().map(String::as_str).collect();
        for name in BLUEPRINTS {
            assert!(given.contains(name), "{key} without {name}");
        }
    }

    // A running contract is named by its id in the log and counts its own list.
    let definitions = contract_definitions(&paths);
    let counted = ContractBlueprints::with_ini(&paths, &[]);
    let nothing_owned = |_: &str| false;
    for id in CONTRACTS {
        assert_eq!(definitions.get(id).map(Vec::as_slice), Some(&BLUEPRINTS.map(String::from)[..]), "{id}");
        let (all, missing) = counted.check("", &nothing_owned, Some(id)).unwrap_or_else(|| panic!("{id}"));
        assert_eq!((all, missing.len()), (10, 10), "{id}");
    }

    // A find of each of them is read from a log line and is the entry of the list.
    let sources = LogSource::sources_of(&paths);
    let finds = pattern(&["Received Blueprint".into()]);
    for name in BLUEPRINTS {
        let line = format!("<SHUDEvent_OnNotification> Added notification \"Received Blueprint: {name}: \" [1]\n");
        let found = names_from_text(&line, &finds, &sources);
        let [(read, _)] = found.as_slice() else { panic!("{name}: {found:?}") };
        assert!(catalog.blueprints.iter().any(|b| b.name == name && b.key == name_key(read)), "{name}: {read}");
    }
}
