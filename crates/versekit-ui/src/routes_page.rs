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

//! The page "Routen" (`pages._routes` of 4.12): where to start, how much
//! fits in the cargo hold and the purse, and the trips that pay most from
//! there, one by one and as chains of two to four trips, one way or as a
//! round trip. A search "anywhere" fetches the trips of all trading posts
//! (about a minute and a half) and lists the best chains.
//!
//! The trips of one start are fetched when the start is chosen, the chains
//! fetch the starts they pass through; both run beside the page.

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::SystemTime;

use egui::{RichText, Ui};
use versekit_core::formats;
use versekit_core::jsonio::Value;
use versekit_core::language::{self, Arg, Lang, t, tf};
use versekit_core::paths::Paths;
use versekit_core::routes::{self, ChainOptions, Leg, Routes};
use versekit_core::selling::{self, Selling};
use versekit_core::ship_market::{self, Market};
use versekit_core::stock_data::{lower, py_float};
use versekit_core::theme::Scheme;

use crate::basetool_routes::BasetoolRoutes;
use crate::color;
use crate::layout::{self, GAP};
use crate::trade::{self, Job, Polled};
use crate::widgets::{self, ButtonKind};

/// The cargo space and the money when nothing readable is typed.
const FALLBACK_SCU: i64 = 96;
const FALLBACK_MONEY: i64 = 500_000;
/// The money the field holds until the balance of the account is known.
const DEFAULT_MONEY_TEXT: &str = "500000";
/// The trips shown of one start, of which are the single ones.
const SINGLE_SHOWN: usize = 6;
const SINGLE_ASKED: usize = 8;
/// The direct trips shown from the start to a chosen destination.
const DIRECT_SHOWN: usize = 12;
/// Chains shown from the start and anywhere.
const CHAINS_SHOWN: usize = 3;
const CHAINS_ANYWHERE: usize = 8;
const LOOK_SECONDS: f64 = 1.0;
/// Prices older than this (seconds) carry a warning.
const STALE_AFTER: f64 = 3.0 * 86_400.0;
const LIST_ID: &str = "handel-routen-liste";

/// What identifies a chain calculation, so that it runs again only when something changed.
#[derive(Clone, Debug, PartialEq)]
struct Key {
    start: String,
    scu: i64,
    money: i64,
    short: bool,
    stops: i64,
    round: bool,
    dest: Option<String>,
    stations: bool,
}

type Chains = Vec<(f64, Vec<Leg>)>;

/// What the page holds.
pub struct RoutesState {
    paths: Option<Arc<Paths>>,
    selling: Selling,
    book: Routes,
    market: Market,
    seen: [Option<SystemTime>; 3],
    looked_at: f64,
    place_text: String,
    start: Option<(String, String)>,
    /// The destination, when one is chosen: the page then lists the trips from the start to it.
    dest: Option<(String, String)>,
    dest_text: String,
    system: usize,
    scu_text: String,
    money_text: String,
    /// What the field for the money held when the page last filled it itself; "Reset" compares with it.
    money_default: String,
    /// The player typed in the field for the money: the balance of the account does not overwrite it any more.
    money_touched: bool,
    ship_text: String,
    maker: usize,
    ship: Option<String>,
    short: bool,
    stops: i64,
    round: bool,
    everywhere: bool,
    /// Buy and sell on space stations only (setting [`STATIONS_SETTING`]).
    stations_only: bool,
    start_job: Option<(String, Job<bool>)>,
    chain_job: Option<(Key, Job<Chains>)>,
    chains: Option<(Key, Chains)>,
    all_job: Option<(Job<usize>, Arc<AtomicUsize>)>,
    /// How the last search everywhere ended, said beside its button until the next one starts.
    all_said: Option<String>,
    ships_job: Option<Job<bool>>,
    ships_asked: bool,
    /// Starts whose trips could not be fetched: the page says so instead of "nothing pays".
    failed_starts: Vec<String>,
    /// Counts the reloads of the stored trips, so that a calculation runs again only when they changed.
    book_version: u64,
    everywhere_cache: Option<(EverywhereKey, AnywhereChains)>,
    /// How far the list sticks out at the right (the edge check reads it).
    list_overflow: f32,
    /// The pass in which the page was drawn last: a gap means the page was opened anew.
    shown_pass: Option<u64>,
    /// The other calculation of the page, the one of the Basetool.
    basetool: BasetoolRoutes,
}

/// The best chains over all starts: profit, name of the start, trips.
type AnywhereChains = Vec<(f64, String, Vec<Leg>)>;

/// What the list of all starts was calculated for: hold, money, short, stops, round trip, version of the trips,
/// space stations only.
type EverywhereKey = (i64, i64, bool, i64, bool, u64, bool);

impl Default for RoutesState {
    fn default() -> Self {
        RoutesState {
            paths: None,
            selling: Selling::default(),
            book: Routes::default(),
            market: Market::default(),
            seen: [None, None, None],
            looked_at: f64::NEG_INFINITY,
            place_text: String::new(),
            start: None,
            dest: None,
            dest_text: String::new(),
            system: 0,
            scu_text: "120".to_string(),
            money_text: DEFAULT_MONEY_TEXT.to_string(),
            money_default: DEFAULT_MONEY_TEXT.to_string(),
            money_touched: false,
            ship_text: String::new(),
            maker: 0,
            ship: None,
            short: false,
            stops: 2,
            round: false,
            everywhere: false,
            stations_only: false,
            start_job: None,
            chain_job: None,
            chains: None,
            all_job: None,
            all_said: None,
            ships_job: None,
            ships_asked: false,
            failed_starts: Vec::new(),
            book_version: 0,
            everywhere_cache: None,
            list_overflow: 0.0,
            shown_pass: None,
            basetool: BasetoolRoutes::default(),
        }
    }
}

fn modified(file: &str) -> Option<SystemTime> {
    std::fs::metadata(file).and_then(|m| m.modified()).ok()
}

/// A whole number the way 4.12 reads the fields: points and blanks go, a
/// decimal or an empty field gives `fallback`, never less than zero.
pub(crate) fn as_int(text: &str, fallback: i64) -> i64 {
    let cleaned: String = text.chars().filter(|c| *c != '.' && !c.is_whitespace()).collect();
    match py_float(&cleaned) {
        Some(value) if value.is_finite() => (value.trunc() as i64).max(0),
        _ => fallback,
    }
}

impl RoutesState {
    /// With own data: the price list, the trips and the ships of the data folder.
    pub fn with_files(paths: &Paths) -> RoutesState {
        let mut state = RoutesState {
            paths: Some(trade::job_paths(paths)),
            stations_only: paths.setting_bool(trade::STATIONS_SETTING, false),
            ..RoutesState::default()
        };
        state.reload();
        state
    }

