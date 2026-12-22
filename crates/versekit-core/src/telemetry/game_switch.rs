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

//! The switch "Game Telemetry" ("Spieltelemetrie") of the options of Star Citizen 5.0. From 5.0 the game serves its
//! telemetry only with it on; before 5.0 there is no such switch and the variable of the environment
//! ([`super::variable`]) decides.
//!
//! The game keeps it in the profile of the player, `user/client/0/Profiles/default/attributes.xml` of the channel, as
//! `<Attr name="GameTelemetryEnabled" value="1"/>` (PTU 5.0, 30.11.2026); a profile without the line stands on the
//! factory setting of the game, which is off. VerseKit only reads the file: it switches nothing in the game.

use crate::paths::Paths;

/// The name of the attribute in `attributes.xml`.
pub const ATTRIBUTE: &str = "GameTelemetryEnabled";

/// Where the switch of the game stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameSwitch {
    /// The game is older than 5.0: it has no such switch.
    NoSwitch,
    /// On in the profile.
    On,
    /// Off in the profile.
    Off,
    /// The profile holds no value: the factory setting, off.
    NotSet,
    /// 5.0, but no profile to read (never started, or not readable).
    Unknown,
    /// The switch does not keep it away, yet the Game.log of the game says it started no service
    /// ([`NO_SERVICE`]): the game does not serve the telemetry, whatever the switch says now (the player turned it on
    /// after the start, or the game does not offer it on this build).
    NoService,
}

impl GameSwitch {
    /// Whether the switch of the game keeps the telemetry away for sure.
    pub fn blocks(self) -> bool {
        matches!(self, GameSwitch::Off | GameSwitch::NotSet)
    }

    /// Whether the Game.log says the game started no telemetry service.
    pub fn no_service(self) -> bool {
        self == GameSwitch::NoService
    }

    /// Whether the game has the switch at all (5.0 or later).
    pub fn exists(self) -> bool {
        self != GameSwitch::NoSwitch
    }
}

/// The value of the attribute in the text of an `attributes.xml`: `Some(true)` for on, `Some(false)` for off, `None`
/// where it does not stand.
pub fn value_in(text: &str) -> Option<bool> {
    flag_in(text, ATTRIBUTE)
}

/// The name of the attribute of the switch "Game Telemetry Debug Info" ("Spieltelemetrie-Debuginfos"): without it the
/// game leaves the group of performance and network values (`DebugInfo`) out of the stream.
pub const DEBUG_ATTRIBUTE: &str = "GameTelemetryDebugInfo";

/// The value of the debug switch in the text of an `attributes.xml`; `None` where it does not stand.
pub fn debug_in(text: &str) -> Option<bool> {
    flag_in(text, DEBUG_ATTRIBUTE)
}

/// The debug switch in the profile of the game in `folder` (the followed channel when `None`); `None` where there is
/// no readable profile or no such line.
pub fn debug_read(paths: &Paths, folder: Option<&str>) -> Option<bool> {
    let file = crate::graphics::attribute_file(paths, folder)?;
    debug_in(&String::from_utf8_lossy(&std::fs::read(file).ok()?))
}

fn flag_in(text: &str, attribute: &str) -> Option<bool> {
    let needle = format!("\"{attribute}\"");
    let at = text.find(&needle)?;
    let start = text[..at].rfind('<')?;
    let end = at + text[at..].find('>')?;
    let element = &text[start..end];
    let value_at = element.find("value=\"")? + "value=\"".len();
    let value = &element[value_at..value_at + element[value_at..].find('"')?];
    Some(matches!(value.trim().to_ascii_lowercase().as_str(), "1" | "true"))
}

/// The line of the Game.log by which the game says it started no service for the telemetry (PTU 5.0 13329268:
/// `<Server Started> No Star Engine services started.` right after the start).
pub const NO_SERVICE: &str = "No Star Engine services started";

/// How much of the start of the Game.log is looked at: the line stands among the first hundreds of lines.
const LOG_HEAD: u64 = 1 << 20;

/// Whether this text of a Game.log says that the game started no service.
pub fn no_service_in(text: &str) -> bool {
    text.lines().any(|line| line.contains("<Server Started>") && line.contains(NO_SERVICE))
}

/// Whether the Game.log of the game in `folder` says that no service was started in the running or the last session.
fn log_says_no_service(paths: &Paths, folder: Option<&str>) -> bool {
    use std::io::Read;
    let Some(log) = paths.game_log(folder) else { return false };
    let Ok(file) = std::fs::File::open(log) else { return false };
    let mut bytes = Vec::new();
    file.take(LOG_HEAD).read_to_end(&mut bytes).is_ok() && no_service_in(&String::from_utf8_lossy(&bytes))
}

