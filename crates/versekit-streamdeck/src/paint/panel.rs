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

//! The field of a dial with tabs ([`versekit_core::streamdeck_panel`]) as a picture of the touch strip: the tabs in a
//! row on top, the chosen one in the green of VerseKit with a line under it, and the body below. Drawn in the house
//! style (card, frame, writing of VerseKit); the corner brackets stay clear of the writing.

use versekit_core::streamdeck_panel::{Big, Body, Panel};

use super::*;

/// Where the writing may stand: the left and right edge. The bracket in the lower right corner reaches in from 181.
const LEFT: f32 = 22.0;
const RIGHT: f32 = 176.0;
/// The middle of the row of tabs, and the height of the line under the chosen tab.
const TAB_Y: f32 = 17.0;
const UNDERLINE_Y: f32 = 27.0;
/// The first and the last of the rows of a list, and the height of a cell of a grid.
const ROW_Y: [f32; 3] = [45.0, 64.0, 83.0];

/// A line of writing that stands in `width` at the largest size from `start` down to 13, cut with „…“ last.
fn small_line(text: &str, width: f32, start: f32) -> (String, f32) {
    match fitting(text, width, start, 13.0) {
        Some(size) => (text.to_string(), size),
        None => (shortened(text, 13.0, width), 13.0),
    }
}

/// `text` written with its right end at `right`.
fn right_line(pixmap: &mut Pixmap, text: &str, size: f32, right: f32, middle: f32, colour: Color) {
    line_at(pixmap, text, size, right - line_width(text, size) / 2.0, middle, colour);
}

/// `text` written with its left end at `left`.
fn left_line(pixmap: &mut Pixmap, text: &str, size: f32, left: f32, middle: f32, colour: Color) {
    line_at(pixmap, text, size, left + line_width(text, size) / 2.0, middle, colour);
}

/// The field of a dial with tabs as PNG, in the colours the player chose.
pub fn panel_png_in(panel: &Panel, colours: &KeyColours) -> Vec<u8> {
    let s = style();
    let Some(mut pixmap) = Pixmap::new(DIAL_WIDTH, DIAL_HEIGHT) else { return Vec::new() };
    pixmap.fill(tiny_skia::Color::from_rgba8(s.ground.r, s.ground.g, s.ground.b, 255));
    let (card_left, card_top, card_width, card_height) = INFO_CARD;
    if let Some(shape) = rounded(card_left, card_top, card_width, card_height, 12.0) {
        pixmap.fill_path(&shape, &paint(s.card), FillRule::Winding, Transform::identity(), None);
    }
    let k = readable_by(colours.resolve("gruen"), s.card, TEXT_CONTRAST);
    tabs(&mut pixmap, panel, k);
    stroke_line(&mut pixmap, (LEFT - 4.0, 30.0), (RIGHT + 4.0, 30.0), 1.0, mixed(k, s.card, 0.35));
    match &panel.body {
        Body::Big(big) => draw_big(&mut pixmap, big, k),
        Body::Shield { level, caption, word } => draw_shield(&mut pixmap, *level, caption, word.as_deref(), k),
        Body::Card { caption, text, line } => draw_card(&mut pixmap, caption, text, line.as_deref(), k),
        Body::Rows(rows) => draw_rows(&mut pixmap, rows),
        Body::Grid(cells) => draw_grid(&mut pixmap, cells),
        Body::Quiet(text) => draw_quiet(&mut pixmap, text),
    }
    dial_brackets(&mut pixmap, k);
    pixmap.encode_png().unwrap_or_default()
}

/// The tabs side by side over the whole width, each in the column a tap on it picks; the chosen one in colour with a
/// line under it.
fn tabs(pixmap: &mut Pixmap, panel: &Panel, k: Color) {
    let s = style();
    let count = panel.tabs.len().max(1) as f32;
    let column = DIAL_WIDTH as f32 / count;
    let size = if count > 4.0 { 12.5 } else { 14.0 };
    for (at, label) in panel.tabs.iter().enumerate() {
        let middle = column * (at as f32 + 0.5);
        let chosen = at == panel.active;
        let colour = if chosen { k } else { s.colour("gedaempft") };
        line_at(pixmap, label, size, middle, TAB_Y, colour);
        if chosen {
            let half = (line_width(label, size) / 2.0 + 3.0).min(column / 2.0 - 2.0);
            stroke_line(pixmap, (middle - half, UNDERLINE_Y), (middle + half, UNDERLINE_Y), 2.0, k);
        }
    }
}

