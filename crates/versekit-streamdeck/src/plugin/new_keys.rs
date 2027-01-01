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

//! The faces of the keys of the new deck: which of its settings turns a key into a value, a warning lamp, a switch
//! that follows the state the game reports, or a page key with dots, what each of them shows from the telemetry, and
//! which of them move (a critical value and a warning blink, a switch whose new state is awaited runs a frame). A
//! value the game does not give stands as a dash, never as a zero; a key whose face does not move is never drawn
//! again for the sake of the clock.

use super::*;
use crate::paint::value_key::{
    ActionLook, BoostPhase, Face, LampLook, LampState, Level, QuantumLook, SideLook, SwitchLook, SwitchState,
    SwitchWords, ValueLook,
};
use versekit_core::telemetry::look::{Tone as SignalTone, lamp_tone};

/// The setting of a key "Telemetriewert" that turns it into a value of the new deck: `zahl`, `balken`, `ring`,
/// `skala`, `spur`, `boost` or `lampe`.
pub const SETTING_FACE: &str = "darstellung";
/// The setting of a key of a game action that makes it a switch with the state the game reports: the key of the
/// telemetry that carries the state.
pub const SETTING_STATE: &str = "zustand";
/// The setting of a switch whose telemetry says the opposite of what the key means (decoupled and coupled, locked
/// and unlocked): `true` turns it round.
pub const SETTING_INVERT: &str = "umkehren";
/// The settings of a page key: how many subpages its page has, and which one is shown.
pub const SETTING_DOTS: &str = "punkte";
pub const SETTING_DOT: &str = "punkt";
/// A key of the column of areas (`true`): drawn with the area large and the open page under it.
pub const SETTING_AREA: &str = "bereich";
/// A key whose writing and dots stay clear of the brackets ([`crate::draft::set_clear`]).
pub const SETTING_CLEAR: &str = "frei";
/// On the key of the active area: the number of the page it stands on, from 0.
pub const SETTING_HERE: &str = "seite_jetzt";
/// The setting of a dial of game actions with tabs: the list of its tabs.
pub const SETTING_TABS: &str = "reiter";
/// The press of this dial of game actions goes on to the next tab instead of sending an action.
pub(super) const SETTING_PRESS_TABS: &str = "druck_reiter";
/// The setting of a key of a game action of the new deck: `neu` draws an action (a dangerous one in red), `quantum`
/// the quantum key with its phases.
pub const SETTING_STYLE: &str = "stil";

/// The names of the colours of the key `farbe`, in the order of [`crate::draft::PALETTE`] (text keys).
pub(super) const COLOUR_WORDS: [&str; 7] = [
    "sd_z_farbe_gruen",
    "sd_z_farbe_blau",
    "sd_z_farbe_tuerkis",
    "sd_z_farbe_violett",
    "sd_z_farbe_pink",
    "sd_z_farbe_weiss",
    "sd_farbe_bernstein",
];

/// How many readings a trace keeps.
const SERIES_LENGTH: usize = 40;
/// How long a switch whose press the game has not yet answered runs its frame before it gives up.
const AWAIT_LIMIT: Duration = Duration::from_secs(3);
/// The time of one picture of a blinking face and of one step of a running frame.
/// One drawing round takes 75 ms, a little over 13 pictures a second; a blink lasts seven rounds.
const ROUND: Duration = Duration::from_millis(75);
const BLINK: Duration = Duration::from_millis(525);
const RUN_STEP: Duration = ROUND;
/// The most pictures per second that the movement of all keys together may send; the pictures of changed values
/// do not count, they always go.
const MOTION_RATE: usize = 13;

/// What a key of the new deck shows.
pub enum KeyFace {
    Value(ValueLook),
    Lamp(LampLook),
    Switch(SwitchLook),
    Side(SideLook),
    Action(ActionLook),
    Quantum(QuantumLook),
}

impl KeyFace {
    /// Does the picture of this face change with the clock?
    fn moves(&self) -> bool {
        match self {
            KeyFace::Value(look) => {
                let low = look.share.is_some_and(|s| s < 0.6);
                look.level == Level::Critical
                    || look.face == Face::Pulse
                    || (look.face == Face::Boost && look.boost == BoostPhase::Firing)
                    || (look.face == Face::Shield && low)
                    || (look.face == Face::Bar && look.share.is_some_and(|s| s < 0.2))
            }
            KeyFace::Lamp(look) => look.state == Some(LampState::Warning),
            KeyFace::Switch(look) => look.state == SwitchState::Moving,
            KeyFace::Side(_) => false,
            KeyFace::Action(look) => look.danger && look.hold > 0.0 && look.hold < 1.0,
            KeyFace::Quantum(look) => {
                use crate::draft::QuantumPhase::*;
                matches!(look.phase, Ready | Aligning | Travelling | Arriving | Cooling | Charging)
            }
        }
    }
}

impl Plugin {
    /// Is this key one of the new deck: a setting names its face?
    fn has_new_face(key: &Key) -> bool {
        if key.controller != Controller::Keypad {
            return false;
        }
        match key.action {
            Action::Telemetry => key.settings[SETTING_FACE].as_str().is_some(),
            Action::GameAction => {
                key.settings[SETTING_STATE].as_str().is_some_and(|id| !id.is_empty())
                    || key.settings[SETTING_STYLE].as_str().is_some()
            }
            Action::PageSwitch => {
                key.settings[SETTING_DOTS].as_u64().is_some_and(|n| n >= 1)
                    || key.settings[SETTING_STYLE].as_str() == Some("neu")
            }
            // The keys of VerseKit itself, where the profile says they are drawn after the design page.
            Action::Overlay
            | Action::Main
            | Action::MiningScanner
            | Action::ClickThrough
            | Action::Sounds
            | Action::AutoPage
            | Action::Colour
            | Action::StickyNotes
            | Action::Page
            | Action::Numbers
            | Action::Refinery
            | Action::Contested
            | Action::Version
            | Action::Ship => key.settings[SETTING_STYLE].as_str() == Some("neu"),
            _ => false,
        }
    }

    /// A switch of VerseKit itself (overlay, main window, scanner, click-through, sounds, memos): on or off as its
    /// state says, a dash while VerseKit sends none.
    fn own_switch_look(&self, key: &Key, state: Option<&State>) -> SwitchLook {
        let words = SwitchWords {
            on: self.t("sd_z_an").to_lowercase(),
            off: self.t("sd_z_aus").to_lowercase(),
            moving: self.t("sd_z_unterwegs").to_lowercase(),
            refused: self.t("sd_z_abgelehnt").to_lowercase(),
            missing: self.t("sd_z_fehlt").to_lowercase(),
        };
        let on = state.and_then(|state| match key.action {
            Action::Overlay => state.flag("overlay"),
            Action::Main => state
                .get("hauptfenster")
                .and_then(Value::as_str)
                .and_then(versekit_core::streamdeck::MainWindow::from_id)
                .map(|w| w == versekit_core::streamdeck::MainWindow::Front),
            action => state.get(action.id()).and_then(|v| v["an"].as_bool()),
        });
        let look = self.look(key);
        SwitchLook {
            name: self.key_name(key, look.label),
            state: match on {
                Some(true) => SwitchState::On,
                Some(false) => SwitchState::Off,
                None => SwitchState::Unknown,
            },
            phase: self.run_phase(),
            words,
            moment: self.moment(),
        }
    }

