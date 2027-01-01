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

//! Pictures of whole decks for the web page: every device a shipped profile is made for, with the pages Flug,
//! Bergbau and Körper of its profile, the keys in their grid and the dials of the + and the + XL below them, in a plain
//! dark body drawn here, named with the device and its size; and one picture of all devices side by side with keys of one
//! size. Keys of the plugin are drawn by the plugin with example values of the telemetry, keys of the Stream Deck program
//! show the picture the profile gives them.
//!
//! `VERSEKIT_DECK_BILDER=<folder> cargo test -p versekit-streamdeck deck_pictures -- --ignored` writes
//! `deck-<device>-<page>-<de|en>.png` and `geraete-uebersicht-<de|en>.png`.

mod page_compare;

use super::*;
use crate::paint;
use resvg::tiny_skia::{self, FillRule, Paint, PathBuilder, Pixmap, Transform};
use versekit_core::telemetry::catalog::CATALOG;
use versekit_core::telemetry::warnings::Limits;
use versekit_core::theme::Color;

/// A device with a shipped profile: the file name without language, its name, the columns and rows of its keys, its dials.
struct Device {
    file: &'static str,
    short: &'static str,
    name: [&'static str; 2],
    columns: u32,
    rows: u32,
    dials: u32,
}

const DEVICES: [Device; 7] = [
    Device {
        file: "VerseKit-StreamDeck-Mini",
        short: "mini",
        name: ["Stream Deck Mini", "Stream Deck Mini"],
        columns: 3,
        rows: 2,
        dials: 0,
    },
    Device {
        file: "VerseKit-StreamDeck-Neo",
        short: "neo",
        name: ["Stream Deck Neo", "Stream Deck Neo"],
        columns: 4,
        rows: 2,
        dials: 0,
    },
    Device {
        file: "VerseKit-StreamDeck-MK2",
        short: "mk2",
        name: ["Stream Deck MK.2 / Standard", "Stream Deck MK.2 / Standard"],
        columns: 5,
        rows: 3,
        dials: 0,
    },
    Device {
        file: "VerseKit-StreamDeck-XL",
        short: "xl",
        name: ["Stream Deck XL", "Stream Deck XL"],
        columns: 8,
        rows: 4,
        dials: 0,
    },
    Device {
        file: "VerseKit-StreamDeck-Mobile",
        short: "mobile",
        name: ["Stream Deck Mobile (App, iPad)", "Stream Deck Mobile (app, iPad)"],
        columns: 8,
        rows: 4,
        dials: 0,
    },
    Device {
        file: "VerseKit-StreamDeck-PlusXL",
        short: "plusxl",
        name: ["Stream Deck + XL", "Stream Deck + XL"],
        columns: 9,
        rows: 4,
        dials: 6,
    },
    Device {
        file: "VerseKit-StreamDeck-Plus",
        short: "plus",
        name: ["Stream Deck +", "Stream Deck +"],
        columns: 4,
        rows: 2,
        dials: 4,
    },
];

/// The pages shown: their exact name in the profile (German, English), the word for the file.
const PAGES: [([&str; 2], &str); 3] =
    [(["Flug", "Flight"], "flug"), (["Bergbau", "Mining"], "bergbau"), (["Körper", "Body"], "koerper")];

/// The name of the page drawn for `device`. Decks of up to eight keys have the mining keys on the second part of the
/// mining page (the Mini, which chooses its pages, writes its number in brackets); its first part holds the readings.
fn page_name(device: &Device, names: [&str; 2], word: &str, lang: Lang) -> String {
    let name = names[usize::from(lang == Lang::En)];
    match (word == "bergbau" && device.columns * device.rows <= 8, device.short) {
        (true, "mini") => format!("{name} (2)"),
        (true, _) => format!("{name} 2"),
        _ => name.to_string(),
    }
}

fn size_words(device: &Device, lang: Lang) -> String {
    let keys = device.columns * device.rows;
    match (lang, device.dials) {
        (Lang::En, 0) => format!("{keys} keys"),
        (Lang::En, d) => format!("{keys} keys, {d} dials"),
        (_, 0) => format!("{keys} Tasten"),
        (_, d) => format!("{keys} Tasten, {d} Regler"),
    }
}

/// One page of a profile file: its name, the keys (place, action) and the dials, and the pictures of its folder.
struct PageOf {
    name: String,
    keys: Vec<((u32, u32), Value)>,
    dials: Vec<(u32, Value)>,
    folder: String,
}

fn pages_of(bytes: &[u8]) -> Vec<PageOf> {
    let entries = versekit_core::zip::entries(bytes).expect("zip");
    let read = |name: &str| -> Value {
        let entry = entries.iter().find(|e| e.name == name).expect(name);
        serde_json::from_slice(&versekit_core::zip::read(bytes, entry).expect("read")).expect("json")
    };
    let top =
        entries.iter().find(|e| e.name.split('/').count() == 2 && e.name.ends_with("/manifest.json")).expect("top");
    let root = top.name.trim_end_matches("manifest.json").to_string();
    let pages: Vec<String> = read(&top.name)["Pages"]["Pages"]
        .as_array()
        .expect("pages")
        .iter()
        .filter_map(|p| p.as_str().map(str::to_uppercase))
        .collect();
    pages
        .iter()
        .map(|page| {
            let folder = format!("{root}Profiles/{page}/");
            let manifest = read(&format!("{folder}manifest.json"));
            let (mut keys, mut dials) = (Vec::new(), Vec::new());
            for controller in manifest["Controllers"].as_array().into_iter().flatten() {
                for (place, action) in controller["Actions"].as_object().into_iter().flatten() {
                    let (c, r) = place.split_once(',').expect("place");
                    let (c, r) = (c.parse().expect("column"), r.parse().expect("row"));
                    if controller["Type"] == "Encoder" {
                        dials.push((c, action.clone()));
                    } else {
                        keys.push(((c, r), action.clone()));
                    }
                }
            }
            PageOf { name: manifest["Name"].as_str().unwrap_or("").to_string(), keys, dials, folder }
        })
        .collect()
}

fn picture_in(bytes: &[u8], path: &str) -> Option<Vec<u8>> {
    let entries = versekit_core::zip::entries(bytes).ok()?;
    let entry = entries.iter().find(|e| e.name == path)?;
    versekit_core::zip::read(bytes, entry).ok()
}

/// The reading of a value on a calm flight, as the sheets show it: full tanks, a few switches on, a name and a place
/// that read like a real one; every other value keeps its usual example.
fn calm(entry: &versekit_core::telemetry::catalog::Entry, lang: Lang) -> versekit_core::telemetry::catalog::Reading {
    use versekit_core::telemetry::catalog::{Reading, Source};
    let share = |v: f64| Reading::Number(v);
    match entry.key {
        "schilde" | "zustand" | "gesundheit" | "boost_vorrat" => share(1.0),
        "wasserstoff" => share(0.64),
        "quantum" => share(0.82),
        "sauerstoff" => share(0.94),
        "hunger" => share(0.72),
        "durst" => share(0.81),
        "schild_schwaechste" => Reading::Text("Front".into()),
        "tempo" => Reading::Number(228.0),
        "koerpertemperatur" => Reading::Number(36.8),
        "atemluft" => Reading::Flag(true),
        "quantum_aufladen" | "quantum_kalibrierung" => share(0.0),
        "quantum_status" => Reading::Choice("tm_c_q_aus"),
        "modus" => Reading::Choice("tm_c_scm"),
        "kurs" => Reading::Number(286.0),
        "straftat" => Reading::Whole(0),
        "spielername" => Reading::Text("Xharig".into()),
        "ort" => Reading::Text("Stanton › Crusader › Seraphim".into()),
        "schiff_klasse" => Reading::Text("Gladius".into()),
        "schiff_kennung" => Reading::Text("Gladius".into()),
        "auftrag" => Reading::Text(if lang == Lang::En { "Medium bounty" } else { "Kopfgeld mittel" }.into()),
        "auftrag_geber" => Reading::Text("Eckhart Security".into()),
        "auftrag_fortschritt" => Reading::Text("2/3".into()),
        "auftrag_restzeit" => Reading::Number(760.0),
        "fahrwerk" | "ifcs_tempolimit" | "versetztes_feuer" => Reading::Flag(true),
        _ => match (entry.source, entry.key) {
            (Source::Flag(_), key) if key.starts_with("ifcs_") || key.starts_with("strom_") => Reading::Flag(true),
            (Source::Flag(_), _) => Reading::Flag(false),
            _ => super::telemetry_sheet::usual(entry),
        },
    }
}

/// The plugin in `lang` with example values of the whole telemetry and every game action of `bytes` bound.
fn plugin_for(lang: Lang, bytes: &[u8]) -> Plugin {
    let limits = Limits::default();
    let telemetry: serde_json::Map<String, Value> = CATALOG
        .iter()
        .map(|e| (e.key.to_string(), streamdeck::telemetry_field(e, &calm(e, lang), lang, &limits)))
        .collect();
    let word = if lang == Lang::En { "en" } else { "de" };
    let state = json!({"version": streamdeck::PROTOCOL, "rev": 1, "sprache": word, "overlay": true, "hauptfenster": "zu",
                       streamdeck::FIELD_TELEMETRY: telemetry});
    let mut plugin = Plugin::new("DECK", Vec::new());
    plugin.missing = None;
    plugin.state = State::parse(&state.to_string());
    // The last readings of the speed, a slow wave, so the trace of the speed key has a shape.
    plugin.series.insert("tempo".to_string(), (0..24).map(|i| 216.0 + 14.0 * (i as f32 / 4.0).sin()).collect());
    // The keys that show a value press a game action too: bound like the others.
    let mut actions = profile_game_actions(bytes);
    for entry in versekit_core::zip::entries(bytes).expect("zip") {
        if !entry.name.to_ascii_lowercase().ends_with("/manifest.json") {
            continue;
        }
        let page: Value =
            serde_json::from_slice(&versekit_core::zip::read(bytes, &entry).expect("read")).unwrap_or_default();
        for controller in page["Controllers"].as_array().into_iter().flatten() {
            for action in controller["Actions"].as_object().into_iter().flat_map(|m| m.values()) {
                for field in ["aktion", "aktion_zweite"] {
                    if let Some(name) = action["Settings"][field].as_str().filter(|n| !n.is_empty()) {
                        actions.push(name.to_string());
                    }
                }
            }
        }
    }
    for action in actions {
        let binding = Binding {
            kind: "tastatur".into(),
            key: "F1".into(),
            unsafe_key: false,
            name: action.clone(),
            group: String::new(),
            map: String::new(),
        };
        plugin.bindings.insert(action, binding);
    }
    plugin
}

/// The picture the plugin sends for a key of the profile, or `None` for a key that is not one of the plugin.
fn plugin_picture(plugin: &mut Plugin, action: &Value, controller: Controller, page: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    let kind = Action::from_uuid(action["UUID"].as_str()?)?;
    let context = "DECK-KEY".to_string();
    let key = Key {
        action: kind,
        settings: action["Settings"].clone(),
        device: "D".into(),
        controller,
        page: Some(page.to_string()),
    };
    plugin.keys.insert(context.clone(), key);
    plugin.shown.clear();
    plugin.dial_sent.clear();
    let out = plugin.draw(&context);
    plugin.keys.remove(&context);
    let url = out.iter().find_map(|m| match m["event"].as_str() {
        Some("setImage") => m["payload"]["image"].as_str().map(String::from),
        Some("setFeedback") => m["payload"][crate::pack::DIAL_PICTURE].as_str().map(String::from),
        _ => None,
    })?;
    base64::engine::general_purpose::STANDARD.decode(url.split_once(",")?.1).ok()
}

fn colour(text: &str) -> Color {
    Color::parse(text).expect("colour")
}

fn fill_rounded(pixmap: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    let mut path = PathBuilder::new();
    path.move_to(x + r, y);
    path.line_to(x + w - r, y);
    path.quad_to(x + w, y, x + w, y + r);
    path.line_to(x + w, y + h - r);
    path.quad_to(x + w, y + h, x + w - r, y + h);
    path.line_to(x + r, y + h);
    path.quad_to(x, y + h, x, y + h - r);
    path.line_to(x, y + r);
    path.quad_to(x, y, x + r, y);
    path.close();
    let Some(path) = path.finish() else { return };
    let mut paint = Paint::default();
    paint.set_color_rgba8(c.r, c.g, c.b, 255);
    paint.anti_alias = true;
    pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
}

fn fill_circle(pixmap: &mut Pixmap, x: f32, y: f32, r: f32, c: Color) {
    let Some(path) = PathBuilder::from_circle(x, y, r) else { return };
    let mut paint = Paint::default();
    paint.set_color_rgba8(c.r, c.g, c.b, 255);
    paint.anti_alias = true;
    pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
}

/// `png` scaled to `w` × `h` and put at `x`, `y`.
fn put(pixmap: &mut Pixmap, png: &[u8], x: u32, y: u32, w: u32, h: u32) {
    let Ok(picture) = image::load_from_memory(png) else { return };
    let picture = image::imageops::resize(&picture.to_rgba8(), w, h, image::imageops::FilterType::Lanczos3);
    let full = pixmap.width();
    let height = pixmap.height();
    for (px, py, p) in picture.enumerate_pixels() {
        let (sx, sy) = (x + px, y + py);
        if sx >= full || sy >= height || p[3] == 0 {
            continue;
        }
        let under = pixmap.pixels()[(sy * full + sx) as usize];
        let a = f32::from(p[3]) / 255.0;
        let mix = |top: u8, bottom: u8| (f32::from(top) * a + f32::from(bottom) * (1.0 - a)).round() as u8;
        if let Some(c) = tiny_skia::PremultipliedColorU8::from_rgba(
            mix(p[0], under.red()),
            mix(p[1], under.green()),
            mix(p[2], under.blue()),
            255,
        ) {
            pixmap.pixels_mut()[(sy * full + sx) as usize] = c;
        }
    }
}

/// The measures of a deck with keys of `side` pixels: gap, edge, width and height of the body, height of the dial strip.
fn measures(device: &Device, side: u32) -> (u32, u32, u32, u32, u32) {
    let gap = side / 6;
    let edge = side / 3;
    let width = device.columns * side + (device.columns - 1) * gap + 2 * edge;
    let strip = (width - 2 * edge).checked_div(device.dials).map_or(0, |field| field / 2 + side * 3 / 4 + gap);
    let height = device.rows * side + (device.rows - 1) * gap + 2 * edge + strip;
    (gap, edge, width, height, strip)
}

/// The body of a deck with the pictures of `page` at `at` (left, top), keys of `side` pixels.
fn draw_deck(
    sheet: &mut Pixmap,
    plugin: &mut Plugin,
    bytes: &[u8],
    device: &Device,
    page: &PageOf,
    at: (u32, u32),
    side: u32,
) {
    let (x, y) = at;
    let (gap, edge, width, height, _) = measures(device, side);
    fill_rounded(sheet, x as f32, y as f32, width as f32, height as f32, edge as f32 * 0.8, colour("#1c1f24"));
    fill_rounded(
        sheet,
        x as f32 + 3.0,
        y as f32 + 3.0,
        width as f32 - 6.0,
        height as f32 - 6.0,
        edge as f32 * 0.7,
        colour("#24282e"),
    );
    for row in 0..device.rows {
        for column in 0..device.columns {
            let kx = x + edge + column * (side + gap);
            let ky = y + edge + row * (side + gap);
            fill_rounded(sheet, kx as f32, ky as f32, side as f32, side as f32, side as f32 * 0.14, colour("#050607"));
            let Some((_, action)) = page.keys.iter().find(|(place, _)| *place == (column, row)) else { continue };
            let picture = plugin_picture(plugin, action, Controller::Keypad, &page.name).or_else(|| {
                let image = action["States"][0]["Image"].as_str()?;
                picture_in(bytes, &format!("{}{image}", page.folder))
            });
            if let Some(png) = picture {
                let inset = side / 24;
                put(sheet, &png, kx + inset, ky + inset, side - 2 * inset, side - 2 * inset);
            }
        }
    }
    if device.dials == 0 {
        return;
    }
    let field_w = (width - 2 * edge) / device.dials;
    let field_h = field_w / 2;
    let top = y + edge + device.rows * (side + gap);
    fill_rounded(
        sheet,
        (x + edge) as f32,
        top as f32,
        (field_w * device.dials) as f32,
        field_h as f32,
        6.0,
        colour("#050607"),
    );
    for dial in 0..device.dials {
        let fx = x + edge + dial * field_w;
        if let Some((_, action)) = page.dials.iter().find(|(c, _)| *c == dial)
            && let Some(png) = plugin_picture(plugin, action, Controller::Encoder, &page.name)
        {
            put(sheet, &png, fx + 2, top + 2, field_w - 4, field_h - 4);
        }
        let knob = side as f32 * 0.32;
        let centre = (fx + field_w / 2) as f32;
        let middle = (top + field_h) as f32 + gap as f32 + knob;
        fill_circle(sheet, centre, middle, knob, colour("#0b0c0e"));
        fill_circle(sheet, centre, middle, knob * 0.82, colour("#2a2e35"));
    }
}

const WIDTH: u32 = 1600;

/// One picture: the name and size of the device, the page, the deck.
fn deck_picture(device: &Device, lang: Lang, name: &str, bytes: &[u8]) -> Option<Pixmap> {
    let pages = pages_of(bytes);
    let page = pages.iter().find(|p| p.name == name)?;
    let mut plugin = plugin_for(lang, bytes);
    let en = usize::from(lang == Lang::En);
    let units = |cells: u32| cells as f32 + (cells - 1) as f32 / 6.0 + 2.0 / 3.0;
    let side = ((WIDTH - 160) as f32 / units(device.columns)).min(216.0) as u32;
    let (_, _, width, height, _) = measures(device, side);
    let head = 120;
    let mut sheet = Pixmap::new(WIDTH, height + head + 60).expect("picture");
    sheet.fill(tiny_skia::Color::from_rgba8(0x12, 0x14, 0x17, 255));
    let title = format!("{} · {}", device.name[en], size_words(device, lang));
    paint::line_at(&mut sheet, &title, 40.0, WIDTH as f32 / 2.0, 46.0, colour("#f2f4f6"));
    let page_line = if en == 1 {
        format!("Page {} · example values", page.name)
    } else {
        format!("Seite {} · Beispielwerte", page.name)
    };
    paint::line_at(&mut sheet, &page_line, 26.0, WIDTH as f32 / 2.0, 92.0, colour("#9ce430"));
    draw_deck(&mut sheet, &mut plugin, bytes, device, page, ((WIDTH - width) / 2, head), side);
    Some(sheet)
}

/// All devices side by side with keys of one size, each named with its size, on two rows.
fn overview(lang: Lang, folder: &std::path::Path) -> Pixmap {
    let side = 72;
    let rows: [&[usize]; 2] = [&[0, 1, 2, 3], &[4, 5, 6]];
    let label = 90;
    let space = 60;
    let row_heights: Vec<u32> =
        rows.iter().map(|r| r.iter().map(|i| measures(&DEVICES[*i], side).3).max().unwrap_or(0) + label).collect();
    let row_widths: Vec<u32> = rows
        .iter()
        .map(|r| r.iter().map(|i| measures(&DEVICES[*i], side).2).sum::<u32>() + space * (r.len() as u32 - 1))
        .collect();
    let width = row_widths.iter().copied().max().unwrap_or(0) + 2 * space;
    let height = row_heights.iter().sum::<u32>() + 3 * space + 70;
    let mut sheet = Pixmap::new(width, height).expect("overview");
    sheet.fill(tiny_skia::Color::from_rgba8(0x12, 0x14, 0x17, 255));
    let en = usize::from(lang == Lang::En);
    let title = if en == 1 {
        "Every Stream Deck VerseKit ships a profile for, keys at one size"
    } else {
        "Alle Stream Decks mit VerseKit-Profil, Tasten in gleicher Größe"
    };
    paint::line_at(&mut sheet, title, 30.0, width as f32 / 2.0, 40.0, colour("#f2f4f6"));
    let mut top = 70 + space;
    for (r, row) in rows.iter().enumerate() {
        let mut left = (width - row_widths[r]) / 2;
        for i in *row {
            let device = &DEVICES[*i];
            let lang_word = if en == 1 { "EN" } else { "DE" };
            let bytes =
                std::fs::read(folder.join(format!("{}-{lang_word}.streamDeckProfile", device.file))).expect("profile");
            let pages = pages_of(&bytes);
            let page = pages.iter().find(|p| p.name == PAGES[0].0[en]).expect("Flug");
            let mut plugin = plugin_for(lang, &bytes);
            let (_, _, w, h, _) = measures(device, side);
            let y = top + (row_heights[r] - label - h);
            draw_deck(&mut sheet, &mut plugin, &bytes, device, page, (left, y), side);
            let centre = (left + w / 2) as f32;
            paint::line_at(
                &mut sheet,
                device.name[en],
                20.0,
                centre,
                (top + row_heights[r] - label + 30) as f32,
                colour("#f2f4f6"),
            );
            paint::line_at(
                &mut sheet,
                &size_words(device, lang),
                18.0,
                centre,
                (top + row_heights[r] - label + 58) as f32,
                colour("#9ce430"),
            );
            left += w + space;
        }
        top += row_heights[r] + space;
    }
    sheet
}

/// `pixmap` brought to [`WIDTH`] pixels wide.
fn save_wide(pixmap: &Pixmap, path: &std::path::Path) {
    if pixmap.width() == WIDTH {
        pixmap.save_png(path).expect("write");
        return;
    }
    let png = pixmap.encode_png().expect("png");
    let picture = image::load_from_memory(&png).expect("png").to_rgba8();
    let height = (picture.height() as f32 * WIDTH as f32 / picture.width() as f32).round() as u32;
    image::imageops::resize(&picture, WIDTH, height, image::imageops::FilterType::Lanczos3).save(path).expect("write");
}

#[test]
#[ignore = "writes pictures for the web page"]
fn deck_pictures() {
    let Ok(target) = std::env::var("VERSEKIT_DECK_BILDER") else { return };
    let target = std::path::PathBuf::from(target);
    std::fs::create_dir_all(&target).expect("folder");
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    for (lang, word) in [(Lang::De, "de"), (Lang::En, "en")] {
        for device in &DEVICES {
            let bytes =
                std::fs::read(folder.join(format!("{}-{}.streamDeckProfile", device.file, word.to_uppercase())))
                    .expect("profile");
            for (names, page) in PAGES {
                let name = page_name(device, names, page, lang);
                let picture =
                    deck_picture(device, lang, &name, &bytes).unwrap_or_else(|| panic!("{} {page}", device.file));
                save_wide(&picture, &target.join(format!("deck-{}-{page}-{word}.png", device.short)));
            }
        }
        save_wide(&overview(lang, &folder), &target.join(format!("geraete-uebersicht-{word}.png")));
    }
}

/// Every page of the profile `bytes` of a deck of `columns` by `rows` keys, sixteen to a sheet, each with its number
/// and name.
fn page_sheets(lang: Lang, bytes: &[u8], columns: u32, rows: u32) -> Vec<Pixmap> {
    let device = Device { file: "", short: "", name: ["", ""], columns, rows, dials: 0 };
    let (side, space, label) = (112, 40, 44);
    let (_, _, width, height, _) = measures(&device, side);
    let mut plugin = plugin_for(lang, bytes);
    let pages = pages_of(bytes);
    let mut sheets = Vec::new();
    for (part, shown) in pages.chunks(16).enumerate() {
        let lines = shown.len().div_ceil(4) as u32;
        let mut sheet =
            Pixmap::new(4 * (width + space) + space, lines * (height + label + space) + space).expect("sheet");
        sheet.fill(tiny_skia::Color::from_rgba8(0x0f, 0x11, 0x15, 255));
        for (at, page) in shown.iter().enumerate() {
            let x = space + (at as u32 % 4) * (width + space);
            let y = space + (at as u32 / 4) * (height + label + space);
            let title = format!("{} · {}", part * 16 + at, page.name);
            paint::line_at(&mut sheet, &title, 30.0, (x + width / 2) as f32, (y + 22) as f32, colour("#9ce430"));
            draw_deck(&mut sheet, &mut plugin, bytes, &device, page, (x, y + label), side);
        }
        sheets.push(sheet);
    }
    sheets
}

/// `VERSEKIT_DECK_BILDER=<folder> cargo test -p versekit-streamdeck choosing_pictures -- --ignored` writes
/// `wahl-<number>-<page>-<de|en>.png`, every page of the XL in both languages, and `bogen-<size>-<part>-<de|en>.png`,
/// every page of the smaller decks.
#[test]
#[ignore = "writes pictures into the folder of VERSEKIT_DECK_BILDER"]
fn choosing_pictures() {
    let Ok(target) = std::env::var("VERSEKIT_DECK_BILDER") else { return };
    let target = std::path::PathBuf::from(target);
    std::fs::create_dir_all(&target).expect("folder");
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let device = DEVICES.iter().find(|d| d.file == "VerseKit-StreamDeck-XL").expect("XL");
    for (lang, word) in [(Lang::De, "de"), (Lang::En, "en")] {
        let name = format!("VerseKit-StreamDeck-XL-{}.streamDeckProfile", word.to_uppercase());
        let bytes = std::fs::read(folder.join(name)).expect("profile");
        for (number, page) in pages_of(&bytes).iter().enumerate() {
            let picture = deck_picture(device, lang, &page.name, &bytes).unwrap_or_else(|| panic!("{}", page.name));
            let slug: String = page.name.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
            save_wide(&picture, &target.join(format!("wahl-{:02}-{slug}-{word}.png", number + 1)));
        }
        for (end, columns, rows) in [("MK2", 5, 3), ("Mobile3x4", 3, 4), ("Mini", 3, 2)] {
            let name = format!("VerseKit-StreamDeck-{end}-{}.streamDeckProfile", word.to_uppercase());
            let bytes = std::fs::read(folder.join(name)).expect("profile");
            for (part, sheet) in page_sheets(lang, &bytes, columns, rows).iter().enumerate() {
                sheet.save_png(target.join(format!("bogen-{end}-{}-{word}.png", part + 1))).expect("write");
            }
        }
    }
}

/// The sizes the player sets on the virtual deck and in the app Stream Deck Mobile: columns and rows.
const SIZES: [(u32, u32); 4] = [(8, 4), (5, 3), (3, 4), (3, 2)];

/// The flight page of the virtual deck in every size, keys of one size, two decks in a row, each named with its size.
/// The profiles of the app Mobile carry the same flight page.
fn sizes_sheet(lang: Lang, folder: &std::path::Path) -> Pixmap {
    let side = 112;
    let (space, label) = (56, 76);
    let devices: Vec<(Device, Vec<u8>)> = SIZES
        .iter()
        .map(|&(columns, rows)| {
            let word = if lang == Lang::En { "EN" } else { "DE" };
            let name = format!("VerseKit-StreamDeck-Virtual{columns}x{rows}-{word}.streamDeckProfile");
            let bytes = std::fs::read(folder.join(name)).expect("profile");
            (Device { file: "", short: "", name: ["", ""], columns, rows, dials: 0 }, bytes)
        })
        .collect();
    let line_width = |line: &[(Device, Vec<u8>)]| {
        line.iter().map(|(d, _)| measures(d, side).2).sum::<u32>() + space * (line.len() as u32 - 1)
    };
    let line_height = |line: &[(Device, Vec<u8>)]| line.iter().map(|(d, _)| measures(d, side).3).max().unwrap_or(0);
    let width = devices.chunks(2).map(line_width).max().unwrap_or(0) + 2 * space;
    let height = devices.chunks(2).map(|l| line_height(l) + label + space).sum::<u32>() + space;
    let mut sheet = Pixmap::new(width, height).expect("sheet");
    sheet.fill(tiny_skia::Color::from_rgba8(0x0f, 0x11, 0x15, 255));
    let en = usize::from(lang == Lang::En);
    let mut top = space;
    for line in devices.chunks(2) {
        let mut left = (width - line_width(line)) / 2;
        for (device, bytes) in line {
            let pages = pages_of(bytes);
            let page = pages.iter().find(|p| p.name == PAGES[0].0[en]).expect("flight page");
            let mut plugin = plugin_for(lang, bytes);
            let (_, _, w, h, _) = measures(device, side);
            draw_deck(&mut sheet, &mut plugin, bytes, device, page, (left, top), side);
            let text = format!("{} x {} · {}", device.columns, device.rows, size_words(device, lang));
            paint::line_at(&mut sheet, &text, 40.0, (left + w / 2) as f32, (top + h + 42) as f32, colour("#9ce430"));
            left += w + space;
        }
        top += line_height(line) + label + space;
    }
    sheet
}

/// `VERSEKIT_DECK_BILDER=<folder> cargo test -p versekit-streamdeck deck_sizes_sheet -- --ignored` writes
/// `deck-groessen-<de|en>.png`.
#[test]
#[ignore = "writes a picture into the folder of VERSEKIT_DECK_BILDER"]
fn deck_sizes_sheet() {
    let Ok(target) = std::env::var("VERSEKIT_DECK_BILDER") else { return };
    let target = std::path::PathBuf::from(target);
    std::fs::create_dir_all(&target).expect("folder");
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    for (lang, word) in [(Lang::De, "de"), (Lang::En, "en")] {
        sizes_sheet(lang, &folder).save_png(target.join(format!("deck-groessen-{word}.png"))).expect("write");
    }
}

/// `VERSEKIT_DECK_BILDER=<folder> cargo test -p versekit-streamdeck plus_xl_sheet -- --ignored` writes
/// `bogen-plusxl-<de|en>.png`: every page of the profile of the + XL as the plugin draws it, two decks in a row.
#[test]
#[ignore = "writes a sheet into the folder of VERSEKIT_DECK_BILDER"]
fn plus_xl_sheet() {
    let Ok(target) = std::env::var("VERSEKIT_DECK_BILDER") else { return };
    let target = std::path::PathBuf::from(target);
    std::fs::create_dir_all(&target).expect("folder");
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let device = DEVICES.iter().find(|d| d.short == "plusxl").expect("+ XL");
    for (lang, word) in [(Lang::De, "DE"), (Lang::En, "EN")] {
        let bytes = std::fs::read(folder.join(format!("{}-{word}.streamDeckProfile", device.file))).expect("profile");
        let pages = pages_of(&bytes);
        let mut plugin = plugin_for(lang, &bytes);
        let side = 96;
        let (_, _, width, height, _) = measures(device, side);
        let (space, label) = (40, 44);
        let rows = (pages.len() as u32).div_ceil(2);
        let sheet_width = 2 * width + 3 * space;
        let sheet_height = rows * (height + label + space) + space + 60;
        let mut sheet = Pixmap::new(sheet_width, sheet_height).expect("sheet");
        sheet.fill(tiny_skia::Color::from_rgba8(0x0a, 0x0d, 0x13, 255));
        let title = if lang == Lang::En { "Stream Deck + XL, every page" } else { "Stream Deck + XL, alle Seiten" };
        paint::line_at(&mut sheet, title, 34.0, sheet_width as f32 / 2.0, 36.0, colour("#9ce430"));
        for (at, page) in pages.iter().enumerate() {
            let (column, row) = (at as u32 % 2, at as u32 / 2);
            let x = space + column * (width + space);
            let y = 60 + space + row * (height + label + space);
            paint::line_at(&mut sheet, &page.name, 24.0, (x + width / 2) as f32, (y - 18) as f32, colour("#f2f4f6"));
            draw_deck(&mut sheet, &mut plugin, &bytes, device, page, (x, y), side);
        }
        sheet.save_png(target.join(format!("bogen-plusxl-{}.png", word.to_lowercase()))).expect("write");
    }
}

/// Every device of the shipped profiles has a picture, and each of them has the pages shown. The further sizes of a
/// deck whose size the player sets are the pages of these devices and have none.
#[test]
fn every_device_of_the_profiles_has_its_deck_picture_with_the_pages_shown() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    for (kind, base) in streamdeck::profile_kinds().filter(|(kind, _)| *kind != 11) {
        let device = DEVICES.iter().find(|d| d.file == base).unwrap_or_else(|| panic!("no picture for {kind} {base}"));
        for word in ["DE", "EN"] {
            let bytes = std::fs::read(folder.join(format!("{base}-{word}.streamDeckProfile"))).expect("profile");
            let pages = pages_of(&bytes);
            let lang = if word == "EN" { Lang::En } else { Lang::De };
            for (names, file) in PAGES {
                let name = page_name(device, names, file, lang);
                let page = pages.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("{base}-{word}: {name}"));
                for ((c, r), _) in &page.keys {
                    assert!(
                        *c < device.columns && *r < device.rows,
                        "{base}-{word} {}: key {c},{r} outside the grid",
                        page.name
                    );
                }
                assert!(page.dials.iter().all(|(c, _)| *c < device.dials.max(1)), "{base}-{word} {}: dials", page.name);
            }
        }
    }
}

