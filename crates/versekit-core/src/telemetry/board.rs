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

//! The presets of the telemetry: tabs of the dashboard page and of the overlay, each a list of values from the
//! catalogue in the order the player chose. Three ship with VerseKit as a suggestion (general, flight, on foot);
//! the player changes them or adds own ones.
//!
//! Saved as one setting, `telemetrie_presets`: a list of `{"art", "name", "werte", "overlay"}`, where `werte` holds
//! catalogue keys, a size after a colon where it is not the small one (`"tempo:breit"`). Tiles that appear only
//! when needed stand under `wann` (`{"radarhoehe": "sinken"}`).

use std::time::Instant;

use super::State;
use super::catalog::{self, CATALOG, Entry, Landing, Reading};
use super::look::{self, Tone};
use super::warnings::Limits;
use crate::jsonio::Value;
use crate::language;
use crate::paths::Paths;

/// The setting holding every preset.
pub const SETTING: &str = "telemetrie_presets";
/// The setting holding the tab chosen on the dashboard page.
pub const SETTING_TAB: &str = "telemetrie_reiter";
/// The setting holding the tab chosen in the overlay.
pub const SETTING_OVERLAY_TAB: &str = "overlay_telemetrie_reiter";
/// The setting of the switch that leaves out the tiles whose value the game does not send.
pub const SETTING_HIDE_EMPTY: &str = "telemetrie_leere_ausblenden";
/// The setting of the switch that lets the chosen preset follow the seat of the player.
pub const SETTING_FOLLOW_SEAT: &str = "telemetrie_preset_sitz";
/// The most presets a player can have.
pub const MOST: usize = 12;

/// The sizes a tile has by name, in cells of the board across and down; the first one is saved without a name.
/// Other sizes are saved as `<across>x<down>` in cells.
pub const SIZES: [(&str, (u8, u8)); 4] = [("klein", (1, 1)), ("breit", (2, 1)), ("hoch", (1, 2)), ("gross", (2, 2))];
/// The cells a tile can take across and down.
pub const CELLS: std::ops::RangeInclusive<u8> = 1..=4;

/// Which preset it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    General,
    Flight,
    OnFoot,
    Own,
}

impl Kind {
    fn saved(self) -> &'static str {
        match self {
            Kind::General => "generell",
            Kind::Flight => "flug",
            Kind::OnFoot => "zu_fuss",
            Kind::Own => "eigen",
        }
    }

    fn of(saved: &str) -> Option<Kind> {
        [Kind::General, Kind::Flight, Kind::OnFoot, Kind::Own].into_iter().find(|k| k.saved() == saved)
    }

    /// The text key of the name of a shipped preset.
    pub fn text_key(self) -> &'static str {
        match self {
            Kind::General => "tm_preset_generell",
            Kind::Flight => "tm_preset_flug",
            Kind::OnFoot => "tm_preset_zu_fuss",
            Kind::Own => "tm_preset_eigen",
        }
    }

    /// The values a shipped preset starts with.
    pub fn shipped_values(self) -> &'static [&'static str] {
        match self {
            Kind::General => &[
                "konto",
                "gesundheit",
                "sauerstoff",
                "hunger",
                "durst",
                "aussentemperatur",
                "straftat",
                "hoheitsgebiet",
                "schutzzone",
            ],
            Kind::Flight => &[
                "tempo",
                "radarhoehe",
                "zustand",
                "schilde",
                "wasserstoff",
                "quantum",
                "g_kraft",
                "modus",
                "warn_tafel",
                "taeuschkoerper",
                "stoerer",
                "quantum_status",
                "quantum_ankunft",
                "quantum_ziel",
            ],
            Kind::OnFoot => &[
                "gesundheit",
                "sauerstoff",
                "puls",
                "koerpertemperatur",
                "aussentemperatur",
                "druck",
                "atemluft",
                "strahlung",
            ],
            Kind::Own => &[],
        }
    }

    /// The values the shipped preset had before: a preset saved exactly so was never changed by the player and gets
    /// the values it ships with now. Each list holds only values the list of now still has.
    fn earlier_values(self) -> &'static [&'static [&'static str]] {
        match self {
            Kind::General => &[&["konto", "gesundheit", "sauerstoff", "hunger", "durst", "aussentemperatur"]],
            Kind::Flight => {
                &[&["tempo", "radarhoehe", "zustand", "schilde", "wasserstoff", "quantum", "g_kraft", "modus"]]
            }
            Kind::OnFoot => {
                &[&["gesundheit", "sauerstoff", "puls", "koerpertemperatur", "aussentemperatur", "druck", "atemluft"]]
            }
            Kind::Own => &[],
        }
    }
}

