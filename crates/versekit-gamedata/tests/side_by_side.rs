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

//! The side-by-side reading of the queries (`GameData::prepare`) on the small synthetic `Data.p4k`: it gives what
//! each reader gives alone, and a cancelled or failed reading keeps nothing.

mod common;

use std::fs;

use common::{channel, run_root};
use p4kx_extraction::CancelToken;
use p4kx_testkit::{ArchiveBuilder, TestEntry, write_build_manifest};
use versekit_gamedata::query_generation::Wanted;
use versekit_gamedata::{Error, GameData};

#[test]
fn the_contracts_read_side_by_side_are_those_each_reader_reads_alone() {
    let folder = channel("side-by-side");
    let alone = GameData::open(&folder).unwrap();
    let contracts = alone.contract_catalog().unwrap();
    let locations = alone.location_catalog().unwrap();
    let ranks = alone.rank_thresholds(&contracts).unwrap();

    let together = GameData::open(&folder).unwrap();
    let generation = together.prepare(Wanted::CONTRACTS, None).expect("the side-by-side reading");
    assert_eq!(generation.holds(), Wanted::CONTRACTS);
    assert_eq!(values(&together.contract_catalog().unwrap()), values(&contracts));
    assert_eq!(together.location_catalog().unwrap(), locations);
    assert_eq!(together.rank_thresholds(&contracts).unwrap(), ranks);
    let rows = values(&contracts);
    assert!(rows["contracts"].as_array().is_some_and(|rows| !rows.is_empty()), "the fixture has contracts to compare");
}

/// A contract catalog without the origins of its fields, which only the checked queries give and no reader takes.
fn values(catalog: &[u8]) -> serde_json::Value {
    let mut catalog: serde_json::Value = serde_json::from_slice(catalog).unwrap();
    for contract in catalog["contracts"].as_array_mut().into_iter().flatten() {
        contract.as_object_mut().unwrap().remove("fieldOrigins");
    }
    catalog
}

#[test]
fn a_cancelled_reading_keeps_nothing() {
    let game = GameData::open(channel("side-by-side-cancelled")).unwrap();
    let cancel = CancelToken::new();
    cancel.cancel();
    assert!(matches!(game.prepare(Wanted::CONTRACTS, Some(&cancel)), Err(Error::Cancelled)));
    assert!(matches!(game.prepare_or_note(Wanted::ALL, Some(&cancel), "test"), Err(Error::Cancelled)));
    // Nothing was kept: the next reading reads again and is the one kept.
    assert_eq!(
        game.prepare(Wanted::CONTRACTS, None).expect("a reading after the cancelled one").holds(),
        Wanted::CONTRACTS
    );
}

#[test]
fn equipment_that_falls_short_makes_no_generation() {
    // The fixture holds blueprints and contracts but no ship: the slots of such an archive are no reading to keep.
    let folder = channel("side-by-side-short");
    let game = GameData::open(&folder).unwrap();
    let short = game.prepare(Wanted::ALL, None).expect_err("no ships, no generation");
    assert!(matches!(short, Error::Slots { .. }), "{short:?}");
    assert!(
        versekit_core::errors::chain_text(&short).contains("falls short"),
        "{}",
        versekit_core::errors::chain_text(&short)
    );
    // The contracts of the same archive are read on their own then, and the slots stay unwritten.
    assert!(game.prepare_or_note(Wanted::ALL, None, "test").is_ok());
    assert!(game.contract_catalog().is_ok());
    let forge = game.dataforge_bytes().unwrap();
    assert!(game.slots_and_mining_from(forge).is_err(), "no slot files from equipment that falls short");
}

#[test]
fn a_broken_dataforge_makes_no_generation() {
    let folder = run_root().join("side-by-side-broken").join("LIVE");
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    ArchiveBuilder::new()
        .entry(TestEntry::stored("Data\\Game2.dcb", b"not a DataForge".to_vec()))
        .write_to(folder.join("Data.p4k"))
        .unwrap();
    write_build_manifest(&folder, "sc-alpha-4.12.0", "4.12.150.1", "13000000", "00000000-0000-0000-0000-000000000000")
        .unwrap();
    let game = GameData::open(&folder).unwrap();
    let broken = game.prepare(Wanted::ALL, None).expect_err("a broken DataForge gives no reading");
    assert!(!matches!(broken, Error::Cancelled | Error::ArchiveChanged), "{broken:?}");
    // The reading goes on without it, and every reader fails on its own as before.
    assert!(game.prepare_or_note(Wanted::ALL, None, "test").is_ok());
    assert!(game.contract_catalog().is_err());
}
