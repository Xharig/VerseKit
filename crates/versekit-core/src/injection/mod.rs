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

//! Blueprint notes in the game's texts: port of `injection.py`.
//!
//! Every contract that hands out blueprints gets the list of what it can
//! give, with a box: ticked what the player has, empty what he lacks; the
//! title gets `[BP]`. Items get their tag `(Mil/1/A)`, ranks their
//! threshold, own ship names replace the factory names, a crafted item whose
//! name key the file lacks gets a stand-in name from its class name (its
//! description key, the block alone), and the version box of the main menu
//! gets one line.
//!
//! Everything hangs on the text key, which is the same in every language.
//! A line of the `global.ini` is `KEY=Text` or `KEY,P=Text`; a break inside
//! a text is the two characters `\n`, never a real line break.
//!
//! No mark stands in the game text. The original text of every touched line
//! is stored (`injektion-urtext.json`, for another channel than the main
//! installation `injektion-urtext@<CHANNEL>.json`) and put back before the next writing
//! and when removing, so nothing stacks up and removing restores the file
//! to the character. Where that note is missing, earlier additions are
//! found by their form; never in a freshly placed file, where the same form
//! can belong to another tool.

pub mod extra_rank;
pub mod form;
pub mod item_info;
pub mod item_stats;
pub mod names;
pub mod ranks;
pub mod reputation;
pub mod sources;
pub mod specs;
pub mod terms;
pub mod texts;

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::asop;
use crate::errors;
use crate::game_ini;
use crate::jsonio::{self, Map, Value, map_set};
use crate::paths::Paths;
use crate::text::lines_universal;

use form::Fallback;
use texts::{BlockContext, py_str, truthy};

/// The note of the original texts.
pub const ORIGTEXT_FILE: &str = asop::ORIGTEXT_FILE;
/// The mark in the original texts for a line that was added.
pub const ADDED: &str = asop::ADDED;
/// The version box of the main menu.
pub const MENU_KEY: &str = "Frontend_PU_Version";
pub const WEBSITE: &str = "https://versekit.xharig.com";
pub const MENU_MARK: &str = "\\nVerseKit";
/// The mark of the menu line as older versions wrote it; it is taken out like the own one.
pub const OLD_MENU_MARK: &str = "\\nVerse-Kit";
/// Words in the version box that only another program writes there: a file with them is not the one VerseKit
/// placed (the launcher SCDL writes its own translations with this line).
pub const FOREIGN_MENU_WORDS: [&str; 1] = ["SCDL Version"];
/// The name of the note of original texts of a channel besides the main installation: `<stem>@<CHANNEL>.json`.
const ORIGTEXT_STEM: &str = "injektion-urtext";
/// The setting „Rufschwelle im Auftragstitel“.
pub const SETTING_TITLE_REP: &str = "ruf_im_titel";
/// The setting „Ruf-Belohnung im Auftragstitel“: in the mark of the title, the reputation the contract brings, by tier
/// (`[BP +200/400/800 XP]`, `[+100 XP]` without blueprints). On unless switched off.
pub const SETTING_TITLE_REWARD: &str = "ruf_belohnung_im_titel";
/// The setting „Angaben am Gegenstand“.
pub const SETTING_DETAILS: &str = "angaben_am_gegenstand";

/// One writer of the game's text files at a time in this program: the
/// notes, a fetched translation, the original texts and a restored copy
/// all read the file and the note of original texts and write both back.
static GAME_FILES: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The lock file the game files are shared through with the other processes of the run, once
/// [`share_game_files_between_processes`] has set it.
/// Beside it the file of its holder note ([`holder_file`]) and the lock of the turn ([`jsonio::turn_file`]).
static GAME_FILES_SHARED: std::sync::RwLock<Option<Shared>> = std::sync::RwLock::new(None);

/// The locks of the game files shared with the other processes.
struct Shared {
    lock: jsonio::ProcessLock,
    /// Held by the process that waits for [`Shared::lock`] while it waits: a process that let go of the game files
    /// and wants them again queues behind it instead of taking them back before the waiting one got its turn.
    turn: Option<jsonio::ProcessLock>,
    holder: String,
}

/// How long a writer waits for another process that writes the game files: a run of the background holds them
/// while it reads a file of megabytes and writes it back, so this is far longer than the wait for the JSON files.
pub const GAME_FILES_WAIT: std::time::Duration = std::time::Duration::from_secs(120);

/// The wait in milliseconds ([`GAME_FILES_WAIT`], unless a check shortens it).
static GAME_FILES_WAIT_MS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(GAME_FILES_WAIT.as_millis() as u64);

/// Shorten or restore the wait for the game files of another process (for checks).
pub fn set_game_files_wait(limit: std::time::Duration) {
    GAME_FILES_WAIT_MS
        .store(u64::try_from(limit.as_millis()).unwrap_or(u64::MAX), std::sync::atomic::Ordering::Relaxed);
}

/// From now on [`game_file_lock`] holds against the other processes that name the same lock file too (overlay and
/// main window write the same `global.ini`, its note of original texts and its copies). Gives `false` where the
/// file cannot be opened: the lock then stays inside this process, and one report says so.
pub fn share_game_files_between_processes(lock_file: &str) -> bool {
    match jsonio::ProcessLock::open(lock_file) {
        Ok(lock) => {
            // Without the lock of the turn the game files are still shared, only not in turn.
            let turn = jsonio::ProcessLock::open(&jsonio::turn_file(lock_file))
                .map_err(|e| errors::record("injection.sperre", &format!("turn lock file {lock_file}: {e}")))
                .ok();
            *GAME_FILES_SHARED.write().unwrap_or_else(std::sync::PoisonError::into_inner) =
                Some(Shared { lock, turn, holder: holder_file(lock_file) });
            true
        }
        Err(e) => {
            errors::record("injection.sperre", &format!("lock file {lock_file}: {e}"));
            false
        }
    }
}

/// The note beside the lock file of the game files that names who holds them: `sperre-spiel-<key>-halter.lock`,
/// named like a lock file, so the moves and backups of the data folder leave it alone as they leave the locks.
pub fn holder_file(lock_file: &str) -> String {
    format!("{}-halter.lock", lock_file.strip_suffix(".lock").unwrap_or(lock_file))
}

