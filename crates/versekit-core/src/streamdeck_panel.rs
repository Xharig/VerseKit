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

//! The four dials of the Stream Deck + with tabs on their field of the touch strip: the player, the tracked
//! contract, the place with the quantum travel, and the flight instruments. This module only decides what a field
//! shows from the state VerseKit gives ([`Panel`]); the plugin draws it.
//!
//! Turning the dial changes the tab, a tap on the left or right third of the field acts like turning, a tap in the
//! middle goes on to the next tab, a press changes the view of the tab. None of it is a game action: nothing here knows how to send one. A value the game does not
//! send stands as [`NONE`]; nothing is made up. The values are the ones of the telemetry catalog, by its keys.

use crate::language::{Lang, t_in};
use crate::streamdeck::{self, Action, FIELD_TELEMETRY, State};

/// What stands where the game sends no value.
pub const NONE: &str = "–";

use crate::telemetry::catalog::PLACE_SEPARATOR;

/// The most CrimeStat level the game has.
const LEVEL_MOST: i64 = 5;

/// The four dials, by what they show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Pilot,
    Contract,
    Navigation,
    Instruments,
    Ship,
    Performance,
    Verse,
    Vitals,
}

/// One tab: its id, the text key of its label and how many views a press goes through.
#[derive(Clone, Copy, Debug)]
pub struct Tab {
    pub id: &'static str,
    pub label: &'static str,
    pub views: usize,
}

const fn tab(id: &'static str, label: &'static str, views: usize) -> Tab {
    Tab { id, label, views }
}

// The player: the second view of the first tab is the ladder of the CrimeStat levels.
const PILOT: &[Tab] =
    &[tab("pilot", "sd_rg_t_pilot", 2), tab("gesetz", "sd_rg_t_gesetz", 1), tab("sitz", "sd_rg_t_sitz", 1)];
const CONTRACT: &[Tab] = &[tab("auftrag", "sd_rg_t_auftrag", 1), tab("ziel", "sd_rg_t_ziel", 1)];
// The place: the views zoom from the place itself over the middle of its chain out to the star system.
const NAVIGATION: &[Tab] = &[tab("loc", "sd_rg_t_loc", 3), tab("qt", "sd_rg_t_qt", 3)];
const SHIP: &[Tab] = &[
    tab("schiff", "sd_rg_t_schiff", 1),
    tab("abwehr", "sd_rg_t_abwehr", 1),
    tab("tank", "sd_rg_t_tank", 1),
    tab("waffen", "sd_rg_t_waffen", 1),
];
const PERFORMANCE: &[Tab] = &[
    tab("fps", "sd_rg_t_fps", 1),
    tab("last", "sd_rg_t_last", 1),
    tab("netz", "sd_rg_t_netz", 1),
    tab("spiel", "sd_rg_t_spiel", 1),
];
const VERSE: &[Tab] = &[
    tab("konto", "sd_rg_t_konto", 1),
    tab("exec", "sd_rg_t_exec", 1),
    tab("raffinerie", "sd_rg_t_raffinerie", 1),
    tab("bereit", "sd_rg_t_bereit", 1),
];
const VITALS: &[Tab] = &[
    tab("all", "sd_rg_t_all", 1),
    tab("o2", "sd_rg_t_vitals_o2", 1),
    tab("food", "sd_rg_t_vitals_food", 1),
    tab("temp", "sd_rg_t_vitals_temp", 1),
];
const INSTRUMENTS: &[Tab] = &[
    tab("all", "sd_rg_t_all", 1),
    tab("hdg", "sd_rg_t_hdg", 1),
    tab("spd", "sd_rg_t_spd", 1),
    tab("alt", "sd_rg_t_alt", 1),
    tab("atm", "sd_rg_t_atm", 1),
    tab("g", "sd_rg_t_g", 1),
];

impl Kind {
    /// The kind of dial an action is; `None` for any other action.
    pub fn of(action: Action) -> Option<Kind> {
        match action {
            Action::Pilot => Some(Kind::Pilot),
            Action::ContractCard => Some(Kind::Contract),
            Action::Navigation => Some(Kind::Navigation),
            Action::Instruments => Some(Kind::Instruments),
            Action::ShipCard => Some(Kind::Ship),
            Action::Performance => Some(Kind::Performance),
            Action::VerseCard => Some(Kind::Verse),
            Action::Vitals => Some(Kind::Vitals),
            _ => None,
        }
    }

    /// The tabs of the dial, left to right.
    pub fn tabs(self) -> &'static [Tab] {
        match self {
            Kind::Pilot => PILOT,
            Kind::Contract => CONTRACT,
            Kind::Navigation => NAVIGATION,
            Kind::Instruments => INSTRUMENTS,
            Kind::Ship => SHIP,
            Kind::Performance => PERFORMANCE,
            Kind::Verse => VERSE,
            Kind::Vitals => VITALS,
        }
    }

    /// How many views the tab `tab` has (at least 1).
    pub fn views(self, tab: usize) -> usize {
        self.tabs().get(tab).map_or(1, |t| t.views).max(1)
    }
}

/// The tab under a tap at `x` on a field `width` wide that carries `count` tabs side by side; a tap outside the
/// field counts at its nearest end.
pub fn tab_at(x: f64, width: f64, count: usize) -> usize {
    if count == 0 || width <= 0.0 || !x.is_finite() || x <= 0.0 {
        return 0;
    }
    ((x / width * count as f64) as usize).min(count - 1)
}

/// What one field shows: the labels of the tabs, the one chosen, and its body.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub tabs: Vec<String>,
    pub active: usize,
    pub body: Body,
}

