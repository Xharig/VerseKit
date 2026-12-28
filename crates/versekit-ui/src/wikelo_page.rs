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

//! The page "Wikelo": the offers of the trader Wikelo as the game data state them ([`versekit_gamedata::wikelo`]), in
//! three tabs.
//!
//! - Offers: a list with a search and filters (kind, what the own stock meets) and the offer chosen beside it (below it
//!   in a narrow window): what it gives, what it asks for with the stock of each line, the reputation and rank.
//! - New in the patch: what the last two stands of the game data differ in ([`versekit_gamedata::wikelo_stock::News`]).
//! - My need: the offers the player wants to meet with how often, and the sum of what they ask for against the stock.
//!
//! The stock is read from the stock files; a thing no entry names reads "not recorded in stock", never zero.

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use egui::{RichText, Ui};
use versekit_core::formats;
use versekit_core::language::{self, Arg, Lang, t, tf};
use versekit_core::paths::Paths;
use versekit_core::theme::Scheme;
use versekit_gamedata::wikelo::{self, Demand, Offer, RewardSet, Text, Thing};
use versekit_gamedata::wikelo_stock::{self, Doable, Have, Need, News, Stock};

use crate::color;
use crate::layout::GAP;
use crate::scrolling;
use crate::widgets::{self, ButtonKind};

/// How often the files are looked at for a change, in seconds.
const LOOK_SECONDS: f64 = 5.0;
/// From this width on the list and the offer stand side by side, below it one under the other.
const SIDE_BY_SIDE: f32 = 760.0;
/// The most the offer shown takes in width: wider, the card would be mostly empty.
const DETAIL_WIDTH: f32 = 640.0;
/// The most the list of the offers takes in height before it scrolls.
const LIST_HEIGHT: f32 = 460.0;
/// The kinds of the offers in the order of the filter, each with its text key.
const KIND_TEXTS: [(&str, &str); 6] = [
    ("schiff", "s_wik_art_schiff"),
    ("ruestung", "s_wik_art_ruestung"),
    ("waffe", "s_wik_art_waffe"),
    ("tausch", "s_wik_art_tausch"),
    ("gegenstand", "s_wik_art_gegenstand"),
    ("bauplan", "s_wik_art_bauplan"),
];

/// What the page asks of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Where to find a thing an offer asks for: the window opens the page that tells.
    Where {
        thing: Thing,
        /// Asked by volume (SCU): a raw material or trade good, found by mining or trading.
        goods: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Offers,
    News,
    Need,
}

const TABS: [(Tab, &str); 3] =
    [(Tab::Offers, "s_wik_tab_angebote"), (Tab::News, "s_wik_tab_neu"), (Tab::Need, "s_wik_tab_bedarf")];

/// Where the comparison with the stand before stands.
enum NewsState {
    /// Not asked for yet: made when the tab is opened.
    Idle,
    /// Made beside the window.
    Making(Receiver<Option<News>>),
    Done(Option<News>),
}

/// What the page keeps.
pub struct WikeloState {
    /// The data folder; `None` for the preview and the tests, which read and write nothing.
    paths: Option<Paths>,
    offers: Vec<Offer>,
    stock: Stock,
    need: Need,
    news: NewsState,
    tab: Tab,
    text: String,
    /// The drop-down filters: the kind (0: all) and what the stock meets (0: all, 1: doable, 2: doable or close).
    filters: [usize; 2],
    /// The key of the offer shown.
    chosen: Option<String>,
    looked: f64,
    stamp: Option<Vec<(u64, u128)>>,
    /// The version of the game data the offers were read from.
    version: String,
    /// A thing the player asked in the tab of the need where to find: handed to the window with the next frame.
    pending_find: Option<(Thing, bool)>,
    /// The catalog build the button of the empty page started: its end, with whether the catalog came out.
    catalog: Option<Receiver<bool>>,
    /// What builds the catalog.
    build: crate::detection_page::BuildCatalog,
    /// How the last build the button started ended.
    built: Built,
}

/// How the last catalog build of the empty page ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Built {
    /// None was started.
    Not,
    /// No catalog came out.
    Failed,
    /// A catalog came out, but with no offers of Wikelo.
    Empty,
}

/// The catalog built now, asking the network as the program does.
fn build_real(paths: &Paths) -> Option<versekit_core::catalog_cache::CatalogCache> {
    versekit_gamedata::list::rebuild_now(paths).run()
}

fn stamp_of(paths: &Paths) -> Vec<(u64, u128)> {
    [wikelo::CACHE_FILE, versekit_core::stock::RAW_FILE, versekit_core::stock::TRADE_FILE]
        .iter()
        .map(|file| {
            std::fs::metadata(paths.app_file(file)).ok().map_or((0, 0), |meta| {
                let at = meta.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok());
                (meta.len(), at.map_or(0, |d| d.as_nanos()))
            })
        })
        .collect()
}

impl WikeloState {
    /// The page of the data folder; the offers come with the first frame.
    pub fn with_files(paths: &Paths) -> WikeloState {
        let mut state = WikeloState::of(Vec::new(), Stock::default(), Need::load(paths));
        state.paths = Some(Paths::new(paths.host.clone()));
        state
    }