/// The line of the holder note: role of the process, its number, the second it took the lock (Unix time) and the
/// place in the source that took it. Nothing of the player.
fn holder_line(place: &std::panic::Location<'_>) -> String {
    let role = crate::diagnostics::current().map_or("?", |(_, role)| role.name());
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    format!("{role} {} {since} {}:{}", std::process::id(), place.file().replace('\\', "/"), place.line())
}

/// What the report of a lock waited for in vain says of its holder, from the line of [`holder_line`] and the time
/// `now` (Unix seconds): `held by overlay (process 4711) for 135 s, taken at crates/…/game_text.rs:881`.
pub fn holder_text(line: &str, now: u64) -> String {
    let mut parts = line.split_whitespace();
    match (parts.next(), parts.next(), parts.next().and_then(|s| s.parse::<u64>().ok()), parts.next()) {
        (Some(role), Some(process), Some(since), Some(place)) => {
            format!("held by {role} (process {process}) for {} s, taken at {place}", now.saturating_sub(since))
        }
        _ => "holder unknown".to_string(),
    }
}

/// Writes or empties the holder note; quietly, it only serves the report.
fn note_holder(file: &str, line: &str) {
    if crate::writeguard::check("open-w", file).is_ok() {
        let _ = std::fs::write(file, line);
    }
}

/// Holds the game files until it is dropped: the lock of the threads and, where it is shared, the one of the
/// processes, which it lets go of first.
pub struct GameFileGuard {
    _threads: std::sync::MutexGuard<'static, ()>,
    shared: bool,
}

impl Drop for GameFileGuard {
    fn drop(&mut self) {
        if self.shared
            && let Some(shared) = GAME_FILES_SHARED.read().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref()
        {
            note_holder(&shared.holder, "");
            shared.lock.release();
        }
    }
}

/// Hold this while reading and writing a game text file and its notes. With the lock shared it waits for another
/// process at most [`GAME_FILES_WAIT`]: then it goes on without it and reports `injection.sperre` with the holder
/// (role, process, since when, the place that took it), so a stuck process never stops the other one for good and
/// the report names it.
///
/// ⚠ Never hold it over a wait of unknown length (reading the `Data.p4k` waits while the game runs, a download):
/// read first, then lock, then ask again what may have changed meanwhile.
#[track_caller]
pub fn game_file_lock() -> GameFileGuard {
    let place = std::panic::Location::caller();
    let threads = GAME_FILES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let wait = std::time::Duration::from_millis(GAME_FILES_WAIT_MS.load(std::sync::atomic::Ordering::Relaxed));
    let shared = match GAME_FILES_SHARED.read().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref() {
        None => false,
        Some(Shared { lock, turn, holder }) => match lock.acquire_in_turn(turn.as_ref(), wait) {
            jsonio::Taken::Held => {
                note_holder(holder, &holder_line(place));
                true
            }
            jsonio::Taken::TimedOut => {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
                let line = std::fs::read_to_string(holder).unwrap_or_default();
                errors::record(
                    "injection.sperre",
                    &format!(
                        "another process held the game files longer than {} s ({}); wanted at {}:{}",
                        wait.as_secs(),
                        holder_text(&line, now),
                        place.file().replace('\\', "/"),
                        place.line()
                    ),
                );
                false
            }
            jsonio::Taken::Unsupported(e) => {
                errors::record("injection.sperre", &e.to_string());
                false
            }
        },
    };
    GameFileGuard { _threads: threads, shared }
}

/// Write a file of the game without ever leaving it half written: a
/// temporary file beside it, then rename. A protection is never lifted (as
/// in 4.12, which lifted it only for its own files): the player may protect
/// the file on purpose, against a launcher. On Windows a write-protected
/// file makes the writing fail; elsewhere the rights of the folder decide.
///
/// # Errors
///
/// When the temporary file cannot be written or renamed.
pub fn write_game_file(target: &str, bytes: &[u8]) -> std::io::Result<()> {
    let temp = jsonio::temp_name(target);
    let result = jsonio::write_new(&temp, bytes).and_then(|()| jsonio::replace_file(&temp, target));
    if result.is_err() {
        let _ = jsonio::remove_file(&temp);
    }
    result
}

/// Everything the writing needs besides the file and the settings.
#[derive(Clone, Debug, Default)]
pub struct Inputs {
    /// The contracts of the catalog (`missionen`), in file order.
    pub missions: Map,
    /// The player's blueprints in comparison form (`collection.keys`).
    pub owned: BTreeSet<String>,
    /// Whom a contract credits reputation, and where it plays.
    pub reputation: reputation::Table,
    /// The rank thresholds.
    pub ranks: ranks::Stored,
    /// The craftable items, with ownership.
    pub items: Vec<item_info::Item>,
    pub shops: item_info::Shops,
    /// The stored English names (`namen-original.json`).
    pub original_names: Vec<(String, String)>,
    /// The tags of the English original by name key in lower case (`kurzzeichen-original.json`): they stand in where
    /// a description gives none.
    pub original_specs: HashMap<String, String>,
    /// The text keys of the crafted items from the catalog of the game data;
    /// empty for a catalog without them.
    pub item_texts: item_info::ItemTexts,
    /// The stock values of weapons and components from the catalog of the game
    /// data; empty for a catalog without them.
    pub item_stats: Vec<item_stats::ItemStats>,
    /// The name keys the game data ask for and the English original lacks (`names::FILE_KEY`); empty for a catalog
    /// without them.
    pub name_needs: Vec<names::NameNeed>,
    /// The version the menu line names (empty: none).
    pub version: String,
}

/// How a writing ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Written; the number of touched text places (4.12 counts a line that
    /// was reset and written again twice).
    Done(usize),
    /// No `global.ini` there (`m_keine_ini`).
    NoFile,
    /// The catalog knows no contracts (`m_keine_missionen`).
    NoMissions,
    ReadFailed(String),
    WriteFailed(String),
}

// ------------------------------------------------------- the note file

/// The channel folder a text file `<root>/<data>/Localization/<language>/global.ini` lies in, when it is one of the
/// installed channels and not the main installation: (channel, folder).
fn side_channel_of(paths: &Paths, ini: &str) -> Option<(String, String)> {
    let flavor = paths.host.flavor;
    let language = flavor.dirname(ini);
    let localization = flavor.dirname(&language);
    if !flavor.basename(&localization).eq_ignore_ascii_case("localization") {
        return None;
    }
    let root = flavor.dirname(&flavor.dirname(&localization));
    let same = |a: &str, b: &str| flavor.normcase(&flavor.normpath(a)) == flavor.normcase(&flavor.normpath(b));
    if paths.game_folder().is_some_and(|main| same(&main, &root)) {
        return None;
    }
    paths
        .installed_channels()
        .into_iter()
        .find(|(_, folder, _)| same(folder, &root))
        .map(|(name, folder, _)| (name, folder))
}

