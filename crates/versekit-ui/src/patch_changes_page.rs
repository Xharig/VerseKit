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

//! The page "Geänderte Spielwerte" (`pages._patch_changes`): one page that says what is new in one patch compared
//! with another. The head chooses the two, a search and a row of sections narrow what stands below, and the
//! comparison shows as cards (`change_view`).
//!
//! With the stands of both builds kept here the cards are worked out from them, in a thread of its own; else from
//! the list of changes of the patch (erkul's, or an own comparison). A comparison chosen by hand is never written
//! to disk.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};
use versekit_core::language::SpawnWithLanguage as _;

use egui::{Align, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, Ui, vec2};
use versekit_core::change_names;
use versekit_core::change_view::{self, Card, Common, Line, NameList, Part, Section, SectionId, Tone, View};
use versekit_core::erkul_fetch::FnFeed;
use versekit_core::language::{Arg, Lang, t, tf};
use versekit_core::net::{Net, Web};
use versekit_core::patch_changes::{self, Offered, Patch, Summary, Unreachable};
use versekit_core::paths::Paths;
use versekit_core::stands::{self, Stand};
use versekit_core::theme::{Color, Scheme};
use versekit_core::{patch_history, streamer};

use crate::color;
use crate::links::{self, Kind};
use crate::{scrolling, widgets};

/// How long a fetch from erkul may take.
const ERKUL_SECONDS: u64 = 30;
/// The largest file of erkul read.
const ERKUL_LIMIT: u64 = 64 * 1024 * 1024;
/// The height of the row of the head.
const HEAD_HEIGHT: f32 = 42.0;
/// The narrowest a card gets before a column goes.
const CARD_WIDTH: f32 = 360.0;
/// The space between cards.
const CARD_GAP: f32 = 8.0;
/// How many shared changes stand at least in the rows under a heading.
const COMMON_SHOWN: usize = 4;

/// What fetching said.
#[derive(Clone, Debug, PartialEq)]
enum Said {
    Running,
    New(usize),
    Nothing,
    NoNet,
}

/// The two made-up stands and the names of the preview.
struct Sample {
    patches: Vec<(String, String)>,
    stands: Vec<Stand>,
    names: change_names::Names,
}

/// Where the patches come from.
enum Source {
    /// The data folder, and erkul over the net.
    Files(Box<Paths>),
    /// The preview: made-up stands in memory, nothing asked.
    Sample(Arc<Sample>),
}

/// What stands below the head.
#[derive(Debug)]
enum Shown {
    /// No patch with changes is there.
    Empty,
    /// The comparison is being worked out.
    Pending,
    Ready(View),
    /// The comparison can be neither read nor worked out.
    Unreadable,
}

/// What erkul offers and what fetching brought.
type Fetched = (Result<Vec<String>, Unreachable>, Option<Vec<Offered>>);

/// What the page keeps.
pub struct PatchChangesState {
    source: Source,
    /// What erkul offered at the last look; `None` before it answered.
    offered: Option<Vec<Offered>>,
    /// The patches with changes, newest first.
    list: Vec<Patch>,
    /// The patch files and the stands the page was built from.
    stamp: Vec<(String, u64, u128)>,
    stands: Vec<stands::Info>,
    /// The patch chosen.
    chosen: Option<String>,
    /// The build it is compared with, where both stands are kept.
    base: Option<String>,
    shown: Shown,
    view_job: Option<Receiver<Shown>>,
    /// The language the cards were worked out in.
    language: Lang,
    /// The section chosen; `None` is the overview.
    section: Option<SectionId>,
    search: String,
    /// What was opened: headings, "more" rows and lists of names.
    open: BTreeSet<String>,
    /// The patches already looked at; `None` until the list was first seen with what the source offers.
    seen: Option<BTreeSet<String>>,
    said: Option<Said>,
    sync_job: Option<Receiver<Fetched>>,
    offer_job: Option<Receiver<Option<Vec<Offered>>>>,
    /// The pass the page was drawn in last: a gap means it was entered again.
    last_pass: Option<u64>,
    /// How often the list was built; for the checks.
    builds: usize,
}

/// Asks erkul over the net; in the tests of this crate never.
fn erkul_get(path: &str) -> Option<Vec<u8>> {
    if cfg!(test) {
        return None;
    }
    let web = Web::new(&crate::trade::user_agent(), std::time::Duration::from_secs(ERKUL_SECONDS), ERKUL_LIMIT);
    web.get(&versekit_core::erkul_fetch::address(path)).ok()
}

/// The channel of a version (`5.0.0-live.13468618` → `LIVE`); `LIVE` without one.
fn channel_of(version: &str) -> String {
    let rest = version.split_once('-').map_or("", |(_, rest)| rest);
    let word = rest.split('.').next().unwrap_or_default();
    if word.is_empty() || !word.chars().all(|c| c.is_ascii_alphabetic()) {
        "LIVE".to_string()
    } else {
        word.to_ascii_uppercase()
    }
}

/// The version without channel and build.
fn short_of(version: &str) -> &str {
    version.split('-').next().unwrap_or(version)
}

/// Works out what stands below the head for `version` compared with `base`.
fn work_out(paths: &Paths, version: &str, base: Option<&str>) -> Shown {
    let names = change_names::Names::load(paths);
    let all = stands::list(paths);
    let stand = |build: &str| {
        let info = all.iter().find(|i| patch_changes::same_version(&i.build, build))?;
        stands::load(paths, &info.channel, &info.build)
    };
    if let (Some(base), Some(names)) = (base, names.as_ref())
        && let (Some(old), Some(new)) = (stand(base), stand(version))
    {
        return Shown::Ready(change_view::build(&old, &new, names));
    }
    if patch_changes::load(paths, version).is_none() {
        return Shown::Unreadable;
    }
    Shown::Ready(change_view::from_changes(&patch_changes::changes(paths, version, None), names.as_ref()))
}

impl PatchChangesState {
    /// The patches of the data folder; erkul is asked over the net.
    pub fn with_files(paths: &Paths) -> PatchChangesState {
        PatchChangesState::with_source(Source::Files(Box::new(Paths::new(paths.host.clone()))))
    }

    fn with_source(source: Source) -> PatchChangesState {
        let mut state = PatchChangesState {
            source,
            offered: None,
            list: Vec::new(),
            stamp: Vec::new(),
            stands: Vec::new(),
            chosen: None,
            base: None,
            shown: Shown::Empty,
            view_job: None,
            language: versekit_core::language::current(),
            section: None,
            search: String::new(),
            open: BTreeSet::new(),
            seen: None,
            said: None,
            sync_job: None,
            offer_job: None,
            last_pass: None,
            builds: 0,
        };
        state.build();
        state
    }

    /// The preview: made-up builds of two channels.
    pub fn sample() -> PatchChangesState {
        let mut state = PatchChangesState::with_source(Source::Sample(Arc::new(sample_data(true))));
        state.seen = Some(BTreeSet::from(["4.9.0-LIVE.2".to_string()]));
        state.build();
        state
    }

