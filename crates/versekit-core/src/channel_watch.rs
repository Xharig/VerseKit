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

//! The channel switch: which channels are installed, which one the program follows, which one the game runs in, and
//! what to ask the player about it. The program never switches on its own; it only offers ([`Offer`]).

use std::path::Path;

use crate::game_start::{self, ENV_NO_PROCESS};
use crate::jsonio::{self, Newline, Value};
use crate::mission_log::GAME_IDLE_SEC;
use crate::paths::{CHANNEL_DATA_FOLDER, CHANNELS, Paths, TEST_CHANNELS};

/// The channel the player goes back to after a test channel.
pub const LIVE: &str = "LIVE";

/// The file in the data folder that holds what the player answered ("do not ask again", "keep the data").
const ANSWER_FILE: &str = "kanalfrage.txt";

/// The file in `Kanaele/<channel>` that holds the build the test channel had when it was followed last.
const BUILD_FILE: &str = "stand.txt";

/// An installed channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    pub name: String,
    pub folder: String,
}

/// The channels with a game in them, in the order of [`CHANNELS`].
pub fn installed(paths: &Paths) -> Vec<Installed> {
    paths
        .installed_channels()
        .into_iter()
        // A channel never started has no log yet: the program would go on reading the channel played last, so a
        // switch to it would not hold.
        .filter(|(_, folder, has_game)| *has_game && crate::paths::is_file(&paths.host.flavor.join(folder, "Game.log")))
        .map(|(name, folder, _)| Installed { name, folder })
        .collect()
}

/// The channel of the game folder the program follows; `None` without a game folder, for a folder that is named
/// like no channel, and for a folder fixed from outside (it cannot be switched).
pub fn current(paths: &Paths) -> Option<String> {
    if paths.given().game.is_some() {
        return None;
    }
    let folder = paths.game_folder()?;
    let name = paths.host.flavor.basename(folder.trim_end_matches(['/', '\\'])).to_uppercase();
    CHANNELS.contains(&name.as_str()).then_some(name)
}

/// Makes the game folder the one of the channel `name`. `false` when the channel is not installed or the settings
/// could not be written.
pub fn switch(paths: &Paths, name: &str) -> bool {
    let Some(channel) = installed(paths).into_iter().find(|channel| channel.name == name) else { return false };
    let done = paths.set_setting("spiel_ordner", Value::str(channel.folder.as_str()));
    paths.forget_channel_memos();
    done
}

/// The channel the game runs in, as far as it can be told: not while the process list says no game runs, else the
/// channel whose Game.log was written last, if that was within [`GAME_IDLE_SEC`].
pub fn running(paths: &Paths, process: Option<bool>) -> Option<String> {
    if process == Some(false) {
        return None;
    }
    let now = std::time::SystemTime::now();
    installed(paths)
        .into_iter()
        .filter_map(|channel| {
            let log = paths.game_log(Some(&channel.folder))?;
            let modified = std::fs::metadata(log).and_then(|meta| meta.modified()).ok()?;
            let age = now.duration_since(modified).map_or(0.0, |d| d.as_secs_f64());
            (age < GAME_IDLE_SEC).then_some((age, channel.name))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, name)| name)
}

/// The game process as [`running`] wants it; `None` where the environment switches the process list off.
pub fn process(paths: &Paths) -> Option<bool> {
    if paths.host.var(ENV_NO_PROCESS).is_some() { None } else { game_start::game_process() }
}

/// What to ask the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offer {
    /// The game runs in another channel than the one followed.
    Switch(String),
    /// The game of a test channel that was followed has ended: back to LIVE.
    Back,
}

impl Offer {
    /// The channel the offer switches to.
    pub fn target(&self) -> &str {
        match self {
            Offer::Switch(channel) => channel,
            Offer::Back => LIVE,
        }
    }

    fn token(&self) -> String {
        match self {
            Offer::Switch(channel) => format!("wechsel:{channel}"),
            Offer::Back => "zurueck".to_string(),
        }
    }
}

/// What [`Watch::step`] looks at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub installed: Vec<Installed>,
    pub current: Option<String>,
    pub running: Option<String>,
}

impl Look {
    pub fn of(paths: &Paths, process: Option<bool>) -> Look {
        Look { installed: installed(paths), current: current(paths), running: running(paths, process) }
    }
}

/// Follows the game over the looks of a program run. Each program (main window, overlay) has its own; the answers
/// are shared through the data folder, so a question answered in one is not asked in the other.
#[derive(Default)]
pub struct Watch {
    /// The running channel of the look before: a channel counts once two looks in a row agree.
    last: Option<String>,
    /// The test channel whose game ran while it was followed.
    played: Option<String>,
}

