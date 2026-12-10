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

//! The self-test against a real archive, which is only read: the stand is read anew, kept in a throwaway data folder
//! next to copies of the stands before, and tested the way the program does it. Prints numbers only.
//!
//! `VERSEKIT_P4K` names the channel folder, `VERSEKIT_SELFTEST_DATA` a flat copy of the stands (this test writes
//! into it). Run with `cargo test -p versekit-gamedata --release --test selftest_real -- --ignored --nocapture`.

use versekit_core::paths::{Host, Paths};
use versekit_core::pypath::Flavor;
use versekit_core::stock_data::{NO_NUMBER, StockData};
use versekit_core::{envvars, selftest, stands};
use versekit_gamedata::{GameData, Language, commodity_names, stand_read, storage_places};

#[test]
#[ignore = "reads a real archive"]
fn a_stand_read_from_a_real_archive_says_nothing() {
    let folder = std::env::var("VERSEKIT_P4K").expect("VERSEKIT_P4K");
    let root = std::env::var("VERSEKIT_SELFTEST_DATA").expect("VERSEKIT_SELFTEST_DATA");
    let paths = Paths::new(Host::new(Flavor::native(), &[(envvars::ENV_HOME, root.as_str())], &root));
    let archive = std::path::Path::new(&folder).join("Data.p4k");
    let game = GameData::open_file_after(&archive, &|| true, versekit_core::archive_lock::POLL).expect("the archive");
    let new = stand_read::read_stand(&game, "2026-01-01").expect("a stand");
    let entries: usize = new.areas.values().map(|area| area.entries.len()).sum();
    println!("{} {}: {} lists, {entries} entries, probe {:?}", new.channel, new.build, new.areas.len(), new.probe);

    // Against every kept stand of the channel, the same build read before included.
    let mut found = Vec::new();
    for info in stands::list(&paths).iter().filter(|info| info.channel == new.channel) {
        let before = stands::load(&paths, &info.channel, &info.build).expect("a kept stand");
        let here = selftest::check(Some(&before), &new, &[]);
        println!("  against {} ({}): {} findings", info.build, before.reader, here.len());
        found.extend(here.iter().map(selftest::Finding::text));
    }
    stand_read::finish(&paths, new);
    let notice = selftest::notice(&paths);
    println!("notice of the program's own way: {notice:?}");

    let texts = game.localization(Language::English).expect("texts");
    let bytes = game.dataforge_bytes().expect("the database");
    let forge = p4kx_dataforge::DataForge::open(&bytes).expect("forge");
    let places = storage_places::extract(&forge, &texts);
    println!("storage locations: {}", places.len());
    let file = paths.app_file(storage_places::FILE);
    storage_places::keep_current_with(&archive, "en", &file, || Ok(places));

    // The goods of the game next to the goods list of the folder (a copy of `lager-katalog.json`, or the one built in).
    let names = paths.app_file(commodity_names::FILE);
    commodity_names::keep_current(&archive, &names);
    let stock = StockData::load(|file| paths.app_file(file));
    let mut new_goods: Vec<&str> = stock
        .choices()
        .values()
        .filter(|choice| choice.material == Some(NO_NUMBER))
        .map(|choice| choice.name.as_str())
        .collect();
    new_goods.sort_unstable();
    println!("goods of the game the list does not have: {}: {new_goods:?}", new_goods.len());

    assert_eq!(found, Vec::<String>::new());
    assert_eq!(notice, None);
}
