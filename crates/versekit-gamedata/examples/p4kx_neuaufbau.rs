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

//! Measuring run: the whole rebuild a patch causes, by the functions the program calls for it, in the order and
//! with the cache files of a user. Reads the archive only; every file goes to the data folder of the run, which
//! must be a throw-away folder (`VERSEKIT_HOME` and the application data folder of the user bent to it by the
//! caller). `p4kx_neuaufbau <Data.p4k> <out.txt>`; one JSON line per step on standard output and the files
//! written with their sizes, sorted, in `out.txt`. The caller reads the CPU time and the peak memory of the process.
//! With `MEASURE_CHECK` set, the checked comparison of the slots runs as a step of its own.
//!
//! Two other uses: `DUMP_DCB=<file> p4kx_neuaufbau <Data.p4k>` writes the DataForge of the archive, and
//! `STAND_OLD=<data folder> STAND_NEW=<data folder> STAND_BUILD=<build>` prints what the comparison of the two kept
//! stands reports.

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use versekit_core::given::GivenBy;
use versekit_core::paths::{Host, Paths};
use versekit_gamedata::values_store::{self, Supply};
use versekit_gamedata::{commodity_names, list, mineables, place_names, places, quality_goods, storage_places};

/// The supply of a run without network that still reads the archive.
struct ArchiveOnly;

impl Supply for ArchiveOnly {
    fn scmdb_values(&self, _build: &str) -> Result<versekit_gamedata::values::GameValues, String> {
        Err("offline".into())
    }

    fn current_build(&self) -> Result<String, String> {
        Err("offline".into())
    }

    fn corrections(&self, _build: Option<&str>) -> (Vec<versekit_gamedata::corrections::Correction>, Option<String>) {
        (versekit_gamedata::corrections::built_in(), Some("offline".into()))
    }

    fn is_off(&self) -> bool {
        true
    }
}

fn report(step: &str, started: Instant, found: &str) {
    println!("{{\"step\":{step:?},\"millis\":{},\"found\":{found:?}}}", started.elapsed().as_millis());
}

/// Every file under `folder` with its size, sorted by path: the files a run wrote.
fn files_of(folder: &Path, into: &mut Vec<(String, u64)>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_of(&path, into);
        } else if let Ok(meta) = entry.metadata() {
            into.push((path.to_string_lossy().replace('\\', "/"), meta.len()));
        }
    }
}

/// What the comparison of the stands of two data folders reports: one line per row.
fn compare_stands(old: &str, new: &str) {
    use versekit_core::{stand_diff, stands};
    let build = std::env::var("STAND_BUILD").expect("STAND_BUILD");
    let load = |folder: &str| {
        let mut host = Host::current();
        host.set_var("VERSEKIT_HOME", folder);
        stands::load(&Paths::new(host), "LIVE", &build).expect("the stand")
    };
    let (old, new) = (load(old), load(new));
    println!("readers: {} -> {}", old.reader, new.reader);
    let found = stand_diff::compare(&old, &new);
    println!("rows: {}", found.rows.len());
    for row in &found.rows {
        let change = row.changes.first().map(|c| format!("{} {:?} -> {:?}", c.path, c.old, c.new));
        println!(
            "ROW {} {:?} x{} note={} respelled={} {} {}",
            row.area,
            row.fate,
            row.count,
            row.reader_note,
            row.respelled,
            row.name,
            change.unwrap_or_default()
        );
    }
}

fn main() {
    if let (Ok(old), Ok(new)) = (std::env::var("STAND_OLD"), std::env::var("STAND_NEW")) {
        return compare_stands(&old, &new);
    }
    let mut args = std::env::args().skip(1);
    if let Ok(target) = std::env::var("DUMP_DCB") {
        let archive = args.next().expect("p4kx_neuaufbau <Data.p4k>");
        let game = versekit_gamedata::GameData::open_file(&archive).expect("the archive");
        std::fs::write(target, game.dataforge_bytes().expect("the DataForge")).expect("the file");
        return;
    }
    let (Some(archive), Some(out)) = (args.next(), args.next()) else {
        eprintln!("p4kx_neuaufbau <Data.p4k> <out.json>");
        std::process::exit(2);
    };
    let total = Instant::now();
    let paths = Paths::new(Host::current());
    paths.set_given_archive(&archive, GivenBy::CommandLine);
    let channel_folder = Path::new(&archive).parent().map(Path::to_path_buf);

    // 1. The catalog of the blueprints with the contracts, reputation, Wikelo and the stand.
    let started = Instant::now();
    let catalog = list::rebuild_now_archive(
        &paths,
        Some(Path::new(&archive)),
        &paths.app_file(list::CACHE_FILE),
        Arc::new(list::Offline),
    )
    .run();
    report("catalog", started, &catalog.map_or_else(|| "none".to_string(), |_| "built".to_string()));

    // 2. The values, the signatures, the processing methods, the item traits and the slots.
    let started = Instant::now();
    let supply: Arc<dyn Supply> = Arc::new(ArchiveOnly);
    let start = values_store::start(channel_folder.as_deref(), &paths.app_file(values_store::CACHE_FILE), supply);
    let found = match start.rebuild {
        Some(rebuild) => rebuild.run().map_or_else(|| "none".to_string(), |_| "built".to_string()),
        None => "not due".to_string(),
    };
    report("values", started, &found);

    // 3. What the thread after the start keeps: signatures, goods, names, places.
    for (step, run) in [
        (
            "signatures",
            Box::new(|| {
                format!(
                    "{:?}",
                    mineables::keep_current(Path::new(&archive), &paths.app_file(mineables::SIGNATURES_FILE))
                )
            }) as Box<dyn Fn() -> String>,
        ),
        ("quality_goods", Box::new(|| format!("{:?}", quality_goods::keep(&paths)))),
        ("place_names", Box::new(|| format!("{:?}", place_names::keep(&paths)))),
        ("commodity_names", Box::new(|| format!("{:?}", commodity_names::keep(&paths)))),
        ("places", Box::new(|| format!("{:?}", places::keep(&paths)))),
        ("storage_places", Box::new(|| format!("{:?}", storage_places::keep(&paths)))),
    ] {
        let started = Instant::now();
        let found = run();
        report(step, started, &found);
    }

    let started = Instant::now();
    while versekit_gamedata::stand_read::reading_now() {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    report("stand_background", started, "waited");

    if std::env::var_os("MEASURE_CHECK").is_some() {
        let started = Instant::now();
        let found = format!("{:?}", versekit_gamedata::slot_check::keep(&paths));
        report("slot_check", started, &found);
    }

    let mut files = Vec::new();
    files_of(Path::new(&paths.app_file("")), &mut files);
    files.sort();
    let listing: Vec<String> = files.iter().map(|(path, size)| format!("{path}\t{size}")).collect();
    std::fs::write(&out, listing.join("\n")).expect("the listing");
    println!("{{\"step\":\"total\",\"millis\":{},\"files\":{}}}", total.elapsed().as_millis(), files.len());
}