    /// [`Self::sample`] as a released program shows it: no test channel.
    #[cfg(test)]
    pub(crate) fn sample_released() -> PatchChangesState {
        let mut state = PatchChangesState::with_source(Source::Sample(Arc::new(sample_data(false))));
        state.seen = Some(BTreeSet::from(["4.9.0-LIVE.2".to_string()]));
        state.build();
        state
    }

    /// The page for a picture: shields and a ship with the values the game had in 4.10.3 and has in 5.0.0.
    pub fn showcase() -> PatchChangesState {
        let mut state = PatchChangesState::with_source(Source::Sample(Arc::new(showcase_data())));
        state.seen = Some(BTreeSet::from(["4.10.3-LIVE.13220821".to_string()]));
        state.build();
        state
    }

    /// In the preview: chooses the comparison of the test channel, which the streamer mode covers. Whether the
    /// preview has it.
    pub fn choose_test_comparison(&mut self) -> bool {
        let found = self.list.iter().find(|p| p.confidential).map(|p| p.version.clone());
        if let Some(version) = &found {
            self.choose(version);
        }
        found.is_some()
    }

    /// The patches as the list shows them.
    pub fn list(&self) -> &[Patch] {
        &self.list
    }

    /// How often the list was built.
    pub fn builds(&self) -> usize {
        self.builds
    }

    fn load_stands(&self) -> Vec<stands::Info> {
        match &self.source {
            Source::Files(paths) => stands::list(paths),
            Source::Sample(sample) => sample
                .stands
                .iter()
                .map(|s| stands::Info {
                    channel: s.channel.clone(),
                    build: s.build.clone(),
                    name: String::new(),
                    bytes: 0,
                })
                .collect(),
        }
    }

    /// The patches with changes: what is offered and what is kept.
    fn load_list(&self) -> Vec<Patch> {
        let offered = self.offered.clone().unwrap_or_default();
        let mut list = match &self.source {
            Source::Files(paths) => patch_changes::overview(paths, &offered),
            Source::Sample(sample) => sample
                .patches
                .iter()
                .map(|(version, date)| Patch {
                    version: version.clone(),
                    short: short_of(version).to_string(),
                    date: date.clone(),
                    summary: Summary { added: 1, removed: 0, modified: 1 },
                    empty: false,
                    at_source: false,
                    kept: true,
                    own: true,
                    confidential: channel_of(version) != "LIVE",
                })
                .collect(),
        };
        list.retain(|p| !p.empty);
        list
    }

    /// The builds `version` can be compared with: older stands of its channel, the newest first, where its own
    /// stand is kept.
    fn bases(&self, version: &str) -> Vec<String> {
        if !self.stands.iter().any(|s| patch_changes::same_version(&s.build, version)) {
            return Vec::new();
        }
        let rank = patch_history::rank(version);
        let channel = channel_of(version);
        let mut bases: Vec<String> = self
            .stands
            .iter()
            .filter(|s| s.channel.eq_ignore_ascii_case(&channel) && !patch_changes::same_version(&s.build, version))
            .filter(|s| patch_history::rank(&s.build) <= rank)
            .map(|s| s.build.clone())
            .collect();
        bases.sort_by_key(|build| std::cmp::Reverse(patch_history::build_order(build)));
        bases
    }

    /// The build the kept comparison of `version` was made against.
    fn saved_base(&self, version: &str) -> Option<String> {
        match &self.source {
            Source::Files(paths) => patch_changes::own_extras(paths, version).map(|e| e.from),
            Source::Sample(_) => None,
        }
    }

    /// Builds the list anew; the patch chosen stays.
    fn build(&mut self) {
        if let Source::Files(paths) = &self.source {
            self.stamp = patch_changes::stamp(paths);
        }
        self.stands = self.load_stands();
        self.list = self.load_list();
        self.refresh_seen();
        self.builds += 1;
        let still = self.chosen.as_ref().is_some_and(|v| self.list.iter().any(|p| &p.version == v));
        if still {
            self.start();
            return;
        }
        // The current patch: the newest of the live game, else the newest there is.
        let first = self.list.iter().find(|p| channel_of(&p.version) == "LIVE").or_else(|| self.list.first());
        match first.map(|p| p.version.clone()) {
            Some(version) => self.choose(&version),
            None => {
                self.chosen = None;
                self.shown = Shown::Empty;
            }
        }
    }

    /// Chooses a patch with the build it is compared with at first.
    fn choose(&mut self, version: &str) {
        self.chosen = Some(version.to_string());
        let bases = self.bases(version);
        let saved = self.saved_base(version);
        self.base = saved
            .and_then(|from| bases.iter().find(|b| patch_changes::same_version(b, &from)).cloned())
            .or_else(|| bases.first().cloned());
        self.open.clear();
        self.start();
    }

    /// Works out the cards of the two chosen: for files in a thread of its own.
    fn start(&mut self) {
        let Some(version) = self.chosen.clone() else { return };
        self.language = versekit_core::language::current();
        match &self.source {
            Source::Sample(sample) => {
                let stand = |build: &str| sample.stands.iter().find(|s| s.build == build);
                self.shown = match (self.base.as_deref().and_then(stand), stand(&version)) {
                    (Some(old), Some(new)) => Shown::Ready(change_view::build(old, new, &sample.names)),
                    _ => Shown::Unreadable,
                };
            }
            Source::Files(paths) => {
                let own = Paths::new(paths.host.clone());
                let base = self.base.clone();
                let (sender, receiver) = std::sync::mpsc::channel();
                let lock = versekit_core::writeguard::state();
                let started = std::thread::Builder::new().name("patch-ansicht".into()).spawn_with_language(move || {
                    versekit_core::writeguard::adopt(&lock);
                    let _ = sender.send(work_out(&own, &version, base.as_deref()));
                });
                if started.is_ok() {
                    self.view_job = Some(receiver);
                    self.shown = Shown::Pending;
                } else {
                    self.shown = Shown::Unreadable;
                }
            }
        }
    }

    /// The patches with changes not looked at yet.
    fn unread(&self) -> Vec<String> {
        self.seen.as_ref().map(|seen| patch_changes::unread(&self.list, seen)).unwrap_or_default()
    }

    /// Reads the patches looked at and joins them with those marked in this run (a write that failed loses none).
    /// The first time the list holds what the source offers and there is no file, everything in it counts as looked
    /// at: only what comes after that is news. A file that is there but cannot be read changes nothing.
    fn refresh_seen(&mut self) {
        let Source::Files(paths) = &self.source else { return };
        if let Some(from_file) = patch_changes::seen(paths) {
            self.seen.get_or_insert_with(BTreeSet::new).extend(from_file);
            return;
        }
        if self.seen.is_none() && self.offered.is_some() && !patch_changes::seen_exists(paths) {
            let all: BTreeSet<String> = self.list.iter().map(|p| p.version.clone()).collect();
            keep_seen(paths, &all);
            self.seen = Some(all);
        }
    }

