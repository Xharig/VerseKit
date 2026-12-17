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

//! The balance of the game telemetry in the account: once it stands still and differs from the computed balance,
//! it is entered like a balance the player typed, marked with its source. The log goes first: a change it explains
//! books no check.
//!
//! Every change of the balance seen while it runs is kept as a [`Step`] in [`FILE`]. The account gives it to the
//! booking of the log of that moment when it is built ([`attribute`]), so a booking the log writes late is still found.

use super::{Booking, Contracts, Count, Entry, FORMAT, Namer, account_real, count, line, write_beside};
use crate::jsonio::{self, Map, Value, map_set};
use crate::paths::Paths;
use crate::stock_journal::Session;

/// The setting "Kontostand aus der Telemetrie übernehmen"; on unless the player turned it off.
pub const SETTING: &str = "finanzen_telemetrie";
/// The word of the source in the file.
pub const SOURCE: &str = "telemetrie";
/// How long a balance stands before it is looked at, in seconds: the stream changes at once, the log writes the
/// booking that explains it a little later.
pub const SETTLE: i64 = 10;
/// The file of the changes seen, beside the counts.
pub const FILE: &str = "kontostand-telemetrie.json";
/// How far a booking of the log may lie before or after the change of the balance to belong to it, in seconds.
pub const WINDOW: i64 = 10;

/// A change of the balance the stream showed: the first and the last moment it moved, and what it held before and
/// after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub from: i64,
    pub to: i64,
    pub before: i64,
    pub after: i64,
}

/// A balance that stands, with the change that led to it; the first of a session has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    pub balance: i64,
    pub step: Option<Step>,
}

/// The changes of the file.
pub fn steps(paths: &Paths) -> Vec<Step> {
    let valid = |d: &Value| matches!(d, Value::Object(_));
    let Some(Value::Object(map)) = jsonio::load_json(&paths.app_file(FILE), Some(&valid), "finance.steps") else {
        return Vec::new();
    };
    let Some(Value::Array(list)) = map.iter().find(|(key, _)| key == "schritte").map(|(_, v)| v) else {
        return Vec::new();
    };
    let number = |value: &Value, key: &str| match value.get(key) {
        Some(Value::Int(text)) => text.parse::<i64>().ok(),
        _ => None,
    };
    list.iter()
        .filter_map(|v| {
            Some(Step {
                from: number(v, "von")?,
                to: number(v, "bis")?,
                before: number(v, "vorher")?,
                after: number(v, "nachher")?,
            })
        })
        .collect()
}

/// Writes the changes; false when the file could not be written.
pub fn save_steps(paths: &Paths, steps: &[Step]) -> bool {
    let list = steps.iter().map(|s| {
        Value::Object(vec![
            ("von".into(), Value::int(s.from)),
            ("bis".into(), Value::int(s.to)),
            ("vorher".into(), Value::int(s.before)),
            ("nachher".into(), Value::int(s.after)),
        ])
    });
    let mut data: Map = Vec::new();
    map_set(&mut data, "schritte", Value::Array(list.collect()));
    write_beside(paths, FILE, &mut data, FORMAT, "finance.save_steps")
}

/// Gives every change after `after` to the bookings of its moment, each booking to one change only:
///
/// - one booking whose direction fits (a shared contract: money coming in) gets the amount of the change;
/// - none, or one of the other direction: a line "other" with the change;
/// - several: they stay; where their sum is not the change, the rest is a check at that moment.
pub(super) fn attribute(lines: &mut Vec<Entry>, steps: &[Step], after: i64) {
    let mut steps: Vec<Step> = steps.iter().filter(|s| s.from > after).copied().collect();
    steps.sort_by_key(|s| s.from);
    let mut taken = vec![false; lines.len()];
    let mut added = Vec::new();
    for step in steps {
        let delta = (step.after - step.before) as f64;
        let near: Vec<usize> = (0..lines.len())
            .filter(|&i| !taken[i] && lines[i].time >= step.from - WINDOW && lines[i].time <= step.to + WINDOW)
            .collect();
        for &i in &near {
            taken[i] = true;
        }
        match near.as_slice() {
            [] => added.push(line(step.to, Booking::TelemetryOther, delta)),
            &[i] => {
                let entry = &mut lines[i];
                let fits = if entry.kind == Booking::ContractShared {
                    delta > 0.0
                } else {
                    entry.amount * delta > 0.0
                };
                if !fits {
                    taken[i] = false;
                    added.push(line(step.to, Booking::TelemetryOther, delta));
                } else if (entry.amount - delta).abs() >= 1.0 {
                    entry.expected = entry.expected.or(Some(entry.amount));
                    entry.amount = delta;
                    entry.real = true;
                    entry.approx = false;
                }
            }
            several => {
                let rest = delta - several.iter().map(|&i| lines[i].amount).sum::<f64>();
                if rest.abs() >= 1.0 {
                    added.push(line(step.to, Booking::TelemetryCheck, rest));
                }
            }
        }
    }
    lines.append(&mut added);
    lines.sort_by_key(|entry| entry.time);
}

