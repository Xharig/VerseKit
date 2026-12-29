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

//! The page "Auftragsfinder": every contract of the stored game data ([`versekit_gamedata::contract_finder`]) in a
//! table of two lines per contract that filters by a text, the giver, the star system, the player's rank with that
//! giver, blueprints and sharing, and sorts by each of its columns. A contract opens to what it asks of the player, the
//! rest of its values and its blueprints by star system, each marked as owned or missing and linked to the blueprint
//! list. A value the data do not state reads "–".
//!
//! The page reads the files when it is first shown and again when one of them was written since (a new catalog
//! after a patch), at most once in [`LOOK_SECONDS`].

use std::collections::{HashMap, HashSet};

use egui::{RichText, Ui};
use versekit_core::blueprints::{Wait, wait_of};
use versekit_core::contract_rewards::marked;
use versekit_core::injection::extra_rank;
use versekit_core::injection::terms::{self, Waits};
use versekit_core::injection::texts::words_for;
use versekit_core::language::{self, Arg, t, tf};
use versekit_core::paths::Paths;
use versekit_core::theme::{IconTint, Scheme};
use versekit_gamedata::contract_finder::{
    self, Choices, Column, Contract, Finder, Gain, Rank, Stamps, View, fill_placeholders, owns,
};
use versekit_gamedata::contract_reputation::region_beyond;

use crate::color;
use crate::layout::GAP;
use crate::scrolling;
use crate::widgets::{self, ButtonKind};

/// How many contracts the list shows at first, and how many more each click on "show more" adds.
const PAGE_ROWS: usize = 100;
/// How often the files are looked at for a change, in seconds.
const LOOK_SECONDS: f64 = 5.0;
/// The space between two columns.
const COLUMN_GAP: f32 = 8.0;
/// How many blueprints stand side by side in an open contract.
const BLUEPRINT_COLUMNS: usize = 3;
/// The columns of the list in the order they stand: the column, its text key and its share of what is left after
/// the least widths (the shares add up to one).
const COLUMNS: [(Column, &str, f32); 6] = [
    (Column::Title, "s_af_sp_auftrag", 0.61),
    (Column::Rank, "s_af_sp_ab_rang", 0.39),
    (Column::Gain, "s_af_sp_ruf", 0.0),
    (Column::Reward, "s_af_sp_auec", 0.0),
    (Column::Cooldown, "s_af_sp_wartezeit", 0.0),
    (Column::Blueprints, "s_af_sp_bauplaene", 0.0),
];

/// What the page keeps.
pub struct ContractFinderState {
    /// The data folder; `None` for the preview, which reads nothing.
    paths: Option<Paths>,
    finder: Finder,
    choices: Choices,
    pub view: View,
    /// The key of the contract that stands open.
    open: Option<String>,
    /// The places of the contracts shown, as arranged last; `None` when something changed.
    arranged: Option<Vec<usize>>,
    shown_rows: usize,
    /// When the files were looked at last, and what they said.
    looked: f64,
    stamps: Option<Stamps>,
    /// The mark of the blueprints owned when the list was arranged last ([`stock_mark`]).
    owned: Option<(usize, u64)>,
    /// The least width of each column, measured from the heads and the texts shown; kept while they stay the same.
    least: Option<(LeastKey, Vec<f32>)>,
}

/// What the least widths of the columns depend on: the words of the heads (the language), how many rows are shown,
/// the column sorted (its head carries an arrow), the system whose blueprints are counted, the blueprints owned, and
/// the pixels of a point.
#[derive(PartialEq)]
struct LeastKey {
    words: String,
    rows: usize,
    sorted: Column,
    system: Option<String>,
    owned: Option<(usize, u64)>,
    pixels: i64,
}

impl ContractFinderState {
    /// The page of the data folder; the contracts come with the first frame.
    pub fn with_files(paths: &Paths) -> ContractFinderState {
        ContractFinderState {
            paths: Some(Paths::new(paths.host.clone())),
            ..ContractFinderState::of(Finder::default())
        }
    }

    /// The page over `finder`, reading nothing.
    pub fn of(finder: Finder) -> ContractFinderState {
        ContractFinderState {
            paths: None,
            choices: Choices::of(&finder.contracts),
            finder,
            view: View::new(),
            open: None,
            arranged: None,
            shown_rows: PAGE_ROWS,
            looked: f64::NEG_INFINITY,
            stamps: None,
            owned: None,
            least: None,
        }
    }

    /// The least width of each column of [`COLUMNS`] for the contracts at `places` that are shown: the head with the
    /// arrow of its sort, for the two wide columns the longest word of any text in them, for the others the longest line,
    /// so no word is broken and no head wraps. Measured again only when one of those changed.
    fn least_widths(&mut self, ui: &Ui, places: &[usize], stock: Option<&HashSet<String>>) -> Vec<f32> {
        let shown = places.len().min(self.shown_rows);
        let key = LeastKey {
            words: COLUMNS.iter().map(|(_, key, _)| t(key)).collect::<Vec<_>>().join("|"),
            rows: shown,
            sorted: self.view.sort,
            system: self.view.system.clone(),
            owned: stock_mark(stock),
            pixels: (ui.ctx().pixels_per_point() * 100.0).round() as i64,
        };
        if let Some((kept, widths)) = &self.least
            && *kept == key
        {
            return widths.clone();
        }
        let arrow = 14.0 + COLUMN_GAP;
        let line = |text: &str, strong: bool| {
            let rich = if strong { RichText::new(text).strong() } else { RichText::new(text) };
            widgets::one_line_width(ui, rich, egui::TextStyle::Body)
        };
        let word = |text: &str| text.split_inclusive(char::is_whitespace).map(|w| line(w, false)).fold(0.0, f32::max);
        let mut widths: Vec<f32> = COLUMNS
            .iter()
            .map(|(column, key, _)| line(&t(key), true) + if *column == self.view.sort { arrow } else { 0.0 })
            .collect();
        for &at in places.iter().take(shown) {
            let Some(contract) = self.finder.contracts.get(at) else { continue };
            let wait = wait_text(&contract.waits);
            // With blueprints the cell is a button, wider than its words by its icon and padding.
            let words = blueprint_cell(contract, self.view.system.as_deref(), stock);
            let blueprints = if contract.blueprints_in(self.view.system.as_deref()).is_empty() {
                line(&words, false)
            } else {
                let scheme = versekit_core::theme::current();
                widgets::icon_button_size(ui, scheme, ButtonKind::Normal, &words).x
            };
            let rank = rank_cell(contract)
                .split_inclusive(char::is_whitespace)
                .map(|w| widgets::one_line_width(ui, prominent(ui, w), egui::TextStyle::Body))
                .fold(0.0, f32::max);
            // The ranks asked for beside it wrap: the longest word of them counts.
            let also = extra_rank::shown(&contract.also).iter().map(|text| word(text)).fold(0.0, f32::max);
            let cells = [
                contract.title.as_deref().map_or(0.0, word),
                rank.max(rank_reputation(contract).map_or(0.0, |text| line(&text, false))).max(also),
                line(&gain_cell(contract), false),
                line(&reward_cell(contract), false),
                line(&wait.0, false).max(wait.1.as_deref().map_or(0.0, |second| line(second, false))),
                blueprints,
            ];
            for (width, cell) in widths.iter_mut().zip(cells) {
                *width = width.max(cell.ceil());
            }
        }
        self.least = Some((key, widths.clone()));
        widths
    }

