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

//! VerseKit: ONE program file for the overlay and the main window, as 4.12 is one program.
//!
//! A start without a switch runs the overlay above the game on the user's own data. The overlay starts this
//! same file again as the main window (`--hauptfenster`) when the player asks for it (the gear, the tray icon,
//! the hotkey, a second start of the program). A second start of the program asks the running overlay for the
//! main window and ends; the overlay carries the single instance.
//!
//! `--daten <folder>` runs everything on a copy of the data (writing inside `<folder>` only), as the overlay
//! and the preview do; without `--daten` the program reads and writes the user's own files. All other
//! switches are those of the overlay (see the library `versekit_overlay`).
//!
//! The decision is made before anything is built: the main window and the overlay each need the main thread
//! of a process for their own window loop.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod first_backup_window;
mod hang_window;
mod learn_window;
mod main_window;
mod updates;

use first_backup_window::Gate;

/// The switch that makes this process the main window; the overlay passes it when it starts the program.
const MAIN_WINDOW: &str = "--hauptfenster";
/// The switch that makes this process the small window for teaching the digits; the overlay passes it.
const LEARN_WINDOW: &str = "--anlernen";
/// The main window of a start that is not set up yet: it opens with the assistant and starts the overlay when
/// the assistant has run to its end.
pub(crate) const FIRST_START: &str = "--erster-start";
/// The overlay the main window starts (the end of the assistant, a restart): the main window holds the single
/// instance then, and the overlay goes on beside it instead of bringing it to the front.
pub(crate) const BY_MAIN_WINDOW: &str = "--vom-hauptfenster";
/// The overlay the main window starts after a switch of the data folder opens the main window again: the player
/// asked for the restart there.
pub(crate) const REOPEN_MAIN_WINDOW: &str = "--hauptfenster-wieder";

/// Does the start ask to open the main window again ([`REOPEN_MAIN_WINDOW`])?
pub(crate) fn reopens_main_window(args: &[String]) -> bool {
    args.iter().any(|a| a == REOPEN_MAIN_WINDOW)
}

/// Does the assistant have to run before anything else (`versekit_core::setup::needed`)? On a copy of the data
/// writing is locked to the copy first: asking whether the data folder can be written writes a trial file.
fn first_start(data: Option<&str>) -> bool {
    // ⚠ Not for a data folder that is gone: the assistant would set the program up in a new, empty one, and the
    // notice that the data were not found would never be seen.
    run_paths(data).is_some_and(|p| p.storage_lost().is_none() && versekit_core::setup::needed(&p))
}

/// Whether this start works on the player's own data and so takes part in the rule that the player build and the
/// test build never run together: not a run on a copy of the data, not a self-check, not a data folder named from
/// outside.
fn on_own_data(args: &[String]) -> bool {
    data_folder(args).is_none() && !custom_home() && !args.iter().any(|a| a == "--probe")
}

/// Holds the default data folder back on a new computer ([`versekit_core::first_run::hold`]); only for a start
/// on the player's own data. True while it is held.
fn hold_back_if_new(args: &[String], paths: impl FnOnce(Option<&str>) -> Option<versekit_core::paths::Paths>) -> bool {
    on_own_data(args) && paths(None).is_some_and(|p| versekit_core::first_run::hold(&p))
}

/// The hold of this build ([`versekit_core::edition::claim`]) for a start on the player's own data; `Err` with the
/// build that runs after `tell` told the player. `live_program_runs` asks for a build players get that holds no lock
/// file (an installed version from before the lock files): it counts as that build running, for the test build.
/// A start on a copy of the data holds nothing.
fn hold_edition(
    args: &[String],
    claim: impl FnOnce() -> Result<versekit_core::edition::Claim, versekit_core::edition::Edition>,
    live_program_runs: impl FnOnce() -> bool,
    tell: impl FnOnce(versekit_core::edition::Edition),
) -> Result<Option<versekit_core::edition::Claim>, versekit_core::edition::Edition> {
    if !on_own_data(args) {
        return Ok(None);
    }
    match claim() {
        Ok(hold) if live_program_runs() => {
            // The hold goes with this refused start.
            drop(hold);
            tell(versekit_core::edition::Edition::Live);
            Err(versekit_core::edition::Edition::Live)
        }
        Ok(hold) => Ok(Some(hold)),
        Err(running) => {
            tell(running);
            Err(running)
        }
    }
}

/// Tells the player that the other build runs ([`versekit_core::edition::Edition::running_keys`]).
fn tell_edition_runs(running: versekit_core::edition::Edition) {
    let (title, text) = running.running_keys();
    versekit_overlay::tell_with_title(&versekit_core::language::t(title), &versekit_core::language::t(text));
}

/// The test build writes a backup of the player's own data before anything else is written; `true` when the start
/// goes on: no data to keep, or the backup is made. When it cannot be made `tell` gets the reason and the start ends.
/// The player build and a run on a copy of the data make none.
fn back_up_before_test_start(
    args: &[String],
    test_build: bool,
    make: impl FnOnce() -> Result<String, versekit_core::backup::WriteError>,
    tell: impl FnOnce(String),
) -> bool {
    use versekit_core::backup::WriteError;
    if !test_build || !on_own_data(args) {
        return true;
    }
    match make() {
        Ok(_) | Err(WriteError::Empty) => true,
        Err(WriteError::Failed(reason)) => {
            tell(reason);
            false
        }
    }
}

/// Tells the player that the test build did not start for want of its backup.
fn tell_test_backup_missing(reason: String) {
    use versekit_core::language::{Arg, t, tf};
    let text = tf("s_fassung_sicherung_fehlt", &[("0", Arg::from(reason))]);
    versekit_overlay::tell_with_title(&t("s_fassung_sicherung_titel"), &text);
}

/// The paths of the run: the copy of the data after `--daten` (writing locked to it first), else the user's own.
fn run_paths(data: Option<&str>) -> Option<versekit_core::paths::Paths> {
    use versekit_core::paths::{Host, Paths};
    match data {
        Some(root) => {
            versekit_core::writeguard::deny(true);
            versekit_core::writeguard::allow_under(Some(root));
            Paths::for_copy(Host::current(), root)
        }
        None => Some(Paths::new(Host::current())),
    }
}

/// Gives the data folder under an earlier name the current one where that is safe
/// (`Paths::rename_to_current_name`), copies the files an older version kept in the hidden folder into a data
/// folder without a collection, and
/// brings own files dragged into the data folder by hand to their places (`Paths::migrate`,
/// `Paths::tidy_storage`), removes the explanatory lines of the settings file
/// (`Paths::drop_explanation_lines`) and moves the choice of a translation that is no longer offered to the one
/// that takes its place (`translation::retire_sources`). Returns the message about the rename and the copied
/// files, if there is one.
fn take_in_older_files(data: Option<&str>) -> Option<String> {
    use versekit_core::language::{Arg, tf};
    let paths = run_paths(data)?;
    // First of all: the data folder under an earlier name gets the current one where that is safe (on the
    // player's own data only, `Paths::rename_to_current_name`).
    let renamed = paths.rename_to_current_name();
    let copied = if paths.migration_needed() { paths.migrate() } else { 0 };
    paths.tidy_storage(None);
    paths.drop_explanation_lines();
    versekit_core::translation::retire_sources(&paths);
    let mut notes: Vec<String> = paths.rename_notice(&renamed).into_iter().collect();
    // A data folder the pointers name and that is not there: said, not made anew (`Paths::storage_lost`).
    notes.extend(paths.lost_message());
    if copied > 0 {
        notes.push(tf("umzug_fertig", &[("0", Arg::from(copied)), ("1", Arg::Text(paths.app_folder()))]));
    }
    // The player build takes back what earlier versions wrote for the channels it does not know (once).
    #[cfg(not(feature = "test-build"))]
    versekit_core::game_texts::retired::run(&paths);
    (!notes.is_empty()).then(|| notes.join(" "))
}