/// Whether the `user.cfg` of the game in `folder` (the followed channel when `None`) turns the telemetry on.
fn cfg_turns_on(paths: &Paths, folder: Option<&str>) -> bool {
    let root = match folder.filter(|f| !f.is_empty()) {
        Some(folder) => Some(folder.to_string()),
        None => paths.game_folder(),
    };
    root.is_some_and(|root| crate::usercfg::telemetry_is_on(&root))
}

/// The switch of the game in `folder` (the channel VerseKit follows when `None`); a switch that does not keep the
/// telemetry away is [`GameSwitch::NoService`] where the Game.log says the game started no service.
pub fn read(paths: &Paths, folder: Option<&str>) -> GameSwitch {
    if !crate::graphics::is_five(paths, folder) {
        return GameSwitch::NoSwitch;
    }
    let Some(file) = crate::graphics::attribute_file(paths, folder) else { return GameSwitch::Unknown };
    let switch = match std::fs::read(&file) {
        Ok(bytes) => match value_in(&String::from_utf8_lossy(&bytes)) {
            Some(true) => GameSwitch::On,
            Some(false) => GameSwitch::Off,
            None => {
                // No line in the profile (a profile never started with 5.0): the `user.cfg` of the folder that turns
                // the telemetry on speaks for the player.
                if cfg_turns_on(paths, folder) { GameSwitch::On } else { GameSwitch::NotSet }
            }
        },
        Err(_) => GameSwitch::Unknown,
    };
    if !switch.blocks() && log_says_no_service(paths, folder) { GameSwitch::NoService } else { switch }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line as PTU 5.0 (13320575) writes it, beside others.
    const ON: &str = "<Attributes Version=\"1\">\n <Attr name=\"FOV\" value=\"90\"/>\n <Attr name=\"GameTelemetryEnabled\" value=\"1\"/>\n</Attributes>\n";

    #[test]
    fn the_value_of_the_switch_is_read_from_the_profile_and_a_missing_line_is_none() {
        assert_eq!(value_in(ON), Some(true));
        assert_eq!(value_in(&ON.replace("value=\"1\"/>\n</", "value=\"0\"/>\n</")), Some(false));
        assert_eq!(
            value_in("<Attributes><Attr value=\"1\" name=\"GameTelemetryEnabled\"/></Attributes>"),
            Some(true),
            "either order"
        );
        assert_eq!(value_in("<Attributes><Attr name=\"FOV\" value=\"90\"/></Attributes>"), None);
        assert_eq!(
            value_in("<Attributes><Attr name=\"GameTelemetryEnabledX\" value=\"1\"/></Attributes>"),
            None,
            "another name"
        );
    }

    #[test]
    fn the_debug_switch_is_read_beside_the_telemetry_switch_and_a_missing_line_is_none() {
        let text = "<Attributes><Attr name=\"GameTelemetryEnabled\" value=\"1\"/><Attr name=\"GameTelemetryDebugInfo\" value=\"0\"/></Attributes>";
        assert_eq!(debug_in(text), Some(false));
        assert_eq!(value_in(text), Some(true), "the other switch does not mix");
        assert_eq!(debug_in(&text.replace("value=\"0\"", "value=\"1\"")), Some(true));
        assert_eq!(debug_in(ON), None);
    }

    struct Folder(std::path::PathBuf);

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A channel of a game of `branch` with the profile `profile` (none: no file).
    fn channel(name: &str, branch: &str, profile: Option<&str>) -> (Folder, Paths, String) {
        let root = std::env::temp_dir().join(format!("versekit-spielschalter-{name}-{}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&root);
        let game = root.join("PTU");
        let dir = game.join("user").join("client").join("0").join("Profiles").join("default");
        std::fs::create_dir_all(&dir).expect("folder");
        std::fs::write(game.join("build_manifest.id"), format!("{{\"Data\": {{\"Branch\": \"{branch}\"}}}}"))
            .expect("manifest");
        if let Some(text) = profile {
            std::fs::write(dir.join("attributes.xml"), text).expect("profile");
        }
        let host = crate::paths::Host::current().contained(&root.to_string_lossy());
        (Folder(root), Paths::new(host), game.to_string_lossy().into_owned())
    }

    /// The two lines the PTU 13329268 wrote at the start (December 2026), the switch of the profile on or off.
    const NO_SERVICE_LOG: &str = "<2026-12-02T01:44:06.618Z> [Notice] <CContractGenerator::CContractGenerator> Initializing Contract Generator with seed 1 [Team_MissionFeatures][Missions]\n<2026-12-02T01:44:06.647Z> [Notice] <Server Started> No Star Engine services started. [Team_OnlineTech][gRPC]\n<2026-12-02T01:44:06.647Z> [Notice] <GRPC Server> No services configured [Team_OnlineTech][gRPC]\n";

    #[test]
    fn a_log_that_says_no_service_started_tells_it_where_the_switch_is_no_reason() {
        assert!(no_service_in(NO_SERVICE_LOG));
        assert!(!no_service_in(
            "<2026-12-02T01:44:06.647Z> [Notice] <Server Started> Star Engine services started on 127.0.0.1\n"
        ));
        assert!(
            !no_service_in("a line that only talks of No Star Engine services started\n"),
            "only the line of the server"
        );
        let log =
            |game: &str, text: &str| std::fs::write(std::path::Path::new(game).join("Game.log"), text).expect("log");
        // On in the profile, yet no service: the log decides.
        let (_f, paths, game) = channel("dienst-an", "sc-alpha-5.0.0", Some(ON));
        assert_eq!(read(&paths, Some(&game)), GameSwitch::On, "no log, the switch alone");
        log(&game, NO_SERVICE_LOG);
        assert_eq!(read(&paths, Some(&game)), GameSwitch::NoService);
        assert!(
            GameSwitch::NoService.no_service() && !GameSwitch::NoService.blocks() && GameSwitch::NoService.exists()
        );
        // A log without the line leaves the switch as it is.
        log(&game, "<2026-12-02T01:44:06.647Z> [Notice] <Server Started> Star Engine services started\n");
        assert_eq!(read(&paths, Some(&game)), GameSwitch::On);
        // Off in the profile: the switch is the better advice, it stays.
        let off = ON.replace("value=\"1\"/>\n</", "value=\"0\"/>\n</");
        let (_f, paths, game) = channel("dienst-aus", "sc-alpha-5.0.0", Some(&off));
        log(&game, NO_SERVICE_LOG);
        assert_eq!(read(&paths, Some(&game)), GameSwitch::Off);
        // Before 5.0 there is no switch and none of this.
        let (_f, paths, game) = channel("dienst-live", "sc-alpha-4.10.0", Some(ON));
        log(&game, NO_SERVICE_LOG);
        assert_eq!(read(&paths, Some(&game)), GameSwitch::NoSwitch);
    }

    #[test]
    fn a_profile_without_the_line_follows_the_user_cfg_that_turns_the_telemetry_on() {
        let cfg_on = "server.game.telemetry.enabled = 1\n";
        let write = |game: &str, text: &str| {
            std::fs::write(std::path::Path::new(game).join("user.cfg"), text).expect("user.cfg");
        };
        // No line in the profile, the user.cfg turns it on: on.
        let (_f, paths, game) = channel("cfg-an", "sc-alpha-5.0.0", Some("<Attributes/>"));
        write(&game, cfg_on);
        assert_eq!(read(&paths, Some(&game)), GameSwitch::On);
        // The user.cfg turns it off or is silent: the factory setting stays.
        write(&game, "server.game.telemetry.enabled = 0\n");
        assert_eq!(read(&paths, Some(&game)), GameSwitch::NotSet);
        std::fs::remove_file(std::path::Path::new(&game).join("user.cfg")).expect("remove");
        assert_eq!(read(&paths, Some(&game)), GameSwitch::NotSet);
    }

    #[test]
    fn a_profile_that_says_off_stays_off_whatever_the_user_cfg_says() {
        let off = ON.replace("value=\"1\"/>\n</", "value=\"0\"/>\n</");
        let (_f, paths, game) = channel("cfg-profil-aus", "sc-alpha-5.0.0", Some(&off));
        std::fs::write(std::path::Path::new(&game).join("user.cfg"), "server.game.telemetry.enabled = 1\n")
            .expect("user.cfg");
        assert_eq!(read(&paths, Some(&game)), GameSwitch::Off);
    }

    #[test]
    fn from_five_the_switch_of_the_profile_decides_and_before_there_is_none() {
        let (_f, paths, game) = channel("an", "sc-alpha-5.0.0", Some(ON));
        assert_eq!(read(&paths, Some(&game)), GameSwitch::On);
        let (_f, paths, game) =
            channel("aus", "sc-alpha-5.0.0", Some(&ON.replace("value=\"1\"/>\n</", "value=\"0\"/>\n</")));
        assert!(read(&paths, Some(&game)).blocks());
        let (_f, paths, game) = channel("leer", "sc-alpha-5.0.0", Some("<Attributes/>"));
        assert_eq!(read(&paths, Some(&game)), GameSwitch::NotSet, "the factory setting");
        assert!(GameSwitch::NotSet.blocks());
        let (_f, paths, game) = channel("ohne", "sc-alpha-5.0.0", None);
        assert_eq!(read(&paths, Some(&game)), GameSwitch::Unknown);
        assert!(!GameSwitch::Unknown.blocks() && GameSwitch::Unknown.exists());
        // LIVE 4.10: no switch in the game, whatever the profile holds.
        let (_f, paths, game) =
            channel("live", "sc-alpha-4.10.0", Some(&ON.replace("value=\"1\"/>\n</", "value=\"0\"/>\n</")));
        assert_eq!(read(&paths, Some(&game)), GameSwitch::NoSwitch);
        assert!(!GameSwitch::NoSwitch.blocks() && !GameSwitch::NoSwitch.exists());
    }
}