    /// The page on made-up trading posts and trips, for the sample page: a start and a destination chosen, the
    /// direct trips and a way over a stop calculated. Nothing of it is a real price; it reads no file.
    pub fn sample() -> RoutesState {
        use versekit_core::routes::{Start, Trip};
        use versekit_core::selling::Terminal;
        let mut state = RoutesState::default();
        let posts = [
            ("8", "Teasa Spaceport", "Lorville", false),
            ("7", "TDD", "Area18", false),
            ("9", "Seraphim Station", "Crusader", true),
        ];
        for (ident, name, place, station) in posts {
            let terminal = Terminal {
                name: name.into(),
                place: place.into(),
                system: "Stanton".into(),
                station: Some(station),
                ..Terminal::default()
            };
            state.selling.terminals.set(ident, terminal);
        }
        let trip = |good: &str, dest: &str, buy: f64, sell: f64, stock: i64, distance: f64| {
            let (name, place, _) =
                posts.iter().find(|(ident, ..)| *ident == dest).map_or(("", "", false), |p| (p.1, p.2, p.3));
            Trip {
                good: good.into(),
                dest: dest.into(),
                dest_name: name.into(),
                dest_place: place.into(),
                dest_system: "Stanton".into(),
                buy,
                sell,
                profit_scu: sell - buy,
                stock,
                demand: 400,
                distance,
            }
        };
        let fetched = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |elapsed| elapsed.as_secs_f64())
            - 3.0 * 3_600.0;
        let mut book = Routes::default();
        let from_lorville = vec![
            trip("Laranite", "7", 27.2, 33.6, 640, 31.0),
            trip("Agricium", "7", 24.5, 28.9, 410, 31.0),
            trip("Medical Supplies", "9", 17.4, 21.8, 280, 24.0),
        ];
        book.starts.set("8", Start { fetched, trips: from_lorville });
        book.starts.set("9", Start { fetched, trips: vec![trip("Gold", "7", 6.1, 7.4, 520, 19.0)] });
        state.book = book;
        let ctx = egui::Context::default();
        state.choose_start(&ctx, "8", "Teasa Spaceport");
        state.set_dest("7", "TDD");
        if let Some(key) = state.key() {
            let found = routes::chain_to(
                &mut state.book,
                "8",
                "7",
                key.scu,
                key.money as f64,
                ChainOptions { short: false, most: CHAINS_SHOWN, stops: key.stops, round_trip: false },
                &mut |_, _| false,
            );
            state.chains = Some((key, found));
        }
        state
    }

    fn files(&self) -> Option<[String; 3]> {
        let paths = self.paths.as_ref()?;
        Some([paths.app_file(selling::CACHE), paths.app_file(routes::CACHE), paths.app_file(ship_market::CACHE)])
    }

    fn reload(&mut self) {
        let Some(paths) = self.paths.clone() else { return };
        if let Some(files) = self.files() {
            self.seen = [modified(&files[0]), modified(&files[1]), modified(&files[2])];
        }
        self.selling = Selling::load(&paths);
        self.book = Routes::load(&paths);
        self.market = Market::load(&paths);
        self.book.only = self.allowed();
        self.book_version += 1;
    }

    /// The terminals the page may use, `None` for all. A price list that does not say which are stations
    /// narrows nothing: the page says so instead of showing an empty list.
    fn allowed(&self) -> Option<HashSet<String>> {
        (self.stations_only && self.selling.knows_stations()).then(|| self.selling.station_terminals())
    }

    /// The trading posts the page offers.
    fn posts(&self) -> Vec<(String, String)> {
        let mut posts = routes::trade_posts(&self.selling);
        if let Some(only) = self.allowed() {
            posts.retain(|(ident, _)| only.contains(ident));
        }
        posts
    }

    /// A price list with the two trading posts of the sample of the selling page.
    #[cfg(test)]
    pub(crate) fn with_a_post() -> RoutesState {
        let text = r#"{"terminals": {"7": {"o": "Area18", "s": "Stanton", "n": "TDD"},
                       "8": {"o": "Lorville", "s": "Stanton", "n": "Teasa Spaceport"}}}"#;
        let data = versekit_core::jsonio::loads(text).expect("the price list");
        RoutesState { selling: Selling::from_value(&data), ..RoutesState::default() }
    }

    /// Whether a destination is chosen.
    #[cfg(test)]
    pub(crate) fn has_destination(&self) -> bool {
        self.dest.is_some()
    }

    /// The names [`RoutesState::open_station`] opens: those of the trading posts on offer.
    pub fn link_names(&self) -> Vec<String> {
        self.posts().into_iter().map(|(_, name)| name).collect()
    }

    /// Changes whenever [`RoutesState::link_names`] may have changed.
    pub fn link_mark(&self) -> u64 {
        ((self.selling.terminals.len() as u64) << 1) | u64::from(self.stations_only)
    }

    /// Chooses a trading post as the start, as a click on its suggestion does; no destination and no system is
    /// left chosen that could hide it.
    pub fn open_station(&mut self, ctx: &egui::Context, name: &str) {
        let wanted = versekit_core::paths::name_key(name);
        let found = self.posts().into_iter().find(|(_, known)| versekit_core::paths::name_key(known) == wanted);
        let Some((ident, name)) = found else { return };
        // A link leads to the trips from there, which are the calculation of VerseKit.
        self.basetool.choose(false);
        self.clear_dest();
        self.system = 0;
        self.choose_start(ctx, &ident, &name);
    }

    /// Space stations only, on or off: kept as a setting; a start or destination on the ground is dropped.
    pub(crate) fn set_stations_only(&mut self, on: bool) {
        if let Some(paths) = &self.paths {
            paths.set_setting(trade::STATIONS_SETTING, Value::Bool(on));
        }
        self.take_stations_only(on);
    }

    /// Is the switch "space stations only" on (for the tests of the trade pages)?
    #[cfg(test)]
    pub(crate) fn stations_only(&self) -> bool {
        self.stations_only
    }

    /// Takes over the switch without writing it (the other trade page may have changed it).
    fn take_stations_only(&mut self, on: bool) {
        self.stations_only = on;
        self.book.only = self.allowed();
        if self.start.as_ref().is_some_and(|(ident, _)| !self.book.allows(ident)) {
            self.start = None;
            self.place_text.clear();
            self.clear_dest();
        }
        if self.dest.as_ref().is_some_and(|(ident, _)| !self.book.allows(ident)) {
            self.clear_dest();
        }
        self.system = 0;
        self.chains = None;
        self.chain_job = None;
    }

    fn follow(&mut self, ui: &Ui) {
        let now = ui.input(|i| i.time);
        if now - self.looked_at < LOOK_SECONDS {
            return;
        }
        self.looked_at = now;
        let stations = self.paths.as_ref().map(|paths| paths.setting_bool(trade::STATIONS_SETTING, false));
        if let Some(on) = stations
            && on != self.stations_only
        {
            self.take_stations_only(on);
        }
        if let Some(files) = self.files()
            && self.seen != [modified(&files[0]), modified(&files[1]), modified(&files[2])]
        {
            self.reload();
        }
    }

    /// How far the list stuck out at the right in the last frame.
    pub fn list_overflow(&self) -> f32 {
        // The list belongs to the calculation of VerseKit; while the other one shows, there is none.
        if self.basetool.active() { 0.0 } else { self.list_overflow }
    }

    /// The connection the calculation of the Basetool goes over.
    pub fn connect(&mut self, sync: Option<versekit_core::basetool::sync::SyncHandle>) {
        self.basetool.connect(sync);
    }

    /// The calculation of the Basetool on this page.
    pub fn basetool(&mut self) -> &mut BasetoolRoutes {
        &mut self.basetool
    }

    /// Is something chosen or typed that "Reset" would undo?
    pub fn is_narrowed(&self) -> bool {
        if self.basetool.active() {
            return self.basetool.is_narrowed();
        }
        self.start.is_some()
            || self.dest.is_some()
            || !self.dest_text.is_empty()
            || !self.place_text.is_empty()
            || self.system != 0
            || self.ship.is_some()
            || !self.ship_text.is_empty()
            || self.maker != 0
            || self.short
            || self.stops != 2
            || self.round
            || self.everywhere
            || self.scu_text != "120"
            || self.money_text != self.money_default
    }

    /// Fills the field for the money with the balance of the account (the page of the finances), unless the
    /// player typed there or no balance above nought is known: the field then keeps what it holds.
    fn preset_money(&mut self) {
        if self.money_touched {
            return;
        }
        let Some(balance) = self.paths.as_deref().and_then(crate::finance_page::balance_of) else { return };
        if !balance.is_finite() || balance < 1.0 {
            return;
        }
        self.money_text = format!("{}", balance.trunc() as i64);
        self.money_default = self.money_text.clone();
    }

    /// Back to the start: the stored trips stay.
    pub fn reset(&mut self) {
        // "Reset" is about the calculation that is shown; the other one keeps what was chosen in it.
        if self.basetool.active() {
            self.basetool.reset();
            return;
        }
        let basetool = std::mem::take(&mut self.basetool);
        let jobs = (self.start_job.take(), self.chain_job.take(), self.all_job.take(), self.ships_job.take());
        let ships_asked = self.ships_asked;
        let (paths, selling, book, market, seen) = (
            self.paths.take(),
            std::mem::take(&mut self.selling),
            std::mem::take(&mut self.book),
            std::mem::take(&mut self.market),
            self.seen,
        );
        let stations_only = self.stations_only;
        *self =
            RoutesState { paths, selling, book, market, seen, ships_asked, stations_only, ..RoutesState::default() };
        // A running search of all posts goes on; its result is read when it is done.
        self.all_job = jobs.2;
        self.basetool = basetool;
    }

    fn scu(&self) -> i64 {
        as_int(&self.scu_text, FALLBACK_SCU)
    }

    fn money(&self) -> i64 {
        as_int(&self.money_text, FALLBACK_MONEY)
    }

    fn systems(&self, posts: &[(String, String)]) -> Vec<(String, usize)> {
        let mut counts: Vec<(String, usize)> = Vec::new();
        for (ident, _) in posts {
            let system = self.selling.terminals.get(ident).map(|s| s.system.clone()).unwrap_or_default();
            if system.is_empty() {
                continue;
            }
            match counts.iter_mut().find(|(name, _)| *name == system) {
                Some(entry) => entry.1 += 1,
                None => counts.push((system, 1)),
            }
        }
        counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        counts
    }

    /// The text of the field for the cargo space (for the tests of the page).
    #[cfg(test)]
    pub(crate) fn scu_text(&self) -> &str {
        &self.scu_text
    }

    /// Chooses a ship of the list as a click on its suggestion does (for the tests of the page).
    #[cfg(test)]
    pub(crate) fn pick_ship(&mut self, name: &str) {
        let scu = self.market.scu(name);
        self.set_ship(name, scu);
    }

    /// Round trip on or off (for the tests of the page).
    #[cfg(test)]
    pub(crate) fn set_round(&mut self, on: bool) {
        self.round = on;
    }

    /// The ship chosen: its cargo space goes into the field.
    pub(crate) fn set_ship(&mut self, name: &str, scu: i64) {
        self.ship = Some(name.to_string());
        self.ship_text = name.to_string();
        self.scu_text = scu.to_string();
    }

    pub(crate) fn choose_start(&mut self, ctx: &egui::Context, ident: &str, name: &str) {
        self.failed_starts.retain(|failed| failed != ident);
        if self.dest.as_ref().is_some_and(|(dest, _)| dest == ident) {
            self.clear_dest();
        }
        self.start = Some((ident.to_string(), name.to_string()));
        self.place_text = name.to_string();
        self.everywhere = false;
        self.chains = None;
        self.chain_job = None;
        if self.book.trips(ident).is_none()
            && let Some(paths) = self.paths.clone()
        {
            let ident_owned = ident.to_string();
            let wanted = ident.to_string();
            self.start_job = Some((
                wanted,
                Job::spawn(ctx, "routes-start", move || {
                    let mut book = Routes::load(&paths);
                    routes::fetch_start(&paths, &mut book, &ident_owned, false, trade::now(), &trade::fetcher())
                }),
            ));
        }
    }

    /// The destination chosen; it can never be the start itself.
    pub(crate) fn set_dest(&mut self, ident: &str, name: &str) {
        if self.start.as_ref().is_none_or(|(start, _)| start == ident) {
            return;
        }
        self.dest = Some((ident.to_string(), name.to_string()));
        self.dest_text = name.to_string();
        self.chains = None;
        self.chain_job = None;
    }

    /// No destination any more: the page shows the best trips from the start again.
    pub(crate) fn clear_dest(&mut self) {
        self.dest = None;
        self.dest_text.clear();
        self.chains = None;
        self.chain_job = None;
    }

    /// Start and destination change places.
    pub(crate) fn swap_ends(&mut self, ctx: &egui::Context) {
        let (Some(start), Some(dest)) = (self.start.clone(), self.dest.clone()) else { return };
        self.choose_start(ctx, &dest.0, &dest.1);
        self.set_dest(&start.0, &start.1);
    }

    /// The start and the destination chosen, as their numbers (for the tests of the page).
    #[cfg(test)]
    pub(crate) fn ends(&self) -> (Option<&str>, Option<&str>) {
        (self.start.as_ref().map(|(i, _)| i.as_str()), self.dest.as_ref().map(|(i, _)| i.as_str()))
    }

    fn key(&self) -> Option<Key> {
        let (start, _) = self.start.clone()?;
        Some(Key {
            start,
            scu: self.scu(),
            money: self.money(),
            short: self.short,
            stops: self.stops,
            // A way to a destination has no round trip.
            round: self.round && self.dest.is_none(),
            dest: self.dest.as_ref().map(|(ident, _)| ident.clone()),
            stations: self.stations_only,
        })
    }

    fn poll_jobs(&mut self, ui: &Ui) {
        let mut reload = false;
        if let Some((ident, job)) = &self.start_job {
            match job.poll() {
                Polled::Running => {}
                Polled::Done(true) => {
                    self.start_job = None;
                    reload = true;
                }
                Polled::Done(false) | Polled::Lost => {
                    self.failed_starts.push(ident.clone());
                    self.start_job = None;
                    reload = true;
                }
            }
        }
        if let Some((key, job)) = &self.chain_job {
            match job.poll() {
                Polled::Running => {}
                Polled::Done(found) => {
                    self.chains = Some((key.clone(), found));
                    self.chain_job = None;
                    reload = true;
                }
                Polled::Lost => self.chain_job = None,
            }
        }
        if let Some((job, _)) = &self.all_job {
            let ended = match job.poll() {
                Polled::Running => None,
                Polled::Done(done) => Some(Some(done)),
                Polled::Lost => Some(None),
            };
            if let Some(done) = ended {
                self.all_job = None;
                self.all_said = Some(everywhere_said(done));
                reload = true;
            }
        }
        if let Some(job) = &self.ships_job
            && !matches!(job.poll(), Polled::Running)
        {
            self.ships_job = None;
            reload = true;
        }
        if reload {
            self.reload();
            ui.ctx().request_repaint();
        }
    }

    /// The chains from the start: the finished ones, and a job for the asked ones.
    fn ensure_chains(&mut self, ctx: &egui::Context) {
        let Some(key) = self.key() else { return };
        if self.chains.as_ref().is_some_and(|(done, _)| *done == key) || self.chain_job.is_some() {
            return;
        }
        // Without the trips of the start there is nothing to chain yet.
        if self.book.trips(&key.start).is_none() {
            return;
        }
        let Some(paths) = self.paths.clone() else { return };
        let asked = key.clone();
        let only = self.book.only.clone();
        self.chain_job = Some((
            key,
            Job::spawn(ctx, "routes-chain", move || {
                let mut book = Routes::load(&paths);
                book.only = only;
                let fetch = trade::fetcher();
                let now = trade::now();
                if let Some(dest) = &asked.dest {
                    return routes::chain_to(
                        &mut book,
                        &asked.start,
                        dest,
                        asked.scu,
                        asked.money as f64,
                        ChainOptions { short: asked.short, most: CHAINS_SHOWN, stops: asked.stops, round_trip: false },
                        &mut |book, place| routes::fetch_start(&paths, book, place, false, now, &fetch),
                    );
                }
                routes::chain(
                    &mut book,
                    &asked.start,
                    asked.scu,
                    asked.money as f64,
                    ChainOptions {
                        short: asked.short,
                        most: CHAINS_SHOWN,
                        stops: asked.stops,
                        round_trip: asked.round,
                    },
                    &mut |book, place| routes::fetch_start(&paths, book, place, false, now, &fetch),
                )
            }),
        ));
    }
}

