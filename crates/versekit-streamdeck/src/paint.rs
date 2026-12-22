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

//! The pictures of the keys in the house style of the VerseKit profiles, as PNG: the dark card with its two corner
//! brackets, the Lucide symbol of 44 pixels, the name in Lato Bold of 22 to 18 pixels in one or two lines. The measures
//! and colours come from `streamdeck-plugin/hausstil.json`, the one source the profile pictures are drawn from too.
//! A state stands as the second line (a word, never the colour alone).

use std::borrow::Cow;
use std::sync::OnceLock;

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use resvg::tiny_skia::{self, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};
use serde_json::Value;
use versekit_core::streamdeck::Action;
use versekit_core::theme::Color;

use crate::render::{Look, Tone, icon_body};

mod panel;

pub mod value_key;

const HAUSSTIL: &str = include_str!("../../../streamdeck-plugin/hausstil.json");
const LATO: &[u8] = include_bytes!("../../versekit-ui/fonts/Lato-Bold.ttf");

/// The measures and colours of the house style.
#[derive(Debug)]
pub struct Style {
    pub size: u32,
    pub ground: Color,
    pub card: Color,
    pub card_inset: f32,
    pub card_round: f32,
    pub bracket_width: f32,
    pub bracket_radius: f32,
    pub bracket_leg: f32,
    pub bracket_inset: f32,
    pub symbol: f32,
    pub symbol_middle: f32,
    pub font: f32,
    pub font_min: f32,
    /// The smallest a single word may shrink to when it does not fit a line at [`Style::font_min`].
    pub font_hard_min: f32,
    /// The name of a game action key, where it fits.
    pub font_game: f32,
    /// The writing of a key with a state line.
    pub state: StateWriting,
    /// The widest a single line may be, and each of two lines (beside the bottom right bracket).
    pub text_width: f32,
    pub text_width_two: f32,
    pub one_line: f32,
    pub two_lines: [f32; 2],
    pub dimmed: f64,
    /// The name of a game action, as the key pictures of the profiles write it ([`game_lines`]).
    pub game: GameWriting,
    source: Value,
}

/// How a key with a state line is written: the name in one line while it stands at least `name_one_min` large,
/// else in two lines (`name_two_max` down to the smallest size), the state below.
#[derive(Clone, Debug)]
pub struct StateWriting {
    pub name_one_min: f32,
    pub name_two_max: f32,
    /// The widest each of two lines of the name may be.
    pub name_two_width: f32,
    pub name_one_middle: f32,
    pub name_two_middles: [f32; 2],
    pub state_middle_one: f32,
    pub state_middle_two: f32,
    pub state_size: f32,
    pub state_min: f32,
    pub state_width: f32,
}

/// How the name of a game action is written: one line as large as it fits, else two lines split at a space.
#[derive(Clone, Debug)]
pub struct GameWriting {
    pub one: Vec<f32>,
    pub two: Vec<f32>,
    pub width_one: f32,
    /// The widest the first and the second of two lines may be (the second beside the bottom right bracket).
    pub width_two: [f32; 2],
    pub one_line: f32,
    pub two_lines: [f32; 2],
}

impl Style {
    /// A colour of the style by its name (`gruen`, `tuerkis`, `seite` …); green for an unknown one.
    pub fn colour(&self, name: &str) -> Color {
        self.source["farben"][name].as_str().and_then(Color::parse).unwrap_or(Color { r: 0x9c, g: 0xe4, b: 0x30 })
    }

    /// The colour a key may name in its settings (`farbe`), as the name the house style knows; `None` for another
    /// word. The colours of states (`warnung`, `fehler`, `gedaempft`) and white are no colours of a key.
    pub fn key_colour(&self, name: &str) -> Option<&'static str> {
        KEY_COLOURS.iter().copied().find(|c| *c == name && self.source["farben"][*c].is_string())
    }

    /// The colour of an action: frame and symbol.
    pub fn colour_of(&self, action: Action) -> Color {
        self.colour(self.category_of(action))
    }

    /// The category of an action: the name of its colour in the house style (`gruen` where it names none).
    pub fn category_of(&self, action: Action) -> &str {
        self.source["farbe_je_aktion"][action.id()].as_str().unwrap_or("gruen")
    }

    /// The colour of the writing on a key of `action`: green on a green key, white on any other.
    #[cfg(test)]
    pub fn writing_of(&self, action: Action) -> Color {
        let colour = self.colour_of(action);
        if colour == self.colour("gruen") { colour } else { self.colour("weiss") }
    }
}

/// The colours of the categories of the profiles a key may take.
pub const KEY_COLOURS: [&str; 10] =
    ["gruen", "tuerkis", "seite", "rot", "orange", "blau", "violett", "gelb", "pink", "charakter"];

/// The colours a player picks from first: the green of VerseKit, white, then the colours of the house style.
pub const PALETTE: [(&str, &str); 11] = [
    ("sd_farbe_gruen", "#9ce430"),
    ("sd_farbe_weiss", "#ffffff"),
    ("sd_farbe_blau", "#4da3ff"),
    ("sd_farbe_tuerkis", "#2fd6c8"),
    ("sd_farbe_violett", "#b48cff"),
    ("sd_farbe_orange", "#ff9a3c"),
    ("sd_farbe_rot", "#ff5a5a"),
    ("sd_farbe_gelb", "#ffd23f"),
    ("sd_farbe_pink", "#ff6fae"),
    ("sd_farbe_grau", "#8b98a5"),
    ("sd_farbe_bernstein", "#e77e23"),
];

/// The least contrast of a frame or a symbol against the card (WCAG for parts that are no text).
pub const LEAST_CONTRAST: f64 = 3.0;

/// How the keys take their colours: chosen once for all keys, in the settings of any key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Scheme {
    /// Each key in the colour of its category, as the profiles show it.
    #[default]
    Categories,
    /// The standard of the new profiles: every key in the green of VerseKit; only what is dangerous (category `rot`)
    /// keeps its red.
    Main,
    /// One colour for every key.
    One(Color),
    /// A colour chosen for each category; a category without one keeps its own.
    PerCategory(std::collections::BTreeMap<String, Color>),
}

impl Scheme {
    /// The scheme the global settings of the plugin keep (`farbschema`, `farbe_alle`, `farben_je_art`); the
    /// colours of the categories for anything else.
    pub fn from_settings(settings: &Value) -> Scheme {
        match settings["farbschema"].as_str() {
            None => Scheme::Main,
            Some("eine") => {
                settings["farbe_alle"].as_str().and_then(Color::parse).map_or(Scheme::Categories, Scheme::One)
            }
            Some("je_art") => Scheme::PerCategory(
                settings["farben_je_art"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .filter(|(name, _)| KEY_COLOURS.contains(&name.as_str()))
                    .filter_map(|(name, value)| Some((name.clone(), value.as_str().and_then(Color::parse)?)))
                    .collect(),
            ),
            _ => Scheme::Categories,
        }
    }
}

/// The colours one key is drawn in: the scheme of all keys and the colour of the key itself, which comes first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyColours {
    pub scheme: Scheme,
    pub own: Option<Color>,
}

impl KeyColours {
    /// The colours of a key with these settings (`eigene_farbe`) under `scheme`.
    pub fn of(scheme: &Scheme, key_settings: &Value) -> KeyColours {
        KeyColours { scheme: scheme.clone(), own: key_settings["eigene_farbe"].as_str().and_then(Color::parse) }
    }

    /// The colour of frame and symbol of a key of the category `category` (`gruen`, `blau` …), lifted toward white
    /// where it would stand too dark on the card.
    pub fn resolve(&self, category: &str) -> Color {
        let s = style();
        readable(self.chosen(category).unwrap_or_else(|| s.colour(category)), s.card)
    }

    /// The colour the player chose for a key of `category`; `None` where it keeps the colour of the profiles.
    fn chosen(&self, category: &str) -> Option<Color> {
        self.own.or_else(|| match &self.scheme {
            Scheme::Categories => None,
            Scheme::Main => (category != "rot").then(|| style().colour("gruen")),
            Scheme::One(colour) => Some(*colour),
            Scheme::PerCategory(colours) => colours.get(category).copied(),
        })
    }

    /// The colour of a state that is on (`AN`, open, done) on a key of `category`: the colour chosen, lifted as far
    /// as writing needs; the green of VerseKit where the key keeps the colours of the profiles.
    pub fn on(&self, category: &str) -> Color {
        let s = style();
        self.chosen(category).map_or_else(|| s.colour("gruen"), |c| readable_by(c, s.card, TEXT_CONTRAST))
    }
}

/// `colour`, or the least step of it toward white that stands [`LEAST_CONTRAST`] apart from `ground`.
pub fn readable(colour: Color, ground: Color) -> Color {
    readable_by(colour, ground, LEAST_CONTRAST)
}

/// `colour`, or the least step of it toward white that stands `least` apart from `ground`.
fn readable_by(colour: Color, ground: Color, least: f64) -> Color {
    let white = Color { r: 255, g: 255, b: 255 };
    (0..=100)
        .map(|step| colour.mix(white, f64::from(step) / 100.0))
        .find(|c| c.contrast(ground) >= least)
        .unwrap_or(white)
}

/// The least contrast of writing against the card (WCAG for text).
const TEXT_CONTRAST: f64 = 4.5;

fn number(value: &Value, name: &str) -> f32 {
    value[name].as_f64().unwrap_or_else(|| panic!("hausstil.json: {name}")) as f32
}

/// The house style, read once.
pub fn style() -> &'static Style {
    static STYLE: OnceLock<Style> = OnceLock::new();
    STYLE.get_or_init(|| {
        let v: Value = serde_json::from_str(HAUSSTIL).expect("hausstil.json");
        let colour =
            |name: &str| v[name].as_str().and_then(Color::parse).unwrap_or_else(|| panic!("hausstil.json: {name}"));
        Style {
            size: v["groesse"].as_u64().unwrap_or(144) as u32,
            ground: colour("grund"),
            card: colour("karte"),
            card_inset: number(&v, "karte_einzug"),
            card_round: number(&v, "karte_rundung"),
            bracket_width: number(&v, "klammer_strich"),
            bracket_radius: number(&v, "klammer_radius"),
            bracket_leg: number(&v, "klammer_schenkel"),
            bracket_inset: number(&v, "klammer_einzug"),
            symbol: number(&v, "symbol_px"),
            symbol_middle: number(&v, "symbol_mitte_y"),
            font: number(&v, "schrift_px"),
            font_min: number(&v, "schrift_px_min"),
            font_hard_min: number(&v, "schrift_px_hart_min"),
            font_game: number(&v, "schrift_px_spielaktion"),
            state: {
                let z = &v["zustand"];
                StateWriting {
                    name_one_min: number(z, "name_eine_min_px"),
                    name_two_max: number(z, "name_zwei_max_px"),
                    name_two_width: number(z, "name_zwei_breite"),
                    name_one_middle: number(z, "name_mitte_eine"),
                    name_two_middles: [
                        z["name_mitte_zwei"][0].as_f64().unwrap_or(66.0) as f32,
                        z["name_mitte_zwei"][1].as_f64().unwrap_or(87.0) as f32,
                    ],
                    state_middle_one: number(z, "zustand_mitte_eine"),
                    state_middle_two: number(z, "zustand_mitte_zwei"),
                    state_size: number(z, "zustand_px"),
                    state_min: number(z, "zustand_px_min"),
                    state_width: number(z, "zustand_breite"),
                }
            },
            text_width: number(&v, "schrift_breite_eine"),
            text_width_two: number(&v, "schrift_breite_zwei"),
            one_line: number(&v, "zeile_mitte_eine"),
            two_lines: [
                v["zeile_mitte_zwei"][0].as_f64().unwrap_or(88.0) as f32,
                v["zeile_mitte_zwei"][1].as_f64().unwrap_or(109.0) as f32,
            ],
            dimmed: v["gedimmt_anteil"].as_f64().unwrap_or(0.45),
            game: {
                let g = &v["spielaktion_schrift"];
                let list = |name: &str| -> Vec<f32> {
                    g[name]
                        .as_array()
                        .map(|l| l.iter().filter_map(Value::as_f64).map(|n| n as f32).collect())
                        .unwrap_or_default()
                };
                let pair = |name: &str| -> [f32; 2] {
                    let l = list(name);
                    [
                        l.first().copied().unwrap_or_else(|| panic!("hausstil.json: {name}")),
                        l.get(1).copied().unwrap_or(0.0),
                    ]
                };
                GameWriting {
                    one: list("eine_px"),
                    two: list("zwei_px"),
                    width_one: number(g, "breite_eine"),
                    width_two: pair("breite_zwei"),
                    one_line: number(g, "zeile_mitte_eine"),
                    two_lines: pair("zeile_mitte_zwei"),
                }
            },
            source: v,
        }
    })
}

fn lato() -> &'static FontRef<'static> {
    static FONT: OnceLock<FontRef<'static>> = OnceLock::new();
    FONT.get_or_init(|| FontRef::try_from_slice(LATO).expect("Lato Bold"))
}

/// The scale of letters of `size` pixels as GDI and CSS mean it (the em square). `ab_glyph` scales by the height
/// from ascent to descent, which in Lato is larger than the em.
fn em(size: f32) -> PxScale {
    let font = lato();
    let per_em = font.units_per_em().unwrap_or(1000.0);
    PxScale::from(size * font.height_unscaled() / per_em)
}

/// The width of a line in Lato Bold at `size` pixels.
pub fn line_width(text: &str, size: f32) -> f32 {
    let font = lato().as_scaled(em(size));
    let mut width = 0.0;
    let mut last = None;
    for c in text.chars() {
        let id = font.glyph_id(c);
        if let Some(prev) = last {
            width += font.kern(prev, id);
        }
        width += font.h_advance(id);
        last = Some(id);
    }
    width
}

/// `label` split in two lines that both fit `width` at `size`: at a space with the most even lines, else after a
/// hyphen.
fn split_even(label: &str, size: f32, width: f32) -> Option<(String, String)> {
    let words: Vec<&str> = label.split_whitespace().collect();
    let fits = |line: &str| line_width(line, size) <= width;
    let even = (1..words.len())
        .map(|at| (words[..at].join(" "), words[at..].join(" ")))
        .filter(|(a, b)| fits(a) && fits(b))
        .min_by(|x, y| {
            let gap = |(a, b): &(String, String)| (line_width(a, size) - line_width(b, size)).abs();
            gap(x).total_cmp(&gap(y))
        });
    if even.is_some() {
        return even;
    }
    // No split at a space: after a hyphen or a slash, the most even lines.
    label
        .match_indices(['-', '/'])
        .map(|(at, _)| (label[..=at].to_string(), label[at + 1..].to_string()))
        .filter(|(a, b)| !b.is_empty() && fits(a) && fits(b))
        .min_by(|x, y| {
            let gap = |(a, b): &(String, String)| (line_width(a, size) - line_width(b, size)).abs();
            gap(x).total_cmp(&gap(y))
        })
}

/// The name in one or two lines and the size that lets it fit: 22 pixels down to 18, one line first, then the
/// split with the most even lines; `None` when it does not fit even so.
pub fn lines_of(label: &str, two_allowed: bool) -> Option<(Vec<String>, f32)> {
    let s = style();
    let mut size = s.font;
    while size >= s.font_min {
        if line_width(label, size) <= s.text_width {
            return Some((vec![label.to_string()], size));
        }
        if two_allowed && let Some((a, b)) = split_even(label, size, s.text_width_two) {
            return Some((vec![a, b], size));
        }
        size -= 0.5;
    }
    None
}

/// The largest size from `start` down to `smallest` at which `label` splits in two lines that both fit `width`.
fn split_within(label: &str, start: f32, smallest: f32, width: f32) -> Option<(Vec<String>, f32)> {
    let mut size = start;
    while size >= smallest {
        if let Some((a, b)) = split_even(label, size, width) {
            return Some((vec![a, b], size));
        }
        size -= 0.5;
    }
    None
}

/// The name where it fits no line at [`Style::font_min`]: the larger of one line and two lines (each as wide as
/// `two_width`) down to [`Style::font_hard_min`], and last two lines cut with „…“ rather than writing past the key.
fn shrunk(label: &str, two_width: f32) -> (Vec<String>, f32) {
    let s = style();
    let one = fitting(label, s.text_width, s.font_min, s.font_hard_min);
    let two = split_within(label, s.font_min, s.font_hard_min, two_width);
    match (one, two) {
        (Some(size), Some(two)) if two.1 < size => (vec![label.to_string()], size),
        (_, Some(two)) => two,
        (Some(size), None) => (vec![label.to_string()], size),
        (None, None) => (two_lines(label, s.font_min, two_width), s.font_min),
    }
}

/// The name of a key without a state line, beginning at `start` pixels for one line: [`lines_of`], then
/// [`shrunk`].
pub fn plain_name(label: &str, start: f32) -> (Vec<String>, f32) {
    let s = style();
    if start > s.font && line_width(label, start) <= s.text_width {
        return (vec![label.to_string()], start);
    }
    lines_of(label, true).unwrap_or_else(|| shrunk(label, s.text_width_two))
}

