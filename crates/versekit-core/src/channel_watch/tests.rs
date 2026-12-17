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

use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use super::*;
use crate::basetool::error::ApiError;
use crate::basetool::http::{Request, Response, Transport};
use crate::orgstd::client::OrgClient;
use crate::paths::Host;
use crate::pypath::Flavor;

/// A player with the game folders `LIVE` and `PTU`, each with a game, a Game.log of an hour ago and a build.
struct World {
    root: std::path::PathBuf,
    paths: Paths,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl World {
    fn new(name: &str) -> World {
        let root = crate::testdir::fresh(&format!("kanalumschalter-{name}"));
        let text = root.to_string_lossy().replace('\\', "/");
        for channel in ["LIVE", "PTU"] {
            let folder = format!("{text}/StarCitizen/{channel}");
            fs::create_dir_all(&folder).unwrap();
            fs::write(format!("{folder}/Data.p4k"), "").unwrap();
            fs::write(format!("{folder}/Game.log"), "start\n").unwrap();
            write_build(&folder, "1000");
        }
        fs::create_dir_all(format!("{text}/data")).unwrap();
        let data = format!("{text}/data");
        let vars = [("HOME", text.as_str()), ("VERSEKIT_HOME", data.as_str())];
        let paths = Paths::new(Host::new(Flavor::Posix, &vars, &text));
        let world = World { root, paths };
        world.follow("LIVE");
        for channel in ["LIVE", "PTU"] {
            world.played(channel, 3600);
        }
        world
    }

    fn folder(&self, channel: &str) -> String {
        format!("{}/StarCitizen/{channel}", self.root.to_string_lossy().replace('\\', "/"))
    }

    fn follow(&self, channel: &str) {
        assert!(self.paths.set_setting("spiel_ordner", Value::str(self.folder(channel))));
        self.paths.forget_channel_memos();
    }

    /// The Game.log of `channel` was written `ago` seconds ago.
    fn played(&self, channel: &str, ago: u64) {
        let log = format!("{}/Game.log", self.folder(channel));
        let file = fs::OpenOptions::new().write(true).open(log).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(ago)).unwrap();
    }

    /// Two looks, as the program does them: a change counts at the second.
    fn look(&self, watch: &mut Watch, process: Option<bool>) -> Option<Offer> {
        let first = Look::of(&self.paths, process);
        watch.step(&self.paths, &first);
        let second = Look::of(&self.paths, process);
        watch.step(&self.paths, &second)
    }
}

fn write_build(folder: &str, number: &str) {
    let text = format!("{{\"Data\": {{\"RequestedP4ChangeNum\": \"{number}\"}}}}");
    fs::write(format!("{folder}/build_manifest.id"), text).unwrap();
}

#[test]
fn the_running_channel_is_the_one_whose_log_was_written_last_while_the_game_runs() {
    let world = World::new("laeuft");
    let names: Vec<String> = installed(&world.paths).into_iter().map(|c| c.name).collect();
    assert_eq!(names, ["LIVE", "PTU"]);
    assert_eq!(current(&world.paths).as_deref(), Some("LIVE"));
    assert_eq!(running(&world.paths, None), None, "both logs are old");
    world.played("PTU", 5);
    world.played("LIVE", 100);
    assert_eq!(running(&world.paths, Some(true)).as_deref(), Some("PTU"));
    assert_eq!(running(&world.paths, None).as_deref(), Some("PTU"), "without a process list the log tells");
    assert_eq!(running(&world.paths, Some(false)), None, "no game in the process list: nothing runs");
    // A channel never started has no log: the program would not stay on it, so it is not offered.
    let log = format!("{}/Game.log", world.folder("PTU"));
    fs::remove_file(&log).unwrap();
    assert_eq!(installed(&world.paths).len(), 1);
    assert!(!switch(&world.paths, "PTU"));
    fs::write(&log, "start\n").unwrap();
    // A folder without a game is no channel to switch to.
    fs::remove_file(format!("{}/Data.p4k", world.folder("PTU"))).unwrap();
    assert_eq!(installed(&world.paths).len(), 1);
}

