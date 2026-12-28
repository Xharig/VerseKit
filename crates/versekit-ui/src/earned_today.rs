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

//! The line "earned today" of the overlay: the result of today of the finance page ([`finance::today_totals`]) and,
//! for its hint, the biggest of the lines this result is the sum of ([`finance::result_lines`]). With the game
//! telemetry or without it.
//!
//! "Today" is the calendar day of this computer, as on the finance page: a player who plays twice a day sees the
//! whole day.

use versekit_core::finance::{self, Ask, Booking, Entry, Period, Window};
use versekit_core::language::{self, Arg, t, tf};
use versekit_core::paths::Paths;

use crate::book_view::probable_text;
use crate::finance_page::{Data, booking_text};

/// How many lines the hint names.
pub const POSTS: usize = 3;

/// The money of the day.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Earned {
    /// The result of today, aUEC.
    pub net: i64,
    /// The result is only about right ([`finance::Totals::result_is_rough`]).
    pub rough: bool,
    /// The biggest lines of the result by their size, each with its reason and its amount with sign.
    pub posts: Vec<(String, i64)>,
    /// Something was booked today, whether it counts into the result or not.
    pub booked: bool,
}

impl Earned {
    /// The line: the result as the finance page writes it, in green or red by the caller.
    pub fn line(&self) -> String {
        let shown = crate::finance_page::result_text(language::current(), self.net as f64, self.rough);
        tf("ov_heute_verdient", &[("0", Arg::from(shown))])
    }

    /// The hint: the biggest lines of the result, one per line; without one, that nothing was booked yet, or that
    /// nothing booked counts into the result.
    pub fn hint(&self) -> String {
        if self.posts.is_empty() {
            return t(if self.booked { "ov_heute_verdient_ohne" } else { "ov_heute_verdient_nichts" });
        }
        let mut text = t("ov_heute_verdient_posten");
        for (reason, amount) in &self.posts {
            text.push('\n');
            text.push_str(&format!("{}  {reason}", crate::finance_page::signed(*amount as f64)));
        }
        text
    }
}

/// What a line of the result is called: the ship brought out that probably explains a change only the telemetry
/// shows, else what the statement calls the booking.
fn reason(data: &Data, entry: &Entry) -> String {
    let guess = (entry.kind == Booking::TelemetryOther)
        .then(|| {
            let changes = &data.ledger.book.changes;
            (0..changes.len()).find(|i| {
                data.ledger.reasons.get(*i).copied().flatten().is_none()
                    && changes[*i].delta() as f64 == entry.amount
                    && (changes[*i].at - entry.time).abs() <= versekit_core::telemetry_book::profit::TOLERANCE
            })
        })
        .flatten()
        .and_then(|i| probable_text(&data.ledger, i));
    guess.unwrap_or_else(|| booking_text(entry))
}

/// The money of the calendar day of `now` in `data`: nought without posts while nothing counts into the result (the
/// line stands as long as its switch is on); `None` only if the day cannot be worked out. `offset` is the time zone
/// ([`finance::local_offset`]).
pub fn of(data: &Data, now: i64, offset: &dyn Fn(i64) -> i64) -> Option<Earned> {
    let ask = Ask { period: Period::Today, now, sessions: &[], custom: None };
    let (window, _, _): (Window, _, _) = finance::windows(&ask, offset)?;
    let totals = finance::today_totals(now, offset, &data.sessions, &data.contracts, &data.account.entries)?;
    let mut lines = finance::result_lines(&data.bookings, &data.account.entries, window);
    lines.sort_by(|a, b| b.amount.abs().total_cmp(&a.amount.abs()));
    let posts = lines.iter().take(POSTS).map(|e| (reason(data, e), e.amount.round() as i64)).collect();
    let booked = data.bookings.iter().any(|e| window.contains(e.time))
        || data
            .account
            .entries
            .iter()
            .any(|e| !matches!(e.kind, Booking::Opening | Booking::TelemetryOpening) && window.contains(e.time));
    Some(Earned { net: totals.result().round() as i64, rough: totals.result_is_rough(), posts, booked })
}

/// What the files of the data folder say about the money, as the finance page reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Money {
    /// The money of today; `None` only if the day cannot be worked out.
    pub earned: Option<Earned>,
    /// The balance of the account the finance page shows (worked out from the Game.log after the player entered
    /// a balance once); `None` while none was entered.
    pub account: Option<f64>,
}

/// The money from the files of the data folder, as the finance page reads them.
pub fn load(paths: &Paths, now: i64) -> Money {
    let data = Data::load(paths);
    Money { earned: of(&data, now, &finance::local_offset), account: data.account.balance() }
}

/// The line "balance according to the log": the balance of the account of the finance page, the number covered in
/// the streamer mode.
pub fn account_line(balance: f64, lang: versekit_core::language::Lang, covered: bool) -> String {
    let shown =
        if covered { versekit_core::streamer::placeholder() } else { versekit_core::formats::money(lang, balance) };
    versekit_core::language::tf_in(lang, "ov_kontostand_log", &[("0", Arg::from(shown))])
}