    /// Marks `version` as looked at and keeps that.
    fn mark_read(&mut self, version: &str) {
        let Some(seen) = &mut self.seen else { return };
        if seen.insert(version.to_string())
            && let Source::Files(paths) = &self.source
        {
            keep_seen(paths, seen);
        }
    }

    /// Fetches the new patches of erkul and what it offers, in a thread of its own.
    fn search_new(&mut self, ctx: &egui::Context) {
        let Source::Files(paths) = &self.source else { return };
        if self.sync_job.is_some() || versekit_core::net::offline_in(&paths.host) {
            return;
        }
        let own = Paths::new(paths.host.clone());
        let (sender, receiver) = std::sync::mpsc::channel();
        let lock = versekit_core::writeguard::state();
        let wake = ctx.clone();
        let started = std::thread::Builder::new().name("patch-aenderungen".into()).spawn_with_language(move || {
            versekit_core::writeguard::adopt(&lock);
            let feed = FnFeed(erkul_get);
            let new = patch_changes::sync(&own, &feed);
            let offer = patch_changes::offered(&feed);
            let _ = sender.send((new, offer));
            wake.request_repaint();
        });
        if started.is_ok() {
            self.sync_job = Some(receiver);
            self.said = Some(Said::Running);
        }
    }

    /// Asks erkul in a thread of its own what it offers; the list is built again when that changed.
    fn look_at_offer(&mut self, ctx: &egui::Context) {
        let Source::Files(paths) = &self.source else { return };
        if self.offer_job.is_some() || versekit_core::net::offline_in(&paths.host) {
            return;
        }
        let (sender, receiver) = std::sync::mpsc::channel();
        let wake = ctx.clone();
        let started = std::thread::Builder::new().name("patch-angebot".into()).spawn_with_language(move || {
            let _ = sender.send(patch_changes::offered(&FnFeed(erkul_get)));
            wake.request_repaint();
        });
        if started.is_ok() {
            self.offer_job = Some(receiver);
        }
    }

