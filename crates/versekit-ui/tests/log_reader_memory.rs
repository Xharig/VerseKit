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

//! The memory of the reader of the game logs is let go with the data of the contract log. A switch of the channel
//! builds new data, so a reader that is never let go keeps the memory of the logs once more with every switch.
//!
//! A counting allocator gives the bytes in use; the test is the only one of this binary.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use versekit_core::envvars::{ENV_BASETOOL_KEYNAME, ENV_HOME, ENV_NO_NET};
use versekit_core::paths::{ENV_INSTALL_DIR, Host, Paths};
use versekit_core::pypath::Flavor;
use versekit_core::writeguard;
use versekit_ui::contract_log::LogData;

static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// The system allocator that counts the bytes in use.
struct Counting;

// SAFETY: every call goes to the system allocator unchanged; the counter is only a number beside it.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            CURRENT.fetch_add(layout.size(), Ordering::SeqCst);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        CURRENT.fetch_sub(layout.size(), Ordering::SeqCst);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let moved = unsafe { System.realloc(ptr, layout, new_size) };
        if !moved.is_null() {
            CURRENT.fetch_sub(layout.size(), Ordering::SeqCst);
            CURRENT.fetch_add(new_size, Ordering::SeqCst);
        }
        moved
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn in_use() -> usize {
    CURRENT.load(Ordering::SeqCst)
}

/// A log with `contracts` contracts accepted and handed in, in one session.
fn made_up_log(contracts: usize) -> String {
    let stamp = |n: usize| format!("2026-10-01T{:02}:{:02}:{:02}.000Z", 10 + n / 3600, n / 60 % 60, n % 60);
    let mut log = format!("<{}> start OnClientSpawned\n", stamp(0));
    for n in 0..contracts {
        let (title, mission) = (format!("Contract {n}"), format!("m{n:05}"));
        for (phrase, at) in [("Auftrag angenommen", n), ("Auftrag abgeschlossen", n + 1)] {
            log.push_str(&format!(
                "<{}> [Notice] <SHUDEvent_OnNotification> Added notification \"{phrase}: {title}: \" [1] MissionId: [{mission}], ObjectiveId: []\n",
                stamp(at)
            ));
        }
        log.push_str(&format!(
            "<{}> <EndMission> x MissionId[{mission}] Player[Xharig] CompletionType[Complete]\n",
            stamp(n + 1)
        ));
    }
    log.push_str(&format!("<{}> ende\n", stamp(contracts + 2)));
    log
}

/// One data of the contract log: built, its logs read, taken over, let go.
fn one_data(paths: &Paths) -> usize {
    let mut data = LogData::load(paths);
    data.rescan(None);
    let end = Instant::now() + Duration::from_secs(60);
    while data.scanning() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!data.scanning(), "the reading ended");
    data.poll();
    data.entries.len()
}

#[test]
fn the_reader_of_the_logs_is_let_go_with_the_data_of_the_contract_log() {
    let dir = std::env::temp_dir().join(format!("versekit-reader-{}", versekit_core::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&dir);
    let game = dir.join("LIVE");
    std::fs::create_dir_all(&game).expect("game folder");
    std::fs::write(game.join("Game.log"), made_up_log(3000)).expect("log");
    // Logs of past sessions: the reader remembers what it found in each of them, so a reader that is not let go
    // keeps all of it once more with every data.
    let backups = game.join("logbackups");
    std::fs::create_dir_all(&backups).expect("backup folder");
    for n in 0..30 {
        let name = format!("Game Build({n}) 0{} Oct 26 (10 00 00).log", n % 9 + 1);
        std::fs::write(backups.join(name), made_up_log(400 + n)).expect("backup log");
    }
    let (home, live) = (dir.to_string_lossy().into_owned(), game.to_string_lossy().into_owned());
    let host = Host::new(
        Flavor::native(),
        &[
            (ENV_HOME, home.as_str()),
            ("HOME", home.as_str()),
            ("USERPROFILE", home.as_str()),
            (ENV_NO_NET, "1"),
            (ENV_BASETOOL_KEYNAME, "VerseKit Reader"),
            (ENV_INSTALL_DIR, live.as_str()),
        ],
        &home,
    );
    writeguard::deny(true);
    writeguard::allow_under(Some(&home.replace('\\', "/")));
    let paths = Paths::new(host);

    // The first ones fill what stays for good (caches, the phrases).
    let mut entries = 0;
    for _ in 0..3 {
        entries = one_data(&paths);
    }
    assert!(entries > 1000, "the made-up log gives contracts to remember: {entries}");
    std::thread::sleep(Duration::from_millis(500));
    let before = in_use();
    for _ in 0..10 {
        one_data(&paths);
    }
    std::thread::sleep(Duration::from_millis(500));
    let grown = in_use().saturating_sub(before);
    println!("{} KB held after ten data of the contract log", grown / 1024);
    let _ = std::fs::remove_dir_all(&dir);
    // A reader that is let go leaves next to nothing behind; one that is kept grows with every data.
    assert!(grown < 500_000, "ten data of the contract log leave {grown} bytes behind");
}
