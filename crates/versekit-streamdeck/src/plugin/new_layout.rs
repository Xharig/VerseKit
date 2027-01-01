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

//! The checks of the new layout of the profiles (edition 6): the places of every device, the pages the plugin
//! switches to by their names, the page switches, and that nothing of today's profile (edition 5) is lost.

use super::*;
use std::collections::BTreeSet;

/// The grid of every device: keys across, keys down, dials.
const GRIDS: [(&str, u64, u64, u64); 7] = [
    ("VerseKit-StreamDeck-PlusXL", 9, 4, 6),
    ("VerseKit-StreamDeck-XL", 8, 4, 0),
    ("VerseKit-StreamDeck-Mobile", 8, 4, 0),
    ("VerseKit-StreamDeck-MK2", 5, 3, 0),
    ("VerseKit-StreamDeck-Plus", 4, 2, 4),
    ("VerseKit-StreamDeck-Neo", 4, 2, 0),
    ("VerseKit-StreamDeck-Mini", 3, 2, 0),
];

fn folder() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles")
}

/// One action of a page of a profile.
struct Placed {
    page: usize,
    encoder: bool,
    column: u64,
    row: u64,
    action: Value,
}

fn placed(bytes: &[u8]) -> (Vec<String>, Vec<Placed>) {
    let entries = versekit_core::zip::entries(bytes).expect("zip");
    let read = |name: &str| -> Value {
        let entry = entries.iter().find(|e| e.name == name).expect(name);
        serde_json::from_slice(&versekit_core::zip::read(bytes, entry).expect("read")).expect("json")
    };
    let top =
        entries.iter().find(|e| e.name.split('/').count() == 2 && e.name.ends_with("/manifest.json")).expect("top");
    let root = top.name.trim_end_matches("manifest.json").to_string();
    let ids: Vec<String> = read(&top.name)["Pages"]["Pages"]
        .as_array()
        .expect("pages")
        .iter()
        .filter_map(|p| p.as_str().map(str::to_uppercase))
        .collect();
    let (mut names, mut out) = (Vec::new(), Vec::new());
    for (number, id) in ids.iter().enumerate() {
        let manifest = read(&format!("{root}Profiles/{id}/manifest.json"));
        names.push(manifest["Name"].as_str().unwrap_or("").to_string());
        for controller in manifest["Controllers"].as_array().into_iter().flatten() {
            let encoder = controller["Type"] == "Encoder";
            for (place, action) in controller["Actions"].as_object().into_iter().flatten() {
                let (column, row) = place.split_once(',').expect("place");
                out.push(Placed {
                    page: number,
                    encoder,
                    column: column.parse().expect("column"),
                    row: row.parse().expect("row"),
                    action: action.clone(),
                });
            }
        }
    }
    (names, out)
}

/// The game actions a profile presses: keys, dials, the tabs of dials and the second action of a key.
fn game_actions(bytes: &[u8]) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for key in placed(bytes).1 {
        let uuid = key.action["UUID"].as_str().unwrap_or("");
        if !(uuid == Action::GameAction.uuid() || uuid == Action::Telemetry.uuid()) {
            continue;
        }
        let settings = &key.action["Settings"];
        for field in ["aktion", "aktion_links", "aktion_rechts", "aktion_druck", "aktion_zweite"] {
            if let Some(name) = settings[field].as_str().filter(|n| !n.is_empty()) {
                found.insert(name.to_string());
            }
        }
        for tab in settings["reiter"].as_array().into_iter().flatten() {
            for field in ["links", "rechts", "druck"] {
                if let Some(name) = tab[field].as_str().filter(|n| !n.is_empty()) {
                    found.insert(name.to_string());
                }
            }
        }
    }
    found
}

