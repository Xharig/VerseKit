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

//! Backups the program writes by itself: once a day at the start, and after the game has ended (the game writes the
//! active binding and its settings when it ends). They hold the same as a backup made by hand, with the files of the
//! game of every channel ([`backup_game::bindings_all`]), and lie in `Intern/sicherungen/`.
//!
//! ⚠ Only the newest [`keep`] of them stay; the newest one is never removed, whatever the setting says. Only files of
//! the exact form of their names are counted and removed ([`is_own`]): nothing the player put into the folder.

use std::fs;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use regex::Regex;

use crate::backup::{self, WriteError};
use crate::export::local_stamp;
use crate::game_start::{self, RunState};
use crate::jsonio::{self, Value};
use crate::language::SpawnWithLanguage as _;
use crate::paths::Paths;
use crate::{backup_game, errors, updater};

/// The folder in `Intern` with the backups written by themselves.
pub const FOLDER: &str = "sicherungen";
/// The start of their file names.
pub const PREFIX: &str = "auto";
/// The setting: a backup at the first start of a day (on unless switched off).
pub const SETTING_START: &str = "sicherung_beim_start";
/// The setting: a backup after the game has ended (on unless switched off).
pub const SETTING_GAME_END: &str = "sicherung_nach_spielende";
/// The setting: how many of them stay.
pub const SETTING_KEEP: &str = "sicherung_behalten";
/// How many stay where nothing is set.
pub const KEEP_DEFAULT: i64 = 10;
/// The fewest that can be set: the newest always stays.
pub const KEEP_MIN: i64 = 1;
/// The most that can be set.
pub const KEEP_MAX: i64 = 50;
/// How often the watch asks whether the game runs.
pub const WATCH_EVERY: Duration = Duration::from_secs(60);

/// What made a backup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// The first start of the program on a day.
    Start,
    /// The game has ended.
    GameEnd,
    /// A file of the game is about to be written ([`before_write`]).
    Write,
}

impl Trigger {
    /// Every trigger.
    pub const ALL: [Trigger; 3] = [Trigger::Start, Trigger::GameEnd, Trigger::Write];

    /// The word in the file name.
    pub fn word(self) -> &'static str {
        match self {
            Trigger::Start => "start",
            Trigger::GameEnd => "spielende",
            Trigger::Write => "schreiben",
        }
    }

    fn setting(self) -> &'static str {
        match self {
            Trigger::Start => SETTING_START,
            Trigger::GameEnd => SETTING_GAME_END,
            Trigger::Write => SETTING_WRITE,
        }
    }
}

/// The setting: a backup before a file of the game is written (on unless switched off).
pub const SETTING_WRITE: &str = "sicherung_vor_schreiben";
/// How many of the backups before a writing stay: they are cut apart from the others, so that a day of changes does
/// not push out the daily ones.
pub const KEEP_WRITE: usize = 5;
/// A backup before a writing is made at most this often (seconds), so that a run of writings makes one.
pub const WRITE_PAUSE: u32 = 600;

/// The form of the names of the backups written by themselves.
fn name_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"^auto-\d{4}-\d{2}-\d{2}-\d{6}-(start|spielende|schreiben)-[^\\/]+\.zip$").expect("pattern")
    })
}

/// Is this a file name of a backup written by itself?
pub fn is_own(name: &str) -> bool {
    name_pattern().is_match(name)
}

/// Is the backup of `trigger` switched on?
pub fn enabled(paths: &Paths, trigger: Trigger) -> bool {
    paths.setting_bool(trigger.setting(), true)
}

/// Switches the backup of `trigger` on or off. Gives whether it was saved.
pub fn set_enabled(paths: &Paths, trigger: Trigger, on: bool) -> bool {
    paths.set_setting(trigger.setting(), Value::Bool(on))
}

/// How many backups written by themselves stay, within [`KEEP_MIN`] and [`KEEP_MAX`].
pub fn keep(paths: &Paths) -> usize {
    usize::try_from(paths.setting_int(SETTING_KEEP, KEEP_DEFAULT, Some(KEEP_MIN), Some(KEEP_MAX))).unwrap_or(1)
}

/// Sets how many stay (held within the limits). Gives whether it was saved.
///
/// ⚠ Nothing is removed here: a slip of the slider must not cost backups. The folder is cut at the next backup
/// written by itself.
pub fn set_keep(paths: &Paths, count: i64) -> bool {
    paths.set_setting(SETTING_KEEP, Value::Int(count.clamp(KEEP_MIN, KEEP_MAX).to_string()))
}

