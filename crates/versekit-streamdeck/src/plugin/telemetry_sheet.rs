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

//! Sheets to look at every way the plugin shows a value of the game telemetry: the key "Telemetriewert", the dial
//! "Telemetriewert" and a game action dial with its value, for every value of the catalogue with example readings
//! (levels of the supplies, ends and middle of the scales, on and off, no telemetry), in two colour schemes. The
//! pictures come from the same code that draws them on a device; under each one stands the name of the value and
//! what it shows.
//!
//! `VERSEKIT_TELEMETRIE_BOGEN=<folder> cargo test -p versekit-streamdeck telemetry_sheets -- --ignored` writes
//! `tasten-<px>px-<scheme>.png` (keys at 72, 96 and 120 pixels) and `regler-<scheme>.png` (dial fields of 200 × 100)
//! into the folder.

use super::*;
use crate::paint::{self, KeyColours, Scheme};
use resvg::tiny_skia::{self, Pixmap};
use versekit_core::telemetry::catalog::{CATALOG, EVENT_NAMES, Entry, Group, Reading, Source, Unit};
use versekit_core::telemetry::look;
use versekit_core::telemetry::warnings::Limits;
use versekit_core::theme::Color;

/// One example of a value: what stands under its picture, and the reading (`None`: no telemetry).
struct Example {
    caption: String,
    reading: Option<Reading>,
}

/// A text the game sends for a value of text.
fn text_of(key: &str) -> &'static str {
    match key {
        "sitz" => "Pilot",
        "schiff_klasse" => "AEGS_Gladius",
        "schiff_kennung" => "Gladius",
        "hersteller" => "Aegis Dynamics",
        "waffen_preset" => "Alle Waffen",
        _ => "Text",
    }
}

/// The reading of a value as the game sends it on a usual flight.
pub(super) fn usual(entry: &Entry) -> Reading {
    let whole = matches!(
        entry.source,
        Source::Int(_)
            | Source::Level(_)
            | Source::Count(_)
            | Source::CountWhere(..)
            | Source::Countermeasure(_)
            | Source::FloatCount(_)
            | Source::EventCount(_)
    );
    match entry.source {
        Source::Flag(_) => Reading::Flag(true),
        Source::Text(_) => Reading::Text(text_of(entry.key).to_string()),
        Source::Choice(_, names) => Reading::Choice(names.iter().copied().find(|n| !n.is_empty()).unwrap_or("")),
        Source::Availability(_) => Reading::Choice("tm_c_an"),
        Source::LastEvent => Reading::Choice(EVENT_NAMES[2]),
        _ if whole => Reading::Whole(match entry.unit {
            Unit::Auec => 1_234_567,
            Unit::Pieces => 4,
            _ => 2,
        }),
        _ => Reading::Number(match (entry.key, entry.unit) {
            ("g_kraft" | "g_hoechst", _) => 3.4,
            (_, Unit::Share) => 0.78,
            (_, Unit::Bpm) => 72.0,
            (_, Unit::G | Unit::Atm) => 1.0,
            (_, Unit::Celsius) => 21.5,
            (_, Unit::MetresPerSecond) => 216.0,
            (_, Unit::Metres) => 1234.0,
            (_, Unit::Degrees) => 274.0,
            (_, Unit::KgPerCubicMetre) => 1.2,
            _ => 0.42,
        }),
    }
}

/// The readings worth a picture each: the levels of a supply, the ends and the middle of a scale, both sides of a
/// switch, the first and the last state of a choice, a small and a large balance; one reading for the rest.
fn readings(entry: &Entry, limits: &Limits) -> Vec<Reading> {
    if let Some(below) = look::threshold_of(entry.key, limits) {
        let below = below as f64 / 100.0;
        return [0.9, below * 1.5, below * 0.75, below * 0.25].into_iter().map(Reading::Number).collect();
    }
    let numbers = |values: &[f64]| values.iter().copied().map(Reading::Number).collect();
    match entry.key {
        "aussentemperatur" => return numbers(&[-70.0, 21.0, 80.0]),
        "koerpertemperatur" => return numbers(&[34.0, 37.0, 40.5]),
        "druck" => return numbers(&[0.0, 1.0, 1.8]),
        "schwerkraft" => return numbers(&[0.0, 1.0, 1.7]),
        "strahlung" => return numbers(&[0.0, 6.0, 12.0]),
        _ => {}
    }
    match (entry.source, usual(entry)) {
        (_, Reading::Flag(_)) => vec![Reading::Flag(true), Reading::Flag(false)],
        (Source::Availability(_), _) => {
            ["tm_c_an", "tm_c_aus", "tm_c_nicht_da"].into_iter().map(Reading::Choice).collect()
        }
        (Source::Choice(_, names), first) => {
            let last = names.iter().copied().rfind(|n| !n.is_empty()).unwrap_or("");
            if Reading::Choice(last) == first { vec![first] } else { vec![first, Reading::Choice(last)] }
        }
        (_, Reading::Whole(v)) if entry.unit == Unit::Auec => vec![Reading::Whole(8_450), Reading::Whole(v)],
        (_, reading) => vec![reading],
    }
}