/// What stands below the tabs.
#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    /// One large value under a small caption, a line below it or a bar, and a row of choices (the one in use marked).
    Big(Big),
    /// The CrimeStat shield with its stars, and the word at it from level 1.
    Shield { level: u8, caption: String, word: Option<String> },
    /// A small caption, a text in two lines at most, and a line below it.
    Card { caption: String, text: String, line: Option<String>, goals: Option<(u32, u32)> },
    /// Up to four rows of a name and its value.
    Rows(Vec<(String, String)>),
    /// Up to six cells of an abbreviation and a value, two by three.
    Grid(Vec<(String, String)>),
    /// A name written large with up to four short values in a row below it.
    Named { name: String, cells: Vec<(String, String)> },
    /// A calm note where there is nothing to show.
    Quiet(String),
}

/// The large value of a field.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Big {
    pub caption: String,
    pub value: String,
    pub line: Option<String>,
    /// A share (0 to 1) as a bar.
    pub bar: Option<f32>,
    /// The choices a press goes through, written small.
    pub picks: Vec<String>,
    pub picked: usize,
    /// The CrimeStat level to show as the shield of the game at the right.
    pub crime: Option<u8>,
}

/// The way of a quantum travel so far, to show how far it has come: the farthest distance seen to the destination.
#[derive(Clone, Debug, Default)]
pub struct Travel {
    destination: String,
    farthest: f64,
}

impl Travel {
    /// Takes a look at the destination and the distance left; gives the share of the way done (0 to 1) where the
    /// way is known. A new destination starts anew, a longer distance (a new leg) too.
    pub fn follow(&mut self, destination: Option<&str>, distance: Option<f64>) -> Option<f32> {
        let destination = destination.unwrap_or("");
        if self.destination != destination {
            self.destination = destination.to_string();
            self.farthest = 0.0;
        }
        let distance = distance.filter(|d| d.is_finite() && *d >= 0.0)?;
        if distance > self.farthest {
            self.farthest = distance;
        }
        (self.farthest > 0.0).then(|| (1.0 - distance / self.farthest).clamp(0.0, 1.0) as f32)
    }
}

/// The value `key` as the telemetry writes it short, or [`NONE`].
fn shown(state: &State, key: &str) -> String {
    streamdeck::telemetry_of(state, key)
        .map(|(text, _)| text)
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| NONE.to_string())
}

/// The value `key` as text, where the game sends it.
fn text_of(state: &State, key: &str) -> Option<String> {
    streamdeck::telemetry_of(state, key).map(|(text, _)| text).filter(|t| !t.trim().is_empty())
}

/// The CrimeStat level of the state, 0 to 5, where the game sends one.
fn crime_level(state: &State) -> Option<u8> {
    streamdeck::telemetry_number(state, "straftat").map(|n| (n.round() as i64).clamp(0, LEVEL_MOST) as u8)
}

/// The names of the place, from the first (the star system) to the last (the place itself).
fn place_parts(state: &State) -> Vec<String> {
    streamdeck::telemetry_whole(state, "ort")
        .filter(|text| !text.trim().is_empty())
        .map(|text| text.split(PLACE_SEPARATOR).map(str::trim).filter(|p| !p.is_empty()).map(String::from).collect())
        .unwrap_or_default()
}

/// "done/total" of a progress text as a share; `None` for any other text or a total of 0.
fn progress_share(text: &str) -> Option<f32> {
    let (done, total) = text.split_once('/')?;
    let (done, total): (f32, f32) = (done.trim().parse().ok()?, total.trim().parse().ok()?);
    (total > 0.0).then(|| (done / total).clamp(0.0, 1.0))
}

/// "done/total" of a progress text as the two numbers; `None` for any other text or a total of 0.
fn goals_of(text: &str) -> Option<(u32, u32)> {
    let (done, total) = text.split_once('/')?;
    let (done, total): (u32, u32) = (done.trim().parse().ok()?, total.trim().parse().ok()?);
    (total > 0).then_some((done.min(total), total))
}

fn big(caption: impl Into<String>, value: String) -> Big {
    Big { caption: caption.into(), value, ..Big::default() }
}

fn row(lang: Lang, key: &str, value: String) -> (String, String) {
    (t_in(lang, key), value)
}

/// What the field of a dial of `kind` shows with its tab `tab` and its view `view` (both held to what exist).
/// `travel` follows the quantum travel between two calls.
pub fn build(kind: Kind, tab: usize, view: usize, state: Option<&State>, lang: Lang, travel: &mut Travel) -> Panel {
    let tabs = kind.tabs();
    let tab = tab.min(tabs.len() - 1);
    let view = view % kind.views(tab);
    let labels = tabs.iter().map(|t| t_in(lang, t.label)).collect();
    // The dial of VerseKit has things to show without the telemetry of the game (the hangar, the refinery).
    let Some(state) = state.filter(|s| kind == Kind::Verse || s.get(FIELD_TELEMETRY).is_some()) else {
        return Panel { tabs: labels, active: tab, body: Body::Quiet(t_in(lang, "sd_rg_keine_telemetrie")) };
    };
    let body = match (kind, tabs[tab].id) {
        (Kind::Pilot, "pilot") => pilot(state, view, lang),
        (Kind::Pilot, "gesetz") => Body::Rows(vec![
            row(lang, "sd_rg_hoheitsgebiet", shown(state, "hoheitsgebiet")),
            row(lang, "sd_rg_schutzzone", shown(state, "schutzzone")),
        ]),
        (Kind::Pilot, _) => Body::Rows(vec![
            row(lang, "sd_rg_sitz", shown(state, "sitz")),
            row(lang, "sd_rg_rolle", shown(state, "rolle")),
            row(lang, "sd_rg_arbeitsmodus", shown(state, "arbeitsmodus")),
        ]),
        (Kind::Contract, id) => contract(state, id, view, lang),
        (Kind::Navigation, "loc") => location(state, view, lang),
        (Kind::Navigation, _) => quantum(state, view, lang, travel),
        (Kind::Instruments, id) => instruments(state, id, view, lang),
        (Kind::Ship, id) => ship(state, id, view, lang),
        (Kind::Performance, id) => performance(state, id, lang),
        (Kind::Verse, id) => verse(state, id, lang),
        (Kind::Vitals, id) => vitals(state, id, lang),
    };
    Panel { tabs: labels, active: tab, body }
}

