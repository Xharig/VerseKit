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

//! The catalog the blueprint list shows, built from the game data.
//!
//! The list reads a [`CatalogCache`]. [`list_catalog`] builds one from the
//! installed `Data.p4k` and keeps it in [`CACHE_FILE`], so the archive is
//! read once per patch and not at every start. The stamp of that file names
//! the archive (path, size, time) and whether scmdb's catalog could be had;
//! when the archive changes, or the file is broken, it is built again.
//!
//! Where the catalog comes from (the same order of precedence as the game
//! values, see `value_source`):
//!
//! | Source | What for |
//! |---|---|
//! | the own corrections (`bp-overrides.json`, `versekit_core::overrides`) | class, size and grade; set on every catalog handed out, above all else; a variant without a size takes its base's |
//! | the user's `Data.p4k` | blueprints, items, contracts, starter blueprints, reputation limits, shareable, cooldown; always first |
//! | the known errors in the data (`corrections`) | applied while reading |
//! | scmdb's catalog of the same build, fetched at run time ([`Supply`]) | rewards and places the data do not state, and the standing cross-check; the whole catalog when the archive cannot be read |
//! | the 4.12 cache | shown while the first build runs, nothing else |
//!
//! A window does not wait for the build: [`start_catalog`] answers at once
//! with the best catalog at hand (the current cache; else the last one built
//! from the same archive; else the 4.12 cache) and hands over the [`Rebuild`]
//! that is still due. [`Rebuild::spawn`] runs it in a thread of its own, and
//! [`Pending::poll`] brings the result back.
//!
//! Names are read in English: they are the keys of the collection, the
//! watch list and the farm notes, which 4.12 wrote with the English names.
//!
//! The patch a blueprint came with (`since`) is not in the game data: it
//! comes from this device's own observation, see
//! `versekit_core::patch_history`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
use versekit_core::language::SpawnWithLanguage as _;

use versekit_core::build_progress::{self as progress, Step};
use versekit_core::catalog_cache::{self, Blueprint as ListBlueprint, CatalogCache, Mission, Place, Way};
use versekit_core::injection::texts::UNCERTAIN;
use versekit_core::injection::{item_stats, reputation};
use versekit_core::jsonio::{self, Map, Value};
use versekit_core::paths::{Host, Paths, name_key};
use versekit_core::text::py_strip;
use versekit_core::{patch_history, writeguard};

use crate::corrections::{self, Correction};
use crate::{
    ARCHIVE_NAME, Catalog, ContractEntry, GameData, Item, Language, Offered, Source, SourceKind, scmdb, scmdb_catalog,
};

/// The cache of the catalog built from the game data, in the subfolder `Intern`.
pub const CACHE_FILE: &str = "katalog-spieldaten.json";

/// The version of the cache layout; a cache of another version is built again.
/// 3: the contracts carry the values the notes in the game text need.
/// 4: the blueprints carry the tag, subtype and kind of their recipe.
/// 5: the file carries the text keys of every crafted item (`beschreibungen`).
/// 6: building it also writes the reputation and terms of every contract read from the game data (`auftragsruf.json`).
/// 7: the file carries the stock values of every weapon and component (`werte`).
/// 8: the contracts carry their text keys from the game data, and the build is named after the launcher.
/// 9: a title the contractor gives is a contract of its own, a contract whose blueprints come only at another result
///    than its completion counts as not sure (`unsicher`), the contracts carry their ranks, chance, payout and gain
///    from the game data where scmdb names none, and building it writes the regions of the contracts from the star
///    map of the game data (`auftragsruf.json`), with the faction that gives each contract in its terms
///    (`auftraggeber`).
/// 10: the regions of the contracts also name the places the location queries of the contracts lead to.
/// 11: the catalog file lists the item name keys the English original lacks (`namen_fehlen`).
/// 12: what the game data state about a contract leads over scmdb, and the blueprints per system (`je_system`) and
///    the levels without blueprints (`leer`, `stufen`) come from the game data.
/// 13: the place of a way comes from the game data, scmdb's only where they place the contract in no known system.
/// 14: a contract whose title the game fills with a text of the contractor names the titles shown in its place
///     (`zeigt`).
/// 15: a text the game marks as untranslated (`TRANSLATION NOT FOUND`) gives way to the English one.
/// 16: each contract keeps its own blueprints (`vertraege`), and a contract names the further descriptions its variants
///     show (`texte`).
/// 17: a way whose contracts have only a base value keeps it in `uec_ca`, and the reputation gain is the share of the
///     giver.
/// 18: a way names the ranks asked for beside its own (`zweitruf`), as the reputation table does.
/// 19: the reputation table marks the starter contracts (`start`), and the rank of a way is the highest its own faction
///     asks for on that scale.
pub const CACHE_FORMAT: i64 = 19;

/// The lock file beside the cache file that keeps two builds of the same catalog apart, in one process and between
/// the main window and the overlay.
pub const BUILD_LOCK_FILE: &str = "katalog-neubau.lock";

/// How long a build waits for another one of the same catalog before it builds anyway.
const BUILD_LOCK_WAIT: std::time::Duration = std::time::Duration::from_secs(2 * 3600);

/// The oldest layout of the cache that stands in until the catalog is built anew: from 3 the contracts carry the
/// values the list shows.
const OLDEST_STAND_IN: i64 = 3;

/// Seconds until scmdb is asked again after it could not be had, as 4.12 does.
pub const RETRY_SECONDS: u64 = 6 * 3600;

/// So many ways per blueprint are kept, the easiest first (4.12 `SOURCES_PER_BP`).
const WAYS_PER_BLUEPRINT: usize = 12;

/// So many places are named per contract (4.12 `PLACES_PER_CONTRACT`).
const PLACES_PER_CONTRACT: usize = 4;

/// What the catalog takes from the network besides the archive: the known
/// errors in the data and scmdb's catalog. Nothing of it is shipped.
pub trait Supply: Send + Sync {
    /// scmdb's current LIVE build, for a catalog without an archive.
    ///
    /// # Errors
    ///
    /// Why it could not be had.
    fn current_build(&self) -> Result<String, String>;

    /// The corrections for `build`, and why scmdb's list is missing.
    fn corrections(&self, build: Option<&str>) -> (Vec<Correction>, Option<String>);

    /// scmdb's catalog of `build`, with the `corrections` applied to it.
    ///
    /// # Errors
    ///
    /// Why it could not be had.
    fn catalog(&self, build: &str, corrections: &[Correction]) -> Result<CatalogCache, String>;

    /// Whether the network is switched off, so that asking again is pointless.
    fn is_off(&self) -> bool {
        false
    }
}

/// The supply at run time: scmdb's mirror, then scmdb.net (`VERSEKIT_NO_NET`
/// switches it off).
#[derive(Clone, Debug)]
pub struct Runtime {
    user_agent: String,
}

impl Runtime {
    /// A supply that names VerseKit in its requests.
    pub fn new(user_agent: impl Into<String>) -> Self {
        Self { user_agent: user_agent.into() }
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new(versekit_core::basetool::config::user_agent(versekit_core::edition::VERSION))
    }
}

impl Supply for Runtime {
    fn current_build(&self) -> Result<String, String> {
        scmdb::current_build(&self.user_agent).map_err(|error| error.to_string())
    }

    fn corrections(&self, build: Option<&str>) -> (Vec<Correction>, Option<String>) {
        let (list, error) = corrections::collect(build, &self.user_agent);
        (list, error.map(|error| error.to_string()))
    }

    fn catalog(&self, build: &str, corrections: &[Correction]) -> Result<CatalogCache, String> {
        scmdb_catalog::fetch(build, corrections, &self.user_agent).map_err(|error| error.to_string())
    }

    fn is_off(&self) -> bool {
        versekit_core::envvars::process_var(versekit_core::envvars::ENV_NO_NET)
            .is_some_and(|value| !value.is_empty() && value != "0")
    }
}

/// No supply: only VerseKit's own corrections and the archive.
#[derive(Clone, Copy, Debug, Default)]
pub struct Offline;

impl Supply for Offline {
    fn current_build(&self) -> Result<String, String> {
        Err("offline".into())
    }

    fn corrections(&self, _build: Option<&str>) -> (Vec<Correction>, Option<String>) {
        (corrections::built_in(), Some("offline".into()))
    }

    fn catalog(&self, _build: &str, _corrections: &[Correction]) -> Result<CatalogCache, String> {
        Err("offline".into())
    }