/// The name of a key with a state line, beginning at `start` pixels: one line while it stands at least
/// [`StateWriting::name_one_min`] large, else two lines (never cut) at 20 down to 18 pixels, else one line at 18 to
/// 19.5, else [`shrunk`].
pub fn state_name(label: &str, start: f32) -> (Vec<String>, f32) {
    let (s, w) = (style(), &style().state);
    let one = fitting(label, s.text_width, start, s.font_min);
    if let Some(size) = one.filter(|&size| size >= w.name_one_min) {
        return (vec![label.to_string()], size);
    }
    if let Some(two) = split_within(label, w.name_two_max, s.font_min, w.name_two_width) {
        return two;
    }
    one.map(|size| (vec![label.to_string()], size)).unwrap_or_else(|| shrunk(label, w.name_two_width))
}

/// The name of a game action as the key pictures of the profiles write it: on one line at the largest size of
/// [`GameWriting::one`] it fits, or on two lines split at a space (never inside a word) at the largest size of
/// [`GameWriting::two`] where both fit, the split with the most even number of letters; two lines only where they
/// stand larger than one (`Rührt euch`: two lines of 28 pixels, not one of 24). `None` when it fits neither.
pub fn game_lines(label: &str) -> Option<(Vec<String>, f32)> {
    let g = &style().game;
    let one = g.one.iter().copied().find(|&size| line_width(label, size) <= g.width_one);
    let splits: Vec<(String, String)> = label
        .match_indices(' ')
        .map(|(at, _)| (label[..at].trim().to_string(), label[at + 1..].trim().to_string()))
        .collect();
    let two = g.two.iter().copied().find_map(|size| {
        splits
            .iter()
            .filter(|(a, b)| !a.is_empty() && !b.is_empty())
            .filter(|(a, b)| line_width(a, size) <= g.width_two[0] && line_width(b, size) <= g.width_two[1])
            .min_by_key(|(a, b)| a.chars().count().abs_diff(b.chars().count()))
            .map(|(a, b)| (vec![a.clone(), b.clone()], size))
    });
    match (one, two) {
        (Some(size), Some(two)) if two.1 <= size => Some((vec![label.to_string()], size)),
        (_, Some(two)) => Some(two),
        (Some(size), None) => Some((vec![label.to_string()], size)),
        (None, None) => None,
    }
}

impl GameWriting {
    /// The middles of two lines of `size` pixels: the second as far below the first as the writing needs (`size`
    /// less 2), at least as far as [`GameWriting::two_lines`] says.
    pub fn two_middles(&self, size: f32) -> [f32; 2] {
        let [first, second] = self.two_lines;
        [first, second.max(first + size - 2.0)]
    }
}

fn paint(colour: Color) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8(colour.r, colour.g, colour.b, 255);
    paint.anti_alias = true;
    paint
}

fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    // A quarter circle as a cubic curve: the handles at 0.5523 of the radius.
    let k = 0.552_284_8 * r;
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(x + w - r, y);
    p.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    p.line_to(x + w, y + h - r);
    p.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h);
    p.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    p.close();
    p.finish()
}

/// The two corner brackets: top left and bottom right. Since 26.11.2026 only the small quarter circle without
/// legs (`klammer_schenkel` = `klammer_radius`), with flat ends, as the key pictures of the profiles draw it.
fn brackets(pixmap: &mut Pixmap, colour: Color) {
    let s = style();
    let (r, leg) = (s.bracket_radius, s.bracket_leg);
    let k = 0.552_284_8 * r;
    let low = s.card_inset + s.bracket_inset;
    let high = s.size as f32 - low;
    // Without legs the ends stay flat: round caps would make the small bracket longer than in the profile pictures.
    let cap = if leg > r { LineCap::Round } else { LineCap::Butt };
    let stroke = Stroke { width: s.bracket_width, line_cap: cap, line_join: LineJoin::Round, ..Stroke::default() };
    let mut top = PathBuilder::new();
    top.move_to(low, low + leg);
    top.line_to(low, low + r);
    top.cubic_to(low, low + r - k, low + r - k, low, low + r, low);
    top.line_to(low + leg, low);
    let mut bottom = PathBuilder::new();
    bottom.move_to(high, high - leg);
    bottom.line_to(high, high - r);
    bottom.cubic_to(high, high - r + k, high - r + k, high, high - r, high);
    bottom.line_to(high - leg, high);
    for path in [top.finish(), bottom.finish()].into_iter().flatten() {
        pixmap.stroke_path(&path, &paint(colour), &stroke, Transform::identity(), None);
    }
}

/// The Lucide symbol, `size` pixels wide, its middle at `middle` from the top.
fn symbol(pixmap: &mut Pixmap, icon: &str, colour: Color, size: f32, middle: f32) {
    symbol_at(pixmap, icon, colour, size, style().size as f32 / 2.0, middle);
}

/// The Lucide symbol, `size` pixels wide, its middle at `x`, `middle`.
fn symbol_at(pixmap: &mut Pixmap, icon: &str, colour: Color, size: f32, x: f32, middle: f32) {
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="{0}" color="{0}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{1}</svg>"##,
        colour.to_hex(),
        icon_body(icon)
    );
    let Ok(tree) =
        resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default(), &resvg::usvg::Resolvers::default())
    else {
        return;
    };
    let scale = size / 24.0;
    let left = x - size / 2.0;
    let transform = Transform::from_row(scale, 0.0, 0.0, scale, left, middle - size / 2.0);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
}

/// How much each pixel of a `width` × `height` picture is covered by one line of writing centred on `centre`,
/// `middle` (0 to 1).
fn coverage(text: &str, size: f32, centre: f32, middle: f32, width: u32, height: u32) -> Vec<f32> {
    let font = lato().as_scaled(em(size));
    let mut x = centre - line_width(text, size) / 2.0;
    let baseline = middle + (font.ascent() + font.descent()) / 2.0;
    let mut out = vec![0.0f32; (width * height) as usize];
    let mut last = None;
    for c in text.chars() {
        let id = font.glyph_id(c);
        if let Some(prev) = last {
            x += font.kern(prev, id);
        }
        if let Some(outline) = lato().outline_glyph(id.with_scale_and_position(em(size), ab_glyph::point(x, baseline)))
        {
            let bounds = outline.px_bounds();
            outline.draw(|gx, gy, cover| {
                let (px, py) = (bounds.min.x as i32 + gx as i32, bounds.min.y as i32 + gy as i32);
                if px >= 0 && py >= 0 && (px as u32) < width && (py as u32) < height {
                    let at = (py as u32 * width + px as u32) as usize;
                    out[at] = out[at].max(cover);
                }
            });
        }
        x += font.h_advance(id);
        last = Some(id);
    }
    out
}

/// A box blur of `radius` over a field of `width` × `height`, along the rows and then the columns.
fn box_blur(values: &[f32], width: usize, height: usize, radius: usize) -> Vec<f32> {
    let pass = |input: &[f32], along_rows: bool| -> Vec<f32> {
        let mut out = vec![0.0f32; input.len()];
        let (lines, length) = if along_rows { (height, width) } else { (width, height) };
        for line in 0..lines {
            let at = |i: usize| if along_rows { line * width + i } else { i * width + line };
            for i in 0..length {
                let (from, to) = (i.saturating_sub(radius), (i + radius).min(length - 1));
                // At the edges fewer values lie in the box: the mean of those there.
                let sum: f32 = (from..=to).map(|j| input[at(j)]).sum();
                out[at(i)] = sum / (to - from + 1) as f32;
            }
        }
        out
    };
    pass(&pass(values, true), false)
}

/// A soft glow of `colour` under one line of writing: its letters blurred, at most `strength` (0 to 1) strong.
fn glow(pixmap: &mut Pixmap, text: &str, size: f32, centre: f32, middle: f32, colour: Color, strength: f32) {
    let (width, height) = (pixmap.width(), pixmap.height());
    let mut soft = coverage(text, size, centre, middle, width, height);
    // Three box blurs come close to the gaussian blur of radius 4 of the model.
    for _ in 0..3 {
        soft = box_blur(&soft, width as usize, height as usize, 3);
    }
    for (pixel, cover) in pixmap.pixels_mut().iter_mut().zip(soft) {
        let a = (cover * strength).clamp(0.0, 1.0);
        if a <= 0.0 {
            continue;
        }
        let under = pixel.demultiply();
        let mix = |u: u8, c: u8| (f32::from(u) * (1.0 - a) + f32::from(c) * a).round() as u8;
        if let Some(new) = tiny_skia::PremultipliedColorU8::from_rgba(
            mix(under.red(), colour.r),
            mix(under.green(), colour.g),
            mix(under.blue(), colour.b),
            255,
        ) {
            *pixel = new;
        }
    }
}

/// One line of writing, centred on `middle`, blended onto the picture.
fn line(pixmap: &mut Pixmap, text: &str, size: f32, middle: f32, colour: Color) {
    line_at(pixmap, text, size, style().size as f32 / 2.0, middle, colour);
}

/// One line of writing, centred on `centre`, `middle`, blended onto the picture.
pub(crate) fn line_at(pixmap: &mut Pixmap, text: &str, size: f32, centre: f32, middle: f32, colour: Color) {
    let font = lato().as_scaled(em(size));
    let width = line_width(text, size);
    let mut x = centre - width / 2.0;
    // The line box (ascent to descent) centred on `middle`, as GDI centres it in design.ps1.
    let baseline = middle + (font.ascent() + font.descent()) / 2.0;
    let mut last = None;
    let full = pixmap.width();
    let height = pixmap.height();
    let data = pixmap.pixels_mut();
    for c in text.chars() {
        let id = font.glyph_id(c);
        if let Some(prev) = last {
            x += font.kern(prev, id);
        }
        let glyph = id.with_scale_and_position(em(size), ab_glyph::point(x, baseline));
        if let Some(outline) = lato().outline_glyph(glyph) {
            let bounds = outline.px_bounds();
            outline.draw(|gx, gy, cover| {
                let px = bounds.min.x as i32 + gx as i32;
                let py = bounds.min.y as i32 + gy as i32;
                if px < 0 || py < 0 || px as u32 >= full || py as u32 >= height {
                    return;
                }
                let at = (py as u32 * full + px as u32) as usize;
                let under = data[at].demultiply();
                let mix = |a: u8, b: u8| (f32::from(a) * (1.0 - cover) + f32::from(b) * cover).round() as u8;
                let (r, g, b) = (mix(under.red(), colour.r), mix(under.green(), colour.g), mix(under.blue(), colour.b));
                if let Some(new) = tiny_skia::PremultipliedColorU8::from_rgba(r, g, b, 255) {
                    data[at] = new;
                }
            });
        }
        x += font.h_advance(id);
        last = Some(id);
    }
}

fn mixed(colour: Color, toward: Color, share: f64) -> Color {
    let m = |a: u8, b: u8| (f64::from(a) * share + f64::from(b) * (1.0 - share)).round() as u8;
    Color { r: m(colour.r, toward.r), g: m(colour.g, toward.g), b: m(colour.b, toward.b) }
}

/// The picture of a key of `action` as PNG, in the colours of the categories.
pub fn png(look: &Look, action: Action) -> Vec<u8> {
    png_in(look, action, &KeyColours::default())
}

/// The picture of a key of `action` as PNG, in the colours the player chose.
pub fn png_in(look: &Look, action: Action, colours: &KeyColours) -> Vec<u8> {
    png_marked(look, action, colours, false)
}

/// The picture of a key of `action` as PNG, in the colours the player chose; `here`: a page switch key of the page
/// shown, with its bar below the name.
pub fn png_marked(look: &Look, action: Action, colours: &KeyColours, here: bool) -> Vec<u8> {
    png_gauged(look, action, colours, here, None)
}

/// [`png_marked`] with the bar of a value of the telemetry below its state ([`KEY_BAR`]); the state takes the colour of
/// the level or of the scale.
pub fn png_gauged(
    look: &Look,
    action: Action,
    colours: &KeyColours,
    here: bool,
    gauge: Option<&crate::render::Bar>,
) -> Vec<u8> {
    let s = style();
    let Some(mut pixmap) = Pixmap::new(s.size, s.size) else { return Vec::new() };
    pixmap.fill(tiny_skia::Color::from_rgba8(s.ground.r, s.ground.g, s.ground.b, 255));
    let side = s.size as f32 - 2.0 * s.card_inset;
    if let Some(card) = rounded(s.card_inset, s.card_inset, side, side, s.card_round) {
        pixmap.fill_path(&card, &paint(s.card), FillRule::Winding, Transform::identity(), None);
    }
    // A key takes the colour of its category (named by the key, else by its action) or the one the player chose:
    // frame and symbol in it, the writing green on the green of VerseKit and white on any other.
    let category = look.colour.unwrap_or_else(|| s.category_of(action));
    let base = colours.resolve(category);
    let writing = if base == s.colour("gruen") { base } else { s.colour("weiss") };
    // The name of a game action, and of the keys of the pages of VerseKit (a page, the timer of the contested zones),
    // stands larger where it fits: the short names of the profiles ([`game_lines`] first).
    let game =
        matches!(action, Action::GameAction | Action::Emote | Action::Page | Action::Contested | Action::PageSwitch);
    let name_start = if game { s.font_game } else { s.font };
    let muted = s.colour("gedaempft");
    // The balance without telemetry stands dimmed: its colour mixed into the card.
    let dimmed = action == Action::Wallet && look.badge.as_ref().is_none_or(|b| b.tone == Tone::Muted);
    let frame = if dimmed { mixed(base, s.card, s.dimmed) } else { base };
    brackets(&mut pixmap, frame);
    let icon_colour = match look.icon_tone {
        Tone::Accent => frame,
        Tone::Muted => muted,
        Tone::Warning => s.colour("warnung"),
        Tone::Error => s.colour("fehler"),
    };
    symbol(&mut pixmap, look.icon, icon_colour, s.symbol, s.symbol_middle);
    // A dangerous game action held down: a ring round the symbol fills in the colour of warnings, from the top.
    if let Some(held) = look.hold {
        let middle = (s.size as f32 / 2.0, s.symbol_middle);
        let radius = s.symbol / 2.0 + 8.0;
        let warning = s.colour("warnung");
        arc_around(&mut pixmap, middle, radius, 0.0, 360.0, 5.0, mixed(warning, s.card, 0.25));
        arc_around(&mut pixmap, middle, radius, 270.0, 270.0 + 360.0 * held.clamp(0.0, 1.0), 5.0, warning);
    }
    let name_colour = if dimmed { mixed(writing, s.card, s.dimmed) } else { writing };
    let g = &s.game;
    match &look.badge {
        // A game action as the key pictures of the profiles: large, on one line or split at a space; with the bar of the
        // page shown below it, two lines stand in the smaller writing above it.
        None if game
            && let Some((lines, size)) = game_lines(&look.label)
            && !(here && lines.len() > 1) =>
        {
            if lines.len() == 1 {
                line(&mut pixmap, &lines[0], size, g.one_line, name_colour);
            } else {
                let [first, second] = g.two_middles(size);
                line(&mut pixmap, &lines[0], size, first, name_colour);
                line(&mut pixmap, &lines[1], size, second, name_colour);
            }
        }
        None => {
            let (lines, size) = plain_name(&look.label, name_start);
            if lines.len() == 1 {
                line(&mut pixmap, &lines[0], size, s.one_line, name_colour);
            } else {
                line(&mut pixmap, &lines[0], size, s.two_lines[0], name_colour);
                line(&mut pixmap, &lines[1], size, s.two_lines[1], name_colour);
            }
        }
        Some(badge) => {
            // The name above the state in one line, or in two where one would stand small ([`state_name`]); a game
            // action begins larger. The state below: the word in the colour of the key when on, grey when off.
            let w = &s.state;
            let (lines, size) = state_name(&look.label, name_start);
            let state_middle = if lines.len() == 1 {
                line(&mut pixmap, &lines[0], size, w.name_one_middle, name_colour);
                w.state_middle_one
            } else {
                line(&mut pixmap, &lines[0], size, w.name_two_middles[0], name_colour);
                line(&mut pixmap, &lines[1], size, w.name_two_middles[1], name_colour);
                w.state_middle_two
            };
            let state_colour = match badge.tone {
                Tone::Warning => s.colour("warnung"),
                Tone::Error => s.colour("fehler"),
                // A value of the telemetry in the colour of its level or scale.
                _ if badge.filled
                    && let Some(bar) = gauge =>
                {
                    bar_colour(bar, colours.on(category))
                }
                // A health that is well, in the green of a good value.
                _ if badge.filled && action == Action::Health => good(colours.on(category)),
                // On, open, done: in the colour chosen, green where the key keeps the colours of the profiles.
                _ if badge.filled => colours.on(category),
                _ => muted,
            };
            let word_size = fitting(&badge.word, w.state_width, w.state_size, w.state_min).unwrap_or(w.state_min);
            let word = shortened(&badge.word, word_size, w.state_width);
            line(&mut pixmap, &word, word_size, state_middle, state_colour);
            if let Some(bar) = gauge {
                let (left, right, y, thick) = KEY_BAR;
                draw_bar(&mut pixmap, bar, (left, right, y), thick, colours.on(category));
            }
        }
    }
    // The page shown: a filled bar below the name, in the colour of the key, clear of the bracket bottom right.
    if here && look.badge.is_none() {
        let (x, y, width, height) = HERE_BAR;
        if let Some(bar) = rounded(x, y, width, height, height / 2.0) {
            pixmap.fill_path(&bar, &paint(frame), FillRule::Winding, Transform::identity(), None);
        }
    }
    pixmap.encode_png().unwrap_or_default()
}