/// Actions and values the profiles of the other plugin of the game give a device, so VerseKit gives them too:
/// on a device without the dials they stand on keys.
#[test]
fn no_device_lacks_what_the_other_plugin_gives_it() {
    const SALVAGE_AND_SCAN: [&str; 5] = [
        "v_salvage_cycle_modifiers_left",
        "v_salvage_cycle_modifiers_right",
        "v_salvage_cycle_modifiers_structural",
        "v_inc_scan_focus_level",
        "v_dec_scan_focus_level",
    ];
    const SPACING: [&str; 2] = ["v_salvage_decrease_beam_spacing", "v_salvage_increase_beam_spacing"];
    let wanted: [(&str, Vec<&str>); 5] = [
        ("MK2", [&SALVAGE_AND_SCAN[..], &SPACING[..]].concat()),
        ("Neo", [&SALVAGE_AND_SCAN[..], &SPACING[..]].concat()),
        ("Mini", [&SALVAGE_AND_SCAN[..], &["v_salvage_reset_gimbal", "emote_atease", "emote_angry"]].concat()),
        ("XL", vec!["tractor_beam_vehicle_decrease_distance", "tractor_beam_vehicle_increase_distance"]),
        ("Mobile", vec!["tractor_beam_vehicle_decrease_distance", "tractor_beam_vehicle_increase_distance"]),
    ];
    for lang in ["DE", "EN"] {
        let profile = |device: &str| {
            std::fs::read(folder().join(format!("VerseKit-StreamDeck-{device}-{lang}.streamDeckProfile")))
                .expect("profile")
        };
        for (device, actions) in &wanted {
            let there = game_actions(&profile(device));
            let lacking: Vec<&&str> = actions.iter().filter(|a| !there.contains(**a)).collect();
            assert!(lacking.is_empty(), "{device}-{lang}: {lacking:?}");
        }
        // Values the other plugin shows that only a tab of a dial has: the devices without dials show them on keys.
        let shown: [(&str, &[&str]); 4] = [
            ("XL", &["rolle", "fortbewegung"]),
            ("Mobile", &["rolle", "fortbewegung"]),
            ("MK2", &["fortbewegung"]),
            ("Neo", &["fortbewegung"]),
        ];
        for (device, values) in shown {
            let keys = placed(&profile(device)).1;
            for value in values {
                let quoted = format!("\"{value}\"");
                let there = keys.iter().any(|key| key.action["Settings"].to_string().contains(&quoted));
                assert!(there, "{device}-{lang}: no key shows {value}");
            }
        }
        for device in ["PlusXL", "XL"] {
            let boost_off = placed(&profile(device))
                .1
                .iter()
                .any(|key| key.action["Settings"].to_string().contains("\"gsafe_boost_aus\""));
            assert!(boost_off, "{device}-{lang}: no key says that the boost switched G-Safe off");
        }
    }
}

#[test]
fn every_key_and_dial_of_the_new_profiles_stands_inside_the_grid_of_its_device() {
    for (base, columns, rows, dials) in GRIDS {
        for lang in ["DE", "EN"] {
            let bytes = std::fs::read(folder().join(format!("{base}-{lang}.streamDeckProfile"))).expect("profile");
            let (names, keys) = placed(&bytes);
            assert!(names.len() >= 17, "{base}-{lang}: {} pages", names.len());
            for key in keys {
                if key.encoder {
                    assert!(key.column < dials && key.row == 0, "{base}-{lang} page {}: dial {}", key.page, key.column);
                } else {
                    assert!(
                        key.column < columns && key.row < rows,
                        "{base}-{lang} page {} ({}): key {},{} outside {columns} x {rows}",
                        key.page,
                        names[key.page],
                        key.column,
                        key.row
                    );
                }
            }
        }
    }
}

#[test]
fn the_pages_of_every_seat_and_mode_stand_in_every_new_profile_by_their_exact_names() {
    use streamdeck::DevicePage as P;
    for (base, ..) in GRIDS {
        for (lang, at) in [("DE", 0), ("EN", 1)] {
            let bytes = std::fs::read(folder().join(format!("{base}-{lang}.streamDeckProfile"))).expect("profile");
            let names = placed(&bytes).0;
            for (page, words) in [
                (P::Flight, ["Flug", "Flight"]),
                (P::Combat, ["Kampf", "Combat"]),
                (P::Mining, ["Bergbau", "Mining"]),
                (P::Salvage, ["Bergung", "Salvage"]),
                (P::Scanning, ["Scannen", "Scanning"]),
                (P::Ship, ["Schiff", "Ship"]),
                (P::Turret, ["Geschütz", "Turret"]),
                (P::Vehicle, ["Fahrzeug", "Vehicle"]),
                (P::OnFoot, ["Körper", "Body"]),
            ] {
                let found = page.number_in(&names).unwrap_or_else(|| panic!("{base}-{lang}: no {page:?}"));
                assert_eq!(names[found], words[at], "{base}-{lang} {page:?}: the first page of the block");
            }
        }
    }
}