fn draw_big(pixmap: &mut Pixmap, big: &Big, k: Color) {
    let s = style();
    let (muted, white) = (s.colour("gedaempft"), s.colour("weiss"));
    let (caption, caption_size) = small_line(&big.caption, 150.0, 14.0);
    line_at(pixmap, &caption, caption_size, 100.0, 40.0, muted);
    let (value, value_size) = fitted_line(&big.value, 150.0, 30.0);
    line_at(pixmap, &value, value_size, 100.0, 61.0, white);
    let has_bar = big.bar.is_some();
    if let Some(share) = big.bar {
        let percent = (share.clamp(0.0, 1.0) * 100.0).round() as u8;
        draw_bar(pixmap, &crate::render::Bar::Fill { percent, colour: None }, (LEFT + 6.0, RIGHT - 6.0, 77.0), 5.0, k);
    }
    let low = if has_bar { 90.0 } else { 86.0 };
    if !big.picks.is_empty() {
        let places = big.picks.len() as f32;
        let span = RIGHT - LEFT;
        for (at, pick) in big.picks.iter().enumerate() {
            let middle = LEFT + span * (at as f32 + 0.5) / places;
            let colour = if at == big.picked { k } else { muted };
            line_at(pixmap, pick, 14.0, middle, low, colour);
        }
    } else if let Some(line) = &big.line {
        let (line, size) = small_line(line, 150.0, 16.0);
        line_at(pixmap, &line, size, 100.0, low - if has_bar { 0.0 } else { 2.0 }, k);
    }
}

fn draw_shield(pixmap: &mut Pixmap, level: u8, caption: &str, word: Option<&str>, k: Color) {
    let s = style();
    let wanted = word.is_some();
    let shield_colour = if wanted { s.colour("warnung") } else { k };
    symbol_at(pixmap, versekit_core::cig_icons::crimestat(i64::from(level)), shield_colour, 52.0, 56.0, 62.0);
    let (caption, caption_size) = small_line(caption, 90.0, 14.0);
    line_at(pixmap, &caption, caption_size, 128.0, 46.0, s.colour("gedaempft"));
    match word {
        Some(word) => {
            let (word, size) = fitted_line(word, 90.0, 24.0);
            line_at(pixmap, &word, size, 128.0, 68.0, s.colour("warnung"));
        }
        None => line_at(pixmap, &level.to_string(), 30.0, 128.0, 68.0, s.colour("weiss")),
    }
}

fn draw_card(pixmap: &mut Pixmap, caption: &str, text: &str, line: Option<&str>, k: Color) {
    let s = style();
    let (caption, caption_size) = small_line(caption, 150.0, 14.0);
    line_at(pixmap, &caption, caption_size, 100.0, 40.0, s.colour("gedaempft"));
    let lines = two_lines(text, 17.0, 150.0);
    let tops: &[f32] = match (lines.len(), line.is_some()) {
        (1, false) => &[62.0],
        (1, true) => &[58.0],
        _ => &[56.0, 73.0],
    };
    for (text, middle) in lines.iter().zip(tops) {
        line_at(pixmap, text, 17.0, 100.0, *middle, s.colour("weiss"));
    }
    if let Some(line) = line {
        let (line, size) = small_line(line, 150.0, 15.0);
        line_at(pixmap, &line, size, 100.0, 90.0, k);
    }
}

fn draw_rows(pixmap: &mut Pixmap, rows: &[(String, String)]) {
    let s = style();
    let (muted, white) = (s.colour("gedaempft"), s.colour("weiss"));
    for ((name, value), middle) in rows.iter().zip(ROW_Y) {
        let (name, name_size) = small_line(name, 80.0, 15.0);
        left_line(pixmap, &name, name_size, LEFT, middle, muted);
        let room = RIGHT - LEFT - line_width(&name, name_size) - 8.0;
        let (value, value_size) = small_line(value, room.max(30.0), 16.0);
        right_line(pixmap, &value, value_size, RIGHT, middle, white);
    }
}

fn draw_grid(pixmap: &mut Pixmap, cells: &[(String, String)]) {
    let s = style();
    let (muted, white) = (s.colour("gedaempft"), s.colour("weiss"));
    let columns = [(LEFT, 98.0), (106.0, RIGHT)];
    for (at, (name, value)) in cells.iter().enumerate().take(6) {
        let (left, right) = columns[at % 2];
        let middle = ROW_Y[at / 2];
        left_line(pixmap, name, 12.5, left, middle, muted);
        let room = right - left - line_width(name, 12.5) - 5.0;
        let room = room.max(24.0);
        let (value, size) = match fitting(value, room, 14.5, 11.0) {
            Some(size) => (value.clone(), size),
            None => (shortened(value, 11.0, room), 11.0),
        };
        right_line(pixmap, &value, size, right, middle, white);
    }
}

