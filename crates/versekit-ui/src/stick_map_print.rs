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

//! The stick map as one large picture to print: the grips side by side on white, each with its boxes and lines, in
//! the writing of the program. It is drawn on the processor (no window, no graphics card) from what the page shows,
//! and it takes only what the page hands over: the texts of the rows and a title, never the name of a device, of
//! the player or a path.

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use image::{Rgba, RgbaImage};

/// The width of the picture in pixels at most (a sheet of A4 across at 300 dots to the inch).
pub const WIDE: u32 = 3508;
/// The most pixels to a point of the page.
const MOST_SCALE: f32 = 3.5;
/// The space around the maps and between them, in points of the page.
const MARGIN: f32 = 28.0;
/// The height of the heading, in points of the page.
const HEAD: f32 = 46.0;

const REGULAR: &[u8] = include_bytes!("../fonts/Lato-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../fonts/Lato-Bold.ttf");

/// One row of a box.
#[derive(Clone, Debug, Default)]
pub struct PrintRow {
    /// The number of the control (`8`, `rX`).
    pub label: String,
    /// The motion in words (empty for a plain press).
    pub motion: String,
    /// What lies on the control (empty: free).
    pub action: String,
    /// The colour of the part of the game (none: free).
    pub tint: Option<[u8; 3]>,
    /// The binding is lost after a patch.
    pub lost: bool,
}

/// A box with its line.
#[derive(Clone, Debug)]
pub struct PrintBox {
    /// Left, top, right, bottom, in points of the page.
    pub rect: (f32, f32, f32, f32),
    pub anchor: (f32, f32),
    pub end: (f32, f32),
    pub rows: Vec<PrintRow>,
    /// The numbers stand right of the name (the boxes of a left-hand grip).
    pub left_hand: bool,
    /// The box stands without a line to the grip (the further inputs).
    pub plain: bool,
    /// The number of each button of a block, with its place on the picture, in points of the page.
    pub marks: Vec<((f32, f32), String)>,
}

/// The map of one grip.
pub struct PrintSheet {
    pub title: String,
    pub picture: RgbaImage,
    /// Left, top, right, bottom of the picture, in points of the page.
    pub picture_rect: (f32, f32, f32, f32),
    /// Further pictures (the base of the SOL-R 2, the finger side of a throttle) and where each lies, in points of the
    /// page.
    pub more: Vec<(RgbaImage, (f32, f32, f32, f32))>,
    /// Left, top, right, bottom of everything the map draws, in points of the page.
    pub extent: (f32, f32, f32, f32),
    pub boxes: Vec<PrintBox>,
}

/// The ink of the print.
const INK: [u8; 3] = [24, 30, 40];
const GREY: [u8; 3] = [120, 128, 140];
const FRAME: [u8; 3] = [170, 176, 186];
const ORANGE: [u8; 3] = [214, 112, 12];

struct Canvas {
    image: RgbaImage,
}

fn blend(under: u8, over: u8, cover: f32) -> u8 {
    (f32::from(under) * (1.0 - cover) + f32::from(over) * cover).round().clamp(0.0, 255.0) as u8
}

impl Canvas {
    fn put(&mut self, x: i32, y: i32, color: [u8; 3], cover: f32) {
        if x < 0 || y < 0 || x as u32 >= self.image.width() || y as u32 >= self.image.height() || cover <= 0.0 {
            return;
        }
        let pixel = self.image.get_pixel_mut(x as u32, y as u32);
        let cover = cover.clamp(0.0, 1.0);
        for (channel, value) in color.iter().enumerate() {
            pixel.0[channel] = blend(pixel.0[channel], *value, cover);
        }
        pixel.0[3] = 255;
    }

    fn fill(&mut self, rect: (f32, f32, f32, f32), color: [u8; 3], cover: f32) {
        let (l, t, r, b) = rect;
        for y in t.floor() as i32..b.ceil() as i32 {
            for x in l.floor() as i32..r.ceil() as i32 {
                let across = (x as f32 + 1.0).min(r) - (x as f32).max(l);
                let down = (y as f32 + 1.0).min(b) - (y as f32).max(t);
                self.put(x, y, color, cover * across.clamp(0.0, 1.0) * down.clamp(0.0, 1.0));
            }
        }
    }

    fn frame(&mut self, rect: (f32, f32, f32, f32), width: f32, color: [u8; 3]) {
        let (l, t, r, b) = rect;
        self.fill((l, t, r, t + width), color, 1.0);
        self.fill((l, b - width, r, b), color, 1.0);
        self.fill((l, t, l + width, b), color, 1.0);
        self.fill((r - width, t, r, b), color, 1.0);
    }