    /// The page over `offers`, reading and writing nothing.
    pub fn of(offers: Vec<Offer>, stock: Stock, need: Need) -> WikeloState {
        WikeloState {
            paths: None,
            offers,
            stock,
            need,
            news: NewsState::Done(None),
            tab: Tab::Offers,
            text: String::new(),
            filters: [0; 2],
            chosen: None,
            looked: f64::NEG_INFINITY,
            stamp: None,
            version: String::new(),
            pending_find: None,
            catalog: None,
            build: build_real,
            built: Built::Not,
        }
    }

    /// Builds the catalog with `build` instead of the real one (for the checks).
    pub fn with_build(mut self, build: crate::detection_page::BuildCatalog) -> WikeloState {
        self.build = build;
        self
    }

    /// Builds the catalog in a thread of its own; its end is moved on by [`WikeloState::poll_catalog`].
    fn start_catalog(&mut self) {
        let Some(paths) = &self.paths else { return };
        let (sender, receiver) = channel();
        let (copy, build) = (paths.working_copy(), self.build);
        versekit_core::language::spawn_with_language(move || {
            let _ = sender.send(build(&copy).is_some());
        });
        self.catalog = Some(receiver);
        self.built = Built::Not;
    }

    /// Whether a catalog is being built now: by the button of the page or by the program in the background.
    fn building(&self) -> bool {
        self.catalog.is_some() || versekit_core::build_progress::snapshot().is_some_and(|seen| !seen.waiting)
    }

    /// Moves the build the button started on; reads the offers anew when it ended.
    fn poll_catalog(&mut self, ui: &Ui) {
        let Some(receiver) = &self.catalog else { return };
        let came = match receiver.try_recv() {
            Ok(came) => came,
            Err(TryRecvError::Empty) => {
                ui.ctx().request_repaint_after(Duration::from_millis(200));
                return;
            }
            Err(TryRecvError::Disconnected) => false,
        };
        self.catalog = None;
        self.looked = f64::NEG_INFINITY;
        self.stamp = None;
        self.refresh(ui.input(|i| i.time));
        self.built = if !came {
            Built::Failed
        } else if self.offers.is_empty() {
            Built::Empty
        } else {
            Built::Not
        };
    }

    /// The preview: made-up offers and a made-up stock.
    pub fn sample() -> WikeloState {
        let (offers, stock) = sample_data();
        let mut need = Need::default();
        need.set("sample-ship", 1);
        let mut state = WikeloState::of(offers, stock, need);
        state.news = NewsState::Done(Some(sample_news()));
        state.chosen = Some("sample-ship".to_string());
        state.version = "5.0.0-live.1".to_string();
        state
    }

    /// Opens the tab `index` (0: offers, 1: news, 2: need) and, for the offers, the offer with the key `chosen`.
    pub(crate) fn open_tab(&mut self, index: usize, chosen: Option<&str>) {
        self.tab = TABS.get(index).map_or(Tab::Offers, |(tab, _)| *tab);
        self.chosen = chosen.map(str::to_string);
    }

    /// The offers the page knows.
    pub fn offers(&self) -> &[Offer] {
        &self.offers
    }

    /// Reads the files anew when one of them was written since the last look; looks at most once in [`LOOK_SECONDS`].
    pub fn refresh(&mut self, now: f64) {
        if now - self.looked < LOOK_SECONDS {
            return;
        }
        self.looked = now;
        let Some(paths) = &self.paths else { return };
        let stamp = stamp_of(paths);
        if self.stamp.as_ref() == Some(&stamp) {
            return;
        }
        self.offers = wikelo::load(paths);
        self.stock = Stock::load(paths);
        self.version = versekit_core::jsonio::read_json(&paths.app_file(wikelo::CACHE_FILE))
            .ok()
            .and_then(|root| root.get("version").and_then(|v| v.as_str().map(str::to_string)))
            .unwrap_or_default();
        if !self.offers.is_empty() {
            self.need.keep_only(&self.offers);
        }
        // The offers may have changed with a patch: the comparison is made again when it is asked for.
        if self.stamp.as_ref().is_some_and(|before| before.first() != stamp.first()) {
            self.news = NewsState::Idle;
        }
        self.stamp = Some(stamp);
    }

    fn save_need(&self) {
        if let Some(paths) = &self.paths {
            self.need.save(paths);
        }
    }

    /// Whether any filter narrows the list.
    pub fn is_narrowed(&self) -> bool {
        !self.text.trim().is_empty() || self.filters != [0; 2]
    }

    /// Every filter back to all.
    pub fn reset(&mut self) {
        self.text.clear();
        self.filters = [0; 2];
    }

    /// Shows the offer with `key` in the tab of the offers.
    fn open_offer(&mut self, key: &str) {
        self.tab = Tab::Offers;
        self.chosen = Some(key.to_string());
        self.reset();
    }

    /// The places of the offers that pass the search and the filters.
    fn passing(&self) -> Vec<usize> {
        let words = fold(&self.text);
        let kind = self.filters[0].checked_sub(1).and_then(|at| KIND_TEXTS.get(at)).map(|(kind, _)| *kind);
        self.offers
            .iter()
            .enumerate()
            .filter(|(_, offer)| {
                kind.is_none_or(|kind| offer.kind == kind || (kind == "bauplan" && !offer.blueprints.is_empty()))
            })
            .filter(|(_, offer)| match self.filters[1] {
                1 => wikelo_stock::doable(&self.stock, offer) == Doable::Yes,
                2 => matches!(wikelo_stock::doable(&self.stock, offer), Doable::Yes | Doable::Close),
                _ => true,
            })
            .filter(|(_, offer)| words.trim().is_empty() || fold(&search_text(offer)).contains(words.trim()))
            .map(|(at, _)| at)
            .collect()
    }
}