/// The note of original texts that belongs to the text file `ini`: `injektion-urtext@<CHANNEL>.json` for a file of
/// an installed channel besides the main installation, else the one of the main installation ([`ORIGTEXT_FILE`]).
pub fn origtext_path(paths: &Paths, ini: &str) -> String {
    match side_channel_of(paths, ini) {
        Some((channel, _)) => paths.app_file(&format!("{ORIGTEXT_STEM}@{channel}.json")),
        None => paths.app_file(ORIGTEXT_FILE),
    }
}

fn origtext_at(file: &str) -> Map {
    match jsonio::read_json(file) {
        Ok(Value::Object(map)) => map,
        _ => Map::new(),
    }
}

fn origtext_file(paths: &Paths) -> Map {
    origtext_at(&paths.app_file(ORIGTEXT_FILE))
}

fn field<'a>(map: &'a Map, key: &str) -> Option<&'a Value> {
    map.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

/// `injection.load_origtext`.
pub fn load_origtext(paths: &Paths) -> Map {
    match field(&origtext_file(paths), "texte") {
        Some(Value::Object(texts)) => texts.clone(),
        _ => Map::new(),
    }
}

/// The stored original texts of the note that belongs to `ini` ([`origtext_path`]).
pub fn load_origtext_for(paths: &Paths, ini: &str) -> Map {
    match field(&origtext_at(&origtext_path(paths, ini)), "texte") {
        Some(Value::Object(texts)) => texts.clone(),
        _ => Map::new(),
    }
}

/// `injection.is_fresh`: a freshly placed file nobody wrote into yet.
pub fn is_fresh(paths: &Paths) -> bool {
    truthy(field(&origtext_file(paths), "frisch"))
}

/// [`is_fresh`] for the note that belongs to `ini`.
fn is_fresh_for(paths: &Paths, ini: &str) -> bool {
    truthy(field(&origtext_at(&origtext_path(paths, ini)), "frisch"))
}

/// `time.strftime('%Y-%m-%d %H:%M:%S')`.
pub fn now_stamp() -> String {
    let (y, mo, d, h, mi, s) = jsonio::local_time();
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

fn write_note_at(file: &str, data: Map, label: &str) -> bool {
    let text = jsonio::dumps(&Value::Object(data), None, false);
    match jsonio::write_text_atomic(file, &text, jsonio::Newline::Keep) {
        Ok(()) => true,
        Err(error) => {
            errors::record(label, &error);
            false
        }
    }
}

fn fresh_note() -> Map {
    vec![
        ("stand".to_string(), Value::str(now_stamp())),
        ("frisch".to_string(), Value::Bool(true)),
        ("texte".to_string(), Value::Object(Map::new())),
    ]
}

/// `injection.discard_origtext`: forget the stored texts of the main installation and mark its file as fresh.
/// Belongs to every placing of a new base file.
pub fn discard_origtext(paths: &Paths) -> bool {
    write_note_at(&paths.app_file(ORIGTEXT_FILE), fresh_note(), "injection.discard_origtext")
}

/// `discard_origtext` for a new base file at `target` (in the note of its channel, [`origtext_path`]), unless that
/// note holds original texts of another file: those are still needed to reset that file (`clean_leftover`).
pub fn discard_origtext_for(paths: &Paths, target: &str) -> bool {
    if origtext_held_for_other(paths, target) {
        return false;
    }
    write_note_at(&origtext_path(paths, target), fresh_note(), "injection.discard_origtext")
}

/// Whether the note of `target`'s channel holds original texts of a file other than `target` that is still there.
/// A file that is gone needs them no more.
pub fn origtext_held_for_other(paths: &Paths, target: &str) -> bool {
    let note = origtext_at(&origtext_path(paths, target));
    let datei = note_file(&note);
    truthy(field(&note, "texte"))
        && !datei.is_empty()
        && !same_file(paths, datei, target)
        && crate::game_ini::is_file(datei)
}

fn note_file(note: &Map) -> &str {
    field(note, "datei").and_then(Value::as_str).map(crate::text::py_strip).unwrap_or("")
}

/// The whole note when it holds original texts of `target`: what a copy of
/// that file needs to be reset later.
pub fn origtext_note_of(paths: &Paths, target: &str) -> Option<Map> {
    let note = origtext_at(&origtext_path(paths, target));
    let datei = note_file(&note);
    (truthy(field(&note, "texte")) && !datei.is_empty() && same_file(paths, datei, target)).then_some(note)
}

/// Put back a note that [`origtext_note_of`] gave for `target`, into the note of its channel.
pub fn put_origtext_note(paths: &Paths, target: &str, note: Map) -> bool {
    write_note_at(&origtext_path(paths, target), note, "injection.put_origtext_note")
}

/// Whether two paths name the same file (`os.path.samefile`, else by text).
fn same_file(paths: &Paths, a: &str, b: &str) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => {
            let flavor = paths.host.flavor;
            flavor.normcase(&flavor.normpath(a)) == flavor.normcase(&flavor.normpath(b))
        }
    }
}

/// `injection.save_origtext`, into the note of `ini`'s channel.
pub fn save_origtext(paths: &Paths, texts: Map, ini: &str) -> bool {
    save_origtext_with(paths, texts, ini, &[])
}

/// [`save_origtext`] with the names formed for keys the game text lacks ([`names`]): the note keeps them for the
/// report and to tell them from a name the game supplies later.
fn save_origtext_with(paths: &Paths, texts: Map, ini: &str, added: &[names::Filled]) -> bool {
    let mut data = vec![
        ("datei".to_string(), Value::str(ini)),
        ("stand".to_string(), Value::str(now_stamp())),
        ("texte".to_string(), Value::Object(texts)),
    ];
    if !added.is_empty() {
        let list = added
            .iter()
            .map(|n| {
                Value::Object(vec![
                    ("k".to_string(), Value::str(n.key.as_str())),
                    ("t".to_string(), Value::str(n.text.as_str())),
                    ("w".to_string(), Value::str(n.how.code())),
                    ("v".to_string(), Value::str(n.from.as_str())),
                ])
            })
            .collect();
        data.push((NAMES_NOTE.to_string(), Value::Array(list)));
    }
    write_note_at(&origtext_path(paths, ini), data, "injection.save_origtext")
}

