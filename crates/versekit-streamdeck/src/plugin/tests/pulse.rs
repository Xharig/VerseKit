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

//! The curve of the pulse key, read back from the picture the plugin draws at set moments.

use super::*;
use crate::paint::value_key::value_svg;
use crate::plugin::new_keys::KeyFace;

/// Units of the page the curve moves in a second.
const SPEED: f64 = 48.0;
/// The line between two beats, and the height from which a point counts as the tip of a beat.
const BASE: f64 = 115.0;
const TIP: f64 = 103.0;

struct Deck {
    plugin: Plugin,
    verse: FakeVerse,
    start: Instant,
}

impl Deck {
    fn new(pulse: Option<f64>) -> Deck {
        let (mut plugin, mut verse) = ready();
        let start = Instant::now();
        plugin.fixed_now = Some(start);
        plugin.on_event(&appear("P", Action::Telemetry, json!({"wert": "puls", "darstellung": "herz"})), &mut verse);
        let mut deck = Deck { plugin, verse, start };
        deck.pulse(pulse);
        deck
    }

    /// Sets the moment, in seconds after the start.
    fn at(&mut self, seconds: f64) {
        self.plugin.fixed_now = Some(self.start + Duration::from_secs_f64(seconds));
    }

    fn pulse(&mut self, pulse: Option<f64>) {
        let value = match pulse {
            Some(p) => telemetry(&[("puls", &format!("{p} /min"), None)]),
            None => telemetry(&[]),
        };
        self.verse.set(streamdeck::FIELD_TELEMETRY, value);
        self.plugin.poll(&mut self.verse);
    }

    fn svg(&self) -> String {
        let Some(KeyFace::Value(look)) = self.plugin.face_of("P") else { panic!("a value key") };
        let ctx = crate::draft::Ctx { g: "#9ce430".to_string(), t: look.moment };
        value_svg(&look, &ctx)
    }

    /// The points of the curve; empty where none is drawn.
    fn curve(&self) -> Vec<(f64, f64)> {
        let svg = self.svg();
        let Some(end) = svg.find(r#"stroke-linejoin="round""#) else { return Vec::new() };
        let from = svg[..end].rfind(r#"d="M"#).expect("path") + 4;
        let data = &svg[from..from + svg[from..].find('"').expect("end")];
        data.split('L')
            .map(|point| {
                let (x, y) = point.split_once(' ').expect("point");
                (x.parse().expect("x"), y.parse().expect("y"))
            })
            .collect()
    }

    /// The places of the tips of the beats, left to right.
    fn tips(&self) -> Vec<(f64, f64)> {
        self.curve().windows(3).filter(|w| w[1].1 < TIP && w[1].1 < w[0].1 && w[1].1 < w[2].1).map(|w| w[1]).collect()
    }
}

#[test]
fn a_higher_pulse_draws_more_beats_closer_together_and_higher() {
    let mut pictures = Vec::new();
    let mut height = 0.0;
    for pulse in [50.0, 72.0, 95.0, 120.0, 160.0] {
        let mut deck = Deck::new(Some(pulse));
        let mut seen = 0;
        let mut top = BASE;
        let moments = 40;
        for step in 0..moments {
            deck.at(10.0 + f64::from(step) * 0.075);
            let tips = deck.tips();
            seen += tips.len();
            top = tips.iter().fold(top, |top: f64, tip| top.min(tip.1));
        }
        // The curve is 116 units wide, 2.4 seconds of it.
        let mean = seen as f64 / f64::from(moments);
        let expected = 2.4 * pulse / 60.0;
        assert!((mean - expected).abs() < 0.3, "{pulse}: {mean} beats, {expected} expected");
        assert!(BASE - top > height, "{pulse}: {} units high after {height}", BASE - top);
        height = BASE - top;
        deck.at(10.0);
        pictures.push(deck.svg());
    }
    for (i, picture) in pictures.iter().enumerate() {
        assert!(!pictures[i + 1..].contains(picture), "picture {i} stands twice");
    }
}

#[test]
fn a_change_of_the_pulse_moves_no_beat_that_is_already_drawn() {
    let mut deck = Deck::new(Some(60.0));
    deck.at(10.3);
    let before = deck.tips();
    deck.pulse(Some(150.0));
    let changed = deck.tips();
    for tip in &before {
        assert!(changed.iter().any(|t| (t.0 - tip.0).abs() < 0.1 && (t.1 - tip.1).abs() < 0.1), "{tip:?}: {changed:?}");
    }
    deck.at(10.8);
    let later = deck.tips();
    for tip in before.iter().filter(|t| t.0 - 0.5 * SPEED > 16.0) {
        assert!(later.iter().any(|t| (t.0 - (tip.0 - 0.5 * SPEED)).abs() < 0.1), "{tip:?}: {later:?}");
    }
}

#[test]
fn the_beats_run_at_the_speed_of_the_pulse() {
    for pulse in [60.0, 130.0] {
        let mut deck = Deck::new(Some(pulse));
        let (mut passed, mut last) = (0, Vec::<(f64, f64)>::new());
        // A minute in the steps of the drawing round: the tips that cross the middle of the key.
        for step in 0..=800 {
            deck.at(5.0 + f64::from(step) * 0.075);
            let tips = deck.tips();
            let moved = |x: f64| tips.iter().any(|t| t.0 <= 72.0 && x - t.0 < 10.0);
            passed += last.iter().filter(|(x, _)| *x > 72.0 && moved(*x)).count();
            last = tips;
        }
        assert!((passed as f64 - pulse).abs() <= 1.0, "{passed} beats in a minute at {pulse}");
    }
}

#[test]
fn a_pulse_of_zero_is_a_flat_line() {
    let mut deck = Deck::new(Some(0.0));
    for step in 0..20 {
        deck.at(10.0 + f64::from(step) * 0.13);
        let curve = deck.curve();
        assert!(curve.len() >= 2 && curve.iter().all(|p| (p.1 - BASE).abs() < 0.01), "{curve:?}");
        assert!(curve[0].0 == 14.0 && curve.last().is_some_and(|p| p.0 == 130.0), "{curve:?}");
    }
}

#[test]
fn the_curve_stays_below_the_number_and_on_the_key_and_loses_no_tip() {
    for pulse in [1.0, 30.0, 50.0, 72.0, 111.0, 160.0, 200.0, 400.0] {
        let mut deck = Deck::new(Some(pulse));
        for step in 0..200 {
            deck.at(10.0 + f64::from(step) * 0.0173);
            let curve = deck.curve();
            assert!(curve.windows(2).all(|w| w[0].0 <= w[1].0), "{pulse}: {curve:?}");
            assert!(curve.iter().all(|p| (14.0..=130.0).contains(&p.0) && (80.0..=132.0).contains(&p.1)), "{curve:?}");
            // Every tip well inside the key stands at the full height of the pulse.
            let height = BASE - deck.tips().iter().fold(BASE, |top: f64, tip| top.min(tip.1));
            let inside: Vec<_> = deck.tips().into_iter().filter(|t| t.0 > 20.0 && t.0 < 124.0).collect();
            assert!(inside.iter().all(|t| (BASE - t.1 - height).abs() < 0.01), "{pulse}: {inside:?}");
        }
    }
}

#[test]
fn without_a_reading_there_is_no_curve() {
    let mut deck = Deck::new(Some(72.0));
    assert!(!deck.curve().is_empty());
    deck.pulse(None);
    assert!(deck.curve().is_empty());
}
