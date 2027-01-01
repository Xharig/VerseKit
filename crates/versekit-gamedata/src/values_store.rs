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

//! The game values for a window: the last ones read at once, the new ones
//! read in a thread of their own.
//!
//! Reading the values takes seconds (the archive, then scmdb's files for the
//! cross-check). [`start`] answers at once with the values kept in
//! [`CACHE_FILE`] and hands over the [`Rebuild`] that is still due: when the
//! archive changed (path, size, time), or scmdb could not be had the last
//! time and the pause [`RETRY_SECONDS`] is over. [`Pending::poll`] brings
//! the new values back.
//!
//! The source order is the one of [`crate::value_source`]: the archive
//! first, scmdb as fallback, cross-check and filler of what the own
//! reading does not read; the corrections apply to whichever source was used.

use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
use versekit_core::language::SpawnWithLanguage as _;

use versekit_core::jsonio::{self, Newline};
use versekit_core::writeguard;

use crate::corrections::{self, Correction};
use crate::value_source::{self, Loaded, Source};
use crate::values::GameValues;
use crate::{ARCHIVE_NAME, Error, GameData, Language, scmdb};

/// The cache of the values read from the game data, in the subfolder `Intern`.
pub const CACHE_FILE: &str = "werte-spieldaten.json";

/// The version of the cache layout; a cache of another version is read again.
const CACHE_FORMAT: i64 = 2;

/// Seconds until scmdb is asked again after it could not be had.
pub const RETRY_SECONDS: u64 = 6 * 3600;

/// What the values take from the network: scmdb's files of the same build and
/// the known errors in the data.
pub trait Supply: Send + Sync {
    /// scmdb's values of `build`.
    ///
    /// # Errors
    ///
    /// Why they could not be had.
    fn scmdb_values(&self, build: &str) -> Result<GameValues, String>;

    /// scmdb's current LIVE build, for values without an archive.
    ///
    /// # Errors
    ///
    /// Why it could not be had.
    fn current_build(&self) -> Result<String, String>;

    /// The corrections for `build` (the own ones first), and why scmdb's list
    /// is missing.
    fn corrections(&self, build: Option<&str>) -> (Vec<Correction>, Option<String>);

    /// Whether the network is switched off, so that asking again is pointless.
    fn is_off(&self) -> bool {
        false
    }

    /// Whether a window may read the archive of the installed game with this
    /// supply. A supply made for tests says no: they must not read a game
    /// that happens to be installed.
    fn reads_archive(&self) -> bool {
        true
    }

    /// Whether the game is certainly closed, so that the slots of the ships may be read from the archive: that
    /// reading waits while the game runs, as p4kx asks. A supply made for tests says yes.
    fn game_closed(&self) -> bool {
        true
    }
}

/// The supply at run time: scmdb's mirror, then scmdb.net (`VERSEKIT_NO_NET`
/// switches it off: then it asks nothing and gives only the own corrections).
#[derive(Clone, Debug)]
pub struct Runtime {
    user_agent: String,
    /// The network is switched off; fixed when the supply is made.
    off: bool,
    /// The computer whose game is asked whether it runs; `None` for the one of this process.
    host: Option<versekit_core::paths::Host>,
}

impl Runtime {
    /// A supply that names VerseKit in its requests, switched off by
    /// `VERSEKIT_NO_NET` of the running process.
    pub fn new(user_agent: impl Into<String>) -> Self {
        Self { user_agent: user_agent.into(), off: versekit_core::net::offline(), host: None }
    }

    /// The supply for `host`: switched off by `VERSEKIT_NO_NET` of the environment
    /// given, not of the shell a check runs in. Switched on, the requests
    /// themselves still pass the door of the process (`scmdb`), which refuses
    /// them when the process has the switch.
    pub fn for_host(host: &versekit_core::paths::Host) -> Self {
        Self { off: versekit_core::net::offline_in(host), host: Some(host.clone()), ..Self::default() }
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new(versekit_core::basetool::config::user_agent(versekit_core::edition::VERSION))
    }
}

impl Supply for Runtime {
    fn scmdb_values(&self, build: &str) -> Result<GameValues, String> {
        if self.off {
            return Err("offline".into());
        }
        scmdb::fetch_values(build, &self.user_agent).map_err(|error| error.to_string())
    }

    fn current_build(&self) -> Result<String, String> {
        if self.off {
            return Err("offline".into());
        }
        scmdb::current_build(&self.user_agent).map_err(|error| error.to_string())
    }

    fn corrections(&self, build: Option<&str>) -> (Vec<Correction>, Option<String>) {
        if self.off {
            return (corrections::built_in(), Some("offline".into()));
        }
        let (list, error) = corrections::collect(build, &self.user_agent);
        (list, error.map(|error| error.to_string()))
    }

    fn is_off(&self) -> bool {
        self.off
    }

    /// Asks the process list and the logs of every channel (`game_start::read_state`: these files are only read
    /// from the game, so a process of the game whose command line cannot be read, maybe the shader run after a
    /// patch, does not hold the reading up by itself); what cannot be told counts as running.
    fn game_closed(&self) -> bool {
        use versekit_core::game_start::read_state;
        let state = match &self.host {
            Some(host) => read_state(&versekit_core::paths::Paths::new(host.clone())),
            None => read_state(versekit_core::paths::global()),
        };
        !state.blocks_writing()
    }
}

/// A supply without network, for tests and for a switched-off network.
#[derive(Clone, Copy, Debug, Default)]
pub struct Offline;

impl Supply for Offline {
    fn scmdb_values(&self, _build: &str) -> Result<GameValues, String> {
        Err("offline".into())
    }

    fn current_build(&self) -> Result<String, String> {
        Err("offline".into())
    }

    fn corrections(&self, _build: Option<&str>) -> (Vec<Correction>, Option<String>) {
        (corrections::built_in(), Some("offline".into()))
    }

    fn is_off(&self) -> bool {
        true
    }

    fn reads_archive(&self) -> bool {
        false
    }
}

/// What is kept with the values: where they come from and when scmdb was
/// asked last.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stamp {
    format: i64,
    /// The path of the archive, empty without one.
    archive: String,
    /// Size and modification time of the archive.
    size: u64,
    modified: u128,
    /// Whether scmdb's values filled the gaps.
    filled: bool,
    /// The seconds since 1970 scmdb was asked for the last time, 0 for never.
    attempt: u64,
    /// `archive` or `scmdb`.
    source: String,
    /// Which values of the items the reading gave ([`ITEM_VALUES_MARK`]); 0 in a cache without the field.
    #[serde(default)]
    values_mark: i64,
    /// Whether the reading of the archive gave no mining equipment and there was none before: its missing file is no
    /// reason to read the archive again.
    #[serde(default)]
    no_mining: bool,
}