/// Waits for the balance of the stream to stand still.
#[derive(Clone, Debug, Default)]
pub struct Watch {
    /// The balance last seen and since when.
    value: Option<(i64, i64)>,
    /// The balance last handed on.
    done: Option<i64>,
    /// When the balance first moved away from it.
    moved: Option<i64>,
}

impl Watch {
    /// The balance the stream shows at `at` (`None` while it shows none). Gives it once, when it has stood for
    /// [`SETTLE`]: the first of a session and every change.
    pub fn step(&mut self, balance: Option<i64>, at: i64) -> Option<Change> {
        let Some(now) = balance else {
            *self = Watch::default();
            return None;
        };
        match self.value {
            Some((value, since)) if value == now => {
                if at - since < SETTLE {
                    return None;
                }
                let moved = self.moved.take();
                if self.done == Some(now) {
                    return None;
                }
                let step = self.done.zip(moved).map(|(before, from)| Step { from, to: since, before, after: now });
                self.done = Some(now);
                Some(Change { balance: now, step })
            }
            _ => {
                self.value = Some((now, at));
                if self.done.is_some() {
                    self.moved.get_or_insert(at);
                }
                None
            }
        }
    }
}

/// The count to add for the `balance` of the telemetry at `now`; `None` where the account already shows it. Without
/// a count before it is the opening balance.
pub fn adopt(
    counts: &[Count],
    steps: &[Step],
    balance: i64,
    now: i64,
    sessions: &[Session],
    contracts: Contracts<'_>,
) -> Option<Count> {
    let namer = Namer { item: &|_, _| None, place: &|_| None };
    let computed = account_real(counts, steps, sessions, contracts, &namer).balance();
    if computed.is_some_and(|computed| (computed - balance as f64).abs() < 1.0) {
        return None;
    }
    let newest = counts.iter().max_by_key(|c| c.time);
    Some(Count { telemetry: true, ..count(newest, balance, now, sessions) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finance::{Contract, account, account_with};
    use crate::contract_rewards::Reward;
    use crate::jsonio::Value;

    fn typed(balance: i64, time: i64) -> Count {
        count(None, balance, time, &[])
    }

    fn paid(time: i64, amount: i64) -> Contract {
        Contract { time, name: "Made up".into(), reward: Some(Reward { amount, approx: false }), taken: 0, cost: None, shared: false }
    }

    fn step(at: i64, before: i64, after: i64) -> Step {
        Step { from: at, to: at, before, after }
    }

    fn lines_of(steps: &[Step], contracts: &[Contract]) -> Vec<(Booking, f64, f64)> {
        let counts = [Count { time: 100, balance: 1_000, logged: None, unseen: None, requested: 0.0, telemetry: false }];
        let namer = Namer { item: &|_, _| None, place: &|_| None };
        let account = account_real(&counts, steps, &[], contracts, &namer);
        account.entries.iter().skip(1).map(|e| (e.kind, e.amount, e.balance)).collect()
    }

    #[test]
    fn the_one_booking_of_the_moment_gets_the_real_amount() {
        let contracts = [paid(200, 900)];
        assert_eq!(lines_of(&[step(205, 1_000, 1_450)], &contracts), vec![(Booking::ContractDone, 450.0, 1_450.0)]);
        let shared = [Contract { shared: true, ..paid(200, 900) }];
        assert_eq!(lines_of(&[step(205, 1_000, 1_300)], &shared), vec![(Booking::ContractShared, 300.0, 1_300.0)]);
    }

    #[test]
    fn goods_bought_at_a_terminal_explain_the_fall_of_the_balance() {
        let bought = crate::stock_journal::Deal {
            time: 200,
            class: String::new(),
            guid: "g".into(),
            quantity: 4,
            price_total: 115_710.0,
            place: None,
            shop: "SCShop".into(),
            proof: crate::stock_journal::Proof::Requested,
        };
        let session = Session {
            start: 0,
            purchases: vec![bought],
            sales: Vec::new(),
            movements: Vec::new(),
            transfers: Vec::new(),
            awards: Vec::new(),
        };
        let counts = [Count { time: 100, balance: 200_000, logged: None, unseen: None, requested: 0.0, telemetry: false }];
        let namer = Namer { item: &|_, _| None, place: &|_| None };
        let account = account_real(&counts, &[step(205, 200_000, 84_290)], &[session], &[], &namer);
        let lines: Vec<(Booking, f64)> = account.entries.iter().skip(1).map(|e| (e.kind, e.amount)).collect();
        assert_eq!(lines, vec![(Booking::GoodsBought, -115_710.0)]);
    }

    #[test]
    fn a_change_with_no_booking_of_its_moment_is_a_line_of_its_own() {
        let other = (Booking::TelemetryOther, -70.0, 930.0);
        assert_eq!(lines_of(&[step(500, 1_000, 930)], &[]), vec![other]);
        // Money going out belongs to no money coming in.
        assert_eq!(
            lines_of(&[step(205, 1_000, 930)], &[paid(200, 900)]),
            vec![(Booking::ContractDone, 900.0, 1_900.0), (Booking::TelemetryOther, -70.0, 1_830.0)]
        );
    }

    #[test]
    fn several_bookings_of_a_moment_stay_and_the_rest_is_a_check() {
        let contracts = [paid(200, 900), paid(203, 100)];
        let both = vec![(Booking::ContractDone, 900.0, 1_900.0), (Booking::ContractDone, 100.0, 2_000.0)];
        assert_eq!(lines_of(&[step(205, 1_000, 2_000)], &contracts), both);
        let mut short = both;
        short.push((Booking::TelemetryCheck, -400.0, 1_600.0));
        assert_eq!(lines_of(&[step(205, 1_000, 1_600)], &contracts), short);
    }

    #[test]
    fn the_real_amount_is_still_there_after_a_restart() {
        let dir = crate::testdir::Dir::new("telemetrie-schritte");
        let root = dir.path();
        let paths = Paths::new(crate::paths::Host::new(
            crate::pypath::Flavor::native(),
            &[(crate::envvars::ENV_HOME, root.to_str().expect("path"))],
            "/",
        ));
        assert!(steps(&paths).is_empty(), "no file, no change");
        assert!(save_steps(&paths, &[step(205, 1_000, 1_450)]));
        let read = steps(&paths);
        assert_eq!(lines_of(&read, &[paid(200, 900)]), vec![(Booking::ContractDone, 450.0, 1_450.0)]);
    }

    #[test]
    fn a_difference_becomes_a_check_of_the_telemetry() {
        let mut counts = vec![typed(29_800_000, 100)];
        let found = adopt(&counts, &[], 27_000_000, 200, &[], &[]).expect("differs");
        assert!(found.telemetry);
        counts.push(found);
        let namer = Namer { item: &|_, _| None, place: &|_| None };
        let lines = account(&counts, &[], &namer).entries;
        assert_eq!((lines[1].kind, lines[1].amount, lines[1].balance), (Booking::TelemetryCheck, -2_800_000.0, 27_000_000.0));
        assert_eq!(adopt(&counts, &[], 27_000_000, 300, &[], &[]), None, "now it is shown");
        let first = adopt(&[], &[], 5_000, 100, &[], &[]).expect("an opening");
        assert_eq!(account(&[first], &[], &namer).entries[0].kind, Booking::TelemetryOpening);
    }

    #[test]
    fn what_the_log_explains_books_no_check() {
        let counts = vec![typed(1_000_000, 100)];
        let contracts = [paid(150, 50_000)];
        assert_eq!(adopt(&counts, &[], 1_050_000, 170, &[], &contracts), None);
        // The log wrote it only after the telemetry was taken: the check of nothing is not shown.
        let mut counts = counts;
        counts.push(adopt(&counts, &[], 1_050_000, 170, &[], &[]).expect("not logged yet"));
        let namer = Namer { item: &|_, _| None, place: &|_| None };
        let lines = account_with(&counts, &[], &contracts, &namer).entries;
        let kinds: Vec<Booking> = lines.iter().map(|l| l.kind).collect();
        assert_eq!(kinds, [Booking::Opening, Booking::ContractDone]);
    }

    #[test]
    fn a_balance_is_handed_on_once_after_it_stood_still() {
        let mut watch = Watch::default();
        assert_eq!(watch.step(Some(5), 0), None);
        assert_eq!(watch.step(Some(5), SETTLE - 1), None);
        assert_eq!(watch.step(Some(7), SETTLE), None, "changed: the wait starts anew");
        assert_eq!(watch.step(Some(7), 2 * SETTLE - 1), None);
        let first = watch.step(Some(7), 2 * SETTLE).expect("stood");
        assert_eq!((first.balance, first.step), (7, None), "the first of a session is no change");
        assert_eq!(watch.step(Some(7), 9 * SETTLE), None, "only once");
        assert_eq!(watch.step(None, 10 * SETTLE), None);
        assert_eq!(watch.step(Some(7), 11 * SETTLE), None);
        assert_eq!(watch.step(Some(7), 12 * SETTLE).map(|c| c.balance), Some(7), "again at the next session");
        // Two moves before it stands are one change, from the first move to the last.
        let at = 13 * SETTLE;
        assert_eq!(watch.step(Some(9), at), None);
        assert_eq!(watch.step(Some(4), at + 2), None);
        let change = watch.step(Some(4), at + 2 + SETTLE).expect("stood");
        assert_eq!(change.step, Some(Step { from: at, to: at + 2, before: 7, after: 4 }));
    }

    #[test]
    fn the_source_is_kept_and_an_old_file_stays_readable() {
        let found = adopt(&[], &[], 5, 100, &[], &[]).expect("new");
        assert_eq!(Count::from_value(&found.to_value()), Some(found));
        let old = Value::Object(vec![("zeit".into(), Value::int(100)), ("stand".into(), Value::int(5))]);
        assert!(!Count::from_value(&old).expect("readable").telemetry);
    }
}
