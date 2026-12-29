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

//! The pulse key: the number and a curve of the last seconds of heartbeats, running from right to left. Every beat
//! stands where its moment is, so a higher pulse draws more beats, closer together and higher.

use std::fmt::Write as _;

use super::{Ctx, GROUND, O, R, W, head, key, num, text};

/// The line between two beats, and the ends of the curve.
const BASE: f64 = 115.0;
const LEFT: f64 = 14.0;
const RIGHT: f64 = 130.0;
/// Units the curve moves in a second: it shows 2.4 seconds.
const SPEED: f64 = 48.0;
/// Where a beat of this moment stands: past the right end by the lead-in of a beat, so a beat that is drawn has
/// happened.
const NOW: f64 = RIGHT + 11.0;
/// The distance of two beats from which on a beat has its full width.
const FULL_WIDTH: f64 = 26.0;
/// The pulse the curve draws at most.
const MOST: f64 = 240.0;
/// How long a change of the pulse is remembered, in seconds.
const MEMORY: f64 = 6.0;

/// The shape of a beat left and right of its tip: units from the tip, height as a share of the tip.
const LEAD: [(f64, f64); 4] = [(-11.0, 0.0), (-8.0, 0.14), (-5.0, 0.0), (-3.0, -0.12)];
const TAIL: [(f64, f64); 4] = [(3.0, -0.4), (5.0, 0.0), (9.0, 0.22), (13.0, 0.0)];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pace {
    /// The second it began.
    from: f64,
    /// The beats counted until then.
    count: f64,
    /// Beats per minute from then on.
    rate: f64,
}

/// The heartbeats counted on and on: a change of the pulse changes when the next beats come, never those that were.
#[derive(Clone, Debug, PartialEq)]
pub struct Beats {
    paces: Vec<Pace>,
}

fn drawn_rate(pulse: f64) -> f64 {
    if pulse > 0.0 { pulse.min(MOST) } else { 0.0 }
}

impl Beats {
    /// A pulse that has always been `pulse`.
    pub fn steady(pulse: f64) -> Beats {
        Beats { paces: vec![Pace { from: 0.0, count: 0.0, rate: drawn_rate(pulse) }] }
    }

    /// The pulse is `pulse` from the second `now` on.
    pub fn set(&mut self, now: f64, pulse: f64) {
        let rate = drawn_rate(pulse);
        let Some(last) = self.paces.last().copied() else { return };
        if last.rate == rate {
            return;
        }
        let count = last.count + (now - last.from) * last.rate / 60.0;
        self.paces.push(Pace { from: now, count, rate });
        while self.paces.len() > 1 && self.paces[1].from < now - MEMORY {
            self.paces.remove(0);
        }
    }

    /// The beats of the last [`MEMORY`] seconds and the one to come, oldest first: how many seconds ago each was, and
    /// the pulse it beat at.
    fn recent(&self, now: f64) -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        for (i, pace) in self.paces.iter().enumerate() {
            if pace.rate <= 0.0 {
                continue;
            }
            let period = 60.0 / pace.rate;
            let start = if i == 0 { now - MEMORY } else { pace.from.max(now - MEMORY) };
            let end = self.paces.get(i + 1).map_or(now + period, |next| next.from);
            // A beat on the border of two paces belongs to the later one.
            let mut number = (pace.count + (start - pace.from) / period - 1e-9).ceil();
            loop {
                let at = pace.from + (number - pace.count) * period;
                if at >= end - 1e-9 {
                    break;
                }
                out.push((now - at, pace.rate));
                number += 1.0;
            }
        }
        out
    }
}

/// How far above the line the tip of a beat stands.
fn height(rate: f64) -> f64 {
    18.0 + 14.0 * ((rate - 50.0) / 110.0).clamp(0.0, 1.0)
}

/// The corners of the curve at the second `now`, from [`LEFT`] to [`RIGHT`].
fn corners_of(beats: &Beats, now: f64) -> Vec<(f64, f64)> {
    let recent = beats.recent(now);
    let tips: Vec<f64> = recent.iter().map(|(age, _)| NOW - age * SPEED).collect();
    // Beats that stand close are drawn narrower, so that one never runs into the next.
    let width = |a: usize, b: usize| ((tips[b] - tips[a]) / FULL_WIDTH).min(1.0);
    let mut all: Vec<(f64, f64)> = Vec::new();
    for (i, (_, rate)) in recent.iter().enumerate() {
        let before = if i > 0 { width(i - 1, i) } else { 1.0 };
        let after = if i + 1 < tips.len() { width(i, i + 1) } else { 1.0 };
        let lead = LEAD.iter().map(|(dx, share)| (dx * before, *share));
        let tail = TAIL.iter().map(|(dx, share)| (dx * after, *share));
        let corners = lead.chain([(0.0, 1.0)]).chain(tail);
        all.extend(corners.map(|(dx, share)| (tips[i] + dx, BASE - share * height(*rate))));
    }
    // The height of the curve at an end of the key.
    let at = |x: f64| {
        let next = all.partition_point(|p| p.0 < x);
        match (next.checked_sub(1).map(|i| all[i]), all.get(next)) {
            (Some(a), Some(b)) if b.0 > a.0 => a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0),
            (Some(a), Some(_)) => a.1,
            _ => BASE,
        }
    };
    let mut out = vec![(LEFT, at(LEFT))];
    out.extend(all.iter().copied().filter(|p| p.0 > LEFT && p.0 < RIGHT));
    out.push((RIGHT, at(RIGHT)));
    out
}

/// `puls`: the pulse with the curve of its beats at the moment of `ctx`.
pub fn pulse_key(ctx: &Ctx, v: f64, beats: &Beats) -> String {
    let short = |n: f64| num((n * 100.0).round() / 100.0);
    let mut p = String::new();
    for (x, y) in corners_of(beats, ctx.t / 10.0) {
        let _ = write!(p, "{}{} {}", if p.is_empty() { "M" } else { "L" }, short(x), short(y));
    }
    let f = if v > 120.0 {
        R
    } else if v > 95.0 {
        O
    } else {
        &ctx.g
    };
    let ink = if f == ctx.g { W } else { f };
    key(
        &(head("Puls")
            + &text(72.0, 76.0, 42.0, ink, &num(v), "middle")
            + &format!(r#"<path d="{p}" fill="none" stroke="{f}" stroke-width="4" stroke-linejoin="round"/>"#)),
        f,
        GROUND,
    )
}
