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

//! The period the statistics pages show: the window and the one of the same length before it, and what of the
//! sessions, the periods of play and the contract log lies in a window.
//!
//! ⚠ A session counts in the window its start lies in, with all its counts; a period of play is cut at the borders.

use std::collections::HashMap;

use crate::finance::{DAY, Window, day_start};
use crate::jsonio::Map;
use crate::logsource::OwnHandles;
use crate::logtime::seconds;
use crate::mission_log::{self, get};
use crate::stats_report::Session;

/// The periods the pages offer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Span {
    Week,
    Month,
    Year,
    #[default]
    All,
    Custom,
}

impl Span {
    pub const ALL: [Span; 5] = [Span::Week, Span::Month, Span::Year, Span::All, Span::Custom];

    /// The word of the setting that keeps the choice.
    pub fn word(self) -> &'static str {
        match self {
            Span::Week => "woche",
            Span::Month => "monat",
            Span::Year => "jahr",
            Span::All => "alles",
            Span::Custom => "eigener",
        }
    }

    pub fn from_word(word: &str) -> Option<Span> {
        Span::ALL.into_iter().find(|span| span.word() == word)
    }
}

/// The window of `span` and the one of the same length directly before it; `None` for "all" and while the own
/// period has no days (`custom`: the starts of the first and the last day, both included).
pub fn windows(
    span: Span,
    now: i64,
    custom: Option<(i64, i64)>,
    offset: &dyn Fn(i64) -> i64,
) -> Option<(Window, Window)> {
    let window = match span {
        Span::All => return None,
        Span::Week => Window { from: now - 7 * DAY, to: now + 1 },
        Span::Month => Window { from: now - 30 * DAY, to: now + 1 },
        Span::Year => Window { from: now - 365 * DAY, to: now + 1 },
        Span::Custom => {
            let (first, last) = custom.filter(|(first, last)| first <= last)?;
            // The start of the day after the last one, also across a change of the clock.
            Window { from: first, to: day_start(last + DAY / 2 * 3, offset) }
        }
    };
    let length = match span {
        Span::Custom => window.to - window.from,
        _ => window.to - 1 - window.from,
    };
    Some((window, Window { from: window.from - length, to: window.from }))
}

/// How many days a window is long, a changed clock rounded away.
pub fn days(window: Window) -> i64 {
    (window.to - window.from + DAY / 2).div_euclid(DAY)
}

/// The sessions that start in the window.
pub fn sessions_in(sessions: &[Session], window: Window) -> Vec<Session> {
    sessions.iter().filter(|s| window.contains(s.from)).cloned().collect()
}

/// Periods of play and the session running now.
pub type Played = (Vec<(i64, i64)>, Option<(i64, i64)>);

/// The periods of play of the own account cut to the window, and the session running now cut the same way. A period
/// whose session belongs to another account is left out here, as its start may move by the cut.
pub fn own_spans_in(
    sessions: &[Session],
    spans: &[(i64, i64)],
    running: Option<(i64, i64)>,
    own: &OwnHandles,
    window: Window,
) -> Played {
    let by_start: HashMap<i64, &Session> = sessions.iter().map(|s| (s.from, s)).collect();
    let cut = |(from, to): (i64, i64)| {
        let (from, to) = (from.max(window.from), to.min(window.to));
        (to > from).then_some((from, to))
    };
    let kept = spans
        .iter()
        .filter(|(start, _)| by_start.get(start).is_none_or(|s| own.counts(Some(&s.account))))
        .filter_map(|span| cut(*span))
        .collect();
    (kept, running.and_then(cut))
}

/// The entries of the contract log whose end (or start, without an end) lies in the window, and how many entries
/// carry no readable date at all. Running contracts are no entry of the lists and count in neither.
pub fn log_in(log: &[Map], window: Window) -> (Vec<Map>, usize) {
    let (mut kept, mut undated) = (Vec::new(), 0);
    for entry in log {
        let text = |key: &str| get(entry, key).and_then(|v| v.as_str()).unwrap_or("");
        if text("zustand") == mission_log::RUNNING {
            continue;
        }
        match seconds(text("bis")).or_else(|| seconds(text("wann"))) {
            Some(at) if window.contains(at) => kept.push(entry.clone()),
            Some(_) => {}
            None => undated += 1,
        }
    }
    (kept, undated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonio::Value;

    const NOW: i64 = 1_790_000_000;

    #[test]
    fn the_window_before_is_as_long_and_ends_where_the_window_begins() {
        for (span, length) in [(Span::Week, 7), (Span::Month, 30), (Span::Year, 365)] {
            let (now, before) = windows(span, NOW, None, &|_| 0).expect("a window");
            assert_eq!((now.from, now.to), (NOW - length * DAY, NOW + 1));
            assert_eq!((before.from, before.to), (NOW - 2 * length * DAY, now.from));
            assert_eq!(days(now), length);
        }
        assert_eq!(windows(Span::All, NOW, None, &|_| 0), None);
        assert_eq!(windows(Span::Custom, NOW, None, &|_| 0), None);
        let day = 20_000 * DAY;
        let (own, before) = windows(Span::Custom, NOW, Some((day, day + 2 * DAY)), &|_| 0).expect("three days");
        assert_eq!((own.from, own.to, before.from, days(own)), (day, day + 3 * DAY, day - 3 * DAY, 3));
        assert_eq!(windows(Span::Custom, NOW, Some((day, day - DAY)), &|_| 0), None, "turned around");
    }

    #[test]
    fn periods_of_play_are_cut_and_those_of_strangers_leave() {
        let window = Window { from: 100, to: 200 };
        let sessions = [Session { from: 50, account: "Fremder".into(), ..Session::default() }];
        let own = OwnHandles::default();
        let (all, running) =
            own_spans_in(&sessions, &[(50, 150), (90, 120), (180, 400), (10, 20)], Some((190, 300)), &own, window);
        // Without an own account everyone counts.
        assert_eq!(all, [(100, 150), (100, 120), (180, 200)]);
        assert_eq!(running, Some((190, 200)));
    }

    #[test]
    fn log_entries_without_a_date_are_counted_apart() {
        let entry = |when: &str, state: &str| -> Map {
            vec![("wann".into(), Value::str(when)), ("zustand".into(), Value::str(state))]
        };
        let at = seconds("2026-10-01T10:00:00").expect("stamp");
        let log = [
            entry("2026-10-01T10:00:00", "abgeschlossen"),
            entry("2025-10-01T10:00:00", "abgeschlossen"),
            entry("", "abgeschlossen"),
            entry("", mission_log::RUNNING),
        ];
        let (kept, undated) = log_in(&log, Window { from: at - 10, to: at + 10 });
        assert_eq!((kept.len(), undated), (1, 1));
    }
}
