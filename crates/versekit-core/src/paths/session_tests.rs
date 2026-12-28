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

//! The data of a test channel apart from those of LIVE: LIVE and PTU installed side by side in a throwaway folder.

use std::fs;

use super::*;

/// A machine with `StarCitizen/<channel>/Game.log` for each of `channels` and the data folder `data`; the paths
/// follow the game of `followed`.
fn machine(name: &str, channels: &[&str], followed: &str) -> (crate::testdir::Dir, Paths, String) {
    let dir = crate::testdir::Dir::new(&format!("kanaldaten-{name}"));
    let root = dir.path().to_string_lossy().replace('\\', "/");
    for channel in channels {
        let folder = format!("{root}/StarCitizen/{channel}");
        fs::create_dir_all(&folder).unwrap();
        fs::write(format!("{folder}/Game.log"), "<2026-12-02T10:00:00.000Z> start\n").unwrap();
    }
    let data = format!("{root}/data");
    fs::create_dir_all(&data).unwrap();
    let game = format!("{root}/StarCitizen/{followed}");
    let vars = [("HOME", root.as_str()), ("VERSEKIT_HOME", data.as_str()), ("SC_INSTALL_DIR", game.as_str())];
    (dir, Paths::new(Host::new(Flavor::Posix, &vars, &root)), data)
}

/// The paths of the same machine following another channel.
fn following(data: &str, channel: &str) -> Paths {
    let root = data.trim_end_matches("/data");
    let game = format!("{root}/StarCitizen/{channel}");
    let vars = [("HOME", root), ("VERSEKIT_HOME", data), ("SC_INSTALL_DIR", game.as_str())];
    Paths::new(Host::new(Flavor::Posix, &vars, root))
}

#[test]
fn the_channel_of_a_game_folder_is_read_from_its_name_and_hotfix_is_no_test_channel() {
    let f = Flavor::Posix;
    assert_eq!(test_channel_of(f, "/games/StarCitizen/PTU"), Some("PTU"));
    assert_eq!(test_channel_of(f, "/games/StarCitizen/ptu/"), Some("PTU"));
    for folder in ["/games/StarCitizen/LIVE", "/games/StarCitizen/HOTFIX", "/games/PTU-alt", "", "/"] {
        assert_eq!(test_channel_of(f, folder), None, "{folder}");
    }
    assert_eq!(test_channel_of(Flavor::Windows, "C:\\RSI\\StarCitizen\\PTU"), Some("PTU"));
}

#[test]
fn what_is_built_from_the_archive_of_a_test_channel_lies_in_its_folder() {
    let (_dir, live, data) = machine("gebaut", &["LIVE", "PTU"], "LIVE");
    let catalog = live.app_file("katalog-spieldaten.json");
    assert_eq!(catalog, format!("{data}/katalog-spieldaten.json"), "LIVE stays where it was");
    fs::write(&catalog, "{\"live\": 1}").unwrap();
    let ptu = following(&data, "PTU");
    let side = live.for_channel("PTU", "/games/PTU");
    for name in CHANNEL_CACHES {
        assert_eq!(ptu.app_file(name), format!("{data}/Kanaele/PTU/{name}"), "{name}");
        // The one place with the cache a side channel builds, so it is built once.
        assert_eq!(ptu.app_file(name), side.app_file(name), "{name}");
    }
    fs::write(ptu.app_file("katalog-spieldaten.json"), "{\"ptu\": 1}").unwrap();
    assert_eq!(fs::read_to_string(&catalog).unwrap(), "{\"live\": 1}", "LIVE untouched");
    assert_eq!(following(&data, "LIVE").app_file("katalog-spieldaten.json"), catalog);
}

#[test]
fn a_reading_stays_with_the_channel_of_its_cache_file_when_the_channel_is_switched() {
    let (_dir, live, data) = machine("gehalten", &["LIVE", "PTU"], "LIVE");
    let ptu = following(&data, "PTU");
    let (of_ptu, of_live) = (ptu.app_file("katalog-spieldaten.json"), live.app_file("katalog-spieldaten.json"));
    // The catalog of PTU is still read while LIVE is followed again, and the other way round.
    let held = live.holding_channel_of(&of_ptu);
    assert_eq!(held.app_file("auftragsruf.json"), format!("{data}/Kanaele/PTU/auftragsruf.json"));
    let held = ptu.holding_channel_of(&of_live);
    assert_eq!(held.app_file("auftragsruf.json"), format!("{data}/auftragsruf.json"));
    assert_eq!(ptu.holding_channel().app_file("rufstufen.json"), ptu.app_file("rufstufen.json"));
    // A side channel keeps its flat folder.
    let side = live.for_channel("PTU", "/games/PTU");
    let held = side.holding_channel_of(&side.app_file("katalog-spieldaten.json"));
    assert_eq!(held.app_file("auftragsruf.json"), side.app_file("auftragsruf.json"));
    assert_eq!(held.channel_root(), side.channel_root());
}