/// The four dials with tabs in the order of the dials, by the UUIDs of their actions.
const PANEL_DIALS: [Action; 4] = [Action::Pilot, Action::ContractCard, Action::Navigation, Action::Instruments];

fn panel_dials_at(page: &PageOf) -> bool {
    PANEL_DIALS.iter().enumerate().all(|(column, action)| {
        page.dials.iter().any(|(c, dial)| *c as usize == column && dial["UUID"] == action.uuid())
    })
}

#[test]
fn the_four_dials_with_tabs_stand_on_a_page_of_the_plus_xl_reached_from_info_and_on_every_page_of_the_plus() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    for word in ["DE", "EN"] {
        let en = word == "EN";
        // Plus XL: one page of its own, with the four dials in front and a way from Info and back.
        let bytes = std::fs::read(super::edition5::old_profile_path(
            &folder,
            &format!("VerseKit-StreamDeck-PlusXL-{word}.streamDeckProfile"),
        ))
        .expect("profile");
        let pages = pages_of(&bytes);
        let at = pages
            .iter()
            .position(|p| p.name == if en { "Dials" } else { "Regler" })
            .unwrap_or_else(|| panic!("{word}: no page of the dials"));
        assert!(panel_dials_at(&pages[at]), "{word}: the four dials in front");
        assert!(pages[at].dials.len() <= 6, "{word}: no more dials than the device has");
        let switches = |page: &PageOf| -> Vec<u64> {
            page.keys
                .iter()
                .filter(|(_, k)| k["UUID"] == Action::PageSwitch.uuid())
                .map(|(_, k)| k["Settings"]["seite_nr"].as_u64().unwrap_or(u64::MAX))
                .collect()
        };
        let is_info = |i: usize| pages[i].name.starts_with("Info");
        assert!(
            pages.iter().enumerate().any(|(i, p)| is_info(i) && switches(p).contains(&(at as u64))),
            "{word}: a key on Info leads to the page of the dials"
        );
        assert!(switches(&pages[at]).iter().any(|t| is_info(*t as usize)), "{word}: a way back to Info");
        // The other pages keep their own dials: the four are no replacement.
        assert!(
            pages.iter().enumerate().all(|(i, p)| i == at || !panel_dials_at(p)),
            "{word}: the four dials only on their page"
        );

        // Plus: the pages of the Neo, the four dials on every one, and a profile of its own.
        let plus = std::fs::read(super::edition5::old_profile_path(
            &folder,
            &format!("VerseKit-StreamDeck-Plus-{word}.streamDeckProfile"),
        ))
        .expect("profile");
        let neo = std::fs::read(super::edition5::old_profile_path(
            &folder,
            &format!("VerseKit-StreamDeck-Neo-{word}.streamDeckProfile"),
        ))
        .expect("profile");
        let (plus_pages, neo_pages) = (pages_of(&plus), pages_of(&neo));
        assert_eq!(plus_pages.len(), neo_pages.len(), "{word}: the pages of the Neo");
        for (p, n) in plus_pages.iter().zip(&neo_pages) {
            assert_eq!(p.name, n.name);
            assert!(panel_dials_at(p), "{word} {}: the four dials", p.name);
            assert_eq!(p.dials.len(), 4, "{word} {}: four dials and no more", p.name);
            assert_eq!(p.keys.len(), n.keys.len(), "{word} {}: the keys of the Neo", p.name);
            assert!(p.keys.iter().all(|((c, r), _)| *c < 4 && *r < 2), "{word} {}: the grid of the + is 4 x 2", p.name);
        }
        // Not the folders of the Neo: the Stream Deck program would take one profile for the other.
        let folders = |bytes: &[u8]| -> std::collections::BTreeSet<String> {
            versekit_core::zip::entries(bytes)
                .expect("zip")
                .iter()
                .filter_map(|e| e.name.split('/').nth(2).map(|s| s.to_uppercase()))
                .filter(|s| !s.is_empty())
                .collect()
        };
        assert!(folders(&plus).is_disjoint(&folders(&neo)), "{word}: no page of the Neo in the +");
        let roots = |bytes: &[u8]| -> String {
            versekit_core::zip::entries(bytes).expect("zip")[0].name.split('/').next().unwrap_or("").to_string()
        };
        assert_ne!(roots(&plus), roots(&neo), "{word}: another profile folder than the Neo");
        assert_eq!(
            crate::pack::profile_model(&plus).as_deref(),
            Some("20GBD9901"),
            "{word}: the model of the Stream Deck +"
        );
    }
}

