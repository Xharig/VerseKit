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

//! Every value of the telemetry stream VerseKit can show: its key, group, place in the message, unit and whether
//! the unit was compared with the game. The dashboard, the overlay and the Stream Deck all choose from this list.
//!
//! A path starts with the field of `TelemetryStreamResponse` (3 vehicle, 4 weapons, 5 events, 6 actor, 7 force
//! feedback, 8 turret, 9 game; 1 is the header of 5.0) and follows the field numbers of `telemetry.proto` down to the value.

use crate::formats;
use crate::language::{self, Lang};

/// The groups of the catalogue, in the order the pages show them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Player,
    Vitals,
    Environment,
    Ship,
    Flight,
    Power,
    Shields,
    Weapons,
    Events,
    Feedback,
    Contract,
    Game,
}

impl Group {
    pub const ALL: [Group; 12] = [
        Group::Player,
        Group::Vitals,
        Group::Environment,
        Group::Ship,
        Group::Flight,
        Group::Power,
        Group::Shields,
        Group::Weapons,
        Group::Events,
        Group::Feedback,
        Group::Contract,
        Group::Game,
    ];

    /// The text key of the name of the group.
    pub fn text_key(self) -> &'static str {
        match self {
            Group::Player => "tm_g_spieler",
            Group::Vitals => "tm_g_vitalwerte",
            Group::Environment => "tm_g_umgebung",
            Group::Ship => "tm_g_schiff",
            Group::Flight => "tm_g_flug",
            Group::Power => "tm_g_energie",
            Group::Shields => "tm_g_schilde",
            Group::Weapons => "tm_g_waffen",
            Group::Events => "tm_g_ereignisse",
            Group::Feedback => "tm_g_rueckkopplung",
            Group::Contract => "tm_g_auftrag",
            Group::Game => "tm_g_spiel",
        }
    }
}

/// How a value is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// A plain number with two decimals, or a whole number.
    Plain,
    Auec,
    /// A share from 0 to 1, shown in per cent.
    Share,
    Bpm,
    G,
    Atm,
    Celsius,
    MetresPerSecond,
    Metres,
    Degrees,
    KgPerCubicMetre,
    /// Seconds, written as minutes and seconds.
    Duration,
    /// Metres, written in kilometres from ten of them on.
    Distance,
    Millis,
    Fps,
    /// A share already in per cent.
    Percent,
    Megabytes,
    /// Bits per second, written in kilobits.
    Bits,
    Pieces,
    /// A switch: on or off.
    OnOff,
    /// A yes or no.
    YesNo,
    /// Text or a named state.
    Word,
    /// A moment in milliseconds since 1970 (UTC), written as the date and time of the game (`2991-10-15 23:55`).
    Moment,
}

impl Unit {
    /// The sign after the number; the same in both languages.
    pub fn sign(self) -> &'static str {
        match self {
            Unit::Auec => "aUEC",
            Unit::Share => "%",
            Unit::Bpm => "bpm",
            Unit::G => "g",
            Unit::Atm => "atm",
            Unit::Celsius => "°C",
            Unit::MetresPerSecond => "m/s",
            Unit::Metres => "m",
            Unit::Degrees => "°",
            Unit::KgPerCubicMetre => "kg/m³",
            Unit::Millis => "ms",
            Unit::Fps => "FPS",
            Unit::Percent => "%",
            Unit::Megabytes => "MB",
            Unit::Bits => "kbit/s",
            Unit::Duration
            | Unit::Distance
            | Unit::Plain
            | Unit::Pieces
            | Unit::OnOff
            | Unit::YesNo
            | Unit::Word
            | Unit::Moment => "",
        }
    }
}

/// Which part of a `Gauge` (`current`, `max`) a value takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GaugePart {
    /// `current / max`, from 0 to 1.
    Share,
    /// `current / 100`, from 0 to 1: a gauge whose `max` sinks with the value (the health of an injured player
    /// has both at 95), so the share would stay full.
    Hundredth,
    Current,
}

/// The kinds of `GameEvent`, by their number.
pub const EVENT_NAMES: [&str; 7] = [
    "",
    "tm_c_ereignis_erscheinen",
    "tm_c_ereignis_tod",
    "tm_c_ereignis_sitz_rein",
    "tm_c_ereignis_sitz_raus",
    "tm_c_ereignis_wiederbelebt",
    "tm_c_ereignis_niedergestreckt",
];