    /// Takes in what the threads brought; at a new visit the list is built again only when the files changed.
    fn tick(&mut self, ctx: &egui::Context) {
        let pass = ctx.cumulative_pass_nr();
        let entered = self.last_pass.is_none_or(|last| pass > last + 1);
        self.last_pass = Some(pass);
        if entered {
            if let Source::Files(paths) = &self.source
                && patch_changes::stamp(paths) != self.stamp
            {
                self.build();
            }
            self.look_at_offer(ctx);
        }
        if versekit_core::language::current() != self.language {
            self.start();
        }
        if let Some(job) = &self.view_job {
            match job.try_recv() {
                Ok(shown) => {
                    self.view_job = None;
                    self.shown = shown;
                }
                Err(TryRecvError::Disconnected) => {
                    self.view_job = None;
                    self.shown = Shown::Unreadable;
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
            }
        }
        if let Some(job) = &self.offer_job {
            match job.try_recv() {
                Ok(offer) => {
                    self.offer_job = None;
                    if offer.is_some() && offer != self.offered {
                        self.offered = offer;
                        self.build();
                    }
                }
                Err(TryRecvError::Disconnected) => self.offer_job = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        if let Some(job) = &self.sync_job {
            match job.try_recv() {
                Ok((new, offer)) => {
                    self.sync_job = None;
                    self.said = Some(match &new {
                        Err(_) => Said::NoNet,
                        Ok(list) if list.is_empty() => Said::Nothing,
                        Ok(list) => Said::New(list.len()),
                    });
                    if offer.is_some() {
                        self.offered = offer;
                    }
                    self.build();
                }
                Err(TryRecvError::Disconnected) => {
                    self.sync_job = None;
                    self.said = Some(Said::NoNet);
                }
                Err(TryRecvError::Empty) => {}
            }
        }
    }
}

/// Keeps the patches looked at; a write the guard refuses is left, any other failure noted.
fn keep_seen(paths: &Paths, seen: &BTreeSet<String>) {
    match patch_changes::set_seen(paths, seen) {
        Ok(()) => {}
        Err(error) if versekit_core::writeguard::refused(&error) => {}
        Err(error) => versekit_core::errors::record("patch_changes_page.seen", &error),
    }
}

// ------------------------------------------------------------------ The preview

/// One entry of a made-up build: numbers as numbers, everything else as text.
fn sample_entry(fields: &[(&str, &str)]) -> versekit_core::stands::Entry {
    use versekit_core::stands::Leaf;
    fields
        .iter()
        .map(|(k, v)| {
            let leaf = v.parse::<i64>().map(Leaf::Int).ok().or_else(|| v.parse::<f64>().map(Leaf::number).ok());
            (k.to_string(), leaf.unwrap_or_else(|| Leaf::Text(v.to_string())))
        })
        .collect()
}

/// Shields of size 1 and the cargo hold of the MPUV Cargo, with the values of the builds 4.10.3 and 5.0.0.
fn showcase_data() -> Sample {
    // Name, shield HP and pause after a hit, each before and after.
    const SHIELDS: [(&str, [&str; 2], [&str; 2]); 5] = [
        ("FR-66", ["3168", "3707"], ["4.79", "7.2"]),
        ("SecureHyde", ["3168", "3707"], ["6.33", "9.5"]),
        ("AllStop", ["3168", "3707"], ["5.75", "8.6"]),
        ("Palisade", ["2160", "2527"], ["4.17", "6.3"]),
        ("Jaghte", ["1920", "2246"], ["3.86", "5.8"]),
    ];
    let stand = |build: &str, date: &str, side: usize| {
        let mut stand = Stand::new("LIVE", build, date, "sample");
        let mut put = |area: &str, key: &str, fields: &[(&str, &str)]| {
            stand.areas.entry(area.to_string()).or_default().entries.insert(key.to_string(), sample_entry(fields));
        };
        for (i, (name, hp, delay)) in SHIELDS.iter().enumerate() {
            let (id, key) = (format!("s{i}"), format!("item_name_{i}"));
            put(
                "katalog.werte",
                &id,
                &[
                    ("art", "schild"),
                    ("name", &key),
                    ("w.schild_hp", hp[side]),
                    ("w.verzoegerung_treffer", delay[side]),
                ],
            );
            put("werte.items", &id, &[("name", name), ("size", "1")]);
        }
        let cargo = ["2", "4"][side];
        put("schiffe.schiffe", "one", &[("id", "one"), ("name", "Argo MPUV Cargo"), ("werte.fracht", cargo)]);
        stand
    };
    let (new, old) = (("5.0.0-LIVE.13468618", "2026-12-19"), ("4.10.3-LIVE.13220821", "2026-11-14"));
    let names: String = SHIELDS.iter().enumerate().map(|(i, s)| format!("item_name_{i}={}\n", s.0)).collect();
    Sample {
        patches: [new, old].map(|(build, date)| (build.to_string(), date.to_string())).to_vec(),
        stands: vec![stand(new.0, new.1, 1), stand(old.0, old.1, 0)],
        names: change_names::Names::parse(&names),
    }
}

/// Made-up builds: two of the live game and, where asked, two of a test channel.
fn sample_data(with_test: bool) -> Sample {
    let stand = |channel: &str, build: &str, hp: &str, newer: bool| {
        let mut stand = Stand::new(channel, build, "2026-01-01", "sample");
        let mut put = |area: &str, key: &str, fields: &[(&str, &str)]| {
            stand.areas.entry(area.to_string()).or_default().entries.insert(key.to_string(), sample_entry(fields));
        };
        for (i, name) in ["FR-66", "Castra", "PIN", "Rhada", "Allure"].iter().enumerate() {
            let delay = if newer { "7.2" } else { "4.79" };
            let fields =
                [("art", "schild"), ("name", "@item_name_x"), ("w.schild_hp", hp), ("w.verzoegerung_treffer", delay)];
            let key = format!("item_name_{i}");
            let mut fields = fields;
            fields[1].1 = &key;
            put("katalog.werte", &format!("s{i}"), &fields);
            put("werte.items", &format!("s{i}"), &[("name", name), ("size", "1")]);
        }
        put("schiffe.schiffe", "one", &[("id", "one"), ("name", "Drake Interplanetary Cutter"), ("werte.fracht", hp)]);
        if newer {
            put("katalog.bauplaene", "b1", &[("n", "Example Pistol"), ("a", "WeaponPersonal")]);
        }
        stand
    };
    let mut patches = vec![
        ("4.10.0-LIVE.3".to_string(), "2026-10-02".to_string()),
        ("4.9.0-LIVE.2".to_string(), "2026-08-01".to_string()),
    ];
    let mut stands = vec![
        stand("LIVE", "4.10.0-LIVE.3", "3707", true),
        stand("LIVE", "4.9.0-LIVE.2", "3168", false),
        stand("LIVE", "4.8.0-LIVE.1", "3000", false),
    ];
    if with_test {
        patches.push(("5.0.0-PTU.5".to_string(), "2026-10-10".to_string()));
        stands.push(stand("PTU", "5.0.0-PTU.5", "4000", true));
        stands.push(stand("PTU", "5.0.0-PTU.4", "3900", false));
    }
    let names = change_names::Names::parse(
        "item_name_0=FR-66\nitem_name_1=Castra\nitem_name_2=PIN\nitem_name_3=Rhada\nitem_name_4=Allure\n",
    );
    Sample { patches, stands, names }
}

// ------------------------------------------------------------------ Drawing

fn small(ui: &mut Ui, text: &str, tone: Color) {
    widgets::reading(ui, RichText::new(text).small().color(color(tone)));
}

fn tone_colour(scheme: &Scheme, tone: Tone, plain: Color) -> Color {
    match tone {
        Tone::Better => widgets::change_color(scheme, true),
        Tone::Worse => widgets::change_color(scheme, false),
        Tone::Neutral => plain,
    }
}

fn boxed(scheme: &Scheme, fill: Color, radius: u8) -> Frame {
    Frame::new()
        .fill(color(fill))
        .stroke(Stroke::new(1.0, color(scheme.line)))
        .corner_radius(CornerRadius::same(radius))
}

/// Draws the page.
pub fn show_page(ui: &mut Ui, scheme: &Scheme, state: &mut PatchChangesState) {
    state.tick(ui.ctx());
    head(ui, scheme, state);
    ui.add_space(12.0);
    boxed(scheme, scheme.surface, 12).inner_margin(Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        // A comparison of a test channel shows nothing in the streamer mode.
        let hidden = streamer::active()
            && state.chosen.as_deref().is_some_and(|v| state.list.iter().any(|p| p.version == v && p.confidential));
        if hidden {
            small(ui, &t("s_pv_verborgen"), scheme.sub);
            return;
        }
        match &state.shown {
            Shown::Empty => small(ui, &t("s_cv_leer"), scheme.sub),
            Shown::Unreadable => small(ui, &t("s_cv_unlesbar"), scheme.sub),
            Shown::Pending => {
                ui.horizontal(|row| {
                    row.add(egui::Spinner::new().size(16.0));
                    small(row, &t("s_cv_rechnet"), scheme.sub);
                });
            }
            Shown::Ready(view) => {
                // The search and the row of sections stay; what stands below them scrolls.
                let mut narrowing = (&mut state.search, &mut state.section, &mut state.open);
                scrolling::pinned_head(
                    ui,
                    scheme,
                    "spielwerte",
                    scheme.surface,
                    &mut narrowing,
                    |head, parts| {
                        let width = head.available_width();
                        widgets::search_field(head, parts.0, &t("s_cv_suchen"), scheme, width);
                        head.add_space(10.0);
                        chips(head, scheme, view, parts.1);
                    },
                    |body, parts, ()| sections(body, scheme, view, *parts.1, parts.0, parts.2),
                );
            }
        }
    });
}

/// "What is new in … compared with …", with the two choices and what the colours mean.
fn head(ui: &mut Ui, scheme: &Scheme, state: &mut PatchChangesState) {
    let size = vec2(ui.available_width(), HEAD_HEIGHT);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |row| {
        row.set_min_height(HEAD_HEIGHT);
        row.spacing_mut().item_spacing.x = 11.0;
        row.label(RichText::new(t("s_cv_was_ist_neu")).text_style(egui::TextStyle::Heading));
        patch_choice(row, scheme, state);
        row.label(RichText::new(t("s_cv_verglichen")).text_style(egui::TextStyle::Heading));
        base_choice(row, scheme, state);
        row.with_layout(Layout::right_to_left(Align::Center), |right| {
            right.spacing_mut().item_spacing.x = 4.0;
            let part = |ui: &mut Ui, text: String, tone: Color| {
                ui.label(RichText::new(text).small().strong().color(color(tone)));
            };
            part(right, t("s_cv_schlechter"), widgets::change_color(scheme, false));
            part(right, "·".into(), scheme.sub);
            part(right, t("s_cv_besser"), widgets::change_color(scheme, true));
        });
    });
}

/// A field of the head: the version large, what it is beside it, and the arrow where it can be opened.
fn field(
    ui: &mut Ui,
    scheme: &Scheme,
    version: &str,
    note: &str,
    primary: bool,
    open: bool,
    label: &str,
) -> egui::Response {
    let edge = if primary { scheme.accent } else { scheme.line };
    let shown = Frame::new()
        .fill(color(scheme.field))
        .stroke(Stroke::new(1.0, color(edge)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(13, 8))
        .show(ui, |ui| {
            ui.horizontal(|row| {
                row.spacing_mut().item_spacing.x = 10.0;
                let tone = if primary { scheme.accent } else { scheme.fg };
                let word = widgets::bold(row, version, egui::TextStyle::Heading).color(color(tone));
                row.add(egui::Label::new(word).selectable(false));
                row.add(egui::Label::new(RichText::new(note).small().color(color(scheme.sub))).selectable(false));
                if open && let Some(image) = crate::icons::image("chevron-down", tone, 16.0) {
                    row.add(image);
                }
            });
        })
        .response;
    let sense = if open { Sense::click() } else { Sense::hover() };
    let response = ui.interact(shown.rect, ui.scope_id().with(("spielwerte-feld", label)), sense);
    widgets::name_combo(&response, label, &format!("{version} {note}"));
    if open { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

/// One row of a list of patches or builds: version, date, what it is, and the mark of what is new.
fn choice_row(ui: &mut Ui, scheme: &Scheme, on: bool, columns: [&str; 3], fresh: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let painter = ui.painter();
    if on {
        painter.rect(
            rect,
            6.0,
            color(scheme.accent_dark),
            Stroke::new(1.0, color(scheme.accent)),
            egui::StrokeKind::Inside,
        );
    } else if response.hovered() || response.has_focus() {
        painter.rect_filled(rect, 6.0, color(scheme.field));
    }
    let [version, date, note] = columns;
    let body = egui::TextStyle::Body.resolve(ui.style());
    let tiny = egui::TextStyle::Small.resolve(ui.style());
    let at = |x: f32| egui::pos2(rect.left() + x, rect.center().y);
    let strong = color(if on { scheme.accent } else { scheme.fg });
    painter.text(at(12.0), egui::Align2::LEFT_CENTER, version, body, strong);
    painter.text(at(210.0), egui::Align2::LEFT_CENTER, date, tiny.clone(), color(scheme.sub));
    painter.text(at(338.0), egui::Align2::LEFT_CENTER, note, tiny.clone(), color(scheme.sub));
    if fresh {
        let galley = painter.layout_no_wrap(t("s_cv_neu_fuer_dich"), tiny, color(scheme.bg));
        let size = galley.size() + vec2(12.0, 4.0);
        let mark =
            egui::Rect::from_min_size(egui::pos2(rect.right() - 12.0 - size.x, rect.center().y - size.y / 2.0), size);
        painter.rect_filled(mark, 4.0, color(scheme.yellow));
        painter.galley(mark.min + vec2(6.0, 2.0), galley, color(scheme.bg));
    }
    let said = format!("{version}: {date} {note}");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, said.clone()));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn date_shown(date: &str) -> String {
    versekit_core::formats::stamp_shown(versekit_core::language::current(), date)
}

/// The list a field opens: framed in the accent, as wide as the picture of the page has it.
fn popup(response: &egui::Response, scheme: &Scheme, width: f32) -> egui::Popup<'static> {
    let frame = Frame::new()
        .fill(color(scheme.surface))
        .stroke(Stroke::new(1.0, color(scheme.accent)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(8));
    egui::Popup::menu(response).frame(frame).width(width).gap(6.0)
}

/// The first field and its list: the patches of the live game and of the test servers.
fn patch_choice(ui: &mut Ui, scheme: &Scheme, state: &mut PatchChangesState) {
    let chosen = state.chosen.clone().and_then(|v| state.list.iter().find(|p| p.version == v).cloned());
    let (version, note) = match &chosen {
        None => ("—".to_string(), String::new()),
        Some(p) if p.confidential && streamer::active() => (t("s_pv_testkanal"), String::new()),
        Some(p) => {
            let channel = channel_of(&p.version);
            let date = date_shown(&p.date);
            let note = if date.is_empty() { channel } else { format!("{channel}, {date}") };
            (p.short.clone(), note)
        }
    };
    let response = field(ui, scheme, &version, &note, true, true, &t("s_cv_was_ist_neu"));
    let unread = state.unread();
    let mut picked = None;
    let mut look = false;
    popup(&response, scheme, 620.0).show(|ui| {
        ui.set_width(620.0);
        ui.spacing_mut().item_spacing.y = 3.0;
        let mut channels: Vec<String> = vec!["LIVE".into()];
        for patch in &state.list {
            let channel = channel_of(&patch.version);
            if !channels.contains(&channel) {
                channels.push(channel);
            }
        }
        crate::widgets::scroll_area(
            ui,
            scheme,
            egui::ScrollArea::vertical().max_height(520.0).min_scrolled_height(520.0),
            |ui| {
                for channel in &channels {
                    let of: Vec<&Patch> = state.list.iter().filter(|p| &channel_of(&p.version) == channel).collect();
                    if of.is_empty() {
                        continue;
                    }
                    let title = if channel == "LIVE" {
                        t("s_cv_live")
                    } else {
                        tf("s_cv_testserver", &[("kanal", Arg::from(channel.as_str()))])
                    };
                    ui.add_space(4.0);
                    ui.label(RichText::new(title).small().strong().color(color(scheme.accent)));
                    for (i, patch) in of.iter().enumerate() {
                        let covered = patch.confidential && streamer::active();
                        let older_same = of.get(i + 1).is_some_and(|o| o.short == patch.short);
                        let what = match (channel.as_str(), i) {
                            ("LIVE", 0) => t("s_cv_aktuell"),
                            ("LIVE", _) if older_same => t("s_cv_nachbesserung"),
                            ("LIVE", _) => String::new(),
                            (_, 0) => t("s_cv_letzter_test"),
                            (_, i) if i + 1 == of.len() => t("s_cv_erster_test"),
                            _ => String::new(),
                        };
                        let (shown, date) = if covered {
                            (t("s_pv_testkanal"), String::new())
                        } else if channel == "LIVE" {
                            (patch.short.clone(), date_shown(&patch.date))
                        } else {
                            (format!("{} {channel}", patch.short), date_shown(&patch.date))
                        };
                        let on = state.chosen.as_deref() == Some(patch.version.as_str());
                        let mut row =
                            choice_row(ui, scheme, on, [&shown, &date, &what], unread.contains(&patch.version));
                        if !covered {
                            row = row.on_hover_text(where_from(patch, state.offered.is_some()));
                        }
                        if row.clicked() {
                            picked = Some(patch.version.clone());
                        }
                    }
                }
            },
        );
        ui.separator();
        ui.horizontal(|row| {
            let said = match &state.said {
                None => t("s_cv_von_selbst"),
                Some(Said::Running) => t("s_pa_laeuft"),
                Some(Said::New(n)) => tf("s_pa_neu", &[("n", Arg::from(*n))]),
                Some(Said::Nothing) => t("s_pav_keine_neuen"),
                Some(Said::NoNet) => t("s_pa_kein_netz"),
            };
            row.label(RichText::new(said).small().color(color(scheme.sub)));
            row.with_layout(Layout::right_to_left(Align::Center), |right| {
                let word = RichText::new(t("s_cv_nachsehen")).small().color(color(scheme.accent));
                let link = right.add_enabled(state.sync_job.is_none(), egui::Button::new(word).frame(false));
                look = link.clicked();
            });
        });
    });
    if look {
        state.search_new(ui.ctx());
    }
    if let Some(version) = picked {
        state.choose(&version);
        state.mark_read(&version);
    }
}

/// What stands only under the pointer: the build and where the values come from.
fn where_from(patch: &Patch, asked: bool) -> String {
    let source = match (patch.own, patch.at_source) {
        (true, true) => "s_pv_quelle_beide",
        (true, false) => "s_pv_quelle_eigen",
        (false, _) => "s_pv_quelle_erkul",
    };
    let mut lines = vec![patch.version.clone(), t(source)];
    if asked && !patch.at_source {
        lines.push(t("s_pa_nur_hier"));
    }
    if patch.confidential {
        lines.push(t("s_pv_vertraulich_h"));
    }
    lines.join("\n")
}

/// The second field: the builds the patch can be compared with; fixed where there is no choice.
fn base_choice(ui: &mut Ui, scheme: &Scheme, state: &mut PatchChangesState) {
    let Some(version) = state.chosen.clone() else { return };
    let bases = state.bases(&version);
    // Without two stands the list of changes was made against the version before: its own, else the one listed.
    let fixed = || {
        state.saved_base(&version).or_else(|| {
            let channel = channel_of(&version);
            let at = state.list.iter().position(|p| p.version == version)?;
            state.list[at + 1..].iter().find(|p| channel_of(&p.version) == channel).map(|p| p.version.clone())
        })
    };
    let current = state.base.clone().or_else(fixed);
    let covered = streamer::active() && state.list.iter().any(|p| p.version == version && p.confidential);
    let (short, channel) = match &current {
        None => ("—".to_string(), String::new()),
        Some(_) if covered => (t("s_pv_testkanal_stand"), String::new()),
        Some(build) => (short_of(build).to_string(), channel_of(build)),
    };
    let open = bases.len() > 1;
    let response = field(ui, scheme, &short, &channel, false, open, &t("s_cv_verglichen"));
    if let Some(build) = &current
        && !covered
    {
        response.clone().on_hover_text(build);
    }
    if !open {
        return;
    }
    let mut picked = None;
    popup(&response, scheme, 440.0).show(|ui| {
        ui.set_width(440.0);
        ui.spacing_mut().item_spacing.y = 3.0;
        for (i, build) in bases.iter().enumerate() {
            let date = state
                .list
                .iter()
                .find(|p| patch_changes::same_version(&p.version, build))
                .map_or_else(String::new, |p| date_shown(&p.date));
            let what = if i == 0 { t("s_cv_davor") } else { t("s_cv_aelter") };
            let shown = if covered { t("s_pv_testkanal_stand") } else { short_of(build).to_string() };
            let on = state.base.as_deref() == Some(build.as_str());
            let mut row = choice_row(ui, scheme, on, [&shown, &date, &what], false);
            if !covered {
                row = row.on_hover_text(build);
            }
            if row.clicked() {
                picked = Some(build.clone());
            }
        }
        ui.separator();
        small(ui, &t("s_cv_sofort"), scheme.sub);
    });
    if let Some(build) = picked {
        state.base = Some(build);
        state.open.clear();
        state.start();
    }
}

/// The row of the sections: the overview and one button with its number for each.
fn chips(ui: &mut Ui, scheme: &Scheme, view: &View, chosen: &mut Option<SectionId>) {
    ui.horizontal_wrapped(|row| {
        row.spacing_mut().item_spacing = vec2(6.0, 6.0);
        let mut chip = |ui: &mut Ui, id: Option<SectionId>, word: String, total: Option<usize>| {
            let on = *chosen == id;
            let tone = color(if on { scheme.accent } else { scheme.fg });
            let mut job = egui::text::LayoutJob::default();
            let body = egui::TextStyle::Button.resolve(ui.style());
            job.append(&word, 0.0, egui::TextFormat::simple(body, tone));
            if let Some(total) = total {
                let tiny = egui::TextStyle::Small.resolve(ui.style());
                job.append(&format!(" {total}"), 2.0, egui::TextFormat::simple(tiny, color(scheme.sub)));
            }
            let edge = if on { scheme.accent } else { scheme.line };
            let button = egui::Button::new(job)
                .fill(color(scheme.field))
                .stroke(Stroke::new(1.0, color(edge)))
                .corner_radius(CornerRadius::same(6))
                .min_size(vec2(0.0, 32.0));
            if ui.add(button).clicked() {
                *chosen = id;
            }
        };
        chip(row, None, t("s_cv_uebersicht"), None);
        for section in &view.sections {
            chip(row, Some(section.id), section.title.clone(), Some(section.total));
        }
    });
}

fn found(search: &str, parts: &[&str]) -> bool {
    search.is_empty() || parts.iter().any(|p| p.to_lowercase().contains(search))
}

fn card_found(card: &Card, search: &str) -> bool {
    found(search, &[&card.title, &card.sub, &card.hidden])
        || card.lines.iter().any(|l| found(search, &[&l.label, &l.note, &l.new, &l.old]))
}

/// Whether anything of a part matches the search.
fn part_found(part: &Part, search: &str) -> bool {
    part.cards.iter().any(|c| card_found(c, search))
        || part.names.iter().any(|l| l.names.iter().any(|n| found(search, &[n])))
        || part.common.iter().any(|c| c.names.iter().any(|n| found(search, &[n, &c.stat])))
}

fn sections(
    ui: &mut Ui,
    scheme: &Scheme,
    view: &View,
    chosen: Option<SectionId>,
    search: &str,
    open: &mut BTreeSet<String>,
) {
    let typed = search.trim();
    let search = typed.to_lowercase();
    if view.sections.is_empty() {
        ui.add_space(12.0);
        small(ui, &t("s_cv_nichts_anders"), scheme.sub);
        return;
    }
    let mut drawn = 0;
    for section in &view.sections {
        let wanted = match chosen {
            Some(id) => section.id == id,
            // A search looks everywhere.
            None => section.id.in_overview() || !search.is_empty(),
        };
        if !wanted {
            continue;
        }
        if search.is_empty() || section.parts.iter().any(|p| part_found(p, &search)) {
            drawn += 1;
            one_section(ui, scheme, section, &search, open);
        }
    }
    if drawn == 0 {
        ui.add_space(12.0);
        small(ui, &tf("s_pag_suche_nichts", &[("suche", Arg::from(typed))]), scheme.sub);
    }
}

fn one_section(ui: &mut Ui, scheme: &Scheme, section: &Section, search: &str, open: &mut BTreeSet<String>) {
    ui.add_space(16.0);
    ui.horizontal(|row| {
        row.label(widgets::bold(row, &section.title, egui::TextStyle::Heading).color(color(scheme.accent)));
        row.label(RichText::new(&section.counts).small().color(color(scheme.sub)));
    });
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(line, 0.0, color(scheme.line));
    let mut closed = false;
    for (at, part) in section.parts.iter().enumerate() {
        let key = format!("{:?}-{at}", section.id);
        if !part.title.is_empty() {
            // A heading stands for its part and those without a title that follow.
            let group = std::iter::once(part).chain(section.parts[at + 1..].iter().take_while(|p| p.title.is_empty()));
            closed = !search.is_empty() && !group.into_iter().any(|p| part_found(p, search));
            if !closed {
                closed = heading(ui, scheme, part, &key, search, open);
            }
        }
        if !closed {
            one_part(ui, scheme, section.id, part, &key, search, open);
        }
    }
}

/// The heading of a part; whether the part stands closed.
fn heading(ui: &mut Ui, scheme: &Scheme, part: &Part, key: &str, search: &str, open: &mut BTreeSet<String>) -> bool {
    ui.add_space(12.0);
    let closed = part.folded && search.is_empty() && !open.contains(key);
    ui.horizontal(|row| {
        let title = widgets::bold(row, &part.title, egui::TextStyle::Body).color(color(scheme.fg));
        if part.folded {
            let arrow = if closed { "chevron-right" } else { "chevron-down" };
            if let Some(image) = crate::icons::image(arrow, scheme.accent, 14.0) {
                row.add(image);
            }
            if row.add(egui::Button::new(title.color(color(scheme.accent))).frame(false)).clicked() && !open.remove(key)
            {
                open.insert(key.to_string());
            }
        } else {
            row.label(title);
        }
        row.label(RichText::new(&part.counts).small().color(color(scheme.sub)));
    });
    ui.add_space(4.0);
    closed
}

/// The number of columns and the width of each.
fn columns(width: f32) -> (usize, f32) {
    let n = (((width + CARD_GAP) / (CARD_WIDTH + CARD_GAP)).floor() as usize).max(1);
    (n, ((width - CARD_GAP * (n as f32 - 1.0)) / n as f32).floor())
}

/// How many of `all` cards stand open: full rows, and never a single card left behind the button.
fn open_count(all: usize, wanted: usize, columns: usize) -> usize {
    let rows = wanted.div_ceil(columns) * columns;
    if rows + 1 >= all { all } else { rows }
}

/// `wanted` of `all`, and never a single one left behind the button.
fn first_count(all: usize, wanted: usize) -> usize {
    if wanted == 0 || wanted + 1 >= all { all } else { wanted }
}

fn grid<T>(ui: &mut Ui, items: &[T], mut one: impl FnMut(&mut Ui, &T)) {
    let (n, width) = columns(ui.available_width());
    for row in items.chunks(n) {
        ui.horizontal_top(|line| {
            line.spacing_mut().item_spacing.x = CARD_GAP;
            for item in row {
                line.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(width);
                    one(ui, item);
                });
            }
        });
        ui.add_space(CARD_GAP);
    }
}

fn one_part(
    ui: &mut Ui,
    scheme: &Scheme,
    section: SectionId,
    part: &Part,
    key: &str,
    search: &str,
    open: &mut BTreeSet<String>,
) {
    let common: Vec<&Common> =
        part.common.iter().filter(|c| c.names.iter().any(|n| found(search, &[n, &c.stat]))).collect();
    if !common.is_empty() {
        let (n, _) = columns(ui.available_width());
        let shown = (COMMON_SHOWN.div_ceil(n) * n).min(common.len());
        grid(ui, &common[..shown], |ui, c| common_box(ui, scheme, c));
    }
    for (i, list) in part.names.iter().enumerate() {
        name_list(ui, scheme, section, list, &format!("{key}-n{i}"), search, open);
    }
    let cards: Vec<&Card> = part.cards.iter().filter(|c| card_found(c, search)).collect();
    if cards.is_empty() {
        return;
    }
    let (n, _) = columns(ui.available_width());
    let all = !search.is_empty() || open.contains(key) || part.shown == 0 && part.folded;
    let shown = if all || part.folded {
        cards.len()
    } else if part.exact {
        first_count(cards.len(), part.shown)
    } else {
        open_count(cards.len(), part.shown, n)
    };
    grid(ui, &cards[..shown], |ui, card| one_card(ui, scheme, section, card, key, search, open));
    let rest = cards.len() - shown;
    let word = if rest > 0 {
        Some(tf(&part.more, &[("n", Arg::from(rest))]))
    } else {
        (search.is_empty() && open.contains(key) && !part.folded).then(|| t("s_cv_weniger"))
    };
    if let Some(word) = word {
        more_button(ui, scheme, word, rest > 0, key, open);
    }
}

/// The button that opens or closes what `key` names.
fn more_button(ui: &mut Ui, scheme: &Scheme, word: String, closed: bool, key: &str, open: &mut BTreeSet<String>) {
    ui.horizontal(|row| {
        let arrow = if closed { "chevron-right" } else { "chevron-down" };
        if let Some(image) = crate::icons::image(arrow, scheme.accent, 14.0) {
            row.add(image);
        }
        let button = egui::Button::new(RichText::new(word).color(color(scheme.accent))).frame(false);
        if row.add(button).clicked() && !open.remove(key) {
            open.insert(key.to_string());
        }
    });
}

/// The width of the label column beside long values: the widest label, within bounds.
fn wrap_width(ui: &Ui, lines: &[Line]) -> f32 {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let widest = lines
        .iter()
        .filter(|l| l.wrap)
        .map(|l| ui.painter().layout_no_wrap(l.label.clone(), font.clone(), egui::Color32::WHITE).size().x)
        .fold(0.0, f32::max);
    (widest.ceil() + 2.0).min(ui.available_width() * 0.55).max(90.0)
}

/// A change many things share: a box with a bar in the accent at its left.
fn common_box(ui: &mut Ui, scheme: &Scheme, common: &Common) {
    let shown = Frame::new()
        .fill(color(scheme.field))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin { left: 13, right: 10, top: 6, bottom: 8 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|row| {
                row.spacing_mut().item_spacing.x = 4.0;
                row.label(widgets::bold(row, &common.head, egui::TextStyle::Body).color(color(scheme.fg)));
                row.add(egui::Label::new(format!("· {}", common.stat)).truncate());
                row.with_layout(Layout::right_to_left(Align::Center), |right| {
                    let tone = tone_colour(scheme, common.tone, scheme.fg);
                    right.label(widgets::bold(right, &common.value, egui::TextStyle::Body).color(color(tone)));
                });
            });
            small(ui, &change_view::short(&common.names, 5), scheme.sub);
        })
        .response
        .rect;
    let bar = egui::Rect::from_min_size(shown.min, vec2(3.0, shown.height()));
    ui.painter().rect_filled(bar, 1.0, color(scheme.accent));
}

