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

//! The account statement and the profit per hour out of the changes of the balance.
//!
//! A change of the balance gets the reason of the booking of the `Game.log` that has the same amount within
//! [`TOLERANCE`] seconds; each booking explains one change at most. A change without such a booking has no reason:
//! the game also pays and takes money the log does not show (repairs, fuel, fines), and none of it is guessed.
//!
//! The profit per hour is worked out per session: the change of the balance in the session over the time in
//! which a balance was read.

use super::{Book, Change};
use crate::finance::{self, Booking, Entry};

/// How far the time of a booking may be from the change of the balance, in seconds.
pub const TOLERANCE: i64 = 30;

/// For each change of the balance the index of the booking that explains it.
pub fn explain(changes: &[Change], bookings: &[Entry]) -> Vec<Option<usize>> {
    let mut used = vec![false; bookings.len()];
    changes
        .iter()
        .map(|change| {
            if change.gap {
                return None;
            }
            let delta = change.delta() as f64;
            let found = bookings
                .iter()
                .enumerate()
                .filter(|(i, b)| {
                    !used[*i]
                        && !matches!(
                            b.kind,
                            Booking::Opening | Booking::Check | Booking::TelemetryOpening | Booking::TelemetryCheck
                        )
                        && (b.amount - delta).abs() < 1.5
                        && (b.time - change.at).abs() <= TOLERANCE
                })
                .min_by_key(|(_, b)| (b.time - change.at).abs())
                .map(|(i, _)| i)?;
            used[found] = true;
            Some(found)
        })
        .collect()
}

/// The money of a stretch of time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profit {
    /// Seconds in the game (a balance was read) within the stretch.
    pub active: i64,
    pub income: i64,
    pub spent: i64,
}

impl Profit {
    pub fn net(&self) -> i64 {
        self.income - self.spent
    }

    /// aUEC per hour of play; `None` below the least time ([`finance::MIN_PLAY_SECONDS`]).
    pub fn per_hour(&self) -> Option<f64> {
        finance::per_hour(self.net() as f64, self.active)
    }
}

fn sum<'a>(changes: impl Iterator<Item = &'a Change>) -> (i64, i64) {
    changes.fold((0, 0), |(income, spent), change| {
        let delta = change.delta();
        if delta >= 0 { (income + delta, spent) } else { (income, spent - delta) }
    })
}

/// The money of the changes in `from` (included) to `to` (excluded); changes made while nothing was read do not
/// count.
pub fn profit(book: &Book, from: i64, to: i64) -> Profit {
    let (income, spent) = sum(book.changes.iter().filter(|c| !c.gap && c.at >= from && c.at < to));
    Profit { active: book.active_seconds(from, to), income, spent }
}

/// A session of the game as the log sees it, with the money the telemetry shows in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogSession {
    /// The first stamp of the log.
    pub start: i64,
    /// The time in the game of the session (`spans` within it) and the money of the changes of the balance in it.
    pub profit: Profit,
    /// When the first balance of the session was read; `None` where none was.
    pub balance_from: Option<i64>,
}

impl LogSession {
    /// Whether the balance was read only some time after the start (the money before is not in the figures).
    pub fn late(&self) -> Option<i64> {
        self.balance_from.filter(|from| *from - self.start > LATE)
    }
}

/// How long after the start of a session the first balance may be read without a word of it, in seconds.
pub const LATE: i64 = 120;

/// The sessions of the game, the newest first, each from the start of its log to the start of the next one: the
/// money of the changes of the balance in it, the time in the game from `spans`, and when the first balance was
/// read. A session with no balance read is left out. Without `starts`
/// the connections of the telemetry are the sessions and the time with a balance read is the time in the game.
pub fn per_log_session(book: &Book, starts: &[i64], spans: &[(i64, i64)]) -> Vec<LogSession> {
    if starts.is_empty() {
        return per_session(book)
            .into_iter()
            .map(|(start, _, profit)| LogSession { start, balance_from: first_read(book, start, i64::MAX), profit })
            .collect();
    }
    let mut starts = starts.to_vec();
    starts.sort_unstable();
    starts.dedup();
    let mut out: Vec<LogSession> = starts
        .iter()
        .enumerate()
        .filter_map(|(i, start)| {
            let end = starts.get(i + 1).copied().unwrap_or(i64::MAX);
            let balance_from = first_read(book, *start, end)?;
            let (income, spent) = sum(book.changes.iter().filter(|c| !c.gap && c.at >= *start && c.at < end));
            let window = finance::Window { from: *start, to: end };
            Some(LogSession {
                start: *start,
                profit: Profit { active: finance::play_seconds(spans, window), income, spent },
                balance_from: Some(balance_from),
            })
        })
        .collect();
    out.reverse();
    out
}

/// The first moment a balance was read in a connection of the telemetry that touches `from` (included) to `to`
/// (excluded).
fn first_read(book: &Book, from: i64, to: i64) -> Option<i64> {
    book.sessions
        .iter()
        .filter(|s| s.balance_start.is_some() && s.start < to && s.end > from)
        .map(|s| s.active.first().map_or(s.start, |(a, _)| *a).max(from))
        .min()
}

/// The money of each session as (start, end, profit), the newest first. Sessions in which no balance was read are
/// left out.
pub fn per_session(book: &Book) -> Vec<(i64, i64, Profit)> {
    let mut out: Vec<(i64, i64, Profit)> = book
        .sessions
        .iter()
        .filter(|s| s.active_seconds() > 0 || s.balance_start.is_some())
        .map(|s| {
            let (income, spent) = sum(book.changes.iter().filter(|c| !c.gap && c.session == s.start));
            (s.start, s.end, Profit { active: s.active_seconds(), income, spent })
        })
        .collect();
    out.reverse();
    out
}