// ------------------------------------------------------------ the page

/// The page.
pub fn show_page(ui: &mut Ui, scheme: &Scheme, state: &mut RoutesState) {
    state.follow(ui);
    state.poll_jobs(ui);
    if !state.ships_asked && state.market.is_empty() {
        state.ships_asked = true;
        if let Some(paths) = state.paths.clone() {
            let ctx = ui.ctx().clone();
            state.ships_job = Some(Job::spawn(&ctx, "routes-ships", move || {
                ship_market::update(&paths, trade::now(), &trade::fetcher())
            }));
        }
    }
    // The page shows one of the two calculations, never both. The choice is there only once the Basetool gave it.
    if state.basetool.follow(ui.ctx()) {
        crate::basetool_routes::source_choice(ui, scheme, &mut state.basetool);
        ui.add_space(4.0);
    }
    if state.basetool.active() {
        crate::basetool_routes::show(ui, scheme, &mut state.basetool);
        return;
    }
    let pass = ui.ctx().cumulative_pass_nr();
    let opened = state.shown_pass.is_none_or(|last| pass > last + 1);
    state.shown_pass = Some(pass);
    if opened {
        state.preset_money();
    }
    trade::quiet(ui, scheme, &t("s_hd_lead_rt"));
    ui.add_space(4.0);
    inputs(ui, scheme, state, opened);
    ui.add_space(GAP);
    toggles(ui, scheme, state);
    ui.add_space(GAP);
    results(ui, scheme, state);
}

/// The fields. While no start is chosen the field for it wears a ring and a line says to choose it first;
/// the field takes the keyboard focus when the page opens.
fn inputs(ui: &mut Ui, scheme: &Scheme, state: &mut RoutesState, opened: bool) {
    if trade::stations_switch(ui, scheme, state.stations_only, state.selling.knows_stations()) {
        state.set_stations_only(!state.stations_only);
    }
    ui.add_space(GAP);
    let posts = state.posts();
    let systems = state.systems(&posts);
    ui.label(RichText::new(t("s_rt_wo")).strong());
    // The system narrows the list of places.
    if !systems.is_empty() {
        let mut words = vec![t("s_rt_alle_systeme")];
        words.extend(systems.iter().map(|(name, count)| format!("{name} ({count})")));
        let refs: Vec<&str> = words.iter().map(String::as_str).collect();
        let mut chosen = [state.system.min(words.len() - 1)];
        if widgets::filter_bar(ui, "routen-system", &[&refs], &mut chosen) {
            state.system = chosen[0];
            state.place_text.clear();
        }
    }
    let wanted_system = state.system.checked_sub(1).and_then(|i| systems.get(i)).map(|(name, _)| name.clone());
    let (labels, idents) = place_labels(&state.selling, &posts, wanted_system.as_deref(), None);
    let more = |n: usize| tf("s_mlg_mehr", &[("n", Arg::from(n))]);
    let hint = t("s_hd_wo_ph");
    let width = ui.available_width() - layout::SAFETY;
    let mut text = std::mem::take(&mut state.place_text);
    let waiting = state.start.is_none();
    let field = widgets::SuggestField::new("handel-start", &hint, scheme, &more)
        .width(width)
        .attention(waiting)
        .show(ui, &mut text, &labels);
    let picked = field.picked;
    if waiting {
        if opened {
            field.response.request_focus();
        }
        trade::quiet(ui, scheme, &t("s_hd_rt_start_zuerst"));
    }
    field.response.on_hover_text(t("s_rt_start_tip"));
    state.place_text = text;
    if let Some(index) = picked
        && let Some((ident, name)) = idents.get(index).cloned()
    {
        let ctx = ui.ctx().clone();
        state.choose_start(&ctx, &ident, &name);
    }
    if state.start.is_some() {
        ui.add_space(GAP);
        dest_field(ui, scheme, state, &posts);
    }
    ui.add_space(GAP);
    layout::columns_or_stack(ui, 240.0, 2, |ui, i| {
        if i == 0 {
            ui.label(t("s_rt_scu"));
            ui.add(
                widgets::text_field(&mut state.scu_text, &t("s_pl_scu"), scheme)
                    .desired_width(ui.available_width() - layout::SAFETY),
            );
        } else {
            ui.label(t("s_rt_geld"));
            let field = ui.add(
                widgets::text_field(&mut state.money_text, &t("s_pl_geld"), scheme)
                    .desired_width(ui.available_width() - layout::SAFETY),
            );
            if field.changed() {
                state.money_touched = true;
            }
        }
    });
    ui.add_space(GAP);
    ship_picker(ui, scheme, state);
}

/// The entries of a field for a place: what is shown (name, place, system) and `(number, name)`, for the
/// posts of one system when `system` is given, without the post `skip`.
fn place_labels(
    selling: &Selling,
    posts: &[(String, String)],
    system: Option<&str>,
    skip: Option<&str>,
) -> (Vec<String>, Vec<(String, String)>) {
    let mut labels: Vec<String> = Vec::new();
    let mut idents: Vec<(String, String)> = Vec::new();
    for (ident, name) in posts {
        if skip == Some(ident.as_str()) {
            continue;
        }
        let spot = selling.terminals.get(ident);
        let here = spot.map(|s| s.system.clone()).unwrap_or_default();
        if system.is_some_and(|w| w != here) {
            continue;
        }
        let place = spot.map(|s| s.place.clone()).unwrap_or_default();
        let mut label = name.clone();
        for part in [&place, &here] {
            if !part.is_empty() && *part != *name {
                label = format!("{label} · {part}");
            }
        }
        labels.push(label);
        idents.push((ident.clone(), name.clone()));
    }
    (labels, idents)
}