    fn is_off(&self) -> bool {
        true
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The catalog for the blueprint list: from the installed game, else from
/// scmdb; `None` when there is neither.
pub fn list_catalog(paths: &Paths) -> Option<CatalogCache> {
    let archive = paths.archive_file().map(PathBuf::from);
    list_catalog_file(paths, archive.as_deref(), &paths.app_file(CACHE_FILE))
}

/// Like [`list_catalog`], never asking the network and never waiting for a build while a catalog stands in: the
/// cache, else the last build of the same archive, else the 4.12 cache; only without any of them the archive is
/// read. For a caller that needs a catalog now (the overlay at its start): a build reads the archive, and that waits
/// as long as the game runs; the window builds the catalog and completes it from scmdb.
pub fn list_catalog_offline(paths: &Paths) -> Option<CatalogCache> {
    let archive = paths.archive_file().map(PathBuf::from);
    list_catalog_at_once(paths, archive.as_deref(), &paths.app_file(CACHE_FILE), Arc::new(Offline))
}

/// Like [`list_catalog_offline`], but never waits for the game to close: without a catalog that stands in, the
/// archive is read only when it may be read now; else `None`. For a caller that holds a lock the window waits for
/// (the sync of the Basetool holds the lock of the saves while it matches names against the catalog).
pub fn list_catalog_now(paths: &Paths) -> Option<CatalogCache> {
    let archive = paths.archive_file().map(PathBuf::from);
    let cache = paths.app_file(CACHE_FILE);
    let start = start_in(paths, archive.as_deref(), &cache, true, Arc::new(Offline), now());
    if start.catalog.is_some() {
        return start.catalog;
    }
    let readable = archive.as_deref().is_none_or(|archive| {
        !archive.is_file()
            || (versekit_core::archive_lock::may_read_archive(paths, archive)
                && versekit_core::archive_lock::may_read_archive(versekit_core::paths::global(), archive))
    });
    if !readable {
        return None;
    }
    list_catalog_archive(paths, archive.as_deref(), &cache, Arc::new(Offline))
}

/// [`list_catalog_offline`] with the archive, the cache file and the `supply` given.
pub fn list_catalog_at_once(
    paths: &Paths,
    archive: Option<&Path>,
    cache_file: &str,
    supply: Arc<dyn Supply>,
) -> Option<CatalogCache> {
    let start = start_in(paths, archive, cache_file, true, Arc::clone(&supply), now());
    if start.catalog.is_some() {
        return start.catalog;
    }
    list_catalog_archive(paths, archive, cache_file, supply)
}

/// Like [`list_catalog`], with the channel folder (`None`: no installation)
/// and the cache file given. Waits for the build when one is due; a window
/// takes [`start_catalog_in`] instead.
pub fn list_catalog_in(paths: &Paths, channel_folder: Option<&Path>, cache_file: &str) -> Option<CatalogCache> {
    list_catalog_with(paths, channel_folder, cache_file, Arc::new(Runtime::default()))
}

/// Like [`list_catalog_in`], with the archive file itself given (`None`: no
/// archive).
pub fn list_catalog_file(paths: &Paths, archive: Option<&Path>, cache_file: &str) -> Option<CatalogCache> {
    list_catalog_archive(paths, archive, cache_file, Arc::new(Runtime::default()))
}

/// The archive file in a channel folder.
fn archive_in(channel_folder: Option<&Path>) -> Option<PathBuf> {
    channel_folder.map(|folder| folder.join(ARCHIVE_NAME))
}

/// Like [`list_catalog_in`], with the `supply` given.
pub fn list_catalog_with(
    paths: &Paths,
    channel_folder: Option<&Path>,
    cache_file: &str,
    supply: Arc<dyn Supply>,
) -> Option<CatalogCache> {
    list_catalog_archive(paths, archive_in(channel_folder).as_deref(), cache_file, supply)
}

/// Like [`list_catalog_with`], with the archive file itself given.
pub fn list_catalog_archive(
    paths: &Paths,
    archive: Option<&Path>,
    cache_file: &str,
    supply: Arc<dyn Supply>,
) -> Option<CatalogCache> {
    let start = start_in(paths, archive, cache_file, false, Arc::clone(&supply), now());
    let Some(rebuild) = start.rebuild else { return start.catalog };
    // A build that fails (the archive cannot be read for a while), or another build of the same catalog that is
    // still running: the last build of the same archive stands in, only then the 4.12 cache.
    let stand_in = || start_in(paths, archive, cache_file, true, Arc::clone(&supply), now()).catalog;
    match rebuild.run_if_free() {
        Some(built) => built.or_else(stand_in),
        None => start.catalog.or_else(stand_in),
    }
}

/// What the list shows first, and what is still to do.
pub struct Start {
    /// The catalog to show at once: the cache of this archive; when that is
    /// out of date or broken, the last cache built from the same archive;
    /// else the 4.12 cache. `None` when there is none of them.
    pub catalog: Option<CatalogCache>,
    /// The build that brings the catalog up to date; `None` when `catalog` is
    /// up to date already.
    pub rebuild: Option<Rebuild>,
}

/// The catalog for the blueprint list without waiting for the build: see
/// [`start_catalog_in`].
pub fn start_catalog(paths: &Paths) -> Start {
    let archive = paths.archive_file().map(PathBuf::from);
    start_catalog_file(paths, archive.as_deref(), &paths.app_file(CACHE_FILE))
}

/// Like [`start_catalog`], with the channel folder (`None`: no installation)
/// and the cache file given. Reads the cache file and, at most, the 4.12
/// cache; never the archive and never the network.
pub fn start_catalog_in(paths: &Paths, channel_folder: Option<&Path>, cache_file: &str) -> Start {
    start_catalog_with(paths, channel_folder, cache_file, Arc::new(Runtime::default()))
}

/// Like [`start_catalog_in`], with the `supply` the build will use.
pub fn start_catalog_with(
    paths: &Paths,
    channel_folder: Option<&Path>,
    cache_file: &str,
    supply: Arc<dyn Supply>,
) -> Start {
    start_catalog_archive(paths, archive_in(channel_folder).as_deref(), cache_file, supply)
}

/// Like [`start_catalog_in`], with the archive file itself given (`None`: no
/// archive).
pub fn start_catalog_file(paths: &Paths, archive: Option<&Path>, cache_file: &str) -> Start {
    start_catalog_archive(paths, archive, cache_file, Arc::new(Runtime::default()))
}

/// Like [`start_catalog_with`], with the archive file itself given.
pub fn start_catalog_archive(
    paths: &Paths,
    archive: Option<&Path>,
    cache_file: &str,
    supply: Arc<dyn Supply>,
) -> Start {
    start_in(paths, archive, cache_file, true, supply, now())
}

/// A build **now**, whatever the cache says: the button "Jetzt neu holen" of the page Erkennung. The
/// archive is read again and scmdb is asked again; the cache file is written when it worked. Run it in a thread
/// of its own ([`Rebuild::spawn`]).
pub fn rebuild_now(paths: &Paths) -> Rebuild {
    let archive = paths.archive_file().map(PathBuf::from);
    rebuild_now_archive(paths, archive.as_deref(), &paths.app_file(CACHE_FILE), Arc::new(Runtime::default()))
}

/// [`rebuild_now`] with the archive, the cache file and the `supply` given.
pub fn rebuild_now_archive(
    paths: &Paths,
    archive: Option<&Path>,
    cache_file: &str,
    supply: Arc<dyn Supply>,
) -> Rebuild {
    let archive = archive.map(Path::to_path_buf).filter(|path| path.is_file());
    Rebuild {
        host: paths.host.clone(),
        stamp: stamp(archive.as_deref()),
        archive,
        cache_file: cache_file.to_string(),
        legacy: OnceLock::new(),
        supply,
        forced: true,
    }
}

/// Whether the catalog file was not built from the installed archive as it is now, in the layout of this version
/// ([`CACHE_FORMAT`]): it is missing, older, or another archive or patch. False without an archive, as there is
/// nothing to read anew. Reads only the cache file.
pub fn catalog_behind(paths: &Paths) -> bool {
    let archive = paths.archive_file().map(PathBuf::from);
    catalog_behind_file(archive.as_deref(), &paths.app_file(CACHE_FILE))
}

/// [`catalog_behind`] with the archive and the cache file given.
pub fn catalog_behind_file(archive: Option<&Path>, cache_file: &str) -> bool {
    let Some(archive) = archive.filter(|path| path.is_file()) else { return false };
    // Built in this run, though the file could not be written: not behind, or every ask would build it again.
    if unwritten(cache_file).is_some_and(|(kept, _)| same_archive(&kept, &stamp(Some(archive)))) {
        return false;
    }
    let stored = jsonio::read_json(cache_file).ok();
    reputation_behind(cache_file, true)
        || !stored
            .as_ref()
            .and_then(|data| data.get("quelle"))
            .is_some_and(|source| same_archive(source, &stamp(Some(archive))))
}

/// Whether the reputation table or the offers of Wikelo beside the cache file were written by an older version
/// ([`reputation::behind_file`], [`crate::wikelo::behind_file`]): the catalog build writes them, so the catalog is built
/// anew. With an archive (`with_archive`) a missing file of the offers counts as behind as well: the build reads them
/// from the archive and always writes the file.
fn reputation_behind(cache_file: &str, with_archive: bool) -> bool {
    let table = Path::new(cache_file).with_file_name(reputation::CACHE_FILE);
    let offers = Path::new(cache_file).with_file_name(crate::wikelo::CACHE_FILE);
    reputation::behind_file(&table.to_string_lossy())
        || crate::wikelo::behind_file(&offers.to_string_lossy())
        || (with_archive && !offers.is_file())
}

/// The build of the installed game as the catalog names it (`4.10.3-live.13165946`, the name of the launcher), when the
/// catalog file was built from the installed archive as it is now, in the layout of this version; `None` otherwise (no
/// archive, no catalog, or one that lags behind). Reads only the cache file, never the archive or the network.
pub fn installed_build(paths: &Paths) -> Option<String> {
    let archive = paths.archive_file().map(PathBuf::from).filter(|path| path.is_file())?;
    installed_build_file(&archive, &paths.app_file(CACHE_FILE))
}

/// [`installed_build`] with the archive and the cache file given.
fn installed_build_file(archive: &Path, cache_file: &str) -> Option<String> {
    let stored = jsonio::read_json(cache_file).ok()?;
    let current = stored.get("quelle").is_some_and(|source| same_archive(source, &stamp(Some(archive))));
    let version = stored.get("version").and_then(Value::as_str).filter(|version| !version.is_empty())?;
    current.then(|| version.to_string())
}

/// The catalog brought up to date for the background after the start: built when [`catalog_behind`] says it lags,
/// else the catalog another build (of this process or the other one) wrote meanwhile; scmdb's part, should it be
/// missing, follows with the next build the list starts. `None` when neither the archive nor scmdb gives a catalog.
pub fn refresh_catalog(paths: &Paths) -> Option<CatalogCache> {
    let archive = paths.archive_file().map(PathBuf::from);
    refresh_catalog_archive(paths, archive.as_deref(), &paths.app_file(CACHE_FILE), Arc::new(Runtime::default()))
}

/// [`refresh_catalog`] with the archive, the cache file and the `supply` given.
pub fn refresh_catalog_archive(
    paths: &Paths,
    archive: Option<&Path>,
    cache_file: &str,
    supply: Arc<dyn Supply>,
) -> Option<CatalogCache> {
    let lock = build_lock(cache_file);
    let refreshed = if catalog_behind_file(archive, cache_file) {
        rebuild_now_archive(paths, archive, cache_file, supply).build_now(paths)
    } else {
        let stored = jsonio::read_json(cache_file).ok().as_ref().and_then(non_empty);
        stored.or_else(|| unwritten(cache_file).map(|(_, catalog)| catalog)).map(|catalog| corrected(paths, catalog))
    };
    drop(lock);
    refreshed
}

/// The seconds since 1970 the stored cache says scmdb was asked at, and
/// what it was asked for: the build it brought (empty: it could not be had,
/// `-`: it was not asked for).
fn scmdb_state(source: Option<&Value>) -> (String, u64) {
    let build = source.and_then(|s| s.get("scmdb")).and_then(Value::as_str).unwrap_or_default().to_string();
    let tried =
        source.and_then(|s| s.get("versuch")).and_then(Value::as_str).and_then(|text| text.parse().ok()).unwrap_or(0);
    (build, tried)
}

/// Whether the stored cache is up to date for `stamp`: the same archive in
/// the same layout and scmdb either brought or not due to be asked again.
/// Without an archive the catalog of scmdb is asked for again after
/// [`RETRY_SECONDS`], as a patch cannot be seen.
fn is_current(source: Option<&Value>, stamp: &Value, has_archive: bool, supply: &dyn Supply, now: u64) -> bool {
    let Some(source) = source else { return false };
    if !same_archive(source, stamp) {
        return false;
    }
    let (build, tried) = scmdb_state(Some(source));
    let waited = now.saturating_sub(tried);
    if !has_archive {
        return supply.is_off() || waited < RETRY_SECONDS;
    }
    // With an archive scmdb adds to it: asked again only when it is missing.
    !build.is_empty() || supply.is_off() || waited < RETRY_SECONDS
}

/// Whether the stored cache was built in the layout of `stamp` from the archive it names, as it is now.
fn same_archive(source: &Value, stamp: &Value) -> bool {
    let same = |key: &str| source.get(key) == stamp.get(key);
    same("format") && same_archive_path(source, stamp) && same("archiv_stand")
}

/// Whether two stamps name the same archive file: the same place, not only the same text. The path of a channel
/// comes in another spelling (case, slash) or as a link to another folder (HOTFIX as a junction to LIVE) without
/// the file being another; the size and time of the file (`archiv_stand`) tell whether it changed.
fn same_archive_path(source: &Value, stamp: &Value) -> bool {
    match (source.get("archiv"), stamp.get("archiv")) {
        (Some(Value::Str(a)), Some(Value::Str(b))) => a == b || versekit_core::paths::same_place(a, b),
        (a, b) => a == b,
    }
}

/// Whether the craft data of the catalog (kind, size, grade, class) lag behind `scmdb_build`, the build scmdb names
/// as current (`_scmdb_tick` of 4.12): there is no catalog, or with an archive the cache is not up to date for it
/// (a patch, or scmdb's part missing for [`RETRY_SECONDS`]), or without an archive, where scmdb's catalog stands
/// in, the cache holds another build. Reads only the cache file, never the archive or the network.
pub fn craft_data_behind(paths: &Paths, scmdb_build: &str) -> bool {
    let archive = paths.archive_file().map(PathBuf::from);
    craft_data_behind_file(archive.as_deref(), &paths.app_file(CACHE_FILE), scmdb_build, &Runtime::default(), now())
}

/// [`craft_data_behind`] with the archive, the cache file, the supply and the time given.
fn craft_data_behind_file(
    archive: Option<&Path>,
    cache_file: &str,
    scmdb_build: &str,
    supply: &dyn Supply,
    now: u64,
) -> bool {
    let archive = archive.filter(|path| path.is_file());
    let stamp = stamp(archive);
    let stored = jsonio::read_json(cache_file).ok();
    let source = stored.as_ref().and_then(|data| data.get("quelle"));
    let Some(catalog) = stored.as_ref().and_then(non_empty) else { return true };
    if archive.is_some() {
        return !is_current(source, &stamp, true, supply, now);
    }
    !source.is_some_and(|source| same_archive(source, &stamp))
        || (!scmdb_build.is_empty() && catalog.version != scmdb_build)
}

/// [`start_catalog_in`]; without `stand_in` a build that is due comes with no
/// catalog to show meanwhile (for a caller that waits for the build anyway).
fn start_in(
    paths: &Paths,
    archive: Option<&Path>,
    cache_file: &str,
    stand_in: bool,
    supply: Arc<dyn Supply>,
    now: u64,
) -> Start {
    let archive = archive.map(Path::to_path_buf).filter(|path| path.is_file());
    let stamp = stamp(archive.as_deref());
    let stored = jsonio::read_json(cache_file).ok();
    let source = stored.as_ref().and_then(|data| data.get("quelle"));
    if is_current(source, &stamp, archive.is_some(), &*supply, now)
        && !reputation_behind(cache_file, archive.is_some())
        && let Some(catalog) = stored.as_ref().and_then(non_empty)
    {
        return Start { catalog: Some(corrected(paths, catalog)), rebuild: None };
    }
    // The build of this run whose cache file could not be written is as good as a cache file: not read again.
    if let Some((kept, catalog)) = unwritten(cache_file)
        && is_current(Some(&kept), &stamp, archive.is_some(), &*supply, now)
    {
        return Start { catalog: Some(corrected(paths, catalog)), rebuild: None };
    }
    let rebuild = |legacy: OnceLock<Option<CatalogCache>>| Rebuild {
        host: paths.host.clone(),
        archive: archive.clone(),
        stamp: stamp.clone(),
        cache_file: cache_file.to_string(),
        legacy,
        supply: Arc::clone(&supply),
        forced: false,
    };
    if !stand_in {
        return Start { catalog: None, rebuild: Some(rebuild(OnceLock::new())) };
    }
    // The last build stands in before the 4.12 cache, if it was made from the same archive (or from none, as there
    // is none), in this layout or an older one the reading still understands: after an update that changed the
    // layout, while the game runs and the archive waits, the list is never empty.
    let readable = |old: &Value| match old.get("format") {
        Some(Value::Int(text)) => {
            text.parse::<i64>().is_ok_and(|format| (OLDEST_STAND_IN..=CACHE_FORMAT).contains(&format))
        }
        _ => false,
    };
    let same_archive = |old: &Value| readable(old) && same_archive_path(old, &stamp);
    if let Some(data) = stored.as_ref().filter(|_| source.is_some_and(same_archive))
        && let Some(catalog) = non_empty(data)
    {
        return Start { catalog: Some(corrected(paths, catalog)), rebuild: Some(rebuild(OnceLock::new())) };
    }
    let legacy = catalog_cache::load(paths);
    Start {
        catalog: legacy.clone().map(|catalog| corrected(paths, catalog)),
        rebuild: Some(rebuild(OnceLock::from(legacy))),
    }
}

/// The catalog with the own corrections of `bp-overrides.json` set on it, which come before the game data and
/// scmdb. They are set on what is handed out, never kept in the cache file, so a changed file counts at the next
/// load.
fn corrected(paths: &Paths, mut catalog: CatalogCache) -> CatalogCache {
    versekit_core::overrides::Overrides::load(paths).apply(&mut catalog);
    catalog
}

/// The catalog a cache file holds; `None` when it holds no blueprint.
fn non_empty(data: &Value) -> Option<CatalogCache> {
    let catalog = catalog_cache::parse(data);
    (!catalog.blueprints.is_empty()).then_some(catalog)
}

/// A build of the catalog that is due. It reads the archive, completes the
/// catalog from scmdb where that can be had and keeps it in the cache file.
pub struct Rebuild {
    host: Host,
    archive: Option<PathBuf>,
    stamp: Value,
    cache_file: String,
    legacy: OnceLock<Option<CatalogCache>>,
    supply: Arc<dyn Supply>,
    /// Built whatever the cache file says ([`rebuild_now`]); else a cache another build finished meanwhile is taken.
    forced: bool,
}

/// Holds the lock of [`BUILD_LOCK_FILE`] beside `cache_file` until it is dropped; `None` when the lock file cannot be
/// had (a refused write, a file system without locks), and after [`BUILD_LOCK_WAIT`].
fn build_lock(cache_file: &str) -> Option<versekit_core::jsonio::ProcessLock> {
    use versekit_core::jsonio::{ProcessLock, Taken};
    let folder = Path::new(cache_file).parent()?;
    let lock = ProcessLock::open(&folder.join(BUILD_LOCK_FILE).to_string_lossy()).ok()?;
    match lock.acquire(BUILD_LOCK_WAIT) {
        Taken::Held => Some(lock),
        Taken::TimedOut | Taken::Unsupported(_) => None,
    }
}

/// The catalog builds that run now, and the threads that wait for one of another.
static BUILDS_RUNNING: AtomicUsize = AtomicUsize::new(0);
static BUILDS_WAITING: AtomicUsize = AtomicUsize::new(0);

/// How many catalog builds run now and how many threads wait for one.
pub fn build_counts() -> (usize, usize) {
    (BUILDS_RUNNING.load(Ordering::Relaxed), BUILDS_WAITING.load(Ordering::Relaxed))
}

/// Adds one to a counter until it is dropped.
struct Counted(&'static AtomicUsize);

impl Counted {
    fn new(counter: &'static AtomicUsize) -> Self {
        counter.fetch_add(1, Ordering::Relaxed);
        Self(counter)
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// What a running build gives to the ones that wait for it: the catalog (or none) once it is done.
type Outcome = Arc<(Mutex<Option<Option<CatalogCache>>>, std::sync::Condvar)>;

/// The builds running in this program, by cache file and mark of the archive.
static BUILDING: Mutex<Vec<((String, String), Outcome)>> = Mutex::new(Vec::new());

/// Makes the outcome known and takes the build off the list, also when the build dies on the way.
struct Publish {
    key: (String, String),
    outcome: Outcome,
    result: Option<CatalogCache>,
}

impl Drop for Publish {
    fn drop(&mut self) {
        BUILDING.lock().unwrap_or_else(|e| e.into_inner()).retain(|(key, _)| *key != self.key);
        *self.outcome.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(self.result.take());
        self.outcome.1.notify_all();
    }
}

/// Runs `build` unless a build with the same `key` (cache file, mark of the archive) runs already: then waits for it
/// and takes its catalog, as long as `unchanged` still says the archive is the one it was built from; a build that
/// gave no catalog is made again by `build`.
fn shared_build(
    key: &(String, String),
    build: impl FnOnce() -> Option<CatalogCache>,
    unchanged: impl FnOnce() -> bool,
) -> Option<CatalogCache> {
    let (outcome, own) = {
        let mut building = BUILDING.lock().unwrap_or_else(|e| e.into_inner());
        match building.iter().find(|(known, _)| known == key) {
            Some((_, outcome)) => (Arc::clone(outcome), false),
            None => {
                let outcome: Outcome = Arc::default();
                building.push((key.clone(), Arc::clone(&outcome)));
                (outcome, true)
            }
        }
    };
    if own {
        let mut publish = Publish { key: key.clone(), outcome, result: None };
        let built = build();
        publish.result = built.clone();
        return built;
    }
    let waiting = Counted::new(&BUILDS_WAITING);
    let mut slot = outcome.0.lock().unwrap_or_else(|e| e.into_inner());
    while slot.is_none() {
        slot = outcome.1.wait(slot).unwrap_or_else(|e| e.into_inner());
    }
    let shared = slot.clone().flatten();
    drop(slot);
    drop(waiting);
    match shared {
        Some(catalog) => {
            if unchanged() {
                Some(catalog)
            } else {
                build()
            }
        }
        None => build(),
    }
}

impl Rebuild {
    /// Builds the catalog and keeps it in the cache file; `None` when neither
    /// the archive nor scmdb gives blueprints. A refused or failed write only
    /// costs the next start the building.
    ///
    /// One build of a cache file at a time: a build that had to wait for another one takes the cache that one
    /// wrote, when it is up to date now, unless it is [`rebuild_now`].
    ///
    /// A build of the same cache file from the same archive file (its size and time) that is running in this program
    /// is not started a second time: this one waits for it and takes its catalog, the one of the same cache file and so
    /// of the same channel. A build that failed or an archive that changed meanwhile is built anew.
    pub fn run(&self) -> Option<CatalogCache> {
        if self.forced {
            return self.run_locked(build_lock(&self.cache_file));
        }
        let key = (self.cache_file.clone(), self.archive_mark());
        shared_build(&key, || self.run_locked(build_lock(&self.cache_file)), || self.archive_mark() == key.1)
    }

    /// Size and time of the archive as text, the mark a running build is told by.
    fn archive_mark(&self) -> String {
        jsonio::dumps(&stamp(self.archive.as_deref().filter(|path| path.is_file())), None, true)
    }

    /// Like [`Rebuild::run`], but only when no other build of the same cache file is running: `None` then, at
    /// once, so that a caller that needs a catalog now takes the one it has.
    pub fn run_if_free(&self) -> Option<Option<CatalogCache>> {
        use versekit_core::jsonio::{ProcessLock, Taken};
        let folder = Path::new(&self.cache_file).parent().map(Path::to_path_buf);
        let lock = folder.and_then(|f| ProcessLock::open(&f.join(BUILD_LOCK_FILE).to_string_lossy()).ok());
        let held = match lock {
            Some(lock) => match lock.acquire(std::time::Duration::ZERO) {
                Taken::Held => Some(lock),
                Taken::TimedOut => return None,
                Taken::Unsupported(_) => None,
            },
            None => None,
        };
        Some(self.run_locked(held))
    }

    fn run_locked(&self, lock: Option<versekit_core::jsonio::ProcessLock>) -> Option<CatalogCache> {
        let paths = Paths::new(self.host.clone());
        let meanwhile = if self.forced { None } else { self.done_meanwhile(&paths) };
        let built = meanwhile.or_else(|| {
            let _running = Counted::new(&BUILDS_RUNNING);
            self.build_now(&paths)
        });
        drop(lock);
        built
    }

    /// The catalog of the cache file when it is up to date for the archive as it is now, the reputation table beside
    /// it included.
    fn done_meanwhile(&self, paths: &Paths) -> Option<CatalogCache> {
        let stamp = stamp(self.archive.as_deref().filter(|path| path.is_file()));
        let stored = jsonio::read_json(&self.cache_file).ok()?;
        let current = is_current(stored.get("quelle"), &stamp, self.archive.is_some(), &*self.supply, now())
            && !reputation_behind(&self.cache_file, self.archive.as_deref().is_some_and(Path::is_file));
        current.then(|| non_empty(&stored)).flatten().map(|catalog| corrected(paths, catalog))
    }

    fn build_now(&self, paths: &Paths) -> Option<CatalogCache> {
        // The reputation and the offers lie beside the catalog, also when the channel is switched while it is read.
        let paths = &paths.holding_channel_of(&self.cache_file);
        // The caches still tell the build that is replaced now: a stand is made of them before they are written anew.
        let recording = self.archive.as_deref().filter(|_| crate::stand_read::recording());
        if let Some(archive) = recording {
            crate::stand_read::keep_base(&self.host, archive, &self.cache_file);
        }
        // The run is seen by the window of this process and, through its file, by that of another; it ends with
        // this function, and counts as worked only when a catalog comes out of it.
        let mut run = progress::begin(Some(paths.app_file(progress::FILE)));
        let Some(built) = build(paths, self.archive.as_deref(), &*self.supply, &self.cache_file) else {
            // A build that was stopped on purpose is no failure: nothing is told.
            if cancelled() {
                return None;
            }
            let at = run.snapshot().step;
            let message = format!(
                "the game data and scmdb gave no blueprint catalog (stopped at step {} of {}: {at:?})",
                at.number(),
                Step::count()
            );
            versekit_core::errors::record("list.rebuild", &message);
            return None;
        };
        // `scmdb` is the build whose catalog completed this one, `-` when scmdb
        // was not asked for (no build to ask for) and empty when it could not
        // be had; `versuch` is the time scmdb was asked at, 0 when it was
        // not asked (a supply without network does not count).
        let mut stamp = self.stamp.clone();
        if let Value::Object(map) = &mut stamp {
            // The stand the archive had when it was read, not when the build was asked for: the reading may have
            // waited for a patch.
            if let Some((_, stand)) = map.iter_mut().find(|(key, _)| key == "archiv_stand") {
                stand.clone_from(&built.read_stand);
            }
            let asked = built.asked && !self.supply.is_off();
            let marker = built.scmdb.as_deref().unwrap_or(if built.asked { "" } else { "-" });
            map.push(("scmdb".into(), Value::str(marker)));
            map.push(("versuch".into(), Value::str(if asked { now() } else { 0 }.to_string())));
        }
        match write_cache_with(
            &self.cache_file,
            &stamp,
            &built.catalog,
            &built.item_texts,
            &built.item_stats,
            &built.name_needs,
            &built.contracts,
        ) {
            Ok(()) => forget_unwritten(&self.cache_file),
            // A cache that cannot be written (a read-only folder, a full disk) would be built again at every ask:
            // the catalog is held for this run, and the failure is told once.
            Err(error) => {
                if remember_unwritten(&self.cache_file, &stamp, &built.catalog) && !writeguard::refused(&error) {
                    versekit_core::errors::record("list.cache_write", &error);
                }
            }
        }
        // The stand of the new build is read in a thread of its own, after this build: it never makes the build wait.
        if let Some(archive) = recording {
            crate::stand_read::record_in_background(self.host.clone(), archive.to_path_buf());
        }
        run.succeeded();
        Some(corrected(paths, built.catalog))
    }

    /// The 4.12 cache, read when first asked for.
    pub fn legacy(&self) -> &Option<CatalogCache> {
        self.legacy.get_or_init(|| catalog_cache::load(&Paths::new(self.host.clone())))
    }

    /// Runs the build in a thread of its own: see [`Pending::spawn`].
    pub fn spawn(self) -> Option<Pending> {
        let pending = Pending::spawn(move || self.run());
        if pending.is_none() {
            versekit_core::errors::record("list.thread", &"no thread for the catalog build");
        }
        pending
    }

    /// Like [`Rebuild::spawn`], but the build starts after `delay`, and not at all when it is cancelled until then: a
    /// build that is asked for again within the delay (the channel was switched again) never reads the archive.
    pub fn spawn_after(self, delay: std::time::Duration) -> Option<Pending> {
        let pending = Pending::spawn(move || if wait_unless_cancelled(delay) { self.run() } else { None });
        if pending.is_none() {
            versekit_core::errors::record("list.thread", &"no thread for the catalog build");
        }
        pending
    }
}

/// Called by the build thread when it is done.
type Wake = Box<dyn Fn() + Send + Sync>;

/// A build running in a thread of its own.
pub struct Pending {
    receiver: Receiver<Option<CatalogCache>>,
    wake: Arc<OnceLock<Wake>>,
    /// The writes the write lock refused in the thread.
    denied: Arc<Mutex<Vec<String>>>,
    /// Set by [`Pending::cancel`]: the build ends at its next step.
    cancel: Arc<AtomicBool>,
}

thread_local! {
    /// The sign of the build that runs in this thread, set by [`Pending::cancel`].
    static CANCEL: std::cell::RefCell<Option<Arc<AtomicBool>>> = const { std::cell::RefCell::new(None) };
}

/// Whether the build that runs in this thread was told to stop (its result is not wanted any more): it ends at its
/// next step, without a catalog. Always false in a thread that was not started by [`Pending::spawn`].
pub fn cancelled() -> bool {
    CANCEL.with(|sign| sign.borrow().as_ref().is_some_and(|sign| sign.load(Ordering::Relaxed)))
}

/// Waits `delay` in short steps; false as soon as the build was told to stop.
fn wait_unless_cancelled(delay: std::time::Duration) -> bool {
    let end = std::time::Instant::now() + delay;
    while let Some(left) = end.checked_duration_since(std::time::Instant::now()) {
        if cancelled() {
            return false;
        }
        std::thread::sleep(left.min(std::time::Duration::from_millis(50)));
    }
    !cancelled()
}

/// How far a build stands.
#[derive(Debug, PartialEq)]
pub enum Progress {
    /// Still running.
    Waiting,
    /// Done: the catalog, or `None` when it could not be built.
    Done(Option<CatalogCache>),
}

impl Pending {
    /// Runs `build` in a thread of its own, with the write lock of the
    /// calling thread; `None` when the thread cannot be started. A build that
    /// dies counts as one without a catalog.
    pub fn spawn(build: impl FnOnce() -> Option<CatalogCache> + Send + 'static) -> Option<Pending> {
        let (sender, receiver) = mpsc::channel();
        let wake: Arc<OnceLock<Wake>> = Arc::default();
        let denied: Arc<Mutex<Vec<String>>> = Arc::default();
        let cancel: Arc<AtomicBool> = Arc::default();
        let (lock, thread_wake, thread_denied) = (writeguard::state(), Arc::clone(&wake), Arc::clone(&denied));
        let thread_cancel = Arc::clone(&cancel);
        std::thread::Builder::new()
            .name("catalog-build".into())
            .spawn_with_language(move || {
                writeguard::adopt(&lock);
                CANCEL.with(|sign| *sign.borrow_mut() = Some(thread_cancel));
                let built = catch_unwind(AssertUnwindSafe(build)).unwrap_or(None);
                thread_denied.lock().unwrap_or_else(|e| e.into_inner()).extend(writeguard::take_denied());
                let _ = sender.send(built);
                if let Some(wake) = thread_wake.get() {
                    wake();
                }
            })
            .ok()?;
        Some(Pending { receiver, wake, denied, cancel })
    }

    /// Tells the build that its result is not wanted any more: it ends at its next step and gives no catalog. A build
    /// that is done is not touched.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// The writes the write lock refused in the build thread, once it is done.
    pub fn take_denied(&self) -> Vec<String> {
        std::mem::take(&mut *self.denied.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// Whether [`Pending::set_wake`] has been called.
    pub fn has_wake(&self) -> bool {
        self.wake.get().is_some()
    }

    /// What the thread calls when it is done (the window asks for a new
    /// frame); only the first call counts. Ask [`Pending::poll`] after it:
    /// a build that finished earlier has not called it.
    pub fn set_wake(&self, wake: impl Fn() + Send + Sync + 'static) {
        let _ = self.wake.set(Box::new(wake));
    }

    /// The build when it is done; a build that died counts as done without a
    /// catalog. The result is handed over once: ask until `Done`, not after.
    pub fn poll(&self) -> Progress {
        match self.receiver.try_recv() {
            Ok(built) => Progress::Done(built),
            Err(TryRecvError::Empty) => Progress::Waiting,
            Err(TryRecvError::Disconnected) => Progress::Done(None),
        }
    }
}

/// A catalog that was built but could not be kept in its cache file (a read-only folder, a full disk, a refused
/// write): cache file → the stamp it would have carried and the catalog. Held for the run of the program, so that the
/// next page, the refresh of the background and the overlay do not read the whole archive again for the same result.
/// ⚠ Without it every ask of a catalog that cannot be written is a full build (minutes of the archive, at every
/// start and every page).
static UNWRITTEN: Mutex<Vec<(String, Value, CatalogCache)>> = Mutex::new(Vec::new());

/// The cache files whose failure was told already: told once per run, not at every build.
static TOLD_UNWRITTEN: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Holds `catalog` (with the `stamp` it would have been written with) for `file`, which could not be written.
/// Whether this is the first time `file` failed in this run, so that the caller tells it once.
fn remember_unwritten(file: &str, stamp: &Value, catalog: &CatalogCache) -> bool {
    {
        let mut kept = UNWRITTEN.lock().unwrap_or_else(|e| e.into_inner());
        kept.retain(|(name, _, _)| name != file);
        kept.push((file.to_string(), stamp.clone(), catalog.clone()));
    }
    let mut told = TOLD_UNWRITTEN.lock().unwrap_or_else(|e| e.into_inner());
    let first = !told.iter().any(|name| name == file);
    if first {
        told.push(file.to_string());
    }
    first
}

/// The catalog held for `file` because it could not be written, with its stamp.
fn unwritten(file: &str) -> Option<(Value, CatalogCache)> {
    let kept = UNWRITTEN.lock().unwrap_or_else(|e| e.into_inner());
    kept.iter().find(|(name, _, _)| name == file).map(|(_, stamp, catalog)| (stamp.clone(), catalog.clone()))
}

/// `file` was written after all (a build the player asked for, a folder that is writable again): nothing is held.
fn forget_unwritten(file: &str) {
    UNWRITTEN.lock().unwrap_or_else(|e| e.into_inner()).retain(|(name, _, _)| name != file);
}

/// Size and modification time of a file, `Null` when it is missing.
pub(crate) fn file_stamp(path: &Path) -> Value {
    let Ok(meta) = fs::metadata(path) else { return Value::Null };
    let modified = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    Value::Object(vec![
        ("groesse".into(), Value::Int(meta.len().to_string())),
        ("geaendert".into(), Value::Int(modified.to_string())),
    ])
}

fn stamp(archive: Option<&Path>) -> Value {
    Value::Object(vec![
        ("format".into(), Value::int(CACHE_FORMAT)),
        ("archiv".into(), archive.map_or(Value::Null, |a| Value::str(a.to_string_lossy()))),
        ("archiv_stand".into(), archive.map_or(Value::Null, file_stamp)),
    ])
}

#[cfg(test)]
fn write_cache(file: &str, stamp: &Value, catalog: &CatalogCache, item_texts: &Map) -> std::io::Result<()> {
    write_cache_with(file, stamp, catalog, item_texts, &Map::new(), &Map::new(), &Map::new())
}

/// The content of the catalog file: the catalog with the text keys (`beschreibungen`) and the stock values (`werte`)
/// of the items, and the name keys the English original lacks (`namen_fehlen`).
pub fn cache_value(
    stamp: &Value,
    catalog: &CatalogCache,
    item_texts: &Map,
    item_values: &Map,
    name_needs: &Map,
) -> Value {
    let mut data = catalog_cache::to_value(catalog);
    if let Value::Object(map) = &mut data {
        map.insert(0, ("quelle".into(), stamp.clone()));
        if !item_texts.is_empty() {
            map.push((catalog_cache::ITEM_TEXTS.into(), Value::Object(item_texts.clone())));
        }
        if !item_values.is_empty() {
            map.push((item_stats::CATALOG_KEY.into(), Value::Object(item_values.clone())));
        }
        if !name_needs.is_empty() {
            map.push((crate::name_needs::CATALOG_KEY.into(), Value::Object(name_needs.clone())));
        }
    }
    data
}

/// Writes the catalog with the text keys (`beschreibungen`) and the stock values (`werte`) of the items and the name
/// keys the English original lacks.
fn write_cache_with(
    file: &str,
    stamp: &Value,
    catalog: &CatalogCache,
    item_texts: &Map,
    item_values: &Map,
    name_needs: &Map,
    contracts: &Map,
) -> std::io::Result<()> {
    let mut data = cache_value(stamp, catalog, item_texts, item_values, name_needs);
    if let Value::Object(map) = &mut data
        && !contracts.is_empty()
    {
        map.push((catalog_cache::CONTRACTS.into(), Value::Object(contracts.clone())));
    }
    jsonio::write_text_atomic(file, &jsonio::dumps(&data, None, false), jsonio::Newline::Native)
}

/// The text keys of every item a blueprint of `game` makes, as the catalog file keeps them
/// ([`catalog_cache::ITEM_TEXTS`]): record GUID in lower case → `{"name": …, "text": …}`, in the order of the
/// blueprints; an item without a description key is left out.
pub fn item_texts(game: &Catalog) -> Map {
    let mut found = Map::new();
    let mut seen = HashSet::new();
    for item in game.blueprints.iter().filter_map(|b| b.item.as_ref()) {
        let Some(text) = &item.description_key else { continue };
        let guid = item.guid.to_ascii_lowercase();
        if !seen.insert(guid.clone()) {
            continue;
        }
        let mut keys = Map::new();
        if let Some(name) = crate::catalog::text_key(item.name.key.as_deref()) {
            keys.push(("name".into(), Value::str(name)));
        }
        keys.push(("text".into(), Value::str(text)));
        found.push((guid, Value::Object(keys)));
    }
    found
}

/// A built catalog with what it was completed from.
struct Built {
    catalog: CatalogCache,
    /// The text keys of the crafted items ([`item_texts`]); empty without the game data.
    item_texts: Map,
    /// The stock values of weapons and components (`description_stats`); empty without the game data.
    item_stats: Map,
    /// The name keys the English original lacks ([`crate::name_needs`]); empty without the game data.
    name_needs: Map,
    /// Each contract with its own blueprints ([`contract_lists`]); empty without the game data.
    contracts: Map,
    /// The scmdb build whose catalog completed this one; `None` when scmdb
    /// could not be had.
    scmdb: Option<String>,
    /// Whether scmdb was asked for at all: there was a build to ask for.
    asked: bool,
    /// Size and time of the archive as it was read (`Null` without one): the stand the cache file names.
    read_stand: Value,
}

/// How a note is worded in the error log: the label and the text key.
fn note(label: &str, key: &str, detail: &str) {
    let text = format!("{} ({detail})", versekit_core::language::t(key));
    versekit_core::errors::record(label, &text);
}

/// A difference to scmdb goes to the error log as a note (kind `Hinweis`): scmdb's data are known to hold errors,
/// so the button "Fehler melden" does not count it; the report shows it with the entries.
pub(crate) fn note_difference(label: &str, key: &str, detail: &str) {
    let text = format!("{} ({detail})", versekit_core::language::t(key));
    versekit_core::errors::note(label, &text);
}

/// Keeps whom the contracts credit reputation and their terms, for the notes in the game text (`auftragsruf.json`):
/// read from the archive (`own`) when that worked, checked against scmdb's table of the same build (`theirs`), whose
/// differences go to the error log as notes; scmdb's table alone when the archive gave nothing. The regions come from the
/// star map of the archive, scmdb's table (else the stored one of the same build) adding titles the archive does not
/// place ([`own_regions_first`]). When neither has a contract, nothing is written but a stored table of an older
/// format, kept as it is in this one (4.12
/// `refresh`).
fn keep_reputation(
    paths: &Paths,
    own: Option<Result<crate::contract_reputation::Contracts, crate::Error>>,
    theirs: Option<reputation::Table>,
    build: &str,
) {
    let own = match own {
        Some(Ok(read)) if !read.parties.is_empty() || !read.terms.is_empty() => Some(read),
        Some(Err(error)) => {
            versekit_core::errors::record("list.reputation", &error);
            None
        }
        _ => None,
    };
    let table = match (own, theirs) {
        (Some(read), theirs) => {
            if let Some(theirs) = &theirs {
                // Only what tells a fault: the reputation of a title both know, and a title only scmdb has. Titles
                // only the game data have, and the terms, where scmdb's file is known to differ, are no fault.
                let differences = reputation_differences(&read.parties, &theirs.contracts);
                if !differences.is_empty() {
                    let shown: Vec<&str> = differences.iter().take(5).map(String::as_str).collect();
                    let detail = format!("{build}: {} differences; {}", differences.len(), shown.join(", "));
                    note_difference("gamedata.crosscheck", "s_p5_gegenprobe_ruf", &detail);
                }
            }
            let stored = reputation::load(paths);
            // Without scmdb's table now, the last known base payout of each title stays, also after a new build:
            // the game data hold no computed amount, and it is shown as "ca.".
            let their_terms = match &theirs {
                Some(theirs) => theirs.terms.clone(),
                None => stored.terms,
            };
            let (their_regions, fingerprint) = match theirs {
                Some(theirs) => (theirs.regions, theirs.fingerprint),
                None if stored.version == build => (stored.regions, stored.fingerprint),
                None => (Map::new(), String::new()),
            };
            reputation::Table {
                version: build.to_string(),
                contracts: read.parties,
                regions: own_regions_first(read.regions, their_regions),
                // The places of the game data alone: scmdb names none of them apart.
                accept: read.accept,
                fingerprint,
                // A payout the game computes has no amount in its data: scmdb's base value stands in as "at least".
                terms: versekit_core::injection::terms::with_base_rewards(read.terms, &their_terms),
                terms_source: reputation::TERMS_FROM_GAME.to_string(),
                tiers: read.tiers,
                enemies: read.enemies,
                ladders: read.ladders,
                ladder_names: read.ladder_names,
            }
        }
        (None, Some(theirs)) => theirs,
        // The stored table stays; written again in this format, so that a table an older version wrote does not
        // count as behind at every start ([`reputation::behind_file`]).
        (None, None) => {
            if !reputation::behind_file(&paths.app_file(reputation::CACHE_FILE)) {
                return;
            }
            reputation::load(paths)
        }
    };
    reputation::save(paths, &table);
}

/// The regions of the titles for the notes: those the game data give (`own`, where the contracts are offered and where
/// their location queries lead), each with what scmdb's table or the stored one of the same build (`theirs`) adds for
/// the same title (it can place a contract whose location query is too broad for the game data), then
/// the titles of `theirs` the game data do not place ([`crate::contract_reputation::join_regions`]). Without `theirs`
/// the game data stand alone.
fn own_regions_first(own: Map, theirs: Map) -> Map {
    let mut theirs: HashMap<String, Value> =
        theirs.into_iter().map(|(key, value)| (key.to_lowercase(), value)).collect();
    let mut regions: Map = own
        .into_iter()
        .map(|(key, value)| match (value.as_str(), theirs.remove(&key.to_lowercase())) {
            (Some(mine), Some(other)) => {
                let joined = crate::contract_reputation::join_regions(mine, other.as_str().unwrap_or_default());
                (key, Value::Str(joined))
            }
            _ => (key, value),
        })
        .collect();
    let mut rest: Vec<(String, Value)> = theirs.into_iter().collect();
    rest.sort_by(|a, b| a.0.cmp(&b.0));
    regions.extend(rest);
    regions
}

/// Each contract of the game data on its own, by its id: the blueprints of its reward pools by name, those of its sub
/// contracts included. The log names a running contract by this id, so its line counts its own list instead of the one
/// of every contract with the same title. A contract without blueprints is left out.
pub fn contract_lists(game: &Catalog) -> Map {
    let names: HashMap<&str, &str> = game
        .blueprints
        .iter()
        .filter(|b| !b.name.shown().trim().is_empty() && b.name.shown().trim() != b.class_name)
        .map(|b| (b.guid.as_str(), b.name.shown().trim()))
        .collect();
    let mut found: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for entry in &game.entries {
        let id = entry.key.split('|').next().unwrap_or_default();
        let own = entry.blueprints.iter().filter_map(|guid| names.get(guid.as_str()).copied());
        found.entry(id).or_default().extend(own);
    }
    found
        .into_iter()
        .filter(|(id, own)| !id.is_empty() && !own.is_empty())
        .map(|(id, own)| {
            let own = Value::Array(own.into_iter().map(Value::str).collect());
            (id.to_string(), Value::Object(vec![("bp".into(), own)]))
        })
        .collect()
}

/// A value as text with the keys of its objects sorted and the elements of a top list too: two sources may list the
/// same rows in another order.
pub fn unordered(value: &Value) -> String {
    match value {
        Value::Array(list) => {
            let mut texts: Vec<String> = list.iter().map(|item| jsonio::dumps(item, None, true)).collect();
            texts.sort();
            texts.join("\n")
        }
        other => jsonio::dumps(other, None, true),
    }
}

/// The terms without what scmdb's file does not state (the spread of the cooldowns, a fixed payout told from a
/// computed one), to compare them with scmdb's.
pub fn comparable_terms(terms: &Map) -> Map {
    terms
        .iter()
        .map(|(key, entry)| {
            let kept = match entry {
                Value::Object(fields) => Value::Object(
                    fields
                        .iter()
                        .filter(|(name, _)| !name.ends_with("_streuung") && name != "belohnung")
                        .cloned()
                        .collect(),
                ),
                other => other.clone(),
            };
            (key.clone(), kept)
        })
        .collect()
}

/// The keys whose entries differ between the two parts of a table where both have them, and those only `theirs`
/// has, in the order of `own` and then of `theirs`. A key only `own` has is none.
pub fn reputation_differences(own: &Map, theirs: &Map) -> Vec<String> {
    let get = |map: &Map, key: &str| map.iter().find(|(k, _)| k == key).map(|(_, v)| unordered(v));
    let mut found: Vec<String> = own
        .iter()
        .filter(|(key, rows)| get(theirs, key).is_some_and(|other| other != unordered(rows)))
        .map(|(k, _)| k.clone())
        .collect();
    found.extend(theirs.iter().filter(|(key, _)| get(own, key).is_none()).map(|(k, _)| k.clone()));
    found
}

/// Reports that scmdb gave no data for the build: a note while the own catalog from the archive stands, an error
/// without it.
fn report_scmdb_trouble(error: &dyn std::fmt::Display, own_catalog_stands: bool) {
    if own_catalog_stands {
        versekit_core::errors::note("list.scmdb", error);
    } else {
        versekit_core::errors::record("list.scmdb", error);
    }
}

/// Reads the archive and builds the catalog, completed and checked with
/// scmdb's; scmdb's alone when the archive cannot be read. `None` when
/// neither gives blueprints.
fn build(paths: &Paths, archive: Option<&Path>, supply: &dyn Supply, cache_file: &str) -> Option<Built> {
    if cancelled() {
        return None;
    }
    let topic = versekit_core::archive_lock::reading_for("catalog");
    let game = archive.map(GameData::open_file);
    drop(topic);
    if cancelled() {
        return None;
    }
    if let Some(Ok(game)) = &game {
        game.learn_languages();
    }
    // The archive as it was read: taken once the opening waited for the game and the launcher, compared at the end.
    let read_stand = archive.map_or(Value::Null, file_stamp);
    let archive_build = game.as_ref().and_then(|game| game.as_ref().ok()).and_then(GameData::scmdb_build);
    let version = game
        .as_ref()
        .and_then(|game| game.as_ref().ok())
        .and_then(|game| archive_build.clone().or_else(|| game.version().map(str::to_string)));
    // Without an archive, or for one whose build is unknown only when it
    // is the fallback, scmdb's current LIVE build stands in.
    let wanted = match (&game, &archive_build) {
        (_, Some(build)) => Some(build.clone()),
        (Some(Ok(_)), None) => None,
        _ => supply.current_build().ok(),
    };
    progress::step(Step::Corrections);
    let (fixes, fixes_error) = supply.corrections(wanted.as_deref());
    let fixes_missing = fixes_error.is_some();
    let mut own_reputation = None;
    let mut own_stats = Map::new();
    let mut own_names = Map::new();
    let mut own_wikelo = None;
    progress::step(Step::Texts);
    let read = game.and_then(Result::ok).map(|game| {
        let catalog = game.localization(Language::English).and_then(|texts| {
            progress::step(Step::Contracts);
            if cancelled() {
                return Err(crate::Error::Cancelled);
            }
            let contracts = game.contract_catalog()?;
            progress::step(Step::Places);
            if cancelled() {
                return Err(crate::Error::Cancelled);
            }
            // Without the templates only the places the contracts name themselves are known: scmdb adds the rest.
            let locations = game.location_catalog().unwrap_or_else(|error| {
                versekit_core::errors::record("list.archive", &error);
                Vec::new()
            });
            progress::step(Step::Blueprints);
            if cancelled() {
                return Err(crate::Error::Cancelled);
            }
            let (mut catalog, stats, names) = game.blueprints_and_stats(&texts, &fixes, &contracts, &locations)?;
            progress::step(Step::Reputation);
            if cancelled() {
                return Err(crate::Error::Cancelled);
            }
            let ranked = crate::contract_reputation::with_listed_ranks(&contracts, &catalog.listed_ranks())
                .map_err(|source| crate::Error::Reputation { source: Box::new(source) });
            let reputation = ranked.and_then(|ranked| {
                game.contract_reputation(
                    &ranked,
                    &catalog.shown_keys,
                    &catalog.offered,
                    &catalog.offered_at,
                    &fixes,
                    &catalog.reward_amounts,
                )
            });
            let reputation = reputation.and_then(|mut read| {
                crate::contract_reputation::mark_starters(
                    &mut read.terms,
                    &contracts,
                    &catalog.shown_keys,
                    &catalog.starters,
                )
                .map_err(|source| crate::Error::Reputation { source: Box::new(source) })?;
                Ok(read)
            });
            if let Ok(read) = &reputation {
                catalog.take_ranks(read);
                if let Some(line) = unread_line(&read.extra_ranks, &read.terms) {
                    versekit_core::trail::step(&line);
                }
            }
            own_reputation = Some(reputation);
            own_stats = stats;
            own_names = names;
            own_wikelo = game
                .wikelo(version.as_deref().unwrap_or_default())
                .map_err(|error| versekit_core::errors::record("list.wikelo", &error))
                .ok();
            Ok(catalog)
        });
        if let Err(error) = &catalog
            && !cancelled()
        {
            versekit_core::errors::record("list.archive", error);
        }
        catalog
    });
    if cancelled() {
        return None;
    }
    progress::step(Step::Scmdb);
    let theirs = wanted.as_deref().map(|build| supply.catalog(build, &fixes));
    let (their_catalog, their_error, their_reputation) = match theirs {
        Some(Ok(mut catalog)) => {
            let table = catalog.reputation.take().map(|t| *t).filter(|t| !t.contracts.is_empty());
            (Some(catalog), None, table)
        }
        Some(Err(error)) => (None, Some(error), None),
        None => (None, None, None),
    };
    progress::step(Step::Save);
    let unreachable = own_reputation
        .as_ref()
        .and_then(|read| read.as_ref().ok())
        .map(|read| read.unreachable.clone())
        .unwrap_or_default();
    keep_reputation(paths, own_reputation, their_reputation, version.as_deref().unwrap_or_default());
    // With an archive but without a reading an empty file is still written (a file that holds offers stays): it says
    // the build was made, so the next start does not build the catalog again for it.
    match &own_wikelo {
        Some(offers) => {
            crate::wikelo::save(paths, offers);
        }
        None if archive.is_some_and(Path::is_file) => {
            crate::wikelo::save(paths, &crate::wikelo::Wikelo::default());
        }
        None => {}
    }
    let trouble = fixes_error.filter(|_| their_catalog.is_none()).or(their_error);
    let own = read.as_ref().and_then(|read| read.as_ref().ok()).filter(|catalog| !catalog.blueprints.is_empty());
    if let Some(error) = trouble.filter(|_| !supply.is_off() && wanted.is_some()) {
        report_scmdb_trouble(&error, own.is_some());
    }
    let texts = own.map(item_texts).unwrap_or_default();
    let contracts = own.map(contract_lists).unwrap_or_default();
    // Counts as brought only with the list of known errors as well: without
    // it names, pools and factions stay uncorrected and scmdb is asked again.
    let scmdb_build = their_catalog.as_ref().filter(|_| !fixes_missing).and(wanted.clone());
    let mut catalog = match own {
        Some(game) => {
            let mut full = from_game(game, version.as_deref().unwrap_or_default(), their_catalog.as_ref());
            keep_base_rewards(&mut full, game, &reputation::load(paths).terms);
            mark_ranks_gone(&mut full, game, &unreachable);
            if let Some(theirs) = &their_catalog {
                let check = cross_check(&full, theirs);
                if check.differences() > 0 {
                    let build = wanted.as_deref().unwrap_or("?");
                    note_difference(
                        "list.crosscheck",
                        "s_p5_gegenprobe",
                        &format!("{build}: {} differences; {}", check.differences(), check.summary()),
                    );
                }
            }
            full
        }
        None => {
            let mut theirs = their_catalog?;
            if !theirs.blueprints.is_empty() {
                let why = match read.as_ref() {
                    Some(Err(error)) => error.to_string(),
                    _ => "Data.p4k".to_string(),
                };
                note("list.fallback", "s_p5_rueckfall", &why);
                if let Some(build) = &wanted {
                    theirs.version.clone_from(build);
                }
                theirs
            } else {
                return None;
            }
        }
    };
    // An archive that changed while it was read (the launcher wrote it) gave a mix of two patches: the build does not
    // count, nothing is kept, and the next build reads it again.
    if let Some(path) = archive
        && file_stamp(path) != read_stand
    {
        versekit_core::errors::record("list.archive_changed", &"the game data changed while they were read");
        return None;
    }
    // A build without the network does not feed the history: its names are
    // not yet corrected by scmdb's list, and the window builds again anyway.
    stamp_since(paths, &mut catalog, cache_file, !supply.is_off());
    // The values come from the archive alone; a catalog of scmdb's stands in without them.
    let item_stats = if own.is_some() { own_stats } else { Map::new() };
    let name_needs = if own.is_some() { own_names } else { Map::new() };
    Some(Built {
        catalog,
        item_texts: texts,
        item_stats,
        name_needs,
        contracts,
        scmdb: scmdb_build,
        asked: wanted.is_some(),
        read_stand,
    })
}

/// Sets the patch each blueprint came with from this device's history and,
/// with `feed`, feeds the history with what is new since the last build.
///
/// What is new is compared with everything this device ever saw; where that
/// list is empty, with the last catalog built (or, failing that, the 4.12
/// cache), and a first build ever counts nothing as new, because there is
/// nothing to compare with. A blueprint without a way is not an addition and
/// is not kept as seen either, so that it counts when a patch gives it one.
fn stamp_since(paths: &Paths, catalog: &mut CatalogCache, cache_file: &str, feed: bool) {
    let mut known = patch_history::seen(paths);
    if known.is_empty() {
        let before =
            jsonio::read_json(cache_file).ok().and_then(|data| non_empty(&data)).or_else(|| catalog_cache::load(paths));
        known = before.iter().flat_map(|c| c.blueprints.iter().filter(|b| !b.no_way).map(|b| b.key.clone())).collect();
    }
    let keys: BTreeSet<String> = catalog.blueprints.iter().filter(|b| !b.no_way).map(|b| b.key.clone()).collect();
    let report = |error: &std::io::Error| {
        if !writeguard::refused(error) {
            versekit_core::errors::record("list.history_write", error);
        }
    };
    if feed && !known.is_empty() {
        let additions: Vec<String> = catalog
            .blueprints
            .iter()
            .filter(|b| !known.contains(&b.key) && !b.no_way)
            .map(|b| b.name.clone())
            .collect();
        if let Err(error) = patch_history::record(paths, &catalog.version, &additions, None) {
            report(&error);
        }
    }
    if feed {
        // What was found new under another name of the same build counts for the name of this catalog.
        if let Err(error) = patch_history::rename_build(paths, &catalog.version) {
            report(&error);
        }
        known.extend(keys);
        if let Err(error) = patch_history::set_seen(paths, &known) {
            report(&error);
        }
    }
    let since = patch_history::version_per_blueprint(&patch_history::load(paths));
    for blueprint in &mut catalog.blueprints {
        blueprint.since = since.get(&blueprint.key).cloned();
    }
}

/// The difference between the own reading and scmdb's catalog of the same
/// build.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CrossCheck {
    /// Blueprints only the own reading names.
    pub only_own: Vec<String>,
    /// Blueprints only scmdb names.
    pub only_scmdb: Vec<String>,
    /// Blueprints whose ways differ (contract, faction, reputation needed).
    pub ways: Vec<String>,
    /// Blueprints whose contracts differ in the reputation limit or in
    /// shareable.
    pub missions: Vec<String>,
    /// Blueprints whose shortest cooldown differs. Not counted as a
    /// difference: scmdb reads the cooldown of a generator's first handler
    /// for all its contracts, the data state it per handler.
    pub cooldowns: Vec<String>,
}

impl CrossCheck {
    /// How many differences there are.
    pub fn differences(&self) -> usize {
        self.only_own.len() + self.only_scmdb.len() + self.ways.len() + self.missions.len()
    }

    /// The counts and the first example of each kind, in one line.
    pub fn summary(&self) -> String {
        let part = |what: &str, list: &[String]| {
            (!list.is_empty())
                .then(|| format!("{what} {} (e.g. {})", list.len(), list.first().cloned().unwrap_or_default()))
        };
        [
            part("only own", &self.only_own),
            part("only scmdb", &self.only_scmdb),
            part("ways", &self.ways),
            part("contracts", &self.missions),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("; ")
    }
}

/// What a way is, apart from what the data does not state: the contract,
/// the faction and the reputation needed.
fn way_id(way: &Way) -> (String, String, Option<i64>) {
    (way.contract.clone(), way.faction.clone(), way.rank_reputation)
}

/// Compares the catalog read from the archive (`own`, as [`from_game`] makes
/// it, so with the rewards of scmdb where they decide between variants of a
/// contract) with scmdb's `theirs`: the blueprints, what identifies their
/// ways (contract, faction, reputation needed) and the limits of the
/// contracts. Blueprints without any way in scmdb's (it lists only what a
/// reward pool holds) are not compared.
pub fn cross_check(own: &CatalogCache, theirs: &CatalogCache) -> CrossCheck {
    let mut check = CrossCheck::default();
    let ours: HashMap<&str, &ListBlueprint> = own.blueprints.iter().map(|b| (b.key.as_str(), b)).collect();
    let others: HashMap<&str, &ListBlueprint> = theirs.blueprints.iter().map(|b| (b.key.as_str(), b)).collect();
    for key in others.keys().filter(|key| !ours.contains_key(**key)) {
        check.only_scmdb.push((*key).to_string());
    }
    for (key, blueprint) in &ours {
        let Some(other) = others.get(key) else {
            if !blueprint.ways.is_empty() {
                check.only_own.push((*key).to_string());
            }
            continue;
        };
        let mut mine: Vec<_> = blueprint.ways.iter().map(way_id).collect();
        let mut theirs: Vec<_> = other.ways.iter().map(way_id).collect();
        mine.sort();
        theirs.sort();
        mine.dedup();
        theirs.dedup();
        if mine != theirs {
            check.ways.push((*key).to_string());
        }
    }
    // What the list shows of the contracts of a blueprint: the reputation
    // limit that makes it vanish, shareable, the shortest cooldown.
    let describe = |catalog: &CatalogCache| {
        let caps = versekit_core::blueprints::reward_caps(catalog);
        let mut found: BTreeMap<String, (String, Option<i64>)> = BTreeMap::new();
        for key in catalog.missions.iter().flat_map(|m| &m.blueprints) {
            let (shareable, lockout) = versekit_core::blueprints::contract_traits(catalog, key);
            found.insert(key.clone(), (format!("Grenze {:?} teilbar {shareable:?}", caps.get(key)), lockout));
        }
        found
    };
    let (mine, others) = (describe(own), describe(theirs));
    for key in mine.keys().chain(others.keys()).collect::<BTreeSet<_>>() {
        let (a, b) = (mine.get(key), others.get(key));
        if a.map(|x| &x.0) != b.map(|x| &x.0) {
            check.missions.push(format!("{key}: eigen {:?} gegen scmdb {:?}", a.map(|x| &x.0), b.map(|x| &x.0)));
        }
        if a.map(|x| x.1) != b.map(|x| x.1) {
            check.cooldowns.push(format!(
                "{key}: eigen {:?} gegen scmdb {:?}",
                a.and_then(|x| x.1),
                b.and_then(|x| x.1)
            ));
        }
    }
    check.only_own.sort();
    check.only_scmdb.sort();
    check.ways.sort();
    check
}

/// The list catalog from the game's blueprint catalog, completed from
/// scmdb's catalog `theirs` of the same build where the game data say
/// nothing: the reward of a contract, the reputation it gives and where it
/// is taken, grouped by system. Without `theirs` the game data stand alone.
///
/// The patch a blueprint came with (`since`) is not set here; see
/// `stamp_since`.
pub fn from_game(game: &Catalog, game_version: &str, theirs: Option<&CatalogCache>) -> CatalogCache {
    let before: HashMap<&str, &ListBlueprint> =
        theirs.map(|l| l.blueprints.iter().rev().map(|b| (b.key.as_str(), b)).collect()).unwrap_or_default();
    let mut entries: Vec<ListBlueprint> = Vec::new();
    let mut pools: Vec<Vec<String>> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for blueprint in &game.blueprints {
        let name = blueprint.name.shown().trim();
        // A blueprint without any name text shows its class name; such a
        // blueprint is left out.
        if name.is_empty() || name == blueprint.class_name {
            continue;
        }
        let key = name_key(name);
        let old = before.get(key.as_str()).copied();
        let ways = blueprint.sources.iter().filter(|s| s.kind == SourceKind::Contract).map(|s| way(s, old, game));
        // Two records of the same name are one entry, as in 4.12.
        if let Some(&i) = index.get(&key) {
            entries[i].ways.extend(ways);
            entries[i].start |= blueprint.default;
            pools[i].extend(blueprint.pools.iter().cloned());
            continue;
        }
        let item = blueprint.item.as_ref();
        // The recipe of the first record of a name, as the recipes are looked up by name.
        let (recipe_kind, recipe_subtype) = crate::recipes::kind_of_path(&blueprint.record_path);
        index.insert(key.clone(), entries.len());
        pools.push(blueprint.pools.clone());
        entries.push(ListBlueprint {
            key,
            name: name.to_string(),
            kind: item.and_then(|i| i.kind.clone()).unwrap_or_default(),
            sub: item.and_then(|i| i.sub_kind.clone()).unwrap_or_default(),
            size: item.and_then(|i| i.size).filter(|&size| size != 0),
            grade: item.and_then(grade),
            class: item.and_then(|i| i.class.as_deref()).and_then(class),
            maker: item.and_then(maker),
            ways: ways.collect(),
            start: blueprint.default,
            pool: None,
            since: None,
            no_way: false,
            recipe_tag: blueprint.class_name.clone(),
            recipe_subtype,
            recipe_kind,
            rank_gone: None,
        });
    }
    for (entry, pools) in entries.iter_mut().zip(&pools) {
        entry.ways = easiest(std::mem::take(&mut entry.ways), before.get(entry.key.as_str()).copied());
        if entry.ways.is_empty() && !pools.is_empty() {
            let readable: BTreeSet<String> = pools.iter().map(|p| pool_readable(p)).collect();
            entry.pool = Some(readable.into_iter().take(2).collect::<Vec<_>>().join(" · ")).filter(|p| !p.is_empty());
        }
        entry.no_way = pools.is_empty() && !entry.start;
    }
    // As 4.12 writes them: first what a reward pool holds, then the rest,
    // each by name.
    entries.sort_by(|a, b| (a.no_way, &a.name).cmp(&(b.no_way, &b.name)));
    CatalogCache {
        // „New in the game“ compares `since` with this version, both in the
        // form scmdb names a build (`4.10.2-live.12913470`).
        version: game_version.into(),
        fetched: theirs.map(|c| c.fetched.clone()).unwrap_or_default(),
        blueprints: entries,
        missions: missions(game, theirs),
        reputation: None,
    }
}

/// The faction a way shows: the faction text, else the contractor's.
fn way_faction(source: &Source) -> String {
    let shown = |text: Option<&crate::Text>| text.map(|t| t.shown().to_string()).filter(|t| !t.is_empty());
    shown(source.faction.as_ref()).or_else(|| shown(source.contractor.as_ref())).unwrap_or_default()
}

/// The contracts that give blueprints, as the list needs them for the
/// reputation limit, „shareable“ and the cooldown: one per contract text,
/// its values from the easiest variant (lowest reputation needed, then the
/// higher reward), as 4.12 takes them.
///
/// Most contracts compute their reward in the game, so the data cannot
/// order variants of equal reputation by it; scmdb's ways (`theirs`) give
/// the reward of a contract by title and faction where they are at hand.
fn missions(game: &Catalog, theirs: Option<&CatalogCache>) -> Vec<Mission> {
    struct Variant<'a> {
        source: &'a Source,
        /// The title key without `@` the mission goes by, as the data spell it.
        key: &'a str,
        /// The description key without `@` its notes go into.
        description: Option<&'a str>,
        /// Key → name of the blueprints.
        blueprints: BTreeMap<String, String>,
        /// The chance of each reward that gives one of them (`Source::chance`).
        chances: Vec<Option<f64>>,
    }
    let mut rewards: HashMap<(&str, &str), i64> = HashMap::new();
    for way in theirs.iter().flat_map(|c| &c.blueprints).flat_map(|b| &b.ways) {
        if let Some(reward) = way.reward {
            let known = rewards.entry((way.contract.as_str(), way.faction.as_str())).or_insert(reward);
            *known = (*known).max(reward);
        }
    }
    let reward_of = |source: &Source| {
        source.reward_uec.or_else(|| rewards.get(&(source.title.as_str(), way_faction(source).as_str())).copied())
    };
    // What scmdb knows of a contract text, found by the text key without
    // `@` in lower case: it fills only what the game data do not state.
    let extras: HashMap<String, &Map> = theirs
        .iter()
        .flat_map(|c| &c.missions)
        .filter(|m| !m.extra.is_empty())
        .map(|m| (m.key.trim_start_matches('@').to_lowercase(), &m.extra))
        .collect();
    // By the title key in lower case: the title the contract names, and each title the game shows in its place
    // (taken from the contractor, `Source::shown`), whose mission holds only the blueprints of the contracts that
    // show it. Each with the key as the data spell it and the description the notes go into.
    let mut groups: BTreeMap<String, Vec<Variant<'_>>> = BTreeMap::new();
    // By the title key a contract names in lower case: the title keys the game shows in its place (`zeigt`).
    let mut shown_for: HashMap<String, BTreeSet<String>> = HashMap::new();
    for blueprint in &game.blueprints {
        let name = blueprint.name.shown().trim();
        if name.is_empty() || name == blueprint.class_name {
            continue;
        }
        for source in blueprint.sources.iter().filter(|s| s.kind == SourceKind::Contract) {
            let Some(named) = source.mission.key.as_deref().map(|key| key.trim_start_matches('@')) else {
                continue;
            };
            // A shown title takes the description shown in place of the named one; the named description keeps the
            // notes of the named title.
            let shown_description = source.shown.description.first().map(|key| key.trim_start_matches('@'));
            let shown_titles = source
                .shown
                .title
                .iter()
                .map(|key| key.trim_start_matches('@'))
                .filter(|key| !key.is_empty() && !key.eq_ignore_ascii_case(named));
            shown_for.entry(named.to_lowercase()).or_default().extend(shown_titles.map(str::to_string));
            let titles = std::iter::once((named, source.description_key.as_deref())).chain(
                source
                    .shown
                    .title
                    .iter()
                    .map(|key| (key.trim_start_matches('@'), shown_description))
                    .filter(|(key, _)| !key.is_empty() && !key.eq_ignore_ascii_case(named)),
            );
            for (key, description) in titles {
                let variants = groups.entry(key.to_lowercase()).or_default();
                let same = |v: &Variant<'_>| {
                    v.source.id == source.id
                        && v.source.record_path == source.record_path
                        && v.source.title == source.title
                };
                let at = variants.iter().position(same).unwrap_or_else(|| {
                    variants.push(Variant {
                        source,
                        key,
                        description,
                        blueprints: BTreeMap::new(),
                        chances: Vec::new(),
                    });
                    variants.len() - 1
                });
                variants[at].blueprints.insert(name_key(name), name.to_string());
                variants[at].chances.push(source.chance);
            }
        }
    }
    // Every released entry under each title it is shown with, and the names of the blueprints by their GUID.
    let mut listed: HashMap<&str, Vec<&ContractEntry>> = HashMap::new();
    for entry in &game.entries {
        for title in &entry.titles {
            listed.entry(title).or_default().push(entry);
        }
    }
    let names_of: HashMap<&str, &str> = game
        .blueprints
        .iter()
        .filter(|b| !b.name.shown().trim().is_empty() && b.name.shown().trim() != b.class_name)
        .map(|b| (b.guid.as_str(), b.name.shown().trim()))
        .collect();
    let mut found: Vec<Mission> = groups
        .into_values()
        .filter_map(|variants| {
            let easiest = variants.iter().min_by_key(|v| {
                (v.source.min_reputation.unwrap_or(1_000_000_000), std::cmp::Reverse(reward_of(v.source).unwrap_or(0)))
            })?;
            let all: BTreeMap<&String, &String> = variants.iter().flat_map(|v| &v.blueprints).collect();
            // In the order of their names, as 4.12 writes `sorted(all_names)`.
            let mut ordered: Vec<(&String, &String)> = all.into_iter().collect();
            ordered.sort_by(|a, b| a.1.cmp(b.1).then_with(|| a.0.cmp(b.0)));
            let key = easiest.key;
            let mut extra = extras.get(&key.to_lowercase()).map(|extra| (*extra).clone()).unwrap_or_default();
            // From the game data, in the form scmdb's file gives them (`contract_info::missions_of`): the values of
            // the easiest variant (`rep`, `rang`), per blueprint the rank of the easiest variant that gives it where
            // the variants need different reputation and that tells blueprints apart (`ab`), and that every variant
            // needs the same (`rep_eindeutig`). What is worked out of all variants stands alone, also where it is
            // absent; a single value scmdb names stays where the data state none.
            {
                extra.retain(|(name, _)| name != "ab" && name != "rep_eindeutig");
                let ease = |v: &Variant<'_>| {
                    (
                        v.source.min_reputation.unwrap_or(1_000_000_000),
                        std::cmp::Reverse(reward_of(v.source).unwrap_or(0)),
                    )
                };
                let rank_of = |v: &Variant<'_>| {
                    v.source.rank.as_ref().map(|rank| rank.shown().trim().to_string()).filter(|rank| !rank.is_empty())
                };
                // Sure where some reward of a variant has the chance 1, the chance the best one of them, 0 where none
                // states one; the payout and the reputation gain of the easiest variant where the data state them.
                let chances: Vec<f64> = variants.iter().flat_map(|v| &v.chances).map(|c| c.unwrap_or(0.0)).collect();
                if !chances.is_empty() {
                    jsonio::map_set(&mut extra, "sicher", Value::Bool(chances.contains(&1.0)));
                    let best = chances.iter().copied().fold(0.0_f64, f64::max);
                    let best = if best > 0.0 { Value::Float(best) } else { Value::int(0) };
                    jsonio::map_set(&mut extra, "chance", best);
                }
                if let Some(rep) = easiest.source.min_reputation {
                    jsonio::map_set(&mut extra, "rep", Value::int(rep));
                }
                // A fixed reward of the data leads; a computed one is not in them, so scmdb's base value of the
                // contract stays, else the highest of its ways.
                let named = extra.iter().any(|(name, _)| name == "uec");
                if let Some(uec) = easiest.source.reward_uec.or_else(|| reward_of(easiest.source).filter(|_| !named)) {
                    jsonio::map_set(&mut extra, "uec", Value::int(uec));
                }
                if let Some(gain) = easiest.source.reputation_gain {
                    jsonio::map_set(&mut extra, "ruf", Value::int(gain));
                }
                if let Some(rank) = rank_of(easiest) {
                    jsonio::map_set(&mut extra, "rang", Value::str(rank));
                }
                let reputations: BTreeSet<Option<i64>> = variants.iter().map(|v| v.source.min_reputation).collect();
                if reputations.len() > 1 {
                    let mut from: Vec<(String, Value)> = Vec::new();
                    let mut pairs: BTreeSet<(String, i64)> = BTreeSet::new();
                    for (key, name) in variants.iter().flat_map(|v| &v.blueprints).collect::<BTreeMap<_, _>>() {
                        let Some(first) =
                            variants.iter().filter(|v| v.blueprints.contains_key(key)).min_by_key(|v| ease(v))
                        else {
                            continue;
                        };
                        if let (Some(rank), Some(rep)) =
                            (rank_of(first), first.source.min_reputation.filter(|r| *r != 0))
                        {
                            pairs.insert((rank.clone(), rep));
                            let cond =
                                vec![("rang".to_string(), Value::str(rank)), ("rep".to_string(), Value::int(rep))];
                            from.push((name.clone(), Value::Object(cond)));
                        }
                    }
                    if pairs.len() > 1 {
                        from.sort_by(|a, b| a.0.cmp(&b.0));
                        extra.push(("ab".into(), Value::Object(from)));
                    }
                } else {
                    extra.push(("rep_eindeutig".into(), Value::Bool(true)));
                }
            }
            // The blueprints per system and the levels without blueprints come from the contract entries of the game
            // data where they list the title, also where that leaves them out; scmdb's only stay for a title they do
            // not list.
            if let Some(entries) = listed.get(key.to_lowercase().as_str()) {
                extra.retain(|(name, _)| !matches!(name.as_str(), "je_system" | "leer" | "stufen"));
                extra.extend(levels_of(entries, game, &names_of));
            }
            let mut extra = with_text_keys(extra, key, easiest.description);
            // The variants of one title can show different descriptions; the notes go into every one of them.
            let main = extra.iter().find(|(name, _)| name == "text_key").and_then(|(_, value)| value.as_str());
            let shown: BTreeMap<String, &str> = variants
                .iter()
                .filter_map(|v| v.description)
                .filter(|text| !text.is_empty() && !text.eq_ignore_ascii_case(key))
                .map(|text| (text.to_lowercase(), text))
                .collect();
            let others: Vec<&str> = shown
                .values()
                .copied()
                .filter(|text| !main.is_some_and(|main| text.eq_ignore_ascii_case(main)))
                .collect();
            // Only variants that differ: a single description scmdb names otherwise stays as it is.
            if shown.len() > 1 && !others.is_empty() {
                let others = others.into_iter().map(Value::str).collect();
                jsonio::map_set(&mut extra, catalog_cache::VARIANT_TEXTS, Value::Array(others));
            }
            // A title the game fills with a text of the contractor names the titles it shows in its place.
            extra.retain(|(name, _)| name != catalog_cache::SHOWN_TITLES);
            if let Some(shown) = shown_for.get(&key.to_lowercase()).filter(|shown| !shown.is_empty()) {
                extra.push((catalog_cache::SHOWN_TITLES.into(), Value::Array(shown.iter().map(Value::str).collect())));
            }
            if variants.iter().all(|v| !v.source.uncertain.is_empty()) {
                let at: BTreeSet<&str> =
                    variants.iter().flat_map(|v| v.source.uncertain.iter().map(String::as_str)).collect();
                jsonio::map_set(&mut extra, UNCERTAIN, Value::Array(at.into_iter().map(Value::str).collect()));
            }
            // In the order the catalog file keeps them, so that a catalog read back is the one built.
            let order = |name: &str| catalog_cache::MISSION_KEYS.iter().position(|known| *known == name);
            extra.sort_by_key(|(name, _)| order(name).unwrap_or(usize::MAX));
            Some(Mission {
                key: key.to_string(),
                blueprints: ordered.into_iter().map(|(key, _)| key.clone()).collect(),
                reputation_max: easiest.source.max_reputation,
                rank_max: easiest
                    .source
                    .max_rank
                    .as_ref()
                    .map(|rank| rank.shown().to_string())
                    .filter(|r| !r.is_empty()),
                shareable: easiest.source.shareable,
                cooldown: easiest.source.cooldown,
                extra,
            })
        })
        .collect();
    // In the order of scmdb, as 4.12 keeps it: contracts that share a
    // description write the block of the last one, so the order decides
    // which one shows. A contract only scmdb knows (the archive gives it no
    // source) stays as scmdb has it: its text is in the game file, and 4.12
    // wrote its notes. Contracts only the archive knows follow by key.
    let mut by_key: HashMap<String, Mission> = found.drain(..).map(|m| (m.key.to_lowercase(), m)).collect();
    let mut ordered = Vec::with_capacity(by_key.len());
    for mission in theirs.iter().flat_map(|c| &c.missions) {
        let key = mission.key.trim_start_matches('@').to_lowercase();
        if mission.key.is_empty() {
            continue;
        }
        match by_key.remove(&key) {
            Some(own) => ordered.push(own),
            None if !ordered.iter().any(|m: &Mission| m.key.trim_start_matches('@').to_lowercase() == key) => {
                ordered.push(mission.clone());
            }
            None => {}
        }
    }
    let mut rest: Vec<Mission> = by_key.into_values().collect();
    rest.sort_by_key(|m| m.key.to_lowercase());
    ordered.extend(rest);
    ordered
}

/// What all entries of one title say together: the blueprints per star system (`je_system`), where the systems give
/// different ones and every entry with blueprints names its systems, and how many contracts give none (`leer` of
/// `stufen`), where some do. A contract and its sub contracts count as one.
fn levels_of(entries: &[&ContractEntry], game: &Catalog, names: &HashMap<&str, &str>) -> Map {
    let named: Vec<(&ContractEntry, BTreeSet<&str>)> = entries
        .iter()
        .map(|entry| (*entry, entry.blueprints.iter().filter_map(|guid| names.get(guid.as_str()).copied()).collect()))
        .collect();
    let with: Vec<&(&ContractEntry, BTreeSet<&str>)> = named.iter().filter(|(_, names)| !names.is_empty()).collect();
    let mut out = Map::new();
    if with.is_empty() {
        return out;
    }
    // The places the entry lists itself; else where its location queries lead.
    let systems_of = |entry: &'_ ContractEntry| -> Vec<String> {
        if entry.systems.is_empty() {
            game.offered.get(&entry.key).map(|o| o.systems.iter().cloned().collect()).unwrap_or_default()
        } else {
            entry.systems.clone()
        }
    };
    // Each contract with its standing, its systems, its reputation amounts and whether it gives blueprints.
    #[derive(Default)]
    struct Contract<'a> {
        standing: Option<&'a str>,
        systems: BTreeSet<String>,
        gains: BTreeSet<&'a [Option<i64>]>,
        gives: bool,
    }
    let mut contracts: BTreeMap<&str, Contract<'_>> = BTreeMap::new();
    for (entry, blueprints) in &named {
        let contract = contracts.entry(entry.key.split('|').next().unwrap_or_default()).or_default();
        contract.standing = contract.standing.or(entry.standing.as_deref());
        contract.systems.extend(systems_of(entry));
        contract.gains.insert(&entry.gains);
        contract.gives |= !blueprints.is_empty();
    }
    // A level is what the player tells apart in a system: the standing it asks for and the reputation it gives there,
    // however many regions of the system have a contract of their own for it. A contract without a standing is a
    // level of its own. A contract the data place in no system belongs to the levels of its standing and reputation
    // in the systems where there are such; only without them it is a level of its own.
    // Standing, own id, system and reputation amounts of a level.
    type Level<'a> = (&'a str, &'a str, String, BTreeSet<&'a [Option<i64>]>);
    let mut levels: BTreeMap<Level<'_>, bool> = BTreeMap::new();
    let mut unplaced = Vec::new();
    for (id, contract) in contracts {
        let (standing, own) = contract.standing.map_or(("", id), |standing| (standing, ""));
        if contract.systems.is_empty() {
            unplaced.push((standing, own, contract.gains, contract.gives));
            continue;
        }
        for system in contract.systems {
            *levels.entry((standing, own, system, contract.gains.clone())).or_insert(false) |= contract.gives;
        }
    }
    for (standing, own, gains, gives) in unplaced {
        let mut joined = false;
        for (key, level_gives) in levels.iter_mut() {
            if key.0 == standing && key.1 == own && key.3 == gains {
                *level_gives |= gives;
                joined = true;
            }
        }
        if !joined {
            *levels.entry((standing, own, String::new(), gains)).or_insert(false) |= gives;
        }
    }
    let mut per_system: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    let mut every_entry_placed = true;
    for (entry, blueprints) in &with {
        let systems = systems_of(entry);
        if systems.is_empty() {
            every_entry_placed = false;
        }
        for system in systems {
            per_system.entry(system).or_default().extend(blueprints.iter().copied());
        }
    }
    let lists: BTreeSet<&BTreeSet<&str>> = per_system.values().collect();
    if every_entry_placed && per_system.len() > 1 && lists.len() > 1 {
        let mut systems: Vec<&str> = per_system.keys().map(String::as_str).collect();
        systems.sort_by_key(|system| crate::contract_info::system_sort_key(system));
        let list = |system: &str| Value::Array(per_system[system].iter().map(|name| Value::str(*name)).collect());
        let by_system = systems.into_iter().map(|system| (system.to_string(), list(system))).collect();
        out.push(("je_system".into(), Value::Object(by_system)));
    }
    let empty = levels.values().filter(|gives| !**gives).count();
    if empty > 0 {
        let count = |n: usize| Value::int(i64::try_from(n).unwrap_or(i64::MAX));
        out.push(("leer".into(), count(empty)));
        out.push(("stufen".into(), count(levels.len())));
    }
    out
}