/// A backup of the player's own data when the version that runs is not the one that ran last
/// (`version_change::back_up_on_change`): in both directions, before anything is renamed, moved or rewritten. `None`
/// when it is made, not needed, or not for this start (the self-check, a copy of the data, a data folder named from
/// outside); the sentence for the player when it could not be made.
fn back_up_on_version_change(check: bool, data: Option<&str>) -> Option<String> {
    use versekit_core::language::{Arg, tf};
    use versekit_core::version_change::{Change, back_up_on_change};
    if check || data.is_some() || custom_home() {
        return None;
    }
    let paths = run_paths(None)?;
    match back_up_on_change(&paths, versekit_core::edition::VERSION) {
        Change::Failed(reason) => Some(tf("vw_sicherung_fehlt", &[("0", Arg::from(reason))])),
        // A player of an older version keeps the hotkeys he had.
        Change::BackedUp { previous, .. } => {
            versekit_core::overlay::keep_old_hotkeys(&paths, previous.as_deref());
            None
        }
        Change::Same | Change::NoData => None,
    }
}

/// The older files are taken in (`take_in`) only when the backup of a change of version did not fail: `failed` is
/// its sentence. A failed backup leaves everything where it is, and the sentence is what the player is told.
fn take_in_after_backup(failed: Option<String>, take_in: impl FnOnce() -> Option<String>) -> Option<String> {
    match failed {
        Some(sentence) => Some(sentence),
        None => take_in(),
    }
}

fn main() -> eframe::Result {
    // A start after a lost graphics device waits for the program before it to be gone (`renderer::take_switch`).
    let args = versekit_ui::renderer::take_switch(std::env::args().skip(1).collect(), |pid| {
        versekit_core::update_run::pid_alive(i64::from(pid))
    });
    // ⚠ A `--daten` that does not arrive (misspelled, no value) must not turn into a run on the player's own
    // data: the start with the system and the real files would be touched by a test run.
    if refuses(&args) {
        return Ok(());
    }
    // A computer with nothing of the program yet: from here on nothing is written under Documents until the
    // player has said in the assistant where the data lie. Before everything that may ask for a setting.
    let fresh = hold_back_if_new(&args, run_paths);
    // The uninstaller's look at the own data and their removal: no window, no diagnostics, only the exit code.
    if let Some(at) = args.iter().position(|a| a == versekit_core::data_removal::PLACES_SWITCH) {
        std::process::exit(name_own_data(data_folder(&args), args.get(at + 1).map(String::as_str)));
    }
    if let Some(at) = args.iter().position(|a| a == versekit_core::data_removal::BACKUP_SWITCH) {
        std::process::exit(back_up_own_data(data_folder(&args), args.get(at + 1).map(String::as_str)));
    }
    if args.iter().any(|a| a == versekit_core::data_removal::SWITCH) {
        std::process::exit(remove_own_data(data_folder(&args)));
    }
    // The question about a VerseKit that does not answer: only a window, its answer is the exit code. Before
    // anything that claims the single instance, because it is asked by the start that found the old one.
    if args.iter().any(|a| a == versekit_overlay::hang_choice::SWITCH) {
        std::process::exit(hang_window::run(&args));
    }
    // The player build and the test build never run at the same time on the player's own data: a start while the
    // other runs says so and ends. The hold lasts as long as this process.
    let Ok(_edition_hold) = hold_edition(
        &args,
        versekit_core::edition::claim,
        versekit_core::edition::live_program_runs,
        tell_edition_runs,
    ) else {
        return Ok(());
    };
    // One program per data folder: a start on another copy of the data is a program of its own, and neither
    // finds the windows of the other.
    let home = versekit_core::envvars::process_var(versekit_core::envvars::ENV_HOME);
    versekit_core::window_signal::bind(&run_key(&args, home.as_deref()));
    // The windows the overlay starts come after its backup of the first start; one started by hand gets it too.
    let windows = [MAIN_WINDOW, LEARN_WINDOW];
    // Nothing to back up and no place for diagnostics on a new computer.
    if !fresh && args.iter().any(|a| windows.contains(&a.as_str())) {
        let gate = || first_backup_window::gate(data_folder(&args), versekit_core::edition::VERSION);
        let diagnose = || {
            if let Some(role) = role_of(&args) {
                start_diagnostics(role, data_folder(&args));
            }
        };
        if window_start(gate, diagnose) == Gate::Quit {
            return Ok(());
        }
    }
    // A window started by hand on a new computer is the assistant too.
    if fresh && args.iter().any(|a| windows.contains(&a.as_str())) {
        let mut own = main_window_args(data_folder(&args));
        own.push(FIRST_START.to_string());
        return main_window::run(&own);
    }
    if args.iter().any(|a| a == MAIN_WINDOW) {
        return main_window::run(&args);
    }
    // The small window for teaching the digits, which the overlay opens above the game.
    if args.iter().any(|a| a == LEARN_WINDOW) {
        return learn_window::run(&args);
    }
    let by_main_window = args.iter().any(|a| a == BY_MAIN_WINDOW);
    let reopen_main = reopens_main_window(&args);
    let kind = StartKind::from_args(&args);
    let role = role_of(&args);
    let args_for_edition = args.clone();
    let mut overlay = versekit_overlay::Args::parse(args);
    // One run on this desktop only: a start while the program runs hands over (the overlay brings up the main
    // window) and ends, also while the setup assistant or the window of the backup of a first start is open and the
    // overlay not there yet (that window comes to the front); a window that does not answer is told to the player.
    // A start of the program is always on data: the copy after `--daten`, else the player's own.
    let log_to = versekit_overlay::LogTo::Data(overlay.data.as_deref());
    if overlay.probe.is_none() && versekit_overlay::already_running(by_main_window, log_to) {
        return Ok(());
    }
    // Straight to the assistant: everything below reads or keeps data, and there is none.
    if fresh && overlay.probe.is_none() {
        let mut own = main_window_args(overlay.data.as_deref());
        own.push(FIRST_START.to_string());
        return main_window::run(&own);
    }
    // ⚠⚠ Before anything of this program writes into the data (the diagnostics, the assistant's look whether the
    // folder can be written, the settings, the start with the system, the overlay): a backup of what the older
    // version left. The self-check has its own data and is left out. Only the start that goes on sets up its
    // diagnostics: a start that hands over must not set aside the files of the running overlay.
    // The test build keeps a backup of the data first, at every start that goes on.
    let backed_up_first = back_up_before_test_start(
        &args_for_edition,
        versekit_core::edition::IS_TEST_BUILD,
        || {
            let paths = versekit_core::paths::Paths::new(versekit_core::paths::Host::current());
            versekit_core::backup::write_before_test_start(&paths, versekit_core::edition::VERSION)
        },
        tell_test_backup_missing,
    );
    if !backed_up_first {
        return Ok(());
    }
    let check = overlay.probe.is_some();
    let data = overlay.data.clone();
    let mut taken_in = None;
    let start = overlay_start(
        check,
        || first_backup_window::gate(data.as_deref(), versekit_core::edition::VERSION),
        || {
            // After the backup and before the look whether the program is set up: the data of an older version
            // that lie elsewhere, and files dragged in by hand, are where the program reads them.
            // ⚠ The backup of a change of version comes before anything is renamed or moved.
            taken_in = take_in_after_backup(back_up_on_version_change(check, data.as_deref()), || {
                take_in_older_files(data.as_deref())
            });
            first_start(data.as_deref())
        },
        || {
            if let Some(role) = role {
                start_diagnostics(role, data.as_deref());
            }
            // What the look for a running start noted, now that the trail takes it (the assistant too).
            versekit_overlay::trail_start_notes();
        },
    );
    let backed_up = match start {
        OverlayStart::Quit => return Ok(()),
        // A program that is not set up yet starts with the assistant in the main window (as 4.12 does before the
        // overlay is built); the overlay follows when the assistant has run to its end.
        OverlayStart::Assistant => {
            let mut own = main_window_args(overlay.data.as_deref());
            own.push(FIRST_START.to_string());
            return main_window::run(&own);
        }
        OverlayStart::Overlay { backed_up } => backed_up,
    };
    if taken_in.is_some() {
        overlay.notice = taken_in;
    }
    let own_run = begin_own_run(
        &mut overlay,
        versekit_core::autostart::real().as_ref(),
        &autostart_command(&[]),
        custom_home(),
        versekit_core::paths::Host::current(),
        versekit_core::edition::VERSION,
    );
    let mut after_update_start = false;
    if own_run {
        after_update_start = after_update(
            &mut overlay,
            &versekit_core::paths::Paths::new(versekit_core::paths::Host::current()),
            versekit_core::edition::VERSION,
            &std::env::temp_dir(),
        );
        updates::spawn(versekit_core::edition::VERSION);
        align_telemetry_variable(versekit_core::paths::Host::current());
        // The backups written by themselves: one at the first start of a day, one after every end of the game.
        versekit_core::backup_auto::spawn(
            versekit_core::paths::Paths::new(versekit_core::paths::Host::current()),
            versekit_core::edition::VERSION,
        );
    }
    // A backup made right now is told in the main window: it opens on the overview. A restart the player asked
    // for in the main window opens it again too.
    if backed_up || reopen_main {
        overlay.open_overview = true;
    }
    // A start by hand opens the main window by itself, unless the player switched that off.
    let kind = StartKind {
        check,
        after_update: after_update_start,
        after_loss: versekit_ui::renderer::started_after_loss(),
        ..kind
    };
    let data = overlay.data.clone();
    open_main_window_at_start(&mut overlay, kind, || main_window_wanted(data.as_deref()));
    // The catalog of the shops follows the patch and the range of goods in the process that runs all the time.
    if overlay.probe.is_none()
        && (overlay.real || overlay.data.is_some())
        && let Some(paths) = run_paths(overlay.data.as_deref())
    {
        versekit_ui::trade::start_catalog_sync(&paths);
        // The book of the game telemetry (balance, flights, deaths) is kept by the process that runs all the time;
        // it reads nothing while the game serves no telemetry.
        let balance = versekit_ui::finance_telemetry::listener(&paths);
        versekit_core::telemetry_book::service::spawn(paths, balance);
    }
    // The overlay starts this very file as the main window, on the same data.
    if overlay.main_program.is_none()
        && let Ok(own) = std::env::current_exe()
    {
        overlay.main_program = Some(own);
        overlay.main_args = main_window_args(overlay.data.as_deref());
    }
    let ended = versekit_overlay::run(overlay);
    // The steps of counting still pending are done before the process ends, for a limited time.
    versekit_core::usage::finish(versekit_core::usage::FINISH_WAIT);
    versekit_core::late_write::finish(versekit_core::late_write::FINISH_WAIT);
    // The player ended the program: an update on offer comes now, while the game is closed (the installer of
    // Windows, without a window). Whoever runs the program only with the game would otherwise never get one. Not
    // when the program ended itself (an update handed over, a restart asked for by the main window).
    if own_run && ended.is_ok() && versekit_overlay::ended_by_player() {
        updates::install_at_exit(versekit_core::edition::VERSION);
    }
    ended
}