/// The folder of the backups written by themselves.
pub fn folder(paths: &Paths) -> String {
    paths.app_file(FOLDER)
}

/// The backups written by themselves in `folder`, by file name, oldest first.
pub fn list(folder: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
                .filter_map(|entry| entry.file_name().into_string().ok())
                .filter(|name| is_own(name))
                .collect()
        })
        .unwrap_or_default();
    // The time stands right after the prefix, with leading zeros: the name sorts by it.
    names.sort();
    names
}

/// The newest backup there is, made by hand or written by itself: its time (seconds) and what made it (`None`: by
/// hand). A backup by hand is known from [`backup::LAST_SETTING`], one written by itself from the name of its file.
pub fn latest(paths: &Paths) -> Option<(i64, Option<Trigger>)> {
    let by_hand = local_stamp(&backup::last_written(paths)).map(|at| (at, None));
    let by_itself = list(&folder(paths)).iter().rev().find_map(|name| made(name));
    match (by_hand, by_itself) {
        (Some(hand), Some(own)) => Some(if own.0 > hand.0 { own } else { hand }),
        (hand, own) => hand.or(own),
    }
}

/// The time and the trigger in the name of a backup written by itself.
fn made(name: &str) -> Option<(i64, Option<Trigger>)> {
    let rest = name.strip_prefix(PREFIX)?.strip_prefix('-')?;
    let (date, time, word) = (rest.get(..10)?, rest.get(11..17)?, rest.get(18..)?);
    let at = local_stamp(&format!("{date} {}:{}:{}", time.get(..2)?, time.get(2..4)?, time.get(4..)?))?;
    let trigger = Trigger::ALL.into_iter().find(|trigger| word.starts_with(trigger.word()))?;
    Some((at, Some(trigger)))
}

/// Removes the oldest backups written by themselves until `keep` are left; the newest always stays. Gives the names
/// removed.
pub fn prune(folder: &str, keep: usize) -> Vec<String> {
    let names: Vec<String> = list(folder).into_iter().filter(|name| !is_write_backup(name)).collect();
    let mut removed = prune_names(folder, &names, keep);
    let writes: Vec<String> = list(folder).into_iter().filter(|name| is_write_backup(name)).collect();
    removed.extend(prune_names(folder, &writes, KEEP_WRITE));
    removed
}

/// Is this one of the backups made before a writing of a game file?
fn is_write_backup(name: &str) -> bool {
    name.contains(&format!("-{}-", Trigger::Write.word()))
}

fn prune_names(folder: &str, names: &[String], keep: usize) -> Vec<String> {
    let surplus = names.len().saturating_sub(keep.max(1));
    let mut removed = Vec::new();
    for old in &names[..surplus] {
        match jsonio::remove_file(&Path::new(folder).join(old).to_string_lossy()) {
            Ok(()) => removed.push(old.clone()),
            Err(error) if jsonio::is_not_found(&error) => {}
            Err(error) => errors::record("backup_auto.prune", &error),
        }
    }
    removed
}

/// Is a backup of the start due: switched on, and none written by itself today?
pub fn due_at_start(paths: &Paths) -> bool {
    if !enabled(paths, Trigger::Start) {
        return false;
    }
    let (year, month, day, ..) = jsonio::local_time();
    let today = format!("{PREFIX}-{year:04}-{month:02}-{day:02}-");
    !list(&folder(paths)).iter().any(|name| name.starts_with(&today) && !is_write_backup(name))
}

/// The backups being packed in the background, by the folder they are written to: at most one for a folder.
static PACKING: Mutex<Vec<(String, std::thread::JoinHandle<()>)>> = Mutex::new(Vec::new());

/// A test holds the packing of a folder here until it lets go.
#[cfg(test)]
static HELD_BACK: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Is a backup being packed for this folder right now? Finished ones are dropped from the list.
fn packing(folder: &str) -> bool {
    let mut list = PACKING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    list.retain(|(_, handle)| !handle.is_finished());
    list.iter().any(|(at, _)| at == folder)
}