    /// The preview: made-up contracts, nothing read.
    pub fn sample() -> ContractFinderState {
        ContractFinderState::of(sample_finder())
    }

    /// The page over the made-up contracts of a picture of it.
    pub fn showcase() -> ContractFinderState {
        ContractFinderState::of(showcase_finder())
    }

    /// The contracts the page knows.
    pub fn contracts(&self) -> &[Contract] {
        &self.finder.contracts
    }

    /// The contracts the list shows, all of them, in their order, for the blueprints owned (`stock`).
    pub fn arranged(&mut self, stock: Option<&HashSet<String>>) -> Vec<&Contract> {
        let places = self.arranged_places(stock).to_vec();
        places.iter().filter_map(|&at| self.finder.contracts.get(at)).collect()
    }

    fn arranged_places(&mut self, stock: Option<&HashSet<String>>) -> &[usize] {
        let none = HashSet::new();
        if self.arranged.is_none() {
            let mut view = self.view.clone();
            view.missing &= stock.is_some();
            self.arranged = Some(contract_finder::arrange(&self.finder.contracts, &view, stock.unwrap_or(&none)));
        }
        self.arranged.as_deref().unwrap_or_default()
    }

    /// The key of the contract that stands open.
    pub fn open(&self) -> Option<&str> {
        self.open.as_deref()
    }

    /// Opens the contract of `key`; closes it where it stands open already.
    pub fn toggle(&mut self, key: &str) {
        self.open = (self.open.as_deref() != Some(key)).then(|| key.to_string());
    }

    /// Takes the giver of the drop-down; a rank of another giver goes.
    pub fn choose_giver(&mut self, giver: Option<String>) {
        if self.view.giver != giver {
            self.view.giver = giver;
            (self.view.rank, self.view.ladder) = (None, None);
        }
        self.rearrange();
    }

    /// Something of the view changed: the list is arranged anew and starts at its top.
    fn rearrange(&mut self) {
        self.arranged = None;
        self.least = None;
        self.shown_rows = PAGE_ROWS;
    }

    /// Reads the files anew when one of them was written since the last look; looks at most once in
    /// [`LOOK_SECONDS`].
    pub fn refresh(&mut self, now: f64) {
        if now - self.looked < LOOK_SECONDS {
            return;
        }
        self.looked = now;
        let Some(paths) = &self.paths else { return };
        let stamps = Stamps::of(paths);
        if self.stamps.as_ref() == Some(&stamps) {
            return;
        }
        self.finder = contract_finder::load(paths);
        self.choices = Choices::of(&self.finder.contracts);
        self.stamps = Some(stamps);
        self.keep_filters();
    }

    /// A list read anew keeps what was chosen where it still offers it.
    fn keep_filters(&mut self) {
        if self.view.giver.as_ref().is_some_and(|giver| !self.choices.givers.contains(giver)) {
            self.view.giver = None;
        }
        if self.view.system.as_ref().is_some_and(|system| !self.choices.systems.contains(system)) {
            self.view.system = None;
        }
        if self.view.patch.as_ref().is_some_and(|patch| !self.choices.patches.iter().any(|(v, _)| v == patch)) {
            self.view.patch = None;
        }
        let offered = self.view.giver.as_deref().map(|giver| self.finder.ranks_of(giver)).unwrap_or_default();
        let held = offered.into_iter().find(|(ladder, rank)| {
            *ladder == self.view.ladder
                && self.view.rank.as_ref().is_some_and(|r| r.name == rank.name && r.reputation == rank.reputation)
        });
        (self.view.ladder, self.view.rank) = held.map_or((None, None), |(ladder, rank)| (ladder, Some(rank)));
        self.rearrange();
    }

    /// Sorts by `column`; the column sorted already turns its direction.
    pub fn sort_by(&mut self, column: Column) {
        self.view.sort_by(column);
        self.rearrange();
    }

    /// Whether any filter narrows the list.
    pub fn is_narrowed(&self) -> bool {
        let view = &self.view;
        !view.text.trim().is_empty()
            || view.giver.is_some()
            || view.system.is_some()
            || view.rank.is_some()
            || view.with_blueprint
            || view.missing
            || view.shareable
            || view.starters
            || view.patch.is_some()
    }

    /// Every filter back to all; the order stays.
    pub fn reset(&mut self) {
        self.view = View { sort: self.view.sort, ascending: self.view.ascending, ..View::new() };
        self.rearrange();
    }
}

/// The made-up contracts of a picture of the page: only contracts with a title, several with expected enemies.
fn showcase_finder() -> Finder {
    let mut finder = sample_finder();
    finder.contracts.retain(|contract| contract.title.is_some());
    let rank = |name: &str, reputation: i64| Some(Rank { name: name.into(), reputation });
    let gain =
        |who: &str, low: i64, high: i64| Gain { who: who.into(), kind: "Standing".into(), low, high, unknown: false };
    for (contract, title) in finder.contracts.iter_mut().zip([
        "Escort the Convoy to Seraphim Station",
        "Recover the Lost Cargo",
        "Medium Bounty: Wanted Pilot",
    ]) {
        contract.title = Some(title.into());
    }
    let added = |key: &str, title: &str, giver: &str, low: i64, high: i64, system: &str| Contract {
        key: key.into(),
        title: Some(title.into()),
        giver: Some(giver.into()),
        gains: vec![gain(giver, low, high)],
        shareable: Some(true),
        region: Some(system.into()),
        systems: vec![system.into()],
        rank: rank("Contractor", 2200),
        blueprints: Some(Vec::new()),
        ..Contract::default()
    };
    // Each line of enemies says something else: the convoy has its three waves, the patrol two, the bounty one
    // ship; the outpost is taken on foot and has no ships.
    if let Some(bounty) = finder.contracts.get_mut(2) {
        bounty.enemies = Some(showcase_enemies(&[(1, 1)]));
    }
    finder.contracts.extend([
        Contract {
            waits: Waits { cooldown: Some((45, 60)), ..Waits::default() },
            enemies: Some(showcase_enemies(&[(2, 3), (3, 4)])),
            ..added("sample_patrol_title", "Patrol the Trade Lane", "Eckhart Security", 200, 250, "Stanton")
        },
        Contract {
            waits: Waits { cooldown: Some((15, 15)), ..Waits::default() },
            ..added("sample_delivery_title", "Deliver Medical Supplies", "Northwind Freight", 75, 90, "Stanton")
        },
        Contract {
            blueprints: Some(vec!["Quarry Backpack".into()]),
            ..added("sample_clear_title", "Clear the Occupied Outpost", "Eckhart Security", 350, 400, "Pyro")
        },
        Contract {
            shareable: Some(false),
            ..added("sample_mining_title", "Collect Ore Samples", "Deepwell Salvage", 60, 60, "Nyx")
        },
    ]);
    finder
}

/// Made-up hostile ships: one wave for each pair of least and most ships.
fn showcase_enemies(waves: &[(i64, i64)]) -> versekit_core::contract_enemies::Entry {
    use versekit_core::contract_enemies::{Enemies, Entry, Mark, Section, Slot, Wave};
    let waves = waves
        .iter()
        .enumerate()
        .map(|(at, &(low, high))| Wave {
            name: format!("Wave {}", at + 1),
            slots: vec![Slot { choices: vec![Mark::new(Some("Gladius"), Some("Easy"))], low, high }],
        })
        .collect();
    Entry::Same(Enemies { factions: vec!["Criminal".into()], sections: vec![Section { waves }] })
}

