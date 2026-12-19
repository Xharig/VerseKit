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

//! The compass of the heading the telemetry sends in a vehicle (`kurs`, 0° north, clockwise): the direction as a
//! word, and the marks of a band that shows a stretch of the compass around the heading.

use std::time::Instant;

use super::State;
use crate::language::{self, Lang};

/// The text keys of the eight directions, from north clockwise.
pub const DIRECTIONS: [&str; 8] =
    ["tm_hr_n", "tm_hr_no", "tm_hr_o", "tm_hr_so", "tm_hr_s", "tm_hr_sw", "tm_hr_w", "tm_hr_nw"];

/// A heading between 0 (inclusive) and 360 (exclusive).
pub fn normalized(heading: f64) -> f64 {
    let turned = heading.rem_euclid(360.0);
    if turned >= 360.0 { 0.0 } else { turned }
}

/// The text key of the direction nearest to `heading`: each of the eight covers 45°, north from 337.5° to 22.5°.
pub fn direction_key(heading: f64) -> &'static str {
    let sector = ((normalized(heading) + 22.5) / 45.0).floor() as usize % 8;
    DIRECTIONS[sector]
}

/// The heading and its direction as a reading: `332° NW`.
pub fn shown_in(lang: Lang, heading: f64) -> String {
    let degrees = normalized(heading.round()) as i64;
    format!("{degrees}° {}", language::t_in(lang, direction_key(heading)))
}

/// The heading the telemetry sends now; `None` outside a vehicle.
pub fn heading(state: &State, now: Instant) -> Option<f64> {
    state.read_key("kurs", now).and_then(|r| r.number()).filter(|v| v.is_finite()).map(normalized)
}

/// One mark of the band.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    /// Where it stands from the middle of the band, from -0.5 (left edge) to 0.5 (right edge).
    pub at: f32,
    /// The text key of a direction standing at it (every 45°).
    pub direction: Option<&'static str>,
    /// The degrees written at it (every 15° that has no direction).
    pub number: Option<i64>,
}

/// The marks every 5° within `span` degrees around `heading`.
pub fn marks(heading: f64, span: f64) -> Vec<Mark> {
    let heading = normalized(heading);
    let half = span / 2.0;
    let first = ((heading - half) / 5.0).ceil() as i64 * 5;
    let last = ((heading + half) / 5.0).floor() as i64 * 5;
    (first..=last)
        .step_by(5)
        .map(|degree| {
            let at = ((degree as f64 - heading) / span) as f32;
            let on = degree.rem_euclid(360);
            let direction = (on % 45 == 0).then(|| DIRECTIONS[(on / 45) as usize]);
            let number = (on % 15 == 0 && direction.is_none()).then_some(on);
            Mark { at, direction, number }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_direction_covers_45_degrees_around_it() {
        assert_eq!(direction_key(0.0), "tm_hr_n");
        assert_eq!(direction_key(22.4), "tm_hr_n");
        assert_eq!(direction_key(22.5), "tm_hr_no");
        assert_eq!(direction_key(90.0), "tm_hr_o");
        assert_eq!(direction_key(180.0), "tm_hr_s");
        assert_eq!(direction_key(332.1), "tm_hr_nw");
        assert_eq!(direction_key(337.5), "tm_hr_n");
        assert_eq!(direction_key(-90.0), "tm_hr_w", "turned below zero");
        assert_eq!(direction_key(720.0 + 45.0), "tm_hr_no", "turned past a full circle");
    }

    #[test]
    fn the_reading_writes_whole_degrees_and_the_direction_in_the_language() {
        assert_eq!(shown_in(Lang::De, 332.1), "332° NW");
        assert_eq!(shown_in(Lang::En, 135.0), "135° SE");
        assert_eq!(shown_in(Lang::De, 135.0), "135° SO");
        assert_eq!(shown_in(Lang::De, 359.6), "0° N", "rounded up to a full circle is north");
    }

    #[test]
    fn the_band_has_a_stroke_every_5_degrees_a_number_every_15_and_the_directions() {
        let around_north = marks(0.0, 60.0);
        assert_eq!(around_north.len(), 13, "-30 to 30 every 5");
        let middle = around_north.iter().find(|m| m.at == 0.0).unwrap();
        assert_eq!(middle.direction, Some("tm_hr_n"));
        let numbers: Vec<i64> = around_north.iter().filter_map(|m| m.number).collect();
        assert_eq!(numbers, [330, 345, 15, 30], "across north the numbers go on from 359 to 0");
        assert!(around_north.iter().all(|m| (-0.5..=0.5).contains(&m.at)));
        let east = marks(100.0, 30.0);
        assert_eq!(east.iter().filter_map(|m| m.number).collect::<Vec<_>>(), [105]);
        assert_eq!(east.iter().filter_map(|m| m.direction).collect::<Vec<_>>(), ["tm_hr_o"]);
        assert!(east.first().unwrap().at < east.last().unwrap().at, "west on the left, east on the right");
    }
}
