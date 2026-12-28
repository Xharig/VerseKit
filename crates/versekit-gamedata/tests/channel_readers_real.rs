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

//! Every reader of this crate run once on one game channel, each on its own, with what it gives written as files so
//! that two channels (a patch against the one before) can be compared: the stand of the caches, the places, the
//! names of places and goods, the quality goods, the rock signatures, the crafting stations, the refining methods,
//! the slots with the mining gear, and the shape of every struct of the DataForge with the number of its records.
//! A reader that fails or panics is noted in `readers.txt` and the others still run. Reads the archive only while the
//! game is not running.
//!
//! Run with `VERSEKIT_CHANNEL_FOLDER=<…\PTU> VERSEKIT_DUMP_OUT=<folder> VERSEKIT_HOME=<empty folder> cargo test -p
//! versekit-gamedata --release --test channel_readers_real -- --ignored --nocapture`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::Instant;

use versekit_gamedata::{
    GameData, Language, commodity_names, mineables, place_names, places, quality_goods, refining_processes, stand_read,
};

fn game_closed(step: &str) {
    assert!(
        versekit_core::game_start::game_process() != Some(true),
        "Star Citizen runs: stopped before {step}, nothing more is read"
    );
}

/// Runs one reader, writes what it gives into `out/<name>` and notes the outcome in `log`.
fn run(out: &Path, log: &mut String, name: &str, read: impl FnOnce() -> Result<(String, String), String>) {
    game_closed(name);
    let started = Instant::now();
    let outcome = catch_unwind(AssertUnwindSafe(read));
    let took = started.elapsed().as_secs_f64();
    let line = match outcome {
        Ok(Ok((text, summary))) => {
            std::fs::write(out.join(name), &text).unwrap_or_else(|e| panic!("{name}: {e}"));
            format!("ok      {name:<22} {took:>6.1} s  {:>9} B  {summary}", text.len())
        }
        Ok(Err(error)) => format!("FEHLER  {name:<22} {took:>6.1} s  {error}"),
        Err(panic) => {
            let text = panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_string()))
                .unwrap_or_default();
            format!("PANIK   {name:<22} {took:>6.1} s  {text}")
        }
    };
    println!("{line}");
    log.push_str(&line);
    log.push('\n');
}