    /// A line of `width` pixels with soft edges.
    fn line(&mut self, from: (f32, f32), to: (f32, f32), width: f32, color: [u8; 3]) {
        let half = width / 2.0;
        let (min_x, max_x) = (from.0.min(to.0) - half - 1.0, from.0.max(to.0) + half + 1.0);
        let (min_y, max_y) = (from.1.min(to.1) - half - 1.0, from.1.max(to.1) + half + 1.0);
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let length2 = dx * dx + dy * dy;
        for y in min_y.floor() as i32..=max_y.ceil() as i32 {
            for x in min_x.floor() as i32..=max_x.ceil() as i32 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let along = if length2 == 0.0 {
                    0.0
                } else {
                    (((px - from.0) * dx + (py - from.1) * dy) / length2).clamp(0.0, 1.0)
                };
                let (cx, cy) = (from.0 + dx * along, from.1 + dy * along);
                let distance = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
                self.put(x, y, color, (half + 0.5 - distance).clamp(0.0, 1.0));
            }
        }
    }

    fn disc(&mut self, centre: (f32, f32), radius: f32, color: [u8; 3]) {
        for y in (centre.1 - radius - 1.0).floor() as i32..=(centre.1 + radius + 1.0).ceil() as i32 {
            for x in (centre.0 - radius - 1.0).floor() as i32..=(centre.0 + radius + 1.0).ceil() as i32 {
                let distance = ((x as f32 + 0.5 - centre.0).powi(2) + (y as f32 + 0.5 - centre.1).powi(2)).sqrt();
                self.put(x, y, color, (radius + 0.5 - distance).clamp(0.0, 1.0));
            }
        }
    }
}

fn font(bold: bool) -> FontRef<'static> {
    FontRef::try_from_slice(if bold { BOLD } else { REGULAR }).expect("the fonts of the program are fine")
}

/// The scale of letters of `size` pixels as the em square means it.
fn em(font: &FontRef<'_>, size: f32) -> PxScale {
    let per_em = font.units_per_em().unwrap_or(1000.0);
    PxScale::from(size * font.height_unscaled() / per_em)
}

/// The width of `text` at `size` pixels.
pub fn text_width(text: &str, size: f32, bold: bool) -> f32 {
    let font = font(bold);
    let scaled = font.as_scaled(em(&font, size));
    let mut width = 0.0;
    let mut last = None;
    for c in text.chars() {
        let id = scaled.glyph_id(c);
        if let Some(prev) = last {
            width += scaled.kern(prev, id);
        }
        width += scaled.h_advance(id);
        last = Some(id);
    }
    width
}

/// `text` cut with an ellipsis so that it is at most `room` pixels wide.
fn fitted(text: &str, size: f32, bold: bool, room: f32) -> String {
    if text_width(text, size, bold) <= room {
        return text.to_string();
    }
    let mut kept: Vec<char> = text.chars().collect();
    while !kept.is_empty() {
        kept.pop();
        let candidate: String = kept.iter().collect::<String>().trim_end().to_string() + "…";
        if text_width(&candidate, size, bold) <= room {
            return candidate;
        }
    }
    String::new()
}

impl Canvas {
    /// Writes `text` with its left end at `x` and its middle line at `middle`.
    fn text(&mut self, text: &str, x: f32, middle: f32, size: f32, bold: bool, color: [u8; 3]) {
        let font = font(bold);
        let scaled = font.as_scaled(em(&font, size));
        let baseline = middle + (scaled.ascent() + scaled.descent()) / 2.0;
        let mut x = x;
        let mut last = None;
        for c in text.chars() {
            let id = scaled.glyph_id(c);
            if let Some(prev) = last {
                x += scaled.kern(prev, id);
            }
            if let Some(outline) =
                font.outline_glyph(id.with_scale_and_position(em(&font, size), ab_glyph::point(x, baseline)))
            {
                let bounds = outline.px_bounds();
                outline.draw(|gx, gy, cover| {
                    self.put(bounds.min.x as i32 + gx as i32, bounds.min.y as i32 + gy as i32, color, cover);
                });
            }
            x += scaled.h_advance(id);
            last = Some(id);
        }
    }
}

/// How many pixels go to a point of the page when `maps` maps stand side by side.
pub fn scale_for(sheets: &[PrintSheet]) -> f32 {
    let width: f32 = sheets.iter().map(|s| s.extent.2 - s.extent.0).sum::<f32>() + MARGIN * (sheets.len() as f32 + 1.0);
    (WIDE as f32 / width).min(MOST_SCALE)
}

