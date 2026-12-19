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

//! The ready made pages, as an export of pages of Touch Portal per language (`VerseKit-Seiten-<lang>.tpz2`): a zip
//! with `version.json`, `data.json` (the pages as texts) and `img/`. VerseKit also puts them into Touch Portal itself
//! ([`versekit_core::touchportal::install`]).
//!
//! The format is not documented. The page and the button (`vorlage/`) are those of an export of Touch Portal 4.7;
//! only the place, the title, the picture and the action are changed. Press actions only: the dangerous ones exist
//! On Hold only, and no export shows how Touch Portal stores that.
//!
//! The pages are a star: the page „VerseKit“ is the start page, its first row leads to every other page and back to
//! `(main)`; every other page has one switch, back to the start page. Without them there is no way from one page to
//! the next on the phone. The action of a switch is that of a button „Goto Main“ made by Touch Portal 4.7.
//!
//! The title of a button stands below its symbol: `TP` 3 (2 is the middle, across the symbol), as Touch Portal 4.7
//! stores the third choice of the place of the text in its editor.

use serde_json::{Value, json};
use versekit_core::touchportal::PLUGIN_ID;

use crate::actions::{self, GameAction};
use crate::events;
use crate::pack::{action_id, own_icon_name, own_picture};
use crate::vk;
use versekit_core::language::Lang;
use versekit_core::streamdeck::Action;

const PAGE: &str = include_str!("../vorlage/seite.json");
const BUTTON: &str = include_str!("../vorlage/knopf.json");
/// The grid a page is stored with, and the part of it a page of ours shows.
const GRID: usize = 15;
const COLUMNS: usize = 5;
/// Three rows of actions and one of page switches: above them on the start page, below them on the others.
const ROWS: usize = 4;
const ACTION_ROWS: usize = ROWS - 1;
/// The start page among [`PAGES`]; its title and so its file is `VerseKit` in both languages.
const HOME: usize = PAGES.len() - 1;
/// The symbols (Lucide) of the switches of the start page to the other pages, in the order of [`PAGES`].
const PAGE_SYMBOLS: [&str; HOME] = ["rocket", "zap", "door-open"];
/// The switch to the start page, from the other pages and from `(main)`.
const HOME_SYMBOL: &str = "house";
const MAIN_SYMBOL: &str = "layout-grid";
/// The place of the switch to `(main)` in the first row of the start page.
const MAIN_PLACE: usize = COLUMNS - 1;

/// (German title, English title, actions).
pub const PAGES: [(&str, &str, &[&str]); 4] = [
    (
        "VerseKit Schiff",
        "VerseKit Ship",
        &[
            "v_flightready",
            "v_toggle_landing_system",
            "v_atc_request",
            "v_vtol_toggle",
            "v_ifcs_vector_decoupling_toggle",
            "v_toggle_quantum_mode",
            "v_toggle_scan_mode",
            "v_invoke_ping",
            "v_weapon_countermeasure_decoy_launch",
            "v_weapon_countermeasure_noise_launch",
        ],
    ),
    (
        "VerseKit Energie",
        "VerseKit Power",
        &[
            "v_power_toggle_weapons",
            "v_power_toggle_shields",
            "v_power_toggle_thrusters",
            "v_power_throttle_up",
            "v_power_throttle_down",
            "v_engineering_assignment_weapons_increase",
            "v_engineering_assignment_shields_increase",
            "v_engineering_assignment_engine_increase",
            "v_engineering_assignment_reset",
            "v_flightready",
            "v_engineering_assignment_weapons_decrease",
            "v_engineering_assignment_shields_decrease",
            "v_engineering_assignment_engine_decrease",
        ],
    ),
    (
        "VerseKit Türen & Licht",
        "VerseKit Doors & lights",
        &[
            "v_toggle_all_doors",
            "v_toggle_all_doorlocks",
            "v_toggle_all_portlocks",
            "v_unlock_all_ports",
            "v_lights",
            "v_light_amplification_toggle",
            "toggle_flashlight",
        ],
    ),
    (
        "VerseKit",
        "VerseKit",
        &[
            "vk:overlay",
            "vk:haupt",
            "vk:scan",
            "vk:bauplan",
            "vk:lager",
            "vk:staffellager",
            "vk:suche",
            "vk:bild",
            "vk:mining_scanner",
            "vk:durchklick",
            "vk:toene",
            "vk:raffinerie",
            "vk:contested",
            "vk:konto",
        ],
    ),
];