/// A text as the search compares it: lower case.
fn fold(text: &str) -> String {
    text.to_lowercase()
}

/// What the search looks in: the titles, the rewards and what the offer asks for, in both languages.
fn search_text(offer: &Offer) -> String {
    let mut parts: Vec<&str> = vec![&offer.title.en, &offer.title.de];
    for set in &offer.rewards {
        for reward in &set.items {
            parts.extend([reward.thing.name.en.as_str(), reward.thing.name.de.as_str()]);
        }
    }
    for demand in &offer.demands {
        parts.extend([demand.thing.name.en.as_str(), demand.thing.name.de.as_str()]);
    }
    for text in offer.blueprints.iter().filter_map(|blueprint| blueprint.name.as_ref()) {
        parts.extend([text.en.as_str(), text.de.as_str()]);
    }
    parts.join(" ")
}

/// A text in the language of the window.
fn name(text: &Text) -> &str {
    let (own, other) = match language::current() {
        Lang::De => (&text.de, &text.en),
        Lang::En => (&text.en, &text.de),
    };
    if own.is_empty() { other } else { own }
}

fn count(value: i64) -> String {
    formats::count(language::current(), value)
}

/// A quantity as the page shows it, written as the stock page writes it.
fn amount_text(value: f64) -> String {
    formats::amount(language::current(), value, "")
}

/// What an offer asks for in one line: `15× Wikelo Favor`, or `24 SCU Quantanium`.
fn demand_text(demand: &Demand) -> String {
    match (demand.amount, demand.scu) {
        (Some(amount), _) => format!("{}× {}", count(amount), name(&demand.thing.name)),
        (None, Some((least, most))) => {
            let scu = if least == most { count(least) } else { format!("{} – {}", count(least), count(most)) };
            format!("{} {}", tf("s_wik_scu", &[("n", Arg::Text(scu))]), name(&demand.thing.name))
        }
        (None, None) => name(&demand.thing.name).to_string(),
    }
}

/// The text of a kind of offer.
fn kind_text(kind: &str) -> String {
    KIND_TEXTS.iter().find(|(known, _)| *known == kind).map_or_else(String::new, |(_, key)| t(key))
}

/// The description of an offer without what VerseKit adds below a line of dashes in the game text.
fn clean_description(text: &str) -> String {
    let cut = ["\n---", "<EM"].iter().filter_map(|mark| text.find(mark)).min().unwrap_or(text.len());
    text[..cut].trim().replace("\\n", "\n")
}

fn sub(scheme: &Scheme, text: impl Into<String>) -> RichText {
    RichText::new(text.into()).small().color(color(scheme.sub))
}

// ------------------------------------------------------------------ the stock of a line

/// The stock of one line: the symbol, the words, and whether it is met.
fn have_words(have: Have, unit: bool) -> String {
    match have {
        Have::Enough(amount) => tf("s_wik_im_lager", &[("n", Arg::Text(amount_with_unit(amount, unit)))]),
        Have::Short { missing, .. } => tf("s_wik_fehlen", &[("n", Arg::Text(amount_with_unit(missing, unit)))]),
        Have::Unrecorded => t("s_wik_nicht_erfasst"),
    }
}

fn amount_with_unit(value: f64, scu: bool) -> String {
    if scu { tf("s_wik_scu", &[("n", Arg::Text(amount_text(value)))]) } else { amount_text(value) }
}

/// The symbol of the stock of a line: met, short, or not recorded.
fn have_icon(ui: &mut Ui, scheme: &Scheme, have: Have) {
    let (icon, tint) = match have {
        Have::Enough(_) => ("circle-check", scheme.good),
        Have::Short { .. } => ("circle-x", scheme.red_text()),
        Have::Unrecorded => ("info", scheme.sub),
    };
    if let Some(image) = crate::icons::image(icon, tint, 16.0) {
        ui.add(image);
    }
}

fn doable_text(doable: Doable) -> Option<String> {
    match doable {
        Doable::Yes => Some(t("s_wik_machbar")),
        Doable::Close => Some(t("s_wik_fehlt_wenig")),
        Doable::No | Doable::Unknown => None,
    }
}

// ------------------------------------------------------------------ the tab of the offers

/// Runs `left` and `right` side by side where the page is wide, one under the other where it is not; the line is as
/// high as the higher one.
fn panes(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    let whole = ui.available_width();
    if whole < SIDE_BY_SIDE {
        left(ui);
        ui.add_space(GAP);
        right(ui);
        return;
    }
    let left_width = (whole * 0.38).clamp(260.0, 400.0);
    let origin = ui.cursor().min;
    let right_width = (whole - left_width - GAP).min(DETAIL_WIDTH);
    let height = pane(ui, origin, left_width, left).max(pane(
        ui,
        egui::pos2(origin.x + left_width + GAP, origin.y),
        right_width,
        right,
    ));
    ui.allocate_space(egui::vec2(whole, height));
}

/// Runs `add` in a column of `width` points at `origin`, clipped to it; the height it took.
fn pane(ui: &mut Ui, origin: egui::Pos2, width: f32, add: impl FnOnce(&mut Ui)) -> f32 {
    let place = egui::Rect::from_min_size(origin, egui::vec2(width, 10_000.0));
    let mut cell =
        ui.new_child(egui::UiBuilder::new().max_rect(place).layout(egui::Layout::top_down(egui::Align::Min)));
    cell.set_clip_rect(ui.clip_rect().intersect(place));
    add(&mut cell);
    cell.min_rect().height()
}

