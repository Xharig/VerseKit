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

//! The blueprint list: every blueprint of the catalog, what one has, what is
//! missing and where to get it. Search, state toggles with counts, filters,
//! groups per kind, a fixed legend, and per row the origin when opened.

use crate::game_look::GameLook;
use std::collections::{BTreeSet, HashMap, HashSet};

use egui::{Align, Layout, RichText, Sense, Ui, UiBuilder, Vec2};
use versekit_core::account_stock::{self, AccountStock};
use versekit_core::blueprint_count::{self, BlueprintCount};
use versekit_core::blueprints::{self as bp, Group};
use versekit_core::catalog_cache::{self, Blueprint, CatalogCache, Mission, Place, Way};
use versekit_core::collection::{Collection, NoCatalog};
use versekit_core::contract_rewards::marked;
use versekit_core::export::{self, FileExports};
use versekit_core::injection::{extra_rank, terms};
use versekit_core::jsonio::{self, Value};
use versekit_core::language::{Arg, t, tf};
use versekit_core::logscan::Identity;
use versekit_core::logsource;
use versekit_core::overview::{self, Period};
use versekit_core::paths::{Paths, name_key};
use versekit_core::theme::{Color, IconTint, Scheme};
use versekit_core::{collection, formats, language};
use versekit_gamedata::list::{self, Pending};

use crate::layout::GAP;
use crate::widgets::{self, ButtonKind};
use crate::{color, icons};

/// The state toggles, in this order; their counts are worked out from the
/// other filters.
const STATES: [&str; 7] =
    ["filter_alle", "filter_habe", "filter_fehlt", "filter_merk", "filter_vorgemerkt", "filter_neu", "filter_deckel"];
/// Classes, sizes and grades always offered, also when no blueprint has them right now.
const FIXED_CLASSES: [&str; 5] = ["Military", "Stealth", "Industrial", "Civilian", "Competition"];
const FIXED_SIZES: [i64; 6] = [1, 2, 3, 4, 5, 6];
const FIXED_GRADES: [i64; 4] = [1, 2, 3, 4];
/// Contracts shown above the rows for a search of at least this many characters.
const CONTRACT_SEARCH_MIN: usize = 3;
const CONTRACTS_SHOWN: usize = 8;

/// The watch list file of 4.12 (`namen`: clicked stars, `eintraege`: own observations).
const WATCH_FILE: &str = "watchlist.json";
/// The hangar file of 4.12; its `merkzettel` are the farm notes.
const FARM_FILE: &str = "hangar.json";

/// A name as the farm notes compare it: lower case, only letters a-z and digits.
fn slim(text: &str) -> String {
    text.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect()
}

/// No reverse lookup of translated names: the list hands over the catalog's own name.
pub(crate) struct NoEnglishNames;

impl versekit_core::phrases::EnglishNames for NoEnglishNames {
    fn english_names(&self, _name: &str) -> Vec<String> {
        Vec::new()
    }
}

/// An own observation of the watch list: a title and the patterns it waits for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Observation {
    pub title: String,
    pub patterns: Vec<String>,
}

/// Everything the list shows, read once.
pub struct ListData {
    pub catalog: CatalogCache,
    /// Keys of the blueprints one has.
    pub have: HashSet<String>,
    /// The collection file was read last time.
    stock_known: bool,
    /// The names of the blueprints of the collection, sorted: what the list shows while there is no catalog to
    /// put them in ([`owned_without_catalog`]).
    pub owned: Vec<String>,
    /// When and from where each blueprint of the collection came, by key (entries with a readable time).
    pub received: HashMap<String, (i64, String)>,
    /// Keys of the blueprints on the watch list (clicked stars).
    pub watched: HashSet<String>,
    pub observations: Vec<Observation>,
    /// Items noted for farming, as [`slim`] names.
    pub noted: HashSet<String>,
    /// True for sample contents (nothing of the user's).
    pub sample: bool,
    /// The watch list file and its contents as read; `None` for the sample.
    watch_file: Option<String>,
    watch_data: Value,
    /// The paths of the data folder, for the collection and the farm notes;
    /// `None` for the sample.
    paths: Option<Paths>,
    /// A write of the watch list failed.
    pub save_failed: bool,
    caps: HashMap<String, (i64, Option<String>)>,
    /// The newest patch that brought blueprints, short ([`bp::newest_patch`]): the state „new in the game“.
    new_patch: Option<String>,
    /// The makers of the crafting page, which the list names as well ([`bp::maker`]). Set by the window.
    pub makers: std::sync::Arc<HashMap<String, String>>,
    size_kinds: HashSet<String>,
    grade_kinds: HashSet<String>,
    /// Category and subcategory per blueprint ([`bp::classify_blueprint`]: from the recipe where the catalog
    /// carries it).
    categories: Vec<(String, &'static str)>,
    /// Blueprints without a known way are left out of every catalog the list
    /// takes (`alle_bauplaene` off).
    hide_no_way: bool,
    /// The blueprints of the catalog the list leaves out now, each with its place in the full catalog.
    left_out: Vec<(usize, Blueprint)>,
    /// The names of the blueprints of the collection, by key.
    held_names: HashMap<String, String>,
    /// The build of the catalog from the game data, while it runs: the list
    /// shows what it has until the result is taken over by [`ListData::poll`].
    building: Option<Pending>,
    /// How far the build of the catalogue stands, in this process or in another.
    progress: crate::catalog_progress::BuildWatch,
    /// How the last build of the list's own ended, for a few seconds.
    ended: Option<crate::catalog_progress::Ended>,
    /// Time and size of `bestand.json` as last read, and when that was looked at ([`ListData::follow_collection`]).
    collection_seen: Option<(std::time::SystemTime, u64)>,
    collection_looked: Option<f64>,
    /// The candidates of a blueprint read unsure at the crafting terminal, for the player to choose from; empty
    /// without a question (`blueprint_scan::question`).
    pub scan_question: Vec<String>,
    /// How many questions of the blueprint scan wait behind the one shown.
    pub scan_waiting: usize,
    /// The question shown, with when it was, what was read and the picture around the pointer.
    pub scan_asked: Option<versekit_core::blueprint_scan::Question>,
    /// The last scans at the crafting terminal, newest first.
    pub scans: Vec<versekit_core::blueprint_scan::ScanEntry>,
    /// Every open question of the blueprint scan, oldest first.
    pub scan_all: Vec<versekit_core::blueprint_scan::Question>,
    /// Where the catalog comes from, to take a newer one over ([`ListData::follow_catalog`]); `None` for a list
    /// with a catalog given.
    follow: Option<Follow>,
    /// Who in the orgs that show has which blueprint, by key: a badge on the row, the names in the open row and a
    /// state of the filter. Nothing of it changes the own list.
    org_blueprints: std::sync::Arc<crate::org_data::BlueprintIndex>,
    /// The other accounts of the logs with how many blueprints each has (`bestand-konten.json`); empty: no switch.
    pub accounts: Vec<(String, usize)>,
    /// Per entry of `accounts`: the test channel the account was seen in only; `None`: not known or seen in LIVE.
    pub account_channels: Vec<Option<String>>,
    /// The account whose blueprints the list shows; `None`: the own one (the collection).
    pub account: Option<String>,
    /// The handle of the own account as the settings name it, for the switch; `None`: not set.
    pub own_handle: Option<String>,
    /// Time and size of `bestand-konten.json` as last read.
    accounts_seen: Option<(std::time::SystemTime, u64)>,
    /// The look at the running game, asked beside the window.
    pub(crate) game_look: GameLook,
}

/// How often the list looks whether the catalog file or the archive changed, in seconds.
pub const CATALOG_LOOK: f64 = 15.0;

/// How soon a build of the list's own that gave no catalog is tried again, in seconds.
pub const CATALOG_RETRY: f64 = 300.0;

/// The size and time of a file, `None` without one.
type FileMark = Option<(u64, Option<std::time::SystemTime>)>;

fn file_mark(path: &std::path::Path) -> FileMark {
    std::fs::metadata(path).ok().map(|meta| (meta.len(), meta.modified().ok()))
}

/// Where the list's catalog comes from and what the archive and the catalog file were at the last look: another
/// process (the overlay, or the watch of the game's texts) may build the catalog anew after a patch, and a build of
/// the list's own may fail while the launcher writes the archive.
struct Follow {
    archive: Option<std::path::PathBuf>,
    cache_file: String,
    supply: std::sync::Arc<dyn list::Supply>,
    /// The marks of the archive and the catalog file at the last look; `None`: look again whatever they are.
    marks: Option<(FileMark, FileMark)>,
    /// Not before this time (the time of the frames, in seconds).
    next: f64,
}

impl Follow {
    fn marks_now(&self) -> (FileMark, FileMark) {
        (self.archive.as_deref().and_then(file_mark), file_mark(std::path::Path::new(&self.cache_file)))
    }
}

/// The catalog of the channel switched to, read in a thread of its own for [`ListData::follow_channel_with`]: its
/// archive, its catalog file, their marks before the reading and what the reading found.
pub struct ChannelCatalog {
    archive: Option<std::path::PathBuf>,
    cache_file: String,
    marks: (FileMark, FileMark),
    start: list::Start,
}

impl ChannelCatalog {
    /// Reads the catalog of the channel `paths` follow, as the list does at its start.
    pub fn read(paths: &Paths, supply: std::sync::Arc<dyn list::Supply>) -> ChannelCatalog {
        let archive = paths.archive_file().map(std::path::PathBuf::from);
        let cache_file = paths.app_file(list::CACHE_FILE);
        // Taken before the reading: a write in between is seen at the next look.
        let marks = (archive.as_deref().and_then(file_mark), file_mark(std::path::Path::new(&cache_file)));
        let start = list::start_catalog_archive(paths, archive.as_deref(), &cache_file, supply);
        ChannelCatalog { archive, cache_file, marks, start }
    }
}

/// How long the build of the catalog of a channel switched to waits before it reads the archive: a channel switched
/// again within it is the one that is built.
pub const CHANNEL_BUILD_DELAY: std::time::Duration = std::time::Duration::from_secs(1);

/// How often the list looks whether the collection was written elsewhere, in seconds.
pub const COLLECTION_LOOK: f64 = 1.0;

fn collection_stamp(paths: &Paths) -> Option<(std::time::SystemTime, u64)> {
    file_stamp(&paths.app_file(collection::FILE_NAME))
}

fn file_stamp(path: &str) -> Option<(std::time::SystemTime, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

impl ListData {
    /// The name keys of the blueprints the player holds; `None` while the collection cannot be read.
    pub fn stock(&self) -> Option<&HashSet<String>> {
        (self.stock_known || !self.have.is_empty()).then_some(&self.have)
    }

    /// How many blueprints the player holds: every entry of the collection shown, the "mine" of the list, the
    /// crafting page, the overlay and the Stream Deck.
    pub fn held_count(&self) -> usize {
        self.count().total
    }

    /// The count of the blueprints held against the catalog of the list, with their names.
    pub fn count(&self) -> BlueprintCount {
        let ways: HashMap<&str, bool> = self.catalog.blueprints.iter().map(|b| (b.key.as_str(), b.no_way)).collect();
        let held = self.have.iter().map(|key| (key.as_str(), self.held_names.get(key).unwrap_or(key).as_str()));
        blueprint_count::count(held, Some(&|key| ways.get(key).copied()), None)
    }

    /// The held blueprints the catalog has no entry for, as (key, name), by name: the list shows them as rows of
    /// their own.
    fn unlisted(&self) -> Vec<(String, String)> {
        let known: HashSet<&str> = self.catalog.blueprints.iter().map(|b| b.key.as_str()).collect();
        let mut found: Vec<(String, String)> = self
            .have
            .iter()
            .filter(|key| !known.contains(key.as_str()))
            .map(|key| (key.clone(), self.held_names.get(key).unwrap_or(key).clone()))
            .collect();
        found.sort_by_cached_key(|(key, name)| (name.to_lowercase(), key.clone()));
        found
    }

    /// The names of the blueprints of the collection shown, by key.
    pub fn held_names(&self) -> &HashMap<String, String> {
        &self.held_names
    }

    /// Whether the list shows this blueprint: without `alle_bauplaene`, one with no known way only while it is held.
    fn shows(&self, blueprint: &Blueprint) -> bool {
        !self.hide_no_way || !blueprint.no_way || self.have.contains(&blueprint.key)
    }

    /// The blueprints of a full catalog, parted into the shown ones and those left out.
    fn part(&self, all: Vec<Blueprint>) -> (Vec<Blueprint>, Vec<(usize, Blueprint)>) {
        let mut shown = Vec::with_capacity(all.len());
        let mut left_out = Vec::new();
        for (at, blueprint) in all.into_iter().enumerate() {
            if self.shows(&blueprint) {
                shown.push(blueprint);
            } else {
                left_out.push((at, blueprint));
            }
        }
        (shown, left_out)
    }

    /// Brings the shown blueprints in line with what is held now and with the switch: one gained comes into its
    /// place, one with no known way that is no longer held leaves.
    fn show_held(&mut self) {
        if self.catalog.blueprints.iter().all(|b| self.shows(b)) && !self.left_out.iter().any(|(_, b)| self.shows(b)) {
            return;
        }
        let shown = std::mem::take(&mut self.catalog.blueprints);
        let mut all = Vec::with_capacity(shown.len() + self.left_out.len());
        let mut shown = shown.into_iter();
        for (at, blueprint) in std::mem::take(&mut self.left_out) {
            all.extend(shown.by_ref().take(at.saturating_sub(all.len())));
            all.push(blueprint);
        }
        all.extend(shown);
        (self.catalog.blueprints, self.left_out) = self.part(all);
        self.derive();
    }

    /// Who in the orgs has which blueprint, from now on shown in the list.
    pub fn set_org_blueprints(&mut self, index: std::sync::Arc<crate::org_data::BlueprintIndex>) {
        self.org_blueprints = index;
    }

    /// The names and sources of the own collection, for sharing it with an org; read from the file when asked, never
    /// in a frame. The sample list gives its own names.
    pub fn collection_entries(&self) -> Vec<(String, String)> {
        let Some(paths) = &self.paths else {
            return self.owned.iter().map(|name| (name.clone(), "log".to_string())).collect();
        };
        let Ok(Value::Object(data)) = jsonio::read_json(&paths.app_file(collection::FILE_NAME)) else {
            return Vec::new();
        };
        let text = |entry: &Value, key: &str| match entry.get(key) {
            Some(Value::Str(text)) => text.clone(),
            _ => String::new(),
        };
        collection::blueprints(&data).iter().map(|(_, entry)| (text(entry, "name"), text(entry, "quelle"))).collect()
    }

    pub fn new(catalog: CatalogCache, have: HashSet<String>, watched: HashSet<String>, noted: HashSet<String>) -> Self {
        let mut data = ListData {
            catalog,
            have,
            owned: Vec::new(),
            received: HashMap::new(),
            watched,
            observations: Vec::new(),
            noted,
            sample: false,
            watch_file: None,
            watch_data: Value::Object(Vec::new()),
            paths: None,
            save_failed: false,
            caps: HashMap::new(),
            new_patch: None,
            makers: std::sync::Arc::default(),
            size_kinds: HashSet::new(),
            grade_kinds: HashSet::new(),
            categories: Vec::new(),
            hide_no_way: false,
            left_out: Vec::new(),
            held_names: HashMap::new(),
            building: None,
            progress: crate::catalog_progress::BuildWatch::default(),
            ended: None,
            stock_known: false,
            game_look: GameLook::default(),
            collection_seen: None,
            collection_looked: None,
            scan_question: Vec::new(),
            scan_waiting: 0,
            scan_asked: None,
            scans: Vec::new(),
            scan_all: Vec::new(),
            follow: None,
            org_blueprints: std::sync::Arc::default(),
            accounts: Vec::new(),
            account_channels: Vec::new(),
            account: None,
            own_handle: None,
            accounts_seen: None,
        };
        data.derive();
        data
    }

    /// Shows the blueprints of the account `handle`, `None` for the own one.
    pub fn choose_account(&mut self, handle: Option<String>) {
        self.account = handle;
        if let Some(paths) = self.paths.take() {
            self.reload_have(&paths);
            self.paths = Some(paths);
        }
    }

    /// Reads the other accounts and the handle of the own one; an account chosen that is no longer there goes
    /// back to the own one.
    fn read_accounts(&mut self, paths: &Paths) {
        self.accounts_seen = file_stamp(&account_stock::path(paths));
        let stock = AccountStock::load(paths);
        self.accounts = stock.summary().into_iter().map(|(h, n)| (versekit_core::streamer::private(h), n)).collect();
        self.account_channels = stock.test_channels();
        self.own_handle = paths
            .setting(logsource::ACCOUNT_SETTING)
            .map(|h| h.trim().to_string())
            .filter(|h| !h.is_empty() && h != logsource::ALL_ACCOUNTS)
            .map(versekit_core::streamer::private);
        if self.account.as_deref().is_some_and(|h| stock.by_handle(h).is_none()) {
            self.account = None;
        }
    }

    /// Works out what depends on the catalog alone.
    fn derive(&mut self) {
        self.caps = bp::reward_caps(&self.catalog);
        self.new_patch = bp::newest_patch(&self.catalog);
        self.size_kinds = bp::kinds_with_spread(&self.catalog, |b| b.size);
        self.grade_kinds = bp::kinds_with_spread(&self.catalog, |b| b.grade);
        self.categories = self.catalog.blueprints.iter().map(bp::classify_blueprint).collect();
    }

    /// The list from the data folder: the catalog from the installed game
    /// (without one, the 4.12 cache), collection, watch list and farm notes.
    /// Blueprints without a known way only with `alle_bauplaene`. `None`
    /// without a catalog.
    ///
    /// Never waits for the game data: when the catalog has to be built again
    /// (after a patch), the list starts with the last one built from the
    /// archive, else the 4.12 cache, else an empty catalog, and
    /// [`ListData::poll`] takes the new one over once a thread has built it.
    pub fn load(paths: &Paths) -> Option<Self> {
        Self::load_with_supply(paths, std::sync::Arc::new(list::Runtime::default()))
    }

    /// Like [`ListData::load`], with the `supply` the build takes from the
    /// network.
    pub fn load_with_supply(paths: &Paths, supply: std::sync::Arc<dyn list::Supply>) -> Option<Self> {
        let archive = paths.archive_file().map(std::path::PathBuf::from);
        Self::load_archive(paths, archive.as_deref(), &paths.app_file(list::CACHE_FILE), supply)
    }

    /// Like [`ListData::load`], with the channel folder of the game (`None`:
    /// no installation) and the cache file of the catalog given.
    pub fn load_in(paths: &Paths, channel_folder: Option<&std::path::Path>, cache_file: &str) -> Option<Self> {
        Self::load_in_with(paths, channel_folder, cache_file, std::sync::Arc::new(list::Runtime::default()))
    }

    /// Like [`ListData::load_in`], with the `supply` the build takes from the
    /// network (scmdb's catalog and the known errors in the data).
    pub fn load_in_with(
        paths: &Paths,
        channel_folder: Option<&std::path::Path>,
        cache_file: &str,
        supply: std::sync::Arc<dyn list::Supply>,
    ) -> Option<Self> {
        let archive = channel_folder.map(|folder| folder.join(versekit_gamedata::ARCHIVE_NAME));
        Self::load_archive(paths, archive.as_deref(), cache_file, supply)
    }

    /// Like [`ListData::load_in_with`], with the archive file itself given
    /// (`None`: no archive).
    pub fn load_archive(
        paths: &Paths,
        archive: Option<&std::path::Path>,
        cache_file: &str,
        supply: std::sync::Arc<dyn list::Supply>,
    ) -> Option<Self> {
        let mut follow = Follow {
            archive: archive.map(std::path::Path::to_path_buf),
            cache_file: cache_file.to_string(),
            supply: std::sync::Arc::clone(&supply),
            marks: None,
            next: 0.0,
        };
        // Taken before the reading: a write in between is seen at the next look.
        follow.marks = Some(follow.marks_now());
        let start = list::start_catalog_archive(paths, archive, cache_file, supply);
        let mut data = Self::load_from(paths, start.catalog, start.rebuild.and_then(list::Rebuild::spawn))?;
        data.follow = Some(follow);
        Some(data)
    }

    /// Like [`ListData::load`], with the catalog to start with and the build
    /// that is running given.
    pub fn load_from(paths: &Paths, catalog: Option<CatalogCache>, building: Option<Pending>) -> Option<Self> {
        let catalog = match catalog {
            Some(catalog) => catalog,
            None if building.is_some() => CatalogCache::default(),
            None => return None,
        };
        let mut data = Self::load_with(paths, catalog);
        data.building = building;
        Some(data)
    }

    /// Whether the catalog is still being built from the game data.
    pub fn is_building(&self) -> bool {
        self.building.is_some()
    }

    /// How far the build of the catalogue stands (by this process or another), while one works.
    pub fn build_progress(&self) -> Option<&versekit_core::build_progress::Snapshot> {
        self.progress.seen().filter(|seen| !seen.waiting)
    }

    /// Takes a state of the build from outside (a check, a picture) in place of the real one.
    pub fn set_build_progress(&mut self, seen: Option<versekit_core::build_progress::Snapshot>) {
        self.progress.set(seen);
    }

    /// See [`crate::catalog_progress::BuildWatch::hold`].
    #[cfg(test)]
    pub(crate) fn hold_build_progress(&mut self) {
        self.progress.hold();
    }

    /// Whether no build changes what the list says about one.
    #[cfg(test)]
    pub(crate) fn build_progress_is_held(&self) -> bool {
        self.progress.is_held()
    }

    /// How the last build of the list's own ended.
    pub fn set_build_ended(&mut self, ended: Option<crate::catalog_progress::Ended>) {
        self.ended = ended;
    }

    /// Takes over a catalog built in the background; true when the list
    /// changed. Call it on every frame: it also has the build ask the window
    /// for a new frame when it is done.
    ///
    /// The open row of `state` stays open (by its blueprint, not its place),
    /// and a filter choice the new catalog no longer offers is dropped. A new
    /// catalog equal to the one shown changes nothing at all.
    ///
    /// Without a build running it follows the catalog ([`ListData::follow_catalog`]) every [`CATALOG_LOOK`] seconds.
    pub fn poll(&mut self, ctx: &egui::Context, state: &mut ListState) -> bool {
        let now = ctx.input(|i| i.time);
        self.progress.poll(ctx, self.paths.as_ref());
        let Some(building) = &self.building else {
            if self.follow.is_some() {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(CATALOG_LOOK));
            }
            return self.follow_catalog(now, state);
        };
        if !building.has_wake() {
            let ctx = ctx.clone();
            building.set_wake(move || ctx.request_repaint());
        }
        // Should a wake-up ever be missed, the window looks again soon.
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
        let list::Progress::Done(built) = building.poll() else { return false };
        self.building = None;
        self.ended =
            Some(crate::catalog_progress::Ended { blueprints: built.as_ref().map(|c| c.blueprints.len()), at: now });
        self.build_ended(now, built.is_some());
        built.is_some_and(|catalog| self.replace_catalog(catalog, state))
    }

    /// A build of the list's own ended at `now`: one that gave no catalog is tried again after [`CATALOG_RETRY`],
    /// whatever the files say then; after one that worked the files are looked at as usual.
    fn build_ended(&mut self, now: f64, worked: bool) {
        let Some(follow) = &mut self.follow else { return };
        if worked {
            follow.marks = Some(follow.marks_now());
            follow.next = now + CATALOG_LOOK;
        } else {
            follow.marks = None;
            follow.next = now + CATALOG_RETRY;
        }
    }

    /// Every [`CATALOG_LOOK`] seconds of `now`, while no build runs: when the archive or the catalog file changed
    /// since the last look (another process built the catalog anew, or the game was patched), or a build of the
    /// list's own failed, the catalog is taken anew: shown at once when it is up to date, else built in a thread of
    /// its own like at the start. True when the list changed.
    fn follow_catalog(&mut self, now: f64, state: &mut ListState) -> bool {
        let Some(follow) = &mut self.follow else { return false };
        if self.building.is_some() || now < follow.next {
            return false;
        }
        follow.next = now + CATALOG_LOOK;
        let marks = follow.marks_now();
        if follow.marks.as_ref() == Some(&marks) {
            return false;
        }
        follow.marks = Some(marks);
        let Some(paths) = self.paths.as_ref().map(|paths| Paths::new(paths.host.clone())) else { return false };
        let supply = std::sync::Arc::clone(&follow.supply);
        let start = list::start_catalog_archive(&paths, follow.archive.as_deref(), &follow.cache_file, supply);
        match (start.catalog, start.rebuild) {
            (Some(catalog), None) => self.replace_catalog(catalog, state),
            (_, Some(rebuild)) => {
                self.building = rebuild.spawn();
                false
            }
            (None, None) => false,
        }
    }

    /// "Also blueprints with no known source" was switched (page Erkennung): the list and the progress follow
    /// at once, with the catalog from the cache file (no waiting, no network). False when nothing changed.
    pub fn follow_all_setting(&mut self, paths: &Paths, state: &mut ListState) -> bool {
        self.reload_have(paths);
        let all = paths.setting_bool("alle_bauplaene", false);
        match list::start_catalog(paths).catalog {
            Some(catalog) => self.follow_all(catalog, all, state),
            None => {
                self.hide_no_way = !all;
                self.show_held();
                false
            }
        }
    }

    /// Reads the collection again: another one has written it (the page Erkennung took foreign blueprints out).
    pub fn reload_have(&mut self, paths: &Paths) {
        self.collection_seen = collection_stamp(paths);
        self.read_accounts(paths);
        if let Some(handle) = self.account.clone() {
            let data = AccountStock::load(paths).by_handle(&handle).map(|a| a.data.clone());
            self.stock_known = data.is_some();
            self.take_collection(&data.unwrap_or_default());
            return;
        }
        let read = jsonio::read_json(&paths.app_file(collection::FILE_NAME)).ok();
        self.stock_known = matches!(read, Some(Value::Object(_)));
        match read {
            Some(Value::Object(map)) => self.take_collection(&map),
            _ => self.take_collection(&jsonio::Map::new()),
        }
    }

    /// Another channel is followed now: its collection is read.
    pub fn follow_channel(&mut self) {
        let Some(paths) = self.paths.take() else { return };
        paths.forget_channel_memos();
        self.reload_have(&paths);
        self.paths = Some(paths);
    }

    /// The archive of the game the list builds its catalog from, `None` for a list that does not follow its files or
    /// has no archive.
    #[cfg(test)]
    pub(crate) fn followed_archive(&self) -> Option<&std::path::Path> {
        self.follow.as_ref().and_then(|follow| follow.archive.as_deref())
    }

    /// Where the list takes its catalog from while it follows the files, `None` for a list that does not.
    pub fn catalog_supply(&self) -> Option<std::sync::Arc<dyn list::Supply>> {
        self.follow.as_ref().map(|follow| std::sync::Arc::clone(&follow.supply))
    }

    /// Another channel is followed now: its collection is read, and the catalog comes from its archive and its catalog
    /// file as `catalog` read them ([`ChannelCatalog::read`]). A build for the channel before is dropped: it would
    /// bring the catalog of that one.
    pub fn follow_channel_with(&mut self, catalog: Option<ChannelCatalog>, state: &mut ListState) {
        self.follow_channel();
        let (Some(channel), Some(follow)) = (catalog, self.follow.as_mut()) else { return };
        follow.archive = channel.archive;
        follow.cache_file = channel.cache_file;
        follow.marks = Some(channel.marks);
        follow.next = 0.0;
        // The build of the channel before is told to stop: it would go on reading the archive for a catalog nobody takes.
        if let Some(old) = self.building.take() {
            old.cancel();
        }
        if let Some(shown) = channel.start.catalog {
            self.replace_catalog(shown, state);
        }
        if let Some(rebuild) = channel.start.rebuild {
            self.building = rebuild.spawn_after(CHANNEL_BUILD_DELAY);
        }
    }

    /// Reads the collection again when it was written since it was read: the overlay writes a find in a process
    /// of its own, and the list and the progress show it without being opened anew. Looked at every
    /// [`COLLECTION_LOOK`] seconds of `now` (the time of the frame). True when it was read again.
    pub fn follow_collection(&mut self, now: f64) -> bool {
        if self.collection_looked.is_some_and(|at| (0.0..COLLECTION_LOOK).contains(&(now - at))) {
            return false;
        }
        self.collection_looked = Some(now);
        let Some(paths) = self.paths.take() else { return false };
        let changed = collection_stamp(&paths) != self.collection_seen
            || file_stamp(&account_stock::path(&paths)) != self.accounts_seen;
        if changed {
            self.reload_have(&paths);
        }
        // A question of the blueprint scan comes from the overlay too.
        let asked = self.take_scan_questions(&paths);
        self.paths = Some(paths);
        changed || asked
    }

    /// Takes the oldest open question of the blueprint scan, how many wait behind it and the last scans; true when
    /// that changed.
    fn take_scan_questions(&mut self, paths: &Paths) -> bool {
        let all = versekit_core::blueprint_scan::questions(paths);
        let scans = versekit_core::blueprint_scan::last_scans(paths, versekit_core::blueprint_scan::SCAN_LOG_MOST);
        let changed = all != self.scan_all || scans != self.scans;
        self.scan_waiting = all.len().saturating_sub(1);
        self.scan_asked = all.first().cloned();
        self.scan_question = self.scan_asked.as_ref().map(|q| q.candidates.clone()).unwrap_or_default();
        self.scan_all = all;
        self.scans = scans;
        changed
    }

    /// The player's answer to the open question at `index` (oldest first), as [`ListData::answer_scan`].
    pub fn answer_scan_at(&mut self, index: usize, chosen: Option<&str>) {
        let Some(paths) = self.paths.take() else {
            if index < self.scan_all.len() {
                self.scan_all.remove(index);
            }
            return;
        };
        match versekit_core::blueprint_scan::answer_at(&paths, index, chosen) {
            Ok(()) => self.save_failed = false,
            Err(error) => self.save_error("blueprint_list.answer_scan", &error),
        }
        self.reload_have(&paths);
        self.take_scan_questions(&paths);
        self.paths = Some(paths);
    }

    /// Drops every open question of the blueprint scan; nothing goes into the collection.
    pub fn discard_scan_questions(&mut self) {
        let Some(paths) = self.paths.take() else {
            self.scan_question.clear();
            self.scan_waiting = 0;
            self.scan_asked = None;
            self.scan_all.clear();
            return;
        };
        if let Err(error) = versekit_core::blueprint_scan::discard_questions(&paths) {
            self.save_error("blueprint_list.discard_scan_questions", &error);
        }
        self.take_scan_questions(&paths);
        self.paths = Some(paths);
    }

    /// The player's answer to the question of the blueprint scan: the chosen blueprint into the collection, or none;
    /// the question goes either way.
    pub fn answer_scan(&mut self, chosen: Option<&str>) {
        let Some(paths) = self.paths.take() else {
            self.scan_question.clear();
            self.scan_waiting = 0;
            return;
        };
        match versekit_core::blueprint_scan::answer(&paths, chosen) {
            Ok(()) => self.save_failed = false,
            Err(error) => self.save_error("blueprint_list.answer_scan", &error),
        }
        self.reload_have(&paths);
        self.take_scan_questions(&paths);
        self.paths = Some(paths);
    }

    /// What one has and when it came, from the blueprints of a collection.
    fn take_collection(&mut self, data: &jsonio::Map) {
        self.have = collection::keys(data).into_iter().collect();
        self.owned = collection::names(data);
        self.received = received_by_key(collection::blueprints(data));
        self.held_names = collection::blueprints(data)
            .iter()
            .map(|(key, entry)| {
                let name = entry.get("name").and_then(Value::as_str).filter(|name| !name.is_empty());
                (key.clone(), name.unwrap_or(key).to_string())
            })
            .collect();
        self.show_held();
    }

    /// [`ListData::follow_all_setting`] with the catalog and the switch given.
    fn follow_all(&mut self, catalog: CatalogCache, all: bool, state: &mut ListState) -> bool {
        self.hide_no_way = !all;
        self.replace_catalog(catalog, state)
    }

    /// Shows `catalog` instead of the one shown; false when they are equal.
    fn replace_catalog(&mut self, mut catalog: CatalogCache, state: &mut ListState) -> bool {
        (catalog.blueprints, self.left_out) = self.part(std::mem::take(&mut catalog.blueprints));
        if catalog == self.catalog {
            return false;
        }
        let open_key = state.open.and_then(|i| self.catalog.blueprints.get(i)).map(|b| b.key.clone());
        self.catalog = catalog;
        self.derive();
        state.open = open_key.and_then(|key| self.catalog.blueprints.iter().position(|b| b.key == key));
        if state.open.is_none() {
            state.more_ways = false;
        }
        // The kind first: the offers of the others follow from it.
        for f in 0..state.picks.len() {
            let choices = filter_choices(self, &state.picks[0]);
            if !state.picks[f].is_empty() && !choices[f].iter().any(|(value, _)| *value == state.picks[f]) {
                state.picks[f].clear();
            }
        }
        true
    }

    /// Reads the farm notes again: another page may have put an item on them or struck it.
    pub fn reload_noted(&mut self) {
        let Some(paths) = &self.paths else { return };
        if let Ok(Value::Object(file)) = jsonio::read_json(&paths.app_file(FARM_FILE))
            && let Some((_, Value::Array(items))) = file.iter().find(|(k, _)| k == "merkzettel")
        {
            self.noted = items.iter().filter_map(|m| m.get("name").and_then(Value::as_str)).map(slim).collect();
        } else {
            self.noted.clear();
        }
    }

    /// Like [`ListData::load`], with the catalog given.
    pub fn load_with(paths: &Paths, catalog: CatalogCache) -> Self {
        let read = |file: &str| jsonio::read_json(&paths.app_file(file)).ok();
        // Taken before the reading: a write in between is seen at the next look.
        let seen = collection_stamp(paths);
        let held = match read(collection::FILE_NAME) {
            Some(Value::Object(map)) => map,
            _ => jsonio::Map::new(),
        };
        let watch = read(WATCH_FILE);
        let watched = match watch.as_ref().and_then(|w| w.get("namen")) {
            Some(Value::Array(names)) => names.iter().filter_map(Value::as_str).map(name_key).collect(),
            _ => HashSet::new(),
        };
        let observations = match watch.as_ref().and_then(|w| w.get("eintraege")) {
            Some(Value::Array(entries)) => entries
                .iter()
                .map(|e| Observation {
                    title: e.get("titel").and_then(Value::as_str).unwrap_or_default().to_string(),
                    patterns: match e.get("muster") {
                        Some(Value::Array(p)) => {
                            p.iter().filter_map(Value::as_str).map(|s| s.trim().to_lowercase()).collect()
                        }
                        _ => Vec::new(),
                    },
                })
                .collect(),
            _ => Vec::new(),
        };
        let noted = match read(FARM_FILE).as_ref().and_then(|h| h.get("merkzettel")) {
            Some(Value::Array(items)) => {
                items.iter().filter_map(|m| m.get("name").and_then(Value::as_str)).map(slim).collect()
            }
            _ => HashSet::new(),
        };
        let mut data = ListData::new(catalog, HashSet::new(), watched, noted);
        data.collection_seen = seen;
        data.hide_no_way = !paths.setting_bool("alle_bauplaene", false);
        data.take_collection(&held);
        data.observations = observations;
        data.watch_file = Some(paths.app_file(WATCH_FILE));
        if let Some(watch @ Value::Object(_)) = watch {
            data.watch_data = watch;
        }
        data.paths = Some(Paths::new(paths.host.clone()));
        data.read_accounts(paths);
        data
    }

    /// The data folder of the list, with own data.
    pub(crate) fn paths(&self) -> Option<&Paths> {
        self.paths.as_ref()
    }

    /// The list with a data folder of its own (tests).
    #[cfg(test)]
    pub(crate) fn with_paths(mut self, paths: Paths) -> ListData {
        self.paths = Some(paths);
        self
    }

    /// Have it or not, written at once into the collection as 4.12 does
    /// (`bestand.json`, source `hand`, with its previous version), followed
    /// by the output files in the export folder.
    fn toggle_have(&mut self, i: usize) {
        let blueprint = &self.catalog.blueprints[i];
        self.toggle_held(blueprint.key.clone(), blueprint.name.clone());
    }

    /// [`ListData::toggle_have`] by key and name, so for a blueprint without a catalog entry too.
    fn toggle_held(&mut self, key: String, name: String) {
        self.save_failed = false;
        let Some(paths) = &self.paths else {
            if self.have.remove(&key) {
                self.received.remove(&key);
            } else {
                self.received.insert(key.clone(), (export::now_unix(), "hand".to_string()));
                self.have.insert(key);
            }
            self.show_held();
            return;
        };
        let exports = FileExports { paths, version: versekit_core::edition::VERSION, clock: export::now_unix };
        let collection = Collection {
            paths,
            catalog: &NoCatalog,
            names: &NoEnglishNames,
            exports: &exports,
            clock: collection::now_text,
        };
        // Read, change and write as one step.
        let _lock = versekit_core::jsonio::lock_saves();
        // Another account: its own list, never the collection.
        if let Some(handle) = self.account.clone() {
            let mut accounts = AccountStock::load(paths);
            let had = accounts.by_handle(&handle).is_some_and(|a| collection::contains(&a.data, &name));
            if had {
                accounts.remove(&handle, &name);
            } else {
                let who = Identity { handle: Some(handle.clone()), id: None };
                accounts.add(&collection, &who, &name, "hand", None);
            }
            match accounts.save(paths) {
                Ok(()) => {
                    let data = accounts.by_handle(&handle).map(|a| a.data.clone()).unwrap_or_default();
                    let seen = file_stamp(&account_stock::path(paths));
                    self.take_collection(&data);
                    self.accounts_seen = seen;
                }
                Err(error) => self.save_error("blueprint_list.save_accounts", &error),
            }
            return;
        }
        let mut stock = collection.load();
        if collection::contains(&stock, &name) {
            collection::remove(&mut stock, &name);
        } else {
            collection.add(&mut stock, &name, "hand", None);
        }
        if collection.save(&mut stock) {
            self.take_collection(&stock);
        } else {
            self.save_error("blueprint_list.save_collection", &"the collection could not be written");
        }
    }

    /// A write that failed: the page says so (until the next write) and the
    /// error log keeps it for the error report.
    fn save_error(&mut self, label: &str, error: &dyn std::fmt::Display) {
        self.save_failed = true;
        versekit_core::errors::record(label, error);
    }

    /// On the farm notes or off, written at once into `hangar.json` as 4.12
    /// does (indent 1, no backup): a new item with count 1 and `bauen`.
    fn toggle_noted(&mut self, i: usize) {
        self.save_failed = false;
        let name = self.catalog.blueprints[i].name.trim().to_string();
        let wanted = slim(&name);
        let on = !self.noted.remove(&wanted);
        if on {
            self.noted.insert(wanted.clone());
        }
        let Some(paths) = &self.paths else { return };
        let file = paths.app_file(FARM_FILE);
        // One writer of `hangar.json` at a time; a file there that is no
        // hangar is not overwritten.
        let _lock = versekit_core::hangar::lock();
        let mut hangar = match versekit_core::hangar::read(&file) {
            Some(map) => map,
            None if std::path::Path::new(&file).exists() => {
                self.save_error("blueprint_list.save_notes", &"the farm notes file is no hangar and stays as it is");
                return;
            }
            None => versekit_core::hangar::empty(),
        };
        if !matches!(hangar.iter().find(|(k, _)| k == "merkzettel"), Some((_, Value::Array(_)))) {
            jsonio::map_set(&mut hangar, "merkzettel", Value::Array(Vec::new()));
        }
        if let Some((_, Value::Array(notes))) = hangar.iter_mut().find(|(k, _)| k == "merkzettel") {
            let same = |m: &Value| m.get("name").and_then(Value::as_str).is_some_and(|n| slim(n) == wanted);
            if on {
                if !notes.iter().any(same) {
                    notes.push(Value::Object(vec![
                        ("name".into(), Value::str(&name)),
                        ("ref".into(), Value::str("")),
                        ("anzahl".into(), Value::int(1)),
                        ("weg".into(), Value::str("bauen")),
                    ]));
                }
            } else {
                notes.retain(|m| !same(m));
            }
        }
        if !versekit_core::hangar::write(&file, &hangar) {
            self.save_error("blueprint_list.save_notes", &"the farm notes could not be written");
        }
    }

    /// Writes the watch list as 4.12 does (`json.dump`, indent 1, no
    /// backup file); the sample writes nothing.
    fn save_watchlist(&mut self) {
        let Some(file) = &self.watch_file else { return };
        self.save_failed = false;
        let text = jsonio::dumps(&self.watch_data, Some(1), false);
        if let Err(error) = jsonio::write_text_atomic(file, &text, jsonio::Newline::Native) {
            let file = file.clone();
            self.save_error("blueprint_list.save_watch_list", &format!("{file}: {error}"));
        }
    }

    /// The list of a field of the watch list file, created if missing.
    fn watch_list_mut(&mut self, field: &str) -> &mut Vec<Value> {
        if !matches!(self.watch_data, Value::Object(_)) {
            self.watch_data = Value::Object(Vec::new());
        }
        let Value::Object(map) = &mut self.watch_data else { unreachable!("made an object above") };
        if !matches!(map.iter().find(|(k, _)| k == field), Some((_, Value::Array(_)))) {
            jsonio::map_set(map, field, Value::Array(Vec::new()));
        }
        match map.iter_mut().find(|(k, _)| k == field) {
            Some((_, Value::Array(items))) => items,
            _ => unreachable!("set above"),
        }
    }

    /// Star on or off, written at once. Off also drops the observations
    /// whose pattern meets the blueprint, as 4.12 does.
    fn toggle_watch(&mut self, i: usize) {
        let (key, name) = (self.catalog.blueprints[i].key.clone(), self.catalog.blueprints[i].name.clone());
        if self.watched.remove(&key) {
            self.watch_list_mut("namen").retain(|n| n.as_str().is_none_or(|n| name_key(n) != key));
            let meets = |o: &Observation| o.patterns.iter().any(|p| at_word_bounds(&key, p));
            let dropped: Vec<String> = self.observations.iter().filter(|o| meets(o)).map(|o| o.title.clone()).collect();
            self.observations.retain(|o| !meets(o));
            self.watch_list_mut("eintraege")
                .retain(|e| !dropped.iter().any(|t| e.get("titel").and_then(Value::as_str) == Some(t.as_str())));
        } else {
            self.watched.insert(key);
            self.watch_list_mut("namen").push(Value::str(name.trim()));
        }
        self.save_watchlist();
    }

    /// Drops own observation `k`, written at once.
    fn drop_observation(&mut self, k: usize) {
        if k >= self.observations.len() {
            return;
        }
        let title = self.observations.remove(k).title;
        let entries = self.watch_list_mut("eintraege");
        if let Some(at) = entries.iter().position(|e| e.get("titel").and_then(Value::as_str) == Some(title.as_str())) {
            entries.remove(at);
        }
        self.save_watchlist();
    }

    /// Made-up contents for the preview to pass on: the kinds of the game,
    /// sizes, grades and classes only where the game has them.
    pub fn sample() -> Self {
        let catalog = sample_catalog();
        let have =
            catalog.blueprints.iter().enumerate().filter(|(i, _)| i % 3 != 0).map(|(_, b)| b.key.clone()).collect();
        let watched = catalog.blueprints.iter().step_by(11).map(|b| b.key.clone()).collect();
        let noted = catalog.blueprints.iter().step_by(17).map(|b| slim(&b.name)).collect();
        let mut data = ListData::new(catalog, have, watched, noted);
        // Made-up receipt times spread over about six weeks, from every source.
        let now = export::now_unix();
        data.received = data
            .catalog
            .blueprints
            .iter()
            .enumerate()
            .filter(|(i, _)| i % 3 != 0)
            .map(|(i, b)| {
                let source = ["log", "hand", "basetool", "import", "start", "nachlese", "launcher"][i % 7];
                (b.key.clone(), (now - ((i as i64 * 53) % 1000) * 3600, source.to_string()))
            })
            .collect();
        data.sample = true;
        data.add_sample_scans(now);
        data
    }

    /// Made-up scans at the crafting terminal for the sample page: two open questions, each with a drawn strip of
    /// the screen, and the last scans of every outcome. Nothing of a real scan.
    fn add_sample_scans(&mut self, now: i64) {
        use versekit_core::blueprint_scan::{Question, ScanEntry};
        let name = |at: usize| self.catalog.blueprints.get(at).map(|b| b.name.clone()).unwrap_or_default();
        let (first, second, third, fourth) = (name(4), name(5), name(40), name(41));
        // What the reader made of the strip: a letter or two wrong, as an unsure read looks.
        let garbled = |text: &str| text.replacen('i', "l", 1).replacen('e', "c", 1);
        self.scan_all = vec![
            Question {
                candidates: vec![first.clone(), second.clone()],
                at: now - 11 * 60,
                read: garbled(&first),
                picture: Some(sample_scan_picture(0)),
            },
            Question {
                candidates: vec![third.clone(), fourth],
                at: now - 4 * 60,
                read: garbled(&third),
                picture: Some(sample_scan_picture(1)),
            },
        ];
        self.scans = vec![
            ScanEntry { at: now - 4 * 60, what: "frage".into(), name: third },
            ScanEntry { at: now - 11 * 60, what: "frage".into(), name: first },
            ScanEntry { at: now - 35 * 60, what: "erfasst".into(), name: name(7) },
            ScanEntry { at: now - 52 * 60, what: "schon".into(), name: name(12) },
            ScanEntry { at: now - 80 * 60, what: "keiner".into(), name: String::new() },
        ];
        self.scan_waiting = 1;
        self.scan_asked = self.scan_all.first().cloned();
        self.scan_question = self.scan_all.first().map(|q| q.candidates.clone()).unwrap_or_default();
    }

    /// Per kind category: (key, name, have, total), in the order of the kind filter.
    pub fn progress(&self) -> Vec<(String, String, usize, usize)> {
        let mut per: HashMap<&str, (usize, usize)> = HashMap::new();
        for (blueprint, (category, _)) in self.catalog.blueprints.iter().zip(&self.categories) {
            let entry = per.entry(category.as_str()).or_default();
            entry.1 += 1;
            if self.have.contains(&blueprint.key) {
                entry.0 += 1;
            }
        }
        let mut list: Vec<(String, String, usize, usize)> =
            per.into_iter().map(|(k, (have, total))| (k.to_string(), bp::category_name(k), have, total)).collect();
        list.sort_by_key(|(k, name, ..)| {
            (bp::TOP_CATEGORIES.iter().position(|c| c == k).unwrap_or(bp::TOP_CATEGORIES.len()), name.to_lowercase())
        });
        list
    }

    /// On the watch list: a clicked star, or a pattern of an own observation
    /// at word boundaries.
    fn is_watched(&self, blueprint: &Blueprint) -> bool {
        self.watched.contains(&blueprint.key)
            || self.observations.iter().any(|o| o.patterns.iter().any(|p| at_word_bounds(&blueprint.key, p)))
    }
}

/// When and from where each entry of a collection came, by key; entries without a readable time are left out.
fn received_by_key(entries: &[(String, Value)]) -> HashMap<String, (i64, String)> {
    overview::received(entries).into_iter().map(|r| (r.key, (r.at, r.source))).collect()
}

/// Does `pattern` stand in `text` with no letter or digit right before or after it?
fn at_word_bounds(text: &str, pattern: &str) -> bool {
    if pattern.is_empty() {
        return false;
    }
    let edge = |c: Option<char>| !c.is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    text.match_indices(pattern)
        .any(|(at, _)| edge(text[..at].chars().next_back()) && edge(text[at + pattern.len()..].chars().next()))
}

/// What the list is set to.
#[derive(Default)]
pub struct ListState {
    pub search: String,
    /// Index into `STATES`.
    pub state: usize,
    /// Picked value per filter: kind, subkind, class, size, source, grade, patch
    /// (empty = all).
    pub picks: [String; 7],
    /// Only the blueprints one received in this period (the list then stands flat, newest first).
    pub period: Period,
    /// Only the blueprints of this contract (from the contract overview).
    pub contract: Option<String>,
    /// The keys of the contract's blueprints when a jump brought them: a
    /// title from the game (with the place filled in) is not the one in the
    /// catalog (with a placeholder), so the list filters by these.
    pub contract_keys: Option<BTreeSet<String>>,
    /// The blueprint whose row is open (index into the catalog).
    pub open: Option<usize>,
    /// The open row and its blueprint as last drawn: what keeps it open when rows come or go.
    open_was: Option<(usize, String)>,
    /// The further ways of the open row are unfolded.
    pub more_ways: bool,
    /// Height of the open row's detail, measured on the frame before.
    detail_height: f32,
    /// The first blueprint the list showed in the last frame (index into the catalog).
    shown_first: Option<usize>,
    /// A jump to the top is due (search or filter changed).
    to_top: bool,
    /// Where a jump into the list came from, shown with ✕ to loosen it.
    pub jump: Option<String>,
    /// Only blueprints of this kind, by its readable name (a jump from the progress).
    pub kind: Option<String>,
    /// The blueprint whose crafting page was asked for; the window takes it.
    pub craft_jump: Option<String>,
    /// The blueprints (by key) that have a recipe on the crafting page: only
    /// those get the button to it. Set by the window.
    pub craftable: std::sync::Arc<HashSet<String>>,
    /// A blueprint of the scans view was clicked: it stands in the search, the window goes to the list.
    pub jump_from_scans: bool,
}

/// Where a jump into the list leads.
pub enum ListJump {
    /// A category of the kind filter.
    Category(String),
    /// A kind by its readable name, as the progress groups them.
    Kind(String),
    /// The blueprints of one contract: its title and the keys of its blueprints.
    Contract(String, BTreeSet<String>),
    /// The blueprints received in a period.
    Received(Period),
}

impl ListState {
    /// Something narrows the list: search, state toggle, a filter or a jump.
    pub fn is_narrowed(&self) -> bool {
        !self.search.trim().is_empty()
            || self.state != 0
            || self.contract.is_some()
            || self.kind.is_some()
            || self.period != Period::All
            || self.picks.iter().any(|p| !p.is_empty())
    }

