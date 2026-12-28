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

//! The fields of the dials of the new deck: what the telemetry puts into the drawings of the design page
//! ([`crate::draft::dials`]). A value the game does not send stands as a dash, never as a zero; a dial that only
//! shows never sends an action to the game.

use versekit_core::streamdeck_panel::{Kind, Travel};
use versekit_core::telemetry::catalog::PLACE_SEPARATOR;

use super::*;
use crate::draft::dials::{
    self, Adjust, ContractIn, DASH, Dial, Game, InstrIn, PerformanceIn, PilotIn, PlaceIn, ShipIn, Tone, TravelIn,
    VerseIn, VitalsIn,
};
use crate::draft::{Ctx, QuantumPhase};

/// How long a place counts as just entered.
const ENTERED: Duration = Duration::from_secs(5);
/// How long the arrival at a quantum destination is shown.
const ARRIVED: Duration = Duration::from_secs(4);
/// How long a banner stands over the contract field.
const BANNER: Duration = Duration::from_secs(6);

/// The banner on show over the contract field and until when; a finished contract shows what the account gained.
pub struct ContractBanner {
    kind: BannerKind,
    /// The second line: the objective, or how many goals are done; a finished contract takes its line from the
    /// balance.
    second: String,
    until: Instant,
    /// The balance when the banner began, for the reward of a finished contract.
    balance: Option<f64>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BannerKind {
    NewGoal,
    GoalDone,
    ContractDone,
}

/// The press actions of the dials that choose from a list of targets or weapons; every other dial that adjusts
/// turns a value.
const CHOOSING: [&str; 6] = [
    "v_target_cycle_hostile_reset",
    "v_target_cycle_in_view_reset",
    "v_target_lock_selected",
    "turret_recenter",
    "reload",
    "v_salvage_cycle_modifiers_structural",
];

/// What the field of one dial shows.
pub enum DialFace {
    Pilot(PilotIn, usize),
    Place(PlaceIn),
    Travel(TravelIn),
    Contract(ContractIn),
    Instruments(InstrIn),
    Ship(ShipIn),
    Performance(PerformanceIn),
    Verse(VerseIn),
    Vitals(VitalsIn),
    Adjust(Adjust),
}

/// A field of a dial: what it shows, and its tabs.
pub struct DialPicture {
    pub face: DialFace,
    pub tabs: Vec<String>,
    pub tab: usize,
}

impl DialPicture {
    /// The drawing of the field in the colours of the deck at the moment `t` (100 ms a step).
    pub fn svg(&self, ctx: &Ctx) -> String {
        let adjusts = matches!(self.face, DialFace::Adjust(_));
        let dial = Dial { ctx, tabs: &self.tabs, tab: self.tab, adjusts };
        match &self.face {
            DialFace::Pilot(p, view) => dials::pilot(&dial, p, *view),
            DialFace::Place(p) => dials::place(&dial, p),
            DialFace::Travel(q) => dials::travel(&dial, q),
            DialFace::Contract(c) => dials::contract(&dial, c),
            DialFace::Instruments(i) => dials::instruments(&dial, i),
            DialFace::Ship(s) => dials::ship(&dial, s),
            DialFace::Performance(p) => dials::performance(&dial, p),
            DialFace::Verse(v) => dials::verse(&dial, v),
            DialFace::Vitals(v) => dials::vitals(&dial, v),
            DialFace::Adjust(a) => dials::adjust(&dial, a),
        }
    }