/// The bar of the page shown, as the navigation pictures of the profiles draw it: x, y, width, height on 144.
pub const HERE_BAR: (f32, f32, f32, f32) = (46.0, 120.0, 52.0, 6.0);

/// The field of a dial on the touch strip.
pub const DIAL_WIDTH: u32 = 200;
pub const DIAL_HEIGHT: u32 = 100;
/// The middles of − and +: the same height, the same distance from the edges.
const MINUS_X: f32 = 26.0;
const PLUS_X: f32 = 174.0;
/// The small corner brackets of a dial: a quarter circle of this radius, its ends this far from the edge.
const DIAL_BRACKET: (f32, f32) = (14.0, 5.0);

/// An arc around `middle` between two angles (degrees, 270 at the top, going round with the clock).
fn arc_around(pixmap: &mut Pixmap, middle: (f32, f32), radius: f32, from: f32, to: f32, width: f32, colour: Color) {
    if to <= from {
        return;
    }
    let (x, y) = middle;
    let mut path = PathBuilder::new();
    let steps = ((to - from) / 2.0).ceil().max(1.0) as u32;
    for i in 0..=steps {
        let a = (from + (to - from) * i as f32 / steps as f32).to_radians();
        let (px, py) = (x + radius * a.cos(), y + radius * a.sin());
        if i == 0 { path.move_to(px, py) } else { path.line_to(px, py) }
    }
    let stroke = Stroke { width, line_cap: LineCap::Butt, ..Stroke::default() };
    if let Some(path) = path.finish() {
        pixmap.stroke_path(&path, &paint(colour), &stroke, Transform::identity(), None);
    }
}

/// A straight stroke from one point to another.
fn stroke_line(pixmap: &mut Pixmap, from: (f32, f32), to: (f32, f32), width: f32, colour: Color) {
    let mut path = PathBuilder::new();
    path.move_to(from.0, from.1);
    path.line_to(to.0, to.1);
    let stroke = Stroke { width, line_cap: LineCap::Butt, ..Stroke::default() };
    if let Some(path) = path.finish() {
        pixmap.stroke_path(&path, &paint(colour), &stroke, Transform::identity(), None);
    }
}

/// The small corner brackets of the house style on the field of a dial: top left and bottom right.
fn dial_brackets(pixmap: &mut Pixmap, colour: Color) {
    let s = style();
    let (r, low) = DIAL_BRACKET;
    let k = 0.552_284_8 * r;
    let (right, bottom) = (DIAL_WIDTH as f32 - low, DIAL_HEIGHT as f32 - low);
    let stroke = Stroke { width: s.bracket_width, line_cap: LineCap::Butt, ..Stroke::default() };
    let mut top = PathBuilder::new();
    top.move_to(low, low + r);
    top.cubic_to(low, low + r - k, low + r - k, low, low + r, low);
    let mut end = PathBuilder::new();
    end.move_to(right, bottom - r);
    end.cubic_to(right, bottom - r + k, right - r + k, bottom, right - r, bottom);
    for path in [top.finish(), end.finish()].into_iter().flatten() {
        pixmap.stroke_path(&path, &paint(colour), &stroke, Transform::identity(), None);
    }
}

/// The width of the name above the value of a field of a dial, and of the line between − and + of a dial.
/// (The name at the top stands clear of the upper left bracket from x 20; the line at the bottom clear of the one
/// at the lower right, up to x 175.)
const FIELD_NAME_WIDTH: f32 = 160.0;
const FIELD_LINE_WIDTH: f32 = 150.0;
const DIAL_TEXT_WIDTH: f32 = 120.0;
/// The middle of the name at the top of a field.
const NAME_Y: f32 = 16.0;
/// The smallest writing of a field of a dial, and the smallest where nothing else fits.
const FIELD_MIN: f32 = 18.0;
const FIELD_HARD_MIN: f32 = 16.0;
/// The width of the value in the field of a dial, and the size it starts at where one line stands below it.
const DIAL_VALUE_WIDTH: f32 = 170.0;
const DIAL_VALUE_START: f32 = 32.0;

/// Whether the name of a game action stands whole on a key, with a state line below it or not: cut with „…“ in
/// neither layout.
pub fn stands_whole(label: &str) -> bool {
    let cut = |(lines, _): (Vec<String>, f32)| lines.iter().any(|l| l.contains('…'));
    !cut(state_name(label, style().font_game)) && !cut(plain_name(label, style().font_game))
}

/// Whether a name stands whole on a key with a state below it and at the top of the field of a dial, without „…“.
#[cfg(test)]
pub(crate) fn name_fits(label: &str) -> bool {
    let (lines, _) = state_name(label, style().font);
    let (field, _) = fitted_line(&label.to_uppercase(), FIELD_NAME_WIDTH, 22.0);
    !lines.iter().any(|l| l.contains('…')) && !field.contains('…')
}

/// One line of a field of a dial: `start` pixels down to 18, then down to 16, and last cut with „…“ at 16, never
/// written past `width`.
fn fitted_line(text: &str, width: f32, start: f32) -> (String, f32) {
    let size = fitting(text, width, start, FIELD_MIN).or_else(|| fitting(text, width, FIELD_MIN - 0.5, FIELD_HARD_MIN));
    match size {
        Some(size) => (text.to_string(), size),
        None => (shortened(text, FIELD_HARD_MIN, width), FIELD_HARD_MIN),
    }
}

/// The text of a field in one line or, where one would stand smaller than 18 pixels, in two lines of 18 (each as wide
/// as `two_width`), else as [`fitted_line`] with the sizes below 18; the size comes with the lines.
fn field_lines(text: &str, width: f32, start: f32, two_width: f32) -> (Vec<String>, f32) {
    if let Some(size) = fitting(text, width, start, FIELD_MIN) {
        return (vec![text.to_string()], size);
    }
    if let Some(two) = split_within(text, FIELD_MIN, FIELD_MIN, two_width) {
        return two;
    }
    if let Some(size) = fitting(text, width, FIELD_MIN - 0.5, FIELD_HARD_MIN) {
        return (vec![text.to_string()], size);
    }
    split_within(text, FIELD_MIN - 0.5, FIELD_HARD_MIN, two_width)
        .unwrap_or_else(|| (vec![shortened(text, FIELD_HARD_MIN, width)], FIELD_HARD_MIN))
}

/// A place name for the state line of a key: whole where it stands in one line at the smallest size, else cut in the
/// middle ([`versekit_core::text::middle_cut`]) so that its last word stays.
pub fn place_on_key(place: &str) -> String {
    let w = &style().state;
    versekit_core::text::middle_cut(place, &|text| fitting(text, w.state_width, w.state_size, w.state_min).is_some())
}

/// A place name for the value of the info field of a dial, cut in the middle like [`place_on_key`].
pub fn place_on_info(place: &str) -> String {
    versekit_core::text::middle_cut(place, &|text| {
        fitting(text, DIAL_VALUE_WIDTH, DIAL_VALUE_START, FIELD_MIN).is_some()
    })
}

/// A place name for the value beside the symbol of a dial (`compact`: the larger one), cut in the middle.
pub fn place_on_dial(place: &str, compact: bool) -> String {
    let (icon_size, start) = if compact { (26.0, 28.0) } else { (18.0, 22.0) };
    let width = DIAL_TEXT_WIDTH - icon_size - 6.0;
    versekit_core::text::middle_cut(place, &|text| fitting(text, width, start, FIELD_MIN).is_some())
}

/// The size from `start` down to `smallest` at which `text` fits into `width`; `None` when it does not.
fn fitting(text: &str, width: f32, start: f32, smallest: f32) -> Option<f32> {
    let mut size = start;
    while size >= smallest {
        if line_width(text, size) <= width {
            return Some(size);
        }
        size -= 0.5;
    }
    None
}

/// The field of a dial as PNG: with its name (the standard) or compact; − left and + right on one height, the ring
/// below, the value or the symbol between them, nothing made up where no value comes.
#[cfg(test)]
pub fn dial_png(look: &crate::render::DialLook) -> Vec<u8> {
    dial_png_in(look, &KeyColours::default())
}

/// The share (0 to 1) a value of a dial states in per cent (`41 %`); `None` for any other text.
fn percent_share(value: &str) -> Option<f32> {
    let number = value.trim().strip_suffix('%')?.trim().replace(',', ".");
    number.parse::<f32>().ok().filter(|n| n.is_finite()).map(|n| (n / 100.0).clamp(0.0, 1.0))
}

/// The field of a dial as PNG, in the colours the player chose: a stripe at the left, the name small at the top, the
/// value large between − and +, and below it a bar where the value is a share or the game says on or off; nothing
/// made up where no value comes.
pub fn dial_png_in(look: &crate::render::DialLook, colours: &KeyColours) -> Vec<u8> {
    let s = style();
    let Some(mut pixmap) = Pixmap::new(DIAL_WIDTH, DIAL_HEIGHT) else { return Vec::new() };
    pixmap.fill(tiny_skia::Color::from_rgba8(value_key::GROUND.r, value_key::GROUND.g, value_key::GROUND.b, 255));
    let k = colours.resolve(look.colour);
    let white = s.colour("weiss");
    let motion = look.motion;
    let card = value_key::CARD;
    if let Some(shape) = rounded(3.0, 3.0, DIAL_WIDTH as f32 - 6.0, DIAL_HEIGHT as f32 - 6.0, 12.0) {
        pixmap.fill_path(&shape, &paint(card), FillRule::Winding, Transform::identity(), None);
    }
    panel::stripe(&mut pixmap, k);
    // The name at the top: with the power symbol before it on a dial of the power of the ship.
    let mut title_left = 20.0;
    if look.energy {
        let colour = match look.on {
            Some(true) => colours.on(look.colour),
            Some(false) => white,
            None => k,
        };
        symbol_at(&mut pixmap, "power", colour, 15.0, 27.0, 15.0);
        title_left = 38.0;
    }
    if !look.compact {
        let (name, size) = match fitting(&look.label, 176.0 - title_left, 14.0, 13.0) {
            Some(size) => (look.label.clone(), size),
            None => (shortened(&look.label, 13.0, 176.0 - title_left), 13.0),
        };
        line_at(&mut pixmap, &name, size, title_left + line_width(&name, size) / 2.0, 15.0, k);
    }
    let sign_y = if look.compact { 42.0 } else { 46.0 };
    let width = 108.0;
    if let Some(warning) = &look.warning {
        let (lines, size) = field_lines(warning, width, 24.0, width);
        if let [first, second] = &lines[..] {
            line_at(&mut pixmap, first, size, 100.0, sign_y - 9.0, s.colour("warnung"));
            line_at(&mut pixmap, second, size, 100.0, sign_y + 9.0, s.colour("warnung"));
        } else {
            line_at(&mut pixmap, &lines[0], size, 100.0, sign_y, s.colour("warnung"));
        }
    } else if let Some(value) = &look.value {
        let start = if look.compact { 40.0 } else { 36.0 };
        let (value, size) = fitted_line(value, width, start);
        let colour = if motion.pulse > 0.0 { mixed(k, white, 0.5 + 0.5 * f64::from(motion.pulse)) } else { white };
        line_at(&mut pixmap, &value, size, 100.0, sign_y + 1.0, colour);
    } else {
        symbol_at(&mut pixmap, look.icon, k, if look.compact { 40.0 } else { 30.0 }, 100.0, sign_y);
    }
    // The bar below: the share the value states, else full or dimmed by what the game says; a dangerous press held
    // down fills it from the left in the colour of warnings.
    let share = look.value.as_deref().and_then(percent_share).or(match look.on {
        Some(true) => Some(1.0),
        Some(false) => Some(0.0),
        None => None,
    });
    let (left, right, y, thick) = (30.0, 170.0, 78.0, 9.0);
    if share.is_some() || look.hold.is_some() {
        if let Some(track) = rounded(left, y - thick / 2.0, right - left, thick, thick / 2.0) {
            pixmap.fill_path(&track, &paint(mixed(k, card, 0.2)), FillRule::Winding, Transform::identity(), None);
        }
        let (fraction, colour) = match look.hold {
            Some(held) => (held.clamp(0.0, 1.0), s.colour("warnung")),
            None => (share.unwrap_or(0.0), k),
        };
        if fraction > 0.0
            && let Some(part) =
                rounded(left, y - thick / 2.0, ((right - left) * fraction).max(thick), thick, thick / 2.0)
        {
            pixmap.fill_path(&part, &paint(colour), FillRule::Winding, Transform::identity(), None);
        }
    }
    // − and +: lit by the turn.
    let light = mixed(k, white, 0.65);
    let lit = |side: i8| if motion.turn == side { mixed(light, k, f64::from(motion.glow)) } else { k };
    let half = 10.0;
    stroke_line(&mut pixmap, (MINUS_X - half, sign_y), (MINUS_X + half, sign_y), 5.0, lit(-1));
    stroke_line(&mut pixmap, (PLUS_X - half, sign_y), (PLUS_X + half, sign_y), 5.0, lit(1));
    stroke_line(&mut pixmap, (PLUS_X, sign_y - half), (PLUS_X, sign_y + half), 5.0, lit(1));
    pixmap.encode_png().unwrap_or_default()
}

/// An info dial as PNG: the name above in capitals with its glow, the value large in white, the line below in the
/// colour of its tone; the small corner brackets in the colour of the dial.
#[cfg(test)]
pub fn info_png(look: &crate::render::InfoLook) -> Vec<u8> {
    info_png_in(look, &KeyColours::default())
}

/// The card of an info dial: left, top, width and height, in pixels of the field.
const INFO_CARD: (f32, f32, f32, f32) = (3.0, 3.0, DIAL_WIDTH as f32 - 6.0, DIAL_HEIGHT as f32 - 6.0);
/// The bar of an info dial: its left and right end and its height, in pixels of the field.
const INFO_BAR: (f32, f32, f32) = (30.0, 170.0, 82.0);
/// The thickness of the bar of an info dial, in pixels of the field.
const INFO_BAR_THICK: f32 = 6.0;

/// The notch that marks a value at `at` per cent on a bar from `left` to `right` at height `y`, `thick` pixels: its x,
/// its top and bottom end and its width, in pixels of the field.
fn notch((left, right, y): (f32, f32, f32), thick: f32, at: u8) -> (f32, f32, f32, f32) {
    let reach = thick + 2.0;
    (left + (right - left) * f32::from(at.min(100)) / 100.0, y - reach, y + reach, thick * 5.0 / 6.0)
}

/// The notch that marks a value on the scale of an info dial at `at` per cent.
#[cfg(test)]
fn scale_notch(at: u8) -> (f32, f32, f32, f32) {
    notch(INFO_BAR, INFO_BAR_THICK, at)
}

/// An info dial as PNG, in the colours the player chose.
pub fn info_png_in(look: &crate::render::InfoLook, colours: &KeyColours) -> Vec<u8> {
    let s = style();
    let (card_left, card_top, card_width, card_height) = INFO_CARD;
    let Some(mut pixmap) = Pixmap::new(DIAL_WIDTH, DIAL_HEIGHT) else { return Vec::new() };
    pixmap.fill(tiny_skia::Color::from_rgba8(s.ground.r, s.ground.g, s.ground.b, 255));
    if let Some(shape) = rounded(card_left, card_top, card_width, card_height, 12.0) {
        pixmap.fill_path(&shape, &paint(s.card), FillRule::Winding, Transform::identity(), None);
    }
    let k = colours.resolve(look.colour);
    let white = s.colour("weiss");
    let (name, size) = fitted_line(&look.label.to_uppercase(), FIELD_NAME_WIDTH, 22.0);
    glow(&mut pixmap, &name, size, 100.0, NAME_Y, k, 200.0 / 255.0);
    line_at(&mut pixmap, &name, size, 100.0, NAME_Y, mixed(white, k, 0.88));
    let line_colour = match look.tone {
        crate::render::Tone::Accent => k,
        crate::render::Tone::Warning => s.colour("warnung"),
        crate::render::Tone::Error => s.colour("fehler"),
        crate::render::Tone::Muted => s.colour("gedaempft"),
    };
    // The line below the value (one line of 20 pixels, or two of 18 where it is long, and then the value stands
    // smaller and higher); the bar of a share instead of it.
    let (lines, line_size) = match look.share {
        Some(_) => (Vec::new(), 0.0),
        None => field_lines(&look.line, FIELD_LINE_WIDTH, 20.0, FIELD_LINE_WIDTH),
    };
    let two = lines.len() == 2;
    let (value_start, value_y) = if two { (24.0, 43.0) } else { (32.0, 50.0) };
    let (value, value_size) = fitted_line(&look.value, DIAL_VALUE_WIDTH, value_start);
    line_at(&mut pixmap, &value, value_size, 100.0, value_y, white);
    match &look.share {
        Some(bar) => draw_bar(&mut pixmap, bar, INFO_BAR, INFO_BAR_THICK, line_colour),
        None if two => {
            line_at(&mut pixmap, &lines[0], line_size, 100.0, 69.0, line_colour);
            line_at(&mut pixmap, &lines[1], line_size, 100.0, 87.0, line_colour);
        }
        None => line_at(&mut pixmap, &lines[0], line_size, 100.0, 80.0, line_colour),
    }
    dial_brackets(&mut pixmap, k);
    pixmap.encode_png().unwrap_or_default()
}