/// Writes the places of the own data of the run (`data_removal::places`) into `target`, one per line, for the
/// uninstaller's question. Returns 0, or `EXIT_REFUSED` when nothing may be removed or the file cannot be written.
fn name_own_data(data: Option<&str>, target: Option<&str>) -> i32 {
    use versekit_core::data_removal::{self, EXIT_REFUSED};
    let (Some(paths), Some(target)) = (run_paths(data), target.filter(|t| !t.starts_with("--"))) else {
        return EXIT_REFUSED;
    };
    match data_removal::places(&paths) {
        // The file lies in the uninstaller's own temporary folder, outside the data.
        Ok(places) => match std::fs::write(target, data_removal::places_text(&places)) {
            Ok(()) => 0,
            Err(_) => EXIT_REFUSED,
        },
        Err(_) => EXIT_REFUSED,
    }
}

/// Makes the backups before the removal (`data_removal::backups_before_removal`) and writes the full path of each
/// file, one per line, into `result`, a file of the uninstaller's own temporary folder. Returns the exit code of the
/// switch.
fn back_up_own_data(data: Option<&str>, result: Option<&str>) -> i32 {
    use versekit_core::data_removal::{self, EXIT_REFUSED};
    let (Some(paths), Some(result)) = (run_paths(data), result.filter(|t| !t.starts_with("--"))) else {
        return EXIT_REFUSED;
    };
    match data_removal::backups_before_removal(&paths, versekit_core::edition::VERSION) {
        Ok(files) => match std::fs::write(result, files.join("\r\n")) {
            Ok(()) => 0,
            Err(_) => EXIT_REFUSED,
        },
        Err(failure) => failure.exit_code(),
    }
}

/// Removes the own data of the run (`data_removal::remove`): the copy after `--daten` (writing locked to it), else
/// the user's own data. Returns the exit code of the switch.
fn remove_own_data(data: Option<&str>) -> i32 {
    use versekit_core::data_removal::{self, EXIT_REFUSED};
    let Some(paths) = run_paths(data) else { return EXIT_REFUSED };
    match data_removal::remove(&paths) {
        Ok(removal) => removal.exit_code(),
        Err(_) => EXIT_REFUSED,
    }
}

/// What a window started by the overlay (or by hand) does before it is built: the backup of what the older version
/// left (`gate`), then its diagnostics (`diagnose`), which set aside and open files in the data. Nothing after a
/// `Quit`.
fn window_start(gate: impl FnOnce() -> Gate, diagnose: impl FnOnce()) -> Gate {
    let gate = gate();
    if gate != Gate::Quit {
        diagnose();
    }
    gate
}

/// How the start of the overlay goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OverlayStart {
    /// The player ended the program at the backup.
    Quit,
    /// The assistant of a first start, without diagnostics.
    Assistant,
    /// The overlay; `backed_up` when the backup was made right now.
    Overlay { backed_up: bool },
}

/// The start of the overlay before it is built, in this order: the backup (`gate`, not for the self-check
/// `check`), the look whether the assistant has to run (`first_start`, not for the self-check), the diagnostics
/// (`diagnose`). The assistant gets no diagnostics: it runs before the player picked the data folder, and its files
/// would stay behind in the default folder.
fn overlay_start(
    check: bool,
    gate: impl FnOnce() -> Gate,
    first_start: impl FnOnce() -> bool,
    diagnose: impl FnOnce(),
) -> OverlayStart {
    let backed_up = if check {
        false
    } else {
        match gate() {
            Gate::Quit => return OverlayStart::Quit,
            Gate::Go { written } => written,
        }
    };
    if !check && first_start() {
        return OverlayStart::Assistant;
    }
    diagnose();
    OverlayStart::Overlay { backed_up }
}

/// The process of the program a start becomes (`diagnostics::Role`), or `None` for a run without diagnostics: the
/// self-check (`--probe`), which has its own data and its own checks.
fn role_of(args: &[String]) -> Option<versekit_core::diagnostics::Role> {
    use versekit_core::diagnostics::Role;
    if args.iter().any(|a| a == MAIN_WINDOW) {
        Some(Role::Main)
    } else if args.iter().any(|a| a == LEARN_WINDOW) {
        Some(Role::Learn)
    } else if args.iter().any(|a| a == "--probe") {
        None
    } else {
        Some(Role::Overlay)
    }
}

