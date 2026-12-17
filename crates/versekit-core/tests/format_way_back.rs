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

//! The files whose format rises in a version keep every session, both ways: a file of an older format (the update)
//! and one of a newer format (a step back to an older version, which reads the file with the same rule) keep their
//! sessions with every field, also those the reading version does not know, and only the read position is dropped.
//! The logs still there are then read once more and replace the sessions of their own start only.

use versekit_core::envvars;
use versekit_core::jsonio::{self, Map, Value};
use versekit_core::logsource::LogSource;
use versekit_core::paths::{Host, Paths};
use versekit_core::pypath::Flavor;
use versekit_core::testdir::Dir;
use versekit_core::{flugbuch, play_stats, stock_journal};

/// One of the files: its name, the format this version writes, and the reading anew of every log.
struct Kind {
    file: &'static str,
    format: i64,
    rescan: fn(&LogSource<'_>, &[String]),
}

fn kinds() -> [Kind; 3] {
    [
        Kind {
            file: stock_journal::FILE,
            format: stock_journal::FORMAT,
            rescan: |src, files| {
                stock_journal::rescan(src, files);
            },
        },
        Kind {
            file: play_stats::FILE,
            format: play_stats::FORMAT,
            rescan: |src, files| {
                play_stats::rescan(src, files, &|| 0.0);
            },
        },
        Kind {
            file: flugbuch::FILE,
            format: flugbuch::FORMAT,
            rescan: |src, files| {
                flugbuch::rescan(src, files);
            },
        },
    ]
}

fn get<'a>(map: &'a Map, key: &str) -> Option<&'a Value> {
    map.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn paths_in(dir: &Dir) -> Paths {
    let root = dir.path().to_str().expect("path").replace('\\', "/");
    let home = format!("{root}/home");
    std::fs::create_dir_all(&home).expect("folder");
    Paths::new(Host::new(Flavor::native(), &[(envvars::ENV_HOME, home.as_str())], &root))
}

fn read(path: &str) -> Map {
    match jsonio::read_json(path).expect("readable") {
        Value::Object(map) => map,
        other => panic!("no object: {other:?}"),
    }
}

/// The sessions of a file as text, for comparing whole entries with every field.
fn sessions_text(data: &Map) -> String {
    jsonio::dumps(get(data, "sitzungen").expect("sitzungen"), None, true)
}

fn number(data: &Map, key: &str) -> Option<f64> {
    match get(data, key)? {
        Value::Int(text) => text.parse().ok(),
        Value::Float(x) => Some(*x),
        _ => None,
    }
}

/// Writes `text` as the file of `kind`, reads every log anew with no log there, and gives the file before and after.
fn round(kind: &Kind, text: &str) -> (Map, Map) {
    let dir = Dir::new("formatweg");
    let paths = paths_in(&dir);
    let file = paths.app_file(kind.file);
    std::fs::write(&file, text).expect("file");
    let before = read(&file);
    let src = LogSource::new(&paths, LogSource::sources_of(&paths));
    (kind.rescan)(&src, &[]);
    (before, read(&file))
}

#[test]
fn an_older_and_a_newer_format_keep_every_session_with_fields_this_version_does_not_know() {
    for kind in kinds() {
        for format in [kind.format - 1, kind.format + 1] {
            let text = format!(
                r#"{{"format": {format}, "sitzungen": {{"1790000000": {{"von": 1790000000, "bis": 1790003600,
                   "feld_einer_anderen_fassung": [1, "zwei", {{"drei": 3}}]}}, "1790010000": {{"von": 1790010000,
                   "bis": 1790013600}}}}, "gelesen": {{"Game.log": 4711}}, "eigenes_feld": true}}"#
            );
            let (before, after) = round(&kind, &text);
            assert_eq!(sessions_text(&after), sessions_text(&before), "{} of format {format}", kind.file);
            assert!(sessions_text(&after).contains("feld_einer_anderen_fassung"), "{}", kind.file);
            assert_eq!(number(&after, "format"), Some(kind.format as f64), "{} is written in its format", kind.file);
            assert_eq!(get(&after, "gelesen"), Some(&Value::Object(Vec::new())), "{}: read anew", kind.file);
            assert_eq!(get(&after, "eigenes_feld"), Some(&Value::Bool(true)), "{}: the rest stays", kind.file);
        }
    }
}