/// What scmdb knows of a contract (`extra`) with the text keys the notes in the game texts are written into
/// (`titel_key`, `text_key`): where scmdb names none, as without its catalog, the game data name them, the title by
/// the contract's key and the description by its parameter `Description`.
fn with_text_keys(mut extra: Map, title_key: &str, description_key: Option<&str>) -> Map {
    let has = |extra: &Map, name: &str| {
        extra.iter().any(|(key, value)| key == name && value.as_str().is_some_and(|text| !text.is_empty()))
    };
    if !has(&extra, "titel_key") && !title_key.is_empty() {
        extra.push(("titel_key".into(), Value::str(title_key)));
    }
    // A description parameter that names the title's own key (the data have such contracts) is none: the list would
    // go into the title line.
    if !has(&extra, "text_key")
        && let Some(description) = description_key.filter(|key| !key.is_empty() && !key.eq_ignore_ascii_case(title_key))
    {
        extra.push(("text_key".into(), Value::str(description)));
    }
    extra
}

/// The grade as 4.12 shows it: a component (one with a class) takes the
/// grade its description states, which can differ from the item record.
fn grade(item: &Item) -> Option<i64> {
    if item.class.is_some() { item.described_grade.or(item.grade) } else { item.grade }
}

/// The class as 4.12 shows it: `Energy (Laser)` is `Energy`.
fn class(class: &str) -> Option<String> {
    let plain = class.split_once('(').map_or(class, |(plain, _)| plain);
    Some(py_strip(plain).to_string()).filter(|plain| !plain.is_empty())
}