/// The tile of VerseKit itself a place of [`PAGES`] names (`vk:<id>`); `None` for a game action.
fn own(id: &str) -> Option<Action> {
    id.strip_prefix("vk:").and_then(Action::from_id)
}

/// The file of the pages of `language` (`de` or `en`).
pub fn file_name(language: &str) -> String {
    versekit_core::touchportal::pages_file(language == "de")
}

fn picture_name(action: &str) -> String {
    format!("versekit-{action}.png")
}

fn switch_picture_name(symbol: &str) -> String {
    format!("versekit-page-{symbol}.png")
}

fn lines(action: &GameAction) -> String {
    json!([
        {"data": [{"lineFormat": format!("VerseKit: {}", action.english)}], "language": "default"},
        {"data": [{"lineFormat": format!("VerseKit: {}", action.german)}], "language": "de"},
    ])
    .to_string()
}

/// The text on a tile: a long name of one word joined by hyphens breaks after its last hyphen, so Touch Portal does
/// not split it inside a word.
fn tile_text(name: &str) -> String {
    const ONE_LINE: usize = 14;
    match name.rfind('-') {
        Some(at) if !name.contains(' ') && name.chars().count() > ONE_LINE && at + 1 < name.len() => {
            format!("{}\n{}", &name[..=at], &name[at + 1..])
        }
        _ => name.to_string(),
    }
}

fn button(action: &GameAction, german: bool, number: usize) -> std::io::Result<Value> {
    let mut button: Value = serde_json::from_str(BUTTON).map_err(std::io::Error::other)?;
    let name = if german { &action.german } else { &action.english };
    button["id"] = json!(format!("vkit{number:09}"));
    button["T"] = json!(tile_text(name));
    button["I"] = json!(picture_name(&action.id));
    let call = &mut button["A"][0];
    call["kID"] = json!(action_id(&action.id));
    call["kPID"] = json!(PLUGIN_ID);
    call["kmald"] = json!(lines(action));
    call["kmold"] = json!(lines(action));
    call["kName"] = json!(name);
    // A button that shows a switch of the ship also changes its look.
    if let Some(state) = events::state_of(&action.id) {
        button["E"] = json!(events::switch(state, name, german));
    }
    Ok(button)
}

/// A tile of VerseKit itself.
fn own_button(action: Action, german: bool, number: usize) -> std::io::Result<Value> {
    let mut button: Value = serde_json::from_str(BUTTON).map_err(std::io::Error::other)?;
    let (de, en) = (vk::name(action, Lang::De), vk::name(action, Lang::En));
    let name = if german { &de } else { &en };
    let lines = json!([
        {"data": [{"lineFormat": format!("VerseKit: {en}")}], "language": "default"},
        {"data": [{"lineFormat": format!("VerseKit: {de}")}], "language": "de"},
    ])
    .to_string();
    button["id"] = json!(format!("vkit{number:09}"));
    button["T"] = json!(tile_text(name));
    button["I"] = json!(picture_name(&own_icon_name(action)));
    let call = &mut button["A"][0];
    call["kID"] = json!(vk::action_id(action));
    call["kPID"] = json!(PLUGIN_ID);
    call["kmald"] = json!(lines);
    call["kmold"] = json!(lines);
    call["kName"] = json!(name);
    Ok(button)
}

/// A button that opens the page stored as `target.tml`.
fn switch(target: &str, label: &str, symbol: &str, number: usize) -> std::io::Result<Value> {
    let mut button: Value = serde_json::from_str(BUTTON).map_err(std::io::Error::other)?;
    button["id"] = json!(format!("vkit{number:09}"));
    button["T"] = json!(label);
    button["I"] = json!(switch_picture_name(symbol));
    button["A"] = json!([{
        "KEY_PAGE_NAME": format!("\\{target}.tml"),
        "kIEn": true,
        "KEY_TYPE": "GOTO_PAGE_ACTION",
    }]);
    Ok(button)
}

