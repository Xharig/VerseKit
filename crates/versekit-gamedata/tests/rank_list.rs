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

//! Every rank of every reputation scale with its threshold, the text the menu gets and, where it gets no number, why;
//! written as a Markdown file. The data are read from the archive `VERSEKIT_P4K` (only read), else from an extracted
//! DataForge and its `global.ini` files, put into an archive of their own. Run by hand:
//!
//! ```text
//! VERSEKIT_P4K=<Data.p4k> VERSEKIT_LIST=<list.md>
//! VERSEKIT_DCB=<Game2.dcb> VERSEKIT_INI=<folder of english\ and german_(germany)\> VERSEKIT_LIST=<list.md>
//! cargo test --release -p versekit-gamedata --test rank_list -- --ignored --nocapture
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Duration;

use p4kx_testkit::{ArchiveBuilder, TestEntry};
use serde_json::Value as Json;
use versekit_core::injection::ranks::Threshold;
use versekit_gamedata::reputation_ranks::{self, Rank, Without};
use versekit_gamedata::{GameData, Language, contract_reputation, corrections};

/// The record path parts of the reputation records.
const REPUTATION_RECORDS: &str = "libs/foundry/records/reputation/";

fn var(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("set {name}")))
}

/// The lower-case ids a field of the released contracts names.
fn named(contracts: &Json, list: &str, keep: &dyn Fn(&Json) -> bool) -> BTreeSet<String> {
    contract_reputation::entries(contracts)
        .flat_map(|contract| contract.get(list).and_then(Json::as_array).into_iter().flatten())
        .filter(|item| keep(item))
        .filter_map(|item| item.get("scopeGuid").and_then(Json::as_str).map(str::to_ascii_lowercase))
        .collect()
}

