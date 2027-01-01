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

//! The plugin folder `VerseKit` (`entry.tp`, the program, the icon, the licence), the file `VerseKit.tpp` (the
//! folder as a zip archive), the icon pack `VerseKit-Icons.tpi` and the ready made pages ([`crate::pages`]).
//!
//! The format of `entry.tp` as the documentation of Touch Portal states it (https://www.touch-portal.com/api/,
//! sections `description_file_*`, read 2026-12-05): API version 13 in the field `api` (`sdk` is deprecated since
//! API 7), sub categories inside the category, actions with `lines.action` / `lines.onhold` per language (the
//! presence of `onhold` offers „On Hold“), names per language only on actions (`name_de`). The archive holds one
//! folder without spaces in its name; icons are PNG of 24 x 24.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::actions::{self, GameAction, Group};
use crate::vk;
use versekit_core::language::Lang;
use versekit_core::streamdeck::Action;
pub use versekit_core::touchportal::PLUGIN_ID;

/// The API version of the documentation at https://www.touch-portal.com/api/ („Live version: 13.0“).
pub const API: u32 = 13;
/// The one state: `yes` or `no`.
pub const STATE_CONNECTED: &str = "com.xharig.versekit.touchportal.state.connected";
pub const FOLDER: &str = "VerseKit";
pub const PROGRAM: &str = "versekit-touchportal.exe";
pub const FILE: &str = "VerseKit.tpp";
const ICON: &str = "icon.png";
/// The icon pack, imported apart from the plugin („Import iconpack“).
pub const ICON_PACK: &str = "VerseKit-Icons.tpi";
const STYLES: &str = include_str!("../../../streamdeck-plugin/spielaktionen.json");

/// The symbol of VerseKit as drawn for small sizes.
const SYMBOL: &[u8] = include_bytes!("../../../assets/icon-source-small.png");
const LICENSE: &str = include_str!("../../../LICENSE");

/// The id in Touch Portal of the game action `action`.
pub fn action_id(action: &str) -> String {
    format!("{PLUGIN_ID}.act.{action}")
}

/// The action that searches the own stock, and its field.
pub fn search_action_id() -> String {
    format!("{PLUGIN_ID}.search")
}

pub fn search_data_id() -> String {
    format!("{PLUGIN_ID}.search.query")
}

fn stock_group_id() -> String {
    format!("{PLUGIN_ID}.group.stock")
}

fn search_action() -> Value {
    let line = |before: &str| format!("VerseKit: {before} {{${}$}}", search_data_id());
    json!({
        "id": search_action_id(),
        "name": "Stock: search item",
        "name_de": "Lager: Ware suchen",
        "type": "communicate",
        "subCategoryId": stock_group_id(),
        "lines": {"action": [
            {"language": "default", "data": [{"lineFormat": line("search my stock for")}]},
            {"language": "de", "data": [{"lineFormat": line("in meinem Lager suchen:")}]},
        ]},
        "data": [{"id": search_data_id(), "type": "text", "default": ""}],
    })
}

fn states() -> Vec<Value> {
    let mut out = vec![json!({
        "id": STATE_CONNECTED,
        "type": "choice",
        "desc": "VerseKit connected",
        "default": "no",
        "valueChoices": ["yes", "no"],
    })];
    out.extend(crate::live::definitions().into_iter().map(|def| {
        let default = if def.group == "Pictures" { "" } else { crate::live::NONE };
        json!({"id": def.id, "type": "text", "desc": def.desc, "default": default, "parentGroup": def.group})
    }));
    out
}

/// The id of the event of a switch state of [`crate::live::FLAGS`].
pub fn event_id(state: &str) -> String {
    format!("{PLUGIN_ID}.event.{state}")
}

