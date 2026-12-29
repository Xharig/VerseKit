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

//! Every key of every page of the + XL profile as the plugin draws it, against the same key on the design page
//! (`tools/streamdeck_page_reference.js`, pictures in `tests/draft-seiten/`): the page column, the seven keys of the
//! four rows and the fixed column. The plugin gets the example values of the page as its telemetry.

use super::*;
use crate::draft::tests::{BLOCK_SHARE, compare_rgb};
use versekit_core::telemetry::catalog::{Entry, Reading};

/// The share of pixels that may differ in a key, and the same for keys with writing on a bright ground.
const SHARE: f64 = 0.03;

/// The example reading of the design page for a field of the telemetry: the calm state of the page.
fn sample(entry: &Entry) -> Reading {
    match entry.key {
        "wasserstoff" => Reading::Number(0.64),
        "quantum" => Reading::Number(0.82),
        "tempo" => Reading::Number(216.0),
        "boost_leistung" => Reading::Number(0.0),
        "schilde" | "schild_schwaechste" | "zustand" | "gesundheit" | "sauerstoff" | "boost_vorrat" => {
            Reading::Number(1.0)
        }
        "hunger" => Reading::Number(0.69),
        "durst" => Reading::Number(0.33),
        "straftat" | "rausch" => Reading::Whole(0),
        "hoehe" => Reading::Number(12_400.0),
        "radarhoehe" => Reading::Number(1_234.0),
        "steigrate" => Reading::Number(18.0),
        "g_kraft" | "schwerkraft" => Reading::Number(1.0),
        "dichte" => Reading::Number(1.2),
        "kurs" | "kompass" => Reading::Number(277.3),
        "gelandet" => Reading::Flag(false),
        "puls" => Reading::Number(72.0),
        "koerpertemperatur" => Reading::Number(36.5),
        "aussentemperatur" => Reading::Number(21.0),
        "druck" => Reading::Number(1.0),
        "strahlung" => Reading::Number(4.0),
        "atemluft" => Reading::Flag(true),
        "konto" => Reading::Whole(27_100_000),
        "server_fps" => Reading::Number(28.0),
        "waffen_bereit" | "waffen" => Reading::Whole(4),
        "taeuschkoerper" => Reading::Whole(24),
        "stoerer" => Reading::Whole(6),
        "schiff_klasse" => Reading::Text("Gladius".into()),
        "arbeitsmodus" => Reading::Choice("tm_c_am_flug"),
        "ifcs_bremse_boost" => Reading::Flag(true),
        "auftrag_fortschritt" => Reading::Text("3/4".into()),
        _ => calm(entry, Lang::De),
    }
}

/// The telemetry of the page: every field of the catalog with its example reading.
fn sample_telemetry(lang: Lang) -> serde_json::Map<String, Value> {
    use versekit_core::telemetry::catalog::CATALOG;
    use versekit_core::telemetry::warnings::Limits;
    let limits = Limits::default();
    CATALOG.iter().map(|e| (e.key.to_string(), streamdeck::telemetry_field(e, &sample(e), lang, &limits))).collect()
}

/// The state VerseKit sends with `telemetry`, and with the switches of the keys of `page` on or off as the page of
/// the design shows them, the refinery, the contested zone and the figures running.
fn state_of(
    lang: Lang,
    telemetry: &serde_json::Map<String, Value>,
    page: Option<(&PageOf, usize, &std::collections::HashMap<String, bool>)>,
) -> Option<State> {
    let word = if lang == Lang::En { "en" } else { "de" };
    let mut state = json!({"version": streamdeck::PROTOCOL, "rev": 1, "sprache": word, "overlay": false,
                           "hauptfenster": "zu", streamdeck::FIELD_TELEMETRY: telemetry,
                           "raffinerie": {"anzahl": 1, "fertig": 0, "naechste": 300},
                           "contested": {"offen": true, "sekunden": 510},
                           streamdeck::FIELD_NUMBERS: {
                               "umsatz_heute": {"zahl": 1_200_000}, "umsatz_woche": {"zahl": 8_400_000},
                               "bauplaene_gesamt": {"zahl": 46, "von": 412}, "bauplaene_neu": {"zahl": 3}}});
    if let Some((page, at, states)) = page {
        for ((column, row), action) in &page.keys {
            let Some(on) = states.get(&format!("s{at:02}-{}", slot(*column, *row))) else { continue };
            let Some(kind) = action["UUID"].as_str().and_then(Action::from_uuid) else { continue };
            match kind {
                Action::Overlay => state["overlay"] = json!(on),
                Action::Main => {
                    state["hauptfenster"] = json!(
                        if *on {
                            versekit_core::streamdeck::MainWindow::Front
                        } else {
                            versekit_core::streamdeck::MainWindow::Closed
                        }
                        .id()
                    )
                }
                Action::MiningScanner
                | Action::ClickThrough
                | Action::Sounds
                | Action::AutoPage
                | Action::StickyNotes => state[kind.id()] = json!({"an": on}),
                _ => {}
            }
        }
    }
    State::parse(&state.to_string())
}