    /// The key that picks the main colour: the dots of the palette and the name of the colour chosen.
    fn colour_look(&self, key: &Key) -> ValueLook {
        let look = self.look(key);
        let mut value = ValueLook::new(&self.key_name(key, look.label), Face::Palette);
        let chosen = self.colour_chosen();
        value.share = Some(chosen as f32);
        value.value = Some(self.t(COLOUR_WORDS[chosen]));
        value
    }

    /// The place in the palette of the colour all keys are drawn in (green while none was chosen).
    pub(super) fn colour_chosen(&self) -> usize {
        match &self.scheme {
            crate::paint::Scheme::One(colour) => {
                let hex = colour.to_hex();
                crate::draft::PALETTE.iter().position(|p| p.eq_ignore_ascii_case(&hex)).unwrap_or(0)
            }
            _ => 0,
        }
    }

    /// A switch the game does not report: the state the plugin counted from the presses, with a question mark while
    /// it is unsure.
    fn counted_switch_look(&self, context: &str, key: &Key) -> SwitchLook {
        let counted = self.counted.get(context).copied().unwrap_or_default();
        let mark = if counted.sure { "" } else { "?" };
        let look = self.look(key);
        SwitchLook {
            name: self.key_name(key, look.label),
            state: if counted.on { SwitchState::On } else { SwitchState::Off },
            phase: self.run_phase(),
            words: SwitchWords {
                on: format!("{}{mark}", self.t("sd_z_an").to_lowercase()),
                off: format!("{}{mark}", self.t("sd_z_aus").to_lowercase()),
                moving: self.t("sd_z_unterwegs").to_lowercase(),
                refused: self.t("sd_z_abgelehnt").to_lowercase(),
                missing: self.t("sd_z_fehlt").to_lowercase(),
            },
            moment: self.moment(),
        }
    }

    /// The face of a key of VerseKit itself other than a switch: a page key as an action key, a figure, the version
    /// and the last ship as values.
    pub(super) fn own_value_look(&self, key: &Key, state: Option<&State>) -> KeyFace {
        let look = self.look(key);
        let name = self.key_name(key, look.label.clone());
        let mut value = ValueLook::new(&name, Face::Number);
        value.moment = self.moment();
        match key.action {
            Action::Page => {
                return KeyFace::Action(ActionLook {
                    name,
                    symbol: key.settings["symbol"].as_str().filter(|s| !s.is_empty()).unwrap_or(look.icon).to_string(),
                    danger: false,
                    hold: 0.0,
                    pressed: false,
                });
            }
            Action::Numbers => {
                let chosen = self.number_chosen(key);
                if let Some((text, _)) = self.number_text(&chosen) {
                    // The design writes the letter of the size apart (`+1,2 M`) and the currency below.
                    let money = !chosen.starts_with("bauplaene");
                    let text = if money { text.replacen('-', "−", 1) } else { text };
                    let spaced = match text.chars().last() {
                        Some(c @ ('k' | 'M' | 'B')) => format!("{} {c}", &text[..text.len() - 1]),
                        _ => text.clone(),
                    };
                    let level = match text.chars().next() {
                        Some('+') if money => Level::Gain,
                        Some('−') => Level::Critical,
                        _ => Level::Good,
                    };
                    let (number, unit) = match chosen.as_str() {
                        "bauplaene_neu" => (spaced, self.t("sd_z_bauplaene")),
                        _ if money => (spaced, "aUEC".to_string()),
                        _ => (text, String::new()),
                    };
                    // The blueprints known of all there are: a ring filled by that share, the known ones inside.
                    let known = (chosen == "bauplaene").then(|| {
                        let (have, all) = number.split_once('/')?;
                        let (have, all) = (have.trim().parse::<f32>().ok()?, all.trim().parse::<f32>().ok()?);
                        (all > 0.0).then(|| (have, (have / all).clamp(0.0, 1.0)))
                    });
                    if let Some(Some((have, share))) = known {
                        value.face = Face::Ring;
                        value.share = Some(share);
                        value.value = Some((have as i64).to_string());
                    } else {
                        value.value = Some(number);
                    }
                    value.unit = unit;
                    value.level = level;
                }
            }
            Action::Version => {
                let mut parts = env!("CARGO_PKG_VERSION").split('.');
                let (major, minor) = (parts.next().unwrap_or("5"), parts.next().unwrap_or("0"));
                value.value = Some(format!("{major}.{minor}"));
                value.unit = self.t("sd_z_aktuell");
            }
            Action::Ship => {
                value.value = state.and_then(|s| streamdeck::telemetry_of(s, "schiff_klasse")).map(|(text, _)| text);
            }
            Action::Refinery | Action::Contested => {
                // A ring with the time left; a dash while nothing runs.
                value.face = Face::Ring;
                let refinery = key.action == Action::Refinery;
                let entry = state.and_then(|s| s.get(if refinery { "raffinerie" } else { "contested" }));
                let field = if refinery { "naechste" } else { "sekunden" };
                if let Some(seconds) = entry.and_then(|e| e[field].as_u64()) {
                    // On the ring the clock without the leading zero: shorter, the same minute.
                    let clock = streamdeck::clock(seconds);
                    value.value = Some(clock.strip_prefix('0').map_or_else(|| clock.clone(), str::to_string));
                    // The progress VerseKit gives; a VerseKit without it has no more than the usual lengths.
                    let total = if refinery { 900.0 } else { 7200.0 };
                    let share = entry.and_then(|e| e[streamdeck::PROGRESS].as_f64());
                    let share = share.map_or(1.0 - seconds as f32 / total, |share| share as f32);
                    value.share = Some(share.clamp(0.0, 1.0));
                    value.level = if refinery { Level::Good } else { Level::Attention };
                }
            }
            _ => {}
        }
        KeyFace::Value(value)
    }

    /// The moment of the blinking and of the running curves: the frame counter of the design page, 100 ms a step.
    pub(super) fn moment(&self) -> f64 {
        self.clock_ms() as f64 / 100.0
    }

    /// The milliseconds since the plugin began; the clock of the blinking and of the running frames.
    fn clock_ms(&self) -> u128 {
        self.now().saturating_duration_since(self.epoch).as_millis()
    }