#[test]
fn the_page_switches_of_the_new_profiles_lead_to_pages_that_exist_and_cycle_inside_their_block() {
    for (base, ..) in GRIDS {
        for lang in ["DE", "EN"] {
            let bytes = std::fs::read(folder().join(format!("{base}-{lang}.streamDeckProfile"))).expect("profile");
            let (names, keys) = placed(&bytes);
            let mut switches = 0;
            for key in keys.iter().filter(|k| k.action["UUID"] == Action::PageSwitch.uuid()) {
                switches += 1;
                let s = &key.action["Settings"];
                let target = s["seite_nr"].as_u64().expect("seite_nr") as usize;
                let count = s["punkte"].as_u64().unwrap_or(1).max(1) as usize;
                // The key of an area with selection pages leads to its selection page and pages from `erste`.
                let start = s["erste"].as_u64().map_or(target, |n| n as usize);
                assert!(target < names.len() && start + count <= names.len(), "{base}-{lang} page {}", key.page);
                assert_eq!(s["profil"].as_str(), Some(format!("{base}-{lang}").as_str()), "{base}-{lang}: its profile");
                if s["aktiv"] == true && count > 1 {
                    // The page shown is inside the block the key cycles through, at the place it says.
                    let at = s["punkt"].as_u64().expect("punkt") as usize;
                    // With no dot filled it is a selection page: the first one, or one further on.
                    let shown = if at == count && start != target {
                        let name = &names[key.page];
                        assert!(name.starts_with("Auswahl ") || name.contains(" menu"), "{base}-{lang}: {name}");
                        s["seite_jetzt"].as_u64().expect("seite_jetzt") as usize
                    } else {
                        start + at
                    };
                    assert_eq!(shown, key.page, "{base}-{lang} page {}: the key knows its place", key.page);
                }
            }
            assert!(switches >= 60, "{base}-{lang}: {switches} page switches");
        }
    }
}

#[test]
fn the_permanent_keys_stand_in_every_new_profile_and_on_every_page_of_the_wide_devices() {
    for (base, columns, ..) in GRIDS {
        let bytes = std::fs::read(folder().join(format!("{base}-DE.streamDeckProfile"))).expect("profile");
        let (names, keys) = placed(&bytes);
        let has = |page: usize, name: &str| {
            keys.iter().any(|k| k.page == page && k.action["Settings"]["aktion"].as_str() == Some(name))
        };
        for name in ["v_starmap", "notification_accept", "notification_decline"] {
            assert!((0..names.len()).any(|p| has(p, name)), "{base}: {name} on no page");
        }
        if columns >= 8 {
            // Flug, Kampf, ... : the first page and the second of every page of the layout carry them.
            let first = names.iter().position(|n| n == "Flug").expect("Flug");
            for page in [first, first + 1] {
                assert!(has(page, "v_starmap"), "{base} page {page}: the map key");
            }
        }
    }
}

/// Under another main colour no key and no dial of the plugin keeps the green of VerseKit: every action of the
/// shipped profile of the + (the one with dials), drawn without a state of the game.
#[test]
fn under_another_main_colour_no_picture_of_the_new_profiles_keeps_the_old_green() {
    use super::tests::FakeVerse;
    use base64::Engine;
    let green_pixels = |settings: Value| -> Vec<String> {
        let mut found = Vec::new();
        for base in ["VerseKit-StreamDeck-Plus-DE"] {
            let bytes = std::fs::read(folder().join(format!("{base}.streamDeckProfile"))).expect("profile");
            let mut plugin = Plugin::new("PLUGIN", Vec::new());
            let mut verse = FakeVerse::new();
            plugin.poll(&mut verse);
            plugin
                .on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": settings}}), &mut verse);
            for (number, key) in placed(&bytes).1.into_iter().enumerate() {
                let uuid = key.action["UUID"].as_str().unwrap_or("");
                if !uuid.starts_with("com.xharig.versekit.") {
                    continue;
                }
                let out = plugin.on_event(
                    &json!({"event": "willAppear", "action": uuid, "context": format!("C{number}"), "device": "D1",
                            "payload": {"settings": key.action["Settings"],
                                        "controller": if key.encoder { "Encoder" } else { "Keypad" }}}),
                    &mut verse,
                );
                for message in &out {
                    let url = message["payload"]["image"]
                        .as_str()
                        .or_else(|| message["payload"][crate::pack::DIAL_PICTURE].as_str());
                    let Some(data) = url.and_then(|u| u.split_once("base64,")).map(|(_, d)| d) else { continue };
                    let png = base64::engine::general_purpose::STANDARD.decode(data).expect("base64");
                    let picture = image::load_from_memory(&png).expect("png").to_rgb8();
                    let green = picture
                        .pixels()
                        .filter(|p| p[0].abs_diff(0x9c) < 8 && p[1].abs_diff(0xe4) < 8 && p[2].abs_diff(0x30) < 8)
                        .count();
                    if green > 12 {
                        found.push(format!("{uuid} {} ({green})", key.action["Settings"]["name"]));
                    }
                }
            }
        }
        found
    };
    // The other way round first: under the green of VerseKit the pictures are full of it, so the count can see it.
    assert!(green_pixels(json!({})).len() > 50);
    let left = green_pixels(json!({"farbschema": "eine", "farbe_alle": "#e77e23"}));
    assert!(left.is_empty(), "{left:?}");
}