#[test]
fn a_game_in_another_channel_is_offered_once_for_each_run_of_it() {
    let world = World::new("angebot");
    let mut watch = Watch::default();
    assert_eq!(world.look(&mut watch, Some(false)), None);
    world.played("PTU", 5);
    assert_eq!(world.look(&mut watch, Some(true)), Some(Offer::Switch("PTU".into())));
    assert_eq!(world.look(&mut watch, Some(true)), Some(Offer::Switch("PTU".into())), "it stands until answered");
    watch.dismiss(&world.paths, &Offer::Switch("PTU".into()));
    assert_eq!(world.look(&mut watch, Some(true)), None, "do not ask again");
    // Another program of the same player reads the answer.
    assert_eq!(world.look(&mut Watch::default(), Some(true)), None);
    // The game ends and starts anew: asked again.
    assert_eq!(world.look(&mut watch, Some(false)), None);
    assert_eq!(world.look(&mut watch, Some(true)), Some(Offer::Switch("PTU".into())));
    // Nothing is switched by looking.
    assert_eq!(current(&world.paths).as_deref(), Some("LIVE"));
}

#[test]
fn after_the_game_of_a_test_channel_the_way_back_to_live_is_offered() {
    let world = World::new("zurueck");
    world.follow("PTU");
    let mut watch = Watch::default();
    assert_eq!(world.look(&mut watch, Some(false)), None, "no game seen yet: nothing to go back from");
    world.played("PTU", 5);
    assert_eq!(world.look(&mut watch, Some(true)), None, "the game runs in the channel followed");
    assert_eq!(world.look(&mut watch, Some(false)), Some(Offer::Back));
    assert_eq!(Offer::Back.target(), LIVE);
    watch.dismiss(&world.paths, &Offer::Back);
    assert_eq!(world.look(&mut watch, Some(false)), None);
    // A new run of the PTU brings the question back.
    assert_eq!(world.look(&mut watch, Some(true)), None);
    assert_eq!(world.look(&mut watch, Some(false)), Some(Offer::Back));
    // The player switched back himself: nothing to ask.
    world.follow("LIVE");
    assert_eq!(world.look(&mut watch, Some(false)), None);
}

#[test]
fn switching_takes_the_game_folder_and_the_memos_with_it() {
    let world = World::new("wechsel");
    let gate = world.paths.sync_gate();
    assert_eq!((world.paths.test_channel(), gate()), (None, false));
    assert!(switch(&world.paths, "PTU"));
    assert_eq!(world.paths.test_channel(), Some("PTU"), "at once, not after the memo");
    assert!(gate(), "a gate made before the switch sees it at once");
    assert!(world.paths.app_file("lagerjournal.json").contains("Kanaele"), "the data of PTU lie apart");
    assert!(!switch(&world.paths, "HOTFIX"), "not installed");
    assert!(switch(&world.paths, "LIVE"));
    assert!(!world.paths.app_file("lagerjournal.json").contains("Kanaele"));
}

#[test]
fn the_data_of_a_test_channel_are_offered_to_be_cleared_once_live_has_its_build() {
    let world = World::new("aufraeumen");
    write_build(&world.folder("PTU"), "2000");
    world.follow("PTU");
    let mut watch = Watch::default();
    world.look(&mut watch, Some(false));
    fs::write(world.paths.app_file("lagerjournal.json"), "[]").unwrap();
    world.follow("LIVE");
    assert_eq!(cleanup_offer(&world.paths), None, "LIVE has another build");
    write_build(&world.folder("LIVE"), "2000");
    assert_eq!(cleanup_offer(&world.paths), Some(("PTU", "2000".to_string())));
    answered_cleanup(&world.paths, "PTU", "2000");
    assert_eq!(cleanup_offer(&world.paths), None, "asked once for a build");
    write_build(&world.folder("LIVE"), "3000");
    assert_eq!(cleanup_offer(&world.paths), None, "no build the PTU had");
}

/// A transport that only counts.
#[derive(Default)]
struct Counting(AtomicUsize);

impl Transport for Counting {
    fn send(&self, _request: &Request) -> Result<Response, ApiError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Err(ApiError::network("test"))
    }
}

#[test]
fn nothing_goes_to_an_org_server_while_a_test_channel_is_followed() {
    let world = World::new("orga");
    let sent = Arc::new(Counting::default());
    let client = OrgClient::new(sent.clone(), "5.11.0").with_channel_gate(world.paths.sync_gate());
    world.follow("PTU");
    let refused = client.discover("https://org.example").expect_err("paused");
    assert_eq!(refused.code, crate::orgstd::E_TEST_CHANNEL);
    assert_eq!(sent.0.load(Ordering::SeqCst), 0, "not one request");
    world.follow("LIVE");
    assert!(client.discover("https://org.example").is_err());
    assert_eq!(sent.0.load(Ordering::SeqCst), 1, "on LIVE the request goes out");
}