/// The made-up contracts of the preview.
fn sample_finder() -> Finder {
    let rank = |name: &str, reputation: i64| Some(Rank { name: name.into(), reputation });
    let gain =
        |who: &str, low: i64, high: i64| Gain { who: who.into(), kind: "Standing".into(), low, high, unknown: false };
    let contracts = vec![
        Contract {
            key: "sample_escort_title".into(),
            title: Some("Escort the Convoy to [LOCATION]".into()),
            giver: Some("Northwind Freight".into()),
            gains: vec![gain("Northwind Freight", 100, 150)],
            waits: Waits { cooldown: Some((30, 45)), cooldown_spread: Some(10), ..Waits::default() },
            reward: Some(42_500),
            reward_approx: false,
            description: Some("Bring the convoy to ~mission(Destination|Address).".into()),
            ladder: None,
            by_system: Vec::new(),
            buy_in: None,
            shareable: Some(true),
            region: Some("Stanton (Crusader, Hurston)".into()),
            systems: vec!["Stanton".into()],
            accept: Some("Stanton (Crusader)".into()),
            rank: rank("Contractor", 2200),
            rank_max: rank("Elite Contractor", 95250),
            rank_gone: None,
            also: Vec::new(),
            starts: Some(48),
            blueprints: Some(vec!["Halcyon Rifle".into(), "Halcyon Rifle Magazine".into()]),
            enemies: Some(sample_enemies()),
            new_in: Some("5.0.0".into()),
        },
        Contract {
            key: "sample_salvage_title".into(),
            title: Some("Recover the Lost Cargo".into()),
            giver: Some("Deepwell Salvage".into()),
            gains: vec![gain("Deepwell Salvage", 50, 50)],
            waits: Waits { cooldown: Some((2880, 2880)), ..Waits::default() },
            shareable: Some(false),
            region: Some("Pyro".into()),
            systems: vec!["Pyro".into()],
            rank: rank("Neutral", 0),
            blueprints: Some(Vec::new()),
            ..Contract::default()
        },
        Contract {
            key: "sample_bounty_title".into(),
            title: Some("Bounty: [TARGET]".into()),
            giver: Some("Northwind Freight".into()),
            gains: vec![gain("Northwind Freight", 300, 300)],
            shareable: Some(true),
            rank: rank("Sr. Contractor", 5800),
            blueprints: Some(vec!["Quarry Helmet".into()]),
            ..Contract::default()
        },
        Contract { key: "sample_unknown_title".into(), ..Contract::default() },
    ];
    let ships = [("gladius", "Gladius"), ("hornet_f7c", "F7C Hornet Mk I")]
        .into_iter()
        .map(|(tail, name)| (versekit_core::contract_enemies::model_key(tail), name.to_string()))
        .collect();
    Finder { contracts, version: String::new(), ships, ladders: HashMap::new(), ladder_names: HashMap::new() }
}

/// Made-up enemies of the preview: three waves, one with a choice between two ships.
fn sample_enemies() -> versekit_core::contract_enemies::Entry {
    use versekit_core::contract_enemies::{Enemies, Entry, Mark, Section, Slot, Wave};
    let slot = |marks: &[Mark], low: i64, high: i64| Slot { choices: marks.to_vec(), low, high };
    let class = |tail: &str| Mark::new(None, Some(tail));
    let wave = |name: &str, slots: Vec<Slot>| Wave { name: name.into(), slots };
    Entry::Same(Enemies {
        factions: vec!["Criminal".into()],
        sections: vec![Section {
            waves: vec![
                wave("Wave 1", vec![slot(&[class("VeryEasy")], 2, 2), slot(&[class("Easy")], 1, 1)]),
                wave(
                    "Wave 2",
                    vec![slot(
                        &[Mark::new(Some("Gladius"), Some("Medium")), Mark::new(Some("Hornet_F7C"), None)],
                        1,
                        2,
                    )],
                ),
                wave("Wave 3", vec![slot(&[class("Easy")], 2, 2), slot(&[Mark::default()], 1, 1)]),
            ],
        }],
    })
}

/// Minutes as the list shows them: minutes below an hour, hours below a day, days.
pub fn duration(minutes: i64) -> String {
    let n = |value: i64| Arg::Int(value);
    match wait_of(minutes) {
        Wait::Minutes(minutes) => tf("s_af_min", &[("n", n(minutes))]),
        Wait::Hours(hours, 0) => tf("s_af_std", &[("n", n(hours))]),
        Wait::Hours(hours, rest) => tf("s_af_std_min", &[("n", n(hours)), ("m", n(rest))]),
        Wait::Days(days) => tf(if days == 1 { "s_af_tag" } else { "s_af_tage" }, &[("n", n(days))]),
    }
}

fn count(value: i64) -> String {
    versekit_core::formats::count(language::current(), value)
}

/// A rank by its name, else by the reputation it starts at.
fn rank_name(rank: &Rank) -> String {
    terms::rank_label(&rank.name, Some(rank.reputation)).unwrap_or_default()
}

/// The words of the notes in the language of the page.
fn words() -> versekit_core::injection::texts::Words {
    let game_language = match language::current() {
        language::Lang::De => "german_(germany)",
        language::Lang::En => "english",
    };
    words_for(game_language, true)
}

const NONE: &str = "–";
/// The font size of a rank, above the body text.
const RANK_SIZE: f32 = crate::BODY_SIZE + 2.0;

/// The cell of the lowest rank.
fn rank_cell(contract: &Contract) -> String {
    match &contract.rank_gone {
        Some(gone) if gone.is_empty() => t("s_af_rang_weg_ohne"),
        Some(gone) => tf("s_af_rang_weg", &[("rang", Arg::from(gone.as_str()))]),
        None => contract.rank.as_ref().map_or_else(|| NONE.to_string(), rank_name),
    }
}

/// The reputation the lowest rank starts at, under its name; `None` where [`rank_cell`] says it itself or there is no
/// rank to reach.
fn rank_reputation(contract: &Contract) -> Option<String> {
    let rank = contract.rank.as_ref().filter(|rank| contract.rank_gone.is_none() && !rank.name.is_empty())?;
    Some(tf("s_af_rang_ruf", &[("rep", Arg::Text(count(rank.reputation)))]))
}

/// A rank, which stands out from the other values: larger and in the strong colour.
fn prominent(ui: &Ui, text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(ui.visuals().strong_text_color()).size(RANK_SIZE)
}

/// A gain with its sign: `+100`, `+50 … +200`, `(amount unknown)`.
fn amount_text(gain: &Gain) -> String {
    let signed = |value: i64| if value < 0 { format!("-{}", count(-value)) } else { format!("+{}", count(value)) };
    if gain.unknown {
        format!("({})", t("s_af_ruf_menge_unbekannt"))
    } else if gain.low == gain.high {
        signed(gain.high)
    } else {
        format!("{} … {}", signed(gain.low), signed(gain.high))
    }
}