    /// Does the picture change with the clock?
    pub fn moves(&self) -> bool {
        match &self.face {
            DialFace::Pilot(p, _) => p.crime.is_some_and(|c| c > 0) || (self.tab == 1 && p.armistice == Some(false)),
            DialFace::Place(p) => p.entered,
            DialFace::Travel(q) => !matches!(q.phase, QuantumPhase::Off | QuantumPhase::Charged),
            DialFace::Contract(c) => self.tab == 1 || c.banner.is_some(),
            DialFace::Instruments(_) => self.tab == 3,
            DialFace::Ship(s) => {
                s.charging
                    || s.shield == Some(0.0)
                    || s.sides.iter().any(|w| *w < 25.0)
                    || (self.tab == 2 && [s.hydrogen, s.quantum].iter().flatten().any(|w| *w < 20.0))
            }
            DialFace::Vitals(v) => v.alert,
            DialFace::Performance(_) | DialFace::Verse(_) | DialFace::Adjust(_) => false,
        }
    }
}

/// Is this the name of a seat a player reads, not an identifier of the game?
fn readable_seat(text: &str) -> bool {
    !text.contains('_') && text.chars().filter(char::is_ascii_digit).count() < 4
}

/// The number and the unit of a reading (`12,4 km` → `12,4`, `km`).
fn split_unit(text: &str) -> (String, String) {
    match text.rsplit_once(' ') {
        Some((number, unit)) if !unit.chars().any(|c| c.is_ascii_digit()) => (number.to_string(), unit.to_string()),
        _ => (text.to_string(), String::new()),
    }
}

/// The number a reading starts with (`71 %` → 71, `1,5 g` → 1.5).
fn first_number(text: &str) -> Option<f64> {
    let start = text.find(|c: char| c.is_ascii_digit())?;
    let run: String = text[start..].chars().take_while(|c| c.is_ascii_digit() || *c == ',' || *c == '.').collect();
    run.replace(',', ".").parse().ok()
}

/// A trace in the units of the page: the readings spread over the height of the trace field.
fn trace_units(series: &std::collections::VecDeque<f32>) -> Vec<f64> {
    let values: Vec<f64> = series.iter().map(|v| f64::from(*v)).collect();
    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = (high - low).max(1.0);
    values.iter().map(|v| (v - low) / span * 28.0).collect()
}

impl Plugin {
    /// The colours of the deck and the moment, for a drawing of the design page.
    pub(super) fn draft_ctx(&self, colours: &crate::paint::KeyColours) -> Ctx {
        Ctx { g: colours.resolve("gruen").to_hex(), t: self.moment() }
    }

    /// The field of a dial: the info fields of the design page for a dial that shows, the field that adjusts or
    /// chooses for a dial of game actions with tabs; `None` for any other dial.
    pub(super) fn dial_picture(&self, context: &str) -> Option<DialPicture> {
        let key = self.keys.get(context)?;
        if key.controller != Controller::Encoder {
            return None;
        }
        if let Some((kind, tab)) = self.panel_of(context) {
            let view = self.panel_view.get(&(context.to_string(), tab)).copied().unwrap_or(0);
            let lang = self.lang();
            let tabs = kind.tabs().iter().map(|t| language::t_in(lang, t.label)).collect();
            let face = self.panel_face(context, kind, tab, view);
            return Some(DialPicture { face, tabs, tab });
        }
        if key.action != Action::GameAction {
            return None;
        }
        let tabs = Self::game_tabs(key);
        if tabs.is_empty() {
            return None;
        }
        let names: Vec<String> = tabs.iter().map(|t| t["name"].as_str().unwrap_or("").to_string()).collect();
        let at = self.panel_tab.get(context).copied().unwrap_or(0).min(names.len() - 1);
        let press = tabs[at]["druck"].as_str().unwrap_or("");
        let face = if let Some((word, _)) = self.reply_hint.get(context) {
            Adjust::Value { value: language::t_in(self.lang(), word), share: None }
        } else if press == "reload" {
            // The weapons carried on foot, from the log: the one in the hand first, as many as there are.
            let state = self.values();
            let names = state.map(streamdeck::weapons_of).unwrap_or_default();
            match names.first() {
                Some(name) => Adjust::Choice { name: name.clone(), position: Some((0, names.len())) },
                None => Adjust::Choice { name: DASH.to_string(), position: None },
            }
        } else if CHOOSING.contains(&press) {
            let look = self.look_of(context)?;
            let value = self.dial_look(context, &look).value;
            Adjust::Choice { name: value.unwrap_or_else(|| DASH.to_string()), position: None }
        } else {
            let look = self.look_of(context)?;
            let shown = self.dial_look(context, &look);
            // A switch of the telemetry says on or off in words.
            let value = shown.value.or_else(|| shown.on.map(|on| self.t(if on { "sd_z_an" } else { "sd_z_aus" })));
            let share =
                value.as_deref().and_then(first_number).filter(|_| value.as_deref().is_some_and(|v| v.contains('%')));
            Adjust::Value { value: value.unwrap_or_else(|| DASH.to_string()), share: share.map(|s| s / 100.0) }
        };
        Some(DialPicture { face: DialFace::Adjust(face), tabs: names, tab: at })
    }

    /// What the field of the dial `kind` shows at its tab and view.
    fn panel_face(&self, context: &str, kind: Kind, tab: usize, view: usize) -> DialFace {
        let state = self.values();
        let ids = kind.tabs()[tab.min(kind.tabs().len() - 1)].id;
        match kind {
            Kind::Pilot => DialFace::Pilot(self.pilot_in(state), view),
            Kind::Navigation if tab == 0 => DialFace::Place(self.place_in(state, view)),
            Kind::Navigation => DialFace::Travel(self.travel_in(context, state, view)),
            Kind::Contract => DialFace::Contract(self.contract_in(context, state)),
            Kind::Instruments => DialFace::Instruments(self.instruments_in(state)),
            Kind::Ship => DialFace::Ship(Self::ship_in(state)),
            Kind::Performance => DialFace::Performance(self.performance_in(state)),
            Kind::Verse => DialFace::Verse(self.verse_in(state, ids)),
            Kind::Vitals => DialFace::Vitals(self.vitals_in(state)),
        }
    }