    pub(super) fn blink_on(&self) -> bool {
        (self.clock_ms() / BLINK.as_millis()).is_multiple_of(2)
    }

    /// Where a running frame stands, 0 to 1, in steps of one ninth.
    fn run_phase(&self) -> f32 {
        ((self.clock_ms() / RUN_STEP.as_millis()) % 9) as f32 / 9.0
    }

    /// The face of a key of the new deck now; `None` for a key that is none.
    pub fn face_of(&self, context: &str) -> Option<KeyFace> {
        let key = self.keys.get(context)?;
        if !Self::has_new_face(key) {
            return None;
        }
        let state = self.values();
        Some(match key.action {
            Action::Telemetry => match key.settings[SETTING_FACE].as_str()? {
                "lampe" => KeyFace::Lamp(self.lamp_look(key, state)),
                // A warning lamp is a lamp in every face: a number or a bar would not show its state.
                _ if Self::shows_warning(key) => KeyFace::Lamp(self.lamp_look(key, state)),
                _ => KeyFace::Value(self.value_look(key, state)),
            },
            // A switch of a dangerous action (all power off) stands in red with its ring while it is held, and
            // for a moment after it was let go too early: a short tap sends nothing.
            Action::GameAction
                if key.settings[SETTING_STATE].as_str().is_some_and(|id| !id.is_empty())
                    && Self::dangerous(key)
                    && (self.guarded.contains_key(context) || self.hold_hint.contains_key(context)) =>
            {
                let mut look = self.action_look(context, key);
                look.danger = true;
                KeyFace::Action(look)
            }
            Action::GameAction if key.settings[SETTING_STATE].as_str().is_some_and(|id| !id.is_empty()) => {
                KeyFace::Switch(self.switch_look(context, key, state))
            }
            Action::Overlay
            | Action::Main
            | Action::MiningScanner
            | Action::ClickThrough
            | Action::Sounds
            | Action::AutoPage
            | Action::StickyNotes => KeyFace::Switch(self.own_switch_look(key, state)),
            Action::Colour => KeyFace::Value(self.colour_look(key)),
            Action::Page | Action::Numbers | Action::Refinery | Action::Contested | Action::Version | Action::Ship => {
                self.own_value_look(key, state)
            }
            Action::GameAction if Self::counts(key) => KeyFace::Switch(self.counted_switch_look(context, key)),
            Action::GameAction if key.settings[SETTING_STYLE].as_str() == Some("quantum") => {
                KeyFace::Quantum(self.quantum_look(key, state))
            }
            Action::GameAction => KeyFace::Action(self.action_look(context, key)),
            // A key of a selection page names one page: symbol and name, large. The keys of the column of areas
            // say so and are drawn as such.
            Action::PageSwitch if key.settings[SETTING_AREA] != true && !key.settings[SETTING_DOTS].is_u64() => {
                KeyFace::Action(self.action_look(context, key))
            }
            _ => KeyFace::Side(self.side_look(key)),
        })
    }

    /// The picture of a key of the new deck, or `None` for a key that has another face.
    pub fn face_png(&self, context: &str, colours: &crate::paint::KeyColours) -> Option<Vec<u8>> {
        use crate::paint::value_key as draw;
        self.prepare_drawing(context);
        let face = self.face_of(context)?;
        let Some(note) = self.face_note(context) else {
            return Some(match face {
                KeyFace::Value(look) => draw::value_png(&look, colours),
                KeyFace::Lamp(look) => draw::lamp_png(&look, colours),
                KeyFace::Switch(look) => draw::switch_png(&look, colours),
                KeyFace::Side(look) => draw::side_png(&look, colours),
                KeyFace::Action(look) => draw::action_png(&look, colours),
                KeyFace::Quantum(look) => draw::quantum_png(&look, colours),
            });
        };
        // The key of the shown page stands on the main colour: its note is dark there.
        let on_colour = matches!(&face, KeyFace::Side(look) if look.here);
        let moment = match &face {
            KeyFace::Value(look) => look.moment,
            KeyFace::Lamp(look) => look.moment,
            KeyFace::Switch(look) => look.moment,
            KeyFace::Quantum(look) => look.moment,
            KeyFace::Side(_) | KeyFace::Action(_) => 0.0,
        };
        Some(draw::noted_png(colours, moment, &note.word, note.tone, on_colour, |ctx| match &face {
            KeyFace::Value(look) => draw::value_svg(look, ctx),
            KeyFace::Lamp(look) => draw::lamp_svg(look, ctx),
            KeyFace::Switch(look) => draw::switch_svg(look, ctx),
            KeyFace::Side(look) => draw::side_svg(look, ctx),
            KeyFace::Action(look) => draw::action_svg(look, ctx),
            KeyFace::Quantum(look) => draw::quantum_svg(look, ctx),
        }))
    }

    /// The language and the arrangement the key `context` is drawn in.
    pub(super) fn prepare_drawing(&self, context: &str) {
        crate::draft::set_english(self.lang() == versekit_core::language::Lang::En);
        crate::draft::set_clear(self.keys.get(context).is_some_and(|k| k.settings[SETTING_CLEAR] == true));
    }

    /// What an action key shows: its name and symbol; a dangerous one in red with how far it is held.
    pub(super) fn action_look(&self, context: &str, key: &Key) -> ActionLook {
        let look = self.look(key);
        ActionLook {
            name: self.key_name(key, look.label),
            symbol: key.settings["symbol"].as_str().unwrap_or("").to_string(),
            // Red is for a dangerous action and for a key the page draws in red without a hold (decline).
            danger: key.settings["gefaehrlich"].as_bool() == Some(true) || key.settings["rot"].as_bool() == Some(true),
            hold: self.hold_progress(context).unwrap_or(0.0),
            pressed: false,
        }
    }

