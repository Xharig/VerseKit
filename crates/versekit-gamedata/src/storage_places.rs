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

//! The storage locations of the game: every place the records of type `LandingZoneInventory` list, named with the
//! text the `name` of its `StarMapObject` points to, always in English: the Basetool keeps its places in English,
//! whatever the language of the game. Places without a text and templates stay out; places of the same name count
//! once.
//!
//! The list is read once per state of the `Data.p4k` and kept as `orte-spiel.json`
//! (`versekit_core::places`), where the stock joins it to its own lists. A read that finds no places, or less than
//! half of those of the last one, keeps the old list and notes it: the game data may have been rebuilt.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use p4kx_dataforge::{DataForge, TreeBuilder, Value};
use versekit_core::jsonio::{self, Newline, Value as Json};

use crate::quality_goods::{Keep, archive_stamp};
use crate::{Error, Language, Localization};

/// The file in the data folder.
pub use versekit_core::places::GAME_FILE as FILE;
use versekit_core::places::GAME_FORMAT as FORMAT;
/// The type of the records that list the storage locations.
const LIST_TYPE: &str = "LandingZoneInventory";
/// The type of the records that are places.
const MAP_TYPE: &str = "StarMapObject";

/// The names of the storage locations the DataForge `forge` lists, sorted without case, each once.
pub fn extract(forge: &DataForge<'_>, texts: &Localization) -> Vec<String> {
    let mut builder = TreeBuilder::new();
    let mut listed = HashSet::new();
    for record in forge.records() {
        if record.type_name().ok() != Some(LIST_TYPE) {
            continue;
        }
        let Ok(tree) = builder.build(&record) else { continue };
        let Some(Value::Array(entries)) = tree.field("locations") else { continue };
        for entry in entries {
            let Value::Struct(entry) = entry else { continue };
            if let Some(Value::Reference(place)) = entry.field("location") {
                listed.insert(place.guid().to_string());
            }
        }
    }
    let mut keys: HashMap<String, String> = HashMap::new();
    for record in forge.records() {
        let (Ok(MAP_TYPE), Ok(name)) = (record.type_name(), record.name()) else { continue };
        let guid = record.guid().to_string();
        if !listed.contains(&guid) || name.to_lowercase().ends_with("_template") {
            continue;
        }
        let Ok(tree) = builder.build(&record) else { continue };
        if let Some(Value::Locale(key) | Value::String(key)) = tree.field("name") {
            keys.insert(guid, (*key).to_string());
        }
    }
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    for key in keys.values() {
        let Some(text) = texts.get(key) else { continue };
        let text = text.trim();
        if text.is_empty() || text.starts_with('@') || text.contains("PLACEHOLDER") || text.contains("UNINITIALIZED") {
            continue;
        }
        names.entry(text.to_lowercase()).or_insert_with(|| text.to_string());
    }
    names.into_values().collect()
}

/// What the last read left in `file`: its stamp and its names.
fn stored(file: &str) -> (Option<String>, Vec<String>) {
    let stamp = jsonio::read_json(file)
        .ok()
        .filter(|data| data.get("format") == Some(&Json::int(FORMAT)))
        .and_then(|data| data.get("stand").and_then(Json::as_str).map(str::to_string));
    (stamp, versekit_core::places::game_in(file))
}

fn write(file: &str, stamp: &str, names: &[String]) -> Keep {
    let data = Json::Object(vec![
        ("format".into(), Json::int(FORMAT)),
        ("stand".into(), Json::str(stamp)),
        ("orte".into(), Json::Array(names.iter().map(Json::str).collect())),
    ]);
    match jsonio::write_text_atomic(file, &jsonio::dumps(&data, None, false), Newline::Keep) {
        Ok(()) => Keep::Written,
        Err(error) if versekit_core::writeguard::refused(&error) => Keep::Refused,
        Err(error) => Keep::Failed(error.to_string()),
    }
}

