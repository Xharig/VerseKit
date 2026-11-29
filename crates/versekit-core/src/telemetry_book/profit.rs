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
                        && !matches!(b.kind, Booking::Opening | Booking::Check)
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