    /// Keeps the open row on its blueprint after rows came or went; closed when that one is gone.
    fn keep_open(&mut self, data: &ListData) {
        let Some((at, key)) = &self.open_was else { return };
        if self.open != Some(*at) || data.catalog.blueprints.get(*at).is_some_and(|b| b.key == *key) {
            return;
        }
        self.open = data.catalog.blueprints.iter().position(|b| b.key == *key);
        self.open_was = self.open.map(|i| (i, key.clone()));
        if self.open.is_none() {
            self.more_ways = false;
        }
    }

    /// Back to all blueprints; the open row stays open.
    pub fn reset(&mut self) {
        *self = ListState { open: self.open, to_top: true, ..ListState::default() };
    }

    /// Opens the row of the first blueprint the list showed in the last frame, as a click on it does. Whether
    /// there was one.
    pub fn choose_first(&mut self) -> bool {
        self.open = self.shown_first;
        self.open.is_some()
    }

    /// A category was picked in the kind filter: it replaces a jump to a kind of the progress (both kept, the list
    /// would show what lies in both, mostly nothing, while the menu counts the category) and the subcategory of
    /// the category before. A contract stays and keeps the label that loosens it.
    pub fn category_picked(&mut self) {
        self.picks[1].clear();
        self.kind = None;
        if self.contract.is_none() {
            self.jump = None;
        }
    }

    /// Opens the list on what `to` names, as a jump from `from`.
    pub fn jump(&mut self, to: ListJump, from: String) {
        let mut state = ListState { jump: Some(from), to_top: true, ..ListState::default() };
        match to {
            ListJump::Category(key) => state.picks[0] = key,
            ListJump::Kind(kind) => state.kind = Some(kind),
            ListJump::Contract(title, keys) => {
                state.contract = Some(title);
                state.contract_keys = Some(keys);
            }
            ListJump::Received(period) => state.period = period,
        }
        *self = state;
    }
}

/// Sub-line of a row: class, size and grade where they mean something for
/// that kind, then the manufacturer.
fn sub_line(data: &ListData, blueprint: &Blueprint) -> String {
    let kind = bp::blueprint_kind(blueprint);
    let mut parts: Vec<String> = Vec::new();
    if let Some(class) = &blueprint.class {
        parts.push(class.clone());
    }
    if let Some(size) = blueprint.size.filter(|_| data.size_kinds.contains(kind)) {
        parts.push(format!("S{size}"));
    }
    if let Some(letter) =
        blueprint.grade.filter(|_| data.grade_kinds.contains(kind)).and_then(catalog_cache::grade_letter)
    {
        parts.push(letter.to_string());
    }
    parts.extend(bp::maker(blueprint, &data.makers).map(str::to_string));
    parts.join(" · ")
}

/// The id of a period in its drop-down; empty for all of them, like the all choice of the other filters.
fn period_id(period: Period) -> &'static str {
    match period {
        Period::All => "",
        Period::Today => "today",
        Period::Days7 => "7",
        Period::Days14 => "14",
        Period::Month => "month",
    }
}

/// The text key of a period's name.
pub fn period_key(period: Period) -> &'static str {
    match period {
        Period::All => "erhalten_alle",
        Period::Today => "erhalten_heute",
        Period::Days7 => "erhalten_7",
        Period::Days14 => "erhalten_14",
        Period::Month => "erhalten_monat",
    }
}

/// Is `text` the name of a period, as a jump into the list labels itself?
fn is_period_label(text: &str) -> bool {
    Period::EVERY.iter().any(|&period| text == t(period_key(period)))
}

/// The text key of the name of a source in the collection; `None` for one that is not known.
fn source_key(source: &str) -> Option<&'static str> {
    match source {
        "log" | "nachlese" => Some("erhalten_q_spiel"),
        "basetool" => Some("erhalten_q_basetool"),
        "import" => Some("erhalten_q_import"),
        "launcher" => Some("erhalten_q_launcher"),
        "hand" => Some("erhalten_q_hand"),
        "scan" => Some("erhalten_q_scan"),
        "start" => Some("erhalten_q_start"),
        _ => None,
    }
}

/// Newest receipt first; blueprints of the same second by name.
fn newest_first(data: &ListData, a: usize, b: usize) -> std::cmp::Ordering {
    let (a, b) = (&data.catalog.blueprints[a], &data.catalog.blueprints[b]);
    let at = |blueprint: &Blueprint| data.received.get(&blueprint.key).map_or(i64::MIN, |(at, _)| *at);
    at(b).cmp(&at(a)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())).then_with(|| a.key.cmp(&b.key))
}