fn draw_quiet(pixmap: &mut Pixmap, text: &str) {
    let muted = style().colour("gedaempft");
    let lines = two_lines(text, 17.0, 150.0);
    let tops: &[f32] = if lines.len() == 1 { &[64.0] } else { &[55.0, 74.0] };
    for (line, middle) in lines.iter().zip(tops) {
        line_at(pixmap, line, 17.0, 100.0, *middle, muted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use versekit_core::streamdeck_panel::Big;

    fn panel(tabs: &[&str], active: usize, body: Body) -> Panel {
        Panel { tabs: tabs.iter().map(|t| (*t).to_string()).collect(), active, body }
    }

    /// The part of a picture where something other than the card stands: left, top, right, bottom, in pixels.
    fn inked(png: &[u8], x: std::ops::Range<u32>, y: std::ops::Range<u32>) -> Option<(u32, u32, u32, u32)> {
        let image = image::load_from_memory(png).expect("png").to_rgba8();
        let card = style().card;
        let mut found: Option<(u32, u32, u32, u32)> = None;
        for py in y {
            for px in x.clone() {
                let p = image.get_pixel(px, py);
                if (p[0], p[1], p[2]) != (card.r, card.g, card.b) {
                    found = Some(match found {
                        None => (px, py, px, py),
                        Some((l, t, r, b)) => (l.min(px), t.min(py), r.max(px), b.max(py)),
                    });
                }
            }
        }
        found
    }

    #[test]
    fn a_field_is_a_picture_of_the_size_of_the_strip_and_its_chosen_tab_is_in_colour() {
        let body = Body::Big(Big {
            caption: "ORT".into(),
            value: "Lorville".into(),
            line: Some("Stanton".into()),
            ..Big::default()
        });
        let png = panel_png_in(&panel(&["LOC", "QT"], 0, body.clone()), &KeyColours::default());
        let image = image::load_from_memory(&png).expect("png").to_rgba8();
        assert_eq!((image.width(), image.height()), (DIAL_WIDTH, DIAL_HEIGHT));
        let other = panel_png_in(&panel(&["LOC", "QT"], 1, body), &KeyColours::default());
        assert_ne!(png, other, "the chosen tab changes the picture");
        // The line under the chosen tab: under the left half for tab 0, the right half for tab 1.
        let left = inked(&png, 8..92, 26..28).is_some();
        let right = inked(&png, 108..192, 26..28).is_some();
        assert!(left && !right, "tab 0 chosen: left {left}, right {right}");
        let right_of_other = inked(&other, 108..192, 26..28).is_some();
        assert!(right_of_other && inked(&other, 8..92, 26..28).is_none(), "tab 1 chosen");
    }

    #[test]
    fn the_writing_keeps_clear_of_the_corner_brackets_in_every_body() {
        let long = "Ein sehr langer Name eines Ortes im Sternsystem von Stanton".to_string();
        let rows = vec![
            ("Hoheitsgebiet".to_string(), long.clone()),
            ("Schutzzone".into(), "Ja".into()),
            ("Sitz".into(), long.clone()),
        ];
        let grid: Vec<(String, String)> = ["SPD", "HDG", "ALT", "VS", "ATM", "G"]
            .iter()
            .map(|n| ((*n).to_string(), "2.400.000 m".to_string()))
            .collect();
        let bodies = [
            Body::Big(Big {
                caption: long.clone(),
                value: long.clone(),
                line: Some(long.clone()),
                bar: Some(0.5),
                picks: vec![],
                picked: 0,
            }),
            Body::Big(Big {
                caption: "Lorville".into(),
                value: "1:20 min".into(),
                line: None,
                bar: Some(0.6),
                picks: vec!["ETA".into(), "DST".into(), "SPD".into()],
                picked: 1,
            }),
            Body::Shield { level: 3, caption: "CrimeStat".into(), word: Some("GESUCHT".into()) },
            Body::Card { caption: long.clone(), text: long.clone(), line: Some(long) },
            Body::Rows(rows),
            Body::Grid(grid),
            Body::Quiet("Kein Auftrag verfolgt".into()),
        ];
        let colours = KeyColours::default();
        for body in bodies {
            let png = panel_png_in(&panel(&["PILOT", "GESETZ", "SITZ"], 1, body.clone()), &colours);
            // Below the line of the tabs, above the rounded lower corners: left edge 18 and right edge 182 clear.
            let (l, _, r, _) = inked(&png, 8..192, 33..80).expect("something is written");
            assert!(l >= 18 && r <= 182, "{body:?}: {l}..{r}");
            // Lower down, between the corners and the bracket: the writing stays within the width of its lines.
            if let Some((l, _, r, _)) = inked(&png, 14..180, 80..95) {
                assert!(l >= 18 && r <= 178, "{body:?}: low {l}..{r}");
            }
        }
    }
}