/// When the tile of a value appears on the dashboard and in the overlay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum When {
    #[default]
    Always,
    /// Only while the value itself warns ([`warns`]).
    Warning,
    /// Only while the ship comes down ([`sinking`]).
    Sinking,
}

impl When {
    pub const ALL: [When; 3] = [When::Always, When::Warning, When::Sinking];

    pub fn saved(self) -> &'static str {
        match self {
            When::Always => "immer",
            When::Warning => "warnung",
            When::Sinking => "sinken",
        }
    }

    pub fn of(saved: &str) -> Option<When> {
        When::ALL.into_iter().find(|when| when.saved() == saved)
    }

    /// The text key of the name of the choice.
    pub fn text_key(self) -> &'static str {
        match self {
            When::Always => "tm_wann_immer",
            When::Warning => "tm_wann_warnung",
            When::Sinking => "tm_wann_sinken",
        }
    }

    /// The choices a value offers: a warning only where the value can warn at all.
    pub fn choices(entry: &Entry) -> impl Iterator<Item = When> {
        let can_warn = entry.is_lamp()
            || entry.key == "warn_tafel"
            || entry.key == "landehilfe"
            || look::threshold_of(entry.key, &Limits::default()).is_some();
        When::ALL.into_iter().filter(move |when| *when != When::Warning || can_warn)
    }
}

/// Whether `reading` warns: a lamp that is lit, a supply or the landing aid in another colour than the usual one.
pub fn warns(entry: &Entry, reading: &Reading, limits: &Limits) -> bool {
    if entry.key == "warn_tafel"
        && let Reading::Text(codes) = reading
    {
        return catalog::lamp_states(codes).into_iter().any(catalog::lamp_is_lit);
    }
    if entry.is_lamp() {
        return catalog::lamp_is_lit(catalog::lamp_state(Some(reading)));
    }
    look::gauge(entry, reading, limits)
        .is_some_and(|gauge| matches!(gauge.tone(), Tone::Yellow | Tone::Orange | Tone::Red))
}

/// Whether the ship comes down at `now`: in flight, faster downwards than [`Landing::SINKS`].
pub fn sinking(state: &State, now: Instant) -> bool {
    !matches!(state.read_key("gelandet", now), Some(Reading::Flag(true)))
        && state.read_key("steigrate", now).and_then(|r| r.number()).is_some_and(|v| -v >= Landing::SINKS)
}

/// Whether the tile of `tile` stands while the game sends `state`: the one rule of the dashboard page and of the
/// overlay. `hide_empty` leaves out a value the game does not send.
pub fn stands(tile: &Tile, state: &State, now: Instant, limits: &Limits, hide_empty: bool) -> bool {
    let Some(entry) = tile.entry() else { return false };
    let reading = state.read(entry, now);
    if hide_empty && reading.is_none() {
        return false;
    }
    match tile.when {
        When::Always => true,
        When::Warning => reading.is_some_and(|reading| warns(entry, &reading, limits)),
        When::Sinking => sinking(state, now),
    }
}

/// One value on a preset, with the size of its tile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    pub key: String,
    /// Cells of the board across and down, each within [`CELLS`].
    pub cells: (u8, u8),
    /// When the tile appears; saved beside the values, so that an earlier version still reads the preset.
    pub when: When,
}

impl Tile {
    pub fn new(key: &str) -> Tile {
        Tile { key: key.to_string(), cells: SIZES[0].1, when: When::Always }
    }

    pub fn entry(&self) -> Option<&'static Entry> {
        catalog::entry(&self.key)
    }

    pub(super) fn saved(&self) -> String {
        match SIZES.iter().position(|(_, cells)| *cells == self.cells) {
            Some(0) => self.key.clone(),
            Some(at) => format!("{}:{}", self.key, SIZES[at].0),
            None => format!("{}:{}x{}", self.key, self.cells.0, self.cells.1),
        }
    }

    pub(super) fn of(saved: &str) -> Option<Tile> {
        let (key, size) = saved.split_once(':').unwrap_or((saved, SIZES[0].0));
        let entry = catalog::entry(key)?;
        let named = SIZES.iter().find(|(name, _)| *name == size).map(|(_, cells)| *cells);
        let counted = size.split_once('x').and_then(|(across, down)| {
            let cell = |n: &str| n.parse::<u8>().ok().filter(|n| CELLS.contains(n));
            Some((cell(across)?, cell(down)?))
        });
        let cells = named.or(counted).unwrap_or(SIZES[0].1);
        Some(Tile { key: entry.key.to_string(), cells, when: When::Always })
    }
}