    /// The quantum key: the phase the telemetry reports, how far it is, and the word or time inside the ring.
    pub(super) fn quantum_look(&self, _key: &Key, state: Option<&State>) -> QuantumLook {
        use crate::draft::QuantumPhase;
        let moment = self.moment();
        let off = QuantumLook { phase: QuantumPhase::Off, progress: 0.0, label: "aus".to_string(), moment };
        let Some(state) = state else { return off };
        if self.quantum_arrived_now() {
            return QuantumLook { phase: QuantumPhase::Arrived, progress: 1.0, label: "da".to_string(), ..off };
        }
        let share = |id: &str| streamdeck::telemetry_number(state, id).map(|v| v.clamp(0.0, 1.0) as f32);
        match streamdeck::telemetry_choice(state, "quantum_status").as_deref() {
            Some("tm_c_q_bereit") => QuantumLook { phase: QuantumPhase::Ready, label: String::new(), ..off },
            Some("tm_c_q_ausrichten") => QuantumLook {
                phase: QuantumPhase::Aligning,
                progress: share("quantum_kalibrierung").unwrap_or(0.0),
                label: "richtet aus".to_string(),
                ..off
            },
            Some("tm_c_q_reise") => {
                let remaining = streamdeck::telemetry_number(state, "quantum_ankunft");
                // How far the jump is: the time left against the longest time left seen since it began. Without a time
                // the ring stays empty.
                let progress = match (remaining, self.quantum_total) {
                    (Some(left), Some(total)) if total > 0.0 => (1.0 - left / total).clamp(0.0, 1.0) as f32,
                    _ => 1.0,
                };
                QuantumLook {
                    phase: if remaining.is_some_and(|left| left <= 15.0) {
                        QuantumPhase::Arriving
                    } else {
                        QuantumPhase::Travelling
                    },
                    progress,
                    label: streamdeck::telemetry_of(state, "quantum_ankunft")
                        .map_or_else(|| "–".to_string(), |(text, _)| text),
                    ..off
                }
            }
            Some("tm_c_q_abkuehlen") => {
                QuantumLook { phase: QuantumPhase::Cooling, progress: 0.5, label: "kühlt ab".to_string(), ..off }
            }
            _ => match share("quantum_aufladen") {
                Some(v) if v >= 1.0 => {
                    QuantumLook { phase: QuantumPhase::Charged, progress: 1.0, label: "geladen".to_string(), ..off }
                }
                Some(v) if v > 0.0 => {
                    QuantumLook { phase: QuantumPhase::Charging, progress: v, label: "lädt".to_string(), ..off }
                }
                _ => off,
            },
        }
    }

    /// The name on a key: the one the profile gives it, else the short name of the value.
    fn key_name(&self, key: &Key, fallback: String) -> String {
        key.settings["name"].as_str().filter(|n| !n.is_empty()).map_or(fallback, str::to_string)
    }

    /// The way the design writes a few readings: the height in kilometres, the pressure in hectopascal, the signed rate
    /// of climb, ready out of all weapons, a unit word for the counters, the state of the air and of the intoxication
    /// in words. Where the telemetry gives no number the reading stays as it is.
    fn design_form(&self, id: &str, state: &State, look: &mut ValueLook) {
        let english = self.lang() == versekit_core::language::Lang::En;
        let group = |n: i64| -> String {
            let text = n.abs().to_string();
            let mut out = String::new();
            for (i, c) in text.chars().enumerate() {
                if i > 0 && (text.len() - i).is_multiple_of(3) {
                    out.push(if english { ',' } else { '.' });
                }
                out.push(c);
            }
            if n < 0 { format!("-{out}") } else { out }
        };
        let decimal = |v: f64, places: usize| -> String {
            let text = format!("{v:.places$}");
            if english { text } else { text.replace('.', ",") }
        };
        let number = streamdeck::telemetry_number(state, id);
        match (id, number) {
            ("hoehe", Some(m)) if m.abs() >= 1000.0 => {
                look.value = Some(decimal(m / 1000.0, 1));
                look.unit = "km".into();
            }
            ("druck", Some(atm)) => {
                look.value = Some(group((atm * 1013.25).round() as i64));
                look.unit = "hPa".into();
            }
            ("steigrate", Some(rate)) => {
                look.value = Some(format!("{}{}", if rate >= 0.0 { "+" } else { "-" }, rate.abs().round()))
            }
            ("g_kraft", Some(g)) => {
                look.value = Some(decimal(g, 1));
                look.unit = "g".into();
            }
            ("taeuschkoerper" | "stoerer", Some(count)) => {
                look.value = Some((count.round() as i64).to_string());
                look.unit = self.t("sd_z_werfen");
            }
            ("waffen_bereit", Some(ready)) => {
                let all = streamdeck::telemetry_number(state, "waffen").unwrap_or(ready);
                look.value = Some(format!("{} / {}", ready.round(), all.round()));
                look.unit = self.t("sd_z_bereit");
            }
            ("strahlung", Some(dose)) => {
                look.value = Some(dose.round().to_string());
                look.share = Some(dose.clamp(0.0, 100.0) as f32 / 100.0);
                look.level = if dose < 40.0 {
                    Level::Good
                } else if dose < 75.0 {
                    Level::Attention
                } else {
                    Level::Critical
                };
            }
            ("straftat", Some(stars)) => {
                look.level = if stars < 0.5 { Level::Good } else { Level::Critical };
                if stars >= 0.5 {
                    look.value = Some(format!("{} {}", self.t("sd_rg_cs"), stars.round()));
                    look.unit = String::new();
                }
            }
            ("auftrag_fortschritt", _) => {
                if let Some((done, all)) = streamdeck::telemetry_of(state, id)
                    .and_then(|(t, _)| t.split_once('/').map(|(a, b)| (a.trim().to_string(), b.trim().to_string())))
                {
                    look.value = Some(format!("{done} / {all}"));
                    look.unit = self.t("sd_z_ziele");
                }
            }
            // The task of the player stands in orange while there is one.
            ("arbeitsmodus", _) => {
                if streamdeck::telemetry_choice(state, id).is_some_and(|c| c != "tm_c_am_inaktiv") {
                    look.level = Level::Attention;
                }
            }
            ("rausch", Some(level)) if level < 0.5 => look.value = Some(self.t("sd_z_nuechtern")),
            ("konto", Some(balance)) if balance.abs() >= 1_000_000.0 => {
                look.value = Some(format!("{} M", decimal(balance / 1_000_000.0, 1)));
                look.unit = "aUEC".into();
            }
            ("gelandet", _) => look.value = look.value.take().map(|v| v.to_lowercase()),
            ("atemluft", _) => {
                let good = streamdeck::telemetry_on(state, id) == Some(true);
                look.value = Some(self.t(if good { "sd_z_luft_gut" } else { "sd_z_luft_giftig" }));
                look.unit = self.t(if good { "sd_z_luft_atembar" } else { "sd_z_luft_helm" });
                look.level = if good { Level::Good } else { Level::Critical };
            }
            _ => {}
        }
    }