/// The manufacturer as 4.12 shows it: the name of the manufacturer record,
/// its record name when the name has no text; the manufacturer the
/// description states when that is another one, not just another spelling.
fn maker(item: &Item) -> Option<String> {
    // A maker the known errors correct stays as corrected, whatever the description says.
    if let Some(maker) = item.manufacturer.as_ref().filter(|maker| maker.corrected) {
        return Some(py_strip(maker.name.shown()).to_string()).filter(|name| !name.is_empty());
    }
    let record = item.manufacturer.as_ref().and_then(|maker| {
        let name = py_strip(maker.name.text.as_deref().unwrap_or_default());
        Some(if name.is_empty() { maker.class_name.as_str() } else { name }.to_string()).filter(|n| !n.is_empty())
    });
    match (record, item.described_manufacturer.as_deref()) {
        (Some(record), Some(described)) if !same_maker(&record, described) => Some(described.to_string()),
        (record, _) => record,
    }
}

/// Only the ASCII letters and digits of a manufacturer name, lower case,
/// `&` read as `and`.
fn maker_key(name: &str) -> String {
    name.to_lowercase().replace('&', "and").chars().filter(char::is_ascii_alphanumeric).collect()
}

/// Whether two manufacturer names mean the same one, like 4.12
/// `same_maker`: equal or one inside the other, a short form made of the
/// initials, or spelled nearly alike.
fn same_maker(a: &str, b: &str) -> bool {
    let (ka, kb) = (maker_key(a), maker_key(b));
    if ka.is_empty() || kb.is_empty() {
        return false;
    }
    if ka == kb || ka.contains(&kb) || kb.contains(&ka) {
        return true;
    }
    for (short, long) in [(a, b), (b, a)] {
        let initials: String = long
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter_map(|word| word.chars().next())
            .collect::<String>()
            .to_ascii_lowercase();
        let short = maker_key(short);
        if initials.len() >= 2 && short.len() >= 2 && short.starts_with(&initials) {
            return true;
        }
    }
    similarity(ka.as_bytes(), kb.as_bytes()) >= 0.85
}

/// The similarity of two texts as Python's `difflib.SequenceMatcher.ratio`
/// computes it for short texts: twice the matched characters over all
/// characters, matching the longest common block first, then on both sides.
pub(crate) fn similarity(a: &[u8], b: &[u8]) -> f64 {
    fn matched(a: &[u8], b: &[u8]) -> usize {
        let (mut best, mut at_a, mut at_b) = (0, 0, 0);
        for i in 0..a.len() {
            for j in 0..b.len() {
                let mut k = 0;
                while i + k < a.len() && j + k < b.len() && a[i + k] == b[j + k] {
                    k += 1;
                }
                if k > best {
                    (best, at_a, at_b) = (k, i, j);
                }
            }
        }
        if best == 0 {
            return 0;
        }
        best + matched(&a[..at_a], &b[..at_b]) + matched(&a[at_a + best..], &b[at_b + best..])
    }
    let total = a.len() + b.len();
    if total == 0 { 1.0 } else { 2.0 * matched(a, b) as f64 / total as f64 }
}

/// Notes at each blueprint of `list` that nobody can get it, where every source of it in `game` is a contract of
/// `unreachable` (debug name → rank, [`crate::contract_reputation::Contracts::unreachable`]). One other contract or a
/// scenario keeps it in reach.
pub fn mark_ranks_gone(list: &mut CatalogCache, game: &Catalog, unreachable: &HashMap<String, String>) {
    // Per list key: the rank, or `None` once an open source is seen. Two records of one name are one entry.
    let mut found: HashMap<String, Option<&String>> = HashMap::new();
    for blueprint in &game.blueprints {
        let key = name_key(blueprint.name.shown().trim());
        for source in &blueprint.sources {
            let rank = unreachable.get(&source.id).filter(|_| source.kind == SourceKind::Contract);
            let slot = found.entry(key.clone()).or_insert(rank);
            if rank.is_none() {
                *slot = None;
            }
        }
    }
    for blueprint in &mut list.blueprints {
        blueprint.rank_gone = found.get(&blueprint.key).copied().flatten().filter(|_| !blueprint.start).cloned();
    }
}

/// Marks the base values of `list` by `terms`, the terms of the reputation table by the title key of the contract:
/// an amount of a way whose contracts have only a base value (`belohnung_ca`) and no fixed payout of their own moves
/// to `reward_base`; a way without a reward gets the lowest base value of the contracts of its title and faction, and
/// none where one of them has no such value or a fixed payout.
pub fn keep_base_rewards(list: &mut CatalogCache, game: &Catalog, terms: &Map) {
    let base = |source: &Source| {
        let entry = versekit_core::injection::terms::entry_for(terms, source.mission.key.as_deref()?)?;
        if entry.iter().any(|(name, _)| name == "belohnung") {
            return None;
        }
        let (_, value) = entry.iter().find(|(name, _)| name == versekit_core::injection::terms::REWARD_BASE)?;
        match value {
            Value::Int(text) => text.parse::<i64>().ok().filter(|amount| *amount > 0),
            _ => None,
        }
    };
    // Per title and faction: the lowest base value, and whether a contract states a fixed payout of its own.
    let mut known: HashMap<(String, String), (Option<i64>, bool)> = HashMap::new();
    for source in game.blueprints.iter().flat_map(|b| &b.sources).filter(|s| s.kind == SourceKind::Contract) {
        let (amount, fixed) = (base(source), source.reward_uec.is_some());
        known
            .entry((source.title.clone(), way_faction(source)))
            .and_modify(|before| *before = (before.0.zip(amount).map(|(a, b)| a.min(b)), before.1 || fixed))
            .or_insert((amount, fixed));
    }
    for way in list.blueprints.iter_mut().flat_map(|b| &mut b.ways) {
        let found = known.get(&(way.contract.clone(), way.faction.clone())).copied();
        if way.reward.is_none() {
            way.reward_base = found.and_then(|(amount, _)| amount);
        } else if found.is_some_and(|(amount, fixed)| amount.is_some() && !fixed) {
            way.reward_base = way.reward.take();
        }
    }
}

/// One way from a contract source; what the game data lacks is taken from
/// the same contract in the entry `old` of scmdb's catalog. `game` tells where
/// each contract entry is offered ([`Catalog::offered_at`], [`Catalog::offered`]).
fn way(source: &Source, old: Option<&ListBlueprint>, game: &Catalog) -> Way {
    let contract = source.title.clone();
    // Without a faction text the contractor's text stands in.
    let faction = way_faction(source);
    let same = old.and_then(|b| {
        b.ways
            .iter()
            .find(|w| w.contract == contract && w.faction == faction)
            .or_else(|| b.ways.iter().find(|w| w.contract == contract))
    });
    Way {
        // scmdb stands in where the data names no mission type.
        kind: source
            .mission_type
            .as_ref()
            .map(|kind| kind.shown().to_string())
            .filter(|kind| !kind.is_empty())
            .or_else(|| same.map(|w| w.kind.clone()))
            .unwrap_or_default(),
        // From scmdb where the game data states no fixed reward (most
        // contracts compute it in the game).
        reward: source.reward_uec.or_else(|| same.and_then(|w| w.reward)),
        reward_base: None,
        // From scmdb where the game data states no reputation gain.
        reputation_gain: source.reputation_gain.or_else(|| same.and_then(|w| w.reputation_gain)),
        rank: source.rank.as_ref().map(|r| r.shown().to_string()).filter(|r| !r.is_empty()),
        rank_reputation: source.min_reputation,
        // From scmdb where the reputation of the game data could not be read.
        also: match &game.extra_ranks {
            Some(extra) => extra.get(&source.entry).cloned().unwrap_or_default(),
            None => same.map(|w| w.also.clone()).unwrap_or_default(),
        },
        // The systems and planets the game data offer the contract at; where they offer it in no known system,
        // scmdb's places, else where its location queries lead, else the places as the data list them.
        place: game
            .offered_at
            .get(&source.entry)
            .and_then(offered_place)
            .or_else(|| same.and_then(|w| w.place.clone()))
            .or_else(|| game.offered.get(&source.entry).and_then(offered_place))
            .or_else(|| places(source)),
        contract,
        faction,
    }
}

/// The names to show of `texts`: each once, without an empty one and without a raw text key (`@…`), which is a
/// place the game texts leave blank on purpose (`generic_locations_blank=`) or do not know.
fn shown_names(texts: &[crate::Text]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in texts.iter().map(|p| p.shown().trim()).filter(|n| !n.is_empty() && !n.starts_with('@')) {
        if !names.iter().any(|known| known == name) {
            names.push(name.to_string());
        }
    }
    names
}

/// Where a contract entry is taken, as the game data offer it ([`Offered`]): its systems (Stanton, Pyro, Nyx, then the
/// others), then the planets its places lie at system by system, at most [`PLACES_PER_CONTRACT`] and the rest counted.
/// `None` where it is offered in no known system.
fn offered_place(offered: &Offered) -> Option<Place> {
    let mut systems: Vec<&str> = offered.systems.iter().map(String::as_str).collect();
    if systems.is_empty() {
        return None;
    }
    systems.sort_by_key(|system| crate::contract_info::system_sort_key(system));
    let mut names: Vec<String> = Vec::new();
    for planet in systems.iter().filter_map(|system| offered.planets.get(*system)).flatten() {
        if !names.contains(planet) {
            names.push(planet.clone());
        }
    }
    let more = names.len().saturating_sub(PLACES_PER_CONTRACT);
    names.truncate(PLACES_PER_CONTRACT);
    Some(Place { system: systems.join(", "), places: names, more: i64::try_from(more).unwrap_or(i64::MAX) })
}

/// Where a contract is taken that neither the game data place in a known system nor scmdb knows, as the data list its
/// places: its systems in front, then the places.
fn places(source: &Source) -> Option<Place> {
    let systems = shown_names(&source.systems);
    let mut names = shown_names(&source.places);
    if names.is_empty() && systems.is_empty() {
        return None;
    }
    let more = names.len().saturating_sub(PLACES_PER_CONTRACT);
    names.truncate(PLACES_PER_CONTRACT);
    Some(Place { system: systems.join(", "), places: names, more: i64::try_from(more).unwrap_or(i64::MAX) })
}

/// The line of the diagnostic log for the contracts with a condition that could not be read: their number and the
/// keys of up to three titles; `None` where every condition is read.
fn unread_line(
    extra: &HashMap<String, Vec<versekit_core::injection::extra_rank::ExtraRank>>,
    terms: &Map,
) -> Option<String> {
    let contracts = extra.values().filter(|list| list.iter().any(|extra| extra.unknown)).count();
    if contracts == 0 {
        return None;
    }
    let titles: Vec<&str> = terms
        .iter()
        .filter(|(_, entry)| {
            let ranks = entry.as_object().and_then(|entry| {
                entry.iter().find(|(k, _)| k == versekit_core::injection::extra_rank::FIELD).map(|(_, v)| v)
            });
            versekit_core::injection::extra_rank::read(ranks).iter().any(|extra| extra.unknown)
        })
        .map(|(title, _)| title.as_str())
        .take(3)
        .collect();
    Some(format!("Rufbedingungen: {contracts} Verträge mit unbekannter Bedingung, z. B. {}", titles.join(", ")))
}