/// Waits until the backups being packed are done, for `limit` at most. Gives whether they are. A program that ends
/// does not wait for long: a backup broken off stays a `.teil` file, which is never a backup and goes at the next one.
pub fn wait_for_packing(limit: Duration) -> bool {
    wait_until_done(None, limit)
}

/// [`wait_for_packing`] for the backups of one data folder only.
pub fn wait_for_packing_of(paths: &Paths, limit: Duration) -> bool {
    wait_until_done(Some(&folder(paths)), limit)
}

fn wait_until_done(only: Option<&str>, limit: Duration) -> bool {
    let end = std::time::Instant::now() + limit;
    loop {
        {
            let mut list = PACKING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            list.retain(|(_, handle)| !handle.is_finished());
            if !list.iter().any(|(at, _)| only.is_none_or(|folder| folder == at)) {
                return true;
            }
        }
        if std::time::Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Removes what a backup that broke off left (`….zip.teil`): such a file is no backup. Only where nothing is at work,
/// in this program or another process of it.
fn clear_leftovers(paths: &Paths, folder: &str) {
    if backup::running(paths, updater::now()) {
        return;
    }
    let Ok(entries) = fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else { continue };
        if let Some(whole) = name.strip_suffix(".teil")
            && is_own(whole)
        {
            let _ = jsonio::remove_file(&entry.path().to_string_lossy());
        }
    }
}

/// A full backup in the data folder right before a file of the game is written, where it is switched on and none
/// of the same kind was made in the last [`WRITE_PAUSE`] seconds, or is being packed. It never stops the writing: a
/// failure goes into the error log (the copy beside the file and the first state of it are what the writing needs).
///
/// ⚠ Only what the backup must hold, the state of the files before the writing, is fixed here: they are read into
/// memory (a matter of milliseconds), and the packing, which takes seconds, goes on in a thread of its own with no lock
/// of the game files. The name of the backup carries the time of this call, the pause counts from there. Where no
/// thread can be started the backup is packed here, as it always was.
pub fn before_write(paths: &Paths) {
    if !enabled(paths, Trigger::Write) {
        return;
    }
    let (year, month, day, hour, minute, second) = jsonio::local_time();
    let now = i64::from(hour) * 3600 + i64::from(minute) * 60 + i64::from(second);
    let today = format!("{PREFIX}-{year:04}-{month:02}-{day:02}-");
    let recent = list(&folder(paths)).iter().rev().filter(|name| is_write_backup(name)).find_map(|name| {
        let time = name.strip_prefix(&today)?.get(..6)?;
        let (h, m, s) = (
            time.get(..2)?.parse::<i64>().ok()?,
            time.get(2..4)?.parse::<i64>().ok()?,
            time.get(4..6)?.parse::<i64>().ok()?,
        );
        Some(now - (h * 3600 + m * 60 + s))
    });
    if recent.is_some_and(|age| (0..i64::from(WRITE_PAUSE)).contains(&age)) {
        return;
    }
    let folder = folder(paths);
    // A second writing while the first backup is packed: the state held by the first call is the one for both.
    if packing(&folder) {
        return;
    }
    clear_leftovers(paths, &folder);
    let stamp = jsonio::local_time();
    let bindings = backup_game::bindings_all(paths);
    let held = backup::hold(paths, &bindings);
    let pack = {
        let paths = Paths::new(paths.host.clone());
        #[cfg(test)]
        let folder = folder.clone();
        move || {
            #[cfg(test)]
            while HELD_BACK.lock().unwrap_or_else(std::sync::PoisonError::into_inner).contains(&folder) {
                std::thread::sleep(Duration::from_millis(5));
            }
            let _mark = backup::RunningMark::begin(&paths, updater::now());
            match write_held(&paths, env!("CARGO_PKG_VERSION"), Trigger::Write, stamp, &bindings, &held) {
                Ok(_) | Err(WriteError::Empty) => {}
                Err(WriteError::Failed(why)) => errors::note("backup_auto.before_write", &why),
            }
        }
    };
    let slot = std::sync::Arc::new(Mutex::new(Some(pack)));
    let run = std::sync::Arc::clone(&slot);
    let spawned = std::thread::Builder::new().name("backup-before-write".into()).spawn(move || {
        if let Some(pack) = run.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() {
            pack();
        }
    });
    match spawned {
        Ok(handle) => PACKING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push((folder, handle)),
        Err(_) => {
            if let Some(pack) = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() {
                pack();
            }
        }
    }
}

/// Writes a backup of `trigger` now, where it is switched on, and cuts the folder to [`keep`]. Gives the file written
/// (`None` where it is switched off).
///
/// # Errors
///
/// As [`backup::write`]: [`WriteError::Empty`] where there is nothing of one's own yet.
pub fn write(paths: &Paths, version: &str, trigger: Trigger) -> Result<Option<String>, WriteError> {
    if !enabled(paths, trigger) {
        return Ok(None);
    }
    write_now(paths, version, trigger).map(Some)
}

/// [`write`] without asking the setting.
fn write_now(paths: &Paths, version: &str, trigger: Trigger) -> Result<String, WriteError> {
    let target = target_of(paths, version, trigger, jsonio::local_time())?;
    backup::write_marked(paths, &target, version, &backup_game::bindings_all(paths), backup::MARKER)?;
    prune(&folder(paths), keep(paths));
    Ok(target)
}

/// [`write_now`] with the time the backup is named after given, and with the contents held before.
fn write_held(
    paths: &Paths,
    version: &str,
    trigger: Trigger,
    stamp: (u32, u32, u32, u32, u32, u32),
    bindings: &[backup::Binding],
    held: &backup::Held,
) -> Result<String, WriteError> {
    let target = target_of(paths, version, trigger, stamp)?;
    backup::write_marked_held(paths, &target, version, bindings, backup::MARKER, held)?;
    prune(&folder(paths), keep(paths));
    Ok(target)
}

/// The file a backup of `trigger` made at `stamp` goes to; the folder is made.
fn target_of(
    paths: &Paths,
    version: &str,
    trigger: Trigger,
    stamp: (u32, u32, u32, u32, u32, u32),
) -> Result<String, WriteError> {
    let folder = folder(paths);
    jsonio::make_dirs(&folder).map_err(|e| WriteError::Failed(e.to_string()))?;
    let (year, month, day, hour, minute, second) = stamp;
    let version = if version.is_empty() { "unbekannt" } else { version };
    let name = format!(
        "{PREFIX}-{year:04}-{month:02}-{day:02}-{hour:02}{minute:02}{second:02}-{}-{version}.zip",
        trigger.word()
    );
    Ok(Path::new(&folder).join(name).to_string_lossy().into_owned())
}

/// Tells from the state of the game, asked again and again, when it has ended: once after it was seen running and
/// then is seen quiet. A state nobody can tell changes nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct GameWatch {
    seen_running: bool,
}