fn titled_card(ui: &mut Ui, scheme: &Scheme, title: &str, add: impl FnOnce(&mut Ui)) {
    widgets::card(ui, scheme, |ui| {
        ui.set_min_width(ui.available_width());
        widgets::card_title(ui, scheme, title);
        ui.add_space(4.0);
        add(ui);
    });
}

fn filters(ui: &mut Ui, scheme: &Scheme, state: &mut WikeloState) {
    let width = ui.available_width();
    widgets::search_field(ui, &mut state.text, &t("s_wik_suche"), scheme, width);
    ui.add_space(4.0);
    let kinds: Vec<String> =
        std::iter::once(t("s_wik_alle_arten")).chain(KIND_TEXTS.iter().map(|(_, key)| t(key))).collect();
    let meets = [t("s_wik_alle_angebote"), t("s_wik_nur_machbar"), t("s_wik_machbar_oder_wenig")];
    let (kinds, meets): (Vec<&str>, Vec<&str>) =
        (kinds.iter().map(String::as_str).collect(), meets.iter().map(String::as_str).collect());
    widgets::filter_bar(ui, "wikelo", &[&kinds, &meets], &mut state.filters);
}

/// The list of the offers that pass; a click chooses one.
fn offer_list(ui: &mut Ui, scheme: &Scheme, state: &mut WikeloState, places: &[usize]) {
    ui.label(sub(
        scheme,
        tf(
            "s_wik_zahl",
            &[("shown", Arg::Text(count(places.len() as i64))), ("total", Arg::Text(count(state.offers.len() as i64)))],
        ),
    ));
    ui.add_space(4.0);
    if places.is_empty() {
        widgets::hint(ui, scheme, &t("s_wik_keine_treffer"));
        return;
    }
    let mut clicked = None;
    widgets::list_frame(ui, scheme, |ui| {
        ui.set_min_width(ui.available_width());
        let scroll = egui::ScrollArea::vertical().id_salt("wikelo_list");
        let scroll = scroll.max_height(LIST_HEIGHT).min_scrolled_height(LIST_HEIGHT).auto_shrink([false, true]);
        widgets::scroll_area(ui, scheme, scroll, |ui| {
            for &at in places {
                let Some(offer) = state.offers.get(at) else { continue };
                let on = state.chosen.as_deref() == Some(offer.key.as_str());
                let mut line = name(&offer.title).to_string();
                if let Some(word) = doable_text(wikelo_stock::doable(&state.stock, offer)) {
                    line = format!("{line}  ·  {word}");
                }
                if widgets::list_row(ui, scheme, on, &line).clicked() {
                    clicked = Some(offer.key.clone());
                }
            }
        });
    });
    if clicked.is_some() {
        state.chosen = clicked;
    }
}

/// What the player did in the offer shown.
#[derive(Default)]
struct DetailOut {
    want: Option<i64>,
    find: Option<(Thing, bool)>,
}

/// The rewards of an offer: the one set that is given, or the sets the game picks one of by weight.
fn rewards(ui: &mut Ui, scheme: &Scheme, offer: &Offer) {
    let line = |ui: &mut Ui, set: &RewardSet| {
        for reward in &set.items {
            let amount = if reward.amount > 1 { format!("{}× ", count(reward.amount)) } else { String::new() };
            let shown = RichText::new(format!("{amount}{}", name(&reward.thing.name)));
            crate::links::name_link_text(
                ui,
                &[crate::links::Kind::Ore, crate::links::Kind::Item],
                &reward.thing.name.en,
                shown,
                None,
            );
        }
    };
    match offer.rewards.as_slice() {
        [] => {}
        [only] => line(ui, only),
        sets => {
            ui.label(RichText::new(t("s_wik_eine_von")).color(color(scheme.sub)));
            let total: f64 = sets.iter().map(|set| set.weight.unwrap_or(1.0)).sum();
            for set in sets {
                let share = if total > 0.0 { set.weight.unwrap_or(1.0) / total * 100.0 } else { 0.0 };
                let share = if share >= 10.0 {
                    format!("{share:.0}")
                } else if share >= 1.0 {
                    format!("{share:.1}")
                } else {
                    format!("{share:.3}")
                };
                let names: Vec<&str> = set.items.iter().map(|reward| name(&reward.thing.name)).collect();
                ui.add(
                    egui::Label::new(format!(
                        "{} %  ·  {}",
                        share.replace('.', &formats::decimal_mark(language::current()).to_string()),
                        names.join(", ")
                    ))
                    .wrap(),
                );
            }
        }
    }
    for blueprint in &offer.blueprints {
        let known = blueprint.name.as_ref().map_or_else(|| blueprint_name(blueprint), |text| text.en.clone());
        let shown = tf("s_wik_bauplan", &[("name", Arg::Text(blueprint_name(blueprint)))]);
        crate::links::name_link_text(ui, &[crate::links::Kind::Blueprint], &known, RichText::new(shown), None);
    }
}

/// What a blueprint is called: the name of the item it makes; the cleaned record name where the game texts have none.
fn blueprint_name(blueprint: &wikelo::Blueprint) -> String {
    match &blueprint.name {
        Some(text) => name(text).to_string(),
        None => {
            let class = blueprint.class.as_str();
            let made =
                class.get(..9).filter(|head| head.eq_ignore_ascii_case("bp_craft_")).map_or(class, |_| &class[9..]);
            made.replace('_', " ")
        }
    }
}