/// One tab: a name and the values it shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preset {
    pub kind: Kind,
    /// The name the player gave; empty for a shipped preset that keeps its name.
    pub name: String,
    pub tiles: Vec<Tile>,
    /// Whether the overlay shows this preset as a tab.
    pub overlay: bool,
}

impl Preset {
    pub fn shipped(kind: Kind) -> Preset {
        Preset {
            kind,
            name: String::new(),
            tiles: kind.shipped_values().iter().map(|k| Tile::new(k)).collect(),
            overlay: kind != Kind::Own,
        }
    }

    /// The name shown on the tab.
    pub fn title(&self) -> String {
        if self.name.trim().is_empty() { language::t(self.kind.text_key()) } else { self.name.clone() }
    }

    pub fn contains(&self, key: &str) -> bool {
        self.tiles.iter().any(|t| t.key == key)
    }

    /// Adds a value at the end; `false` when it is already there or not in the catalogue.
    pub fn show(&mut self, key: &str) -> bool {
        if self.contains(key) || catalog::entry(key).is_none() {
            return false;
        }
        self.tiles.push(Tile::new(key));
        true
    }

    /// Takes a value away; `false` when it was not there.
    pub fn hide(&mut self, key: &str) -> bool {
        let before = self.tiles.len();
        self.tiles.retain(|t| t.key != key);
        self.tiles.len() != before
    }

    /// Moves the value at `from` to `to`.
    pub fn move_tile(&mut self, from: usize, to: usize) {
        if from < self.tiles.len() && to < self.tiles.len() && from != to {
            let tile = self.tiles.remove(from);
            self.tiles.insert(to, tile);
        }
    }

    /// The values of the catalogue this preset does not show, in catalogue order.
    pub fn hidden(&self) -> Vec<&'static Entry> {
        CATALOG.iter().filter(|e| !self.contains(e.key)).collect()
    }

    /// Whether it is still as shipped.
    pub fn is_shipped(&self) -> bool {
        *self == Preset::shipped(self.kind)
    }

    fn to_value(&self) -> Value {
        let when: Vec<(String, Value)> = self
            .tiles
            .iter()
            .filter(|tile| tile.when != When::Always)
            .map(|tile| (tile.key.clone(), Value::str(tile.when.saved())))
            .collect();
        let mut value = vec![
            ("art".into(), Value::str(self.kind.saved())),
            ("name".into(), Value::str(self.name.clone())),
            ("werte".into(), Value::Array(self.tiles.iter().map(|t| Value::str(t.saved())).collect())),
            ("overlay".into(), Value::Bool(self.overlay)),
        ];
        if !when.is_empty() {
            value.push(("wann".into(), Value::Object(when)));
        }
        Value::Object(value)
    }

    fn of(value: &Value) -> Option<Preset> {
        let kind = Kind::of(value.get("art")?.as_str()?)?;
        let name = value.get("name").and_then(Value::as_str).unwrap_or("").to_string();
        let mut tiles: Vec<Tile> = Vec::new();
        if let Some(Value::Array(values)) = value.get("werte") {
            for tile in values.iter().filter_map(Value::as_str).filter_map(Tile::of) {
                if !tiles.iter().any(|t| t.key == tile.key) {
                    tiles.push(tile);
                }
            }
        }
        for tile in &mut tiles {
            let saved = value.get("wann").and_then(|all| all.get(&tile.key)).and_then(Value::as_str);
            tile.when = saved.and_then(When::of).unwrap_or_default();
        }
        let overlay = !matches!(value.get("overlay"), Some(Value::Bool(false)));
        let preset = Preset { kind, name, tiles, overlay };
        // A shipped preset the player never touched, saved with the values of an earlier version, gets the values of
        // now; one the player changed in any way stays as it is.
        let untouched = kind.earlier_values().iter().any(|earlier| {
            preset == Preset { tiles: earlier.iter().map(|k| Tile::new(k)).collect(), ..Preset::shipped(kind) }
        });
        Some(if untouched { Preset::shipped(kind) } else { preset })
    }
}