/// One event per switch state („When <switch> is on/off“), the form of the Touch Portal API (`description_file_events`):
/// `type` communicate, `valueType` choice with its `valueChoices` and the `valueStateId` it watches. Without events the
/// tab „On Event“ of a button offers nothing of the plugin.
fn events() -> Vec<Value> {
    crate::live::FLAGS
        .iter()
        .map(|(state, key, on, off)| {
            let name = versekit_core::telemetry::catalog::CATALOG
                .iter()
                .find(|e| e.key == *key)
                .map_or_else(|| (*key).to_string(), |e| e.name_in(Lang::En));
            json!({
                "id": event_id(state),
                "name": format!("VerseKit: {name}"),
                "format": format!("When VerseKit {name} is $val"),
                "type": "communicate",
                "valueType": "choice",
                "valueChoices": [on, off],
                "valueStateId": crate::live::id(state),
            })
        })
        .collect()
}

fn sub_category_id(group: Group) -> String {
    format!("{PLUGIN_ID}.group.{}", group.id())
}

/// The version as one whole number: 5.9.0 is 50900.
pub fn version_number(version: &str) -> u32 {
    version
        .split(['-', '+'])
        .next()
        .unwrap_or("")
        .split('.')
        .map(|part| part.parse::<u32>().unwrap_or(0))
        .chain(std::iter::repeat(0))
        .take(3)
        .fold(0, |sum, part| sum * 100 + part)
}

/// The line of an action in the editor of Touch Portal, per language; `default` is English.
fn lines(english: &str, german: &str) -> Value {
    json!([
        {"language": "default", "data": [{"lineFormat": format!("VerseKit: {english}")}]},
        {"language": "de", "data": [{"lineFormat": format!("VerseKit: {german}")}]},
    ])
}

fn action_entry(action: &GameAction) -> Value {
    // A dangerous action goes to the game only after it was held, as on the Stream Deck: it is offered On Hold only.
    let dangerous = versekit_core::streamdeck::dangerous_by_itself(&action.id);
    let (english, german) = if dangerous {
        (format!("{} (hold 1 s)", action.english), format!("{} (1 s halten)", action.german))
    } else {
        (action.english.clone(), action.german.clone())
    };
    let mut kinds = serde_json::Map::new();
    if !dangerous {
        kinds.insert("action".into(), lines(&english, &german));
    }
    kinds.insert("onhold".into(), lines(&english, &german));
    json!({
        "id": action_id(&action.id),
        "name": english,
        "name_de": german,
        "type": "communicate",
        "subCategoryId": sub_category_id(action.group),
        "lines": kinds,
    })
}

/// A tile of VerseKit itself: pressed, not held.
fn own_entry(action: Action) -> Value {
    let (english, german) = (vk::name(action, Lang::En), vk::name(action, Lang::De));
    let mut entry = json!({
        "id": vk::action_id(action),
        "name": english,
        "name_de": german,
        "type": "communicate",
        "subCategoryId": vk::group_id(),
        "lines": {"action": lines(&english, &german)},
    });
    if action == Action::Page {
        let choices: Vec<String> = versekit_core::streamdeck::PAGES.iter().map(|p| vk::page_choice(p)).collect();
        let field = format!("{{${}$}}", vk::page_data_id());
        entry["lines"] = json!({"action": lines(&format!("{english} {field}"), &format!("{german} {field}"))});
        entry["data"] =
            json!([{"id": vk::page_data_id(), "type": "choice", "default": choices[0], "valueChoices": choices}]);
    }
    entry
}

/// The content of `entry.tp` for these actions.
pub fn entry(actions: &[GameAction]) -> Value {
    let icon = format!("%TP_PLUGIN_FOLDER%{FOLDER}/{ICON}");
    let mut groups: Vec<Value> =
        Group::ALL.iter().map(|g| json!({"id": sub_category_id(*g), "name": g.name(), "imagepath": icon})).collect();
    groups.insert(0, json!({"id": vk::group_id(), "name": "VerseKit", "imagepath": icon}));
    groups.push(json!({"id": stock_group_id(), "name": "My stock", "imagepath": icon}));
    let mut listed: Vec<Value> = actions.iter().map(action_entry).collect();
    listed.push(search_action());
    listed.extend(vk::ACTIONS.into_iter().map(own_entry));
    json!({
        "api": API,
        "version": version_number(env!("CARGO_PKG_VERSION")),
        "name": "VerseKit",
        "id": PLUGIN_ID,
        "configuration": {"colorDark": "#10141c", "colorLight": "#9ce430", "parentCategory": "games"},
        // Only the command for Windows: the package holds no program for another system, so Touch Portal on Linux or
        // macOS starts nothing (VerseKit sends keys on Windows and Linux, `key_send::send_player_keys`).
        "plugin_start_cmd_windows": format!("\"%TP_PLUGIN_FOLDER%{FOLDER}/{PROGRAM}\""),
        "categories": [{
            "id": format!("{PLUGIN_ID}.category"),
            "name": "VerseKit",
            "imagepath": icon,
            "subCategories": groups,
            "actions": listed,
            "events": events(),
            "states": states(),
        }],
    })
}