    fn text_of(state: Option<&State>, key: &str) -> Option<String> {
        streamdeck::telemetry_of(state?, key).map(|(text, _)| text).filter(|t| !t.trim().is_empty())
    }

    fn number_of(state: Option<&State>, key: &str) -> Option<f64> {
        streamdeck::telemetry_number(state?, key)
    }

    /// A reading in per cent: its share where it has one, else the number its text starts with.
    fn percent_of(state: Option<&State>, key: &str) -> Option<f64> {
        let (text, share) = streamdeck::telemetry_of(state?, key)?;
        share.map(|s| s * 100.0).or_else(|| first_number(&text))
    }

    fn pilot_in(&self, state: Option<&State>) -> PilotIn {
        let dash = || DASH.to_string();
        // On foot there is no seat; seated, the role stands large (pilot, gunner) and the seat and the working mode
        // below it.
        let on_foot =
            state.and_then(|s| streamdeck::telemetry_choice(s, "fortbewegung")).as_deref() == Some("tm_c_zu_fuss");
        // Never the identifier of the game: a seat is named by its role, by a readable name or just "seat".
        let role = Self::text_of(state, "rolle");
        let raw = Self::text_of(state, "sitz");
        let pilot = state.and_then(|s| streamdeck::telemetry_choice(s, "rolle")).as_deref() == Some("tm_c_pilot");
        let seat = if pilot {
            self.t("sd_z_pilotensitz")
        } else if let Some(name) = role.or_else(|| raw.clone().filter(|t| readable_seat(t))) {
            name
        } else if raw.is_some() {
            self.t("sd_z_sitz")
        } else {
            dash()
        };
        let line: Vec<String> = Self::text_of(state, "arbeitsmodus").into_iter().filter(|t| *t != seat).collect();
        PilotIn {
            name: Self::text_of(state, "spielername").unwrap_or_else(dash),
            crime: Self::number_of(state, "straftat").map(|n| (n.round() as i64).clamp(0, 5) as u8),
            territory: Self::text_of(state, "hoheitsgebiet").unwrap_or_else(dash),
            armistice: state.and_then(|s| streamdeck::telemetry_on(s, "schutzzone")),
            seat,
            seat_line: line.join(" · "),
            on_foot,
        }
    }

    /// The names of the place, from the star system to the place itself.
    fn place_parts(state: Option<&State>) -> Vec<String> {
        state
            .and_then(|s| streamdeck::telemetry_whole(s, "ort"))
            .filter(|t| !t.trim().is_empty())
            .map(|t| t.split(PLACE_SEPARATOR).map(str::trim).filter(|p| !p.is_empty()).map(String::from).collect())
            .unwrap_or_default()
    }

    fn place_in(&self, state: Option<&State>, view: usize) -> PlaceIn {
        let parts = Self::place_parts(state);
        let dash = || DASH.to_string();
        let (system, place) = (parts.first().cloned(), parts.last().cloned());
        let parent = (parts.len() > 1).then(|| parts[parts.len() - 2].clone());
        let (name, line) = match view {
            0 => (place.clone(), parent.unwrap_or_default()),
            1 if parts.len() > 2 => (Some(parts[parts.len() / 2].clone()), system.clone().unwrap_or_default()),
            1 => (parent.or(system.clone()), String::new()),
            _ => (system.clone(), "Sternsystem".to_string()),
        };
        PlaceIn {
            name: name.unwrap_or_else(dash),
            line,
            zoom: view.min(2),
            armistice: state.and_then(|s| streamdeck::telemetry_on(s, "schutzzone")),
            entered: self
                .place_seen
                .as_ref()
                .is_some_and(|(_, at)| self.now().saturating_duration_since(*at) < ENTERED),
        }
    }