/// The field of the note that keeps the formed names.
const NAMES_NOTE: &str = "namen";

/// The names VerseKit formed for keys the game text lacks in the file `ini`, as the last writing left them; empty
/// after removing and for a file without any.
pub fn added_names(paths: &Paths, ini: &str) -> Vec<names::Filled> {
    let note = origtext_at(&origtext_path(paths, ini));
    let Some(Value::Array(list)) = field(&note, NAMES_NOTE) else { return Vec::new() };
    list.iter()
        .filter_map(|entry| {
            let text = |name: &str| entry.get(name).and_then(Value::as_str).map(str::to_string);
            Some(names::Filled {
                key: text("k")?,
                text: text("t")?,
                how: names::How::from_code(&text("w")?)?,
                from: text("v").unwrap_or_default(),
            })
        })
        .collect()
}

// ----------------------------------------------------- recognising

/// `injection.is_applied`: does this file hold an addition of ours? Only
/// forms that are ours alone count; the bare `[BP]` is written by others.
pub fn is_applied(ini: &str) -> bool {
    let Ok(bytes) = std::fs::read(ini) else { return false };
    let text = crate::text::decode_ignore(&bytes);
    lines_universal(&text).into_iter().any(|line| {
        line.contains(form::OPEN)
            || form::COUNTING_TITLE.is_match(line)
            || (form::OWN_TRACE.is_match(line) && form::is_ours(line))
    })
}

/// `injection._fallback_form`.
fn fallback_form(paths: &Paths, origtext_old: &Map, ini: &str) -> Fallback {
    if is_fresh_for(paths, ini) || !origtext_old.is_empty() {
        return Fallback::Off;
    }
    if is_applied(ini) { Fallback::Full } else { Fallback::Block }
}

/// `injection._strip_old`: the stored original first, then the form.
fn strip_old(text: &str, key: &str, origtext: &Map, fallback: Fallback) -> String {
    if let Some(Value::Str(original)) = field(origtext, key) {
        return original.clone();
    }
    form::strip_form(text, fallback)
}

/// `injection.menu_lines`: our one line for the version box.
pub fn menu_line(version: &str) -> String {
    let suffix = if version.is_empty() { String::new() } else { format!(" v{version}") };
    let site = WEBSITE.split_once("//").map_or(WEBSITE, |(_, rest)| rest);
    format!("{MENU_MARK}{suffix} · {site}")
}

/// The text of the version box without our line (also as older versions wrote it) and without the line breaks
/// it ends with: what the translation itself wrote there.
pub fn menu_base(text: &str) -> &str {
    let ours = |at: usize, mark: &str| {
        let rest = &text[at + mark.len()..];
        rest.is_empty() || rest.starts_with(" v") || rest.starts_with(" ·")
    };
    let cut = [MENU_MARK, OLD_MENU_MARK]
        .iter()
        .flat_map(|mark| text.match_indices(mark).filter(|(at, _)| ours(*at, mark)).map(|(at, _)| at))
        .min()
        .unwrap_or(text.len());
    let mut base = &text[..cut];
    while let Some(shorter) = base.strip_suffix("\\n") {
        base = shorter;
    }
    base
}

/// The version box of a text file as the translation wrote it ([`menu_base`]), or `None` when the file has no
/// such line or cannot be read.
pub fn menu_text_of(bytes: &[u8]) -> Option<String> {
    let text = crate::text::decode_ignore(bytes);
    crate::text::py_splitlines(&text).into_iter().find_map(|line| {
        let (key, _, value) = form::split_line(line)?;
        (key.trim_start_matches('\u{feff}') == MENU_KEY).then(|| menu_base(value).to_string())
    })
}

/// `injection.stock_mark`: a short fingerprint of the own blueprints, by
/// their names.
pub fn stock_mark(owned: &BTreeSet<String>) -> String {
    let raw = owned.iter().cloned().collect::<Vec<_>>().join("\n");
    let digest = ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, raw.as_bytes());
    let hex: String = digest.as_ref().iter().map(|b| format!("{b:02x}")).collect();
    format!("{}-{}", owned.len(), &hex[..12])
}

// ------------------------------------------------------- the writing