/// A gain with whom and which kind: `Bit Zeros +100 Standing`.
fn gain_text(gain: &Gain) -> String {
    let amount = amount_text(gain);
    [gain.who.as_str(), amount.as_str(), gain.kind.as_str()]
        .iter()
        .filter(|p| !p.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The cell of the reputation: what the giver itself gives, without its name; another party is named.
fn gain_cell(contract: &Contract) -> String {
    let Some(gain) = contract.shown_gain() else { return NONE.to_string() };
    if Some(&gain.who) == contract.giver.as_ref() || gain.who.is_empty() {
        amount_text(gain)
    } else {
        format!("{} {}", gain.who, amount_text(gain))
    }
}

fn reward_cell(contract: &Contract) -> String {
    contract.reward.map_or_else(|| NONE.to_string(), |uec| marked(count(uec), contract.reward_approx))
}

/// The cell of the wait: the personal cooldown, else the cooldown after abandoning on two lines, else "none" where the
/// game data switch the personal cooldown off.
fn wait_text(waits: &Waits) -> (String, Option<String>) {
    let span = |(low, high): (i64, i64)| {
        if low == high { duration(high) } else { format!("{} – {}", duration(low), duration(high)) }
    };
    match (waits.cooldown, waits.abandoned) {
        (Some(wait), _) => (span(wait), None),
        (None, Some(wait)) => (t("s_af_nach_abbruch"), Some(span(wait))),
        (None, None) if waits.none => (t("s_af_keine_wartezeit"), None),
        (None, None) => (NONE.to_string(), None),
    }
}

/// The waits of a contract in the words of the notes, one a line; "none" where there is no personal cooldown.
fn wait_lines(waits: &Waits) -> Vec<String> {
    let words = words();
    // Yes and no stand inside a line here, written small as on the rest of the page.
    let again = waits.again_line(&words).map(|line| {
        line.replace(&format!(" {}", words.yes), &format!(" {}", t("s_af_ja")))
            .replace(&format!(" {}", words.no), &format!(" {}", t("s_af_nein")))
    });
    let mut lines: Vec<String> =
        [waits.cooldown_line(&words), waits.abandoned_line(&words), again].into_iter().flatten().collect();
    if waits.cooldown.is_none() && waits.none {
        lines.insert(0, format!("{}: {}", words.cooldown, t("s_af_keine_wartezeit")));
    }
    lines
}

/// The cell of the blueprints: how many of them are owned, or how many there are without a readable collection.
fn blueprint_cell(contract: &Contract, system: Option<&str>, stock: Option<&HashSet<String>>) -> String {
    if contract.blueprints.is_none() {
        return NONE.to_string();
    }
    let names = contract.blueprints_in(system);
    if names.is_empty() {
        return t("s_af_keine");
    }
    let total = Arg::Text(count(names.len() as i64));
    match stock {
        Some(have) => {
            let owned = names.iter().filter(|name| owns(have, name)).count();
            tf("s_af_habe_von", &[("n", Arg::Text(count(owned as i64))), ("total", total)])
        }
        None => tf(if names.len() == 1 { "s_af_bauplan_1" } else { "s_af_bauplan_n" }, &[("n", total)]),
    }
}

/// The language key of the word for a placeholder of a description (`~mission(Name|…)`).
fn placeholder_key(name: &str) -> &'static str {
    match name.to_ascii_lowercase().as_str() {
        "location" => "s_af_ph_ziel",
        "destination" => "s_af_ph_abgabe",
        "location1" | "location01" => "s_af_ph_ziel_1",
        "location2" | "location02" => "s_af_ph_ziel_2",
        "pickuplocation" | "pickup1" => "s_af_ph_abhol",
        "defendlocationwrapperlocation" => "s_af_ph_einsatz",
        "targetname" | "ambushtarget" => "s_af_ph_zielperson",
        "missionmaxscusize" | "maxscusize" => "s_af_ph_fracht",
        "scripamount" => "s_af_ph_scrips",
        "system" => "s_af_ph_system",
        "owner" => "s_af_ph_besitzer",
        "hint_tool" => "s_af_ph_werkzeug",
        "hint_location" => "s_af_ph_ortshinweis",
        "contractor" => "s_af_ph_auftraggeber",
        "approvalcode" => "s_af_ph_code",
        "objects" | "item" | "item1" => "s_af_ph_gegenstand",
        "ship" | "vehicle" => "s_af_ph_schiff",
        "resources" | "mineabletype" => "s_af_ph_rohstoff",
        "rarity" => "s_af_ph_seltenheit",
        "fueltype" => "s_af_ph_treibstoff",
        "missingpersonlist" => "s_af_ph_vermisste",
        "danger" => "s_af_ph_gefahr",
        "creature" => "s_af_ph_kreatur",
        "numberofhaulingorders" => "s_af_ph_lieferungen",
        _ => "s_af_ph_angabe",
    }
}

/// A description with its placeholders as words in square brackets.
fn description_text(raw: &str) -> String {
    fill_placeholders(raw, |name| format!("[{}]", t(placeholder_key(name))))
}

/// Whether a description names a place the game only fills in on an accepted contract.
fn names_places(raw: &str) -> bool {
    let found = std::cell::Cell::new(false);
    fill_placeholders(raw, |name| {
        let place = name.to_ascii_lowercase().contains("location") || name.eq_ignore_ascii_case("destination");
        found.set(found.get() || place);
        String::new()
    });
    found.get()
}

fn sub(scheme: &Scheme, text: impl Into<String>) -> RichText {
    RichText::new(text.into()).small().color(color(scheme.sub))
}

/// A drop-down with `all` first and then `names`; whether another one was picked.
fn combo(ui: &mut Ui, salt: &str, all: &str, names: &[String], chosen: &mut usize) -> bool {
    let before = *chosen;
    let picked = chosen.checked_sub(1).and_then(|at| names.get(at)).map_or(all, String::as_str);
    let shown = egui::ComboBox::from_id_salt(("auftragsfinder", salt)).selected_text(picked).show_ui(ui, |list| {
        list.selectable_value(chosen, 0, all);
        for (at, name) in names.iter().enumerate() {
            list.selectable_value(chosen, at + 1, name);
        }
    });
    widgets::name_combo(&shown.response, all, picked);
    before != *chosen
}

/// A heading of the rank drop-down.
#[derive(Clone, Debug, PartialEq)]
struct LadderHeading {
    /// The place in the offered ranks its scale starts at.
    start: usize,
    /// The name of the scale.
    name: String,
    /// The name and how many contracts are on the scale, as two scales can have one name.
    text: String,
}

/// The headings of the rank drop-down for a giver with ranks on several scales; empty for one scale.
fn ladder_headings(finder: &Finder, giver: &str, offered: &[(Option<String>, Rank)]) -> Vec<LadderHeading> {
    let mut found: Vec<LadderHeading> = Vec::new();
    for (at, (ladder, _)) in offered.iter().enumerate() {
        let Some(ladder) = ladder else { continue };
        if at > 0 && offered[at - 1].0.as_ref() == Some(ladder) {
            continue;
        }
        let name = finder.ladder_names.get(ladder).cloned().unwrap_or_else(|| t("s_af_leiter_ohne"));
        let n = count(finder.on_ladder(giver, ladder) as i64);
        let text = tf("s_af_leiter", &[("name", Arg::from(name.as_str())), ("n", Arg::Text(n))]);
        found.push(LadderHeading { start: at, name, text });
    }
    if found.len() > 1 { found } else { Vec::new() }
}

/// The drop-down of the ranks: as [`combo`], with a heading above the ranks of each scale where there are several.
/// Closed it then names the scale of the picked rank too.
fn rank_combo(
    ui: &mut Ui,
    scheme: &Scheme,
    all: &str,
    names: &[String],
    headings: &[LadderHeading],
    chosen: &mut usize,
) -> bool {
    let before = *chosen;
    let picked = match chosen.checked_sub(1).and_then(|at| Some((at, names.get(at)?))) {
        None => all.to_string(),
        Some((at, name)) => match headings.iter().rev().find(|heading| heading.start <= at) {
            None => name.clone(),
            Some(heading) => format!("{}: {name}", heading.name),
        },
    };
    let mut drop_down = egui::ComboBox::from_id_salt(("auftragsfinder", "rang")).selected_text(picked.as_str());
    if !headings.is_empty() {
        // Taller than usual, so that more than one scale is in sight as the list opens where the window has the room.
        drop_down = drop_down.height((ui.ctx().content_rect().height() * 0.6).min(380.0));
    }
    let shown = drop_down.show_ui(ui, |list| {
        list.selectable_value(chosen, 0, all);
        for (at, name) in names.iter().enumerate() {
            if let Some(heading) = headings.iter().find(|heading| heading.start == at) {
                list.separator();
                list.label(sub(scheme, heading.text.as_str()));
            }
            list.selectable_value(chosen, at + 1, name);
        }
    });
    widgets::name_combo(&shown.response, all, &picked);
    before != *chosen
}

/// The filters: the text, then giver, star system, rank and the three switches, and a line that says how many
/// contracts the rank filter leaves out. The button that resets them stands in the page head.
fn filters(ui: &mut Ui, scheme: &Scheme, state: &mut ContractFinderState, stock: Option<&HashSet<String>>) {
    let width = ui.available_width();
    if widgets::search_field(ui, &mut state.view.text, &t("s_af_suche"), scheme, width).changed() {
        state.rearrange();
    }
    ui.add_space(4.0);
    let at = |names: &[String], chosen: &Option<String>| {
        chosen.as_ref().and_then(|name| names.iter().position(|n| n == name)).map_or(0, |at| at + 1)
    };
    let offered = state.view.giver.as_deref().map(|giver| state.finder.ranks_of(giver)).unwrap_or_default();
    ui.horizontal_wrapped(|row| {
        let mut giver = at(&state.choices.givers, &state.view.giver);
        if combo(row, "auftraggeber", &t("s_af_alle_auftraggeber"), &state.choices.givers, &mut giver) {
            let giver = giver.checked_sub(1).and_then(|at| state.choices.givers.get(at)).cloned();
            state.choose_giver(giver);
        }
        let mut system = at(&state.choices.systems, &state.view.system);
        if combo(row, "system", &t("s_af_alle_regionen"), &state.choices.systems, &mut system) {
            state.view.system = system.checked_sub(1).and_then(|at| state.choices.systems.get(at)).cloned();
            state.rearrange();
        }
        if !state.choices.patches.is_empty() {
            let words: Vec<String> = state
                .choices
                .patches
                .iter()
                .map(|(version, n)| {
                    let n = Arg::Text(count(*n as i64));
                    tf("s_af_neu_in", &[("version", Arg::from(version.as_str())), ("n", n)])
                })
                .collect();
            let mut patch = state
                .view
                .patch
                .as_ref()
                .and_then(|held| state.choices.patches.iter().position(|(v, _)| v == held))
                .map_or(0, |at| at + 1);
            if combo(row, "patch", &t("s_af_alle_patches"), &words, &mut patch) {
                state.view.patch =
                    patch.checked_sub(1).and_then(|at| state.choices.patches.get(at)).map(|(v, _)| v.clone());
                state.rearrange();
            }
        }
        let names: Vec<String> = offered
            .iter()
            .map(|(_, rank)| match terms::rank_name(&rank.name) {
                Some(name) => {
                    tf("s_af_rang_wahl", &[("rank", Arg::from(name)), ("rep", Arg::Text(count(rank.reputation)))])
                }
                None => rank_name(rank),
            })
            .collect();
        let mut held = state
            .view
            .rank
            .as_ref()
            .and_then(|held| offered.iter().position(|(l, r)| *l == state.view.ladder && r == held))
            .map_or(0, |at| at + 1);
        let choosable = state.view.giver.is_some();
        let all = t(if choosable { "s_af_rang_egal" } else { "s_af_rang_erst" });
        let giver = state.view.giver.as_deref().unwrap_or_default();
        let headings = ladder_headings(&state.finder, giver, &offered);
        let changed =
            row.add_enabled_ui(choosable, |row| rank_combo(row, scheme, &all, &names, &headings, &mut held)).inner;
        if changed {
            let picked = held.checked_sub(1).and_then(|at| offered.get(at)).cloned();
            (state.view.ladder, state.view.rank) = picked.map_or((None, None), |(l, r)| (l, Some(r)));
            state.rearrange();
        }
        row.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        if row.checkbox(&mut state.view.with_blueprint, t("s_af_nur_bauplan")).changed() {
            state.rearrange();
        }
        let missing = egui::Checkbox::new(&mut state.view.missing, t("s_af_nur_fehlend"));
        if row.add_enabled(stock.is_some(), missing).changed() {
            state.rearrange();
        }
        if row.checkbox(&mut state.view.shareable, t("s_af_nur_teilbar")).changed() {
            state.rearrange();
        }
        if row.checkbox(&mut state.view.starters, t("s_af_nur_start")).changed() {
            state.rearrange();
        }
    });
    if state.view.rank.is_some() {
        let none = HashSet::new();
        let hidden = contract_finder::without_rank(&state.finder.contracts, &state.view, stock.unwrap_or(&none));
        if hidden > 0 {
            ui.label(sub(scheme, tf("s_af_ohne_rang", &[("n", Arg::Text(count(hidden as i64)))])));
        }
    }
}

/// The widths of the columns when `usable` points are there for them: each has its least width, and what is left
/// over is shared by the shares of [`COLUMNS`]. Where the least widths do not fit, each has its least width all the
/// same (the line then is wider than the page, which the check of the layout reports).
fn column_widths(usable: f32, least: &[f32]) -> Vec<f32> {
    let spare = (usable - least.iter().sum::<f32>()).max(0.0);
    COLUMNS.iter().zip(least).map(|((_, _, share), least)| least + spare * share).collect()
}

/// Runs `add` once for each column of [`COLUMNS`], each in a cell as wide as its least width and its part of
/// what is left; the line is as high as its highest cell, and the cells of the heads and of every row stand under
/// each other.
fn columns_line(ui: &mut Ui, least: &[f32], mut add: impl FnMut(&mut Ui, usize)) {
    let gap = COLUMN_GAP;
    let whole = ui.available_width();
    let usable = (whole - gap * (COLUMNS.len() - 1) as f32).max(0.0);
    let widths = column_widths(usable, least);
    let origin = ui.cursor().min;
    let clip = ui.clip_rect();
    let mut left = origin.x;
    let mut height = 0.0_f32;
    // Each cell has exactly its width and is clipped to it, so a wide content never pushes the line (and the card
    // around it) wider than the page.
    for (at, width) in widths.iter().copied().enumerate() {
        let place = egui::Rect::from_min_size(egui::pos2(left, origin.y), egui::vec2(width, 10_000.0));
        let mut cell =
            ui.new_child(egui::UiBuilder::new().max_rect(place).layout(egui::Layout::top_down(egui::Align::Min)));
        cell.set_clip_rect(clip.intersect(place));
        add(&mut cell, at);
        height = height.max(cell.min_rect().height());
        left += width + gap;
    }
    ui.allocate_space(egui::vec2(whole, height));
}

/// The heads of the columns, each sorting on a click.
fn sort_heads(ui: &mut Ui, scheme: &Scheme, state: &mut ContractFinderState, least: &[f32]) {
    let mut clicked = None;
    columns_line(ui, least, |cell, at| {
        let (column, key, _) = COLUMNS[at];
        let sorted = (state.view.sort == column).then_some(state.view.ascending);
        if cell.horizontal_wrapped(|head| widgets::sort_head(head, scheme, &t(key), sorted, false)).inner {
            clicked = Some(column);
        }
    });
    if let Some(column) = clicked {
        state.sort_by(column);
    }
}

/// What a row and its open part are drawn with.
struct Look<'a> {
    scheme: &'a Scheme,
    ships: &'a HashMap<String, String>,
    stock: Option<&'a HashSet<String>>,
    system: Option<&'a str>,
    /// The newest version that brought contracts: those carry the mark.
    latest: Option<&'a str>,
}

