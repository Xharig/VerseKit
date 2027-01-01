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

//! The pictures of the keys and dial fields of the new deck, built as SVG text with the measures, colours, type sizes,
//! roundings, strokes and symbols of the design page, and rasterised by resvg with the same Lato Bold. The functions
//! carry the names of the drawing code of the page (`K`, `T`, `fit`, `kopf`, …) so both can be read side by side;
//! the telemetry only fills in the values, at the places of the example values.

use std::fmt::Write as _;
use std::sync::{Arc, OnceLock};

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg;

const LATO: &[u8] = include_bytes!("../../versekit-ui/fonts/Lato-Bold.ttf");

pub const W: &str = "#ffffff";
pub const M: &str = "#9aa7b5";
pub const R: &str = "#ff4d4d";
/// Money that came in, whatever the main colour is.
pub const GAIN: &str = "#9ce430";
pub const O: &str = "#ffb02e";
pub const B: &str = "#4db2ff";
pub const D: &str = "#2a323d";
/// The dark writing on a filled field.
pub const DARK: &str = "#0b0e13";
/// The ground of a key.
pub const GROUND: &str = "#10151c";

/// What the pictures depend on besides their values: the main colour of the deck and the moment of the blinking.
#[derive(Clone, Debug)]
pub struct Ctx {
    /// The main colour (`G` of the page), `#rrggbb`.
    pub g: String,
    /// The frame counter of the page (one step is 100 ms), which drives every blink.
    pub t: f64,
}

impl Default for Ctx {
    fn default() -> Ctx {
        Ctx { g: "#9ce430".to_string(), t: 0.0 }
    }
}

const NAMES_DE: &str = include_str!("../../../streamdeck-plugin/namen.json");
const NAMES_EN: &str = include_str!("../../../streamdeck-plugin/namen-en.json");

thread_local! {
    static ENGLISH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The language of the pictures drawn on this thread from now on: English where `english`.
pub fn set_english(english: bool) {
    ENGLISH.with(|e| e.set(english));
}

fn table(
    source: &'static str,
    cell: &'static OnceLock<std::collections::HashMap<String, String>>,
) -> &'static std::collections::HashMap<String, String> {
    cell.get_or_init(|| serde_json::from_str(source).unwrap_or_default())
}

/// `de`: the name of a game term the way the game calls it.
fn name_de(x: &str) -> String {
    static CELL: OnceLock<std::collections::HashMap<String, String>> = OnceLock::new();
    table(NAMES_DE, &CELL).get(x).cloned().unwrap_or_else(|| x.to_string())
}

/// `en`: the words of a text in English. Its numbers stay as they are: a reading arrives written in the language of
/// the pictures ([`decimal`] writes one that the drawing makes itself).
fn name_en(x: &str) -> String {
    static CELL: OnceLock<std::collections::HashMap<String, String>> = OnceLock::new();
    if let Some(v) = table(NAMES_EN, &CELL).get(x) {
        return v.clone();
    }
    let mut s = x.to_string();
    if let Some(at) = s.find("noch ") {
        let rest = &s[at + 5..];
        let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 && rest[digits..].starts_with(" Mio. km") {
            let number = rest[..digits].to_string();
            s = format!("{}{} M km left{}", &s[..at], number, &rest[digits + " Mio. km".len()..]);
        }
    }
    s = s.replacen("höchste", "peak", 1).replacen("heute", "today", 1);
    let b: Vec<char> = s.chars().collect();
    if b.len() == 7 && b[0].is_ascii_digit() && b[6].is_ascii_digit() && b[1..6].iter().collect::<String>() == " von " {
        s = format!("{} of {}", b[0], b[6]);
    }
    s
}

/// A number written with a decimal point, the way the language of the pictures writes it.
pub fn decimal(number: &str) -> String {
    if ENGLISH.with(|e| e.get()) { number.to_string() } else { number.replace('.', ",") }
}

/// `nm`: a text of the page the way the language shows it.
pub fn nm(x: &str) -> String {
    if ENGLISH.with(|e| e.get()) { name_en(&name_de(x)) } else { name_de(x) }
}

/// A number the way JavaScript writes it into text.
pub fn num(x: f64) -> String {
    if x == 0.0 { "0".to_string() } else { format!("{x}") }
}