    fn value_look(&self, key: &Key, state: Option<&State>) -> ValueLook {
        let id = key.settings[streamdeck::SETTING_VALUE].as_str().unwrap_or(streamdeck::SUGGESTED_KEYS[0]);
        let entry = catalog::entry(id);
        let name = self.key_name(key, entry.map(|e| e.short_name_in(self.lang())).unwrap_or_else(|| id.to_string()));
        let face = match key.settings[SETTING_FACE].as_str() {
            Some("balken") => Face::Bar,
            Some("ring") => Face::Ring,
            Some("skala") => Face::Scale,
            Some("spur") => Face::Trace,
            Some("herz") => Face::Pulse,
            Some("boost") => Face::Boost,
            Some("modus") => Face::Mode,
            Some("schild") => Face::Shield,
            Some("kompass") => Face::Compass,
            Some("punkt") => Face::Dot,
            _ => Face::Number,
        };
        let mut look = ValueLook::new(&name, face);
        look.moment = self.moment();
        let Some(state) = state else { return look };
        if face == Face::Dot {
            // A part that is there or not: the dot stands lit while the game says it is on, and dark when it is off.
            let on = streamdeck::telemetry_on(state, id)
                .or_else(|| streamdeck::telemetry_choice(state, id).map(|c| c == "tm_c_an"));
            if let Some(on) = on {
                look.value = Some(String::new());
                look.level = if on { Level::Good } else { Level::Plain };
            }
            return look;
        }
        let Some((text, share)) = streamdeck::telemetry_of(state, id) else { return look };
        // The reading as the telemetry writes it: the number, then its unit (`312 m/s`, `71 %`).
        match text.split_once(' ') {
            // A degree mark stands directly at the number (`58°`), any other unit below it.
            Some((number, unit)) if unit.starts_with('°') => look.value = Some(format!("{number}°")),
            Some((number, unit)) if unit != "%" && number.chars().any(|c| c.is_ascii_digit()) => {
                look.value = Some(number.to_string());
                look.unit = unit.to_string();
            }
            _ => look.value = Some(text.clone()),
        }
        look.share = share.map(|s| s as f32);
        self.design_form(id, state, &mut look);
        match crate::plugin::telemetry_bar(share, streamdeck::telemetry_gauge(state, id)) {
            Some(crate::render::Bar::Fill { colour, .. }) => {
                look.level = match colour {
                    Some("gelb" | "orange") => Level::Attention,
                    Some("rot") => Level::Critical,
                    Some("gruen") => Level::Good,
                    _ => Level::Plain,
                };
            }
            Some(crate::render::Bar::Scale { at, stops }) => look.scale = Some((stops, at)),
            None => {}
        }
        // The mark on the colour scale sits where the design puts it: the body between 34 and 40 degrees, the
        // outside between -60 and 80.
        let range: Option<(f64, f64)> = match id {
            "koerpertemperatur" => Some((34.0, 40.0)),
            "aussentemperatur" => Some((-60.0, 80.0)),
            _ => None,
        };
        if let (Some((low, high)), Some(v), Some((stops, _))) =
            (range, streamdeck::telemetry_number(state, id), look.scale.clone())
        {
            look.scale = Some((stops, (((v - low) / (high - low)).clamp(0.0, 1.0) * 100.0).round() as u8));
        }
        if face == Face::Trace {
            look.series = self.trace_of(id);
        }
        if face == Face::Pulse {
            look.beats = self.beats.get(id).cloned();
        }
        if face == Face::Boost {
            look.boost = boost_phase(state);
            look.level = if look.boost == BoostPhase::Critical { Level::Critical } else { Level::Plain };
            look.word = self.t(match look.boost {
                BoostPhase::Full => "sd_z_boost_voll",
                BoostPhase::Firing => "sd_z_boost_zuendet",
                BoostPhase::Critical => "sd_z_boost_leer",
                BoostPhase::Charging => "sd_z_boost_laedt",
            });
        }
        look
    }

    /// The last readings of a value, drawn between its smallest and its largest of them.
    fn trace_of(&self, id: &str) -> Vec<f32> {
        let Some(series) = self.series.get(id) else { return Vec::new() };
        let low = series.iter().copied().fold(f32::INFINITY, f32::min);
        let high = series.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let span = high - low;
        series.iter().map(|v| if span < 1e-6 { 0.5 } else { (v - low) / span }).collect()
    }

    /// Remembers the reading of every value a visible trace key shows; called with each new state.
    pub(super) fn record_series(&mut self) {
        let Some(state) = (if self.missing.is_none() { &self.state } else { &self.own_state }).as_ref() else { return };
        // The longest time left of the quantum jump under way, to know how far it is.
        self.quantum_total = if streamdeck::telemetry_choice(state, "quantum_status").as_deref() == Some("tm_c_q_reise")
        {
            let left = streamdeck::telemetry_number(state, "quantum_ankunft");
            left.map(|left| left.max(self.quantum_total.unwrap_or(0.0)))
        } else {
            None
        };
        // The traces of the keys, and the two the fields of the dials draw (the speed and the frame rate).
        let mut ids: std::collections::BTreeSet<String> = self
            .keys
            .values()
            .filter(|k| k.action == Action::Telemetry && k.settings[SETTING_FACE].as_str() == Some("spur"))
            .filter_map(|k| k.settings[streamdeck::SETTING_VALUE].as_str().map(str::to_string))
            .collect();
        ids.extend(["tempo", "fps"].map(String::from));
        for id in ids {
            let Some(number) = streamdeck::telemetry_number(state, &id) else { continue };
            let series = self.series.entry(id).or_default();
            series.push_back(number as f32);
            while series.len() > SERIES_LENGTH {
                series.pop_front();
            }
        }
        self.count_beats();
        self.note_dials();
    }

    /// Notes the pulse of every value a heart curve may show, so that its beats run on through a change.
    fn count_beats(&mut self) {
        let Some(state) = (if self.missing.is_none() { &self.state } else { &self.own_state }).as_ref() else { return };
        let mut ids: std::collections::BTreeSet<String> = self
            .keys
            .values()
            .filter(|k| k.action == Action::Telemetry && k.settings[SETTING_FACE].as_str() == Some("herz"))
            .filter_map(|k| k.settings[streamdeck::SETTING_VALUE].as_str().map(str::to_string))
            .collect();
        ids.insert("puls".to_string());
        let read: Vec<(String, f64)> = ids
            .into_iter()
            .filter_map(|id| {
                let (text, _) = streamdeck::telemetry_of(state, &id)?;
                Some((id, crate::paint::value_key::number_of(&text)?))
            })
            .collect();
        let now = self.moment() / 10.0;
        for (id, pulse) in read {
            self.beats.entry(id).or_insert_with(|| crate::draft::Beats::steady(pulse)).set(now, pulse);
        }
    }

    /// Whether a key "Telemetriewert" shows one of the warning lamps of the ship.
    fn shows_warning(key: &Key) -> bool {
        key.settings[streamdeck::SETTING_VALUE].as_str().and_then(catalog::entry).is_some_and(catalog::Entry::is_lamp)
    }

    /// The colour of the state of the warning lamp `id`, the one its tile in VerseKit has; `None` for any other value
    /// and without a reading.
    pub(super) fn warning_tone(state: Option<&State>, id: &str) -> Option<SignalTone> {
        catalog::entry(id).filter(|e| e.is_lamp())?;
        let word = streamdeck::telemetry_choice(state?, id)?;
        Some(lamp_tone(catalog::lamp_state_named(&word)))
    }

