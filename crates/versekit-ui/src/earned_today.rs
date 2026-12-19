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

//! The line "earned today" of the overlay: what the account history of the finance page says for the period
//! "today", worked out by the same means ([`Ledger`], [`profit::profit`], [`finance::windows`]), with the biggest
//! changes of the day and their reasons for its hint.
//!
//! "Today" is the calendar day of this computer, as on the finance page: a player who plays twice a day sees the
//! whole day, and the number the overlay shows is the one the page shows for "today".

use versekit_core::finance::{self, Ask, Entry, Period};
use versekit_core::language::{Arg, t, tf};
use versekit_core::paths::Paths;
use versekit_core::telemetry_book::profit;

use crate::book_view::{Ledger, reason_text};

/// How many changes the hint names.
pub const POSTS: usize = 3;

/// The money of the day.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Earned {
    /// Income less spending, aUEC.
    pub net: i64,
    /// The biggest changes of the day by their size, each with its reason and its amount with sign.
    pub posts: Vec<(String, i64)>,
}

impl Earned {
    /// The line: the sum with its sign, in green or red by the caller.
    pub fn line(&self) -> String {
        tf("ov_heute_verdient", &[("0", Arg::from(crate::finance_page::signed(self.net as f64)))])
    }

    /// The hint: the biggest changes of the day, one per line; without one, that nothing was booked yet.
    pub fn hint(&self) -> String {
        if self.posts.is_empty() {
            return t("ov_heute_verdient_nichts");
        }
        let mut text = t("ov_heute_verdient_posten");
        for (reason, amount) in &self.posts {
            text.push('\n');
            text.push_str(&format!("{}  {reason}", crate::finance_page::signed(*amount as f64)));
        }
        text
    }
}

/// The money of the calendar day of `now` in `ledger`: nought without posts while the day has no change of the
/// balance (the line stands as long as its switch is on); `None` only if the day cannot be worked out.
/// `offset` is the time zone ([`finance::local_offset`]), `booking_text` what a booking is called.
pub fn of(
    ledger: &Ledger,
    now: i64,
    offset: &dyn Fn(i64) -> i64,
    booking_text: &dyn Fn(&Entry) -> String,
) -> Option<Earned> {
    let ask = Ask { period: Period::Today, now, sessions: &[], custom: None };
    let (window, _, _) = finance::windows(&ask, offset)?;
    let changes = &ledger.book.changes;
    let mut inside: Vec<usize> =
        (0..changes.len()).filter(|i| !changes[*i].gap && window.contains(changes[*i].at)).collect();
    let net = profit::profit(&ledger.book, window.from, window.to).net();
    inside.sort_by_key(|i| std::cmp::Reverse(changes[*i].delta().abs()));
    let posts =
        inside.into_iter().take(POSTS).map(|i| (reason_text(ledger, i, booking_text), changes[i].delta())).collect();
    Some(Earned { net, posts })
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
    let data = crate::finance_page::Data::load(paths);
    Money {
        earned: of(&data.ledger, now, &finance::local_offset, &crate::finance_page::booking_text),
        account: data.account.balance(),
    }
}

/// The line "balance according to the log": the balance of the account of the finance page, the number covered in
/// the streamer mode.
pub fn account_line(balance: f64, lang: versekit_core::language::Lang, covered: bool) -> String {
    let shown =
        if covered { versekit_core::streamer::placeholder() } else { versekit_core::formats::money(lang, balance) };
    versekit_core::language::tf_in(lang, "ov_kontostand_log", &[("0", Arg::from(shown))])
}

#[cfg(test)]
mod tests {
    use versekit_core::language::{Choice, set_thread_language};
    use versekit_core::telemetry_book::{Book, Change, Session};

    use super::*;

    const DAY: i64 = 86_400;

    fn change(at: i64, from: i64, to: i64, gap: bool) -> Change {
        Change { at, from, to, session: at, gap }
    }

    /// A day in UTC: three changes of today, one of yesterday, one made while nothing was read.
    fn ledger(today: i64) -> Ledger {
        let mut book = Book::default();
        book.sessions.push(Session {
            start: today,
            end: today + 7200,
            balance_start: Some(1_000),
            balance_end: None,
            active: vec![(today, today + 7200)],
        });
        book.changes = vec![
            change(today - 600, 0, 1_000, false),
            change(today + 60, 1_000, 301_000, false),
            change(today + 120, 301_000, 257_648, false),
            change(today + 180, 257_648, 247_648, false),
            change(today + 240, 247_648, 248_313, false),
            change(today + 300, 248_313, 999_999, true),
        ];
        Ledger::new(book, Vec::new())
    }

    #[test]
    fn today_is_the_sum_the_finance_page_counts_with_the_three_biggest_changes() {
        set_thread_language(Choice::De);
        let today = 1_800_000_000 - 1_800_000_000 % DAY;
        let ledger = ledger(today);
        let utc = |_: i64| 0;
        let booking = |_: &Entry| String::new();
        let earned = of(&ledger, today + 3600, &utc, &booking).expect("the day has changes");
        // The same sum as the finance page for the period "today": yesterday and the gap do not count.
        assert_eq!(earned.net, profit::profit(&ledger.book, today, today + 3601).net());
        assert_eq!(earned.net, 300_000 - 43_352 - 10_000 + 665);
        assert_eq!(
            earned.posts.iter().map(|(_, amount)| *amount).collect::<Vec<_>>(),
            vec![300_000, -43_352, -10_000],
            "the biggest first, the small one and the gap left out"
        );
        assert!(
            earned.posts.iter().all(|(reason, _)| reason == &t("tb_g_unbekannt")),
            "the reason of the account history"
        );
        assert!(
            earned.line().contains("+247.313")
                && earned.line().starts_with(&t("ov_heute_verdient").replace(" {0}", ""))
        );
        assert_eq!(earned.hint().lines().count(), 1 + POSTS);
        // The next day has no booking yet: the line stands with nought, its hint says why.
        let empty = of(&ledger, today + DAY + 60, &utc, &booking).expect("the line stands without a booking");
        assert_eq!(empty, Earned::default());
        assert_eq!(empty.line(), "Heute verdient: 0 aUEC");
        assert_eq!(empty.hint(), "Heute noch nichts gebucht.");
        // An account history with nothing at all, and the same in English.
        set_thread_language(Choice::En);
        let none = of(&Ledger::default(), today + 3600, &utc, &booking).expect("also without any history");
        assert_eq!(none.hint(), "Nothing booked today yet.");
        assert!(none.line().starts_with("Earned today: 0"));
        set_thread_language(Choice::Auto);
    }
}