/// The offer shown: what it gives, what it asks for with the stock, the reputation and rank, and the buttons.
fn detail(ui: &mut Ui, scheme: &Scheme, offer: &Offer, stock: &Stock, wanted: i64) -> DetailOut {
    let mut out = DetailOut::default();
    widgets::list_frame(ui, scheme, |ui| {
        ui.set_min_width(ui.available_width());
        widgets::card_title(ui, scheme, name(&offer.title));
        let once = t(if offer.once { "s_wik_einmalig" } else { "s_wik_mehrfach" });
        ui.label(sub(scheme, format!("{}  ·  {once}", kind_text(&offer.kind))));
        let description = clean_description(name(&offer.description));
        if !description.is_empty() {
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(description).color(color(scheme.sub))).wrap());
        }
        ui.add_space(GAP);
        ui.label(RichText::new(t("s_wik_du_bekommst")).strong());
        rewards(ui, scheme, offer);
        let mut facts = Vec::new();
        if let Some(reputation) = offer.reputation {
            facts.push(tf("s_wik_ruf", &[("n", Arg::Text(count(reputation)))]));
        }
        if let Some(from) = &offer.rank_from {
            let rank = tf("s_wik_rang_ab", &[("rank", Arg::Text(name(&from.name).to_string()))]);
            facts.push(match &offer.rank_to {
                Some(to) => tf(
                    "s_wik_rang_ab_bis",
                    &[
                        ("rank", Arg::Text(name(&from.name).to_string())),
                        ("max", Arg::Text(name(&to.name).to_string())),
                    ],
                ),
                None => rank,
            });
        }
        if !facts.is_empty() {
            ui.add_space(4.0);
            ui.label(sub(scheme, facts.join("  ·  ")));
        }
        ui.add_space(GAP);
        ui.label(RichText::new(t("s_wik_du_gibst_ab")).strong());
        for demand in &offer.demands {
            let have = wikelo_stock::have(stock, demand, 1);
            ui.horizontal_wrapped(|row| {
                have_icon(row, scheme, have);
                crate::links::name_link_text(
                    row,
                    &[crate::links::Kind::Ore, crate::links::Kind::Item],
                    &demand.thing.name.en,
                    RichText::new(demand_text(demand)),
                    None,
                );
                row.label(sub(scheme, format!("({})", have_words(have, demand.amount.is_none()))));
                let meaning = tf("s_wik_wo_finde_ich", &[("name", Arg::Text(name(&demand.thing.name).to_string()))]);
                if widgets::icon_button(row, scheme, "map-pin", &meaning).clicked() {
                    out.find = Some((demand.thing.clone(), demand.scu.is_some()));
                }
            });
        }
        ui.add_space(4.0);
        let verdict = match wikelo_stock::doable(stock, offer) {
            Doable::Yes => "s_wik_urteil_ja",
            Doable::Close => "s_wik_urteil_wenig",
            Doable::No => "s_wik_urteil_nein",
            Doable::Unknown => "s_wik_urteil_unklar",
        };
        widgets::hint_label(ui, scheme, &t(verdict));
        ui.add_space(GAP);
        ui.horizontal_wrapped(|row| {
            let add = t("s_wik_zum_bedarf");
            if row.add(widgets::Button::new(&add, ButtonKind::Strong, scheme).icon("plus")).clicked() {
                out.want = Some(wanted + 1);
            }
            if wanted > 0 {
                row.label(sub(scheme, tf("s_wik_im_bedarf", &[("n", Arg::Int(wanted))])));
                let take = t("s_wik_aus_bedarf");
                if row.add(widgets::Button::new(&take, ButtonKind::Normal, scheme).icon("x")).clicked() {
                    out.want = Some(0);
                }
            }
        });
    });
    out
}

fn offers_tab(ui: &mut Ui, scheme: &Scheme, state: &mut WikeloState) -> Option<Action> {
    scrolling::pinned_head(
        ui,
        scheme,
        "wikelo-angebote",
        scheme.bg,
        state,
        |head, state| titled_card(head, scheme, &t("s_wik_filter"), |ui| filters(ui, scheme, state)),
        |body, state, ()| offer_panes(body, scheme, state),
    )
}

/// The list of the offers and the offer chosen, below the filters.
fn offer_panes(ui: &mut Ui, scheme: &Scheme, state: &mut WikeloState) -> Option<Action> {
    ui.add_space(GAP);
    let places = state.passing();
    let shown = state.chosen.as_ref().and_then(|key| state.offers.iter().find(|offer| &offer.key == key)).cloned();
    let wanted = shown.as_ref().map_or(0, |offer| state.need.times(&offer.key));
    let stock = state.stock.clone();
    let mut out = DetailOut::default();
    panes(
        ui,
        |ui| offer_list(ui, scheme, state, &places),
        |ui| match &shown {
            Some(offer) => out = detail(ui, scheme, offer, &stock, wanted),
            None => {
                widgets::card(ui, scheme, |ui| {
                    ui.set_min_width(ui.available_width());
                    widgets::empty_state(ui, scheme, "handshake", &t("s_wik_waehle"));
                });
            }
        },
    );
    if let (Some(times), Some(offer)) = (out.want, &shown) {
        state.need.set(&offer.key, times);
        state.save_need();
    }
    out.find.map(|(thing, goods)| Action::Where { thing, goods })
}

