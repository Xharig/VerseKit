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

use super::*;

const ID: &str = "238f4b37-6f7d-464e-909a-8f4a735b0bb2";

/// A notification as the log writes it.
fn note(time: &str, text: &str, mission: &str) -> String {
    format!(
        "<2026-11-25T{time}.267Z> [Notice] <SHUDEvent_OnNotification> Added notification \"{text}\" [54] to queue. \
         New queue size: 1, MissionId: [{mission}], ObjectiveId: [] [Team_CoreGameplayFeatures][Missions][Comms]\n"
    )
}

fn accept(time: &str) -> String {
    note(time, "Auftrag angenommen:  A Call to Arms: ", ID)
}

fn paid(time: &str, amount: i64) -> String {
    note(time, &format!("{amount} aUEC erhalten: "), NULL_ID)
}

fn log_start(time: &str) -> String {
    format!("<2026-11-25T{time}.945Z> Log started on Wed Nov 25 {time} 2026\n")
}

fn quit(time: &str, reason: &str) -> String {
    format!(
        "<2026-11-25T{time}.222Z> [Notice] <SystemQuit> CSystem::Quit invoked with - cause=30016, reason={reason}, \
         exitCode=0, thread id=39488, main thread id=39488 [Team_Unknown][System]\n"
    )
}

fn tally(counter: &Counter) -> Tally {
    counter.tally("A Call to Arms").expect("pays per kill")
}

fn of(count: u32, amount: i64) -> Tally {
    Tally { count, amount }
}

#[test]
fn payments_are_counted_while_the_contract_runs_and_the_amount_is_read_from_the_line() {
    let mut counter = Counter::default();
    assert!(counter.text(&paid("21:50:00", 500)).is_empty(), "no contract yet");
    let awards = counter.text(&[accept("21:51:51"), paid("21:53:16", 500), paid("21:53:22", 1000)].concat());
    assert_eq!(awards.iter().map(|a| a.amount).collect::<Vec<_>>(), [500, 1000]);
    assert_eq!(tally(&counter), of(2, 1500));
    // The echo and the later steps of the same notification are no payments of their own.
    let echo = "<2026-11-25T21:53:16.268Z>    \"500 aUEC erhalten: \" [54]\n\
        <2026-11-25T21:53:21.305Z> [Notice] <UpdateNotificationItem> Notification \"500 aUEC erhalten: \" [54], Action: Remove\n";
    assert!(counter.text(echo).is_empty());
    // Another contract does not pay per kill.
    assert_eq!(counter.tally("Cargo run"), None);
}

#[test]
fn the_reward_of_a_finished_contract_is_not_a_kill() {
    let mut counter = Counter::default();
    counter.text(&accept("21:51:51"));
    let done = note("21:53:00", "Auftrag abgeschlossen: Cargo run: ", "11111111-2222-3333-4444-555555555555");
    assert!(counter.text(&[done, paid("21:53:00", 60875)].concat()).is_empty());
    assert_eq!(counter.text(&paid("21:53:09", 500)).len(), 1, "later payments count again");
}

#[test]
fn a_payment_with_a_contract_id_or_other_words_is_not_one() {
    let mut counter = Counter::default();
    counter.text(&accept("21:51:51"));
    let tied = note("21:53:00", "500 aUEC erhalten: ", ID);
    let sent = note("21:53:10", "Du hast Pilot gesendet: ", NULL_ID);
    let words = note("21:53:20", "Handel: aUEC erhalten: ", NULL_ID);
    assert!(counter.text(&[tied, sent, words].concat()).is_empty());
}

#[test]
fn the_english_wording_counts_too() {
    let mut counter = Counter::default();
    let taken = note("21:51:51", "Contract Accepted:  A Call to Arms: ", ID);
    let awards = counter.text(&[taken, note("21:53:00", "Awarded 1,500 aUEC: ", NULL_ID)].concat());
    assert_eq!(awards.iter().map(|a| a.amount).collect::<Vec<_>>(), [1500]);
}

#[test]
fn the_count_ends_with_the_contract() {
    let mut counter = Counter::default();
    counter.text(&[accept("21:51:51"), paid("21:53:16", 500)].concat());
    let withdrawn = note("21:54:00", "Auftrag zurückgezogen:  A Call to Arms: ", ID);
    counter.text(&withdrawn);
    assert_eq!(tally(&counter), of(0, 0));
    assert!(counter.text(&paid("21:55:00", 500)).is_empty());
}

