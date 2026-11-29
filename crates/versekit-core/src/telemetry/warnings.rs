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

//! The lines of the overlay that come from the telemetry alone: the balance, and the warnings for hunger, thirst and
//! health. Everything here only reads values and words them; nothing is sent to the game.
//!
//! A warning stands only while the stream carries the vitals of the player: without the telemetry (the game is
//! off, the telemetry is off, LIVE without a server) the values are `None` and no line comes.

use std::time::Instant;

use super::State;
use super::catalog::Reading;
use crate::formats;
use crate::language::{self, Arg, Lang};
use crate::paths::Paths;

/// The settings of the thresholds and of the sound.
pub mod keys {
    /// Hunger and thirst warn below this share, in per cent.
    pub const NEEDS_BELOW: &str = "overlay_warnung_hunger_durst_unter";
    /// Health warns below this share, in per cent.
    pub const HEALTH_BELOW: &str = "overlay_warnung_gesundheit_unter";
    /// A sound when the health falls below its threshold.
    pub const HEALTH_SOUND: &str = "overlay_warnung_gesundheit_ton";
}

/// The threshold of hunger and thirst without a setting, in per cent, and the range a setting may ask for.
pub const NEEDS_DEFAULT: i64 = 20;
pub const NEEDS_RANGE: (i64, i64) = (5, 50);
/// The threshold of health without a setting, in per cent, and the range a setting may ask for.
pub const HEALTH_DEFAULT: i64 = 30;
pub const HEALTH_RANGE: (i64, i64) = (5, 75);
/// The sound of the health warning without a setting.
pub const HEALTH_SOUND_DEFAULT: bool = false;

/// How far above its threshold the health must climb before the sound may come again, in per cent of the gauge.
const REARM_POINTS: f64 = 5.0;

/// The thresholds and the sound of the warnings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Hunger and thirst warn below this share, in per cent.
    pub needs_below: i64,
    /// Health warns below this share, in per cent.
    pub health_below: i64,
    /// The health warning also sounds, once each time the health falls below its threshold.
    pub health_sound: bool,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits { needs_below: NEEDS_DEFAULT, health_below: HEALTH_DEFAULT, health_sound: HEALTH_SOUND_DEFAULT }
    }
}

impl Limits {
    pub fn read(paths: &Paths) -> Limits {
        Limits {
            needs_below: paths.setting_int(keys::NEEDS_BELOW, NEEDS_DEFAULT, Some(NEEDS_RANGE.0), Some(NEEDS_RANGE.1)),
            health_below: paths.setting_int(
                keys::HEALTH_BELOW,
                HEALTH_DEFAULT,
                Some(HEALTH_RANGE.0),
                Some(HEALTH_RANGE.1),
            ),
            health_sound: paths.setting_bool(keys::HEALTH_SOUND, HEALTH_SOUND_DEFAULT),
        }
    }
}

/// The vitals of the player now, each as a share from 0 to 1; `None` where the stream does not carry it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vitals {
    pub health: Option<f64>,
    pub hunger: Option<f64>,
    pub thirst: Option<f64>,
}

impl Vitals {
    pub fn of(state: &State, now: Instant) -> Vitals {
        let share = |key: &str| {
            state
                .read_key(key, now)
                .and_then(|reading| reading.number())
                .filter(|value| value.is_finite())
                .map(|value| value.clamp(0.0, 1.0))
        };
        Vitals { health: share("gesundheit"), hunger: share("hunger"), thirst: share("durst") }
    }

    /// The health gauge stands at zero: the player is dead or lies downed, and no warning helps.
    pub fn is_down(&self) -> bool {
        self.health == Some(0.0)
    }

    /// Hunger and thirst below `below` per cent; `None` when neither is, or while the player is down.
    pub fn needs(&self, below: i64) -> Option<Needs> {
        if self.is_down() {
            return None;
        }
        let low = |share: Option<f64>| share.filter(|s| percent_of(*s) < below as f64).map(whole_percent);
        let needs = Needs { hunger: low(self.hunger), thirst: low(self.thirst) };
        (needs.hunger.is_some() || needs.thirst.is_some()).then_some(needs)
    }

    /// The health in whole per cent when it is above zero and below `below` per cent.
    pub fn health_low(&self, below: i64) -> Option<u8> {
        self.health.filter(|s| *s > 0.0 && percent_of(*s) < below as f64).map(whole_percent)
    }
}

/// A share in whole per cent, rounded down: a value under its threshold never reads as the threshold.
fn whole_percent(share: f64) -> u8 {
    percent_of(share).floor().clamp(0.0, 100.0) as u8
}