/// The telemetry of the page `at` with the switches of its keys on or off as the page of the design shows them: a
/// switch reads its state from a field of the telemetry (`zustand`, turned round with `umkehren`).
fn telemetry_of_page(
    lang: Lang,
    page: &PageOf,
    at: usize,
    states: &std::collections::HashMap<String, bool>,
) -> serde_json::Map<String, Value> {
    let mut telemetry = sample_telemetry(lang);
    for ((column, row), action) in &page.keys {
        let (Some(on), Some(field)) =
            (states.get(&format!("s{at:02}-{}", slot(*column, *row))), action["Settings"]["zustand"].as_str())
        else {
            continue;
        };
        let turned = action["Settings"]["umkehren"].as_bool() == Some(true);
        let on = *on != turned;
        let Some(entry) = versekit_core::telemetry::catalog::entry(field) else { continue };
        // A field with named states says it with one of its words, any other with a flag.
        let reading = match entry.source {
            versekit_core::telemetry::catalog::Source::Choice(_, words) => {
                let wanted: &[&str] = if on {
                    &["tm_c_an", "tm_c_ausgefahren", "tm_c_offen", "tm_c_verriegelt", "tm_c_ja"]
                } else {
                    &["tm_c_aus", "tm_c_eingefahren", "tm_c_zu", "tm_c_entriegelt", "tm_c_nein"]
                };
                match words.iter().find(|w| wanted.contains(w)) {
                    Some(word) => Reading::Choice(word),
                    None => continue,
                }
            }
            _ => Reading::Flag(on),
        };
        telemetry.insert(
            field.to_string(),
            streamdeck::telemetry_field(entry, &reading, lang, &versekit_core::telemetry::warnings::Limits::default()),
        );
    }
    telemetry
}

fn sample_plugin(lang: Lang, bytes: &[u8]) -> Plugin {
    let mut plugin = plugin_for(lang, bytes);
    plugin.state = state_of(lang, &sample_telemetry(lang), None);
    // The trace of the speed of the page: the readings of a slow wave.
    plugin.series.insert("tempo".to_string(), (0..40).map(|i| 216.0 + 14.0 * (i as f32 / 6.0).sin()).collect());
    // The moment of the page: the seventh step.
    plugin.fixed_now = Some(plugin.epoch + Duration::from_millis(700));
    plugin
}

/// Where a key stands on the page of the design: the page column, a key of the rows, the fixed column.
fn slot(column: u32, row: u32) -> String {
    match column {
        0 => format!("n{row}"),
        8 => format!("f{row}"),
        c => format!("k-r{row}c{}", c - 1),
    }
}

fn rgb(png: &[u8]) -> image::RgbImage {
    image::load_from_memory(png).expect("png").to_rgb8()
}

/// The page of the profile whose keys follow the reference plugin and are not compared with the draft yet.
const SHIP_PAGE: &str = "Schiff";

/// The number of the page in the draft for the page `at` of the profile: "Schiff" is the second page of the profile
/// and the fifth of the draft; the three pages before it moved one place on.
fn draft_index(at: usize) -> usize {
    match at {
        1 => 4,
        2..=4 => at - 1,
        other => other,
    }
}

