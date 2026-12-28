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

//! When a message of the game telemetry draws the overlay again. The game sends about twenty messages a second; the
//! overlay draws a new picture for one only when something it shows looks different: a warning at once, a value of a
//! tile, the compass or the balance at most every [`GAP`] after the last picture. A message that changes nothing the
//! player sees draws nothing.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

use versekit_core::game_rates::Rates;
use versekit_core::telemetry::board::Board;
use versekit_core::telemetry::catalog::Reading;
use versekit_core::telemetry::look::Gauge;
use versekit_core::telemetry::warnings::{Limits, Vitals};
use versekit_core::telemetry::{Link, State, compass};

/// The shortest time between a picture and the next one a changed value asks for: at most ten pictures a second.
pub const GAP: Duration = Duration::from_millis(100);

/// The least time a changed value waits: egui draws two pictures for a request without delay.
const LEAST: Duration = Duration::from_millis(1);

/// Steps of a ring, all the way round: finer than this no ring looks different.
const RING_STEPS: f32 = 200.0;
/// Steps of the compass band per degree.
const COMPASS_STEPS: f64 = 4.0;

/// What a message asks of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wake {
    /// Nothing the overlay shows changed.
    Not,
    /// A warning came, went or changed: a picture at once.
    Now,
    /// A value shown changed: one picture after this time, never less than [`LEAST`].
    After(Duration),
}

/// What the overlay shows of the telemetry; every frame sets it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    /// The board and the chosen preset of the dashboard, while the dashboard shows.
    pub board: Option<(Board, usize)>,
    /// The thresholds of the warnings and the scales of the rings.
    pub limits: Limits,
    pub compass: bool,
    pub balance: bool,
    /// Something outside the overlay wants every message (the Stream Deck).
    pub every: bool,
    /// The parts of the info line switched on, while the telemetry is read for them.
    pub rates: Option<versekit_core::shard::Show>,
}

/// The pace of the pictures the telemetry asks for.
#[derive(Debug, Default)]
pub struct Pace {
    pub shown: Shown,
    picture: Option<u64>,
    alarms: Option<u64>,
    painted: Option<Instant>,
}

impl Pace {
    /// A picture was drawn at `at`.
    pub fn painted(&mut self, at: Instant) {
        self.painted = Some(at);
    }

    /// The values after a message that came at `now`, and what they ask of the window.
    pub fn news(&mut self, state: &State, now: Instant) -> Wake {
        let picture = picture(&self.shown, state, now);
        let alarms = alarms(&self.shown.limits, state, now);
        self.step(picture, alarms, now)
    }

    /// What a message asks for whose shown values hash to `picture` and whose warnings hash to `alarms`.
    fn step(&mut self, picture: u64, alarms: u64, now: Instant) -> Wake {
        let warned = self.alarms.replace(alarms) != Some(alarms);
        let changed = self.picture.replace(picture) != Some(picture);
        if warned {
            return Wake::Now;
        }
        if !changed {
            return Wake::Not;
        }
        let since = self.painted.map_or(GAP, |at| now.saturating_duration_since(at));
        Wake::After(GAP.saturating_sub(since).max(LEAST))
    }
}

/// A hash of everything the overlay draws from `state` at `now`: what each tile of the preset says and how its ring
/// or lamps stand, the compass in the steps of its band, the balance.
fn picture(shown: &Shown, state: &State, now: Instant) -> u64 {
    let mut h = DefaultHasher::new();
    if let Some((board, tab)) = &shown.board {
        let dashboard =
            versekit_ui::telemetry_board::dashboard_of(board, *tab, state, Link::Reading, now, &shown.limits, false);
        dashboard.chosen.hash(&mut h);
        for tile in &dashboard.tiles {
            tile.value.hash(&mut h);
            tile.lamps.hash(&mut h);
            match tile.gauge {
                Some(Gauge::Fill { share, tone }) => (1u8, (share * RING_STEPS).round() as i32, tone).hash(&mut h),
                Some(Gauge::Range { at, .. }) => (2u8, (at * RING_STEPS).round() as i32).hash(&mut h),
                Some(Gauge::Lamp { tone }) => (3u8, tone).hash(&mut h),
                None => 0u8.hash(&mut h),
            }
        }
    }
    if shown.compass {
        compass::heading(state, now).map(|heading| (heading * COMPASS_STEPS).round() as i64).hash(&mut h);
    }
    if shown.balance
        && let Some(Reading::Whole(balance)) = state.read_key("konto", now)
    {
        balance.hash(&mut h);
    }
    if shown.every {
        state.messages().hash(&mut h);
    }
    if let Some(show) = shown.rates {
        // As the line writes them: a change below what it shows draws nothing.
        let rates = Rates::of_telemetry(state, now);
        let lang = versekit_core::language::Lang::De;
        versekit_core::game_rates::fps_part(&rates, show, lang).hash(&mut h);
        rates.shard.map(|(name, _)| name).hash(&mut h);
    }
    h.finish()
}

