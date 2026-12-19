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

//! How the ring of a value of the telemetry looks: a supply (health, oxygen, fuel …) fills it in a colour that
//! turns from the accent to yellow, orange and red as it runs low; a value with a good middle (temperature,
//! pressure, gravity, radiation) lays a colour scale over the ring and marks where the value stands on it.
//! Only the tones are chosen here; each surface gives them its colours.

use super::catalog::{Entry, Reading, Unit};
use super::warnings::Limits;

/// A colour of a ring, by its meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    /// The colour of the scheme: all is well.
    Accent,
    Yellow,
    Orange,
    Red,
    Blue,
    Green,
}

impl Tone {
    /// The name the Stream Deck plugin uses for the tone.
    pub fn saved(self) -> &'static str {
        match self {
            Tone::Accent => "akzent",
            Tone::Yellow => "gelb",
            Tone::Orange => "orange",
            Tone::Red => "rot",
            Tone::Blue => "blau",
            Tone::Green => "gruen",
        }
    }

    pub fn of(saved: &str) -> Option<Tone> {
        [Tone::Accent, Tone::Yellow, Tone::Orange, Tone::Red, Tone::Blue, Tone::Green]
            .into_iter()
            .find(|t| t.saved() == saved)
    }
}

/// A scale of colours over a range of values: the values at its stops, each with its tone. The first and the last
/// stop are the ends of the ring; a value outside stands at the end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub stops: &'static [(f64, Tone)],
}

impl Scale {
    /// Where `value` stands on the ring, from 0 (start) to 1 (end).
    pub fn place(&self, value: f64) -> f32 {
        let (Some(first), Some(last)) = (self.stops.first(), self.stops.last()) else { return 0.0 };
        if !value.is_finite() || last.0 <= first.0 {
            return 0.0;
        }
        ((value - first.0) / (last.0 - first.0)).clamp(0.0, 1.0) as f32
    }

    /// The stops with their places on the ring, from 0 to 1.
    pub fn places(&self) -> Vec<(f32, Tone)> {
        self.stops.iter().map(|(value, tone)| (self.place(*value), *tone)).collect()
    }

    /// The two tones around `place` and how far between them it stands (0 the first, 1 the second).
    pub fn between(&self, place: f32) -> (Tone, Tone, f32) {
        let places = self.places();
        let Some(&(_, first)) = places.first() else { return (Tone::Accent, Tone::Accent, 0.0) };
        let mut before = (0.0, first);
        for &(at, tone) in &places {
            if place <= at {
                let span = at - before.0;
                let share = if span > 0.0 { (place - before.0) / span } else { 1.0 };
                return (before.1, tone, share.clamp(0.0, 1.0));
            }
            before = (at, tone);
        }
        (before.1, before.1, 0.0)
    }
}

/// The outside temperature in °C: the suit keeps a player from about -40 °C to 60 °C without help, the planets of
/// the game reach about -100 °C and 100 °C. Blue for cold, green at room temperature, red for heat.
pub const OUTSIDE_TEMPERATURE: Scale = Scale {
    stops: &[(-100.0, Tone::Blue), (-40.0, Tone::Blue), (20.0, Tone::Green), (60.0, Tone::Red), (100.0, Tone::Red)],
};
/// The body temperature in °C: 37 °C is healthy, below 35 °C the body cools down too far, above 39 °C it overheats.
/// The ring covers 32 °C to 42 °C, where the game shows its warnings.
pub const BODY_TEMPERATURE: Scale = Scale {
    stops: &[(32.0, Tone::Blue), (35.0, Tone::Blue), (37.0, Tone::Green), (39.0, Tone::Red), (42.0, Tone::Red)],
};
/// The pressure in atm: green around the 1 atm of a station or of breathable air, red without pressure (vacuum) and
/// at twice of it.
pub const PRESSURE: Scale = Scale {
    stops: &[(0.0, Tone::Red), (0.5, Tone::Yellow), (1.0, Tone::Green), (1.5, Tone::Yellow), (2.0, Tone::Red)],
};
/// The gravity in g: green around the 1 g of a station or a planet, red without gravity and at twice of it.
pub const GRAVITY: Scale = Scale {
    stops: &[(0.0, Tone::Red), (0.5, Tone::Yellow), (1.0, Tone::Green), (1.5, Tone::Yellow), (2.0, Tone::Red)],
};
/// The radiation, in the unit the game sends (not compared with the game yet): none is green, from 10 on red.
pub const RADIATION: Scale = Scale { stops: &[(0.0, Tone::Green), (5.0, Tone::Yellow), (10.0, Tone::Red)] };