/// `Math.round`.
pub fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}

pub(crate) fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `T`: one line of writing; `anchor` is `middle`, `start` or `end`.
pub fn text(x: f64, y: f64, size: f64, fill: &str, txt: &str, anchor: &str) -> String {
    text_raw(x, y, size, fill, &escape(&nm(txt)), anchor)
}

/// `T` with text that already is markup (a `<tspan>` inside).
pub fn text_raw(x: f64, y: f64, size: f64, fill: &str, markup: &str, anchor: &str) -> String {
    format!(
        r#"<text x="{}" y="{}" font-size="{}" fill="{}" text-anchor="{}" font-family="LatoB" >{}</text>"#,
        num(x),
        num(y),
        num(size),
        fill,
        anchor,
        markup
    )
}

/// The length of a text in the unit of the page (`String.length`: UTF-16 units).
fn length(txt: &str) -> usize {
    txt.encode_utf16().count()
}

/// [`fit`] for a text that is written as it stands, without the name lists.
pub(crate) fn fit_raw(txt: &str, max: f64, size: f64) -> f64 {
    size.min(max / (length(txt) as f64 * 0.56))
}

/// `fit`: the size that makes `txt` stand in `max`, at most `size`.
pub fn fit(txt: &str, max: f64, size: f64) -> f64 {
    size.min(max / (length(&nm(txt)) as f64 * 0.56))
}