impl GameWatch {
    /// The next state; `true` once when the game has ended.
    pub fn step(&mut self, state: RunState) -> bool {
        match state {
            RunState::Running => {
                self.seen_running = true;
                false
            }
            RunState::Idle => std::mem::take(&mut self.seen_running),
            RunState::Unknown => false,
        }
    }
}

/// Writes a backup of `trigger` under the mark that holds an update back; a failure goes into the error log and is
/// kept for the window ([`take_failure`]).
fn attempt(paths: &Paths, version: &str, trigger: Trigger) {
    let _mark = backup::RunningMark::begin(paths, updater::now());
    match write(paths, version, trigger) {
        Ok(_) | Err(WriteError::Empty) => {}
        Err(WriteError::Failed(why)) => {
            errors::note("backup_auto", &why);
            remember_failure(why);
        }
    }
}

/// The reason of the last backup written by itself that failed, until the window has said it.
static FAILURE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

fn remember_failure(why: String) {
    *FAILURE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(why);
}

/// The reason of a backup written by itself that failed since the last call, once.
pub fn take_failure() -> Option<String> {
    FAILURE.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
}

/// Starts the thread of the backups written by themselves: the one of the start where it is due, then the watch for
/// the end of the game, as long as the program runs.
pub fn spawn(paths: Paths, version: &'static str) {
    let started = std::thread::Builder::new().name("sicherung-auto".into()).spawn_with_language(move || {
        if due_at_start(&paths) {
            attempt(&paths, version, Trigger::Start);
        }
        let mut watch = GameWatch::default();
        loop {
            std::thread::sleep(WATCH_EVERY);
            if watch.step(game_start::run_state(&paths)) {
                attempt(&paths, version, Trigger::GameEnd);
            }
        }
    });
    if let Err(error) = started {
        errors::record("backup_auto.spawn", &error);
    }
}

#[cfg(test)]
mod tests;