/// Reads the places with `read` and writes `file` when it does not belong to the archive at `archive` and
/// `language` as they are now. Gives [`Keep::TooFew`] where the old list stays.
pub fn keep_current_with(
    archive: &Path,
    language: &str,
    file: &str,
    read: impl FnOnce() -> Result<Vec<String>, Error>,
) -> Keep {
    let Some(stamp) = archive_stamp(archive) else { return Keep::NoArchive };
    let stamp = format!("{stamp} {language}");
    let (last, old) = stored(file);
    if last.as_deref() == Some(stamp.as_str()) {
        return Keep::Current;
    }
    let names = match read() {
        Ok(names) => names,
        Err(error) => return Keep::Failed(error.to_string()),
    };
    if names.is_empty() || names.len() * 2 < old.len() {
        versekit_core::errors::note(
            "lagerorte",
            &format!("Nur {} Lagerorte in den Spieldaten (bisher {}), alte Liste bleibt", names.len(), old.len()),
        );
        // The old list under the new stamp: said once per patch, and the archive is not read at every start.
        return match write(file, &stamp, &old) {
            Keep::Written => Keep::TooFew(names.len()),
            other => other,
        };
    }
    write(file, &stamp, &names)
}

/// The language of the names.
const NAMES_IN: Language = Language::English;

/// The storage locations of the opened game.
fn read(game: &crate::GameData) -> Result<Vec<String>, Error> {
    let texts = game.localization(NAMES_IN)?;
    let bytes = game.dataforge_bytes()?;
    let forge = DataForge::open(&bytes)
        .map_err(|source| Error::DataForge { entry: "Data\\Game2.dcb".to_string(), source: Box::new(source) })?;
    Ok(extract(&forge, &texts))
}

/// Keeps the list of the data folder of `paths` current for its archive: reads the game database (seconds) only
/// after a patch. Without a game nothing happens.
pub fn keep(paths: &versekit_core::paths::Paths) -> Option<Keep> {
    let archive = paths.archive_file()?;
    let _topic = versekit_core::archive_lock::reading_for("signatures");
    let outcome = keep_current_with(Path::new(&archive), NAMES_IN.code(), &paths.app_file(FILE), || {
        read(&crate::GameData::open_file(Path::new(&archive))?)
    });
    if let Keep::Failed(reason) = &outcome {
        versekit_core::errors::record("lagerorte.keep", reason);
    }
    Some(outcome)
}

#[cfg(test)]
mod tests {
    use p4kx_testkit::{
        ArchiveBuilder, DataForgeBuilder, TestEntry, TestInstance, TestRecord, TestStruct, TestType, TestValue,
    };

    use super::*;

    fn place(guid: u128, name: &str, key: &str) -> TestRecord {
        TestRecord::new(
            guid,
            MAP_TYPE,
            format!("{MAP_TYPE}.{name}"),
            format!("libs/foundry/records/starmap/{name}.xml"),
        )
        .value("name", TestValue::text(key))
    }

    #[test]
    fn the_listed_places_are_named_once_without_templates_and_unnamed_ones() {
        let entry = |guid: u128| {
            TestValue::Struct(TestInstance::new("InventoryLocation").value("location", TestValue::Reference(guid)))
        };
        let forge = DataForgeBuilder::new()
            .version(8)
            .structure(TestStruct::new(MAP_TYPE).field("name", TestType::Locale))
            .structure(TestStruct::new("InventoryLocation").field("location", TestType::ReferenceTo(MAP_TYPE.into())))
            .structure(TestStruct::new(LIST_TYPE).array("locations", TestType::Class("InventoryLocation".into())))
            .record(place(1, "Orison", "@orison"))
            .record(place(2, "Kaboos_001", "@kaboos"))
            .record(place(3, "Kaboos_002", "@kaboos"))
            .record(place(4, "Rest_TEMPLATE", "@orison_template"))
            .record(place(5, "Nameless", "@no_such_key"))
            .record(place(6, "Not_Listed", "@elsewhere"))
            .record(
                TestRecord::new(9, LIST_TYPE, "LandingZoneInventory.a", "libs/foundry/records/a.xml")
                    .value("locations", TestValue::Array([1, 2, 3, 4, 5].map(entry).to_vec())),
            )
            .build();
        let ini = "orison=Orison\r\nkaboos=Kaboos\r\norison_template=Template\r\nelsewhere=Elsewhere\r\n";
        let texts = Localization::from_files(Language::English, ini.as_bytes(), None).expect("texts");
        let forge = DataForge::open(&forge).expect("forge");
        assert_eq!(extract(&forge, &texts), ["Kaboos", "Orison"]);
    }

