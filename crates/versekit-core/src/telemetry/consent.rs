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

//! The two lines of the `user.cfg` the Stream Deck needs from the game: the telemetry service and the game actions.
//! The player says yes once; while the game runs the writing is noted and done after it ended.

use crate::jsonio::Value;
use crate::paths::Paths;
use crate::telemetry::game_switch;
use crate::usercfg;

/// The setting that notes a yes of the player that is not written yet.
pub const SETTING_PENDING: &str = "telemetrie_freigabe_vorgemerkt";

/// Where the consent stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Consent {
    /// No game folder, or a game without telemetry.
    NoGame,
    /// Both lines stand in the `user.cfg`.
    Given,
    /// A line is missing.
    Missing,
    /// The player said yes; the lines are written after the game ended.
    Pending,
}

/// What came of a yes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Written now: it counts from the next start of the game.
    Written,
    /// Both lines stood there already.
    Already,
    /// The game is not quiet: noted for later.
    Pending,
    /// No game folder, or a game without telemetry: nothing to write.
    NoGame,
    /// The file could not be written; the reason in words.
    Failed(String),
}

/// The game folder where the lines belong.
fn folder(paths: &Paths) -> Option<String> {
    if !game_switch::read(paths, None).exists() {
        return None;
    }
    paths.game_folder()
}

/// Whether both lines stand in the `user.cfg` of `folder`.
fn lines_there(folder: &str) -> bool {
    usercfg::telemetry_is_on(folder) && usercfg::telemetry_actions_are_on(folder)
}

/// Where the consent stands now.
#[must_use]
pub fn state(paths: &Paths) -> Consent {
    let Some(folder) = folder(paths) else { return Consent::NoGame };
    if lines_there(&folder) {
        Consent::Given
    } else if paths.setting_bool(SETTING_PENDING, false) {
        Consent::Pending
    } else {
        Consent::Missing
    }
}

/// The player said yes: writes both lines, or notes them while the game is not quiet.
pub fn give(paths: &Paths) -> Outcome {
    let Some(folder) = folder(paths) else { return Outcome::NoGame };
    if lines_there(&folder) {
        forget(paths);
        return Outcome::Already;
    }
    match usercfg::telemetry_on(paths, &folder, true, false) {
        Ok(_) => {
            forget(paths);
            Outcome::Written
        }
        Err(usercfg::SetError::Write(crate::game_files::WriteError::Failed(error))) => {
            Outcome::Failed(crate::game_files::WriteError::Failed(error).reason())
        }
        Err(usercfg::SetError::Write(_)) => {
            paths.set_setting(SETTING_PENDING, Value::Bool(true));
            Outcome::Pending
        }
        Err(usercfg::SetError::Bad(bad)) => {
            let numbers: Vec<String> = bad.iter().take(5).map(|(number, _)| number.to_string()).collect();
            let numbers = crate::language::Arg::from(numbers.join(", ").as_str());
            Outcome::Failed(crate::language::tf("s_uc_fehler", &[("0", numbers)]))
        }
    }
}

/// Writes what was noted, once the game is quiet. `None` where nothing is noted.
pub fn write_noted(paths: &Paths) -> Option<Outcome> {
    paths.setting_bool(SETTING_PENDING, false).then(|| give(paths))
}

/// Takes the note back.
pub fn forget(paths: &Paths) {
    if paths.setting_bool(SETTING_PENDING, false) {
        paths.set_setting(SETTING_PENDING, Value::Bool(false));
    }
}

#[cfg(test)]
mod tests;
