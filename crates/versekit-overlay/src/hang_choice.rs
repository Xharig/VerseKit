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

/// The switch that makes a start of the program the window of the question: title, text and the two button labels
/// follow as the next four arguments, the answer is the exit code ([`RESTART_CODE`]).
pub const SWITCH: &str = "--haenger-frage";
/// The exit code of the window when the player chose to end the old one and start anew; every other end waits.
pub const RESTART_CODE: i32 = 10;

/// What the player chose, from the exit code of the window of the question: only [`RESTART_CODE`] restarts, so a
/// window that crashed, was closed or could not be started ends nothing.
pub fn choice_of_exit(code: Option<i32>) -> Choice {
    if code == Some(RESTART_CODE) { Choice::Restart } else { Choice::Wait }
}

/// The arguments that start the window of the question: the switch, the four texts, and the data folder of the
/// run (`--daten <folder>`) when `own_args` name one, so the window reads the look of the same data.
pub fn window_args(title: &str, text: &str, wait: &str, restart: &str, own_args: &[String]) -> Vec<String> {
    let mut args: Vec<String> = [SWITCH, title, text, wait, restart].map(str::to_string).into();
    if let Some(at) = own_args.iter().position(|a| a == "--daten")
        && let Some(folder) = own_args.get(at + 1)
    {
        args.extend(["--daten".to_string(), folder.clone()]);
    }
    args
}

/// Asks the player in a window of the program (this same file started with [`SWITCH`]) with two buttons labelled in
/// the language of the program: "Warten" is the way out of the window and stays unless the other is pressed, so a
/// quick Esc ends nothing. When the window cannot be started the player waits.
pub fn ask(title: &str, text: &str) -> Choice {
    use versekit_core::language::t;
    let title = versekit_core::language::window_title(title);
    let own_args: Vec<String> = std::env::args().skip(1).collect();
    let args = window_args(&title, text, &t("haengt_warten"), &t("haengt_beenden_neu"), &own_args);
    let status = std::env::current_exe().and_then(|program| std::process::Command::new(program).args(args).status());
    choice_of_exit(status.ok().and_then(|status| status.code()))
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
    fn only_the_restart_code_restarts_and_every_other_end_waits() {
        assert_eq!(choice_of_exit(Some(RESTART_CODE)), Choice::Restart);
        for code in [Some(0), Some(1), Some(-1), Some(RESTART_CODE + 1), None] {
            assert_eq!(choice_of_exit(code), Choice::Wait, "{code:?}");
        }
    }

    #[test]
    fn the_window_gets_its_texts_in_order_and_the_data_folder_of_the_run() {
        let own = |list: &[&str]| list.iter().map(|a| (*a).to_string()).collect::<Vec<_>>();
        assert_eq!(
            window_args("Titel", "Text", "Warten", "Neu", &own(&["--hauptfenster"])),
            own(&[SWITCH, "Titel", "Text", "Warten", "Neu"])
        );
        assert_eq!(
            window_args("T", "X", "W", "N", &own(&["--daten", "C:/kopie", "--hauptfenster"])),
            own(&[SWITCH, "T", "X", "W", "N", "--daten", "C:/kopie"])
        );
        assert_eq!(window_args("T", "X", "W", "N", &own(&["--daten"])).len(), 5, "a switch without a folder");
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