/// Nothing of today's profile is lost: every game action the profile of edition 5 of a device presses, the new
/// profile of that device presses too (the ones the layout has no place for stand on the pages „Weitere“).
#[test]
fn every_game_action_of_the_profiles_of_edition_5_is_in_the_new_profile_of_the_device() {
    for (base, ..) in GRIDS {
        for lang in ["DE", "EN"] {
            let file = format!("{base}-{lang}.streamDeckProfile");
            let old = game_actions(&std::fs::read(super::edition5::old_profile_path(&folder(), &file)).expect("old"));
            let new = game_actions(&std::fs::read(folder().join(&file)).expect("new"));
            // The helmet and the limiter dial are the same under the actions the game takes.
            let now = |a: &str| match a {
                "toggleAttachHelmet" => "toggleEquipHelmet".to_string(),
                "v_ifcs_speed_limiter_decrement" => "v_ifcs_speed_limiter_down".to_string(),
                "v_ifcs_speed_limiter_increment" => "v_ifcs_speed_limiter_up".to_string(),
                _ => a.to_string(),
            };
            let missing: Vec<&String> = old.iter().filter(|a| !new.contains(&now(a))).collect();
            assert!(missing.is_empty(), "{file}: {missing:?} of the old profile are not in the new one");
        }
    }
}

/// The keys of the Stream Deck program itself are functions too: what the profiles of edition 5 carry of them (the
/// keys a hotkey presses and the address of a website; a hotkey without a key is a label and no function), the new
/// profile carries.
#[test]
fn the_keys_of_the_stream_deck_program_stay() {
    let own = |bytes: &[u8]| -> std::collections::BTreeSet<String> {
        placed(bytes)
            .1
            .into_iter()
            .filter(|k| k.action["UUID"].as_str().is_some_and(|u| u.starts_with("com.elgato.streamdeck.system.")))
            .filter_map(|k| {
                let settings = &k.action["Settings"];
                if let Some(path) = settings["path"].as_str() {
                    return Some(path.to_string());
                }
                let pressed: Vec<String> = settings["Hotkeys"]
                    .as_array()?
                    .iter()
                    .filter(|h| h["VKeyCode"].as_i64().is_some_and(|code| code >= 0))
                    .map(|h| format!("{}+{}", h["KeyModifiers"], h["VKeyCode"]))
                    .collect();
                (!pressed.is_empty()).then(|| pressed.join(" "))
            })
            .collect()
    };
    for (base, ..) in GRIDS {
        for lang in ["DE", "EN"] {
            let file = format!("{base}-{lang}.streamDeckProfile");
            let old = std::fs::read(super::edition5::old_profile_path(&folder(), &file)).expect("old");
            let new = std::fs::read(folder().join(&file)).expect("new");
            let missing: Vec<String> = own(&old).difference(&own(&new)).cloned().collect();
            assert!(missing.is_empty(), "{file}: {missing:?} of the old profile are not in the new one");
        }
    }
}