/// The destination: a field like the one for the start, beside it the button that swaps both. Emptying the
/// field takes the destination away; a destination can be any trading post, whatever system the start is in.
fn dest_field(ui: &mut Ui, scheme: &Scheme, state: &mut RoutesState, posts: &[(String, String)]) {
    ui.label(RichText::new(t("s_rt_ziel")).strong());
    let start_ident = state.start.as_ref().map(|(ident, _)| ident.clone());
    let (labels, idents) = place_labels(&state.selling, posts, None, start_ident.as_deref());
    let more = |n: usize| tf("s_mlg_mehr", &[("n", Arg::from(n))]);
    let hint = t("s_rt_ziel_platz");
    let width = ui.available_width() - layout::SAFETY - widgets::ICON_BUTTON_SIZE - ui.spacing().item_spacing.x;
    let mut text = std::mem::take(&mut state.dest_text);
    let mut picked = None;
    let mut swap = false;
    ui.horizontal(|row| {
        let field =
            widgets::SuggestField::new("handel-ziel", &hint, scheme, &more).width(width).show(row, &mut text, &labels);
        picked = field.picked;
        field.response.on_hover_text(t("s_rt_ziel_tip"));
        if state.dest.is_some() {
            swap = widgets::icon_button(row, scheme, "arrow-down-up", &t("s_rt_tauschen")).clicked();
        } else {
            widgets::icon_button_blocked(row, scheme, "arrow-down-up", &t("s_rt_tauschen_leer"));
        }
    });
    state.dest_text = text;
    if state.dest.is_some() && state.dest_text.is_empty() {
        state.clear_dest();
    }
    if let Some(index) = picked
        && let Some((ident, name)) = idents.get(index)
    {
        state.set_dest(ident, name);
    }
    if swap {
        let ctx = ui.ctx().clone();
        state.swap_ends(&ctx);
    }
}

fn ship_picker(ui: &mut Ui, scheme: &Scheme, state: &mut RoutesState) {
    ui.label(RichText::new(t("s_hd_schiff")).strong());
    let cargo = state.market.with_cargo();
    if cargo.is_empty() {
        trade::quiet(ui, scheme, &t("s_hd_keine_schiffe"));
        return;
    }
    let mut makers: Vec<(String, usize)> = Vec::new();
    for ship in &cargo {
        if ship.maker.is_empty() {
            continue;
        }
        match makers.iter_mut().find(|(name, _)| *name == ship.maker) {
            Some(entry) => entry.1 += 1,
            None => makers.push((ship.maker.clone(), 1)),
        }
    }
    makers.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| lower(&a.0).cmp(&lower(&b.0))));
    if makers.len() > 1 {
        let mut words = vec![t("s_rt_alle_werften")];
        words.extend(makers.iter().map(|(name, count)| format!("{name} ({count})")));
        let refs: Vec<&str> = words.iter().map(String::as_str).collect();
        let mut chosen = [state.maker.min(words.len() - 1)];
        if widgets::filter_bar(ui, "routen-werft", &[&refs], &mut chosen) {
            state.maker = chosen[0];
            state.ship = None;
            state.ship_text.clear();
        }
    }
    let wanted_maker = state.maker.checked_sub(1).and_then(|i| makers.get(i)).map(|(name, _)| name.clone());
    let names: Vec<(String, i64)> = cargo
        .iter()
        .filter(|s| wanted_maker.as_ref().is_none_or(|m| *m == s.maker))
        .map(|s| (s.name.clone(), s.scu))
        .collect();
    let labels: Vec<String> = names.iter().map(|(name, _)| name.clone()).collect();
    let more = |n: usize| tf("s_mlg_mehr", &[("n", Arg::from(n))]);
    let hint = t("s_rt_schiff_platz");
    let width = ui.available_width() - layout::SAFETY;
    let mut text = std::mem::take(&mut state.ship_text);
    let picked = widgets::SuggestField::new("handel-schiff", &hint, scheme, &more)
        .width(width)
        .show(ui, &mut text, &labels)
        .picked;
    state.ship_text = text;
    if let Some(index) = picked
        && let Some((name, scu)) = names.get(index)
    {
        state.set_ship(name, *scu);
    }
    if let Some(ship) = state.ship.clone() {
        let lang = language::current();
        for (key, offers) in [("s_rt_kaufen", state.market.buy_at(&ship)), ("s_rt_mieten", state.market.rent_at(&ship))]
        {
            if let Some(first) = offers.first() {
                let place: Vec<&str> =
                    [first.spot.as_str(), first.system.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
                trade::quiet(
                    ui,
                    scheme,
                    &format!("{}  {}  ·  {}", t(key), trade::auec(lang, first.price), place.join(" · ")),
                );
            }
        }
    }
}

fn toggles(ui: &mut Ui, scheme: &Scheme, state: &mut RoutesState) {
    let mut changed = false;
    let mut short = usize::from(state.short);
    let words = [t("s_rt_nach_gewinn"), t("s_rt_nach_strecke")];
    group_title(ui, scheme, &t("s_rt_g_sortieren"));
    changed |= trade::toggle_pair(ui, scheme, [&words[0], &words[1]], &mut short);
    state.short = short == 1;
    ui.add_space(4.0);
    // With a destination the buttons set the most trips on the way, otherwise the number of trips.
    group_title(ui, scheme, &t(if state.dest.is_some() { "s_rt_g_fahrten_ziel" } else { "s_rt_g_fahrten" }));
    ui.horizontal_wrapped(|row| {
        for stops in 2..=routes::MAX_STOPS {
            let kind = if state.stops == stops { ButtonKind::Strong } else { ButtonKind::Normal };
            if row.add(widgets::Button::new(&tf("s_rt_fahrten_n", &[("0", Arg::from(stops))]), kind, scheme)).clicked()
            {
                state.stops = stops;
                changed = true;
            }
        }
    });
    // A way to a destination has no round trip.
    if state.dest.is_none() {
        ui.add_space(4.0);
        group_title(ui, scheme, &t("s_rt_g_weg"));
        let mut round = usize::from(state.round);
        let words = [t("s_rt_offen"), t("s_rt_rund")];
        changed |= trade::toggle_pair(ui, scheme, [&words[0], &words[1]], &mut round);
        state.round = round == 1;
    }
    if changed {
        state.chains = None;
    }
}

/// The small heading of a group of buttons.
pub(crate) fn group_title(ui: &mut Ui, scheme: &Scheme, text: &str) {
    ui.add(egui::Label::new(widgets::bold(ui, text, egui::TextStyle::Small).color(color(scheme.sub))).wrap());
}

fn results(ui: &mut Ui, scheme: &Scheme, state: &mut RoutesState) {
    let lang = language::current();
    everywhere_bar(ui, scheme, state);
    ui.add_space(GAP);
    let row_height = ui.text_style_height(&egui::TextStyle::Body) + 10.0;
    let room = layout::list_room(ui, row_height) - widgets::LIST_FRAME_EXTRA;
    let area = egui::ScrollArea::vertical()
        .id_salt(LIST_ID)
        .max_height(room)
        .min_scrolled_height(room)
        .auto_shrink([false, true]);
    let shown = widgets::list_frame_marked(ui, scheme, |ui| {
        widgets::scroll_area(ui, scheme, area, |ui| {
            ui.set_max_width(ui.available_width() - layout::SAFETY);
            if state.all_job.is_some() {
                widgets::loading(ui, scheme, &t("s_rt_rechnet"));
            } else if state.everywhere {
                everywhere_list(ui, scheme, state, lang);
            } else if state.start.is_some() {
                from_start(ui, scheme, state, lang);
            }
        })
    })
    .inner;
    state.list_overflow = trade::overflow_of(&shown);
}

/// The button for the search of all posts, its progress and the number of posts known.
fn everywhere_bar(ui: &mut Ui, scheme: &Scheme, state: &mut RoutesState) {
    let posts = state.posts();
    let running = state.all_job.is_some();
    ui.horizontal_wrapped(|row| {
        let text = if running { t("s_rt_ueberall_laeuft") } else { t("s_rt_ueberall_suchen") };
        let reason = if running {
            Some(t("s_hd_alle_laeuft"))
        } else if posts.is_empty() || state.paths.is_none() {
            Some(t("s_hd_alle_ohne"))
        } else {
            None
        };
        let button = widgets::Button::new(&text, ButtonKind::Normal, scheme).icon("compass").blocked(reason.as_deref());
        if row.add(button).clicked()
            && let Some(paths) = state.paths.clone()
        {
            let ctx = row.ctx().clone();
            let wake = ctx.clone();
            let progress = Arc::new(AtomicUsize::new(0));
            let counter = progress.clone();
            let posts = posts.clone();
            state.everywhere = true;
            state.start = None;
            state.all_said = None;
            state.clear_dest();
            state.all_job = Some((
                Job::spawn(&ctx, "routes-all", move || {
                    let mut book = Routes::load(&paths);
                    let ctx_wake = wake;
                    routes::fetch_all(
                        &paths,
                        &mut book,
                        &posts,
                        trade::now(),
                        &trade::fetcher(),
                        &mut |done, _| {
                            counter.store(done, Ordering::Relaxed);
                            ctx_wake.request_repaint();
                        },
                        &|| false,
                    )
                }),
                progress,
            ));
        }
        let known = state.book.known_starts(&posts);
        let done = state.all_job.as_ref().map_or(known, |(_, progress)| progress.load(Ordering::Relaxed));
        if !posts.is_empty() {
            trade::quiet(
                row,
                scheme,
                &tf("s_rt_ueberall_stand", &[("0", Arg::from(done)), ("1", Arg::from(posts.len()))]),
            );
        }
        if !running && let Some(said) = &state.all_said {
            trade::quiet(row, scheme, said);
        }
    });
}