/// When and from where blueprint `i` came, for its row: "29.10.2026 02:50 · Game"; `None` without a time.
fn received_text(data: &ListData, i: usize) -> Option<String> {
    received_text_of(data, &data.catalog.blueprints[i].key)
}

/// [`received_text`] by key.
fn received_text_of(data: &ListData, key: &str) -> Option<String> {
    let (at, source) = data.received.get(key)?;
    let when = formats::date_time(language::current(), *at as f64);
    Some(match source_key(source) {
        Some(key) => format!("{when} · {}", t(key)),
        None => when,
    })
}

/// Did blueprint `blueprint` come to the player at or after `since`?
fn received_since(data: &ListData, blueprint: &Blueprint, since: i64) -> bool {
    data.have.contains(&blueprint.key) && data.received.get(&blueprint.key).is_some_and(|(at, _)| *at >= since)
}

/// How many blueprints of the catalog the player received in each period of [`Period::EVERY`] at `now`.
fn period_counts(data: &ListData, now: i64) -> [usize; 5] {
    let unlisted = data.unlisted();
    Period::EVERY.map(|period| match period.since(now) {
        None => data.catalog.blueprints.len() + unlisted.len(),
        Some(since) => {
            data.catalog.blueprints.iter().filter(|b| received_since(data, b, since)).count()
                + unlisted.iter().filter(|(key, _)| came_since(data, key, since)).count()
        }
    })
}

/// Did the blueprint of `key` come at or after `since`?
fn came_since(data: &ListData, key: &str, since: i64) -> bool {
    data.received.get(key).is_some_and(|(at, _)| *at >= since)
}

/// Does a held blueprint without a catalog entry pass every filter except the state toggle? It has a name and a
/// time and nothing else, so any filter of the catalog leaves it out.
fn passes_unlisted(
    data: &ListData,
    state: &ListState,
    key: &str,
    name: &str,
    search: &str,
    since: Option<i64>,
) -> bool {
    state.picks.iter().all(String::is_empty)
        && state.kind.is_none()
        && state.contract.is_none()
        && state.contract_keys.is_none()
        && (search.is_empty() || name.to_lowercase().contains(search))
        && since.is_none_or(|since| came_since(data, key, since))
}

/// Does blueprint `i` pass every filter except the state toggle? `since` is where the period begins (`None`
/// for all of them).
fn passes(data: &ListData, state: &ListState, i: usize, search: &str, since: Option<i64>) -> bool {
    let blueprint = &data.catalog.blueprints[i];
    let (category, subcategory) = &data.categories[i];
    let kind = bp::blueprint_kind(blueprint);
    let [pick_kind, pick_sub, pick_class, pick_size, pick_source, pick_grade, pick_patch] = &state.picks;
    if !search.is_empty() && !bp::hits_kind(kind, search) && !bp::matches(blueprint, &data.makers, search) {
        return false;
    }
    if since.is_some_and(|since| !received_since(data, blueprint, since)) {
        return false;
    }
    if let Some(keys) = &state.contract_keys {
        if !keys.contains(&blueprint.key) {
            return false;
        }
    } else if let Some(contract) = &state.contract
        && !blueprint.ways.iter().any(|w| w.contract.trim() == contract)
    {
        return false;
    }
    if let Some(wanted) = &state.kind
        && bp::kind_readable(kind) != *wanted
    {
        return false;
    }
    (pick_kind.is_empty() || category == pick_kind)
        && (pick_sub.is_empty() || *subcategory == pick_sub)
        && (pick_class.is_empty() || blueprint.class.as_deref() == Some(pick_class.as_str()))
        && (pick_size.is_empty()
            || (data.size_kinds.contains(kind) && blueprint.size.map(|s| s.to_string()).as_deref() == Some(pick_size)))
        && (pick_grade.is_empty()
            || (data.grade_kinds.contains(kind)
                && blueprint.grade.map(|g| g.to_string()).as_deref() == Some(pick_grade)))
        && (pick_source.is_empty()
            || match pick_source.split_once(':') {
                Some(("f", faction)) => blueprint.ways.iter().any(|w| w.faction == faction),
                Some(("t", pool)) => blueprint.pool.as_deref() == Some(pool),
                _ => true,
            })
        && (pick_patch.is_empty() || blueprint.since.as_deref() == Some(pick_patch.as_str()))
}

/// The keys of the blueprints the list shows when set to `state`.
#[cfg(test)]
pub(crate) fn shown_keys(data: &ListData, state: &ListState) -> BTreeSet<String> {
    shown_keys_at(data, state, export::now_unix())
}

/// [`shown_keys`] with the clock at `now`.
#[cfg(test)]
pub(crate) fn shown_keys_at(data: &ListData, state: &ListState, now: i64) -> BTreeSet<String> {
    let search = state.search.trim().to_lowercase();
    let since = state.period.since(now);
    (0..data.catalog.blueprints.len())
        .filter(|&i| passes(data, state, i, &search, since) && fits_state(data, i, state.state))
        .map(|i| data.catalog.blueprints[i].key.clone())
        .collect()
}

/// Does blueprint `i` fit state toggle `s`?
fn fits_state(data: &ListData, i: usize, s: usize) -> bool {
    let blueprint = &data.catalog.blueprints[i];
    let have = data.have.contains(&blueprint.key);
    match s {
        1 => have,
        2 => !have,
        3 => data.is_watched(blueprint),
        4 => data.noted.contains(&slim(&blueprint.name)),
        5 => data.new_patch.as_deref().is_some_and(|patch| bp::came_with(blueprint, patch)),
        6 => !have && data.caps.contains_key(&blueprint.key),
        7 => data.org_blueprints.holders(&blueprint.key).is_some(),
        _ => true,
    }
}

/// The choices of each filter: (value, label); the first one is the all choice.
fn filter_choices(data: &ListData, picked_kind: &str) -> [Vec<(String, String)>; 7] {
    let blueprints = &data.catalog.blueprints;
    let count = |values: &mut dyn Iterator<Item = String>| {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for value in values {
            *counts.entry(value).or_default() += 1;
        }
        counts
    };
    // Kind: the groups in their order, then kinds standing alone, each with its count.
    let kinds = count(&mut data.categories.iter().map(|(c, _)| c.clone()));
    let mut kind_keys: Vec<&String> = kinds.keys().collect();
    kind_keys.sort_by_key(|k| {
        let order = bp::TOP_CATEGORIES.iter().position(|c| c == k).unwrap_or(bp::TOP_CATEGORIES.len());
        (order, bp::category_name(k).to_lowercase())
    });
    let mut kind = vec![(String::new(), t("ff_alle_arten"))];
    kind.extend(kind_keys.into_iter().map(|k| (k.clone(), format!("{} ({})", bp::category_name(k), kinds[k]))));
    // Subkind: only for the picked kind.
    let subs = count(
        &mut data.categories.iter().filter(|(c, s)| c == picked_kind && !s.is_empty()).map(|(_, s)| (*s).to_string()),
    );
    let mut sub_keys: Vec<&String> = subs.keys().collect();
    sub_keys.sort_by_key(|k| bp::subcategory_name(k).to_lowercase());
    let sub_first = if subs.is_empty() {
        t("ff_alle_unterarten")
    } else {
        tf("ff_unterart_waehlen", &[("0", Arg::from(subs.len()))])
    };
    let mut sub = vec![(String::new(), sub_first)];
    sub.extend(sub_keys.into_iter().map(|k| (k.clone(), format!("{} ({})", bp::subcategory_name(k), subs[k]))));
    // Class: the fixed ones plus what the catalog has.
    let classes = count(&mut blueprints.iter().filter_map(|b| b.class.clone()));
    let mut class_values: Vec<String> = FIXED_CLASSES.iter().map(|c| c.to_string()).collect();
    let mut extra: Vec<&String> = classes.keys().filter(|c| !class_values.contains(c)).collect();
    extra.sort();
    class_values.extend(extra.into_iter().cloned());
    let mut class = vec![(String::new(), t("ff_alle_klassen"))];
    class.extend(class_values.into_iter().map(|c| {
        let label = format!("{c} ({})", classes.get(&c).copied().unwrap_or(0));
        (c, label)
    }));
    // Size and grade: only blueprints of kinds where they vary count.
    let numbers = |fixed: &[i64], field: fn(&Blueprint) -> Option<i64>, kinds: &HashSet<String>| {
        let counts = count(
            &mut blueprints
                .iter()
                .filter(|b| kinds.contains(bp::blueprint_kind(b)))
                .filter_map(field)
                .map(|n| n.to_string()),
        );
        let mut values: Vec<i64> = fixed.to_vec();
        values.extend(counts.keys().filter_map(|k| k.parse().ok()).filter(|n| !fixed.contains(n)));
        values.sort_unstable();
        (values, counts)
    };
    let (sizes, size_counts) = numbers(&FIXED_SIZES, |b| b.size, &data.size_kinds);
    let mut size = vec![(String::new(), t("ff_alle_groessen"))];
    size.extend(sizes.into_iter().map(|n| {
        let label = format!(
            "{} ({})",
            tf("ff_groesse", &[("0", Arg::from(n))]),
            size_counts.get(&n.to_string()).copied().unwrap_or(0)
        );
        (n.to_string(), label)
    }));
    let (grades, grade_counts) = numbers(&FIXED_GRADES, |b| b.grade, &data.grade_kinds);
    let mut grade = vec![(String::new(), t("ff_alle_grade"))];
    grade.extend(grades.into_iter().map(|n| {
        let letter = catalog_cache::grade_letter(n).map_or_else(|| n.to_string(), |c| c.to_string());
        let label = format!(
            "{} ({})",
            tf("ff_grad", &[("0", Arg::from(letter.as_str()))]),
            grade_counts.get(&n.to_string()).copied().unwrap_or(0)
        );
        (n.to_string(), label)
    }));
    // Source: every faction, then every reward pool; without counts.
    let mut factions: Vec<String> =
        blueprints.iter().flat_map(|b| b.ways.iter().map(|w| w.faction.clone())).filter(|f| !f.is_empty()).collect();
    factions.sort();
    factions.dedup();
    let mut pools: Vec<String> = blueprints.iter().filter_map(|b| b.pool.clone()).collect();
    pools.sort();
    pools.dedup();
    let mut source = vec![(String::new(), t("ff_alle_quellen"))];
    source.extend(factions.into_iter().map(|f| (format!("f:{f}"), f)));
    source.extend(pools.into_iter().map(|p| (format!("t:{p}"), p)));
    // Patch: newest first, the short form unless two share it.
    let patches = bp::patches(&data.catalog);
    let mut patch = vec![(String::new(), t("ff_alle_patches"))];
    patch.extend(patches.iter().map(|(full, short, n)| {
        let twice = patches.iter().filter(|(_, s, _)| s == short).count() > 1;
        (full.clone(), format!("{} ({n})", if twice { full } else { short }))
    }));
    [kind, sub, class, size, source, grade, patch]
}

/// One drop-down filter; returns whether the pick changed.
fn choice(ui: &mut Ui, scheme: &Scheme, salt: usize, choices: &[(String, String)], picked: &mut String) -> bool {
    let before = picked.clone();
    let label = choices.iter().find(|(v, _)| v == picked).map_or_else(|| choices[0].1.clone(), |(_, l)| l.clone());
    let text =
        if picked.is_empty() { RichText::new(&label) } else { RichText::new(&label).color(color(scheme.accent)) };
    let combo = egui::ComboBox::from_id_salt(("bauplan-filter", salt)).selected_text(text).show_ui(ui, |list| {
        for (value, label) in choices {
            list.selectable_value(picked, value.clone(), label);
        }
    });
    // Named after its all choice, e.g. the all sizes text.
    widgets::name_combo(&combo.response, &choices[0].1, &label);
    *picked != before
}

/// One line of the list: a group head or a blueprint.
enum Line<'a> {
    Head(&'a Group, usize),
    Row(usize, usize),
    /// The head over the blueprints without a catalog entry, with their number.
    UnlistedHead(usize),
    /// One of them: its place in the list of them and in the striping.
    Unlisted(usize, usize),
}

/// Draws the list. Clicks on check, star and diamond change `data` (the
/// caller saves).
/// What a page says when there is no catalog to show and none is being
/// built: no game data and no scmdb to be had.
pub fn no_catalog(ui: &mut Ui, scheme: &Scheme) {
    widgets::empty_state(ui, scheme, "scan-search", &t("kein_katalog"));
    ui.label(RichText::new(t("kat_fehlt_hilfe")).small().color(color(scheme.sub)));
}

/// What a page of the catalog says while there is nothing to list: that the
/// catalog is being built, or that there is none. `false` (and nothing
/// drawn) when the catalog holds blueprints.
pub fn empty_notice(ui: &mut Ui, scheme: &Scheme, data: &ListData) -> bool {
    if !data.catalog.blueprints.is_empty() {
        return false;
    }
    if data.is_building() || data.progress.seen().is_some() {
        widgets::empty_state(ui, scheme, "clock", &t("kat_baut"));
        if let Some(seen) = data.build_progress() {
            crate::catalog_progress::block(ui, scheme, seen);
        }
        let waits = data.progress.seen().is_some_and(|seen| seen.waiting);
        let (hint, reason) = wait_hint(data, ui.ctx());
        if waits || reason {
            // What the build waits for stands out: the catalogue is read once the game is closed.
            crate::catalog_progress::waiting_line(ui, scheme, &t("kat_wartet_spiel"));
        }
        ui.label(RichText::new(hint).small().color(color(scheme.sub)));
    } else {
        no_catalog(ui, scheme);
        build_ended_line(ui, scheme, data);
    }
    owned_without_catalog(ui, scheme, data);
    true
}

/// The line over a shown list while the catalogue is rebuilt (how far it is), else how the last build ended.
fn build_state_line(ui: &mut Ui, scheme: &Scheme, data: &ListData) {
    if let Some(seen) = data.progress.seen() {
        if seen.waiting {
            crate::catalog_progress::waiting_line(ui, scheme, &t("kat_wartet_spiel"));
        } else {
            crate::catalog_progress::strip(ui, scheme, seen);
        }
    } else {
        build_ended_line(ui, scheme, data);
    }
}

/// How the last build of the list's own ended, for a few seconds.
fn build_ended_line(ui: &mut Ui, scheme: &Scheme, data: &ListData) {
    if let Some(ended) = &data.ended {
        crate::catalog_progress::ended(ui, scheme, ended);
    }
}

/// What the build of the catalog waits for, as the hint under "is being built": the game that has to be closed, the
/// launcher that has to finish; else the plain "takes a moment".
fn wait_hint(data: &ListData, ctx: &egui::Context) -> (String, bool) {
    let reason = data.paths().and_then(|paths| {
        let archive: Option<std::path::PathBuf> = data
            .follow
            .as_ref()
            .and_then(|follow| follow.archive.clone())
            .or_else(|| paths.archive_file().map(Into::into));
        // Nothing is said about the game before the first answer of the look beside the window.
        let seen = data.game_look.get(ctx.input(|i| i.time), paths, Some(ctx));
        let game = seen.is_some_and(|s| !versekit_core::archive_lock::may_read_seen(paths, s.process, s.state));
        let patching = archive.is_some_and(|archive| versekit_core::launcher_log::patching(paths, &archive));
        versekit_core::archive_lock::reason_of(game, patching)
    });
    let game = matches!(reason, Some(versekit_core::archive_lock::WaitReason::GameRunning));
    (t(wait_hint_key(reason)), game)
}

/// The text key of the hint for what is waited for.
fn wait_hint_key(reason: Option<versekit_core::archive_lock::WaitReason>) -> &'static str {
    use versekit_core::archive_lock::WaitReason;
    match reason {
        Some(WaitReason::GameRunning) => "s_vk_wartet_spiel",
        Some(WaitReason::LauncherPatching) => "s_vk_wartet_launcher",
        None => "kat_baut_hilfe",
    }
}

/// Behind a count of the blueprints held: how many of them the catalog has no entry for, their names on hover.
/// Nothing without any.
pub(crate) fn outside_note(ui: &mut Ui, scheme: &Scheme, data: &ListData) {
    account_note(ui, scheme, data.account.as_deref());
    let names = data.count().without_entry;
    if !names.is_empty() {
        let key = if names.len() == 1 { "s_bp_davon_ohne_katalog_1" } else { "s_bp_davon_ohne_katalog" };
        ui.label(RichText::new(tf(key, &[("0", Arg::from(names.len()))])).color(color(scheme.sub)))
            .on_hover_text(names.join("\n"));
    }
}

/// Behind a count of the blueprints held: whose they are, where it is another account than the own one.
pub(crate) fn account_note(ui: &mut Ui, scheme: &Scheme, account: Option<&str>) {
    if let Some(handle) = account {
        ui.label(RichText::new(tf("s_bp_konto_an_zahl", &[("0", Arg::from(handle))])).color(color(scheme.gold)));
    }
}

/// How many names of the collection the page shows while there is no catalog.
const OWNED_SHOWN: usize = 300;

/// The blueprints of the collection by name, marked "not in the catalog", while there is no catalog to list them in
/// (it is being built, or none can be had): what one has collected does not vanish from the page.
fn owned_without_catalog(ui: &mut Ui, scheme: &Scheme, data: &ListData) {
    if data.owned.is_empty() {
        return;
    }
    ui.add_space(12.0);
    ui.label(
        RichText::new(tf("s_vk_eigene_kopf", &[("0", Arg::from(data.owned.len()))]))
            .strong()
            .color(color(scheme.accent)),
    );
    let mark = t("s_be_nicht_kat");
    crate::widgets::scroll_area(
        ui,
        scheme,
        egui::ScrollArea::vertical().id_salt("owned-without-catalog").auto_shrink([false, false]),
        |list| {
            for name in data.owned.iter().take(OWNED_SHOWN) {
                list.label(RichText::new(format!("{name} · {mark}")).color(color(scheme.sub)));
            }
            if data.owned.len() > OWNED_SHOWN {
                let more = tf("s_vk_eigene_mehr", &[("0", Arg::from(data.owned.len() - OWNED_SHOWN))]);
                list.label(RichText::new(more).small().color(color(scheme.sub)));
            }
        },
    );
}

/// `13:53` for a Unix time, empty where it is not known.
fn clock(at: i64) -> String {
    versekit_core::formats::local_time(at).map_or(String::new(), |time| format!("{:02}:{:02}", time.hour, time.minute))
}

/// The picture of a question in the table of the scans view: scaled to fill this box in points, keeping its shape.
const QUESTION_PICTURE: egui::Vec2 = egui::vec2(360.0, 90.0);

/// The picture of a question while the pointer is on it: scaled to fill this box in points, keeping its shape.
const QUESTION_PICTURE_LARGE: egui::Vec2 = egui::vec2(900.0, 260.0);

/// The column of the text read in the table of the scans view, at most this wide in points.
const READ_COLUMN: f32 = 220.0;

/// The words of the outcome of a scan as the table of the last scans shows it.
fn scan_outcome(what: &str) -> String {
    t(match what {
        "erfasst" => "s_bpscan_z_erfasst",
        "schon" => "s_bpscan_z_schon",
        "frage" => "s_bpscan_z_frage",
        _ => "s_bpscan_z_keiner",
    })
}

/// The space between two columns of the tables of the scans.
pub(crate) const GRID_GAP: f32 = 14.0;

/// The columns of a grid whose heads stand apart from it, so that they can stay while the rows scroll: each column is
/// as wide as its head or its widest cell of the frame before, whichever is more.
pub(crate) struct GridColumns {
    id: egui::Id,
    /// The widths as measured last.
    kept: Vec<f32>,
    /// The widths this frame finds.
    seen: Vec<f32>,
}

impl GridColumns {
    /// The columns of the table `salt` with the words of its heads.
    pub(crate) fn new(ui: &Ui, salt: &str, heads: &[String]) -> GridColumns {
        let id = ui.make_persistent_id(("grid-columns", salt));
        let seen: Vec<f32> = heads
            .iter()
            .map(|head| {
                widgets::one_line_width(ui, RichText::new(head).strong(), egui::TextStyle::Body)
                    .max(ui.spacing().interact_size.x)
            })
            .collect();
        let kept = ui.data(|d| d.get_temp::<Vec<f32>>(id)).filter(|kept| kept.len() == seen.len());
        GridColumns { id, kept: kept.unwrap_or_else(|| seen.clone()), seen }
    }

    /// The row of the heads, each over its column.
    pub(crate) fn heads(&self, ui: &mut Ui, scheme: &Scheme, heads: &[String]) {
        ui.horizontal(|row| {
            row.spacing_mut().item_spacing.x = GRID_GAP;
            let height = row.spacing().interact_size.y;
            for (head, &width) in heads.iter().zip(&self.kept) {
                row.allocate_ui_with_layout(egui::vec2(width, height), Layout::left_to_right(Align::Center), |cell| {
                    cell.set_min_width(width);
                    let words = RichText::new(head).strong().color(color(scheme.sub));
                    cell.add(egui::Label::new(words).wrap_mode(egui::TextWrapMode::Extend));
                });
            }
        });
    }

    /// The cell of the grid in the column `at`; `add` gives the response of what it drew.
    pub(crate) fn cell(&mut self, grid: &mut Ui, at: usize, add: impl FnOnce(&mut Ui) -> egui::Response) {
        let kept = self.kept[at];
        // The least width is set before the content: after it, it would come on top of the content.
        let drawn = grid
            .scope(|cell| {
                cell.set_min_width(kept);
                add(cell).rect.width()
            })
            .inner;
        self.seen[at] = self.seen[at].max(drawn);
    }

    /// Keeps the widths found for the next frame.
    pub(crate) fn keep(self, ui: &Ui) {
        if self.seen.iter().zip(&self.kept).any(|(seen, kept)| (seen - kept).abs() > 0.5) {
            ui.data_mut(|d| d.insert_temp(self.id, self.seen));
            ui.ctx().request_repaint();
        }
    }
}

/// The scans view of the blueprint list: the open questions of the blueprint scan as a table (time, the part of
/// the screen with the name, what was read, a button per candidate and one for none of them) and the last scans as a
/// table (time, blueprint, outcome); a click on a scanned blueprint looks for it in the list.
pub fn show_scans(ui: &mut Ui, scheme: &Scheme, data: &mut ListData, state: &mut ListState) {
    let mut chosen: Option<(usize, Option<String>)> = None;
    let mut discard = false;
    crate::widgets::scroll_area(
        ui,
        scheme,
        egui::ScrollArea::vertical().id_salt("bauplan-scans").auto_shrink([false, false]),
        |ui| {
            widgets::card_title(ui, scheme, &t("s_bpscan_fragen_kopf"));
            if data.scan_all.is_empty() {
                ui.label(RichText::new(t("s_bpscan_keine_fragen")).color(color(scheme.sub)));
            } else {
                ui.label(RichText::new(t("s_bpscan_frage")).color(color(scheme.sub)));
                ui.add_space(4.0);
                let heads = ["s_bpscan_sp_zeit", "s_bpscan_sp_bild", "s_bpscan_sp_gelesen", "s_bpscan_sp_wahl"].map(t);
                let mut columns = GridColumns::new(ui, "bauplan-fragen", &heads);
                crate::scrolling::pinned_head(
                    ui,
                    scheme,
                    "bauplan-fragen",
                    scheme.bg,
                    &mut columns,
                    |head, columns| columns.heads(head, scheme, &heads),
                    |body, columns, ()| {
                        let grid = egui::Grid::new("bauplan-fragen").num_columns(4).striped(true).start_row(1);
                        grid.spacing([GRID_GAP, 8.0]).show(body, |grid| {
                            for (i, asked) in data.scan_all.iter().enumerate() {
                                columns.cell(grid, 0, |cell| cell.label(clock(asked.at)));
                                columns.cell(grid, 1, |cell| match &asked.picture {
                                    Some(picture) => {
                                        let uri =
                                            format!("bytes://bauplan-frage/{}-{i}-{}.png", asked.at, picture.len());
                                        let image = egui::Image::from_bytes(uri, picture.clone());
                                        cell.add(image.clone().fit_to_exact_size(QUESTION_PICTURE)).on_hover_ui(|tip| {
                                            tip.add(image.fit_to_exact_size(QUESTION_PICTURE_LARGE));
                                        })
                                    }
                                    None => cell.label("–"),
                                });
                                columns.cell(grid, 2, |cell| {
                                    cell.vertical(|cell| {
                                        cell.set_max_width(READ_COLUMN);
                                        let read = RichText::new(&asked.read).color(color(scheme.sub));
                                        cell.add(egui::Label::new(read).wrap());
                                    })
                                    .response
                                });
                                columns.cell(grid, 3, |cell| {
                                    cell.vertical(|cell| {
                                        for name in &asked.candidates {
                                            let button = widgets::Button::new(name, ButtonKind::Normal, scheme);
                                            if cell.add(button).clicked() {
                                                chosen = Some((i, Some(name.clone())));
                                            }
                                        }
                                        let word = t("s_bpscan_keiner_davon");
                                        let button = widgets::Button::new(&word, ButtonKind::Normal, scheme);
                                        if cell.add(button).clicked() {
                                            chosen = Some((i, None));
                                        }
                                    })
                                    .response
                                });
                                grid.end_row();
                            }
                        });
                    },
                );
                columns.keep(ui);
                ui.add_space(6.0);
                let word = t("s_bpscan_alle_verwerfen");
                discard = ui.add(widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("x")).clicked();
            }
            ui.add_space(18.0);
            widgets::card_title(ui, scheme, &t("s_bpscan_zuletzt"));
            if data.scans.is_empty() {
                ui.label(RichText::new(t("s_bpscan_keine_scans")).color(color(scheme.sub)));
                return;
            }
            let heads = ["s_bpscan_sp_zeit", "s_bpscan_sp_bauplan", "s_bpscan_sp_ergebnis"].map(t);
            let mut columns = GridColumns::new(ui, "bauplan-scans", &heads);
            crate::scrolling::pinned_head(
                ui,
                scheme,
                "bauplan-scans",
                scheme.bg,
                &mut columns,
                |head, columns| columns.heads(head, scheme, &heads),
                |body, columns, ()| {
                    let grid = egui::Grid::new("bauplan-scans").num_columns(3).striped(true).start_row(1);
                    grid.spacing([GRID_GAP, 4.0]).show(body, |grid| {
                        for scan in &data.scans {
                            columns.cell(grid, 0, |cell| cell.label(clock(scan.at)));
                            columns.cell(grid, 1, |cell| {
                                if scan.name.is_empty() {
                                    return cell.label("–");
                                }
                                let button = cell.add(widgets::Button::new(&scan.name, ButtonKind::Normal, scheme));
                                if button.clicked() {
                                    state.reset();
                                    state.search = scan.name.clone();
                                    state.jump_from_scans = true;
                                }
                                button
                            });
                            columns.cell(grid, 2, |cell| cell.label(scan_outcome(&scan.what)));
                            grid.end_row();
                        }
                    });
                },
            );
            columns.keep(ui);
        },
    );
    if discard {
        data.discard_scan_questions();
    } else if let Some((index, chosen)) = chosen {
        data.answer_scan_at(index, chosen.as_deref());
    }
}

pub fn show(ui: &mut Ui, scheme: &Scheme, data: &mut ListData, state: &mut ListState) {
    show_at(ui, scheme, data, state, export::now_unix());
}