#[test]
fn what_a_ptu_session_writes_lands_apart_and_the_data_of_live_stay_as_they_are() {
    let (_dir, live, data) = machine("getrennt", &["LIVE", "PTU"], "LIVE");
    assert_eq!(live.test_channel(), None);
    // LIVE: the data folder as before.
    let real = live.app_file("bestand.json");
    assert_eq!(real, format!("{data}/bestand.json"));
    fs::write(&real, "{\"live\": 1}").unwrap();
    // The same machine on PTU: every file of a session goes to its own area.
    let ptu = following(&data, "PTU");
    assert_eq!(ptu.test_channel(), Some("PTU"));
    for name in SESSION_FILES {
        let path = ptu.app_file(name);
        assert_eq!(path, format!("{data}/Kanaele/PTU/Spieldaten/{name}"), "{name}");
        assert_ne!(path, live.app_file(name), "{name} apart from LIVE");
    }
    let merge_copy = "bestand.vor-zusammenfuehrung-2026-12-02.json";
    assert!(ptu.app_file(merge_copy).starts_with(&format!("{data}/Kanaele/PTU/Spieldaten/")));
    fs::write(ptu.app_file("bestand.json"), "{\"ptu\": 1}").unwrap();
    assert_eq!(fs::read_to_string(&real).unwrap(), "{\"live\": 1}", "LIVE untouched");
    // Shared on purpose: settings, layout, keys, the hangar entered by hand, the caches.
    for name in [SETTINGS_FILE, "hangar.json", "streamdeck.json", "watcher.json", "katalog-cache.json"] {
        assert_eq!(ptu.app_file(name), live.app_file(name), "{name} shared");
    }
    // The mark of the highest blueprint count of PTU lies apart as well.
    let mark = crate::collection::high_water_path(&ptu);
    assert!(mark.starts_with(&format!("{data}/Kanaele/PTU/Spieldaten/")), "{mark}");
    assert_ne!(mark, crate::collection::high_water_path(&live));
    // Back to LIVE: the real data as before.
    let back = following(&data, "LIVE");
    assert_eq!(back.app_file("bestand.json"), real);
    assert_eq!(fs::read_to_string(back.app_file("bestand.json")).unwrap(), "{\"live\": 1}");
    assert_eq!(fs::read_to_string(ptu.app_file("bestand.json")).unwrap(), "{\"ptu\": 1}");
}

#[test]
fn hotfix_and_the_paths_of_a_side_channel_keep_the_data_folder() {
    let (_dir, hotfix, data) = machine("hotfix", &["HOTFIX"], "HOTFIX");
    assert_eq!(hotfix.test_channel(), None);
    assert_eq!(hotfix.app_file("lagerjournal.json"), format!("{data}/lagerjournal.json"));
    // The own paths of a side channel (its catalogue) are no game session of it.
    let side = hotfix.for_channel("PTU", "/games/StarCitizen/PTU");
    assert_eq!(side.test_channel(), None);
}

#[test]
fn the_data_of_a_test_channel_go_to_the_bin_on_request_and_never_those_of_live() {
    let (_dir, ptu, data) = machine("verwerfen", &["LIVE", "PTU"], "PTU");
    assert!(ptu.test_channels_with_data().is_empty(), "nothing written yet");
    fs::write(format!("{data}/bestand.json"), "{\"live\": 1}").unwrap();
    fs::write(ptu.app_file("lagerjournal.json"), "[]").unwrap();
    assert_eq!(ptu.test_channels_with_data(), ["PTU"]);
    let bin = format!("{data}/../papierkorb");
    let moved = |folder: &str| -> std::io::Result<()> {
        fs::create_dir_all(&bin)?;
        fs::rename(folder, format!("{bin}/Spieldaten"))
    };
    assert!(ptu.discard_test_data("LIVE", &moved).is_err(), "LIVE is never discarded");
    assert!(ptu.discard_test_data("HOTFIX", &moved).is_err());
    assert!(ptu.discard_test_data("PTU", &moved).unwrap());
    assert!(fs::exists(format!("{bin}/Spieldaten/lagerjournal.json")).unwrap(), "in the bin, not deleted");
    assert!(ptu.test_channels_with_data().is_empty());
    assert_eq!(fs::read_to_string(format!("{data}/bestand.json")).unwrap(), "{\"live\": 1}");
    assert!(!ptu.discard_test_data("PTU", &moved).unwrap(), "nothing left: nothing to do");
    // A bin that refuses: the error comes back, the data stay.
    fs::write(ptu.app_file("lagerjournal.json"), "[]").unwrap();
    let refusing = |_: &str| -> std::io::Result<()> { Err(std::io::Error::other("no bin")) };
    assert!(ptu.discard_test_data("PTU", &refusing).is_err());
    assert_eq!(ptu.test_channels_with_data(), ["PTU"]);
}

#[test]
fn a_path_that_is_not_there_is_not_handed_to_the_bin() {
    let dir = crate::testdir::Dir::new("papierkorb-nichts");
    let missing = dir.path().join("gibt-es-nicht").to_string_lossy().into_owned();
    assert_eq!(crate::trash::to_trash(&missing).unwrap_err().kind(), std::io::ErrorKind::NotFound);
}