/// How a search everywhere ended: `Some(n)` posts were looked at (none: fetching from the network is switched off),
/// `None` the work ended without an answer.
fn everywhere_said(done: Option<usize>) -> String {
    match done {
        Some(0) => t("s_rt_ueberall_nichts"),
        Some(_) => t("s_rt_ueberall_fertig"),
        None => t("s_rt_ueberall_abgebrochen"),
    }
}

fn from_start(ui: &mut Ui, scheme: &Scheme, state: &mut RoutesState, lang: Lang) {
    let Some((ident, name)) = state.start.clone() else { return };
    let now = trade::now();
    if state.start_job.is_some() {
        widgets::loading(ui, scheme, &t("s_rt_rechnet"));
        return;
    }
    let dest = state.dest.clone();
    trade::two_sided(
        ui,
        |left| {
            let Some((_, dest_name)) = &dest else {
                crate::links::name_link_text(
                    left,
                    &[crate::links::Kind::Station],
                    &name,
                    RichText::new(&name).strong(),
                    None,
                );
                return;
            };
            let station = crate::links::Kind::Station;
            if !crate::links::leads(left.ctx(), station, &name) && !crate::links::leads(left.ctx(), station, dest_name)
            {
                left.label(RichText::new(format!("{name} → {dest_name}")).strong());
                return;
            }
            // Each end of the way is a link of its own.
            left.horizontal_wrapped(|line| {
                crate::links::name_link_text(line, &[station], &name, RichText::new(&name).strong(), None);
                line.label(RichText::new("→").strong());
                crate::links::name_link_text(line, &[station], dest_name, RichText::new(dest_name).strong(), None);
            });
        },
        |side| {
            if let Some(age) = state.book.age(&ident, now) {
                let when = Arg::from(trade::age_text(Some(age)));
                if age > STALE_AFTER {
                    side.add(
                        egui::Label::new(
                            RichText::new(tf("s_rt_stand_alt", &[("alter", when)])).small().color(color(scheme.yellow)),
                        )
                        .wrap(),
                    )
                    .on_hover_text(t("s_rt_stand_alt_tip"));
                } else {
                    trade::quiet(side, scheme, &tf("s_vk_stand", &[("alter", when)]));
                }
            }
        },
    );
    ui.add_space(4.0);
    if let Some((dest_ident, dest_name)) = dest {
        to_dest(ui, scheme, state, lang, (&ident, &name), (&dest_ident, &dest_name));
        return;
    }
    let single = routes::single_trips(&state.book, &ident, state.scu(), state.money() as f64, SINGLE_ASKED);
    if single.is_empty() {
        // Trips that could not be fetched are no proof that nothing pays.
        let failed = state.book.trips(&ident).is_none() && state.failed_starts.contains(&ident);
        trade::quiet(ui, scheme, &t(if failed { "s_vk_fehler" } else { "s_hd_nichts" }));
        return;
    }
    ui.label(RichText::new(t("s_rt_einzeln")).strong());
    for (n, leg) in single.iter().take(SINGLE_SHOWN).enumerate() {
        route_card(ui, scheme, lang, leg.profit, std::slice::from_ref(leg), &name, n == 0, false);
        ui.add_space(4.0);
    }
    ui.add_space(GAP);
    let title =
        if state.round { t("s_hd_rundreise_titel") } else { tf("s_rt_ketten", &[("0", Arg::from(state.stops))]) };
    ui.label(RichText::new(title).strong());
    let ctx = ui.ctx().clone();
    state.ensure_chains(&ctx);
    if state.chain_job.is_some() {
        widgets::loading(ui, scheme, &t("s_rt_rechnet"));
        return;
    }
    let current = state.key();
    match state.chains.as_ref().filter(|(key, _)| Some(key) == current.as_ref()) {
        Some((_, found)) if !found.is_empty() => {
            for (n, (profit, way)) in found.iter().enumerate() {
                route_card(ui, scheme, lang, *profit, way, &name, n == 0, state.round);
                ui.add_space(4.0);
            }
        }
        Some(_) => trade::quiet(ui, scheme, &t("s_hd_keine_kette")),
        None => {}
    }
}

/// The trips from the start to the chosen destination: the direct ones, and, only when there are any, the ways
/// over at least one stop in between (a chain starts at two trips).
fn to_dest(ui: &mut Ui, scheme: &Scheme, state: &mut RoutesState, lang: Lang, start: (&str, &str), dest: (&str, &str)) {
    let (start_ident, start_name) = start;
    let (dest_ident, dest_name) = dest;
    if state.book.trips(start_ident).is_none() {
        // Trips that could not be fetched are no proof that nothing pays.
        let failed = state.failed_starts.iter().any(|failed| failed == start_ident);
        trade::quiet(ui, scheme, &t(if failed { "s_vk_fehler" } else { "s_hd_nichts" }));
        return;
    }
    let direct =
        routes::trips_between(&state.book, start_ident, dest_ident, state.scu(), state.money() as f64, DIRECT_SHOWN);
    ui.label(RichText::new(t("s_rt_direkt")).strong());
    if direct.is_empty() {
        let said = RichText::new(tf("s_rt_ziel_nichts_direkt", &[("0", Arg::from(dest_name))])).small();
        crate::links::name_link_text(ui, &[crate::links::Kind::Station], dest_name, said, Some(color(scheme.sub)));
    }
    for (n, leg) in direct.iter().enumerate() {
        route_card(ui, scheme, lang, leg.profit, std::slice::from_ref(leg), start_name, n == 0, false);
        ui.add_space(4.0);
    }
    let ctx = ui.ctx().clone();
    state.ensure_chains(&ctx);
    if state.chain_job.is_some() {
        ui.add_space(GAP);
        widgets::loading(ui, scheme, &t("s_rt_rechnet"));
        return;
    }
    let current = state.key();
    let found: &[(f64, Vec<Leg>)] = match state.chains.as_ref().filter(|(key, _)| Some(key) == current.as_ref()) {
        Some((_, found)) => found,
        None => &[],
    };
    if found.is_empty() {
        if direct.is_empty() && state.chains.is_some() {
            trade::quiet(ui, scheme, &t("s_rt_ziel_nichts"));
        }
        return;
    }
    ui.add_space(GAP);
    let head = RichText::new(tf("s_rt_ziel_ketten", &[("0", Arg::from(dest_name))])).strong();
    crate::links::name_link_text(ui, &[crate::links::Kind::Station], dest_name, head, None);
    for (n, (profit, way)) in found.iter().enumerate() {
        route_card(ui, scheme, lang, *profit, way, start_name, n == 0, false);
        ui.add_space(4.0);
    }
}

fn everywhere_list(ui: &mut Ui, scheme: &Scheme, state: &mut RoutesState, lang: Lang) {
    ui.label(RichText::new(t("s_rt_ueberall_titel")).strong());
    let posts = state.posts();
    let options =
        ChainOptions { short: state.short, most: CHAINS_ANYWHERE, stops: state.stops, round_trip: state.round };
    let (scu, money) = (state.scu(), state.money());
    let key: EverywhereKey =
        (scu, money, state.short, state.stops, state.round, state.book_version, state.stations_only);
    if state.everywhere_cache.as_ref().is_none_or(|(known, _)| *known != key) {
        let found = routes::best_chains_anywhere(&mut state.book, &posts, scu, money as f64, options);
        state.everywhere_cache = Some((key, found));
    }
    let found = state.everywhere_cache.as_ref().map_or(&[][..], |(_, found)| &found[..]);
    if found.is_empty() {
        trade::quiet(ui, scheme, &t("s_hd_keine_kette"));
        return;
    }
    for (profit, start, way) in found {
        route_card(ui, scheme, lang, *profit, way, start, false, false);
        ui.add_space(4.0);
    }
}

/// A caption in muted small text and its value in bold, as one label: a wrapping row moves both together.
pub(crate) fn captioned(
    ui: &mut Ui,
    scheme: &Scheme,
    caption: &str,
    value: &str,
    tone: versekit_core::theme::Color,
) -> egui::Response {
    let small = egui::TextStyle::Small.resolve(ui.style());
    let body = egui::TextStyle::Body.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    job.append(&format!("{caption} "), 0.0, egui::text::TextFormat::simple(small, color(scheme.sub)));
    job.append(value, 0.0, egui::text::TextFormat::simple(crate::fonts::bold(body.size), color(tone)));
    ui.add(egui::Label::new(job).wrap())
}

/// One station of a route: where it is bought, what, how much, where it is sold, and what this leg earns.
struct Row {
    from: String,
    good: String,
    amount: i64,
    to: String,
    profit: f64,
    outlay: f64,
    stock: i64,
    limit: &'static str,
}

fn route_rows(way: &[Leg], start_name: &str, round: bool) -> Vec<Row> {
    let mut from = start_name.to_string();
    let mut rows = Vec::with_capacity(way.len());
    for (n, leg) in way.iter().enumerate() {
        let name = if leg.trip.dest_name.is_empty() { "?".to_string() } else { leg.trip.dest_name.clone() };
        let to = if round && n + 1 == way.len() {
            tf("s_rt_zurueck", &[("0", Arg::from(name.as_str()))])
        } else {
            name.clone()
        };
        rows.push(Row {
            from: std::mem::replace(&mut from, name),
            good: leg.trip.good.clone(),
            amount: leg.amount,
            to,
            profit: leg.profit,
            outlay: leg.trip.buy * leg.amount as f64,
            stock: leg.trip.stock,
            limit: leg.limit,
        });
    }
    rows
}