/// The symbol of VerseKit as a PNG of 24 x 24, white on nothing: Touch Portal asks for a „White icon with
/// transparent background“ (https://www.touch-portal.com/api/, `description_file_categories`) and shows a coloured
/// round mark as a white disc. The brightness of the mark becomes the opacity, so the dark parts stay see-through.
pub fn icon() -> std::io::Result<Vec<u8>> {
    let source = image::load_from_memory(SYMBOL).map_err(std::io::Error::other)?;
    let mut small = source.resize_exact(24, 24, image::imageops::FilterType::Lanczos3).to_rgba8();
    for pixel in small.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        // The brightest channel, so the green of the mark counts like the white of the helmet.
        let light = u16::from(r.max(g).max(b));
        // Spread, so the mark stands out at this size: the dark ground goes away, the light parts become solid.
        let solid = (light.saturating_sub(60) * 255 / 140).min(255);
        pixel.0 = [255, 255, 255, (solid * u16::from(a) / 255) as u8];
    }
    let mut out = std::io::Cursor::new(Vec::new());
    small.write_to(&mut out, image::ImageFormat::Png).map_err(std::io::Error::other)?;
    Ok(out.into_inner())
}

/// The icon pack: every game action as a symbol in the brand colour, named after the action, and the pictures of the
/// states, with `info.txt`, flat in a zip (the format of the blog post „Create your own icon packs for Touch Portal“).
///
/// # Errors
///
/// A symbol that cannot be drawn, or the writing of the archive.
pub fn icon_pack() -> std::io::Result<Vec<u8>> {
    let mut zip = versekit_core::zip::Builder::new((2026, 1, 1, 0, 0, 0));
    let info = "name=VerseKit\nauthor=Xharig\nlink=https://versekit.xharig.com\nbgcolor=#10141c\n";
    zip.add("info.txt", info.as_bytes()).map_err(|e| std::io::Error::other(e.0))?;
    for action in actions::all() {
        let picture = action_picture(&action.id)?;
        zip.add(&format!("{}.png", action.id), &picture).map_err(|e| std::io::Error::other(e.0))?;
    }
    for action in vk::ACTIONS {
        zip.add(&format!("{}.png", own_icon_name(action)), &own_picture(action)?)
            .map_err(|e| std::io::Error::other(e.0))?;
    }
    zip.finish().map_err(|e| std::io::Error::other(e.0))
}

/// The name of the picture of a tile of VerseKit itself, apart from those of the game actions.
pub fn own_icon_name(action: Action) -> String {
    format!("vk_{}", action.id())
}

/// The symbol of a tile of VerseKit itself, the one of its Stream Deck key.
///
/// # Errors
///
/// A symbol that cannot be drawn.
pub fn own_picture(action: Action) -> std::io::Result<Vec<u8>> {
    crate::icons::png(action.icon(), 256, 1.0).ok_or_else(|| std::io::Error::other(format!("no {}", action.icon())))
}

/// The symbol of the game action `action` as a PNG, the one of its Stream Deck key.
///
/// # Errors
///
/// A symbol that cannot be drawn.
pub fn action_picture(action: &str) -> std::io::Result<Vec<u8>> {
    let styles: Value = serde_json::from_str(STYLES).map_err(std::io::Error::other)?;
    let style = styles["aktionen"][action].as_str().unwrap_or("");
    let symbol = style.split(' ').nth(1).unwrap_or("");
    crate::icons::png(symbol, 256, 1.0).ok_or_else(|| std::io::Error::other(format!("{action}: {symbol}")))
}