// ------------------------------------------------------------------ the tab of the news

/// What a changed field of an offer is called.
fn change_label(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("abgaben[")
        && let Some((index, field)) = rest.split_once("].")
        && let Ok(index) = index.parse::<usize>()
    {
        let what = match field {
            "menge" => t("s_wik_aend_menge"),
            "scu_von" | "scu_bis" => t("s_wik_aend_scu"),
            _ => t("s_wik_aend_abgabe_sonst"),
        };
        return tf("s_wik_aend_abgabe", &[("n", Arg::Int(index as i64 + 1)), ("was", Arg::Text(what))]);
    }
    match path.split(['.', '[']).next().unwrap_or_default() {
        "ruf" => t("s_wik_aend_ruf"),
        "rang_ab" | "rang_bis" => t("s_wik_aend_rang"),
        "einmalig" => t("s_wik_aend_einmalig"),
        "belohnung" | "bauplaene" => t("s_wik_aend_belohnung"),
        "titel" | "titel_de" => t("s_wik_aend_titel"),
        "text" | "text_de" => t("s_wik_aend_text"),
        "art" => t("s_wik_aend_art"),
        _ => t("s_wik_aend_sonst"),
    }
}

/// The line of one changed field: `None` for what is no business of the player (the internal names, and the text
/// of the language the window does not show), the values shortened and in words where they are raw.
fn change_line(change: &wikelo_stock::Change) -> Option<String> {
    let root = change.path.split(['.', '[']).next().unwrap_or_default();
    let german = language::current() == Lang::De;
    match root {
        "intern" | "gruppe" | "key" => return None,
        "titel" | "text" if german => return None,
        "titel_de" | "text_de" if !german => return None,
        _ => {}
    }
    let label = change_label(&change.path);
    let without = || t("s_wik_neu_ohne");
    let word = |value: &Option<String>| -> String {
        let Some(value) = value else { return without() };
        match root {
            "einmalig" => t(if value == "true" { "s_wik_einmalig" } else { "s_wik_mehrfach" }),
            "art" => kind_text(value),
            "titel" | "titel_de" | "text" | "text_de" => {
                let clean = clean_description(value);
                if clean.chars().count() > 80 {
                    format!("{}…", clean.chars().take(80).collect::<String>())
                } else {
                    clean
                }
            }
            _ => value.clone(),
        }
    };
    if matches!(root, "belohnung" | "bauplaene") {
        return Some(label);
    }
    Some(format!("{label}: {} → {}", word(&change.old), word(&change.new)))
}

fn news_tab(ui: &mut Ui, scheme: &Scheme, state: &mut WikeloState) {
    if matches!(state.news, NewsState::Idle) {
        match &state.paths {
            Some(paths) => {
                let (send, receive) = channel();
                let paths = Paths::new(paths.host.clone());
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let _ = send.send(wikelo_stock::latest(&paths));
                    ctx.request_repaint();
                });
                state.news = NewsState::Making(receive);
            }
            None => state.news = NewsState::Done(None),
        }
    }
    if let NewsState::Making(receive) = &state.news {
        match receive.try_recv() {
            Ok(news) => state.news = NewsState::Done(news),
            Err(TryRecvError::Disconnected) => state.news = NewsState::Done(None),
            Err(TryRecvError::Empty) => {
                widgets::loading(ui, scheme, &t("s_wik_neu_laedt"));
                ui.ctx().request_repaint_after(Duration::from_millis(200));
                return;
            }
        }
    }
    let NewsState::Done(news) = &state.news else { return };
    let Some(news) = news.clone() else {
        widgets::empty_state(ui, scheme, "clock", &t("s_wik_neu_leer"));
        widgets::hint(ui, scheme, &t("s_wik_neu_leer_h"));
        return;
    };
    ui.label(sub(
        scheme,
        tf("s_wik_neu_stand", &[("from", Arg::Text(news.from.clone())), ("to", Arg::Text(news.to.clone()))]),
    ));
    ui.add_space(4.0);
    if news.is_empty() {
        widgets::hint(ui, scheme, &t("s_wik_neu_nichts"));
        return;
    }
    let title_of = |key: &str, state: &WikeloState| {
        state.offers.iter().find(|offer| offer.key == key).map(|offer| name(&offer.title).to_string())
    };
    let mut open = None;
    if !news.new.is_empty() {
        titled_card(ui, scheme, &t("s_wik_neu_neu"), |ui| {
            for key in &news.new {
                let title = title_of(key, state).unwrap_or_else(|| key.clone());
                ui.horizontal_wrapped(|row| {
                    if offer_link(row, RichText::new(&title), &title) {
                        open = Some(key.clone());
                    }
                    if widgets::icon_button(
                        row,
                        scheme,
                        "search",
                        &tf("s_wik_ansehen", &[("name", Arg::Text(title.clone()))]),
                    )
                    .clicked()
                    {
                        open = Some(key.clone());
                    }
                });
            }
        });
        ui.add_space(GAP);
    }
    if !news.changed.is_empty() {
        titled_card(ui, scheme, &t("s_wik_neu_geaendert"), |ui| {
            for (key, changes) in &news.changed {
                let title = title_of(key, state).unwrap_or_else(|| key.clone());
                ui.horizontal_wrapped(|row| {
                    if offer_link(row, RichText::new(&title).strong(), &title) {
                        open = Some(key.clone());
                    }
                    if widgets::icon_button(
                        row,
                        scheme,
                        "search",
                        &tf("s_wik_ansehen", &[("name", Arg::Text(title.clone()))]),
                    )
                    .clicked()
                    {
                        open = Some(key.clone());
                    }
                });
                for line in changes.iter().filter_map(change_line) {
                    ui.add(egui::Label::new(sub(scheme, line)).wrap());
                }
                ui.add_space(4.0);
            }
        });
        ui.add_space(GAP);
    }
    if !news.gone.is_empty() {
        titled_card(ui, scheme, &t("s_wik_neu_weg"), |ui| {
            for (key, title) in &news.gone {
                ui.label(if title.is_empty() { key.as_str() } else { title.as_str() });
            }
        });
    }
    if let Some(key) = open {
        state.open_offer(&key);
    }
}