    fn travel_in(&self, context: &str, state: Option<&State>, view: usize) -> TravelIn {
        let key = self.keys.get(context);
        let look = key.map(|k| self.quantum_look(k, state));
        let (phase, progress) = look.as_ref().map_or((QuantumPhase::Off, 0.0), |l| (l.phase, f64::from(l.progress)));
        let destination = Self::text_of(state, "quantum_ziel").unwrap_or_else(|| DASH.to_string());
        let mut travel: Travel = self.panel_travel.get(context).cloned().unwrap_or_default();
        let way = travel.follow(
            Self::text_of(state, "quantum_ziel").as_deref(),
            state.and_then(|s| streamdeck::telemetry_number(s, "quantum_strecke")),
        );
        let share = |id: &str| Self::number_of(state, id).map(|v| v.clamp(0.0, 1.0));
        let distance = Self::text_of(state, "quantum_strecke");
        let speed = Self::text_of(state, "tempo");
        TravelIn {
            phase,
            v: progress,
            destination,
            left: Self::number_of(state, "quantum_ankunft"),
            way: way.map(f64::from),
            zoom_lines: [
                distance.as_ref().map_or_else(String::new, |d| format!("noch {d}")),
                speed.map_or_else(String::new, |s| format!("Tempo {s}")),
                String::new(),
            ],
            zoom: view.min(2),
            eta: Self::text_of(state, "quantum_ankunft").unwrap_or_else(|| DASH.to_string()),
            charge: share("quantum_aufladen").unwrap_or(0.0),
            align: share("quantum_kalibrierung").unwrap_or(0.0),
            cool: None,
        }
    }

    fn contract_in(&self, context: &str, state: Option<&State>) -> ContractIn {
        let progress = Self::text_of(state, "auftrag_fortschritt");
        let goals = progress.as_deref().and_then(|p| {
            let (done, total) = p.split_once('/')?;
            let (done, total): (u32, u32) = (done.trim().parse().ok()?, total.trim().parse().ok()?);
            (total > 0).then_some((done.min(total), total))
        });
        let seconds = Self::number_of(state, "auftrag_restzeit");
        let objective = Self::text_of(state, "auftrag_ziel").unwrap_or_else(|| DASH.to_string());
        ContractIn {
            title: Self::text_of(state, "auftrag"),
            giver: Self::text_of(state, "auftrag_geber"),
            reward: state.and_then(|s| streamdeck::contract_reward_text(s, self.lang())),
            goals,
            left: Self::text_of(state, "auftrag_restzeit").unwrap_or_else(|| DASH.to_string()),
            urgent: seconds.is_some_and(|s| s < 120.0),
            since: self.typing.get(context).filter(|(seen, _)| *seen == objective).map_or(self.moment(), |(_, at)| *at),
            objective,
            banner: self.banner_now(state),
        }
    }

    /// The banner over the contract field while there is one: the lines in the language, the reward of a finished
    /// contract as far as the account has gained since.
    fn banner_now(&self, state: Option<&State>) -> Option<dials::Banner> {
        let banner = self.contract_banner.as_ref().filter(|b| self.now() < b.until)?;
        let (first, second, attention) = match banner.kind {
            BannerKind::NewGoal => (self.t("sd_z_neues_ziel"), banner.second.clone(), true),
            BannerKind::GoalDone => (self.t("sd_z_ziel_erledigt"), banner.second.clone(), false),
            BannerKind::ContractDone => {
                let gained = Self::number_of(state, "konto")
                    .zip(banner.balance)
                    .map(|(now, before)| now - before)
                    .filter(|gain| *gain >= 1.0);
                let second = gained.map_or_else(String::new, |gain| {
                    let digits = (gain.round() as i64).to_string();
                    let mut grouped = String::new();
                    for (i, c) in digits.chars().enumerate() {
                        if i > 0 && (digits.len() - i).is_multiple_of(3) {
                            grouped.push(if self.lang() == versekit_core::language::Lang::En { ',' } else { '.' });
                        }
                        grouped.push(c);
                    }
                    format!("+{grouped} aUEC")
                });
                (self.t("sd_z_auftrag_fertig"), second, false)
            }
        };
        Some(dials::Banner { first, second, attention })
    }

    fn instruments_in(&self, state: Option<&State>) -> InstrIn {
        let dash = || DASH.to_string();
        let altitude = Self::text_of(state, "hoehe").or_else(|| Self::text_of(state, "radarhoehe"));
        let (altitude, altitude_unit) = altitude.map_or_else(|| (dash(), String::new()), |a| split_unit(&a));
        let climb = Self::number_of(state, "steigrate");
        let density_text = Self::text_of(state, "dichte");
        let density = density_text.as_deref().and_then(first_number);
        let g = Self::number_of(state, "g_kraft");
        let english = self.lang() == versekit_core::language::Lang::En;
        let g_text = g.map_or_else(dash, |g| {
            let text = format!("{g:.1}");
            if english { text } else { text.replace('.', ",") }
        });
        InstrIn {
            heading: Self::number_of(state, "kurs"),
            speed: Self::text_of(state, "tempo").map_or_else(dash, |t| split_unit(&t).0),
            speed_note: "m/s".to_string(),
            speed_trace: self.series.get("tempo").map(trace_units).unwrap_or_default(),
            altitude,
            altitude_unit,
            climb,
            climb_text: climb.map_or_else(dash, |c| format!("{c:+.0}")),
            density: density_text.as_deref().map_or_else(dash, |t| split_unit(t).0),
            density_share: density.map_or(0.0, |d| (d / 1.3).clamp(0.0, 1.0)),
            density_word: density.map_or_else(String::new, |d| {
                if d >= 0.5 {
                    "dicht".to_string()
                } else if d > 0.0 {
                    "dünn".to_string()
                } else {
                    "Vakuum".to_string()
                }
            }),
            g,
            g_text,
            g_most: Self::text_of(state, "g_hoechst").map_or_else(String::new, |t| split_unit(&t).0),
        }
    }