/// Sets up the error log, the crash file and the start trail of this process (`diagnostics::init_for`) on the data
/// of the run: the copy after `--daten` (writing locked to it first, as the run does), else the user's own data.
/// False if they cannot be found or were set up already.
fn start_diagnostics(role: versekit_core::diagnostics::Role, data: Option<&str>) -> bool {
    use versekit_core::paths::{Host, Paths};
    let paths = match data {
        Some(root) => {
            versekit_core::writeguard::deny(true);
            versekit_core::writeguard::allow_under(Some(root));
            Paths::for_copy(Host::current(), root)
        }
        None => Some(Paths::new(Host::current())),
    };
    let Some(paths) = paths else { return false };
    // The player's own UEX token for the requests of this process; a copy of the data loads none.
    versekit_core::uex_token::start(&paths);
    versekit_core::telemetry::passphrase::start(&paths);
    let ready = versekit_core::diagnostics::init_for(Box::leak(Box::new(paths)), role, versekit_core::edition::VERSION);
    if ready {
        // The windows of this process are drawn on this thread: a hang of theirs goes into the error log.
        versekit_core::hang_guard::watch_windows_of_this_thread(role.name());
    }
    ready
}

/// The key of the run (`window_signal::key_for`): the copy of the data after `--daten`, else the data folder of
/// the variable `home`, else the user's own data. The overlay and the main window of one run get the same.
fn run_key(args: &[String], home: Option<&str>) -> String {
    let data = args.iter().position(|a| a == "--daten").and_then(|at| args.get(at + 1));
    versekit_core::window_signal::key_for(data.map(String::as_str), home)
}

/// The copy of the data after `--daten`, if one is named.
fn data_folder(args: &[String]) -> Option<&str> {
    args.iter().position(|a| a == "--daten").and_then(|at| args.get(at + 1)).map(String::as_str)
}

/// Does the start refuse to run? Yes when it names a data folder that does not arrive (`--daten` misspelled,
/// without a value): the run would otherwise work on the player's own data.
fn refuses(args: &[String]) -> bool {
    args.iter().any(|a| a.to_lowercase().starts_with("--daten")) && !named_data_folder(args)
}

/// Does every `--daten` in `args` have a folder after it (the exact switch)?
fn named_data_folder(args: &[String]) -> bool {
    args.iter().enumerate().filter(|(_, a)| a.to_lowercase().starts_with("--daten")).all(|(at, a)| {
        a == "--daten" && args.get(at + 1).is_some_and(|folder| !folder.is_empty() && !folder.starts_with("--"))
    })
}

/// Is the data folder named from outside (the variable for test runs and special cases)? Then the run is not
/// the player's own, whatever the switches say.
pub(crate) fn custom_home() -> bool {
    versekit_core::envvars::process_var(versekit_core::envvars::ENV_HOME).is_some()
}

/// Without a copy of the data and without the self-check the program works on the user's own data: the
/// overlay reads and writes the real files, and the start with the system that 4.12 set up goes over to the
/// new name (the old entry goes). ⚠ Only here: a run on a copy (`--daten`), a self-check, or a data folder
/// named from outside (`custom_home`) never touches the start with the system of the player. Returns whether
/// it is the player's own data.
fn take_over_own_data(
    overlay: &mut versekit_overlay::Args,
    store: &dyn versekit_core::autostart::Store,
    command: &str,
    custom_home: bool,
) -> bool {
    if overlay.data.is_some() || overlay.probe.is_some() {
        return false;
    }
    overlay.real = true;
    if custom_home {
        return false;
    }
    versekit_core::autostart::migrate(store, command);
    versekit_core::autostart::repoint(store, command);
    // An entry from before the switch gets it now, so that the next start with the system is told from one by hand.
    versekit_core::autostart::add_system_start(store);
    true
}

/// What the start does for the player's own data, and only for it: the real files, the start with the system
/// of 4.12 taken over ([`take_over_own_data`]), and once a day "the program runs", on unless the player
/// switches it off (`usage::SETTING`) or `VERSEKIT_NO_NET` is set. Not for a copy of the data, a check, or a data
/// folder named from outside.
fn begin_own_run(
    overlay: &mut versekit_overlay::Args,
    store: &dyn versekit_core::autostart::Store,
    command: &str,
    custom_home: bool,
    host: versekit_core::paths::Host,
    version: &str,
) -> bool {
    let own = take_over_own_data(overlay, store, command, custom_home);
    if own {
        versekit_core::desktop_entry::follow(&host);
        // Every installation counts, also one that does not take part in the usage report.
        versekit_core::active_count::spawn(versekit_core::paths::Paths::new(host.clone()), version);
        start_usage(host, version);
    }
    own
}

/// The variable that makes the game serve its telemetry, set as the switch "Spieltelemetrie lesen" wants it
/// (`telemetry::variable::at_start`), on a thread of its own: telling the running programs may take a moment.
fn align_telemetry_variable(host: versekit_core::paths::Host) {
    use versekit_core::telemetry::variable;
    let env = variable::for_host(&host);
    let paths = versekit_core::paths::Paths::new(host);
    let _ = std::thread::Builder::new().name("telemetrie-variable".into()).spawn(move || {
        variable::at_start(&paths, env.as_ref());
    });
}

/// The daily report "the program runs" with the counters of the pages (they are kept in a file by the main
/// window, which another process of this program draws): started with the overlay, which is the part that
/// runs all the time, so a day without the main window is reported too.
fn start_usage(host: versekit_core::paths::Host, version: &str) {
    use versekit_core::paths::Paths;
    use versekit_core::usage::{PageUsage, spawn_ping};
    let paths = Paths::new(host);
    let usage = std::sync::Arc::new(PageUsage::new(Paths::new(paths.host.clone()), version));
    spawn_ping(paths, usage);
}

/// At the start on the player's own data: what became of the last update, the leftovers of an update in the
/// temporary folder `temp`, and the installers fetched before (`updater::installer_folder`). The outcome goes to the overlay as a message of the system; the main window
/// opens after an update that asks for it. A failed automatic update is remembered, so that it is not tried
/// again at once. ⚠ The jump from 4.12 is not told in this version (it comes with 5.1), only cleaned up.
/// Returns whether this start follows an update (there is an outcome): that start is no start by hand.
fn after_update(
    overlay: &mut versekit_overlay::Args,
    paths: &versekit_core::paths::Paths,
    version: &str,
    temp: &std::path::Path,
) -> bool {
    use versekit_core::{update_run, updater};
    let now = updater::now();
    let outcome = update_run::evaluate(paths, version, now);
    update_run::remove_leftovers(temp);
    // The run mark is left only while an update runs: its installer stays.
    let running = update_run::read_run(paths).map(|run| std::path::PathBuf::from(run.installer));
    update_run::remove_fetched(&updater::installer_folder(paths), running.as_deref(), now);
    let Some(outcome) = outcome else { return false };
    update_run::remember_failure(paths, &outcome, now);
    if outcome.from_previous_program() {
        return true;
    }
    overlay.notice = Some(outcome.message());
    overlay.open_overview = update_run::should_open_window(Some(&outcome));
    true
}

/// What the start with the system runs: this very program (an AppImage starts that file), with `arguments`
/// (`desktop_entry::run_arguments`: the copy of the data of the run, none on the user's own data) and the switch
/// that tells the start with the system from a start by hand (`autostart::SYSTEM_START`).
pub(crate) fn autostart_command(arguments: &[String]) -> String {
    let program = std::env::current_exe().unwrap_or_default();
    let mut all = arguments.to_vec();
    all.push(versekit_core::autostart::SYSTEM_START.to_string());
    versekit_core::autostart::command(&program, std::env::var("APPIMAGE").ok().as_deref(), &all)
}

/// How a start of the overlay came about, for the question whether the main window opens by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct StartKind {
    /// The system started it (`autostart::SYSTEM_START`), not the player.
    system: bool,
    /// The main window started it (the end of the assistant, a restart): that window is open already.
    by_main_window: bool,
    /// The self-check.
    check: bool,
    /// The start follows an update: the outcome of the update decides about the window (`after_update`).
    after_update: bool,
    /// The program started anew after its graphics device was lost: a main window that was open starts anew by itself.
    after_loss: bool,
}