/// One contract on two lines: title and giver with its systems; rank, reputation, payout, wait and the button of the
/// blueprints. Whether a click asks to open or close it.
fn row(ui: &mut Ui, look: &Look, contract: &Contract, open: bool, least: &[f32]) -> bool {
    let scheme = look.scheme;
    let mut clicked = false;
    let body = ui.text_style_height(&egui::TextStyle::Body);
    let small = ui.text_style_height(&egui::TextStyle::Small);
    let two_lines = body + ui.spacing().item_spacing.y + small;
    let middle = |cell: &mut Ui, height: f32| cell.add_space(((two_lines - height) / 2.0).max(0.0));
    ui.add_space(ROW_PADDING);
    columns_line(ui, least, |cell, at| {
        cell.visuals_mut().override_text_color = Some(color(scheme.fg));
        match at {
            0 => {
                let response = match &contract.title {
                    Some(title) => {
                        let shown = RichText::new(title).color(color(scheme.accent));
                        cell.add(egui::Label::new(shown).wrap().sense(egui::Sense::click()))
                    }
                    None => {
                        // An identifier, not words: it may break anywhere.
                        let font = egui::TextStyle::Body.resolve(cell.style());
                        let format = egui::TextFormat::simple(font, color(scheme.accent));
                        let mut job = egui::text::LayoutJob::single_section(contract.key.clone(), format);
                        job.wrap.break_anywhere = true;
                        cell.add(egui::Label::new(job).wrap().sense(egui::Sense::click()))
                    }
                };
                clicked |= response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
                let mut parts: Vec<String> = contract.giver.iter().cloned().collect();
                if !contract.systems.is_empty() {
                    parts.push(contract.systems.join(", "));
                }
                if contract.shareable == Some(true) {
                    parts.push(t("s_af_teilbar"));
                }
                let under = egui::Label::new(sub(scheme, parts.join(" · "))).wrap();
                let new = contract.new_in.as_deref().filter(|version| look.latest == Some(*version));
                if new.is_none() && contract.starts.is_none() {
                    cell.add(under);
                } else {
                    cell.horizontal_wrapped(|line| {
                        // The marks of the newest patch and of a starter contract: a colour and a word each.
                        if let Some(version) = new {
                            let hover = tf("s_af_neu_hover", &[("version", Arg::from(version))]);
                            widgets::badge(line, scheme, scheme.blue, &t("s_af_neu")).on_hover_text(hover);
                        }
                        if let Some(n) = contract.starts {
                            let hover = format!("{}: {}", t("s_af_start_wort"), opens(n));
                            widgets::badge(line, scheme, scheme.accent, &t("s_af_start")).on_hover_text(hover);
                        }
                        line.add(under);
                    });
                }
            }
            1 => {
                let reputation = rank_reputation(contract);
                let also = extra_rank::shown(&contract.also);
                if reputation.is_none() && also.is_empty() {
                    middle(cell, body);
                }
                let tip = contract.rank.as_ref().map(|rank| rank_range(rank, contract.rank_max.as_ref()));
                let shown = cell.add(egui::Label::new(prominent(cell, rank_cell(contract))).wrap());
                if let Some(tip) = &tip {
                    shown.on_hover_text(tip);
                }
                if let Some(reputation) = reputation {
                    let shown = cell.add(egui::Label::new(reputation).wrap());
                    if let Some(tip) = &tip {
                        shown.on_hover_text(tip);
                    }
                }
                // A rank asked for beside it stands with it, so no row looks open to a rank alone.
                for extra in also {
                    let text = RichText::new(format!("+ {extra}")).color(color(scheme.gold));
                    cell.add(egui::Label::new(text).wrap()).on_hover_text(t("s_af_zweitruf"));
                }
            }
            2 => {
                middle(cell, body);
                let shown = cell.label(gain_cell(contract));
                if !contract.gains.is_empty() {
                    shown.on_hover_text(contract.gains.iter().map(gain_text).collect::<Vec<_>>().join("\n"));
                }
            }
            3 => {
                middle(cell, body);
                let shown = cell.label(reward_cell(contract));
                if contract.reward.is_none() {
                    shown.on_hover_text(t("s_af_nicht_in_daten"));
                }
            }
            4 => {
                let (first, second) = wait_text(&contract.waits);
                if second.is_none() {
                    middle(cell, body);
                }
                let lines = wait_lines(&contract.waits);
                let tip = if lines.is_empty() { t("s_af_nicht_in_daten") } else { lines.join("\n") };
                cell.label(first).on_hover_text(&tip);
                if let Some(second) = second {
                    cell.label(sub(scheme, second)).on_hover_text(&tip);
                }
            }
            _ => {
                let words = blueprint_cell(contract, look.system, look.stock);
                let names = contract.blueprints_in(look.system);
                if names.is_empty() {
                    middle(cell, body);
                    cell.label(words);
                    return;
                }
                let all = look.stock.is_some_and(|have| names.iter().all(|name| owns(have, name)));
                let icon = match (open, all) {
                    (true, _) => "chevron-down",
                    (false, true) => "check",
                    (false, false) => "chevron-right",
                };
                middle(cell, widgets::switch_row_height(cell, scheme));
                let button = widgets::Button::new(&words, ButtonKind::Normal, scheme).icon(icon);
                let mut tip = names.iter().take(TIP_NAMES).copied().collect::<Vec<_>>().join("\n");
                if names.len() > TIP_NAMES {
                    tip.push_str("\n…");
                }
                clicked |= cell.add(button).on_hover_text(tip).clicked();
            }
        }
    });
    ui.add_space(ROW_PADDING);
    clicked
}