/// `injection.apply_texts`: write the notes into a `global.ini`, or only
/// take them out (`remove_only`). The file is written whole to a temporary
/// file and then renamed; on any failure the old one stays.
pub fn apply_texts(paths: &Paths, ini: &str, language: &str, inputs: &Inputs, remove_only: bool) -> Outcome {
    let _one_writer = game_file_lock();
    if !game_ini::is_file(ini) {
        return Outcome::NoFile;
    }
    if inputs.missions.is_empty() && !remove_only {
        return Outcome::NoMissions;
    }
    let words = texts::words_for(language, paths.setting_bool(SETTING_TITLE_REP, true));

    // Titles get the mark, descriptions the list; the later entry wins.
    let mut title_keys: HashMap<String, &Map> = HashMap::new();
    let mut text_keys: HashMap<String, &Map> = HashMap::new();
    // The further descriptions of a contract's variants first: the main description of another contract wins.
    for (_, entry) in &inputs.missions {
        let Some(entry) = entry.as_object() else { continue };
        if let Some(Value::Array(keys)) = field(entry, crate::catalog_cache::VARIANT_TEXTS) {
            text_keys.extend(keys.iter().filter(|key| truthy(Some(*key))).map(|key| (py_str(key), entry)));
        }
    }
    for (_, entry) in &inputs.missions {
        let Some(entry) = entry.as_object() else { continue };
        if let Some(key) = field(entry, "titel_key").filter(|v| truthy(Some(v))) {
            title_keys.insert(py_str(key), entry);
        }
        if let Some(key) = field(entry, "text_key").filter(|v| truthy(Some(v))) {
            text_keys.insert(py_str(key), entry);
        }
    }

    let bytes = match std::fs::read(ini) {
        Ok(bytes) => bytes,
        Err(error) => return Outcome::ReadFailed(error.to_string()),
    };
    let text = crate::text::decode_ignore(&bytes);
    let lines: Vec<String> = crate::text::py_splitlines(&text).into_iter().map(str::to_string).collect();

    // Original texts of another file that is still there would put that
    // file's wording (maybe another language) into this one: not used here.
    // On purpose unlike 4.12, which takes the note whatever file it names.
    let mut origtext_old = if origtext_held_for_other(paths, ini) { Map::new() } else { load_origtext_for(paths, ini) };
    let mut origtext_new = Map::new();
    let fallback = fallback_form(paths, &origtext_old, ini);
    // A line we added for a crafted item that now holds another text is the
    // game's own: it is no addition of ours any more and stays as it is.
    if !origtext_old.is_empty() && !inputs.item_texts.is_empty() {
        let held: HashMap<&str, &str> =
            lines.iter().filter_map(|line| form::split_line(line)).map(|(key, _, text)| (key, text)).collect();
        origtext_old.retain(|(key, mark)| {
            !matches!(mark, Value::Str(s) if s == ADDED)
                || !item_info::foreign_text(key, held.get(key.as_str()).copied(), &inputs.item_texts)
        });
    }
    let name_suffix = if remove_only || !paths.setting_bool(SETTING_DETAILS, true) {
        HashMap::new()
    } else {
        let mut table = specs::build_table(&lines);
        specs::fill_from_original(&mut table, &lines, &inputs.original_specs);
        table
    };
    let added_ships = if remove_only { Vec::new() } else { asop::added_ship_names(paths, ini, &lines, &origtext_old) };
    let own_ships: HashMap<String, (String, bool)> = if remove_only {
        HashMap::new()
    } else {
        let mut with_added = lines.clone();
        with_added.extend(added_ships.iter().map(|(k, v)| format!("{k}={v}")));
        asop::build_table(&with_added, &asop::load(&paths.app_file(asop::FILE))).into_iter().collect()
    };
    // Ship lines that hold only their own name with no stored original: the
    // factory name comes from the reference names and is stored again.
    let restored: HashMap<String, String> = {
        let names = asop::load(&paths.app_file(asop::FILE));
        let lost: Vec<&str> = lines
            .iter()
            .filter_map(|line| form::split_line(line))
            .filter(|(key, _, text)| {
                key.starts_with(asop::PREFIX)
                    && asop::original_lost(key, text, &origtext_old, &asop::entry(&names, key).0)
            })
            .map(|(key, _, _)| key)
            .collect();
        if lost.is_empty() {
            HashMap::new()
        } else {
            let reference = asop::reference_names(paths, ini);
            lost.into_iter()
                .filter_map(|key| reference.get(key).filter(|n| !n.is_empty()).map(|n| (key.to_string(), n.clone())))
                .collect()
        }
    };
    let rank_suffix: HashMap<String, String> = if remove_only {
        HashMap::new()
    } else {
        ranks::build_table(paths, texts::lang_code(language), &inputs.ranks).into_iter().collect()
    };
    // Name and description keys of crafted items that no line of the file
    // holds (lines we added last time do not count): a stand-in name, and our
    // block alone for the description.
    let gaps = if remove_only {
        Vec::new()
    } else {
        let present: HashSet<String> = lines
            .iter()
            .filter_map(|line| form::split_line(line))
            .filter(|(key, _, _)| !matches!(field(&origtext_old, key), Some(Value::Str(s)) if s == ADDED))
            .map(|(key, _, _)| key.to_lowercase())
            .collect();
        item_info::missing_texts(&present, &inputs.items, &inputs.item_texts, item_info::enabled(paths))
    };
    // Names the game data ask for and the English original lacks, formed from related names of this file. A name
    // the file holds a text of the game's own for since is no addition of ours any more and stays.
    let (filled, foreign_names) = if remove_only || (inputs.name_needs.is_empty() && origtext_old.is_empty()) {
        (Vec::new(), HashSet::new())
    } else {
        let handled: HashSet<String> = gaps.iter().map(|gap| gap.key.to_lowercase()).collect();
        let recorded = added_names(paths, ini);
        formed_names(&lines, &origtext_old, fallback, &inputs.name_needs, &recorded, &handled)
    };
    if !foreign_names.is_empty() {
        origtext_old.retain(|(key, _)| !foreign_names.contains(key));
    }
    let item_lines: Vec<String>;
    let item_source: &[String] = if gaps.is_empty() {
        &lines
    } else {
        item_lines = lines
            .iter()
            .cloned()
            .chain(gaps.iter().map(|gap| format!("{}={}", gap.key, gap.name.as_deref().unwrap_or(""))))
            .collect();
        &item_lines
    };
    let item_block = if remove_only || !item_info::enabled(paths) {
        HashMap::new()
    } else {
        let mut raw_titles: HashMap<&str, &str> = HashMap::new();
        for line in &lines {
            if let Some((key, _, text)) = form::split_line(line)
                && title_keys.contains_key(key)
            {
                raw_titles.insert(key, text);
            }
        }
        let title_of = |key: &str| -> String {
            let Some(text) = raw_titles.get(key).filter(|t| !t.is_empty()) else { return String::new() };
            let text = strip_old(text, key, &origtext_old, fallback);
            if text == ADDED {
                return String::new();
            }
            crate::text::py_strip(&form::TITLE_MARK.replace_all(&text, "")).to_string()
        };
        let digits = |v: &Value| texts::group_digits(texts::py_int(Some(v)).unwrap_or(0), words.separator);
        let extra_of = |key: &str| {
            let entry = terms::entry_for(&inputs.reputation.terms, key);
            extra_rank::read(entry.and_then(|e| e.iter().find(|(k, _)| k == extra_rank::FIELD)).map(|(_, v)| v))
        };
        let ctx = item_info::ItemContext { words: &words, title_of: &title_of, digits: &digits, extra_of: &extra_of };
        item_info::build(
            item_source,
            &inputs.missions,
            &inputs.items,
            &inputs.shops,
            &inputs.original_names,
            language.to_lowercase().starts_with("english"),
            &inputs.item_texts,
            &ctx,
        )
    };

    // The stock values of weapons and components, before the blueprint part of the same description.
    let stats_block = if remove_only || !paths.setting_bool(item_stats::SETTING, true) {
        HashMap::new()
    } else {
        item_stats::build(&lines, &inputs.item_stats, item_stats::words_for(language))
    };

    // Every description of a contract that gets notes gets the same block,
    // found by the beginning title and descriptions share; the first wins.
    let mut stem_block: HashMap<String, &Map> = HashMap::new();
    if !remove_only {
        for (_, entry) in &inputs.missions {
            let Some(entry) = entry.as_object() else { continue };
            let key = [field(entry, "titel_key"), field(entry, "text_key")]
                .into_iter()
                .flatten()
                .find(|v| truthy(Some(v)))
                .map(py_str)
                .unwrap_or_default();
            let stem = form::stem(&key);
            if !stem.is_empty() {
                stem_block.entry(stem).or_insert(entry);
            }
        }
    }
    let table = &inputs.reputation;
    // The reputation reward of a title as its mark says it (`+200/400/800`), or nothing (off, taking out, or a title
    // whose amounts the table does not know).
    let tiers_on = !remove_only && paths.setting_bool(SETTING_TITLE_REWARD, true);
    let tiers_of = |key: &str| -> String { if tiers_on { reputation::tiers_text(table, key) } else { String::new() } };
    let terms_of = |title: &str, skip_known: bool| {
        terms::entry_for(&table.terms, title).map(|e| terms::lines(e, &words, skip_known)).unwrap_or_default()
    };
    // Every other contract whose terms are known gets a short block of its own, found by its description key.
    let contract_desc: HashMap<String, Vec<String>> =
        if remove_only { HashMap::new() } else { terms::by_description(&table.terms) };
    // The block names where its terms and reputation come from.
    let source = if table.terms_source == reputation::TERMS_FROM_SCMDB || table.terms.is_empty() {
        words.terms_from_scmdb
    } else {
        words.terms_from_game
    };
    // The titles a description belongs to: those the terms name for it; what they say counts only where they agree.
    let titles_of = |description: &str| contract_desc.get(&description.to_lowercase()).cloned().unwrap_or_default();
    let reputation_of =
        |titles: &[String]| terms::agreed(titles, |t| reputation::line(table, t, words.gain_at, words.gain_unknown));
    let region_of = |titles: &[String]| terms::agreed(titles, |t| reputation::region_line(table, t, words.region));
    let contract_block_for = |description: &str| {
        let titles = titles_of(description);
        let mut said = terms::agreed(&titles, |t| terms_of(t, false));
        let reputation_line = reputation_of(&titles);
        if !reputation_line.is_empty() {
            said.push(format!("<EM4>{reputation_line}</EM4>"));
        }
        let region_line = region_of(&titles);
        if !region_line.is_empty() {
            said.push(region_line);
        }
        (!said.is_empty()).then(|| texts::contract_block(&said, &words, source))
    };
    // A blueprint contract goes by its title; where that names nothing (a title the contractor fills in), by the
    // titles its description belongs to.
    let block_for = |entry: &Map, description: &str| {
        let title = field(entry, "titel_key").filter(|v| truthy(Some(v))).map(py_str).unwrap_or_default();
        let known = !title.is_empty()
            && (terms::entry_for(&table.terms, &title).is_some()
                || !reputation::line(table, &title, "x", "x").is_empty());
        let titles = if known { vec![title] } else { titles_of(description) };
        let ctx = BlockContext {
            words: &words,
            owned: &inputs.owned,
            reputation_line: reputation_of(&titles),
            region_line: region_of(&titles),
            terms_lines: terms::agreed(&titles, |t| terms_of(t, true)),
            base_payout: terms::agreed(&titles, |t| {
                terms::entry_for(&table.terms, t).map(|e| terms::base_payout(e, &words)).unwrap_or_default()
            }),
            source,
        };
        texts::build_block(entry, &ctx)
    };

    // Frames: texts that are no more than one placeholder of the contractor ([`form::frame_token`]), by key, with
    // their token. The game shows another text in their place; where the texts of that family carry notes of their
    // own, the frame gets none, else the game shows them twice.
    let frames: HashMap<&str, String> = if remove_only {
        HashMap::new()
    } else {
        lines
            .iter()
            .filter_map(|line| form::split_line(line))
            .filter(|(_, _, text)| text.contains(form::FRAME_START))
            .filter_map(|(key, _, text)| {
                let orig = strip_old(text, key, &origtext_old, fallback);
                form::frame_token(&orig).map(|token| (key, token.to_string()))
            })
            .collect()
    };
    let frames_covered = covered_frames(
        &frames,
        &lines,
        &Notes { titles: &title_keys, texts: &text_keys, stems: &stem_block },
        &table.terms,
        &contract_desc,
    );

    let mut changed = 0usize;
    let mut new: Vec<String> = Vec::with_capacity(lines.len() + added_ships.len());
    for line in &lines {
        let Some((key, suffix, text)) = form::split_line(line) else {
            new.push(line.clone());
            continue;
        };
        let mut orig = match restored.get(key) {
            Some(factory) => factory.clone(),
            None => strip_old(text, key, &origtext_old, fallback),
        };
        if orig == ADDED {
            changed += 1;
            continue;
        }
        if orig != text {
            changed += 1;
        }
        let mut clean = orig.clone();
        if !remove_only {
            // A foreign block of the same source is replaced by ours; the
            // stored original keeps it, so it comes back when removing.
            let (base, _foreign) = form::split_foreign_block(&orig);
            let mut touched = false;
            if key.trim_start_matches('\u{feff}') == MENU_KEY {
                orig = menu_base(&orig).to_string();
                clean = format!("{orig}{}", menu_line(&inputs.version));
                touched = true;
            } else if let Some((own, star)) = own_ships.get(key) {
                clean = asop::display_name(&base, own, *star);
                touched = clean != base;
            } else if let Some(tail) = rank_suffix.get(key) {
                clean = ranks::with_suffix(&base, tail);
                touched = clean != base;
            } else if let Some(tag) = name_suffix.get(key) {
                clean = form::name_with_detail(&base, tag);
                touched = true;
            } else if let Some(stats) = stats_block.get(key) {
                let block = match item_block.get(key) {
                    Some(blueprint) => item_stats::joined(stats, blueprint),
                    None => stats.clone(),
                };
                clean = form::append_block(&base, &block);
                touched = true;
            } else if let Some(block) = item_block.get(key) {
                clean = form::append_block(&base, block);
                touched = true;
            } else if frames_covered.contains(key) {
                // A frame whose family carries the notes stays as the game wrote it.
            } else if let Some(entry) = title_keys.get(key) {
                // Where the table names no amounts for the title, the gain the catalog states for it, as its
                // description shows it.
                let tiers = Some(tiers_of(key))
                    .filter(|tiers| !tiers.is_empty() || !tiers_on)
                    .unwrap_or_else(|| reputation::gain_text(field(entry, "ruf")));
                if !form::has_title_mark(&base) {
                    clean = format!("{base}{}", texts::title_suffix_with(entry, &words, &tiers));
                    touched = true;
                } else if !tiers.is_empty() {
                    // A mark the text carries already takes the reward inside its brackets.
                    clean = form::reward_into_mark(&base, &texts::reward_part(&tiers, &words))
                        .unwrap_or_else(|| format!("{base}{}", texts::reward_suffix(&tiers, &words)));
                    touched = true;
                }
            } else if let Some(tiers) = Some(tiers_of(key)).filter(|tiers| !tiers.is_empty()) {
                clean = format!("{base}{}", texts::reward_suffix(&tiers, &words));
                touched = true;
            } else if let Some(entry) = text_keys.get(key) {
                clean = form::append_block(&base, &block_for(entry, key));
                touched = true;
            } else if key.to_lowercase().contains("_desc")
                && let Some(entry) = stem_block.get(&form::stem(key))
            {
                clean = form::append_block(&base, &block_for(entry, key));
                touched = true;
            } else if let Some(block) = contract_block_for(key) {
                clean = form::append_block(&base, &block);
                touched = true;
            }
            if touched {
                map_set(&mut origtext_new, key, Value::str(orig.clone()));
                changed += 1;
            } else {
                clean = orig;
            }
        }
        new.push(format!("{key}{suffix}={clean}"));
    }
    for (key, value) in &added_ships {
        let text = match own_ships.get(key) {
            Some((own, star)) => asop::display_name(value, own, *star),
            None => value.clone(),
        };
        new.push(format!("{key}={text}"));
        map_set(&mut origtext_new, key, Value::str(ADDED));
    }
    changed += added_ships.len();
    // A description gets the block without the blank line it starts with;
    // where the block has no item to speak of, nothing is written. A name the
    // file lacks gets the tag of the English original, as the names it has.
    let added_items: Vec<(&str, String)> = gaps
        .iter()
        .filter_map(|gap| match &gap.name {
            Some(name) => {
                let tag =
                    (!name_suffix.is_empty()).then(|| inputs.original_specs.get(&gap.key.to_lowercase())).flatten();
                Some((gap.key.as_str(), tag.map_or_else(|| name.clone(), |tag| form::name_with_detail(name, tag))))
            }
            None => {
                item_block.get(&gap.key).map(|block| (gap.key.as_str(), block.trim_start_matches("\\n").to_string()))
            }
        })
        .collect();
    for (key, text) in &added_items {
        new.push(format!("{key}={text}"));
        map_set(&mut origtext_new, key, Value::str(ADDED));
    }
    changed += added_items.len();
    for name in &filled {
        let tag = (!name_suffix.is_empty()).then(|| inputs.original_specs.get(&name.key.to_lowercase())).flatten();
        let text = tag.map_or_else(|| name.text.clone(), |tag| form::name_with_detail(&name.text, tag));
        new.push(format!("{}={text}", name.key));
        map_set(&mut origtext_new, &name.key, Value::str(ADDED));
    }
    changed += filled.len();

    let mut out = new.iter().map(|line| form::single_line(line)).collect::<Vec<_>>().join("\n");
    out.push('\n');
    if let Err(error) = write_game_file(ini, out.as_bytes()) {
        return Outcome::WriteFailed(error.to_string());
    }
    save_origtext_with(paths, origtext_new, ini, &filled);
    Outcome::Done(changed)
}