/// The easiest ways first, as 4.12 orders them: lowest reputation needed
/// (none last), then the lower rank asked beside it (none first), then the higher reward, then by contract title ignoring
/// case; one per contract and faction, at most [`WAYS_PER_BLUEPRINT`].
///
/// Of several variants of one contract and faction that are equally easy,
/// the one with the rank and reputation gain of a way in the scmdb entry
/// `old` comes first and is kept.
fn easiest(mut ways: Vec<Way>, old: Option<&ListBlueprint>) -> Vec<Way> {
    let known = |w: &Way| {
        old.is_some_and(|old| {
            old.ways.iter().any(|o| {
                o.contract == w.contract
                    && o.faction == w.faction
                    && o.rank_reputation == w.rank_reputation
                    && o.reputation_gain == w.reputation_gain
            })
        })
    };
    ways.sort_by_cached_key(|w| {
        (
            w.rank_reputation.unwrap_or(1_000_000_000),
            w.also.iter().any(|extra| extra.unknown),
            w.also.iter().map(|extra| extra.reputation).max().unwrap_or(0),
            std::cmp::Reverse(w.reward.unwrap_or(0)),
            w.contract.to_lowercase(),
            !known(w),
        )
    });
    let mut seen = std::collections::HashSet::new();
    ways.retain(|w| seen.insert((w.contract.clone(), w.faction.clone())));
    ways.truncate(WAYS_PER_BLUEPRINT);
    ways
}

/// One difference between two list catalogs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    /// The blueprint key; empty for the catalog as a whole.
    pub key: String,
    /// What differs, e.g. `fehlt neu`, `Größe`, `Weg 2 Auftrag`.
    pub what: String,
    pub old: String,
    pub new: String,
}

impl std::fmt::Display for Difference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} · {}: {} → {}", self.key, self.what, self.old, self.new)
    }
}

fn shown<T: std::fmt::Debug>(value: &T) -> String {
    format!("{value:?}")
}

/// Every difference of what the list shows between `old` and `new`: missing
/// and added blueprints, every field of each blueprint and of each way, and
/// the contracts; empty when the list shows the same.
pub fn differences(old: &CatalogCache, new: &CatalogCache) -> Vec<Difference> {
    let mut found = Vec::new();
    let mut add = |key: &str, what: &str, old: String, new: String| {
        found.push(Difference { key: key.to_string(), what: what.to_string(), old, new });
    };
    let by_key = |catalog: &CatalogCache| -> HashMap<String, ListBlueprint> {
        catalog.blueprints.iter().rev().map(|b| (b.key.clone(), b.clone())).collect()
    };
    let (before, after) = (by_key(old), by_key(new));
    for b in &old.blueprints {
        if !after.contains_key(&b.key) {
            add(&b.key, "fehlt neu", b.name.clone(), String::new());
        }
    }
    for b in &new.blueprints {
        let Some(a) = before.get(&b.key) else {
            add(&b.key, "neu dazu", String::new(), b.name.clone());
            continue;
        };
        let fields: [(&str, String, String); 11] = [
            ("Name", shown(&a.name), shown(&b.name)),
            ("Art", shown(&a.kind), shown(&b.kind)),
            ("Unterart", shown(&a.sub), shown(&b.sub)),
            ("Größe", shown(&a.size), shown(&b.size)),
            ("Grad", shown(&a.grade), shown(&b.grade)),
            ("Klasse", shown(&a.class), shown(&b.class)),
            ("Hersteller", shown(&a.maker), shown(&b.maker)),
            ("Startbauplan", shown(&a.start), shown(&b.start)),
            ("Sonderquelle", shown(&a.pool), shown(&b.pool)),
            ("seit", shown(&a.since), shown(&b.since)),
            ("ohne Weg", shown(&a.no_way), shown(&b.no_way)),
        ];
        for (what, x, y) in fields {
            if x != y {
                add(&b.key, what, x, y);
            }
        }
        if a.ways.len() != b.ways.len() {
            add(&b.key, "Wege", a.ways.len().to_string(), b.ways.len().to_string());
        }
        for (i, (x, y)) in a.ways.iter().zip(&b.ways).enumerate() {
            let parts: [(&str, String, String); 8] = [
                ("Auftrag", shown(&x.contract), shown(&y.contract)),
                ("Typ", shown(&x.kind), shown(&y.kind)),
                ("Fraktion", shown(&x.faction), shown(&y.faction)),
                ("aUEC", shown(&x.reward), shown(&y.reward)),
                ("Ruf", shown(&x.reputation_gain), shown(&y.reputation_gain)),
                ("Rang", shown(&x.rank), shown(&y.rank)),
                ("Rang-Ruf", shown(&x.rank_reputation), shown(&y.rank_reputation)),
                ("Ort", shown(&x.place), shown(&y.place)),
            ];
            for (what, x, y) in parts {
                if x != y {
                    add(&b.key, &format!("Weg {} {what}", i + 1), x, y);
                }
            }
        }
    }
    if old.version != new.version {
        add("", "Version", old.version.clone(), new.version.clone());
    }
    if old.missions != new.missions {
        add("", "Aufträge", old.missions.len().to_string(), new.missions.len().to_string());
    }
    found
}

/// Strips the prefix every reward pool carries: `BP_`, then `MISSION`
/// optionally, `REWARD`, `S` optionally, `_`; ignoring case.
fn strip_pool_prefix(raw: &str) -> &str {
    let upper = raw.to_ascii_uppercase();
    let Some(mut rest) = upper.strip_prefix("BP_") else { return raw };
    rest = rest.strip_prefix("MISSION").unwrap_or(rest);
    let Some(mut rest) = rest.strip_prefix("REWARD") else { return raw };
    rest = rest.strip_prefix('S').unwrap_or(rest);
    let Some(rest) = rest.strip_prefix('_') else { return raw };
    &raw[raw.len() - rest.len()..]
}

fn starts_with_ignore_case(text: &str, prefix: &str) -> bool {
    text.get(..prefix.len()).is_some_and(|start| start.eq_ignore_ascii_case(prefix))
}