/// A bar of a value from `left` to `right` at height `y`, `thick` pixels: a share as the empty track and the part
/// filled in the colour of its level (`plain` where it has none), or a colour scale in short pieces with a white notch
/// across it at the mark.
fn draw_bar(
    pixmap: &mut Pixmap,
    bar: &crate::render::Bar,
    (left, right, y): (f32, f32, f32),
    thick: f32,
    plain: Color,
) {
    let s = style();
    let along = |percent: u8| left + (right - left) * f32::from(percent.min(100)) / 100.0;
    match &*warnings_apart(bar, plain) {
        crate::render::Bar::Fill { percent, colour } => {
            stroke_line(pixmap, (left, y), (right, y), thick, s.colour("gedaempft"));
            let fill = colour.map_or_else(|| good(plain), |name| s.colour(name));
            if *percent > 0 {
                stroke_line(pixmap, (left, y), (along(*percent).max(left + 1.0), y), thick, fill);
            }
        }
        crate::render::Bar::Scale { at, stops } => {
            let pieces = 28;
            for i in 0..pieces {
                let middle = (i as f32 + 0.5) / pieces as f32 * 100.0;
                let colour = scale_colour(stops, middle);
                let from = left + (right - left) * i as f32 / pieces as f32;
                let to = left + (right - left) * (i + 1) as f32 / pieces as f32;
                stroke_line(pixmap, (from, y), (to, y), thick, colour);
            }
            let (x, top, bottom, width) = notch((left, right, y), thick, *at);
            stroke_line(pixmap, (x, top), (x, bottom), width, s.card);
            stroke_line(pixmap, (x, top + 1.0), (x, bottom - 1.0), thick / 2.0, s.colour("weiss"));
        }
    }
}

/// The colour of a scale at `place` (0 to 100): mixed between the stops before and after it.
fn scale_colour(stops: &[(u8, &'static str)], place: f32) -> Color {
    let s = style();
    let before = stops.iter().rev().find(|(p, _)| f32::from(*p) <= place).or(stops.first());
    let after = stops.iter().find(|(p, _)| f32::from(*p) >= place).or(stops.last());
    match (before, after) {
        (Some((pa, a)), Some((pb, b))) if pb > pa => {
            let share = (place - f32::from(*pa)) / f32::from(pb - pa);
            mixed(s.colour(b), s.colour(a), f64::from(share))
        }
        (Some((_, a)), _) => s.colour(a),
        _ => s.colour("gedaempft"),
    }
}

/// The colour of a value that is well on a key drawn in `plain`: `plain` itself where it stands clearly apart from the
/// yellow, the orange and the red of the warnings, else the green of VerseKit.
pub fn good(plain: Color) -> Color {
    let s = style();
    let warnings = ["gelb", "orange", "rot", "warnung", "fehler"].map(|name| s.colour(name));
    if plain.apart_from(&warnings) { plain } else { s.colour("gruen") }
}

/// Beside the main colour amber, itself an orange, a level or scale stop in orange is drawn in yellow.
fn warnings_apart(bar: &crate::render::Bar, plain: Color) -> Cow<'_, crate::render::Bar> {
    if Some(plain) != Color::parse(crate::draft::AMBER) {
        return Cow::Borrowed(bar);
    }
    let apart = |name: &'static str| if name == "orange" { "gelb" } else { name };
    Cow::Owned(match bar {
        crate::render::Bar::Fill { percent, colour } => {
            crate::render::Bar::Fill { percent: *percent, colour: colour.map(apart) }
        }
        crate::render::Bar::Scale { at, stops } => crate::render::Bar::Scale {
            at: *at,
            stops: stops.iter().map(|(place, name)| (*place, apart(name))).collect(),
        },
    })
}

/// The colour a value stands in by its bar: the colour of the level of a supply ([`good`] of `plain` while well), or
/// the colour of the scale under the mark. The colours of the levels stay whatever colours the player chose for the keys.
fn bar_colour(bar: &crate::render::Bar, plain: Color) -> Color {
    match &*warnings_apart(bar, plain) {
        crate::render::Bar::Fill { colour, .. } => colour.map_or_else(|| good(plain), |name| style().colour(name)),
        crate::render::Bar::Scale { at, stops } => scale_colour(stops, f32::from(*at)),
    }
}

/// Where the bar of a key "Telemetriewert" stands on 144: left, right, height, and its thickness; below the value,
/// clear of the bracket bottom right.
pub const KEY_BAR: (f32, f32, f32, f32) = (40.0, 104.0, 125.0, 4.0);

/// `text` cut at the end so it fits into `width` at `size`, with „…“ where something was cut.
fn shortened(text: &str, size: f32, width: f32) -> String {
    if line_width(text, size) <= width {
        return text.to_string();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() && line_width(&format!("{}…", chars.iter().collect::<String>()), size) > width {
        chars.pop();
    }
    format!("{}…", chars.iter().collect::<String>().trim_end())
}

/// `text` in at most two lines of `width` at `size`: as many words as fit on the first, the rest on the second,
/// cut with „…“ where it does not fit.
pub fn two_lines(text: &str, size: f32, width: f32) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut first = String::new();
    let mut used = 0;
    for word in &words {
        let next = if first.is_empty() { (*word).to_string() } else { format!("{first} {word}") };
        if line_width(&next, size) > width {
            break;
        }
        first = next;
        used += 1;
    }
    if used == 0 {
        return vec![shortened(text, size, width)];
    }
    let rest = words[used..].join(" ");
    if rest.is_empty() { vec![first] } else { vec![first, shortened(&rest, size, width)] }
}

/// The objective field of a dial as PNG: the head with its symbol, a line, the objective in two lines at most, and
/// below how far the contract is; all in the green of VerseKit.
#[cfg(test)]
pub fn objective_png(look: &crate::render::ObjectiveLook) -> Vec<u8> {
    objective_png_in(look, &KeyColours::default())
}

/// The objective field of a dial as PNG, in the colour the player chose for the green of VerseKit; its writing in that
/// colour lifted as far as text needs.
pub fn objective_png_in(look: &crate::render::ObjectiveLook, colours: &KeyColours) -> Vec<u8> {
    let s = style();
    let Some(mut pixmap) = Pixmap::new(DIAL_WIDTH, DIAL_HEIGHT) else { return Vec::new() };
    pixmap.fill(tiny_skia::Color::from_rgba8(s.ground.r, s.ground.g, s.ground.b, 255));
    if let Some(shape) = rounded(3.0, 3.0, DIAL_WIDTH as f32 - 6.0, DIAL_HEIGHT as f32 - 6.0, 12.0) {
        pixmap.fill_path(&shape, &paint(s.card), FillRule::Winding, Transform::identity(), None);
    }
    let k = readable_by(colours.resolve("gruen"), s.card, TEXT_CONTRAST);
    let white = s.colour("weiss");
    symbol_at(&mut pixmap, "clipboard-list", k, 20.0, 46.0, 17.0);
    let (head, head_size) = fitted_line(&look.head, 120.0, 22.0);
    line_at(&mut pixmap, &head, head_size, 60.0 + line_width(&head, head_size) / 2.0, 18.0, k);
    stroke_line(&mut pixmap, (16.0, 31.0), (184.0, 31.0), 2.0, mixed(k, s.card, 0.6));
    // The objective in one or two lines of 18 pixels; down to 16 only where two lines of 18 do not hold it, and cut
    // with „…“ last.
    let fits = |lines: &[String]| lines.last().is_some_and(|l| !l.ends_with('…')) || look.text.ends_with('…');
    let (lines, size) = [18.0, 17.5, 17.0, 16.5, 16.0]
        .into_iter()
        .map(|size| (two_lines(&look.text, size, 170.0), size))
        .find(|(lines, _)| fits(lines))
        .unwrap_or_else(|| (two_lines(&look.text, FIELD_HARD_MIN, 170.0), FIELD_HARD_MIN));
    let tops: &[f32] = match (lines.len(), look.stand.is_some()) {
        (1, false) => &[56.0],
        (1, true) => &[52.0],
        _ => &[47.0, 66.0],
    };
    for (text, middle) in lines.iter().zip(tops) {
        line_at(&mut pixmap, text, size, 100.0, *middle, white);
    }
    if let Some(stand) = &look.stand {
        line_at(&mut pixmap, stand, 18.0, 100.0, 84.0, k);
    }
    dial_brackets(&mut pixmap, k);
    pixmap.encode_png().unwrap_or_default()
}

/// The picture as the data address `setImage` takes.
pub fn data_url(png: &[u8]) -> String {
    use base64::Engine;
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
}

/// The picture as greys of the same luminance: what someone sees who cannot tell colours.
#[cfg(test)]
pub fn grey(png: &[u8]) -> Vec<u8> {
    let picture = image::load_from_memory(png).expect("png").to_rgba8();
    picture
        .pixels()
        .map(|p| (0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2])).round() as u8)
        .collect()
}

/// The box of the drawn pixels inside `x` × `y` of a key picture scaled to 144: (width, height). A pixel is drawn
/// when its luminance stands well apart from that of the card, whatever its colour, dimmed or not.
#[cfg(test)]
pub fn drawn_box(png: &[u8], x: std::ops::Range<u32>, y: std::ops::Range<u32>) -> (u32, u32) {
    let (w, h, _) = drawn_box_at(png, x, y);
    (w, h)
}

/// Inside the card, clear of both corner brackets: the place of the symbol, and that of the writing.
#[cfg(test)]
pub const SYMBOL_PLACE: (std::ops::Range<u32>, std::ops::Range<u32>) = (40..104, 12..62);
#[cfg(test)]
pub const WRITING_PLACE: (std::ops::Range<u32>, std::ops::Range<u32>) = (14..106, 62..124);