#[test]
#[ignore = "reads an extracted DataForge"]
fn lists_every_rank_of_every_scale() {
    let dir = versekit_core::testdir::Dir::new("rank-list");
    // A copy of the game's archive where one is given, else one built from the extracted files.
    let archive = std::env::var_os("VERSEKIT_P4K").map_or_else(
        || {
            let ini = var("VERSEKIT_INI");
            let read = |path: PathBuf| std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let archive = dir.path().join("Data.p4k");
            ArchiveBuilder::new()
                .entry(TestEntry::stored("Data\\Game2.dcb", read(var("VERSEKIT_DCB"))))
                .entry(TestEntry::stored(
                    "Data\\Localization\\english\\global.ini",
                    read(ini.join("english/global.ini")),
                ))
                .entry(TestEntry::stored(
                    "Data\\Localization\\german_(germany)\\global.ini",
                    read(ini.join("german_(germany)/global.ini")),
                ))
                .write_to(&archive)
                .unwrap();
            archive
        },
        PathBuf::from,
    );
    {
        let game = GameData::open_file_after(&archive, &|| true, Duration::from_millis(1)).unwrap();
        let german = game.localization(Language::German).unwrap();
        let english = game.localization(Language::English).unwrap();
        let contracts = game.contract_catalog().unwrap();
        let reputation = game.catalog_of(REPUTATION_RECORDS).unwrap();
        let json: Json = serde_json::from_slice(&contracts).unwrap();
        let scales: Json = serde_json::from_slice(&reputation).unwrap();
        let used = contract_reputation::used_scales(&json, &scales);
        let ranks = reputation_ranks::ranks(&reputation).unwrap();
        let table = game.rank_thresholds(&contracts).unwrap();
        assert_eq!(table, reputation_ranks::thresholds(&reputation, &used).unwrap());

        // The `leitern` of `auftragsruf.json`, built as the list builds them.
        let locations = game.location_catalog().unwrap();
        let (catalog, _, _) =
            game.blueprints_and_stats(&english, &corrections::built_in(), &contracts, &locations).unwrap();
        let listed = contract_reputation::with_listed_ranks(&contracts, &catalog.listed_ranks()).unwrap();
        let built = game
            .contract_reputation(
                &listed,
                &catalog.shown_keys,
                &catalog.offered,
                &catalog.offered_at,
                &corrections::built_in(),
                &catalog.reward_amounts,
            )
            .unwrap();
        let ladders: BTreeSet<String> = built.ladders.iter().map(|(id, _)| id.to_ascii_lowercase()).collect();
        let outside: Vec<&String> = ladders.difference(&used).collect();
        assert!(outside.is_empty(), "scales of `leitern` that count as unused: {outside:?}");

        let asked = named(&json, "standingRequirements", &|r| r.get("exclude").and_then(Json::as_bool) != Some(true));
        let credited = named(&json, "reputationGains", &|g| g.get("amount").and_then(Json::as_i64) != Some(0));
        let shown = |key: &str, lang: &str| {
            let text = if lang == "de" { german.get(key) } else { english.get(key) }.unwrap_or_default();
            let tail = table
                .iter()
                .find(|(known, _)| known.eq_ignore_ascii_case(key))
                .and_then(|(_, threshold)| threshold.suffix(lang))
                .unwrap_or_default();
            format!("{text}{tail}")
        };
        let why = |rank: &Rank| -> String {
            let places = reputation_ranks::places(&ranks, &rank.key);
            let listed = |only_used: bool| {
                let mut found: Vec<String> = places
                    .iter()
                    .filter(|p| !only_used || used.contains(p.scale))
                    .map(|p| format!("{} {}", p.name, p.value))
                    .collect();
                found.dedup();
                found.join(", ")
            };
            match reputation_ranks::decide(&places, &used) {
                Ok(Threshold::One(value)) if value < 1 => "Startrang (Schwelle unter 1)".to_string(),
                Ok(Threshold::One(value)) if value != rank.value => {
                    format!("diese Leiter benutzt kein Auftrag; gezeigt wird die benutzte Schwelle {value}")
                }
                Ok(Threshold::FactionGuild(a, b)) if a != rank.value && b != rank.value => {
                    "diese Leiter benutzt kein Auftrag".to_string()
                }
                Ok(_) => String::new(),
                Err(Without::Uncounted) => "Leiter zählt nicht: zwei Ränge mit gleicher Schwelle".to_string(),
                Err(Without::Unused) => format!("mehrere Schwellen ({}), keine Leiter benutzt", listed(false)),
                Err(Without::Disputed) => format!("benutzte Leitern uneins: {}", listed(true)),
            }
        };

        let mut scales_of: BTreeMap<(&str, &str), Vec<&Rank>> = BTreeMap::new();
        for rank in &ranks {
            scales_of.entry((&rank.scale_record, &rank.scale)).or_default().push(rank);
        }
        let mut out = String::from("# Ruf-Schwellen aller Ränge\n\n");
        let _ = writeln!(
            out,
            "{} Leitern mit benannten Rängen, {} Ränge, {} Textschlüssel mit Zahl. `leitern` (Aufträge von \
             `auftragsruf.json`) nennt {} Leitern, als benutzt zählen {}.\n",
            scales_of.len(),
            ranks.len(),
            table.iter().filter(|(_, t)| t.suffix("de").is_some()).count(),
            ladders.len(),
            used.len()
        );
        let mut open = String::new();
        for ((record, id), list) in &scales_of {
            let yes = |set: &BTreeSet<String>, word: &'static str| set.contains(*id).then_some(word);
            let how: Vec<&str> =
                [yes(&ladders, "in `leitern`"), yes(&asked, "vorausgesetzt"), yes(&credited, "belohnt")]
                    .into_iter()
                    .flatten()
                    .collect();
            let how = if used.contains(*id) { format!("benutzt: {}", how.join(", ")) } else { "unbenutzt".into() };
            let _ = writeln!(out, "## {record} (`{}`) — {how}\n", list[0].scale_name);
            out.push_str("| Schlüssel | Schwelle | Gezeigt deutsch | Gezeigt englisch | Ohne Zahl / Hinweis |\n");
            out.push_str("|---|---|---|---|---|\n");
            for rank in list {
                let reason = why(rank);
                let _ = writeln!(
                    out,
                    "| {} | {} | {} | {} | {reason} |",
                    rank.key,
                    rank.value,
                    shown(&rank.key, "de"),
                    shown(&rank.key, "en")
                );
                let missing = !table.iter().any(|(key, _)| key.eq_ignore_ascii_case(&rank.key));
                if used.contains(*id) && missing && rank.value >= 1 {
                    let _ = writeln!(
                        open,
                        "- {record}: `{}` ({}, Schwelle {}): {reason}",
                        rank.key,
                        shown(&rank.key, "de"),
                        rank.value
                    );
                }
            }
            out.push('\n');
        }
        out.push_str("## Ohne Zahl, obwohl die Leiter benutzt wird\n\n");
        out.push_str(if open.is_empty() { "Keiner.\n" } else { &open });
        std::fs::write(var("VERSEKIT_LIST"), out).unwrap();
        println!("used {} leitern {} table {}", used.len(), ladders.len(), table.len());
    }
}