fn err(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[test]
#[ignore = "reads the Data.p4k of the installed game"]
fn every_reader_of_a_channel_is_written_for_a_comparison() {
    let (Some(folder), Some(out)) =
        (std::env::var_os("VERSEKIT_CHANNEL_FOLDER"), std::env::var_os("VERSEKIT_DUMP_OUT"))
    else {
        return;
    };
    assert!(std::env::var_os("VERSEKIT_HOME").is_some(), "VERSEKIT_HOME keeps the error log out of the real data");
    let out = PathBuf::from(out);
    std::fs::create_dir_all(&out).expect("the output folder");
    game_closed("opening the archive");
    let game = GameData::open(&folder).expect("the archive");
    let mut log = format!(
        "{} | branch {:?} | version {:?} | build {:?}\n",
        game.archive_path().display(),
        game.branch(),
        game.version(),
        game.scmdb_build()
    );
    print!("{log}");
    let build = game.scmdb_build();
    let channel = refining_processes::channel_of(game.archive_path());
    let texts = game.localization(Language::English).expect("the English texts");
    let forge = game.dataforge_bytes().expect("the DataForge");
    let ini = game.english_ini_bytes().expect("the English ini");

    run(&out, &mut log, "structs.txt", || {
        let parsed = p4kx_dataforge::DataForge::open(&forge).map_err(err)?;
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut untyped = 0;
        for record in parsed.records() {
            match record.type_name() {
                Ok(kind) => *counts.entry(kind.to_string()).or_default() += 1,
                Err(_) => untyped += 1,
            }
        }
        let mut shapes: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for def in parsed.structs() {
            let Ok(name) = def.name() else { continue };
            let parent = def.parent().and_then(|p| p.name().ok().map(str::to_string)).unwrap_or_default();
            let mut fields = vec![format!("^ {parent}")];
            for p in def.properties() {
                let kind = p.data_type().map_or_else(|_| "?".to_string(), |t| format!("{t:?}"));
                let list = if p.is_array() { "[]" } else { "" };
                let target = p
                    .target_struct()
                    .and_then(|s| s.name().ok().map(str::to_string))
                    .or_else(|| p.target_enum().and_then(|e| e.name().ok().map(str::to_string)))
                    .unwrap_or_default();
                fields.push(format!("{} {kind}{list} {target}", p.name().unwrap_or("?")));
            }
            shapes.insert(name.to_string(), fields);
        }
        let mut text = String::new();
        for (name, fields) in &shapes {
            let _ = writeln!(text, "{name} [{}]", counts.get(name).copied().unwrap_or(0));
            for field in fields {
                let _ = writeln!(text, "  {field}");
            }
        }
        Ok((text, format!("{} structs, {} records, {untyped} untyped", shapes.len(), parsed.records().count())))
    });

    run(&out, &mut log, "stand.json", || {
        let stand = stand_read::read_stand(&game, "2026-01-01").ok_or("no stand")?;
        let areas: Vec<String> =
            stand.areas.iter().map(|(name, area)| format!("{name}={}", area.entries.len())).collect();
        let summary = format!("probe {:?} | {}", stand.probe, areas.join(" "));
        Ok((versekit_core::patch_changes::compact(&stand.to_value()), summary))
    });

    run(&out, &mut log, "catalog-sources.tsv", || {
        let catalog = game.blueprints(&texts).map_err(err)?;
        let mut text = String::new();
        for blueprint in &catalog.blueprints {
            for s in &blueprint.sources {
                let _ = writeln!(
                    text,
                    "{}\t{:?}\t{}\t{}\t{:?}\t{}",
                    blueprint.class_name,
                    s.kind,
                    s.id,
                    s.pool,
                    s.reward_uec,
                    s.places.iter().map(|p| p.shown().to_string()).collect::<Vec<_>>().join(" | ")
                );
            }
        }
        let summary = format!(
            "blueprints {} left_out {} pools {} in_pools {} contracts {} unreleased {} scenario_tiers {} failed {} {:?}",
            catalog.blueprints.len(),
            catalog.left_out,
            catalog.pools,
            catalog.in_pools,
            catalog.contracts,
            catalog.unreleased_contracts,
            catalog.scenario_tiers,
            catalog.failed.len(),
            catalog.failed.iter().take(5).collect::<Vec<_>>()
        );
        Ok((text, summary))
    });

    run(&out, &mut log, "place-names.txt", || {
        let names = place_names::names_from_dataforge(&forge, &ini).map_err(err)?;
        Ok((place_names::file_text("x", &names), format!("{} names", names.len())))
    });
    run(&out, &mut log, "commodity-names.txt", || {
        let names = commodity_names::goods_from_dataforge(&forge, &ini).map_err(err)?;
        Ok((commodity_names::file_text("x", &names), format!("{} names", names.names.len())))
    });
    run(&out, &mut log, "quality-goods.txt", || {
        let goods = quality_goods::goods_from_dataforge(&forge, &ini).map_err(err)?;
        Ok((quality_goods::file_text("x", &goods), format!("{} goods", goods.len())))
    });
    run(&out, &mut log, "rock-signatures.txt", || {
        let rocks = mineables::rocks_from_dataforge(&forge, &texts).map_err(err)?;
        let signed = rocks.iter().filter(|r| r.scan_signature.is_some()).count();
        Ok((
            mineables::signatures_text(&rocks, build.as_deref(), None),
            format!("{} rocks, {signed} with a signature", rocks.len()),
        ))
    });
    run(&out, &mut log, "crafters.txt", || {
        let crafters = mineables::crafters_from_dataforge(&forge).map_err(err)?;
        let limits = mineables::crafter_limits(&crafters);
        Ok((format!("{crafters:#?}\n{limits:#?}\n"), format!("{} stations, limits {limits:?}", crafters.len())))
    });
    run(&out, &mut log, "refining.txt", || {
        let read = refining_processes::from_dataforge(&forge, &texts).map_err(err)?;
        let text = refining_processes::text(&read.processes, build.as_deref(), &channel);
        Ok((text, format!("{} methods, left out {:?}", read.processes.len(), read.left_out)))
    });
    run(&out, &mut log, "slots-mining.json", || {
        let (ships, parts, mining) = game.slots_and_mining_with(&forge).map_err(err)?;
        let count = |v: &versekit_core::jsonio::Value, key: &str| {
            v.get(key).and_then(versekit_core::jsonio::Value::as_object).map_or(0, Vec::len)
        };
        // The heads, modules and gadgets of the mining gear are lists, not maps.
        let items = |v: &versekit_core::jsonio::Value| match v {
            versekit_core::jsonio::Value::Array(list) => list.len(),
            other => other.as_object().map_or(0, Vec::len),
        };
        let summary = format!(
            "ships {} parts {} mining {:?}",
            count(&ships, "schiffe"),
            count(&parts, "teile"),
            mining.as_object().map(|m| m.iter().map(|(k, v)| format!("{k}:{}", items(v))).collect::<Vec<_>>())
        );
        let all = versekit_core::jsonio::Value::Object(vec![
            ("ships".into(), ships),
            ("parts".into(), parts),
            ("mining".into(), mining),
        ]);
        Ok((versekit_core::patch_changes::compact(&all), summary))
    });
    run(&out, &mut log, "places.txt", || {
        let catalog = game.catalog_all().map_err(err)?;
        let (goods, rocks) = places::read_dataforge(&forge, &ini).map_err(err)?;
        let read = places::build(&catalog, &goods, &rocks).map_err(err)?;
        Ok((
            places::file_text("x", &read),
            format!("{} places, {} goods, catalog {} MB", read.places.len(), goods.len(), catalog.len() / 1_000_000),
        ))
    });
    run(&out, &mut log, "controls.tsv", || {
        let xml = versekit_gamedata::control_profile::profile_xml(&game).map_err(err)?;
        let profile =
            versekit_core::controls::Profile::from_xml(&xml).ok_or("the defaultProfile.xml is not well formed")?;
        let mut text = String::new();
        for (action, (label, description)) in profile.labels.iter() {
            let group = profile.groups.get(action).map_or("", String::as_str);
            let defaults = profile.defaults.get(action).map(|d| format!("{d:?}")).unwrap_or_default();
            let timing = profile.timings.get(action).map(|t| t.word()).unwrap_or_default();
            let _ = writeln!(text, "{action}\t{group}\t{label}\t{description}\t{defaults}\t{timing}");
        }
        let summary = format!(
            "{} actions, {} with factory keys, {} maps, {} timings, {} without keyboard",
            profile.labels.iter().count(),
            profile.defaults.iter().count(),
            profile.maps.iter().count(),
            profile.timings.iter().count(),
            profile.no_keyboard.len()
        );
        Ok((text, summary))
    });
    run(&out, &mut log, "text-names.tsv", || {
        let names = versekit_gamedata::game_text::names_from_ini(&ini);
        let places = versekit_gamedata::game_text::places_from_ini(&ini);
        let mut text = String::new();
        for (key, value) in names.iter().chain(places.iter()) {
            let _ = writeln!(text, "{key}\t{value}");
        }
        Ok((text, format!("{} names, {} places", names.len(), places.len())))
    });
    game_closed("the end");
    std::fs::write(out.join("readers.txt"), log).expect("the log");
}

/// The p4kx catalog of the records whose path matches `VERSEKIT_RECORD_FILTER`, written to `VERSEKIT_DUMP_OUT`, to
/// look at single records of a channel.
#[test]
#[ignore = "reads the Data.p4k of the installed game"]
fn records_of_a_filter_are_written() {
    let (Some(folder), Some(out), Some(filter)) = (
        std::env::var_os("VERSEKIT_CHANNEL_FOLDER"),
        std::env::var_os("VERSEKIT_DUMP_OUT"),
        std::env::var("VERSEKIT_RECORD_FILTER").ok(),
    ) else {
        return;
    };
    game_closed("opening the archive");
    let game = GameData::open(&folder).expect("the archive");
    let bytes = game.catalog_of(&filter).expect("the catalog");
    std::fs::write(PathBuf::from(out).join("records.json"), &bytes).expect("the file");
    println!("{filter}: {} bytes", bytes.len());
}

/// Every record of the DataForge type `VERSEKIT_RECORD_TYPE` (whose name holds `VERSEKIT_RECORD_NAME`, where given) as
/// the tree p4kx reads, written to `VERSEKIT_DUMP_OUT`, for the types the catalog of p4kx does not export.
#[test]
#[ignore = "reads the Data.p4k of the installed game"]
fn records_of_a_type_are_written() {
    let (Some(folder), Some(out), Some(kind)) = (
        std::env::var_os("VERSEKIT_CHANNEL_FOLDER"),
        std::env::var_os("VERSEKIT_DUMP_OUT"),
        std::env::var("VERSEKIT_RECORD_TYPE").ok(),
    ) else {
        return;
    };
    game_closed("opening the archive");
    let game = GameData::open(&folder).expect("the archive");
    let bytes = game.dataforge_bytes().expect("the DataForge");
    let forge = p4kx_dataforge::DataForge::open(&bytes).expect("a readable DataForge");
    let named = std::env::var("VERSEKIT_RECORD_NAME").unwrap_or_default().to_lowercase();
    let mut builder = p4kx_dataforge::TreeBuilder::new();
    let mut text = String::new();
    let mut count = 0;
    for record in forge.records() {
        if record.type_name().ok() != Some(kind.as_str())
            || !record.name().unwrap_or_default().to_lowercase().contains(&named)
        {
            continue;
        }
        count += 1;
        let _ = writeln!(text, "### {} {}", record.name().unwrap_or("?"), record.record_path().unwrap_or("?"));
        match builder.build(&record) {
            Ok(tree) => {
                let _ = writeln!(text, "{tree:#?}");
            }
            Err(error) => {
                let _ = writeln!(text, "error {error}");
            }
        }
    }
    std::fs::write(PathBuf::from(out).join("type.txt"), &text).expect("the file");
    println!("{kind}: {count} records");
}