/// The way back is the key "Switch Profile" of the Stream Deck program with no target, so it needs no setup. The
/// plugin cannot press it, and no other key of a profile asks for the previous one. The devices with room for the
/// whole layout have it on the page VerseKit, the others on one page of every page of the layout.
#[test]
fn every_profile_has_the_back_key_without_a_target() {
    for (base, ..) in GRIDS {
        for lang in ["DE", "EN"] {
            let file = format!("{base}-{lang}.streamDeckProfile");
            let bytes = std::fs::read(folder().join(&file)).expect("profile");
            let keys = placed(&bytes).1;
            let back: Vec<_> =
                keys.iter().filter(|k| k.action["UUID"] == "com.elgato.streamdeck.profile.rotate").collect();
            for key in &back {
                for target in ["DeviceUUID", "ProfileUUID"] {
                    assert_eq!(key.action["Settings"][target], "", "{file}: a target in {}", key.action);
                }
                assert_eq!(key.action["States"][0]["Title"], if lang == "EN" { "Back" } else { "Zurück" }, "{file}");
                let image = key.action["States"][0]["Image"].as_str().unwrap_or("");
                assert!(!image.is_empty(), "{file}: a back key without a picture");
            }
            // Where the pages are chosen, and on the + XL, one key leads back; the others have it on their pages.
            let whole = !["-Plus", "-Neo"].iter().any(|kind| base.ends_with(kind));
            if whole {
                assert_eq!(back.len(), 1, "{file}: back keys");
            } else {
                assert!(back.len() >= 17, "{file}: {} back keys", back.len());
            }
            let long = keys.iter().any(|k| !k.action["Settings"]["zurueck_lang"].is_null());
            assert!(!long, "{file}: a key still asks for the previous profile when held");
        }
    }
}

/// What the keys and dials of a profile do, without the keys that change pages: game actions (and those a
/// dangerous key holds), values, emotes, keys of the Stream Deck program and the keys of VerseKit itself.
fn functions(bytes: &[u8]) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for key in placed(bytes).1 {
        let uuid = key.action["UUID"].as_str().unwrap_or("");
        if uuid == Action::PageSwitch.uuid() || uuid == "com.elgato.streamdeck.profile.rotate" {
            continue;
        }
        let kind = uuid.rsplit('.').next().unwrap_or("");
        let settings = &key.action["Settings"];
        let mut game = Vec::new();
        for field in ["aktion", "aktion_links", "aktion_rechts", "aktion_druck", "aktion_zweite"] {
            game.extend(settings[field].as_str());
        }
        for tab in settings["reiter"].as_array().into_iter().flatten() {
            for field in ["links", "rechts", "druck"] {
                game.extend(tab[field].as_str());
            }
        }
        let mut told = false;
        for action in game.into_iter().filter(|a| !a.is_empty()) {
            found.insert(format!("action {action}"));
            if settings["gefaehrlich"] == true {
                found.insert(format!("guarded {action}"));
            }
            told = true;
        }
        for field in ["wert", "emote", "seite", "path"] {
            if let Some(name) = settings[field].as_str().filter(|n| !n.is_empty()) {
                found.insert(format!("{field} {name}"));
                told = true;
            }
        }
        let pressed: Vec<String> = settings["Hotkeys"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|h| h["VKeyCode"].as_i64().is_some_and(|code| code >= 0))
            .map(|h| format!("{}+{}", h["KeyModifiers"], h["VKeyCode"]))
            .collect();
        if !pressed.is_empty() {
            found.insert(format!("hotkey {}", pressed.join(" ")));
            told = true;
        }
        if !told {
            found.insert(format!("key {kind}"));
        }
    }
    found
}

/// The functions of every profile of edition 11 but the one of the Stream Deck + XL, by file.
fn edition_11() -> std::path::PathBuf {
    folder().join("../funktionen-ausgabe11.json")
}

/// Writes [`edition_11`] from a folder with the profiles of that edition (`VERSEKIT_OLD_PROFILES`).
#[test]
#[ignore = "writes a file of the tree"]
fn write_the_functions_of_edition_11() {
    let from = std::path::PathBuf::from(std::env::var("VERSEKIT_OLD_PROFILES").expect("VERSEKIT_OLD_PROFILES"));
    let mut all = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(from).expect("folder").flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(stem) = name.strip_suffix(".streamDeckProfile")
            && !stem.contains("-PlusXL-")
        {
            all.insert(stem.to_string(), functions(&std::fs::read(entry.path()).expect("profile")));
        }
    }
    assert_eq!(all.len(), 26);
    std::fs::write(edition_11(), serde_json::to_string_pretty(&all).expect("json") + "\n").expect("write");
}

