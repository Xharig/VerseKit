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

//! One preset of the telemetry as a file, to hand it on. The file holds the name of the preset, its values with
//! their sizes and when they appear, and nothing about the player or the computer. A file of someone else is read
//! with care: it has a largest size, unknown values are left out and named, and nothing of it is taken over unseen.

use std::io::Read;
use std::path::Path;

use super::board::{Kind, Preset, SIZES, Tile, When};
use crate::jsonio::{self, Value};
use crate::language;

/// The ending of a preset file.
pub const EXTENSION: &str = "versekit-preset.json";
/// The key that marks the file, with the version of its form.
const MARK: &str = "versekit_preset";
const FORM: i64 = 1;
/// The most bytes a file is read with: the whole catalogue stays far below it.
pub const MOST_BYTES: u64 = 64 * 1024;
/// The most characters of a name, and of a word named as unknown.
pub const MOST_NAME: usize = 40;
/// The most unknown words named.
const MOST_SKIPPED: usize = 12;

/// A preset read from a file, with what was left out of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    pub preset: Preset,
    /// What this version does not know, as the file words it.
    pub skipped: Vec<String>,
}

/// Why a file was not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The file could not be read.
    Unreadable,
    TooLarge,
    /// Not a preset of VerseKit.
    NotAPreset,
    /// Written in a form a later version brought.
    Newer,
}

impl Refused {
    pub fn text_key(self) -> &'static str {
        match self {
            Refused::Unreadable => "tm_datei_unlesbar",
            Refused::TooLarge => "tm_datei_zu_gross",
            Refused::NotAPreset => "tm_datei_kein_preset",
            Refused::Newer => "tm_datei_neuer",
        }
    }
}

/// A word of a file as it may be shown: without control characters and marks that turn the writing, and short.
fn clean(word: &str) -> String {
    let turns = |c: char| matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let kept: String = word.chars().filter(|c| !c.is_control() && !turns(*c)).take(MOST_NAME).collect();
    kept.trim().to_string()
}

/// The name suggested for the file of `preset`: its title in small letters without what a file name cannot hold.
pub fn file_name(preset: &Preset) -> String {
    let title: String = preset
        .title()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .take(MOST_NAME)
        .collect();
    let title = title.split('-').filter(|part| !part.is_empty()).collect::<Vec<_>>().join("-");
    let title = if title.is_empty() { "preset".to_string() } else { title };
    format!("{title}.{EXTENSION}")
}

/// `preset` as the text of its file.
pub fn to_text(preset: &Preset) -> String {
    let mut when = Vec::new();
    for tile in preset.tiles.iter().filter(|tile| tile.when != When::Always) {
        when.push((tile.key.clone(), Value::str(tile.when.saved())));
    }
    let values = preset.tiles.iter().map(|tile| Value::str(tile.saved())).collect();
    let file = vec![
        (MARK.to_string(), Value::int(FORM)),
        ("name".to_string(), Value::str(clean(&preset.title()))),
        ("werte".to_string(), Value::Array(values)),
        ("wann".to_string(), Value::Object(when)),
    ];
    jsonio::dumps(&Value::Object(file), Some(1), false)
}

/// The preset in the text of a file.
pub fn of_text(text: &str) -> Result<Opened, Refused> {
    let file = jsonio::loads(text.trim_start_matches('\u{feff}')).map_err(|_| Refused::NotAPreset)?;
    let form = match file.get(MARK) {
        Some(Value::Int(form)) => form.parse::<i64>().ok(),
        _ => None,
    };
    match form {
        Some(FORM) => {}
        Some(form) if form > FORM => return Err(Refused::Newer),
        _ => return Err(Refused::NotAPreset),
    }
    let Some(Value::Array(values)) = file.get("werte") else { return Err(Refused::NotAPreset) };
    let mut skipped: Vec<String> = Vec::new();
    let mut skip = |word: &str| {
        let word = clean(word);
        if skipped.len() < MOST_SKIPPED && !skipped.contains(&word) {
            skipped.push(word);
        }
    };
    let mut tiles: Vec<Tile> = Vec::new();
    for value in values {
        let Some(word) = value.as_str() else {
            skip("?");
            continue;
        };
        let Some(tile) = Tile::of(word) else {
            skip(word);
            continue;
        };
        // A size this version does not know shows the small one.
        if let Some((_, size)) = word.split_once(':')
            && tile.cells == SIZES[0].1
            && size != SIZES[0].0
            && size != "1x1"
        {
            skip(word);
        }
        if !tiles.iter().any(|t| t.key == tile.key) {
            tiles.push(tile);
        }
    }
    for tile in &mut tiles {
        let Some(word) = file.get("wann").and_then(|all| all.get(&tile.key)).and_then(Value::as_str) else {
            continue;
        };
        let choice = When::of(word).filter(|when| tile.entry().is_some_and(|e| When::choices(e).any(|c| c == *when)));
        match choice {
            Some(when) => tile.when = when,
            None => skip(word),
        }
    }
    let name = clean(file.get("name").and_then(Value::as_str).unwrap_or(""));
    let name = if name.is_empty() { language::t("tm_datei_ohne_namen") } else { name };
    Ok(Opened { preset: Preset { kind: Kind::Own, name, tiles, overlay: true }, skipped })
}

/// Reads the preset file at `path`.
pub fn open(path: &Path) -> Result<Opened, Refused> {
    let file = std::fs::File::open(path).map_err(|_| Refused::Unreadable)?;
    let mut bytes = Vec::new();
    file.take(MOST_BYTES + 1).read_to_end(&mut bytes).map_err(|_| Refused::Unreadable)?;
    if bytes.len() as u64 > MOST_BYTES {
        return Err(Refused::TooLarge);
    }
    of_text(&String::from_utf8(bytes).map_err(|_| Refused::NotAPreset)?)
}