    fn ship_in(state: Option<&State>) -> ShipIn {
        let shield = Self::percent_of(state, "schilde");
        ShipIn {
            // The name the ship was given stands large, the model where it has none.
            name: Self::text_of(state, "schiff_kennung")
                .filter(|n| !n.trim().is_empty())
                .or_else(|| Self::text_of(state, "schiff_klasse")),
            shield,
            // The sectors round the number run front, right, back, left; the game sends front, back, left, right.
            // A ship with no sides sent shows its whole shield on each.
            sides: {
                let side = |key: &str| Self::percent_of(state, key).or(shield).unwrap_or(0.0);
                [side("schild_vorn"), side("schild_rechts"), side("schild_hinten"), side("schild_links")]
            },
            hull: Self::percent_of(state, "zustand"),
            hydrogen: Self::percent_of(state, "wasserstoff"),
            quantum: Self::percent_of(state, "quantum"),
            charging: false,
            countermeasures: Self::text_of(state, "taeuschkoerper").unwrap_or_else(|| DASH.to_string()),
            jammers: Self::text_of(state, "stoerer").unwrap_or_else(|| DASH.to_string()),
            group: "Alle".to_string(),
            // A text key of the game is no name.
            maker: Self::text_of(state, "hersteller").filter(|m| !m.starts_with('@')),
            weapons: state.map(streamdeck::ship_weapons_of).unwrap_or_default(),
        }
    }

    fn performance_in(&self, state: Option<&State>) -> PerformanceIn {
        let dash = || DASH.to_string();
        let running = state.and_then(|s| s.get("status")).and_then(|s| s["spiel_laeuft"].as_bool());
        let fps = Self::number_of(state, "fps");
        let ping = Self::text_of(state, "ping").map_or_else(dash, |t| split_unit(&t).0);
        let server = Self::text_of(state, "server_fps").map_or_else(dash, |t| split_unit(&t).0);
        let row = |name: &str, key: &str| {
            let text = Self::text_of(state, key);
            let ms = text.as_deref().and_then(first_number);
            (
                name.to_string(),
                text.map_or_else(dash, |t| split_unit(&t).0),
                ms.map_or(0.0, |ms| (ms / 33.3 * 100.0).min(100.0)),
            )
        };
        PerformanceIn {
            game: if running == Some(false) { Game::Off } else { Game::Running },
            fps,
            series: self.series.get("fps").map(|s| s.iter().map(|v| f64::from(*v)).collect()).unwrap_or_default(),
            load: vec![row("Haupt", "hauptthread"), row("Render", "renderthread"), row("Grafik", "grafikzeit")],
            status_line: format!("Server {server} FPS · {ping} ms"),
            ping,
            server,
            note: (fps.is_none() && Self::text_of(state, "ping").is_none())
                .then(|| language::t_in(self.lang(), "sd_rg_ohne_debug")),
        }
    }

    /// „heute +1,2 M“: what came in or went out today; empty while VerseKit has no figure.
    fn today_line(&self) -> String {
        let Some((text, _)) = self.number_text("umsatz_heute") else { return String::new() };
        let text = text.replacen('-', "−", 1);
        let spaced = match text.chars().last() {
            Some(c @ ('k' | 'M' | 'B')) => format!("{} {c}", &text[..text.len() - 1]),
            _ => text,
        };
        language::t_in(self.lang(), "sd_z_heute").replace("{0}", &spaced)
    }