/// The ship: its overview, the defence (shields and countermeasures), the tanks, the weapons.
fn ship(state: &State, tab: &str, view: usize, lang: Lang) -> Body {
    match (tab, view) {
        ("schiff", _) => Body::Named {
            name: shown(state, "schiff_klasse"),
            cells: vec![
                (t_in(lang, "sd_rg_k_schilde"), shown(state, "schilde")),
                (t_in(lang, "sd_rg_k_huelle"), shown(state, "zustand")),
                (t_in(lang, "sd_rg_k_wasserstoff"), shown(state, "wasserstoff")),
                (t_in(lang, "sd_rg_k_quantum"), shown(state, "quantum")),
            ],
        },
        ("abwehr", 0) => {
            let mut out = big(t_in(lang, "sd_rg_schilde"), shown(state, "schilde"));
            out.bar = streamdeck::telemetry_of(state, "schilde").and_then(|(_, share)| share).map(|s| s as f32);
            out.line = text_of(state, "schild_schwaechste")
                .map(|weakest| format!("{} {weakest}", t_in(lang, "sd_rg_schwaechste")));
            Body::Big(out)
        }
        ("abwehr", _) => Body::Rows(vec![
            row(lang, "sd_rg_schwaechste", shown(state, "schild_schwaechste")),
            row(lang, "sd_rg_taeuschkoerper", shown(state, "taeuschkoerper")),
            row(lang, "sd_rg_stoerkoerper", shown(state, "stoerer")),
        ]),
        ("tank", _) => {
            let mut out = big(t_in(lang, "sd_rg_wasserstoff"), shown(state, "wasserstoff"));
            out.bar = streamdeck::telemetry_of(state, "wasserstoff").and_then(|(_, share)| share).map(|s| s as f32);
            out.line = text_of(state, "quantum").map(|fuel| format!("{} {fuel}", t_in(lang, "sd_rg_quantum")));
            Body::Big(out)
        }
        _ => Body::Rows(vec![
            row(lang, "sd_rg_waffen_bereit", shown(state, "waffen_bereit")),
            row(lang, "sd_rg_taeuschkoerper", shown(state, "taeuschkoerper")),
            row(lang, "sd_rg_stoerkoerper", shown(state, "stoerer")),
        ]),
    }
}

/// How the game runs; the readings come only with the debug information of the game, so without them a note says so.
fn performance(state: &State, tab: &str, lang: Lang) -> Body {
    if text_of(state, "fps").is_none() && text_of(state, "ping").is_none() {
        return Body::Quiet(t_in(lang, "sd_rg_ohne_debug"));
    }
    match tab {
        "fps" => {
            let mut out = big(t_in(lang, "sd_rg_t_fps"), shown(state, "fps"));
            out.line = text_of(state, "server_fps").map(|fps| format!("{} {fps}", t_in(lang, "sd_rg_server")));
            Body::Big(out)
        }
        "last" => Body::Rows(vec![
            row(lang, "sd_rg_hauptthread", shown(state, "hauptthread")),
            row(lang, "sd_rg_renderthread", shown(state, "renderthread")),
            row(lang, "sd_rg_grafikzeit", shown(state, "grafikzeit")),
        ]),
        "netz" => Body::Rows(vec![
            row(lang, "sd_rg_ping", shown(state, "ping")),
            row(lang, "sd_rg_paketverlust", shown(state, "paketverlust")),
            row(lang, "sd_rg_server", shown(state, "server_fps")),
            row(lang, "sd_rg_ruckler", shown(state, "server_ruckler")),
        ]),
        _ => Body::Rows(vec![
            row(lang, "sd_rg_server_min", shown(state, "server_bildzeit_min")),
            row(lang, "sd_rg_server_max", shown(state, "server_bildzeit_max")),
        ]),
    }
}