/// Writes the folder into `target` and the installable file beside it; `program` is the content of the program.
/// Gives the file.
///
/// # Errors
///
/// What the writing reports.
pub fn write(target: &Path, program: Vec<u8>) -> std::io::Result<PathBuf> {
    let folder = target.join(FOLDER);
    if folder.exists() {
        std::fs::remove_dir_all(&folder)?;
    }
    std::fs::create_dir_all(&folder)?;
    let entry = serde_json::to_string_pretty(&entry(&actions::all())).map_err(std::io::Error::other)?;
    let all = [
        ("entry.tp", entry.into_bytes()),
        (ICON, icon()?),
        ("LICENSE.txt", LICENSE.as_bytes().to_vec()),
        (versekit_licences::FILE, versekit_licences::TEXT.as_bytes().to_vec()),
        (PROGRAM, program),
    ];
    // A fixed time: the same sources give the same file.
    let mut zip = versekit_core::zip::Builder::new((2026, 1, 1, 0, 0, 0));
    for (name, bytes) in &all {
        std::fs::write(folder.join(name), bytes)?;
        zip.add(&format!("{FOLDER}/{name}"), bytes).map_err(|e| std::io::Error::other(e.0))?;
    }
    std::fs::write(target.join(ICON_PACK), icon_pack()?)?;
    for german in [true, false] {
        let language = if german { "de" } else { "en" };
        std::fs::write(target.join(crate::pages::file_name(language)), crate::pages::export(german)?)?;
    }
    let file = target.join(FILE);
    std::fs::write(&file, zip.finish().map_err(|e| std::io::Error::other(e.0))?)?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The actions of `spielaktionen.json`, read here on its own so a loss on the way to `entry.tp` shows.
    fn source_actions() -> Vec<String> {
        let source: Value =
            serde_json::from_str(include_str!("../../../streamdeck-plugin/spielaktionen.json")).expect("json");
        source["aktionen"].as_object().expect("aktionen").keys().cloned().collect()
    }

    /// Every switch state has an event with the fields the API of Touch Portal requires, watching a declared state and
    /// offering exactly the words that state reads.
    #[test]
    fn every_switch_state_is_an_event_with_the_required_fields() {
        let entry = entry(&actions::all());
        let category = &entry["categories"][0];
        let events = category["events"].as_array().expect("events");
        assert_eq!(events.len(), crate::live::FLAGS.len());
        let states: Vec<&str> =
            category["states"].as_array().expect("states").iter().filter_map(|s| s["id"].as_str()).collect();
        let mut ids = std::collections::HashSet::new();
        for (event, (state, _, on, off)) in events.iter().zip(crate::live::FLAGS) {
            for field in ["id", "name", "format", "type", "valueType", "valueChoices", "valueStateId"] {
                assert!(!event[field].is_null(), "{state}: {field}");
            }
            assert_eq!(event["type"], "communicate");
            assert_eq!(event["valueType"], "choice");
            assert!(event["format"].as_str().expect("format").contains("$val"), "{state}");
            assert_eq!(event["valueChoices"], json!([on, off]));
            let watched = event["valueStateId"].as_str().expect("state");
            assert_eq!(watched, crate::live::id(state));
            assert!(states.contains(&watched), "{state}: not declared");
            assert!(ids.insert(event["id"].as_str().expect("id").to_string()), "{state}: id twice");
        }
    }

    #[test]
    fn entry_tp_has_the_required_fields_and_every_game_action() {
        let text = serde_json::to_string(&entry(&actions::all())).expect("json");
        let entry: Value = serde_json::from_str(&text).expect("valid JSON");
        assert_eq!(entry["api"], 13);
        assert!(entry["version"].as_u64().is_some_and(|v| v > 0));
        for field in ["name", "id", "plugin_start_cmd_windows"] {
            assert!(entry[field].as_str().is_some_and(|v| !v.is_empty()), "{field}");
        }
        let category = &entry["categories"][0];
        for field in ["id", "name"] {
            assert!(category[field].as_str().is_some_and(|v| !v.is_empty()), "category {field}");
        }
        let state = &category["states"][0];
        for field in ["id", "type", "desc", "default"] {
            assert!(state[field].as_str().is_some_and(|v| !v.is_empty()), "state {field}");
        }
        let groups: Vec<&str> =
            category["subCategories"].as_array().expect("groups").iter().filter_map(|g| g["id"].as_str()).collect();
        let listed = category["actions"].as_array().expect("actions");
        for action in listed {
            for field in ["id", "name", "name_de", "type"] {
                assert!(action[field].as_str().is_some_and(|v| !v.is_empty()), "{field}: {action}");
            }
            assert!(groups.contains(&action["subCategoryId"].as_str().expect("group")), "{action}");
            for kind in action["lines"].as_object().expect("lines").values() {
                assert_eq!(kind[0]["language"], "default");
                assert_eq!(kind[1]["language"], "de");
            }
        }
        let source = source_actions();
        for name in &source {
            assert!(listed.iter().any(|a| a["id"] == action_id(name).as_str()), "missing in entry.tp: {name}");
        }
        assert_eq!(listed.len(), source.len() + 1 + vk::ACTIONS.len(), "game actions, stock search, VerseKit");
        let states = category["states"].as_array().expect("states");
        let mut ids: Vec<&str> = states.iter().filter_map(|s| s["id"].as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), states.len(), "every state id once");
    }

    #[test]
    fn a_dangerous_action_is_offered_on_hold_only() {
        let entry = entry(&actions::all());
        let listed = entry["categories"][0]["actions"].as_array().expect("actions").clone();
        let lines =
            |name: &str| listed.iter().find(|a| a["id"] == action_id(name).as_str()).expect("action")["lines"].clone();
        assert!(lines("v_eject").get("action").is_none() && lines("v_eject").get("onhold").is_some());
        assert!(
            lines("v_toggle_all_doors").get("action").is_some() && lines("v_toggle_all_doors").get("onhold").is_some()
        );
    }

    #[test]
    fn the_package_is_one_folder_with_the_files_and_a_small_icon() {
        let folder = versekit_core::testdir::Dir::new("tp-paket");
        let file = write(folder.path(), b"program".to_vec()).expect("written");
        let bytes = std::fs::read(file).expect("file");
        let mut names: Vec<String> =
            versekit_core::zip::entries(&bytes).expect("zip").into_iter().map(|e| e.name).collect();
        names.sort();
        assert_eq!(
            names,
            [
                "VerseKit/LICENSE.txt",
                "VerseKit/LIZENZEN-Bibliotheken.txt",
                "VerseKit/entry.tp",
                "VerseKit/icon.png",
                "VerseKit/versekit-touchportal.exe"
            ]
        );
        let picture = image::load_from_memory(&icon().expect("icon")).expect("png");
        assert_eq!((picture.width(), picture.height()), (24, 24));
        let pixels = picture.to_rgba8();
        assert!(pixels.pixels().all(|p| p.0[..3] == [255, 255, 255]), "white only");
        assert!(pixels.pixels().filter(|p| p.0[3] < 40).count() > 100, "see-through ground");
        assert!(pixels.pixels().filter(|p| p.0[3] > 150).count() > 50, "a mark to see");
        let pack = std::fs::read(folder.path().join(ICON_PACK)).expect("icon pack");
        let inside = versekit_core::zip::entries(&pack).expect("zip");
        assert!(inside.iter().any(|e| e.name == "info.txt"));
        assert_eq!(inside.len(), source_actions().len() + vk::ACTIONS.len() + 1);
        assert!(inside.iter().all(|e| !e.name.contains('/')), "flat");
        assert_eq!(version_number("5.9.0"), 50900);
        assert_eq!(version_number("5.10.1-beta.2"), 51001);
    }
}