    pub(super) fn verse_in(&self, state: Option<&State>, tab: &str) -> VerseIn {
        let dash = || DASH.to_string();
        let lang = self.lang();
        match tab {
            "konto" => VerseIn {
                value: Self::text_of(state, "konto").unwrap_or_else(dash),
                line: self.today_line(),
                tone: Tone::White,
            },
            "exec" => match state.and_then(|s| s.get("contested")).filter(|c| c["sekunden"].is_u64()) {
                Some(cycle) => VerseIn {
                    value: streamdeck::clock(cycle["sekunden"].as_u64().unwrap_or_default()),
                    line: streamdeck::hangar_phase(cycle)
                        .map_or_else(dash, |phase| language::t_in(lang, streamdeck::phase_until(phase))),
                    tone: Tone::Orange,
                },
                None => VerseIn { value: dash(), line: language::t_in(lang, "sd_rg_kein_exec"), tone: Tone::Orange },
            },
            "raffinerie" => match state
                .and_then(|s| s.get("raffinerie"))
                .filter(|r| r["anzahl"].as_u64().is_some_and(|n| n > 0))
            {
                Some(refinery) => {
                    let (count, done) =
                        (refinery["anzahl"].as_u64().unwrap_or(0), refinery["fertig"].as_u64().unwrap_or(0));
                    VerseIn {
                        value: refinery["naechste"].as_u64().map_or_else(dash, streamdeck::clock),
                        line: language::tf_in(
                            lang,
                            "sd_rg_fertig",
                            &[("0", done.to_string().into()), ("1", count.to_string().into())],
                        ),
                        tone: Tone::White,
                    }
                }
                None => {
                    VerseIn { value: dash(), line: language::t_in(lang, "sd_rg_keine_raffinerie"), tone: Tone::White }
                }
            },
            _ => {
                let status = state.and_then(|s| s.get("status"));
                let runs = status.and_then(|s| s["spiel_laeuft"].as_bool());
                let log = status.and_then(|s| s["log_ok"].as_bool());
                match (runs, log) {
                    (Some(true), Some(true)) => {
                        VerseIn { value: "Alles bereit".into(), line: "Spiel erkannt".into(), tone: Tone::Main }
                    }
                    (Some(false), _) => {
                        VerseIn { value: "Nicht bereit".into(), line: "Spiel läuft nicht".into(), tone: Tone::Orange }
                    }
                    (_, Some(false)) => {
                        VerseIn { value: "Nicht bereit".into(), line: "Log fehlt".into(), tone: Tone::Orange }
                    }
                    _ => VerseIn { value: dash(), line: String::new(), tone: Tone::White },
                }
            }
        }
    }

    fn vitals_in(&self, state: Option<&State>) -> VitalsIn {
        let dash = || DASH.to_string();
        let text = |key: &str| Self::text_of(state, key).unwrap_or_else(dash);
        VitalsIn {
            oxygen: Self::percent_of(state, "sauerstoff"),
            hunger: Self::percent_of(state, "hunger"),
            thirst: Self::percent_of(state, "durst"),
            health: text("gesundheit"),
            pulse: text("puls"),
            body_temperature: text("koerpertemperatur"),
            outside_temperature: text("aussentemperatur"),
            radiation: text("strahlung"),
            air: Self::text_of(state, "atemluft").unwrap_or_default(),
            alert: state.and_then(versekit_core::streamdeck_panel::vitals_critical_tab).is_some(),
        }
    }

    /// Remembers what the clock-driven fields need from each new state: when a place was entered, when the
    /// objective changed (for its typing), the quantum jump that is under way and the arrival at its end.
    pub(super) fn note_dials(&mut self) {
        let Some(state) = (if self.missing.is_none() { &self.state } else { &self.own_state }).as_ref() else { return };
        let now = self.now();
        let place = Self::place_parts(Some(state)).last().cloned();
        if let Some(place) = place {
            match &self.place_seen {
                Some((seen, _)) if *seen == place => {}
                Some(_) => self.place_seen = Some((place, now)),
                None => self.place_seen = Some((place, now - ENTERED)),
            }
        }
        let travelling = streamdeck::telemetry_choice(state, "quantum_status").as_deref() == Some("tm_c_q_reise");
        let left = streamdeck::telemetry_number(state, "quantum_ankunft");
        if !travelling && self.quantum_left.is_some_and(|left| left <= 30.0) {
            self.quantum_arrived = Some(now);
        }
        self.quantum_left = if travelling { left } else { None };
        let moment = self.moment();
        let objective = Self::text_of(Some(state), "auftrag_ziel").unwrap_or_default();
        let contexts: Vec<String> = self
            .keys
            .iter()
            .filter(|(_, k)| k.action == Action::ContractCard && k.controller == Controller::Encoder)
            .map(|(c, _)| c.clone())
            .collect();
        for context in contexts {
            match self.typing.get(&context) {
                Some((seen, _)) if *seen == objective => {}
                _ => {
                    self.typing.insert(context, (objective.clone(), moment));
                }
            }
        }
        self.note_contract(now);
    }