/// Where the notes of the contracts go: titles and descriptions by key, other descriptions by the stem of their key.
struct Notes<'a, 'm> {
    titles: &'a HashMap<String, &'m Map>,
    texts: &'a HashMap<String, &'m Map>,
    stems: &'a HashMap<String, &'m Map>,
}

/// The keys of the frames of `frames` (key → token) that get no notes, because the texts the game shows in their
/// place carry notes of their own. The file does not tell which texts those are; the family of the frame stands for
/// them:
/// - for a frame the notes of a contract of the catalog go into, when the title of that contract is a frame: the
///   titles the catalog names as shown in its place (`zeigt`, [`crate::catalog_cache::SHOWN_TITLES`]) that are
///   contracts of the catalog and texts of their own held in the file; for a catalog without that field the other
///   contracts of the catalog whose title is a text of its own held in the file, whose title key holds the contract
///   type the token names ([`form::family_word`]) and whose blueprints are all among those of that contract;
/// - for a description only the terms of contracts name: another description of one of its titles, a text of its own
///   held in the file.
///
/// A frame without such a family keeps its notes: they are the only ones of its contract.
fn covered_frames(
    frames: &HashMap<&str, String>,
    lines: &[String],
    notes: &Notes<'_, '_>,
    terms: &Map,
    by_description: &HashMap<String, Vec<String>>,
) -> HashSet<String> {
    if frames.is_empty() {
        return HashSet::new();
    }
    let held: HashSet<String> =
        lines.iter().filter_map(|line| form::split_line(line)).map(|(key, _, _)| key.to_lowercase()).collect();
    let framed: HashSet<String> = frames.keys().map(|key| key.to_lowercase()).collect();
    let own_text = |key: &str| {
        let lower = key.to_lowercase();
        held.contains(&lower) && !framed.contains(&lower)
    };
    let pool = |entry: &Map| -> BTreeSet<String> {
        match field(entry, "bp") {
            Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).map(str::to_string).collect(),
            _ => BTreeSet::new(),
        }
    };
    // The contracts whose title is a text of its own: title key in lower case without `_`, blueprints.
    let concrete: Vec<(String, BTreeSet<String>)> = notes
        .titles
        .iter()
        .filter(|(key, _)| own_text(key))
        .map(|(key, entry)| (key.to_lowercase().replace('_', ""), pool(entry)))
        .filter(|(_, blueprints)| !blueprints.is_empty())
        .collect();
    // The titles of the catalog that are texts of their own held in the file: they get notes.
    let noted_titles: HashSet<String> =
        notes.titles.keys().filter(|key| own_text(key)).map(|key| key.to_lowercase()).collect();
    let family_noted = |entry: &Map| {
        let Some(title) = field(entry, "titel_key").filter(|v| truthy(Some(v))).map(py_str) else { return false };
        let Some(token) = frames.get(title.as_str()) else { return false };
        // A catalog that names the titles shown in its place says it exactly.
        if let Some(Value::Array(shown)) = field(entry, crate::catalog_cache::SHOWN_TITLES) {
            return shown.iter().filter_map(Value::as_str).any(|key| noted_titles.contains(&key.to_lowercase()));
        }
        let word = form::family_word(token);
        let blueprints = pool(entry);
        !word.is_empty()
            && !blueprints.is_empty()
            && concrete.iter().any(|(key, own)| key.contains(&word) && own.is_subset(&blueprints))
    };
    let described_elsewhere = |key: &str| {
        let lower = key.to_lowercase();
        by_description.get(&lower).is_some_and(|titles| {
            titles.iter().any(|title| {
                matches!(
                    terms::entry_for(terms, title).and_then(|entry| field(entry, "texte")),
                    Some(Value::Array(texts))
                        if texts.iter().filter_map(Value::as_str).any(|text| text.to_lowercase() != lower && own_text(text))
                )
            })
        })
    };
    frames
        .keys()
        .filter(|key| {
            let key: &str = key;
            let entry =
                notes.titles.get(key).or_else(|| notes.texts.get(key)).or_else(|| {
                    key.to_lowercase().contains("_desc").then(|| notes.stems.get(&form::stem(key))).flatten()
                });
            match entry {
                Some(entry) => family_noted(entry),
                None => described_elsewhere(key),
            }
        })
        .map(|key| (*key).to_string())
        .collect()
}