/// The update from format 6: a log already read is read once more without a click and gets the counts of breath and
/// collisions; the session of a log that is gone stays as it was.
#[test]
fn a_statistics_file_of_format_6_reads_its_logs_again_and_keeps_the_sessions_of_gone_logs() {
    let dir = Dir::new("format6");
    let paths = paths_in(&dir);
    let log = format!("{}/Game.log", dir.path().to_str().expect("path").replace('\\', "/"));
    let text = "<2026-10-01T10:00:00.000Z> Start OnClientSpawned\n\
        <2026-10-01T10:05:00.000Z> [Notice] <[STAMINA] Player started suffocating> Player[Pilot] Details:\n\
        <2026-10-01T10:30:00.000Z> <SystemQuit>\n";
    std::fs::write(&log, text).expect("log");
    let gone = r#""1700000000": {"von": 1700000000, "bis": 1700003600, "auftraege": 4}"#;
    let file = paths.app_file(play_stats::FILE);
    std::fs::write(
        &file,
        format!(r#"{{"format": 6, "sitzungen": {{{gone}}}, "gelesen": {{"Game.log": {}}}}}"#, text.len()),
    )
    .expect("file");
    let kept = sessions_text(&read(&file));
    let src = LogSource::new(&paths, LogSource::sources_of(&paths));
    assert_eq!(play_stats::catch_up(&src, std::slice::from_ref(&log), &|| 0.0), 1, "the log is read again");
    let after = read(&file);
    assert_eq!(number(&after, "format"), Some(play_stats::FORMAT as f64));
    let all = sessions_text(&after);
    assert!(all.contains(kept.trim_matches(['{', '}'])), "the session of the gone log stays: {all}");
    assert!(all.contains("\"erstickt\": 1"), "{all}");
}

/// How long reading every log anew takes: `VERSEKIT_FORMATPROBE_LOGS` names a folder of logs, which are only read;
/// what is written goes to a folder of its own.
#[test]
#[ignore = "needs a folder of logs in VERSEKIT_FORMATPROBE_LOGS"]
fn reading_every_log_anew_takes_this_long() {
    let folder = std::env::var("VERSEKIT_FORMATPROBE_LOGS").expect("VERSEKIT_FORMATPROBE_LOGS");
    let mut files: Vec<String> = std::fs::read_dir(&folder)
        .expect("folder")
        .filter_map(Result::ok)
        .map(|e| e.path().to_string_lossy().replace('\\', "/"))
        .filter(|p| p.ends_with(".log") && p.contains("Game"))
        .collect();
    files.sort();
    let bytes: u64 = files.iter().filter_map(|f| std::fs::metadata(f).ok()).map(|m| m.len()).sum();
    println!("{} logs, {} MB", files.len(), bytes / 1_000_000);
    for kind in kinds() {
        let dir = Dir::new("formatzeit");
        let paths = paths_in(&dir);
        let src = LogSource::new(&paths, LogSource::sources_of(&paths));
        let started = std::time::Instant::now();
        (kind.rescan)(&src, &files);
        println!("{}: {:.1} s", kind.file, started.elapsed().as_secs_f64());
    }
}

/// The real files of a test copy keep every session through the update: `VERSEKIT_FORMATPROBE` names a folder with
/// copies of `lagerjournal.json`, `statistik.json` and `flugbuch.json` (never the data folder itself). Each file is
/// copied once more into a folder of its own before it is read.
#[test]
#[ignore = "needs copies of real files in VERSEKIT_FORMATPROBE"]
fn the_files_of_a_test_copy_keep_every_session_through_the_update() {
    let folder = std::env::var("VERSEKIT_FORMATPROBE").expect("VERSEKIT_FORMATPROBE");
    for kind in kinds() {
        let text = std::fs::read_to_string(format!("{folder}/{}", kind.file)).expect("a copy of the file");
        let (before, after) = round(&kind, &text);
        let count = |data: &Map| match get(data, "sitzungen") {
            Some(Value::Object(map)) => map.len(),
            _ => 0,
        };
        println!(
            "{}: format {:?} -> {:?}, sessions {} -> {}",
            kind.file,
            number(&before, "format"),
            number(&after, "format"),
            count(&before),
            count(&after)
        );
        assert_eq!(sessions_text(&after), sessions_text(&before), "{}", kind.file);
        assert_eq!(number(&after, "format"), Some(kind.format as f64));
    }
}