impl StartKind {
    /// What the switches of the start say (the self-check and the update are known later).
    fn from_args(args: &[String]) -> StartKind {
        StartKind {
            system: args.iter().any(|a| a == versekit_core::autostart::SYSTEM_START),
            by_main_window: args.iter().any(|a| a == BY_MAIN_WINDOW),
            ..StartKind::default()
        }
    }

    /// Does the start open the main window by itself? Only a start by hand does, and only if the player wants it
    /// (`wanted` is asked last, so a start that cannot open it does not read the settings).
    fn opens_main_window(self, wanted: impl FnOnce() -> bool) -> bool {
        !(self.system || self.by_main_window || self.check || self.after_update || self.after_loss) && wanted()
    }
}

/// Asks the overlay to open the main window on the overview right at its start, when `kind` and the player's
/// wish (`wanted`) say so ([`StartKind::opens_main_window`]). Never takes back what is asked already.
fn open_main_window_at_start(overlay: &mut versekit_overlay::Args, kind: StartKind, wanted: impl FnOnce() -> bool) {
    if kind.opens_main_window(wanted) {
        overlay.open_overview = true;
    }
}

/// The setting "open the main window at the start" of the run (`overlay::keys::MAIN_AT_START`): the copy of the
/// data after `--daten`, else the user's own data.
fn main_window_wanted(data: Option<&str>) -> bool {
    run_paths(data).is_some_and(|paths| wants_main_window(&paths))
}

/// The setting "open the main window at the start": on unless the player switched it off.
fn wants_main_window(paths: &versekit_core::paths::Paths) -> bool {
    use versekit_core::overlay::{MAIN_AT_START_DEFAULT, keys};
    paths.setting_bool(keys::MAIN_AT_START, MAIN_AT_START_DEFAULT)
}

/// The command line of the main window the overlay starts: the switch, and the copy of the data if there is one.
fn main_window_args(data: Option<&str>) -> Vec<String> {
    let mut out = vec![MAIN_WINDOW.to_string()];
    if let Some(folder) = data {
        out.push("--daten".to_string());
        out.push(folder.to_string());
    }
    out
}