    fn lamp_look(&self, key: &Key, state: Option<&State>) -> LampLook {
        let id = key.settings[streamdeck::SETTING_VALUE].as_str().unwrap_or("warn_hit");
        let entry = catalog::entry(id);
        // The word of the lamp is the title of its tile in VerseKit.
        let name = self.key_name(key, entry.map_or_else(|| id.to_string(), |e| e.short_name_in(self.lang())));
        let choice = state.and_then(|s| streamdeck::telemetry_choice(s, id));
        let state_flag = state.and_then(|s| streamdeck::telemetry_on(s, id));
        // A warning lamp of the ship: its symbol, and the colour of its state as the tile of VerseKit has it.
        let symbol = entry.filter(|e| e.is_lamp()).map(|e| catalog::icon(e).to_string()).unwrap_or_default();
        let warning = Self::warning_tone(state, id);
        let state = match choice.as_deref() {
            Some(_) if warning.is_some() => warning.map(|tone| match tone {
                SignalTone::Green => LampState::Good,
                SignalTone::Yellow => LampState::Attention,
                SignalTone::Red => LampState::Warning,
                _ => LampState::Off,
            }),
            // A part that is there or not: a light that stands or does not.
            Some("tm_c_an") => Some(LampState::Good),
            Some("tm_c_aus") => Some(LampState::Off),
            Some(_) => None,
            None => state_flag.map(|on| if on { LampState::Good } else { LampState::Off }),
        };
        LampLook { name, state, symbol, moment: self.moment() }
    }

    /// Does the game say the part behind this switch is not fitted?
    pub(super) fn reports_missing(&self, key: &Key) -> bool {
        self.reported_state(key, self.values()) == Some(SwitchState::Missing)
    }

    /// What the telemetry says about a switch: on, off, on its way, or no such part. `None` without a reading.
    fn reported_state(&self, key: &Key, state: Option<&State>) -> Option<SwitchState> {
        let mut id = key.settings[SETTING_STATE].as_str()?;
        let state = state?;
        // The game keeps the advanced HUD apart for SCM and NAV: the switch follows the mode the ship is in.
        if id == "hud_scm" && streamdeck::telemetry_choice(state, "modus").as_deref() == Some("tm_c_nav") {
            id = "hud_nav";
        }
        let invert = key.settings[SETTING_INVERT].as_bool() == Some(true);
        let flip = |on: bool| if on != invert { SwitchState::On } else { SwitchState::Off };
        if let Some(choice) = streamdeck::telemetry_choice(state, id) {
            return Some(match choice.as_str() {
                // The action of the door lock locks, so locked is the switch on.
                "tm_c_an" | "tm_c_ausgefahren" | "tm_c_offen" | "tm_c_verriegelt" | "tm_c_ja" => flip(true),
                "tm_c_aus" | "tm_c_eingefahren" | "tm_c_zu" | "tm_c_entriegelt" | "tm_c_nein" => flip(false),
                "tm_c_faehrt_aus" | "tm_c_faehrt_ein" => SwitchState::Moving,
                "tm_c_nicht_da" => SwitchState::Missing,
                _ => return None,
            });
        }
        streamdeck::telemetry_on(state, id).map(flip)
    }

    fn switch_look(&self, context: &str, key: &Key, state: Option<&State>) -> SwitchLook {
        let words = SwitchWords {
            on: self.t("sd_z_an").to_lowercase(),
            off: self.t("sd_z_aus").to_lowercase(),
            moving: self.t("sd_z_unterwegs").to_lowercase(),
            refused: self.t("sd_z_abgelehnt").to_lowercase(),
            missing: self.t("sd_z_fehlt").to_lowercase(),
        };
        let look = self.look(key);
        let reported = self.reported_state(key, state);
        let mut shown = reported.unwrap_or(SwitchState::Unknown);
        // A press the game has not yet answered: the running frame, until the state changed or the time is up.
        if let Some((before, at)) = self.awaiting.get(context)
            && reported.is_some()
            && reported == Some(*before)
            && self.now().saturating_duration_since(*at) < AWAIT_LIMIT
        {
            shown = SwitchState::Moving;
        }
        if self.reply_hint.contains_key(context) {
            shown = SwitchState::Refused;
        }
        SwitchLook {
            name: self.key_name(key, look.label),
            state: shown,
            phase: self.run_phase(),
            words,
            moment: self.moment(),
        }
    }

    /// A game action of a switch was pressed: from now until the game reports another state it runs its frame.
    pub(super) fn note_press(&mut self, context: &str) {
        let Some(key) = self.keys.get(context) else { return };
        if !Self::has_new_face(key) {
            return;
        }
        let state = self.values();
        if let Some(before) = self.reported_state(key, state)
            && matches!(before, SwitchState::On | SwitchState::Off)
        {
            let now = self.now();
            self.awaiting.insert(context.to_string(), (before, now));
        }
    }

    pub(super) fn side_look(&self, key: &Key) -> SideLook {
        let look = self.look(key);
        let (dots, dot) = shown_dots(
            key.settings[SETTING_DOTS].as_u64().unwrap_or(0),
            key.settings[SETTING_DOT].as_u64().unwrap_or(0),
        );
        SideLook {
            name: self.key_name(key, look.label),
            sub: key.settings["unter"].as_str().unwrap_or("").to_string(),
            here: key.settings["aktiv"] == true,
            dots,
            dot,
        }
    }

    /// The keys whose face moves with the clock now.
    fn moving_keys(&self) -> Vec<String> {
        self.keys.keys().filter(|c| self.face_of(c).is_some_and(|f| f.moves()) || self.dial_moves(c)).cloned().collect()
    }

    /// Does the field of this dial change with the clock?
    fn dial_moves(&self, context: &str) -> bool {
        self.dial_picture(context).is_some_and(|picture| picture.moves())
    }

    /// Does any key move, or wait for the answer of the game? Then the loop wants to come every step.
    pub(super) fn moves(&self) -> bool {
        !self.awaiting.is_empty()
            || self.keys.iter().any(|(c, k)| {
                (Self::has_new_face(k) && self.face_of(c).is_some_and(|f| f.moves())) || self.dial_moves(c)
            })
    }

    /// Drops the switches whose answer came or whose time is up, and gives their contexts for a last picture.
    fn settle_awaiting(&mut self) -> Vec<String> {
        let now = self.now();
        let done: Vec<String> = self
            .awaiting
            .iter()
            .filter(|(context, (before, at))| {
                let current = self.keys.get(*context).and_then(|key| self.reported_state(key, self.values()));
                current != Some(*before) || now.saturating_duration_since(*at) >= AWAIT_LIMIT
            })
            .map(|(context, _)| context.clone())
            .collect();
        for context in &done {
            self.awaiting.remove(context);
        }
        done
    }