/// A share in per cent; the tiny excess absorbs the rounding of the division (29 of 100 is 0.29, and 0.29 times
/// 100 is a hair under 29).
fn percent_of(share: f64) -> f64 {
    share * 100.0 + 1e-6
}

/// The needs that are low, each in per cent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Needs {
    pub hunger: Option<u8>,
    pub thirst: Option<u8>,
}

impl Needs {
    /// The line of the overlay in `lang`.
    pub fn text_in(&self, lang: Lang) -> String {
        let arg = |percent: u8| Arg::Text(format!("{percent} %"));
        match (self.hunger, self.thirst) {
            (Some(h), Some(t)) => language::tf_in(lang, "ov_warn_hunger_durst", &[("0", arg(h)), ("1", arg(t))]),
            (Some(h), None) => language::tf_in(lang, "ov_warn_hunger", &[("0", arg(h))]),
            (None, Some(t)) => language::tf_in(lang, "ov_warn_durst", &[("0", arg(t))]),
            (None, None) => String::new(),
        }
    }

    /// The Lucide symbol of the line.
    pub fn icon(&self) -> &'static str {
        if self.hunger.is_some() { "utensils" } else { "glass-water" }
    }
}

/// The line of the health warning in `lang`.
pub fn health_text_in(lang: Lang, percent: u8) -> String {
    language::tf_in(lang, "ov_warn_gesundheit", &[("0", Arg::Text(format!("{percent} %")))])
}

/// The line of the balance in `lang`; `covered` writes the placeholder of the streamer mode in place of the number.
pub fn balance_text_in(lang: Lang, state: &State, now: Instant, covered: bool) -> Option<String> {
    let Some(Reading::Whole(balance)) = state.read_key("konto", now) else { return None };
    let shown = if covered { crate::streamer::placeholder() } else { formats::money(lang, balance as f64) };
    Some(language::tf_in(lang, "ov_kontostand", &[("0", Arg::Text(shown))]))
}

/// Remembers whether one vital is below its threshold, so a reaction (sound, opening the overlay) comes once each
/// time it falls below.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fall {
    low: bool,
}