/// Where a value comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    /// A `float`; values from `1e30` up mean "none" (the game sends the largest float without ground).
    Float(&'static [u32]),
    /// A `float` of the ship that LIVE 4.10.3 does not send (the health, the quantum fuel): missing and 0 alike in the
    /// stream, so it counts only where the `VehicleState` holds a field of 5.0 (`shields` 10, `master_mode` 12) or the
    /// value is above 0. Otherwise every ship would read 0 %.
    ShipFloat(&'static [u32]),
    /// A `float` that 5.0 writes only where it has it (`optional`): there a missing one is no value.
    OptFloat(&'static [u32]),
    /// An `optional double`.
    Double(&'static [u32]),
    /// A varint (`int32`, `int64`, `uint32`).
    Int(&'static [u32]),
    /// A varint of a field new in 5.0: no value from an older stream, where a missing one would read 0.
    IntFrom5(&'static [u32]),
    /// The display names of the repeated `LocationName` (field 1) of the message at the path, joined.
    Names(&'static [u32]),
    /// "done/total" of two counts of the message at the path.
    Progress(&'static [u32], u32, u32),
    /// The seconds left until a time in Unix milliseconds.
    Until(&'static [u32]),
    /// A varint level the game leaves out while it is 0, and also where it does not track it: it counts only above
    /// 0, otherwise it is no value.
    Level(&'static [u32]),
    Flag(&'static [u32]),
    Text(&'static [u32]),
    /// The first non-empty text of these leaf numbers of the message at the path, tried in order.
    FirstText(&'static [u32], &'static [u32]),
    /// An enum; the names of its values by number, `""` for the unspecified one.
    Choice(&'static [u32], &'static [&'static str]),
    /// A `Gauge` message at the path.
    Gauge(&'static [u32], GaugePart),
    /// An `Availability` message at the path: on or off by `enabled`, the setting of the pilot. `active` (in
    /// effect right now) is not shown, and `enabled` off does not mean that the ship lacks the part.
    Availability(&'static [u32]),
    /// Whether every one of these bools of the message at the path is set.
    AllFlags(&'static [u32], &'static [u32]),
    /// The light amplification as the plugin of the game maker reads it: the turret's while the player sits in one
    /// (the first path), otherwise the ship's (the second).
    LightAmp(&'static [u32], &'static [u32]),
    /// The seconds to the ground, worked out from the height over ground, the vertical speed and whether the
    /// ship stands ([`Landing`]).
    Landing,
    /// The ten warning lamps of [`LAMPS`] as one text of ten digits, each the state of a lamp (its place in the list of
    /// states, 0 where the game sends none); no value while it sends no lamp.
    Lamps,
    /// How many times the repeated message at the path stands.
    Count(&'static [u32]),
    /// How many of the repeated messages at the path have the bool field set.
    CountWhere(&'static [u32], u32),
    /// The sum of `amount` of the countermeasures of this kind.
    Countermeasure(i64),
    /// The smallest of the repeated floats at the path.
    SmallestFloat(&'static [u32]),
    /// How many floats stand at the path.
    FloatCount(&'static [u32]),
    /// The float at this place (counted from 0) of the repeated floats at the path; no value where the game sends
    /// fewer.
    NthFloat(&'static [u32], usize),
    /// The last event since the connection.
    LastEvent,
    /// How many events of this kind came since the connection.
    EventCount(u8),
}

/// One value of the catalogue.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    /// The key the settings save; it never changes.
    pub key: &'static str,
    pub group: Group,
    pub source: Source,
    pub unit: Unit,
    /// The unit and scale were compared with what the game shows; `false` shows the value as unchecked.
    pub checked: bool,
}

impl Entry {
    /// Whether the game sends this value only with its switch "Game Telemetry Debug Info" on: it stands in the
    /// `DebugInfo` group (`9.5`).
    pub fn is_debug(&self) -> bool {
        match self.source {
            Source::Float(path)
            | Source::OptFloat(path)
            | Source::Int(path)
            | Source::Text(path)
            | Source::FirstText(path, _) => path.starts_with(&[9, 5]),
            _ => false,
        }
    }

    /// The text key of the name of the value.
    pub fn text_key(&self) -> String {
        format!("tm_w_{}", self.key)
    }

    pub fn name(&self) -> String {
        language::t(&self.text_key())
    }

    pub fn name_in(&self, lang: Lang) -> String {
        language::t_in(lang, &self.text_key())
    }

    /// The text key of the sentence that tells what the value shows.
    pub fn help_key(&self) -> String {
        format!("tm_h_{}", self.key)
    }

    /// Whether LIVE sends the value: the shields, the health of the ship, its quantum fuel and the master mode come
    /// with Star Citizen 5.0 only (the stream of LIVE has no field for them).
    pub fn live(&self) -> Live {
        let new_group = matches!(self.group, Group::Shields | Group::Contract | Group::Game);
        let new_key = matches!(
            self.key,
            "zustand" | "quantum" | "modus" | "modus_bereit" | "arbeitsmodus" | "schutzzone" | "straftat"
        );
        if new_group || new_key || self.key.starts_with("quantum_") {
            Live::From5_0
        } else if self.checked {
            Live::Sends
        } else {
            Live::Unchecked
        }
    }

    /// Whether the value is one of the ten warning lamps of [`LAMPS`].
    pub fn is_lamp(&self) -> bool {
        LAMPS.contains(&self.key)
    }

    /// The title of a tile: a warning lamp carries the part alone ("Shields"), its symbol, its colours and its words
    /// say that it is a warning; every other value its name. Lists to choose from keep [`Self::name`].
    pub fn title_in(&self, lang: Lang) -> String {
        if self.is_lamp() { language::t_in(lang, &format!("tm_t_{}", self.key)) } else { self.name_in(lang) }
    }

    pub fn title(&self) -> String {
        self.title_in(language::current())
    }

    /// The short name for a key or a dial of the Stream Deck (`tm_k_<key>`), where the name is too long for one; the
    /// title otherwise.
    pub fn short_name_in(&self, lang: Lang) -> String {
        language::text_in(lang, &format!("tm_k_{}", self.key)).map_or_else(|| self.title_in(lang), String::from)
    }
}

/// Whether the game sends a value on the version players have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Live {
    /// LIVE sends it and its unit was compared with the game.
    Sends,
    /// LIVE sends it, but its unit or scale was not compared with the game yet.
    Unchecked,
    /// Star Citizen 5.0 sends it; LIVE does not.
    From5_0,
}

impl Live {
    /// The text key of the sentence that says it.
    pub fn text_key(self) -> &'static str {
        match self {
            Live::Sends => "tm_live_ja",
            Live::Unchecked => "tm_live_ungeprueft",
            Live::From5_0 => "tm_live_50",
        }
    }
}

/// A value as read from the stream.
#[derive(Clone, Debug, PartialEq)]
pub enum Reading {
    Number(f64),
    Whole(i64),
    Flag(bool),
    Text(String),
    /// A named state, by its text key.
    Choice(&'static str),
    /// How the ship comes down.
    Landing(Landing),
}

/// How the ship comes down, from its height over ground, its vertical speed and whether it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Landing {
    Landed,
    /// Level or climbing: no time to the ground.
    Level,
    /// Going down: metres to the ground and metres per second downwards.
    Sinking {
        distance: f64,
        speed: f64,
    },
}

impl Landing {
    /// From this speed downwards, in metres per second, the ship counts as coming down; less is hovering.
    pub const SINKS: f64 = 0.5;

    /// `None` while the game tells neither that the ship stands nor both its height and its vertical speed
    /// (upwards positive).
    pub fn of(landed: bool, distance: Option<f64>, vertical: Option<f64>) -> Option<Landing> {
        if landed {
            return Some(Landing::Landed);
        }
        let (distance, vertical) = (distance?, vertical?);
        if !distance.is_finite() || !vertical.is_finite() {
            return None;
        }
        if -vertical < Landing::SINKS {
            return Some(Landing::Level);
        }
        Some(Landing::Sinking { distance: distance.max(0.0), speed: -vertical })
    }

    /// The seconds to the ground at the speed of now.
    pub fn seconds(self) -> Option<f64> {
        match self {
            Landing::Sinking { distance, speed } => Some(distance / speed),
            _ => None,
        }
    }
}

impl Reading {
    /// The value as a number, where it is one (Stream Deck bars, warnings).
    pub fn number(&self) -> Option<f64> {
        match self {
            Reading::Number(v) => Some(*v),
            Reading::Whole(v) => Some(*v as f64),
            Reading::Flag(on) => Some(if *on { 1.0 } else { 0.0 }),
            Reading::Text(_) | Reading::Choice(_) => None,
            Reading::Landing(landing) => landing.seconds(),
        }
    }
}

const DEPLOY: &[&str] = &["", "tm_c_eingefahren", "tm_c_faehrt_aus", "tm_c_ausgefahren", "tm_c_faehrt_ein"];
/// The names of the states of a lamp by number (0, the unspecified one, has none).
pub const ANNUNCIATOR: &[&str] =
    &["", "tm_c_normal", "tm_c_aus", "tm_c_klein_blinkt", "tm_c_klein_an", "tm_c_gross_blinkt", "tm_c_gross_an"];

/// The keys of the ten warning lamps, in the order of the board of the ship.
pub const LAMPS: [&str; 10] = [
    "warn_pwr",
    "warn_wpn",
    "warn_thr",
    "warn_shld",
    "warn_cool",
    "warn_qdrv",
    "warn_radr",
    "warn_prox",
    "warn_hit",
    "warn_misl",
];

/// The state of every lamp of the text of a reading of the board of lamps: 0 none, 1 normal, 2 off, 3 small blinking,
/// 4 small on, 5 large blinking, 6 large on.
pub fn lamp_states(text: &str) -> [u8; 10] {
    let mut states = [0u8; 10];
    for (state, ch) in states.iter_mut().zip(text.chars()) {
        *state = ch.to_digit(10).map_or(0, |d| d.min(6) as u8);
    }
    states
}

/// The state of one lamp as its reading says it, the place of its key in [`ANNUNCIATOR`]; 0 without one.
pub fn lamp_state(reading: Option<&Reading>) -> u8 {
    let Some(Reading::Choice(name)) = reading else { return 0 };
    lamp_state_named(name)
}

/// The state of a lamp by the text key of its word (`tm_c_klein_an`); 0 for any other word.
pub fn lamp_state_named(word: &str) -> u8 {
    ANNUNCIATOR.iter().position(|state| *state == word).map_or(0, |at| at as u8)
}

/// The state of a lamp that lights or blinks: small or large.
pub fn lamp_is_lit(state: u8) -> bool {
    state >= 3
}
const fn e(key: &'static str, group: Group, source: Source, unit: Unit, checked: bool) -> Entry {
    Entry { key, group, source, unit, checked }
}

use Group as G;
use Source as S;
use Unit as U;

/// The whole catalogue, group by group.
pub const CATALOG: &[Entry] = &[
    // Player: `ActorFrame.state` (6.2).
    e("konto", G::Player, S::Int(&[6, 2, 4]), U::Auec, true),
    e(
        "fortbewegung",
        G::Player,
        S::Choice(&[6, 2, 1], &["", "tm_c_zu_fuss", "tm_c_eva", "tm_c_sitzend"]),
        U::Word,
        true,
    ),
    e(
        "rolle",
        G::Player,
        S::Choice(&[6, 2, 2], &["", "tm_c_pilot", "tm_c_schuetze", "tm_c_besatzung"]),
        U::Word,
        false,
    ),
    e("sitz", G::Player, S::Text(&[6, 2, 3]), U::Word, true),
    // New in 5.0, none of them seen from the game yet.
    e(
        "arbeitsmodus",
        G::Player,
        S::Choice(
            &[6, 2, 5],
            &[
                "",
                "tm_c_am_inaktiv",
                "tm_c_am_flug",
                "tm_c_am_kampf",
                "tm_c_am_turm",
                "tm_c_am_rakete",
                "tm_c_am_scan",
                "tm_c_am_bergbau",
                "tm_c_am_quantennav",
                "tm_c_am_tanken",
                "",
                "tm_c_am_bergung",
            ],
        ),
        U::Word,
        false,
    ),
    e("ort", G::Player, S::Names(&[6, 2, 6]), U::Word, true),
    e("hoheitsgebiet", G::Player, S::Text(&[6, 2, 6, 2, 2]), U::Word, true),
    e("schutzzone", G::Player, S::Flag(&[6, 2, 6, 3]), U::YesNo, false),
    e("straftat", G::Player, S::IntFrom5(&[6, 2, 8]), U::Plain, false),
    e("spielername", G::Player, S::Text(&[6, 2, 9]), U::Word, true),
    // Vitals: `ActorFrame.vitals` (6.1).
    e("gesundheit", G::Vitals, S::Gauge(&[6, 1, 1], GaugePart::Hundredth), U::Share, true),
    e("sauerstoff", G::Vitals, S::Gauge(&[6, 1, 2], GaugePart::Share), U::Share, true),
    e("hunger", G::Vitals, S::Gauge(&[6, 1, 3], GaugePart::Share), U::Share, false),
    e("durst", G::Vitals, S::Gauge(&[6, 1, 4], GaugePart::Share), U::Share, false),
    e("koerpertemperatur", G::Vitals, S::Gauge(&[6, 1, 5], GaugePart::Current), U::Celsius, true),
    e("puls", G::Vitals, S::Float(&[6, 1, 7]), U::Bpm, true),
    e("schwerkraft", G::Vitals, S::Float(&[6, 1, 8]), U::G, true),
    e("druck", G::Vitals, S::Float(&[6, 1, 9]), U::Atm, true),
    e("rausch", G::Vitals, S::Level(&[6, 1, 10]), U::Plain, false),
    // Environment: `ActorFrame.environment` (6.3).
    e("aussentemperatur", G::Environment, S::Float(&[6, 3, 1]), U::Celsius, true),
    e("strahlung", G::Environment, S::Float(&[6, 3, 2]), U::Plain, false),
    e("atemluft", G::Environment, S::Flag(&[6, 3, 3]), U::YesNo, true),
    // Ship: `VehicleFrame.state` (3.2).
    e("schiff_klasse", G::Ship, S::Text(&[3, 2, 2]), U::Word, true),
    e("schiff_kennung", G::Ship, S::Text(&[3, 2, 1]), U::Word, true),
    e("hersteller", G::Ship, S::Text(&[3, 2, 3]), U::Word, false),
    e(
        "schiff_art",
        G::Ship,
        S::Choice(&[3, 2, 4], &["", "tm_c_raumschiff", "tm_c_bodenfahrzeug", "tm_c_gravlev", "tm_c_boot"]),
        U::Word,
        true,
    ),
    e("zustand", G::Ship, S::ShipFloat(&[3, 2, 11]), U::Share, true),
    e("licht", G::Ship, S::Flag(&[3, 2, 5]), U::OnOff, false),
    e("tueren", G::Ship, S::Choice(&[3, 2, 6, 1], &["", "tm_c_offen", "tm_c_zu"]), U::Word, false),
    e("tuerschloss", G::Ship, S::Choice(&[3, 2, 6, 2], &["", "tm_c_entriegelt", "tm_c_verriegelt"]), U::Word, false),
    e("modus", G::Ship, S::Choice(&[3, 2, 12, 1], &["", "tm_c_nav", "tm_c_scm", "tm_c_tarnung"]), U::Word, true),
    e("modus_bereit", G::Ship, S::Flag(&[3, 2, 12, 2]), U::YesNo, false),
    e("warn_pwr", G::Ship, S::Choice(&[3, 2, 7, 1], ANNUNCIATOR), U::Word, true),
    e("warn_wpn", G::Ship, S::Choice(&[3, 2, 7, 2], ANNUNCIATOR), U::Word, true),
    e("warn_thr", G::Ship, S::Choice(&[3, 2, 7, 3], ANNUNCIATOR), U::Word, true),
    e("warn_shld", G::Ship, S::Choice(&[3, 2, 7, 4], ANNUNCIATOR), U::Word, true),
    e("warn_cool", G::Ship, S::Choice(&[3, 2, 7, 5], ANNUNCIATOR), U::Word, true),
    e("warn_qdrv", G::Ship, S::Choice(&[3, 2, 7, 6], ANNUNCIATOR), U::Word, true),
    e("warn_radr", G::Ship, S::Choice(&[3, 2, 7, 7], ANNUNCIATOR), U::Word, true),
    e("warn_prox", G::Ship, S::Choice(&[3, 2, 7, 8], ANNUNCIATOR), U::Word, true),
    e("warn_hit", G::Ship, S::Choice(&[3, 2, 7, 9], ANNUNCIATOR), U::Word, true),
    e("warn_misl", G::Ship, S::Choice(&[3, 2, 7, 10], ANNUNCIATOR), U::Word, true),
    e("warn_tafel", G::Ship, S::Lamps, U::Word, true),
    // Flight: `VehicleState.flight` (3.2.8): state (1), settings (2), instruments (3).
    e("tempo", G::Flight, S::Float(&[3, 2, 8, 3, 1]), U::MetresPerSecond, true),
    e("wasserstoff", G::Flight, S::Float(&[3, 2, 8, 3, 2]), U::Share, false),
    e("quantum", G::Flight, S::ShipFloat(&[3, 2, 8, 3, 3]), U::Share, false),
    e("g_kraft", G::Flight, S::Gauge(&[3, 2, 8, 3, 4], GaugePart::Current), U::G, true),
    e("g_hoechst", G::Flight, S::Float(&[3, 2, 8, 3, 4, 2]), U::G, true),
    e("boost_an", G::Flight, S::Flag(&[3, 2, 8, 3, 5, 1]), U::OnOff, false),
    e("boost_leistung", G::Flight, S::Float(&[3, 2, 8, 3, 5, 2]), U::Share, false),
    e("boost_vorrat", G::Flight, S::Float(&[3, 2, 8, 3, 5, 3]), U::Share, false),
    e("boost_kritisch", G::Flight, S::Flag(&[3, 2, 8, 3, 5, 4]), U::YesNo, false),
    e("hoehe", G::Flight, S::OptFloat(&[3, 2, 8, 3, 6]), U::Metres, false),
    e("radarhoehe", G::Flight, S::Float(&[3, 2, 8, 3, 7]), U::Metres, true),
    e("steigrate", G::Flight, S::Float(&[3, 2, 8, 3, 8]), U::MetresPerSecond, false),
    e("landehilfe", G::Flight, S::Landing, U::Word, false),
    e("dichte", G::Flight, S::Float(&[3, 2, 8, 3, 9]), U::KgPerCubicMetre, false),
    e("kurs", G::Flight, S::Float(&[3, 2, 8, 3, 10]), U::Degrees, true),
    // The same heading as a compass: the degrees with the direction, a compass rose on the tile.
    e("kompass", G::Flight, S::Float(&[3, 2, 8, 3, 10]), U::Degrees, true),
    e("gelandet", G::Flight, S::Flag(&[3, 2, 8, 1, 1]), U::YesNo, true),
    e("fahrwerk", G::Flight, S::Choice(&[3, 2, 8, 1, 2], DEPLOY), U::Word, true),
    e("vtol", G::Flight, S::Choice(&[3, 2, 8, 1, 3], DEPLOY), U::Word, false),
    e("umbau", G::Flight, S::Choice(&[3, 2, 8, 1, 4], DEPLOY), U::Word, false),
    e("ifcs_gekoppelt", G::Flight, S::Availability(&[3, 2, 8, 2, 1]), U::Word, false),
    e("ifcs_esp", G::Flight, S::Availability(&[3, 2, 8, 2, 2]), U::Word, false),
    e("ifcs_schwerkraft", G::Flight, S::Availability(&[3, 2, 8, 2, 3]), U::Word, false),
    e("ifcs_gsafe", G::Flight, S::Availability(&[3, 2, 8, 2, 4]), U::Word, false),
    e("ifcs_tempomat", G::Flight, S::Availability(&[3, 2, 8, 2, 5]), U::Word, false),
    e("ifcs_bremse_boost", G::Flight, S::Flag(&[3, 2, 8, 2, 6]), U::OnOff, false),
    e("ifcs_tempolimit", G::Flight, S::Availability(&[3, 2, 8, 2, 7]), U::Word, false),
    e("ifcs_naehe", G::Flight, S::Availability(&[3, 2, 8, 2, 8]), U::Word, false),
    e("ifcs_landehilfe", G::Flight, S::Availability(&[3, 2, 8, 2, 9]), U::Word, false),
    e("ifcs_stabilitaet", G::Flight, S::Availability(&[3, 2, 8, 2, 10]), U::Word, false),
    e("ifcs_kern", G::Flight, S::Availability(&[3, 2, 8, 2, 11]), U::Word, false),
    e("hud_scm", G::Flight, S::Flag(&[3, 2, 8, 2, 12]), U::OnOff, false),
    e("hud_nav", G::Flight, S::Flag(&[3, 2, 8, 2, 13]), U::OnOff, false),
    e("hud_namen", G::Flight, S::Flag(&[3, 2, 8, 2, 14]), U::OnOff, false),
    e("kursvorhersage", G::Flight, S::Flag(&[3, 2, 8, 2, 15]), U::OnOff, false),
    e("ifcs_wind", G::Flight, S::Availability(&[3, 2, 8, 2, 16]), U::Word, false),
    e("gsafe_boost_aus", G::Flight, S::Flag(&[3, 2, 8, 2, 17]), U::YesNo, false),
    e("ifcs_befehl", G::Flight, S::Availability(&[3, 2, 8, 2, 18]), U::Word, false),
    e("lichtverstaerkung", G::Flight, S::LightAmp(&[8, 1], &[3, 2, 8, 2, 19]), U::OnOff, false),
    // Quantum travel: `VehicleState.quantum_travel` (3.2.13), new in 5.0.
    e(
        "quantum_status",
        G::Flight,
        S::Choice(
            &[3, 2, 13, 1],
            &["", "tm_c_q_aus", "tm_c_q_bereit", "tm_c_q_ausrichten", "tm_c_q_reise", "tm_c_q_abkuehlen"],
        ),
        U::Word,
        false,
    ),
    e("quantum_aufladen", G::Flight, S::Float(&[3, 2, 13, 2]), U::Share, false),
    e("quantum_kalibrierung", G::Flight, S::Float(&[3, 2, 13, 3]), U::Share, false),
    e("quantum_ziel", G::Flight, S::Text(&[3, 2, 13, 4, 2]), U::Word, false),
    e("quantum_ankunft", G::Flight, S::OptFloat(&[3, 2, 13, 5]), U::Duration, false),
    e("quantum_strecke", G::Flight, S::Double(&[3, 2, 13, 6]), U::Distance, false),
    // Power: `VehicleState.power` (3.2.9).
    e("strom_kraftwerke", G::Power, S::Flag(&[3, 2, 9, 1]), U::OnOff, true),
    e("strom_triebwerke", G::Power, S::Flag(&[3, 2, 9, 2]), U::OnOff, true),
    e("strom_waffen", G::Power, S::Flag(&[3, 2, 9, 3]), U::OnOff, true),
    e("strom_kuehler", G::Power, S::Flag(&[3, 2, 9, 4]), U::OnOff, true),
    e("strom_lebenserhaltung", G::Power, S::Flag(&[3, 2, 9, 5]), U::OnOff, true),
    e("strom_gravitation", G::Power, S::Flag(&[3, 2, 9, 6]), U::OnOff, true),
    e("strom_sensoren", G::Power, S::Flag(&[3, 2, 9, 7]), U::OnOff, true),
    e("strom_schildgeneratoren", G::Power, S::Flag(&[3, 2, 9, 8]), U::OnOff, true),
    e("strom_schildemitter", G::Power, S::Flag(&[3, 2, 9, 9]), U::OnOff, true),
    // Without the gravity generators (6): some ships never report them as powered.
    e("strom_alle", G::Power, S::AllFlags(&[3, 2, 9], &[1, 2, 3, 4, 5, 7, 8, 9]), U::OnOff, false),
    // Shields: `VehicleState.shields` (3.2.10).
    e("schilde", G::Shields, S::Float(&[3, 2, 10, 1]), U::Share, true),
    e("schild_schwaechste", G::Shields, S::SmallestFloat(&[3, 2, 10, 2]), U::Share, false),
    e("schild_seiten", G::Shields, S::FloatCount(&[3, 2, 10, 2]), U::Pieces, false),
    // The sides of a shield with four sides, in the order of `VehicleShields.faces`: front, back, left, right.
    e("schild_vorn", G::Shields, S::NthFloat(&[3, 2, 10, 2], 0), U::Share, false),
    e("schild_hinten", G::Shields, S::NthFloat(&[3, 2, 10, 2], 1), U::Share, false),
    e("schild_links", G::Shields, S::NthFloat(&[3, 2, 10, 2], 2), U::Share, false),
    e("schild_rechts", G::Shields, S::NthFloat(&[3, 2, 10, 2], 3), U::Share, false),
    // Weapons: `WeaponsFrame` (4) and `TurretFrame` (8).
    e("waffen", G::Weapons, S::Count(&[4, 4]), U::Pieces, true),
    e("waffen_bereit", G::Weapons, S::CountWhere(&[4, 4], 3), U::Pieces, false),
    e("waffen_strom", G::Weapons, S::CountWhere(&[4, 4], 2), U::Pieces, false),
    e("waffen_im_preset", G::Weapons, S::CountWhere(&[4, 4], 4), U::Pieces, true),
    e("taeuschkoerper", G::Weapons, S::Countermeasure(1), U::Pieces, true),
    e("stoerer", G::Weapons, S::Countermeasure(2), U::Pieces, true),
    e("waffen_preset", G::Weapons, S::Text(&[4, 3]), U::Word, false),
    e("waffen_preset_nr", G::Weapons, S::Int(&[4, 2]), U::Plain, false),
    e("konvergenz", G::Weapons, S::Flag(&[4, 1, 1]), U::OnOff, false),
    e("grosse_anzeige", G::Weapons, S::Flag(&[4, 1, 2]), U::OnOff, false),
    e("praezisionslinien", G::Weapons, S::Flag(&[4, 1, 3]), U::OnOff, false),
    e("versetztes_feuer", G::Weapons, S::Flag(&[4, 1, 4]), U::OnOff, false),
    e("vorhalte_pips", G::Weapons, S::Flag(&[4, 1, 5]), U::OnOff, false),
    e("einzel_pips", G::Weapons, S::Flag(&[4, 1, 6]), U::OnOff, false),
    e("verblassende_pips", G::Weapons, S::Flag(&[4, 1, 7]), U::OnOff, false),
    e("gimbal_sperre", G::Weapons, S::Flag(&[4, 1, 8]), U::OnOff, false),
    e("turm_lichtverstaerkung", G::Weapons, S::Flag(&[8, 1]), U::OnOff, false),
    // Events: `EventsFrame` (5), counted while VerseKit is connected.
    e("ereignis_letztes", G::Events, S::LastEvent, U::Word, true),
    e("ereignis_tode", G::Events, S::EventCount(2), U::Pieces, true),
    e("ereignis_niedergestreckt", G::Events, S::EventCount(6), U::Pieces, true),
    e("ereignis_wiederbelebt", G::Events, S::EventCount(5), U::Pieces, false),
    e("ereignis_erscheinen", G::Events, S::EventCount(1), U::Pieces, false),
    e("ereignis_sitz_rein", G::Events, S::EventCount(3), U::Pieces, false),
    e("ereignis_sitz_raus", G::Events, S::EventCount(4), U::Pieces, true),
    // Force feedback: `ForceFeedbackFrame` (7), for hardware with feedback.
    e("rk_feuer", G::Feedback, S::Float(&[7, 4]), U::Plain, false),
    e("rk_ruetteln", G::Feedback, S::Float(&[7, 5]), U::Plain, false),
    e("rk_dreh_x_widerstand", G::Feedback, S::Float(&[7, 2, 1, 1]), U::Plain, false),
    e("rk_dreh_x_daempfung", G::Feedback, S::Float(&[7, 2, 1, 2]), U::Plain, false),
    e("rk_dreh_y_widerstand", G::Feedback, S::Float(&[7, 2, 2, 1]), U::Plain, false),
    e("rk_dreh_y_daempfung", G::Feedback, S::Float(&[7, 2, 2, 2]), U::Plain, false),
    e("rk_dreh_z_widerstand", G::Feedback, S::Float(&[7, 2, 3, 1]), U::Plain, false),
    e("rk_dreh_z_daempfung", G::Feedback, S::Float(&[7, 2, 3, 2]), U::Plain, false),
    e("rk_lauf_x_widerstand", G::Feedback, S::Float(&[7, 3, 1, 1]), U::Plain, false),
    e("rk_lauf_x_daempfung", G::Feedback, S::Float(&[7, 3, 1, 2]), U::Plain, false),
    e("rk_lauf_y_widerstand", G::Feedback, S::Float(&[7, 3, 2, 1]), U::Plain, false),
    e("rk_lauf_y_daempfung", G::Feedback, S::Float(&[7, 3, 2, 2]), U::Plain, false),
    e("rk_lauf_z_widerstand", G::Feedback, S::Float(&[7, 3, 3, 1]), U::Plain, false),
    e("rk_lauf_z_daempfung", G::Feedback, S::Float(&[7, 3, 3, 2]), U::Plain, false),
    // The tracked contract: `ActorState.tracked_contract.details` (6.2.7.2), new in 5.0.
    e("auftrag", G::Contract, S::Text(&[6, 2, 7, 2, 2]), U::Word, false),
    e("auftrag_geber", G::Contract, S::Text(&[6, 2, 7, 2, 3]), U::Word, false),
    e("auftrag_ziel", G::Contract, S::Text(&[6, 2, 7, 2, 4, 1]), U::Word, false),
    e("auftrag_fortschritt", G::Contract, S::Progress(&[6, 2, 7, 2], 5, 6), U::Word, false),
    e("auftrag_restzeit", G::Contract, S::Until(&[6, 2, 7, 2, 7]), U::Duration, false),
    // The game: `GameFrame` (9), its numbers of performance and network (9.5), new in 5.0.
    e(
        "spielzustand",
        G::Game,
        S::Choice(&[9, 1], &["", "tm_c_spiel_menue", "tm_c_spiel_laedt", "tm_c_spiel_im_spiel"]),
        U::Word,
        false,
    ),
    e("spielmodus", G::Game, S::Text(&[9, 3]), U::Word, false),
    e("menue_offen", G::Game, S::Flag(&[9, 2]), U::YesNo, false),
    e("fps", G::Game, S::Float(&[9, 5, 1]), U::Fps, false),
    e("bildzeit", G::Game, S::Float(&[9, 5, 2]), U::Millis, false),
    e("hauptthread", G::Game, S::Float(&[9, 5, 3]), U::Millis, false),
    e("renderthread", G::Game, S::Float(&[9, 5, 4]), U::Millis, false),
    e("grafikzeit", G::Game, S::OptFloat(&[9, 5, 5]), U::Millis, false),
    e("vram", G::Game, S::Int(&[9, 5, 6, 1]), U::Megabytes, false),
    e("vram_grenze", G::Game, S::Int(&[9, 5, 6, 2]), U::Megabytes, false),
    e("ping", G::Game, S::Float(&[9, 5, 7, 1]), U::Millis, false),
    e("paketverlust", G::Game, S::Float(&[9, 5, 7, 2]), U::Percent, false),
    e("netz_empfang", G::Game, S::Int(&[9, 5, 7, 3]), U::Bits, false),
    e("netz_senden", G::Game, S::Int(&[9, 5, 7, 4]), U::Bits, false),
    e("server_fps", G::Game, S::Float(&[9, 5, 8, 1]), U::Fps, false),
    e("server_bildzeit_min", G::Game, S::Float(&[9, 5, 8, 2]), U::Millis, false),
    e("server_bildzeit_max", G::Game, S::Float(&[9, 5, 8, 3]), U::Millis, false),
    e("universumszeit", G::Game, S::Int(&[9, 5, 9]), U::Moment, false),
    e("server_ruckler", G::Game, S::Int(&[9, 5, 8, 4]), U::Pieces, false),
    e("shard", G::Game, S::FirstText(&[9, 5], &[11, 10]), U::Word, false),
];

/// The symbol of a value as the reading of it calls for: the shield with as many stars as the CrimeStat, the emblem of
/// the jurisdiction where its name says UEE or Advocacy; [`icon`] for every other value and without a reading.
pub fn icon_of(entry: &Entry, reading: Option<&Reading>) -> &'static str {
    match (entry.key, reading) {
        ("straftat", Some(Reading::Whole(level))) => crate::cig_icons::crimestat(*level),
        ("hoheitsgebiet", Some(Reading::Text(name))) => {
            let name = name.to_lowercase();
            if name.contains("advocacy") {
                "cig-advocacy"
            } else if name.contains("uee") {
                "cig-uee"
            } else {
                icon(entry)
            }
        }
        _ => icon(entry),
    }
}

/// The symbol of a value: a symbol of the game (`cig-…`, [`crate::cig_icons`]) where CIG has one for it, else a
/// Lucide symbol (`tools/symbol-vorlagen/<name>.svg`) or, where Lucide has none that says it, a drawing of VerseKit
/// (`tools/symbol-eigene/<name>.svg`).
pub fn icon(entry: &Entry) -> &'static str {
    match entry.key {
        "konto" => "wallet",
        "landehilfe" => "plane-landing",
        "fortbewegung" => "footprints",
        "rolle" => "user",
        "sitz" | "ereignis_sitz_rein" | "ereignis_sitz_raus" => "armchair",
        "ort" => "cig-location",
        "hoheitsgebiet" => "landmark",
        "schutzzone" => "cig-armistice",
        "straftat" => "cig-crimestat-0",
        "arbeitsmodus" => "scan-eye",
        "quantum" | "quantum_status" | "quantum_aufladen" | "quantum_kalibrierung" => "cig-quantum",
        "quantum_ziel" => "target",
        "quantum_ankunft" => "timer",
        "quantum_strecke" => "route",
        "auftrag_restzeit" => "hourglass",
        "universumszeit" => "calendar-clock",
        "fps" | "bildzeit" | "hauptthread" | "renderthread" | "grafikzeit" => "gauge",
        "gesundheit" => "cig-health",
        "sauerstoff" => "cig-oxygen",
        "hunger" => "cig-hunger",
        "durst" => "cig-thirst",
        "koerpertemperatur" => "cig-temperature",
        "puls" => "activity",
        "schwerkraft" | "g_kraft" | "g_hoechst" => "weight",
        "druck" => "gauge",
        "rausch" => "wine",
        "aussentemperatur" => "thermometer-sun",
        "strahlung" => "cig-radiation",
        "atemluft" => "cig-suffocation",
        "schiff_kennung" => "tag",
        "hersteller" => "factory",
        "zustand" => "shield-half",
        "licht" => "sun",
        "tueren" => "door-open",
        "tuerschloss" => "lock",
        "tempo" => "gauge",
        "wasserstoff" => "fuel",
        "hoehe" => "mountain",
        "radarhoehe" => "radar",
        "steigrate" => "arrow-up-down",
        "dichte" => "cloud",
        "kurs" => "navigation",
        "kompass" => "compass",
        "gelandet" | "fahrwerk" => "plane-landing",
        "vtol" => "plane-takeoff",
        "umbau" => "rotate-cw",
        "lichtverstaerkung" | "turm_lichtverstaerkung" => "eye",
        "taeuschkoerper" | "stoerer" => "cig-countermeasures",
        "ereignis_letztes" => "siren",
        "ereignis_tode" => "skull",
        "ereignis_niedergestreckt" => "hand",
        "ereignis_wiederbelebt" => "rotate-ccw",
        "ereignis_erscheinen" => "person-standing",
        // Every warning lamp has a symbol of its own; the board of all of them keeps the triangle.
        "warn_pwr" => "zap",
        "warn_wpn" => "crosshair",
        "warn_thr" => "flame",
        "warn_shld" => "shield-alert",
        "warn_cool" => "snowflake",
        "warn_qdrv" => "orbit",
        "warn_radr" => "satellite-dish",
        "warn_prox" => "fold-horizontal",
        "warn_hit" => "target-hit",
        "warn_misl" => "rocket",
        "warn_tafel" => "triangle-alert",
        key if key.starts_with("boost_") => "zap",
        _ => match entry.group {
            Group::Player => "user",
            Group::Vitals => "heart-pulse",
            Group::Environment => "sun",
            Group::Ship => "rocket",
            Group::Flight => "sliders-horizontal",
            Group::Power => "power",
            Group::Shields => "shield",
            Group::Weapons => "crosshair",
            Group::Events => "siren",
            Group::Feedback => "joystick",
            Group::Contract => "clipboard-list",
            Group::Game => "server",
        },
    }
}

/// The entry with this key.
pub fn entry(key: &str) -> Option<&'static Entry> {
    CATALOG.iter().find(|entry| entry.key == key)
}

/// The entries of one group, in catalogue order.
pub fn of_group(group: Group) -> impl Iterator<Item = &'static Entry> {
    CATALOG.iter().filter(move |entry| entry.group == group)
}

/// The reading written for people, with its unit, in `lang`.
pub fn shown_in(lang: Lang, entry: &Entry, reading: &Reading) -> String {
    let sign = entry.unit.sign();
    let with_sign = |text: String| if sign.is_empty() { text } else { format!("{text} {sign}") };
    if entry.key == "kompass"
        && let Reading::Number(heading) = reading
    {
        return super::compass::shown_in(lang, *heading);
    }
    if let Some(short) = short_shard(entry, reading) {
        return short;
    }
    if entry.key == "warn_tafel"
        && let Reading::Text(codes) = reading
    {
        let lit = lamp_states(codes).into_iter().filter(|s| lamp_is_lit(*s)).count();
        return if lit == 0 {
            language::t_in(lang, "tm_warn_tafel_ruhig")
        } else {
            language::tf_in(lang, "tm_warn_tafel_an", &[("0", language::Arg::from(lit as i64))])
        };
    }
    match reading {
        Reading::Number(value) if entry.unit == Unit::Duration => {
            let seconds = value.max(0.0).round() as i64;
            let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
            if hours > 0 {
                format!("{hours}:{minutes:02}:{seconds:02} h")
            } else {
                format!("{minutes}:{seconds:02} min")
            }
        }
        Reading::Number(value) if entry.unit == Unit::Distance => {
            if value.abs() < 10_000.0 {
                format!("{} m", formats::count(lang, value.round() as i64))
            } else {
                format!("{} km", formats::count(lang, (value / 1000.0).round() as i64))
            }
        }
        Reading::Number(value) => {
            let (value, places) = match entry.unit {
                Unit::Share => (value * 100.0, 0),
                Unit::G | Unit::Atm | Unit::KgPerCubicMetre | Unit::Plain => (*value, 2),
                Unit::Celsius | Unit::Millis | Unit::Percent => (*value, 1),
                Unit::Metres if value.abs() < 100.0 => (*value, 1),
                _ => (*value, 0),
            };
            let text = if places == 0 {
                formats::count(lang, value.round() as i64)
            } else {
                formats::fixed(lang, value, places)
            };
            with_sign(text)
        }
        Reading::Whole(millis) if entry.unit == Unit::Moment => moment_text(*millis),
        Reading::Whole(value) if entry.unit == Unit::Bits => with_sign(formats::count(lang, value / 1000)),
        Reading::Whole(value) => with_sign(formats::count(lang, *value)),
        Reading::Flag(on) => {
            let key = match (entry.unit, on) {
                (Unit::YesNo, true) => "tm_c_ja",
                (Unit::YesNo, false) => "tm_c_nein",
                (_, true) => "tm_c_an",
                (_, false) => "tm_c_aus",
            };
            language::t_in(lang, key)
        }
        Reading::Text(text) => text.clone(),
        Reading::Choice(key) => language::t_in(lang, key),
        Reading::Landing(landing) => match landing {
            Landing::Landed => language::t_in(lang, "tm_c_gelandet"),
            Landing::Level => "–".to_string(),
            Landing::Sinking { .. } => {
                let seconds = landing.seconds().unwrap_or_default().round() as i64;
                language::tf_in(lang, "tm_lande_sekunden", &[("0", language::Arg::from(seconds))])
            }
        },
    }
}

/// The height and the sink speed behind the landing aid, written as their own tiles write them; `None` unless the
/// ship comes down.
pub fn landing_parts(lang: Lang, reading: &Reading) -> Option<[String; 2]> {
    let Reading::Landing(Landing::Sinking { distance, speed }) = reading else { return None };
    let written =
        |key: &str, value: f64| entry(key).map(|e| shown_in(lang, e, &Reading::Number(value))).unwrap_or_default();
    Some([written("radarhoehe", *distance), written("steigrate", -speed)])
}

/// The three lines of the landing aid where there is room for them: the time, the height and the sink speed.
pub fn landing_lines(lang: Lang, entry: &Entry, reading: &Reading) -> Option<[String; 3]> {
    let [distance, speed] = landing_parts(lang, reading)?;
    let part = |key: &str, value: String| language::tf_in(lang, key, &[("0", value.into())]);
    Some([
        part("tm_lande_boden", shown_in(lang, entry, reading)),
        part("tm_lande_abstand", distance),
        part("tm_lande_sinkrate", speed),
    ])
}

/// The one line of the landing aid where a list has room for more than the seconds: `96 m · 8 s`.
pub fn row_text(entry: &Entry, reading: &Reading) -> Option<String> {
    let lang = language::current();
    let [distance, _] = landing_parts(lang, reading)?;
    let seconds = shown_in(lang, entry, reading);
    Some(language::tf_in(lang, "tm_lande_reihe", &[("0", distance.into()), ("1", seconds.into())]))
}

/// The separator of the names of a place in the telemetry (`Stanton › Hurston › Lorville`).
pub const PLACE_SEPARATOR: &str = " › ";

/// A value that is a path of names (the location) as the place itself, its last name; `None` for any other value.
/// Tiles and keys write the place alone, the whole path stands on hover.
pub fn place_of(entry: &Entry, reading: &Reading) -> Option<String> {
    let (Source::Names(_), Reading::Text(path)) = (entry.source, reading) else { return None };
    path.rsplit(PLACE_SEPARATOR).map(str::trim).find(|p| !p.is_empty()).map(str::to_string)
}

/// Words of a place name and the fewer words that stand for them, in the order they are tried.
const PLACE_SHORTER: &[(&str, &str)] = &[
    ("Service Station", "Station"),
    ("Rest Stop", "Rest"),
    ("Processing Facility", "Facility"),
    ("Manufacturing Facility", "Facility"),
    ("Rehabilitation Facility", "Facility"),
    ("Distribution Centre", "Distribution"),
    ("Distribution Center", "Distribution"),
    ("Transport Hub", "Hub"),
    ("Production Complex", "Complex"),
    ("Research Outpost", "Outpost"),
];

/// The place name with the filler words of [`PLACE_SHORTER`] left out (`People's Service Station Alpha` becomes
/// `People's Station Alpha`); the last word, which tells the places apart, is never touched.
pub fn place_short(place: &str) -> String {
    PLACE_SHORTER.iter().fold(place.to_string(), |text, (long, short)| text.replace(long, short))
}

/// The code of a Lagrange station at the start of its name (`HUR-L3` of `HUR-L3 Thundering Express Station`).
fn lagrange_code(place: &str) -> Option<&str> {
    let code = place.split(' ').next()?;
    let (planet, point) = code.split_once("-L")?;
    let valid = planet.len() == 3
        && planet.chars().all(|c| c.is_ascii_uppercase())
        && point.len() == 1
        && matches!(point.as_bytes()[0], b'1'..=b'5');
    valid.then_some(code)
}

/// The forms of a place name from the whole to the shortest, each shorter than the one before: the whole name, the
/// name without its filler words, the code of a Lagrange station alone. A tile takes the first that fits.
pub fn place_forms(place: &str) -> Vec<String> {
    let mut forms = vec![place.to_string()];
    for form in [Some(place_short(place)), lagrange_code(place).map(str::to_string)].into_iter().flatten() {
        if form.chars().count() < forms.last().map_or(usize::MAX, |last| last.chars().count()) {
            forms.push(form);
        }
    }
    forms
}

/// A moment in milliseconds since 1970 (UTC) as `2991-10-15 23:55`; the same in both languages.
fn moment_text(millis: i64) -> String {
    let minutes = millis.div_euclid(60_000);
    let (days, minute_of_day) = (minutes.div_euclid(1440), minutes.rem_euclid(1440));
    // Days since 1970 to a date of the Gregorian calendar (H. Hinnant, "civil_from_days").
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}", minute_of_day / 60, minute_of_day % 60)
}

/// The shard as the first line of the overlay writes it (`PTU use1b · 010`); `None` for every other value.
fn short_shard(entry: &Entry, reading: &Reading) -> Option<String> {
    match reading {
        Reading::Text(name) if entry.key == "shard" => Some(crate::shard::Shard { id: name.clone() }.short()),
        _ => None,
    }
}

/// The whole text of a value that [`shown_in`] writes shorter (the shard), for its hint; `None` where the shown
/// value is already whole.
pub fn whole_text(entry: &Entry, reading: &Reading) -> Option<String> {
    if let Some(lines) = landing_lines(language::current(), entry, reading) {
        return Some(lines.join(" · "));
    }
    let short = short_shard(entry, reading)?;
    match reading {
        Reading::Text(name) if *name != short => Some(name.clone()),
        _ => None,
    }
}

/// The reading short enough for a small tile or a key: large balances in thousands (k) or millions (M), a path of
/// names as its place alone, the rest as [`shown_in`] writes it.
pub fn short_in(lang: Lang, entry: &Entry, reading: &Reading) -> String {
    if let Some(place) = place_of(entry, reading) {
        return place_short(&place);
    }
    match (entry.unit, reading) {
        (Unit::Auec, Reading::Whole(v)) if v.abs() >= 1_000_000 => {
            format!("{}M", formats::fixed(lang, *v as f64 / 1e6, 1))
        }
        (Unit::Auec, Reading::Whole(v)) if v.abs() >= 10_000 => format!("{}k", (*v as f64 / 1e3).round() as i64),
        _ => shown_in(lang, entry, reading),
    }
}

/// The reading as said on hover: [`shown_in`], and for a flashing warning lamp that it flashes, which its word
/// alone does not tell.
pub fn said_in(lang: Lang, entry: &Entry, reading: &Reading) -> String {
    let shown = shown_in(lang, entry, reading);
    if entry.is_lamp() && matches!(lamp_state(Some(reading)), 3 | 5) {
        language::tf_in(lang, "tm_lampe_blinkt", &[("0", language::Arg::from(shown))])
    } else {
        shown
    }
}

/// A text the game sends for a value of text, as an example.
fn example_text(key: &str) -> &'static str {
    match key {
        "sitz" => "Pilot",
        "schiff_klasse" => "AEGS_Gladius",
        "schiff_kennung" => "Gladius",
        "hersteller" => "Aegis Dynamics",
        "waffen_preset" => "Alle Waffen",
        "ort" => "Stanton › Hurston › Lorville",
        "auftrag_fortschritt" => "2/5",
        _ => "Text",
    }
}

/// The reading of a value as the game sends it on a usual flight: the example of the Stream Deck sheets and of the
/// values to add on the overview.
pub fn usual(entry: &Entry) -> Reading {
    let whole = matches!(
        entry.source,
        Source::Int(_)
            | Source::IntFrom5(_)
            | Source::Level(_)
            | Source::Count(_)
            | Source::CountWhere(..)
            | Source::Countermeasure(_)
            | Source::FloatCount(_)
            | Source::EventCount(_)
    );
    match entry.source {
        Source::Flag(_) | Source::AllFlags(..) | Source::LightAmp(..) => Reading::Flag(true),
        Source::Text(_) | Source::FirstText(..) | Source::Names(_) | Source::Progress(..) => {
            Reading::Text(example_text(entry.key).to_string())
        }
        Source::Lamps => Reading::Text("1".repeat(LAMPS.len())),
        Source::Landing => Reading::Landing(Landing::Sinking { distance: 96.0, speed: 12.0 }),
        Source::Choice(_, names) => Reading::Choice(names.iter().copied().find(|n| !n.is_empty()).unwrap_or("")),
        Source::Availability(_) => Reading::Choice("tm_c_an"),
        Source::LastEvent => Reading::Choice(EVENT_NAMES[2]),
        _ if whole => Reading::Whole(match entry.unit {
            Unit::Auec => 1_234_567,
            Unit::Pieces => 4,
            Unit::Megabytes => 7_800,
            Unit::Bits => 480_000,
            Unit::Moment => 32_244_566_100_000,
            _ => 2,
        }),
        _ => Reading::Number(match (entry.key, entry.unit) {
            ("g_kraft" | "g_hoechst", _) => 3.4,
            (_, Unit::Share) => 0.78,
            (_, Unit::Bpm) => 72.0,
            (_, Unit::G | Unit::Atm) => 1.0,
            (_, Unit::Celsius) => 21.5,
            (_, Unit::MetresPerSecond) => 216.0,
            (_, Unit::Metres) => 1234.0,
            (_, Unit::Degrees) => 274.0,
            (_, Unit::Duration) => 95.0,
            (_, Unit::Distance) => 12_500_000.0,
            (_, Unit::Millis) => 8.3,
            (_, Unit::Fps) => 60.0,
            (_, Unit::Percent) => 0.4,
            (_, Unit::KgPerCubicMetre) => 1.2,
            _ => 0.42,
        }),
    }
}

/// [`shown_in`] in the language of this thread.
pub fn shown(entry: &Entry, reading: &Reading) -> String {
    shown_in(language::current(), entry, reading)
}