impl Watch {
    /// One look further; gives what to ask now.
    pub fn step(&mut self, paths: &Paths, look: &Look) -> Option<Offer> {
        let settled = look.running == self.last;
        self.last = look.running.clone();
        let current = look.current.as_deref()?;
        // A test channel followed: its build is noted, for the offer to clear its data later.
        if TEST_CHANNELS.contains(&current) {
            note_build(paths, current, look);
        }
        if !settled {
            return None;
        }
        let known = |name: &str| look.installed.iter().any(|channel| channel.name == name);
        let offer = match look.running.as_deref() {
            Some(running) => {
                if running == current && TEST_CHANNELS.contains(&current) {
                    self.played = Some(current.to_string());
                    // A new session of the test channel: going back is asked anew when it ends.
                    forget(paths, |token| token == Offer::Back.token());
                    None
                } else if running != current && known(running) {
                    self.played = None;
                    Some(Offer::Switch(running.to_string()))
                } else {
                    None
                }
            }
            None => {
                // The game is over: a later session asks about switching anew.
                forget(paths, |token| token.starts_with("wechsel:"));
                if self.played.as_deref() != Some(current) {
                    self.played = None;
                }
                (self.played.is_some() && known(LIVE)).then_some(Offer::Back)
            }
        };
        offer.filter(|offer| !answered(paths, &offer.token()))
    }

    /// The offer was answered with "do not ask again": not asked again until the game of that channel runs anew.
    pub fn dismiss(&mut self, paths: &Paths, offer: &Offer) {
        if *offer == Offer::Back {
            self.played = None;
        }
        remember(paths, &offer.token());
    }
}

fn answers(paths: &Paths) -> Vec<String> {
    std::fs::read_to_string(paths.app_file(ANSWER_FILE))
        .map(|text| text.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

fn answered(paths: &Paths, token: &str) -> bool {
    answers(paths).iter().any(|line| line == token)
}

fn write_answers(paths: &Paths, lines: &[String]) {
    let text = lines.iter().map(|line| format!("{line}\n")).collect::<String>();
    if let Err(error) = jsonio::write_text_atomic(&paths.app_file(ANSWER_FILE), &text, Newline::Keep) {
        crate::errors::record("channel_watch.answers", &error);
    }
}

fn remember(paths: &Paths, token: &str) {
    let mut lines = answers(paths);
    if !lines.iter().any(|line| line == token) {
        lines.push(token.to_string());
        write_answers(paths, &lines);
    }
}

fn forget(paths: &Paths, gone: impl Fn(&str) -> bool) {
    let mut lines = answers(paths);
    let before = lines.len();
    lines.retain(|line| !gone(line));
    if lines.len() != before {
        write_answers(paths, &lines);
    }
}

/// The build of the game in `folder` (the changelist of its `build_manifest.id`), `None` when it cannot be read.
pub fn build_of_folder(folder: &str) -> Option<String> {
    let text = std::fs::read_to_string(Path::new(folder).join("build_manifest.id")).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let number = value.get("Data")?.get("RequestedP4ChangeNum")?.as_str()?.trim();
    (!number.is_empty()).then(|| number.to_string())
}

fn build_file(paths: &Paths, channel: &str) -> String {
    paths.host.flavor.join_all(&paths.app_folder(), &[CHANNEL_DATA_FOLDER, channel, BUILD_FILE])
}

fn note_build(paths: &Paths, channel: &str, look: &Look) {
    let Some(build) = look.installed.iter().find(|c| c.name == channel).and_then(|c| build_of_folder(&c.folder)) else {
        return;
    };
    let file = build_file(paths, channel);
    if std::fs::read_to_string(&file).is_ok_and(|held| held.trim() == build) {
        return;
    }
    if let Some(parent) = Path::new(&file).parent() {
        paths.ensure_folder(&parent.to_string_lossy());
    }
    if let Err(error) = jsonio::write_text_atomic(&file, &build, Newline::Keep) {
        crate::errors::record("channel_watch.build", &error);
    }
}

/// The offer to clear the data of a test channel: LIVE is followed and has the build that the test channel had, and
/// that channel has data of its own. `(channel, build)`.
pub fn cleanup_offer(paths: &Paths) -> Option<(&'static str, String)> {
    if paths.test_channel().is_some() || current(paths).as_deref() != Some(LIVE) {
        return None;
    }
    let live = installed(paths).into_iter().find(|c| c.name == LIVE).and_then(|c| build_of_folder(&c.folder))?;
    paths.test_channels_with_data().into_iter().find_map(|channel| {
        let noted = std::fs::read_to_string(build_file(paths, channel)).ok()?;
        (noted.trim() == live && !answered(paths, &cleanup_token(channel, &live))).then(|| (channel, live.clone()))
    })
}

fn cleanup_token(channel: &str, build: &str) -> String {
    format!("daten:{channel}:{build}")
}

/// The player answered the offer of [`cleanup_offer`] (either way): that build is not asked about again.
pub fn answered_cleanup(paths: &Paths, channel: &str, build: &str) {
    remember(paths, &cleanup_token(channel, build));
}

#[cfg(test)]
mod tests;