/// The page number `index` of [`PAGES`] in one language.
fn page(index: usize, german: bool, all: &[GameAction]) -> std::io::Result<Value> {
    let (de, en, ids) = PAGES[index];
    let mut page: Value = serde_json::from_str(PAGE).map_err(std::io::Error::other)?;
    let mut grid = vec![vec![json!({}); GRID]; GRID];
    // The row of switches is the first one of the start page.
    let (switches, first_action) = if index == HOME { (0, COLUMNS) } else { (ACTION_ROWS, 0) };
    for (at, id) in ids.iter().enumerate() {
        let at = first_action + at;
        let number = (index + 1) * 100 + at;
        grid[at / COLUMNS][at % COLUMNS] = if let Some(action) = own(id) {
            own_button(action, german, number)?
        } else {
            let action =
                all.iter().find(|a| a.id == *id).ok_or_else(|| std::io::Error::other(format!("no action {id}")))?;
            button(action, german, number)?
        };
    }
    // The switches: an export names the file of a page by its title.
    let first = (index + 1) * 100 + COLUMNS * ROWS;
    let title_of = |page: usize| if german { PAGES[page].0 } else { PAGES[page].1 };
    if index == HOME {
        for (other, symbol) in PAGE_SYMBOLS.into_iter().enumerate() {
            let title = title_of(other);
            let label = title.strip_prefix("VerseKit ").unwrap_or(title);
            grid[switches][other] = switch(title, label, symbol, first + other)?;
        }
        grid[switches][MAIN_PLACE] = switch("(main)", "Main", MAIN_SYMBOL, first + MAIN_PLACE)?;
    } else {
        grid[switches][0] = switch(title_of(HOME), title_of(HOME), HOME_SYMBOL, first)?;
    }
    page["KEY_TITLE"] = json!(if german { de } else { en });
    // One id per page and language, so both languages can be imported beside each other.
    page["KEY_ID"] = json!(format!("17965000000{}{index}", u8::from(!german)));
    page["KEY_ROWS"] = json!(ROWS);
    page["KEY_COLUMNS"] = json!(COLUMNS);
    page["BUTTONS"] = json!(grid);
    Ok(page)
}