/// Which values of the items the archive reading gives (1: cooling, power, drive speed and fuel use of coolers,
/// power plants and quantum drives; 2: the makers of products that name none; 3: the makers the descriptions name;
/// 4: the positions of the recipe slots; 5: the time of taking apart, whose seconds were lost). A cache with another
/// mark is read again once.
const ITEM_VALUES_MARK: i64 = 5;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Stored {
    stamp: Stamp,
    values: GameValues,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn archive_stamp(channel_folder: Option<&Path>) -> (String, u64, u128) {
    let Some(path) = channel_folder.map(|folder| folder.join(ARCHIVE_NAME)) else { return (String::new(), 0, 0) };
    let Ok(meta) = fs::metadata(&path) else { return (String::new(), 0, 0) };
    let modified = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    (path.to_string_lossy().into_owned(), meta.len(), modified)
}

fn read_cache(file: &str) -> Option<Stored> {
    let text = fs::read_to_string(file).ok()?;
    let mut stored: Stored = serde_json::from_str(&text).ok()?;
    // An earlier reading kept 0 seconds for taking apart. The reading again waits for the game to close, so the
    // default stands in until then.
    if stored.values.dismantle.seconds <= 0 {
        stored.values.dismantle.seconds = crate::values::Dismantle::default().seconds;
    }
    (stored.stamp.format == CACHE_FORMAT).then_some(stored)
}

/// The values kept in `cache_file`, read without looking at the archive or asking anybody; `None` without
/// a usable cache.
pub fn kept(cache_file: &str) -> Option<GameValues> {
    read_cache(cache_file).map(|stored| stored.values)
}

/// The values kept in `cache_file` when they were read from the archive in `channel_folder` as it is now (same
/// path, size and time); `None` otherwise, e.g. after a patch until the values are read again, or for values of
/// scmdb.
pub fn kept_for_archive(channel_folder: &Path, cache_file: &str) -> Option<GameValues> {
    let stored = read_cache(cache_file)?;
    let (archive, size, modified) = archive_stamp(Some(channel_folder));
    let stamp = &stored.stamp;
    (stamp.source == "archive"
        && !archive.is_empty()
        && stamp.archive == archive
        && stamp.size == size
        && stamp.modified == modified)
        .then_some(stored.values)
}

/// The recipes of `values` in the form of scmdb's recipe file (`versekit_core::recipe_file`, format 1), as the notes
/// at the crafted items read it: per recipe its GUID, `tag`, the product's entity GUID (`productEntityClass`) and
/// English name (`productName`, absent where the item has none), and the tiers with their craft time and slots, each
/// option a resource (`resourceName`) or an item (`itemName`) with its quantity.
pub fn recipe_file(values: &GameValues) -> versekit_core::jsonio::Value {
    use versekit_core::jsonio::Value;
    let text = |s: &str| Value::str(s);
    let blueprints = values
        .recipes
        .iter()
        .map(|recipe| {
            let product = recipe.product.as_deref();
            let name = product.and_then(|guid| values.items.get(guid)).and_then(|item| item.name.as_deref());
            let tiers = recipe
                .tiers
                .iter()
                .map(|tier| {
                    let slots = tier
                        .slots
                        .iter()
                        .map(|slot| {
                            let options = slot
                                .options
                                .iter()
                                .map(|option| {
                                    let (kind, field) = match option.kind {
                                        crate::values::MaterialKind::Resource => ("resource", "resourceName"),
                                        _ => ("item", "itemName"),
                                    };
                                    let mut fields = vec![("type".to_string(), text(kind))];
                                    if let Some(quantity) = option.quantity {
                                        fields.push(("quantity".into(), Value::Float(quantity)));
                                    }
                                    if let Some(material) = &option.material {
                                        fields.push((field.into(), text(material)));
                                    }
                                    Value::Object(fields)
                                })
                                .collect();
                            Value::Object(vec![
                                ("name".into(), text(&slot.name)),
                                ("options".into(), Value::Array(options)),
                            ])
                        })
                        .collect();
                    let time = tier.craft_time_seconds.map_or(Value::Null, Value::int);
                    Value::Object(vec![("craftTimeSeconds".into(), time), ("slots".into(), Value::Array(slots))])
                })
                .collect();
            let mut fields = vec![
                ("guid".to_string(), text(&recipe.guid)),
                ("tag".into(), text(&recipe.tag)),
                ("productEntityClass".into(), product.map_or(Value::Null, text)),
            ];
            if let Some(name) = name {
                fields.push(("productName".into(), text(name)));
            }
            fields.push(("tiers".into(), Value::Array(tiers)));
            Value::Object(fields)
        })
        .collect();
    Value::Object(vec![
        ("format".into(), Value::int(versekit_core::recipe_file::FORMAT)),
        ("build".into(), values.build.as_deref().map_or(Value::Null, text)),
        ("blueprints".into(), Value::Array(blueprints)),
    ])
}

fn write_cache(file: &str, stored: &Stored) -> std::io::Result<()> {
    let text = serde_json::to_string(stored).map_err(std::io::Error::other)?;
    jsonio::write_text_atomic(file, &text, Newline::Native)
}

/// The values of a reading whose cache file could not be written (a read-only folder, a full disk): cache file → what
/// would have been kept. Held for the run of the program, so that the next page does not read the archive again for
/// the same result. ⚠ Without it every page that asks for the values reads the whole archive again.
static UNWRITTEN: std::sync::Mutex<Vec<(String, Stored)>> = std::sync::Mutex::new(Vec::new());

/// The cache files whose failure was told already: told once per run.
static TOLD_UNWRITTEN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Holds `stored` for `file`, which could not be written; whether this is the first failure of `file` in this run.
fn remember_unwritten(file: &str, stored: &Stored) -> bool {
    {
        let mut kept = UNWRITTEN.lock().unwrap_or_else(|e| e.into_inner());
        kept.retain(|(name, _)| name != file);
        kept.push((file.to_string(), stored.clone()));
    }
    let mut told = TOLD_UNWRITTEN.lock().unwrap_or_else(|e| e.into_inner());
    let first = !told.iter().any(|name| name == file);
    if first {
        told.push(file.to_string());
    }
    first
}

fn unwritten(file: &str) -> Option<Stored> {
    UNWRITTEN.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(name, _)| name == file).map(|(_, s)| s.clone())
}

/// `file` was written after all: nothing is held for it.
fn forget_unwritten(file: &str) {
    UNWRITTEN.lock().unwrap_or_else(|e| e.into_inner()).retain(|(name, _)| name != file);
}

/// How many readings of the values run in this process right now (started with [`Rebuild::spawn`] or run by
/// [`Rebuild::run`]).
static READING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Whether some reading of the values runs in this process right now (also one that waits for the game to close):
/// a page that wants the files of that reading does not start a second one.
pub fn reading() -> bool {
    READING.load(std::sync::atomic::Ordering::Relaxed) > 0
}

/// A reading, counted in [`reading`] while it lives.
struct Counted;

