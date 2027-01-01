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

//! Size, class, grade and maker of every item of the game, by the GUID of its record: what the catalog of the shops
//! shows ([`versekit_core::shops::ITEM_TRAITS_FILE`]). Class and grade are the lines the game prints in the English
//! description of the item (`Class: Military`, `Grade: B`).

use p4kx_dataforge::DataForge;
use versekit_core::jsonio::{self, Newline, Value};
use versekit_core::shops::{ITEM_TRAITS_FORMAT, ItemTraits};

use crate::catalog::{class_line, described, starts_with_ignore_case};
use crate::corrections::CatalogFixes;
use crate::fields::{Trees, class_name, component, integer, locale_key, structure};
use crate::{Error, Localization};

/// The record path prefix of the items.
const ITEM_PREFIX: &str = "libs/foundry/records/entities/scitem/";

/// What the DataForge `bytes` say of every item that has anything to say, ordered by GUID.
///
/// # Errors
///
/// The error of the DataForge.
pub fn from_dataforge(
    bytes: &[u8],
    texts: &Localization,
    fixes: &CatalogFixes,
) -> Result<Vec<(String, ItemTraits)>, Error> {
    let forge = DataForge::open(bytes)
        .map_err(|source| Error::DataForge { entry: "Data\\Game2.dcb".to_string(), source: Box::new(source) })?;
    let mut trees = Trees::new(&forge);
    let items: Vec<_> = forge
        .records()
        .filter(|record| {
            record.type_name().is_ok_and(|name| name == "EntityClassDefinition")
                && record.record_path().is_ok_and(|path| starts_with_ignore_case(path, ITEM_PREFIX))
        })
        .map(|record| record.guid())
        .collect();
    let mut found = Vec::new();
    for guid in items {
        let Some(tree) = trees.once(guid) else { continue };
        let definition = structure(component(&tree, "SAttachableComponentParams"), "AttachDef");
        if definition.is_none() {
            continue;
        }
        let description =
            locale_key(structure(definition, "Localization"), "Description").and_then(|key| texts.english(key));
        let id = tree.guid().to_string().to_ascii_lowercase();
        let maker = trees.follow(definition, "Manufacturer").map(|maker| {
            let record = maker.guid().to_string();
            let key = locale_key(structure(Some(maker.root()), "Localization"), "Name");
            let name = key.and_then(|key| texts.english(key));
            let shown = name.clone().unwrap_or_default();
            let meant = fixes.maker(&id, Some(&record), &shown).map(str::to_string);
            (meant, name, class_name(&maker).to_string())
        });
        let stated = description.as_deref().and_then(|d| described(d, "Manufacturer"));
        let maker = match maker {
            Some((Some(meant), ..)) => Some(meant),
            Some((None, name, code)) => {
                // A record without a name has only its code: no maker to show unless the description names one.
                let named = name.is_some() || crate::makers::shown(None, stated.as_deref()).is_some();
                let record = crate::makers::record_name(name.as_deref(), &code);
                crate::makers::shown(Some(&record), stated.as_deref()).filter(|_| named)
            }
            None => crate::makers::shown(None, stated.as_deref()),
        };
        let traits = ItemTraits {
            size: integer(definition, "Size"),
            class: description.as_deref().and_then(class_line).unwrap_or_default(),
            grade: description
                .as_deref()
                .and_then(|d| described(d, "Grade"))
                .filter(|g| matches!(g.as_str(), "A" | "B" | "C" | "D"))
                .unwrap_or_default(),
            maker: maker.unwrap_or_default(),
        };
        if !traits.class.is_empty() || !traits.grade.is_empty() || !traits.maker.is_empty() {
            found.push((id, traits));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(found)
}

/// Writes `items` to `file`. A reading that found nothing or far less than the file holds leaves it as it is and
/// says so in the error log.
///
/// # Errors
///
/// The error of the writing.
pub fn keep(file: &str, items: &[(String, ItemTraits)], build: Option<&str>) -> std::io::Result<()> {
    let before = jsonio::read_json(file)
        .ok()
        .and_then(|root| root.get("teile").and_then(Value::as_object).map(Vec::len))
        .unwrap_or(0);
    if versekit_core::list_guard::refuses("values.item_traits", "item traits", items.len(), before) {
        return Ok(());
    }
    let entries = items
        .iter()
        .map(|(guid, t)| {
            let fields = vec![
                ("groesse".to_string(), t.size.map_or(Value::Null, Value::int)),
                ("klasse".to_string(), Value::str(&t.class)),
                ("guete".to_string(), Value::str(&t.grade)),
                ("hersteller".to_string(), Value::str(&t.maker)),
            ];
            (guid.clone(), Value::Object(fields))
        })
        .collect();
    let value = Value::Object(vec![
        ("format".to_string(), Value::int(ITEM_TRAITS_FORMAT)),
        ("spielversion".to_string(), Value::str(build.unwrap_or_default())),
        ("teile".to_string(), Value::Object(entries)),
    ]);
    jsonio::write_text_atomic(file, &jsonio::dumps(&value, None, false), Newline::Native)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(count: usize) -> Vec<(String, ItemTraits)> {
        (0..count)
            .map(|n| {
                let traits =
                    ItemTraits { size: Some(2), class: "Military".into(), grade: "A".into(), maker: "Wen".into() };
                (format!("guid-{n:03}"), traits)
            })
            .collect()
    }

    #[test]
    fn the_traits_are_read_back_and_a_far_smaller_reading_keeps_the_file() {
        let folder = std::env::temp_dir().join(format!("versekit-traits-{}", versekit_core::testdir::run_tag()));
        std::fs::create_dir_all(&folder).expect("folder");
        let file = folder.join(versekit_core::shops::ITEM_TRAITS_FILE).to_string_lossy().into_owned();
        keep(&file, &items(30), Some("4.10")).expect("written");
        let back = versekit_core::shops::read_item_traits(&file);
        assert_eq!(back.len(), 30);
        assert_eq!(back.get("guid-000"), Some(&items(1)[0].1));
        keep(&file, &items(2), Some("4.11")).expect("refused");
        keep(&file, &[], Some("4.11")).expect("refused");
        assert_eq!(versekit_core::shops::read_item_traits(&file).len(), 30, "the kept list stays");
        keep(&file, &items(25), Some("4.11")).expect("written");
        assert_eq!(versekit_core::shops::read_item_traits(&file).len(), 25);
        let _ = std::fs::remove_dir_all(folder);
    }
}
