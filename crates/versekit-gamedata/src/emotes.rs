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

//! The emotes the game has switched off. The record `ChatEmoteRecord` lists every emote in its variants
//! (`@chat_emote_bow`, `@chat_emote_bow1` …), each `enabled` or not; the action of the game is named after it
//! (`emote_bow`). An action with no variant left does nothing in the game.
//!
//! They are read once per state of the `Data.p4k` (size and time) and kept as `emotes-spieldaten.json` in the data
//! folder, where the interface of the Stream Deck reads them ([`versekit_core::emotes`]).

use std::collections::BTreeMap;
use std::path::Path;

use p4kx_dataforge::DataForge;
use versekit_core::jsonio::{self, Newline, Value as Json};

pub use versekit_core::emotes::FILE;

use crate::Error;
use crate::fields::{boolean, locale_key, structs};
use crate::quality_goods::{Keep, archive_stamp};

/// The layout of [`FILE`].
pub const FORMAT: i64 = 1;
/// The record type with the emotes.
const EMOTES_TYPE: &str = "ChatEmoteRecord";
/// What the key of an emote starts with.
const KEY_START: &str = "@chat_emote_";
/// Fewer emotes mean the database was not understood: then nothing is kept.
pub const MINIMUM: usize = 20;

/// The emotes of the DataForge `bytes` by the action of the game (`emote_bow`), and whether any variant of it is
/// switched on.
///
/// # Errors
///
/// [`Error::DataForge`] when the bytes are no readable DataForge.
pub fn from_dataforge(bytes: &[u8]) -> Result<BTreeMap<String, bool>, Error> {
    let forge = DataForge::open(bytes)
        .map_err(|source| Error::DataForge { entry: "Data\\Game2.dcb".to_string(), source: Box::new(source) })?;
    let mut builder = p4kx_dataforge::TreeBuilder::new();
    let mut emotes = BTreeMap::new();
    for record in forge.records() {
        if record.type_name().ok() != Some(EMOTES_TYPE) {
            continue;
        }
        let Ok(tree) = builder.build(&record) else { continue };
        for emote in structs(Some(tree.root()), "packs").flat_map(|pack| structs(Some(pack), "emotes")) {
            let Some(name) = locale_key(Some(emote), "emoteType").and_then(|key| key.strip_prefix(KEY_START)) else {
                continue;
            };
            let Some(enabled) = boolean(Some(emote), "enabled") else { continue };
            let action = format!("emote_{}", name.trim_end_matches(|c: char| c.is_ascii_digit()));
            *emotes.entry(action).or_insert(false) |= enabled;
        }
    }
    Ok(emotes)
}

/// The text of [`FILE`] for the emotes read from an archive with `stamp`: those switched off.
pub fn file_text(stamp: &str, emotes: &BTreeMap<String, bool>) -> String {
    let off = emotes.iter().filter(|(_, enabled)| !**enabled).map(|(action, _)| Json::str(action)).collect();
    let data = Json::Object(vec![
        ("format".into(), Json::int(FORMAT)),
        ("stand".into(), Json::str(stamp)),
        (versekit_core::emotes::FIELD_OFF.into(), Json::Array(off)),
    ]);
    jsonio::dumps(&data, None, false)
}

/// Whether `file` was read from an archive with `stamp`, in the current layout.
fn is_current(file: &str, stamp: &str) -> bool {
    let Ok(read) = jsonio::read_json(file) else { return false };
    read.get("stand").and_then(Json::as_str) == Some(stamp) && read.get("format") == Some(&Json::int(FORMAT))
}

/// Reads the emotes with `read` and writes `file` when it does not belong to the archive at `archive` as it is now.
pub fn keep_current_with(
    archive: &Path,
    file: &str,
    read: impl FnOnce() -> Result<BTreeMap<String, bool>, Error>,
) -> Keep {
    let Some(stamp) = archive_stamp(archive) else { return Keep::NoArchive };
    if is_current(file, &stamp) {
        return Keep::Current;
    }
    let emotes = match read() {
        Ok(emotes) => emotes,
        Err(error) => return Keep::Failed(error.to_string()),
    };
    if emotes.len() < MINIMUM {
        return Keep::TooFew(emotes.len());
    }
    match jsonio::write_text_atomic(file, &file_text(&stamp, &emotes), Newline::Keep) {
        Ok(()) => Keep::Written,
        Err(error) if versekit_core::writeguard::refused(&error) => Keep::Refused,
        Err(error) => Keep::Failed(error.to_string()),
    }
}

/// Keeps the file of the data folder of `paths` current for its archive and notes what went wrong: a failure in the
/// error log, too few emotes in the start trail. Without a game nothing happens.
pub fn keep(paths: &versekit_core::paths::Paths) -> Option<Keep> {
    let archive = paths.archive_file()?;
    let _topic = versekit_core::archive_lock::reading_for("signatures");
    let archive = Path::new(&archive);
    let outcome = keep_current_with(archive, &paths.app_file(FILE), || {
        from_dataforge(&crate::GameData::open_file(archive)?.dataforge_bytes()?)
    });
    match &outcome {
        Keep::Failed(reason) => versekit_core::errors::record("emotes.keep", reason),
        Keep::TooFew(count) => {
            versekit_core::trail::step(&format!("Emotes: nur {count} erkannt, nicht abgelegt"));
        }
        _ => {}
    }
    Some(outcome)
}

