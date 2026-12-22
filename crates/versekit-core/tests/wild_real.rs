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

//! The plain comparison of the contract patterns against the compiled expressions they replaced, over the real
//! language files and the real contract log of a test copy: the same keys in the same order for every name.
//!
//! `VERSEKIT_TEST_LOCALIZATION=<folder with the language folders>` and `VERSEKIT_TEST_LOG=<auftragslog.json>`, run
//! with `cargo test --release -p versekit-core --test wild_real -- --ignored --nocapture`.

use regex::Regex;
use std::path::PathBuf;
use versekit_core::jsonio::{self, Value};
use versekit_core::mission_log::{ContractIndex, clean};

/// What `candidates` gave before: the keys of an exact title, or else the keys of the best expressions.
fn old_candidates(index: &ContractIndex, expressions: &[(Regex, String, bool, usize)], title: &str) -> Vec<String> {
    let plain = clean(title);
    if let Some(keys) = index.exact_keys(&plain.to_lowercase()) {
        return keys;
    }
    let matching: Vec<(&String, (bool, usize))> = expressions
        .iter()
        .filter(|(rx, ..)| rx.is_match(&plain))
        .map(|(_, key, weak, weight)| (key, (!weak, *weight)))
        .collect();
    let Some(rank) = matching.iter().map(|(_, r)| *r).max() else { return Vec::new() };
    let mut best: Vec<String> = Vec::new();
    for (key, _) in matching.iter().filter(|(_, r)| *r == rank) {
        if !best.contains(key) {
            best.push((*key).clone());
        }
    }
    best
}

/// The titles of a language file as they stand after the `=`.
fn titles_of(path: &PathBuf) -> Vec<String> {
    let bytes = std::fs::read(path).unwrap();
    String::from_utf8_lossy(&bytes)
        .lines()
        .filter_map(|line| line.split_once('=').map(|(_, title)| title.trim_end_matches('\r').to_string()))
        .collect()
}

/// The placeholders of a title filled with `fill`.
fn filled(title: &str, fill: &str) -> String {
    let mut out = String::new();
    let mut rest = title;
    while let Some(at) = rest.find("~mission(") {
        out.push_str(&rest[..at]);
        match rest[at..].find(')') {
            Some(end) => {
                out.push_str(fill);
                rest = &rest[at + end + 1..];
            }
            None => {
                rest = &rest[at..];
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

#[test]
#[ignore = "reads the language files and the contract log of a test copy"]
fn the_patterns_find_the_same_keys_as_the_expressions_for_every_real_name() {
    let base = std::env::var_os("VERSEKIT_TEST_LOCALIZATION").expect("VERSEKIT_TEST_LOCALIZATION");
    let log = std::env::var_os("VERSEKIT_TEST_LOG").expect("VERSEKIT_TEST_LOG");
    let mut inis: Vec<PathBuf> = std::fs::read_dir(&base)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path().join("global.ini"))
        .filter(|p| p.is_file())
        .collect();
    inis.sort();
    let index = ContractIndex::build_strict(&inis);
    let expressions: Vec<(Regex, String, bool, usize)> = index
        .pattern_pieces()
        .into_iter()
        .map(|(parts, key, weak, weight)| {
            let raw = format!("^{}$", parts.iter().map(|p| regex::escape(p)).collect::<Vec<_>>().join(".+"));
            (Regex::new(&raw).expect("an expression"), key, weak, weight)
        })
        .collect();
    assert_eq!(expressions.len(), index.sizes().2, "every pattern had an expression");

    let mut names: Vec<String> = Vec::new();
    // The real contract log.
    let logged = jsonio::read_json(log.to_str().expect("a path")).unwrap();
    let log_names: Vec<String> = match logged.get("auftraege") {
        Some(Value::Array(entries)) => {
            entries.iter().filter_map(|e| e.get("name").and_then(Value::as_str).map(str::to_string)).collect()
        }
        _ => Vec::new(),
    };
    let real_count = log_names.len();
    names.extend(log_names);
    // Every title of German and English with placeholders, filled in four ways, and plain titles turned so that no
    // exact title matches.
    for folder in ["german_(germany)", "english"] {
        let titles = titles_of(&std::path::Path::new(&base).join(folder).join("global.ini"));
        for (n, title) in titles.iter().enumerate() {
            if title.contains("~mission(") {
                names.push(title.clone());
                names.push(filled(title, "X"));
                names.push(filled(title, "Hurston Dynamics 12"));
                names.push(filled(title, "\u{a0}Ä é\u{a0}").to_uppercase());
                names.push(filled(title, "ä").replace(' ', "\u{a0}"));
            } else if n % 9 == 0 && !title.trim().is_empty() {
                names.push(format!("{title} Z"));
                names.push(title.to_uppercase());
            }
        }
    }
    names.sort();
    names.dedup();
    // For the counter test: `VERSEKIT_TEST_LIMIT=<n>` looks at every n-th name only.
    if let Some(step) = std::env::var("VERSEKIT_TEST_LIMIT").ok().and_then(|v| v.parse::<usize>().ok()) {
        names = names.into_iter().step_by(step.max(1)).collect();
    }
    eprintln!("{} patterns, {} names ({} of the real log)", expressions.len(), names.len(), real_count);

    let threads = 5;
    let chunk = names.len().div_ceil(threads);
    let results: Vec<(usize, usize, Vec<String>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = names
            .chunks(chunk)
            .map(|part| {
                let (index, expressions) = (&index, &expressions);
                scope.spawn(move || {
                    let (mut by_pattern, mut empty) = (0, 0);
                    let mut differences = Vec::new();
                    for name in part {
                        let old = old_candidates(index, expressions, name);
                        let new = index.candidates(name);
                        if index.exact_keys(&clean(name).to_lowercase()).is_none() {
                            if old.is_empty() {
                                empty += 1;
                            } else {
                                by_pattern += 1;
                            }
                        }
                        if old != new {
                            differences.push(format!("{name:?}: old {old:?}, new {new:?}"));
                        }
                    }
                    (by_pattern, empty, differences)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let by_pattern: usize = results.iter().map(|r| r.0).sum();
    let empty: usize = results.iter().map(|r| r.1).sum();
    let differences: Vec<&String> = results.iter().flat_map(|r| r.2.iter()).collect();
    eprintln!("{} names found by a pattern, {} found by nothing, {} differences", by_pattern, empty, differences.len());
    for d in differences.iter().take(20) {
        eprintln!("DIFFERENCE {d}");
    }
    assert!(by_pattern > 1_000, "the sample holds many names found by patterns: {by_pattern}");
    assert!(differences.is_empty(), "{} differences", differences.len());
}