/// The scale of a value with a good middle; `None` for any other value.
pub fn scale_of(key: &str) -> Option<Scale> {
    match key {
        "aussentemperatur" => Some(OUTSIDE_TEMPERATURE),
        "koerpertemperatur" => Some(BODY_TEMPERATURE),
        "druck" => Some(PRESSURE),
        "schwerkraft" => Some(GRAVITY),
        "strahlung" => Some(RADIATION),
        _ => None,
    }
}

/// The threshold in per cent below which a supply warns, by its key: the one of health for health, hull and shields,
/// the one of hunger and thirst for what the player or the ship uses up. `None` for a share that is no supply.
pub fn threshold_of(key: &str, limits: &Limits) -> Option<i64> {
    match key {
        "gesundheit" | "zustand" | "schilde" | "schild_schwaechste" => Some(limits.health_below),
        "sauerstoff" | "hunger" | "durst" | "wasserstoff" | "quantum" | "boost_vorrat" => Some(limits.needs_below),
        _ => None,
    }
}

/// The tone of a supply at `share` (0 to 1) with its threshold `below` in per cent: red below half the threshold,
/// orange below it (where the overlay warns), yellow below twice of it, the accent above.
pub fn level(share: f64, below: i64) -> Tone {
    let percent = share * 100.0 + 1e-6;
    let below = below as f64;
    if percent < below / 2.0 {
        Tone::Red
    } else if percent < below {
        Tone::Orange
    } else if percent < below * 2.0 {
        Tone::Yellow
    } else {
        Tone::Accent
    }
}

/// What the ring of a value shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gauge {
    /// Filled to `share` (0 to 1) in `tone`.
    Fill { share: f32, tone: Tone },
    /// The scale over the whole ring, the value marked at `at` (0 to 1).
    Range { at: f32, scale: Scale },
}

impl Gauge {
    /// The tone where the value stands: the fill, or the colour of the scale under the mark (the nearer stop).
    pub fn tone(&self) -> Tone {
        match self {
            Gauge::Fill { tone, .. } => *tone,
            Gauge::Range { at, scale } => {
                let (a, b, share) = scale.between(*at);
                if share < 0.5 { a } else { b }
            }
        }
    }
}

/// The ring of `entry` with `reading`; `None` for a value without one.
pub fn gauge(entry: &Entry, reading: &Reading, limits: &Limits) -> Option<Gauge> {
    let value = match reading {
        Reading::Number(v) if v.is_finite() => *v,
        _ => return None,
    };
    if let Some(scale) = scale_of(entry.key) {
        return Some(Gauge::Range { at: scale.place(value), scale });
    }
    if entry.unit != Unit::Share {
        return None;
    }
    let share = value.clamp(0.0, 1.0);
    let tone = threshold_of(entry.key, limits).map_or(Tone::Accent, |below| level(share, below));
    Some(Gauge::Fill { share: share as f32, tone })
}

#[cfg(test)]
mod tests {
    use super::super::catalog;
    use super::*;

    fn fill(key: &str, share: f64) -> Tone {
        let entry = catalog::entry(key).unwrap();
        gauge(entry, &Reading::Number(share), &Limits::default()).unwrap().tone()
    }