#[cfg(test)]
mod tests {
    use p4kx_testkit::{DataForgeBuilder, TestInstance, TestRecord, TestStruct, TestType, TestValue};

    use super::*;

    /// A database with these emotes: the key and whether it is switched on.
    fn forge(emotes: &[(&str, bool)]) -> Vec<u8> {
        let emotes = emotes
            .iter()
            .map(|(key, enabled)| {
                TestValue::Struct(
                    TestInstance::new("ChatEmoteData")
                        .value("emoteType", TestValue::text(*key))
                        .value("enabled", TestValue::Bool(*enabled)),
                )
            })
            .collect();
        let pack = TestValue::Struct(TestInstance::new("ChatEmotePack").value("emotes", TestValue::Array(emotes)));
        DataForgeBuilder::new()
            .version(8)
            .structure(
                TestStruct::new("ChatEmoteData").field("emoteType", TestType::Locale).field("enabled", TestType::Bool),
            )
            .structure(TestStruct::new("ChatEmotePack").array("emotes", TestType::Class("ChatEmoteData".into())))
            .structure(TestStruct::new(EMOTES_TYPE).array("packs", TestType::Class("ChatEmotePack".into())))
            .record(
                TestRecord::new(
                    0x7000,
                    EMOTES_TYPE,
                    "ChatEmoteRecord.ChatEmotePacks",
                    "libs/foundry/records/chatemoterecord/chatemoterecord.chatemotepacks.xml",
                )
                .value("packs", TestValue::Array(vec![pack])),
            )
            .build()
    }

    #[test]
    fn an_emote_is_switched_off_only_when_every_variant_of_it_is() {
        let read = from_dataforge(&forge(&[
            ("@chat_emote_bow", false),
            ("@chat_emote_bow1", false),
            ("@chat_emote_failure", false),
            ("@chat_emote_failure1", true),
            ("@chat_emote_failure2", false),
            ("@chat_emote_wave", true),
            ("@LOC_EMPTY", false),
        ]))
        .expect("read");
        let expected = [("emote_bow", false), ("emote_failure", true), ("emote_wave", true)];
        assert_eq!(read, expected.into_iter().map(|(name, on)| (name.to_string(), on)).collect());
    }

    #[test]
    fn a_patch_that_switches_an_emote_on_again_takes_it_out_of_the_file() {
        let dir = versekit_core::testdir::Dir::new("emotes");
        let archive = dir.path().join("Data.p4k");
        let home = dir.path().to_string_lossy().into_owned();
        let paths = versekit_core::paths::Paths::new(versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[("VERSEKIT_HOME", home.as_str())],
            &home,
        ));
        let file = paths.app_file(FILE);
        assert!(versekit_core::emotes::switched_off(&paths).is_empty(), "no file: nothing is said");
        assert_eq!(keep_current_with(&archive, &file, || unreachable!("no archive")), Keep::NoArchive);
        std::fs::write(&archive, b"p4k").unwrap();
        let emotes = |bow: bool| -> BTreeMap<String, bool> {
            let others = (0..MINIMUM).map(|n| (format!("emote_other_{n}"), true));
            others.chain([("emote_bow".to_string(), bow)]).collect()
        };
        assert_eq!(keep_current_with(&archive, &file, || Ok(emotes(false))), Keep::Written);
        assert_eq!(versekit_core::emotes::switched_off(&paths), ["emote_bow".to_string()].into());
        assert_eq!(keep_current_with(&archive, &file, || unreachable!("the same archive")), Keep::Current);
        std::fs::write(&archive, b"patched p4k").unwrap();
        assert_eq!(keep_current_with(&archive, &file, || Ok(BTreeMap::new())), Keep::TooFew(0));
        assert_eq!(versekit_core::emotes::switched_off(&paths).len(), 1, "the file stays");
        assert_eq!(keep_current_with(&archive, &file, || Ok(emotes(true))), Keep::Written);
        assert!(versekit_core::emotes::switched_off(&paths).is_empty());
    }

    /// The real archive (`VERSEKIT_P4K`, the path of a `Data.p4k`), read only.
    #[test]
    #[ignore = "needs a real Data.p4k"]
    fn the_real_archive_says_which_emotes_of_the_game_are_switched_off() {
        let Ok(archive) = std::env::var("VERSEKIT_P4K") else { return };
        let game = crate::GameData::open_file(Path::new(&archive)).expect("archive");
        let read = from_dataforge(&game.dataforge_bytes().expect("database")).expect("emotes");
        let off: Vec<&str> = read.iter().filter(|(_, enabled)| !**enabled).map(|(name, _)| name.as_str()).collect();
        println!("switched off: {off:?} of {}", read.len());
        for name in ["emote_bow", "emote_dance", "emote_sleep", "emote_taunt"] {
            assert_eq!(read.get(name), Some(&false), "{name}");
        }
        // Some of these have single variants switched off.
        for name in ["emote_agree", "emote_failure", "emote_salute", "emote_threaten", "emote_wave"] {
            assert_eq!(read.get(name), Some(&true), "{name}");
        }
    }
}