/// The room above and below the two lines of a row.
const ROW_PADDING: f32 = 3.0;

/// How many blueprints the hover of the button names.
const TIP_NAMES: usize = 30;

/// `Jr. Contractor (350 reputation) to Elite Contractor (21,150 reputation)`.
fn rank_range(rank: &Rank, highest: Option<&Rank>) -> String {
    let held = |rank: &Rank| match terms::rank_name(&rank.name) {
        Some(name) => tf("s_af_rang_wahl", &[("rank", Arg::from(name)), ("rep", Arg::Text(count(rank.reputation)))]),
        None => rank_name(rank),
    };
    match highest.filter(|top| *top != rank) {
        None => held(rank),
        Some(top) => tf("s_af_bis", &[("rank", Arg::Text(held(rank))), ("max", Arg::Text(held(top)))]),
    }
}

/// The places of a region as links where a page knows them, punctuated as the table writes them:
/// `Pyro (Bloom, Monox), Stanton`.
fn places(ui: &mut Ui, region: &str) {
    use crate::links::Kind;
    ui.horizontal_wrapped(|line| {
        line.spacing_mut().item_spacing.x = 0.0;
        let mut rest = region;
        while !rest.is_empty() {
            let end = rest.find(['(', ')', ',']).unwrap_or(rest.len());
            let name = rest[..end].trim();
            if !name.is_empty() {
                let kinds = [Kind::Place, Kind::Shop, Kind::Station];
                crate::links::name_link_text(line, &kinds, name, RichText::new(name), None);
            }
            let Some(mark) = rest[end..].chars().next() else { break };
            line.label(match mark {
                '(' => " (",
                ')' => ")",
                _ => ", ",
            });
            rest = &rest[end + mark.len_utf8()..];
        }
    });
}