/// The names to form for the keys of `needs` ([`names`]) and the keys among our earlier additions that the game has a
/// text of its own for now. `recorded` are the names the last writing added; `handled` the keys (lower case) another
/// addition already takes care of.
///
/// Relatives are read from the original texts of the lines (what a tag or a block of ours was added to), without the
/// tag; the lines of our own earlier names count as absent, so a name is worked out afresh every time.
fn formed_names(
    lines: &[String],
    origtext_old: &Map,
    fallback: Fallback,
    needs: &[names::NameNeed],
    recorded: &[names::Filled],
    handled: &HashSet<String>,
) -> (Vec<names::Filled>, HashSet<String>) {
    let ours: HashMap<String, &names::Filled> = recorded
        .iter()
        .filter(|name| matches!(field(origtext_old, &name.key), Some(Value::Str(s)) if s == ADDED))
        .map(|name| (name.key.to_lowercase(), name))
        .collect();
    let held: HashMap<String, (&str, &str)> = lines
        .iter()
        .filter_map(|line| form::split_line(line))
        .map(|(key, _, text)| (key.to_lowercase(), (key, text)))
        .collect();
    let derive = |skip: &HashSet<String>| -> Vec<names::Filled> {
        let mut present: HashSet<String> = handled.clone();
        let mut relatives: HashMap<String, (String, String)> = HashMap::new();
        for (lower, (key, text)) in &held {
            if skip.contains(lower) {
                continue;
            }
            present.insert(lower.clone());
            if lower.starts_with("item_name") && !text.is_empty() {
                let original = strip_old(text, key, origtext_old, fallback);
                if original == ADDED {
                    continue;
                }
                let plain = crate::text::py_strip(&specs::strip_tag(&original)).to_string();
                if !plain.is_empty() {
                    relatives.insert(lower.clone(), ((*key).to_string(), plain));
                }
            }
        }
        names::fill(&relatives, &present, needs)
    };
    let first = derive(&ours.keys().cloned().collect());
    // A line that holds neither what we wrote nor what we would write now holds the game's own text.
    let foreign: HashSet<String> = ours
        .iter()
        .filter_map(|(lower, name)| {
            let (key, text) = held.get(lower)?;
            let shown = crate::text::py_strip(&specs::strip_tag(text)).to_string();
            let now = first.iter().find(|f| f.key.to_lowercase() == *lower).map(|f| f.text.as_str());
            (shown != name.text && Some(shown.as_str()) != now).then(|| (*key).to_string())
        })
        .collect();
    let skip: HashSet<String> =
        ours.keys().filter(|lower| !held.get(*lower).is_some_and(|(key, _)| foreign.contains(*key))).cloned().collect();
    (derive(&skip), foreign)
}