/// The kinds of pages a name of this section leads to.
fn link_kinds(section: SectionId) -> &'static [Kind] {
    match section {
        SectionId::Blueprints => &[Kind::Blueprint, Kind::Item],
        SectionId::Ships => &[Kind::Ship],
        SectionId::Items | SectionId::Crafting => &[Kind::Item, Kind::Ore],
        _ => &[],
    }
}

/// Ends the line of a wrapping row where `text` no longer fits it.
fn fit(row: &mut Ui, text: &str) {
    let font = egui::TextStyle::Body.resolve(row.style());
    let width = row.painter().layout_no_wrap(text.to_string(), font, egui::Color32::WHITE).size().x;
    if row.available_size_before_wrap().x < width {
        row.end_row();
    }
}

fn name_list(
    ui: &mut Ui,
    scheme: &Scheme,
    section: SectionId,
    list: &NameList,
    key: &str,
    search: &str,
    open: &mut BTreeSet<String>,
) {
    let names: Vec<&String> = list.names.iter().filter(|n| found(search, &[n])).collect();
    if names.is_empty() {
        return;
    }
    let all = !search.is_empty() || open.contains(key);
    let shown = if all { names.len() } else { list.shown.min(names.len()) };
    ui.horizontal_wrapped(|row| {
        row.spacing_mut().item_spacing.x = 0.0;
        // A name never breaks inside the row: it moves to the next line as a whole.
        row.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        row.label(RichText::new(format!("{}: ", list.label)).strong().color(color(scheme.accent)));
        for (i, name) in names.iter().take(shown).enumerate() {
            let tail = if i + 1 < shown { ", " } else { "" };
            fit(row, &format!("{name}{tail}"));
            links::name_link_text(row, link_kinds(section), name, RichText::new(name.as_str()), None);
            row.label(tail);
        }
        if names.len() > shown {
            let rest = tf("s_cv_und_weitere", &[("liste", Arg::from("")), ("n", Arg::from(names.len() - shown))]);
            fit(row, &rest);
            row.label(rest);
        }
    });
    if search.is_empty() && names.len() > list.shown {
        let word = if all { t("s_cv_weniger") } else { tf("s_cv_alle_namen", &[("n", Arg::from(names.len()))]) };
        let button = egui::Button::new(RichText::new(word).small().color(color(scheme.accent))).frame(false);
        if ui.add(button).clicked() && !open.remove(key) {
            open.insert(key.to_string());
        }
    }
    ui.add_space(6.0);
}