impl Fall {
    /// Takes the value now; `true` when it has just fallen below `below` per cent. A value of zero (a dead player)
    /// counts as low without a fall. The latch is armed again once the value is [`REARM_POINTS`] above the
    /// threshold.
    pub fn step(&mut self, health: Option<f64>, below: i64) -> bool {
        let Some(share) = health else { return false };
        let percent = percent_of(share);
        if share <= 0.0 {
            self.low = true;
            return false;
        }
        if percent >= below as f64 + REARM_POINTS {
            self.low = false;
            return false;
        }
        if percent < below as f64 && !self.low {
            self.low = true;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::super::sample;
    use super::*;

    fn vitals(health: f32, hunger: f32, thirst: f32) -> Vitals {
        let now = Instant::now();
        let mut state = State::default();
        for message in sample::on_foot_with(health, hunger, thirst) {
            assert!(state.take(&message, now));
        }
        Vitals::of(&state, now)
    }

    #[test]
    fn the_vitals_come_as_shares_out_of_the_stream() {
        let v = vitals(55.0, 40.0, 25.0);
        assert!((v.health.unwrap() - 0.55).abs() < 1e-6);
        assert!((v.hunger.unwrap() - 0.40).abs() < 1e-6);
        assert!((v.thirst.unwrap() - 0.25).abs() < 1e-6);
        assert_eq!(Vitals::of(&State::default(), Instant::now()), Vitals::default(), "no stream, no values");
    }

    #[test]
    fn the_needs_warn_only_below_the_threshold_and_name_what_is_low() {
        assert_eq!(vitals(100.0, 82.0, 64.0).needs(20), None);
        assert_eq!(vitals(100.0, 20.0, 20.0).needs(20), None, "the threshold itself is not low");
        let hungry = vitals(100.0, 19.0, 64.0).needs(20).unwrap();
        assert_eq!((hungry.hunger, hungry.thirst), (Some(19), None));
        let thirsty = vitals(100.0, 82.0, 5.0).needs(20).unwrap();
        assert_eq!((thirsty.hunger, thirsty.thirst), (None, Some(5)));
        let both = vitals(100.0, 10.0, 12.0).needs(20).unwrap();
        assert_eq!((both.hunger, both.thirst), (Some(10), Some(12)));
        assert!(vitals(100.0, 30.0, 82.0).needs(40).is_some(), "a higher threshold warns earlier");
    }

    #[test]
    fn a_value_just_under_the_threshold_never_reads_as_the_threshold() {
        let mut state = State::default();
        let now = Instant::now();
        for message in sample::on_foot_with(100.0, 19.7, 80.0) {
            state.take(&message, now);
        }
        let needs = Vitals::of(&state, now).needs(20).unwrap();
        assert_eq!(needs.hunger, Some(19));
    }

    #[test]
    fn the_health_warns_between_zero_and_the_threshold() {
        assert_eq!(vitals(100.0, 82.0, 64.0).health_low(30), None);
        assert_eq!(vitals(30.0, 82.0, 64.0).health_low(30), None, "the threshold itself is not low");
        assert_eq!(vitals(29.0, 82.0, 64.0).health_low(30), Some(29));
        assert_eq!(vitals(1.0, 82.0, 64.0).health_low(30), Some(1));
    }

    #[test]
    fn a_dead_player_gets_no_warning() {
        let dead = vitals(0.0, 5.0, 5.0);
        assert!(dead.is_down());
        assert_eq!(dead.health_low(30), None);
        assert_eq!(dead.needs(20), None);
    }

    #[test]
    fn the_sound_comes_once_per_fall_and_again_only_after_a_recovery() {
        let mut sound = Fall::default();
        assert!(!sound.step(Some(0.80), 30), "healthy");
        assert!(sound.step(Some(0.29), 30), "falls below");
        assert!(!sound.step(Some(0.20), 30), "keeps falling: no second sound");
        assert!(!sound.step(Some(0.32), 30), "just above the threshold: not recovered yet");
        assert!(!sound.step(Some(0.29), 30), "falls again before the recovery: still silent");
        assert!(!sound.step(Some(0.40), 30), "recovered");
        assert!(sound.step(Some(0.25), 30), "falls again after the recovery: sounds again");
        assert!(!sound.step(None, 30), "no value, no sound");
    }

    #[test]
    fn dying_makes_no_sound_and_the_respawn_arms_it_again() {
        let mut sound = Fall::default();
        assert!(!sound.step(Some(0.0), 30), "dead");
        assert!(!sound.step(Some(0.10), 30), "back with little health after the death: the player knows");
        assert!(!sound.step(Some(1.0), 30));
        assert!(sound.step(Some(0.10), 30), "armed again by the full health");
    }

    #[test]
    fn the_balance_is_worded_with_its_unit_or_covered_in_streamer_mode() {
        let now = Instant::now();
        let mut state = State::default();
        assert_eq!(balance_text_in(Lang::De, &state, now, false), None, "no stream, no line");
        for message in sample::on_foot() {
            state.take(&message, now);
        }
        let shown = balance_text_in(Lang::De, &state, now, false).unwrap();
        assert!(shown.contains("1.250.000 aUEC"), "{shown}");
        let covered = balance_text_in(Lang::De, &state, now, true).unwrap();
        assert!(!covered.contains("1.250.000") && !covered.contains("aUEC"), "{covered}");
    }

    #[test]
    fn the_lines_are_worded_in_both_languages() {
        let both = Needs { hunger: Some(12), thirst: Some(9) };
        assert_eq!(both.text_in(Lang::De), "Hunger 12 % und Durst 9 % niedrig");
        assert_eq!(both.text_in(Lang::En), "Hunger 12 % and thirst 9 % low");
        assert_eq!(Needs { hunger: Some(12), thirst: None }.text_in(Lang::De), "Hunger niedrig: 12 %");
        assert_eq!(Needs { hunger: None, thirst: Some(9) }.text_in(Lang::En), "Thirst low: 9 %");
        assert_eq!(health_text_in(Lang::De, 24), "Gesundheit niedrig: 24 %");
        assert_eq!(health_text_in(Lang::En, 24), "Health low: 24 %");
    }

    #[test]
    fn the_limits_come_from_the_settings_inside_their_ranges() {
        use crate::paths::Host;
        use crate::pypath::Flavor;
        let dir = crate::testdir::Dir::new("warn-limits");
        let home = dir.path().to_string_lossy().into_owned();
        let paths = Paths::new(Host::new(Flavor::Posix, &[("HOME", &home)], &home));
        assert_eq!(Limits::read(&paths), Limits::default());
        assert_eq!(Limits::default(), Limits { needs_below: 20, health_below: 30, health_sound: false });
        paths.set_setting(keys::NEEDS_BELOW, crate::jsonio::Value::int(35));
        paths.set_setting(keys::HEALTH_BELOW, crate::jsonio::Value::int(500));
        paths.set_setting(keys::HEALTH_SOUND, crate::jsonio::Value::Bool(true));
        let read = Limits::read(&paths);
        assert_eq!((read.needs_below, read.health_below, read.health_sound), (35, HEALTH_RANGE.1, true));
        paths.set_setting(keys::NEEDS_BELOW, crate::jsonio::Value::int(0));
        assert_eq!(Limits::read(&paths).needs_below, NEEDS_RANGE.0);
    }
}
