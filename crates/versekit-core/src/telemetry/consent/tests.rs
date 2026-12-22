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

use super::*;
use crate::game_start;
use crate::paths::{ENV_INSTALL_DIR, Host};
use crate::pypath::Flavor;

struct World {
    home: std::path::PathBuf,
    paths: Paths,
    game: String,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

/// A game of `branch` with `cfg` as its `user.cfg`, running (a fresh log) or quiet.
fn world(name: &str, branch: &str, cfg: &str, running: bool) -> World {
    let home = std::env::temp_dir().join(format!("versekit-consent-{}-{name}", crate::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&home);
    let game = home.join("StarCitizen").join("LIVE");
    std::fs::create_dir_all(&game).expect("folder");
    let manifest = format!("{{\"Data\": {{\"Branch\": \"{branch}\"}}}}");
    std::fs::write(game.join("build_manifest.id"), manifest).expect("manifest");
    std::fs::write(game.join("user.cfg"), cfg).expect("cfg");
    let log = game.join("Game.log");
    std::fs::write(&log, "x").expect("log");
    let age = if running { 5 } else { 7200 };
    let at = std::time::SystemTime::now() - std::time::Duration::from_secs(age);
    std::fs::File::options().write(true).open(&log).and_then(|f| f.set_modified(at)).expect("age");
    let home_text = home.to_string_lossy().replace('\\', "/");
    let game = game.to_string_lossy().replace('\\', "/");
    let vars = [
        ("VERSEKIT_HOME", home_text.as_str()),
        ("HOME", home_text.as_str()),
        (game_start::ENV_NO_PROCESS, "1"),
        (ENV_INSTALL_DIR, game.as_str()),
    ];
    let paths = Paths::new(Host::new(Flavor::Posix, &vars, &home_text));
    World { home, paths, game }
}

const FIVE: &str = "sc-alpha-5.0.0";

fn cfg(world: &World) -> String {
    std::fs::read_to_string(format!("{}/user.cfg", world.game)).expect("cfg")
}

#[test]
fn a_yes_writes_both_lines_at_once_while_the_game_is_quiet() {
    let world = world("ruhig", FIVE, "sys_MaxFPS = 30\nserver.game.telemetry.enabled = 1\n", false);
    assert_eq!(state(&world.paths), Consent::Missing, "one line alone is not enough");
    assert_eq!(give(&world.paths), Outcome::Written);
    let now = cfg(&world);
    assert!(now.contains("server.game.telemetry.trigger.actions.enabled = 1"), "{now}");
    assert!(now.contains("server.game.telemetry.enabled = 1") && now.contains("sys_MaxFPS = 30"), "{now}");
    assert!(!now.contains("displayinfo"), "only the two lines: {now}");
    assert_eq!(state(&world.paths), Consent::Given);
    assert_eq!(give(&world.paths), Outcome::Already);
}

#[test]
fn a_yes_while_the_game_runs_is_noted_and_written_after_it_ended() {
    let world = world("laeuft", FIVE, "sys_MaxFPS = 30\n", true);
    assert_eq!(write_noted(&world.paths), None, "nothing noted yet");
    assert_eq!(give(&world.paths), Outcome::Pending);
    assert_eq!(cfg(&world), "sys_MaxFPS = 30\n", "nothing written while the game runs");
    assert_eq!(state(&world.paths), Consent::Pending);
    assert_eq!(write_noted(&world.paths), Some(Outcome::Pending), "still running");
    let at = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
    let log = std::fs::File::options().write(true).open(format!("{}/Game.log", world.game));
    log.and_then(|f| f.set_modified(at)).expect("age");
    assert_eq!(write_noted(&world.paths), Some(Outcome::Written));
    assert!(cfg(&world).contains("server.game.telemetry.trigger.actions.enabled = 1"));
    assert_eq!(state(&world.paths), Consent::Given);
    assert_eq!(write_noted(&world.paths), None, "the note is gone");
}

#[test]
fn a_game_without_telemetry_is_left_alone() {
    let world = world("vier", "sc-alpha-4.10.0", "sys_MaxFPS = 30\n", false);
    assert_eq!(state(&world.paths), Consent::NoGame);
    assert_eq!(give(&world.paths), Outcome::NoGame);
    assert_eq!(cfg(&world), "sys_MaxFPS = 30\n");
}