/// `injection.remove_texts`: take every addition back.
pub fn remove_texts(paths: &Paths, ini: &str, language: &str) -> Outcome {
    apply_texts(paths, ini, language, &Inputs::default(), true)
}

/// `injection.leftover_file`: the file our additions still stand in,
/// though nobody tends them any more, or `None`.
pub fn leftover_file(paths: &Paths, new_path: Option<&str>) -> Option<String> {
    // The old file of the same channel stands in the note of that channel.
    let note = match new_path.filter(|p| !p.is_empty()) {
        Some(new_path) => origtext_at(&origtext_path(paths, new_path)),
        None => origtext_file(paths),
    };
    let old = field(&note, "datei").and_then(Value::as_str).map(crate::text::py_strip).unwrap_or("").to_string();
    if old.is_empty() || !truthy(field(&note, "texte")) {
        return None;
    }
    if let Some(new_path) = new_path.filter(|p| !p.is_empty()) {
        let same = match (std::fs::canonicalize(&old), std::fs::canonicalize(new_path)) {
            (Ok(a), Ok(b)) => a == b,
            _ => {
                let flavor = paths.host.flavor;
                flavor.normpath(&old) == flavor.normpath(new_path)
            }
        };
        if same {
            return None;
        }
    }
    game_ini::is_file(&old).then_some(old)
}

/// `injection.clean_leftover`: before a change of source, reset the old
/// file. First clean up, then set up: the reset needs the old notes.
pub fn clean_leftover(paths: &Paths, new_path: Option<&str>) -> Option<(String, usize)> {
    let old = leftover_file(paths, new_path)?;
    let flavor = paths.host.flavor;
    let folder = flavor.basename(&flavor.dirname(&old));
    let folder = if folder.is_empty() { "english".to_string() } else { folder };
    match remove_texts(paths, &old, &folder) {
        Outcome::Done(count) => Some((old, count)),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