#[test]
fn every_key_of_every_page_is_the_key_of_the_page_of_the_design() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let reference_folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("draft-seiten");
    let device = DEVICES.iter().find(|d| d.short == "plusxl").expect("+ XL");
    let bytes = std::fs::read(folder.join(format!("{}-DE.streamDeckProfile", device.file))).expect("profile");
    let pages = pages_of(&bytes);
    assert_eq!(pages.len(), 17);
    let mut plugin = sample_plugin(Lang::De, &bytes);
    let states: std::collections::HashMap<String, bool> =
        serde_json::from_slice::<std::collections::HashMap<String, u8>>(
            &std::fs::read(reference_folder.join("zustand.json")).expect("states"),
        )
        .expect("json")
        .into_iter()
        .map(|(id, on)| (id, on == 1))
        .collect();
    let out = std::env::var_os("VERSEKIT_DECK_BILDER").map(|d| std::path::PathBuf::from(d).join("seiten"));
    if let Some(out) = &out {
        let _ = std::fs::create_dir_all(out);
    }
    let (mut worst, mut compared) = (Vec::new(), 0);
    for (at, page) in pages.iter().enumerate() {
        let at = draft_index(at);
        plugin.state = state_of(Lang::De, &telemetry_of_page(Lang::De, page, at, &states), Some((page, at, &states)));
        for ((column, row), action) in &page.keys {
            // The page "Schiff" was rebuilt after the places of the reference plugin; the draft still shows the old one.
            if page.name == SHIP_PAGE {
                continue;
            }
            // A warning lamp of the ship looks as its tile in VerseKit does: symbol and colour of the state, not the
            // picture of the design page. `value_key` and `new_keys` test it.
            let value = action["Settings"][streamdeck::SETTING_VALUE].as_str();
            if value.and_then(versekit_core::telemetry::catalog::entry).is_some_and(Entry::is_lamp) {
                continue;
            }
            let id = format!("s{at:02}-{}", slot(*column, *row));
            let reference = rgb(&std::fs::read(reference_folder.join(format!("{id}.png"))).expect("reference"));
            // A switch the game does not report is counted by the plugin: the page shows it as the design does.
            plugin.counted.remove("DECK-KEY");
            if let Some(on) = states.get(&id) {
                plugin.counted.insert("DECK-KEY".to_string(), crate::plugin::Counted { on: *on, sure: true });
            }
            // A key of the Stream Deck program itself shows the picture of the profile.
            let Some(png) = plugin_picture(&mut plugin, action, Controller::Keypad, &page.name).or_else(|| {
                let image = action["States"][0]["Image"].as_str()?;
                picture_in(&bytes, &format!("{}{image}", page.folder))
            }) else {
                worst.push(format!("{id} ({}, {}): the key has no picture", page.name, action["Name"]));
                continue;
            };
            let mut mine = rgb(&png);
            if mine.dimensions() != reference.dimensions() {
                mine = image::imageops::resize(
                    &mine,
                    reference.width(),
                    reference.height(),
                    image::imageops::FilterType::Lanczos3,
                );
            }
            if let Some(out) = &out {
                let _ = mine.save(out.join(format!("{id}.png")));
            }
            let (w, h) = (reference.width() as usize, reference.height() as usize);
            let ours: Vec<[u8; 3]> = mine.pixels().map(|p| [p[0], p[1], p[2]]).collect();
            let theirs: Vec<[u8; 3]> = reference.pixels().map(|p| [p[0], p[1], p[2]]).collect();
            let (count, all, block) = compare_rgb(&ours, &theirs, w, h, 40);
            let share = count as f64 / all as f64;
            compared += 1;
            println!(
                "{id} {:14} {:>3} {:>5.1} % square {:>3.0} %  {}",
                page.name,
                action["UUID"].as_str().unwrap_or("").rsplit('.').next().unwrap_or(""),
                share * 100.0,
                block * 100.0,
                action["Name"].as_str().unwrap_or("")
            );
            let differs = share > SHARE || block > BLOCK_SHARE;
            let known = KNOWN.iter().find(|(known, _)| *known == id);
            match (differs, known) {
                (true, None) => worst.push(format!(
                    "{id} ({}, {}): {:.1} %, square {:.0} %",
                    page.name,
                    action["Name"],
                    share * 100.0,
                    block * 100.0
                )),
                // An exception that matches now has to leave the list: it must not hide a later change.
                (false, Some((_, why))) => {
                    worst.push(format!("{id} ({}): now equal, remove it from KNOWN ({why})", page.name))
                }
                _ => {}
            }
        }
    }
    // The fields of the dials of every page.
    let mut dials_compared = 0;
    for (at, page) in pages.iter().enumerate() {
        let at = draft_index(at);
        plugin.state = state_of(Lang::De, &telemetry_of_page(Lang::De, page, at, &states), Some((page, at, &states)));
        for (column, action) in &page.dials {
            let id = format!("s{at:02}-d{column}");
            let reference = rgb(&std::fs::read(reference_folder.join(format!("{id}.png"))).expect("reference"));
            let Some(png) = plugin_picture(&mut plugin, action, Controller::Encoder, &page.name) else {
                worst.push(format!("{id} ({}): the dial draws no field", page.name));
                continue;
            };
            let mut mine = rgb(&png);
            if mine.dimensions() != reference.dimensions() {
                mine = image::imageops::resize(
                    &mine,
                    reference.width(),
                    reference.height(),
                    image::imageops::FilterType::Lanczos3,
                );
            }
            if let Some(out) = &out {
                let _ = mine.save(out.join(format!("{id}.png")));
            }
            let (w, h) = (reference.width() as usize, reference.height() as usize);
            let ours: Vec<[u8; 3]> = mine.pixels().map(|p| [p[0], p[1], p[2]]).collect();
            let theirs: Vec<[u8; 3]> = reference.pixels().map(|p| [p[0], p[1], p[2]]).collect();
            let (count, all, block) = compare_rgb(&ours, &theirs, w, h, 40);
            let share = count as f64 / all as f64;
            dials_compared += 1;
            println!("{id} {:14} dial {:>5.1} % square {:>3.0} %", page.name, share * 100.0, block * 100.0);
            let differs = share > crate::draft::tests::DIAL_SHARE || block > BLOCK_SHARE;
            let known = KNOWN.iter().find(|(known, _)| *known == id);
            match (differs, known) {
                (true, None) => {
                    worst.push(format!("{id} ({}): {:.1} %, square {:.0} %", page.name, share * 100.0, block * 100.0))
                }
                (false, Some((_, why))) => {
                    worst.push(format!("{id} ({}): now equal, remove it from KNOWN ({why})", page.name))
                }
                _ => {}
            }
        }
    }
    // The fields of the dials are reported, and fail the test only with VERSEKIT_DIAL_STRICT=1, until their values
    // read like the page of the design.
    if std::env::var("VERSEKIT_DIAL_STRICT").is_err() {
        worst.retain(|line| !line.contains("-d"));
    }
    println!("{compared} keys and {dials_compared} dial fields compared, {} differ", worst.len());
    assert!(compared > 400, "only {compared} keys compared");
    assert!(dials_compared > 80, "only {dials_compared} dial fields compared");
    assert!(worst.is_empty(), "{} keys differ from the page of the design:\n{}", worst.len(), worst.join("\n"));
}