/// „Account: <own> · <other>“ above the list, only where the logs hold a second account: the list shows the
/// blueprints of the account chosen. The own one is the collection the Basetool sync and the counts follow.
fn account_switch(ui: &mut Ui, scheme: &Scheme, data: &mut ListData) {
    if data.accounts.is_empty() || data.paths.is_none() {
        return;
    }
    let own_hint = match &data.own_handle {
        Some(handle) => tf("s_bp_konto_hover", &[("0", Arg::from(handle.as_str()))]),
        None => t("s_bp_konto_eigen_hover"),
    };
    let own_word = data.own_handle.clone().unwrap_or_else(|| t("s_bp_konto_eigen"));
    let mut accounts: Vec<(Option<String>, String, String)> = vec![(None, own_word, own_hint)];
    accounts.extend(data.accounts.iter().enumerate().map(|(n, (handle, _))| {
        let channel = data.account_channels.get(n).and_then(Option::as_deref);
        let (word, hint) = account_label(handle, channel);
        (Some(handle.clone()), word, hint)
    }));
    let mut chosen = None;
    // One row of buttons side by side, all on the same line; the chosen one is the strong one.
    ui.horizontal_wrapped(|row| {
        row.label(RichText::new(t("s_bp_konto")).color(color(scheme.sub)));
        for (handle, word, hint) in &accounts {
            let on = data.account == *handle;
            let kind = if on { ButtonKind::Strong } else { ButtonKind::Normal };
            let key = if on { "s_bp_konto_gewaehlt" } else { "s_bp_konto_name" };
            let spoken = tf(key, &[("0", Arg::from(word.as_str()))]);
            let clicked =
                row.add(widgets::Button::new(word, kind, scheme).spoken(&spoken)).on_hover_text(hint).clicked();
            if clicked && !on {
                chosen = Some(handle.clone());
            }
        }
    });
    if let Some(handle) = chosen {
        data.choose_account(handle);
    }
    ui.add_space(4.0);
}

/// The text of the button of another account and its hover text: the handle, with the test channel after it where
/// the account was seen in that channel only (it has the handle of the own account, so the channel tells them apart).
pub fn account_label(handle: &str, channel: Option<&str>) -> (String, String) {
    match channel {
        Some(channel) => (
            format!("{handle} ({channel})"),
            tf("s_bp_konto_kanal_hover", &[("0", Arg::from(handle)), ("1", Arg::from(channel))]),
        ),
        None => (handle.to_string(), tf("s_bp_konto_hover", &[("0", Arg::from(handle))])),
    }
}

/// [`show`] with the clock at `now`, the seconds of the periods are counted from.
pub fn show_at(ui: &mut Ui, scheme: &Scheme, data: &mut ListData, state: &mut ListState, now: i64) {
    if empty_notice(ui, scheme, data) {
        return;
    }
    if data.save_failed {
        ui.label(RichText::new(t("s_bp_speichern_fehler")).color(color(scheme.red_text())));
    }
    account_switch(ui, scheme, data);
    build_state_line(ui, scheme, data);
    state.keep_open(data);
    let entries = data.catalog.blueprints.len();
    let count = data.count();
    let (mine, total) = (count.total, count.of(entries));
    let share = (100.0 * mine as f64 / total.max(1) as f64).round_ties_even().min(100.0) as i64;
    ui.horizontal_wrapped(|row| {
        let line = tf("von_gesamt", &[("0", Arg::from(mine)), ("1", Arg::from(total)), ("2", Arg::from(share))]);
        row.label(RichText::new(line).color(color(scheme.sub)));
        outside_note(row, scheme, data);
    });

    // Search and filters stay while the list scrolls below them.
    let mut both = (data, state);
    crate::scrolling::pinned_head(
        ui,
        scheme,
        "bauplan-liste",
        scheme.bg,
        &mut both,
        |head, both| list_head(head, scheme, both.0, both.1, total, now),
        |body, both, passing| list_rows(body, scheme, both.0, both.1, passing),
    );
}

/// What the head of the list hands to its rows: the blueprints that pass, the held ones without a catalog entry and
/// which of those pass.
struct Passing {
    shown: Vec<usize>,
    unlisted: Vec<(String, String)>,
    shown_unlisted: Vec<usize>,
}

/// What stays above the list: the search, the toggles and the filters with the count of the hits.
fn list_head(
    ui: &mut Ui,
    scheme: &Scheme,
    data: &mut ListData,
    state: &mut ListState,
    total: usize,
    now: i64,
) -> Passing {
    let entries = data.catalog.blueprints.len();

    // Search: blueprint, contract, manufacturer, class, grade, size.
    let width = ui.available_width();
    if widgets::search_field(ui, &mut state.search, &t("s_bp_suche_platz"), scheme, width).changed() {
        state.to_top = true;
        state.contract = None;
        state.contract_keys = None;
    }
    let search = state.search.trim().to_lowercase();
    if search.chars().count() >= CONTRACT_SEARCH_MIN {
        let contracts = bp::contracts_with(&data.catalog, &search, CONTRACTS_SHOWN);
        if !contracts.is_empty() {
            ui.label(
                RichText::new(tf("s_bp_auftrag_kopf", &[("0", Arg::from(state.search.trim()))]))
                    .strong()
                    .color(color(scheme.accent)),
            );
            for (title, n) in &contracts {
                let on = state.contract.as_deref() == Some(title.as_str());
                let text = tf("s_bp_auftrag_zeile", &[("0", Arg::from(title.as_str())), ("1", Arg::from(*n))]);
                if widgets::list_row(ui, scheme, on, &text).clicked() {
                    state.contract = if on { None } else { Some(title.clone()) };
                    state.contract_keys = None;
                    state.to_top = true;
                }
            }
            ui.label(RichText::new(t("s_bp_auftrag_klick")).small().color(color(scheme.sub)));
        }
    }

    // State toggles with counts over the other filters.
    let since = state.period.since(now);
    let passing: Vec<usize> = (0..entries).filter(|&i| passes(data, state, i, &search, since)).collect();
    let unlisted = data.unlisted();
    let passing_unlisted: Vec<usize> = (0..unlisted.len())
        .filter(|&k| passes_unlisted(data, state, &unlisted[k].0, &unlisted[k].1, &search, since))
        .collect();
    // They are held: they stand under "all" and "mine".
    let unlisted_in = |s: usize| if s <= 1 { passing_unlisted.len() } else { 0 };
    let mut words: Vec<String> = STATES.iter().map(|k| t(k)).collect();
    // The state „new in the game“ names its patch.
    if let Some(patch) = &data.new_patch {
        words[5] = tf("filter_neu_patch", &[("0", Arg::from(patch.as_str()))]);
    }
    // The state "the org has it" is there only while an org shows its blueprints.
    if !data.org_blueprints.is_empty() {
        words.push(t("s_od_filter_orga"));
    }
    if state.state >= words.len() {
        state.state = 0;
    }
    let counts: Vec<(&str, usize)> = words
        .iter()
        .enumerate()
        .map(|(s, w)| (w.as_str(), passing.iter().filter(|&&i| fits_state(data, i, s)).count() + unlisted_in(s)))
        .collect();
    // The reset button stands in the page head ([`ListState::reset`]).
    let narrowed = state.is_narrowed();
    if widgets::count_toggles(ui, scheme, &counts, &mut state.state) {
        state.to_top = true;
    }
    if state.state == 6 {
        ui.label(RichText::new(t("deckel_warnung")).color(color(scheme.gold)));
    }
    if let Some(from) = state.jump.clone() {
        ui.horizontal(|row| {
            if widgets::jump_filter(row, scheme, &from) {
                state.jump = None;
                state.picks[0].clear();
                state.picks[1].clear();
                if is_period_label(&from) {
                    state.period = Period::All;
                }
                state.kind = None;
                state.contract = None;
                state.contract_keys = None;
            }
        });
    }

    // The filters; a filter with only the all choice is left out. The counter at the right.
    let choices = filter_choices(data, &state.picks[0]);
    let mut shown: Vec<usize> = passing.iter().copied().filter(|&i| fits_state(data, i, state.state)).collect();
    // A period lists flat, the newest first.
    if state.period != Period::All {
        shown.sort_by(|&a, &b| newest_first(data, a, b));
    }
    state.shown_first = shown.first().copied();
    let shown_unlisted = if unlisted_in(state.state) == 0 { Vec::new() } else { passing_unlisted };
    ui.horizontal_wrapped(|row| {
        for (f, options) in choices.iter().enumerate() {
            if options.len() <= 1 || (f == 1 && state.picks[0].is_empty()) {
                continue;
            }
            if choice(row, scheme, f, options, &mut state.picks[f]) {
                state.to_top = true;
                if f == 0 {
                    state.category_picked();
                }
            }
        }
        // The period: only where something came with a time, or while one is picked.
        if !data.received.is_empty() || state.period != Period::All {
            let counts = period_counts(data, now);
            let options: Vec<(String, String)> = Period::EVERY
                .iter()
                .zip(counts)
                .map(|(&period, n)| {
                    let name = t(period_key(period));
                    (period_id(period).to_string(), if period == Period::All { name } else { format!("{name} ({n})") })
                })
                .collect();
            let mut picked = period_id(state.period).to_string();
            if choice(row, scheme, state.picks.len(), &options, &mut picked) {
                state.period = Period::EVERY.into_iter().find(|&p| period_id(p) == picked).unwrap_or_default();
                state.to_top = true;
                // The label of a jump to a period no longer says what the list shows.
                if state.jump.as_deref().is_some_and(is_period_label) {
                    state.jump = None;
                }
            }
        }
        let count = if narrowed {
            let hits = shown.len() + shown_unlisted.len();
            tf("ff_treffer", &[("0", Arg::from(hits)), ("1", Arg::from(total))])
        } else {
            tf("ff_alle_treffer", &[("0", Arg::from(total))])
        };
        row.label(RichText::new(count).small().color(color(scheme.sub)));
    });
    Passing { shown, unlisted, shown_unlisted }
}

/// The list below its head: the legend, the observations and the rows.
fn list_rows(ui: &mut Ui, scheme: &Scheme, data: &mut ListData, state: &mut ListState, passing: Passing) {
    let Passing { shown, unlisted, shown_unlisted } = passing;
    ui.label(RichText::new(t("bp_grenze")).small().color(color(scheme.sub)));
    legend(ui, scheme);

    if state.state == 3
        && !data.observations.is_empty()
        && let Some(k) = observations(ui, scheme, data)
    {
        data.drop_observation(k);
    }

    if shown.is_empty() && shown_unlisted.is_empty() {
        let empty = match state.state {
            _ if state.period != Period::All => "erhalten_leer",
            3 => "merkliste_leer",
            4 => "vorgemerkt_leer",
            5 => "neu_leer",
            6 => "deckel_leer",
            _ => "nichts_gefunden",
        };
        widgets::list_frame_marked(ui, scheme, |list| {
            list.set_width(list.available_width());
            let text = match (empty, &data.new_patch) {
                ("neu_leer", Some(patch)) => tf("neu_leer_patch", &[("0", Arg::from(patch.as_str()))]),
                _ => t(empty),
            };
            widgets::empty_state(list, scheme, "scan-search", &text);
        });
        return;
    }
    if state.open.is_some_and(|o| !shown.contains(&o)) {
        state.open = None;
    }

    // The rows: group heads and blueprints, only the visible ones drawn.
    let groups = if state.period == Period::All { bp::groups(&data.catalog, &shown) } else { Vec::new() };
    let mut lines: Vec<Line> = Vec::new();
    for group in &groups {
        let have = group.rows.iter().filter(|&&i| data.have.contains(&data.catalog.blueprints[i].key)).count();
        lines.push(Line::Head(group, have));
        lines.extend(group.rows.iter().enumerate().map(|(k, &i)| Line::Row(i, k)));
    }
    // Within a period the rows stand flat, the newest first, with no group heads.
    if state.period != Period::All {
        let came = |key: &str| data.received.get(key).map_or(i64::MIN, |(at, _)| *at);
        let mut rows: Vec<(i64, Line)> =
            shown.iter().map(|&i| (came(&data.catalog.blueprints[i].key), Line::Row(i, 0))).collect();
        rows.extend(shown_unlisted.iter().map(|&k| (came(&unlisted[k].0), Line::Unlisted(k, 0))));
        rows.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        lines.extend(rows.into_iter().enumerate().map(|(n, (_, line))| match line {
            Line::Row(i, _) => Line::Row(i, n),
            Line::Unlisted(k, _) => Line::Unlisted(k, n),
            other => other,
        }));
    } else if !shown_unlisted.is_empty() {
        lines.push(Line::UnlistedHead(shown_unlisted.len()));
        lines.extend(shown_unlisted.iter().enumerate().map(|(n, &k)| Line::Unlisted(k, n)));
    }
    let text_height = ui.text_style_height(&egui::TextStyle::Body);
    let small_height = ui.text_style_height(&egui::TextStyle::Small);
    let head_height = small_height + 14.0;
    let row_height = text_height + small_height + 10.0;
    let height_of = |line: &Line| match line {
        Line::Head(..) | Line::UnlistedHead(..) => head_height,
        Line::Row(i, _) if state.open == Some(*i) => row_height + state.detail_height,
        Line::Row(..) | Line::Unlisted(..) => row_height,
    };
    let tops: Vec<f32> = lines
        .iter()
        .scan(0.0, |y, line| {
            let top = *y;
            *y += height_of(line);
            Some(top)
        })
        .collect();
    let total_height = tops.last().copied().unwrap_or(0.0) + lines.last().map_or(0.0, height_of);
    let room = crate::layout::list_room(ui, ui.text_style_height(&egui::TextStyle::Body) + 10.0);
    let period = state.period;
    let mut clicked: Option<(usize, usize)> = None;
    let mut measured = None;
    let mut unticked: Option<usize> = None;
    widgets::list_frame_marked(ui, scheme, |list| {
        list.set_width(list.available_width());
        let mut area = egui::ScrollArea::vertical()
            .id_salt("bauplan-liste")
            .max_height(room)
            .min_scrolled_height(room)
            .auto_shrink([false, false]);
        if std::mem::take(&mut state.to_top) {
            area = area.vertical_scroll_offset(0.0);
        }
        crate::widgets::scroll_viewport(list, scheme, area, |rows, viewport| {
            rows.set_min_height(total_height);
            let origin = rows.min_rect().min;
            let width = rows.available_width();
            let first =
                tops.partition_point(|&top| top + head_height.max(row_height) < viewport.min.y).saturating_sub(1);
            for (n, line) in lines.iter().enumerate().skip(first) {
                if tops[n] > viewport.max.y {
                    break;
                }
                let rect =
                    egui::Rect::from_min_size(origin + egui::vec2(0.0, tops[n]), egui::vec2(width, height_of(line)));
                let mut child = rows.new_child(UiBuilder::new().max_rect(rect).layout(Layout::top_down(Align::Min)));
                match line {
                    Line::Head(group, have) => {
                        child.add_space(8.0);
                        child.horizontal(|head| {
                            head.label(
                                RichText::new(group.title.to_uppercase()).small().strong().color(color(scheme.accent)),
                            );
                            head.label(
                                RichText::new(format!("{have}/{}", group.rows.len())).small().color(color(scheme.sub)),
                            );
                        });
                    }
                    Line::UnlistedHead(count) => {
                        child.add_space(8.0);
                        child.horizontal(|head| {
                            let title = t("s_bp_ohne_katalog_kopf").to_uppercase();
                            head.label(RichText::new(title).small().strong().color(color(scheme.accent)));
                            head.label(RichText::new(format!("{count}/{count}")).small().color(color(scheme.sub)));
                        });
                    }
                    Line::Unlisted(k, n) => {
                        if n % 2 == 1 {
                            rows.painter().rect_filled(rect, 0.0, color(scheme.bar));
                        }
                        let (key, name) = &unlisted[*k];
                        let came = (period != Period::All).then(|| received_text_of(data, key)).flatten();
                        if unlisted_row(&mut child, scheme, name, came.as_deref()) {
                            unticked = Some(*k);
                        }
                    }
                    Line::Row(i, k) => {
                        // Every second row striped, counted anew after each head.
                        if k % 2 == 1 {
                            rows.painter().rect_filled(rect, 0.0, color(scheme.bar));
                        }
                        let open = state.open == Some(*i);
                        let came = (period != Period::All).then(|| received_text(data, *i)).flatten();
                        if let (Some(action), _) = row(&mut child, scheme, data, *i, open, came.as_deref()) {
                            clicked = Some((*i, action));
                        }
                        if open {
                            let top = child.cursor().min.y;
                            child.indent(("bauplan-herkunft", *i), |detail| {
                                let craftable = state.craftable.contains(&data.catalog.blueprints[*i].key);
                                origin_detail(
                                    detail,
                                    scheme,
                                    data,
                                    *i,
                                    &mut state.more_ways,
                                    craftable.then_some(&mut state.craft_jump),
                                );
                            });
                            measured = Some(child.cursor().min.y - top + 6.0);
                        }
                    }
                }
            }
        });
    });
    if let Some(height) = measured
        && (height - state.detail_height).abs() > 0.5
    {
        state.detail_height = height;
        ui.ctx().request_repaint();
    }
    if let Some((i, action)) = clicked
        && !matches!(action, ROW_CHECK | ROW_STAR | ROW_DIAMOND)
    {
        state.open = if state.open == Some(i) { None } else { Some(i) };
        state.more_ways = false;
    }
    state.open_was = state.open.and_then(|i| data.catalog.blueprints.get(i).map(|b| (i, b.key.clone())));
    match clicked {
        Some((i, ROW_CHECK)) => {
            data.toggle_have(i);
            state.keep_open(data);
        }
        Some((i, ROW_STAR)) => data.toggle_watch(i),
        Some((i, ROW_DIAMOND)) => data.toggle_noted(i),
        _ => {}
    }
    if let Some((key, name)) = unticked.and_then(|k| unlisted.get(k).cloned()) {
        data.toggle_held(key, name);
        state.keep_open(data);
    }
}

/// The row of a held blueprint without a catalog entry: the check, its name and what is missing. Whether the check
/// was clicked. Unticked, the blueprint leaves the list, as nothing else knows it.
fn unlisted_row(ui: &mut Ui, scheme: &Scheme, name: &str, came: Option<&str>) -> bool {
    let mut clicked = false;
    ui.horizontal(|line| {
        line.add_space(4.0);
        clicked = symbol_button(line, scheme, "check", scheme.accent, true, &t("s_bp_ohne_katalog_weg"));
        line.vertical(|words| {
            words.spacing_mut().item_spacing.y = 0.0;
            // The crafting page may know it from the game data even without a catalog entry.
            crate::links::name_link_cut(words, &[crate::links::Kind::Item], name, RichText::new(name));
            let mark = t("s_be_nicht_kat");
            let under = came.map_or_else(|| mark.clone(), |came| format!("{came} · {mark}"));
            words.add(egui::Label::new(RichText::new(under).small().color(color(scheme.sub))).truncate());
        });
    });
    clicked
}

/// Where an entry of the legend landed: middle height of symbol and text,
/// the width its text got and the width it needs.
#[cfg_attr(not(test), expect(dead_code, reason = "read by the layout test"))]
struct LegendEntry {
    symbol: f32,
    text: f32,
    shown: f32,
    full: f32,
}

/// The legend above the rows, so the symbols explain themselves. Symbol and
/// text are one piece: a line break only comes between entries.
fn legend(ui: &mut Ui, scheme: &Scheme) -> Vec<LegendEntry> {
    let mut middles = Vec::new();
    ui.horizontal_wrapped(|row| {
        let inner = row.spacing().item_spacing.x;
        // The gap between entries; inside an entry the usual spacing.
        row.spacing_mut().item_spacing.x = GAP;
        for (icon, tone, key) in [
            ("star", scheme.yellow, "s_bp_leg_stern"),
            ("diamond", scheme.accent, "s_bp_leg_farm"),
            ("gift", scheme.accent, "s_bp_leg_start"),
        ] {
            // An entry that no longer fits the line starts the next one.
            let words = RichText::new(t(key)).small().color(color(scheme.sub));
            let full = egui::WidgetText::from(words.clone())
                .into_galley(row, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Small)
                .size()
                .x;
            let needed = 14.0 + inner + full + 1.0;
            // ⚠ In a wrapping row `available_width` is the whole line; what is
            // left of the current line is `available_size_before_wrap`.
            if row.available_size_before_wrap().x < needed && row.cursor().min.x > row.max_rect().min.x + 1.0 {
                row.end_row();
            }
            row.horizontal(|entry| {
                entry.spacing_mut().item_spacing.x = inner;
                let symbol = icons::image(icon, tone, 14.0).map(|image| entry.add(image).rect.center().y);
                let text = entry.add(egui::Label::new(words).truncate());
                middles.push(LegendEntry {
                    symbol: symbol.unwrap_or_default(),
                    text: text.rect.center().y,
                    shown: text.rect.width(),
                    full,
                });
            });
        }
    });
    middles
}

const ROW_CHECK: usize = 0;
const ROW_STAR: usize = 1;
const ROW_DIAMOND: usize = 2;
const ROW_OPEN: usize = 3;

/// A small symbol that is a click; `tone` when on, pale when off.
fn symbol_button(ui: &mut Ui, scheme: &Scheme, icon: &str, tone: Color, on: bool, hint: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
    let tint = if on {
        tone
    } else if response.hovered() {
        scheme.sub
    } else {
        scheme.line
    };
    if let Some(image) = icons::image(icon, tint, 16.0) {
        image.paint_at(ui, egui::Rect::from_center_size(rect.center(), Vec2::splat(16.0)));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(hint).clicked()
}

/// A place for a symbol of the fixed columns: the symbol when `shown`, or
/// the empty place. Returns whether it was clicked.
fn symbol_slot(ui: &mut Ui, scheme: &Scheme, shown: bool, icon: &str, tone: Color, on: bool, hint: &str) -> bool {
    if shown {
        return symbol_button(ui, scheme, icon, tone, on, hint);
    }
    ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
    false
}

/// One row: check, name with its sub-line, at the right star, diamond and
/// where it comes from. `came` (when and from where it was received) leads
/// the sub-line. Returns what was clicked and where the star column begins at
/// its right edge.
fn row(
    ui: &mut Ui,
    scheme: &Scheme,
    data: &ListData,
    i: usize,
    open: bool,
    came: Option<&str>,
) -> (Option<usize>, f32) {
    let blueprint = &data.catalog.blueprints[i];
    let have = data.have.contains(&blueprint.key);
    let watched = data.is_watched(blueprint);
    let noted = data.noted.contains(&slim(&blueprint.name));
    let mut action = None;
    let mut star_x = 0.0;
    ui.horizontal(|line| {
        line.add_space(4.0);
        let check = if have { "check" } else { "circle" };
        if symbol_button(
            line,
            scheme,
            check,
            scheme.accent,
            have,
            &t(if have { "filter_habe" } else { "filter_fehlt" }),
        ) {
            action = Some(ROW_CHECK);
        }
        line.with_layout(Layout::right_to_left(Align::Center), |right| {
            right.add_space(6.0);
            // Where it comes from: the source button, a gift for a starter blueprint,
            // or a question mark, in a column as wide as the source button, so star
            // and diamond stand one under the other in every row.
            let word = t("hk_knopf");
            let cell = widgets::icon_button_size(right, scheme, ButtonKind::Normal, &word);
            let (rect, _) = right.allocate_exact_size(cell, Sense::hover());
            let mut origin = right.new_child(
                UiBuilder::new().max_rect(rect).layout(Layout::centered_and_justified(egui::Direction::LeftToRight)),
            );
            if !blueprint.ways.is_empty() {
                let label = widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("info");
                if origin.add(label).on_hover_text(t("hinweis_quellen")).clicked() {
                    action = Some(ROW_OPEN);
                }
            } else {
                let (icon, tone, hint) = if blueprint.start {
                    ("gift", scheme.accent, "hinweis_startbauplan")
                } else {
                    ("circle-question-mark", scheme.sub, "hinweis_ohne_quelle")
                };
                if let Some(image) = icons::image(icon, tone, 16.0) {
                    origin.add(image).on_hover_text(t(hint));
                }
            }
            // Diamond where one has it or noted it, star where one misses it or
            // watches it; an empty place otherwise, so the columns stay.
            let diamond_hint = t(if noted { "s_bp_farm_drauf" } else { "s_bp_farm_merken" });
            if symbol_slot(right, scheme, have || noted, "diamond", scheme.accent, noted, &diamond_hint) {
                action = Some(ROW_DIAMOND);
            }
            let star_hint = t(if watched { "nicht_mehr_merken" } else { "merken" });
            star_x = right.cursor().max.x;
            if symbol_slot(right, scheme, !have || watched, "star", scheme.yellow, watched, &star_hint) {
                action = Some(ROW_STAR);
            }
            if let Some(pool) = &blueprint.pool {
                widgets::badge(right, scheme, scheme.blue, pool);
            }
            // How many members of the orgs have it; the names stand in the open row.
            if let Some(holders) = data.org_blueprints.holders(&blueprint.key) {
                let text = tf("s_od_bp_orga", &[("n", Arg::from(holders.len() as i64))]);
                widgets::badge(right, scheme, scheme.accent, &text);
            }
            right.with_layout(Layout::left_to_right(Align::Center), |middle| {
                let arrow = if open { "chevron-down" } else { "chevron-right" };
                if let Some(image) = icons::themed(arrow, scheme, IconTint::Normal, 12.0) {
                    middle.add(image);
                }
                middle.vertical(|names| {
                    let tone = if have { scheme.fg } else { scheme.sub };
                    let name = egui::Label::new(RichText::new(&blueprint.name).color(color(tone)))
                        .truncate()
                        .sense(Sense::click());
                    if names.add(name).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        action = Some(ROW_OPEN);
                    }
                    let mut sub = sub_line(data, blueprint);
                    // The time and the source lead; the rest of the sub-line only follows where it fits.
                    if let Some(came) = came {
                        let full = if sub.is_empty() { came.to_string() } else { format!("{came} · {sub}") };
                        let needed = egui::WidgetText::from(RichText::new(full.as_str()).small())
                            .into_galley(names, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Small)
                            .size()
                            .x;
                        sub = if needed <= names.available_width() { full } else { came.to_string() };
                    }
                    if !sub.is_empty() {
                        names.add(egui::Label::new(RichText::new(sub).small().color(color(scheme.sub))).truncate());
                    }
                });
            });
        });
    });
    (action, star_x)
}