    #[test]
    fn the_places_of_an_archive_are_named_in_english_and_no_german_name_comes_through() {
        let forge = DataForgeBuilder::new()
            .version(8)
            .structure(TestStruct::new(MAP_TYPE).field("name", TestType::Locale))
            .structure(TestStruct::new("InventoryLocation").field("location", TestType::ReferenceTo(MAP_TYPE.into())))
            .structure(TestStruct::new(LIST_TYPE).array("locations", TestType::Class("InventoryLocation".into())))
            .record(place(1, "ArcCorp_045", "@area"))
            .record(TestRecord::new(9, LIST_TYPE, "LandingZoneInventory.a", "libs/foundry/records/a.xml").value(
                "locations",
                TestValue::Array(vec![TestValue::Struct(
                    TestInstance::new("InventoryLocation").value("location", TestValue::Reference(1)),
                )]),
            ))
            .build();
        let dir = versekit_core::testdir::Dir::new("lagerorte-englisch");
        let archive = dir.path().join("Data.p4k");
        let ini = |name: &str| format!("\u{feff}area={name}\r\n").into_bytes();
        ArchiveBuilder::new()
            .entry(TestEntry::zstd("Data\\Game2.dcb", forge))
            .entry(TestEntry::stored("Data\\Localization\\english\\global.ini", ini("ArcCorp Mining Area 045")))
            .entry(TestEntry::stored(
                "Data\\Localization\\german_(germany)\\global.ini",
                ini("ArcCorp-Bergbaugebiet 045"),
            ))
            .write_to(&archive)
            .unwrap();
        let game = crate::GameData::open_file_after(&archive, &|| true, std::time::Duration::ZERO).expect("game");
        assert_eq!(read(&game).expect("places"), ["ArcCorp Mining Area 045"]);
    }

    #[test]
    fn a_read_with_far_fewer_places_keeps_the_old_list_and_says_so() {
        let dir = versekit_core::testdir::Dir::new("lagerorte");
        let archive = dir.path().join("Data.p4k");
        let file = dir.path().join("orte-spiel.json").to_string_lossy().into_owned();
        let names = |count: usize| (0..count).map(|n| format!("Place {n}")).collect::<Vec<_>>();
        let read = |count: usize, language: &str| keep_current_with(&archive, language, &file, || Ok(names(count)));
        assert!(matches!(read(10, "en"), Keep::NoArchive));
        std::fs::write(&archive, "one").unwrap();
        assert!(matches!(read(10, "en"), Keep::Written));
        assert!(matches!(read(0, "en"), Keep::Current), "the same stand is not read again");
        std::fs::write(&archive, "patched").unwrap();
        let (outcome, noted) = versekit_core::errors::captured(|| read(4, "en"));
        assert!(matches!(outcome, Keep::TooFew(4)), "{outcome:?}");
        assert!(noted.iter().any(|n| n.note && n.label == "lagerorte"), "{noted:?}");
        assert_eq!(versekit_core::places::game_in(&file), names(10), "the old list stays");
        assert!(matches!(read(4, "en"), Keep::Current), "said once per patch");
        assert!(matches!(read(5, "de"), Keep::Written), "half is enough, and another language reads anew");
        assert_eq!(versekit_core::places::game_in(&file).len(), 5);
        assert!(matches!(read(0, "en"), Keep::TooFew(0)), "none at all never replaces a list");
        assert_eq!(versekit_core::places::game_in(&file).len(), 5);
    }
}