/// A reward pool name as the list shows it, like 4.12 `pool_readable`:
/// `BP_REWARDS_Xenothreat2_15_06` becomes `XenoThreat`; a pool named after
/// an item (all lower case) or with more than two words gives nothing.
pub fn pool_readable(raw: &str) -> String {
    let raw = raw.trim();
    if raw.is_empty() {
        return String::new();
    }
    let core = strip_pool_prefix(raw);
    let plain =
        [("xenothreat", "XenoThreat"), ("rdc_boss", "RDC-Boss"), ("rdc boss", "RDC-Boss"), ("rdcboss", "RDC-Boss")]
            .into_iter()
            .chain([("superheavy", "Super-Heavy-Mission"), ("cds_", "CDS-Rüstung"), ("cds ", "CDS-Rüstung")]);
    for (prefix, readable) in plain {
        if starts_with_ignore_case(core, prefix) {
            return readable.to_string();
        }
    }
    if core == core.to_lowercase() {
        return String::new();
    }
    // The numbered endings (`_15_06`) are tiers of the same pool.
    let mut core = core;
    while let Some(position) = core.rfind('_') {
        let tail = &core[position + 1..];
        if tail.is_empty() || !tail.bytes().all(|b| b.is_ascii_digit()) {
            break;
        }
        core = &core[..position];
    }
    let words: Vec<&str> = core.split(['_', '-']).filter(|w| !w.is_empty()).collect();
    let text = words.join(" ");
    let text = text.trim();
    if text.split_whitespace().count() > 2 { String::new() } else { text.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Item, Manufacturer, Text};

    fn text(shown: &str) -> Text {
        Text { key: None, text: Some(shown.to_string()) }
    }

    fn contract(title: &str, faction: &str, reputation: Option<i64>, reward: Option<i64>) -> Source {
        Source {
            kind: SourceKind::Contract,
            id: title.to_string(),
            entry: title.to_string(),
            record_path: String::new(),
            mission: text(title),
            title: title.to_string(),
            mission_type: None,
            contractor: None,
            faction: Some(text(faction)),
            description_key: None,
            shown: crate::ShownKeys::default(),
            systems: Vec::new(),
            places: vec![text("Hurston")],
            rank: reputation.map(|_| text("Rank")),
            min_reputation: reputation,
            max_rank: None,
            max_reputation: None,
            shareable: None,
            cooldown: None,
            reputation_gain: None,
            min_points: None,
            reward_uec: reward,
            chance: None,
            pool: "BP_MISSIONREWARD_x".to_string(),
            uncertain: Vec::new(),
        }
    }

    /// The case of the PTU data: a title with open and unreachable variants, and a blueprint only the latter give.
    #[test]
    fn a_blueprint_only_unreachable_contracts_give_says_so_in_the_catalog() {
        let from = |id: &str| contract(id, "Guild", Some(500), None);
        let game = Catalog {
            blueprints: vec![
                blueprint("Scope", vec![from("super"), from("super_too")], &["P"]),
                blueprint("Rifle", vec![from("super"), from("easy")], &["P"]),
                blueprint("Nothing", Vec::new(), &["P"]),
            ],
            ..Catalog::default()
        };
        let rank = || "Head Contractor".to_string();
        let unreachable = HashMap::from([("super".to_string(), rank()), ("super_too".to_string(), rank())]);
        let mut list = from_game(&game, "1-live.1", None);
        mark_ranks_gone(&mut list, &game, &unreachable);
        let read = catalog_cache::parse(&catalog_cache::to_value(&list));
        let gone: Vec<_> = read.blueprints.iter().map(|b| (b.key.as_str(), b.rank_gone.as_deref())).collect();
        assert_eq!(
            gone,
            [("nothing", None), ("rifle", None), ("scope", Some("Head Contractor"))],
            "kept through the file"
        );
    }

    /// The ways carry the ranks as the reputation read them; where it could not be read, those of scmdb's catalog.
    /// The diagnostic log names the titles with a condition that could not be read.
    #[test]
    fn the_ranks_of_the_reputation_read_reach_the_ways() {
        let extra = versekit_core::injection::extra_rank::ExtraRank {
            who: "Guild".into(),
            rank: "Senior".into(),
            reputation: 2600,
            unknown: true,
            ..Default::default()
        };
        let mut game = Catalog {
            blueprints: vec![blueprint("Scope", vec![contract("x", "Guild", Some(500), None)], &["P"])],
            ..Catalog::default()
        };
        let mut read: crate::contract_reputation::Contracts = Default::default();
        read.raised.insert("x".into(), ("Veteran".into(), 4800));
        read.extra_ranks.insert("x".into(), vec![extra.clone()]);
        game.take_ranks(&read);
        let list = from_game(&game, "1-live.1", None);
        let way = list.blueprints[0].ways[0].clone();
        assert_eq!((way.rank.as_deref(), way.rank_reputation), (Some("Veteran"), Some(4800)));
        assert_eq!(way.also, std::slice::from_ref(&extra));

        game.extra_ranks = None;
        let filled = from_game(&game, "1-live.1", Some(&list));
        assert_eq!(filled.blueprints[0].ways[0].also, std::slice::from_ref(&extra));

        assert_eq!(unread_line(&Default::default(), &Map::new()), None);
        let asked = versekit_core::injection::terms::summarize(&[(
            "a_title".into(),
            versekit_core::injection::terms::Terms { also: vec![extra], ..Default::default() },
        )]);
        let line = unread_line(&read.extra_ranks, &asked).unwrap_or_default();
        assert!(line.contains('1') && line.contains("a_title"), "{line}");
    }

    fn blueprint(name: &str, sources: Vec<Source>, pools: &[&str]) -> crate::Blueprint {
        crate::Blueprint {
            guid: String::new(),
            class_name: format!("BP_CRAFT_{name}"),
            record_path: String::new(),
            name: text(name),
            default: false,
            item: Some(Item {
                kind: Some("Cooler".into()),
                sub_kind: Some("UNDEFINED".into()),
                size: Some(1),
                grade: Some(3),
                class: Some("Civilian".into()),
                manufacturer: Some(Manufacturer { name: text("Lightning Power Ltd."), ..Manufacturer::default() }),
                ..Item::default()
            }),
            sources,
            pools: pools.iter().map(|p| p.to_string()).collect(),
        }
    }

    #[test]
    fn the_cache_keeps_the_text_keys_of_each_crafted_item_once() {
        let made = |guid: &str, name: Option<&str>, description: Option<&str>| {
            let mut b = blueprint("x", Vec::new(), &[]);
            let item = b.item.as_mut().unwrap();
            item.guid = guid.into();
            item.name = Text { key: name.map(str::to_string), text: None };
            item.description_key = description.map(str::to_string);
            b
        };
        let game = Catalog {
            blueprints: vec![
                made(
                    "BEF9CD69",
                    Some("@item_Name_cds_heavy_armor_01_arms"),
                    Some("item_Desc_cds_heavy_armor_01_Shared"),
                ),
                made("bef9cd69", Some("@item_Name_other"), Some("item_Desc_other")),
                made("80fd0b3b", None, Some("item_Desc_cds_heavy_armor_01_Shared")),
                made("8eabeef4", Some("@item_Name_cds_heavy_armor_01_core"), None),
            ],
            ..Catalog::default()
        };
        let texts = item_texts(&game);
        assert_eq!(
            jsonio::dumps(&Value::Object(texts.clone()), None, false),
            r#"{"bef9cd69": {"name": "item_Name_cds_heavy_armor_01_arms", "text": "item_Desc_cds_heavy_armor_01_Shared"}, "80fd0b3b": {"text": "item_Desc_cds_heavy_armor_01_Shared"}}"#
        );
        let dir = std::env::temp_dir().join(format!("versekit-itemtexts-{}", versekit_core::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let cache = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        write_cache(&cache, &stamp(None), &CatalogCache::default(), &texts).unwrap();
        let read = versekit_core::injection::item_info::item_texts_from_catalog(&jsonio::read_json(&cache).unwrap());
        assert_eq!(read["80fd0b3b"].text, "item_Desc_cds_heavy_armor_01_Shared");
        assert_eq!(read["bef9cd69"].name, "item_Name_cds_heavy_armor_01_arms");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_stock_values_are_written_and_read_back_by_the_writing() {
        use versekit_core::injection::item_stats::{self, kind, value};
        let values = jsonio::loads(
            r#"{"0a1b": {"name": "item_NameCOOL_A", "text": "item_DescCOOL_A", "art": "kuehler",
                "w": {"kuehlung": 38.0, "em": 1490.0}}}"#,
        )
        .unwrap()
        .as_object()
        .unwrap()
        .clone();
        let dir = std::env::temp_dir().join(format!("versekit-itemstats-{}", versekit_core::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let cache = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        write_cache_with(
            &cache,
            &stamp(None),
            &CatalogCache::default(),
            &Map::new(),
            &values,
            &Map::new(),
            &Map::new(),
        )
        .unwrap();
        let read = item_stats::from_catalog(&jsonio::read_json(&cache).unwrap());
        assert_eq!(read.len(), 1);
        assert_eq!((read[0].text.as_str(), read[0].kind.as_str()), ("item_DescCOOL_A", kind::COOLER));
        assert_eq!(read[0].values[value::COOLING], 38.0);
        // Without values the file has no key for them.
        write_cache(&cache, &stamp(None), &CatalogCache::default(), &Map::new()).unwrap();
        assert!(item_stats::from_catalog(&jsonio::read_json(&cache).unwrap()).is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_name_keys_the_english_original_lacks_are_written_and_read_back_by_the_writing() {
        use versekit_core::injection::names;
        let wanted = jsonio::loads(
            r#"{"item_Nameksar_lmg_energy_01_mag": {"art": "WeaponAttachment/Magazine", "kap": 60},
                "item_Nameksar_lmg_energy_01_short": {"von": "item_Nameksar_lmg_energy_01", "art": "WeaponPersonal/Medium"}}"#,
        )
        .unwrap()
        .as_object()
        .unwrap()
        .clone();
        let dir = std::env::temp_dir().join(format!("versekit-namelist-{}", versekit_core::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let cache = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        write_cache_with(
            &cache,
            &stamp(None),
            &CatalogCache::default(),
            &Map::new(),
            &Map::new(),
            &wanted,
            &Map::new(),
        )
        .unwrap();
        let read = names::needs_from_catalog(&jsonio::read_json(&cache).unwrap());
        assert_eq!(read.len(), 2);
        assert_eq!(read[0].key, "item_Nameksar_lmg_energy_01_mag");
        assert_eq!(read[0].capacity, Some(60));
        assert_eq!(read[1].short_of.as_deref(), Some("item_Nameksar_lmg_energy_01"));
        // Without any the file has no key for them.
        write_cache(&cache, &stamp(None), &CatalogCache::default(), &Map::new()).unwrap();
        assert!(names::needs_from_catalog(&jsonio::read_json(&cache).unwrap()).is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn pool_names_read_like_4_12() {
        assert_eq!(pool_readable("BP_REWARDS_Xenothreat2_15_06"), "XenoThreat");
        assert_eq!(pool_readable("BP_MISSIONREWARD_RDC_Boss_01"), "RDC-Boss");
        assert_eq!(pool_readable("BP_REWARDS_CDS_Armor"), "CDS-Rüstung");
        assert_eq!(pool_readable("BP_REWARDS_RedWind_02"), "RedWind");
        assert_eq!(pool_readable("BP_MISSIONREWARD_behr_rifle_ballistic_01_mr01"), "");
        assert_eq!(pool_readable("BP_REWARDS_Carryable_2H_FL_MissionItem"), "");
        assert_eq!(pool_readable("  "), "");
    }

    #[test]
    fn ways_are_easiest_first_once_per_contract_and_faction() {
        let ways = easiest(
            vec![
                Way { contract: "B".into(), faction: "F".into(), rank_reputation: Some(800), ..Way::default() },
                Way { contract: "A".into(), faction: "F".into(), rank_reputation: None, ..Way::default() },
                Way {
                    contract: "C".into(),
                    faction: "F".into(),
                    rank_reputation: Some(800),
                    reward: Some(9),
                    ..Way::default()
                },
                Way { contract: "B".into(), faction: "F".into(), rank_reputation: Some(0), ..Way::default() },
            ],
            None,
        );
        let order: Vec<&str> = ways.iter().map(|w| w.contract.as_str()).collect();
        assert_eq!(order, ["B", "C", "A"]);
        assert_eq!(ways[0].rank_reputation, Some(0));
    }

    /// Every blueprint carries the tag of its recipe and the kind and subtype its folder names; two records of one
    /// name keep the first one's.
    #[test]
    fn the_blueprints_carry_their_recipe() {
        const ROOT: &str = "libs/foundry/records/crafting/blueprints/crafting/";
        let mut pistol = blueprint("S-38 Pistol", Vec::new(), &["P"]);
        pistol.class_name = "BP_CRAFT_behr_pistol_ballistic_01".into();
        pistol.record_path = format!("{ROOT}fpsgear/weapons/pistol/bp_craft_behr_pistol_ballistic_01");
        let mut twin = blueprint("S-38 Pistol", Vec::new(), &["P"]);
        twin.class_name = "BP_CRAFT_behr_pistol_ballistic_02".into();
        twin.record_path = format!("{ROOT}fpsgear/weapons/rifle/bp_craft_behr_pistol_ballistic_02");
        let mut gatling = blueprint("Gatling", Vec::new(), &["P"]);
        gatling.class_name = "BP_CRAFT_APAR_BallisticGatling_S4".into();
        gatling.record_path = format!("{ROOT}vehiclegear/weapons/ballistic/bp_craft_apar_ballisticgatling_s4");
        let game = Catalog { blueprints: vec![pistol, twin, gatling], ..Catalog::default() };
        let list = from_game(&game, "4.12.0-live.1", None);
        let recipe = |key: &str| {
            let b = list.blueprints.iter().find(|b| b.key == key).expect("the blueprint");
            (b.recipe_tag.as_str(), b.recipe_subtype.as_str(), b.recipe_kind.as_str())
        };
        assert_eq!(recipe("s-38 pistol"), ("BP_CRAFT_behr_pistol_ballistic_01", "pistol", "weapons"));
        assert_eq!(recipe("gatling"), ("BP_CRAFT_APAR_BallisticGatling_S4", "ballistic", "weapons"));
    }

    #[test]
    fn scmdb_completes_what_the_game_data_do_not_state() {
        let theirs = catalog_cache::parse(
            &jsonio::loads(
                r#"{"version": "4.10.2-live.1", "bauplaene": {
                "arcticstorm": {"n": "ArcticStorm",
                    "q": [{"auftrag": "Protect Fuel Tanks", "typ": "Mercenary", "fraktion": "Foxwell", "uec": 91750,
                           "ruf": 100, "wo": {"system": "Nyx", "orte": ["Nyx I"], "mehr": 0}}]}}}"#,
            )
            .unwrap(),
        );
        let mut pistol = blueprint("S-38 Pistol", Vec::new(), &[]);
        pistol.default = true;
        let mut source = contract("Protect Fuel Tanks", "Foxwell", Some(2200), None);
        (source.max_reputation, source.shareable, source.cooldown) = (Some(95250), Some(true), Some(45));
        source.mission = Text { key: Some("@Protect_Title".into()), text: Some("Protect Fuel Tanks".into()) };
        let game = Catalog {
            blueprints: vec![
                blueprint("ArcticStorm", vec![source], &["P"]),
                pistol,
                blueprint("Lonely", Vec::new(), &[]),
                blueprint("Xeno", Vec::new(), &["BP_REWARDS_Xenothreat2_15_06"]),
            ],
            ..Catalog::default()
        };
        let list = from_game(&game, "4.10.2-live.1", Some(&theirs));
        let keys: Vec<&str> = list.blueprints.iter().map(|b| b.key.as_str()).collect();
        assert_eq!(keys, ["arcticstorm", "s-38 pistol", "xeno", "lonely"]);
        let cooler = &list.blueprints[0];
        assert_eq!((cooler.size, cooler.grade, cooler.class.as_deref()), (Some(1), Some(3), Some("Civilian")));
        assert_eq!(cooler.maker.as_deref(), Some("Lightning Power Ltd."));
        let way = &cooler.ways[0];
        assert_eq!((way.kind.as_str(), way.reward, way.reputation_gain), ("Mercenary", Some(91750), Some(100)));
        assert_eq!((way.rank.as_deref(), way.rank_reputation), (Some("Rank"), Some(2200)));
        assert_eq!(way.place.as_ref().map(|p| p.system.as_str()), Some("Nyx"));
        assert!(list.blueprints[1].start && !list.blueprints[1].no_way, "a default blueprint of the data is a starter");
        assert_eq!(list.blueprints[2].pool.as_deref(), Some("XenoThreat"));
        assert!(!list.blueprints[2].no_way);
        assert!(list.blueprints[3].no_way && list.blueprints[3].pool.is_none());
        assert_eq!(list.version, "4.10.2-live.1");
        assert!(list.blueprints.iter().all(|b| b.since.is_none()), "the patch comes from the history, not from here");
        // The limit, shareable and cooldown of the contract come from the data.
        let mission = &list.missions[0];
        assert_eq!(mission.blueprints, ["arcticstorm"]);
        assert_eq!((mission.reputation_max, mission.shareable, mission.cooldown), (Some(95250), Some(true), Some(45)));
    }

    #[test]
    fn item_values_read_like_4_12() {
        assert_eq!(class("Energy (Laser)").as_deref(), Some("Energy"));
        assert_eq!(class("Energy\u{a0}(Laser)").as_deref(), Some("Energy"));
        assert_eq!(class("Military").as_deref(), Some("Military"));
        assert_eq!(class(" (Laser)"), None);
        let item = |class: Option<&str>, grade, described_grade| Item {
            class: class.map(str::to_string),
            grade,
            described_grade,
            ..Item::default()
        };
        assert_eq!(grade(&item(Some("Civilian"), Some(1), Some(3))), Some(3), "a component takes the described grade");
        assert_eq!(grade(&item(None, Some(1), Some(3))), Some(1), "anything else keeps the record's");
        assert_eq!(grade(&item(Some("Civilian"), Some(2), None)), Some(2));
    }

    #[test]
    fn the_maker_reads_like_4_12() {
        let item = |name: Option<&str>, class_name: &str, described: Option<&str>| Item {
            manufacturer: Some(Manufacturer {
                class_name: class_name.into(),
                name: Text { key: Some("@manufacturer_Name".into()), text: name.map(str::to_string) },
                ..Manufacturer::default()
            }),
            described_manufacturer: described.map(str::to_string),
            ..Item::default()
        };
        assert_eq!(maker(&item(Some("Caldera "), "CLDA", None)).as_deref(), Some("Caldera"));
        assert_eq!(
            maker(&item(None, "LBCO", Some("Lightning Bolt Co."))).as_deref(),
            Some("LBCO"),
            "a name without text is the record name; the description names the same maker by its initials"
        );
        assert_eq!(
            maker(&item(Some("Klaus & Werner"), "KLWE", Some("Verified Offworld Laser Technologies"))).as_deref(),
            Some("Verified Offworld Laser Technologies"),
            "the description names another maker"
        );
        assert_eq!(
            maker(&item(Some("Lightning Power Ltd."), "LPLT", Some("Lighting Power Ltd."))).as_deref(),
            Some("Lightning Power Ltd."),
            "another spelling is the same maker"
        );
        assert_eq!(maker(&Item::default()), None);
        assert!((similarity(b"lightingpowerltd", b"lightningpowerltd") - 32.0 / 33.0).abs() < 1e-12);
        assert!(
            (similarity(b"greycatindustrial", b"musashiindustrialandstarflightconcern") - 22.0 / 54.0).abs() < 1e-12
        );
        assert!((similarity(b"abcd", b"bcda") - 0.75).abs() < 1e-12);
    }

    #[test]
    fn the_list_follows_4_12_where_the_data_says_more_or_less() {
        let legacy = catalog_cache::parse(
            &jsonio::loads(
                r#"{"version": "4.10.2-live.1", "bauplaene": {
                "sniper": {"n": "Sniper", "q": [
                    {"auftrag": "[TARGET] needs stomping", "typ": "Bounty Hunter", "fraktion": "Headhunters",
                     "uec": 43250, "rep": 800},
                    {"auftrag": "Target at [LOCATION]", "typ": "Bounty Hunter", "fraktion": "Headhunters",
                     "uec": 43250, "rep": 800},
                    {"auftrag": "Wanted: [TARGET]", "typ": "Mercenary", "fraktion": "Bounty Hunters Guild",
                     "uec": 113000, "ruf": 16000, "rep": 1}]}}}"#,
            )
            .unwrap(),
        );
        let wanted = |gain| Source {
            reputation_gain: Some(gain),
            mission_type: Some(text("Bounty Hunter")),
            places: Vec::new(),
            ..contract("Wanted: [TARGET]", "Bounty Hunters Guild", Some(1), None)
        };
        let mut nameless = blueprint("nameless", Vec::new(), &["P"]);
        nameless.name = text("BP_CRAFT_nameless");
        let placeholder = Text { key: Some("@LOC_PLACEHOLDER".into()), text: None };
        let haul = Source { faction: Some(placeholder), ..contract("Haul", "", Some(0), None) };
        let mut small = blueprint("Small", vec![haul], &["P"]);
        small.sources[0].contractor = Some(text("Hockrow Agency"));
        if let Some(item) = small.item.as_mut() {
            item.size = Some(0);
        }
        let game = Catalog {
            blueprints: vec![
                blueprint(
                    "Sniper",
                    vec![
                        contract("Target at [LOCATION]", "Headhunters", Some(800), None),
                        contract("[TARGET] needs stomping", "Headhunters", Some(800), None),
                        wanted(1000),
                        wanted(16000),
                    ],
                    &["P"],
                ),
                nameless,
                small,
            ],
            ..Catalog::default()
        };
        let list = from_game(&game, "4.10.197.1", Some(&legacy));
        let keys: Vec<&str> = list.blueprints.iter().map(|b| b.key.as_str()).collect();
        assert_eq!(keys, ["small", "sniper"], "a blueprint without any name text is left out");
        let small = &list.blueprints[0];
        assert_eq!(small.size, None, "size 0 shows no size");
        assert_eq!(small.ways[0].faction, "Hockrow Agency", "without a faction text the contractor stands in");
        let ways = &list.blueprints[1].ways;
        let titles: Vec<&str> = ways.iter().map(|w| w.contract.as_str()).collect();
        assert_eq!(titles, ["Wanted: [TARGET]", "[TARGET] needs stomping", "Target at [LOCATION]"]);
        assert_eq!(ways[0].reputation_gain, Some(16000), "the variant of the 4.12 way is kept");
        assert_eq!(ways[0].reward, Some(113000));
        assert_eq!(ways[0].kind, "Bounty Hunter", "the mission type of the data comes first");
        assert_eq!(ways[1].kind, "Bounty Hunter", "without one scmdb's catalog stands in");
        let listed = ways[1].place.as_ref().map(|p| p.places.clone());
        assert_eq!(listed, Some(vec!["Hurston".to_string()]), "where scmdb names no place, the data's place stands");
    }

    /// A supply with the network on that is never asked.
    struct Online;

    impl Supply for Online {
        fn current_build(&self) -> Result<String, String> {
            unreachable!("the look at the craft data asks nobody")
        }
        fn corrections(&self, _: Option<&str>) -> (Vec<Correction>, Option<String>) {
            unreachable!("the look at the craft data asks nobody")
        }
        fn catalog(&self, _: &str, _: &[Correction]) -> Result<CatalogCache, String> {
            unreachable!("the look at the craft data asks nobody")
        }
    }

    #[test]
    fn the_craft_data_lag_behind_a_new_build_only_where_scmdb_stands_in_for_the_archive() {
        let dir = std::env::temp_dir().join(format!("versekit-craftdaten-{}", versekit_core::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let cache = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        let write = |archive: Option<&Path>, marker: &str, tried: u64, version: &str| {
            let mut source = stamp(archive);
            if let Value::Object(map) = &mut source {
                map.push(("scmdb".into(), Value::str(marker)));
                map.push(("versuch".into(), Value::str(tried.to_string())));
            }
            write_cache(&cache, &source, &keyed(&["Alpha"], version), &Map::new()).unwrap();
        };
        let now = 1_800_000_000;
        assert!(craft_data_behind_file(None, &cache, "4.10.2-live.1", &Online, now), "no catalog at all");
        // Without an archive scmdb's catalog stands in: a new build at scmdb is new craft data.
        write(None, "4.10.2-live.1", now, "4.10.2-live.1");
        assert!(!craft_data_behind_file(None, &cache, "4.10.2-live.1", &Online, now));
        assert!(!craft_data_behind_file(None, &cache, "4.10.2-live.1", &Online, now + 7 * 3600), "the build counts");
        assert!(craft_data_behind_file(None, &cache, "4.11.0-live.2", &Online, now));
        // With an archive the archive names the build: scmdb's newer one does not count, a patch does.
        let archive = dir.join(ARCHIVE_NAME);
        fs::write(&archive, b"p4k").unwrap();
        assert!(craft_data_behind_file(Some(&archive), &cache, "4.10.2-live.1", &Online, now), "built without it");
        write(Some(&archive), "4.10.2-live.1", now, "4.10.2-live.1");
        assert!(!craft_data_behind_file(Some(&archive), &cache, "4.11.0-live.2", &Online, now));
        // scmdb's part missing: asked for again after the retry time, not before.
        write(Some(&archive), "", now, "4.10.2-live.1");
        assert!(!craft_data_behind_file(Some(&archive), &cache, "4.10.2-live.1", &Online, now + 3600));
        assert!(craft_data_behind_file(Some(&archive), &cache, "4.10.2-live.1", &Online, now + RETRY_SECONDS));
        write(Some(&archive), "4.10.2-live.1", now, "4.10.2-live.1");
        fs::write(&archive, b"patched p4k").unwrap();
        assert!(craft_data_behind_file(Some(&archive), &cache, "4.10.2-live.1", &Online, now), "a patch");
        let _ = fs::remove_dir_all(dir);
    }

    /// A contract scmdb does not know takes its place from the game data: the star stands in front as the system, a
    /// place the game texts leave blank (its raw key) and an empty one are left out.
    #[test]
    fn the_places_of_the_game_data_name_the_system_in_front_and_leave_blank_places_out() {
        let blank = Text { key: Some("@generic_locations_blank".into()), text: None };
        let empty = Text { key: Some("@empty_name".into()), text: Some(String::new()) };
        let source = Source {
            systems: vec![text("Nyx")],
            places: vec![text("Nyx I"), blank.clone(), text("Nyx II"), empty, text("Nyx III"), text("Nyx II")],
            ..contract("Draw Out Maulers", "InterSec Defense Solutions", Some(95250), None)
        };
        let place = places(&source).expect("a place");
        assert_eq!(place.system, "Nyx");
        assert_eq!(place.places, ["Nyx I", "Nyx II", "Nyx III"]);
        assert_eq!(place.more, 0);
        let shown = versekit_core::blueprints::place_text(&place);
        assert!(shown.ends_with(" Nyx: Nyx I, Nyx II, Nyx III"), "the system in front, not in the list: {shown}");
        // Nothing to show but a blank place: no place at all.
        let only_blank = Source { systems: Vec::new(), places: vec![blank], ..source };
        assert_eq!(places(&only_blank), None);
    }

    /// Where the game data offer a contract entry in a known system, the way takes the systems (Stanton, Pyro, Nyx)
    /// and their planets from them, at most four and the rest counted, also where scmdb knows the contract; scmdb's
    /// place only stands in where they place it nowhere.
    #[test]
    fn the_place_of_a_way_comes_from_where_the_game_data_offer_the_contract() {
        let source = contract("Haul", "Covalex", Some(0), None);
        let theirs_place = Place { system: "Stanton".into(), places: vec!["Aberdeen".into()], more: 0 };
        let old = ListBlueprint {
            ways: vec![Way {
                contract: "Haul".into(),
                faction: "Covalex".into(),
                place: Some(theirs_place.clone()),
                ..Way::default()
            }],
            ..ListBlueprint::default()
        };
        let mut offered = Offered::default();
        for (system, planets) in
            [("Nyx", &["Nyx I"][..]), ("Stanton", &["Hurston", "ArcCorp", "Crusader", "microTech"])]
        {
            offered.systems.insert(system.into());
            offered.planets.insert(system.into(), planets.iter().map(|p| (*p).to_string()).collect());
        }
        let by_entry: HashMap<String, Offered> = [("Haul".to_string(), offered)].into_iter().collect();
        let at = Catalog { offered_at: by_entry.clone(), ..Catalog::default() };
        let place = way(&source, Some(&old), &at).place.expect("a place");
        assert_eq!(place.system, "Stanton, Nyx", "Stanton before Nyx");
        assert_eq!(place.places, ["ArcCorp", "Crusader", "Hurston", "microTech"], "the planets of Stanton first");
        assert_eq!(place.more, 1, "Nyx I is counted");
        // Offered nowhere by the game data: scmdb's place, else where its location queries lead, else the places the
        // data list.
        let led_to = Catalog { offered: by_entry, ..Catalog::default() };
        assert_eq!(way(&source, Some(&old), &led_to).place, Some(theirs_place));
        assert_eq!(way(&source, None, &led_to).place.map(|p| p.system), Some("Stanton, Nyx".to_string()));
        let listed = way(&source, None, &Catalog::default()).place.expect("the listed place");
        assert_eq!(listed.places, ["Hurston"]);
    }

    /// A supply that counts how often scmdb's catalog is asked for, and holds the corrections back until the gate
    /// opens (when it has one).
    struct AskedAndHeld {
        asked: Arc<AtomicUsize>,
        gate: Mutex<Option<mpsc::Receiver<()>>>,
    }

    impl Supply for AskedAndHeld {
        fn current_build(&self) -> Result<String, String> {
            Ok("4.10.3-live.1".into())
        }
        fn corrections(&self, _: Option<&str>) -> (Vec<Correction>, Option<String>) {
            let gate = self.gate.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(gate) = gate {
                let _ = gate.recv();
            }
            (Vec::new(), None)
        }
        fn catalog(&self, build: &str, _: &[Correction]) -> Result<CatalogCache, String> {
            self.asked.fetch_add(1, Ordering::SeqCst);
            Ok(keyed(&["Alpha"], build))
        }
    }

    /// A build without an archive (scmdb's catalog alone) whose supply is `AskedAndHeld`, and the count.
    fn counted_rebuild(name: &str, gate: Option<mpsc::Receiver<()>>) -> (Rebuild, Arc<AtomicUsize>) {
        let dir = versekit_core::testdir::fresh(name);
        let root = dir.to_string_lossy().into_owned();
        let host = versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_HOME, root.as_str())],
            &root,
        );
        let paths = Paths::new(host);
        let cache = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        let asked = Arc::new(AtomicUsize::new(0));
        let supply: Arc<dyn Supply> = Arc::new(AskedAndHeld { asked: Arc::clone(&asked), gate: Mutex::new(gate) });
        (rebuild_now_archive(&paths, None, &cache, supply), asked)
    }

    /// The result of `pending`, waited for at most ten seconds.
    fn awaited(pending: &Pending) -> Option<CatalogCache> {
        for _ in 0..1000 {
            if let Progress::Done(built) = pending.poll() {
                return built;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the build did not finish");
    }

    /// A build that is told to stop within the delay before it starts never asks anything; without the sign it
    /// starts after the delay and brings its catalog.
    #[test]
    fn a_build_told_to_stop_within_the_delay_never_starts() {
        let (rebuild, asked) = counted_rebuild("abbruch-vor-dem-start", None);
        let pending = rebuild.spawn_after(std::time::Duration::from_secs(30)).expect("a thread");
        pending.cancel();
        assert_eq!(awaited(&pending), None, "no catalog");
        assert_eq!(asked.load(Ordering::SeqCst), 0, "scmdb was not asked");
        let (rebuild, asked) = counted_rebuild("kein-abbruch-vor-dem-start", None);
        let pending = rebuild.spawn_after(std::time::Duration::from_millis(50)).expect("a thread");
        assert!(awaited(&pending).is_some(), "without the sign the build runs after the delay");
        assert_eq!(asked.load(Ordering::SeqCst), 1, "and asks scmdb once");
    }

    /// A build that is told to stop while it runs ends at its next step: it asks scmdb for nothing more, gives no
    /// catalog and tells no error.
    #[test]
    fn a_running_build_told_to_stop_ends_at_its_next_step_without_an_error() {
        let (gate, hold) = mpsc::channel();
        let (rebuild, asked) = counted_rebuild("abbruch-im-lauf", Some(hold));
        // The errors a thread tells are kept for that thread alone: the build thread writes down its own.
        let told: Arc<Mutex<Vec<String>>> = Arc::default();
        let told_in = Arc::clone(&told);
        let pending = Pending::spawn(move || {
            let (built, caught) = versekit_core::errors::captured(|| rebuild.run());
            told_in.lock().unwrap_or_else(|e| e.into_inner()).extend(caught.into_iter().map(|c| c.label));
            built
        })
        .expect("a thread");
        std::thread::sleep(std::time::Duration::from_millis(200));
        pending.cancel();
        gate.send(()).unwrap();
        assert_eq!(awaited(&pending), None, "no catalog");
        assert_eq!(asked.load(Ordering::SeqCst), 0, "scmdb was not asked after the sign");
        let told = told.lock().unwrap_or_else(|e| e.into_inner()).clone();
        assert!(told.is_empty(), "a stop on purpose is no failure: {told:?}");
        let (gate, hold) = mpsc::channel();
        let (rebuild, asked) = counted_rebuild("kein-abbruch-im-lauf", Some(hold));
        let pending = rebuild.spawn().expect("a thread");
        gate.send(()).unwrap();
        assert!(awaited(&pending).is_some(), "without the sign the same build gives its catalog");
        assert_eq!(asked.load(Ordering::SeqCst), 1);
    }

    /// A supply whose catalog comes while the launcher writes the archive: asking for it changes the file.
    struct WrittenMeanwhile {
        archive: PathBuf,
    }

    impl Supply for WrittenMeanwhile {
        fn current_build(&self) -> Result<String, String> {
            Ok("4.10.3-live.1".into())
        }
        fn corrections(&self, _: Option<&str>) -> (Vec<Correction>, Option<String>) {
            (Vec::new(), None)
        }
        fn catalog(&self, build: &str, _: &[Correction]) -> Result<CatalogCache, String> {
            fs::write(&self.archive, b"the launcher writes the new files into the archive")
                .map_err(|e| e.to_string())?;
            Ok(keyed(&["Alpha"], build))
        }
    }

    /// An archive that changed while it was read gave no catalog: nothing is kept, so the next build reads it
    /// anew; once it stands still, the build counts and the file names the stand it was read at.
    #[test]
    fn a_build_of_an_archive_that_changed_while_it_was_read_does_not_count() {
        let dir = versekit_core::testdir::fresh("katalog-waehrend-patch");
        let root = dir.to_string_lossy().into_owned();
        let host = versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_HOME, root.as_str())],
            &root,
        );
        let paths = Paths::new(host);
        let channel = dir.join("LIVE");
        fs::create_dir_all(&channel).unwrap();
        let archive = channel.join(ARCHIVE_NAME);
        fs::write(&archive, b"half written").unwrap();
        let cache = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        let supply: Arc<dyn Supply> = Arc::new(WrittenMeanwhile { archive: archive.clone() });
        let built = rebuild_now_archive(&paths, Some(&archive), &cache, Arc::clone(&supply)).run();
        assert_eq!(built, None, "a mix of two stands of the archive is no catalog");
        assert!(!Path::new(&cache).exists(), "and nothing is kept as done");
        assert!(catalog_behind_file(Some(&archive), &cache), "the catalog still lags behind");
        // The archive stands still now: the build counts, for the archive as it is.
        let still: Arc<dyn Supply> = Arc::new(Offline);
        let fallback = rebuild_now_archive(&paths, Some(&archive), &cache, Arc::clone(&still)).run();
        assert_eq!(fallback, None, "offline and unreadable: nothing either");
        let stood = || -> Arc<dyn Supply> {
            struct Still;
            impl Supply for Still {
                fn current_build(&self) -> Result<String, String> {
                    Ok("4.10.3-live.1".into())
                }
                fn corrections(&self, _: Option<&str>) -> (Vec<Correction>, Option<String>) {
                    (Vec::new(), None)
                }
                fn catalog(&self, build: &str, _: &[Correction]) -> Result<CatalogCache, String> {
                    Ok(keyed(&["Alpha"], build))
                }
            }
            Arc::new(Still)
        };
        let rebuild = rebuild_now_archive(&paths, Some(&archive), &cache, stood());
        // The stamp the build was asked with is older than the archive as it is read.
        fs::write(&archive, b"the finished archive after the patch").unwrap();
        assert!(rebuild.run().is_some());
        assert!(!catalog_behind_file(Some(&archive), &cache), "the file names the stand that was read");
        let _ = fs::remove_dir_all(dir);
    }

    /// No file at scmdb for a new build is only a note while the own catalog from the archive stands; without
    /// the own catalog it is an error.
    #[test]
    fn missing_scmdb_data_is_only_a_note_while_the_own_catalog_stands() {
        let ((), caught) = versekit_core::errors::captured(|| report_scmdb_trouble(&"the file is not there", true));
        assert_eq!(caught.len(), 1);
        assert_eq!(caught[0].label, "list.scmdb");
        assert!(caught[0].note, "a note, not an error: {caught:?}");
        let ((), caught) = versekit_core::errors::captured(|| report_scmdb_trouble(&"the file is not there", false));
        assert_eq!(caught.len(), 1);
        assert!(!caught[0].note, "an error without the own catalog: {caught:?}");
    }

    /// A cache stamp of `archive` in the layout `format`, with scmdb's part brought.
    fn stamp_in(archive: Option<&Path>, format: i64) -> Value {
        let mut source = stamp(archive);
        if let Value::Object(map) = &mut source {
            for (key, value) in map.iter_mut() {
                if key == "format" {
                    *value = Value::int(format);
                }
            }
            map.push(("scmdb".into(), Value::str("4.10.2-live.1")));
            map.push(("versuch".into(), Value::str(now().to_string())));
        }
        source
    }

    /// A difference to scmdb is written as a note (kind `Hinweis`): the error log keeps it with its text, so the
    /// report shows it, but the button "Fehler melden" counts only the real error beside it.
    #[test]
    fn a_difference_to_scmdb_is_a_note_that_the_report_button_does_not_count() {
        use versekit_core::error_log::{ErrorLog, Problem};
        use versekit_core::language::{Choice, set_thread_language, t};
        set_thread_language(Choice::De);
        let dir = versekit_core::testdir::fresh("abgleich-hinweis");
        let root = dir.to_string_lossy().into_owned();
        let vars = [(versekit_core::envvars::ENV_HOME, root.as_str())];
        let host = versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &vars, &root);
        let paths: &'static Paths = Box::leak(Box::new(Paths::new(host)));
        let log: &'static ErrorLog<'static> = Box::leak(Box::new(ErrorLog::new(paths, "5.2.8")));
        // Wired like the running program; only the labels of this test, other tests may report meanwhile.
        let ours = |label: &str| ["list.crosscheck", "gamedata.crosscheck", "test.fehler"].contains(&label);
        versekit_core::errors::set_sink(move |label, message| {
            if ours(label) {
                log.record(label, Some(Problem { kind: "Fehler", message, trace: None }), "");
            }
        });
        versekit_core::errors::set_note_sink(move |label, message| {
            if ours(label) {
                log.record(label, None, message);
            }
        });
        note_difference("list.crosscheck", "s_p5_gegenprobe", "4.10.2-live.1: 10 differences; a");
        note_difference("gamedata.crosscheck", "s_p5_gegenprobe_ruf", "4.10.2-live.1: 8 differences; b");
        versekit_core::errors::record("test.fehler", &"kaputt");
        let entries = log.latest(50);
        let kind_of = |label: &str| {
            let entry = entries.iter().find(|e| e.get("stelle").and_then(Value::as_str) == Some(label));
            entry.and_then(|e| e.get("art")).and_then(Value::as_str).map(str::to_string)
        };
        assert_eq!(kind_of("list.crosscheck").as_deref(), Some("Hinweis"), "{entries:?}");
        assert_eq!(kind_of("gamedata.crosscheck").as_deref(), Some("Hinweis"), "{entries:?}");
        assert_eq!(kind_of("test.fehler").as_deref(), Some("Fehler"), "{entries:?}");
        let text = format!("{entries:?}");
        assert!(text.contains(&t("s_p5_gegenprobe")) && text.contains("10 differences"), "the report shows it: {text}");
        assert_eq!(log.unseen(), 1, "only the real error counts on the button");
        set_thread_language(Choice::Auto);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_catalog_of_an_older_layout_or_another_archive_lags_behind_the_game_data() {
        let dir =
            std::env::temp_dir().join(format!("versekit-katalog-rueckstand-{}", versekit_core::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let cache = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        let archive = dir.join(ARCHIVE_NAME);
        assert!(!catalog_behind_file(Some(&archive), &cache), "without an archive there is nothing to read anew");
        fs::write(&archive, b"p4k").unwrap();
        assert!(catalog_behind_file(Some(&archive), &cache), "no catalog yet");
        write_cache(
            &cache,
            &stamp_in(Some(&archive), CACHE_FORMAT - 1),
            &keyed(&["Alpha"], "4.10.2-live.1"),
            &Map::new(),
        )
        .unwrap();
        assert!(catalog_behind_file(Some(&archive), &cache), "the layout before the update");
        write_cache(&cache, &stamp_in(Some(&archive), CACHE_FORMAT), &keyed(&["Alpha"], "4.10.2-live.1"), &Map::new())
            .unwrap();
        assert!(catalog_behind_file(Some(&archive), &cache), "the offers of Wikelo are missing beside the catalog");
        assert!(!catalog_behind_file(None, &cache), "without an archive they are not read anew");
        let offers = dir.join(crate::wikelo::CACHE_FILE);
        fs::write(&offers, format!("{{\"format\": {}}}", crate::wikelo::FORMAT)).unwrap();
        assert!(!catalog_behind_file(Some(&archive), &cache), "built from this archive in this layout");
        fs::remove_file(&offers).unwrap();
        assert!(catalog_behind_file(Some(&archive), &cache), "the file of the offers was taken away");
        fs::write(&offers, format!("{{\"format\": {}}}", crate::wikelo::FORMAT)).unwrap();
        fs::write(&archive, b"patched p4k").unwrap();
        assert!(catalog_behind_file(Some(&archive), &cache), "a patch");
        let _ = fs::remove_dir_all(dir);
    }

    /// The build of the installed game comes from the catalog without the network, only while the catalog is current
    /// for the archive: after a patch it is not known until the catalog is built anew.
    #[test]
    fn the_installed_build_is_the_one_of_a_catalog_current_for_the_archive() {
        let dir = versekit_core::testdir::fresh("katalog-installierter-stand");
        let cache = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        let archive = dir.join(ARCHIVE_NAME);
        fs::write(&archive, b"p4k").unwrap();
        assert_eq!(installed_build_file(&archive, &cache), None, "no catalog");
        let named = keyed(&["Alpha"], "4.10.3-live.13165946");
        write_cache(&cache, &stamp_in(Some(&archive), CACHE_FORMAT - 1), &named, &Map::new()).unwrap();
        assert_eq!(installed_build_file(&archive, &cache), None, "a catalog of the layout before");
        write_cache(&cache, &stamp_in(Some(&archive), CACHE_FORMAT), &named, &Map::new()).unwrap();
        assert_eq!(installed_build_file(&archive, &cache).as_deref(), Some("4.10.3-live.13165946"));
        fs::write(&archive, b"patched p4k").unwrap();
        assert_eq!(installed_build_file(&archive, &cache), None, "after a patch");
        let _ = fs::remove_dir_all(dir);
    }

    /// The paths of a throwaway data folder on a machine that is made up (no process list asked).
    fn made_up_paths(dir: &Path) -> Paths {
        let text = dir.to_string_lossy().into_owned();
        let vars = [(versekit_core::envvars::ENV_HOME, text.as_str()), (versekit_core::paths::ENV_TEST_MACHINE, "1")];
        Paths::new(Host::new(versekit_core::pypath::Flavor::native(), &vars, &text))
    }

    /// The archive of a channel is the same file whatever the way to it is written: case and slashes (the launcher and
    /// the setting write them differently), or a channel folder that is a link to the one the catalog was built from.
    /// The catalog of the same archive stands in (the list is never empty while the build waits for the game) and
    /// counts as current once it is in the layout of today.
    #[test]
    #[cfg(windows)]
    fn a_catalog_of_the_same_archive_in_another_spelling_stands_in_and_is_current() {
        let dir = versekit_core::testdir::fresh("katalog-schreibweise");
        let paths = made_up_paths(&dir);
        let cache = paths.app_file(CACHE_FILE);
        let archive = dir.join("Spiele").join("SC").join("LIVE").join(ARCHIVE_NAME);
        fs::create_dir_all(archive.parent().unwrap()).unwrap();
        fs::write(&archive, b"p4k").unwrap();
        let named = keyed(&["Alpha"], "4.10.2-live.1");
        let text = archive.to_string_lossy().into_owned();
        let spellings = [text.to_lowercase(), text.replace('\\', "/"), text.to_uppercase().replace('\\', "/")];

        // The layout before (format 9), built from the archive as the launcher writes it.
        write_cache(&cache, &stamp_in(Some(&archive), CACHE_FORMAT - 1), &named, &Map::new()).unwrap();
        for spelling in &spellings {
            let start = start_catalog_archive(&paths, Some(Path::new(spelling)), &cache, Arc::new(Offline));
            assert_eq!(start.catalog.as_ref().map(|c| c.version.as_str()), Some("4.10.2-live.1"), "{spelling}");
            assert!(start.rebuild.is_some(), "it is built anew in the layout of today: {spelling}");
        }
        // The layout of today: current, nothing to build.
        write_cache(&cache, &stamp_in(Some(&archive), CACHE_FORMAT), &named, &Map::new()).unwrap();
        offers_beside(&cache);
        for spelling in &spellings {
            let start = start_catalog_archive(&paths, Some(Path::new(spelling)), &cache, Arc::new(Offline));
            assert!(start.catalog.is_some() && start.rebuild.is_none(), "{spelling}");
            assert!(!catalog_behind_file(Some(Path::new(spelling)), &cache), "{spelling}");
        }
        // Another archive stays another: no stand-in from a catalog of a different file.
        let other = dir.join("Spiele").join("SC").join("PTU").join(ARCHIVE_NAME);
        fs::create_dir_all(other.parent().unwrap()).unwrap();
        fs::write(&other, b"another p4k").unwrap();
        write_cache(&cache, &stamp_in(Some(&archive), CACHE_FORMAT - 1), &named, &Map::new()).unwrap();
        assert!(start_catalog_archive(&paths, Some(&other), &cache, Arc::new(Offline)).catalog.is_none());
        let _ = fs::remove_dir_all(dir);
    }

    /// The same for a channel folder that is a junction to the folder of another channel (HOTFIX to LIVE).
    #[test]
    fn a_catalog_built_through_the_link_of_a_channel_folder_stands_in_for_the_real_one() {
        let dir = versekit_core::testdir::fresh("katalog-verknuepft");
        let paths = made_up_paths(&dir);
        let cache = paths.app_file(CACHE_FILE);
        let live = dir.join("StarCitizen").join("LIVE");
        fs::create_dir_all(&live).unwrap();
        fs::write(live.join(ARCHIVE_NAME), b"p4k").unwrap();
        let hotfix = dir.join("StarCitizen").join("HOTFIX");
        versekit_core::testdir::link_folder(&hotfix, &live);
        let named = keyed(&["Alpha"], "4.10.2-live.1");
        let (real, linked) = (live.join(ARCHIVE_NAME), hotfix.join(ARCHIVE_NAME));
        for (built_from, asked_with) in [(&real, &linked), (&linked, &real)] {
            write_cache(&cache, &stamp_in(Some(built_from), CACHE_FORMAT - 1), &named, &Map::new()).unwrap();
            let start = start_catalog_archive(&paths, Some(asked_with), &cache, Arc::new(Offline));
            assert!(start.catalog.is_some(), "the list is not empty: {built_from:?} asked with {asked_with:?}");
            write_cache(&cache, &stamp_in(Some(built_from), CACHE_FORMAT), &named, &Map::new()).unwrap();
            offers_beside(&cache);
            let start = start_catalog_archive(&paths, Some(asked_with), &cache, Arc::new(Offline));
            assert!(
                start.catalog.is_some() && start.rebuild.is_none(),
                "current: {built_from:?} asked with {asked_with:?}"
            );
        }
        // A patch of the file is seen through the link all the same.
        write_cache(&cache, &stamp_in(Some(&real), CACHE_FORMAT), &named, &Map::new()).unwrap();
        fs::write(live.join(ARCHIVE_NAME), b"patched p4k").unwrap();
        assert!(catalog_behind_file(Some(&linked), &cache));
        let _ = fs::remove_dir_all(dir);
    }

    /// An older layout of the catalog with the same archive still stands in: the guard of the change above.
    #[test]
    fn the_catalog_of_an_older_layout_stands_in_for_the_same_archive() {
        let dir = versekit_core::testdir::fresh("katalog-aelter");
        let paths = made_up_paths(&dir);
        let cache = paths.app_file(CACHE_FILE);
        let archive = dir.join(ARCHIVE_NAME);
        fs::write(&archive, b"p4k").unwrap();
        write_cache(
            &cache,
            &stamp_in(Some(&archive), CACHE_FORMAT - 2),
            &keyed(&["Alpha"], "4.10.2-live.1"),
            &Map::new(),
        )
        .unwrap();
        let start = start_catalog_archive(&paths, Some(&archive), &cache, Arc::new(Offline));
        assert_eq!(start.catalog.map(|c| c.blueprints.len()), Some(1));
        assert!(start.rebuild.is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_build_that_waited_for_another_one_takes_the_catalog_that_one_wrote() {
        let dir = std::env::temp_dir().join(format!("versekit-katalog-sperre-{}", versekit_core::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let text = dir.to_string_lossy().into_owned();
        let vars = [(versekit_core::envvars::ENV_HOME, text.as_str()), (versekit_core::paths::ENV_TEST_MACHINE, "1")];
        let paths = Paths::new(Host::new(versekit_core::pypath::Flavor::native(), &vars, &text));
        let cache = paths.app_file(CACHE_FILE);
        let archive = dir.join(ARCHIVE_NAME);
        fs::write(&archive, b"p4k").unwrap();
        write_cache(
            &cache,
            &stamp_in(Some(&archive), CACHE_FORMAT - 1),
            &keyed(&["Alpha"], "4.10.2-live.1"),
            &Map::new(),
        )
        .unwrap();
        let start = start_catalog_archive(&paths, Some(&archive), &cache, Arc::new(Offline));
        let rebuild = start.rebuild.expect("the layout before the update is built anew");
        // The other build (the background, or the other process) holds the lock and writes the catalog meanwhile.
        let other = build_lock(&cache).expect("the lock");
        let (written, done) = mpsc::channel();
        let writer = {
            let (cache, archive) = (cache.clone(), archive.clone());
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(300));
                let fresh = keyed(&["Alpha", "Beta"], "4.10.2-live.2");
                write_cache(&cache, &stamp_in(Some(&archive), CACHE_FORMAT), &fresh, &Map::new()).unwrap();
                offers_beside(&cache);
                drop(other);
                let _ = written.send(());
            })
        };
        let taken = rebuild.run().expect("the catalog of the other build");
        done.recv().unwrap();
        writer.join().unwrap();
        assert_eq!(taken.version, "4.10.2-live.2", "waited for the other build and took its catalog");
        assert_eq!(taken.blueprints.len(), 2);
        assert!(!catalog_behind_file(Some(&archive), &cache));
        let _ = fs::remove_dir_all(dir);
    }

    /// The sync of the Basetool matches names under the lock of the saves, which the window takes too. Without a
    /// catalog while the game runs it gets none at once, never a build that waits for the game; a catalog that
    /// stands in is taken as before.
    #[test]
    fn a_caller_under_a_lock_gets_no_catalog_while_the_game_runs_and_never_waits() {
        let dir = std::env::temp_dir().join(format!("versekit-katalog-jetzt-{}", versekit_core::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        let game = dir.join("LIVE");
        fs::create_dir_all(&game).unwrap();
        fs::write(game.join("Game.log"), "running\n").unwrap();
        let archive = game.join(ARCHIVE_NAME);
        fs::write(&archive, b"p4k").unwrap();
        let (text, folder) = (dir.to_string_lossy().into_owned(), game.to_string_lossy().into_owned());
        let vars = [
            (versekit_core::envvars::ENV_HOME, text.as_str()),
            (versekit_core::paths::ENV_INSTALL_DIR, folder.as_str()),
            (versekit_core::game_start::ENV_NO_PROCESS, "1"),
        ];
        let paths = Paths::new(Host::new(versekit_core::pypath::Flavor::native(), &vars, &text));
        let start = std::time::Instant::now();
        assert!(list_catalog_now(&paths).is_none(), "no catalog, the game runs: none");
        assert!(start.elapsed() < std::time::Duration::from_secs(2), "it waited");
        assert!(!versekit_core::archive_lock::waiting_for("catalog"), "no reading waits");
        let cache = paths.app_file(CACHE_FILE);
        let lock = Path::new(&cache).parent().unwrap().join(BUILD_LOCK_FILE);
        assert!(!lock.exists(), "a build was started while the game runs");
        // A catalog of the same archive stands in: taken at once.
        write_cache(&cache, &stamp_in(Some(&archive), CACHE_FORMAT), &keyed(&["Alpha"], "4.10.2-live.1"), &Map::new())
            .unwrap();
        offers_beside(&cache);
        assert_eq!(list_catalog_now(&paths).map(|c| c.blueprints.len()), Some(1));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_caller_that_needs_the_catalog_now_takes_the_old_one_while_another_build_runs() {
        let dir = std::env::temp_dir().join(format!("versekit-katalog-frei-{}", versekit_core::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let text = dir.to_string_lossy().into_owned();
        let vars = [(versekit_core::envvars::ENV_HOME, text.as_str()), (versekit_core::paths::ENV_TEST_MACHINE, "1")];
        let paths = Paths::new(Host::new(versekit_core::pypath::Flavor::native(), &vars, &text));
        let cache = paths.app_file(CACHE_FILE);
        let archive = dir.join(ARCHIVE_NAME);
        fs::write(&archive, b"p4k").unwrap();
        write_cache(
            &cache,
            &stamp_in(Some(&archive), CACHE_FORMAT - 1),
            &keyed(&["Alpha"], "4.10.2-live.1"),
            &Map::new(),
        )
        .unwrap();
        // Another build holds the lock for as long as it likes (the background, waiting for the game to end).
        let other = build_lock(&cache).expect("the lock");
        let started = std::time::Instant::now();
        let catalog = list_catalog_archive(&paths, Some(&archive), &cache, Arc::new(Offline));
        assert!(started.elapsed() < std::time::Duration::from_secs(2), "did not wait: {:?}", started.elapsed());
        let catalog = catalog.expect("the old catalog stands in");
        assert_eq!(catalog.version, "4.10.2-live.1");
        assert_eq!(catalog.blueprints.len(), 1);
        drop(other);
        let _ = fs::remove_dir_all(dir);
    }

    /// A supply that counts how often a catalog is asked of it: every build of the catalog asks once.
    #[derive(Default)]
    struct Counting {
        asked: std::sync::atomic::AtomicUsize,
    }

    impl Counting {
        fn builds(&self) -> usize {
            self.asked.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    impl Supply for Counting {
        fn current_build(&self) -> Result<String, String> {
            Ok("4.10.3-live.1".into())
        }
        fn corrections(&self, _: Option<&str>) -> (Vec<Correction>, Option<String>) {
            (Vec::new(), None)
        }
        fn catalog(&self, build: &str, _: &[Correction]) -> Result<CatalogCache, String> {
            self.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(keyed(&["Alpha"], build))
        }
    }

    /// A cache file that cannot be written at all (a read-only folder, a full disk): the build that could not keep
    /// its catalog is not run again at every page, every refresh and every ask of the overlay. The catalog stays in
    /// memory for the run, and the failure is reported once; only a build the player asks for ("Jetzt neu holen")
    /// runs anew.
    #[test]
    fn a_catalog_that_cannot_be_written_is_built_once_per_run_and_not_at_every_ask() {
        let dir = versekit_core::testdir::fresh("katalog-nicht-schreibbar");
        let root = dir.to_string_lossy().into_owned();
        let host = Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_HOME, root.as_str())],
            &root,
        );
        let paths = Paths::new(host);
        // A file where the folder of the cache should be: nothing can be written below it.
        let blocker = dir.join("gesperrt");
        fs::write(&blocker, b"no folder").unwrap();
        let cache = blocker.join(CACHE_FILE).to_string_lossy().into_owned();
        let counting = Arc::new(Counting::default());
        let supply: Arc<dyn Supply> = Arc::clone(&counting) as Arc<dyn Supply>;
        let first = start_catalog_archive(&paths, None, &cache, Arc::clone(&supply));
        assert!(first.catalog.is_none() && first.rebuild.is_some(), "nothing is kept yet");
        let built = first.rebuild.unwrap().run().expect("the catalog of the supply");
        assert_eq!(counting.builds(), 1);
        assert!(fs::metadata(&cache).is_err(), "and it could not be written");
        // Every other page, the refresh of the background and the overlay ask again: nothing is built anew.
        for _ in 0..3 {
            let again = start_catalog_archive(&paths, None, &cache, Arc::clone(&supply));
            assert!(again.rebuild.is_none(), "the catalog of this run is held in memory");
            assert_eq!(again.catalog.map(|catalog| catalog.version), Some(built.version.clone()));
            let waited = list_catalog_archive(&paths, None, &cache, Arc::clone(&supply));
            assert_eq!(waited.map(|catalog| catalog.version), Some(built.version.clone()));
        }
        assert_eq!(counting.builds(), 1, "the supply was asked once, not at every ask");
        // Another cache file is no business of it.
        let other = dir.join("woanders.json").to_string_lossy().into_owned();
        assert!(start_catalog_archive(&paths, None, &other, Arc::clone(&supply)).rebuild.is_some());
        // The button "Jetzt neu holen" builds whatever is held.
        let forced = rebuild_now_archive(&paths, None, &cache, supply).run();
        assert!(forced.is_some());
        assert_eq!(counting.builds(), 2, "a build asked for runs");
        let _ = fs::remove_dir_all(dir);
    }

    /// After an update that changed the layout a build is due, and a build reads the archive, which waits as long as
    /// the game runs. The overlay at its start takes the last catalog at once and builds nothing; only without any
    /// catalog it builds.
    #[test]
    fn at_once_the_last_catalog_stands_in_and_nothing_is_built() {
        let dir = versekit_core::testdir::fresh("katalog-sofort");
        let root = dir.to_string_lossy().into_owned();
        let host = Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_HOME, root.as_str())],
            &root,
        );
        let paths = Paths::new(host);
        let cache = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        let counting = Arc::new(Counting::default());
        let supply: Arc<dyn Supply> = Arc::clone(&counting) as Arc<dyn Supply>;
        write_cache(
            &cache,
            &stamp_in(None, CACHE_FORMAT - 1),
            &keyed(&["Alpha", "Beta"], "4.10.2-live.1"),
            &Map::new(),
        )
        .unwrap();
        assert!(start_catalog_archive(&paths, None, &cache, Arc::clone(&supply)).rebuild.is_some(), "a build is due");
        let now = list_catalog_at_once(&paths, None, &cache, Arc::clone(&supply)).expect("the last catalog");
        assert_eq!((now.version.as_str(), now.blueprints.len()), ("4.10.2-live.1", 2));
        assert_eq!(counting.builds(), 0, "nothing was built: the build would wait for the end of the game");
        // Without any catalog the build runs, as before.
        let empty = dir.join("leer.json").to_string_lossy().into_owned();
        assert!(list_catalog_at_once(&paths, None, &empty, supply).is_some());
        assert_eq!(counting.builds(), 1);
        let _ = fs::remove_dir_all(dir);
    }

    /// The failure of a cache that cannot be written is reported the first time only.
    #[test]
    fn the_failure_to_write_the_catalog_is_reported_once_per_cache_file() {
        let (stamp, catalog) = (Value::Null, keyed(&["Alpha"], "4.10.3-live.1"));
        let file = format!("nicht-schreibbar-{}", versekit_core::testdir::run_tag());
        assert!(remember_unwritten(&file, &stamp, &catalog), "the first time it is told");
        assert!(!remember_unwritten(&file, &stamp, &catalog), "never again");
        assert!(remember_unwritten(&format!("{file}-2"), &stamp, &catalog), "another file has its own");
    }

    /// The file of the offers of Wikelo a build writes beside the catalog, empty.
    fn offers_beside(cache: &str) {
        let file = Path::new(cache).with_file_name(crate::wikelo::CACHE_FILE);
        fs::write(file, format!("{{\"format\": {}}}", crate::wikelo::FORMAT)).unwrap();
    }

    fn keyed(names: &[&str], version: &str) -> CatalogCache {
        let blueprints = names
            .iter()
            .map(|name| ListBlueprint {
                key: name_key(name),
                name: (*name).to_string(),
                no_way: name.starts_with("Lost"),
                ..ListBlueprint::default()
            })
            .collect();
        CatalogCache { version: version.into(), blueprints, ..CatalogCache::default() }
    }

    #[test]
    fn the_patch_of_a_blueprint_is_remembered_from_the_second_build_on() {
        let dir = std::env::temp_dir().join(format!("versekit-since-{}", versekit_core::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let text = dir.to_string_lossy().into_owned();
        let paths = Paths::new(Host::new(versekit_core::pypath::Flavor::native(), &[("VERSEKIT_HOME", &text)], &text));
        let cache = paths.app_file(CACHE_FILE);

        // The first build ever has nothing to compare with: nothing is new.
        let mut first = keyed(&["Alpha", "Beta"], "4.12.0-live.1");
        stamp_since(&paths, &mut first, &cache, true);
        assert!(first.blueprints.iter().all(|b| b.since.is_none()));
        assert_eq!(patch_history::seen(&paths).len(), 2);

        // A build without the network reads the history but does not feed it.
        let mut quiet = keyed(&["Alpha", "Beta", "Omega"], "4.12.1-live.1");
        stamp_since(&paths, &mut quiet, &cache, false);
        assert_eq!(patch_history::seen(&paths).len(), 2);
        assert!(!Path::new(&paths.app_file(patch_history::FILE)).exists());

        // The next build names what came with its patch, but not what has no way yet.
        let mut second = keyed(&["Alpha", "Beta", "Gamma", "Lost Delta"], "4.12.1-live.2");
        stamp_since(&paths, &mut second, &cache, true);
        let since: Vec<Option<&str>> = second.blueprints.iter().map(|b| b.since.as_deref()).collect();
        assert_eq!(since, [None, None, Some("4.12.1-live.2"), None]);
        assert_eq!(patch_history::seen(&paths).len(), 3, "what has no way is not kept as seen");

        // A third build with the same blueprints brings nothing new and keeps the stamp.
        let mut third = keyed(&["Alpha", "Beta", "Gamma", "Lost Delta"], "4.12.1-live.3");
        stamp_since(&paths, &mut third, &cache, true);
        assert_eq!(third.blueprints[2].since.as_deref(), Some("4.12.1-live.2"));

        // A blueprint that had no way and gets one with a patch counts as new then.
        let mut fourth = keyed(&["Alpha", "Beta", "Gamma", "Delta"], "4.12.2-live.4");
        stamp_since(&paths, &mut fourth, &cache, true);
        assert_eq!(fourth.blueprints[3].since.as_deref(), Some("4.12.2-live.4"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn contracts_with_one_text_are_one_mission_with_the_easiest_variants_values() {
        let mut easy = contract("Hunt", "F", Some(0), Some(10));
        let mut hard = contract("Hunt", "F", Some(5000), Some(99));
        for (source, id) in [(&mut easy, "Easy"), (&mut hard, "Hard")] {
            source.mission = Text { key: Some("@Hunt_Title".into()), text: Some("Hunt".into()) };
            source.id = id.into();
        }
        (easy.max_reputation, easy.cooldown) = (Some(2200), Some(30));
        (hard.max_reputation, hard.cooldown) = (Some(95250), Some(0));
        let game = Catalog { blueprints: vec![blueprint("One", vec![hard, easy], &["P"])], ..Catalog::default() };
        let missions = missions(&game, None);
        assert_eq!(missions.len(), 1);
        assert_eq!(missions[0].blueprints, ["one"]);
        assert_eq!((missions[0].reputation_max, missions[0].cooldown), (Some(2200), Some(30)), "the lowest reputation");
    }

    #[test]
    fn variants_of_one_title_keep_every_description_they_show() {
        let mut one = contract("Hunt", "F", Some(0), None);
        let mut all = contract("Hunt", "F", Some(5000), None);
        for (source, id, description) in [(&mut one, "One", "Hunt_desc"), (&mut all, "All", "@Hunt_boss_desc")] {
            source.mission = Text { key: Some("@Hunt_Title".into()), text: Some("Hunt".into()) };
            source.id = id.into();
            source.description_key = Some(description.trim_start_matches('@').into());
        }
        let game = Catalog { blueprints: vec![blueprint("One", vec![one, all], &["P"])], ..Catalog::default() };
        let found = missions(&game, None);
        let get = |name: &str| found[0].extra.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone());
        assert_eq!(get("text_key"), Some(Value::str("Hunt_desc")));
        assert_eq!(get("texte"), Some(Value::Array(vec![Value::str("Hunt_boss_desc")])));
    }

    #[test]
    fn every_contract_keeps_its_own_blueprints_in_the_catalog_file() {
        let entry = |key: &str, blueprints: &[&str]| ContractEntry {
            key: key.into(),
            titles: vec!["hunt_title".into()],
            blueprints: blueprints.iter().map(|b| (*b).to_string()).collect(),
            systems: Vec::new(),
            standing: None,
            gains: Vec::new(),
        };
        let (mut one, mut two) = (blueprint("One", Vec::new(), &["P"]), blueprint("Two", Vec::new(), &["P"]));
        (one.guid, two.guid) = ("1".into(), "2".into());
        let entries = vec![entry("aaaa|", &["1"]), entry("bbbb|", &[]), entry("bbbb|sub", &["2"]), entry("cccc|", &[])];
        let game = Catalog { blueprints: vec![one, two], entries, ..Catalog::default() };
        let dir = std::env::temp_dir().join(format!("versekit-contracts-{}", versekit_core::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let cache = dir.join(CACHE_FILE).to_string_lossy().into_owned();
        let none = Map::new();
        let lists = contract_lists(&game);
        write_cache_with(&cache, &stamp(None), &CatalogCache::default(), &none, &none, &none, &lists).unwrap();
        let read = versekit_core::mission_log::definitions_of(&jsonio::read_json(&cache).unwrap());
        assert_eq!(read.len(), 2, "a contract without blueprints is left out: {read:?}");
        assert_eq!(read["aaaa"], ["One"]);
        assert_eq!(read["bbbb"], ["Two"]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_levels_and_the_blueprints_per_system_come_from_the_contract_entries() {
        let mut hunt = contract("Hunt", "F", Some(0), None);
        hunt.mission = Text { key: Some("@Hunt_Title".into()), text: Some("Hunt".into()) };
        let mut one = blueprint("One", vec![hunt.clone()], &["P"]);
        let mut two = blueprint("Two", vec![hunt], &["P"]);
        (one.guid, two.guid) = ("1".into(), "2".into());
        let entry = |key: &str, blueprint: Option<&str>, system: &str| ContractEntry {
            key: key.into(),
            titles: vec!["hunt_title".into()],
            blueprints: blueprint.map(str::to_string).into_iter().collect(),
            systems: vec![system.into()],
            standing: None,
            gains: Vec::new(),
        };
        let ranked = |key: &str, gain: i64| ContractEntry {
            standing: Some("rank0".into()),
            gains: vec![Some(gain)],
            ..entry(key, None, "Pyro")
        };
        let unplaced = |key: &str, gain: i64| ContractEntry { systems: Vec::new(), ..ranked(key, gain) };
        // Two contracts give blueprints, one of them in two entries; two without a standing give none. Two regions of
        // one standing and reputation are one level without blueprints, a harder one of that standing is another. A
        // contract placed nowhere joins the level of its standing and reputation, and is one of its own where there
        // is none.
        let entries = vec![
            ranked("e|", 100),
            ranked("f|", 100),
            ranked("g|", 250),
            unplaced("h|", 100),
            unplaced("k|", 999),
            entry("a|", Some("1"), "Stanton"),
            entry("a|sub", Some("1"), "Stanton"),
            entry("b|", Some("2"), "Pyro"),
            entry("c|", None, "Stanton"),
            entry("c|sub", None, "Stanton"),
            entry("d|", None, "Pyro"),
        ];
        let game = Catalog { blueprints: vec![one, two], entries, ..Catalog::default() };
        let found = missions(&game, None);
        let get = |name: &str| found[0].extra.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone());
        let list = |name: &str| Value::Array(vec![Value::str(name)]);
        assert_eq!(
            get("je_system"),
            Some(Value::Object(vec![("Stanton".into(), list("One")), ("Pyro".into(), list("Two"))]))
        );
        assert_eq!((get("leer"), get("stufen")), (Some(Value::int(5)), Some(Value::int(7))));
        // Where scmdb knows the contract too, the game data lead.
        let theirs = CatalogCache {
            missions: vec![Mission {
                key: "hunt_title".into(),
                extra: vec![("leer".into(), Value::int(1)), ("stufen".into(), Value::int(9))],
                ..Mission::default()
            }],
            ..CatalogCache::default()
        };
        let with = missions(&game, Some(&theirs));
        let got = |name: &str| with[0].extra.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone());
        assert_eq!((got("leer"), got("stufen")), (Some(Value::int(5)), Some(Value::int(7))));
        assert_eq!(got("je_system"), get("je_system"));
        // A title the game data do not list keeps scmdb's.
        let unlisted = Catalog { entries: Vec::new(), ..game.clone() };
        let with = missions(&unlisted, Some(&theirs));
        let got = |name: &str| with[0].extra.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone());
        assert_eq!((got("leer"), got("stufen")), (Some(Value::int(1)), Some(Value::int(9))));
    }

    #[test]
    fn the_details_scmdb_knows_of_a_contract_text_are_attached_by_its_key() {
        let mut hunt = contract("Hunt", "F", Some(0), Some(10));
        hunt.mission = Text { key: Some("@Hunt_Title".into()), text: Some("Hunt".into()) };
        hunt.description_key = Some("Hunt_Desc".into());
        let mut lone = contract("Lone", "F", Some(0), Some(10));
        lone.mission = Text { key: Some("Lone_Title".into()), text: Some("Lone".into()) };
        // The data name the title's key as the description of this one: no description then.
        lone.description_key = Some("lone_title".into());
        let game = Catalog { blueprints: vec![blueprint("One", vec![hunt, lone], &["P"])], ..Catalog::default() };
        // scmdb keeps the key in another case and the details as 4.12 does.
        let details: Map = vec![
            ("sicher".into(), Value::Bool(true)),
            ("ruf".into(), Value::int(150)),
            ("titel_key".into(), Value::str("hunt_TITLE")),
            ("text_key".into(), Value::str("hunt_DESC_scmdb")),
        ];
        let theirs = CatalogCache {
            missions: vec![
                Mission { key: "hunt_TITLE".into(), extra: details.clone(), ..Mission::default() },
                Mission {
                    key: "other".into(),
                    extra: vec![("sicher".into(), Value::Bool(false))],
                    ..Mission::default()
                },
            ],
            ..CatalogCache::default()
        };
        let found = missions(&game, Some(&theirs));
        let extra = |key: &str| found.iter().find(|m| m.key == key).map(|m| m.extra.clone());
        // What the data state leads (`sicher`, the ranks); what they do not state stays as scmdb has it (`ruf`, the
        // text keys).
        let merged: Map = vec![
            ("sicher".into(), Value::Bool(false)),
            ("chance".into(), Value::int(0)),
            ("rep".into(), Value::int(0)),
            ("rang".into(), Value::str("Rank")),
            ("uec".into(), Value::int(10)),
            ("ruf".into(), Value::int(150)),
            ("rep_eindeutig".into(), Value::Bool(true)),
            ("titel_key".into(), Value::str("hunt_TITLE")),
            ("text_key".into(), Value::str("hunt_DESC_scmdb")),
        ];
        assert_eq!(extra("Hunt_Title"), Some(merged));
        // No scmdb contract of that text: the game data name the title, the description where they have one, and the
        // rank of the easiest variant (`contract` needs `Rank` at 0).
        // In the order of the catalog file: the ranks before the text keys.
        let ranked = |keys: Map| {
            let mut all: Map = vec![
                ("sicher".into(), Value::Bool(false)),
                ("chance".into(), Value::int(0)),
                ("rep".into(), Value::int(0)),
                ("rang".into(), Value::str("Rank")),
                ("uec".into(), Value::int(10)),
                ("rep_eindeutig".into(), Value::Bool(true)),
            ];
            all.extend(keys);
            Some(all)
        };
        assert_eq!(extra("Lone_Title"), ranked(vec![("titel_key".into(), Value::str("Lone_Title"))]));
        // Without scmdb the game data name the text keys the notes go into and the ranks.
        let alone = missions(&game, None);
        let keys = |key: &str| alone.iter().find(|m| m.key == key).map(|m| m.extra.clone());
        assert_eq!(
            keys("Hunt_Title"),
            ranked(vec![("titel_key".into(), Value::str("Hunt_Title")), ("text_key".into(), Value::str("Hunt_Desc"))])
        );
        assert_eq!(keys("Lone_Title"), ranked(vec![("titel_key".into(), Value::str("Lone_Title"))]));
        // A contract only scmdb knows is kept as scmdb has it, once.
        assert_eq!(found.iter().filter(|m| m.key == "other").count(), 1);
        assert_eq!(extra("other"), Some(vec![("sicher".into(), Value::Bool(false))]));
        assert_eq!(found.iter().filter(|m| m.key.eq_ignore_ascii_case("hunt_title")).count(), 1);
    }

    /// A contract whose title the game takes from its contractor gives the notes to the title it shows, each
    /// contractor's title with its own blueprints, and the description it shows where that is taken from the
    /// contractor too; the title it names keeps every blueprint. Without scmdb, as 13 titles lacked them before.
    #[test]
    fn a_title_the_contractor_gives_is_a_mission_of_its_own() {
        let recover = |id: &str, title: &str, description: Option<&str>| {
            let mut source = contract("Recover", "F", Some(0), None);
            source.id = id.into();
            source.mission = Text { key: Some("@recovery_title".into()), text: None };
            source.description_key = Some("recovery_desc".into());
            source.shown = crate::ShownKeys {
                title: vec![title.into()],
                description: description.into_iter().map(String::from).collect(),
            };
            source
        };
        let bitzeros = recover("BitZeros_Recover", "@BitZeros_RecoverItem_Generic_Title_001", None);
        let saints = recover(
            "DeadSaints_Recover",
            "@DeadSaints_RecoverItem_Generic_Title_001",
            Some("@deadsaints_recoveritem_Generic_Desc_001"),
        );
        let game = Catalog {
            blueprints: vec![
                blueprint("Alpha", vec![bitzeros.clone()], &["P"]),
                blueprint("Beta", vec![saints.clone()], &["P"]),
                blueprint("Gamma", vec![bitzeros, saints], &["P"]),
            ],
            ..Catalog::default()
        };
        let found = missions(&game, None);
        let of = |key: &str| found.iter().find(|m| m.key == key).unwrap_or_else(|| panic!("{key}: {found:?}"));
        assert_eq!(of("recovery_title").blueprints, ["alpha", "beta", "gamma"], "the named title keeps them all");
        let bitzeros = of("BitZeros_RecoverItem_Generic_Title_001");
        assert_eq!(bitzeros.blueprints, ["alpha", "gamma"]);
        // The ranks of `contract` (`Rank` at 0) before the text keys, as the catalog file keeps them.
        let ranks = || -> Map {
            vec![
                ("sicher".into(), Value::Bool(false)),
                ("chance".into(), Value::int(0)),
                ("rep".into(), Value::int(0)),
                ("rang".into(), Value::str("Rank")),
                ("rep_eindeutig".into(), Value::Bool(true)),
            ]
        };
        let mut wanted = ranks();
        wanted.push(("titel_key".into(), Value::str("BitZeros_RecoverItem_Generic_Title_001")));
        assert_eq!(bitzeros.extra, wanted);
        let saints = of("DeadSaints_RecoverItem_Generic_Title_001");
        assert_eq!(saints.blueprints, ["beta", "gamma"]);
        let mut wanted = ranks();
        wanted.extend([
            ("titel_key".into(), Value::str("DeadSaints_RecoverItem_Generic_Title_001")),
            ("text_key".into(), Value::str("deadsaints_recoveritem_Generic_Desc_001")),
        ]);
        assert_eq!(
            saints.extra, wanted,
            "the description it shows, not the one it names (that one has the notes of the named title)"
        );
        // The named title says which titles the game shows in its place; a shown title says none.
        let named = of("recovery_title");
        let shown = named.extra.iter().find(|(k, _)| k == catalog_cache::SHOWN_TITLES).map(|(_, v)| v.clone());
        let expected = ["BitZeros_RecoverItem_Generic_Title_001", "DeadSaints_RecoverItem_Generic_Title_001"];
        assert_eq!(shown, Some(Value::Array(expected.iter().map(|k| Value::str(*k)).collect())));
        assert!(!bitzeros.extra.iter().any(|(k, _)| k == catalog_cache::SHOWN_TITLES));
        assert_eq!(found.len(), 3);
        // The game data win over scmdb's entry of the shown title.
        let theirs = CatalogCache {
            missions: vec![Mission {
                key: "BitZeros_RecoverItem_Generic_Title_001".into(),
                blueprints: vec!["old".into()],
                ..Mission::default()
            }],
            ..CatalogCache::default()
        };
        let with = missions(&game, Some(&theirs));
        assert_eq!(with.len(), 3);
        assert_eq!(with[0].blueprints, ["alpha", "gamma"], "scmdb's order, the game data's blueprints");
    }

    /// Without scmdb the ranks come from the game data as scmdb's file gives them: the easiest variant's rank, per
    /// blueprint the rank it needs where the variants need different reputation; one reputation for all variants
    /// can stand in the title.
    #[test]
    fn without_scmdb_the_ranks_come_from_the_variants() {
        let tier = |id: &str, rank: &str, rep: i64| {
            let mut source = contract(id, "F", Some(rep), Some(rep * 10));
            source.mission = Text { key: Some("@Hunt_Title".into()), text: Some("Hunt".into()) };
            source.rank = Some(text(rank));
            source.chance = Some(if rep < 1000 { 0.25 } else { 1.0 });
            source.reputation_gain = Some(rep / 100);
            source
        };
        let game = Catalog {
            blueprints: vec![
                blueprint(
                    "Easy Gun",
                    vec![tier("Easy", "Jr. Contractor", 800), tier("Hard", "Sr. Contractor", 5000)],
                    &["P"],
                ),
                blueprint("Hard Gun", vec![tier("Hard", "Sr. Contractor", 5000)], &["P"]),
            ],
            ..Catalog::default()
        };
        let found = missions(&game, None);
        let get = |name: &str| found[0].extra.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone());
        assert_eq!((get("rep"), get("rang")), (Some(Value::int(800)), Some(Value::str("Jr. Contractor"))));
        let at = |rank: &str, rep: i64| {
            Value::Object(vec![("rang".into(), Value::str(rank)), ("rep".into(), Value::int(rep))])
        };
        assert_eq!(
            get("ab"),
            Some(Value::Object(vec![
                ("Easy Gun".into(), at("Jr. Contractor", 800)),
                ("Hard Gun".into(), at("Sr. Contractor", 5000)),
            ]))
        );
        assert_eq!(get("rep_eindeutig"), None, "the variants need different reputation");
        // Sure, as one reward has the chance 1; the best chance; payout and gain of the easiest variant.
        assert_eq!((get("sicher"), get("chance")), (Some(Value::Bool(true)), Some(Value::Float(1.0))));
        assert_eq!((get("uec"), get("ruf")), (Some(Value::int(8000)), Some(Value::int(8))));
    }

    /// A contract whose blueprints come only at another result than its completion is not sure (`unsicher` with
    /// those results); one variant that gives them on completion makes the whole contract sure.
    #[test]
    fn a_contract_that_gives_blueprints_only_at_another_result_is_not_sure() {
        let titled = |id: &str, key: &str, at: &[&str]| {
            let mut source = contract(id, "F", Some(0), None);
            source.mission = Text { key: Some(format!("@{key}")), text: Some(key.into()) };
            source.uncertain = at.iter().map(|a| a.to_string()).collect();
            source
        };
        let game = Catalog {
            blueprints: vec![
                blueprint("Wolf", vec![titled("Unsure", "Unsure_Title", &["InProgress"])], &["P"]),
                blueprint(
                    "Clipper",
                    vec![titled("Mixed_A", "Mixed_Title", &["Failed"]), titled("Mixed_B", "Mixed_Title", &[])],
                    &["P"],
                ),
                blueprint(
                    "Probe",
                    vec![titled("Two_A", "Two_Title", &["Failed"]), titled("Two_B", "Two_Title", &["Abandoned"])],
                    &["P"],
                ),
            ],
            ..Catalog::default()
        };
        let found = missions(&game, None);
        let unsure = |key: &str| {
            found.iter().find(|m| m.key == key).and_then(|m| m.extra.iter().find(|(k, _)| k == UNCERTAIN).cloned())
        };
        assert_eq!(unsure("Unsure_Title"), Some((UNCERTAIN.into(), Value::Array(vec![Value::str("InProgress")]))));
        assert_eq!(unsure("Mixed_Title"), None, "one variant gives them on completion");
        assert_eq!(
            unsure("Two_Title"),
            Some((UNCERTAIN.into(), Value::Array(vec![Value::str("Abandoned"), Value::str("Failed")])))
        );
    }

    /// The regions of the game data come first; scmdb's add to them and fill in the titles the game data do not
    /// place; without scmdb the game data stand alone.
    #[test]
    fn the_regions_of_the_game_data_come_first() {
        let own: Map =
            vec![("a_title".into(), Value::str("Stanton (Hurston)")), ("c_title".into(), Value::str("Pyro (Bloom)"))];
        let theirs: Map =
            vec![("A_Title".into(), Value::str("Nyx, Stanton (microTech)")), ("d_title".into(), Value::str("Pyro"))];
        assert_eq!(
            own_regions_first(own.clone(), theirs),
            vec![
                ("a_title".into(), Value::str("Nyx, Stanton (Hurston, microTech)")),
                ("c_title".into(), Value::str("Pyro (Bloom)")),
                ("d_title".into(), Value::str("Pyro")),
            ]
        );
        assert_eq!(own_regions_first(own.clone(), Map::new()), own);
    }

    #[test]
    fn contracts_keep_the_order_of_scmdb_and_the_rest_follows_by_key() {
        let titled = |key: &str| {
            let mut source = contract(key, "F", Some(0), Some(10));
            source.mission = Text { key: Some(format!("@{key}")), text: Some(key.into()) };
            source.id = key.into();
            source
        };
        let game = Catalog {
            blueprints: vec![blueprint("One", vec![titled("A_Title"), titled("B_Title"), titled("C_Title")], &["P"])],
            ..Catalog::default()
        };
        // Contracts that share a description write the last one's block, so
        // the order must be the one 4.12 had.
        let theirs = CatalogCache {
            missions: vec![
                Mission { key: "B_TITLE".into(), ..Mission::default() },
                Mission { key: "Other".into(), ..Mission::default() },
                Mission { key: "A_Title".into(), ..Mission::default() },
            ],
            ..CatalogCache::default()
        };
        let keys: Vec<String> = missions(&game, Some(&theirs)).into_iter().map(|m| m.key).collect();
        assert_eq!(keys, ["B_Title", "Other", "A_Title", "C_Title"]);
    }

    #[test]
    fn the_cross_check_names_what_differs() {
        let mine = keyed(&["Alpha", "Beta"], "v");
        let mut theirs = keyed(&["Alpha", "Gamma"], "v");
        let way = |title: &str| Way { contract: title.into(), faction: "F".into(), ..Way::default() };
        let mut own = mine.clone();
        own.blueprints[0].ways = vec![way("A")];
        theirs.blueprints[0].ways = vec![way("B")];
        let check = cross_check(&own, &theirs);
        assert_eq!((check.only_own.len(), check.only_scmdb.len(), check.ways.len()), (0, 1, 1));
        assert_eq!(check.differences(), 2);
        assert!(check.summary().contains("only scmdb 1"));
        assert_eq!(cross_check(&theirs, &theirs).differences(), 0);

        // The limit and shareable count as differences, the cooldown is told apart and not counted.
        let mission = |cap, cooldown| Mission {
            blueprints: vec!["alpha".into()],
            reputation_max: cap,
            shareable: Some(true),
            cooldown,
            ..Mission::default()
        };
        let (mut a, mut b) = (keyed(&["Alpha"], "v"), keyed(&["Alpha"], "v"));
        a.missions = vec![mission(Some(5000), Some(45))];
        b.missions = vec![mission(Some(5000), None)];
        let check = cross_check(&a, &b);
        assert_eq!((check.differences(), check.cooldowns.len()), (0, 1), "only the cooldown differs");
        b.missions = vec![mission(Some(9000), Some(45))];
        let check = cross_check(&a, &b);
        assert_eq!((check.missions.len(), check.cooldowns.len()), (1, 0));
        assert!(check.summary().contains("contracts 1"), "{}", check.summary());
    }

    #[test]
    fn a_corrected_maker_stays_as_corrected_whatever_the_description_says() {
        let item = |corrected| Item {
            manufacturer: Some(Manufacturer { name: text("Meant Maker"), corrected, ..Manufacturer::default() }),
            described_manufacturer: Some("Somebody Else Entirely".into()),
            ..Item::default()
        };
        assert_eq!(maker(&item(true)).as_deref(), Some("Meant Maker"));
        assert_eq!(
            maker(&item(false)).as_deref(),
            Some("Somebody Else Entirely"),
            "else the description wins, as in 4.12"
        );
    }

    #[test]
    fn without_scmdb_the_game_data_stand_alone() {
        let game = Catalog {
            blueprints: vec![blueprint("ArcticStorm", vec![contract("Protect", "Foxwell", Some(0), Some(5))], &["P"])],
            ..Catalog::default()
        };
        let list = from_game(&game, "4.10.197.1", None);
        assert_eq!(list.version, "4.10.197.1");
        let way = &list.blueprints[0].ways[0];
        assert_eq!((way.kind.as_str(), way.reward), ("", Some(5)));
        let place = way.place.as_ref().unwrap();
        assert_eq!((place.system.as_str(), place.places.as_slice(), place.more), ("", &["Hurston".to_string()][..], 0));
    }

    /// The build thread reads the language of the thread that started it,
    /// whichever language the program reads.
    #[test]
    fn the_build_thread_reads_the_language_of_its_starter() {
        use std::time::Duration;
        use versekit_core::language::{Choice, Lang, current, set_thread_language, t, t_in};
        let program = std::thread::spawn(current).join().unwrap();
        let (other, choice) = if program == Lang::En { (Lang::De, Choice::De) } else { (Lang::En, Choice::En) };
        set_thread_language(choice);
        let seen = Arc::new(Mutex::new(None));
        let pending = {
            let seen = Arc::clone(&seen);
            Pending::spawn(move || {
                *seen.lock().unwrap() = Some((current(), t("bauplaene")));
                None
            })
            .unwrap()
        };
        let started = std::time::Instant::now();
        while matches!(pending.poll(), Progress::Waiting) && started.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(*seen.lock().unwrap(), Some((other, t_in(other, "bauplaene"))));
        set_thread_language(Choice::Auto);
    }

    /// The cross-check of the reputation names a title whose rows differ and one only scmdb has; a title only the
    /// game data have, and rows in another order, are no difference.
    /// A new build without scmdb's file keeps the last known base payout of a title, which counts as "ca."; a fixed
    /// payout of the game data and a title without a known value stay as they are.
    #[test]
    fn a_new_build_without_scmdb_keeps_the_last_base_payout() {
        let table = |json: &str| jsonio::loads(json).unwrap().as_object().unwrap().clone();
        let dir = std::env::temp_dir().join(format!("versekit-basiswert-{}", versekit_core::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let root = dir.to_string_lossy().into_owned();
        let host = versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_HOME, root.as_str())],
            &root,
        );
        let paths = Paths::new(host);
        let old = reputation::Table {
            version: "1-live.1".into(),
            terms: table(r#"{"computed_title": {"belohnung_ca": 34000}, "fixed_title": {"belohnung_ca": 100}}"#),
            ..reputation::Table::default()
        };
        assert!(reputation::save(&paths, &old));
        for build in ["1-live.2", "1-live.3"] {
            let own = crate::contract_reputation::Contracts {
                unreachable: Default::default(),
                extra_ranks: Default::default(),
                raised: Default::default(),
                parties: Map::new(),
                terms: table(r#"{"computed_title": {}, "fixed_title": {"belohnung": 9000}, "new_title": {}}"#),
                regions: Map::new(),
                accept: Map::new(),
                tiers: Map::new(),
                enemies: Map::new(),
                ladders: Map::new(),
                ladder_names: Map::new(),
            };
            keep_reputation(&paths, Some(Ok(own)), None, build);
            let kept = reputation::load(&paths);
            assert_eq!(kept.version, build);
            assert_eq!(
                jsonio::dumps(&Value::Object(kept.terms), None, false),
                r#"{"computed_title": {"belohnung_ca": 34000}, "fixed_title": {"belohnung": 9000}, "new_title": {}}"#
            );
        }
        let _ = fs::remove_dir_all(dir);
    }

    /// A way without a reward gets the kept base value of its contract and keeps it in the catalog file; a fixed
    /// reward stays, and a contract without a kept value stays without.
    #[test]
    fn a_way_without_a_reward_gets_the_kept_base_value() {
        let keyed = |title: &str, reward: Option<i64>| {
            let mut source = contract(title, "F", None, reward);
            source.mission.key = Some(format!("@{title}_Title"));
            source
        };
        let sources =
            vec![keyed("Computed", None), keyed("Fixed", Some(9000)), keyed("Listed", None), keyed("Unknown", None)];
        let game = Catalog { blueprints: vec![blueprint("Alpha", sources, &[])], ..Catalog::default() };
        let terms = jsonio::loads(
            r#"{"computed_title": {"belohnung_ca": 34000}, "fixed_title": {"belohnung_ca": 100},
                    "listed_title": {"belohnung_ca": 500}}"#,
        )
        .unwrap()
        .as_object()
        .unwrap()
        .clone();
        let mut list = from_game(&game, "1-live.2", None);
        // An amount the data state no fixed payout for is scmdb's base value.
        for way in list.blueprints.iter_mut().flat_map(|b| &mut b.ways).filter(|w| w.contract == "Listed") {
            way.reward = Some(41_000);
        }
        keep_base_rewards(&mut list, &game, &terms);
        let read = catalog_cache::parse(&catalog_cache::to_value(&list));
        for list in [&list, &read] {
            let mut ways: Vec<_> =
                list.blueprints[0].ways.iter().map(|w| (w.contract.as_str(), w.reward, w.reward_base)).collect();
            ways.sort();
            let wanted = [
                ("Computed", None, Some(34_000)),
                ("Fixed", Some(9000), None),
                ("Listed", None, Some(41_000)),
                ("Unknown", None, None),
            ];
            assert_eq!(ways, wanted);
        }
    }

    #[test]
    fn the_cross_check_of_the_reputation_names_only_what_tells_a_fault() {
        let table = |json: &str| jsonio::loads(json).unwrap().as_object().unwrap().clone();
        let own = table(
            r#"{"same": [{"wer": "A", "wieviel": 1}, {"wer": "B", "wieviel": 2}], "other": [{"wer": "A", "wieviel": 5}],
                "only_own": [{"wer": "A", "wieviel": 1}]}"#,
        );
        let theirs = table(
            r#"{"same": [{"wer": "B", "wieviel": 2}, {"wer": "A", "wieviel": 1}], "other": [{"wer": "A", "wieviel": 6}],
                "only_theirs": [{"wer": "A", "wieviel": 1}]}"#,
        );
        assert_eq!(reputation_differences(&own, &theirs), ["other", "only_theirs"]);
    }

    /// A catalog that says which channel it was built for.
    fn catalog_of(channel: &str) -> CatalogCache {
        CatalogCache { version: channel.to_string(), ..CatalogCache::default() }
    }

    fn key_of(file: &str, mark: &str) -> (String, String) {
        (file.to_string(), mark.to_string())
    }

    /// Asks for a shared build in a thread of its own once the build `key` runs; its catalog and how often it built.
    fn ask_later(
        key: (String, String),
        channel: &'static str,
        builds: Arc<std::sync::atomic::AtomicUsize>,
        unchanged: bool,
    ) -> std::thread::JoinHandle<Option<CatalogCache>> {
        std::thread::spawn(move || {
            shared_build(
                &key,
                || {
                    builds.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Some(catalog_of(channel))
                },
                || unchanged,
            )
        })
    }

    /// Runs a build that waits for `release` and, meanwhile, lets others ask for the same build.
    fn slow_build(
        key: (String, String),
        channel: &'static str,
        result: Option<&'static str>,
        builds: Arc<std::sync::atomic::AtomicUsize>,
        release: std::sync::mpsc::Receiver<()>,
    ) -> std::thread::JoinHandle<Option<CatalogCache>> {
        std::thread::spawn(move || {
            shared_build(
                &key,
                || {
                    builds.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let _ = release.recv();
                    result.map(|_| catalog_of(channel))
                },
                || true,
            )
        })
    }

    /// Waits until a build with `key` is on the list of the running ones.
    fn wait_until_running(key: &(String, String)) {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < end && !BUILDING.lock().unwrap().iter().any(|(known, _)| known == key) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(BUILDING.lock().unwrap().iter().any(|(known, _)| known == key), "the build runs");
    }

    #[test]
    fn a_second_ask_for_a_running_build_waits_for_it_and_takes_its_catalog() {
        let key = key_of("share-same/katalog.json", "[1, 2]");
        let builds = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let (release, receiver) = std::sync::mpsc::channel();
        let first = slow_build(key.clone(), "LIVE", Some("x"), Arc::clone(&builds), receiver);
        wait_until_running(&key);
        let second = ask_later(key.clone(), "LIVE", Arc::clone(&builds), true);
        std::thread::sleep(std::time::Duration::from_millis(300));
        release.send(()).expect("release");
        assert_eq!(first.join().expect("first").map(|c| c.version), Some("LIVE".to_string()));
        assert_eq!(second.join().expect("second").map(|c| c.version), Some("LIVE".to_string()));
        assert_eq!(builds.load(std::sync::atomic::Ordering::SeqCst), 1, "one build for two asks");
        assert!(BUILDING.lock().unwrap().iter().all(|(known, _)| *known != key), "off the list when done");
    }

    #[test]
    fn builds_of_other_cache_files_run_on_their_own_and_never_take_each_others_catalog() {
        let (live, ptu) =
            (key_of("share-channels/live/katalog.json", "[1, 2]"), key_of("share-channels/ptu/katalog.json", "[1, 2]"));
        let builds = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let (release_live, live_receiver) = std::sync::mpsc::channel();
        let first = slow_build(live.clone(), "LIVE", Some("x"), Arc::clone(&builds), live_receiver);
        wait_until_running(&live);
        // A quick to and fro: LIVE, PTU, LIVE while the first LIVE still builds.
        let ptu_build = ask_later(ptu.clone(), "PTU", Arc::clone(&builds), true);
        let live_again = ask_later(live.clone(), "NOT BUILT", Arc::clone(&builds), true);
        assert_eq!(ptu_build.join().expect("ptu").map(|c| c.version), Some("PTU".to_string()), "PTU is built for PTU");
        std::thread::sleep(std::time::Duration::from_millis(200));
        release_live.send(()).expect("release");
        assert_eq!(first.join().expect("live").map(|c| c.version), Some("LIVE".to_string()));
        assert_eq!(
            live_again.join().expect("live again").map(|c| c.version),
            Some("LIVE".to_string()),
            "LIVE takes LIVE"
        );
        assert_eq!(builds.load(std::sync::atomic::Ordering::SeqCst), 2, "one build each for LIVE and PTU");
    }

    #[test]
    fn a_build_that_gave_nothing_or_an_archive_that_changed_is_built_anew_by_the_one_that_waited() {
        for (name, result, unchanged) in [("failed", None, true), ("changed", Some("x"), false)] {
            let key = key_of(&format!("share-{name}/katalog.json"), "[1, 2]");
            let builds = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let (release, receiver) = std::sync::mpsc::channel();
            let first = slow_build(key.clone(), "OLD", result, Arc::clone(&builds), receiver);
            wait_until_running(&key);
            let second = ask_later(key.clone(), "NEW", Arc::clone(&builds), unchanged);
            std::thread::sleep(std::time::Duration::from_millis(300));
            release.send(()).expect("release");
            first.join().expect("first");
            let again = second.join().expect("second");
            assert_eq!(again.map(|c| c.version), Some("NEW".to_string()), "{name}: built by the one that waited");
            assert_eq!(builds.load(std::sync::atomic::Ordering::SeqCst), 2, "{name}");
        }
    }

    #[test]
    fn a_build_that_dies_does_not_leave_the_others_waiting() {
        let key = key_of("share-dies/katalog.json", "[1, 2]");
        let builds = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let (release, receiver) = std::sync::mpsc::channel::<()>();
        let dying_key = key.clone();
        let dying = std::thread::spawn(move || {
            shared_build(
                &dying_key,
                || {
                    let _ = receiver.recv();
                    panic!("the build dies");
                },
                || true,
            )
        });
        wait_until_running(&key);
        let second = ask_later(key.clone(), "NEW", Arc::clone(&builds), true);
        std::thread::sleep(std::time::Duration::from_millis(300));
        release.send(()).expect("release");
        assert!(dying.join().is_err(), "the build died");
        assert_eq!(second.join().expect("second").map(|c| c.version), Some("NEW".to_string()));
        assert!(BUILDING.lock().unwrap().iter().all(|(known, _)| *known != key), "off the list");
    }
}