/// The title of an offer as a link to the offer; `true` when it was clicked.
fn offer_link(ui: &mut Ui, text: RichText, title: &str) -> bool {
    let hover = tf("s_wik_ansehen", &[("name", Arg::from(title))]);
    ui.add(egui::Link::new(text)).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(hover).clicked()
}

// ------------------------------------------------------------------ the tab of the need

fn need_tab(ui: &mut Ui, scheme: &Scheme, state: &mut WikeloState) {
    let lines: Vec<(String, i64)> =
        state.need.lines.iter().filter(|(key, _)| state.offers.iter().any(|o| &o.key == key)).cloned().collect();
    if lines.is_empty() {
        widgets::empty_state(ui, scheme, "handshake", &t("s_wik_bedarf_leer"));
        widgets::hint(ui, scheme, &t("s_wik_bedarf_leer_h"));
        return;
    }
    let (mut set, mut open) = (None, None);
    titled_card(ui, scheme, &t("s_wik_bedarf_angebote"), |ui| {
        for (key, times) in &lines {
            let Some(offer) = state.offers.iter().find(|offer| &offer.key == key) else { continue };
            let title = name(&offer.title).to_string();
            let named = |key: &str| tf(key, &[("name", Arg::Text(title.clone()))]);
            if offer_link(ui, RichText::new(&title).strong(), &title) {
                open = Some(key.clone());
            }
            ui.horizontal(|row| {
                if widgets::icon_button(row, scheme, "minus", &named("s_wik_weniger")).clicked() {
                    set = Some((key.clone(), times - 1));
                }
                row.label(format!("{}×", count(*times)));
                if widgets::icon_button(row, scheme, "plus", &named("s_wik_mehr")).clicked() {
                    set = Some((key.clone(), times + 1));
                }
                if widgets::icon_button(row, scheme, "search", &named("s_wik_ansehen")).clicked() {
                    open = Some(key.clone());
                }
                if widgets::icon_button(row, scheme, "x", &named("s_wik_entfernen")).clicked() {
                    set = Some((key.clone(), 0));
                }
            });
            ui.add_space(4.0);
        }
    });
    ui.add_space(GAP);
    let totals = wikelo_stock::totals(&state.offers, &state.need, &state.stock);
    titled_card(ui, scheme, &t("s_wik_bedarf_summe"), |ui| {
        for total in &totals {
            let asked = amount_with_unit(total.required, total.scu);
            let shown = RichText::new(format!("{asked} {}", name(&total.thing.name)));
            crate::links::name_link_text(
                ui,
                &[crate::links::Kind::Ore, crate::links::Kind::Item],
                &total.thing.name.en,
                shown,
                None,
            );
            ui.horizontal(|row| {
                have_icon(row, scheme, total.have);
                let meaning = tf("s_wik_wo_finde_ich", &[("name", Arg::Text(name(&total.thing.name).to_string()))]);
                if widgets::icon_button(row, scheme, "map-pin", &meaning).clicked() {
                    open = Some(format!("find:{}", total.thing.class));
                }
                row.label(sub(scheme, format!("({})", have_words(total.have, total.scu))));
            });
            ui.add_space(4.0);
        }
        ui.add_space(4.0);
        widgets::hint_label(ui, scheme, &t("s_wik_bedarf_hinweis"));
    });
    if let Some((key, times)) = set {
        state.need.set(&key, times);
        state.save_need();
    }
    if let Some(key) = open {
        match key.strip_prefix("find:") {
            Some(class) => {
                state.pending_find = totals.iter().find(|t| t.thing.class == class).map(|t| (t.thing.clone(), t.scu))
            }
            None => state.open_offer(&key),
        }
    }
}

// ------------------------------------------------------------------ the page

/// The page without offers: what is missing, the build of the catalog while it runs (with how far it is) and the button
/// that starts it, and what came of the last build the button started.
fn empty_page(ui: &mut Ui, scheme: &Scheme, state: &mut WikeloState) {
    widgets::empty_state(ui, scheme, "handshake", &t("s_wik_leer"));
    widgets::hint(ui, scheme, &t("s_wik_leer_h"));
    ui.add_space(GAP);
    let busy = state.building();
    let mut start = false;
    ui.vertical_centered(|ui| {
        let word = t("s_wik_leer_knopf");
        let reason = busy.then(|| t("s_wik_leer_laeuft"));
        let button =
            widgets::Button::new(&word, ButtonKind::Strong, scheme).icon("rotate-cw").blocked(reason.as_deref());
        let response = ui.add(button);
        start = if busy { response.clicked() } else { response.on_hover_text(t("s_wik_leer_knopf_h")).clicked() };
        if busy {
            ui.horizontal(|row| {
                widgets::spinner(row, scheme, None);
                row.label(t("s_wik_leer_baut"));
            });
            // The build of this process: how far it is.
            if let Some(seen) = versekit_core::build_progress::snapshot().filter(|seen| !seen.waiting) {
                let line = format!("{} · {} %", crate::catalog_progress::step_line(&seen), seen.percent());
                ui.label(RichText::new(line).small().color(color(scheme.sub)));
                ui.ctx().request_repaint_after(Duration::from_millis(500));
            }
        }
        let fault = match state.built {
            Built::Not => None,
            Built::Failed => Some("s_wik_leer_weg"),
            Built::Empty => Some("s_wik_leer_nichts"),
        };
        if let Some(key) = fault.filter(|_| !busy) {
            ui.label(RichText::new(t(key)).color(color(scheme.red_text())));
        }
    });
    if start && !busy {
        state.start_catalog();
    }
}