impl Counted {
    fn new() -> Counted {
        READING.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Counted
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        READING.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The values to show at once, and the rebuild still due.
pub struct Start {
    /// The values kept; `None` when there are none.
    pub values: Option<Arc<GameValues>>,
    /// Where the kept values come from: `archive`, `scmdb` or empty.
    pub source: String,
    /// What is still to be read; `None` when the kept values are current.
    pub rebuild: Option<Rebuild>,
}

/// The reading that is still due.
pub struct Rebuild {
    channel_folder: Option<PathBuf>,
    cache_file: String,
    supply: Arc<dyn Supply>,
}

/// Answers at once with the kept values and says what is still due. `cache_file`
/// is the full path of [`CACHE_FILE`]; `channel_folder` the folder of the
/// game channel, `None` without a game.
pub fn start(channel_folder: Option<&Path>, cache_file: &str, supply: Arc<dyn Supply>) -> Start {
    // No cache file that can be read: the values of this run whose file could not be written stand in for it.
    let on_disk = read_cache(cache_file);
    let held = on_disk.is_none();
    let stored = on_disk.or_else(|| unwritten(cache_file));
    let (archive, size, modified) = archive_stamp(channel_folder);
    let due = match &stored {
        None => true,
        Some(stored) => {
            let stamp = &stored.stamp;
            let archive_changed = stamp.archive != archive || stamp.size != size || stamp.modified != modified;
            let scmdb_missing =
                !stamp.filled && !supply.is_off() && now().saturating_sub(stamp.attempt) > RETRY_SECONDS;
            // The slots of the ships came with 5.2.0: a cache from before has none beside it yet.
            // Only an archive gives them, and only while the game is closed.
            let missing_beside = |name: &str| {
                stamp.source == "archive"
                    && !archive.is_empty()
                    && supply.game_closed()
                    && Path::new(cache_file).parent().is_some_and(|folder| !folder.join(name).exists())
            };
            let slots_missing = missing_beside(crate::ship_slots::SHIPS_FILE);
            // The levels of the processing methods came with 5.2.1, the same way.
            let refining_missing = missing_beside(crate::refining_processes::FILE);
            // A file of their earlier format is read again, the same way.
            let refining_outdated = stamp.source == "archive"
                && !archive.is_empty()
                && supply.game_closed()
                && Path::new(cache_file).parent().is_some_and(|folder| {
                    let file = folder.join(crate::refining_processes::FILE);
                    versekit_core::refining::game_file_outdated(&file.to_string_lossy())
                });
            // The mining equipment came with the answer whether a rock cracks, the same way.
            let mining_missing = !stamp.no_mining && missing_beside(versekit_core::mining_gear::FILE);
            // The size, class, grade and maker of the items for the catalog of the shops, the same way.
            let traits_missing = missing_beside(versekit_core::shops::ITEM_TRAITS_FILE);
            // The parts of 5.2.1 carry the class names and what a paint requires: a file of an older format is
            // read again once, the same way.
            let parts_outdated = stamp.source == "archive"
                && !archive.is_empty()
                && supply.game_closed()
                && Path::new(cache_file).parent().is_some_and(|folder| {
                    let file = folder.join(crate::ship_slots::PARTS_FILE);
                    file.exists() && format_of(&file) != Some(crate::ship_slots::PARTS_FORMAT)
                });
            // The ships carry their base values (size, SCM speed, cargo) since the hover of the hangar page: a file
            // from before is read again once, the same way.
            let ship_values_outdated = stamp.source == "archive"
                && !archive.is_empty()
                && supply.game_closed()
                && Path::new(cache_file).parent().is_some_and(|folder| {
                    let file = folder.join(crate::ship_slots::SHIPS_FILE);
                    file.exists() && values_mark_of(&file) != Some(crate::ship_slots::VALUES_MARK)
                });
            // The same for the item values that came later: the cache itself says which it holds. Values of scmdb
            // are asked for again, which needs the network instead of the archive.
            let source_there = if stamp.source == "archive" { !archive.is_empty() } else { !supply.is_off() };
            let item_values_outdated = stamp.values_mark != ITEM_VALUES_MARK && source_there && supply.game_closed();
            // The files beside the cache cannot be written either where the cache cannot: held values are not due
            // for what is missing beside them, or the archive would be read at every ask.
            if held {
                return Start {
                    values: Some(Arc::new(stored.values.clone())),
                    source: stored.stamp.source.clone(),
                    rebuild: (archive_changed || scmdb_missing).then(|| Rebuild {
                        channel_folder: channel_folder.map(Path::to_path_buf),
                        cache_file: cache_file.to_string(),
                        supply,
                    }),
                };
            }
            archive_changed
                || scmdb_missing
                || slots_missing
                || refining_missing
                || refining_outdated
                || mining_missing
                || traits_missing
                || parts_outdated
                || ship_values_outdated
                || item_values_outdated
        }
    };
    let source = stored.as_ref().map(|s| s.stamp.source.clone()).unwrap_or_default();
    let values = stored.map(|stored| Arc::new(stored.values));
    let rebuild = due.then(|| Rebuild {
        channel_folder: channel_folder.map(Path::to_path_buf),
        cache_file: cache_file.to_string(),
        supply,
    });
    Start { values, source, rebuild }
}

/// The `format` a stored slot file starts with (`{"format": 3, …`): read from its first bytes, without reading the
/// whole file; `None` when it cannot be read or does not start that way.
fn format_of(file: &Path) -> Option<i64> {
    use std::io::Read as _;
    let mut head = [0u8; 64];
    let read = fs::File::open(file).ok()?.read(&mut head).ok()?;
    let text = std::str::from_utf8(&head[..read]).ok()?;
    let rest =
        text.trim_start().strip_prefix('{')?.trim_start().strip_prefix("\"format\"")?.trim_start().strip_prefix(':')?;
    let digits: String = rest.trim_start().chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// The mark of the base values a stored ships file carries right after its format (`{"format": 4, "werte_stand": 1,
/// …`), read from its first bytes; `None` for a file without it (one from before the base values).
fn values_mark_of(file: &Path) -> Option<i64> {
    use std::io::Read as _;
    let mut head = [0u8; 96];
    let read = fs::File::open(file).ok()?.read(&mut head).ok()?;
    let text = std::str::from_utf8(&head[..read]).ok()?;
    let (_, rest) = text.split_once("\"werte_stand\"")?;
    let digits: String =
        rest.trim_start().strip_prefix(':')?.trim_start().chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// The values the reading gave.
pub struct Built {
    pub values: Arc<GameValues>,
    pub source: Source,
    /// Why the own reading failed, when scmdb stands in.
    pub archive_error: Option<String>,
    /// How many values differ from scmdb's at the same build, `None` when
    /// they were not compared.
    pub differences: Option<usize>,
}

fn note(label: &str, key: &str, detail: &str) {
    let text = format!("{} ({detail})", versekit_core::language::t(key));
    versekit_core::errors::record(label, &text);
}

impl Rebuild {
    /// Reads the values and keeps them in the cache file; `None` when neither
    /// the archive nor scmdb gives values. A refused or failed write only
    /// costs the next start the reading.
    pub fn run(&self) -> Option<Built> {
        let _counted = Counted::new();
        if cancelled() {
            return None;
        }
        let folder = self.channel_folder.as_deref();
        let topic = versekit_core::archive_lock::reading_for("values");
        let game = folder.map(GameData::open);
        drop(topic);
        let build = game.as_ref().and_then(|g| g.as_ref().ok()).and_then(GameData::scmdb_build);
        let mut no_mining = false;
        let archive: Result<GameValues, Error> = match game {
            Some(game) => game.and_then(|game| {
                if cancelled() {
                    return Err(Error::Cancelled);
                }
                let texts = game.localization(Language::English)?;
                if cancelled() {
                    return Err(Error::Cancelled);
                }
                // The DataForge is read once for the values, the signatures, the processing methods and the slots;
                // the slots come last and let the bytes go before the catalogs of the archive are built.
                let (values, forge) = game.values_and_dataforge(&texts)?;
                // A reading nobody wants any more stops before the next of these, each of which holds much.
                if cancelled() {
                    return Err(Error::Cancelled);
                }
                self.keep_signatures(&game, Ok(forge.as_slice()), &texts, build.as_deref());
                self.keep_refining(&game, Ok(forge.as_slice()), &texts, build.as_deref());
                self.keep_item_traits(forge.as_slice(), &texts, build.as_deref());
                if cancelled() {
                    return Err(Error::Cancelled);
                }
                no_mining = self.keep_slots(&game, Ok(forge));
                Ok(values)
            }),
            None => Err(Error::NoGameFolder),
        };
        if cancelled() {
            return None;
        }
        let read = archive.is_ok();
        let supply = &self.supply;
        let loaded = value_source::choose(archive, || {
            if supply.is_off() {
                return Err("offline".to_string());
            }
            let build = match build.clone() {
                Some(build) => build,
                None if read => return Err("the build of the channel is unknown".to_string()),
                None => supply.current_build()?,
            };
            supply.scmdb_values(&build)
        });
        let Loaded { mut values, source, archive_error, cross_check, scmdb_error } = match loaded {
            Ok(loaded) => loaded,
            Err(error) => {
                versekit_core::errors::record("values.load", &error);
                return None;
            }
        };
        if let Some(error) = &archive_error {
            let detail = error.to_string();
            note("gamedata.fallback", "s_p3_rueckfall", &detail);
        }
        let differences = cross_check.as_ref().map(crate::cross_check::CrossCheck::differences);
        if let Some(check) = cross_check.as_ref().filter(|check| check.differences() > 0) {
            let detail = format!("{} Abweichungen; {}", check.differences(), check.summary());
            crate::list::note_difference("gamedata.crosscheck", "s_p3_gegenprobe", &detail);
        }
        let (list, _error) = self.supply.corrections(values.build.as_deref().or(build.as_deref()));
        corrections::apply(&mut values, &list);
        crate::craft_book::complete_makers(&mut values);
        let (archive_path, size, modified) = archive_stamp(folder);
        let filled = source == Source::Scmdb || scmdb_error.is_none() && cross_check.is_some();
        let asked = !self.supply.is_off();
        let stored = Stored {
            stamp: Stamp {
                format: CACHE_FORMAT,
                archive: archive_path,
                size,
                modified,
                filled,
                attempt: if asked { now() } else { 0 },
                source: if source == Source::Archive { "archive" } else { "scmdb" }.into(),
                values_mark: ITEM_VALUES_MARK,
                no_mining,
            },
            values,
        };
        match write_cache(&self.cache_file, &stored) {
            Ok(()) => forget_unwritten(&self.cache_file),
            // Held for this run, and the failure is told once: see [`remember_unwritten`].
            Err(error) => {
                if remember_unwritten(&self.cache_file, &stored) && !writeguard::refused(&error) {
                    versekit_core::errors::record("values.cache_write", &error);
                }
            }
        }
        Some(Built {
            values: Arc::new(stored.values),
            source,
            archive_error: archive_error.map(|e| e.to_string()),
            differences,
        })
    }

    /// Keeps the scan signatures of the rocks of the archive beside the cache, where the mining data find them. A
    /// reading or a write that fails only leaves the signatures of the mining data as they were.
    fn keep_signatures(
        &self,
        game: &GameData,
        forge: Result<&[u8], &Error>,
        texts: &crate::Localization,
        build: Option<&str>,
    ) {
        let Some(folder) = Path::new(&self.cache_file).parent() else { return };
        let file = folder.join(crate::mineables::SIGNATURES_FILE).to_string_lossy().into_owned();
        let bytes = match forge {
            Ok(bytes) => bytes,
            Err(error) => return versekit_core::errors::record("values.signatures", error),
        };
        match crate::mineables::rocks_from_dataforge(bytes, texts) {
            Ok(rocks) => {
                let stamp = crate::mineables::ArchiveStamp::of(game.archive_path());
                if let Err(error) = crate::mineables::write_signatures(&file, &rocks, build, stamp)
                    && !writeguard::refused(&error)
                {
                    versekit_core::errors::record("values.signatures_write", &error);
                }
            }
            Err(error) => versekit_core::errors::record("values.signatures", &error),
        }
    }

    /// Keeps the levels of the processing methods of the archive beside the cache, where the mining page finds them
    /// before its own table ([`crate::refining_processes`]). While the game runs nothing is read; a reading or a
    /// write that fails leaves the file as it was, and the page keeps what it has.
    fn keep_refining(
        &self,
        game: &GameData,
        forge: Result<&[u8], &Error>,
        texts: &crate::Localization,
        build: Option<&str>,
    ) {
        use crate::refining_processes::{self, Kept};
        let Some(folder) = Path::new(&self.cache_file).parent() else { return };
        if !self.supply.game_closed() {
            return;
        }
        let file = folder.join(refining_processes::FILE).to_string_lossy().into_owned();
        let read = match forge {
            Ok(bytes) => refining_processes::from_dataforge(bytes, texts),
            Err(error) => return versekit_core::errors::record("values.refining", error),
        };
        let read = match read {
            Ok(read) => read,
            Err(error) => return versekit_core::errors::record("values.refining", &error),
        };
        let channel = refining_processes::channel_of(game.archive_path());
        match refining_processes::keep(&file, &read, build, &channel) {
            Kept::Written => {}
            Kept::Incomplete(why) => report_refining_gap(&why),
            Kept::Failed(error) if writeguard::refused(&error) => {}
            Kept::Failed(error) => versekit_core::errors::record("values.refining_write", &error),
        }
    }

    /// Keeps size, class, grade and maker of the items beside the cache, where the catalog of the shops finds them
    /// ([`crate::item_traits`]). While the game runs nothing is read; a reading or a write that fails leaves the file
    /// as it was, and the shops ask UEX for what it lacks.
    fn keep_item_traits(&self, forge: &[u8], texts: &crate::Localization, build: Option<&str>) {
        let Some(folder) = Path::new(&self.cache_file).parent() else { return };
        if !self.supply.game_closed() {
            return;
        }
        let file = folder.join(versekit_core::shops::ITEM_TRAITS_FILE).to_string_lossy().into_owned();
        let (corrections, _error) = self.supply.corrections(build);
        let fixes = corrections::CatalogFixes::new(&corrections, build);
        match crate::item_traits::from_dataforge(forge, texts, &fixes) {
            Ok(items) => {
                if let Err(error) = crate::item_traits::keep(&file, &items, build)
                    && !writeguard::refused(&error)
                {
                    versekit_core::errors::record("values.item_traits_write", &error);
                }
            }
            Err(error) => versekit_core::errors::record("values.item_traits", &error),
        }
    }

    /// Keeps the slots of the ships and the parts with slots of the archive beside the cache, where the hangar
    /// finds them before erkul's ([`crate::ship_slots`]). A reading or a write that fails leaves the files as they
    /// were: the hangar then reads erkul's, and a parts file of an older format stays in use (and due again).
    /// Whether the archive gave no mining equipment and there is none ([`write_slot_files`]).
    fn keep_slots(&self, game: &GameData, forge: Result<Vec<u8>, Error>) -> bool {
        let Some(folder) = Path::new(&self.cache_file).parent() else { return false };
        // While the game runs the slots wait for the next start with the game closed: the files stay missing
        // or as they were, and the hangar reads what it has.
        if !self.supply.game_closed() {
            return false;
        }
        let read = forge.and_then(|bytes| game.slots_and_mining_from(bytes));
        match read {
            Ok((ships, parts, mining)) => write_slot_files(folder, &ships, &parts, &mining),
            Err(error) => {
                versekit_core::errors::record_chain("values.slots", &error);
                false
            }
        }
    }

    /// Runs the reading in a thread of its own: see [`Pending::spawn`].
    pub fn spawn(self) -> Option<Pending> {
        // Counted from here, not from the first line of the thread: a page that asks [`reading`] right after
        // must not find the gap between the start and the thread.
        let counted = Counted::new();
        let pending = Pending::spawn(move || {
            let _counted = counted;
            self.run()
        });
        if pending.is_none() {
            versekit_core::errors::record("values.thread", &"no thread for reading the game values");
        }
        pending
    }
}

/// Writes the files of one reading of the slots into `folder`. The ships come last and only after the others are
/// written: their mark alone asks for a new reading. A mining file without laser heads was read without the values of
/// the parts and is not written; the one before stays. Whether there is no mining file then.
fn write_slot_files(folder: &Path, ships: &jsonio::Value, parts: &jsonio::Value, mining: &jsonio::Value) -> bool {
    let write = |name: &str, value: &jsonio::Value| {
        let file = folder.join(name).to_string_lossy().into_owned();
        let text = jsonio::dumps(value, None, false);
        match jsonio::write_text_atomic(&file, &text, Newline::Native) {
            Err(error) if !writeguard::refused(&error) => {
                versekit_core::errors::record_chain("values.slots_write", &error);
                false
            }
            _ => true,
        }
    };
    let mut written = write(crate::ship_slots::PARTS_FILE, parts);
    let heads = matches!(mining.get("koepfe"), Some(jsonio::Value::Array(heads)) if !heads.is_empty());
    let mut no_mining = false;
    if heads {
        written &= write(versekit_core::mining_gear::FILE, mining);
    } else {
        versekit_core::errors::record("values.mining", &"the reading of the archive gave no mining laser heads");
        no_mining = !folder.join(versekit_core::mining_gear::FILE).exists();
    }
    let file = folder.join(crate::ship_slots::SHIPS_FILE).to_string_lossy().into_owned();
    // A reading that finds no or far fewer ships keeps the list of ships there was.
    if written && !fewer_ships(&file, ships) {
        write(crate::ship_slots::SHIPS_FILE, ships);
    }
    no_mining
}

/// Whether the ships read (`new`, the content of the ships file) are none or far fewer than those the file at `file`
/// holds ([`versekit_core::list_guard`], noted in the error log): then the file stays as it is.
fn fewer_ships(file: &str, new: &jsonio::Value) -> bool {
    let before = versekit_core::ships::ErkulShips::load(file).names().len();
    let found = match new {
        jsonio::Value::Object(root) => root
            .iter()
            .find(|(key, _)| key == "schiffe")
            .and_then(|(_, ships)| match ships {
                jsonio::Value::Object(ships) => Some(ships.len()),
                _ => None,
            })
            .unwrap_or(0),
        _ => 0,
    };
    before > 0 && versekit_core::list_guard::refuses("values.ship_list", "ships", found, before)
}

/// Called by the reading thread when it is done.
type Wake = Box<dyn Fn() + Send + Sync>;

/// A reading running in a thread of its own.
pub struct Pending {
    receiver: Receiver<Option<Built>>,
    wake: Arc<OnceLock<Wake>>,
    denied: Arc<Mutex<Vec<String>>>,
    /// Set when nobody wants the reading any more ([`Pending::cancel`], or the `Pending` is dropped): it ends at
    /// its next step.
    cancel: Arc<std::sync::atomic::AtomicBool>,
}

thread_local! {
    /// The sign of the reading that runs in this thread, set by [`Pending`].
    static CANCEL: std::cell::RefCell<Option<Arc<std::sync::atomic::AtomicBool>>> =
        const { std::cell::RefCell::new(None) };
}

/// Whether the reading that runs in this thread is not wanted any more: it ends at its next step, without values and
/// without writing what it has not written yet. Always false in a thread that was not started by [`Pending::spawn`].
fn cancelled() -> bool {
    CANCEL.with(|sign| sign.borrow().as_ref().is_some_and(|sign| sign.load(std::sync::atomic::Ordering::Relaxed)))
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// How far a reading stands.
pub enum Progress {
    Waiting,
    /// Done: the values, or `None` when none could be had.
    Done(Option<Built>),
}

impl Pending {
    /// Runs `work` in a thread of its own, with the write lock of the calling
    /// thread; `None` when the thread cannot be started. A reading that dies
    /// counts as one without values.
    pub fn spawn(work: impl FnOnce() -> Option<Built> + Send + 'static) -> Option<Pending> {
        let (sender, receiver) = mpsc::channel();
        let wake: Arc<OnceLock<Wake>> = Arc::default();
        let denied: Arc<Mutex<Vec<String>>> = Arc::default();
        let cancel: Arc<std::sync::atomic::AtomicBool> = Arc::default();
        let (lock, thread_wake, thread_denied) = (writeguard::state(), Arc::clone(&wake), Arc::clone(&denied));
        let thread_cancel = Arc::clone(&cancel);
        std::thread::Builder::new()
            .name("values-read".into())
            .spawn_with_language(move || {
                writeguard::adopt(&lock);
                CANCEL.with(|sign| *sign.borrow_mut() = Some(thread_cancel));
                let built = catch_unwind(AssertUnwindSafe(work)).unwrap_or(None);
                thread_denied.lock().unwrap_or_else(|e| e.into_inner()).extend(writeguard::take_denied());
                let _ = sender.send(built);
                if let Some(wake) = thread_wake.get() {
                    wake();
                }
            })
            .ok()?;
        Some(Pending { receiver, wake, denied, cancel })
    }

    /// Tells the reading that nobody wants its values any more: it ends at its next step. A reading that is done
    /// is not touched.
    pub fn cancel(&self) {
        self.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// What the thread calls when it is done (the window asks for a new
    /// frame); only the first call counts.
    pub fn set_wake(&self, wake: impl Fn() + Send + Sync + 'static) {
        let _ = self.wake.set(Box::new(wake));
    }

    /// The writes the write lock refused in the thread, once it is done.
    pub fn take_denied(&self) -> Vec<String> {
        std::mem::take(&mut *self.denied.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// The reading when it is done. The result is handed over once.
    pub fn poll(&self) -> Progress {
        match self.receiver.try_recv() {
            Ok(built) => Progress::Done(built),
            Err(TryRecvError::Empty) => Progress::Waiting,
            Err(TryRecvError::Disconnected) => Progress::Done(None),
        }
    }
}

/// The gaps of the processing methods told in this process already.
static TOLD_REFINING_GAPS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Records that the processing methods read were not all nine, `why` in words. Every build of the values reads
/// the same archive again: the same gap is recorded once in this process.
fn report_refining_gap(why: &str) {
    if first_time_told(why) {
        versekit_core::errors::record("values.refining_incomplete", &why);
    }
}

/// Whether `why` is told for the first time in this process; remembers it.
fn first_time_told(why: &str) -> bool {
    let mut told = TOLD_REFINING_GAPS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if told.iter().any(|known| known == why) {
        return false;
    }
    told.push(why.to_string());
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_gap_of_the_processing_methods_is_told_once() {
        let why = "pyrometric missing; Cormack Method: no line of three levels (line \"x\") [values_store test]";
        let other = format!("{why} other");
        let ((), caught) = versekit_core::errors::captured(|| {
            report_refining_gap(why);
            report_refining_gap(why);
            report_refining_gap(&other);
            report_refining_gap(why);
        });
        let told: Vec<(&str, &str)> = caught.iter().map(|entry| (entry.label.as_str(), entry.text.as_str())).collect();
        assert_eq!(
            told,
            [("values.refining_incomplete", why), ("values.refining_incomplete", other.as_str())],
            "each gap once, another gap told as well"
        );
    }

    /// Whether a reading in its thread sees the sign that nobody wants it any more: `stop` gets the `Pending` of the
    /// reading before the reading goes on, and may give it back to keep it alive.
    fn seen_by_the_reading(stop: impl FnOnce(Pending) -> Option<Pending>) -> bool {
        use std::sync::atomic::{AtomicU8, Ordering};
        let (gate, hold) = mpsc::channel::<()>();
        let answer = Arc::new(AtomicU8::new(0));
        let answer_in = Arc::clone(&answer);
        let pending = Pending::spawn(move || {
            let _ = hold.recv();
            answer_in.store(if cancelled() { 2 } else { 1 }, Ordering::SeqCst);
            None
        })
        .expect("a thread");
        let kept = stop(pending);
        gate.send(()).unwrap();
        for _ in 0..1000 {
            if answer.load(Ordering::SeqCst) != 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        drop(kept);
        answer.load(Ordering::SeqCst) == 2
    }

    #[test]
    fn a_reading_nobody_wants_any_more_sees_it_when_told_or_when_its_pending_is_dropped() {
        assert!(
            seen_by_the_reading(|pending| {
                pending.cancel();
                Some(pending)
            }),
            "told to stop"
        );
        assert!(seen_by_the_reading(|_| None), "its Pending was dropped: nobody takes the values");
        assert!(!seen_by_the_reading(Some), "kept and not told: it goes on");
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vk-values-{name}-{}", versekit_core::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_mining_file_the_archive_gave_none_of_is_no_reason_to_read_it_again() {
        let dir = folder("no-mining");
        let file = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        fs::write(dir.join(ARCHIVE_NAME), b"archive").unwrap();
        let (path, size, modified) = archive_stamp(Some(&dir));
        fs::write(dir.join(crate::refining_processes::FILE), b"{}").unwrap();
        fs::write(dir.join(versekit_core::shops::ITEM_TRAITS_FILE), b"{}").unwrap();
        let ships = format!(r#"{{"format": 4, "werte_stand": {}, "schiffe": {{}}}}"#, crate::ship_slots::VALUES_MARK);
        fs::write(dir.join(crate::ship_slots::SHIPS_FILE), ships).unwrap();
        let due = |no_mining: bool| {
            let stamp = Stamp {
                format: CACHE_FORMAT,
                archive: path.clone(),
                size,
                modified,
                filled: true,
                attempt: 1,
                source: "archive".into(),
                values_mark: ITEM_VALUES_MARK,
                no_mining,
            };
            write_cache(&file, &Stored { stamp, values: GameValues::default() }).unwrap();
            start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_some()
        };
        assert!(due(false), "the mining equipment is missing");
        assert!(!due(true), "the archive gave none");
    }

    #[test]
    fn the_slot_files_are_written_with_the_ships_last_and_a_mining_file_without_heads_is_told() {
        use jsonio::Value as J;
        let object = |key: &str, value: J| J::Object(vec![(key.into(), value)]);
        let (ships, parts) = (object("schiffe", J::Object(Vec::new())), object("teile", J::Object(Vec::new())));
        let heads = object("koepfe", J::Array(vec![J::str("laser")]));
        let none = object("koepfe", J::Array(Vec::new()));
        let dir = folder("slot-files");
        let ships_file = dir.join(crate::ship_slots::SHIPS_FILE);
        let mining_file = dir.join(versekit_core::mining_gear::FILE);
        let write = |mining: &J| versekit_core::errors::captured(|| write_slot_files(&dir, &ships, &parts, mining));
        let (no_mining, caught) = write(&none);
        assert!(no_mining && !mining_file.exists() && ships_file.exists());
        assert_eq!(caught.iter().map(|line| line.label.as_str()).collect::<Vec<_>>(), ["values.mining"]);
        let (no_mining, caught) = write(&heads);
        assert!(!no_mining && mining_file.exists() && caught.is_empty());
        let (no_mining, _) = write(&none);
        assert!(!no_mining, "the mining file from before stays");
        // The parts cannot be written: the ships stay as they were, so that the archive is read again.
        fs::remove_file(&ships_file).unwrap();
        fs::remove_file(dir.join(crate::ship_slots::PARTS_FILE)).unwrap();
        fs::create_dir(dir.join(crate::ship_slots::PARTS_FILE)).unwrap();
        let (_, caught) = write(&heads);
        assert!(!ships_file.exists(), "the ships are not written over parts that failed");
        assert_eq!(caught.iter().map(|line| line.label.as_str()).collect::<Vec<_>>(), ["values.slots_write"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn without_a_cache_the_reading_is_due_and_there_are_no_values() {
        let dir = folder("none");
        let file = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        let started = start(None, &file, Arc::new(Offline));
        assert!(started.values.is_none());
        assert!(started.rebuild.is_some());
    }

    #[test]
    fn a_cache_of_the_same_archive_is_current_and_one_of_another_is_due() {
        let dir = folder("cache");
        let file = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        let archive = dir.join(ARCHIVE_NAME);
        fs::write(&archive, b"archive").unwrap();
        let (path, size, modified) = archive_stamp(Some(&dir));
        let stamp = Stamp {
            format: CACHE_FORMAT,
            archive: path,
            size,
            modified,
            filled: true,
            attempt: 1,
            source: "archive".into(),
            values_mark: ITEM_VALUES_MARK,
            no_mining: false,
        };
        write_cache(&file, &Stored { stamp, values: GameValues::default() }).unwrap();
        // A cache from before 5.2.0 has no slots of the ships beside it: they are read once.
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_some(), "the slots of the ships are missing");
        fs::write(dir.join(crate::ship_slots::SHIPS_FILE), b"{}").unwrap();
        // A cache from before 5.2.1 has no levels of the processing methods beside it: they are read once.
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_some(), "the processing methods are missing");
        assert!(start(Some(&dir), &file, Arc::new(Playing)).rebuild.is_none(), "but not while the game runs");
        fs::write(dir.join(crate::refining_processes::FILE), b"{}").unwrap();
        // A cache from before the answer whether a rock cracks has no mining equipment beside it: read once.
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_some(), "the mining equipment is missing");
        assert!(start(Some(&dir), &file, Arc::new(Playing)).rebuild.is_none(), "but not while the game runs");
        fs::write(dir.join(versekit_core::mining_gear::FILE), b"{}").unwrap();
        // A cache from before the traits of the items has none beside it: read once.
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_some(), "the traits of the items are missing");
        fs::write(dir.join(versekit_core::shops::ITEM_TRAITS_FILE), b"{}").unwrap();
        // The parts of an older format (5.2.0, without class names and what a paint requires) are read once again;
        // not while the game runs.
        let parts = dir.join(crate::ship_slots::PARTS_FILE);
        fs::write(&parts, br#"{"format": 2, "spielversion": "4.10", "teile": {}}"#).unwrap();
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_some(), "the parts are of an older format");
        assert!(start(Some(&dir), &file, Arc::new(Playing)).rebuild.is_none(), "but not while the game runs");
        let current =
            format!(r#"{{"format": {}, "spielversion": "4.10", "teile": {{}}}}"#, crate::ship_slots::PARTS_FORMAT);
        fs::write(&parts, current).unwrap();
        // The ships without their base values (from before the hover of the hangar page) are read once again; not
        // while the game runs.
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_some(), "the ships lack their base values");
        assert!(start(Some(&dir), &file, Arc::new(Playing)).rebuild.is_none(), "but not while the game runs");
        let ships = format!(r#"{{"format": 4, "werte_stand": {}, "schiffe": {{}}}}"#, crate::ship_slots::VALUES_MARK);
        fs::write(dir.join(crate::ship_slots::SHIPS_FILE), ships).unwrap();
        let current = start(Some(&dir), &file, Arc::new(Offline));
        assert!(current.values.is_some());
        assert!(
            current.rebuild.is_none(),
            "same archive, scmdb filled, slots, parts, ship values and processing methods there"
        );
        // Processing methods of an earlier format are read once again; not while the game runs. The file as the
        // reading writes it now is current.
        let refining = dir.join(crate::refining_processes::FILE);
        fs::write(&refining, br#"{"format": 1, "build": "", "kanal": "LIVE", "verfahren": []}"#).unwrap();
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_some(), "the methods are of an earlier format");
        assert!(start(Some(&dir), &file, Arc::new(Playing)).rebuild.is_none(), "but not while the game runs");
        fs::write(&refining, crate::refining_processes::text(&[], None, "LIVE")).unwrap();
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_none(), "written in the format of today");
        // The mining equipment alone missing makes the reading due as well.
        let mining = dir.join(versekit_core::mining_gear::FILE);
        fs::remove_file(&mining).unwrap();
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_some(), "only the mining equipment is missing");
        fs::write(&mining, b"{}").unwrap();
        fs::write(&archive, b"archive of a new patch").unwrap();
        let changed = start(Some(&dir), &file, Arc::new(Offline));
        assert!(changed.values.is_some(), "the old values are shown while the new ones are read");
        assert!(changed.rebuild.is_some());
    }

    #[test]
    fn a_cache_without_the_newer_item_values_is_read_again_once() {
        let dir = folder("marke");
        let file = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        fs::write(dir.join(ARCHIVE_NAME), b"archive").unwrap();
        let ships = format!(r#"{{"format": 4, "werte_stand": {}, "schiffe": {{}}}}"#, crate::ship_slots::VALUES_MARK);
        fs::write(dir.join(crate::ship_slots::SHIPS_FILE), ships).unwrap();
        for name in [crate::refining_processes::FILE, versekit_core::mining_gear::FILE] {
            fs::write(dir.join(name), b"{}").unwrap();
        }
        fs::write(dir.join(versekit_core::shops::ITEM_TRAITS_FILE), b"{}").unwrap();
        let (path, size, modified) = archive_stamp(Some(&dir));
        let write = |source: &str, values_mark: i64| {
            let stamp = Stamp {
                format: CACHE_FORMAT,
                archive: path.clone(),
                size,
                modified,
                filled: true,
                attempt: 1,
                source: source.into(),
                values_mark,
                no_mining: false,
            };
            write_cache(&file, &Stored { stamp, values: GameValues::default() }).unwrap();
        };
        write("archive", ITEM_VALUES_MARK);
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_none(), "current: nothing is read");
        write("archive", 0);
        let old = start(Some(&dir), &file, Arc::new(Offline));
        assert!(old.values.is_some(), "the old values are shown meanwhile");
        assert!(old.rebuild.is_some(), "read again once");
        assert!(start(Some(&dir), &file, Arc::new(Playing)).rebuild.is_none(), "but not while the game runs");
        write("scmdb", 0);
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_none(), "scmdb cannot be asked");
        assert!(start(Some(&dir), &file, Arc::new(Brings)).rebuild.is_some(), "scmdb is asked again");
        write("scmdb", ITEM_VALUES_MARK);
        assert!(start(Some(&dir), &file, Arc::new(Brings)).rebuild.is_none(), "but only once");
        // A cache written without the field at all.
        write("archive", ITEM_VALUES_MARK);
        let without = fs::read_to_string(&file).unwrap().replace(&format!(",\"values_mark\":{ITEM_VALUES_MARK}"), "");
        assert!(!without.contains("values_mark"));
        fs::write(&file, without).unwrap();
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_some());
    }

    /// The format is read from the first bytes of the file as the reading writes it: were it written in another
    /// order, every start would read the archive again.
    #[test]
    fn the_format_of_the_parts_file_is_read_from_what_the_reading_writes() {
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let dir = folder("format");
        let file = dir.join(crate::ship_slots::PARTS_FILE);
        let written = crate::ship_slots::parts_file(&crate::ship_slots::Catalogs::default());
        jsonio::write_text_atomic(&file.to_string_lossy(), &jsonio::dumps(&written, None, false), Newline::Native)
            .unwrap();
        assert_eq!(format_of(&file), Some(crate::ship_slots::PARTS_FORMAT));
        // Counter-check: a file of 5.2.0 and one that is no slot file.
        fs::write(&file, br#"{"format": 2, "teile": {}}"#).unwrap();
        assert_eq!(format_of(&file), Some(2));
        fs::write(&file, b"[]").unwrap();
        assert_eq!(format_of(&file), None);
    }

    /// The mark of the base values is read from the first bytes of the ships file as the reading writes it, also
    /// with a long game version after it: were it written elsewhere, every start would read the archive again.
    #[test]
    fn the_mark_of_the_ship_values_is_read_from_what_the_reading_writes() {
        let dir = folder("werte-stand");
        let file = dir.join(crate::ship_slots::SHIPS_FILE);
        let written = crate::ship_slots::ships_file(&crate::ship_slots::Catalogs::default());
        jsonio::write_text_atomic(&file.to_string_lossy(), &jsonio::dumps(&written, None, false), Newline::Native)
            .unwrap();
        assert_eq!(values_mark_of(&file), Some(crate::ship_slots::VALUES_MARK));
        // Counter-check: a file from before the base values, and one that is no ships file.
        fs::write(&file, br#"{"format": 4, "spielversion": "sc-alpha-4.10.2.12913470", "schiffe": {}}"#).unwrap();
        assert_eq!(values_mark_of(&file), None);
        fs::write(&file, b"[]").unwrap();
        assert_eq!(values_mark_of(&file), None);
    }

    #[test]
    fn a_reading_with_far_fewer_ships_keeps_the_list_there_was() {
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let dir = folder("schiffsliste-waechter");
        let file = dir.join(crate::ship_slots::SHIPS_FILE).to_string_lossy().into_owned();
        let list = |n: usize| {
            let ships = (0..n).map(|i| (format!("s{i}"), jsonio::Value::Object(Vec::new()))).collect();
            jsonio::Value::Object(vec![
                ("format".to_string(), jsonio::Value::int(crate::ship_slots::SHIPS_FORMAT)),
                ("schiffe".to_string(), jsonio::Value::Object(ships)),
            ])
        };
        assert!(!fewer_ships(&file, &list(0)), "no list yet: nothing to keep");
        jsonio::write_text_atomic(&file, &jsonio::dumps(&list(300), None, false), Newline::Native).unwrap();
        assert!(fewer_ships(&file, &list(0)));
        assert!(fewer_ships(&file, &list(199)));
        assert!(!fewer_ships(&file, &list(200)), "two thirds and more");
        assert!(!fewer_ships(&file, &list(310)), "a patch brings ships");
    }

    /// A supply without network whose game runs.
    struct Playing;

    impl Supply for Playing {
        fn scmdb_values(&self, _build: &str) -> Result<GameValues, String> {
            Err("offline".into())
        }
        fn current_build(&self) -> Result<String, String> {
            Err("offline".into())
        }
        fn corrections(&self, _build: Option<&str>) -> (Vec<Correction>, Option<String>) {
            (Vec::new(), None)
        }
        fn is_off(&self) -> bool {
            true
        }
        fn game_closed(&self) -> bool {
            false
        }
    }

    /// The recipes of the archive as it is now go to the notes at the crafted items in the form of scmdb's recipe
    /// file; values of another archive state (a patch since) or of scmdb do not.
    #[test]
    fn the_recipes_of_the_current_archive_read_like_the_recipe_file() {
        use crate::values::{MaterialKind, Recipe, RecipeTier, Slot, SlotOption};
        let dir = folder("recipes");
        let file = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        fs::write(dir.join(ARCHIVE_NAME), b"archive").unwrap();
        let (path, size, modified) = archive_stamp(Some(&dir));
        let option = |kind, material: &str, quantity| SlotOption {
            kind,
            material: Some(material.into()),
            quantity: Some(quantity),
            ..SlotOption::default()
        };
        let mut values = GameValues::default();
        values.items.insert(
            "e1".into(),
            crate::values::ItemValues {
                guid: "e1".into(),
                name: Some("Omnisky III Cannon".into()),
                ..Default::default()
            },
        );
        values.recipes = vec![
            Recipe {
                guid: "b1".into(),
                tag: "BP_CRAFT_AMRS_LaserCannon_S1".into(),
                product: Some("e1".into()),
                tiers: vec![RecipeTier {
                    craft_time_seconds: Some(540),
                    slots: vec![
                        Slot {
                            name: "Frame".into(),
                            options: vec![option(MaterialKind::Resource, "Agricium", 0.36)],
                            ..Slot::default()
                        },
                        Slot {
                            name: "Emitter".into(),
                            options: vec![option(MaterialKind::Item, "Hadanite", 7.0)],
                            ..Slot::default()
                        },
                    ],
                }],
                ..Recipe::default()
            },
            // A recipe whose product has no name: the name comes from the tag, as with scmdb's file.
            Recipe { guid: "b2".into(), tag: "BP_CRAFT_RADR_GNRP_S03_Idris_TEMP".into(), ..Recipe::default() },
        ];
        let stamp = |source: &str| Stamp {
            format: CACHE_FORMAT,
            archive: path.clone(),
            size,
            modified,
            filled: false,
            attempt: 0,
            source: source.into(),
            values_mark: ITEM_VALUES_MARK,
            no_mining: false,
        };
        write_cache(&file, &Stored { stamp: stamp("archive"), values: values.clone() }).unwrap();
        let kept = kept_for_archive(&dir, &file).expect("the values of this archive");
        let items = versekit_core::injection::item_info::items_from_412(&recipe_file(&kept), None, &Default::default());
        let cannon = items.iter().find(|item| item.tag == "BP_CRAFT_AMRS_LaserCannon_S1").expect("the cannon");
        assert_eq!((cannon.base.as_str(), cannon.entity.as_str()), ("Omnisky III Cannon", "e1"));
        assert_eq!(cannon.first_tier, Some((2, versekit_core::jsonio::Value::int(540))));
        assert!(items.iter().any(|item| item.base == "RADR GNRP S03 Idris"), "{items:?}");
        // Values of scmdb, and values of the archive before a patch, do not count.
        write_cache(&file, &Stored { stamp: stamp("scmdb"), values: values.clone() }).unwrap();
        assert!(kept_for_archive(&dir, &file).is_none());
        write_cache(&file, &Stored { stamp: stamp("archive"), values }).unwrap();
        fs::write(dir.join(ARCHIVE_NAME), b"the archive after a patch").unwrap();
        assert!(kept_for_archive(&dir, &file).is_none(), "the archive changed");
    }

    #[test]
    fn the_slots_of_the_ships_wait_while_the_game_runs() {
        let dir = folder("playing");
        let file = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        fs::write(dir.join(ARCHIVE_NAME), b"archive").unwrap();
        let (path, size, modified) = archive_stamp(Some(&dir));
        let stamp = Stamp {
            format: CACHE_FORMAT,
            archive: path,
            size,
            modified,
            filled: true,
            attempt: 1,
            source: "archive".into(),
            values_mark: ITEM_VALUES_MARK,
            no_mining: false,
        };
        write_cache(&file, &Stored { stamp, values: GameValues::default() }).unwrap();
        // The slot file is missing, but the game runs: nothing is read now.
        assert!(start(Some(&dir), &file, Arc::new(Playing)).rebuild.is_none(), "the game runs");
        // Counter-check: with the game closed the same cache is due.
        assert!(start(Some(&dir), &file, Arc::new(Offline)).rebuild.is_some(), "the game is closed");
    }

    /// A supply that brings values from scmdb, as a computer with network does.
    struct Brings;

    impl Supply for Brings {
        fn scmdb_values(&self, _build: &str) -> Result<GameValues, String> {
            Ok(GameValues::default())
        }
        fn current_build(&self) -> Result<String, String> {
            Ok("4.10.3-live.1".into())
        }
        fn corrections(&self, _build: Option<&str>) -> (Vec<Correction>, Option<String>) {
            (Vec::new(), None)
        }
    }

    /// The values handed on name the maker at the product where only the blueprint has it.
    #[test]
    fn the_values_read_name_the_maker_of_a_product_that_has_none() {
        struct Helmet;
        impl Supply for Helmet {
            fn scmdb_values(&self, _build: &str) -> Result<GameValues, String> {
                let mut values = GameValues::default();
                values.items.insert("h".into(), crate::values::ItemValues { guid: "h".into(), ..Default::default() });
                values.recipes.push(crate::values::Recipe {
                    tag: "BP_CRAFT_clda_helmet".into(),
                    product: Some("h".into()),
                    manufacturer: Some("Caldera".into()),
                    ..Default::default()
                });
                Ok(values)
            }
            fn current_build(&self) -> Result<String, String> {
                Ok("5.0.0-live.1".into())
            }
            fn corrections(&self, _build: Option<&str>) -> (Vec<Correction>, Option<String>) {
                (Vec::new(), None)
            }
        }
        let file = folder("makers").join(CACHE_FILE).to_string_lossy().into_owned();
        let maker = |values: &GameValues| values.items["h"].manufacturer.clone();
        let built = start(None, &file, Arc::new(Helmet)).rebuild.expect("a reading").run().expect("values");
        assert_eq!(maker(&built.values).as_deref(), Some("Caldera"));
        // The cache as the version before kept it, of the same build: shown without the maker, then read again once.
        let mut kept = read_cache(&file).expect("a cache");
        kept.stamp.values_mark = 1;
        kept.values.recipes[0].manufacturer = None;
        kept.values.items.get_mut("h").unwrap().manufacturer = None;
        write_cache(&file, &kept).unwrap();
        let updated = start(None, &file, Arc::new(Helmet));
        assert_eq!(maker(&updated.values.expect("the old values")), None);
        assert!(updated.rebuild.expect("read again").run().is_some());
        let after = start(None, &file, Arc::new(Helmet));
        assert_eq!(maker(&after.values.expect("the new values")).as_deref(), Some("Caldera"));
        assert!(after.rebuild.is_none(), "only once");
    }

    /// A cache with the mark before the positions of the recipe slots is read again once and has them then.
    #[test]
    fn a_cache_with_the_makers_of_the_descriptions_gets_the_slot_positions_once() {
        struct Positions;
        impl Supply for Positions {
            fn scmdb_values(&self, _build: &str) -> Result<GameValues, String> {
                let slot = crate::values::Slot {
                    name: "Barrel".into(),
                    options: Vec::new(),
                    modifiers: Vec::new(),
                    positions: vec![versekit_core::recipe_position::Position::mandatory(0)],
                };
                let mut values = GameValues::default();
                values.recipes.push(crate::values::Recipe {
                    tag: "BP_CRAFT_gun".into(),
                    tiers: vec![crate::values::RecipeTier { craft_time_seconds: None, slots: vec![slot] }],
                    ..Default::default()
                });
                Ok(values)
            }
            fn current_build(&self) -> Result<String, String> {
                Ok("5.0.0-live.1".into())
            }
            fn corrections(&self, _build: Option<&str>) -> (Vec<Correction>, Option<String>) {
                (Vec::new(), None)
            }
        }
        let file = folder("positions").join(CACHE_FILE).to_string_lossy().into_owned();
        let positions = |values: &GameValues| values.recipes[0].tiers[0].slots[0].positions.len();
        let built = start(None, &file, Arc::new(Positions)).rebuild.expect("a reading").run().expect("values");
        assert_eq!(positions(&built.values), 1);
        let mut kept = read_cache(&file).expect("a cache");
        kept.stamp.values_mark = 3;
        kept.values.recipes[0].tiers[0].slots[0].positions.clear();
        write_cache(&file, &kept).unwrap();
        let updated = start(None, &file, Arc::new(Positions));
        assert_eq!(positions(&updated.values.expect("the old values")), 0);
        assert!(updated.rebuild.expect("read again").run().is_some());
        let after = start(None, &file, Arc::new(Positions));
        assert_eq!(positions(&after.values.expect("the new values")), 1);
        assert!(after.rebuild.is_none(), "only once");
    }

    /// A cache with 0 seconds for taking apart shows the default at once and is read again once.
    #[test]
    fn a_cache_without_the_time_of_taking_apart_shows_the_default_and_is_read_again_once() {
        struct Longer;
        impl Supply for Longer {
            fn scmdb_values(&self, _build: &str) -> Result<GameValues, String> {
                let mut values = GameValues::default();
                values.dismantle.seconds = 40;
                Ok(values)
            }
            fn current_build(&self) -> Result<String, String> {
                Ok("5.0.0-live.1".into())
            }
            fn corrections(&self, _build: Option<&str>) -> (Vec<Correction>, Option<String>) {
                (Vec::new(), None)
            }
        }
        let file = folder("dismantle").join(CACHE_FILE).to_string_lossy().into_owned();
        start(None, &file, Arc::new(Longer)).rebuild.expect("a reading").run().expect("values");
        let mut kept = read_cache(&file).expect("a cache");
        kept.stamp.values_mark = 4;
        kept.values.dismantle.seconds = 0;
        write_cache(&file, &kept).unwrap();
        let updated = start(None, &file, Arc::new(Longer));
        assert_eq!(updated.values.expect("the old values").dismantle.seconds, 15);
        assert!(updated.rebuild.expect("read again").run().is_some());
        let after = start(None, &file, Arc::new(Longer));
        assert_eq!(after.values.expect("the new values").dismantle.seconds, 40);
        assert!(after.rebuild.is_none(), "only once");
    }

    /// A cache file that cannot be written (a read-only folder, a full disk): the values are read once per run and
    /// held in memory, not again at every page that asks for them.
    #[test]
    fn values_that_cannot_be_kept_are_read_once_per_run_and_not_at_every_ask() {
        let dir = folder("unwritable");
        // A file where the folder of the cache should be: nothing can be written below it.
        let blocker = dir.join("gesperrt");
        fs::write(&blocker, b"no folder").unwrap();
        let file = blocker.join(CACHE_FILE).to_string_lossy().into_owned();
        let supply: Arc<dyn Supply> = Arc::new(Brings);
        let first = start(None, &file, Arc::clone(&supply));
        assert!(first.values.is_none() && first.rebuild.is_some(), "nothing is kept yet");
        assert!(first.rebuild.unwrap().run().is_some(), "the values of the supply");
        assert!(fs::metadata(&file).is_err(), "and they could not be written");
        for _ in 0..3 {
            let again = start(None, &file, Arc::clone(&supply));
            assert!(again.rebuild.is_none(), "the values of this run are held in memory");
            assert!(again.values.is_some());
        }
        // Another cache file is no business of it.
        assert!(start(None, &dir.join("woanders.json").to_string_lossy(), Arc::clone(&supply)).rebuild.is_some());
        // The failure is told once per cache file.
        let stored = Stored {
            stamp: Stamp {
                format: CACHE_FORMAT,
                archive: String::new(),
                size: 0,
                modified: 0,
                filled: true,
                attempt: 0,
                source: "scmdb".into(),
                values_mark: ITEM_VALUES_MARK,
                no_mining: false,
            },
            values: GameValues::default(),
        };
        let name = format!("nicht-schreibbar-{}", versekit_core::testdir::run_tag());
        assert!(remember_unwritten(&name, &stored), "the first time it is told");
        assert!(!remember_unwritten(&name, &stored), "never again");
    }

    #[test]
    fn a_cache_that_scmdb_did_not_fill_is_read_again_after_the_pause_only_with_network() {
        let dir = folder("retry");
        let file = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        let stamp = Stamp {
            format: CACHE_FORMAT,
            archive: String::new(),
            size: 0,
            modified: 0,
            filled: false,
            attempt: now().saturating_sub(RETRY_SECONDS + 10),
            source: "archive".into(),
            values_mark: ITEM_VALUES_MARK,
            no_mining: false,
        };
        write_cache(&file, &Stored { stamp, values: GameValues::default() }).unwrap();
        assert!(start(None, &file, Arc::new(Offline)).rebuild.is_none(), "no network: asking again is pointless");
        let online = Runtime::for_host(&host(""));
        assert!(start(None, &file, Arc::new(online)).rebuild.is_some());
        let off = Runtime::for_host(&host("1"));
        assert!(start(None, &file, Arc::new(off)).rebuild.is_none(), "switched off in the environment given");
    }

    /// A made-up computer with `VERSEKIT_NO_NET` set to `no_net`.
    fn host(no_net: &str) -> versekit_core::paths::Host {
        versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_NO_NET, no_net)],
            "/",
        )
    }

    /// The switch of the environment given holds for every request, whatever the shell of the
    /// check has; switched off, the own corrections still come.
    #[test]
    fn the_runtime_supply_follows_the_switch_of_the_environment_given() {
        let off = Runtime::for_host(&host("1"));
        assert!(off.is_off());
        assert_eq!(off.current_build(), Err("offline".to_string()));
        assert_eq!(off.scmdb_values("4.3.1-live.1").map(|_| ()), Err("offline".to_string()));
        let (list, why) = off.corrections(Some("4.3.1-live.1"));
        assert_eq!((list.len(), why.as_deref()), (corrections::built_in().len(), Some("offline")));
        assert!(!Runtime::for_host(&host("")).is_off());
        assert!(!Runtime::for_host(&host("0")).is_off());
    }

    #[test]
    fn a_cache_of_another_layout_is_not_used() {
        // A folder name of its own: another check of this file uses "format", and the two run side by side.
        let dir = folder("anderes-format");
        let file = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        fs::write(&file, "{\"stamp\": {}, \"values\": {}}").unwrap();
        assert!(start(None, &file, Arc::new(Offline)).values.is_none());
    }
}