    /// Compares the contract with the one seen before: a new objective, a goal done or a finished contract shows a
    /// banner for a few seconds. A contract that was there and is gone counts as finished.
    fn note_contract(&mut self, now: Instant) {
        let state = self.values();
        let title = Self::text_of(state, "auftrag");
        let objective = Self::text_of(state, "auftrag_ziel").unwrap_or_default();
        let done = Self::text_of(state, "auftrag_fortschritt").and_then(|p| {
            p.split_once('/').and_then(|(d, t)| Some((d.trim().parse::<u32>().ok()?, t.trim().to_string())))
        });
        let balance = Self::number_of(state, "konto");
        let seen = self.contract_seen.clone();
        let mut banner = None;
        match (&seen, &title) {
            (Some(_), None) => {
                banner = Some(ContractBanner {
                    kind: BannerKind::ContractDone,
                    second: String::new(),
                    until: now + BANNER,
                    balance: self.balance_seen,
                });
            }
            (Some((old, old_goal, old_done)), Some(now_title)) if old == now_title => {
                if let Some((d, total)) = &done
                    && d > old_done
                {
                    banner = Some(ContractBanner {
                        kind: BannerKind::GoalDone,
                        second: format!("{d} {} {total}", self.t("sd_z_von")),
                        until: now + BANNER,
                        balance: None,
                    });
                } else if !objective.is_empty() && objective != *old_goal {
                    banner = Some(ContractBanner {
                        kind: BannerKind::NewGoal,
                        second: objective.clone(),
                        until: now + BANNER,
                        balance: None,
                    });
                }
            }
            _ => {}
        }
        if banner.is_some() {
            self.contract_banner = banner;
        }
        self.contract_seen = title.map(|t| (t, objective, done.map_or(0, |(d, _)| d)));
        self.balance_seen = balance;
    }