#[test]
fn every_function_of_edition_11_is_still_in_the_profile_of_the_device() {
    let old: std::collections::BTreeMap<String, BTreeSet<String>> =
        serde_json::from_slice(&std::fs::read(edition_11()).expect("functions")).expect("json");
    assert_eq!(old.len(), 26);
    for (stem, wanted) in old {
        assert!(wanted.len() > 100, "{stem}: {} functions", wanted.len());
        let new = functions(&std::fs::read(folder().join(format!("{stem}.streamDeckProfile"))).expect("profile"));
        // The version stands on its own key where the profile before had it as a value.
        let replaced = |f: &String| f == "wert version" && new.contains("key version");
        let missing: Vec<&String> = wanted.difference(&new).filter(|f| !replaced(f)).collect();
        assert!(missing.is_empty(), "{stem}: {missing:?}");
    }
}

/// The profiles whose column of areas opens selection pages.
const CHOOSING: [&str; 3] = ["VerseKit-StreamDeck-XL", "VerseKit-StreamDeck-Mobile", "VerseKit-StreamDeck-Virtual8x4"];

#[test]
fn every_page_is_reached_with_two_presses_and_no_page_has_a_follow_up() {
    for base in CHOOSING {
        for (lang, menu) in [("DE", "Auswahl "), ("EN", " menu")] {
            let file = format!("{base}-{lang}");
            let bytes = std::fs::read(folder().join(format!("{file}.streamDeckProfile"))).expect("profile");
            let (names, keys) = placed(&bytes);
            let is_menu = |page: usize| names[page].starts_with(menu) || names[page].ends_with(menu);
            let switches: Vec<&Placed> =
                keys.iter().filter(|k| k.action["UUID"] == Action::PageSwitch.uuid()).collect();
            let target = |key: &Placed| key.action["Settings"]["seite_nr"].as_u64().expect("seite_nr") as usize;
            let menus: Vec<usize> = (0..names.len()).filter(|p| is_menu(*p)).collect();
            assert_eq!((names.len(), menus.len()), (27, 4), "{file}: {names:?}");
            assert_eq!(names[0], if lang == "DE" { "Flug" } else { "Flight" }, "{file}: the profile opens there");
            // First press: on every page the column holds the four areas, each leading to its selection page.
            for (page, page_name) in names.iter().enumerate() {
                let column: Vec<&&Placed> = switches.iter().filter(|k| k.page == page && k.column == 0).collect();
                assert_eq!(column.len(), 4, "{file} {page_name}");
                for key in &column {
                    let settings = &key.action["Settings"];
                    assert_eq!(target(key), menus[key.row as usize], "{file} {}: area {}", names[page], key.row);
                    assert_eq!(settings["bereich"], true);
                    if settings["aktiv"] != true {
                        assert_eq!(settings["punkte"], Value::Null, "{file}: dots only on the area shown");
                        assert_eq!(settings["unter"], Value::Null, "{file} {}: only the active area", names[page]);
                    }
                }
                let active: Vec<&&&Placed> = column.iter().filter(|k| k.action["Settings"]["aktiv"] == true).collect();
                assert_eq!(active.len(), 1, "{file} {}", names[page]);
                let settings = &active[0].action["Settings"];
                assert_eq!(settings["seite_jetzt"].as_u64(), Some(page as u64), "{file} {}", names[page]);
                assert_eq!(settings["unter"].is_string(), !is_menu(page), "{file} {}", names[page]);
            }
            // Second press: the keys of the selection pages lead to every page, each named after its page.
            let mut reached = BTreeSet::new();
            for key in switches.iter().filter(|k| k.column > 0) {
                assert!(is_menu(key.page), "{file} {}: a page switch beside the column", names[key.page]);
                let to = target(key);
                let short = match names[to].as_str() {
                    "Körper" | "Body" => "Vitals",
                    "Zielhilfe" | "Targeting" => "Pips",
                    "Flughilfe" | "Flight aids" => "IFCS",
                    name => name,
                };
                let shown = key.action["Settings"]["name"].as_str().expect("name");
                assert!(shown == short || shown == names[to], "{file}: {shown} leads to {}", names[to]);
                assert!(reached.insert(to), "{file}: {} twice", names[to]);
            }
            let pages: BTreeSet<usize> = (0..names.len()).filter(|p| !is_menu(*p)).collect();
            assert_eq!(reached, pages, "{file}: not on a selection page");
            for name in &names {
                assert!(!name.ends_with(" 2") || name == "Emotes 2", "{file}: a follow-up page {name}");
            }
        }
    }
}