/// Every preset of the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub presets: Vec<Preset>,
    /// A tile whose value the game does not send is left out (saved in [`SETTING_HIDE_EMPTY`]).
    pub hide_empty: bool,
    /// Sitting down chooses the flight preset, getting up the one on foot (saved in [`SETTING_FOLLOW_SEAT`]).
    pub follow_seat: bool,
}

impl Default for Board {
    fn default() -> Self {
        Board::shipped()
    }
}

impl Board {
    /// The three presets VerseKit ships.
    pub fn shipped() -> Board {
        Board::with([Kind::General, Kind::Flight, Kind::OnFoot].into_iter().map(Preset::shipped).collect())
    }

    /// These presets, with both switches on as shipped.
    fn with(presets: Vec<Preset>) -> Board {
        Board { presets, hide_empty: true, follow_seat: true }
    }

    /// The presets as saved; the shipped ones where nothing usable is saved.
    pub fn of_value(value: Option<&Value>) -> Board {
        let presets: Vec<Preset> = match value {
            Some(Value::Array(items)) => items.iter().filter_map(Preset::of).take(MOST).collect(),
            _ => Vec::new(),
        };
        if presets.is_empty() { Board::shipped() } else { Board::with(presets) }
    }

    /// The presets and the two switches as saved.
    pub fn read(paths: &Paths) -> Board {
        let mut board = Board::of_value(paths.settings_value(SETTING).as_ref());
        board.hide_empty = paths.setting_bool(SETTING_HIDE_EMPTY, true);
        board.follow_seat = paths.setting_bool(SETTING_FOLLOW_SEAT, true);
        board
    }

    /// The preset to choose for a page of the seat the player just took or left: the flight preset for any seat in a
    /// vehicle, the one on foot when the seats were left; `None` for a kind of preset that was deleted.
    pub fn preset_for_seat(&self, page: crate::streamdeck::DevicePage) -> Option<usize> {
        use crate::streamdeck::DevicePage;
        let kind = match page {
            DevicePage::Flight
            | DevicePage::Vehicle
            | DevicePage::Turret
            | DevicePage::Combat
            | DevicePage::Mining
            | DevicePage::Salvage
            | DevicePage::Scanning
            | DevicePage::Ship => Kind::Flight,
            DevicePage::OnFoot | DevicePage::Back => Kind::OnFoot,
        };
        self.presets.iter().position(|preset| preset.kind == kind)
    }

    pub fn to_value(&self) -> Value {
        Value::Array(self.presets.iter().map(Preset::to_value).collect())
    }

    /// Adds an own preset with this name and no values; its place, `None` at [`MOST`].
    pub fn add_own(&mut self, name: &str) -> Option<usize> {
        if self.presets.len() >= MOST {
            return None;
        }
        self.presets.push(Preset { kind: Kind::Own, name: name.to_string(), tiles: Vec::new(), overlay: true });
        Some(self.presets.len() - 1)
    }

    /// Adds a preset read from a file, always as a new own one; its place, `None` at [`MOST`].
    pub fn add(&mut self, mut preset: Preset) -> Option<usize> {
        if self.presets.len() >= MOST {
            return None;
        }
        preset.kind = Kind::Own;
        self.presets.push(preset);
        Some(self.presets.len() - 1)
    }

    /// Removes an own preset; the shipped ones stay (they can be reset instead), and the last one stays.
    pub fn remove(&mut self, index: usize) -> bool {
        if self.presets.len() > 1 && self.presets.get(index).is_some_and(|p| p.kind == Kind::Own) {
            self.presets.remove(index);
            true
        } else {
            false
        }
    }

    /// Puts a shipped preset back as it came.
    pub fn reset(&mut self, index: usize) -> bool {
        match self.presets.get_mut(index) {
            Some(preset) if preset.kind != Kind::Own => {
                *preset = Preset::shipped(preset.kind);
                true
            }
            _ => false,
        }
    }

    /// The presets the overlay shows, with their places on the board.
    pub fn in_overlay(&self) -> Vec<(usize, &Preset)> {
        self.presets.iter().enumerate().filter(|(_, p)| p.overlay).collect()
    }
}