/// Where a blueprint comes from, in its open row: ways, rank, reward, cap,
/// shareable and lockout; the easiest way written out, the others folded.
fn origin_detail(
    ui: &mut Ui,
    scheme: &Scheme,
    data: &ListData,
    i: usize,
    more_ways: &mut bool,
    craft_jump: Option<&mut Option<String>>,
) {
    let blueprint = &data.catalog.blueprints[i];
    let have = data.have.contains(&blueprint.key);
    let lang = language::current();
    // What it takes to craft it: only where the crafting page knows the recipe.
    if let Some(craft_jump) = craft_jump {
        let word = t("s_p9_zutaten_zeigen");
        let button = ui.add(widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("zap"));
        if button.on_hover_text(t("s_p9_zutaten_zeigen_hilfe")).clicked() {
            *craft_jump = Some(blueprint.name.clone());
        }
        ui.add_space(2.0);
    }
    ui.horizontal_wrapped(|line| {
        let mut parts = vec![bp::kind_readable(bp::blueprint_kind(blueprint))];
        parts.extend(blueprint.class.clone());
        parts.push(t(if have { "hk_hast_du" } else { "hk_fehlt_dir" }));
        if blueprint.ways.len() > 1 {
            parts.push(t("hk_leichtester"));
        }
        line.label(RichText::new(parts.join(" · ")).small().color(color(scheme.sub)));
        if !blueprint.ways.is_empty() {
            let ways = if blueprint.ways.len() == 1 {
                t("hk_ein_weg")
            } else {
                tf("hk_wege", &[("0", Arg::from(blueprint.ways.len()))])
            };
            widgets::badge(line, scheme, scheme.accent, &ways);
        }
    });
    if let Some(holders) = data.org_blueprints.holders(&blueprint.key) {
        let text = tf("s_od_bp_wer", &[("names", Arg::from(holders.join(", ")))]);
        ui.label(RichText::new(text).small().color(color(scheme.sub)));
    }
    if !have && let Some((cap, rank)) = data.caps.get(&blueprint.key) {
        ui.horizontal(|line| {
            if let Some(image) = icons::image("triangle-alert", scheme.gold, 14.0) {
                line.add(image);
            }
            let cap = formats::count(lang, *cap);
            let text = tf("deckel_zeile", &[("0", Arg::from(rank.as_deref().unwrap_or("—"))), ("1", Arg::from(cap))]);
            line.label(RichText::new(text).small().strong().color(color(scheme.gold)));
        });
    }
    let (shareable, lockout) = bp::contract_traits(&data.catalog, &blueprint.key);
    if shareable.is_some() || lockout.is_some() {
        ui.horizontal_wrapped(|line| {
            if let Some(shareable) = shareable {
                let (icon, key) = if shareable { ("users", "hk_teilbar") } else { ("user", "hk_nicht_teilbar") };
                if let Some(image) = icons::image(icon, scheme.sub, 14.0) {
                    line.add(image);
                }
                line.label(RichText::new(t(key)).small().color(color(scheme.sub)));
                line.add_space(GAP);
            }
            if let Some(minutes) = lockout {
                if let Some(image) = icons::image("timer", scheme.sub, 14.0) {
                    line.add(image);
                }
                let text = tf("hk_sperre", &[("0", Arg::from(bp::duration_text(minutes)))]);
                line.label(RichText::new(text).small().color(color(scheme.sub)));
            }
        });
    }
    if let Some(rank) = &blueprint.rank_gone {
        ui.horizontal_wrapped(|line| {
            if let Some(image) = icons::image("triangle-alert", scheme.gold, 14.0) {
                line.add(image);
            }
            // A rank without a name of its own is not told by its record name.
            let text = versekit_core::injection::terms::rank_name(rank)
                .map_or_else(|| t("s_af_rang_weg_ohne"), |rank| tf("hk_rang_weg", &[("0", Arg::from(rank))]));
            line.add(egui::Label::new(RichText::new(text).small().color(color(scheme.gold))).wrap());
        });
    }
    let Some(best) = blueprint.ways.first() else {
        let text = if blueprint.start {
            t("hk_start")
        } else if let Some(pool) = &blueprint.pool {
            format!("{}: {pool}\n{}", t("hk_topf"), t("hk_topf_text"))
        } else {
            t("hk_keine")
        };
        ui.label(RichText::new(text).color(color(scheme.sub)));
        return;
    };
    egui::Grid::new(("bauplan-weg", i)).num_columns(2).spacing([14.0, 2.0]).show(ui, |grid| {
        let dash = || "—".to_string();
        let rank = match (&best.rank, best.rank_reputation.filter(|r| *r > 0)) {
            (Some(rank), Some(rep)) if terms::rank_name(rank).is_some() => format!("{rank} {}", reputation(lang, rep)),
            (Some(rank), _) => terms::rank_label(rank, best.rank_reputation).unwrap_or_else(dash),
            _ => dash(),
        };
        for (label, value) in [
            ("hk_auftrag", if best.contract.is_empty() { dash() } else { best.contract.clone() }),
            ("hk_fraktion", if best.faction.is_empty() { dash() } else { best.faction.clone() }),
            ("hk_annahme", best.place.as_ref().map_or_else(dash, bp::place_text)),
            ("hk_rang", rank),
            ("hk_zweitruf", extra_rank::shown(&best.also).join("\n")),
            ("hk_belohnung", reward_text(lang, best).unwrap_or_else(dash)),
        ] {
            if value.is_empty() {
                continue;
            }
            grid.label(RichText::new(t(label)).small().color(color(scheme.sub)));
            grid.label(value);
            grid.end_row();
        }
    });
    if blueprint.ways.len() > 1 {
        ui.add_space(4.0);
        let arrow = if *more_ways { "chevron-down" } else { "chevron-right" };
        let more = tf("hk_weitere", &[("0", Arg::from(blueprint.ways.len() - 1))]);
        let head = widgets::Button::new(&more, ButtonKind::Normal, scheme).icon(arrow);
        if ui.add(head).clicked() {
            *more_ways = !*more_ways;
        }
        if *more_ways {
            // The further ways roll in a room of their own with a height limit, so many ways do not burst the box.
            // The room takes the limit also where the open row was lower on the frame before (its height is
            // measured), and shrinks to the ways where they need less.
            let limit = further_ways_height(ui.ctx());
            crate::widgets::scroll_area(
                ui,
                scheme,
                egui::ScrollArea::vertical()
                    .id_salt(("bauplan-weitere-wege", i))
                    .max_height(limit)
                    .min_scrolled_height(limit)
                    .auto_shrink([false, true]),
                |ways| {
                    for way in &blueprint.ways[1..] {
                        further_way(ways, scheme, lang, way);
                    }
                },
            );
        }
    }
}

/// The room of the further ways is at most this share of the window high,
/// but never lower than [`FURTHER_WAYS_MIN`].
const FURTHER_WAYS_SHARE: f32 = 0.3;
const FURTHER_WAYS_MIN: f32 = 120.0;

/// The height limit of the room the further ways roll in, in the window of this frame.
fn further_ways_height(ctx: &egui::Context) -> f32 {
    further_ways_limit(ctx.content_rect().height())
}

/// The height limit of the room the further ways roll in, in a window `window` high.
fn further_ways_limit(window: f32) -> f32 {
    (window * FURTHER_WAYS_SHARE).max(FURTHER_WAYS_MIN)
}

/// The reward of a way as text: the amount, or the kept base value as "ca."; `None` where neither is known.
pub(crate) fn reward_text(lang: language::Lang, way: &Way) -> Option<String> {
    way.payout().map(|(uec, base)| marked(formats::money(lang, uec as f64), base))
}

/// The reputation points as text, e.g. `(2.200 Ruf)`.
fn reputation(lang: language::Lang, points: i64) -> String {
    tf("ruf_punkte", &[("0", Arg::from(formats::count(lang, points)))])
}

/// One further way, in three short lines.
pub(crate) fn further_way(ui: &mut Ui, scheme: &Scheme, lang: language::Lang, way: &Way) {
    ui.add_space(4.0);
    let head: Vec<&str> = [way.faction.as_str(), way.kind.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
    ui.label(RichText::new(head.join(" · ")).small().color(color(scheme.gold)));
    if !way.contract.is_empty() {
        let quoted = RichText::new(format!("„{}“", way.contract)).small();
        crate::links::name_link_text(ui, &[crate::links::Kind::Contract], &way.contract, quoted, None);
    }
    let mut below = Vec::new();
    if let Some(rank) = &way.rank {
        if terms::rank_name(rank).is_some() {
            let mut text = tf("ab_rang", &[("0", Arg::from(rank.as_str()))]);
            if let Some(rep) = way.rank_reputation.filter(|r| *r > 0) {
                text = format!("{text} {}", reputation(lang, rep));
            }
            below.push(text);
        } else {
            below.extend(terms::rank_label(rank, way.rank_reputation));
        }
    }
    below.extend(extra_rank::shown(&way.also).into_iter().map(|extra| format!("+ {extra}")));
    below.extend(reward_text(lang, way));
    if let Some(gain) = way.reputation_gain.filter(|g| *g > 0) {
        below.push(tf("ruf_gewinn", &[("0", Arg::from(gain))]));
    }
    below.extend(way.place.as_ref().map(bp::place_text));
    if !below.is_empty() {
        ui.label(RichText::new(below.join(" · ")).small().color(color(scheme.sub)));
    }
}

/// Widest an observation card gets; several stand side by side.
const OBSERVATION_WIDTH: f32 = 280.0;

/// The own observations of the watch list, above the rows: small cards side
/// by side, each with ✕ to drop it. Returns the one whose ✕ was clicked.
fn observations(ui: &mut Ui, scheme: &Scheme, data: &ListData) -> Option<usize> {
    let mut dropped = None;
    ui.horizontal(|head| {
        head.label(RichText::new(t("merk_eigene")).strong().color(color(scheme.accent)));
        head.label(RichText::new(t("merk_eigene_h")).small().color(color(scheme.sub)));
    });
    let width = OBSERVATION_WIDTH.min(ui.available_width());
    let height = ui.text_style_height(&egui::TextStyle::Body) + ui.text_style_height(&egui::TextStyle::Small) + 16.0;
    ui.horizontal_wrapped(|row| {
        for (k, observation) in data.observations.iter().enumerate() {
            // A fixed size, so the wrapping row knows it before drawing.
            row.allocate_ui_with_layout(Vec2::new(width, height), Layout::top_down(Align::Min), |cell| {
                egui::Frame::new()
                    .fill(color(scheme.field))
                    .stroke(egui::Stroke::new(1.0, color(scheme.control_border())))
                    .corner_radius(4)
                    .inner_margin(egui::Margin::symmetric(8, 4))
                    .show(cell, |card| {
                        card.set_width(width - 18.0);
                        card.horizontal(|top| {
                            top.with_layout(Layout::right_to_left(Align::Center), |right| {
                                let hint = t("merk_eigene_weg");
                                if symbol_button(right, scheme, "x", scheme.red, false, &hint) {
                                    dropped = Some(k);
                                }
                                right.with_layout(Layout::left_to_right(Align::Center), |text| {
                                    let title = RichText::new(&observation.title);
                                    crate::links::name_link_cut(
                                        text,
                                        &[crate::links::Kind::Contract],
                                        &observation.title,
                                        title,
                                    );
                                });
                            });
                        });
                        let waits = tf("merk_wartet", &[("0", Arg::from(observation.patterns.join(", ")))]);
                        card.add(egui::Label::new(RichText::new(waits).small().color(color(scheme.sub))).truncate());
                    });
            });
        }
    });
    ui.add_space(4.0);
    dropped
}

// ------------------------------------------------------------ Sample contents

/// Kinds of the sample with base names, makers, and whether size, grade and
/// class mean something for them (as in the game: only for ship parts).
const SAMPLE_KINDS: [(&str, &[&str], &[&str], bool); 8] = [
    ("Cooler", &["Arctic", "Glacier", "Frost", "Snowpack"], &["Lightning Power Ltd.", "Aegis Dynamics"], true),
    ("PowerPlant", &["Lumen", "Fierell", "Durango"], &["Amon & Reese", "Juno Starwerk"], true),
    ("Shield", &["FR-66", "Palisade", "Bulwark"], &["Gorgon Defender", "Basilisk"], true),
    ("QuantumDrive", &["Atlas", "Voyage", "Drift"], &["Wei-Tek", "RSI"], true),
    ("WeaponPersonal", &["Arclight Pistol", "Karna Rifle", "Coda Pistol"], &["Klaus & Werner", "Kastak Arms"], false),
    ("Char_Armor_Helmet", &["Morozov-SH Helmet", "Pembroke Helmet"], &["Roussimoff Rehabilitation", "RSI"], false),
    ("Char_Armor_Torso", &["Morozov-SH Core", "Pembroke Core"], &["Roussimoff Rehabilitation", "RSI"], false),
    ("Char_Armor_Backpack", &["Strata Backpack", "Novikov Backpack"], &["Clark Defense Systems", "Caldera"], false),
];
const SAMPLE_VARIANTS: [&str; 6] = ["", "Black", "Desert", "Arctic", "Crimson", "Forest"];
const SAMPLE_CLASSES: [&str; 5] = ["Military", "Civilian", "Industrial", "Stealth", "Competition"];

/// A drawn strip of a dark screen with two light lines of lettering, as the part around the pointer looks: the
/// sample page has no real screen, `seed` moves the lines a little.
fn sample_scan_picture(seed: u32) -> Vec<u8> {
    let (width, height) = (240u32, 64u32);
    let mut strip = image::RgbaImage::from_pixel(width, height, image::Rgba([14, 22, 28, 255]));
    for (line, top) in [(0u32, 14u32), (1, 38)] {
        let length = 150 + (seed * 23 + line * 41) % 60;
        for x in 12..12 + length {
            // Gaps every few columns make the bar read as letters.
            if (x + seed * 3 + line) % 9 < 2 {
                continue;
            }
            for y in top..top + 10 {
                strip.put_pixel(x, y, image::Rgba([156, 228, 48, 255]));
            }
        }
    }
    let mut bytes = Vec::new();
    match strip.write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png) {
        Ok(()) => bytes,
        Err(_) => Vec::new(),
    }
}