/// The examples of a value: each reading with what it shows (and the level where it has one), then no telemetry.
fn examples(entry: &Entry, limits: &Limits) -> Vec<Example> {
    let mut out: Vec<Example> = readings(entry, limits)
        .into_iter()
        .map(|reading| {
            let shown = catalog::short_in(Lang::De, entry, &reading);
            let level = look::gauge(entry, &reading, limits).map(|g| g.tone()).filter(|t| *t != look::Tone::Accent);
            let caption = match level {
                Some(tone) => format!("{shown} · {}", tone.saved()),
                None => shown,
            };
            Example { caption, reading: Some(reading) }
        })
        .collect();
    out.push(Example { caption: "ohne Daten".into(), reading: None });
    out
}

/// A state of VerseKit in German that carries this one value of the telemetry, or no telemetry.
fn state_with(entry: &Entry, reading: Option<&Reading>, limits: &Limits) -> State {
    let telemetry = match reading {
        Some(reading) => json!({entry.key: streamdeck::telemetry_field(entry, reading, Lang::De, limits)}),
        None => Value::Null,
    };
    let state = json!({"version": streamdeck::PROTOCOL, "rev": 1, "sprache": "de", streamdeck::FIELD_TELEMETRY: telemetry});
    State::parse(&state.to_string()).expect("state")
}

fn key(action: Action, controller: Controller, settings: Value) -> Key {
    Key { action, settings, device: "D1".into(), controller, page: None }
}

/// The game action dials that show a value of the telemetry by themselves: the action they turn and the value.
const GAME_DIALS: [(&str, &str, &str); 5] = [
    ("v_ifcs_speed_limiter_increment", "tempo", "Tempolimit"),
    ("v_engineering_assignment_shields_increase", "schilde", "Schilde"),
    ("v_engineering_assignment_engine_increase", "strom_triebwerke", "Triebwerke"),
    ("v_engineering_assignment_weapons_increase", "strom_waffen", "Waffen"),
    ("v_cooler_throttle_down", "strom_kuehler", "Kühler"),
];

/// The plugin with a state of VerseKit, the colours of `scheme` and the game actions of [`GAME_DIALS`] bound.
fn plugin_in(scheme: &Scheme) -> Plugin {
    let mut plugin = Plugin::new("BOGEN", Vec::new());
    plugin.missing = None;
    plugin.scheme = scheme.clone();
    for (action, _, name) in GAME_DIALS {
        let binding = Binding {
            kind: "tastatur".into(),
            key: "F1".into(),
            unsafe_key: false,
            name: name.into(),
            group: "Energie".into(),
            map: "spaceship_power".into(),
        };
        plugin.bindings.insert(action.into(), binding);
    }
    plugin
}

/// The picture of a key "Telemetriewert" showing `entry`.
fn key_picture(plugin: &Plugin, entry: &Entry) -> Vec<u8> {
    let key = key(Action::Telemetry, Controller::Keypad, json!({streamdeck::SETTING_VALUE: entry.key}));
    let look = plugin.look(&key);
    let gauge = plugin.telemetry_key_bar(&key);
    paint::png_gauged(&look, Action::Telemetry, &KeyColours::of(&plugin.scheme, &key.settings), false, gauge.as_ref())
}

/// The field of a dial "Telemetriewert" standing at `entry` in the list it turns through on a flight.
fn dial_picture(plugin: &Plugin, entry: &Entry) -> Vec<u8> {
    let mut list = vec![entry.key];
    list.extend(streamdeck::SUGGESTED_DIAL.iter().copied().filter(|k| *k != entry.key));
    let key = key(Action::Telemetry, Controller::Encoder, json!({streamdeck::SETTING_VALUES: list, streamdeck::SETTING_AT: 0}));
    paint::info_png_in(&plugin.telemetry_dial_look(&key), &KeyColours::of(&plugin.scheme, &key.settings))
}