/// The export of all pages in one language.
///
/// # Errors
///
/// A symbol that cannot be drawn, or the writing of the archive.
pub fn export(german: bool) -> std::io::Result<Vec<u8>> {
    let failed = |e: versekit_core::zip::BadZip| std::io::Error::other(e.0);
    let all = actions::all();
    let mut zip = versekit_core::zip::Builder::new((2026, 1, 1, 0, 0, 0));
    zip.add("version.json", json!({"version": 2}).to_string().as_bytes()).map_err(failed)?;
    let pages =
        (0..PAGES.len()).map(|i| page(i, german, &all).map(|p| p.to_string())).collect::<std::io::Result<Vec<_>>>()?;
    zip.add("data.json", json!({"pages": pages, "flows": [], "values": []}).to_string().as_bytes()).map_err(failed)?;
    let mut used: Vec<&str> = PAGES.iter().flat_map(|(_, _, ids)| ids.iter().copied()).collect();
    used.sort_unstable();
    used.dedup();
    for id in used {
        let (name, picture) = match own(id) {
            Some(action) => (picture_name(&own_icon_name(action)), own_picture(action)?),
            None => (picture_name(id), crate::pack::action_picture(id)?),
        };
        zip.add(&format!("img/{name}"), &picture).map_err(failed)?;
    }
    for symbol in PAGE_SYMBOLS.into_iter().chain([HOME_SYMBOL, MAIN_SYMBOL]) {
        let picture =
            crate::icons::png(symbol, 256, 1.0).ok_or_else(|| std::io::Error::other(format!("no {symbol}")))?;
        zip.add(&format!("img/{}", switch_picture_name(symbol)), &picture).map_err(failed)?;
    }
    zip.finish().map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_joined_by_hyphens_breaks_after_its_last_hyphen() {
        assert_eq!(tile_text("Raffinerie-Aufträge"), "Raffinerie-\nAufträge");
        assert_eq!(tile_text("Executive-Hangar-Zyklus"), "Executive-Hangar-\nZyklus");
        assert_eq!(tile_text("Mein Lager scannen"), "Mein Lager scannen");
        assert_eq!(tile_text("Handle-Suche"), "Handle-Suche");
        assert_eq!(tile_text("Hauptfenster"), "Hauptfenster");
        assert_eq!(tile_text("Ende-"), "Ende-");
    }

    #[test]
    fn every_page_holds_its_buttons_with_a_picture_and_no_dangerous_action() {
        for german in [true, false] {
            let bytes = export(german).expect("export");
            let entries = versekit_core::zip::entries(&bytes).expect("zip");
            let text = |name: &str| {
                let entry = entries.iter().find(|e| e.name == name).expect(name);
                serde_json::from_slice::<Value>(&versekit_core::zip::read(&bytes, entry).expect("read")).expect("json")
            };
            assert_eq!(text("version.json")["version"], 2);
            let data = text("data.json");
            let pages = data["pages"].as_array().expect("pages");
            assert_eq!(pages.len(), PAGES.len());
            for (page, (de, en, ids)) in pages.iter().zip(PAGES) {
                let page: Value = serde_json::from_str(page.as_str().expect("text")).expect("page");
                assert_eq!(page["KEY_TITLE"], if german { de } else { en });
                assert!(ids.len() <= COLUMNS * ACTION_ROWS, "{de}: all in sight, beside the page switches");
                assert_eq!(page["KEY_ROWS"], ROWS);
                let buttons: Vec<&Value> = page["BUTTONS"]
                    .as_array()
                    .expect("rows")
                    .iter()
                    .flat_map(|row| row.as_array().expect("row"))
                    .filter(|b| b["A"][0]["KEY_TYPE"] == "PLUGIN_ACTION")
                    .collect();
                assert_eq!(buttons.len(), ids.len(), "{de}");
                for (button, id) in buttons.iter().zip(ids) {
                    let expected = match own(id) {
                        Some(action) => vk::action_id(action),
                        None => action_id(id),
                    };
                    assert_eq!(button["A"][0]["kID"], expected.as_str());
                    assert!(!versekit_core::streamdeck::dangerous_by_itself(id), "{id}: On Hold only");
                    let picture = format!("img/{}", button["I"].as_str().expect("picture"));
                    assert!(entries.iter().any(|e| e.name == picture), "{picture}");
                }
            }
        }
    }

    /// Every block „On Event“ of a button names a state the plugin declares, and the buttons that show a switch carry
    /// them in both languages.
    #[test]
    fn the_buttons_change_their_look_by_events_on_states_the_plugin_declares() {
        let declared: Vec<String> = crate::live::definitions().into_iter().map(|d| d.id).collect();
        for german in [true, false] {
            let bytes = export(german).expect("export");
            let entries = versekit_core::zip::entries(&bytes).expect("zip");
            let entry = entries.iter().find(|e| e.name == "data.json").expect("data");
            let data: Value =
                serde_json::from_slice(&versekit_core::zip::read(&bytes, entry).expect("read")).expect("json");
            let mut with_events = 0;
            let mut titles = Vec::new();
            for page in data["pages"].as_array().expect("pages") {
                let page: Value = serde_json::from_str(page.as_str().expect("text")).expect("page");
                for button in page["BUTTONS"].as_array().expect("rows").iter().flat_map(|r| r.as_array().expect("row"))
                {
                    let blocks = button["E"].as_array().cloned().unwrap_or_default();
                    if blocks.is_empty() {
                        continue;
                    }
                    with_events += 1;
                    for block in &blocks {
                        if block["KEY_TYPE"] == "ON_STATE_CHANGE" {
                            let state = block["KEY_STATE_ID"].as_str().expect("state");
                            assert!(declared.iter().any(|d| d == state), "undeclared state {state}");
                        } else if block["KEY_TYPE"] == "SET_ICON_FROM_URL_ACTION" {
                            let source = block["kF"].as_str().expect("source");
                            let state =
                                source.strip_prefix("${value:").and_then(|s| s.strip_suffix('}')).expect("a value");
                            assert!(declared.iter().any(|d| d == state), "undeclared picture state {state}");
                        } else {
                            assert_eq!(block["KEY_TYPE"], "CHANGE_BUTTON_VISUALS_ACTION");
                            titles.push(block["KEY_TITLE"].as_str().expect("title").to_string());
                        }
                    }
                }
            }
            let shown =
                PAGES.iter().flat_map(|(_, _, ids)| ids.iter()).filter(|id| events::state_of(id).is_some()).count();
            assert!(shown >= 6, "the doors, the lights and the power show their state");
            assert_eq!(with_events, shown, "buttons with events");
            let word = if german { "Offen" } else { "Open" };
            assert!(titles.iter().any(|t| t.ends_with(word)), "{word} in {german}");
        }
    }

    /// The pages are put into a data folder as the setup does it, and every switch is followed to the file written.
    #[test]
    fn the_start_page_reaches_every_page_and_main_and_every_page_only_the_start_page() {
        use versekit_core::touchportal as tp;
        for german in [true, false] {
            let folder = versekit_core::testdir::Dir::new("tp-seiten");
            let (source, data) = (folder.path().join("program"), folder.path().join("data"));
            std::fs::create_dir_all(&source).expect("source");
            std::fs::create_dir_all(data.join("pages")).expect("data");
            // The page of Touch Portal itself.
            let empty = json!({"KEY_ROWS": 1, "KEY_COLUMNS": 2, "BUTTONS": [[{}, {}]]});
            std::fs::write(data.join("pages").join("(main).tml"), empty.to_string()).expect("main");
            let zip = |file: &str, name: &str| {
                let mut zip = versekit_core::zip::Builder::new((2026, 1, 1, 0, 0, 0));
                zip.add(name, b"x").expect("add");
                std::fs::write(source.join(file), zip.finish().expect("zip")).expect("write");
            };
            zip(tp::PLUGIN_FILE, "VerseKit/entry.tp");
            zip(tp::ICON_FILE, "info.txt");
            std::fs::write(source.join(file_name(if german { "de" } else { "en" })), export(german).expect("export"))
                .expect("pages");
            let done = tp::install(&source, &data, german).expect("installed");
            // The way from the player's own start page to the page „VerseKit“.
            assert_eq!(done.main_button, tp::MainButton::Added);
            let main: Value =
                serde_json::from_slice(&std::fs::read(data.join("pages").join("(main).tml")).expect("main"))
                    .expect("json");
            let button = &main["BUTTONS"][0][0];
            assert_eq!((&button["T"], &button["TP"]), (&json!("VerseKit"), &json!(3)));
            assert_eq!(button["A"][0]["KEY_PAGE_NAME"], "\\VerseKit.tml");
            assert!(data.join("pages").join("VerseKit.tml").is_file());
            assert!(data.join("icons").join(button["I"].as_str().expect("picture")).is_file());
            let titles = done.pages;
            assert_eq!(titles.len(), PAGES.len());
            for title in &titles {
                let file = data.join("pages").join(format!("{title}.tml"));
                let page: Value = serde_json::from_slice(&std::fs::read(file).expect("page")).expect("json");
                let rows = page["BUTTONS"].as_array().expect("rows");
                let mut targets = Vec::new();
                for (row, buttons) in rows.iter().enumerate() {
                    for button in buttons.as_array().expect("row") {
                        let action = &button["A"][0];
                        if !action.is_null() {
                            assert_eq!(button["TP"], 3, "{title}: {} below its symbol", button["T"]);
                        }
                        if action["KEY_TYPE"] != "GOTO_PAGE_ACTION" {
                            continue;
                        }
                        let home = title == "VerseKit";
                        assert_eq!(row, if home { 0 } else { ACTION_ROWS }, "{title}: the row of switches");
                        let target = action["KEY_PAGE_NAME"].as_str().expect("target");
                        let name = target.strip_prefix('\\').expect("leading backslash");
                        assert!(data.join("pages").join(name).is_file(), "{title}: {name} is not there");
                        let picture = button["I"].as_str().expect("picture");
                        assert!(data.join("icons").join(picture).is_file(), "{title}: {picture}");
                        targets.push(name.to_string());
                    }
                }
                let expected: Vec<String> = if title == "VerseKit" {
                    let others = titles.iter().filter(|other| *other != title).map(|other| format!("{other}.tml"));
                    others.chain(["(main).tml".to_string()]).collect()
                } else {
                    vec!["VerseKit.tml".to_string()]
                };
                assert_eq!(targets, expected, "{title}");
            }
        }
    }
}