    #[test]
    fn a_supply_turns_from_the_accent_to_red_as_it_runs_low() {
        // Hunger warns below 20 %: yellow below 40 %, orange below 20 %, red below 10 %.
        assert_eq!(fill("hunger", 0.82), Tone::Accent);
        assert_eq!(fill("hunger", 0.40), Tone::Accent, "twice the threshold itself is still well");
        assert_eq!(fill("hunger", 0.39), Tone::Yellow);
        assert_eq!(fill("hunger", 0.19), Tone::Orange);
        assert_eq!(fill("hunger", 0.09), Tone::Red);
        // Health warns below 30 %: yellow below 60 %, orange below 30 %, red below 15 %.
        assert_eq!(fill("gesundheit", 0.61), Tone::Accent);
        assert_eq!(fill("gesundheit", 0.59), Tone::Yellow);
        assert_eq!(fill("gesundheit", 0.29), Tone::Orange);
        assert_eq!(fill("gesundheit", 0.14), Tone::Red);
        assert_eq!(fill("gesundheit", 0.0), Tone::Red, "dead");
        assert_eq!(fill("quantum", 0.15), Tone::Orange, "fuel takes the threshold of the needs");
        assert_eq!(fill("boost_leistung", 0.05), Tone::Accent, "a share that is no supply keeps the accent");
    }

    #[test]
    fn the_thresholds_follow_the_settings_of_the_warnings() {
        let limits = Limits { needs_below: 40, health_below: 10, health_sound: false };
        let entry = catalog::entry("durst").unwrap();
        assert_eq!(gauge(entry, &Reading::Number(0.35), &limits).unwrap().tone(), Tone::Orange);
        let entry = catalog::entry("gesundheit").unwrap();
        assert_eq!(gauge(entry, &Reading::Number(0.35), &limits).unwrap().tone(), Tone::Accent);
    }

    #[test]
    fn a_value_with_a_good_middle_stands_on_its_scale() {
        let entry = catalog::entry("druck").unwrap();
        let Some(Gauge::Range { at, .. }) = gauge(entry, &Reading::Number(1.0), &Limits::default()) else { panic!() };
        assert!((at - 0.5).abs() < 1e-6, "1 atm in the middle");
        assert_eq!(gauge(entry, &Reading::Number(1.0), &Limits::default()).unwrap().tone(), Tone::Green);
        assert_eq!(gauge(entry, &Reading::Number(0.0), &Limits::default()).unwrap().tone(), Tone::Red, "vacuum");
        assert_eq!(
            gauge(entry, &Reading::Number(9.0), &Limits::default()).unwrap().tone(),
            Tone::Red,
            "beyond the end"
        );
        let body = catalog::entry("koerpertemperatur").unwrap();
        assert_eq!(gauge(body, &Reading::Number(36.5), &Limits::default()).unwrap().tone(), Tone::Green);
        assert_eq!(gauge(body, &Reading::Number(33.0), &Limits::default()).unwrap().tone(), Tone::Blue);
        let outside = catalog::entry("aussentemperatur").unwrap();
        assert_eq!(gauge(outside, &Reading::Number(-80.0), &Limits::default()).unwrap().tone(), Tone::Blue);
        assert_eq!(gauge(outside, &Reading::Number(90.0), &Limits::default()).unwrap().tone(), Tone::Red);
    }

    #[test]
    fn every_scale_runs_upward_and_names_its_tones() {
        for key in ["aussentemperatur", "koerpertemperatur", "druck", "schwerkraft", "strahlung"] {
            let scale = scale_of(key).unwrap();
            assert!(scale.stops.windows(2).all(|w| w[0].0 < w[1].0), "{key}");
            assert!(catalog::entry(key).is_some(), "{key}");
        }
        for tone in [Tone::Accent, Tone::Yellow, Tone::Orange, Tone::Red, Tone::Blue, Tone::Green] {
            assert_eq!(Tone::of(tone.saved()), Some(tone));
        }
        let (a, b, share) = PRESSURE.between(0.375);
        assert_eq!((a, b), (Tone::Yellow, Tone::Green));
        assert!((share - 0.5).abs() < 1e-6);
    }

    #[test]
    fn words_and_switches_have_no_ring() {
        let entry = catalog::entry("modus").unwrap();
        assert_eq!(gauge(entry, &Reading::Choice("tm_c_nav"), &Limits::default()), None);
        let entry = catalog::entry("tempo").unwrap();
        assert_eq!(gauge(entry, &Reading::Number(120.0), &Limits::default()), None);
    }
}