/// The field of a game action dial that turns `action` and shows its value.
fn game_dial_picture(plugin: &mut Plugin, action: &str, name: &str) -> Vec<u8> {
    let settings = json!({"aktion_links": action, "aktion_rechts": action, "name": name});
    let key = key(Action::GameAction, Controller::Encoder, settings);
    plugin.keys.insert("G".into(), key.clone());
    let look = plugin.look_of("G").expect("look");
    let picture = paint::dial_png_in(&plugin.dial_look("G", &look), &KeyColours::of(&plugin.scheme, &key.settings));
    plugin.keys.remove("G");
    picture
}

/// One picture of a sheet: the picture and the two lines under it.
struct Cell {
    picture: Vec<u8>,
    name: String,
    caption: String,
}

/// A part of a sheet under its heading.
struct Part {
    heading: String,
    cells: Vec<Cell>,
}

const GROUND: (u8, u8, u8) = (40, 40, 40);
const CAPTION: f32 = 12.0;
const HEADING: f32 = 18.0;

/// One line in `size` or smaller (down to 8), cut with „…“ where it is still too wide for `width`.
fn fitted(text: &str, size: f32, width: f32) -> (String, f32) {
    let mut size = size;
    while size > 8.0 && paint::line_width(text, size) > width {
        size -= 0.5;
    }
    let mut cut = text.to_string();
    while paint::line_width(&cut, size) > width && cut.chars().count() > 1 {
        cut.pop();
        cut = format!("{}…", cut.trim_end_matches('…'));
    }
    (cut, size)
}

/// The picture `png` scaled to `width` × `height` and put at `x`, `y` of the sheet.
fn place(sheet: &mut Pixmap, png: &[u8], x: u32, y: u32, width: u32, height: u32) {
    let picture = image::load_from_memory(png).expect("png").to_rgba8();
    let picture = if picture.dimensions() == (width, height) {
        picture
    } else {
        image::imageops::resize(&picture, width, height, image::imageops::FilterType::Lanczos3)
    };
    let full = sheet.width();
    for (px, py, p) in picture.enumerate_pixels() {
        let (sx, sy) = (x + px, y + py);
        if sx < full && sy < sheet.height()
            && let Some(c) = tiny_skia::PremultipliedColorU8::from_rgba(p[0], p[1], p[2], 255)
        {
            sheet.pixels_mut()[(sy * full + sx) as usize] = c;
        }
    }
}

/// A sheet of `parts` with pictures of `width` × `height`, as many beside each other as fit into about 1600 pixels.
fn sheet(title: &str, parts: &[Part], width: u32, height: u32) -> Pixmap {
    let cell_width = width.max(112) + 12;
    let cell_height = height + 40;
    let columns = (1600 / cell_width).max(1);
    let head = 34u32;
    let rows: u32 = parts.iter().map(|p| (p.cells.len() as u32).div_ceil(columns)).sum();
    let total_height = head + parts.len() as u32 * head + rows * cell_height + 8;
    let total_width = columns * cell_width + 8;
    let mut sheet = Pixmap::new(total_width, total_height).expect("sheet");
    sheet.fill(tiny_skia::Color::from_rgba8(GROUND.0, GROUND.1, GROUND.2, 255));
    let light = Color::parse("#e8e8e8").expect("colour");
    let soft = Color::parse("#a8b0b8").expect("colour");
    let green = Color::parse("#9ce430").expect("colour");
    paint::line_at(&mut sheet, title, 20.0, 8.0 + paint::line_width(title, 20.0) / 2.0, 18.0, light);
    let mut top = head;
    for part in parts {
        paint::line_at(&mut sheet, &part.heading, HEADING, 8.0 + paint::line_width(&part.heading, HEADING) / 2.0, top as f32 + 17.0, green);
        top += head;
        for (n, cell) in part.cells.iter().enumerate() {
            let (column, row) = (n as u32 % columns, n as u32 / columns);
            let left = 4 + column * cell_width;
            let y = top + row * cell_height;
            place(&mut sheet, &cell.picture, left + (cell_width - width) / 2, y, width, height);
            let centre = left as f32 + cell_width as f32 / 2.0;
            let room = cell_width as f32 - 6.0;
            let (name, size) = fitted(&cell.name, CAPTION, room);
            paint::line_at(&mut sheet, &name, size, centre, (y + height) as f32 + 11.0, light);
            let (caption, size) = fitted(&cell.caption, CAPTION, room);
            paint::line_at(&mut sheet, &caption, size, centre, (y + height) as f32 + 27.0, soft);
        }
        top += (part.cells.len() as u32).div_ceil(columns) * cell_height;
    }
    sheet
}