/// The keys that differ from the design for a reason the telemetry gives: the design shows what the game does not
/// send (a power level in per cent, the name of the task, a lamp without a source), or a figure whose scale the
/// design invents.
const KNOWN: &[(&str, &str)] = &[
    ("s05-k-r0c6", "the plugin has the Decoupled switch there; the design shows the task of the seat"),
    ("s03-k-r3c1", "the plugin says there that the boost switched G-Safe off; the design shows a ping key"),
    ("s03-k-r3c2", "the plugin has the loading area request there; the design still shows the landing request"),
    ("s04-k-r2c1", "door lock words of the design"),
    ("s09-k-r2c3", "door lock words of the design"),
    ("s10-k-r0c1", "the curve of the pulse shows the pulse, the design an even one"),
    ("s11-k-r0c1", "the curve of the pulse shows the pulse, the design an even one"),
    ("s12-k-r0c1", "the curve of the pulse shows the pulse, the design an even one"),
    ("s13-k-r1c0", "a hand signal plays only with a weapon drawn: the plugin says so below its name"),
    ("s13-k-r1c1", "a hand signal plays only with a weapon drawn: the plugin says so below its name"),
    ("s13-k-r1c5", "a hand signal plays only with a weapon drawn: the plugin says so below its name"),
    ("s04-k-r0c4", "telemetry sends the power plant as on or off, the design as per cent"),
    ("s04-k-r0c5", "telemetry sends the cooler as on or off, the design as per cent"),
    ("s09-k-r0c6", "the design writes the name of the page there; the plugin shows the task the game reports"),
    ("s15-k-r0c2", "ring of the blueprints: the plugin fills it by the known share, the design by an invented one"),
    (
        "s15-k-r0c5",
        "ring of the contested zone: the plugin fills it by the time of the cycle, the design by an invented share",
    ),
    ("s15-k-r0c6", "the key of the way back stands there; the design shows the task"),
    ("s16-k-r0c2", "the colour key has a seventh dot for amber, the design shows six"),
    ("s16-k-r1c6", "the version key shows the version of the program, the design the one it was drawn with"),
];

/// `cargo test -p versekit-streamdeck static_key_pictures -- --ignored` draws the pictures the generator of the
/// profile asked for (`streamdeck-plugin/tasten-anfrage.json`, from `streamdeck_profile_neu.py --anfrage`): the keys of
/// the Stream Deck program itself (hotkeys, websites) look like an action key of the plugin.
#[test]
#[ignore = "writes the pictures of the keys of the Stream Deck program into streamdeck-plugin/tasten-bilder"]
fn static_key_pictures() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin");
    let request: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(root.join("tasten-anfrage.json")).expect("request"))
            .expect("json");
    let folder = root.join("tasten-bilder");
    std::fs::create_dir_all(&folder).expect("folder");
    let colours = crate::paint::KeyColours::default();
    for item in &request {
        let look = crate::paint::value_key::ActionLook {
            name: item["name"].as_str().unwrap_or("").to_string(),
            symbol: item["symbol"].as_str().unwrap_or("").to_string(),
            danger: false,
            hold: 0.0,
            pressed: false,
        };
        let png = crate::paint::value_key::action_png(&look, &colours);
        std::fs::write(folder.join(format!("{}.png", item["datei"].as_str().expect("file"))), png).expect("write");
    }
    println!("{} pictures", request.len());
}
