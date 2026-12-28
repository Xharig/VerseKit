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

//! Enters the balance of the game telemetry into the account (`versekit_core::finance::telemetry`), in a thread of
//! its own beside the book of the telemetry, so reading the logs holds nothing up.

use std::sync::mpsc;

use versekit_core::finance::{self, telemetry};
use versekit_core::logsource::LogSource;
use versekit_core::mission_scan::MissionScan;
use versekit_core::paths::Paths;
use versekit_core::telemetry_book::service::Balance;
use versekit_core::{contract_rewards, errors, mission_log, stock_journal, writeguard};

/// Keeps the change that led to the balance and enters it where the setting is on, the game of the followed channel writes its log (a balance of another
/// channel, as of the PTU, is not taken) and the account shows another one. Whether a count was written.
pub fn enter(paths: &Paths, change: telemetry::Change, now: i64) -> bool {
    if !paths.setting_bool(telemetry::SETTING, true) {
        return false;
    }
    let Some(log) = paths.game_log(None) else { return false };
    let age = std::fs::metadata(&log).and_then(|m| m.modified()).ok().and_then(|at| at.elapsed().ok());
    if age.is_none_or(|age| age.as_secs_f64() > mission_log::GAME_IDLE_SEC) {
        return false;
    }
    // The log first: what it explains must not come twice.
    let sessions = if stock_journal::enabled(paths) {
        let source = LogSource::new(paths, LogSource::sources_of(paths));
        stock_journal::catch_up(&source, &[log]);
        stock_journal::sessions(&stock_journal::load(paths))
    } else {
        Vec::new()
    };
    // The contracts as well: one handed in just now explains the change, and the page of the mission log may not have
    // been open since.
    if let Err(e) = MissionScan::new(&LogSource::new(paths, LogSource::sources_of(paths))).catch_up_log() {
        errors::record("finanzen.auftragslog_nachlese", &e);
    }
    let contracts = crate::statistics_page::completed_contracts(
        &mission_log::load_own(paths),
        &contract_rewards::Rewards::load_kept(paths),
    );
    let mut steps = telemetry::steps(paths);
    if let Some(step) = change.step {
        steps.push(step);
        telemetry::save_steps(paths, &steps);
    }
    let mut counts = finance::counts(paths);
    let Some(found) = telemetry::adopt(&counts, &steps, change.balance, now, &sessions, &contracts) else {
        return false;
    };
    counts.push(found);
    finance::save_counts(paths, &counts)
}

/// What the book of the telemetry tells the balance to.
pub fn listener(paths: &Paths) -> Balance {
    let own = Paths::new(paths.host.clone());
    let (send, receive) = mpsc::channel::<(telemetry::Change, i64)>();
    let guard = writeguard::state();
    // Without the thread the balance is entered by hand, as before.
    let _ = std::thread::Builder::new().name("kontostand".into()).spawn(move || {
        writeguard::adopt(&guard);
        for (change, at) in receive {
            enter(&own, change, at);
        }
    });
    let mut watch = telemetry::Watch::default();
    Box::new(move |balance, at| {
        if let Some(change) = watch.step(balance, at) {
            let _ = send.send((change, at));
        }
    })
}