    /// The pictures of the keys that move, for the step the clock stands at; none while the step is the one drawn
    /// last, and at most [`MOTION_RATE`] in a second.
    pub(super) fn move_keys(&mut self) -> Vec<Value> {
        let now = self.now();
        let mut out: Vec<Value> = self.settle_awaiting().iter().flat_map(|c| self.draw(c)).collect();
        let step = (self.clock_ms() / RUN_STEP.as_millis()) as u64;
        if self.motion_step == Some(step) {
            return out;
        }
        self.motion_step = Some(step);
        while self.motion_sent.front().is_some_and(|at| now.saturating_duration_since(*at) >= Duration::from_secs(1)) {
            self.motion_sent.pop_front();
        }
        for context in self.moving_keys() {
            if self.motion_sent.len() >= MOTION_RATE {
                break;
            }
            let pictures = self.draw(&context);
            if !pictures.is_empty() {
                self.motion_sent.push_back(now);
            }
            out.extend(pictures);
        }
        out
    }

    /// The tabs of a dial of game actions (`reiter`: a list of `name`, `druck`, `links`, `rechts`, `symbol`,
    /// `farbe`); empty for any other key.
    pub(super) fn game_tabs(key: &Key) -> Vec<Value> {
        if key.action != Action::GameAction || key.controller != Controller::Encoder {
            return Vec::new();
        }
        key.settings[SETTING_TABS].as_array().cloned().unwrap_or_default()
    }

    /// The dial of game actions with tabs stands at tab `at`: its actions, name, symbol and colour are the ones of
    /// that tab from now on (in memory only: the file of the profile keeps the first tab, which is where a dial
    /// starts when its page comes back). Sends nothing to the game.
    fn select_game_tab(&mut self, context: &str, at: usize) -> Vec<Value> {
        let Some(key) = self.keys.get_mut(context) else { return Vec::new() };
        let tabs = Self::game_tabs(key);
        let Some(tab) = tabs.get(at.min(tabs.len().saturating_sub(1))) else { return Vec::new() };
        let tab = tab.clone();
        for (setting, field) in [
            ("aktion_links", "links"),
            ("aktion_rechts", "rechts"),
            ("aktion_druck", "druck"),
            ("name", "name"),
            ("symbol", "symbol"),
            ("farbe", "farbe"),
            (versekit_core::streamdeck::SETTING_SHOWN, "wert"),
        ] {
            match tab[field].as_str().filter(|v| !v.is_empty()) {
                Some(value) => key.settings[setting] = json!(value),
                None => {
                    if let Some(map) = key.settings.as_object_mut() {
                        map.remove(setting);
                    }
                }
            }
        }
        self.panel_tab.insert(context.to_string(), at);
        self.shown.remove(context);
        self.draw(context)
    }

    /// A tap in the middle of the touch strip of a dial of game actions with tabs: the next tab, round at the end.
    /// `None` for any other dial.
    pub(super) fn game_tab_tap(&mut self, context: &str) -> Option<Vec<Value>> {
        let count = Self::game_tabs(self.keys.get(context)?).len();
        if count < 2 {
            return None;
        }
        let now = self.panel_tab.get(context).copied().unwrap_or(0);
        Some(self.select_game_tab(context, (now + 1) % count))
    }
}

/// The dots of a page key for `count` pages with the page `at` shown: how many are drawn and which one is filled.
/// At most twelve are drawn, more pages share them in their order. `at` behind the last page, as on a selection page,
/// fills none.
fn shown_dots(count: u64, at: u64) -> (u8, u8) {
    let dots = count.min(12);
    let dot = if at < count { at * dots / count } else { u64::from(u8::MAX) };
    (dots as u8, dot as u8)
}

/// The phase of the boost: at rest while it puts out nothing and is not engaged.
fn boost_phase(state: &State) -> BoostPhase {
    let on = |id| streamdeck::telemetry_on(state, id) == Some(true);
    let at_rest = streamdeck::telemetry_number(state, "boost_leistung").unwrap_or(0.0) <= 0.01 && !on("boost_an");
    let stock = streamdeck::telemetry_number(state, "boost_vorrat").unwrap_or(1.0);
    match (on("boost_kritisch"), at_rest) {
        (true, _) => BoostPhase::Critical,
        (false, false) => BoostPhase::Firing,
        (false, true) if stock < 0.995 => BoostPhase::Charging,
        (false, true) => BoostPhase::Full,
    }
}

#[cfg(test)]
mod switch_tests {
    use super::*;
    use versekit_core::language::Lang;
    use versekit_core::telemetry::catalog::{self, Reading};

    fn state_of(readings: &[(&str, Reading)]) -> State {
        let limits = versekit_core::telemetry::warnings::Limits::default();
        let fields: serde_json::Map<String, Value> = readings
            .iter()
            .map(|(key, reading)| {
                let entry = catalog::entry(key).expect("key of the catalog");
                (key.to_string(), streamdeck::telemetry_field(entry, reading, Lang::De, &limits))
            })
            .collect();
        let state = json!({"version": streamdeck::PROTOCOL, "rev": 1, "sprache": "de",
                           streamdeck::FIELD_TELEMETRY: fields});
        State::parse(&state.to_string()).expect("state")
    }

    /// The door lock key is on while the doors are locked: its action locks.
    #[test]
    fn the_door_lock_switch_is_on_while_locked() {
        let plugin = Plugin::new("DECK", Vec::new());
        let key = Key {
            action: Action::GameAction,
            settings: json!({SETTING_STATE: "tuerschloss"}),
            device: "D".into(),
            controller: Controller::Keypad,
            page: Default::default(),
        };
        for (word, on) in [("tm_c_verriegelt", SwitchState::On), ("tm_c_entriegelt", SwitchState::Off)] {
            let state = state_of(&[("tuerschloss", Reading::Choice(word))]);
            assert!(plugin.reported_state(&key, Some(&state)) == Some(on), "{word}");
        }
    }