#[test]
fn a_regular_end_of_the_game_ends_the_count_and_a_closed_window_or_crash_carries_it_on() {
    let run = |end: &str, restart: &str| {
        let mut counter = Counter::default();
        counter.text(&[log_start("21:50:00"), accept("21:51:51"), paid("21:53:16", 500), end.to_string()].concat());
        counter.text(&[log_start(restart), accept(restart)].concat());
        tally(&counter)
    };
    // Closed by the window and a crash (no line at all): within a quarter of an hour the count goes on.
    assert_eq!(run(&quit("21:55:00", "User closed the application"), "22:05:00"), of(1, 500));
    assert_eq!(run("", "22:00:00"), of(1, 500));
    // Later the game has let the contracts go.
    assert_eq!(run(&quit("21:55:00", "User closed the application"), "22:20:00"), of(0, 0));
    // Left on purpose: the console command, or the way through the main menu.
    assert_eq!(run(&quit("21:55:00", "Quit via console command"), "22:00:00"), of(0, 0));
    let leave = "<2026-11-25T21:55:00.033Z> [Notice] <Channel Disconnected> cause=30016 \
        reason=\"Remote Disconnect - Player requested disconnect\" frame=234769\n";
    assert_eq!(run(leave, "22:00:00"), of(0, 0));
}

#[test]
fn the_wording_of_a_language_file_is_read() {
    let dir = crate::testdir::Dir::new("praemie-worte");
    let ini = dir.path().join("global.ini");
    std::fs::write(&ini, "cdf_openbounty_title_001=Waffenruf\r\ntext_UEC_reward_text=%i aUEC erhaltn\r\n").unwrap();
    let words = Words::build(&[ini]);
    assert!(words.pays_per_kill("Waffenruf") && words.pays_per_kill("A Call to Arms"));
    assert!(words.rewards.contains(&(String::new(), " aUEC erhaltn".to_string())));
}

#[test]
fn only_the_logs_that_lead_up_to_this_start_are_read_back() {
    let dir = crate::testdir::Dir::new("praemie-logs");
    let backups = dir.path().join("logbackups");
    std::fs::create_dir_all(&backups).unwrap();
    let old = backups.join("Game old.log");
    std::fs::write(&old, log_start("10:00:00")).unwrap();
    let now = std::time::SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
    let game = dir.path().join("Game.log");
    assert_eq!(earlier_logs(&game, now + 60), [old]);
    assert!(earlier_logs(&game, now + CARRY_SECONDS + 60).is_empty());
}

#[test]
fn the_journal_keeps_the_payments_and_the_account_books_them() {
    use crate::finance::{self, Booking, Window};
    use crate::stock_journal;
    let done = note("21:54:00", "Auftrag abgeschlossen: Cargo run: ", "11111111-2222-3333-4444-555555555555");
    let log = [
        log_start("21:50:00"),
        accept("21:51:51"),
        paid("21:53:16", 500),
        done,
        paid("21:54:00", 60875),
        paid("21:55:00", 500),
    ]
    .concat();
    let entry = stock_journal::read_log_text(&log, None).expect("a session");
    let data = vec![(
        "sitzungen".to_string(),
        crate::jsonio::Value::Object(vec![("1".to_string(), crate::jsonio::Value::Object(entry))]),
    )];
    let sessions = stock_journal::sessions(&data);
    assert_eq!(sessions[0].awards.iter().map(|a| a.amount).collect::<Vec<_>>(), [500, 500]);
    let totals = finance::totals(&sessions, &[], Window { from: 0, to: i64::MAX });
    assert_eq!((totals.bounties.count, totals.bounties.sum, totals.income()), (2, 1000.0, 1000.0));
    let namer = finance::Namer { item: &|_, _| None, place: &|_| None };
    let lines = finance::bookings(&sessions, &[], &namer, 0);
    assert!(lines.iter().all(|l| l.kind == Booking::Bounty && l.amount == 500.0) && lines.len() == 2);
    // Without the contract the notification is no payment per kill.
    assert!(stock_journal::read_log_text(&paid("21:55:00", 500), None).is_none());
}

#[test]
fn the_bar_shows_the_count_under_the_contract_and_carries_it_over_a_closed_window() {
    use crate::live_contracts::{Live, running};
    let dir = crate::testdir::Dir::new("praemie-neustart");
    let backups = dir.path().join("logbackups");
    std::fs::create_dir_all(&backups).unwrap();
    let before = [log_start("21:50:00"), accept("21:51:51"), paid("21:53:16", 500)].concat();
    std::fs::write(backups.join("Game before.log"), before).unwrap();
    let game = dir.path().join("Game.log");
    // The old log was written just now, after the stamp the new one begins with: no pause between them.
    let lines = [log_start("22:00:00"), accept("22:00:30"), paid("22:01:00", 500)].concat();
    let mut live = Live::new();
    live.count_from(Words::default(), &game.to_string_lossy(), &lines);
    let patterns = Words::default().patterns;
    let none = crate::mission_log::ContractBlueprints::default();
    let has = |_: &str| false;
    let check = crate::live_contracts::Check { blueprints: &none, has: &has };
    let mut out = Vec::new();
    live.at_start(&lines, &patterns, &check, &Default::default(), &mut out);
    let stand = live.stand();
    assert_eq!(stand.len(), 1);
    assert_eq!(running(&stand), 0, "a standing contract is not a running one");
    assert_eq!(stand[0].bounty, Some(of(2, 1000)));
}
