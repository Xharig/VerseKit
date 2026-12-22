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

//! Letting go of the contract index must not hold the thread that draws the window: tens of thousands of patterns
//! freed one by one took seconds on a slow disk and memory, and held the program's end and every update.
//!
//! The measurement of the real language files runs with `VERSEKIT_TEST_LOCALIZATION=<folder with the language
//! folders> cargo test -p versekit-core --test index_drop -- --ignored --nocapture`.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use versekit_core::deferred;
use versekit_core::mission_log::ContractIndex;

/// A `global.ini` with `n` titles with placeholders (a pattern each) and as many exact ones.
fn made_up_ini(dir: &Path, n: usize) -> PathBuf {
    let mut text = String::new();
    for i in 0..n {
        text.push_str(&format!(
            "Contract_{i}_Title=Deliver {i} boxes of cargo to ~mission(Location{i}) before ~mission(Time{i}) ends\n"
        ));
        text.push_str(&format!("Contract_{i}_Plain=Plain title number {i}\n"));
    }
    let path = dir.join("global.ini");
    std::fs::write(&path, text).unwrap();
    path
}

/// The tests change what is global (freeing in place, the shutdown): one at a time.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn timed_drop(index: ContractIndex) -> Duration {
    let start = Instant::now();
    drop(index);
    start.elapsed()
}

/// Time of letting go of an index of `n` titles on the calling thread: (deferred, inline).
fn drop_times(n: usize) -> ((usize, usize, usize), Duration, Duration) {
    let dir = versekit_core::testdir::fresh(&format!("index-drop-{n}"));
    let ini = made_up_ini(&dir, n);
    let sizes = ContractIndex::build_strict(std::slice::from_ref(&ini)).sizes();
    deferred::free_inline(false);
    let deferred_time = timed_drop(ContractIndex::build_strict(std::slice::from_ref(&ini)));
    assert!(deferred::settle(Duration::from_secs(60)), "the freeing thread did not finish");
    deferred::free_inline(true);
    let inline_time = timed_drop(ContractIndex::build_strict(std::slice::from_ref(&ini)));
    deferred::free_inline(false);
    let _ = std::fs::remove_dir_all(&dir);
    (sizes, deferred_time, inline_time)
}

/// The index lets go on a thread of its own: the calling thread is held for a fraction of what freeing in place
/// takes, and the limit is fixed besides.
#[test]
fn letting_go_of_a_big_index_does_not_hold_the_calling_thread() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let (sizes, deferred_time, inline_time) = drop_times(40_000);
    eprintln!("index {sizes:?}: inline {inline_time:?}, deferred {deferred_time:?}");
    assert!(sizes.2 >= 40_000, "the index holds its patterns: {sizes:?}");
    assert!(deferred_time < Duration::from_millis(30), "deferred drop took {deferred_time:?}");
    assert!(deferred_time * 4 < inline_time, "deferred {deferred_time:?} is not far below inline {inline_time:?}");
}

/// After the end of the program begins, the index is not freed at all (the process takes its memory back at
/// once), and nothing waits for it.
#[test]
fn after_the_start_of_the_shutdown_the_index_is_left_alone() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let dir = versekit_core::testdir::fresh("index-shutdown");
    let ini = made_up_ini(&dir, 20_000);
    let index = ContractIndex::build_strict(std::slice::from_ref(&ini));
    deferred::begin_shutdown();
    let time = timed_drop(index);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(time < Duration::from_millis(30), "dropping during the shutdown took {time:?}");
}

/// The private memory of this process in megabytes (0 where it cannot be read).
fn private_mb() -> u64 {
    let script = format!("(Get-Process -Id {}).PrivateMemorySize64", std::process::id());
    std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .ok()
        .and_then(|out| String::from_utf8_lossy(&out.stdout).trim().parse::<u64>().ok())
        .map_or(0, |bytes| bytes / (1024 * 1024))
}

/// The language files of the test copy: how many patterns, how long to build, how long to let go.
#[test]
#[ignore = "reads the language files of a test copy (VERSEKIT_TEST_LOCALIZATION)"]
fn the_real_index_is_measured() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let Some(base) = std::env::var_os("VERSEKIT_TEST_LOCALIZATION") else {
        panic!("VERSEKIT_TEST_LOCALIZATION names the folder with the language folders");
    };
    let mut files: Vec<PathBuf> = std::fs::read_dir(&base)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path().join("global.ini"))
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    let before = private_mb();
    let start = Instant::now();
    let index = ContractIndex::build_strict(&files);
    let build = start.elapsed();
    let held = private_mb().saturating_sub(before);
    eprintln!("memory the index holds: about {held} MB (private memory of this process, before {before} MB)");
    let sizes = index.sizes();
    deferred::free_inline(true);
    let inline = timed_drop(index);
    deferred::free_inline(false);
    let again = ContractIndex::build_strict(&files);
    let deferred_time = timed_drop(again);
    let settled = Instant::now();
    assert!(deferred::settle(Duration::from_secs(120)));
    eprintln!(
        "{} language files: exact {}, twins {}, patterns {}; build {build:?}; drop inline {inline:?}; drop deferred {deferred_time:?} (freed in the background after {:?})",
        files.len(),
        sizes.0,
        sizes.1,
        sizes.2,
        settled.elapsed()
    );
}