/// One route as a card: a line with profit, start money, distance and number of trips, below it one row for
/// each station (where, buy, amount, sell, profit of the leg). Where the table does not fit the width, each
/// station stands as a short block of captioned lines instead.
#[allow(clippy::too_many_arguments)]
fn route_card(
    ui: &mut Ui,
    scheme: &Scheme,
    lang: Lang,
    profit: f64,
    way: &[Leg],
    start_name: &str,
    first: bool,
    round: bool,
) {
    let rows = route_rows(way, start_name, round);
    widgets::list_frame(ui, scheme, |ui| {
        ui.set_min_width(ui.available_width() - layout::SAFETY);
        let distance: f64 = way.iter().map(|leg| leg.trip.distance).sum();
        let start_money = rows.first().map_or(0.0, |row| row.outlay);
        ui.horizontal_wrapped(|line| {
            line.spacing_mut().item_spacing.x = 18.0;
            let tone = if first { scheme.accent } else { scheme.fg };
            captioned(line, scheme, &t("s_rt_k_gewinn"), &trade::auec(lang, profit), tone)
                .on_hover_text(t("s_rt_k_gewinn_tip"));
            if start_money != 0.0 {
                captioned(line, scheme, &t("s_rt_k_start"), &trade::auec(lang, start_money), scheme.fg)
                    .on_hover_text(t("s_rt_k_start_tip"));
            }
            if distance > 0.0 {
                captioned(
                    line,
                    scheme,
                    &t("s_rt_k_strecke"),
                    &tf("s_rt_strecke", &[("0", Arg::from(distance as i64))]),
                    scheme.fg,
                )
                .on_hover_text(t("s_rt_k_strecke_tip"));
            }
            captioned(line, scheme, &t("s_rt_k_fahrten"), &rows.len().to_string(), scheme.fg)
                .on_hover_text(t("s_rt_k_fahrten_tip"));
        });
        ui.add_space(4.0);
        let cells: Vec<[String; 5]> = rows
            .iter()
            .map(|row| {
                [
                    row.from.clone(),
                    row.good.clone(),
                    tf(
                        "s_rt_scu_menge",
                        &[("0", Arg::from(formats::amount(lang, row.amount as f64, "").trim_end().to_string()))],
                    ),
                    row.to.clone(),
                    trade::auec(lang, row.profit),
                ]
            })
            .collect();
        let heads = [
            ("s_rt_t_ort", "s_rt_t_ort_tip"),
            ("s_rt_t_kaufen", "s_rt_t_kaufen_tip"),
            ("s_rt_t_menge", "s_rt_t_menge_tip"),
            ("s_rt_t_verkaufen", "s_rt_t_verkaufen_tip"),
            ("s_rt_t_gewinn", "s_rt_t_gewinn_tip"),
        ];
        const COLUMN_GAP: f32 = 16.0;
        let small = egui::TextStyle::Small.resolve(ui.style());
        let head_font = crate::fonts::bold(small.size);
        let body = egui::TextStyle::Body.resolve(ui.style());
        let wide = |ui: &Ui, text: &str, font: &egui::FontId| {
            ui.painter().layout_no_wrap(text.to_string(), font.clone(), egui::Color32::PLACEHOLDER).size().x
        };
        let mut needed = COLUMN_GAP * 4.0;
        for (column, (head, _)) in heads.iter().enumerate() {
            let cells_wide = cells.iter().map(|row| wide(ui, &row[column], &body)).fold(0.0, f32::max);
            needed += cells_wide.max(wide(ui, &t(head), &head_font));
        }
        if needed + layout::SAFETY <= ui.available_width() {
            let id = ui.next_auto_id();
            egui::Grid::new(id).num_columns(5).spacing([COLUMN_GAP, 3.0]).show(ui, |grid| {
                for (head, tip) in &heads {
                    let text = widgets::bold(grid, t(head), egui::TextStyle::Small).color(color(scheme.sub));
                    grid.label(text).on_hover_text(t(tip));
                }
                grid.end_row();
                for (row, cell) in rows.iter().zip(&cells) {
                    for (column, text) in cell.iter().enumerate() {
                        let shown = RichText::new(text);
                        let response = match column {
                            1 => crate::links::name_link_text(
                                grid,
                                &[crate::links::Kind::Ore, crate::links::Kind::Good],
                                text,
                                shown,
                                None,
                            ),
                            4 => grid.label(shown.strong()),
                            0 | 3 => {
                                crate::links::name_link_text(grid, &[crate::links::Kind::Station], text, shown, None)
                            }
                            _ => grid.label(shown),
                        };
                        match column {
                            1 if row.outlay != 0.0 => {
                                response.on_hover_text(tf(
                                    "s_rt_einkauf_tip",
                                    &[("0", Arg::from(trade::auec(lang, row.outlay)))],
                                ));
                            }
                            2 if row.stock > 0 => {
                                response.on_hover_text(tf("s_rt_vorrat_tip", &[("0", Arg::from(row.stock))]));
                            }
                            _ => {}
                        }
                    }
                    grid.end_row();
                }
            });
        } else {
            for (n, (row, cell)) in rows.iter().zip(&cells).enumerate() {
                if n > 0 {
                    ui.add_space(4.0);
                }
                for (column, (head, tip)) in heads.iter().enumerate() {
                    let tone = scheme.fg;
                    let mut response = if column == 1
                        || ((column == 0 || column == 3)
                            && crate::links::leads(ui.ctx(), crate::links::Kind::Station, &cell[column]))
                    {
                        let kinds: &[crate::links::Kind] = if column == 1 {
                            &[crate::links::Kind::Ore, crate::links::Kind::Good]
                        } else {
                            &[crate::links::Kind::Station]
                        };
                        ui.horizontal_wrapped(|line| {
                            line.label(RichText::new(format!("{} ", t(head))).small().color(color(scheme.sub)));
                            crate::links::name_link_text(line, kinds, &cell[column], RichText::new(&cell[column]), None)
                        })
                        .inner
                    } else {
                        captioned(ui, scheme, &t(head), &cell[column], tone)
                    };
                    response = response.on_hover_text(t(tip));
                    match column {
                        1 if row.outlay != 0.0 => {
                            response.on_hover_text(tf(
                                "s_rt_einkauf_tip",
                                &[("0", Arg::from(trade::auec(lang, row.outlay)))],
                            ));
                        }
                        2 if row.stock > 0 => {
                            response.on_hover_text(tf("s_rt_vorrat_tip", &[("0", Arg::from(row.stock))]));
                        }
                        _ => {}
                    }
                }
            }
        }
        // What holds a single trip back (money, hold, stock, demand) is worth a line of its own.
        if let [row] = rows.as_slice()
            && !row.limit.is_empty()
        {
            ui.add_space(2.0);
            ui.add(egui::Label::new(RichText::new(t(row.limit)).small().color(color(scheme.yellow))).wrap());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Rect, Shape, vec2};
    use versekit_core::language::{Choice, set_thread_language};

    /// Every end of a search everywhere has its sentence in both languages: done, nothing fetched, stopped.
    #[test]
    fn every_end_of_the_search_everywhere_is_said() {
        let _language = crate::language_lock();
        for lang in [Choice::De, Choice::En] {
            set_thread_language(lang);
            let said = [everywhere_said(Some(4)), everywhere_said(Some(0)), everywhere_said(None)];
            for text in &said {
                assert!(!text.is_empty() && !text.starts_with("s_rt_"), "{lang:?}: {text}");
            }
            assert!(said[0] != said[1] && said[1] != said[2] && said[0] != said[2], "{said:?}");
        }
        set_thread_language(Choice::De);
    }

    /// One page of the routes in its own context, drawn frame by frame.
    struct Rig {
        ctx: egui::Context,
        state: RoutesState,
        /// The size of the screen in points.
        screen: egui::Vec2,
    }

    /// What one frame drew: every text with its place and the rings of two points in the accent.
    struct Frame {
        texts: Vec<(String, Rect)>,
        rings: Vec<Rect>,
    }

    impl Frame {
        fn shows(&self, text: &str) -> bool {
            self.texts.iter().any(|(shown, _)| shown == text)
        }

        /// The ring that runs around the text, if there is one.
        fn ring_around(&self, text: &str) -> Option<Rect> {
            let hint = self.texts.iter().find(|(shown, _)| shown == text)?.1;
            self.rings.iter().copied().find(|ring| ring.contains_rect(hint))
        }
    }

    impl Rig {
        fn new() -> Rig {
            let ctx = egui::Context::default();
            crate::install(&ctx);
            Rig { ctx, state: RoutesState::default(), screen: vec2(1280.0, 820.0) }
        }

        fn run(&mut self, events: Vec<egui::Event>, draw: bool) -> Frame {
            let scheme = versekit_core::theme::current();
            let state = &mut self.state;
            let mut output = self.ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, self.screen)),
                    events,
                    ..Default::default()
                },
                |ui| {
                    if draw {
                        crate::layout::page(ui, scheme, "routen-test", |ui| show_page(ui, scheme, state));
                    }
                },
            );
            output.textures_delta.clear();
            let accent = color(scheme.accent);
            let mut frame = Frame { texts: Vec::new(), rings: Vec::new() };
            fn collect(shape: &Shape, accent: egui::Color32, frame: &mut Frame) {
                match shape {
                    Shape::Text(text) => frame
                        .texts
                        .push((text.galley.text().to_string(), text.galley.rect.translate(text.pos.to_vec2()))),
                    Shape::Rect(rect) if rect.stroke.width == 2.0 && rect.stroke.color == accent => {
                        frame.rings.push(rect.rect)
                    }
                    Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, accent, frame)),
                    _ => {}
                }
            }
            output.shapes.iter().for_each(|clipped| collect(&clipped.shape, accent, &mut frame));
            frame
        }

        /// A few frames of the page.
        fn settle(&mut self) -> Frame {
            let mut last = self.run(Vec::new(), true);
            for _ in 0..3 {
                last = self.run(Vec::new(), true);
            }
            last
        }

        fn type_text(&mut self, text: &str) {
            self.run(vec![egui::Event::Text(text.to_string())], true);
            self.run(Vec::new(), true);
        }
    }

    /// Without a start the field for it wears a ring and a line says to choose it first; with a start both are gone.
    #[test]
    fn the_field_for_the_start_waits_with_a_ring_and_a_line_until_a_start_is_chosen() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let (hint, line) = (t("s_hd_wo_ph"), t("s_hd_rt_start_zuerst"));
        let mut rig = Rig::new();
        let waiting = rig.settle();
        assert!(waiting.shows(&line), "{:?}", waiting.texts);
        assert!(waiting.ring_around(&hint).is_some(), "{:?}", waiting.rings);
        // The list below stays empty: no second sentence about the same thing.
        assert!(!waiting.texts.iter().any(|(shown, _)| shown.starts_with("Gib oben ein")), "{:?}", waiting.texts);
        let ctx = rig.ctx.clone();
        rig.state.choose_start(&ctx, "1", "Admin Olisar");
        let chosen = rig.settle();
        assert!(!chosen.shows(&line), "{:?}", chosen.texts);
        assert!(chosen.rings.is_empty(), "{:?}", chosen.rings);
    }

    fn trip(good: &str, dest: &str, dest_name: &str, sell: f64) -> routes::Trip {
        routes::Trip {
            good: good.into(),
            dest: dest.into(),
            dest_name: dest_name.into(),
            buy: 10.0,
            sell,
            profit_scu: sell - 10.0,
            stock: 100,
            distance: 5.0,
            ..routes::Trip::default()
        }
    }

    /// Three places: A leads to B directly and over C, where C leads to B.
    fn rig_with_places(with_stop: bool) -> Rig {
        rig_with_names(with_stop, ["Alpha", "Beta", "Gamma"])
    }

    fn rig_with_names(with_stop: bool, names: [&str; 3]) -> Rig {
        let mut rig = Rig::new();
        for (ident, name) in [("A", names[0]), ("B", names[1]), ("C", names[2])] {
            rig.state
                .selling
                .terminals
                .set(ident, versekit_core::selling::Terminal { name: name.into(), ..Default::default() });
        }
        let mut from_a = vec![trip("Wasser", "B", names[1], 40.0)];
        let mut book = Routes::default();
        if with_stop {
            from_a.push(trip("Erz", "C", names[2], 60.0));
            book.starts.set("C", routes::Start { fetched: 0.0, trips: vec![trip("Gold", "B", names[1], 90.0)] });
        }
        book.starts.set("A", routes::Start { fetched: 0.0, trips: from_a });
        rig.state.book = book;
        let ctx = rig.ctx.clone();
        rig.state.choose_start(&ctx, "A", names[0]);
        rig
    }

    /// The sample state of the preview holds a start, a destination, the direct trips and a way over a stop, and the
    /// page draws them from nothing but that state.
    #[test]
    fn the_sample_state_shows_a_destination_with_its_direct_trips_and_a_way_over_a_stop() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let state = RoutesState::sample();
        assert_eq!(state.start.as_ref().map(|s| s.1.as_str()), Some("Teasa Spaceport"));
        assert_eq!(state.dest.as_ref().map(|d| d.1.as_str()), Some("TDD"));
        let (_, chains) = state.chains.as_ref().expect("the ways are calculated");
        assert!(chains.iter().any(|(_, legs)| legs.len() == 2), "a way over a stop: {chains:?}");
        let mut rig = Rig::new();
        rig.state = state;
        let frame = rig.settle();
        for shown in ["Laranite", "Gold"] {
            assert!(frame.shows(shown), "{shown}: {:?}", frame.texts);
        }
    }

    /// The page with a destination, a direct trip and a way over a stop, ready to draw.
    fn rig_with_routes(names: [&str; 3]) -> Rig {
        let mut rig = rig_with_names(true, names);
        rig.state.set_dest("B", names[1]);
        let key = rig.state.key().expect("start chosen");
        let found = routes::chain_to(
            &mut rig.state.book,
            "A",
            "B",
            120,
            500_000.0,
            ChainOptions { short: false, most: CHAINS_SHOWN, stops: 2, round_trip: false },
            &mut |_, _| false,
        );
        rig.state.chains = Some((key, found));
        rig
    }

    /// Every size of the text, both languages, a narrow and a wide window, short and very long names: the cards
    /// of the routes read top to bottom and nothing reaches over the edge. Where the table fits, it has its
    /// headings; where it does not, every station stands as lines with a caption.
    #[test]
    fn the_route_cards_fit_in_every_size_and_language_without_cut_off() {
        let _language = crate::language_lock();
        let long = [
            "Seraphim Station Orbital Logistics Depot",
            "Everus Harbor Commercial Freight Terminal",
            "Port Tressler Central Trade Warehouse",
        ];
        let mut tables = 0;
        let mut blocks = 0;
        for lang in [Choice::De, Choice::En] {
            set_thread_language(lang);
            for names in [["Alpha", "Beta", "Gamma"], long] {
                for points in crate::test_sizes() {
                    for pixels in [880.0, 1920.0] {
                        let mut rig = rig_with_routes(names);
                        let zoom = versekit_core::font_size::zoom_factor(points);
                        rig.ctx.set_zoom_factor(zoom);
                        rig.screen = vec2(pixels / zoom, 3000.0);
                        let frame = rig.settle();
                        let case = format!("{lang:?} {names:?} size {points} at {pixels}");
                        assert!(frame.shows(&t("s_rt_direkt")), "{case}: {:?}", frame.texts);
                        let right = rig.screen.x;
                        for (text, rect) in &frame.texts {
                            assert!(
                                rect.max.x <= right + 0.75,
                                "{case}: `{text}` reaches to {} of {right}",
                                rect.max.x
                            );
                        }
                        assert!(
                            rig.state.list_overflow() <= 0.75,
                            "{case}: list reaches over by {}",
                            rig.state.list_overflow()
                        );
                        // A card reads: profit first, then the stations with the places in them.
                        assert!(frame.texts.iter().any(|(text, _)| text.starts_with(&t("s_rt_k_gewinn"))), "{case}");
                        assert!(frame.texts.iter().any(|(text, _)| text.contains(names[1])), "{case}");
                        if frame.shows(&t("s_rt_t_kaufen")) {
                            tables += 1;
                        } else {
                            blocks += 1;
                            assert!(
                                frame.texts.iter().any(|(text, _)| text.starts_with(&t("s_rt_t_kaufen"))),
                                "{case}: without the table every station has its captions: {:?}",
                                frame.texts
                            );
                        }
                    }
                }
            }
        }
        // Both ways of drawing a station were seen, so neither goes untested.
        assert!(tables > 0 && blocks > 0, "tables {tables}, blocks {blocks}");
    }

    /// "Space stations only" drops a destination on the ground, takes its place out of the lists and brings
    /// all places back when switched off; a price list without the mark narrows nothing and says so.
    #[test]
    fn the_switch_for_space_stations_narrows_the_page() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let mut rig = rig_with_routes(["Alpha", "Bodenstadt", "Gamma"]);
        let frame = rig.settle();
        assert!(frame.shows(&t("s_rt_nur_stationen")));
        assert!(frame.shows(&t("s_rt_stationen_erst_preise")), "a locked switch says why where it is seen");
        rig.state.set_stations_only(true);
        assert_eq!(rig.state.ends(), (Some("A"), Some("B")), "a list that does not say narrows nothing");
        assert!(rig.settle().shows(&t("s_rt_stationen_unbekannt")));
        for (ident, name, station) in [("A", "Alpha", true), ("B", "Bodenstadt", false), ("C", "Gamma", true)] {
            let spot = selling::Terminal { name: name.into(), station: Some(station), ..Default::default() };
            rig.state.selling.terminals.set(ident, spot);
        }
        rig.state.set_stations_only(true);
        assert_eq!(rig.state.ends(), (Some("A"), None));
        assert_eq!(rig.state.posts().iter().map(|(i, _)| i.as_str()).collect::<Vec<_>>(), ["A", "C"]);
        let frame = rig.settle();
        assert!(!frame.texts.iter().any(|(text, _)| text.contains("Bodenstadt")), "{:?}", frame.texts);
        assert!(!frame.shows(&t("s_rt_stationen_unbekannt")));
        assert!(!frame.shows(&t("s_rt_stationen_erst_preise")));
        rig.state.reset();
        assert!(rig.state.stations_only, "Reset keeps the setting");
        rig.state.set_stations_only(false);
        assert_eq!(rig.state.posts().len(), 3);
    }

    /// The switch is kept as a setting of the data folder and is on again when the page is opened anew.
    #[test]
    fn the_switch_for_space_stations_is_remembered() {
        let dir = versekit_core::testdir::Dir::new("routen-stationen");
        let data = dir.path().to_string_lossy().into_owned();
        let vars = [("VERSEKIT_HOME", data.as_str())];
        let paths = Paths::new(versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &vars, "/"));
        let mut state = RoutesState::with_files(&paths);
        assert!(!state.stations_only, "off until switched on");
        state.set_stations_only(true);
        assert!(RoutesState::with_files(&paths).stations_only);
        state.set_stations_only(false);
        assert!(!RoutesState::with_files(&paths).stations_only);
    }

    /// A data folder whose account holds `balance` (entered a moment ago), or none when `balance` is `None`.
    fn folder_with_balance(name: &str, balance: Option<i64>) -> (versekit_core::testdir::Dir, Paths) {
        let dir = versekit_core::testdir::Dir::new(name);
        let data = dir.path().to_string_lossy().into_owned();
        let vars = [("VERSEKIT_HOME", data.as_str())];
        let paths = Paths::new(versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &vars, "/"));
        if let Some(balance) = balance {
            let now = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs() as i64);
            assert!(versekit_core::finance::save_counts(
                &paths,
                &[versekit_core::finance::count(None, balance, now - 60, &[])]
            ));
        }
        (dir, paths)
    }

    /// The field for the money starts with the balance of the account, and "Reset" does not count it as changed.
    #[test]
    fn the_money_starts_with_the_balance_of_the_account() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let (_dir, paths) = folder_with_balance("routen-geld", Some(2_345_678));
        let mut rig = Rig::new();
        rig.state = RoutesState::with_files(&paths);
        assert_eq!(rig.state.money_text, "500000", "until the page is opened");
        rig.settle();
        assert_eq!(rig.state.money_text, "2345678");
        assert_eq!(rig.state.money(), 2_345_678);
        assert!(!rig.state.is_narrowed(), "the balance is the start, not a change of the player");
        rig.state.reset();
        rig.settle();
        assert_eq!(rig.state.money_text, "2345678", "after Reset the page fills it again");
    }

    /// Without a known balance the field keeps its 500,000.
    #[test]
    fn the_money_stays_at_half_a_million_without_a_known_balance() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let (_dir, paths) = folder_with_balance("routen-geld-leer", None);
        let mut rig = Rig::new();
        rig.state = RoutesState::with_files(&paths);
        rig.settle();
        assert_eq!(rig.state.money_text, "500000");
        assert!(!rig.state.is_narrowed());
    }

    /// What the player typed in the field for the money is never overwritten by the balance, not even when the page
    /// is opened anew.
    #[test]
    fn the_money_the_player_typed_is_not_overwritten() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let (_dir, paths) = folder_with_balance("routen-geld-eigen", Some(2_345_678));
        let mut rig = Rig::new();
        rig.state = RoutesState::with_files(&paths);
        rig.state.money_text.clear();
        rig.state.money_touched = false;
        rig.state.shown_pass = Some(u64::MAX / 2);
        // The page is not opened anew here, so it leaves the empty field alone and shows its hint.
        let frame = rig.settle();
        let hint = frame.texts.iter().find(|(text, _)| *text == t("s_pl_geld")).map(|(_, rect)| *rect);
        let hint = hint.expect("the hint of the field");
        let click = |pressed| egui::Event::PointerButton {
            pos: hint.center(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        rig.run(vec![egui::Event::PointerMoved(hint.center()), click(true)], true);
        rig.run(vec![click(false)], true);
        rig.type_text("7");
        assert_eq!(rig.state.money_text, "7", "the player's own input");
        rig.state.shown_pass = None;
        rig.settle();
        assert_eq!(rig.state.money_text, "7", "opened anew: the own input stays");
    }

    /// The old prices carry a warning in the line of the age; fresh ones do not.
    #[test]
    fn old_prices_say_so_and_fresh_ones_do_not() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let mut rig = rig_with_names(false, ["Alpha", "Beta", "Gamma"]);
        let now = trade::now();
        for (fetched, old) in [(now - 3_600.0, false), (now - 31.0 * 86_400.0, true)] {
            rig.state.book.starts.set("A", routes::Start { fetched, trips: vec![trip("Wasser", "B", "Beta", 40.0)] });
            let frame = rig.settle();
            let warned = frame.texts.iter().any(|(text, _)| text.starts_with("Veraltet: Stand"));
            let plain = frame.texts.iter().any(|(text, _)| text.starts_with("Stand: "));
            assert_eq!((warned, plain), (old, !old), "{:?}", frame.texts);
        }
    }

    /// The field for a destination shows only once a start is chosen, and the button that swaps both is
    /// greyed out until a destination is there.
    #[test]
    fn the_destination_field_comes_with_the_start() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let label = t("s_rt_ziel");
        let mut rig = Rig::new();
        assert!(!rig.settle().shows(&label), "no start, no field for a destination");
        let mut rig = rig_with_places(false);
        assert!(rig.settle().shows(&label));
    }

    /// With a destination the list holds the direct trips there and no others; a chain appears only when a
    /// way over a stop exists.
    #[test]
    fn a_destination_lists_the_direct_trips_and_a_chain_only_with_a_stop_in_between() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let (direct, chains) = (t("s_rt_direkt"), tf("s_rt_ziel_ketten", &[("0", Arg::from("Beta"))]));
        let mut rig = rig_with_places(false);
        rig.state.set_dest("B", "Beta");
        let frame = rig.settle();
        assert!(frame.shows(&direct), "{:?}", frame.texts);
        assert!(frame.shows("Wasser"), "{:?}", frame.texts);
        assert!(!frame.shows(&chains), "one trip is no chain: {:?}", frame.texts);
        // The other trips of the start are not listed under a destination.
        let mut rig = rig_with_places(true);
        rig.state.set_dest("B", "Beta");
        let key = rig.state.key().expect("start chosen");
        let found = routes::chain_to(
            &mut rig.state.book,
            "A",
            "B",
            120,
            500_000.0,
            ChainOptions { short: false, most: CHAINS_SHOWN, stops: 2, round_trip: false },
            &mut |_, _| false,
        );
        assert_eq!(found.len(), 1);
        rig.state.chains = Some((key, found));
        let frame = rig.settle();
        assert!(frame.shows(&chains), "{:?}", frame.texts);
        assert!(frame.shows("Wasser"), "{:?}", frame.texts);
        // The trip to C appears only as the first leg of the way over C, not as a card of its own.
        assert_eq!(frame.texts.iter().filter(|(text, _)| text == "Erz").count(), 1, "{:?}", frame.texts);
        assert_eq!(frame.texts.iter().filter(|(text, _)| text.starts_with("Gewinn ")).count(), 2, "{:?}", frame.texts);
    }

    /// Nothing pays direct and no chain exists: one line says so, not an empty list.
    #[test]
    fn a_destination_without_trips_says_so() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let mut rig = rig_with_places(false);
        rig.state.set_dest("C", "Gamma");
        let key = rig.state.key().expect("start chosen");
        rig.state.chains = Some((key, Vec::new()));
        let frame = rig.settle();
        assert!(frame.shows(&t("s_rt_ziel_nichts")), "{:?}", frame.texts);
        assert!(frame.shows(&tf("s_rt_ziel_nichts_direkt", &[("0", Arg::from("Gamma"))])), "{:?}", frame.texts);
    }

    /// Start and destination are never the same place, swap places on request, and an emptied field drops the
    /// destination.
    #[test]
    fn start_and_destination_are_never_the_same_place_and_swap() {
        let mut rig = rig_with_places(true);
        rig.state.set_dest("A", "Alpha");
        assert_eq!(rig.state.ends(), (Some("A"), None), "the start cannot be the destination");
        rig.state.set_dest("B", "Beta");
        assert_eq!(rig.state.ends(), (Some("A"), Some("B")));
        let ctx = rig.ctx.clone();
        rig.state.swap_ends(&ctx);
        assert_eq!(rig.state.ends(), (Some("B"), Some("A")));
        rig.state.choose_start(&ctx, "A", "Alpha");
        assert_eq!(rig.state.ends(), (Some("A"), None), "the new start was the destination");
        rig.state.set_dest("B", "Beta");
        rig.state.dest_text.clear();
        rig.settle();
        assert_eq!(rig.state.ends(), (Some("A"), None), "an emptied field takes the destination away");
    }

    /// The chains of a way to a destination do not mix with those of the plain start: the key tells them apart.
    #[test]
    fn the_destination_is_part_of_what_a_chain_calculation_is_for() {
        let mut rig = rig_with_places(true);
        let plain = rig.state.key().expect("start chosen");
        rig.state.set_dest("B", "Beta");
        assert_ne!(rig.state.key().expect("start chosen"), plain);
        rig.state.set_round(true);
        assert!(!rig.state.key().expect("start chosen").round, "a way to a destination has no round trip");
    }

    /// The field takes the keyboard focus when the page opens, once: not again while the page stays open,
    /// but again when the page is opened anew.
    #[test]
    fn the_field_for_the_start_takes_the_focus_once_when_the_page_opens() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let mut rig = Rig::new();
        rig.settle();
        rig.type_text("Lor");
        assert_eq!(rig.state.place_text, "Lor", "typing lands in the field right away");
        // The player goes elsewhere in the page: the page does not pull the focus back.
        rig.ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        rig.settle();
        rig.type_text("x");
        assert_eq!(rig.state.place_text, "Lor", "the focus stays where the player put it");
        // Another page for a while, then the page again.
        for _ in 0..3 {
            rig.run(Vec::new(), false);
        }
        rig.settle();
        rig.type_text("y");
        assert_eq!(rig.state.place_text, "Lory", "opened anew: the field has the focus again");
    }
}