/// A hash of the warnings `state` raises at `now`: hunger and thirst, health, each in whole per cent.
fn alarms(limits: &Limits, state: &State, now: Instant) -> u64 {
    let vitals = Vitals::of(state, now);
    let mut h = DefaultHasher::new();
    vitals.needs(limits.needs_below).map(|needs| (needs.hunger, needs.thirst)).hash(&mut h);
    vitals.health_low(limits.health_below).hash(&mut h);
    vitals.is_down().hash(&mut h);
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pictures of an overlay that draws every `tick` by itself and whenever the pace asks for one, over `seconds`,
    /// while messages come every `every`; `step` gives the hashes (picture, alarms) of message number `n`. `old`
    /// asks for a picture without delay on the first message after each [`WAKE_EVERY`], as the reader did before.
    /// As in egui, a request without delay draws a second picture one refresh ([`REFRESH`]) after the first.
    fn pictures(
        seconds: u64,
        tick: Duration,
        every: Duration,
        old: bool,
        step: impl Fn(u64) -> (u64, u64),
    ) -> (usize, Duration) {
        const WAKE_EVERY: Duration = Duration::from_millis(200);
        const REFRESH: Duration = Duration::from_millis(16);
        let mut outstanding = false;
        let mut twice = false;
        let start = Instant::now();
        let end = start + Duration::from_secs(seconds);
        let mut pace = Pace::default();
        let mut drawn: Vec<Instant> = Vec::new();
        let mut next_tick = start;
        let mut asked: Option<Instant> = None;
        let mut last_wake: Option<Instant> = None;
        let mut next_message = start;
        let mut n = 0;
        let mut at = start;
        while at < end {
            if next_message <= at {
                let (picture, alarms) = step(n);
                n += 1;
                next_message += every;
                if old {
                    if last_wake.is_none_or(|w| at.duration_since(w) >= WAKE_EVERY) {
                        last_wake = Some(at);
                        asked = Some(at);
                        twice = true;
                    }
                } else {
                    let when = match pace.step(picture, alarms, at) {
                        Wake::Not => None,
                        Wake::Now => {
                            twice = true;
                            Some(at)
                        }
                        Wake::After(d) => {
                            assert!(d > Duration::ZERO, "a request without delay draws twice");
                            Some(at + d)
                        }
                    };
                    asked = match (asked, when) {
                        (Some(a), Some(w)) => Some(a.min(w)),
                        (a, w) => a.or(w),
                    };
                }
            }
            let due = asked.is_some_and(|a| a <= at) || next_tick <= at;
            if due {
                drawn.push(at);
                pace.painted(at);
                asked = None;
                next_tick = at + tick;
                if std::mem::take(&mut outstanding) {
                } else if std::mem::take(&mut twice) {
                    outstanding = true;
                    asked = Some(at + REFRESH);
                }
            }
            at += Duration::from_millis(1);
        }
        // The first message brings the first warnings with it: its pictures do not count for the gap.
        let settled = start + Duration::from_secs(1);
        let shortest = drawn.windows(2).filter(|w| w[0] >= settled).map(|w| w[1] - w[0]).min().unwrap_or_default();
        (drawn.len(), shortest)
    }

    const TICK: Duration = Duration::from_millis(120);
    const TWENTY_A_SECOND: Duration = Duration::from_millis(50);

    #[test]
    fn values_that_change_with_every_message_draw_at_most_ten_pictures_a_second() {
        let (before, shortest_before) = pictures(10, TICK, TWENTY_A_SECOND, true, |n| (n, 0));
        let (after, shortest_after) = pictures(10, TICK, TWENTY_A_SECOND, false, |n| (n, 0));
        eprintln!(
            "pictures in 10 s at 20 messages/s, values changing: before {before} (shortest gap {shortest_before:?}), after {after} (shortest gap {shortest_after:?})"
        );
        assert!(after <= 10 * 10 + 1, "{after} pictures in 10 s");
        assert!(shortest_after >= GAP, "two pictures {shortest_after:?} apart");
        assert!(after < before, "{after} pictures after, {before} before");
    }

    #[test]
    fn values_that_do_not_change_draw_no_picture_of_their_own() {
        let (alone, _) = pictures(10, TICK, Duration::from_secs(3600), false, |_| (7, 0));
        let (with, _) = pictures(10, TICK, TWENTY_A_SECOND, false, |_| (7, 0));
        eprintln!("pictures in 10 s, nothing shown changing: without messages {alone}, with 20 messages/s {with}");
        assert_eq!(with, alone, "the messages added pictures");
    }

    #[test]
    fn a_warning_draws_at_once() {
        let mut pace = Pace::default();
        let now = Instant::now();
        pace.painted(now);
        assert_eq!(pace.step(1, 1, now), Wake::Now, "the first message");
        let later = now + Duration::from_millis(5);
        assert_eq!(pace.step(2, 1, later), Wake::After(GAP - Duration::from_millis(5)), "a value: after the gap");
        assert_eq!(pace.step(2, 1, later), Wake::Not, "nothing new");
        assert_eq!(pace.step(2, 9, later), Wake::Now, "a warning came: at once");
        assert_eq!(pace.step(2, 1, later), Wake::Now, "and when it goes");
    }

    #[test]
    fn a_value_long_after_the_last_picture_draws_at_once() {
        let mut pace = Pace::default();
        let now = Instant::now();
        pace.step(1, 1, now);
        pace.painted(now);
        assert_eq!(pace.step(2, 1, now + Duration::from_secs(1)), Wake::After(LEAST));
    }

    #[test]
    fn the_hashes_follow_what_the_overlay_shows() {
        use versekit_core::telemetry::sample;
        let now = Instant::now();
        let mut state = State::default();
        for message in sample::flying() {
            state.take(&message, now);
        }
        let board = versekit_core::telemetry::board::Board::default();
        let mut shown = Shown { board: Some((board, 0)), ..Shown::default() };
        let first = picture(&shown, &state, now);
        assert_eq!(picture(&shown, &state, now), first, "the same values, the same picture");
        shown.compass = true;
        assert_ne!(picture(&shown, &state, now), first, "the compass is part of it");
        shown.board = None;
        shown.compass = false;
        shown.every = true;
        let counted = picture(&shown, &state, now);
        state.take(&sample::flying()[0], now);
        assert_ne!(picture(&shown, &state, now), counted, "the Stream Deck takes every message");
        let limits = Limits::default();
        let calm = alarms(&limits, &state, now);
        assert_eq!(alarms(&limits, &state, now), calm);
    }
}