/// The profiles of the MK.2 and the Mini are those of the sizes of 5 × 3 and 3 × 2 keys.
#[test]
fn the_small_devices_have_the_pages_of_their_sizes() {
    let keys = |file: &str| {
        let bytes = std::fs::read(folder().join(format!("{file}.streamDeckProfile"))).expect("profile");
        let (names, keys) = placed(&bytes);
        let mut keys: Vec<(usize, u64, u64, String)> = keys
            .into_iter()
            .map(|k| {
                let mut settings = k.action["Settings"].clone();
                if let Some(map) = settings.as_object_mut() {
                    map.remove("profil");
                }
                (k.page, k.column, k.row, format!("{} {settings}", k.action["UUID"]))
            })
            .collect();
        keys.sort();
        (names, keys)
    };
    for (device, size) in [("MK2", "5x3"), ("Mini", "3x2")] {
        for lang in ["DE", "EN"] {
            for kind in ["Virtual", "Mobile"] {
                let file = format!("VerseKit-StreamDeck-{kind}{size}-{lang}");
                assert!(keys(&format!("VerseKit-StreamDeck-{device}-{lang}")) == keys(&file), "{device}: {file}");
            }
        }
    }
}

/// The name of every shipped profile ends with the version that brought its edition.
#[test]
fn every_profile_is_named_with_the_version_that_brought_it() {
    for (base, ..) in GRIDS {
        // All but the decks with two rows of four keys or with dials beside nine columns choose their pages.
        let choosing = !["-PlusXL", "-Plus", "-Neo"].iter().any(|end| base.ends_with(end));
        let ending = format!(" {}", if choosing { CHOOSING_VERSION } else { PROFILE_VERSION });
        for lang in ["DE", "EN"] {
            let file = format!("{base}-{lang}.streamDeckProfile");
            let bytes = std::fs::read(folder().join(&file)).expect("profile");
            let entries = versekit_core::zip::entries(&bytes).expect("zip");
            let top = entries
                .iter()
                .find(|e| e.name.ends_with(".sdProfile/manifest.json") && e.name.matches('/').count() == 1)
                .expect("manifest");
            let text = versekit_core::zip::read(&bytes, top).expect("manifest");
            let value: serde_json::Value = serde_json::from_slice(&text).expect("json");
            let name = value["Name"].as_str().unwrap_or("");
            assert!(name.starts_with("VerseKit") && name.ends_with(&ending), "{file}: {name:?}");
        }
    }
}

/// An old profile keeps working: every action of the plugin it names is one the plugin knows, every page of a key
/// of the old kind is one it allows, and the pages of the seats are found by the names that were shipped.
#[test]
fn the_profiles_of_edition_5_still_use_only_actions_the_plugin_knows() {
    let mut seen = 0;
    for file in super::edition5::old_profiles(&folder()) {
        let bytes = std::fs::read(file.path()).expect("profile");
        let name = file.file_name().to_string_lossy().into_owned();
        let (pages, keys) = placed(&bytes);
        for key in keys {
            let uuid = key.action["UUID"].as_str().unwrap_or("");
            if !uuid.starts_with(&format!("{}.", streamdeck::PLUGIN_UUID)) {
                continue;
            }
            seen += 1;
            let action = Action::from_uuid(uuid).unwrap_or_else(|| panic!("{name}: unknown action {uuid}"));
            if action == Action::Page {
                let page = key.action["Settings"]["seite"].as_str().unwrap_or("");
                assert!(streamdeck::page_allowed(page), "{name}: page {page:?}");
            }
        }
        for page in [streamdeck::DevicePage::OnFoot, streamdeck::DevicePage::Flight, streamdeck::DevicePage::Turret] {
            assert!(page.number_in(&pages).is_some(), "{name}: no page {page:?} in {pages:?}");
        }
    }
    assert!(seen > 1000, "{seen} keys of the plugin in the old profiles");
}