/// The parts of a sheet, a group of the catalogue each: for every value and example the picture `draw` gives.
fn parts_of(scheme: &Scheme, limits: &Limits, draw: impl Fn(&Plugin, &Entry) -> Vec<u8>) -> Vec<Part> {
    let mut plugin = plugin_in(scheme);
    Group::ALL
        .iter()
        .map(|group| {
            let mut cells = Vec::new();
            for entry in CATALOG.iter().filter(|e| e.group == *group) {
                for example in examples(entry, limits) {
                    plugin.state = Some(state_with(entry, example.reading.as_ref(), limits));
                    cells.push(Cell { picture: draw(&plugin, entry), name: entry.name_in(Lang::De), caption: example.caption });
                }
            }
            Part { heading: language::t_in(Lang::De, group.text_key()), cells }
        })
        .collect()
}

/// The game action dials of [`GAME_DIALS`] with the examples of their value.
fn game_dial_part(scheme: &Scheme, limits: &Limits) -> Part {
    let mut plugin = plugin_in(scheme);
    let mut cells = Vec::new();
    for (action, value, name) in GAME_DIALS {
        let entry = catalog::entry(value).expect("value of the catalogue");
        for example in examples(entry, limits) {
            plugin.state = Some(state_with(entry, example.reading.as_ref(), limits));
            cells.push(Cell {
                picture: game_dial_picture(&mut plugin, action, name),
                name: format!("{name} → {}", entry.name_in(Lang::De)),
                caption: example.caption,
            });
        }
    }
    Part { heading: "Spielaktions-Regler mit ihrem Wert".into(), cells }
}

/// The two colour schemes of the sheets: the colours of the profiles, and one light colour for all keys.
fn schemes() -> [(&'static str, &'static str, Scheme); 2] {
    [
        ("bunt", "Farben: bunt (wie die Profile)", Scheme::Categories),
        ("weiss", "Farben: eine Farbe, Weiß", Scheme::One(Color::parse("#ffffff").expect("colour"))),
    ]
}

#[test]
#[ignore = "writes sheets to look at"]
fn telemetry_sheets() {
    let Ok(folder) = std::env::var("VERSEKIT_TELEMETRIE_BOGEN") else { return };
    let folder = std::path::PathBuf::from(folder);
    std::fs::create_dir_all(&folder).expect("folder");
    let limits = Limits::default();
    for (file, words, scheme) in schemes() {
        let keys = parts_of(&scheme, &limits, key_picture);
        for side in [72u32, 96, 120] {
            let title = format!("Telemetrie · Taste „Telemetriewert“ · {side} px · {words}");
            sheet(&title, &keys, side, side).save_png(folder.join(format!("tasten-{side}px-{file}.png"))).expect("write");
        }
        let mut dials = parts_of(&scheme, &limits, dial_picture);
        dials.push(game_dial_part(&scheme, &limits));
        let title = format!("Telemetrie · Regler-Anzeige (Stream Deck + und + XL, 200 × 100) · {words}");
        let (w, h) = (paint::DIAL_WIDTH, paint::DIAL_HEIGHT);
        sheet(&title, &dials, w, h).save_png(folder.join(format!("regler-{file}.png"))).expect("write");
    }
}

/// The sheets show every value of the catalogue, each with no telemetry, and the levels of a supply.
#[test]
fn the_sheets_hold_every_value_with_and_without_telemetry() {
    let limits = Limits::default();
    for entry in CATALOG {
        let all = examples(entry, &limits);
        assert!(all.len() >= 2, "{}", entry.key);
        assert_eq!(all.iter().filter(|e| e.reading.is_none()).count(), 1, "{}", entry.key);
    }
    let health: Vec<String> = examples(catalog::entry("gesundheit").expect("entry"), &limits).into_iter().map(|e| e.caption).collect();
    for level in ["gelb", "orange", "rot"] {
        assert!(health.iter().any(|c| c.ends_with(level)), "{level}: {health:?}");
    }
}