#[cfg(test)]
mod edition_tests {
    use versekit_core::backup::WriteError;
    use versekit_core::edition::{Edition, claim_in};

    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| (*a).to_string()).collect()
    }

    fn folder(name: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let folder = std::env::temp_dir()
            .join(format!("versekit-app-edition-{name}-{}-{nanos}", versekit_core::testdir::run_tag()));
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// A start on the player's own data while the other build runs tells which one and does not go on; a start
    /// after it ended does.
    #[test]
    fn a_start_on_the_own_data_while_the_other_build_runs_is_told_and_ends() {
        let dir = folder("lock");
        let other = claim_in(&dir, Edition::this().other()).expect("the other build runs");
        let mut told = None;
        let result =
            hold_edition(&args(&[]), || claim_in(&dir, Edition::this()), || false, |running| told = Some(running));
        assert_eq!(result.err(), Some(Edition::this().other()));
        assert_eq!(told, Some(Edition::this().other()), "the player is told which build runs");
        drop(other);
        let again = hold_edition(&args(&[]), || claim_in(&dir, Edition::this()), || false, |_| panic!("nothing runs"));
        assert!(matches!(again, Ok(Some(_))));
    }

    /// An installed version holds no lock file: the test build still does not start beside it, with the message of
    /// the build that runs, and holds nothing then. The player build does not ask (it is the one with the lock file).
    #[test]
    fn a_build_without_a_lock_file_that_runs_keeps_the_test_build_from_starting() {
        let dir = folder("process");
        let mut told = None;
        let result =
            hold_edition(&args(&[]), || claim_in(&dir, Edition::Test), || true, |running| told = Some(running));
        assert_eq!(result.err(), Some(Edition::Live));
        assert_eq!(told, Some(Edition::Live), "the message of the live build");
        // The refused start holds nothing: the live build can start later.
        assert!(claim_in(&dir, Edition::Live).is_ok());
        // Nothing runs: the start goes on.
        let free = hold_edition(&args(&[]), || claim_in(&dir, Edition::Test), || false, |_| panic!("nothing runs"));
        assert!(matches!(free, Ok(Some(_))));
    }

    /// A run on a copy of the data, the self-check and a data folder named from outside are no run on the
    /// player's data: they hold nothing and are not refused.
    #[test]
    fn a_run_on_a_copy_of_the_data_or_a_check_is_not_part_of_the_rule() {
        let dir = folder("copy");
        let _other = claim_in(&dir, Edition::this().other()).expect("the other build runs");
        for list in [&["--daten", "C:/kopie"][..], &["--probe", "p.json"][..]] {
            let result = hold_edition(
                &args(list),
                || claim_in(&dir, Edition::this()),
                || panic!("not asked"),
                |_| panic!("not asked"),
            );
            assert!(matches!(result, Ok(None)), "{list:?}");
        }
    }

    /// The test build writes its backup before the start goes on, and the start ends when it cannot.
    #[test]
    fn the_test_build_backs_up_first_and_does_not_start_without_the_backup() {
        let ok = back_up_before_test_start(&args(&[]), true, || Ok("backup.zip".into()), |_| panic!("no failure"));
        assert!(ok);
        let mut made = false;
        let skipped = back_up_before_test_start(
            &args(&[]),
            false,
            || {
                made = true;
                Ok(String::new())
            },
            |_| panic!("no failure"),
        );
        assert!(skipped && !made, "the player build writes none");
        let copy = back_up_before_test_start(&args(&["--daten", "C:/kopie"]), true, || panic!("no backup"), |_| {});
        assert!(copy, "a copy of the data has none");
        let empty =
            back_up_before_test_start(&args(&[]), true, || Err(WriteError::Empty), |_| panic!("no data is fine"));
        assert!(empty, "no data of one's own: nothing to keep");
        let mut reason = String::new();
        let failed = back_up_before_test_start(
            &args(&[]),
            true,
            || Err(WriteError::Failed("disk full".into())),
            |why| reason = why,
        );
        assert!(!failed && reason == "disk full", "the start ends and says why");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ⚠ A backup that failed holds the start back from renaming and moving: the older files are not taken in, and
    /// the player gets the sentence. Without a failure they are taken in and nothing else is said.
    #[test]
    fn a_failed_backup_of_a_change_of_version_holds_back_what_renames_and_moves() {
        let taken = std::cell::Cell::new(0);
        let take_in = || {
            taken.set(taken.get() + 1);
            Some("umbenannt".to_string())
        };
        assert_eq!(take_in_after_backup(Some("scheitert".into()), take_in), Some("scheitert".to_string()));
        assert_eq!(taken.get(), 0, "nothing was renamed or moved");
        assert_eq!(take_in_after_backup(None, take_in), Some("umbenannt".to_string()));
        assert_eq!(taken.get(), 1);
    }

    /// The self-check, a run on a copy of the data and a data folder named from outside make no backup of a change
    /// of version and never touch the player's data.
    #[test]
    fn a_run_that_is_not_on_the_players_own_data_makes_no_backup_of_a_change_of_version() {
        assert_eq!(back_up_on_version_change(true, None), None);
        assert_eq!(back_up_on_version_change(false, Some("D:/kopie")), None);
    }

    /// The start with the system of a computer that 4.12 set up.
    fn old_system() -> versekit_core::autostart::Memory {
        let command = format!("\"C:/alt/{}\"", versekit_core::legacy::PROGRAM_FILE);
        versekit_core::autostart::Memory::with(versekit_core::legacy::AUTOSTART_NAME, &command)
    }

    #[test]
    fn the_start_with_the_system_that_runs_the_old_program_file_runs_the_new_one_on_the_players_own_data() {
        use versekit_core::autostart::{Memory, NAME, Store};
        let old = format!("\"C:/p/{}\"", versekit_core::legacy::PROGRAM_FILE);
        let own = &mut versekit_overlay::Args::parse(Vec::<String>::new());
        let store = Memory::with(NAME, &old);
        assert!(take_over_own_data(own, &store, "\"C:/p/VerseKit.exe\"", false));
        let entry = store.get(NAME).unwrap_or_default();
        assert!(entry.starts_with("\"C:/p/VerseKit.exe\""), "the entry runs the new program file: {entry}");
        assert!(versekit_core::autostart::has_system_start(&entry), "and carries the switch of the system: {entry}");
        let mut copy = versekit_overlay::Args::parse(["--daten".to_string(), "C:/kopie".to_string()]);
        let store = Memory::with(NAME, &old);
        assert!(!take_over_own_data(&mut copy, &store, "\"C:/p/VerseKit.exe\"", false));
        assert_eq!(store.get(NAME), Some(old), "a copy of the data never touches it");
    }

    #[test]
    fn the_start_with_the_system_of_4_12_goes_over_only_on_the_players_own_data() {
        use versekit_core::autostart::{NAME, Store};
        let old = versekit_core::legacy::AUTOSTART_NAME;
        let own = &mut versekit_overlay::Args::parse(Vec::<String>::new());
        let store = old_system();
        assert!(take_over_own_data(own, &store, "\"C:/neu/versekit.exe\"", false));
        assert!(own.real, "own data: the real files");
        let entry = store.get(NAME).unwrap_or_default();
        assert!(entry.starts_with("\"C:/neu/versekit.exe\""), "the new entry is set: {entry}");
        assert!(versekit_core::autostart::has_system_start(&entry), "and carries the switch of the system: {entry}");
        assert_eq!(store.get(old), None, "the old one goes");

        // A copy of the data and the self-check never touch the start with the system.
        for mut args in [
            versekit_overlay::Args::parse(["--daten".to_string(), "C:/kopie".to_string()]),
            versekit_overlay::Args::parse(["--probe".to_string(), "probe.json".to_string()]),
        ] {
            let store = old_system();
            assert!(!take_over_own_data(&mut args, &store, "\"C:/neu/versekit.exe\"", false));
            assert!(!args.real, "no real files on a copy");
            assert_eq!(store.entries().len(), 1, "{:?}", store.entries());
            assert!(store.get(old).is_some() && store.get(NAME).is_none(), "nothing taken over, nothing removed");
        }

        // A data folder named from outside (the variable for test runs) is not the player's own either.
        let mut named = versekit_overlay::Args::parse(Vec::<String>::new());
        let store = old_system();
        assert!(!take_over_own_data(&mut named, &store, "\"C:/neu/versekit.exe\"", true));
        assert!(store.get(old).is_some() && store.get(NAME).is_none(), "{:?}", store.entries());
    }

    /// The start with the system of a player who set it up with an earlier version: the entry has no switch. The
    /// next start by hand on the player's own data writes it, a copy of the data, a check or a data folder named
    /// from outside never touch it.
    #[test]
    fn an_entry_from_before_the_switch_gets_it_at_the_next_start_by_hand_on_the_players_own_data() {
        use versekit_core::autostart::{Memory, NAME, Store, has_system_start};
        let plain = "\"C:/P/versekit.exe\"";
        let own = &mut versekit_overlay::Args::parse(Vec::<String>::new());
        let store = Memory::with(NAME, plain);
        assert!(take_over_own_data(own, &store, plain, false));
        let entry = store.get(NAME).unwrap_or_default();
        assert!(entry.starts_with(plain) && has_system_start(&entry), "{entry}");

        for (mut args, custom) in [
            (versekit_overlay::Args::parse(["--daten".to_string(), "C:/kopie".to_string()]), false),
            (versekit_overlay::Args::parse(["--probe".to_string(), "probe.json".to_string()]), false),
            (versekit_overlay::Args::parse(Vec::<String>::new()), true),
        ] {
            let store = Memory::with(NAME, plain);
            assert!(!take_over_own_data(&mut args, &store, plain, custom));
            assert_eq!(store.get(NAME).as_deref(), Some(plain), "left as it was");
        }

        // The start with the system is voluntary: an entry that is off is not written again.
        let own = &mut versekit_overlay::Args::parse(Vec::<String>::new());
        let off = Memory::with_switched_off(NAME, plain);
        assert!(take_over_own_data(own, &off, plain, false));
        assert_eq!(off.get(NAME).as_deref(), Some(plain));
        let none = Memory::default();
        assert!(take_over_own_data(own, &none, plain, false));
        assert!(none.get(NAME).is_none(), "no entry is made by the start");
    }

    /// The command of the start with the system carries the switch, on the player's own data and on a copy.
    #[test]
    fn the_start_with_the_system_runs_with_the_switch_that_tells_it_from_a_start_by_hand() {
        use versekit_core::autostart::{SYSTEM_START, has_system_start};
        assert!(has_system_start(&autostart_command(&[])));
        let copy = autostart_command(&["--daten".to_string(), "C:/kopie".to_string()]);
        assert!(has_system_start(&copy) && copy.contains("--daten"), "{copy}");
        assert!(autostart_command(&[]).contains(SYSTEM_START));
    }

    /// Only a start by hand opens the main window by itself, and only while the player wants it.
    #[test]
    fn only_a_start_by_hand_that_is_wanted_opens_the_main_window() {
        let by_hand = StartKind::default();
        let run = |kind: StartKind, wanted: bool| {
            let mut overlay = versekit_overlay::Args::parse(Vec::<String>::new());
            open_main_window_at_start(&mut overlay, kind, || wanted);
            overlay.open_overview
        };
        assert!(run(by_hand, true), "a start by hand opens it");
        assert!(!run(by_hand, false), "not when the player switched it off");
        for kind in [
            StartKind { system: true, ..by_hand },
            StartKind { by_main_window: true, ..by_hand },
            StartKind { check: true, ..by_hand },
            StartKind { after_update: true, ..by_hand },
            StartKind { after_loss: true, ..by_hand },
        ] {
            assert!(!run(kind, true), "{kind:?}");
            // A start that cannot open it does not read the settings.
            let mut overlay = versekit_overlay::Args::parse(Vec::<String>::new());
            open_main_window_at_start(&mut overlay, kind, || panic!("the settings must not be read"));
            assert!(!overlay.open_overview);
        }
        // What is asked already (a backup, an update) stays asked.
        let mut overlay = versekit_overlay::Args::parse(Vec::<String>::new());
        overlay.open_overview = true;
        open_main_window_at_start(&mut overlay, by_hand, || false);
        assert!(overlay.open_overview);
    }

    /// The switches of the start tell the start with the system and the start by the main window from one by hand.
    #[test]
    fn the_switches_of_a_start_tell_the_system_and_the_main_window_from_the_player() {
        let args = |list: &[&str]| list.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        assert_eq!(StartKind::from_args(&args(&[])), StartKind::default(), "no switch: by hand");
        assert_eq!(StartKind::from_args(&args(&["--daten", "C:/k"])), StartKind::default());
        let system = StartKind::from_args(&args(&[versekit_core::autostart::SYSTEM_START]));
        assert!(system.system && !system.by_main_window);
        let main = StartKind::from_args(&args(&[BY_MAIN_WINDOW, "--daten", "C:/k"]));
        assert!(main.by_main_window && !main.system);
    }

    /// The switch of the start with the system is read from the arguments of the start as the program gets them.
    #[test]
    fn the_overlay_takes_the_switch_of_the_system_start_and_goes_on() {
        let mut args = vec![versekit_core::autostart::SYSTEM_START.to_string()];
        assert!(!refuses(&args), "no folder named, no refusal");
        assert_eq!(role_of(&args), Some(versekit_core::diagnostics::Role::Overlay), "it is the overlay");
        args.extend(["--daten".to_string(), "C:/k".to_string()]);
        assert!(!refuses(&args) && data_folder(&args) == Some("C:/k"));
        let parsed = versekit_overlay::Args::parse(args);
        assert_eq!(parsed.data.as_deref(), Some("C:/k"), "the other switches are read as before");
    }

    /// The setting is on without the key (also for players who set up long ago) and off when the player says so.
    #[test]
    fn the_main_window_at_the_start_is_on_until_the_player_switches_it_off() {
        use versekit_core::jsonio::Value;
        let (host, dir) = host_for("fenster-start", &[], "http://127.0.0.1:9/");
        let paths = versekit_core::paths::Paths::new(host);
        assert!(wants_main_window(&paths), "without the key it is on");
        paths.set_setting(versekit_core::overlay::keys::MAIN_AT_START, Value::Bool(false));
        assert!(!wants_main_window(&paths), "switched off");
        paths.set_setting(versekit_core::overlay::keys::MAIN_AT_START, Value::Bool(true));
        assert!(wants_main_window(&paths));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A receiver on this computer that takes the report as the real one would (204); each body it gets goes to
    /// the channel. Never the real receiver.
    fn receiver() -> (String, std::sync::mpsc::Receiver<String>) {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/ping", listener.local_addr().unwrap());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let mut raw = Vec::new();
                let mut chunk = [0u8; 4096];
                let (head_end, length) = loop {
                    if let Some(at) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&raw[..at]).to_lowercase();
                        let length = head
                            .lines()
                            .find_map(|l| l.strip_prefix("content-length:"))
                            .and_then(|v| v.trim().parse::<usize>().ok())
                            .unwrap_or(0);
                        break (at + 4, length);
                    }
                    match stream.read(&mut chunk) {
                        Ok(0) | Err(_) => break (raw.len(), 0),
                        Ok(n) => raw.extend_from_slice(&chunk[..n]),
                    }
                };
                while raw.len() < head_end + length {
                    match stream.read(&mut chunk) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => raw.extend_from_slice(&chunk[..n]),
                    }
                }
                let _ = tx.send(String::from_utf8_lossy(&raw[head_end.min(raw.len())..]).into_owned());
                let _ = stream.write_all(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            }
        });
        (address, rx)
    }

    /// How long a report that goes out is waited for: it comes from a thread of its own, which reads the settings
    /// and writes the day first, and on a loaded computer beside the other checks of the program that took more
    /// than 15 s. The wait ends as soon as it is there.
    const REPORT_WAIT: std::time::Duration = std::time::Duration::from_secs(60);

    /// The host of a throwaway home with a target for the report.
    fn host_for(name: &str, extra: &[(&str, &str)], address: &str) -> (versekit_core::paths::Host, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("versekit-nutzung-{}-{name}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let text = dir.to_string_lossy().into_owned();
        let mut vars = vec![
            (versekit_core::envvars::ENV_HOME, text.as_str()),
            ("HOME", text.as_str()),
            ("USERPROFILE", text.as_str()),
            (versekit_core::usage::ENV_TARGET, address),
        ];
        vars.extend_from_slice(extra);
        (versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &vars, &text), dir)
    }

    #[test]
    fn the_one_start_reports_that_the_program_runs_once_a_day_to_the_receiver() {
        let (address, rx) = receiver();
        let (host, dir) = host_for("meldet", &[], &address);
        agree(&host);
        start_usage(host, "5.0.0");
        let body = rx.recv_timeout(REPORT_WAIT).expect("the start reports to the receiver");
        assert!(body.contains("\"v\": \"5.0.0\"") && body.contains("\"os\""), "{body}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The player said yes to the question (`usage::answer`), as the window keeps it.
    fn agree(host: &versekit_core::paths::Host) {
        assert!(versekit_core::usage::answer(&versekit_core::paths::Paths::new(host.clone()), true));
    }

    /// Before the answer nothing goes out from the start.
    #[test]
    fn the_start_reports_nothing_before_the_answer() {
        let (address, rx) = receiver();
        let (host, dir) = host_for("ungefragt", &[], &address);
        start_usage(host, "5.0.0");
        assert!(rx.recv_timeout(std::time::Duration::from_secs(3)).is_err(), "not asked yet: nothing goes out");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_start_reports_only_on_the_players_own_data() {
        use std::time::Duration;
        let command = "\"C:/neu/versekit.exe\"";
        // The player's own data: it reports (the receiver here stands for the real one).
        let (address, rx) = receiver();
        let (host, dir) = host_for("start-eigen", &[], &address);
        agree(&host);
        let mut own = versekit_overlay::Args::parse(Vec::<String>::new());
        assert!(begin_own_run(&mut own, &old_system(), command, false, host, "5.0.0"));
        assert!(rx.recv_timeout(REPORT_WAIT).is_ok(), "the one start reports");
        let _ = std::fs::remove_dir_all(dir);
        // A copy of the data, a check, a data folder named from outside: nothing goes out.
        let cases = [
            ("kopie", vec!["--daten", "C:/kopie"], false),
            ("pruefung", vec!["--probe", "p.json"], false),
            ("fremder-ordner", vec![], true),
        ];
        for (name, args, custom) in cases {
            let (address, rx) = receiver();
            let (host, dir) = host_for(name, &[], &address);
            agree(&host);
            let mut run = versekit_overlay::Args::parse(args.iter().map(|a| (*a).to_string()));
            assert!(!begin_own_run(&mut run, &old_system(), command, custom, host, "5.0.0"), "{name}");
            assert!(rx.recv_timeout(Duration::from_secs(2)).is_err(), "{name}: nothing may go out");
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn nothing_is_reported_where_no_report_goes_out() {
        use std::time::Duration;
        // The switch off the net, and a version the receiver does not take (a build of the source).
        for (name, extra, version) in
            [("ohne-netz", vec![(versekit_core::envvars::ENV_NO_NET, "1")], "5.0.0"), ("dev", Vec::new(), "5.0.0-dev")]
        {
            let (address, rx) = receiver();
            let (host, dir) = host_for(name, &extra, &address);
            start_usage(host, version);
            assert!(rx.recv_timeout(Duration::from_secs(2)).is_err(), "{name}: nothing may go out");
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn a_data_switch_that_does_not_arrive_is_told_from_one_that_does() {
        let args = |list: &[&str]| list.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        // What `main` does with it: a switch that does not arrive stops the start, the others go on.
        assert!(!refuses(&args(&[])) && !refuses(&args(&["--daten", "C:/k"])) && !refuses(&args(&["--probe", "p"])));
        for wrong in [&["--daten"][..], &["--Daten", "C:/k"], &["--daten=C:/k"], &["--daten", ""]] {
            assert!(refuses(&args(wrong)), "{wrong:?}");
        }
        assert!(named_data_folder(&args(&[])), "no switch is fine");
        assert!(named_data_folder(&args(&["--daten", "C:/kopie"])));
        assert!(named_data_folder(&args(&["--probe", "p.json", "--daten", "C:/k", "--spiel"])));
        for wrong in [
            &["--daten"][..],
            &["--daten", ""],
            &["--daten", "--spiel"],
            &["--daten=C:/k"],
            &["--Daten", "C:/k"],
            &["--datenordner", "C:/k"],
            &["--daten", "C:/k", "--daten"],
        ] {
            assert!(!named_data_folder(&args(wrong)), "{wrong:?}");
        }
    }

    #[test]
    fn the_overlay_and_its_main_window_belong_to_one_run_and_another_copy_to_another() {
        let args = |list: &[&str]| list.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        let named = |name: &str| {
            std::env::temp_dir()
                .join(format!("versekit-{name}-{}", versekit_core::testdir::run_tag()))
                .to_string_lossy()
                .into_owned()
        };
        let copy = named("lauf-kopie");
        let other = named("lauf-andere");
        // The user's own data: the empty key, the one every build of the program on it shares.
        assert_eq!(run_key(&[], None), "");
        let mut own = versekit_overlay::Args::parse(Vec::<String>::new());
        own.real = true;
        assert_eq!(versekit_overlay::instance_key(&own), run_key(&[], None), "the overlay of the start");
        // A copy: the overlay, and the main window it starts with its own switches, have the key of the copy.
        let start = args(&["--daten", &copy]);
        assert_eq!(run_key(&start, None), versekit_core::window_signal::folder_key(&copy));
        assert_eq!(
            versekit_overlay::instance_key(&versekit_overlay::Args::parse(start.clone())),
            run_key(&start, None)
        );
        assert_eq!(run_key(&main_window_args(Some(&copy)), None), run_key(&start, None), "its main window");
        assert_ne!(run_key(&args(&["--daten", &other]), None), run_key(&start, None), "another copy");
        assert_ne!(run_key(&start, None), "", "a copy is not the user's own data");
        // A data folder named from outside is a run of its own; a copy wins over it, as for the paths.
        assert_eq!(run_key(&[], Some(&other)), versekit_core::window_signal::folder_key(&other));
        assert_eq!(run_key(&start, Some(&other)), run_key(&start, None));
    }

    #[test]
    fn the_start_after_an_update_tells_what_became_of_it_and_clears_the_leftovers() {
        use versekit_core::paths::{Host, Paths};
        use versekit_core::update_run::{self, RunMark};
        let dir = versekit_core::testdir::Dir::new("app-nach-update");
        let text = dir.path().to_string_lossy().into_owned();
        let paths = Paths::new(Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_HOME, &text)],
            &text,
        ));
        let temp = dir.path().join("temp");
        std::fs::create_dir_all(&temp).unwrap();
        let leftover = temp.join(versekit_core::legacy::UPDATE_HELPER_SCRIPT);
        std::fs::write(&leftover, b"x").unwrap();
        // An installer an earlier update fetched and left.
        let fetched = versekit_core::updater::installer_folder(&paths);
        std::fs::create_dir_all(&fetched).unwrap();
        let old_installer = fetched.join("VerseKit-Setup.exe");
        std::fs::write(&old_installer, b"x").unwrap();
        let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        std::fs::OpenOptions::new().write(true).open(&old_installer).unwrap().set_modified(hour_ago).unwrap();
        let now = versekit_core::updater::now();
        let run = |target: &str, previous: &str, automatic: bool| RunMark {
            target: target.into(),
            previous: previous.into(),
            start: now,
            automatic,
            ..RunMark::default()
        };
        // By click, done: told, and the main window opens.
        update_run::begin_run(&paths, &run("v5.0.1", "5.0.0", false)).unwrap();
        let mut overlay = versekit_overlay::Args::parse(Vec::<String>::new());
        assert!(after_update(&mut overlay, &paths, "5.0.1", &temp), "a start after an update");
        assert!(overlay.notice.as_deref().is_some_and(|n| n.contains("v5.0.1")), "{:?}", overlay.notice);
        assert!(overlay.open_overview);
        assert!(!leftover.exists() && update_run::read_run(&paths).is_none());
        assert!(!old_installer.exists(), "the installer left by an earlier update goes");
        // Automatic and failed: told, the window opens, and the version is not tried again at once.
        update_run::begin_run(&paths, &run("v5.0.2", "5.0.1", true)).unwrap();
        let mut overlay = versekit_overlay::Args::parse(Vec::<String>::new());
        assert!(after_update(&mut overlay, &paths, "5.0.1", &temp));
        assert!(overlay.notice.is_some() && overlay.open_overview);
        // The time of the check, not of the start: under load the failure is stamped seconds after `now`.
        assert!(update_run::failed_recently(&paths, "v5.0.2", versekit_core::updater::now()));
        // The jump from 4.12: cleaned up without a word.
        update_run::begin_run(&paths, &run("v5.0.0", "4.12.2", true)).unwrap();
        let mut overlay = versekit_overlay::Args::parse(Vec::<String>::new());
        assert!(after_update(&mut overlay, &paths, "5.0.0", &temp), "the jump counts as an update start");
        assert!(overlay.notice.is_none() && !overlay.open_overview);
        assert!(update_run::read_run(&paths).is_none());
        // Without a run mark nothing happens.
        let mut overlay = versekit_overlay::Args::parse(Vec::<String>::new());
        assert!(!after_update(&mut overlay, &paths, "5.0.0", &temp), "no update, a start like any other");
        assert!(overlay.notice.is_none());
    }

    /// `--daten` on an empty folder is a first start on that folder: the assistant runs on its data, not on the
    /// samples of the preview.
    #[test]
    fn a_start_on_an_empty_folder_opens_the_assistant_on_it() {
        let dir = versekit_core::testdir::Dir::new("app-leerer-ordner");
        let root = dir.path().to_string_lossy().into_owned();
        assert!(first_start(Some(&root)), "the assistant runs on the empty copy");
        assert!(dir.path().join(versekit_core::paths::COPY_DATA_FOLDER).is_dir(), "its data folder lies in it");
        versekit_core::writeguard::deny(false);
        assert!(versekit_core::writeguard::take_denied().is_empty(), "nothing written outside the copy");
    }

    #[test]
    fn each_start_writes_the_diagnostics_of_its_own_process() {
        use versekit_core::diagnostics::Role;
        let args = |list: &[&str]| list.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        assert_eq!(role_of(&args(&[])), Some(Role::Overlay), "a start without a switch is the overlay");
        assert_eq!(role_of(&args(&["--daten", "C:/k"])), Some(Role::Overlay));
        assert_eq!(role_of(&args(&[BY_MAIN_WINDOW])), Some(Role::Overlay));
        assert_eq!(role_of(&main_window_args(Some("C:/k"))), Some(Role::Main));
        assert_eq!(role_of(&args(&[LEARN_WINDOW, "--daten", "C:/k"])), Some(Role::Learn));
        assert_eq!(role_of(&args(&["--probe", "p.json", "--daten", "C:/k"])), None, "the self-check has none");
    }

    /// ⚠⚠ The diagnostics set aside and cut files of the older version: they come after its backup, never before.
    #[test]
    fn the_diagnostics_start_only_after_the_backup_and_not_for_the_assistant() {
        use std::cell::RefCell;
        let steps = RefCell::new(Vec::<&str>::new());
        let step = |name: &'static str| steps.borrow_mut().push(name);
        let take = || std::mem::take(&mut *steps.borrow_mut());
        let backup = |answer: Gate| {
            step("sicherung");
            answer
        };
        let assistant = |needed: bool| {
            step("assistent?");
            needed
        };
        let go = Gate::Go { written: true };

        // A window the overlay starts.
        assert_eq!(window_start(|| backup(go), || step("diagnose")), go);
        assert_eq!(take(), ["sicherung", "diagnose"]);
        assert_eq!(window_start(|| backup(Gate::Quit), || step("diagnose")), Gate::Quit);
        assert_eq!(take(), ["sicherung"], "ended at the backup: nothing written");

        // The overlay.
        let start = overlay_start(false, || backup(go), || assistant(false), || step("diagnose"));
        assert_eq!(start, OverlayStart::Overlay { backed_up: true });
        assert_eq!(take(), ["sicherung", "assistent?", "diagnose"]);
        let start = overlay_start(false, || backup(Gate::Quit), || assistant(false), || step("diagnose"));
        assert_eq!(start, OverlayStart::Quit);
        assert_eq!(take(), ["sicherung"]);
        // The assistant runs before the data folder is picked: no diagnostics in the default folder.
        let start = overlay_start(false, || backup(go), || assistant(true), || step("diagnose"));
        assert_eq!(start, OverlayStart::Assistant);
        assert_eq!(take(), ["sicherung", "assistent?"]);
        // The self-check: no backup, no assistant.
        let start = overlay_start(true, || backup(go), || assistant(true), || step("diagnose"));
        assert_eq!(start, OverlayStart::Overlay { backed_up: false });
        assert_eq!(take(), ["diagnose"]);
    }

    #[test]
    fn the_main_window_gets_the_switch_and_the_copy_of_the_data_the_overlay_runs_on() {
        assert_eq!(main_window_args(None), ["--hauptfenster"]);
        assert_eq!(main_window_args(Some("C:/copy")), ["--hauptfenster", "--daten", "C:/copy"]);
    }
}