    /// Every warning lamp, in every state and in every face a key can have, is a lamp with the symbol and the title
    /// of its tile and the colour of the state the tile has; the old keys and the dial take the same colour.
    #[test]
    fn a_warning_lamp_looks_the_same_on_every_key() {
        let plugin = Plugin::new("DECK", Vec::new());
        let states = [
            (Some("tm_c_normal"), Some(LampState::Good)),
            (Some("tm_c_klein_blinkt"), Some(LampState::Attention)),
            (Some("tm_c_klein_an"), Some(LampState::Attention)),
            (Some("tm_c_gross_blinkt"), Some(LampState::Warning)),
            (Some("tm_c_gross_an"), Some(LampState::Warning)),
            (Some("tm_c_aus"), Some(LampState::Off)),
            (None, None),
        ];
        for id in catalog::LAMPS {
            let entry = catalog::entry(id).unwrap();
            for (word, expected) in states {
                let state = word.map(|word| state_of(&[(id, Reading::Choice(word))]));
                for face in ["lampe", "zahl", "balken", "ring"] {
                    let key = Key {
                        action: Action::Telemetry,
                        settings: json!({streamdeck::SETTING_VALUE: id, SETTING_FACE: face}),
                        device: "D".into(),
                        controller: Controller::Keypad,
                        page: Default::default(),
                    };
                    assert!(Plugin::shows_warning(&key), "{id}");
                    let look = plugin.lamp_look(&key, state.as_ref());
                    assert!(look.state == expected, "{id} {word:?}");
                    assert_eq!(look.symbol, catalog::icon(entry), "{id}");
                    assert_eq!(look.name, entry.title_in(plugin.lang()), "{id}");
                }
                if let (Some(word), Some(state)) = (word, state.as_ref()) {
                    let tile =
                        versekit_core::telemetry::look::gauge(entry, &Reading::Choice(word), &Default::default())
                            .map(|g| g.tone());
                    assert_eq!(Plugin::warning_tone(Some(state), id), tile, "{id} {word}");
                }
            }
        }
        let other = |id| Plugin::warning_tone(Some(&state_of(&[(id, Reading::Flag(true))])), id);
        assert!(other("licht").is_none(), "only the warning lamps");
    }

    /// The symbols of the warnings are drawn: each has its own, known to the keys.
    #[test]
    fn every_warning_lamp_has_a_symbol_the_keys_can_draw() {
        for id in catalog::LAMPS {
            let symbol = catalog::icon(catalog::entry(id).unwrap());
            assert!(!crate::render::icon_body(symbol).is_empty(), "{id}: {symbol}");
        }
    }

    /// The writing of a warning tile stays inside its frame: beside the frame only the ground of the tile shows.
    #[test]
    fn the_name_of_a_warning_lamp_stays_inside_the_frame() {
        let mut names: Vec<(bool, String)> = catalog::LAMPS
            .iter()
            .flat_map(|id| {
                let entry = catalog::entry(id).unwrap();
                [(false, entry.title_in(Lang::De)), (true, entry.title_in(Lang::En))]
            })
            .collect();
        names.extend([(false, "Antrieb".to_string()), (true, "Thruster".to_string()), (true, "Weapons".to_string())]);

        let mut outside = Vec::new();
        for (english, name) in names {
            for state in [Some(LampState::Good), None] {
                crate::draft::set_english(english);
                let look = LampLook { name: name.clone(), state, symbol: "flame".into(), moment: 0.0 };
                let png = crate::paint::value_key::lamp_png(&look, &Default::default());
                crate::draft::set_english(false);
                let picture = image::load_from_memory(&png).expect("picture").to_rgba8();
                let scale = f64::from(picture.width()) / 144.0;
                let at = |x: f64, y: f64| *picture.get_pixel((x * scale) as u32, (y * scale) as u32);
                let ground = at(13.0, 60.0);
                let crossed =
                    (90..=125).any(|y| [12.5, 14.0, 130.0, 131.5].iter().any(|&x| at(x, f64::from(y)) != ground));
                if crossed {
                    outside.push(format!("{name} ({})", if state.is_some() { "good" } else { "no value" }));
                }
            }
        }
        assert!(outside.is_empty(), "writing over the frame: {outside:?}");
    }

    /// A reading in words stays whole: only a number is split from its unit.
    #[test]
    fn a_reading_in_words_stands_whole() {
        let plugin = Plugin::new("DECK", Vec::new());
        let look = |id: &str, reading| {
            let key = Key {
                action: Action::Telemetry,
                settings: json!({streamdeck::SETTING_VALUE: id}),
                device: "D".into(),
                controller: Controller::Keypad,
                page: Default::default(),
            };
            let look = plugin.value_look(&key, Some(&state_of(&[(id, reading)])));
            (look.value.unwrap_or_default(), look.unit)
        };
        assert_eq!(look("fortbewegung", Reading::Choice("tm_c_zu_fuss")), ("Zu Fuß".to_string(), String::new()));
        let (value, unit) = look("tempo", Reading::Number(312.0));
        assert!(value == "312" && !unit.is_empty(), "{value} {unit}");
    }

    /// The ring of the quantum key runs empty with the time left inside it, down to nothing at the destination.
    #[test]
    fn the_ring_of_the_quantum_jump_shrinks_with_the_time_left() {
        let mut plugin = Plugin::new("DECK", Vec::new());
        plugin.missing = None;
        let key = Key {
            action: Action::Telemetry,
            settings: json!({}),
            device: "D".into(),
            controller: Controller::Keypad,
            page: Default::default(),
        };
        let mut lit = |left: f64| {
            plugin.state = Some(state_of(&[
                ("quantum_status", Reading::Choice("tm_c_q_reise")),
                ("quantum_ankunft", Reading::Number(left)),
            ]));
            plugin.record_series();
            let look = plugin.quantum_look(&key, plugin.state.as_ref());
            let png = crate::paint::value_key::quantum_png(&look, &Default::default());
            let picture = image::load_from_memory(&png).expect("picture").to_rgba8();
            let scale = f64::from(picture.width()) / 144.0;
            (0..40)
                .filter(|i| {
                    let angle = (f64::from(*i) + 0.5) / 40.0 * std::f64::consts::TAU;
                    let (x, y) = (72.0 + 37.0 * angle.sin(), 90.0 - 37.0 * angle.cos());
                    let p = picture.get_pixel((x * scale) as u32, (y * scale) as u32);
                    p[0].max(p[1]).max(p[2]) > 150
                })
                .count()
        };
        assert_eq!(lit(100.0), 40, "full at the start");
        let half = lit(50.0);
        assert!((18..=23).contains(&half), "half of the time left: {half} of 40");
        let near = lit(10.0);
        assert!((2..=7).contains(&near), "a tenth of the time left: {near} of 40");
        assert_eq!(lit(0.0), 0, "empty at the destination");
    }

    /// The output of the boost counts: it fires while it puts something out, also before it says it is engaged.
    #[test]
    fn the_boost_reads_its_output() {
        let phase = |output, engaged, stock, critical| {
            let state = state_of(&[
                ("boost_leistung", Reading::Number(output)),
                ("boost_an", Reading::Flag(engaged)),
                ("boost_vorrat", Reading::Number(stock)),
                ("boost_kritisch", Reading::Flag(critical)),
            ]);
            boost_phase(&state)
        };
        assert!(phase(0.0, false, 1.0, false) == BoostPhase::Full);
        assert!(phase(0.0, false, 0.5, false) == BoostPhase::Charging);
        assert!(phase(0.4, false, 0.9, false) == BoostPhase::Firing);
        assert!(phase(0.0, true, 0.9, false) == BoostPhase::Firing);
        assert!(phase(0.4, true, 0.9, true) == BoostPhase::Critical);
    }
}