fn one_card(
    ui: &mut Ui,
    scheme: &Scheme,
    section: SectionId,
    card: &Card,
    key: &str,
    search: &str,
    open: &mut BTreeSet<String>,
) {
    boxed(scheme, scheme.bar, 8).inner_margin(Margin::symmetric(10, 9)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.horizontal(|row| {
            row.spacing_mut().item_spacing.x = 7.0;
            if !card.badge.is_empty() {
                Frame::new()
                    .fill(color(scheme.accent))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(5, 0))
                    .show(row, |ui| {
                        ui.label(RichText::new(&card.badge).small().strong().color(color(scheme.bg)));
                    });
            }
            let title = widgets::bold(row, card.title.clone(), egui::TextStyle::Body);
            if card.named {
                links::name_link_text(row, link_kinds(section), &card.title, title, None);
            } else {
                row.add(egui::Label::new(title).wrap());
            }
            if !card.aside.is_empty() {
                row.with_layout(Layout::right_to_left(Align::Center), |right| {
                    small(right, &card.aside, scheme.sub);
                });
            }
        });
        if !card.sub.is_empty() {
            small(ui, &card.sub, scheme.sub);
        }
        if !card.lines.is_empty() {
            ui.add_space(3.0);
        }
        let key = format!("{key}-{}", card.title);
        // A search shows every line.
        let all = !search.is_empty() || open.contains(&key);
        let shown = if all { card.lines.len() } else { first_count(card.lines.len(), card.shown_lines) };
        let labels = wrap_width(ui, &card.lines);
        for line in &card.lines[..shown] {
            let (rule, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
            ui.painter().rect_filled(rule, 0.0, color(scheme.line));
            one_line(ui, scheme, section, line, labels);
        }
        let rest = card.lines.len() - shown;
        let word = if rest > 0 {
            Some(tf("s_cv_mehr_zeilen", &[("n", Arg::from(rest))]))
        } else {
            (search.is_empty() && open.contains(&key)).then(|| t("s_cv_weniger"))
        };
        if let Some(word) = word {
            more_button(ui, scheme, word, rest > 0, &key, open);
        }
    });
}