    /// Did the quantum jump end a moment ago?
    pub(super) fn quantum_arrived_now(&self) -> bool {
        self.quantum_arrived.is_some_and(|at| self.now().saturating_duration_since(at) < ARRIVED)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use versekit_core::telemetry::catalog::{self, Reading};

    /// The state VerseKit sends with only these readings of the telemetry; everything else is missing.
    fn state_of(readings: &[(&str, Reading)]) -> Option<State> {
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
        State::parse(&state.to_string())
    }

    #[test]
    fn the_seat_tab_names_the_role_and_says_no_seat_on_foot() {
        let plugin = Plugin::new("DECK", Vec::new());
        let seated = state_of(&[
            ("fortbewegung", Reading::Choice("tm_c_sitzend")),
            ("rolle", Reading::Choice("tm_c_pilot")),
            ("sitz", Reading::Text("SEAT_1".into())),
        ]);
        let pilot = plugin.pilot_in(seated.as_ref());
        assert!(!pilot.on_foot);
        assert_eq!(pilot.seat, "Pilotensitz");
        assert_eq!(pilot.seat_line, "", "the identifier of the seat is never written");
        let unnamed = state_of(&[
            ("fortbewegung", Reading::Choice("tm_c_sitzend")),
            ("sitz", Reading::Text("AEGS_Seat_SCItem_123456".into())),
        ]);
        assert_eq!(plugin.pilot_in(unnamed.as_ref()).seat, "Sitz");
        let walking = state_of(&[("fortbewegung", Reading::Choice("tm_c_zu_fuss"))]);
        assert!(plugin.pilot_in(walking.as_ref()).on_foot, "on foot has no seat");
        // Without the reading nothing is claimed: the seat is a dash.
        let nothing = state_of(&[]);
        let pilot = plugin.pilot_in(nothing.as_ref());
        assert!(!pilot.on_foot);
        assert_eq!(pilot.seat, DASH);
    }

    #[test]
    fn the_contract_field_names_the_reward_of_the_state() {
        use versekit_core::contract_rewards::Reward;
        let plugin = Plugin::new("DECK", Vec::new());
        for (reward, wanted) in [
            (Some(Reward { amount: 12_000, approx: false }), Some("12.000 aUEC")),
            (Some(Reward { amount: 12_000, approx: true }), Some("ca. 12.000 aUEC")),
            (None, None),
        ] {
            let value = json!({"version": streamdeck::PROTOCOL, "rev": 1, "sprache": "de",
                               streamdeck::FIELD_CONTRACT_REWARD: streamdeck::contract_reward_value(reward)});
            let state = State::parse(&value.to_string()).expect("state");
            assert_eq!(plugin.contract_in("c", Some(&state)).reward.as_deref(), wanted);
        }
    }

    #[test]
    fn the_ship_field_shows_the_given_name_else_the_model() {
        let named = state_of(&[
            ("schiff_kennung", Reading::Text("Roter Blitz".into())),
            ("schiff_klasse", Reading::Text("Gladius".into())),
        ]);
        assert_eq!(Plugin::ship_in(named.as_ref()).name.as_deref(), Some("Roter Blitz"));
        let unnamed = state_of(&[
            ("schiff_kennung", Reading::Text(String::new())),
            ("schiff_klasse", Reading::Text("Gladius".into())),
        ]);
        assert_eq!(Plugin::ship_in(unnamed.as_ref()).name.as_deref(), Some("Gladius"));
    }

    #[test]
    fn the_ship_field_names_the_maker_and_the_weapons_fitted() {
        let mut state = state_of(&[
            ("schiff_klasse", Reading::Text("Gladius".into())),
            ("hersteller", Reading::Text("Aegis Dynamics".into())),
        ])
        .expect("state");
        let fitted = ["CF-337 Panther".to_string(), "CF-337 Panther".to_string(), "Tarantula".to_string()];
        state.fields.insert(streamdeck::FIELD_SHIP_WEAPONS.into(), streamdeck::weapons_value(&fitted));
        let ship = Plugin::ship_in(Some(&state));
        assert_eq!(ship.maker.as_deref(), Some("Aegis Dynamics"));
        assert_eq!(ship.weapons.len(), 3);
        // A text key of the game is no name of a maker.
        let raw = state_of(&[("hersteller", Reading::Text("@manufacturer_NameAEGS".into()))]);
        assert_eq!(Plugin::ship_in(raw.as_ref()).maker, None);
    }

    /// A contract with a goal done, a new objective or its end puts a banner over the field; the reward is what the
    /// account gained since.
    #[test]
    fn a_goal_done_a_new_objective_and_a_finished_contract_show_a_banner() {
        let contract = |goal: &str, progress: &str, balance: u64| {
            state_of(&[
                ("auftrag", Reading::Text("Kopfgeld mittel".into())),
                ("auftrag_ziel", Reading::Text(goal.into())),
                ("auftrag_fortschritt", Reading::Text(progress.into())),
                ("konto", Reading::Whole(balance as i64)),
            ])
        };
        let mut plugin = Plugin::new("DECK", Vec::new());
        let banner = |plugin: &Plugin| plugin.contract_in("DIAL", plugin.state.as_ref()).banner;
        plugin.state = contract("Finde das Bergungsteam", "1/4", 1_000);
        plugin.note_dials();
        assert_eq!(banner(&plugin), None, "the first sight of a contract is no banner");
        plugin.state = contract("Finde das Bergungsteam", "2/4", 1_000);
        plugin.note_dials();
        let done = banner(&plugin).expect("goal done");
        assert_eq!((done.first.as_str(), done.second.as_str(), done.attention), ("Ziel erledigt", "2 von 4", false));
        plugin.contract_banner = None;
        plugin.state = contract("Hole die Fracht", "2/4", 1_000);
        plugin.note_dials();
        let new = banner(&plugin).expect("new goal");
        assert_eq!((new.first.as_str(), new.second.as_str(), new.attention), ("Neues Ziel", "Hole die Fracht", true));
        plugin.state = state_of(&[("konto", Reading::Whole(85_000))]);
        plugin.note_dials();
        let end = banner(&plugin).expect("contract done");
        assert_eq!((end.first.as_str(), end.second.as_str()), ("Auftrag fertig", "+84.000 aUEC"));
        // Nothing gained, nothing written: no invented reward.
        plugin.contract_banner = None;
        plugin.contract_seen = Some(("Kopfgeld".into(), String::new(), 0));
        plugin.balance_seen = Some(85_000.0);
        plugin.state = state_of(&[("konto", Reading::Whole(85_000))]);
        plugin.note_dials();
        assert_eq!(banner(&plugin).expect("banner").second, "");
    }

    #[test]
    fn the_place_field_zooms_to_the_star_system_and_knows_the_armistice_zone() {
        let plugin = Plugin::new("DECK", Vec::new());
        let inside = state_of(&[
            ("ort", Reading::Text("Stanton › Crusader › Seraphim".into())),
            ("schutzzone", Reading::Flag(true)),
        ]);
        let place = plugin.place_in(inside.as_ref(), 0);
        assert_eq!((place.name.as_str(), place.line.as_str()), ("Seraphim", "Crusader"));
        assert_eq!(place.armistice, Some(true));
        let system = plugin.place_in(inside.as_ref(), 2);
        assert_eq!((system.name.as_str(), system.line.as_str()), ("Stanton", "Sternsystem"));
        let outside =
            state_of(&[("ort", Reading::Text("Stanton › Crusader".into())), ("schutzzone", Reading::Flag(false))]);
        assert_eq!(plugin.place_in(outside.as_ref(), 0).armistice, Some(false));
        // The game does not say: neither inside nor outside.
        let unknown = state_of(&[("ort", Reading::Text("Stanton › Crusader".into()))]);
        assert_eq!(plugin.place_in(unknown.as_ref(), 0).armistice, None);
    }
}