/// VerseKit itself: the balance, the executive hangar, the refinery, whether all is ready.
fn verse(state: &State, tab: &str, lang: Lang) -> Body {
    match tab {
        "konto" => Body::Big(big(t_in(lang, "sd_rg_t_konto"), shown(state, "konto"))),
        "exec" => match state.get("contested") {
            Some(cycle) if cycle["sekunden"].is_u64() => {
                let open = cycle["offen"].as_bool() == Some(true);
                let mut out =
                    big(t_in(lang, "sd_rg_t_exec"), streamdeck::clock(cycle["sekunden"].as_u64().unwrap_or_default()));
                out.line = Some(t_in(lang, if open { "sd_z_offen" } else { "sd_z_zu" }));
                Body::Big(out)
            }
            _ => Body::Quiet(t_in(lang, "sd_rg_kein_exec")),
        },
        "raffinerie" => match state.get("raffinerie") {
            Some(refinery) if refinery["anzahl"].as_u64().is_some_and(|n| n > 0) => {
                let (count, done) =
                    (refinery["anzahl"].as_u64().unwrap_or(0), refinery["fertig"].as_u64().unwrap_or(0));
                let mut out = big(t_in(lang, "sd_rg_t_raffinerie"), format!("{done}/{count}"));
                out.line = refinery["naechste"].as_u64().map(streamdeck::clock);
                Body::Big(out)
            }
            _ => Body::Quiet(t_in(lang, "sd_rg_keine_raffinerie")),
        },
        _ => {
            let status = state.get("status");
            let runs = status.and_then(|s| s["spiel_laeuft"].as_bool());
            let log = status.and_then(|s| s["log_ok"].as_bool());
            let word = |ok: Option<bool>| match ok {
                Some(true) => t_in(lang, "sd_z_an"),
                Some(false) => t_in(lang, "sd_z_aus"),
                None => NONE.to_string(),
            };
            Body::Rows(vec![
                row(lang, "sd_rg_spiel_laeuft", word(runs)),
                row(lang, "sd_rg_log_ok", word(log)),
                row(lang, "sd_rg_telemetrie_da", word(Some(state.get(FIELD_TELEMETRY).is_some()))),
            ])
        }
    }
}

fn pilot(state: &State, view: usize, lang: Lang) -> Body {
    let level = crime_level(state);
    let word = |level: u8| (level >= 1).then(|| t_in(lang, "sd_rg_gesucht"));
    if view == 0 {
        // The name of the player, and under it the CrimeStat level where the game sends one.
        let mut value = big("", shown(state, "spielername"));
        value.line = level.map(|level| format!("{} {level}", t_in(lang, "sd_rg_cs")));
        value.crime = level;
        return Body::Big(value);
    }
    match (level, view) {
        (Some(level), 1) => Body::Shield { level, caption: t_in(lang, "sd_rg_crimestat"), word: word(level) },
        // The ladder of the levels: the ones reached filled, the others empty; nothing is filled without a level.
        (Some(level), _) => Body::Grid(
            (1..=LEVEL_MOST as u8)
                .map(|step| {
                    (format!("{} {step}", t_in(lang, "sd_rg_stufe")), if step <= level { "●" } else { "○" }.to_string())
                })
                .collect(),
        ),
        (None, _) => Body::Quiet(t_in(lang, "sd_rg_kein_crimestat")),
    }
}

fn contract(state: &State, tab: &str, view: usize, lang: Lang) -> Body {
    let Some(title) = text_of(state, "auftrag") else { return Body::Quiet(t_in(lang, "sd_rg_kein_auftrag")) };
    let client = text_of(state, "auftrag_geber");
    let left = text_of(state, "auftrag_restzeit");
    if tab == "ziel" {
        let progress = text_of(state, "auftrag_fortschritt");
        return Body::Card {
            caption: t_in(lang, "sd_rg_ziel"),
            text: text_of(state, "auftrag_ziel").unwrap_or_else(|| NONE.to_string()),
            goals: progress.as_deref().and_then(goals_of),
            line: progress,
        };
    }
    if view == 0 {
        return Body::Card {
            caption: client.unwrap_or_else(|| t_in(lang, "sd_rg_auftrag")),
            text: title,
            goals: text_of(state, "auftrag_fortschritt").as_deref().and_then(goals_of),
            line: Some(match left {
                Some(time) => format!("{} {time}", t_in(lang, "sd_rg_restzeit")),
                None => t_in(lang, "sd_rg_keine_frist"),
            }),
        };
    }
    let mut value = big(t_in(lang, "sd_rg_restzeit"), left.clone().unwrap_or_else(|| NONE.to_string()));
    value.line = Some(if left.is_some() { client.unwrap_or(title) } else { t_in(lang, "sd_rg_keine_frist") });
    Body::Big(value)
}

fn location(state: &State, view: usize, lang: Lang) -> Body {
    let parts = place_parts(state);
    let (system, place) = (parts.first().cloned(), parts.last().cloned());
    // Zoom: the place itself, the middle of its chain (the game names no kinds, so the middle is by depth), the system.
    let middle = (parts.len() > 2).then(|| parts[parts.len() / 2].clone());
    let (caption, value, line) = match view {
        0 => ("sd_rg_ort", place.clone(), system.filter(|_| parts.len() > 1)),
        1 if middle.is_some() => ("sd_rg_umgebung", middle, place.filter(|_| parts.len() > 1)),
        _ => ("sd_rg_sternsystem", system, place.filter(|_| parts.len() > 1)),
    };
    let mut out = big(t_in(lang, caption), value.unwrap_or_else(|| NONE.to_string()));
    out.line = line;
    Body::Big(out)
}

fn quantum(state: &State, view: usize, lang: Lang, travel: &mut Travel) -> Body {
    let destination = text_of(state, "quantum_ziel");
    let share = travel.follow(destination.as_deref(), streamdeck::telemetry_number(state, "quantum_strecke"));
    let picks = ["ETA", "DST", "SPD"].map(String::from).to_vec();
    let value = match view {
        0 => shown(state, "quantum_ankunft"),
        1 => shown(state, "quantum_strecke"),
        _ => shown(state, "tempo"),
    };
    let mut out = big(destination.unwrap_or_else(|| t_in(lang, "sd_rg_kein_ziel")), value);
    out.bar = share;
    out.picks = picks;
    out.picked = view.min(2);
    Body::Big(out)
}