/// The text and the dots of a drawing, without everything else.
fn writing_of(svg: &str) -> String {
    let mut plain = svg.to_string();
    while let Some(at) = plain.find("<g ") {
        let end = at + plain[at..].find("</g>").expect("closed") + 4;
        plain.replace_range(at..end, "");
    }
    let svg = plain.as_str();
    let mut out = String::from(r#"<svg viewBox="0 0 144 144">"#);
    for (open, close) in [("<text", "</text>"), ("<circle", "/>")] {
        for (at, _) in svg.match_indices(open) {
            let end = svg[at..].find(close).expect("closed") + close.len();
            out.push_str(&svg[at..at + end]);
        }
    }
    out + "</svg>"
}

/// Names a key writes the same in both languages: terms of the game, names and words common to both.
const SAME_IN_BOTH: &str = "3rd Person|ATC|ATC Cargo|Advanced HUD|Aim Mode|Alt Reload|Atmo|Boost|Brake Boost|Command|\
    Commlink|Cooler|Cooler +|Cooler −|CrimeStat|Cruise|Decoupled|Disintegrate|Docking|ESP|Eject|Emotes|Emotes 2|\
    Exec-Hangar|Exit Seat|FOIP|FOIP Cam|FPS|Flares|Flares +|Flight Ready|Fracture|Freelook|G-Safe|Gadget|Gimbal|\
    GitHub|Grav Comp|Guns|Gyro|Hail|Handle|Hangar|Headtracking|Hunger|IFCS|IFCS Core|Jetpack|Jettison|Jump|\
    Landing Assist|Laser|Laser +|Laser −|Lead/Lag|Limiter|Lock Rotation|Magnify|Modifier|No Assist|Noise|Op-Mode|\
    Overlay|Pilot|Ping|Pip Fade|Pips|Power|Power Thruster|Prox|Prox Assist|Proximity|Q-Drive|Quantum|Radar|Recenter|\
    Refuel|Remote Turret|Remote Turret +|Remote Turret −|Repool|Scan!|Scanner|Screenshot|Self-Destruct|Server|\
    Sidearm|Single Pip|Spacing|Stability|Staggered|Temp|Thruster|Thruster +|Thruster −|Transform|V/H +|V/H −|VR|\
    VR Recenter|VR Theater|VTOL|VerseKit|Version|Vitals|Wind Comp|mobiGlas";

/// On the English profiles with selection pages no key writes a German name.
#[test]
fn the_keys_of_the_english_profiles_write_english_names() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let allowed: std::collections::HashSet<&str> = SAME_IN_BOTH.split('|').map(str::trim).collect();
    let names = |base: &str, word: &str, english: bool| {
        let bytes = std::fs::read(folder.join(format!("{base}-{word}.streamDeckProfile"))).expect("profile");
        crate::draft::set_english(english);
        let mut all = std::collections::BTreeSet::new();
        for page in pages_of(&bytes) {
            for (_, action) in &page.keys {
                for field in ["name", "unter"] {
                    if let Some(name) = action["Settings"][field].as_str() {
                        all.insert(crate::draft::nm(name));
                    }
                }
            }
        }
        crate::draft::set_english(false);
        all
    };
    for end in ["XL", "Mobile", "Virtual8x4", "MK2", "Mini", "Virtual3x4"] {
        let base = &format!("VerseKit-StreamDeck-{end}");
        let (german, english) = (names(base, "DE", false), names(base, "EN", true));
        assert!(english.len() > 100, "{}", english.len());
        let left: Vec<&String> = german.intersection(&english).filter(|n| !allowed.contains(n.as_str())).collect();
        assert!(left.is_empty(), "{base}: {left:?}");
    }
}

