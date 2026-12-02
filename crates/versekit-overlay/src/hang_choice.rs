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

//! A window of VerseKit that does not answer, met by a second start or by the overlay that is to bring up the main
//! window: the player chooses between waiting and ending the old VerseKit (or its main window) and starting it anew.
//! Nothing is ended without that click (`versekit_core::hung_end`: first the request to close, then hard). Either
//! way the error log gets one entry.
//!
//! ⚠ Why: on 29.11.2026 VerseKit hung for a player and a second start seemed to wait without a word; only ending
//! the old one in the Task Manager helped. The way out is now one click.

use versekit_core::hung_end::Ending;

/// The label of a second start that met a window that does not answer.
pub const LABEL_START: &str = "haenger:zweitstart";
/// The label of an overlay whose main window does not answer.
pub const LABEL_MAIN: &str = "haenger:hauptfenster";

/// What the player chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Wait: nothing is ended.
    Wait,
    /// End the old one and start it anew.
    Restart,
}

/// What came of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The player waits.
    Waited,
    /// The old one was ended (as said) and started anew.
    Restarted(Ending),
    /// The old one could not be ended: nothing was started, the player was told.
    NotEnded,
}

/// Asks the player (`ask`); on [`Choice::Restart`] ends the old one (`end`), then starts anew (`start_anew`) or,
/// when it could not be ended, tells so (`not_ended`).
pub fn decide(
    ask: impl FnOnce() -> Choice,
    end: impl FnOnce() -> Ending,
    start_anew: impl FnOnce(),
    not_ended: impl FnOnce(),
) -> Outcome {
    match ask() {
        Choice::Wait => Outcome::Waited,
        Choice::Restart => {
            let ending = end();
            if ending.gone() {
                start_anew();
                Outcome::Restarted(ending)
            } else {
                not_ended();
                Outcome::NotEnded
            }
        }
    }
}

/// The line of the error log: what was met, then what the player chose and what came of it.
pub fn log_line(what: &str, outcome: Outcome) -> String {
    let done = match outcome {
        Outcome::Waited => "gewählt: warten".to_string(),
        Outcome::Restarted(ending) => format!("gewählt: beenden und neu starten ({})", ending.word()),
        Outcome::NotEnded => format!("gewählt: beenden und neu starten ({})", Ending::Failed.word()),
    };
    format!("{what}; {done}")
}

/// Asks the player in a message box of the system: Yes ends and starts anew, No waits (the default, so a quick
/// Enter ends nothing). Elsewhere than Windows the text is only shown and the player waits.
pub fn ask(title: &str, text: &str) -> Choice {
    let title = versekit_core::language::window_title(title);
    #[cfg(windows)]
    {
        if crate::win::ask_yes_no(&title, text) { Choice::Restart } else { Choice::Wait }
    }
    #[cfg(not(windows))]
    {
        versekit_core::notify::show(&title, text);
        Choice::Wait
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// What `decide` did with a player who chooses `choice` and an old one that ends as `ending`.
    fn decided(choice: Choice, ending: Ending) -> (Outcome, Vec<&'static str>) {
        let steps = RefCell::new(Vec::new());
        let outcome = decide(
            || {
                steps.borrow_mut().push("gefragt");
                choice
            },
            || {
                steps.borrow_mut().push("beendet");
                ending
            },
            || steps.borrow_mut().push("neu gestartet"),
            || steps.borrow_mut().push("gesagt: nicht beendet"),
        );
        (outcome, steps.into_inner())
    }

    #[test]
    fn nothing_is_ended_without_the_click_and_a_new_start_follows_only_an_end() {
        assert_eq!(decided(Choice::Wait, Ending::Killed), (Outcome::Waited, vec!["gefragt"]), "waiting ends nothing");
        assert_eq!(
            decided(Choice::Restart, Ending::Closed),
            (Outcome::Restarted(Ending::Closed), vec!["gefragt", "beendet", "neu gestartet"])
        );
        assert_eq!(
            decided(Choice::Restart, Ending::Killed),
            (Outcome::Restarted(Ending::Killed), vec!["gefragt", "beendet", "neu gestartet"])
        );
        assert_eq!(
            decided(Choice::Restart, Ending::Failed),
            (Outcome::NotEnded, vec!["gefragt", "beendet", "gesagt: nicht beendet"]),
            "no second VerseKit beside one that is still there"
        );
    }

    #[test]
    fn the_error_log_says_what_was_met_and_what_was_chosen() {
        let what = "Zweiter Start: das laufende VerseKit antwortet nicht";
        assert_eq!(log_line(what, Outcome::Waited), format!("{what}; gewählt: warten"));
        assert_eq!(
            log_line(what, Outcome::Restarted(Ending::Killed)),
            format!("{what}; gewählt: beenden und neu starten (hart beendet)")
        );
        assert_eq!(
            log_line(what, Outcome::NotEnded),
            format!("{what}; gewählt: beenden und neu starten (nicht beendet)")
        );
    }
}