fn instruments(state: &State, tab: &str, view: usize, lang: Lang) -> Body {
    let first = |keys: &[&str]| keys.iter().find_map(|k| text_of(state, k)).unwrap_or_else(|| NONE.to_string());
    match (tab, view) {
        ("all", _) => Body::Grid(vec![
            (t_in(lang, "sd_rg_t_spd"), shown(state, "tempo")),
            (t_in(lang, "sd_rg_t_hdg"), shown(state, "kurs")),
            (t_in(lang, "sd_rg_t_alt"), first(&["hoehe", "radarhoehe"])),
            (t_in(lang, "sd_rg_t_vs"), shown(state, "steigrate")),
            (t_in(lang, "sd_rg_t_atm"), shown(state, "dichte")),
            (t_in(lang, "sd_rg_t_g"), shown(state, "g_kraft")),
        ]),
        ("hdg", _) => {
            let mut out = big(t_in(lang, "sd_rg_t_hdg"), shown(state, "kurs"));
            out.line = streamdeck::telemetry_direction(state, "kurs");
            Body::Big(out)
        }
        ("spd", _) => Body::Big(big(t_in(lang, "sd_rg_t_spd"), shown(state, "tempo"))),
        ("alt", 0) => {
            let mut out = big(t_in(lang, "sd_rg_t_alt"), first(&["hoehe", "radarhoehe"]));
            out.line = text_of(state, "steigrate").map(|rate| format!("{} {rate}", t_in(lang, "sd_rg_t_vs")));
            Body::Big(out)
        }
        ("alt", _) => Body::Rows(vec![
            (t_in(lang, "sd_rg_t_alt"), shown(state, "hoehe")),
            (t_in(lang, "sd_rg_radar"), shown(state, "radarhoehe")),
            (t_in(lang, "sd_rg_t_vs"), shown(state, "steigrate")),
        ]),
        ("atm", 0) => Body::Big(big(t_in(lang, "sd_rg_dichte"), shown(state, "dichte"))),
        ("atm", _) => Body::Rows(vec![
            row(lang, "sd_rg_aussen", shown(state, "aussentemperatur")),
            row(lang, "sd_rg_druck", shown(state, "druck")),
            row(lang, "sd_rg_atemluft", shown(state, "atemluft")),
        ]),
        (_, 0) => {
            let mut out = big(t_in(lang, "sd_rg_t_g"), shown(state, "g_kraft"));
            out.line = text_of(state, "g_hoechst").map(|most| format!("{} {most}", t_in(lang, "sd_rg_hoechst")));
            Body::Big(out)
        }
        _ => Body::Rows(vec![
            (t_in(lang, "sd_rg_t_g"), shown(state, "g_kraft")),
            row(lang, "sd_rg_hoechst", shown(state, "g_hoechst")),
            row(lang, "sd_rg_schwerkraft", shown(state, "schwerkraft")),
        ]),
    }
}

/// The share of a need (oxygen, hunger, thirst) below which it counts as critical.
const VITAL_CRITICAL: f64 = 0.15;

/// The needs of the body that carry a share, with the tab that shows them.
const VITAL_NEEDS: [(&str, usize); 3] = [("sauerstoff", 1), ("hunger", 2), ("durst", 2)];

/// The tab of the dial of the body a critical value sends it to: the first need under [`VITAL_CRITICAL`]; `None`
/// when every value is fine or the game sends none (a missing value is never critical).
pub fn vitals_critical_tab(state: &State) -> Option<usize> {
    VITAL_NEEDS.iter().find_map(|(key, tab)| {
        let share = streamdeck::telemetry_of(state, key).and_then(|(_, share)| share)?;
        (share < VITAL_CRITICAL).then_some(*tab)
    })
}

/// The body: the overview, oxygen with its bar, hunger and thirst, the temperatures. A value the game does not send
/// stands as a dash.
fn vitals(state: &State, tab: &str, lang: Lang) -> Body {
    let bar_of = |key: &str| streamdeck::telemetry_of(state, key).and_then(|(_, share)| share).map(|s| s as f32);
    match tab {
        "o2" => {
            let mut out = big(t_in(lang, "sd_rg_sauerstoff"), shown(state, "sauerstoff"));
            out.bar = bar_of("sauerstoff");
            out.line = text_of(state, "atemluft").map(|air| format!("{} {air}", t_in(lang, "sd_rg_atemluft")));
            Body::Big(out)
        }
        "food" => Body::Rows(vec![
            row(lang, "sd_rg_hunger", shown(state, "hunger")),
            row(lang, "sd_rg_durst", shown(state, "durst")),
        ]),
        "temp" => Body::Rows(vec![
            row(lang, "sd_rg_koerper", shown(state, "koerpertemperatur")),
            row(lang, "sd_rg_aussen", shown(state, "aussentemperatur")),
            row(lang, "sd_rg_strahlung", shown(state, "strahlung")),
        ]),
        _ => Body::Grid(vec![
            (t_in(lang, "sd_rg_gesundheit"), shown(state, "gesundheit")),
            (t_in(lang, "sd_rg_sauerstoff"), shown(state, "sauerstoff")),
            (t_in(lang, "sd_rg_hunger"), shown(state, "hunger")),
            (t_in(lang, "sd_rg_durst"), shown(state, "durst")),
            (t_in(lang, "sd_rg_koerper"), shown(state, "koerpertemperatur")),
            (t_in(lang, "sd_rg_puls"), shown(state, "puls")),
        ]),
    }
}