/// The switches of the game: the action, the value of the telemetry that says its state and whether the action names
/// the opposite of what the value says (decoupled and not coupled, gimbals free and not locked).
const SWITCHES: [(&str, &str, bool); 28] = [
    ("v_toggle_landing_system", "fahrwerk", false),
    ("v_vtol_toggle", "vtol", false),
    ("v_transform_cycle", "umbau", false),
    ("v_lights", "licht", false),
    ("v_light_amplification_toggle", "lichtverstaerkung", false),
    ("v_ifcs_vector_decoupling_toggle", "ifcs_gekoppelt", true),
    ("v_ifcs_speed_limiter_toggle", "ifcs_tempolimit", false),
    ("v_toggle_all_doors", "tueren", false),
    ("v_toggle_all_doorlocks", "tuerschloss", false),
    ("v_power_toggle", "strom_alle", false),
    ("v_power_toggle_thrusters", "strom_triebwerke", false),
    ("v_power_toggle_weapons", "strom_waffen", false),
    ("v_power_toggle_shields", "strom_schildgeneratoren", false),
    ("v_weapon_gimbals_state_toggle", "gimbal_sperre", true),
    ("v_weapon_staggered_fire_toggle", "versetztes_feuer", false),
    ("v_ifcs_toggle_gforce_safety", "ifcs_gsafe", false),
    ("v_ifcs_toggle_esp", "ifcs_esp", false),
    ("v_ifcs_proximity_assist_toggle", "ifcs_naehe", false),
    ("v_ifcs_gravity_compensation_toggle", "ifcs_schwerkraft", false),
    ("v_ifcs_stability_toggle", "ifcs_stabilitaet", false),
    ("v_ifcs_wind_compensation_toggle", "ifcs_wind", false),
    ("v_ifcs_core_toggle", "ifcs_kern", false),
    ("v_ifcs_throttle_swap_mode", "ifcs_tempomat", false),
    ("v_ifcs_command_toggle", "ifcs_befehl", false),
    ("v_weapon_ui_scale_toggle", "grosse_anzeige", false),
    ("v_weapon_pip_prec_line_toggle", "praezisionslinien", false),
    ("v_weapon_pip_toggle_lead_lag", "vorhalte_pips", false),
    ("v_weapon_pip_fade_toggle", "verblassende_pips", false),
];

/// The switches that need no line above: the single pip and the advanced HUD, whose field follows the mode.
const MORE_SWITCHES: [(&str, &str, bool); 2] = [
    ("v_weapon_pip_combination_type_toggle", "einzel_pips", false),
    ("v_flight_advanced_hud_toggle", "hud_scm", false),
];

#[test]
fn every_switch_of_the_game_reads_its_own_state_from_the_telemetry() {
    let table: Vec<(&str, &str, bool)> = SWITCHES.into_iter().chain(MORE_SWITCHES).collect();
    let mut seen = BTreeSet::new();
    for (name, ..) in GRIDS {
        for lang in ["DE", "EN"] {
            let bytes = std::fs::read(folder().join(format!("{name}-{lang}.streamDeckProfile"))).expect("profile");
            for placed in placed(&bytes).1.iter().filter(|p| !p.encoder) {
                let settings = &placed.action["Settings"];
                let at = format!("{name}-{lang} page {} {},{}", placed.page, placed.column, placed.row);
                assert!(settings["umschalter"].as_bool() != Some(true), "{at}: counts the presses instead of reading");
                let Some(field) = settings["zustand"].as_str() else { continue };
                let action = settings["aktion"].as_str().unwrap_or("");
                let turned = settings["umkehren"].as_bool() == Some(true);
                assert!(table.contains(&(action, field, turned)), "{at}: {action} reads {field}, turned {turned}");
                assert!(catalog::entry(field).is_some(), "{at}: {field} is no value of the telemetry");
                seen.insert(action.to_string());
            }
        }
    }
    for (action, ..) in &table {
        assert!(seen.contains(*action), "no profile has a switch for {action}");
    }
}

/// A key of the new layout that shows a value never presses a game action by itself, and a dial that only shows
/// something has no action: the cards of the dials have no game action at all.
#[test]
fn the_dials_that_only_show_something_press_no_game_action() {
    let bytes = std::fs::read(folder().join("VerseKit-StreamDeck-PlusXL-DE.streamDeckProfile")).expect("profile");
    let cards = [
        Action::Pilot,
        Action::Navigation,
        Action::ContractCard,
        Action::Instruments,
        Action::ShipCard,
        Action::Performance,
        Action::VerseCard,
    ]
    .map(|a| a.uuid());
    let mut seen = 0;
    for key in placed(&bytes).1.into_iter().filter(|k| k.encoder) {
        let uuid = key.action["UUID"].as_str().unwrap_or("").to_string();
        if cards.contains(&uuid) {
            seen += 1;
            let settings = key.action["Settings"].as_object().cloned().unwrap_or_default();
            for (field, value) in settings {
                assert!(
                    !field.starts_with("aktion") || value.as_str().is_none_or(str::is_empty),
                    "{uuid}: {field} {value}"
                );
            }
        }
    }
    // 17 pages with Pilot and Ort, and the cards of the pages that have them.
    assert!(seen >= 60, "{seen} dials that show something");
}