/// The picture of the maps: `heading` above them, `foot` below.
pub fn render(sheets: &[PrintSheet], heading: &str, foot: &str) -> RgbaImage {
    let scale = scale_for(sheets);
    let width_pt: f32 =
        sheets.iter().map(|s| s.extent.2 - s.extent.0).sum::<f32>() + MARGIN * (sheets.len() as f32 + 1.0);
    let height_pt = sheets.iter().map(|s| s.extent.3 - s.extent.1).fold(0.0, f32::max) + HEAD + MARGIN * 2.0 + 18.0;
    let (width, height) = ((width_pt * scale).ceil() as u32, (height_pt * scale).ceil() as u32);
    let mut canvas = Canvas { image: RgbaImage::from_pixel(width.max(1), height.max(1), Rgba([255, 255, 255, 255])) };
    canvas.text(heading, MARGIN * scale, (MARGIN + 14.0) * scale, 20.0 * scale, true, INK);
    let mut offset = MARGIN;
    for sheet in sheets {
        let (el, et, er, _) = sheet.extent;
        let at = |(x, y): (f32, f32)| ((x - el + offset) * scale, (y - et + MARGIN + HEAD) * scale);
        canvas.text(&sheet.title, at((el, et)).0, (MARGIN + HEAD - 12.0) * scale, 11.0 * scale, true, GREY);
        // The picture of the grip and the further pictures where there are any.
        let pictures = std::iter::once((&sheet.picture, sheet.picture_rect))
            .chain(sheet.more.iter().map(|(picture, rect)| (picture, *rect)));
        for (picture, (pl, pt, pr, pb)) in pictures {
            let (left, top) = at((pl, pt));
            let (right, bottom) = at((pr, pb));
            let (w, h) = (((right - left).round() as u32).max(1), ((bottom - top).round() as u32).max(1));
            let resized = image::imageops::resize(picture, w, h, image::imageops::FilterType::Lanczos3);
            for (x, y, pixel) in resized.enumerate_pixels() {
                let cover = f32::from(pixel.0[3]) / 255.0;
                canvas.put(
                    left.round() as i32 + x as i32,
                    top.round() as i32 + y as i32,
                    [pixel.0[0], pixel.0[1], pixel.0[2]],
                    cover,
                );
            }
        }
        for group in sheet.boxes.iter().filter(|group| !group.plain) {
            canvas.line(at(group.anchor), at(group.end), 1.6 * scale / 2.0, GREY);
            canvas.disc(at(group.anchor), 2.6 * scale / 1.4, INK);
        }
        for group in &sheet.boxes {
            for (place, label) in &group.marks {
                let size = 6.5 * scale;
                let (cx, cy) = at(*place);
                let (w, h) = (text_width(label, size, true) + 5.0 * scale, size * 1.5);
                let pill = (cx - w / 2.0, cy - h / 2.0, cx + w / 2.0, cy + h / 2.0);
                canvas.fill(pill, [255, 255, 255], 1.0);
                canvas.frame(pill, (scale / 2.0).max(1.0), INK);
                canvas.text(label, cx - (w - 5.0 * scale) / 2.0, cy, size, true, INK);
            }
        }
        for group in &sheet.boxes {
            let (bl, bt, br, bb) = group.rect;
            let (x0, y0) = at((bl, bt));
            let (x1, y1) = at((br, bb));
            let row_height = (y1 - y0) / group.rows.len().max(1) as f32;
            let lead = 46.0 * scale;
            let number = 24.0 * scale;
            for (n, row) in group.rows.iter().enumerate() {
                let top = y0 + row_height * n as f32;
                let rect = (x0, top, x1, top + row_height);
                canvas.fill(rect, [255, 255, 255], 1.0);
                if let Some(tint) = row.tint {
                    canvas.fill(rect, tint, 0.16);
                    let bar = if group.left_hand {
                        (x0, top, x0 + 4.0 * scale / 1.5, top + row_height)
                    } else {
                        (x1 - 4.0 * scale / 1.5, top, x1, top + row_height)
                    };
                    canvas.fill(bar, tint, 1.0);
                }
                if row.lost {
                    canvas.fill(rect, ORANGE, 0.14);
                }
                canvas.fill((x0, top + row_height - 1.0, x1, top + row_height), FRAME, 1.0);
                let size = row_height * 0.46;
                let middle = top + row_height / 2.0;
                let (number_x, text_x, text_end) = if group.left_hand {
                    (x1 - number, x0 + 8.0 * scale / 1.5, x1 - lead - 2.0)
                } else {
                    (x0, x0 + lead + 2.0, x1 - 8.0 * scale / 1.5)
                };
                let label_width = text_width(&row.label, size, true);
                canvas.text(&row.label, number_x + (number - label_width) / 2.0, middle, size, true, INK);
                let (words, tone) = if row.action.is_empty() {
                    (row.motion.clone(), GREY)
                } else if row.motion.is_empty() {
                    (row.action.clone(), INK)
                } else {
                    (format!("{}: {}", row.motion, row.action), INK)
                };
                let words = fitted(&words, size, false, text_end - text_x);
                canvas.text(&words, text_x, middle, size, false, tone);
            }
            canvas.frame((x0, y0, x1, y1), (scale / 2.0).max(1.0), FRAME);
        }
        offset += (er - el) + MARGIN;
    }
    canvas.text(foot, MARGIN * scale, (height_pt - MARGIN / 2.0) * scale, 9.0 * scale, false, GREY);
    canvas.image
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(tint: Option<[u8; 3]>) -> PrintSheet {
        let picture = RgbaImage::from_pixel(60, 120, Rgba([30, 30, 30, 255]));
        PrintSheet {
            title: "Grip".into(),
            picture,
            picture_rect: (100.0, 20.0, 160.0, 140.0),
            more: Vec::new(),
            extent: (0.0, 0.0, 300.0, 160.0),
            boxes: vec![PrintBox {
                rect: (200.0, 40.0, 290.0, 90.0),
                anchor: (130.0, 60.0),
                end: (200.0, 60.0),
                left_hand: false,
                plain: false,
                marks: Vec::new(),
                rows: vec![
                    PrintRow { label: "8".into(), motion: String::new(), action: "Fire".into(), tint, lost: false },
                    PrintRow { label: "9".into(), motion: "up".into(), action: String::new(), tint: None, lost: false },
                ],
            }],
        }
    }

    /// The picture is as wide as asked, the tint of a part of the game stands in its row, and the text puts dark
    /// pixels into it.
    #[test]
    fn the_print_holds_the_boxes_in_their_colours_and_their_words() {
        let tint = [200, 30, 30];
        let one = render(&[sheet(Some(tint))], "Heading", "Foot");
        let two = render(&[sheet(Some(tint)), sheet(Some(tint))], "Heading", "Foot");
        assert!(one.width() <= WIDE + 2 && two.width() <= WIDE + 2, "{} {}", one.width(), two.width());
        assert!(two.width() > one.width() / 2, "two maps side by side");
        let scale = scale_for(&[sheet(None)]);
        // The first row of the box: left 200 + margin, top 40 + margin + heading, 25 points high.
        let (left, top) = ((200.0 + MARGIN) * scale, (40.0 + MARGIN + HEAD) * scale);
        let (right, middle) = ((290.0 + MARGIN) * scale, top + 12.0 * scale);
        // A point of the first row away from its text: tinted.
        let (x, y) = ((right - 14.0 * scale) as u32, middle as u32);
        let at = one.get_pixel(x, y).0;
        assert!(at[0] > at[1] + 10 && at[0] > at[2] + 10, "tinted row: {at:?}");
        let plain = render(&[sheet(None)], "Heading", "Foot");
        let free = plain.get_pixel(x, y).0;
        assert!(free[0] >= 250 && free[1] >= 250, "a free row stays white: {free:?}");
        // The writing of the first row: dark pixels between the number and the end of the word.
        let dark = |picture: &RgbaImage| {
            (left as u32..right as u32).any(|px| {
                (top as u32..(top + 24.0 * scale) as u32).any(|py| {
                    let p = picture.get_pixel(px, py).0;
                    p[0] < 90 && p[1] < 90 && p[2] < 90
                })
            })
        };
        assert!(dark(&one) && dark(&plain), "the row has writing");
        let mut empty = sheet(None);
        empty.boxes[0].rows[0].action = String::new();
        empty.boxes[0].rows[1].motion = String::new();
        empty.boxes[0].rows[0].label = String::new();
        empty.boxes[0].rows[1].label = String::new();
        assert!(!dark(&render(&[empty], "Heading", "Foot")), "no words, no writing");
    }

    #[test]
    fn long_text_is_cut_to_the_room_it_has() {
        let cut = fitted("A very long name of an action that does not fit", 20.0, false, 120.0);
        assert!(cut.ends_with('…') && text_width(&cut, 20.0, false) <= 120.0, "{cut}");
        assert_eq!(fitted("Fire", 20.0, false, 120.0), "Fire");
    }
}