/// The share of a progress text of a contract (`2/5`), for a bar; public for the field of the plugin.
pub fn share_of_progress(text: &str) -> Option<f32> {
    progress_share(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A state with the telemetry values of the list `(key, short text, number)`.
    fn state_with(values: &[(&str, &str, Option<f64>)]) -> State {
        let mut map = serde_json::Map::new();
        for (key, text, number) in values {
            map.insert((*key).to_string(), json!({"kurz": text, "wert": text, "zahl": number, "anteil": null}));
        }
        State::parse(&json!({"version": streamdeck::PROTOCOL, "rev": 1, FIELD_TELEMETRY: map}).to_string())
            .expect("state")
    }

    /// A state with the needs of the body `(key, short text, share)`.
    fn needs(values: &[(&str, &str, Option<f64>)]) -> State {
        let mut map = serde_json::Map::new();
        for (key, text, share) in values {
            map.insert((*key).to_string(), json!({"kurz": text, "wert": text, "zahl": null, "anteil": share}));
        }
        State::parse(&json!({"version": streamdeck::PROTOCOL, "rev": 1, FIELD_TELEMETRY: map}).to_string())
            .expect("state")
    }

    #[test]
    fn a_need_under_the_limit_sends_the_dial_of_the_body_to_its_tab() {
        let fine = |key: &'static str| (key, "50 %", Some(0.5));
        assert_eq!(vitals_critical_tab(&needs(&[fine("sauerstoff"), fine("hunger"), fine("durst")])), None);
        assert_eq!(vitals_critical_tab(&needs(&[("sauerstoff", "10 %", Some(0.1)), fine("hunger")])), Some(1));
        assert_eq!(vitals_critical_tab(&needs(&[fine("sauerstoff"), ("hunger", "5 %", Some(0.05))])), Some(2));
        assert_eq!(vitals_critical_tab(&needs(&[("durst", "14 %", Some(0.14))])), Some(2));
        // The limit itself is not critical, and a need the game does not send never is.
        assert_eq!(vitals_critical_tab(&needs(&[("sauerstoff", "15 %", Some(0.15))])), None);
        assert_eq!(vitals_critical_tab(&needs(&[("sauerstoff", "—", None)])), None);
        assert_eq!(vitals_critical_tab(&needs(&[])), None);
    }

    #[test]
    fn the_dial_of_the_body_shows_a_dash_for_what_the_game_does_not_send() {
        let state = needs(&[("sauerstoff", "80 %", Some(0.8))]);
        let panel = build(Kind::Vitals, 0, 0, Some(&state), Lang::De, &mut Travel::default());
        let Body::Grid(cells) = panel.body else { panic!("the overview is a grid") };
        let shown = |label: &str| cells.iter().find(|(l, _)| l == label).map(|(_, v)| v.as_str());
        assert_eq!(shown("Sauerstoff"), Some("80 %"));
        assert_eq!(shown("Hunger"), Some(NONE));
        assert_eq!(shown("Puls"), Some(NONE));
        let panel = build(Kind::Vitals, 1, 0, Some(&state), Lang::En, &mut Travel::default());
        let Body::Big(big) = panel.body else { panic!("oxygen is one large value") };
        assert_eq!((big.caption.as_str(), big.value.as_str(), big.bar), ("Oxygen", "80 %", Some(0.8)));
    }

    fn full() -> State {
        state_with(&[
            ("spielername", "Xharig", None),
            ("straftat", "3", Some(3.0)),
            ("hoheitsgebiet", "UEE", None),
            ("schutzzone", "Ja", None),
            ("sitz", "Pilot", None),
            ("rolle", "Pilot", None),
            ("arbeitsmodus", "Flug", None),
            ("ort", "Stanton › Hurston › Lorville", None),
            ("auftrag", "Fracht nach Lorville", None),
            ("auftrag_geber", "Covalex", None),
            ("auftrag_ziel", "Ware abholen", None),
            ("auftrag_fortschritt", "2/5", None),
            ("auftrag_restzeit", "12:30 min", Some(750.0)),
            ("quantum_ziel", "Lorville", None),
            ("quantum_ankunft", "1:20 min", Some(80.0)),
            ("quantum_strecke", "50 km", Some(50_000.0)),
            ("tempo", "180 m/s", Some(180.0)),
            ("kurs", "123°", Some(123.0)),
            ("hoehe", "2.400 m", Some(2400.0)),
            ("radarhoehe", "1.900 m", Some(1900.0)),
            ("steigrate", "4 m/s", Some(4.0)),
            ("dichte", "0,12 kg/m³", Some(0.12)),
            ("g_kraft", "1,10 G", Some(1.1)),
            ("g_hoechst", "2,40 G", Some(2.4)),
            ("schwerkraft", "0,90 G", Some(0.9)),
            ("aussentemperatur", "-3,0 °C", Some(-3.0)),
            ("druck", "0,80 atm", Some(0.8)),
            ("atemluft", "Ja", None),
        ])
    }

    fn all_panels(state: Option<&State>, lang: Lang) -> Vec<(Kind, usize, usize, Panel)> {
        let mut out = Vec::new();
        for kind in [Kind::Pilot, Kind::Contract, Kind::Navigation, Kind::Instruments] {
            for tab in 0..kind.tabs().len() {
                for view in 0..kind.views(tab) {
                    out.push((kind, tab, view, build(kind, tab, view, state, lang, &mut Travel::default())));
                }
            }
        }
        out
    }

    fn texts(body: &Body) -> Vec<String> {
        match body {
            Body::Big(b) => {
                [vec![b.caption.clone(), b.value.clone()], b.line.clone().into_iter().collect(), b.picks.clone()]
                    .concat()
            }
            Body::Shield { caption, word, .. } => [caption.clone()].into_iter().chain(word.clone()).collect(),
            Body::Card { caption, text, line, .. } => {
                [caption.clone(), text.clone()].into_iter().chain(line.clone()).collect()
            }
            Body::Rows(rows) | Body::Grid(rows) => rows.iter().flat_map(|(a, b)| [a.clone(), b.clone()]).collect(),
            Body::Named { name, cells } => {
                [name.clone()].into_iter().chain(cells.iter().flat_map(|(a, b)| [a.clone(), b.clone()])).collect()
            }
            Body::Quiet(text) => vec![text.clone()],
        }
    }

    #[test]
    fn the_four_dials_have_the_tabs_of_the_model() {
        let ids = |kind: Kind| kind.tabs().iter().map(|t| t.id).collect::<Vec<_>>();
        assert_eq!(ids(Kind::Pilot), ["pilot", "gesetz", "sitz"]);
        assert_eq!(ids(Kind::Contract), ["auftrag", "ziel"]);
        assert_eq!(ids(Kind::Navigation), ["loc", "qt"]);
        assert_eq!(ids(Kind::Instruments), ["all", "hdg", "spd", "alt", "atm", "g"]);
        assert_eq!(Kind::Navigation.views(1), 3, "ETA, DST and SPD");
        for action in Action::ALL {
            assert_eq!(Kind::of(action).is_some(), action.is_panel(), "{}", action.id());
        }
    }

    #[test]
    fn every_tab_and_view_shows_its_values_in_both_languages() {
        for lang in [Lang::De, Lang::En] {
            let state = full();
            let all = all_panels(Some(&state), lang);
            assert!(all.len() >= 12);
            for (kind, tab, view, panel) in &all {
                let place = format!("{kind:?} {tab} {view} {lang:?}");
                assert_eq!(panel.tabs.len(), kind.tabs().len(), "{place}");
                assert!(panel.tabs.iter().all(|t| !t.is_empty() && !t.contains("sd_rg_")), "{place}: {:?}", panel.tabs);
                // The name of the player stands without a caption; every other text is written.
                let pilot_name = matches!(kind, Kind::Pilot) && *view == 0;
                for text in texts(&panel.body) {
                    assert!(
                        (pilot_name || !text.is_empty()) && !text.contains("sd_rg_") && !text.contains('{'),
                        "{place}: {text:?}"
                    );
                }
                assert!(!matches!(panel.body, Body::Quiet(_)), "{place}: a full state shows values");
                assert!(!texts(&panel.body).iter().any(|t| t == NONE), "{place}: nothing missing in a full state");
            }
        }
    }

    #[test]
    fn what_the_game_does_not_send_is_a_dash_and_nothing_is_made_up() {
        let empty = state_with(&[("tempo", "180 m/s", Some(180.0))]);
        let all = all_panels(Some(&empty), Lang::En);
        let mut dashes = 0;
        for (kind, tab, view, panel) in &all {
            let found = texts(&panel.body);
            // Only the speed is there; no other number or name shows.
            for text in &found {
                assert!(
                    !text.chars().any(|c| c.is_ascii_digit())
                        || text.contains("180")
                        || ["ETA", "DST", "SPD"].contains(&text.as_str()),
                    "{kind:?} {tab} {view}: {text}"
                );
            }
            dashes += found.iter().filter(|t| *t == NONE).count();
        }
        assert!(dashes > 10, "the gaps stand as a dash: {dashes}");
        // No contract: a calm note, on both tabs.
        for tab in 0..2 {
            let panel = build(Kind::Contract, tab, 0, Some(&empty), Lang::En, &mut Travel::default());
            assert_eq!(panel.body, Body::Quiet(t_in(Lang::En, "sd_rg_kein_auftrag")));
        }
        // No telemetry at all, or no state: a note, the tabs stay.
        let none = build(Kind::Pilot, 1, 0, None, Lang::De, &mut Travel::default());
        assert_eq!(none.body, Body::Quiet(t_in(Lang::De, "sd_rg_keine_telemetrie")));
        assert_eq!((none.tabs.len(), none.active), (3, 1));
    }

    #[test]
    fn the_pilot_shows_the_name_and_a_shield_with_the_word_from_level_one() {
        let state = full();
        let name = build(Kind::Pilot, 0, 0, Some(&state), Lang::En, &mut Travel::default());
        let Body::Big(big) = name.body else { panic!("name") };
        assert_eq!((big.value.as_str(), big.line.as_deref()), ("Xharig", Some("CS 3")));
        assert_eq!(big.crime, Some(3), "the shield stands beside the name");
        let shield = build(Kind::Pilot, 0, 1, Some(&state), Lang::De, &mut Travel::default());
        assert_eq!(shield.body, Body::Shield { level: 3, caption: "CrimeStat".into(), word: Some("GESUCHT".into()) });
        let clean = state_with(&[("spielername", "Xharig", None), ("straftat", "0", Some(0.0))]);
        let shield = build(Kind::Pilot, 0, 1, Some(&clean), Lang::En, &mut Travel::default());
        assert_eq!(
            shield.body,
            Body::Shield { level: 0, caption: "CrimeStat".into(), word: None },
            "no word at level 0"
        );
        let one = state_with(&[("straftat", "1", Some(1.0))]);
        let Body::Shield { word, .. } = build(Kind::Pilot, 0, 1, Some(&one), Lang::En, &mut Travel::default()).body
        else {
            panic!()
        };
        assert_eq!(word.as_deref(), Some("WANTED"), "already at level 1");
        let high = state_with(&[("straftat", "9", Some(9.0))]);
        let Body::Shield { level, .. } = build(Kind::Pilot, 0, 1, Some(&high), Lang::En, &mut Travel::default()).body
        else {
            panic!()
        };
        assert_eq!(level, 5, "held to the five stars of the game");
    }

    #[test]
    fn the_place_splits_into_system_and_place_and_the_quantum_travel_follows_its_way() {
        let state = full();
        let Body::Big(place) = build(Kind::Navigation, 0, 0, Some(&state), Lang::De, &mut Travel::default()).body
        else {
            panic!()
        };
        assert_eq!((place.value.as_str(), place.line.as_deref()), ("Lorville", Some("Stanton")));
        let Body::Big(system) = build(Kind::Navigation, 0, 1, Some(&state), Lang::De, &mut Travel::default()).body
        else {
            panic!()
        };
        assert_eq!((system.value.as_str(), system.line.as_deref()), ("Hurston", Some("Lorville")), "the surroundings");
        let Body::Big(system) = build(Kind::Navigation, 0, 2, Some(&state), Lang::De, &mut Travel::default()).body
        else {
            panic!()
        };
        assert_eq!((system.value.as_str(), system.line.as_deref()), ("Stanton", Some("Lorville")));
        let alone = state_with(&[("ort", "Stanton", None)]);
        let Body::Big(one) = build(Kind::Navigation, 0, 0, Some(&alone), Lang::De, &mut Travel::default()).body else {
            panic!()
        };
        assert_eq!((one.value.as_str(), one.line), ("Stanton", None), "one name: no second line");
        let mut travel = Travel::default();
        let values: Vec<String> = (0..3)
            .map(|view| {
                let Body::Big(b) = build(Kind::Navigation, 1, view, Some(&state), Lang::En, &mut travel).body else {
                    panic!()
                };
                assert_eq!((b.caption.as_str(), b.picks.len(), b.picked), ("Lorville", 3, view));
                b.value
            })
            .collect();
        assert_eq!(values, ["1:20 min", "50 km", "180 m/s"]);
    }

    #[test]
    fn the_way_of_a_travel_is_the_share_of_the_longest_distance_seen_to_its_destination() {
        let mut travel = Travel::default();
        assert_eq!(travel.follow(Some("A"), None), None, "no distance, no bar");
        assert_eq!(travel.follow(Some("A"), Some(1000.0)), Some(0.0));
        assert_eq!(travel.follow(Some("A"), Some(250.0)), Some(0.75));
        assert_eq!(travel.follow(Some("A"), Some(0.0)), Some(1.0));
        assert_eq!(travel.follow(Some("B"), Some(400.0)), Some(0.0), "a new destination starts anew");
        assert_eq!(travel.follow(Some("B"), Some(800.0)), Some(0.0), "a longer distance is a new leg");
        assert_eq!(travel.follow(Some("B"), Some(f64::NAN)), None);
        assert_eq!(travel.follow(Some("B"), Some(-1.0)), None);
    }

    #[test]
    fn a_tap_picks_the_tab_of_its_column_and_the_press_changes_only_the_view() {
        assert_eq!([0.0, 66.0, 67.0, 133.0, 134.0, 199.0].map(|x| tab_at(x, 200.0, 3)), [0, 0, 1, 1, 2, 2]);
        assert_eq!(tab_at(-5.0, 200.0, 6), 0);
        assert_eq!(tab_at(200.0, 200.0, 6), 5, "at the edge: the last");
        assert_eq!(tab_at(330.0, 200.0, 2), 1, "past the field: the last");
        assert_eq!(tab_at(f64::NAN, 200.0, 2), 0);
        assert_eq!(tab_at(10.0, 200.0, 0), 0);
        assert_eq!(Kind::Contract.views(9), 1, "a tab that is not there has one view");
        // A view past the last goes round.
        let state = full();
        let one = build(Kind::Instruments, 1, 0, Some(&state), Lang::En, &mut Travel::default());
        let round = build(Kind::Instruments, 1, 7, Some(&state), Lang::En, &mut Travel::default());
        assert_eq!(one, round, "one view only");
    }

    #[test]
    fn a_contract_shows_title_client_goal_and_the_time_where_there_is_a_deadline() {
        let state = full();
        let Body::Card { caption, text, line, .. } =
            build(Kind::Contract, 0, 0, Some(&state), Lang::En, &mut Travel::default()).body
        else {
            panic!()
        };
        assert_eq!(
            (caption.as_str(), text.as_str(), line.as_deref()),
            ("Covalex", "Fracht nach Lorville", Some("Time left 12:30 min"))
        );
        let Body::Card { caption, text, line, .. } =
            build(Kind::Contract, 1, 0, Some(&state), Lang::De, &mut Travel::default()).body
        else {
            panic!()
        };
        assert_eq!((caption.as_str(), text.as_str(), line.as_deref()), ("ZIEL", "Ware abholen", Some("2/5")));
        let open = state_with(&[("auftrag", "Fracht", None), ("auftrag_geber", "Covalex", None)]);
        let Body::Card { line, .. } = build(Kind::Contract, 0, 1, Some(&open), Lang::En, &mut Travel::default()).body
        else {
            panic!()
        };
        assert_eq!(line.as_deref(), Some("No deadline"), "one view only: a second view wraps to the first");
        assert_eq!(progress_share("2/5"), Some(0.4));
        assert_eq!(progress_share("x/5"), None);
        assert_eq!(progress_share("1/0"), None);
    }
}