fn one_line(ui: &mut Ui, scheme: &Scheme, section: SectionId, line: &Line, labels: f32) {
    // A long value stands beside its short label and wraps.
    if line.wrap {
        ui.horizontal_top(|row| {
            row.allocate_ui_with_layout(vec2(labels, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(labels);
                ui.label(RichText::new(&line.label).color(color(scheme.sub)));
            });
            let (text, tone) = if line.new.is_empty() {
                (&line.old, scheme.sub)
            } else {
                (&line.new, tone_colour(scheme, line.tone, scheme.fg))
            };
            row.with_layout(Layout::top_down(Align::Max), |ui| {
                ui.add(egui::Label::new(RichText::new(text).strong().color(color(tone))).wrap());
            });
        });
        return;
    }
    // A name with a note under it: a contract or a blueprint.
    if line.old.is_empty() && line.new.is_empty() {
        let title = RichText::new(&line.label);
        if section == SectionId::Blueprints {
            links::name_link_text(ui, link_kinds(section), &line.label, title, None);
        } else {
            ui.add(egui::Label::new(title).wrap());
        }
        if !line.note.is_empty() {
            small(ui, &line.note, scheme.sub);
        }
        return;
    }
    ui.horizontal(|row| {
        row.spacing_mut().item_spacing.x = 6.0;
        let room = row.available_width();
        row.with_layout(Layout::right_to_left(Align::Center), |right| {
            if !line.delta.is_empty() {
                let tone = tone_colour(scheme, line.tone, scheme.fg);
                let height = right.text_style_height(&egui::TextStyle::Body);
                right.allocate_ui_with_layout(vec2(66.0, height), Layout::right_to_left(Align::Center), |ui| {
                    ui.set_min_width(66.0);
                    ui.label(widgets::bold(ui, &line.delta, egui::TextStyle::Body).color(color(tone)));
                });
            }
            let tone = tone_colour(scheme, line.tone, scheme.fg);
            right.label(widgets::bold(right, &line.new, egui::TextStyle::Body).color(color(tone)));
            if !line.old.is_empty() {
                right.label(RichText::new("→").color(color(scheme.sub)));
                right.label(RichText::new(&line.old).color(color(scheme.sub)));
            }
            right.with_layout(Layout::left_to_right(Align::Center), |left| {
                left.set_max_width(room);
                left.add(egui::Label::new(&line.label).truncate());
            });
        });
    });
}

#[cfg(test)]
mod tests;
