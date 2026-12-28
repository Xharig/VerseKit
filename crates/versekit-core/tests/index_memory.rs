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

//! The memory one contract index holds. The window builds several (cooldowns, rewards, the log of contracts),
//! so one that is big shows up several times in the private memory of the program.
//!
//! A counting allocator gives the bytes in use after the build. The language file is a made-up one the size of the
//! real ones (tens of thousands of patterns, as many plain titles); the compiled expressions the patterns were
//! before are built from the same titles as the measure to compare with.

use std::alloc::{GlobalAlloc, Layout, System};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use regex::Regex;
use versekit_core::mission_log::ContractIndex;

static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// The system allocator that counts the bytes in use.
struct Counting;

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

/// How many patterns and plain titles the real language files hold, about.
const PATTERNS: usize = 42_000;

fn made_up_ini(dir: &Path, n: usize) -> PathBuf {
    let mut text = String::new();
    for i in 0..n {
        text.push_str(&format!(
            "Contract_{i}_Title=Deliver {i} boxes of cargo to ~mission(Location{i}) before ~mission(Time{i}) ends\n"
        ));
        text.push_str(&format!("Contract_{i}_Plain=Plain title number {i} of the contracts of the system\n"));
    }
    let path = dir.join("global.ini");
    std::fs::write(&path, text).unwrap();
    path
}

fn in_use() -> usize {
    CURRENT.load(Ordering::SeqCst)
}

/// The measurement of the real language files: `VERSEKIT_TEST_LOCALIZATION=<folder with the language folders> cargo
/// test --release -p versekit-core --test index_memory -- --ignored --nocapture`. Gives the bytes of one index, and
/// of three held side by side as the window holds them.
#[test]
#[ignore = "needs the real language files"]
fn the_real_language_files_make_an_index_of_this_size() {
    let Some(base) = std::env::var_os("VERSEKIT_TEST_LOCALIZATION").map(PathBuf::from) else { return };
    let mut files: Vec<PathBuf> = std::fs::read_dir(&base)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path().join("global.ini"))
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    let file_bytes: u64 = files.iter().map(|p| std::fs::metadata(p).map_or(0, |m| m.len())).sum();
    let before = in_use();
    let started = std::time::Instant::now();
    let one = ContractIndex::build_strict(&files);
    let built_in = started.elapsed();
    eprintln!("the strict index was built in {built_in:?}");
    let one_bytes = in_use() - before;
    let sizes = one.sizes();
    let plain = ContractIndex::build(&files, &Default::default());
    let plain_bytes = in_use() - before - one_bytes;
    let third = ContractIndex::build_strict(&files);
    let third_bytes = in_use() - before - one_bytes - plain_bytes;
    eprintln!(
        "{} language files, {:.1} MB of text; strict index {sizes:?}: {:.1} MB; plain index {:?}: {:.1} MB; \
         another strict one: {:.1} MB",
        files.len(),
        file_bytes as f64 / 1e6,
        one_bytes as f64 / 1e6,
        plain.sizes(),
        plain_bytes as f64 / 1e6,
        third_bytes as f64 / 1e6
    );
    // The table of every title with a list of its keys, as the index held it before only titles of several keys did:
    // every exact title gives the same keys, in the same order.
    let variant = Regex::new(r",[A-Za-z]{1,3}$").unwrap();
    let mut reference: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    for path in &files {
        let text = versekit_core::text::decode_ignore(&std::fs::read(path).unwrap());
        for line in versekit_core::text::lines_universal(&text) {
            let Some(sep) = line.find('=').filter(|&s| s >= 1) else { continue };
            let folded = line[..sep].trim_start_matches('\u{feff}').to_lowercase();
            let key = variant.find(&folded).map_or(folded.as_str(), |m| &folded[..m.start()]);
            let title = versekit_core::mission_log::clean(&line[sep + 1..]);
            if title.is_empty() || title.contains("~mission(") {
                continue;
            }
            let keys = reference.entry(title.to_lowercase()).or_default();
            if !keys.iter().any(|k| k == key) {
                keys.push(key.to_string());
            }
        }
    }
    let different = reference.iter().filter(|(title, keys)| one.exact_keys(title).as_ref() != Some(*keys)).count();
    eprintln!("{} titles compared with the old table, {different} different", reference.len());
    assert_eq!((reference.len(), different), (sizes.0, 0));
    drop((one, plain, third));
}

/// The index of the size of the real language files stays small, and a copy of it is a copy of that size: the bound
/// is what the plain pieces need, a fraction of what compiled expressions took.
#[test]
fn a_contract_index_of_the_size_of_the_real_language_files_stays_small() {
    let dir = versekit_core::testdir::fresh("index-memory");
    let ini = made_up_ini(&dir, PATTERNS);
    let before = in_use();
    let index = ContractIndex::build_strict(std::slice::from_ref(&ini));
    let plain = in_use() - before;
    let sizes = index.sizes();
    drop(index);
    let pattern_titles: Vec<String> =
        (0..PATTERNS).map(|i| format!("Deliver {i} boxes of cargo to .+ before .+ ends")).collect();
    let before = in_use();
    let compiled: Vec<Regex> = pattern_titles.iter().map(|raw| Regex::new(&format!("^{raw}$")).unwrap()).collect();
    let expressions = in_use() - before;
    eprintln!(
        "index {sizes:?}: {:.1} MB; the same patterns as compiled expressions: {:.1} MB ({} bytes each)",
        plain as f64 / 1e6,
        expressions as f64 / 1e6,
        expressions / compiled.len()
    );
    drop(compiled);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(sizes.2 >= PATTERNS, "the index holds its patterns: {sizes:?}");
    assert!(plain < 40_000_000, "one index holds {plain} bytes");
}