/// Whether two lines of writing of a key touch: a pixel inked by both, with one pixel of room around each.
fn lines_touch(writing: &str) -> bool {
    let inks: Vec<Vec<bool>> = writing
        .match_indices("<text")
        .map(|(at, _)| {
            let end = at + writing[at..].find("</text>").expect("closed") + 7;
            let line = format!(r#"<svg viewBox="0 0 144 144">{}</svg>"#, &writing[at..end]);
            let picture = crate::draft::render(&line, 144, 144).expect("picture");
            let ink: Vec<bool> = picture.pixels().iter().map(|p| p.alpha() > 90).collect();
            (0..ink.len())
                .map(|n| {
                    let (x, y) = (n % 144, n / 144);
                    (y.saturating_sub(1)..=(y + 1).min(143))
                        .any(|b| (x.saturating_sub(1)..=(x + 1).min(143)).any(|a| ink[b * 144 + a]))
                })
                .collect()
        })
        .collect();
    inks.iter().enumerate().any(|(i, a)| inks[i + 1..].iter().any(|b| a.iter().zip(b).any(|(a, b)| *a && *b)))
}

#[test]
fn writing_on_writing_is_seen_as_touching() {
    let two = |y: u32| {
        format!(
            r##"<svg viewBox="0 0 144 144"><text x="72" y="80" font-size="40" fill="#fff" text-anchor="middle" font-family="LatoB">1.013</text><text x="72" y="{y}" font-size="19" fill="#fff" text-anchor="middle" font-family="LatoB">hPa</text></svg>"##
        )
    };
    assert!(lines_touch(&two(90)));
    assert!(!lines_touch(&two(112)));
}

/// Whether writing or dots reach past the frame of a key, where they are cut off.
fn cut_off(writing: &str) -> bool {
    // Drawn on a wider ground, so that ink past the key shows as well.
    let wide = writing.replacen(r#"viewBox="0 0 144 144""#, r#"viewBox="-72 0 288 144""#, 1);
    let picture = crate::draft::render(&wide, 288, 144).expect("picture");
    picture.pixels().iter().enumerate().any(|(n, pixel)| {
        let (x, y) = (n % 288, n / 288);
        pixel.alpha() > 40 && !((81..207).contains(&x) && (9..135).contains(&y))
    })
}

#[test]
fn writing_past_the_frame_is_seen_as_cut_off() {
    let text = |x: u32, word: &str| {
        format!(
            r##"<svg viewBox="0 0 144 144"><text x="{x}" y="80" font-size="23" fill="#fff" text-anchor="middle" font-family="LatoB">{word}</text></svg>"##
        )
    };
    assert!(!cut_off(&text(72, "Fahrwerk")));
    assert!(cut_off(&text(72, "Fahrwerk und Landestützen")));
    assert!(cut_off(&text(20, "Fahrwerk")));
}

/// On every key of every page of the profiles with selection pages, in both languages, no writing and no dot reaches
/// into the two corners where the brackets stand or past the frame of the key, none is shortened, and no writing is
/// smaller than [`crate::draft::SMALLEST`].
#[test]
fn writing_and_dots_stay_clear_of_the_brackets_and_stay_large() {
    use crate::paint::value_key as draw;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let ctx = crate::draft::Ctx::default();
    let mut bad = std::collections::BTreeSet::new();
    let mut seen = 0;
    let bases = [
        "XL",
        "Mobile",
        "Virtual8x4",
        "MK2",
        "Mini",
        "Mobile5x3",
        "Mobile3x4",
        "Mobile3x2",
        "Virtual5x3",
        "Virtual3x4",
        "Virtual3x2",
    ];
    for base in bases.map(|end| format!("VerseKit-StreamDeck-{end}")) {
        for (lang, word) in [(Lang::De, "DE"), (Lang::En, "EN")] {
            let bytes = std::fs::read(folder.join(format!("{base}-{word}.streamDeckProfile"))).expect("profile");
            let mut plugin = plugin_for(lang, &bytes);
            for page in pages_of(&bytes) {
                for (place, action) in &page.keys {
                    let context = "K";
                    plugin.on_event(
                        &json!({"event": "willAppear", "action": action["UUID"], "context": context, "device": "D",
                                "payload": {"settings": action["Settings"], "controller": "Keypad"}}),
                        &mut super::tests::FakeVerse::new(),
                    );
                    plugin.prepare_drawing(context);
                    let svg = plugin.face_of(context).map(|face| match face {
                        new_keys::KeyFace::Value(look) => draw::value_svg(&look, &ctx),
                        new_keys::KeyFace::Lamp(look) => draw::lamp_svg(&look, &ctx),
                        new_keys::KeyFace::Switch(look) => draw::switch_svg(&look, &ctx),
                        new_keys::KeyFace::Side(look) => draw::side_svg(&look, &ctx),
                        new_keys::KeyFace::Action(look) => draw::action_svg(&look, &ctx),
                        new_keys::KeyFace::Quantum(look) => draw::quantum_svg(&look, &ctx),
                    });
                    plugin.keys.remove(context);
                    let Some(svg) = svg else { continue };
                    seen += 1;
                    let writing = writing_of(&svg);
                    if lines_touch(&writing) {
                        bad.insert(format!("{word} {} {place:?}: lines touch {writing}", page.name));
                    }
                    if writing.contains('…') || cut_off(&writing) {
                        bad.insert(format!("{word} {} {place:?}: cut off {writing}", page.name));
                    }
                    for (at, _) in writing.match_indices(r#"font-size=""#) {
                        let size: f64 = writing[at + 11..].split('"').next().expect("size").parse().expect("number");
                        if size < crate::draft::SMALLEST - 0.05 {
                            bad.insert(format!("{word} {} {place:?}: size {size:.1} {writing}", page.name));
                        }
                    }
                    if !svg.contains("M8 30V20") {
                        continue;
                    }
                    let picture = crate::draft::render(&writing, 144, 144).expect("picture");
                    let inked = picture.pixels().iter().enumerate().any(|(n, pixel)| {
                        let (x, y) = (n % 144, n / 144);
                        pixel.alpha() > 40 && ((x >= 111 && y >= 111) || (x < 19 && y < 23))
                    });
                    if inked {
                        bad.insert(format!("{word} {} {place:?}: in a corner {writing}", page.name));
                    }
                }
            }
        }
    }
    assert!(seen > 2000, "{seen}");
    assert!(bad.is_empty(), "{} keys: {:#?}", bad.len(), bad.iter().take(25).collect::<Vec<_>>());
}