/// What the value of a fact of an open contract is drawn as.
enum Fact {
    Words(String, Option<String>),
    /// The ranks that get the contract, standing out.
    Rank(String),
    /// A region, its names as links.
    Places(String),
}

/// `Label: value` as its two parts.
fn split_fact(line: &str) -> (String, String) {
    let (label, value) = line.split_once(": ").unwrap_or(("", line));
    (label.to_string(), value.to_string())
}

/// What a starter contract opens, in words.
fn opens(n: u32) -> String {
    if n == 1 { t("s_af_start_frei_eins") } else { tf("s_af_start_frei", &[("n", Arg::Text(count(i64::from(n))))]) }
}

/// The facts of a contract, in the order they stand.
fn facts(look: &Look, contract: &Contract) -> Vec<(String, Fact)> {
    let mut facts: Vec<(String, Fact)> = Vec::new();
    let words_of = |text: String| Fact::Words(text, None);
    if let Some(n) = contract.starts {
        facts.push((t("s_af_start_wort"), words_of(opens(n))));
    }
    if let Some(accept) = &contract.accept {
        facts.push((t("s_af_annehmen_in"), Fact::Places(accept.clone())));
    }
    // The region holds more than the places of taking: where the contract leads, and what scmdb adds, which is not
    // known to be a destination. Beside the places of taking only what goes beyond them is named.
    if let Some(region) = &contract.region {
        match &contract.accept {
            None => facts.push((t("s_af_sp_region"), Fact::Places(region.clone()))),
            Some(accept) => {
                let beyond = region_beyond(region, accept);
                if !beyond.is_empty() {
                    facts.push((t("s_af_weitere_region"), Fact::Places(beyond)));
                }
            }
        }
    }
    // What the files do not state is said so: it does not mean there is none.
    let unstated = || t("s_af_gegner_ohne");
    let rank = match (&contract.rank_gone, &contract.rank) {
        (None, Some(rank)) => Fact::Rank(rank_range(rank, contract.rank_max.as_ref())),
        (Some(_), _) => Fact::Rank(rank_cell(contract)),
        (None, None) => words_of(unstated()),
    };
    facts.push((t("s_af_rang"), rank));
    if !contract.also.is_empty() {
        facts.push((t("s_af_zweitruf"), Fact::Rank(extra_rank::shown(&contract.also).join("\n"))));
    }
    let gains = contract.gains.iter().map(gain_text).collect::<Vec<_>>().join(", ");
    facts.push((t("s_af_ruf_gewinn"), words_of(if gains.is_empty() { unstated() } else { gains })));
    let reward = match contract.reward {
        Some(_) => Fact::Words(format!("{} aUEC", reward_cell(contract)), None),
        None => Fact::Words(unstated(), Some(t("s_af_nicht_in_daten"))),
    };
    facts.push((t("s_af_belohnung"), reward));
    if let Some((low, high)) = contract.buy_in {
        let amount = if low == high { count(high) } else { format!("{}–{}", count(low), count(high)) };
        facts.push((words().buy_in.to_string(), words_of(format!("{amount} aUEC"))));
    }
    let waits = wait_lines(&contract.waits);
    facts.extend(waits.iter().map(|line| split_fact(line)).map(|(label, value)| (label, words_of(value))));
    if let Some(yes) = contract.shareable {
        facts.push((t("s_af_teilbar_frage"), words_of(t(if yes { "s_af_ja" } else { "s_af_nein" }))));
    }
    let (line, tip) = match &contract.enemies {
        Some(entry) => {
            let enemies = enemy_text::text(entry, look.ships);
            (enemies.line, Some(enemies.tip))
        }
        None => (tf("s_af_gegner", &[("text", Arg::Text(t("s_af_gegner_ohne")))]), None),
    };
    let (label, value) = split_fact(&line);
    facts.push((label, Fact::Words(value, tip)));
    facts
}

/// The facts of a contract, each on a line of its own with the label beside its value, the values under each other.
/// The labels are quieter than the values.
fn show_facts(ui: &mut Ui, scheme: &Scheme, facts: &[(String, Fact)]) {
    let width = facts
        .iter()
        .map(|(label, _)| widgets::one_line_width(ui, RichText::new(label), egui::TextStyle::Body))
        .fold(0.0, f32::max)
        .ceil();
    let height = ui.text_style_height(&egui::TextStyle::Body);
    for (label, fact) in facts {
        ui.horizontal_top(|line| {
            line.spacing_mut().item_spacing.x = COLUMN_GAP * 2.0;
            // The label stands in the middle of the first line of its value, which is higher for the rank and for the
            // links of the places.
            let first = match fact {
                Fact::Words(..) => height,
                Fact::Rank(_) => height * RANK_SIZE / crate::BODY_SIZE,
                Fact::Places(_) => height.max(line.spacing().interact_size.y),
            };
            let centred = egui::Layout::left_to_right(egui::Align::Center);
            line.allocate_ui_with_layout(egui::vec2(width, first), centred, |cell| {
                cell.set_width(width);
                cell.add(egui::Label::new(RichText::new(label).color(color(scheme.sub))).wrap());
            });
            line.vertical(|cell| match fact {
                Fact::Words(text, tip) => {
                    let shown = cell.add(egui::Label::new(text).wrap());
                    if let Some(tip) = tip {
                        shown.on_hover_text(tip);
                    }
                }
                Fact::Rank(text) => {
                    let text = prominent(cell, text.as_str());
                    cell.add(egui::Label::new(text).wrap());
                }
                Fact::Places(region) => places(cell, region),
            });
        });
    }
}

/// The open part of a contract: its facts first, then what it asks and its blueprints by star system.
fn detail(ui: &mut Ui, look: &Look, contract: &Contract) {
    let scheme = look.scheme;
    let accent = color(scheme.accent);
    widgets::list_frame(ui, scheme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.visuals_mut().override_text_color = Some(color(scheme.fg));
        show_facts(ui, scheme, &facts(look, contract));
        ui.add_space(6.0);
        ui.label(RichText::new(t("s_af_was_tun")).color(accent));
        match &contract.description {
            Some(raw) => {
                ui.add(egui::Label::new(description_text(raw)).wrap());
                if names_places(raw) {
                    ui.add(egui::Label::new(sub(scheme, t("s_af_orte_spaeter"))).wrap());
                }
            }
            None => {
                ui.add(egui::Label::new(sub(scheme, t("s_af_keine_beschreibung"))).wrap());
            }
        }
        if let Some(title) = &contract.title
            && crate::links::leads(ui.ctx(), crate::links::Kind::Contract, title)
        {
            ui.horizontal_wrapped(|line| {
                let kinds = [crate::links::Kind::Contract];
                crate::links::name_link_text(line, &kinds, title, RichText::new(t("s_af_zum_auftrag")), None);
            });
        }
        for (system, names) in contract.blueprint_groups(look.system) {
            ui.add_space(6.0);
            blueprints(ui, look, system, &names);
        }
    });
}