fn sample_catalog() -> CatalogCache {
    let mut blueprints = Vec::new();
    for (k, (kind, names, makers, part)) in SAMPLE_KINDS.iter().enumerate() {
        for (n, base) in names.iter().enumerate() {
            for (v, variant) in SAMPLE_VARIANTS.iter().enumerate() {
                let i = blueprints.len();
                let name = if variant.is_empty() { base.to_string() } else { format!("{base} {variant}") };
                let ways = if i % 4 == 3 {
                    Vec::new()
                } else {
                    (0..1 + i % 3)
                        .map(|w| Way {
                            contract: ["Protect Fuel Tanks", "Retake the Outpost", "Deliver Supplies"][(i + w) % 3]
                                .into(),
                            kind: ["Mercenary", "Delivery", "Bounty Hunter"][(i + w) % 3].into(),
                            faction: ["Foxwell Enforcement", "Covalex Shipping", "Headhunters"][(i + w) % 3].into(),
                            reward: Some(25_000 + 5_000 * ((i + w) % 7) as i64),
                            reward_base: None,
                            reputation_gain: Some(50 + 25 * (w as i64)),
                            rank: Some(["Neutral", "Contractor", "Senior"][(i + w) % 3].into()),
                            rank_reputation: Some([0, 2_200, 25_000][(i + w) % 3]),
                            also: Vec::new(),
                            place: Some(Place {
                                system: ["Stanton", "Pyro", "Nyx"][(i + w) % 3].into(),
                                places: vec!["Hurston".into(), "Crusader".into()],
                                more: (i % 3) as i64,
                            }),
                        })
                        .collect()
                };
                // Hand weapons with their recipe, so the subtypes split them as in the game data.
                let (recipe_subtype, recipe_kind) = match *kind {
                    "WeaponPersonal" if base.ends_with("Rifle") => ("rifle", "weapons"),
                    "WeaponPersonal" => ("pistol", "weapons"),
                    _ => ("", ""),
                };
                let recipe_tag =
                    if recipe_kind.is_empty() { String::new() } else { format!("BP_CRAFT_{}", base.replace(' ', "_")) };
                blueprints.push(Blueprint {
                    key: name_key(&name),
                    name,
                    kind: (*kind).into(),
                    sub: String::new(),
                    size: Some(if *part { (n + v) as i64 % 4 + 1 } else { 1 }),
                    grade: Some(if *part { (v as i64) % 4 + 1 } else { 1 }),
                    class: part.then(|| SAMPLE_CLASSES[(k + v) % SAMPLE_CLASSES.len()].to_string()),
                    maker: Some(makers[v % makers.len()].to_string()),
                    start: i % 4 == 3 && i % 8 == 7,
                    pool: (i % 16 == 3).then(|| "XenoThreat".to_string()),
                    since: Some(if i % 9 == 0 { "5.0.0-live.1" } else { "4.10.3-live.1" }.into()),
                    no_way: false,
                    ways,
                    recipe_tag,
                    recipe_subtype: recipe_subtype.into(),
                    recipe_kind: recipe_kind.into(),
                    rank_gone: None,
                });
            }
        }
    }
    let missions = blueprints
        .iter()
        .enumerate()
        .filter(|(i, b)| !b.ways.is_empty() && i % 5 != 4)
        .map(|(i, b)| Mission {
            key: format!("sample_{i}"),
            blueprints: vec![b.key.clone()],
            reputation_max: (i % 2 == 0).then_some(25_000),
            rank_max: (i % 2 == 0).then(|| "Senior".to_string()),
            shareable: Some(i % 3 != 0),
            cooldown: (i % 4 == 0).then_some(15),
            ..Mission::default()
        })
        .collect();
    CatalogCache { version: "5.0.0-live.1".into(), fetched: String::new(), blueprints, missions, reputation: None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use versekit_core::injection::extra_rank::ExtraRank;

    /// The list of a test folder from its own 4.12 cache, never from a game
    /// installed on this machine.
    fn from_cache(paths: &Paths) -> ListData {
        ListData::load_with(paths, catalog_cache::load(paths).expect("the test catalog"))
    }

    /// What another page put on the farm notes shows in the list when it is entered.
    #[test]
    fn the_farm_notes_are_read_again() {
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;
        let dir = std::env::temp_dir().join(format!("versekit-merkzettel-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let text = dir.to_string_lossy().into_owned();
        let paths = Paths::new(Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, &text)], &text));
        let mut data = ListData::new(CatalogCache::default(), HashSet::new(), HashSet::new(), HashSet::new());
        data.paths = Some(Paths::new(paths.host.clone()));
        data.reload_noted();
        assert!(data.noted.is_empty());
        std::fs::write(paths.app_file(FARM_FILE), r#"{"merkzettel": [{"name": "Arctic-Storm Helm", "anzahl": 1}]}"#)
            .unwrap();
        data.reload_noted();
        assert!(data.noted.contains(&slim("arctic storm helm")), "{:?}", data.noted);
        std::fs::write(paths.app_file(FARM_FILE), r#"{"merkzettel": []}"#).unwrap();
        data.reload_noted();
        assert!(data.noted.is_empty());
    }

    /// The real data of a copy (`VERSEKIT_KOPIE`), read only: what the list shows.
    #[test]
    #[ignore = "needs a copy of real data"]
    fn real_copy_counts() {
        let Ok(root) = std::env::var("VERSEKIT_KOPIE") else { return };
        versekit_core::writeguard::deny(true);
        versekit_core::writeguard::allow_under(None);
        let paths = Paths::for_copy(versekit_core::paths::Host::current(), &root).expect("copy");
        // The finished catalog, not the stand-in a window shows meanwhile.
        let data = ListData::load_with(&paths, list::list_catalog(&paths).expect("catalog"));
        let denied = versekit_core::writeguard::take_denied();
        versekit_core::writeguard::deny(false);
        let all: Vec<usize> = (0..data.catalog.blueprints.len()).collect();
        let mine = data.held_count();
        println!(
            "Baupläne {} · habe ich {mine} · Merkliste {} · vorgemerkt {}",
            all.len(),
            data.watched.len(),
            data.noted.len()
        );
        for (s, key) in STATES.iter().enumerate() {
            println!("  {}: {}", t(key), all.iter().filter(|&&i| fits_state(&data, i, s)).count());
        }
        for group in bp::groups(&data.catalog, &all) {
            let have = group.rows.iter().filter(|&&i| data.have.contains(&data.catalog.blueprints[i].key)).count();
            println!("  {} {have}/{}", group.title.to_uppercase(), group.rows.len());
        }
        for (area, kinds) in crate::blueprint_progress::counts(&data, None) {
            let total: usize = kinds.values().map(|(n, _)| n).sum();
            let have: usize = kinds.values().map(|(_, h)| h).sum();
            println!("  Bereich {}: {have} / {total}", bp::TOP_GROUPS[area]);
        }
        println!("  Größe zählt bei {:?}", data.size_kinds);
        println!("  Grad zählt bei {:?}", data.grade_kinds);
        let cooler = data.catalog.blueprints.iter().find(|b| b.name == "ArcticStorm").expect("ArcticStorm");
        println!("  ArcticStorm: {} · Wege {}", sub_line(&data, cooler), cooler.ways.len());
        println!("  nicht geschrieben (Sperre): {denied:?}");
    }

    /// The first start after a patch with the real `Data.p4k` of a game
    /// channel (`VERSEKIT_KANAL`) and a data folder holding a 4.12 cache
    /// (`VERSEKIT_DATEN`, only read; the catalog is kept in a throwaway
    /// folder): from the call to the first drawn frame, the list must not
    /// wait for the build. Run with `cargo test --release`.
    #[test]
    #[ignore = "needs the real Data.p4k"]
    fn real_archive_first_frame_after_a_patch() {
        use std::time::{Duration, Instant};
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;

        let (Ok(channel), Ok(data)) = (std::env::var("VERSEKIT_KANAL"), std::env::var("VERSEKIT_DATEN")) else {
            return;
        };
        let paths = Paths::new(Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, &data)], &data));
        let scratch = std::env::temp_dir().join(format!("versekit-katalog-echt-{}", versekit_core::testdir::run_tag()));
        std::fs::create_dir_all(&scratch).unwrap();
        let cache = scratch.join(list::CACHE_FILE).to_string_lossy().into_owned();
        versekit_core::writeguard::deny(true);
        versekit_core::writeguard::allow_under(Some(&scratch.to_string_lossy()));
        let channel = std::path::Path::new(&channel);

        // The build once, then the cache as a patch leaves it: of another stand of the archive.
        let waited = list::list_catalog_in(&paths, Some(channel), &cache).expect("a catalog");
        let Some(Value::Object(mut stored)) = jsonio::read_json(&cache).ok() else { panic!("the cache is no object") };
        let Some((_, Value::Object(source))) = stored.iter_mut().find(|(k, _)| k == "quelle") else {
            panic!("no stamp")
        };
        jsonio::map_set(source, "archiv_stand", Value::Null);
        let text = jsonio::dumps(&Value::Object(stored), None, false);
        jsonio::write_text_atomic(&cache, &text, jsonio::Newline::Native).unwrap();

        let ctx = egui::Context::default();
        crate::install(&ctx);
        let started = Instant::now();
        let start = list::start_catalog_in(&paths, Some(channel), &cache);
        let building = start.rebuild.and_then(list::Rebuild::spawn);
        let mut data = ListData::load_from(&paths, start.catalog, building).expect("a list");
        let loaded = started.elapsed();
        let mut state = ListState::default();
        frame(&ctx, &mut data, &mut state);
        let first = started.elapsed();
        println!("Liste bereit nach {loaded:?}, erstes Bild nach {first:?}, im Bau: {}", data.is_building());
        assert!(data.is_building(), "the build had not ended at the first frame");
        assert!(first < Duration::from_millis(100), "erstes Bild nach {first:?}");
        crate::wait_for(|| {
            frame(&ctx, &mut data, &mut state);
            !data.is_building()
        });
        let visible = waited.blueprints.iter().filter(|b| !(data.hide_no_way && b.no_way)).count();
        assert!(!data.is_building() && data.catalog.blueprints.len() == visible);
        let _ = std::fs::remove_dir_all(&scratch);
    }

    /// Star and diamond stand one under the other in every row: with a source
    /// button, a gift, a question mark, a pool badge, the star or the diamond
    /// missing, the star column begins at the same place.
    #[test]
    fn symbols_stand_in_columns() {
        let mut data = ListData::sample();
        let blueprints = &data.catalog.blueprints;
        let with_way = blueprints.iter().position(|b| !b.ways.is_empty()).unwrap();
        let start = blueprints.iter().position(|b| b.start).unwrap();
        let pool = blueprints.iter().position(|b| b.pool.is_some()).unwrap();
        let unknown = blueprints.iter().position(|b| b.ways.is_empty() && !b.start && b.pool.is_none()).unwrap();
        let (have_key, missing_key) = (blueprints[with_way].key.clone(), blueprints[unknown].key.clone());
        data.have.insert(have_key);
        data.have.remove(&missing_key);
        let scheme = versekit_core::theme::current();
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut columns = Vec::new();
        for _ in 0..2 {
            columns.clear();
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                for i in [with_way, start, pool, unknown] {
                    columns.push((data.catalog.blueprints[i].name.clone(), row(ui, scheme, &data, i, false, None).1));
                }
            });
            output.textures_delta.clear();
        }
        let first = columns[0].1;
        assert!(first > 0.0);
        for (name, x) in &columns {
            assert!((x - first).abs() < 0.5, "Stern von „{name}“ bei {x:.1}, erwartet {first:.1}: {columns:?}");
        }
    }

    /// Each symbol of the legend stands on the line of its text, and no text
    /// is cut while a line of its own would hold it, at every width and size.
    #[test]
    fn legend_symbols_stay_with_their_text() {
        let scheme = versekit_core::theme::current();
        let mut findings = Vec::new();
        for points in crate::test_sizes() {
            for width in [300.0, 420.0, 560.0, 700.0, 900.0, 1100.0, 1400.0] {
                let ctx = egui::Context::default();
                crate::install(&ctx);
                crate::apply_size(&ctx, points);
                let mut entries = Vec::new();
                let mut line = 0.0;
                for _ in 0..3 {
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 400.0))),
                        ..Default::default()
                    };
                    let mut output = ctx.run_ui(input, |ui| {
                        line = ui.available_width();
                        entries = legend(ui, scheme);
                    });
                    output.textures_delta.clear();
                }
                for (k, e) in entries.iter().enumerate() {
                    if (e.symbol - e.text).abs() >= 4.0 {
                        findings.push(format!(
                            "Größe {points} Breite {width}: Eintrag {k} Symbol eine Zeile neben dem Text"
                        ));
                    }
                    if e.shown + 0.5 < e.full && e.full + 30.0 < line {
                        findings.push(format!(
                            "Größe {points} Breite {width}: Eintrag {k} gekürzt ({:.0} von {:.0})",
                            e.shown, e.full
                        ));
                    }
                }
            }
        }
        assert!(findings.is_empty(), "{}", findings.join("\n"));
    }

    /// Star and ✕ of an observation write the watch list as 4.12 does:
    /// indent 1, the other fields kept, no backup file.
    #[test]
    fn the_watch_list_is_written_like_4_12() {
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;

        let dir = std::env::temp_dir().join(format!("versekit-merkliste-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir_text = dir.to_string_lossy().into_owned();
        std::fs::write(
            dir.join(catalog_cache::CACHE_FILE),
            r#"{"version": "4.3.1", "bauplaene": {
                "a": {"n": "Arden Backpack", "a": "Char_Armor_Backpack"},
                "b": {"n": "Glacier", "a": "Cooler"}}}"#,
        )
        .unwrap();
        let watch = dir.join(WATCH_FILE);
        std::fs::write(
            &watch,
            "{\"namen\": [\"Glacier\"], \"eintraege\": [{\"titel\": \"Rucksack\", \"muster\": [\"arden backpack\"]}, \
             {\"titel\": \"Helm\", \"muster\": [\"morozov\"]}], \"fremd\": 1}",
        )
        .unwrap();
        let host = Host::new(Flavor::native(), &[("VERSEKIT_HOME", &dir_text)], &dir_text);
        let mut data = from_cache(&Paths::new(host));
        let glacier = data.catalog.blueprints.iter().position(|b| b.name == "Glacier").unwrap();
        let arden = data.catalog.blueprints.iter().position(|b| b.name == "Arden Backpack").unwrap();
        assert!(data.is_watched(&data.catalog.blueprints[arden]), "by its pattern");
        data.toggle_watch(glacier);
        data.drop_observation(1);
        let text = std::fs::read_to_string(&watch).unwrap();
        let nl = if cfg!(windows) { "\r\n" } else { "\n" };
        let expected = [
            "{",
            " \"namen\": [],",
            " \"eintraege\": [",
            "  {",
            "   \"titel\": \"Rucksack\",",
            "   \"muster\": [",
            "    \"arden backpack\"",
            "   ]",
            "  }",
            " ],",
            " \"fremd\": 1",
            "}",
        ]
        .join(nl);
        assert_eq!(text, expected);
        assert!(!dir.join("watchlist.bak.json").exists(), "4.12 keeps no backup of the watch list");
        data.toggle_watch(arden);
        let text = std::fs::read_to_string(&watch).unwrap();
        assert!(text.contains("\"Arden Backpack\""), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Check and diamond write as 4.12 does: the collection with source
    /// `hand` and its previous version, the farm notes in `hangar.json` with
    /// count 1 and `bauen`; everything else in the files stays.
    #[test]
    fn check_and_diamond_are_written_like_4_12() {
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;

        let dir = std::env::temp_dir().join(format!("versekit-haken-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir_text = dir.to_string_lossy().into_owned();
        std::fs::write(
            dir.join(catalog_cache::CACHE_FILE),
            r#"{"version": "4.3.1", "bauplaene": {"b": {"n": "Glacier", "a": "Cooler"}}}"#,
        )
        .unwrap();
        std::fs::write(
            dir.join(collection::FILE_NAME),
            r#"{"version": 3, "stand": "x", "bauplaene": {"arctic": {"name": "Arctic", "quelle": "log", "zeit": "y"}}}"#,
        )
        .unwrap();
        let hangar = dir.join(FARM_FILE);
        std::fs::write(&hangar, "{\"format\": 1, \"schiffe\": [{\"name\": \"Cutlass\"}]}").unwrap();
        let host = Host::new(Flavor::native(), &[("VERSEKIT_HOME", &dir_text)], &dir_text);
        let mut data = from_cache(&Paths::new(host));
        let glacier = data.catalog.blueprints.iter().position(|b| b.name == "Glacier").unwrap();

        data.toggle_have(glacier);
        let stock = std::fs::read_to_string(dir.join(collection::FILE_NAME)).unwrap();
        assert!(stock.contains("\"glacier\"") && stock.contains("\"quelle\": \"hand\""), "{stock}");
        assert!(stock.contains("\"arctic\""), "the rest of the collection stays: {stock}");
        assert!(dir.join("bestand.bak.json").exists(), "the collection keeps its previous version");
        assert!(data.have.contains("glacier"));
        data.toggle_have(glacier);
        assert!(!std::fs::read_to_string(dir.join(collection::FILE_NAME)).unwrap().contains("\"glacier\""));

        data.toggle_noted(glacier);
        let nl = if cfg!(windows) { "\r\n" } else { "\n" };
        let expected = [
            "{",
            // Written in the current format; the file of format 1 lies beside it as `hangar.bak.json`.
            " \"format\": 2,",
            " \"schiffe\": [",
            "  {",
            "   \"name\": \"Cutlass\"",
            "  }",
            " ],",
            " \"merkzettel\": [",
            "  {",
            "   \"name\": \"Glacier\",",
            "   \"ref\": \"\",",
            "   \"anzahl\": 1,",
            "   \"weg\": \"bauen\"",
            "  }",
            " ]",
            "}",
        ]
        .join(nl);
        assert_eq!(std::fs::read_to_string(&hangar).unwrap(), expected);
        assert!(dir.join("hangar.bak.json").exists(), "the hangar of format 1 is kept beside it");
        assert!(data.noted.contains("glacier"));
        data.toggle_noted(glacier);
        assert!(!std::fs::read_to_string(&hangar).unwrap().contains("Glacier"));
        assert!(!data.save_failed);

        // A file there that is no hangar is left as it is.
        let other = "{\"format\": 2, \"schiffe\": {}}";
        std::fs::write(&hangar, other).unwrap();
        data.toggle_noted(glacier);
        assert_eq!(std::fs::read_to_string(&hangar).unwrap(), other);
        assert!(data.save_failed);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A write that fails is not silent: the list says so, the error log
    /// keeps it, and the next write that works takes the message away.
    #[test]
    fn a_failed_write_is_shown_and_logged() {
        use std::sync::{Arc, Mutex};
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;

        let _language = crate::language_lock();
        let logged: Arc<Mutex<Vec<String>>> = Arc::default();
        let sink = Arc::clone(&logged);
        versekit_core::errors::set_sink(move |label, _| sink.lock().unwrap().push(label.to_string()));
        let dir = std::env::temp_dir().join(format!("versekit-fehler-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir_text = dir.to_string_lossy().into_owned();
        std::fs::write(
            dir.join(catalog_cache::CACHE_FILE),
            r#"{"version": "4.3.1", "bauplaene": {"b": {"n": "Glacier", "a": "Cooler"}}}"#,
        )
        .unwrap();
        // A farm notes file that is no hangar is not overwritten: the write fails.
        std::fs::write(dir.join(FARM_FILE), "{\"format\": 2, \"schiffe\": {}}").unwrap();
        let host = Host::new(Flavor::native(), &[("VERSEKIT_HOME", &dir_text)], &dir_text);
        let mut data = from_cache(&Paths::new(host));
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut state = ListState::default();
        let message = t_de("s_bp_speichern_fehler");
        assert!(!frame(&ctx, &mut data, &mut state).contains(&message));

        data.toggle_noted(0);
        assert!(data.save_failed);
        let texts = frame(&ctx, &mut data, &mut state);
        assert!(texts.contains(&message), "{texts:?}");
        assert!(logged.lock().unwrap().iter().any(|l| l == "blueprint_list.save_notes"));

        // A write that works takes the message away.
        data.toggle_have(0);
        assert!(!data.save_failed);
        assert!(!frame(&ctx, &mut data, &mut state).contains(&message));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// With a second account in the logs the list has the switch: chosen, it shows that account's blueprints, and a
    /// tick goes into that account's list, never into the collection. With one account there is no switch.
    #[test]
    fn a_second_account_has_its_own_list_behind_the_switch() {
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;

        let dir = std::env::temp_dir().join(format!("versekit-zweitkonto-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir_text = dir.to_string_lossy().into_owned();
        std::fs::write(
            dir.join(catalog_cache::CACHE_FILE),
            concat!(
                r#"{"version": "4.3.1", "bauplaene": "#,
                r#"{"a": {"n": "Arrow", "a": "Rifle"}, "b": {"n": "Glacier", "a": "Cooler"}}}"#
            ),
        )
        .unwrap();
        let host = Host::new(Flavor::native(), &[("VERSEKIT_HOME", &dir_text)], &dir_text);
        let paths = Paths::new(host);
        assert!(paths.set_setting(logsource::ACCOUNT_SETTING, Value::str("Spieler")));
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut state = ListState::default();
        let mut data = from_cache(&paths);
        let switch = t_de("s_bp_konto");
        assert!(!frame(&ctx, &mut data, &mut state).contains(&switch), "one account: no switch");

        let arrow = data.catalog.blueprints.iter().position(|b| b.name == "Arrow").unwrap();
        let glacier = data.catalog.blueprints.iter().position(|b| b.name == "Glacier").unwrap();
        data.toggle_have(arrow);
        {
            let _lock = jsonio::lock_saves();
            let mut stock = AccountStock::load(&paths);
            let second = Identity { handle: Some("Zweitkonto".into()), id: None };
            let names = NoEnglishNames;
            let collection = Collection {
                paths: &paths,
                catalog: &NoCatalog,
                names: &names,
                exports: &versekit_core::collection::NoExports,
                clock: collection::now_text,
            };
            assert!(stock.add(&collection, &second, "Glacier", "log", None));
            stock.save(&paths).unwrap();
        }
        let mut data = from_cache(&paths);
        let texts = frame(&ctx, &mut data, &mut state);
        for word in [switch.as_str(), "Spieler", "Zweitkonto"] {
            assert!(texts.iter().any(|t| t == word), "{word}: {texts:?}");
        }
        let have = |data: &ListData| {
            let mut have: Vec<String> = data.have.iter().cloned().collect();
            have.sort();
            have
        };
        assert_eq!(have(&data), ["arrow"], "the own account first");
        data.choose_account(Some("Zweitkonto".into()));
        assert_eq!(have(&data), ["glacier"]);
        data.toggle_have(arrow);
        data.toggle_have(glacier);
        assert_eq!(have(&data), ["arrow"], "ticks of the second account go to its list");
        let own = jsonio::read_json(&paths.app_file(collection::FILE_NAME)).unwrap();
        assert_eq!(collection::count(own.as_object().unwrap()), 1, "the collection keeps its one: Arrow");
        assert_eq!(AccountStock::load(&paths).by_handle("Zweitkonto").map(|a| a.count()), Some(1));
        data.choose_account(None);
        assert_eq!(have(&data), ["arrow"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An account that has the handle of the own one and was seen in the PTU logs only is told by its channel: the
    /// buttons read „Spieler“ and „Spieler (PTU)“, stand on one line, and no lone „·“ hangs in the row. With
    /// `VERSEKIT_PICTURES` set the pictures are kept in that folder, to be looked at.
    #[test]
    fn an_account_of_a_test_channel_is_told_by_its_channel() {
        use crate::test_picture::{dark_and_light, frame as picture, keep};
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;

        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let dir = std::env::temp_dir().join(format!("versekit-kanalkonto-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir_text = dir.to_string_lossy().into_owned();
        std::fs::write(
            dir.join(catalog_cache::CACHE_FILE),
            r#"{"version": "4.3.1", "bauplaene": {"a": {"n": "Arrow", "a": "Rifle"}}}"#,
        )
        .unwrap();
        let paths = Paths::new(Host::new(Flavor::native(), &[("VERSEKIT_HOME", &dir_text)], &dir_text));
        assert!(paths.set_setting(logsource::ACCOUNT_SETTING, Value::str("Spieler")));
        {
            let _lock = jsonio::lock_saves();
            let mut stock = AccountStock::load(&paths);
            let names = NoEnglishNames;
            let collection = Collection {
                paths: &paths,
                catalog: &NoCatalog,
                names: &names,
                exports: &versekit_core::collection::NoExports,
                clock: collection::now_text,
            };
            let ptu = Identity { handle: Some("Spieler".into()), id: Some("99".into()) };
            assert!(stock.add(&collection, &ptu, "Arrow", "log", None));
            assert!(stock.note_channel(&ptu, "PTU"));
            stock.save(&paths).unwrap();
        }
        let mut data = from_cache(&paths);
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut state = ListState::default();
        let texts = frame(&ctx, &mut data, &mut state);
        assert!(texts.iter().any(|t| t == "Spieler (PTU)"), "{texts:?}");
        assert!(!texts.iter().any(|t| t.trim() == "·"), "no lone dot: {texts:?}");
        let (word, hint) = account_label("Spieler", Some("PTU"));
        assert_eq!(word, "Spieler (PTU)");
        assert!(hint.contains("PTU"), "{hint}");

        // One line: every button of the row and the word before it stand at the same height.
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 200.0))),
            ..Default::default()
        };
        let scheme = versekit_core::theme::current();
        let output = ctx.run_ui(input, |ui| account_switch(ui, scheme, &mut data));
        fn tops(shape: &egui::epaint::Shape, out: &mut Vec<(String, f32)>) {
            match shape {
                egui::epaint::Shape::Text(text) => {
                    out.push((text.galley.text().to_string(), text.pos.y + text.galley.rect.center().y));
                }
                egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|s| tops(s, out)),
                _ => {}
            }
        }
        let mut words = Vec::new();
        output.shapes.iter().for_each(|clipped| tops(&clipped.shape, &mut words));
        let middles: Vec<f32> = words.iter().filter(|(t, _)| t.contains("Spieler")).map(|(_, y)| *y).collect();
        assert_eq!(middles.len(), 2, "{words:?}");
        assert!((middles[0] - middles[1]).abs() < 0.6, "the buttons stand on one line: {words:?}");

        for scheme in dark_and_light() {
            crate::apply(&ctx, scheme);
            let image = picture(&ctx, scheme, egui::vec2(560.0, 90.0), 2.0, |ui| {
                account_switch(ui, scheme, &mut data);
                ui.label(RichText::new("484 von 1620 (30 %)").color(color(scheme.sub)));
            });
            if let Some(path) = keep(&image, &format!("konto-{}.png", scheme.id)) {
                eprintln!("picture: {}", path.display());
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// After a check the export folder holds the four output files of 4.12,
    /// each matching what the export module makes from the saved collection.
    #[test]
    fn a_check_writes_the_output_files() {
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;

        let dir = std::env::temp_dir().join(format!("versekit-ablage-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir_text = dir.to_string_lossy().into_owned();
        std::fs::write(
            dir.join(catalog_cache::CACHE_FILE),
            r#"{"version": "4.3.1", "bauplaene": {"glacier": {"n": "Glacier", "a": "Cooler", "s": 1, "g": 2}}}"#,
        )
        .unwrap();
        std::fs::write(
            dir.join(collection::FILE_NAME),
            r#"{"version": 3, "stand": "x", "bauplaene": {"arctic": {"name": "Arctic", "quelle": "log", "zeit": "2026-08-24 07:57:59"}}}"#,
        )
        .unwrap();
        std::fs::write(
            dir.join(export::CONTRACT_LOG_FILE),
            r#"{"format": 2, "auftraege": [{"name": "Hilfe <EM4>[BP]</EM4>", "wann": "2026-09-01T10:00:00"}]}"#,
        )
        .unwrap();
        let old = dir.join(export::FOLDER).join("scmdb-import-2026-09-13.json");
        std::fs::create_dir_all(old.parent().unwrap()).unwrap();
        std::fs::write(&old, "alt").unwrap();
        let host = Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, &dir_text)], &dir_text);
        let paths = Paths::new(host);
        let mut data = from_cache(&paths);
        let glacier = data.catalog.blueprints.iter().position(|b| b.name == "Glacier").unwrap();

        data.toggle_have(glacier);
        assert!(!data.save_failed);
        let folder = dir.join(export::FOLDER);
        let read = |kind: export::Kind| std::fs::read_to_string(folder.join(kind.file_name())).unwrap();
        let stock = match jsonio::read_json(&paths.app_file(collection::FILE_NAME)).unwrap() {
            Value::Object(map) => map,
            _ => panic!("collection is not an object"),
        };
        let tags = export::unique_tags(&paths);
        let basetool = jsonio::dumps(&export::for_basetool(&stock, &tags).unwrap(), Some(1), false);
        assert_eq!(read(export::Kind::Basetool), basetool);
        assert!(basetool.contains("\"productName\": \"Glacier\"") && basetool.contains("\"receivedAt\""));
        let log = export::contract_log(&paths).unwrap();
        assert_eq!(read(export::Kind::Contracts), export::contract_log_json(&log));
        assert!(read(export::Kind::Contracts).contains("\"name\": \"Hilfe\""));
        let scmdb = jsonio::loads(&read(export::Kind::Scmdb)).unwrap();
        let version = versekit_core::edition::VERSION;
        assert_eq!(scmdb.get("watcherVersion"), Some(&Value::str(version)));
        let expected = export::for_scmdb(&stock, &tags, version, 0).unwrap();
        assert_eq!(scmdb.get("blueprints"), expected.get("blueprints"));
        let full = jsonio::loads(&read(export::Kind::Full)).unwrap();
        let expected = export::complete(&stock, &export::catalog_view(&paths), 0).unwrap();
        assert_eq!(full.get("bauplaene"), expected.get("bauplaene"));
        assert_eq!(full.get("anzahl"), Some(&Value::int(2)));
        assert!(!old.exists() && folder.join(export::OLD_FOLDER).join("scmdb-import-2026-09-13.json").exists());

        data.toggle_have(glacier);
        assert!(!data.save_failed);
        let basetool = read(export::Kind::Basetool);
        assert!(!basetool.contains("Glacier") && basetool.contains("\"productName\": \"Arctic\""), "{basetool}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An empty data folder of its own for a test.
    fn empty_paths(name: &str) -> Paths {
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;

        let dir = std::env::temp_dir().join(format!("versekit-katalog-{}-{name}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let text = dir.to_string_lossy().into_owned();
        Paths::new(Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, &text)], &text))
    }

    /// Every text a frame drew.
    fn drawn_texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        fn collect(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
            match shape {
                egui::epaint::Shape::Text(text) => out.push(text.galley.text().to_string()),
                egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut out));
        out
    }

    #[test]
    fn a_blueprint_shows_how_many_members_of_the_org_have_it_and_the_state_the_org_has_it_filters() {
        use versekit_core::language::{Choice, set_thread_language};
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut data = ListData::sample();
        let mut state = ListState::default();
        let plain = frame(&ctx, &mut data, &mut state);
        assert!(!plain.iter().any(|s| s.starts_with("Orga hat:")), "nothing of the org without its data");
        assert!(!plain.iter().any(|s| s.starts_with(&t("s_od_filter_orga"))), "no state of the filter either");
        let blueprint = data.catalog.blueprints[1].clone();
        let row = crate::org_data::made_up::blueprint(&blueprint.name, &["Vega", "Mira"]);
        data.set_org_blueprints(std::sync::Arc::new(crate::org_data::BlueprintIndex::from_rows([&row])));
        let shown = frame(&ctx, &mut data, &mut state);
        assert!(shown.contains(&tf("s_od_bp_orga", &[("n", Arg::from(2))])), "the badge: {shown:?}");
        assert!(shown.iter().any(|s| s.starts_with(&t("s_od_filter_orga"))), "the state of the filter stands there");
        // The names stand in the open row only.
        assert!(!shown.iter().any(|s| s.contains("Vega")));
        state.open = Some(1);
        let open = frame(&ctx, &mut data, &mut state);
        assert!(open.contains(&tf("s_od_bp_wer", &[("names", Arg::from("Vega, Mira"))])), "{open:?}");
        // The state narrows the list to what the org has, and falls back when the data are gone.
        state.open = None;
        state.state = 7;
        assert_eq!(shown_keys(&data, &state).into_iter().collect::<Vec<_>>(), std::slice::from_ref(&blueprint.key));
        data.set_org_blueprints(std::sync::Arc::default());
        frame(&ctx, &mut data, &mut state);
        assert_eq!(state.state, 0, "without data a stored state of the org is not kept");
    }

    /// The state „new in the game“ keeps the blueprints of the newest patch with any after a hotfix without new
    /// ones, names that patch and says it when other filters leave none of them.
    #[test]
    fn new_in_game_keeps_the_last_patch_with_blueprints_after_a_hotfix() {
        use versekit_core::language::{Choice, set_thread_language};
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let came = |n: usize, since: &str| -> Vec<Blueprint> {
            (0..n)
                .map(|i| {
                    let name = format!("Kühler {since} {i}");
                    Blueprint {
                        key: versekit_core::paths::name_key(&name),
                        name,
                        kind: "Cooler".into(),
                        since: Some(since.into()),
                        ..Blueprint::default()
                    }
                })
                .collect()
        };
        let mut blueprints = came(6, "4.10.2-live.12881860");
        blueprints.extend(came(16, "4.10.3-live.13165946"));
        let catalog = CatalogCache { version: "4.10.3-live.13220821".into(), blueprints, ..CatalogCache::default() };
        let mut data = ListData::new(catalog.clone(), HashSet::new(), HashSet::new(), HashSet::new());
        let mut state = ListState { state: 5, ..ListState::default() };
        let new: BTreeSet<String> = data.catalog.blueprints[6..].iter().map(|b| b.key.clone()).collect();
        assert_eq!(shown_keys(&data, &state), new, "the 16 of 4.10.3 after its hotfix");
        let shown = frame(&ctx, &mut data, &mut state);
        let word = tf("filter_neu_patch", &[("0", Arg::from("4.10.3"))]);
        assert!(shown.iter().any(|s| s.starts_with(&word)), "the button names the patch: {shown:?}");
        state.search = "nichts dergleichen".into();
        let empty = frame(&ctx, &mut data, &mut state);
        assert!(empty.contains(&tf("neu_leer_patch", &[("0", Arg::from("4.10.3"))])), "{empty:?}");
        // The next patch with blueprints takes over, also after its own hotfix.
        let mut next = catalog;
        next.blueprints.extend(came(59, "5.0.0-live.14000000"));
        next.version = "5.0.1-live.14100000".into();
        let data = ListData::new(next, HashSet::new(), HashSet::new(), HashSet::new());
        state.search.clear();
        assert_eq!(shown_keys(&data, &state).len(), 59);
        // Without any patch nothing is new and the empty list says so.
        let mut bare = ListData::new(CatalogCache::default(), HashSet::new(), HashSet::new(), HashSet::new());
        bare.catalog.blueprints = came(2, "x").into_iter().map(|b| Blueprint { since: None, ..b }).collect();
        bare.derive();
        assert!(shown_keys(&bare, &state).is_empty());
        assert!(frame(&ctx, &mut bare, &mut state).contains(&t("neu_leer")));
    }

    /// One frame of the list as the window runs it: take over a finished
    /// catalog, then draw. Returns the texts drawn.
    fn frame(ctx: &egui::Context, data: &mut ListData, state: &mut ListState) -> Vec<String> {
        frame_at(ctx, data, state, export::now_unix(), 900.0).0
    }

    /// One frame of the list in a page `width` wide with the clock at `now`: the texts drawn and the
    /// lines that were cut short or reach out of their room.
    fn frame_at(
        ctx: &egui::Context,
        data: &mut ListData,
        state: &mut ListState,
        now: i64,
        width: f32,
    ) -> (Vec<String>, Vec<String>) {
        frame_sized(ctx, data, state, now, egui::vec2(width, 600.0))
    }

    /// [`frame_at`] in a page of `size`.
    fn frame_sized(
        ctx: &egui::Context,
        data: &mut ListData,
        state: &mut ListState,
        now: i64,
        size: Vec2,
    ) -> (Vec<String>, Vec<String>) {
        fn cut(shape: &egui::epaint::Shape, clip: egui::Rect, out: &mut Vec<String>) {
            match shape {
                egui::epaint::Shape::Text(text) => {
                    if text.galley.elided {
                        out.push(format!("gekürzt: {:?}", text.galley.text()));
                    }
                    for row in &text.galley.rows {
                        let rect = row.rect_without_leading_space().translate(text.pos.to_vec2());
                        // Only sideways: a row at the top or bottom edge of the scrolling list is cut by the scrolling.
                        if !row.row.text().trim().is_empty()
                            && (rect.min.x < clip.min.x - 0.5 || rect.max.x > clip.max.x + 0.5)
                        {
                            out.push(format!("abgeschnitten: {:?}", row.row.text()));
                        }
                    }
                }
                egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|shape| cut(shape, clip, out)),
                _ => {}
            }
        }
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            ..Default::default()
        };
        let scheme = versekit_core::theme::current();
        let mut output = ctx.run_ui(input, |ui| {
            data.poll(ui.ctx(), state);
            show_at(ui, scheme, data, state, now);
        });
        output.textures_delta.clear();
        let mut cut_lines = Vec::new();
        output.shapes.iter().for_each(|clipped| cut(&clipped.shape, clipped.clip_rect, &mut cut_lines));
        (drawn_texts(&output.shapes), cut_lines)
    }

    /// The catalog of the sample with one blueprint more: what a patch brings.
    fn patched(catalog: &CatalogCache) -> CatalogCache {
        let mut catalog = catalog.clone();
        let mut extra = catalog.blueprints[2].clone();
        extra.name = "Neu nach dem Patch".into();
        extra.key = name_key("Neu nach dem Patch");
        catalog.blueprints.push(extra);
        catalog
    }

    /// After a patch the list comes up with the old catalog while the new one
    /// is built in the background, and takes the new one over without a
    /// second look at the user: the window never waits for the build.
    #[test]
    fn the_first_frame_does_not_wait_for_the_build() {
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
        use std::sync::{Arc, mpsc};
        use std::time::{Duration, Instant};

        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let paths = empty_paths("first-frame");
        let stale = sample_catalog();
        let new = patched(&stale);
        let (done, in_build) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        let (flag, running) = (Arc::clone(&done), Arc::clone(&in_build));
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let repaints = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&repaints);
        // Only a request of the build thread counts, not the ones egui makes itself.
        ctx.set_repaint_observer(move |info| {
            if info.delay.is_zero() && std::thread::current().name() == Some("catalog-build") {
                counter.fetch_add(1, Ordering::SeqCst);
            }
        });
        let (go, wait) = mpsc::channel::<()>();
        let copy = new.clone();
        let started = Instant::now();
        let building = Pending::spawn(move || {
            running.store(true, Ordering::SeqCst);
            // A build that takes its time: it ends when the test says so.
            wait.recv_timeout(Duration::from_secs(120)).ok()?;
            flag.store(true, Ordering::SeqCst);
            Some(copy)
        });
        let mut data = ListData::load_from(&paths, Some(stale.clone()), building).expect("a list");
        let loaded = started.elapsed();
        // The build waits up to two minutes for the test: a list that waited for it would take that long, the list
        // that does not is done far sooner, also on a loaded computer.
        assert!(loaded < Duration::from_secs(30), "the list waited {loaded:?} for the build");
        let mut state = ListState::default();
        let texts = frame(&ctx, &mut data, &mut state);
        assert!(!done.load(Ordering::SeqCst), "the first frame came before the build was done");
        assert!(data.is_building() && data.catalog == stale, "the old catalog is shown while the new one is built");
        assert!(texts.iter().any(|t| t.contains(&format!("von {}", stale.blueprints.len()))), "{texts:?}");

        // The build ends: the window is asked for a frame, and that frame shows the new catalog.
        repaints.store(0, Ordering::SeqCst);
        go.send(()).unwrap();
        let waited = Instant::now();
        while repaints.load(Ordering::SeqCst) == 0 {
            assert!(waited.elapsed() < Duration::from_secs(120), "the build did not wake the window");
            std::thread::sleep(Duration::from_millis(10));
        }
        let texts = frame(&ctx, &mut data, &mut state);
        assert!(!data.is_building() && data.catalog == new);
        assert!(texts.iter().any(|t| t.contains(&format!("von {}", new.blueprints.len()))), "{texts:?}");
        assert!(in_build.load(Ordering::SeqCst));
    }

    /// `load` is the way the window gets its list: with an archive that has
    /// changed since the cache was built, it starts with the cache at once. The
    /// archive here is no archive; a build that read it first would fail, and
    /// the list would have nothing to start with.
    #[test]
    fn load_starts_with_the_last_build_after_a_patch() {
        let _language = crate::language_lock();
        let paths = empty_paths("load-in");
        let folder = std::path::PathBuf::from(paths.app_folder());
        let channel = folder.join("LIVE");
        std::fs::create_dir_all(&channel).unwrap();
        let archive = channel.join(versekit_gamedata::ARCHIVE_NAME);
        std::fs::write(&archive, b"changed by a patch").unwrap();
        let built = sample_catalog();
        let Value::Object(mut stored) = catalog_cache::to_value(&built) else { panic!("an object") };
        // The stamp of a build of this archive in the layout of today, from another stand of the file.
        stored.insert(
            0,
            (
                "quelle".into(),
                Value::Object(vec![
                    ("format".into(), Value::int(list::CACHE_FORMAT)),
                    ("archiv".into(), Value::str(archive.to_string_lossy())),
                    ("archiv_stand".into(), Value::Null),
                    ("scmdb".into(), Value::str("-")),
                    ("versuch".into(), Value::str("0")),
                ]),
            ),
        );
        let cache = paths.app_file(list::CACHE_FILE);
        std::fs::write(&cache, jsonio::dumps(&Value::Object(stored), None, false)).unwrap();

        let offline = std::sync::Arc::new(list::Offline);
        let mut data =
            ListData::load_in_with(&paths, Some(&channel), &cache, offline).expect("the last build stands in");
        assert!(data.is_building());
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut state = ListState::default();
        assert_eq!(data.catalog, built);
        crate::wait_for(|| {
            frame(&ctx, &mut data, &mut state);
            !data.is_building()
        });
        assert!(!data.is_building(), "the build of an unreadable archive ends");
        assert_eq!(data.catalog, built, "and leaves the list as it was");
    }

    /// With no catalog at all (a first start with the game installed) the list
    /// says calmly that it is being built, and shows the catalog when it comes.
    #[test]
    fn without_any_catalog_the_list_says_it_is_being_built() {
        use std::sync::mpsc;
        use versekit_core::language::{Choice, set_thread_language};

        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let paths = empty_paths("no-catalog");
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let (go, wait) = mpsc::channel::<()>();
        let new = sample_catalog();
        let copy = new.clone();
        let building = Pending::spawn(move || {
            wait.recv().ok()?;
            Some(copy)
        });
        let mut data = ListData::load_from(&paths, None, building).expect("a list while it is built");
        let mut state = ListState::default();
        let texts = frame(&ctx, &mut data, &mut state);
        assert!(texts.iter().any(|t| *t == t_de("kat_baut")), "{texts:?}");
        assert!(!texts.iter().any(|t| *t == t_de("kein_katalog")), "{texts:?}");
        go.send(()).unwrap();
        crate::wait_for(|| {
            frame(&ctx, &mut data, &mut state);
            !data.is_building()
        });
        assert_eq!(data.catalog, new);
        assert!(ListData::load_from(&paths, None, None).is_none(), "nothing to show and nothing coming: no list");
    }

    /// How far the build stands is on the page where the player waits: in the empty list with the bar, the step
    /// and the time; over a list that is shown meanwhile as one line; a build that waits for the game says only
    /// that; at the end the result stands for a moment, a failure as a failure.
    #[test]
    fn the_list_shows_how_far_the_build_stands() {
        use std::sync::mpsc;
        use std::time::Duration;

        use versekit_core::build_progress::{Snapshot, Step};

        let paths = paths_with("fortschritt", &[]);
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let (go, wait) = mpsc::channel::<()>();
        let building = Pending::spawn(move || {
            wait.recv_timeout(Duration::from_secs(5)).ok()?;
            None
        });
        let mut data = ListData::load_from(&paths, None, building).expect("a list while it is built");
        let mut state = ListState::default();
        let at = |step, fraction, waiting| Snapshot { step, step_fraction: None, fraction, elapsed: 187, waiting };

        // A build of another test in this process must not show here: the states below are given.
        data.set_build_progress(None);
        let none = frame(&ctx, &mut data, &mut state);
        let step = |texts: &[String]| texts.iter().any(|t| t.contains(&t_de("kat_schritt_vertraege")));
        assert!(!step(&none), "no build seen, no step: {none:?}");

        data.set_build_progress(Some(at(Step::Contracts, 0.31, false)));
        let empty = frame(&ctx, &mut data, &mut state);
        assert!(empty.iter().any(|t| t == "Bauplan-Katalog: Schritt 4 von 9 · Aufträge lesen"), "{empty:?}");
        assert!(empty.iter().any(|t| t == "31 %"), "the percent of the bar: {empty:?}");
        assert!(empty.iter().any(|t| t == "seit 3:07"), "the time: {empty:?}");

        data.set_build_progress(Some(at(Step::Archive, 0.0, true)));
        let waiting = frame(&ctx, &mut data, &mut state);
        assert!(!waiting.iter().any(|t| t.contains("Schritt 1 von 9")), "a wait is no work: {waiting:?}");
        let hints = ["kat_baut_hilfe", "s_vk_wartet_spiel", "s_vk_wartet_launcher"].map(t_de);
        assert!(waiting.iter().any(|t| hints.contains(t)), "{waiting:?}");
        assert!(
            waiting.iter().any(|t| t == "Der Bauplan-Katalog wird gelesen, sobald Star Citizen geschlossen ist."),
            "the wait says what it waits for: {waiting:?}"
        );

        // A list that is shown while the new one is built has the line over it.
        let mut shown = ListData::load_from(&paths, Some(sample_catalog()), None).expect("a list");
        shown.set_build_progress(Some(at(Step::Reputation, 0.8, false)));
        let over = frame(&ctx, &mut shown, &mut state);
        assert!(over.iter().any(|t| *t == t_de("kat_fortschritt_kopf")), "{over:?}");
        assert!(over.iter().any(|t| t.starts_with("Bauplan-Katalog: Schritt 7 von 9")), "{over:?}");
        shown.set_build_progress(None);
        let after = frame(&ctx, &mut shown, &mut state);
        assert!(!after.iter().any(|t| *t == t_de("kat_fortschritt_kopf")), "no build, no line: {after:?}");

        // The end: a catalogue is told with its size, none as a failure, and it goes after a while.
        shown.set_build_ended(Some(crate::catalog_progress::Ended { blueprints: Some(540), at: 0.0 }));
        let ready = frame(&ctx, &mut shown, &mut state);
        assert!(ready.iter().any(|t| t == "Bauplan-Katalog fertig: 540 Baupläne."), "{ready:?}");
        shown.set_build_ended(Some(crate::catalog_progress::Ended { blueprints: None, at: 0.0 }));
        let failed = frame(&ctx, &mut shown, &mut state);
        assert!(failed.iter().any(|t| *t == t_de("kat_fehler")), "{failed:?}");
        go.send(()).ok();
    }

    /// Paths of a throwaway data folder with variables of the made-up machine.
    fn paths_with(name: &str, extra: &[(&str, &str)]) -> Paths {
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;

        let dir = std::env::temp_dir().join(format!("versekit-katalog-{}-{name}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let text = dir.to_string_lossy().into_owned();
        let mut vars = vec![(versekit_core::envvars::ENV_HOME, text.as_str())];
        vars.extend_from_slice(extra);
        Paths::new(Host::new(Flavor::native(), &vars, &text))
    }

    /// A list whose build has not ended: the sender ends it.
    fn building_list(paths: &Paths) -> (ListData, std::sync::mpsc::Sender<()>) {
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let new = sample_catalog();
        let building = Pending::spawn(move || {
            wait.recv().ok()?;
            Some(new)
        });
        (ListData::load_from(paths, None, building).expect("a list while it is built"), go)
    }

    /// The hint under "is being built" says what the build waits for: that the game is closed, or that the launcher
    /// is done; without a reason it says only that it takes a moment.
    #[test]
    fn the_page_says_what_the_build_waits_for() {
        use versekit_core::archive_lock::WaitReason;
        use versekit_core::language::{Choice, set_thread_language};

        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut state = ListState::default();
        // A log written just now in the game folder: the game runs, the build waits for it.
        let game = std::env::temp_dir().join(format!("versekit-katalog-spiel-{}", versekit_core::testdir::run_tag()));
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("Game.log"), "").unwrap();
        let folder = game.to_string_lossy().into_owned();
        let running = paths_with(
            "wartet-spiel",
            &[
                (versekit_core::game_start::ENV_NO_PROCESS, "1"),
                (versekit_core::paths::ENV_INSTALL_DIR, folder.as_str()),
            ],
        );
        let (mut waiting, _go) = building_list(&running);
        // The first frame asks beside the window and claims nothing; the next one has the answer.
        let texts = frame(&ctx, &mut waiting, &mut state);
        assert!(!texts.iter().any(|t| *t == t_de("s_vk_wartet_spiel")), "{texts:?}");
        waiting.game_look.look.settle();
        let texts = frame(&ctx, &mut waiting, &mut state);
        assert!(texts.iter().any(|t| *t == t_de("kat_baut")), "{texts:?}");
        assert!(texts.iter().any(|t| *t == t_de("s_vk_wartet_spiel")), "{texts:?}");
        assert!(!texts.iter().any(|t| *t == t_de("kat_baut_hilfe")), "{texts:?}");
        // A machine with nothing in the way: the plain hint.
        let free = paths_with(
            "wartet-nichts",
            &[(versekit_core::game_start::ENV_NO_PROCESS, "1"), (versekit_core::paths::ENV_TEST_MACHINE, "x")],
        );
        let (mut going, _go) = building_list(&free);
        let _ = frame(&ctx, &mut going, &mut state);
        going.game_look.look.settle();
        let texts = frame(&ctx, &mut going, &mut state);
        assert!(texts.iter().any(|t| *t == t_de("kat_baut_hilfe")), "{texts:?}");
        assert!(!texts.iter().any(|t| *t == t_de("s_vk_wartet_spiel")), "{texts:?}");
        // The launcher has its own words, in both languages.
        assert_eq!(wait_hint_key(Some(WaitReason::LauncherPatching)), "s_vk_wartet_launcher");
        assert_eq!(wait_hint_key(Some(WaitReason::GameRunning)), "s_vk_wartet_spiel");
        assert_eq!(wait_hint_key(None), "kat_baut_hilfe");
        assert!(t_de("s_vk_wartet_launcher").contains("Launcher"));
        set_thread_language(Choice::En);
        assert!(
            t("s_vk_wartet_launcher").contains("Launcher") && t("s_vk_wartet_launcher") != t_de("s_vk_wartet_launcher")
        );
        set_thread_language(Choice::De);
    }

    /// Without a catalog (it is being built, or none can be had) the list shows the blueprints of the collection by
    /// name, marked as not in the catalog, instead of an empty page.
    /// A held blueprint with no known way stands in the list; unticked it leaves, gained it comes back, and the open
    /// row stays on its blueprint while the rows move.
    #[test]
    fn a_held_blueprint_without_a_known_way_comes_and_goes_with_its_tick() {
        let blueprint = |name: &str, no_way: bool| Blueprint {
            key: name_key(name),
            name: name.into(),
            no_way,
            ..Blueprint::default()
        };
        let catalog = CatalogCache {
            blueprints: vec![blueprint("Arrow", false), blueprint("Glacier", true), blueprint("Tarantula", false)],
            ..CatalogCache::default()
        };
        let mut data = ListData::new(CatalogCache::default(), HashSet::new(), HashSet::new(), HashSet::new());
        data.hide_no_way = true;
        let mut state = ListState::default();
        assert!(data.replace_catalog(catalog, &mut state));
        let names = |data: &ListData| data.catalog.blueprints.iter().map(|b| b.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&data), ["Arrow", "Tarantula"]);
        let entry = |name: &str| (name_key(name), Value::Object(vec![("name".into(), Value::str(name))]));
        let holding = |names: &[&str]| {
            let entries = names.iter().map(|n| entry(n)).collect();
            vec![("bauplaene".to_string(), Value::Object(entries))]
        };
        state.open = Some(1);
        state.open_was = Some((1, name_key("Tarantula")));
        data.take_collection(&holding(&["Glacier"]));
        state.keep_open(&data);
        assert_eq!(names(&data), ["Arrow", "Glacier", "Tarantula"], "gained: in its place");
        assert_eq!((state.open, data.held_count()), (Some(2), 1));
        data.toggle_have(1);
        state.keep_open(&data);
        assert_eq!(names(&data), ["Arrow", "Tarantula"], "unticked: gone");
        assert_eq!((state.open, data.held_count()), (Some(1), 0));
    }

    #[test]
    fn owned_blueprints_show_when_the_catalog_is_missing() {
        use versekit_core::language::{Choice, set_thread_language};

        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let paths = empty_paths("eigene-ohne-katalog");
        let file = paths.app_file(collection::FILE_NAME);
        std::fs::write(
            &file,
            r#"{"bauplaene": {"alpha rifle": {"name": "Alpha Rifle", "quelle": "game"}, "beta helmet": {"name": "Beta Helmet"}}}"#,
        )
        .unwrap();
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut state = ListState::default();
        let (mut data, go) = building_list(&paths);
        let mark = t_de("s_be_nicht_kat");
        let texts = frame(&ctx, &mut data, &mut state);
        assert!(texts.iter().any(|t| *t == format!("Alpha Rifle · {mark}")), "{texts:?}");
        assert!(texts.iter().any(|t| *t == format!("Beta Helmet · {mark}")), "{texts:?}");
        assert!(
            texts.iter().any(|t| t.contains("(2)") && t.contains("Baupläne")),
            "the count stands in the head: {texts:?}"
        );
        // No catalog and none coming: the same names stand under the plain notice.
        let mut none = ListData::load_from(&paths, Some(CatalogCache::default()), None).expect("a list");
        // No build: a build another test of this process runs meanwhile must not turn the notice.
        none.set_build_progress(None);
        let texts = frame(&ctx, &mut none, &mut state);
        assert!(texts.iter().any(|t| *t == t_de("kein_katalog")), "{texts:?}");
        assert!(texts.iter().any(|t| *t == format!("Alpha Rifle · {mark}")), "{texts:?}");
        // The catalog comes: the list is the list, the names are no longer put aside.
        go.send(()).unwrap();
        crate::wait_for(|| {
            frame(&ctx, &mut data, &mut state);
            !data.is_building()
        });
        let texts = frame(&ctx, &mut data, &mut state);
        assert!(!texts.iter().any(|t| *t == format!("Alpha Rifle · {mark}")), "{texts:?}");
        // A collection without a name shows nothing of this.
        let quiet = empty_paths("eigene-keine");
        let (mut empty, _go) = building_list(&quiet);
        let texts = frame(&ctx, &mut empty, &mut state);
        assert!(!texts.iter().any(|t| t.contains(&mark)), "{texts:?}");
    }

    /// A build that fails leaves the list as it is; one without any catalog
    /// falls back to the plain empty page.
    #[test]
    fn a_failed_build_leaves_the_list_alone() {
        use versekit_core::language::{Choice, set_thread_language};

        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let paths = empty_paths("failed");
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let stale = sample_catalog();
        let mut data = ListData::load_from(&paths, Some(stale.clone()), Pending::spawn(|| None)).unwrap();
        let mut state = ListState::default();
        crate::wait_for(|| {
            frame(&ctx, &mut data, &mut state);
            !data.is_building()
        });
        assert!(!data.is_building() && data.catalog == stale);

        let mut empty = ListData::load_from(&paths, None, Pending::spawn(|| None)).unwrap();
        crate::wait_for(|| {
            if !empty.is_building() {
                return true;
            }
            frame(&ctx, &mut empty, &mut state);
            false
        });
        // No build: a build another test of this process runs meanwhile must not turn the notice.
        empty.set_build_progress(None);
        let texts = frame(&ctx, &mut empty, &mut state);
        assert!(texts.iter().any(|t| *t == t_de("kein_katalog")), "{texts:?}");
    }

    /// A catalog file in the layout of today, up to date for no archive (the supply is offline).
    fn write_current_catalog(cache: &str, catalog: &CatalogCache) {
        let Value::Object(mut stored) = catalog_cache::to_value(catalog) else { panic!("an object") };
        stored.insert(
            0,
            (
                "quelle".into(),
                Value::Object(vec![
                    ("format".into(), Value::int(list::CACHE_FORMAT)),
                    ("archiv".into(), Value::Null),
                    ("archiv_stand".into(), Value::Null),
                    ("scmdb".into(), Value::str("-")),
                    ("versuch".into(), Value::str("0")),
                ]),
            ),
        );
        std::fs::write(cache, jsonio::dumps(&Value::Object(stored), None, false)).unwrap();
    }

    /// The window keeps running across a patch: the overlay builds the catalog anew and writes the file, and the
    /// open list takes it over at its next look, once, without a restart.
    #[test]
    fn the_list_takes_over_the_catalog_another_process_built() {
        let _language = crate::language_lock();
        let paths = empty_paths("follow");
        let cache = paths.app_file(list::CACHE_FILE);
        let old = sample_catalog();
        write_current_catalog(&cache, &old);
        let mut data = ListData::load_archive(&paths, None, &cache, std::sync::Arc::new(list::Offline)).expect("list");
        assert!(!data.is_building());
        assert_eq!(data.catalog, old);
        let mut state = ListState::default();
        assert!(!data.follow_catalog(0.0, &mut state), "nothing changed");
        let new = patched(&old);
        write_current_catalog(&cache, &new);
        assert!(!data.follow_catalog(1.0, &mut state), "not before the next look");
        assert!(data.follow_catalog(CATALOG_LOOK, &mut state), "taken over at the next look");
        assert_eq!(data.catalog, new);
        assert!(!data.is_building(), "an up-to-date file is shown, not built again");
        assert!(!data.follow_catalog(2.0 * CATALOG_LOOK, &mut state), "and only once");
    }

    /// A build of the list's own that fails (the launcher was still writing the archive) is no end: after
    /// [`CATALOG_RETRY`] the list builds again, without a restart.
    #[test]
    fn a_failed_build_of_the_list_is_tried_again_later() {
        let _language = crate::language_lock();
        let paths = empty_paths("follow-retry");
        let folder = std::path::PathBuf::from(paths.app_folder());
        let channel = folder.join("LIVE");
        std::fs::create_dir_all(&channel).unwrap();
        let archive = channel.join(versekit_gamedata::ARCHIVE_NAME);
        std::fs::write(&archive, b"half written by the launcher").unwrap();
        let cache = paths.app_file(list::CACHE_FILE);
        let offline = std::sync::Arc::new(list::Offline);
        let mut data = ListData::load_archive(&paths, Some(&archive), &cache, offline).expect("a list while it builds");
        assert!(data.is_building());
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut state = ListState::default();
        crate::wait_for(|| {
            frame(&ctx, &mut data, &mut state);
            !data.is_building()
        });
        assert!(!data.is_building(), "the build of the unreadable archive ended without a catalog");
        let ended = ctx.input(|i| i.time);
        assert!(!data.follow_catalog(ended + CATALOG_LOOK, &mut state));
        assert!(!data.is_building(), "not at once again");
        data.follow_catalog(ended + CATALOG_RETRY, &mut state);
        assert!(data.is_building(), "tried again after the wait, though no file changed");
    }

    /// The open row stays open at its blueprint when the catalog changes
    /// under it, and a catalog equal to the shown one changes nothing.
    #[test]
    fn the_open_row_follows_its_blueprint_across_the_swap() {
        let paths = empty_paths("swap");
        let stale = sample_catalog();
        let mut data = ListData::load_with(&paths, stale.clone());
        let at = 7;
        let key = data.catalog.blueprints[at].key.clone();
        let mut state = ListState { open: Some(at), more_ways: true, ..ListState::default() };

        assert!(!data.replace_catalog(stale.clone(), &mut state), "an equal catalog is no change");
        assert_eq!((state.open, state.more_ways), (Some(at), true));

        // Two blueprints come in before it: the row moves down by two.
        let mut moved = stale.clone();
        for name in ["Zwischen Eins", "Zwischen Zwei"] {
            let mut extra = moved.blueprints[0].clone();
            extra.name = name.into();
            extra.key = name_key(name);
            moved.blueprints.insert(0, extra);
        }
        assert!(data.replace_catalog(moved.clone(), &mut state));
        assert_eq!(state.open, Some(at + 2));
        assert_eq!(data.catalog.blueprints[at + 2].key, key);
        assert_eq!(data.categories.len(), moved.blueprints.len(), "what hangs on the catalog is worked out again");
        assert!(state.more_ways);

        // Its blueprint is gone: the row closes.
        let mut gone = moved.clone();
        gone.blueprints.retain(|b| b.key != key);
        assert!(data.replace_catalog(gone, &mut state));
        assert_eq!((state.open, state.more_ways), (None, false));
    }

    /// A find the overlay writes into the collection shows in the open list, without opening it anew; the file
    /// is looked at once a second, and one that did not change is not read again.
    #[test]
    fn a_find_written_by_the_overlay_shows_in_the_open_list() {
        let paths = empty_paths("fund-vom-overlay");
        let mut data = ListData::load_with(&paths, sample_catalog());
        let name = data.catalog.blueprints[0].name.clone();
        assert!(!data.have.contains(&name_key(&name)));
        assert!(!data.follow_collection(0.0), "nothing written since the list was read");
        // The overlay, in a process of its own, writes the find.
        let collection = Collection {
            paths: &paths,
            catalog: &collection::NoCatalog,
            names: &NoEnglishNames,
            exports: &collection::NoExports,
            clock: collection::now_text,
        };
        let mut stock = collection.load();
        assert!(collection.add(&mut stock, &name, "log", None));
        assert!(collection.save(&mut stock));
        assert!(!data.follow_collection(0.5), "looked at once a second");
        assert!(data.follow_collection(1.0), "the second after: read again");
        assert!(data.have.contains(&name_key(&name)), "the find stands in the list");
        assert!(data.received.contains_key(&name_key(&name)), "with its time");
        assert!(!data.follow_collection(2.0), "unchanged: not read again");
    }

    /// The sample page shows made-up scans: two open questions with a drawn strip and candidates out of the sample
    /// catalog, and the last scans of every outcome, so that the tab "Scans" of the pictures is not empty.
    #[test]
    fn the_sample_list_holds_made_up_scans_for_its_tab() {
        let data = ListData::sample();
        assert_eq!(data.scan_all.len(), 2);
        for question in &data.scan_all {
            assert!(
                question.candidates.len() == 2 && question.candidates.iter().all(|c| !c.is_empty()),
                "{question:?}"
            );
            let known = |name: &String| data.catalog.blueprints.iter().any(|b| &b.name == name);
            assert!(question.candidates.iter().all(known), "the candidates are blueprints of the sample catalog");
            let picture = question.picture.as_deref().expect("a drawn strip");
            let decoded = image::load_from_memory(picture).expect("a PNG");
            assert_eq!((decoded.width(), decoded.height()), (240, 64));
        }
        assert_ne!(data.scan_all[0].picture, data.scan_all[1].picture, "the strips differ");
        for outcome in ["frage", "erfasst", "schon", "keiner"] {
            assert!(data.scans.iter().any(|s| s.what == outcome), "{outcome}: {:?}", data.scans);
        }
        assert!(data.scans.windows(2).all(|pair| pair[0].at > pair[1].at), "newest first");
    }

    /// A blueprint the scan at the crafting terminal read unsure comes to the open list as a question; the choice
    /// writes it into the collection with the source of the scan, and the question goes. None of them writes nothing.
    #[test]
    fn a_question_of_the_blueprint_scan_is_answered_in_the_list() {
        let paths = empty_paths("bauplan-frage");
        let mut data = ListData::load_with(&paths, sample_catalog());
        let (first, second) = (data.catalog.blueprints[0].name.clone(), data.catalog.blueprints[1].name.clone());
        assert!(data.scan_question.is_empty());
        let ask = |names: &[String]| {
            let question =
                versekit_core::blueprint_scan::Question { candidates: names.to_vec(), at: 0, ..Default::default() };
            versekit_core::blueprint_scan::ask(&paths, question).expect("ask");
        };
        ask(&[first.clone(), second.clone()]);
        assert!(data.follow_collection(0.0), "the question comes");
        assert_eq!(data.scan_question, [first.clone(), second.clone()]);
        data.answer_scan(Some(&second));
        assert!(data.scan_question.is_empty(), "answered: gone");
        assert!(data.have.contains(&name_key(&second)) && !data.have.contains(&name_key(&first)));
        assert_eq!(data.received.get(&name_key(&second)).map(|(_, s)| s.as_str()), Some("scan"));
        ask(std::slice::from_ref(&first));
        assert!(data.follow_collection(2.0));
        data.answer_scan(None);
        assert!(data.scan_question.is_empty() && !data.have.contains(&name_key(&first)), "none of them");

        // Several questions wait one behind the other, oldest first; none is lost.
        ask(std::slice::from_ref(&first));
        ask(std::slice::from_ref(&second));
        assert!(data.follow_collection(4.0));
        assert_eq!((data.scan_question.clone(), data.scan_waiting), (vec![first.clone()], 1));
        data.answer_scan(Some(&first));
        assert_eq!((data.scan_question.clone(), data.scan_waiting), (vec![second.clone()], 0), "the next one");
        data.answer_scan(None);

        // In the table of the scans view any row can be answered, not only the oldest.
        ask(std::slice::from_ref(&first));
        ask(std::slice::from_ref(&second));
        assert!(data.follow_collection(5.0));
        data.answer_scan_at(1, Some(&second));
        let left: Vec<_> = data.scan_all.iter().map(|q| q.candidates.clone()).collect();
        assert_eq!(left, [vec![first.clone()]], "the second row is answered, the first waits");
        data.answer_scan_at(0, None);
        assert!(data.scan_all.is_empty());
        // Every scan stands in the line of the last scans, one already there too.
        let sure = versekit_core::blueprint_scan::Outcome {
            certainty: versekit_core::blueprint_scan::Certainty::Sure,
            name: Some(first.clone()),
            candidates: vec![first.clone()],
            lines: vec![first.clone()],
            picture: None,
        };
        versekit_core::blueprint_scan::record(&paths, &sure).expect("record");
        assert!(data.follow_collection(6.0));
        assert_eq!(data.scans.first().map(|s| (s.what.as_str(), s.name.as_str())), Some(("schon", first.as_str())));
        assert!(data.scan_question.is_empty());
    }

    /// Blueprints without a known way stay out of a catalog that comes later,
    /// as of the first.
    #[test]
    fn a_later_catalog_keeps_hiding_blueprints_without_a_way() {
        let paths = empty_paths("hidden");
        let mut data = ListData::load_with(&paths, sample_catalog());
        assert!(data.hide_no_way);
        let mut with = sample_catalog();
        with.blueprints[0].no_way = true;
        let total = with.blueprints.len();
        let mut state = ListState::default();
        assert!(data.replace_catalog(with.clone(), &mut state));
        assert_eq!(data.catalog.blueprints.len(), total - 1);

        // With `alle_bauplaene` on, they come in.
        let mut all = ListData::load_with(&paths, sample_catalog());
        all.hide_no_way = false;
        assert!(all.replace_catalog(with, &mut state));
        assert_eq!(all.catalog.blueprints.len(), total);
    }

    /// The switch of the page Erkennung brings the blueprints without a way in and takes them out again,
    /// without a new start.
    #[test]
    fn the_switch_for_blueprints_without_a_way_changes_the_list_at_once() {
        let paths = empty_paths("schalter");
        let mut data = ListData::load_with(&paths, sample_catalog());
        let mut with = sample_catalog();
        with.blueprints[0].no_way = true;
        let total = with.blueprints.len();
        let mut state = ListState::default();
        assert!(data.follow_all(with.clone(), false, &mut state) || data.catalog.blueprints.len() == total - 1);
        assert_eq!(data.catalog.blueprints.len(), total - 1, "off: the one without a way stays out");
        assert!(data.follow_all(with.clone(), true, &mut state), "on: it comes in");
        assert_eq!(data.catalog.blueprints.len(), total);
        assert!(data.follow_all(with, false, &mut state), "off again: it goes");
        assert_eq!(data.catalog.blueprints.len(), total - 1);
    }

    /// A filter choice that the new catalog no longer offers is dropped, one
    /// it still offers stays.
    #[test]
    fn a_filter_choice_the_new_catalog_lacks_is_dropped() {
        let paths = empty_paths("picks");
        let mut data = ListData::load_with(&paths, sample_catalog());
        let mut state = ListState::default();
        state.picks[3] = "9".into();
        state.picks[4] = "f:Foxwell Enforcement".into();
        let choices = filter_choices(&data, "");
        assert!(choices[4].iter().any(|(v, _)| v == "f:Foxwell Enforcement"), "the sample offers it");
        let mut new = sample_catalog();
        for blueprint in &mut new.blueprints {
            for way in &mut blueprint.ways {
                if way.faction == "Foxwell Enforcement" {
                    way.faction = "Covalex Shipping".into();
                }
            }
        }
        assert!(data.replace_catalog(new, &mut state));
        assert_eq!(state.picks[3], "", "size 9 does not exist");
        assert_eq!(state.picks[4], "", "no way is offered by that faction any more");
        state.picks[2] = "Military".into();
        assert!(data.replace_catalog(sample_catalog(), &mut state));
        assert_eq!(state.picks[2], "Military", "a choice that is still offered stays");
    }

    /// The text of a key in German, whatever language the test run has set.
    fn t_de(key: &str) -> String {
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        t(key)
    }

    #[test]
    fn patterns_at_word_bounds() {
        assert!(at_word_bounds("abc-mk4 legs grey", "mk4 legs"));
        assert!(!at_word_bounds("warden backpack purgatory camo", "arden backpack"));
        assert!(at_word_bounds("warden backpack", "warden backpack"));
    }

    #[test]
    fn a_blueprint_shows_and_finds_the_maker_of_the_crafting_page() {
        let mut data = ListData::sample();
        data.catalog.blueprints[0].maker = None;
        data.catalog.blueprints[1].maker = Some("Own Maker".into());
        data.catalog.blueprints[2].maker = Some("Only Here".into());
        let keys = [0, 1].map(|i| data.catalog.blueprints[i].key.clone());
        assert!(!keys.contains(&data.catalog.blueprints[2].key));
        data.makers = std::sync::Arc::new(keys.into_iter().map(|key| (key, "Caldera".to_string())).collect());
        let state = ListState::default();
        for (i, maker) in [(0, "Caldera"), (1, "Caldera"), (2, "Only Here")] {
            assert!(sub_line(&data, &data.catalog.blueprints[i]).ends_with(maker), "{i}");
            assert!(passes(&data, &state, i, &maker.to_lowercase(), None), "{i}");
        }
        assert!(!passes(&data, &state, 1, "own maker", None), "the search finds what is shown");
    }

    #[test]
    fn sample_has_no_grades_where_the_game_has_none() {
        let data = ListData::sample();
        let helmet = data.catalog.blueprints.iter().find(|b| b.kind == "Char_Armor_Helmet").unwrap();
        let cooler = data.catalog.blueprints.iter().find(|b| b.kind == "Cooler").unwrap();
        assert!(!sub_line(&data, helmet).contains(" · A"), "{}", sub_line(&data, helmet));
        assert!(cooler.class.is_some() && helmet.class.is_none());
        assert!(data.grade_kinds.contains("Cooler") && !data.grade_kinds.contains("Char_Armor_Helmet"));
    }

    /// A jump from the progress to a kind, then a category picked in the filter: the list shows what the menu
    /// counts for that category, not the empty intersection. And a jump after a picked category drops it.
    #[test]
    fn a_category_picked_after_a_jump_from_the_progress_shows_what_its_menu_counts() {
        let data = ListData::sample();
        let shown = |state: &ListState| -> Vec<usize> {
            (0..data.catalog.blueprints.len()).filter(|&i| passes(&data, state, i, "", None)).collect()
        };
        let helmet = data.catalog.blueprints.iter().position(|b| b.kind == "Char_Armor_Helmet").expect("a helmet");
        let cooler = data.catalog.blueprints.iter().position(|b| b.kind == "Cooler").expect("a cooler");
        let category = data.categories[cooler].0.clone();
        assert_ne!(category, data.categories[helmet].0, "the sample: helmet and cooler in different categories");
        let mut state = ListState::default();
        state.jump(ListJump::Kind(bp::kind_readable("Char_Armor_Helmet")), "Fortschritt".into());
        assert!(shown(&state).contains(&helmet) && !shown(&state).contains(&cooler), "the jump shows the helmets");
        // The category as the menu offers it, with its count.
        let counted: usize = filter_choices(&data, "")[0]
            .iter()
            .find(|(value, _)| *value == category)
            .and_then(|(_, label)| label.rsplit('(').next()?.trim_end_matches(')').parse().ok())
            .expect("the menu counts the category");
        state.picks[0] = category.clone();
        state.category_picked();
        let rows = shown(&state);
        assert_eq!(rows.len(), counted, "the list shows what the menu counts: {rows:?}");
        assert!(rows.contains(&cooler) && state.kind.is_none() && state.jump.is_none());
        // The other way round: a jump drops the picked category.
        state.jump(ListJump::Kind(bp::kind_readable("Char_Armor_Helmet")), "Fortschritt".into());
        assert!(state.picks[0].is_empty() && shown(&state).contains(&helmet));
        // A contract stays when a category is picked, and so does the label that loosens it.
        let mut contract = ListState::default();
        contract.jump(ListJump::Contract("Auftrag".into(), BTreeSet::new()), "Aufträge".into());
        contract.picks[0] = category;
        contract.category_picked();
        assert!(contract.contract.is_some() && contract.jump.is_some());
    }

    /// The subtypes come from the recipe the catalog carries (`rezept_*`, as the build from the game data writes
    /// them): ship weapons split into gatling and repeater, hand weapons into pistol and rifle, and a picked subtype
    /// narrows the list to it.
    #[test]
    fn the_subtypes_of_the_list_come_from_the_recipe() {
        let _language = crate::language_lock();
        let source = r#"{"version": "4.12.0-live.1", "bauplaene": {
            "a": {"n": "Alpha Gatling", "a": "WeaponGun", "sub": "Gun", "s": 4,
                "rezept_tag": "BP_CRAFT_APAR_BallisticGatling_S4", "rezept_unterart": "ballistic", "rezept_art": "weapons"},
            "b": {"n": "Beta Repeater", "a": "WeaponGun", "sub": "Gun", "s": 2,
                "rezept_tag": "BP_CRAFT_KLWE_LaserRepeater_S2", "rezept_unterart": "laser", "rezept_art": "weapons"},
            "c": {"n": "Gamma Pistol", "a": "WeaponPersonal", "sub": "Small",
                "rezept_tag": "BP_CRAFT_behr_pistol_ballistic_01", "rezept_unterart": "pistol", "rezept_art": "weapons"},
            "d": {"n": "Delta Rifle", "a": "WeaponPersonal", "sub": "Medium",
                "rezept_tag": "BP_CRAFT_behr_rifle_ballistic_01", "rezept_unterart": "rifle", "rezept_art": "weapons"},
            "e": {"n": "Epsilon Gun", "a": "WeaponGun", "sub": "Gun"}
        }}"#;
        let catalog = catalog_cache::parse(&jsonio::loads(source).expect("the catalog"));
        let data = ListData::new(catalog, HashSet::new(), HashSet::new(), HashSet::new());
        let subtypes = |kind: &str| -> BTreeSet<String> {
            filter_choices(&data, kind)[1].iter().skip(1).map(|(value, _)| value.clone()).collect()
        };
        assert_eq!(
            subtypes("schiffswaffe"),
            BTreeSet::from(["ballistic_gatling".to_string(), "laser_repeater".to_string()]),
            "the ship weapons split by the tag of their recipe"
        );
        assert_eq!(
            subtypes("fpswaffe"),
            BTreeSet::from(["gewehr".to_string(), "pistole".to_string()]),
            "the hand weapons split by the subtype of their recipe"
        );
        let mut state = ListState::default();
        state.picks[0] = "schiffswaffe".into();
        assert_eq!(shown_keys(&data, &state).len(), 3, "a blueprint without a recipe stays in its category");
        state.picks[1] = "ballistic_gatling".into();
        assert_eq!(shown_keys(&data, &state), BTreeSet::from(["alpha gatling".to_string()]));
    }

    /// A blueprint with one way, `further` more ways and the contract of way `w` named `Auftrag {w}`.
    fn with_ways(further: usize) -> ListData {
        let ways = (0..=further)
            .map(|w| Way {
                contract: format!("Auftrag {w}"),
                kind: "Mercenary".into(),
                faction: "Foxwell Enforcement".into(),
                reward: Some(25_000),
                rank: Some("Contractor".into()),
                rank_reputation: Some(2_200),
                place: Some(Place { system: "Stanton".into(), places: vec!["Hurston".into()], more: 0 }),
                ..Way::default()
            })
            .collect();
        let blueprint = Blueprint {
            key: "viele wege".into(),
            name: "Viele Wege".into(),
            kind: "Cooler".into(),
            ways,
            ..Blueprint::default()
        };
        let catalog = CatalogCache { blueprints: vec![blueprint], ..CatalogCache::default() };
        ListData::new(catalog, HashSet::new(), HashSet::new(), HashSet::new())
    }

    /// A way without a reward but with a kept base value shows it as "ca.", written out and among the further ways.
    #[test]
    fn a_kept_base_value_shows_as_about() {
        use versekit_core::language::Choice;
        let _language = crate::language_lock();
        for (choice, about) in [(Choice::De, "ca. 34"), (Choice::En, "approx. 34")] {
            versekit_core::language::set_thread_language(choice);
            let ctx = egui::Context::default();
            crate::install(&ctx);
            let mut data = with_ways(1);
            for way in &mut data.catalog.blueprints[0].ways {
                (way.reward, way.reward_base) = (None, Some(34_000));
            }
            let mut state = ListState { open: Some(0), more_ways: true, ..ListState::default() };
            let mut drawn = Vec::new();
            for _ in 0..4 {
                (drawn, _) = frame_sized(&ctx, &mut data, &mut state, export::now_unix(), egui::vec2(900.0, 1000.0));
            }
            let shown = drawn.iter().filter(|text| text.contains(about)).count();
            assert_eq!(shown, 2, "{choice:?}: {drawn:#?}");
        }
        versekit_core::language::set_thread_language(Choice::De);
    }

    /// A rank asked for beside the contract's own stands in "Where from?", written out and among the further ways.
    #[test]
    fn an_extra_rank_stands_with_the_way() {
        use versekit_core::language::{Lang, with_language};
        let _language = crate::language_lock();
        for (lang, label, text) in [
            (Lang::De, "Außerdem nötig", "Interstellar Transport Guild: Sr. Contractor (2.600 Ruf)"),
            (Lang::En, "Also needed", "Interstellar Transport Guild: Sr. Contractor (2,600 reputation)"),
        ] {
            with_language(lang, || {
                let ctx = egui::Context::default();
                crate::install(&ctx);
                let mut data = with_ways(1);
                for way in &mut data.catalog.blueprints[0].ways {
                    way.also = vec![ExtraRank {
                        who: "Interstellar Transport Guild".into(),
                        rank: "Sr. Contractor".into(),
                        reputation: 2_600,
                        ..ExtraRank::default()
                    }];
                }
                let mut state = ListState { open: Some(0), more_ways: true, ..ListState::default() };
                let mut drawn = Vec::new();
                for _ in 0..4 {
                    (drawn, _) =
                        frame_sized(&ctx, &mut data, &mut state, export::now_unix(), egui::vec2(900.0, 1000.0));
                }
                assert!(drawn.iter().any(|d| d == label), "{drawn:#?}");
                assert_eq!(drawn.iter().filter(|d| d.contains(text)).count(), 2, "{drawn:#?}");
            });
        }
    }

    /// The further ways roll in a room of their own: with many of them the box grows by no more than the height
    /// limit and the last way waits below; with few the room shrinks to them and shows all. Nothing is cut, in any
    /// size and both languages.
    #[test]
    fn many_further_ways_roll_in_a_room_of_their_own() {
        use versekit_core::language::Choice;
        let _language = crate::language_lock();
        let now = export::now_unix();
        let mut findings = Vec::new();
        for choice in [Choice::De, Choice::En] {
            versekit_core::language::set_thread_language(choice);
            let (smallest, largest) = versekit_core::font_size::POINTS_RANGE;
            for points in [smallest, largest] {
                for width in [560.0, 1600.0] {
                    let place = format!("{choice:?} Größe {points} Breite {width}");
                    let ctx = egui::Context::default();
                    crate::install(&ctx);
                    crate::apply_size(&ctx, points);
                    // The height of the box with the further ways folded and unfolded.
                    let height = |further: usize, unfolded: bool| {
                        let mut data = with_ways(further);
                        let mut state = ListState { open: Some(0), more_ways: unfolded, ..ListState::default() };
                        let (mut drawn, mut cut) = (Vec::new(), Vec::new());
                        for _ in 0..4 {
                            (drawn, cut) = frame_sized(&ctx, &mut data, &mut state, now, egui::vec2(width, 1000.0));
                        }
                        (state.detail_height, drawn, cut)
                    };
                    // The page of the test frames is 1000 high.
                    let limit = further_ways_limit(1000.0);
                    let (folded, _, _) = height(30, false);
                    let (unfolded, drawn, cut) = height(30, true);
                    let grown = unfolded - folded;
                    if grown > limit + 12.0 {
                        findings.push(format!("{place}: 30 ways grow the box by {grown} (limit {limit})"));
                    }
                    let first = drawn.iter().any(|d| d.contains("Auftrag 1"));
                    if !first || drawn.iter().any(|d| d.contains("Auftrag 30")) {
                        findings.push(format!("{place}: not the first further way at the top of its room"));
                    }
                    if !cut.is_empty() {
                        findings.push(format!("{place}: {cut:?}"));
                    }
                    let (_, drawn, cut) = height(2, true);
                    if !drawn.iter().any(|d| d.contains("Auftrag 2")) {
                        findings.push(format!("{place}: two further ways do not all show"));
                    }
                    if !cut.is_empty() {
                        findings.push(format!("{place}: {cut:?}"));
                    }
                }
            }
        }
        versekit_core::language::set_thread_language(Choice::De);
        assert!(findings.is_empty(), "weitere Wege:\n{}", findings.join("\n"));
    }

    #[test]
    fn states_split_the_list() {
        let data = ListData::sample();
        let state = ListState::default();
        let all: Vec<usize> =
            (0..data.catalog.blueprints.len()).filter(|&i| passes(&data, &state, i, "", None)).collect();
        let have = all.iter().filter(|&&i| fits_state(&data, i, 1)).count();
        let missing = all.iter().filter(|&&i| fits_state(&data, i, 2)).count();
        assert_eq!(have + missing, all.len());
        assert!(all.iter().any(|&i| fits_state(&data, i, 6)), "some can be lost by rising");
    }

    /// The seconds of a local time `YYYY-MM-DD HH:MM:SS`.
    fn at(text: &str) -> i64 {
        export::local_stamp(text).expect("a readable time")
    }

    /// A time stamp as the collection writes it.
    fn collection_time(seconds: i64) -> String {
        let time = formats::local_time(seconds).expect("a local time");
        formats::strftime("%Y-%m-%d %H:%M:%S", &time)
    }

    /// The sample list where only the first blueprints are owned, received at `times` from `sources`.
    fn received_list(times: &[&str], sources: &[&str]) -> ListData {
        let mut data = ListData::sample();
        data.have.clear();
        data.received.clear();
        for (n, (blueprint, time)) in data.catalog.blueprints.clone().iter().zip(times).enumerate() {
            data.have.insert(blueprint.key.clone());
            data.received.insert(blueprint.key.clone(), (at(time), sources[n % sources.len()].to_string()));
        }
        data
    }

    fn keys_of(data: &ListData, numbers: &[usize]) -> BTreeSet<String> {
        numbers.iter().map(|&n| data.catalog.blueprints[n].key.clone()).collect()
    }

    /// Each period lists exactly the blueprints received in it: the edges of the day, the rolling days and
    /// the month to the second, only what one has, together with the other filters.
    #[test]
    fn each_period_lists_exactly_what_came_in_it() {
        let now = at("2026-10-22 20:00:00");
        let mut data = received_list(
            &[
                "2026-10-22 10:00:00",
                "2026-10-21 23:59:59",
                "2026-10-15 20:00:00",
                "2026-10-15 19:59:59",
                "2026-10-08 20:00:00",
                "2026-10-08 19:59:59",
                "2026-10-01 00:00:00",
                "2026-09-30 23:59:59",
            ],
            &["log"],
        );
        // Received once, but taken out of the collection since: no longer owned, so not listed.
        let gone = data.catalog.blueprints[8].key.clone();
        data.received.insert(gone, (at("2026-10-22 12:00:00"), "log".into()));
        let mut state = ListState::default();
        let expected = [
            (Period::Today, vec![0]),
            (Period::Days7, vec![0, 1, 2]),
            (Period::Days14, vec![0, 1, 2, 3, 4]),
            (Period::Month, vec![0, 1, 2, 3, 4, 5, 6]),
        ];
        for (period, numbers) in expected {
            state.period = period;
            assert_eq!(shown_keys_at(&data, &state, now), keys_of(&data, &numbers), "{period:?}");
            // "Have it" changes nothing, "missing" leaves nothing.
            state.state = 1;
            assert_eq!(shown_keys_at(&data, &state, now), keys_of(&data, &numbers), "{period:?} have");
            state.state = 2;
            assert!(shown_keys_at(&data, &state, now).is_empty(), "{period:?} missing");
            state.state = 0;
        }
        state.period = Period::All;
        assert_eq!(shown_keys_at(&data, &state, now).len(), data.catalog.blueprints.len());
        // A search narrows within the period.
        state.period = Period::Month;
        state.search = data.catalog.blueprints[2].name.to_lowercase();
        assert!(shown_keys_at(&data, &state, now).contains(&data.catalog.blueprints[2].key));
        assert!(!shown_keys_at(&data, &state, now).contains(&data.catalog.blueprints[0].key));
    }

    /// The filter counts each period as the list shows it, and a period narrows the list and resets with it.
    #[test]
    fn the_period_filter_counts_narrows_and_resets() {
        let now = at("2026-10-22 20:00:00");
        let data = received_list(
            &["2026-10-22 10:00:00", "2026-10-20 10:00:00", "2026-10-10 10:00:00", "2026-09-01 10:00:00"],
            &["log"],
        );
        let counts = period_counts(&data, now);
        assert_eq!(counts[1..], [1, 2, 3, 3], "today, 7 days, 14 days, month");
        for (period, count) in Period::EVERY.into_iter().zip(counts).skip(1) {
            let state = ListState { period, ..ListState::default() };
            assert_eq!(shown_keys_at(&data, &state, now).len(), count, "{period:?}");
        }
        let mut state = ListState::default();
        assert!(!state.is_narrowed());
        state.period = Period::Days14;
        assert!(state.is_narrowed());
        state.reset();
        assert_eq!(state.period, Period::All);
        assert!(!state.is_narrowed());
        // A jump brings the period along, labelled with it.
        state.jump(ListJump::Received(Period::Days7), "x".into());
        assert_eq!((state.period, state.jump.as_deref()), (Period::Days7, Some("x")));
    }

    /// With a period the list stands flat, the newest first, each row with its time and source; blueprints of
    /// the same second by name. The period is a field of the filter row, and an empty period says so.
    #[test]
    fn a_period_lists_flat_newest_first_with_time_and_source() {
        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let now = at("2026-10-22 20:00:00");
        let mut data = received_list(
            &["2026-10-21 08:00:00", "2026-10-22 09:30:00", "2026-10-21 08:00:00", "2026-10-22 18:15:00"],
            &["log", "hand", "basetool", "start"],
        );
        let names: Vec<String> = data.catalog.blueprints[..4].iter().map(|b| b.name.clone()).collect();
        let mut state = ListState { period: Period::Days7, ..ListState::default() };
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut drawn = Vec::new();
        for _ in 0..3 {
            drawn = frame_at(&ctx, &mut data, &mut state, now, 900.0).0;
        }
        let position =
            |text: &str| drawn.iter().position(|d| d == text).unwrap_or_else(|| panic!("{text:?} in {drawn:?}"));
        // 18:15 (#3), 09:30 (#1), then the two of 21.10. 08:00 by name (#0 and #2).
        let mut by_name = [names[0].clone(), names[2].clone()];
        by_name.sort_by_key(|n| n.to_lowercase());
        let order = [names[3].clone(), names[1].clone(), by_name[0].clone(), by_name[1].clone()];
        let places: Vec<usize> = order.iter().map(|n| position(n)).collect();
        assert!(places.windows(2).all(|w| w[0] < w[1]), "{order:?} at {places:?}");
        assert!(drawn.iter().any(|d| d.starts_with("22.10.2026 18:15 · Start")), "{drawn:?}");
        assert!(drawn.iter().any(|d| d.starts_with("22.10.2026 09:30 · Von Hand")), "{drawn:?}");
        assert!(drawn.iter().any(|d| d.starts_with("21.10.2026 08:00 · Spiel")), "{drawn:?}");
        assert!(drawn.iter().any(|d| d.starts_with("21.10.2026 08:00 · Basetool")), "{drawn:?}");
        // The field of the filter row names the period and counts it.
        assert!(drawn.contains(&format!("{} (4)", t("erhalten_7"))), "{drawn:?}");
        // No group heads in the flat list.
        let heads: Vec<String> = bp::groups(&data.catalog, &[0, 1]).iter().map(|g| g.title.to_uppercase()).collect();
        assert!(heads.iter().all(|h| !drawn.contains(h)), "{heads:?} in {drawn:?}");
        // The same in English.
        versekit_core::language::set_thread_language(versekit_core::language::Choice::En);
        let drawn = frame_at(&ctx, &mut data, &mut state, now, 900.0).0;
        assert!(drawn.iter().any(|d| d.starts_with("2026-10-22 18:15 · Start")), "{drawn:?}");
        assert!(drawn.iter().any(|d| d.starts_with("2026-10-22 09:30 · By hand")), "{drawn:?}");
        // Nothing came today after 20:00 of another day: the empty period says so.
        state.period = Period::Today;
        let drawn = frame_at(&ctx, &mut data, &mut state, at("2026-10-25 12:00:00"), 900.0).0;
        assert!(drawn.contains(&t("erhalten_leer")), "{drawn:?}");
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        assert!(drawn.iter().all(|d| !names.contains(d)), "no row in an empty period: {drawn:?}");
    }

    /// The tile counts "this week" over every entry of the collection; the list with "7 days" shows exactly
    /// those in the catalog and says how many more the catalog does not hold.
    #[test]
    fn the_tile_and_the_list_count_the_same_week() {
        let paths = empty_paths("zeitraum-zaehlung");
        let now = export::now_unix();
        let catalog = sample_catalog();
        let entry = |name: &str, seconds: i64, source: &str| {
            format!(
                r#""{}": {{"name": "{name}", "quelle": "{source}", "zeit": "{}"}}"#,
                name_key(name),
                collection_time(seconds)
            )
        };
        let names: Vec<&str> = catalog.blueprints.iter().map(|b| b.name.as_str()).collect();
        let entries = [
            entry(names[0], now - 3_600, "log"),
            entry(names[1], now - 3 * 86_400, "basetool"),
            entry(names[2], now - 6 * 86_400, "hand"),
            entry(names[3], now - 8 * 86_400, "import"),
            entry(names[4], now - 20 * 86_400, "start"),
            // Not in the catalog: a row of its own.
            entry("Unbekannter Entwurf", now - 7_200, "log"),
        ];
        std::fs::write(paths.app_file(collection::FILE_NAME), format!(r#"{{"bauplaene": {{{}}}}}"#, entries.join(",")))
            .unwrap();
        let mut data = ListData::load_with(&paths, catalog.clone());
        let own = match jsonio::read_json(&paths.app_file(collection::FILE_NAME)).unwrap() {
            Value::Object(map) => collection::blueprints(&map).to_vec(),
            _ => panic!("a collection"),
        };
        let week = overview::blueprint_numbers(&own, catalog.blueprints.len(), now).week;
        assert_eq!(week, 4);
        let state = ListState { period: Period::Days7, ..ListState::default() };
        let listed = shown_keys_at(&data, &state, now).len();
        let outside = period_counts(&data, now)[Period::EVERY.iter().position(|&p| p == Period::Days7).unwrap()];
        assert_eq!((listed, outside), (3, 4), "the rows of the catalog and the one without an entry");
        assert_eq!(outside, week, "the tile's +N is the rows");
        // A blueprint ticked by hand comes into "today" with its time, and out again when unticked.
        let state = ListState { period: Period::Today, ..ListState::default() };
        let before = shown_keys_at(&data, &state, now).len();
        let missing = (0..catalog.blueprints.len()).find(|&i| !data.have.contains(&catalog.blueprints[i].key)).unwrap();
        data.toggle_have(missing);
        assert_eq!(shown_keys_at(&data, &state, now).len(), before + 1);
        assert_eq!(data.received[&catalog.blueprints[missing].key].1, "hand");
        data.toggle_have(missing);
        assert_eq!(shown_keys_at(&data, &state, now).len(), before);
        let _ = std::fs::remove_dir_all(paths.app_folder());
    }

    /// The row of a period with its time and source, the field of the filter row and the note about what the
    /// catalog lacks are cut nowhere: not at the narrowest page, not in any size, in neither language, also
    /// with the longest source and a manufacturer that does not fit beside it.
    #[test]
    fn the_period_rows_cut_nothing_at_any_size_in_both_languages() {
        use versekit_core::language::Choice;
        let _language = crate::language_lock();
        let now = at("2026-10-22 20:00:00");
        let times: Vec<String> = (0..60).map(|n| collection_time(now - 3_000 * n)).collect();
        let times: Vec<&str> = times.iter().map(String::as_str).collect();
        let mut findings = Vec::new();
        for choice in [Choice::De, Choice::En] {
            versekit_core::language::set_thread_language(choice);
            let (smallest, largest) = versekit_core::font_size::POINTS_RANGE;
            for points in [smallest, (smallest + largest) / 2, largest] {
                for width in [560.0, 620.0, 900.0, 1600.0] {
                    for period in [Period::Today, Period::Days7, Period::Days14, Period::Month] {
                        let mut data =
                            received_list(&times, &["log", "hand", "basetool", "import", "start", "launcher"]);
                        // One in the collection that the catalog lacks, so the note shows.
                        data.received.insert("nicht im katalog".into(), (now - 60, "log".into()));
                        let mut state = ListState { period, ..ListState::default() };
                        let ctx = egui::Context::default();
                        crate::install(&ctx);
                        crate::apply_size(&ctx, points);
                        let mut cut = Vec::new();
                        let mut drawn = Vec::new();
                        for _ in 0..3 {
                            (drawn, cut) = frame_at(&ctx, &mut data, &mut state, now, width);
                        }
                        let place = format!("{choice:?} Größe {points} Breite {width} {period:?}");
                        if !cut.is_empty() {
                            findings.push(format!("{place}: {cut:?}"));
                        }
                        if !drawn.iter().any(|d| d.contains(" · ") && d.contains(&collection_time_shown(now)))
                            && width >= 620.0
                        {
                            findings.push(format!("{place}: no row with its time"));
                        }
                    }
                }
            }
        }
        versekit_core::language::set_thread_language(Choice::De);
        assert!(findings.is_empty(), "abgeschnitten:\n{}", findings.join("\n"));
    }

    /// The date part of the newest row at `now` as the list writes it in the current language.
    fn collection_time_shown(now: i64) -> String {
        formats::date_time(language::current(), now as f64)
    }
}