/// Draws the page "Wikelo".
pub fn show_page(ui: &mut Ui, scheme: &Scheme, state: &mut WikeloState) -> Option<Action> {
    state.refresh(ui.input(|i| i.time));
    widgets::hint(ui, scheme, &t("s_wik_lead"));
    ui.add_space(6.0);
    state.poll_catalog(ui);
    if state.offers.is_empty() {
        empty_page(ui, scheme, state);
        return None;
    }
    let names: Vec<String> = TABS.iter().map(|(_, key)| t(key)).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut at = TABS.iter().position(|(tab, _)| *tab == state.tab).unwrap_or(0);
    if widgets::tab_bar(ui, scheme, &names, &mut at) {
        state.tab = TABS[at].0;
    }
    ui.add_space(GAP);
    let mut action = None;
    match state.tab {
        Tab::Offers => action = offers_tab(ui, scheme, state),
        Tab::News => news_tab(ui, scheme, state),
        Tab::Need => need_tab(ui, scheme, state),
    }
    if action.is_none() {
        action = state.pending_find.take().map(|(thing, goods)| Action::Where { thing, goods });
    }
    if !state.version.is_empty() {
        ui.add_space(4.0);
        ui.label(sub(scheme, tf("s_wik_stand", &[("version", Arg::Text(state.version.clone()))])));
    }
    action
}

/// What the card of the page says on the overview: how many offers there are and how many the stock meets.
pub(crate) fn glance(paths: &Paths, lang: Lang) -> (String, Vec<String>) {
    let offers = wikelo::load(paths);
    if offers.is_empty() {
        return (language::t_in(lang, "s_wik_karte_leer"), Vec::new());
    }
    let stock = Stock::load(paths);
    let doable = offers.iter().filter(|offer| wikelo_stock::doable(&stock, offer) == Doable::Yes).count();
    let wanted = Need::load(paths).lines.len();
    let line = language::tf_in(
        lang,
        "s_wik_karte",
        &[("total", Arg::Int(offers.len() as i64)), ("doable", Arg::Int(doable as i64))],
    );
    let details = if wanted > 0 {
        vec![language::tf_in(lang, "s_wik_karte_bedarf", &[("n", Arg::Int(wanted as i64))])]
    } else {
        Vec::new()
    };
    (line, details)
}

// ------------------------------------------------------------------ the preview

fn sample_thing(class: &str, name: &str) -> Thing {
    Thing { class: class.into(), name: Text { en: name.into(), de: name.into() }, path: String::new() }
}

fn sample_data() -> (Vec<Offer>, Stock) {
    use versekit_gamedata::wikelo::Reward;
    let favor = sample_thing("favor", "Wikelo Favor");
    let blade = sample_thing("blade", "Orbital Positioning Comp-Board");
    let ore = sample_thing("ore", "Carinite");
    let ship = Offer {
        key: "sample-ship".into(),
        debug_name: "Sample_Ship".into(),
        title: Text { en: "Mod Courier Special".into(), de: "Mod Courier Special".into() },
        kind: "schiff".into(),
        rewards: vec![RewardSet {
            weight: None,
            items: vec![Reward { thing: sample_thing("courier", "Courier Special"), amount: 1 }],
        }],
        demands: vec![
            Demand { thing: favor.clone(), amount: Some(15), scu: None },
            Demand { thing: blade, amount: Some(4), scu: None },
        ],
        reputation: Some(100),
        ..Offer::default()
    };
    let trade = Offer {
        key: "sample-trade".into(),
        debug_name: "Sample_Trade".into(),
        title: Text { en: "Favor Exchange".into(), de: "Favor Exchange".into() },
        kind: "tausch".into(),
        rewards: vec![RewardSet { weight: None, items: vec![Reward { thing: favor, amount: 1 }] }],
        demands: vec![Demand { thing: ore, amount: None, scu: Some((24, 24)) }],
        once: true,
        ..Offer::default()
    };
    let held = |name: &str, amount: f64| {
        versekit_core::jsonio::Value::Object(vec![
            ("ware".into(), versekit_core::jsonio::Value::str(name)),
            ("menge".into(), versekit_core::jsonio::Value::Float(amount)),
        ])
    };
    let stock = Stock::from_entries(&[], &[held("Wikelo Favor", 20.0), held("Orbital Positioning Comp-Board", 3.0)]);
    (vec![ship, trade], stock)
}

fn sample_news() -> News {
    News { from: "4.10.3".into(), to: "5.0.0".into(), new: vec!["sample-trade".into()], ..News::default() }
}

#[cfg(test)]
mod tests;