/// The blueprints of one star system, [`BLUEPRINT_COLUMNS`] side by side.
fn blueprints(ui: &mut Ui, look: &Look, system: Option<&str>, names: &[&str]) {
    let scheme = look.scheme;
    let count_of = |n: usize| Arg::Text(count(n as i64));
    let place = system.map_or_else(|| t("s_af_bauplaene"), |s| tf("s_af_bauplaene_in", &[("system", Arg::from(s))]));
    let head = match look.stock {
        Some(have) => {
            let owned = names.iter().filter(|name| owns(have, name)).count();
            let values = [("n", count_of(owned)), ("total", count_of(names.len()))];
            format!("{place}: {}", tf("s_af_habe_von", &values))
        }
        None => format!("{place}: {}", count(names.len() as i64)),
    };
    ui.label(RichText::new(head).color(color(scheme.accent)));
    let width = (ui.available_width() - COLUMN_GAP * (BLUEPRINT_COLUMNS - 1) as f32) / BLUEPRINT_COLUMNS as f32;
    for line in names.chunks(BLUEPRINT_COLUMNS) {
        ui.horizontal_top(|row| {
            row.spacing_mut().item_spacing.x = COLUMN_GAP;
            for name in line {
                row.allocate_ui_with_layout(egui::vec2(width, 0.0), egui::Layout::top_down(egui::Align::Min), |cell| {
                    cell.set_width(width);
                    blueprint(cell, look, name);
                });
            }
        });
    }
}

/// One blueprint: whether it is owned, and its name as a link into the blueprint list.
fn blueprint(ui: &mut Ui, look: &Look, name: &str) {
    let scheme = look.scheme;
    let owned = look.stock.map(|have| owns(have, name));
    ui.horizontal_top(|line| {
        line.spacing_mut().item_spacing.x = 4.0;
        if let Some(owned) = owned {
            let (icon, tint, word) = if owned {
                ("check", IconTint::Highlight, "filter_habe")
            } else {
                ("circle", IconTint::Normal, "filter_fehlt")
            };
            if let Some(image) = crate::icons::themed(icon, scheme, tint, 12.0) {
                line.add(image.alt_text(t(word))).on_hover_text(t(word));
            }
        }
        let shade = color(if owned == Some(true) { scheme.accent } else { scheme.sub });
        let shown = RichText::new(name).small().color(shade);
        line.vertical(|text| {
            if crate::links::leads(text.ctx(), crate::links::Kind::Blueprint, name) {
                // A link keeps the colour of its state.
                text.visuals_mut().hyperlink_color = shade;
                crate::links::name_link_text(text, &[crate::links::Kind::Blueprint], name, shown, None);
            } else {
                text.add(egui::Label::new(shown).wrap());
            }
        });
    });
}

/// What the head of the list hands to its rows: the contracts that pass, by their places, and the least widths
/// of the columns.
struct Arranged {
    places: Vec<usize>,
    least: Vec<f32>,
}

/// What stays above the rows: how many contracts pass and the heads of the columns.
fn list_head(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut ContractFinderState,
    stock: Option<&HashSet<String>>,
) -> Arranged {
    let total = state.finder.contracts.len();
    let places = state.arranged_places(stock).to_vec();
    let line = match &state.view.giver {
        Some(giver) => {
            let of_giver = state.finder.contracts.iter().filter(|c| c.giver.as_ref() == Some(giver)).count();
            tf(
                "s_af_zahl_von",
                &[
                    ("shown", Arg::Text(count(places.len() as i64))),
                    ("total", Arg::Text(count(of_giver as i64))),
                    ("giver", Arg::from(giver.as_str())),
                ],
            )
        }
        None => tf(
            "s_af_zahl",
            &[("shown", Arg::Text(count(places.len() as i64))), ("total", Arg::Text(count(total as i64)))],
        ),
    };
    ui.label(sub(scheme, line));
    ui.add_space(4.0);
    let mut least = Vec::new();
    if !places.is_empty() {
        least = state.least_widths(ui, &places, stock);
        sort_heads(ui, scheme, state, &least);
    }
    Arranged { places, least }
}

/// The contracts shown and the button for more.
fn rows(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut ContractFinderState,
    stock: Option<&HashSet<String>>,
    Arranged { places, least }: Arranged,
) {
    if places.is_empty() {
        widgets::hint(ui, scheme, &t("s_af_keine_treffer"));
        return;
    }
    let mut toggled = None;
    let latest = state.choices.patches.first().map(|(version, _)| version.as_str());
    let look = Look { scheme, ships: &state.finder.ships, stock, system: state.view.system.as_deref(), latest };
    for &at in places.iter().take(state.shown_rows) {
        ui.separator();
        let Some(contract) = state.finder.contracts.get(at) else { continue };
        let open = state.open.as_deref() == Some(contract.key.as_str());
        if ui.push_id(&contract.key, |ui| row(ui, &look, contract, open, &least)).inner {
            toggled = Some(contract.key.clone());
        }
        if open {
            ui.push_id(&contract.key, |ui| detail(ui, &look, contract));
        }
    }
    if let Some(key) = toggled {
        state.toggle(&key);
        ui.ctx().request_repaint();
    }
    let left = places.len().saturating_sub(state.shown_rows);
    if left > 0 {
        ui.add_space(4.0);
        let word = tf("s_af_mehr", &[("n", Arg::Int(left.min(PAGE_ROWS) as i64))]);
        if ui.add(widgets::Button::new(&word, ButtonKind::Normal, scheme)).clicked() {
            state.shown_rows += PAGE_ROWS;
        }
    }
}

/// How many blueprints are owned and a sum over their keys: another account may hold as many, but others.
fn stock_mark(stock: Option<&HashSet<String>>) -> Option<(usize, u64)> {
    use std::hash::BuildHasher;
    let build = std::hash::BuildHasherDefault::<std::collections::hash_map::DefaultHasher>::default();
    stock.map(|have| (have.len(), have.iter().fold(0, |sum, key| sum ^ build.hash_one(key))))
}

/// Draws the page "Auftragsfinder"; `stock` holds the name keys of the blueprints owned, `None` where the collection
/// cannot be read.
pub fn show_page(ui: &mut Ui, scheme: &Scheme, state: &mut ContractFinderState, stock: Option<&HashSet<String>>) {
    state.refresh(ui.input(|i| i.time));
    // What is owned decides the filter and the count of the blueprints.
    let owned = stock_mark(stock);
    if state.owned != owned {
        state.owned = owned;
        state.arranged = None;
    }
    widgets::hint(ui, scheme, &t("s_af_lead"));
    ui.add_space(6.0);
    if state.finder.contracts.is_empty() {
        widgets::empty_state(ui, scheme, "target", &t("s_af_leer"));
        widgets::hint(ui, scheme, &t("s_af_leer_h"));
        return;
    }
    widgets::card(ui, scheme, |ui| {
        ui.set_min_width(ui.available_width());
        scrolling::pinned_head(
            ui,
            scheme,
            "auftragsfinder",
            scheme.surface,
            state,
            |head, state| {
                filters(head, scheme, state, stock);
                head.add_space(GAP);
                list_head(head, scheme, state, stock)
            },
            |body, state, arranged| rows(body, scheme, state, stock, arranged),
        );
    });
    if !state.finder.version.is_empty() {
        ui.add_space(4.0);
        ui.label(sub(scheme, tf("s_af_stand", &[("version", Arg::Text(state.finder.version.clone()))])));
    }
}

mod enemy_text;

#[cfg(test)]
mod tests;