thread_local! {
    static CLEAR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The keys drawn on this thread from now on keep their writing and dots clear of the brackets, and break a name
/// that would be small into two lines, where `clear`; else they are arranged as on the design page.
pub fn set_clear(clear: bool) {
    CLEAR.with(|c| c.set(clear));
}

fn clear() -> bool {
    CLEAR.with(std::cell::Cell::get)
}

/// A name on one line at `y`, at most `size` high in the width `max`; on a clear key as [`label`] writes it.
fn named(name: &str, max: f64, size: f64, fill: &str, y: f64, two: (f64, f64)) -> String {
    if clear() {
        label(name, max, size, fill, y, two).0
    } else {
        text(72.0, y, fit(name, max, size), fill, name, "middle")
    }
}

/// The symbol of an action key and its name below; `ink` is the colour of the symbol, `word` the writing.
fn symbol_and_name(body: &str, ink: &str, name: &str, word: &str) -> String {
    let (mut place, mut words) =
        ("translate(42 22) scale(2.5)", text(72.0, 118.0, fit(name, 118.0, 23.0), W, word, "middle"));
    if clear() {
        // The writing ends above the bracket at the bottom right; two lines move the symbol up.
        let (lines, two) = label(word, 116.0, 23.0, W, 105.0, (84.0, 104.0));
        words = lines;
        if two {
            place = "translate(48 14) scale(2)";
        }
    }
    format!(
        r#"<g transform="{place}" fill="none" stroke="{ink}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{body}</g>"#
    ) + &words
}

/// The smallest writing of a name on a key.
pub const SMALLEST: f64 = 17.0;

/// The two lines of a name that is too long for one: broken at a space or after a hyphen, as even as can be.
fn halves(name: &str) -> Option<(String, String)> {
    name.char_indices()
        .filter_map(|(at, c)| match c {
            ' ' => Some((name[..at].to_string(), name[at + 1..].to_string())),
            '-' => Some((name[..=at].to_string(), name[at + 1..].to_string())),
            _ => None,
        })
        .filter(|(a, b)| !a.is_empty() && !b.is_empty())
        .min_by_key(|(a, b)| length(a).max(length(b)))
}

/// A name in the width `max`, at most `size` high: on one line at `y`, and where that would be smaller than
/// [`SMALLEST`] on the two lines `two`. The second value says that it took two.
pub fn label(name: &str, max: f64, size: f64, fill: &str, y: f64, two: (f64, f64)) -> (String, bool) {
    let shown = nm(name);
    let one = fit_raw(&shown, max, size);
    let line = |txt: &str, size: f64, y: f64| text_raw(72.0, y, size, fill, &escape(txt), "middle");
    match halves(&shown).filter(|_| one < SMALLEST) {
        Some((a, b)) => {
            let size = fit_raw(&a, max, size).min(fit_raw(&b, max, size));
            // Lines closer than their writing is high touch: they move apart from their middle.
            let middle = (two.0 + two.1) / 2.0;
            let half = (two.1 - two.0).max(size * 1.15) / 2.0;
            (line(&a, size, middle - half) + &line(&b, size, middle + half), true)
        }
        None => (line(&shown, one, y), false),
    }
}

/// `mische`: `f` mixed with the ground of a key, `n` of `f`.
pub fn mix(f: &str, n: f64) -> String {
    let part = |i: usize, base: f64| -> String {
        let v = i64::from_str_radix(&f[i..i + 2], 16).unwrap_or(0) as f64;
        format!("{:02x}", round(v * n + base * (1.0 - n)) as i64)
    };
    format!("#{}{}{}", part(1, 16.0), part(3, 21.0), part(5, 28.0))
}

fn corners(f: &str) -> String {
    format!(
        r#"<path d="M8 30V20A12 12 0 0 1 20 8H30M136 114V124A12 12 0 0 1 124 136H114" fill="none" stroke="{f}" stroke-width="4" stroke-linecap="round"/>"#
    )
}

/// `K`: a key of 144 × 144 with the corner brackets in `f`.
pub fn key(inner: &str, f: &str, bg: &str) -> String {
    format!(
        r#"<svg viewBox="0 0 144 144"><rect width="144" height="144" rx="20" fill="{bg}"/>{}{inner}</svg>"#,
        corners(f)
    )
}

/// `kopf`: the name at the top of a key.
pub fn head(name: &str) -> String {
    let max = if clear() { 106.0 } else { 108.0 };
    named(name, max, 21.0, M, 34.0, (29.0, 50.0))
}

/// `stufe`: the colour of a level in per cent.
pub fn level(ctx: &Ctx, v: f64) -> &str {
    if v < 20.0 {
        R
    } else if v < 45.0 {
        O
    } else {
        &ctx.g
    }
}

/// `blink`.
pub fn blink(ctx: &Ctx) -> f64 {
    0.55 + 0.45 * (ctx.t * 0.9).sin()
}

/// `balken`: a number in per cent with a bar.
pub fn bar_key(ctx: &Ctx, name: &str, v: f64) -> String {
    let f = level(ctx, v);
    let green = f == ctx.g;
    let ink = if green { W } else { f };
    let opacity = if f == R { num(blink(ctx)) } else { "1".to_string() };
    key(
        &(head(name)
            + &text_raw(
                72.0,
                88.0,
                48.0,
                ink,
                &format!(r#"{}<tspan font-size="24"> %</tspan>"#, num(round(v))),
                "middle",
            )
            + &format!(
                r#"<rect x="20" y="104" width="104" height="14" rx="7" fill="{D}"/><rect x="20" y="104" width="{}" height="14" rx="7" fill="{f}" opacity="{opacity}"/>"#,
                num(10f64.max(104.0 * v / 100.0))
            )),
        f,
        GROUND,
    )
}

/// `wert`: a large value with its unit below.
pub fn value_key_in(ctx: &Ctx, name: &str, v: &str, unit: &str, f: &str) -> String {
    // On a clear key the word below is narrow enough to end before the corner. A long one stands higher, where it
    // may be wider, and the value makes room for it.
    let (at, below, size, max) = match clear() {
        false => (94.0, 120.0, 19.0, f64::MAX),
        true if fit(unit, 76.0, 19.0) >= SMALLEST => (94.0, 118.0, 19.0, 76.0),
        true => (82.0, 109.0, 19.0, 100.0),
    };
    key(
        &(head(name)
            + &text(72.0, at, fit(v, 116.0, 50.0), f, v, "middle")
            + &text(72.0, below, fit(unit, max, size), M, unit, "middle")),
        &ctx.g,
        GROUND,
    )
}

/// `bogen`: the path of an arc.
pub fn arc(cx: f64, cy: f64, r: f64, a: f64, b: f64) -> String {
    let p = |w: f64| format!("{:.1} {:.1}", cx + r * w.cos(), cy + r * w.sin());
    format!("M{}A{} {} 0 {} 1 {}", p(a), num(r), num(r), if b - a > std::f64::consts::PI { 1 } else { 0 }, p(b))
}

/// `ring`: a number in a ring that fills with the share `v` (per cent).
pub fn ring_key(ctx: &Ctx, name: &str, v: f64, txt: &str, f: Option<&str>) -> String {
    let f = f.unwrap_or_else(|| level(ctx, v));
    let a = -std::f64::consts::FRAC_PI_2;
    key(
        &(head(name)
            + &format!(
                r#"<circle cx="72" cy="88" r="38" fill="none" stroke="{D}" stroke-width="10"/><path d="{}" fill="none" stroke="{f}" stroke-width="10" stroke-linecap="round"/>"#,
                arc(72.0, 88.0, 38.0, a, a + std::f64::consts::PI * 1.999 * v / 100.0)
            )
            + &text(72.0, 97.0, fit(txt, 58.0, 28.0), W, txt, "middle")),
        f,
        GROUND,
    )
}

/// `kompass`: a ring with a red mark at the bearing `heading` (degrees) and the degrees in the middle.
pub fn compass_key(ctx: &Ctx, name: &str, heading: f64) -> String {
    let w = -heading * std::f64::consts::PI / 180.0 - std::f64::consts::FRAC_PI_2;
    key(
        &(head(name)
            + &format!(
                r#"<circle cx="72" cy="90" r="36" fill="none" stroke="{D}" stroke-width="7"/><circle cx="{}" cy="{}" r="8" fill="{R}"/>"#,
                num(72.0 + 36.0 * w.cos()),
                num(90.0 + 36.0 * w.sin())
            )
            + &text(72.0, 99.0, 26.0, W, &format!("{}°", num(round(heading))), "middle")),
        &ctx.g,
        GROUND,
    )
}

/// `l`: the name in white and a dot with a halo below it, lit in the colour `lit` or dark; the corners stay dim.
pub fn dot_key(name: &str, lit: Option<&str>) -> String {
    let colour = lit.unwrap_or(D);
    let halo = if lit.is_some() { ".25" } else { "1" };
    key(
        &(named(name, 116.0, 25.0, W, 66.0, (48.0, 70.0))
            + &format!(
                r#"<circle cx="72" cy="100" r="13" fill="{colour}" opacity="{halo}"/><circle cx="72" cy="100" r="7" fill="{colour}"/>"#
            )),
        D,
        GROUND,
    )
}

/// The colours of the key `farbe`: green, blue, turquoise, violet, pink, white, amber.
pub const PALETTE: [&str; 7] = ["#9ce430", "#5bb8ff", "#2fe0c8", "#b794ff", "#ff7ac8", "#eef2f6", AMBER];

/// The main colour amber.
pub const AMBER: &str = "#e77e23";

/// The colour of attention beside the main colour [`AMBER`], which is an orange itself.
const YELLOW: &str = "#ffe14d";

/// `farbe`: the colours to choose from as dots round the key (the chosen one large and bright) and its name below.
pub fn colour_key(ctx: &Ctx, name: &str, colours: &[&str], chosen: usize, word: &str) -> String {
    let mut dots = String::new();
    for (i, colour) in colours.iter().enumerate() {
        let angle = i as f64 / colours.len() as f64 * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
        let on = i == chosen;
        dots += &format!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="{colour}" opacity="{}"/>"#,
            num(72.0 + 30.0 * angle.cos()),
            num(78.0 + 30.0 * angle.sin()),
            if on { 10 } else { 6 },
            if on { "1" } else { ".55" }
        );
    }
    key(&(head(name) + &dots + &text(72.0, 130.0, fit(word, 112.0, 18.0), W, word, "middle")), &ctx.g, GROUND)
}

/// `skala`: a number (`36,5°`) with a colour scale and a mark at `share` (0 to 1) of it.
pub fn scale_key(ctx: &Ctx, name: &str, shown: &str, share: f64) -> String {
    let x = 20.0 + 104.0 * share.clamp(0.0, 1.0);
    let g = &ctx.g;
    key(
        &(format!(
            r#"<defs><linearGradient id="g"><stop offset="0" stop-color="{B}"/><stop offset=".45" stop-color="{g}"/><stop offset=".7" stop-color="{O}"/><stop offset="1" stop-color="{R}"/></linearGradient></defs>"#
        ) + &head(name)
            + &text(72.0, 86.0, 42.0, W, shown, "middle")
            + &format!(
                r#"<rect x="20" y="106" width="104" height="12" rx="6" fill="url(#g)"/><rect x="{}" y="99" width="6" height="26" rx="3" fill="{W}"/>"#,
                num(x - 3.0)
            )),
        g,
        GROUND,
    )
}

/// `linie`: a number above the filled trace of its last readings; `ys` are the heights in pixels above 128.
pub fn trace_key(ctx: &Ctx, name: &str, v: &str, ys: &[f64]) -> String {
    let mut p = String::new();
    for (i, y) in ys.iter().enumerate() {
        let _ =
            write!(p, "{}{} {}", if i == 0 { "M" } else { "L" }, num(16.0 + i as f64 * 112.0 / 39.0), num(128.0 - y));
    }
    let g = &ctx.g;
    key(
        &(head(name)
            + &text(72.0, 84.0, 46.0, W, v, "middle")
            + &format!(
                r#"<path d="{p}L128 130L16 130Z" fill="{g}" opacity=".18"/><path d="{p}" fill="none" stroke="{g}" stroke-width="4"/>"#
            )),
        g,
        GROUND,
    )
}

/// `lampe`: a warning lamp; `s` is 0 (well), 1 (attention) or 2 (warning).
pub fn lamp_key(ctx: &Ctx, name: &str, s: u8) -> String {
    let f = [ctx.g.as_str(), O, R][s as usize];
    let on = if s == 2 { blink(ctx) } else { 1.0 };
    let opacity = if s == 0 { 0.1 } else { 0.85 * on };
    let ink = match s {
        0 => f,
        1 => "#1b1200",
        _ => W,
    };
    format!(
        r#"<svg viewBox="0 0 144 144"><rect width="144" height="144" rx="20" fill="{GROUND}"/><rect x="8" y="8" width="128" height="128" rx="15" fill="{f}" opacity="{}"/><rect x="8" y="8" width="128" height="128" rx="15" fill="none" stroke="{f}" stroke-width="4"/>{}</svg>"#,
        num(opacity),
        named(name, 86.0, 30.0, ink, 82.0, (70.0, 96.0))
    )
}

/// A warning lamp of the ship with its symbol (the body of a symbol of 24 by 24) above its name: `s` is 0 (well,
/// green), 1 (attention), 2 (warning, blinking) as in [`lamp_key`], 3 off (grey) and `None` without a state (grey,
/// with a dash). The green is that of the state, not the main colour of the deck.
pub fn warning_key(ctx: &Ctx, name: &str, s: Option<u8>, symbol: &str) -> String {
    let (f, opacity, ink) = match s {
        Some(0) => (GAIN, 0.1, GAIN),
        Some(1) => (O, 0.85, "#1b1200"),
        Some(2) => (R, 0.85 * blink(ctx), W),
        _ => (D, 0.0, M),
    };
    let icon = format!(
        r#"<g transform="translate(39 20) scale(2.75)" fill="none" stroke="{ink}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{symbol}</g>"#
    );
    let (name_at, dash) = match s {
        Some(_) => (118.0, String::new()),
        None => (106.0, text(72.0, 130.0, 24.0, M, "–", "middle")),
    };
    format!(
        r#"<svg viewBox="0 0 144 144"><rect width="144" height="144" rx="20" fill="{GROUND}"/><rect x="8" y="8" width="128" height="128" rx="15" fill="{f}" opacity="{}"/><rect x="8" y="8" width="128" height="128" rx="15" fill="none" stroke="{f}" stroke-width="4"/>{icon}{}{dash}</svg>"#,
        num(opacity),
        text(72.0, name_at, fit(name, 86.0, 26.0), ink, name, "middle")
    )
}

/// `schalter`: a switch with its state word.
pub fn switch_key(ctx: &Ctx, name: &str, on: bool, word: &str) -> String {
    let g = &ctx.g;
    let glow = if on {
        format!(r#"<rect x="28" y="12" width="88" height="22" rx="11" fill="{g}" opacity=".22"/>"#)
    } else {
        String::new()
    };
    key(
        &(format!(
            r#"<rect x="34" y="18" width="76" height="10" rx="5" fill="{}"/>{glow}"#,
            if on { g.as_str() } else { D }
        ) + &named(name, 116.0, 28.0, if on { W } else { M }, 80.0, (60.0, 82.0))
            + &text(72.0, if clear() { 108.0 } else { 112.0 }, 22.0, if on { g.as_str() } else { M }, word, "middle")),
        if on { g.as_str() } else { D },
        &if on { mix(g, 0.1) } else { GROUND.to_string() },
    )
}

/// `boost`: the number and its word on the left, a vertical bar on the right; `firing` while it burns.
pub fn boost_key(ctx: &Ctx, v: f64, firing: bool, word: &str) -> String {
    let f = level(ctx, v);
    let h = 112.0 * v / 100.0;
    let mut p = String::new();
    if firing {
        for i in 0..4 {
            let y = 128.0 - ((ctx.t * 9.0 + i as f64 * 28.0) % 112.0);
            if y > 128.0 - h {
                let _ = write!(
                    p,
                    r##"<path d="M108 {}L117 {}L126 {}" fill="none" stroke="#0b0e13" stroke-width="4"/>"##,
                    num(y + 7.0),
                    num(y - 3.0),
                    num(y + 7.0)
                );
            }
        }
    }
    let bar = if firing { O } else { f };
    let ink = if f == ctx.g { W } else { f };
    key(
        &(text(54.0, 34.0, 20.0, M, "Boost", "middle")
            + &text(54.0, 86.0, if v > 99.5 { 40.0 } else { 46.0 }, ink, &num(round(v)), "middle")
            + &text(54.0, 114.0, 18.0, if firing { O } else { M }, word, "middle")
            + &format!(
                r#"<rect x="104" y="16" width="26" height="112" rx="8" fill="{D}"/><rect x="104" y="{}" width="26" height="{}" rx="8" fill="{bar}"/>"#,
                num(128.0 - h),
                num(h)
            )
            + &p),
        bar,
        GROUND,
    )
}

/// The words of the two states of a switch that is not simply on and off (`klapp`): (on, off).
pub fn switch_words(name: &str) -> Option<(&'static str, &'static str)> {
    match name {
        "Fahrwerk" => Some(("draußen", "drin")),
        "Türen" => Some(("offen", "zu")),
        "Schloss" => Some(("zu", "offen")),
        "Ports" => Some(("gesperrt", "frei")),
        _ => None,
    }
}

/// `halt`: a key of a dangerous action in red; `hold` (0 to 1) fills it from below while it is held, a full hold says
/// that the action went off.
pub fn hold_key(name: &str, symbol: Option<&str>, hold: f64) -> String {
    let fill = if hold > 0.0 {
        format!(
            r#"<rect x="8" y="{}" width="128" height="{}" rx="14" fill="{R}" opacity=".45"/>"#,
            num(136.0 - 128.0 * hold),
            num(128.0 * hold)
        )
    } else {
        String::new()
    };
    let word = if hold >= 1.0 { "ausgelöst" } else { name };
    let inner = match symbol {
        Some(body) => symbol_and_name(body, R, name, word),
        None => text(72.0, 118.0, fit(name, 118.0, 23.0), W, word, "middle"),
    };
    key(&(inner + &fill), R, GROUND)
}

/// A value the game does not give: the name and a dash, never a zero.
pub fn unknown_key(ctx: &Ctx, name: &str) -> String {
    key(&(head(name) + &text(72.0, 94.0, 50.0, M, "–", "middle")), &ctx.g, GROUND)
}

/// A warning lamp the game gives no state of: the name and a dash.
pub fn unknown_lamp(name: &str) -> String {
    format!(
        r#"<svg viewBox="0 0 144 144"><rect width="144" height="144" rx="20" fill="{GROUND}"/><rect x="8" y="8" width="128" height="128" rx="15" fill="none" stroke="{D}" stroke-width="4"/>{}{}</svg>"#,
        text(72.0, 70.0, fit(name, 86.0, 30.0), M, name, "middle"),
        text(72.0, 108.0, 34.0, M, "–", "middle")
    )
}

/// `modus`: the flight mode large, the two modes as chips.
pub fn mode_key(name: &str, m: &str) -> String {
    let scm = m == "SCM";
    let f = if scm { O } else { B };
    // The two chips: a little smaller and higher with larger writing on a clear key.
    let (left, step, wide, top) = if clear() { (27, 46, 44, 96) } else { (22, 52, 48, 104) };
    let (base, size) = if clear() { (111.0, SMALLEST) } else { (119.0, 15.0) };
    let mut chips = String::new();
    for (i, x) in ["SCM", "NAV"].iter().enumerate() {
        let on = *x == m;
        let _ = write!(
            chips,
            r#"<rect x="{}" y="{}" width="{}" height="20" rx="6" fill="{}"/>{}"#,
            left + i * step,
            top,
            wide,
            if on { f } else { D },
            text((left + wide / 2 + i * step) as f64, base, size, if on { DARK } else { M }, x, "middle")
        );
    }
    key(&(head(name) + &text(72.0, 90.0, 46.0, f, m, "middle") + &chips), f, GROUND)
}

/// `schild`: the four shield sectors.
pub fn shield_key(ctx: &Ctx, name: &str, v: f64) -> String {
    let f = level(ctx, v);
    let mut s = String::new();
    for i in 0..4 {
        let a = -std::f64::consts::PI * 0.75 + i as f64 * std::f64::consts::FRAC_PI_2;
        let weak = i == 0 && v < 60.0;
        let _ = write!(
            s,
            r#"<path d="{}" fill="none" stroke="{}" stroke-width="10" opacity="{}"/>"#,
            arc(72.0, 88.0, 39.0, a + 0.1, a + std::f64::consts::FRAC_PI_2 - 0.1),
            if weak { R } else { f },
            if weak { num(blink(ctx)) } else { "1".to_string() }
        );
    }
    key(&(head(name) + &s + &text(72.0, 98.0, 28.0, W, &num(v), "middle")), f, GROUND)
}

/// `akt`: an action key with its symbol (the inner part of a Lucide symbol) or only its name; `pressed` lights the ground.
pub fn action_key(name: &str, symbol: Option<&str>, f: &str, pressed: bool) -> String {
    let inner = match symbol {
        Some(body) => symbol_and_name(body, f, name, name),
        None => named(name, 114.0, 29.0, W, 82.0, (68.0, 98.0)),
    };
    key(&inner, f, if pressed { "#26331a" } else { GROUND })
}

/// `nav`: a key of the column of pages: the area large, the page below, one dot for each page of the area.
pub fn side_key(ctx: &Ctx, name: &str, sub: &str, here: bool, dots: u8, dot: u8) -> String {
    let g = &ctx.g;
    let mut d = String::new();
    // Up to eight dots stand 16 apart. More of them move together, so that the row ends before the corner bracket
    // at the bottom right; the dots beside the current one get smaller, the current one keeps its size.
    let step = if dots > 8 { (if clear() { 112.0 } else { 113.0 }) / (f64::from(dots) - 1.0) } else { 16.0 };
    let row = if clear() { 104.0 } else { 118.0 };
    for j in 0..dots {
        let radius = if j == dot { 4.5 } else { f64::min(4.5, step * 0.34) };
        let _ = write!(
            d,
            r#"<circle cx="{}" cy="{row}" r="{}" fill="{}" opacity="{}"/>"#,
            num(72.0 + (j as f64 - (dots as f64 - 1.0) / 2.0) * step),
            num(radius),
            if here { DARK } else { g.as_str() },
            if j == dot { "1" } else { ".28" }
        );
    }
    // The pager is named by an arrow alone: drawn as the symbol at the size of the other symbols of the keys.
    let head = if name == "›" {
        format!(
            r#"<g transform="translate(30 24) scale(3.5)" fill="none" stroke="{}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{}</g>"#,
            if here { DARK } else { W },
            crate::render::icon_body("chevron-right")
        )
    } else {
        // A second line below the sub name needs the room above it.
        let two_below = clear() && label(sub, 104.0, 18.0, M, 82.0, (76.0, 95.0)).1;
        let y = match (clear(), two_below) {
            (false, _) => 72.0,
            (true, false) => 56.0,
            (true, true) => 50.0,
        };
        named(name, 112.0, 29.0, if here { DARK } else { W }, y, (40.0, 62.0))
    };
    let below = if clear() { 82.0 } else { 98.0 };
    key(
        &(head + &named(sub, 104.0, 18.0, if here { "#20300a" } else { M }, below, (76.0, 95.0)) + &d),
        if here { DARK } else { g.as_str() },
        if here { g.as_str() } else { GROUND },
    )
}

/// One phase of the quantum key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuantumPhase {
    Off,
    Charging,
    Charged,
    Ready,
    Aligning,
    Travelling,
    Arriving,
    Arrived,
    Cooling,
}

/// `quant`: the quantum key; `v` is the progress of the phase (0 to 1), `label` the word or the time inside the ring.
/// The ring fills while the drive charges and aligns, and runs empty with the time left on the way and while it cools.
pub fn quantum_key(ctx: &Ctx, phase: QuantumPhase, v: f64, label: &str, name: &str) -> String {
    use QuantumPhase::*;
    let g = &ctx.g;
    let f = match phase {
        Off => M,
        Ready | Arrived => g.as_str(),
        Cooling | Arriving | Aligning => O,
        _ => B,
    };
    if phase == Ready {
        let lit = format!(
            r#"<rect x="8" y="8" width="128" height="128" rx="15" fill="{g}" opacity="{}"/>"#,
            num(0.65 + 0.35 * blink(ctx))
        );
        return key(
            &(lit
                + &text(72.0, 70.0, 28.0, DARK, "SPRUNG", "middle")
                + &text(72.0, 102.0, 28.0, DARK, "BEREIT", "middle")),
            g,
            GROUND,
        );
    }
    let part = match phase {
        Travelling | Arriving | Cooling => 1.0 - v,
        Off => 0.0,
        _ => v,
    };
    let arc_part = if part > 0.01 {
        format!(
            r#"<path d="{}" fill="none" stroke="{f}" stroke-width="9" stroke-linecap="round"/>"#,
            arc(
                72.0,
                90.0,
                37.0,
                -std::f64::consts::FRAC_PI_2,
                -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * 1.999 * part
            )
        )
    } else {
        String::new()
    };
    key(
        &(head(name)
            + &format!(r#"<circle cx="72" cy="90" r="37" fill="none" stroke="{D}" stroke-width="9"/>"#)
            + &arc_part
            + &text(72.0, 97.0, fit(label, 54.0, 24.0), if phase == Off { M } else { W }, label, "middle")),
        f,
        GROUND,
    )
}

/// The font database of the pictures: Lato Bold alone, also answering for `LatoB` and every other family name.
fn resolver() -> &'static usvg::FontdbResolver {
    static RESOLVER: OnceLock<usvg::FontdbResolver> = OnceLock::new();
    RESOLVER.get_or_init(|| {
        usvg::FontdbResolver::new(|| {
            let mut db = usvg::fontdb::Database::new();
            db.load_font_data(LATO.to_vec());
            db.set_serif_family("Lato");
            db.set_sans_serif_family("Lato");
            Arc::new(db)
        })
    })
}

/// The picture of an SVG of `width` × `height` as a pixmap, scaled to that size.
pub fn render(svg: &str, width: u32, height: u32) -> Option<Pixmap> {
    let resolvers = usvg::Resolvers { font: resolver(), ..usvg::Resolvers::default() };
    // The page keeps the space inside `<tspan> %</tspan>`: the browser draws it, so resvg is told to.
    let svg = svg.replacen("<svg ", r#"<svg xml:space="preserve" "#, 1);
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default(), &resolvers).ok()?;
    let size = tree.size();
    let mut pixmap = Pixmap::new(width, height)?;
    let transform = Transform::from_scale(width as f32 / size.width(), height as f32 / size.height());
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Some(pixmap)
}

/// The picture of an SVG under the main colour `main` as PNG.
pub fn png(svg: &str, main: &str, width: u32, height: u32) -> Vec<u8> {
    // Where the main colour is an orange, attention stands in yellow so that it still shows, also in the pictures
    // that do not use the main colour.
    let svg = if main == AMBER { std::borrow::Cow::from(svg.replace(O, YELLOW)) } else { svg.into() };
    render(&svg, width, height).and_then(|p| p.encode_png().ok()).unwrap_or_default()
}

pub mod dials;
mod pulse;
pub use pulse::{Beats, pulse_key};

#[cfg(test)]
pub(crate) mod tests;