/// As [`drawn_box`], with the top of the box.
#[cfg(test)]
pub fn drawn_box_at(png: &[u8], x: std::ops::Range<u32>, y: std::ops::Range<u32>) -> (u32, u32, u32) {
    let picture = image::load_from_memory(png).expect("png").to_rgba8();
    let picture = image::imageops::resize(&picture, 144, 144, image::imageops::FilterType::Triangle);
    let lum = |p: &image::Rgba<u8>| 0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2]);
    let card = lum(picture.get_pixel(72, 125));
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for py in y.clone() {
        for px in x.clone() {
            if (lum(picture.get_pixel(px, py)) - card).abs() > 60.0 {
                (x0, y0, x1, y1) = (x0.min(px), y0.min(py), x1.max(px), y1.max(py));
            }
        }
    }
    if x1 < x0 { (0, 0, 0) } else { (x1 - x0 + 1, y1 - y0 + 1, y0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Badge;

    /// A model picture of the profiles (`streamdeck-plugin/vorlagen`, drawn by the profile repository): what the
    /// plugin must look like.
    fn template(name: &str) -> Vec<u8> {
        std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/vorlagen").join(name),
        )
        .expect("model picture")
    }

    /// A key of the profiles with a state, the model of the keys with a state.
    fn model() -> Vec<u8> {
        template("taste-mit-zustand.png")
    }

    fn hangar() -> Vec<u8> {
        let look = Look {
            icon: crate::plugin::page_icon("hf_hangar"),
            icon_tone: Tone::Accent,
            label: "Mein Hangar".into(),
            badge: None,
            colour: None,
            hold: None,
        };
        png(&look, Action::Page)
    }

    #[test]
    fn a_page_key_is_drawn_as_the_page_key_of_the_profiles_in_its_own_colour() {
        let (ours, theirs) = (hangar(), template("start-seite-hangar-de.png"));
        // The symbol is 44 pixels, smaller than the 52 of the profile pictures (a Stream Deck XL owner found the
        // writing small; the room goes to the writing): at most 14 pixels smaller, never larger. The name stands as
        // large as on the game keys (see the test of the names), larger than in the model picture, so only the rows
        // above it are measured.
        let (sw, sh, _) = drawn_box_at(&ours, SYMBOL_X, OUR_SYMBOL_Y);
        let (mw, mh, _) = drawn_box_at(&theirs, SYMBOL_X, SYMBOL_Y.start..72);
        assert!(sw <= mw && sh <= mh && mw - sw <= 14 && mh - sh <= 14, "symbol {sw}×{sh}, profile {mw}×{mh}");
        let (_, th, _) = drawn_box_at(&ours, LINE_X, 72..120);
        let (_, mth, _) = drawn_box_at(&theirs, LINE_X, 72..120);
        assert!(th > mth, "the name larger than in the model picture: {th} high, profile {mth}");
        // The bracket in magenta, as the profile; the colour of the page keys, not the green.
        let a = image::load_from_memory(&ours).expect("ours").to_rgba8();
        let b = image::load_from_memory(&theirs).expect("theirs").to_rgba8();
        let (p, q) = (a.get_pixel(BRACKET.0, BRACKET.1), b.get_pixel(BRACKET.0, BRACKET.1));
        assert!((0..3).all(|i| p[i].abs_diff(q[i]) <= 24), "bracket {:?}, profile {:?}", p.0, q.0);
        assert_eq!(style().colour_of(Action::Page).to_hex(), "#e040fb");
        assert_eq!(style().writing_of(Action::Page).to_hex(), "#ffffff", "the name white on a page key");
    }

    fn state_key() -> Vec<u8> {
        let look = Look {
            icon: Action::Overlay.icon(),
            icon_tone: Tone::Accent,
            label: "Overlay an/aus".into(),
            badge: None,
            colour: None,
            hold: None,
        };
        png(&look, Action::Overlay)
    }

    /// The middle of the top left bracket, on the quarter circle (old and new brackets share it).
    const BRACKET: (u32, u32) = (17, 17);

    #[test]
    fn the_brackets_are_the_small_quarter_circles_without_legs() {
        let a = image::load_from_memory(&state_key()).expect("ours").to_rgba8();
        let card = style().card;
        let is_card = |x: u32, y: u32| {
            let p = a.get_pixel(x, y);
            p[0].abs_diff(card.r) <= 6 && p[1].abs_diff(card.g) <= 6 && p[2].abs_diff(card.b) <= 6
        };
        assert!(!is_card(BRACKET.0, BRACKET.1), "the quarter circle is drawn");
        // Where the legs of the old brackets ran (x 12, y 34; x 34, y 12; and the same at the bottom right): card.
        for (x, y) in [(12, 34), (34, 12), (132, 110), (110, 132)] {
            assert!(is_card(x, y), "no leg at {x},{y}");
        }
    }

    // Inside the card, clear of both corner brackets.
    const SYMBOL_X: std::ops::Range<u32> = 40..104;
    const SYMBOL_Y: std::ops::Range<u32> = 20..80;
    const LINE_X: std::ops::Range<u32> = 14..130;
    const LINE_Y: std::ops::Range<u32> = 79..98;
    /// Where the plugin draws the symbol and the first line of a name in two lines (the profile pictures draw the
    /// symbol of 52 pixels lower and the writing of 18 pixels one line lower: [`SYMBOL_Y`], [`LINE_Y`]).
    const OUR_SYMBOL_Y: std::ops::Range<u32> = 10..62;
    const OUR_LINE_Y: std::ops::Range<u32> = 62..92;

    #[test]
    fn the_symbol_is_a_little_smaller_and_the_writing_clearly_larger_than_on_the_keys_of_the_profile() {
        let (ours, theirs) = (state_key(), model());
        let (sw, sh, _) = drawn_box_at(&ours, SYMBOL_X, OUR_SYMBOL_Y);
        let (mw, mh, _) = drawn_box_at(&theirs, SYMBOL_X, SYMBOL_Y);
        assert!(sw <= mw && sh <= mh && mw - sw <= 14 && mh - sh <= 14, "symbol {sw}×{sh}, profile {mw}×{mh}");
        assert!(sh >= 30, "a symbol of about 44 pixels: {sh}");
        let (_, th) = drawn_box(&ours, LINE_X, OUR_LINE_Y);
        let (_, mth) = drawn_box(&theirs, LINE_X, LINE_Y);
        assert!(th >= mth + 2, "first line {th} high, profile {mth}");
        assert!(th >= 15, "letters of about 22 pixels: {th}");
        assert_eq!(
            (style().symbol, style().font, style().font_min),
            (44.0, 22.0, 18.0),
            "the measures of the house style"
        );
    }

    #[test]
    fn the_card_brackets_and_colours_are_those_of_the_profile() {
        let (ours, theirs) = (state_key(), model());
        let a = image::load_from_memory(&ours).expect("ours").to_rgba8();
        let b = image::load_from_memory(&theirs).expect("theirs").to_rgba8();
        let b = image::imageops::resize(&b, 144, 144, image::imageops::FilterType::Triangle);
        // The ground, the card and the middle of the bracket's quarter circle.
        for (x, y) in [(2, 2), (72, 125), BRACKET] {
            let (p, q) = (a.get_pixel(x, y), b.get_pixel(x, y));
            let gap = (0..3).map(|i| p[i].abs_diff(q[i])).max().unwrap_or(0);
            assert!(gap <= 24, "at {x},{y}: {:?} against the profile {:?}", p.0, q.0);
        }
    }

    #[test]
    fn a_state_stands_as_a_word_on_the_second_line() {
        let off = Look {
            icon: "footprints",
            icon_tone: Tone::Accent,
            label: "Scanner".into(),
            badge: Some(Badge { word: "AUS".into(), filled: false, tone: Tone::Muted }),
            colour: None,
            hold: None,
        };
        let on = Look { badge: Some(Badge { word: "AN".into(), filled: true, tone: Tone::Accent }), ..off.clone() };
        assert_ne!(grey(&png(&off, Action::MiningScanner)), grey(&png(&on, Action::MiningScanner)));
        let (_, second) = drawn_box(&png(&on, Action::MiningScanner), 14..106, 100..120);
        assert!(second >= 10, "the word stands on the second line: {second}");
    }

    /// A game action key of the profiles: short name, own symbol, colour of its category, the binding below.
    fn short_key(label: &str, colour: Option<&'static str>) -> Vec<u8> {
        let look = Look {
            icon: "crosshair",
            icon_tone: Tone::Accent,
            label: label.into(),
            badge: Some(Badge { word: "Alt rechts + T".into(), filled: false, tone: Tone::Muted }),
            colour,
            hold: None,
        };
        png(&look, Action::GameAction)
    }

    #[test]
    fn a_game_action_key_takes_the_colour_it_names_with_white_writing_and_a_larger_name() {
        let s = style();
        let ours = image::load_from_memory(&short_key("Fadenkreuz", Some("orange"))).expect("png").to_rgba8();
        let p = ours.get_pixel(BRACKET.0, BRACKET.1);
        let orange = s.colour("orange");
        assert!(
            p[0].abs_diff(orange.r) <= 24 && p[1].abs_diff(orange.g) <= 24 && p[2].abs_diff(orange.b) <= 24,
            "bracket {:?}",
            p.0
        );
        assert_ne!(
            grey(&short_key("Fadenkreuz", Some("orange"))),
            grey(&short_key("Fadenkreuz", None)),
            "the colour shows"
        );
        // A short name stands in 20 pixels or more: wider than it would be in the 18 of the smallest writing.
        let (wide, _) = drawn_box(&short_key("Fadenkreuz", Some("orange")), LINE_X, 66..92);
        assert!(wide as f32 > line_width("Fadenkreuz", s.font_min) + 2.0, "name {wide} wide");
        // Without a state below it, too.
        let alone = Look {
            icon: "crosshair",
            icon_tone: Tone::Accent,
            label: "Fadenkreuz".into(),
            badge: None,
            colour: Some("orange"),
            hold: None,
        };
        let (alone_wide, _) = drawn_box(&png(&alone, Action::GameAction), LINE_X, 80..106);
        assert!(alone_wide as f32 > line_width("Fadenkreuz", s.font_min) + 2.0, "name alone {alone_wide} wide");
        assert_eq!(s.font_game, 24.0);
        // The state below stays readable: never smaller than the smallest writing of the house style.
        let w = &s.state;
        assert!(fitting("Alt rechts + T", w.state_width, w.state_size, w.state_min).is_some());
        // Only the colours of the categories are colours of a key.
        assert_eq!(s.key_colour("orange"), Some("orange"));
        for word in ["warnung", "fehler", "weiss", "gedaempft", "lila", ""] {
            assert_eq!(s.key_colour(word), None, "{word}");
        }
        for colour in KEY_COLOURS {
            assert!(s.key_colour(colour).is_some(), "{colour} missing in hausstil.json");
        }
    }

    #[test]
    fn beside_the_main_colour_amber_no_warning_looks_like_it() {
        use crate::render::Bar;
        let amber = hex(crate::draft::AMBER);
        let s = style();
        let low = Bar::Fill { percent: 15, colour: Some("orange") };
        assert_eq!(bar_colour(&low, amber), s.colour("gelb"));
        assert_eq!(bar_colour(&Bar::Fill { percent: 8, colour: Some("rot") }, amber), s.colour("rot"), "red stays");
        let scale = Bar::Scale { at: 50, stops: vec![(0, "orange"), (100, "orange")] };
        assert_eq!(bar_colour(&scale, amber), s.colour("gelb"));
        assert_eq!(bar_colour(&low, hex("#9ce430")), s.colour("orange"), "another main colour keeps the orange");
        // The pictures of the draft: orange turns yellow even where they do not use the main colour.
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8" fill="{}"/></svg>"#,
            crate::draft::O
        );
        let dot = |main: &str| {
            let png = crate::draft::png(&svg, main, 8, 8);
            let pixel = image::load_from_memory(&png).expect("png").to_rgb8().get_pixel(4, 4).0;
            Color { r: pixel[0], g: pixel[1], b: pixel[2] }
        };
        assert_eq!(dot(crate::draft::AMBER), hex("#ffe14d"));
        assert_eq!(dot("#9ce430"), hex(crate::draft::O));
    }

    fn hex(text: &str) -> Color {
        Color::parse(text).expect("colour")
    }

    /// A game action key of `category` with a state below it, in `colours`.
    fn key_in(category: &'static str, colours: &KeyColours) -> Vec<u8> {
        let look = Look {
            icon: "crosshair",
            icon_tone: Tone::Accent,
            label: "Fadenkreuz".into(),
            badge: Some(Badge { word: "Alt + T".into(), filled: false, tone: Tone::Muted }),
            colour: Some(category),
            hold: None,
        };
        png_in(&look, Action::GameAction, colours)
    }

    /// The pixel of the top left bracket of a key picture.
    fn bracket_of(png: &[u8]) -> Color {
        let p = *image::load_from_memory(png).expect("png").to_rgba8().get_pixel(BRACKET.0, BRACKET.1);
        Color { r: p[0], g: p[1], b: p[2] }
    }

    fn close(a: Color, b: Color) -> bool {
        a.r.abs_diff(b.r) <= 24 && a.g.abs_diff(b.g) <= 24 && a.b.abs_diff(b.b) <= 24
    }

    /// How many pixels inside `x` × `y` of a picture stand close to `colour`.
    fn pixels_near(png: &[u8], colour: Color, x: std::ops::Range<u32>, y: std::ops::Range<u32>) -> usize {
        let picture = image::load_from_memory(png).expect("png").to_rgba8();
        y.flat_map(|py| x.clone().map(move |px| (px, py)))
            .filter(|(px, py)| {
                let p = picture.get_pixel(*px, *py);
                p[0].abs_diff(colour.r) <= 30 && p[1].abs_diff(colour.g) <= 30 && p[2].abs_diff(colour.b) <= 30
            })
            .count()
    }

    #[test]
    fn one_colour_for_all_draws_every_category_in_it_and_the_colour_of_a_key_comes_first() {
        let s = style();
        let blue = hex("#4da3ff");
        let one = KeyColours { scheme: Scheme::One(blue), own: None };
        for category in KEY_COLOURS {
            let colourful = bracket_of(&key_in(category, &KeyColours::default()));
            assert!(close(colourful, s.colour(category)), "{category}: colourful {colourful:?}");
            let blued = bracket_of(&key_in(category, &one));
            assert!(close(blued, blue), "{category}: one colour {blued:?}");
        }
        // The colour of the key itself goes before the scheme, whatever the scheme.
        let pink = hex("#ff6fae");
        for scheme in [Scheme::Categories, Scheme::One(blue)] {
            let own = KeyColours { scheme, own: Some(pink) };
            assert!(close(bracket_of(&key_in("tuerkis", &own)), pink));
        }
        // Per category: the chosen one changes, the others keep the colour of the profiles.
        let white = hex("#ffffff");
        let per = KeyColours { scheme: Scheme::PerCategory([("rot".to_string(), white)].into()), own: None };
        assert!(close(bracket_of(&key_in("rot", &per)), white));
        assert!(close(bracket_of(&key_in("orange", &per)), s.colour("orange")));
        // A key of VerseKit (no category of its own) takes the scheme too.
        let page = Look {
            icon: "layers",
            icon_tone: Tone::Accent,
            label: "Seite".into(),
            badge: None,
            colour: None,
            hold: None,
        };
        assert!(close(bracket_of(&png_in(&page, Action::Page, &one)), blue));
        assert!(close(bracket_of(&png(&page, Action::Page)), s.colour("seite")));
    }

    #[test]
    fn warnings_and_errors_keep_their_colours_under_any_scheme() {
        let s = style();
        for chosen in ["#ffffff", "#4da3ff", "#8b98a5"] {
            let colours = KeyColours { scheme: Scheme::One(hex(chosen)), own: None };
            for (tone, name) in [(Tone::Warning, "warnung"), (Tone::Error, "fehler")] {
                let look = Look {
                    icon: "triangle-alert",
                    icon_tone: tone,
                    label: "Spiel als Admin".into(),
                    badge: Some(Badge { word: "ADMIN".into(), filled: false, tone }),
                    colour: Some("blau"),
                    hold: None,
                };
                let picture = png_in(&look, Action::GameAction, &colours);
                let (sx, sy) = SYMBOL_PLACE;
                assert!(
                    pixels_near(&picture, s.colour(name), sx, sy) > 40,
                    "{chosen}: the symbol in the colour of {name}"
                );
                assert!(
                    pixels_near(&picture, s.colour(name), 14..130, 96..122) > 20,
                    "{chosen}: the word in the colour of {name}"
                );
            }
        }
    }

    /// A supply that is well fills its bar in the colour of the key, unless that colour stands next to a warning: then in
    /// the green of VerseKit; the levels below keep yellow, orange and red.
    #[test]
    fn a_good_value_is_never_drawn_in_a_colour_of_a_warning() {
        let s = style();
        let green = s.colour("gruen");
        let warnings = ["gelb", "orange", "rot", "warnung", "fehler"].map(|n| s.colour(n));
        assert!(green.apart_from(&warnings), "the green of VerseKit stands apart from the warnings");
        for (chosen, keeps) in [
            ("#9ce430", true),
            ("#4da3ff", true),
            ("#ffffff", true),
            ("#ff9a3c", false),
            ("#ffd23f", false),
            ("#ff5a5a", false),
            ("#e77e23", false),
        ] {
            let plain = hex(chosen);
            assert_eq!(good(plain), if keeps { plain } else { green }, "{chosen}");
            let well = crate::render::Bar::Fill { percent: 90, colour: None };
            assert_eq!(bar_colour(&well, plain), good(plain), "{chosen}");
            assert!(good(plain).apart_from(&warnings), "{chosen}");
        }
        let low = crate::render::Bar::Fill { percent: 15, colour: Some("orange") };
        assert_eq!(bar_colour(&low, hex("#ff9a3c")), s.colour("orange"), "a warning keeps its colour");
    }

    #[test]
    fn the_page_switch_key_of_the_page_shown_has_its_bar_in_the_colour_of_the_key_clear_of_the_bracket() {
        let s = style();
        let key = |label: &str| Look {
            icon: "pickaxe",
            icon_tone: Tone::Accent,
            label: label.into(),
            badge: None,
            colour: Some("gruen"),
            hold: None,
        };
        let bar = |png: &[u8], colour: Color| pixels_near(png, colour, 46..98, 121..126);
        let green = s.colour("gruen");
        let colourful = KeyColours::default();
        assert!(
            bar(&png_marked(&key("Bergbau"), Action::PageSwitch, &colourful, true), green) > 150,
            "the bar of the page shown"
        );
        assert_eq!(
            bar(&png_marked(&key("Bergbau"), Action::PageSwitch, &colourful, false), green),
            0,
            "no bar on another page"
        );
        let blue = hex("#4da3ff");
        let one = KeyColours { scheme: Scheme::One(blue), own: None };
        assert!(bar(&png_marked(&key("Bergbau"), Action::PageSwitch, &one, true), blue) > 150, "in the colour chosen");
        // Nothing of the bar reaches the bracket bottom right, and a name in two lines ends above the bar.
        let (x, y, width, height) = HERE_BAR;
        let low = s.size as f32 - s.card_inset - s.bracket_inset - s.bracket_radius - s.bracket_width / 2.0;
        assert!(x + width < low && y + height <= s.size as f32 - s.card_inset, "bar {HERE_BAR:?}, bracket from {low}");
        for label in ["Zu Fuß", "Gesch Turm Links"] {
            let with = png_marked(&key(label), Action::PageSwitch, &colourful, true);
            let without = png_marked(&key(label), Action::PageSwitch, &colourful, false);
            // Between the writing and the bar a gap of the card stays: rows 116 to 119 hold no writing (left of the bracket).
            assert_eq!(
                pixels_near(&with, s.colour("weiss"), 14..112, 116..120) + pixels_near(&with, green, 14..112, 116..120),
                0,
                "{label}"
            );
            assert_ne!(with, without, "{label}");
        }
        // With a warning below the name, no bar.
        let warned = Look {
            badge: Some(Badge { word: "Nicht verbunden".into(), filled: false, tone: Tone::Warning }),
            ..key("Bergbau")
        };
        assert_eq!(bar(&png_marked(&warned, Action::PageSwitch, &colourful, true), green), 0);
    }

    #[test]
    fn a_state_that_is_on_takes_the_colour_chosen_and_stays_green_while_the_key_is_colourful() {
        let s = style();
        let on = Look {
            icon: Action::Overlay.icon(),
            icon_tone: Tone::Accent,
            label: "Overlay".into(),
            badge: Some(Badge { word: "AN".into(), filled: true, tone: Tone::Accent }),
            colour: None,
            hold: None,
        };
        let word = |colours: &KeyColours, colour: Color| {
            pixels_near(&png_in(&on, Action::Overlay, colours), colour, 14..130, 96..122)
        };
        let green = s.colour("gruen");
        let blue = hex("#4da3ff");
        assert!(word(&KeyColours::default(), green) > 20, "colourful: AN in green");
        assert!(word(&KeyColours { scheme: Scheme::One(blue), own: None }, blue) > 20, "one colour: AN in blue");
        assert_eq!(word(&KeyColours { scheme: Scheme::One(blue), own: None }, green), 0, "no green left");
        assert!(
            word(&KeyColours { scheme: Scheme::Categories, own: Some(hex("#ff9a3c")) }, hex("#ff9a3c")) > 20,
            "own colour"
        );
        // Per kind: a kind not chosen keeps the green.
        let per = |name: &str| KeyColours { scheme: Scheme::PerCategory([(name.to_string(), blue)].into()), own: None };
        assert!(word(&per("gruen"), blue) > 20);
        assert!(word(&per("rot"), green) > 20);
        // A dark colour chosen is lifted as far as writing needs.
        assert!(
            KeyColours { scheme: Scheme::One(hex("#202060")), own: None }.on("gruen").contrast(s.card) >= TEXT_CONTRAST
        );
    }

    #[test]
    fn a_dark_colour_is_lifted_until_frame_and_symbol_stand_out_and_a_light_one_keeps_its_writing() {
        let s = style();
        for dark in ["#000000", "#161c28", "#1a1a40", "#0000ff", "#3a2000"] {
            let resolved = KeyColours { scheme: Scheme::One(hex(dark)), own: None }.resolve("gruen");
            assert!(resolved.contrast(s.card) >= LEAST_CONTRAST, "{dark} gives {resolved:?}");
        }
        // The palette and the colours of the profiles stand as they are.
        for (_, colour) in PALETTE {
            assert_eq!(KeyColours { scheme: Scheme::One(hex(colour)), own: None }.resolve("gruen"), hex(colour));
        }
        for category in KEY_COLOURS {
            assert_eq!(KeyColours::default().resolve(category), s.colour(category), "{category}");
        }
        // On a white or yellow key the name stays white on the dark card, far apart from it.
        for light in ["#ffffff", "#ffd23f"] {
            let picture = key_in("rot", &KeyColours { scheme: Scheme::One(hex(light)), own: None });
            assert!(pixels_near(&picture, s.colour("weiss"), LINE_X, 66..96) > 40, "{light}: the name in white");
            assert!(s.colour("weiss").contrast(s.card) >= 4.5);
        }
        // The objective dial writes in the colour chosen, lifted as far as text needs.
        let dark = KeyColours { scheme: Scheme::One(hex("#202060")), own: None };
        let objective = crate::render::ObjectiveLook { head: "AUFTRAG".into(), text: "Gehe".into(), stand: None };
        assert_ne!(objective_png_in(&objective, &dark), objective_png(&objective));
        assert!(readable_by(hex("#202060"), s.card, TEXT_CONTRAST).contrast(s.card) >= TEXT_CONTRAST);
    }

    #[test]
    fn the_dials_take_the_colours_chosen_too() {
        let white = KeyColours { scheme: Scheme::One(hex("#ffffff")), own: None };
        let dial = crate::render::DialLook {
            label: "Schilde".into(),
            icon: "shield",
            colour: "blau",
            value: None,
            on: None,
            warning: None,
            compact: false,
            energy: false,
            motion: crate::render::Motion::default(),
            hold: None,
        };
        assert_eq!(dial_png_in(&dial, &KeyColours::default()), dial_png(&dial), "colourful as before");
        assert!(
            pixels_near(&dial_png_in(&dial, &white), hex("#ffffff"), 4..20, 4..20) > 10,
            "the bracket of the dial in white"
        );
        assert_eq!(pixels_near(&dial_png(&dial), hex("#ffffff"), 4..20, 4..20), 0, "the bracket blue without a choice");
        let info = crate::render::InfoLook {
            label: "Status".into(),
            colour: "gruen",
            value: "Spiel".into(),
            line: "bereit".into(),
            tone: Tone::Accent,
            share: None,
        };
        assert_ne!(info_png_in(&info, &white), info_png(&info));
    }

    /// A sheet to look at: the same keys colourful, in white, in blue and each in a colour of its own, 96 pixels each;
    /// written to the file `VERSEKIT_FARBVERGLEICH` names.
    /// A sheet of telemetry keys for thirst at a good, a yellow, an orange and a red level, one row per colour of the
    /// keys (the colours of the profiles, one orange, one yellow, one red), each key at 144 pixels, written to the file
    /// `VERSEKIT_GUT_GRUEN` names.
    #[test]
    #[ignore = "writes a picture to look at"]
    fn good_green_sheet() {
        let Ok(path) = std::env::var("VERSEKIT_GUT_GRUEN") else { return };
        let levels = [(82, None), (35, Some("gelb")), (18, Some("orange")), (8, Some("rot"))];
        let rows =
            [Scheme::Categories, Scheme::One(hex("#e77e23")), Scheme::One(hex("#ffd23f")), Scheme::One(hex("#ff5a5a"))];
        let (side, gap) = (144u32, 8u32);
        let mut canvas = image::RgbaImage::from_pixel(
            gap + levels.len() as u32 * (side + gap),
            gap + rows.len() as u32 * (side + gap),
            image::Rgba([0x0b, 0x0d, 0x12, 255]),
        );
        for (row, scheme) in rows.iter().enumerate() {
            let colours = KeyColours { scheme: scheme.clone(), own: None };
            for (column, (percent, colour)) in levels.iter().enumerate() {
                let look = Look {
                    icon: "glass-water",
                    icon_tone: Tone::Accent,
                    label: "Durst".into(),
                    badge: Some(Badge { word: format!("{percent} %"), filled: true, tone: Tone::Accent }),
                    colour: None,
                    hold: None,
                };
                let bar = crate::render::Bar::Fill { percent: *percent, colour: *colour };
                let key = image::load_from_memory(&png_gauged(&look, Action::Telemetry, &colours, false, Some(&bar)))
                    .expect("png")
                    .to_rgba8();
                let (x, y) = (gap + column as u32 * (side + gap), gap + row as u32 * (side + gap));
                image::imageops::overlay(&mut canvas, &key, i64::from(x), i64::from(y));
            }
        }
        canvas.save(&path).expect("save");
    }

    #[test]
    #[ignore = "writes a picture to look at"]
    fn colour_comparison_sheet() {
        let Ok(path) = std::env::var("VERSEKIT_FARBVERGLEICH") else { return };
        let game = |label: &str, icon: &'static str, colour: &'static str| {
            (
                Look {
                    icon,
                    icon_tone: Tone::Accent,
                    label: label.into(),
                    badge: None,
                    colour: Some(colour),
                    hold: None,
                },
                Action::GameAction,
            )
        };
        let keys = vec![
            (
                Look {
                    icon: Action::Overlay.icon(),
                    icon_tone: Tone::Accent,
                    label: "Overlay".into(),
                    badge: Some(Badge { word: "AN".into(), filled: true, tone: Tone::Accent }),
                    colour: None,
                    hold: None,
                },
                Action::Overlay,
            ),
            (
                Look {
                    icon: crate::plugin::page_icon("hf_hangar"),
                    icon_tone: Tone::Accent,
                    label: "Mein Hangar".into(),
                    badge: None,
                    colour: None,
                    hold: None,
                },
                Action::Page,
            ),
            game("Scannen", "scan-eye", "tuerkis"),
            game("Raketen +", "package-plus", "rot"),
            game("Schilde", "shield-half", "blau"),
            game("Landen", "plane-landing", "violett"),
            game("Türen", "door-open", "gelb"),
            game("Bergbau", "pickaxe", "pink"),
            game("Winken", "hand", "charakter"),
            (
                Look {
                    icon: "shield-alert",
                    icon_tone: Tone::Warning,
                    label: "Licht".into(),
                    badge: Some(Badge { word: "Spiel als Admin".into(), filled: false, tone: Tone::Warning }),
                    colour: Some("violett"),
                    hold: None,
                },
                Action::GameAction,
            ),
            // Page switch keys: the one of the page shown with its bar, another one without.
            (
                Look {
                    icon: "pickaxe",
                    icon_tone: Tone::Accent,
                    label: "Bergbau".into(),
                    badge: None,
                    colour: Some("gruen"),
                    hold: None,
                },
                Action::PageSwitch,
            ),
            (
                Look {
                    icon: "plane",
                    icon_tone: Tone::Accent,
                    label: "Flug".into(),
                    badge: None,
                    colour: Some("gruen"),
                    hold: None,
                },
                Action::PageSwitch,
            ),
        ];
        let marked = |k: usize| k == keys.len() - 2;
        let one = |c: &str| KeyColours { scheme: Scheme::One(hex(c)), own: None };
        let mixed: Vec<KeyColours> = [
            "#ffffff", "#4da3ff", "#9ce430", "#ff9a3c", "#202060", "#8b98a5", "#ffd23f", "#2fd6c8", "#ff6fae",
            "#b48cff", "#ff5a5a", "#ffffff",
        ]
        .iter()
        .map(|c| KeyColours { scheme: Scheme::Categories, own: Some(hex(c)) })
        .collect();
        let rows: Vec<(&str, Vec<KeyColours>)> = vec![
            ("Bunt", vec![KeyColours::default(); keys.len()]),
            ("Eine Farbe: Weiss", vec![one("#ffffff"); keys.len()]),
            ("Eine Farbe: Blau", vec![one("#4da3ff"); keys.len()]),
            ("Je Taste (5. dunkel #202060)", mixed),
        ];
        let (cell, head, label) = (96u32, 26u32, 4u32);
        let width = cell * keys.len() as u32 + 8;
        let height = rows.len() as u32 * (cell + head) + label;
        let mut sheet = Pixmap::new(width, height).expect("sheet");
        sheet.fill(tiny_skia::Color::from_rgba8(40, 40, 40, 255));
        for (r, (title, colours)) in rows.iter().enumerate() {
            let top = r as u32 * (cell + head);
            line_at(&mut sheet, title, 16.0, 4.0 + line_width(title, 16.0) / 2.0, top as f32 + 14.0, hex("#e8e8e8"));
            for (k, ((look, action), colours)) in keys.iter().zip(colours).enumerate() {
                let picture =
                    image::load_from_memory(&png_marked(look, *action, colours, marked(k))).expect("png").to_rgba8();
                let small = image::imageops::resize(&picture, cell, cell, image::imageops::FilterType::Lanczos3);
                for (x, y, p) in small.enumerate_pixels() {
                    let (px, py) = (4 + k as u32 * cell + x, top + head + y);
                    if let Some(c) = tiny_skia::PremultipliedColorU8::from_rgba(p[0], p[1], p[2], 255) {
                        sheet.pixels_mut()[(py * width + px) as usize] = c;
                    }
                }
            }
        }
        sheet.save_png(&path).expect("write");
    }

    #[test]
    fn the_scheme_is_read_from_the_global_settings_and_the_colour_of_a_key_from_its_settings() {
        use serde_json::json;
        let white = hex("#ffffff");
        assert_eq!(Scheme::from_settings(&json!({})), Scheme::Main, "without a choice: one colour, red kept");
        assert_eq!(Scheme::from_settings(&json!({"farbschema": "bunt", "farbe_alle": "#ffffff"})), Scheme::Categories);
        assert_eq!(Scheme::from_settings(&json!({"farbschema": "eine", "farbe_alle": "#ffffff"})), Scheme::One(white));
        assert_eq!(Scheme::from_settings(&json!({"farbschema": "eine", "farbe_alle": "weiss"})), Scheme::Categories);
        assert_eq!(Scheme::from_settings(&json!({"farbschema": "anders"})), Scheme::Categories);
        let per = Scheme::from_settings(
            &json!({"farbschema": "je_art", "farben_je_art": {"rot": "#ffffff", "lila": "#000000", "blau": "x"}}),
        );
        assert_eq!(per, Scheme::PerCategory([("rot".to_string(), white)].into()));
        let own = KeyColours::of(&Scheme::Categories, &json!({"eigene_farbe": "#ff6fae"}));
        assert_eq!(own.own, Some(hex("#ff6fae")));
        assert_eq!(KeyColours::of(&Scheme::Categories, &json!({"eigene_farbe": "pink"})).own, None);
        assert_eq!(KeyColours::of(&Scheme::Categories, &json!({})).own, None);
    }

    /// The names of the game action and emote keys of every shipped profile (German and English), and the short
    /// names the plugin shows on a key without a name of its own.
    fn every_short_name() -> Vec<String> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin");
        let wanted = [Action::GameAction.uuid(), Action::Emote.uuid()];
        let mut names: Vec<String> = Vec::new();
        let mut add = |name: &str| {
            if !name.trim().is_empty() && !names.iter().any(|n| n == name) {
                names.push(name.to_string());
            }
        };
        for entry in std::fs::read_dir(root.join("profiles")).expect("profiles").flatten() {
            let file = std::fs::read(entry.path()).expect("profile");
            for zipped in versekit_core::zip::entries(&file).expect("zip") {
                if !zipped.name.to_ascii_lowercase().ends_with("/manifest.json") {
                    continue;
                }
                let Ok(page) =
                    serde_json::from_slice::<Value>(&versekit_core::zip::read(&file, &zipped).expect("read"))
                else {
                    continue;
                };
                for controller in page["Controllers"].as_array().into_iter().flatten() {
                    for action in controller["Actions"].as_object().into_iter().flat_map(|m| m.values()) {
                        if action["UUID"].as_str().is_some_and(|u| wanted.iter().any(|w| w == u))
                            && let Some(name) = action["Settings"]["name"].as_str()
                        {
                            add(name);
                        }
                    }
                }
            }
        }
        let short: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("kurznamen.json")).expect("kurznamen"))
                .expect("json");
        // As the plugin shows them: written as the profiles write them.
        for pair in short["aktionen"].as_object().expect("aktionen").values() {
            let langs = [versekit_core::language::Lang::De, versekit_core::language::Lang::En];
            for (name, lang) in pair.as_array().expect("pair").iter().zip(langs) {
                add(&versekit_core::streamdeck::written(name.as_str().expect("name"), lang));
            }
        }
        names
    }

    #[test]
    fn every_short_name_stands_large_as_on_the_profiles_without_a_split_word_or_a_cut() {
        let (s, g) = (style(), &style().game);
        assert!(s.symbol >= 44.0, "symbol {} px", s.symbol);
        let names = every_short_name();
        assert!(names.len() > 300, "{} names", names.len());
        let mut wrong = Vec::new();
        for name in &names {
            let Some((lines, size)) = game_lines(name) else {
                wrong.push(format!("{name}: does not fit (shorten it)"));
                continue;
            };
            if lines.len() > 2 || lines.join(" ") != *name || lines.iter().any(|l| l.ends_with('-')) {
                wrong.push(format!("{name}: split as {lines:?}"));
            }
            // A long single word (`Disintegrate`) cannot split: it stands smaller on one line, never under 18 px.
            let least = if lines.len() == 1 { 18.0 } else { 20.0 };
            if size < least {
                wrong.push(format!("{name}: {size} px, less than {least}"));
            }
            let widths: &[f32] = if lines.len() == 1 { &[g.width_one] } else { &g.width_two };
            for (l, w) in lines.iter().zip(widths) {
                if line_width(l, size) > *w {
                    wrong.push(format!("{name}: line {l:?} wider than {w}"));
                }
            }
            // Drawn in white: no writing outside the card, none in the field of the bottom right bracket.
            let look = Look {
                icon: "crosshair",
                icon_tone: Tone::Accent,
                label: name.clone(),
                badge: None,
                colour: Some("rot"),
                hold: None,
            };
            let picture = image::load_from_memory(&png(&look, Action::GameAction)).expect("png").to_rgba8();
            let picture = image::imageops::resize(&picture, 144, 144, image::imageops::FilterType::Triangle);
            'rows: for y in 60..144 {
                for x in 0..144 {
                    let p = picture.get_pixel(x, y);
                    if p[0] > 200 && p[1] > 200 && p[2] > 200 && (!(12..=132).contains(&x) || (x >= 113 && y >= 113)) {
                        wrong.push(format!("{name}: writing at {x},{y}"));
                        break 'rows;
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{} of {} names: {wrong:#?}", wrong.len(), names.len());
        // One line as large as it fits, two only at a space.
        assert_eq!(game_lines("Licht"), Some((vec!["Licht".to_string()], 28.0)));
        assert_eq!(game_lines("Munition bündeln").map(|(l, _)| l.len()), Some(2));
        // Two lines where they stand larger than one (tester 27.11.2026: „Rührt euch“ smaller than the other names).
        assert_eq!(game_lines("Rührt euch"), Some((vec!["Rührt".to_string(), "euch".to_string()], 28.0)));
        assert_eq!(game_lines("Achtung"), Some((vec!["Achtung".to_string()], 28.0)));
        assert_eq!(g.two_middles(28.0), [86.0, 112.0], "room between two lines of 28 pixels");
        assert_eq!(g.two_middles(22.0), [86.0, 108.0]);
        assert_eq!(game_lines("Hauptfensterbankleiste"), None, "one long word is not split");
    }

    #[test]
    fn the_name_of_a_key_that_opens_a_page_stands_as_large_as_the_name_of_a_game_key() {
        use versekit_core::language::{Lang, t_in};
        let mut checked = 0;
        for page in versekit_core::streamdeck::PAGES {
            for lang in [Lang::De, Lang::En] {
                let label = t_in(lang, page);
                // Same symbol and colour: the pictures differ only where the name is written.
                let look = Look {
                    icon: "compass",
                    icon_tone: Tone::Accent,
                    label: label.clone(),
                    badge: None,
                    colour: Some("rot"),
                    hold: None,
                };
                assert!(png(&look, Action::Page) == png(&look, Action::GameAction), "{lang:?} {page}: {label}");
                checked += 1;
            }
        }
        assert!(checked >= 20, "{checked} names");
        // The timer of the contested zones, with its state below the name, as a game key with a line below.
        for label in ["Contested".to_string(), "Timer".to_string(), t_in(Lang::De, "hf_contested")] {
            let badge = Some(Badge { word: "55 min · OFFEN".into(), filled: true, tone: Tone::Accent });
            let look = Look {
                icon: "timer",
                icon_tone: Tone::Accent,
                label: label.clone(),
                badge,
                colour: Some("seite"),
                hold: None,
            };
            assert!(png(&look, Action::Contested) == png(&look, Action::GameAction), "{label}");
        }
        // Two lines where the game keys have two.
        assert_eq!(game_lines(&t_in(Lang::De, "hf_bergung")).map(|(l, _)| l.len()), Some(2), "Zerlegen & Bergen");
    }

    /// Writes keys of game actions as the plugin draws them, scaled to the keys of the devices (72 and 96 pixels),
    /// German and English, into the folder `VERSEKIT_RENDER_OUT`, to look at by eye.
    #[test]
    #[ignore = "writes pictures to look at"]
    fn pictures_of_game_keys_to_look_at() {
        use versekit_core::language::Lang;
        let Some(out) = std::env::var_os("VERSEKIT_RENDER_OUT") else { return };
        let out = std::path::Path::new(&out);
        std::fs::create_dir_all(out).expect("folder");
        let actions = [
            ("select_primary_pit", None),
            ("ammoRepool", None),
            ("toggle_lowered", None),
            ("toggle_flashlight", None),
            ("reloadSecondary", None),
            ("v_atc_request", None),
            ("notification_accept", None),
            ("v_lights", Some("sd_ga_nicht_belegt")),
            ("v_toggle_quantum_mode", Some("sd_ga_unsicher")),
        ];
        for lang in [Lang::De, Lang::En] {
            for (action, state) in actions {
                let short = versekit_core::streamdeck::short_name(action, lang).expect("a short name");
                let label = versekit_core::streamdeck::written(short, lang);
                let style = crate::game_style::of(action, "");
                let look = Look {
                    icon: if state.is_some() { "keyboard-off" } else { style.as_ref().map_or("crosshair", |s| s.icon) },
                    icon_tone: if state.is_some() { Tone::Warning } else { Tone::Accent },
                    label,
                    badge: state.map(|key| Badge {
                        word: versekit_core::language::t_in(lang, key),
                        filled: false,
                        tone: Tone::Warning,
                    }),
                    colour: style.as_ref().map(|s| s.colour),
                    hold: None,
                };
                let picture = image::load_from_memory(&png(&look, Action::GameAction)).expect("png").to_rgba8();
                for size in [72u32, 96, 144] {
                    let scaled = image::imageops::resize(&picture, size, size, image::imageops::FilterType::Lanczos3);
                    scaled.save(out.join(format!("{}-{action}-{size}.png", lang.code()))).expect("save");
                }
            }
        }
    }

    /// The keys of the report of a Stream Deck XL owner (German): VerseKit keys with and without a state, and game
    /// keys with a long name above a warning.
    fn xl_keys() -> Vec<(Look, Action)> {
        let state = |word: &str, filled: bool, tone: Tone| Some(Badge { word: word.into(), filled, tone });
        let key = |action: Action, label: &str, badge: Option<Badge>| {
            (
                Look {
                    icon: action.icon(),
                    icon_tone: Tone::Accent,
                    label: label.into(),
                    badge,
                    colour: None,
                    hold: None,
                },
                action,
            )
        };
        let game = |label: &str| {
            let look = Look {
                icon: "shield-alert",
                icon_tone: Tone::Warning,
                label: label.into(),
                badge: state("Spiel als Admin", false, Tone::Warning),
                colour: Some("gelb"),
                hold: None,
            };
            (look, Action::GameAction)
        };
        vec![
            key(Action::Blueprint, "Bauplan scannen", None),
            key(Action::Wallet, "Kontostand", state("ohne Daten", false, Tone::Muted)),
            key(Action::Health, "Gesundheit", state("ohne Daten", false, Tone::Muted)),
            key(Action::Stock, "Mein Lager scannen", None),
            key(Action::MiningScanner, "Scanner", state("AUS", false, Tone::Muted)),
            key(Action::Main, "Hauptfenster", state("HINTEN", false, Tone::Warning)),
            game("Anzahl scharfer Raketen"),
            game("Türen öffnen/schließen"),
            game("Sperre aller Ports"),
            game("Helmvisier abblenden"),
        ]
    }

    /// Every symbol of the game from CIG in the green of VerseKit on the dark of a key, six to a row, drawn as a key
    /// draws its symbol: written as `cig-symbole-uebersicht.png` into `VERSEKIT_RENDER_OUT`, to look at by eye.
    #[test]
    #[ignore = "writes a picture to look at"]
    fn a_picture_of_the_symbols_of_the_game_to_look_at() {
        let Some(out) = std::env::var_os("VERSEKIT_RENDER_OUT") else { return };
        let names: Vec<&str> = versekit_core::cig_icons::names().collect();
        let (cell, across) = (96u32, 6u32);
        let down = (names.len() as u32).div_ceil(across);
        let mut pixmap = Pixmap::new(cell * across, cell * down).expect("picture");
        let ground = style().ground;
        pixmap.fill(tiny_skia::Color::from_rgba8(ground.r, ground.g, ground.b, 255));
        let green = Color { r: 0x9c, g: 0xe4, b: 0x30 };
        for (n, name) in names.iter().enumerate() {
            let (col, row) = (n as u32 % across, n as u32 / across);
            let middle = (row * cell + cell / 2) as f32;
            symbol_at(&mut pixmap, name, green, 64.0, (col * cell + cell / 2) as f32, middle);
        }
        let out = std::path::Path::new(&out);
        std::fs::create_dir_all(out).expect("folder");
        pixmap.save_png(out.join("cig-symbole-uebersicht.png")).expect("save");
    }

    /// Writes the keys of [`xl_keys`] as 144 pixel pictures into `VERSEKIT_RENDER_OUT`, named after
    /// `VERSEKIT_RENDER_TAG`, to look at by eye.
    #[test]
    #[ignore = "writes pictures to look at"]
    fn pictures_of_the_xl_keys_to_look_at() {
        let (Some(out), Some(tag)) = (std::env::var_os("VERSEKIT_RENDER_OUT"), std::env::var_os("VERSEKIT_RENDER_TAG"))
        else {
            return;
        };
        let out = std::path::Path::new(&out);
        std::fs::create_dir_all(out).expect("folder");
        for (n, (look, action)) in xl_keys().iter().enumerate() {
            std::fs::write(out.join(format!("{}-{n:02}.png", tag.to_string_lossy())), png(look, *action))
                .expect("save");
        }
    }

    /// Puts the pictures of two tags (`VERSEKIT_RENDER_BEFORE`, `VERSEKIT_RENDER_AFTER`) from `VERSEKIT_RENDER_OUT`
    /// into one picture at `VERSEKIT_SHEET_OUT`, each scaled to 96 pixels: before above, after below.
    #[test]
    #[ignore = "writes a picture to look at"]
    fn sheet_of_the_xl_keys_before_and_after() {
        let (Some(out), Some(before), Some(after), Some(sheet)) = (
            std::env::var_os("VERSEKIT_RENDER_OUT"),
            std::env::var_os("VERSEKIT_RENDER_BEFORE"),
            std::env::var_os("VERSEKIT_RENDER_AFTER"),
            std::env::var_os("VERSEKIT_SHEET_OUT"),
        ) else {
            return;
        };
        let out = std::path::Path::new(&out);
        let count = xl_keys().len() as u32;
        let (side, gap) = (96u32, 8u32);
        let ground = image::Rgba([0x0b, 0x0d, 0x12, 255]);
        let mut canvas = image::RgbaImage::from_pixel(gap + count * (side + gap), gap + 2 * (side + gap), ground);
        for (row, tag) in [before, after].iter().enumerate() {
            for n in 0..count {
                let file = out.join(format!("{}-{n:02}.png", tag.to_string_lossy()));
                let key = image::open(&file).expect("picture").to_rgba8();
                let key = image::imageops::resize(&key, side, side, image::imageops::FilterType::Lanczos3);
                image::imageops::overlay(
                    &mut canvas,
                    &key,
                    i64::from(gap + n * (side + gap)),
                    i64::from(gap + row as u32 * (side + gap)),
                );
            }
        }
        canvas.save(sheet).expect("save");
    }

    /// The notch of a scale stands inside the card of the dial at every value, with its round ends and a pixel of room.
    #[test]
    fn the_notch_of_a_scale_stays_inside_the_card_at_every_value() {
        let (left, top, width, height) = INFO_CARD;
        for at in 0..=100 {
            let (x, upper, lower, thick) = scale_notch(at);
            let reach = thick / 2.0 + 1.0;
            assert!(x - reach >= left && x + reach <= left + width, "{at}: x {x}");
            assert!(upper - reach >= top && lower + reach <= top + height, "{at}: {upper}..{lower}");
        }
        assert!(scale_notch(0).0 < scale_notch(100).0, "low on the left");
    }

    /// The fields of dials (German): telemetry dials with and without a bar, the
    /// balance, the health, a status with two problems, the objective, a plain dial with a value and with a long
    /// warning, and the compact form.
    fn field_pictures() -> Vec<(&'static str, Vec<u8>)> {
        let info = |label: &str, value: &str, line: &str, tone: Tone, share: Option<crate::render::Bar>| {
            info_png(&crate::render::InfoLook {
                label: label.into(),
                colour: "gruen",
                value: value.into(),
                line: line.into(),
                tone,
                share,
            })
        };
        let dial_with = |value: Option<&str>, warning: Option<&str>, compact: bool| {
            dial_png(&crate::render::DialLook {
                value: value.map(str::to_string),
                warning: warning.map(str::to_string),
                label: "Schildverteilung".into(),
                ..dial(compact)
            })
        };
        let objective = |text: &str, stand: Option<&str>| {
            objective_png(&crate::render::ObjectiveLook {
                head: "AUFTRAG".into(),
                text: text.into(),
                stand: stand.map(str::to_string),
            })
        };
        vec![
            (
                "telemetry-bar",
                info(
                    "Schildstärke",
                    "78 %",
                    "2/5",
                    Tone::Accent,
                    Some(crate::render::Bar::Fill { percent: 78, colour: None }),
                ),
            ),
            (
                "telemetry-low",
                info(
                    "Durst",
                    "15 %",
                    "2/5",
                    Tone::Accent,
                    Some(crate::render::Bar::Fill { percent: 15, colour: Some("orange") }),
                ),
            ),
            (
                "telemetry-scale",
                info(
                    "Druck",
                    "1,00 atm",
                    "3/5",
                    Tone::Accent,
                    Some(crate::render::Bar::Scale {
                        at: 50,
                        stops: vec![(0, "rot"), (25, "gelb"), (50, "gruen"), (75, "gelb"), (100, "rot")],
                    }),
                ),
            ),
            ("telemetry-line", info("Geschwindigkeit", "216 m/s", "3/5", Tone::Accent, None)),
            ("balance", info("aUEC", "—", "ohne Daten", Tone::Muted, None)),
            ("health", info("Gesundheit", "82 %", "Gesund", Tone::Accent, None)),
            ("status", info("Status", "Spiel läuft", "Log fehlt · 3 Tasten fehlen", Tone::Warning, None)),
            ("objective", objective("Fracht abholen bei Everus Harbour", Some("2 von 3"))),
            (
                "objective-long",
                objective("Sammle die Fracht an der Abholstelle bei Everus Harbour ein und bringe sie heim", None),
            ),
            ("dial-value", dial_with(Some("216 m/s"), None, false)),
            ("dial-warning", dial_with(None, Some("Belegung unbekannt"), false)),
            ("dial-compact", dial_with(Some("216 m/s"), None, true)),
        ]
    }

    #[test]
    fn the_writing_of_the_dial_fields_stands_at_18_pixels_or_more_in_two_lines_and_clear_of_the_corners() {
        // Sizes: one line where it stays large, two lines of 18 instead of one small line, „…“ only at 16.
        assert!(fitted_line("GESUNDHEIT", FIELD_NAME_WIDTH, 22.0).1 >= 20.0);
        assert_eq!(field_lines("Gesund", FIELD_LINE_WIDTH, 20.0, FIELD_LINE_WIDTH), (vec!["Gesund".to_string()], 20.0));
        let (lines, size) = field_lines("Log fehlt · 3 Tasten fehlen", FIELD_LINE_WIDTH, 20.0, FIELD_LINE_WIDTH);
        assert_eq!((lines.len(), size), (2, 18.0), "{lines:?}");
        let (lines, size) = field_lines("Belegung unbekannt", DIAL_TEXT_WIDTH, 22.0, DIAL_TEXT_WIDTH);
        assert_eq!((lines.len(), size), (2, 18.0), "{lines:?}");
        let (cut, size) = fitted_line(&"W".repeat(40), FIELD_NAME_WIDTH, 22.0);
        assert!(cut.ends_with('…') && size == FIELD_HARD_MIN && line_width(&cut, size) <= FIELD_NAME_WIDTH);
        // Pictures: no writing in the squares of the two corner brackets, besides the brackets themselves.
        let reference = image::load_from_memory(&info_png(&crate::render::InfoLook {
            label: String::new(),
            colour: "gruen",
            value: String::new(),
            line: String::new(),
            tone: Tone::Muted,
            share: None,
        }))
        .expect("png")
        .to_rgba8();
        let lum = |p: &image::Rgba<u8>| 0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2]);
        let card = lum(reference.get_pixel(100, 50));
        let mut wrong = Vec::new();
        for (name, png) in field_pictures() {
            // The dials with a value stand with a stripe at the left and no brackets.
            if name.starts_with("dial-") {
                continue;
            }
            let picture = image::load_from_memory(&png).expect("png").to_rgba8();
            // The upper left bracket stands in x and y 5 to 19, the lower right in x 181 to 195, y 81 to 95.
            for (x0, y0) in [(3u32, 3u32), (180, 80)] {
                for y in y0..y0 + 17 {
                    for x in x0..x0 + 17 {
                        // The bracket: within two pixels of a pixel the reference draws.
                        let bracket = (x.saturating_sub(2)..=x + 2).any(|bx| {
                            (y.saturating_sub(2)..=y + 2)
                                .any(|by| (lum(reference.get_pixel(bx, by)) - card).abs() > 30.0)
                        });
                        if !bracket && (lum(picture.get_pixel(x, y)) - card).abs() > 70.0 {
                            wrong.push(format!("{name}: writing at {x},{y}"));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Writes the pictures of [`field_pictures`] into `VERSEKIT_RENDER_OUT`, named after `VERSEKIT_RENDER_TAG`.
    #[test]
    #[ignore = "writes pictures to look at"]
    fn pictures_of_the_dial_fields_to_look_at() {
        let (Some(out), Some(tag)) = (std::env::var_os("VERSEKIT_RENDER_OUT"), std::env::var_os("VERSEKIT_RENDER_TAG"))
        else {
            return;
        };
        let out = std::path::Path::new(&out);
        std::fs::create_dir_all(out).expect("folder");
        for (n, (name, picture)) in field_pictures().iter().enumerate() {
            std::fs::write(out.join(format!("{}-{n:02}-{name}.png", tag.to_string_lossy())), picture).expect("save");
        }
    }

    /// Puts the field pictures of two tags into one picture at `VERSEKIT_SHEET_OUT`: before above, after below.
    #[test]
    #[ignore = "writes a picture to look at"]
    fn sheet_of_the_dial_fields_before_and_after() {
        let (Some(out), Some(before), Some(after), Some(sheet)) = (
            std::env::var_os("VERSEKIT_RENDER_OUT"),
            std::env::var_os("VERSEKIT_RENDER_BEFORE"),
            std::env::var_os("VERSEKIT_RENDER_AFTER"),
            std::env::var_os("VERSEKIT_SHEET_OUT"),
        ) else {
            return;
        };
        let out = std::path::Path::new(&out);
        let names = field_pictures();
        let (w, h, gap) = (DIAL_WIDTH, DIAL_HEIGHT, 8u32);
        let count = names.len() as u32;
        let mut canvas = image::RgbaImage::from_pixel(
            gap + count * (w + gap),
            gap + 2 * (h + gap),
            image::Rgba([0x0b, 0x0d, 0x12, 255]),
        );
        for (row, tag) in [before, after].iter().enumerate() {
            for (n, (name, _)) in names.iter().enumerate() {
                let file = out.join(format!("{}-{n:02}-{name}.png", tag.to_string_lossy()));
                let field = image::open(&file).expect("picture").to_rgba8();
                image::imageops::overlay(
                    &mut canvas,
                    &field,
                    i64::from(gap + n as u32 * (w + gap)),
                    i64::from(gap + row as u32 * (h + gap)),
                );
            }
        }
        canvas.save(sheet).expect("save");
    }

    fn dial(compact: bool) -> crate::render::DialLook {
        crate::render::DialLook {
            label: "Schilde".into(),
            icon: "shield-half",
            colour: "blau",
            value: None,
            on: None,
            warning: None,
            compact,
            energy: false,
            motion: crate::render::Motion::default(),
            hold: None,
        }
    }

    /// The box of the pixels of a dial field that stand apart from its card, inside `x` × `y`: (left, top, width,
    /// height).
    fn dial_box(png: &[u8], x: std::ops::Range<u32>, y: std::ops::Range<u32>) -> (u32, u32, u32, u32) {
        let picture = image::load_from_memory(png).expect("png").to_rgba8();
        assert_eq!(picture.dimensions(), (DIAL_WIDTH, DIAL_HEIGHT));
        let lum = |p: &image::Rgba<u8>| 0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2]);
        // A place of the card clear of the glow of the name (which runs from x 20 to 180 at the top).
        let card = lum(picture.get_pixel(192, 50));
        let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
        for py in y {
            for px in x.clone() {
                if (lum(picture.get_pixel(px, py)) - card).abs() > 40.0 {
                    (x0, y0, x1, y1) = (x0.min(px), y0.min(py), x1.max(px), y1.max(py));
                }
            }
        }
        if x1 < x0 { (0, 0, 0, 0) } else { (x0, y0, x1 - x0 + 1, y1 - y0 + 1) }
    }

    #[test]
    fn the_minus_and_the_plus_of_a_dial_stand_on_one_height_in_both_forms() {
        for compact in [false, true] {
            let png = dial_png(&dial(compact));
            let sign_y = if compact { 42.0 } else { 46.0 };
            let (_, mt, mw, mh) = dial_box(&png, 12..46, 26..62);
            let (_, pt, pw, ph) = dial_box(&png, 154..192, 26..62);
            let (minus_mid, plus_mid) = (mt as f32 + mh as f32 / 2.0, pt as f32 + ph as f32 / 2.0);
            assert!((minus_mid - plus_mid).abs() <= 1.0, "compact {compact}: − at {minus_mid}, + at {plus_mid}");
            assert!(mw.abs_diff(pw) <= 1 && mw >= 18, "compact {compact}: − {mw} wide, + {pw}");
            assert!(ph >= 18 && mh <= 7, "compact {compact}: a plus {ph} high, a minus {mh}");
            assert!((plus_mid - sign_y).abs() <= 1.0, "compact {compact}: at {plus_mid}");
        }
    }

    #[test]
    fn the_standard_dial_has_its_name_above_and_the_compact_one_none_but_a_larger_symbol() {
        let named = dial_png(&dial(false));
        let compact = dial_png(&dial(true));
        let (_, top, width, high) = dial_box(&named, 30..170, 4..26);
        assert!(width >= 30 && high >= 8 && top >= 5, "name {width}×{high} from {top}");
        assert_eq!(dial_box(&compact, 30..170, 4..20).2, 0, "nothing above in the compact form");
        let (_, _, small, _) = dial_box(&named, 70..130, 30..62);
        let (_, _, large, _) = dial_box(&compact, 70..130, 24..62);
        assert!(large > small + 6, "symbol {small} with the name, {large} compact");
    }

    #[test]
    fn a_dial_shows_a_value_or_a_warning_only_where_one_is_given() {
        let plain = dial_png(&dial(false));
        let with_value = dial_png(&crate::render::DialLook { value: Some("216 m/s".into()), ..dial(false) });
        assert_ne!(grey(&plain), grey(&with_value), "a value stands in place of the symbol");
        let (_, _, value_wide, _) = dial_box(&with_value, 50..150, 28..62);
        let (_, _, symbol_wide, _) = dial_box(&plain, 50..150, 28..62);
        assert!(value_wide > symbol_wide, "value {value_wide}, symbol {symbol_wide}");
        let warned = dial_png(&crate::render::DialLook { warning: Some("Nicht belegt".into()), ..dial(false) });
        let picture = image::load_from_memory(&warned).expect("png").to_rgba8();
        let warning = style().colour("warnung");
        let near = |p: &image::Rgba<u8>| {
            p[0].abs_diff(warning.r) <= 40 && p[1].abs_diff(warning.g) <= 40 && p[2].abs_diff(warning.b) <= 60
        };
        assert!(
            (40..160).any(|x| (28..62).any(|y| near(picture.get_pixel(x, y)))),
            "the word in the colour of warnings"
        );
        // A bar under the value only where the value is a share or the game says on or off.
        assert_eq!(dial_box(&plain, 30..170, 72..86).2, 0, "no bar without a value");
        assert_eq!(dial_box(&with_value, 30..170, 72..86).2, 0, "no bar for a value that is no share");
        let share = dial_png(&crate::render::DialLook { value: Some("41 %".into()), ..dial(false) });
        assert!(dial_box(&share, 30..170, 72..86).2 >= 30, "a bar for a share");
        let on = dial_png(&crate::render::DialLook { on: Some(true), ..dial(false) });
        assert!(dial_box(&on, 30..170, 72..86).2 >= 120, "the bar stands full when the game says on");
    }

    #[test]
    fn a_turn_lights_the_sign_it_turned_to() {
        let turned = |turn: i8| {
            let motion = crate::render::turn_frames(turn)[2];
            image::load_from_memory(&dial_png(&crate::render::DialLook { motion, ..dial(false) }))
                .expect("png")
                .to_rgba8()
        };
        let lum = |p: &image::Rgba<u8>| 0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2]);
        let (r, l) = (turned(1), turned(-1));
        let rest = image::load_from_memory(&dial_png(&dial(false))).expect("png").to_rgba8();
        let sign = |img: &image::RgbaImage, x: u32| lum(img.get_pixel(x, 46));
        assert!(sign(&r, PLUS_X as u32 - 6) > sign(&rest, PLUS_X as u32 - 6) + 20.0, "+ lit by a right turn");
        assert_eq!(sign(&r, MINUS_X as u32), sign(&rest, MINUS_X as u32), "− stays");
        assert!(sign(&l, MINUS_X as u32) > sign(&rest, MINUS_X as u32) + 20.0, "− lit by a left turn");
        assert_eq!(sign(&l, PLUS_X as u32 - 6), sign(&rest, PLUS_X as u32 - 6), "+ stays");
        // Nothing else changes: the card, the name and the middle stand as at rest; no darkening.
        for (x, y) in [(150, 8), (60, 60), (100, 15), (8, 90)] {
            assert_eq!(r.get_pixel(x, y), rest.get_pixel(x, y), "at {x},{y}");
        }
        // 300 ms lit, then at rest.
        assert_eq!(crate::render::turn_frames(1).len(), 3);
        assert!(crate::render::turn_frames(-1).iter().all(|m| m.turn == -1 && m.glow == 1.0 && m.reach == 90.0));
        assert_eq!(crate::render::press_frames().len(), 4);
    }

    #[test]
    fn an_energy_dial_has_the_power_symbol_before_its_name() {
        let plain = dial_png(&dial(false));
        let energy = dial_png(&crate::render::DialLook { energy: true, ..dial(false) });
        let (_, _, w, h) = dial_box(&energy, 18..36, 6..26);
        assert!(w >= 8 && h >= 8, "a symbol of about 15 pixels: {w}×{h}");
        assert!(dial_box(&plain, 18..36, 6..26).0 <= 21, "the name starts at the left without the symbol");
        assert!(dial_box(&energy, 38..170, 6..26).0 >= 38, "the name moves right of the symbol");
        let on = dial_png(&crate::render::DialLook { energy: true, on: Some(true), ..dial(false) });
        let green = style().colour("gruen");
        let picture = image::load_from_memory(&on).expect("png").to_rgba8();
        let near = |p: &image::Rgba<u8>| {
            p[0].abs_diff(green.r) <= 30 && p[1].abs_diff(green.g) <= 30 && p[2].abs_diff(green.b) <= 30
        };
        assert!((18..36).any(|x| (6..26).any(|y| near(picture.get_pixel(x, y)))), "green when the game says on");
    }

    #[test]
    fn the_objective_field_shows_head_objective_and_how_far() {
        let look = crate::render::ObjectiveLook {
            head: "AUFTRAG".into(),
            text: "Fracht abholen bei Everus Harbour".into(),
            stand: Some("2 von 3".into()),
        };
        let png = objective_png(&look);
        let (left, _, head_wide, _) = dial_box(&png, 30..196, 6..28);
        assert!(left <= 40 && head_wide >= 100, "symbol and head from {left}, {head_wide} wide");
        let (_, _, rule_wide, _) = dial_box(&png, 10..190, 30..33);
        assert!(rule_wide >= 160, "the line under the head: {rule_wide}");
        let (_, top, _, high) = dial_box(&png, 14..186, 38..74);
        assert!(top <= 42 && high >= 26, "two lines of the objective: {high} high from {top}");
        let (_, _, stand_wide, _) = dial_box(&png, 40..160, 76..94);
        assert!(stand_wide >= 40, "how far: {stand_wide}");
        let fits = two_lines("Fracht abholen bei Everus Harbour", 16.0, 170.0);
        assert_eq!(fits.len(), 2);
        assert_eq!(fits.join(" "), "Fracht abholen bei Everus Harbour", "nothing cut where it fits");
        let long = two_lines("Collect the cargo from the drop point at Everus Harbour and bring it home", 16.0, 170.0);
        assert_eq!(long.len(), 2);
        assert!(long[1].ends_with('…') && long.iter().all(|l| line_width(l, 16.0) <= 170.0), "{long:?}");
        let empty =
            crate::render::ObjectiveLook { head: "AUFTRAG".into(), text: "Kein laufender Auftrag".into(), stand: None };
        // Below the second line of the objective (its descenders reach y 75).
        assert_eq!(dial_box(&objective_png(&empty), 40..160, 79..94).2, 0, "nothing made up below");
    }

    #[test]
    fn an_info_dial_has_its_name_above_a_large_value_and_a_line_in_its_tone() {
        let look = crate::render::InfoLook {
            label: "Contested".into(),
            colour: "seite",
            value: "12:05".into(),
            line: "OFFEN".into(),
            tone: Tone::Accent,
            share: None,
        };
        let png = info_png(&look);
        let (_, _, name_wide, _) = dial_box(&png, 20..180, 6..28);
        assert!(name_wide >= 80, "the name: {name_wide}");
        let (_, top, value_wide, high) = dial_box(&png, 20..180, 32..70);
        assert!(value_wide >= 60 && high >= 20 && top <= 42, "the value: {value_wide} wide, {high} high from {top}");
        let (_, _, line_wide, _) = dial_box(&png, 20..180, 74..92);
        assert!(line_wide >= 30, "the line: {line_wide}");
        let empty = info_png(&crate::render::InfoLook { value: String::new(), line: String::new(), ..look.clone() });
        // Below the glow of the name (22 pixels of writing glow down to y 36).
        assert_eq!(dial_box(&empty, 20..180, 38..92).2, 0, "nothing drawn without value and line");
        let tone_of = |tone: Tone| {
            image::load_from_memory(&info_png(&crate::render::InfoLook { tone, ..look.clone() }))
                .expect("png")
                .to_rgba8()
        };
        assert_ne!(tone_of(Tone::Accent), tone_of(Tone::Warning), "the line takes the colour of its tone");
        let long = "Log fehlt · 3 Tasten fehlen";
        assert!(fitting(long, 176.0, 16.0, 12.0).is_some(), "the longest line fits without cutting");
    }

    #[test]
    fn the_name_of_a_game_key_with_a_state_is_at_least_as_large_as_that_of_any_key() {
        let with_state = |action: Action, word: &str| {
            let look = Look {
                icon: "layers",
                icon_tone: Tone::Accent,
                label: "Overlay".into(),
                badge: Some(Badge { word: word.into(), filled: false, tone: Tone::Muted }),
                colour: None,
                hold: None,
            };
            png(&look, action)
        };
        let (_, state_high, _) = drawn_box_at(&with_state(Action::Overlay, "AUS"), LINE_X, 62..92);
        let (_, game_high, _) = drawn_box_at(&with_state(Action::GameAction, "AUS"), LINE_X, 62..92);
        // A game key begins larger (24 pixels) than the other keys of the plugin (22).
        assert!(game_high > state_high, "Overlay above AUS {state_high} high, on a game key {game_high}");
        let (w, _) = drawn_box(&with_state(Action::Overlay, "AUS"), LINE_X, 62..92);
        assert!(w as f32 > line_width("Overlay", style().font_min) + 2.0, "wider than at 18 pixels: {w}");
    }

    #[test]
    fn a_name_above_a_state_stays_inside_the_width_of_the_key_and_is_split_rather_than_cut() {
        let s = style();
        // One word that needs no more than 18 pixels stands in one line of 18, not smaller.
        let (lines, size) = state_name("Hauptfenster", s.font);
        assert!(lines == ["Hauptfenster"] && (18.0..20.0).contains(&size), "{lines:?} at {size}");
        assert_eq!(state_name("Overlay", s.font), (vec!["Overlay".to_string()], 22.0));
        // Long names go to two lines at 18 pixels or more, never „…“ where two lines hold them.
        let (lines, size) = state_name("Anzahl scharfer Raketen", s.font_game);
        assert!(lines.len() == 2 && size >= 16.0 && !lines.iter().any(|l| l.ends_with('…')), "{lines:?} at {size}");
        let (lines, size) = state_name("Türen öffnen/schließen", s.font_game);
        assert_eq!((lines.len(), size >= 18.0), (2, true), "{lines:?} at {size}");
        let look = Look {
            icon: "layout-dashboard",
            icon_tone: Tone::Accent,
            label: "Hauptfenster".into(),
            badge: Some(Badge { word: "HINTEN".into(), filled: false, tone: Tone::Warning }),
            colour: None,
            hold: None,
        };
        // Nothing of the name left of x 16 or right of x 128 (the width of one line, centred).
        let (w, _) = drawn_box(&png(&look, Action::Main), 0..144, 66..92);
        assert!(w <= 114, "the name is {w} pixels wide");
        // A long name of the game that fits not even in two lines: cut with „…“, inside the key.
        let long = Look { label: "Bergbaulaser wechseln zwischen den Modi".into(), ..look.clone() };
        let (w, _) = drawn_box(&png(&long, Action::GameAction), 0..144, 56..100);
        assert!(w <= 114, "the long name is {w} pixels wide");
        assert!(state_name(&long.label, s.font_game).0.last().is_some_and(|l| l.ends_with('…')));
        assert!(shortened("Bergbaulaser wechseln zwischen den Modi", s.font_min, 136.0).ends_with('…'));
        // A name that fits on the key at the smallest size stays whole.
        assert_eq!(shortened("Schilde laden", s.font_min, 136.0), "Schilde laden");
    }

    #[test]
    fn keys_of_a_stream_deck_xl_stand_large_and_clear_of_the_brackets_without_a_cut() {
        let mut wrong = Vec::new();
        for (look, action) in xl_keys() {
            let picture = image::load_from_memory(&png(&look, action)).expect("png").to_rgba8();
            let card = style().card;
            let ink = |p: &image::Rgba<u8>| {
                (0..3).map(|i| p[i].abs_diff([card.r, card.g, card.b][i])).max().unwrap_or(0) > 90
            };
            // The lower right bracket is drawn from x and y 118 on: the writing keeps two pixels from it, above and
            // beside it.
            let near = |x: std::ops::Range<u32>, y: std::ops::Range<u32>| {
                y.into_iter().any(|py| x.clone().any(|px| ink(picture.get_pixel(px, py))))
            };
            if near(112..134, 116..118) || near(112..118, 118..134) {
                wrong.push(format!("{}: writing in the field of the lower right bracket", look.label));
            }
            // No writing at the edge of the card (the card runs from x 10 to 134).
            for py in 56..116 {
                for px in (0..14).chain(130..144) {
                    if ink(picture.get_pixel(px, py)) {
                        wrong.push(format!("{}: writing at {px},{py}", look.label));
                    }
                }
            }
            if let Some(badge) = &look.badge {
                let name_lines = state_name(
                    &look.label,
                    if action == Action::GameAction { style().font_game } else { style().font },
                );
                // 18 pixels, except the one name of three words that needs 16 in two lines.
                let least =
                    if look.label == "Anzahl scharfer Raketen" { style().font_hard_min } else { style().font_min };
                if name_lines.0.iter().any(|l| l.ends_with('…')) || name_lines.1 < least {
                    wrong.push(format!("{}: name {:?} at {}", look.label, name_lines.0, name_lines.1));
                }
                let w = &style().state;
                let size = fitting(&badge.word, w.state_width, w.state_size, w.state_min);
                if size.is_none_or(|px| px < 16.0) {
                    wrong.push(format!("{}: state {} too small", look.label, badge.word));
                }
            } else {
                let (lines, size) = plain_name(&look.label, style().font);
                if lines.len() > 2 || size < style().font_min {
                    wrong.push(format!("{}: {lines:?} at {size}", look.label));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!(plain_name("Bauplan scannen", style().font).1, 22.0);
        assert_eq!(
            plain_name("Mein Lager scannen", style().font).0,
            vec!["Mein Lager".to_string(), "scannen".to_string()]
        );
    }

    #[test]
    fn a_dangerous_key_held_down_shows_its_ring_filling_in_the_colour_of_warnings() {
        let key = |hold: Option<f32>| {
            let look = Look {
                icon: "door-open",
                icon_tone: Tone::Accent,
                label: "Aussteigen".into(),
                badge: Some(Badge { word: "HALTEN".into(), filled: false, tone: Tone::Muted }),
                colour: Some("gelb"),
                hold,
            };
            image::load_from_memory(&png(&look, Action::GameAction)).expect("png").to_rgba8()
        };
        let s = style();
        let warning = s.colour("warnung");
        let near = |p: &image::Rgba<u8>| {
            p[0].abs_diff(warning.r) <= 30 && p[1].abs_diff(warning.g) <= 30 && p[2].abs_diff(warning.b) <= 40
        };
        let radius = s.symbol / 2.0 + 8.0;
        let at = |deg: f32| {
            let a = deg.to_radians();
            ((72.0 + radius * a.cos()) as u32, (s.symbol_middle + radius * a.sin()) as u32)
        };
        // A quarter held: the ring is filled right of the top, not yet below.
        let quarter = key(Some(0.25));
        let (fx, fy) = at(315.0);
        let (ex, ey) = at(90.0);
        assert!(near(quarter.get_pixel(fx, fy)), "filled at the top right");
        assert!(!near(quarter.get_pixel(ex, ey)), "not yet at the bottom");
        assert!(near(key(Some(1.0)).get_pixel(ex, ey)), "full after the second");
        assert!(!near(key(None).get_pixel(fx, fy)), "no ring while nothing is held");
        // The dial: its ring fills from the left.
        let dial_held = |hold| dial_png(&crate::render::DialLook { hold, ..dial(false) });
        assert_ne!(grey(&dial_held(Some(0.5))), grey(&dial_held(None)));
    }

    #[test]
    fn a_name_too_long_for_two_lines_is_said_not_cut() {
        assert!(lines_of(&"W".repeat(60), true).is_none());
        let (one, size) = lines_of("Overlay", true).expect("fits");
        assert_eq!((one.len(), size), (1, 22.0));
    }

    /// A place name too long for a key or a dial is cut in the middle: it fits where it is written, ends in the word
    /// that tells the stations apart and still starts with its first word; a short one stays as it is.
    #[test]
    fn a_place_name_is_cut_in_the_middle_on_a_key_and_on_a_dial() {
        let s = style();
        let on_key = |text: &str| fitting(text, s.state.state_width, s.state.state_size, s.state.state_min).is_some();
        let on_info = |text: &str| fitting(text, DIAL_VALUE_WIDTH, DIAL_VALUE_START, FIELD_MIN).is_some();
        let on_dial = |text: &str| fitting(text, DIAL_TEXT_WIDTH - 18.0 - 6.0, 22.0, FIELD_MIN).is_some();
        for (place, first, last) in [
            ("People's Station Alpha", "People's", "Alpha"),
            ("Dupree Industrial Manufacturing Facility", "Dupree", "Facility"),
            ("Greycat Stanton IV Production Complex-A", "Greycat", "Complex-A"),
        ] {
            assert!(on_key(&place_on_key(place)), "{place} on the key");
            assert!(on_info(&place_on_info(place)), "{place} on the info dial");
            assert!(on_dial(&place_on_dial(place, false)), "{place} on the dial");
            // The cut stands in the middle: the beginning and the end of the name are there, never the end cut off.
            for shown in [place_on_info(place), place_on_dial(place, false), place_on_key(place)] {
                assert!(shown.contains('…') && shown.starts_with(&first[..1]), "{place}: {shown}");
                assert!(shown.ends_with(&last[last.len() - 4..]), "{place}: {shown}");
            }
        }
        assert_eq!(place_on_key("Lorville"), "Lorville");
        assert!(place_on_key("Dupree Industrial Manufacturing Facility").contains('…'));
    }
}
