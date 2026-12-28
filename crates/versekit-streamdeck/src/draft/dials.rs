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

//! The fields of the dials (200 × 100), drawn after the design page: the frame with the name of the tab and its dots
//! (`FR`), the nine info fields (`INFO`) and the field of a dial that adjusts or chooses (`regelt`). Every function
//! takes plain values; the telemetry only fills them in, a value the game does not send stands as a dash.

use std::fmt::Write;

use super::{B, Ctx, D, DARK, M, O, R, W, arc, blink, fit, level, num, round, text};

/// The dash that stands for a value the game does not send.
pub const DASH: &str = "–";

/// One field: the tabs of its dial, the one shown, and whether its name is written in the main colour (a dial that
/// adjusts) or in grey (a dial that shows).
pub struct Dial<'a> {
    pub ctx: &'a Ctx,
    pub tabs: &'a [String],
    pub tab: usize,
    pub adjusts: bool,
}

impl Dial<'_> {
    /// `FR`: the frame of a field with the stripe in `f`, the name of the tab and one dot for each tab.
    pub fn frame(&self, inner: &str, f: &str) -> String {
        self.headed(self.tabs.get(self.tab).map_or("", String::as_str), inner, f)
    }

    /// [`Dial::frame`] with `name` in the head in place of the name of the tab.
    fn headed(&self, name: &str, inner: &str, f: &str) -> String {
        let count = self.tabs.len();
        let mut s = format!(
            r##"<svg viewBox="0 0 200 100"><rect width="200" height="100" fill="#0d1218"/><rect x="0" y="10" width="4" height="80" rx="2" fill="{f}"/>"##
        );
        let title = if self.adjusts { self.ctx.g.as_str() } else { M };
        s += &text(14.0, 22.0, fit(name, 166.0 - count as f64 * 13.0, 17.0), title, name, "start");
        if count > 1 {
            for j in 0..count {
                let cx = 188.0 - (count - 1 - j) as f64 * 13.0;
                let fill = if j == self.tab { f } else { D };
                let _ = write!(s, r#"<circle cx="{}" cy="16" r="4" fill="{fill}"/>"#, num(cx));
            }
        }
        s += inner;
        s += "</svg>";
        s
    }

    fn g(&self) -> &str {
        &self.ctx.g
    }
}

/// `sym`: a symbol of the game, `w` wide at `x`, `y`, in the colour `f`.
pub fn sym(name: &str, x: f64, y: f64, w: f64, f: &str) -> String {
    let file = match name {
        "ruhe" => "cig-armistice",
        "uee" => "cig-uee",
        "stern0" => "cig-shield",
        "stern1" => "cig-stars-1",
        "stern2" => "cig-stars-2",
        "stern3" => "cig-stars-3",
        "stern4" => "cig-stars-4",
        "stern5" => "cig-stars-5",
        _ => return String::new(),
    };
    let Some(svg) = versekit_core::cig_icons::part(file) else { return String::new() };
    let view = svg.split("viewBox=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap_or("0 0 64 64");
    let start = svg.find("<svg").and_then(|at| svg[at..].find('>').map(|end| at + end + 1)).unwrap_or(0);
    let end = svg.rfind("</svg>").unwrap_or(svg.len());
    let inner = svg.get(start..end).unwrap_or("").replace("#FFFFFF", "currentColor");
    format!(
        r#"<svg x="{}" y="{}" width="{}" height="{}" viewBox="{view}" color="{f}"><g fill="currentColor">{inner}</g></svg>"#,
        num(x),
        num(y),
        num(w),
        num(w)
    )
}

/// `schildchen`: the shield of the CrimeStat with its stars.
fn shield(c: u8, x: f64, y: f64, w: f64, f: &str) -> String {
    sym("stern0", x, y, w, f) + &if c > 0 { sym(&format!("stern{}", c.min(5)), x, y, w, f) } else { String::new() }
}

/// `gross`: a word or a number large, a line below it.
pub fn big(x: &str, f: &str, line: &str) -> String {
    let mut s = text(14.0, 62.0, fit(x, 174.0, 36.0), f, x, "start");
    if !line.is_empty() {
        s += &text(14.0, 87.0, fit(line, 172.0, 18.0), M, line, "start");
    }
    s
}

/// `zeit`: seconds as minutes and seconds.
pub fn clock(s: f64) -> String {
    format!("{}:{:02}", (s / 60.0).floor() as i64, (s % 60.0).floor() as i64)
}

/// `mini`: rows of a name, a bar and a value; `v` is the share of the bar in per cent.
fn rows(ctx: &Ctx, rows: &[(String, String, f64)]) -> String {
    let n = rows.len() as f64;
    let mut s = String::new();
    for (i, (name, shown, v)) in rows.iter().enumerate() {
        let y = 40.0 + i as f64 * (60.0 / n);
        let f = level(ctx, *v);
        s += &text(14.0, y + 4.0, 16.0, W, name, "start");
        let _ = write!(
            s,
            r#"<rect x="92" y="{}" width="62" height="12" rx="6" fill="{D}"/><rect x="92" y="{}" width="{}" height="12" rx="6" fill="{f}"/>"#,
            num(y - 8.0),
            num(y - 8.0),
            num((62.0 * v / 100.0).max(6.0))
        );
        s += &text(190.0, y + 4.0, 16.0, if f == ctx.g { W } else { f }, shown, "end");
    }
    s
}

/// `bar` of the quantum field: a bar of 12 with a share filled.
fn pill(x: f64, y: f64, w: f64, p: f64, f: &str) -> String {
    format!(
        r#"<rect x="{}" y="{}" width="{}" height="12" rx="6" fill="{D}"/><rect x="{}" y="{}" width="{}" height="12" rx="6" fill="{f}"/>"#,
        num(x),
        num(y),
        num(w),
        num(x),
        num(y),
        num((w * p).max(0.0))
    )
}

/// A bar of 10 or 14 across the field.
fn track(x: f64, y: f64, w: f64, h: f64, p: f64, f: &str) -> String {
    format!(
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{D}"/><rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{f}"/>"#,
        num(x),
        num(y),
        num(w),
        num(h),
        num(h / 2.0),
        num(x),
        num(y),
        num(w * p),
        num(h),
        num(h / 2.0)
    )
}

fn arrow(x: f64, y: f64, m: f64, f: &str) -> String {
    format!(
        r#"<path d="M{} {}L{} {}L{} {}L{} {}Z" fill="{f}"/>"#,
        num(x),
        num(y - 13.0 * m),
        num(x + 10.0 * m),
        num(y + 10.0 * m),
        num(x),
        num(y + 4.0 * m),
        num(x - 10.0 * m),
        num(y + 10.0 * m)
    )
}

/// A reading with at most two decimals, written in the language of the pictures.
fn reading(v: f64) -> String {
    super::decimal(&num((v * 100.0).round() / 100.0))
}

/// The smallest writing of a name on a dial.
const SMALLEST: f64 = 15.0;

/// The width of a text of a dial at `size`, as [`fit`] reckons it.
fn width_of(txt: &str, size: f64) -> f64 {
    txt.chars().count() as f64 * 0.56 * size
}

/// `txt` cut with „…“ where it is wider than `max` at `size`.
fn cut(txt: &str, max: f64, size: f64) -> String {
    if width_of(txt, size) <= max {
        return txt.to_string();
    }
    let room = ((max / (0.56 * size)).floor() as usize).saturating_sub(1);
    let head: String = txt.chars().take(room).collect();
    format!("{}…", head.trim_end())
}

/// A name in at most two lines of `max`: one line as large as it fits down to [`SMALLEST`], else two lines broken at
/// a space, the second cut with „…“. The size is the one both lines are written in.
pub fn name_lines(txt: &str, max: f64, size: f64) -> (Vec<String>, f64) {
    let one = fit(txt, max, size);
    let words: Vec<&str> = txt.split_whitespace().collect();
    if one >= SMALLEST.max(size * 0.75) || words.len() < 2 {
        let size = one.max(SMALLEST);
        return (vec![cut(txt, max, size)], size);
    }
    let two = size.min((size * 0.75).max(SMALLEST));
    let mut at = 1;
    while at + 1 < words.len() && width_of(&words[..at + 1].join(" "), two) <= max {
        at += 1;
    }
    (vec![cut(&words[..at].join(" "), max, two), cut(&words[at..].join(" "), max, two)], two)
}

/// A name of a dial in at most two lines: one line stands at `y`, two begin at `top`.
fn named(x: f64, (y, top): (f64, f64), max: f64, size: f64, f: &str, txt: &str) -> String {
    let (lines, size) = name_lines(txt, max, size);
    let first = if lines.len() > 1 { top } else { y };
    lines.iter().enumerate().map(|(i, line)| text(x, first + i as f64 * size * 1.05, size, f, line, "start")).collect()
}

fn pct(v: Option<f64>) -> String {
    v.map_or_else(|| DASH.to_string(), |v| num(round(v)))
}

// ---------------------------------------------------------------------------------------------------------------
// Pilot

/// What the field of the pilot shows.
pub struct PilotIn {
    pub name: String,
    /// The CrimeStat level, 0 to 5.
    pub crime: Option<u8>,
    pub territory: String,
    /// Whether the place is an armistice zone.
    pub armistice: Option<bool>,
    pub seat: String,
    pub seat_line: String,
    pub on_foot: bool,
}

/// `INFO.pilot`; `view` 1 of the first tab is the ladder of the levels.
pub fn pilot(d: &Dial, p: &PilotIn, view: usize) -> String {
    let c = p.crime.unwrap_or(0);
    let g = d.g().to_string();
    let f = if c >= 3 {
        R.to_string()
    } else if c > 0 {
        O.to_string()
    } else {
        g.clone()
    };
    match (d.tab, view) {
        (0, 1) => {
            let word = p.crime.map_or_else(|| DASH.to_string(), |c| c.to_string());
            let mut s = text(14.0, 52.0, 24.0, if c > 0 { &f } else { W }, &format!("CrimeStat {word}"), "start");
            for j in 0..6u8 {
                let lit = p.crime.is_some() && j <= c;
                let fill = if lit { [g.as_str(), O, O, R, R, R][usize::from(j)] } else { D };
                let opacity = if j == c && c > 0 { blink(d.ctx) } else { 1.0 };
                let x = 14.0 + f64::from(j) * 29.5;
                let _ = write!(
                    s,
                    r#"<rect x="{}" y="64" width="26" height="22" rx="5" fill="{fill}" opacity="{}"/>"#,
                    num(x),
                    num(opacity)
                );
                s +=
                    &text(27.0 + f64::from(j) * 29.5, 81.0, 15.0, if lit { DARK } else { M }, &j.to_string(), "middle");
            }
            d.frame(&s, &f)
        }
        (0, _) => {
            let word = p.crime.map_or_else(|| format!("CS {DASH}"), |level| format!("CS {level}"));
            let glow = if c > 0 { 0.12 + 0.2 * blink(d.ctx) } else { 0.1 };
            let inner = named(14.0, (58.0, 46.0), 112.0, 34.0, W, &p.name)
                + &text(14.0, 86.0, 20.0, &f, &word, "start")
                + &format!(r#"<circle cx="160" cy="62" r="31" fill="{f}" opacity="{}"/>"#, num(glow))
                + &shield(c, 134.0, 32.0, 52.0, &f);
            d.frame(&inner, &f)
        }
        (1, _) => {
            let calm = p.armistice == Some(true);
            let known = p.armistice.is_some();
            let tone = if calm || !known { B } else { O };
            let ground = if known {
                format!(
                    r#"<rect x="4" y="28" width="196" height="72" fill="{tone}" opacity="{}"/>"#,
                    num(if calm { 0.1 } else { 0.08 + 0.06 * blink(d.ctx) })
                )
            } else {
                String::new()
            };
            let uee = if p.territory.to_uppercase().contains("UEE") {
                sym("uee", 12.0, 36.0, 52.0, W)
            } else {
                String::new()
            };
            let state = match p.armistice {
                Some(true) => sym("ruhe", 73.0, 68.0, 20.0, B) + &text(97.0, 85.0, 18.0, B, "Waffenruhe", "start"),
                Some(false) => text(74.0, 86.0, fit("Waffen frei", 112.0, 20.0), O, "Waffen frei", "start"),
                None => text(74.0, 86.0, 20.0, M, DASH, "start"),
            };
            let inner = ground
                + &uee
                // The shield stands to the right of the territory: its writing ends before it.
                + &named(74.0, (56.0, 46.0), 80.0, 30.0, W, &p.territory)
                + &state
                + &shield(c, 158.0, 32.0, 32.0, &f);
            d.frame(&inner, if known { tone } else { &g })
        }
        _ => {
            let inner = if p.on_foot { big("Zu Fuß", W, "kein Sitz") } else { big(&p.seat, W, &p.seat_line) };
            d.frame(&inner, &g)
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Place and travel

/// What the field of the place shows: the name and the line under it at the zoom shown (0 the place itself, 1 the
/// middle of its chain, 2 the star system).
pub struct PlaceIn {
    pub name: String,
    pub line: String,
    pub zoom: usize,
    pub armistice: Option<bool>,
    /// The place was entered a moment ago.
    pub entered: bool,
}

/// `INFO.ort(0)`.
pub fn place(d: &Dial, p: &PlaceIn) -> String {
    let g = d.g();
    let mut s = String::new();
    if p.entered {
        let _ = write!(
            s,
            r#"<rect x="4" y="28" width="196" height="72" fill="{g}" opacity="{}"/>"#,
            num(0.1 + 0.12 * blink(d.ctx))
        );
    }
    let _ = write!(s, r#"<path d="M20 80V42" stroke="{D}" stroke-width="2"/>"#);
    for j in 0..3usize {
        let on = j == p.zoom;
        let _ = write!(
            s,
            r#"<circle cx="20" cy="{}" r="{}" fill="{}"/>"#,
            num(80.0 - j as f64 * 19.0),
            if on { 7 } else { 4 },
            if on { g } else { M }
        );
    }
    s += &text(38.0, 60.0, fit(&p.name, 152.0, 32.0), W, &p.name, "start");
    if p.entered {
        s += &text(38.0, 86.0, 18.0, g, "betreten", "start");
    } else if p.zoom == 0 && p.armistice == Some(true) {
        s += &(sym("ruhe", 37.0, 70.0, 18.0, B) + &text(59.0, 86.0, 17.0, B, "Waffenruhe", "start"));
    } else {
        s += &text(38.0, 86.0, 17.0, M, &p.line, "start");
    }
    d.frame(&s, g)
}

/// What the field of the quantum travel shows.
pub struct TravelIn {
    pub phase: super::QuantumPhase,
    /// How far the phase has come (0 to 1).
    pub v: f64,
    pub destination: String,
    /// The seconds left of the travel.
    pub left: Option<f64>,
    /// The share of the way done (0 to 1).
    pub way: Option<f64>,
    /// "noch 17 Mio. km", "Tempo 0,20 c", "": the three zooms.
    pub zoom_lines: [String; 3],
    pub zoom: usize,
    /// The time to the jump the field of "ready" shows.
    pub eta: String,
    /// The shares of the charge and of the alignment (0 to 1).
    pub charge: f64,
    pub align: f64,
    /// How far the cooling has come (0 to 1), where it is known.
    pub cool: Option<f64>,
}

/// `reise()`.
pub fn travel(d: &Dial, q: &TravelIn) -> String {
    use super::QuantumPhase::*;
    let g = d.g().to_string();
    let dest = q.destination.as_str();
    let flight = |f: &str| {
        let p = q.way.unwrap_or(0.0);
        let rest = q.left.map_or_else(|| DASH.to_string(), clock);
        text(14.0, 52.0, fit(dest, 100.0, 28.0), W, dest, "start")
            + &text(188.0, 54.0, 32.0, f, &rest, "end")
            + &pill(14.0, 64.0, 174.0, p, f)
            + &text(14.0, 95.0, 16.0, M, &q.zoom_lines[q.zoom.min(2)], "start")
            + &format!(r#"<path d="M{} 60l7 10l-7 10z" fill="{W}"/>"#, num(14.0 + 174.0 * p))
    };
    let (inner, f): (String, String) = match q.phase {
        Off => (big("Antrieb aus", M, "NAV-Modus einschalten"), D.to_string()),
        Charging => (
            text(14.0, 50.0, 20.0, B, "lädt", "start")
                + &text(188.0, 50.0, 24.0, W, &format!("{} %", num(round(q.v * 100.0))), "end")
                + &pill(14.0, 60.0, 84.0, q.charge.min(1.0), B)
                + &pill(104.0, 60.0, 84.0, q.align.max(0.0), B)
                + &text(14.0, 93.0, 16.0, M, "laden", "start")
                + &text(104.0, 93.0, 16.0, M, "ausrichten", "start"),
            B.to_string(),
        ),
        Charged => (big("Geladen", W, "jetzt Ziel wählen"), B.to_string()),
        Ready => (
            format!(
                r#"<rect x="104" y="30" width="88" height="62" rx="10" fill="{g}" opacity="{}"/>"#,
                num(0.65 + 0.35 * blink(d.ctx))
            ) + &text(148.0, 57.0, 19.0, DARK, "SPRUNG", "middle")
                + &text(148.0, 80.0, 19.0, DARK, "BEREIT", "middle")
                + &text(14.0, 58.0, fit(dest, 84.0, 27.0), W, dest, "start")
                + &text(14.0, 86.0, 18.0, &g, &q.eta, "start"),
            g.clone(),
        ),
        Aligning => (
            text(14.0, 58.0, 27.0, W, dest, "start")
                + &text(14.0, 86.0, 20.0, O, "richtet aus …", "start")
                + &format!(r#"<circle cx="166" cy="62" r="22" fill="none" stroke="{D}" stroke-width="6"/>"#)
                + &format!(
                    r#"<path d="{}" fill="none" stroke="{O}" stroke-width="6"/>"#,
                    arc(166.0, 62.0, 22.0, d.ctx.t * 0.4, d.ctx.t * 0.4 + 1.6)
                ),
            O.to_string(),
        ),
        Travelling => (flight(B), B.to_string()),
        Arriving => (flight(O), O.to_string()),
        Arrived => (
            format!(
                r#"<rect x="4" y="28" width="196" height="72" fill="{g}" opacity="{}"/>"#,
                num(0.15 + 0.2 * blink(d.ctx))
            ) + &big(dest, W, "angekommen"),
            g.clone(),
        ),
        Cooling => (
            match q.cool {
                Some(v) => {
                    text(14.0, 56.0, 21.0, O, "kühlt ab", "start")
                        + &text(188.0, 56.0, 26.0, W, &format!("{} %", num(round((1.0 - v) * 100.0))), "end")
                        + &pill(14.0, 68.0, 174.0, 1.0 - v, O)
                }
                None => text(14.0, 56.0, 21.0, O, "kühlt ab", "start") + &pill(14.0, 68.0, 174.0, 0.0, O),
            },
            O.to_string(),
        ),
    };
    d.frame(&inner, &f)
}

// ---------------------------------------------------------------------------------------------------------------
// Contract

/// What the field of the contract shows.
pub struct ContractIn {
    pub title: Option<String>,
    /// Who gave the contract; shown only under a title of one line.
    pub giver: Option<String>,
    /// The reward as written, where the game data state one.
    pub reward: Option<String>,
    pub goals: Option<(u32, u32)>,
    pub left: String,
    /// The time is almost up.
    pub urgent: bool,
    pub objective: String,
    /// The moment the objective was shown first, on the clock of the pictures.
    pub since: f64,
    /// A banner over the field for a few seconds: a new objective, a finished one, a finished contract.
    pub banner: Option<Banner>,
}

/// The banner of the contract field: two lines on a filled ground that blinks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Banner {
    pub first: String,
    pub second: String,
    /// A new objective stands in orange, a finished one in the colour of the deck.
    pub attention: bool,
}

/// Breaks an objective into the two lines of the field: the first up to 13 letters at a space, padded so that the
/// letters of both lines type out one after the other.
fn two_lines(objective: &str) -> String {
    let words: Vec<&str> = objective.split_whitespace().collect();
    let (mut first, mut rest) = (String::new(), String::new());
    for word in words {
        let fits = first.chars().count() + word.chars().count() + usize::from(!first.is_empty()) <= 13;
        if rest.is_empty() && (fits || first.is_empty()) {
            if !first.is_empty() {
                first.push(' ');
            }
            first += word;
        } else {
            if !rest.is_empty() {
                rest.push(' ');
            }
            rest += word;
        }
    }
    let mut first: Vec<char> = first.chars().collect();
    let mut rest: Vec<char> = rest.chars().collect();
    first.truncate(13);
    if rest.len() > 13 {
        rest.truncate(12);
        rest.push('…');
    }
    let pad = 13 - first.len();
    first.iter().collect::<String>() + &" ".repeat(pad) + &rest.iter().collect::<String>()
}

/// `INFO.auftrag`.
pub fn contract(d: &Dial, c: &ContractIn) -> String {
    let g = d.g();
    if let Some(banner) = &c.banner {
        let f = if banner.attention { O } else { g };
        let s = format!(
            r#"<rect x="10" y="30" width="182" height="62" rx="10" fill="{f}" opacity="{}"/>"#,
            num(0.75 + 0.25 * blink(d.ctx))
        ) + &text(101.0, 60.0, fit(&banner.first, 160.0, 27.0), "#0b0e13", &banner.first, "middle")
            + &text(101.0, 82.0, 17.0, "#0b0e13", &banner.second, "middle");
        return d.frame(&s, f);
    }
    let Some(title) = c.title.as_deref() else {
        return d.frame(&text(100.0, 64.0, 25.0, M, "kein Auftrag", "middle"), D);
    };
    if d.tab == 1 {
        let z: Vec<char> = two_lines(&c.objective).chars().collect();
        let n = (((d.ctx.t - c.since) / 1.2).floor().max(0.0) as usize).min(z.len());
        let typed: Vec<char> = z[..n].to_vec();
        let first: String = typed.iter().take(13).collect();
        let second: String = typed.iter().skip(13).collect();
        let mut s = text(14.0, 52.0, 23.0, W, &first, "start") + &text(14.0, 80.0, 23.0, W, &second, "start");
        if n < z.len() || blink(d.ctx) > 0.6 {
            let col = if n > 13 { n - 13 } else { n.min(9) };
            let x = (16.0 + col as f64 * 12.0).min(184.0);
            let _ = write!(
                s,
                r#"<rect x="{}" y="{}" width="9" height="20" fill="{O}"/>"#,
                num(x),
                if n > 13 { 62 } else { 34 }
            );
        }
        return d.frame(&s, O);
    }
    let f = if c.urgent { R } else { g };
    // A title too long for two lines loses the note of the reputation at its end first.
    let short = match title.rfind(" [") {
        Some(at) if title.ends_with(']') && width_of(title, SMALLEST) > 2.0 * 174.0 => &title[..at],
        _ => title,
    };
    let giver = c.giver.as_deref().filter(|_| name_lines(short, 174.0, 26.0).0.len() == 1);
    let line = if giver.is_some() { 45.0 } else { 52.0 };
    let mut s = named(14.0, (line, 42.0), 174.0, 26.0, W, short);
    if let Some(giver) = giver {
        s += &text(14.0, 63.0, SMALLEST, M, &cut(giver, 174.0, SMALLEST), "start");
    }
    // The marks of the goals keep to the left of x 74; beside them the time shrinks to the room that is left.
    match c.goals {
        Some((done, total)) if total <= 4 => {
            for j in 0..total {
                let _ = write!(
                    s,
                    r#"<rect x="{}" y="68" width="12" height="16" rx="4" fill="{}"/>"#,
                    num(14.0 + f64::from(j) * 16.0),
                    if j < done { g } else { D }
                );
            }
        }
        Some((done, total)) => s += &track(14.0, 68.0, 60.0, 16.0, f64::from(done) / f64::from(total), g),
        None => {}
    }
    let size = if c.goals.is_some() { fit(&c.left, 116.0, 27.0) } else { 27.0 };
    s += &text(188.0, 87.0, size, if c.urgent { R } else { W }, &c.left, "end");
    match c.reward.as_deref() {
        Some(reward) => d.headed(reward, &s, f),
        None => d.frame(&s, f),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Instruments

/// What the field of the instruments shows.
pub struct InstrIn {
    pub heading: Option<f64>,
    pub speed: String,
    /// The line under the speed: the unit, and the limit where there is one.
    pub speed_note: String,
    /// The latest speeds as heights of the trace, in the units of the page (a pixel is 1.1 of them).
    pub speed_trace: Vec<f64>,
    pub altitude: String,
    pub altitude_unit: String,
    /// The climb rate in metres per second.
    pub climb: Option<f64>,
    /// The climb rate as the grid writes it (`+18`).
    pub climb_text: String,
    pub density: String,
    /// The density as a share of the full bar (0 to 1).
    pub density_share: f64,
    pub density_word: String,
    pub g: Option<f64>,
    pub g_text: String,
    pub g_most: String,
}

/// The size of a number beside a unit: 36 up to four letters, smaller where it would run into the unit.
fn number_size(shown: &str) -> f64 {
    if shown.chars().count() <= 4 { 36.0 } else { fit(shown, 74.0, 36.0) }
}

fn kursband(ctx: &Ctx, h: f64) -> String {
    let names = [(0, "N"), (45, "NO"), (90, "O"), (135, "SO"), (180, "S"), (225, "SW"), (270, "W"), (315, "NW")];
    let mut s = String::new();
    let base = round(h) as i64;
    for dd in -60..=60i64 {
        let w = ((base + dd) % 360 + 360) % 360;
        if w % 15 == 0 {
            let x = 100.0 + (base + dd) as f64 - h;
            let x = 100.0 + (x - 100.0) * 1.5;
            let name = names.iter().find(|(deg, _)| *deg == w).map(|(_, n)| *n);
            let _ = write!(
                s,
                r#"<rect x="{}" y="64" width="2" height="{}" fill="{M}"/>"#,
                num(x - 1.0),
                if name.is_some() { 14 } else { 8 }
            );
            if let Some(n) = name {
                s += &text(x, 96.0, 17.0, &ctx.g, n, "middle");
            }
        }
    }
    text(100.0, 54.0, 30.0, W, &format!("{}°", num(round(h))), "middle") + &s
}

/// `INFO.instr`.
pub fn instruments(d: &Dial, i: &InstrIn) -> String {
    let g = d.g();
    let gv = i.g.unwrap_or(0.0);
    let frame_colour = if d.tab == 5 && gv > 5.0 { O } else { g };
    let inner = match d.tab {
        0 => {
            let heading = i.heading.map_or_else(|| DASH.to_string(), |h| format!("{}°", num(round(h))));
            let cells = [
                ("Kurs", heading),
                ("Tempo", i.speed.clone()),
                ("Höhe", i.altitude.clone()),
                ("Steig", i.climb_text.clone()),
                ("Luft", i.density.clone()),
                ("G", i.g_text.clone()),
            ];
            let mut s = String::new();
            for (j, (name, value)) in cells.iter().enumerate() {
                let x = 14.0 + (j % 3) as f64 * 62.0;
                s += &text(x, if j < 3 { 40.0 } else { 74.0 }, 13.0, M, name, "start");
                s += &text(x, if j < 3 { 59.0 } else { 93.0 }, fit(value, 50.0, 18.0), W, value, "start");
            }
            s
        }
        1 => match i.heading {
            Some(h) => kursband(d.ctx, h),
            None => text(100.0, 54.0, 30.0, W, DASH, "middle"),
        },
        2 => {
            let mut s = text(14.0, 66.0, fit(&i.speed, 92.0, 42.0), W, &i.speed, "start")
                + &text(14.0, 88.0, 16.0, M, &i.speed_note, "start");
            if i.speed_trace.len() > 1 {
                let mut path = String::new();
                for (j, y) in i.speed_trace.iter().enumerate() {
                    let _ = write!(
                        path,
                        "{}{} {}",
                        if j == 0 { "M" } else { "L" },
                        num(112.0 + j as f64 * 76.0 / 39.0),
                        num(88.0 - y * 1.1)
                    );
                }
                let _ = write!(s, r#"<path d="{path}" fill="none" stroke="{g}" stroke-width="4"/>"#);
            }
            s
        }
        3 => {
            let mut s = text(14.0, 62.0, number_size(&i.altitude), W, &i.altitude, "start")
                + &text(90.0, 62.0, 18.0, M, &i.altitude_unit, "start");
            if let Some(climb) = i.climb {
                // The triangle is drawn: the font has none.
                let tip = if climb >= 0.0 { "M23.5 75L30 87H17Z" } else { "M17 75H30L23.5 87Z" };
                let _ = write!(s, r#"<path d="{tip}" fill="{g}"/>"#);
                s += &text(37.0, 88.0, 18.0, g, &format!("{} m/s", num(round(climb.abs()))), "start");
            } else {
                s += &text(14.0, 88.0, 18.0, M, DASH, "start");
            }
            let _ = write!(
                s,
                r#"<rect x="150" y="34" width="10" height="56" rx="5" fill="{D}"/><rect x="142" y="{}" width="26" height="6" rx="3" fill="{g}"/>"#,
                num(52.0 + 6.0 * (d.ctx.t * 0.06).sin())
            );
            s + &text(174.0, 42.0, 12.0, M, "20", "start") + &text(174.0, 90.0, 12.0, M, "0", "start")
        }
        4 => {
            let mut s = text(14.0, 62.0, number_size(&i.density), W, &i.density, "start")
                + &text(90.0, 62.0, 16.0, M, "kg/m³", "start");
            s += &track(14.0, 74.0, 174.0, 12.0, i.density_share.clamp(0.0, 1.0), B);
            if !i.density_word.is_empty() {
                s += &text(188.0, 62.0, 18.0, B, &i.density_word, "end");
            }
            s
        }
        _ => {
            let mut s = text(14.0, 62.0, fit(&i.g_text, 66.0, 38.0), if gv > 5.0 { O } else { W }, &i.g_text, "start")
                + &text(80.0, 62.0, 18.0, M, "g", "start");
            if !i.g_most.is_empty() {
                s += &text(188.0, 62.0, 17.0, M, &format!("höchste {}", i.g_most), "end");
            }
            let _ = write!(
                s,
                r##"<defs><linearGradient id="gg"><stop offset="0" stop-color="{g}"/><stop offset=".55" stop-color="{O}"/><stop offset="1" stop-color="{R}"/></linearGradient></defs><rect x="14" y="76" width="174" height="12" rx="6" fill="url(#gg)"/><rect x="{}" y="70" width="6" height="24" rx="3" fill="{W}"/>"##,
                num(14.0 + 168.0 * gv / 12.0)
            );
            s
        }
    };
    d.frame(&inner, frame_colour)
}

// ---------------------------------------------------------------------------------------------------------------
// Ship

/// What the field of the ship shows.
pub struct ShipIn {
    pub name: Option<String>,
    pub shield: Option<f64>,
    /// The four sectors of the shield in per cent.
    pub sides: [f64; 4],
    pub hull: Option<f64>,
    pub hydrogen: Option<f64>,
    pub quantum: Option<f64>,
    pub charging: bool,
    pub countermeasures: String,
    pub jammers: String,
    pub group: String,
    /// Who built the ship, where the game says it.
    pub maker: Option<String>,
    /// The names of the weapons fitted, one for each.
    pub weapons: Vec<String>,
}

/// The weapons fitted as two lines at most: each name once, with how often it is fitted; `+n` counts the names
/// that found no line.
fn weapon_lines(names: &[String]) -> Vec<String> {
    let mut kinds: Vec<(&str, usize)> = Vec::new();
    for name in names {
        match kinds.iter_mut().find(|(kind, _)| kind == name) {
            Some((_, count)) => *count += 1,
            None => kinds.push((name, 1)),
        }
    }
    let mut lines: Vec<String> = kinds
        .iter()
        .take(2)
        .map(|(name, count)| if *count > 1 { format!("{count}× {name}") } else { (*name).to_string() })
        .collect();
    if let (true, Some(last)) = (kinds.len() > 2, lines.last_mut()) {
        let _ = write!(last, " +{}", kinds.len() - 2);
    }
    lines
}

/// `kreis`: the four sectors of the shield round the point `at` with the radius and the stroke width of `ring`.
fn sectors(s: &mut String, ctx: &Ctx, sides: &[f64; 4], charging: bool, at: (f64, f64), ring: (f64, f64)) {
    let ((x, y), (r, width)) = (at, ring);
    for (j, w) in sides.iter().enumerate() {
        let a0 = -std::f64::consts::PI * 0.75 + j as f64 * std::f64::consts::FRAC_PI_2 + 0.1;
        let a1 = a0 + std::f64::consts::FRAC_PI_2 - 0.2;
        let f = if *w < 25.0 {
            R
        } else if *w < 60.0 {
            O
        } else if charging {
            B
        } else {
            ctx.g.as_str()
        };
        let _ =
            write!(s, r#"<path d="{}" fill="none" stroke="{D}" stroke-width="{}"/>"#, arc(x, y, r, a0, a1), num(width));
        if *w > 1.0 {
            let _ = write!(
                s,
                r#"<path d="{}" fill="none" stroke="{f}" stroke-width="{}" opacity="{}"/>"#,
                arc(x, y, r, a0, a0 + (a1 - a0) * (w / 100.0).min(1.0)),
                num(width),
                if *w < 25.0 { num(blink(ctx)) } else { "1".to_string() }
            );
        }
    }
}

/// `INFO.schiff`.
pub fn ship(d: &Dial, sh: &ShipIn) -> String {
    let ctx = d.ctx;
    let g = d.g();
    let Some(name) = sh.name.as_deref() else {
        return d.frame(&text(100.0, 64.0, 25.0, M, "kein Schiff", "middle"), D);
    };
    let gone = sh.shield == Some(0.0);
    let v = sh.shield.unwrap_or(0.0);
    let sf = if gone {
        R
    } else if sh.charging {
        B
    } else if sh.shield.is_some() {
        level(ctx, v)
    } else {
        M
    };
    let hull = sh.hull.unwrap_or(0.0);
    let hull_colour = if sh.hull.is_some() { level(ctx, hull) } else { M };
    let empty = sh.hydrogen.is_some_and(|h| h < 20.0);
    let wall = if gone {
        format!(
            r#"<rect x="4" y="0" width="4" height="100" fill="{R}" opacity="{0}"/><rect x="194" y="0" width="6" height="100" fill="{R}" opacity="{0}"/>"#,
            num(blink(ctx))
        )
    } else {
        String::new()
    };
    let white_if_main = |c: &str| if c == g { W.to_string() } else { c.to_string() };
    let inner = match d.tab {
        0 => {
            let mut s = String::new();
            sectors(&mut s, ctx, &sh.sides, sh.charging, (34.0, 56.0), (22.0, 6.0));
            s += &arrow(34.0, 56.0, 0.9, hull_colour);
            match sh.maker.as_deref() {
                Some(maker) => {
                    s += &text(66.0, 36.0, fit(maker, 122.0, 12.0), M, maker, "start");
                    s += &text(66.0, 55.0, fit(name, 122.0, 22.0), W, name, "start");
                }
                None => s += &text(66.0, 50.0, fit(name, 122.0, 30.0), W, name, "start"),
            }
            let cells = [
                ("Sch", if gone { "weg".to_string() } else { pct(sh.shield) }, sf),
                ("Hül", pct(sh.hull), hull_colour),
                ("H₂", pct(sh.hydrogen), sh.hydrogen.map_or(M, |h| level(ctx, h))),
                ("Q", pct(sh.quantum), g),
            ];
            for (j, (n, w, f)) in cells.iter().enumerate() {
                let x = 66.0 + j as f64 * 33.0;
                s += &text(x, 70.0, 12.0, M, n, "start");
                s += &text(x, 91.0, fit(w, 27.0, 18.0), &white_if_main(f), w, "start");
            }
            s
        }
        1 => {
            let mut s = String::new();
            sectors(&mut s, ctx, &sh.sides, sh.charging, (46.0, 60.0), (31.0, 8.0));
            let _ = write!(s, r#"<circle cx="46" cy="60" r="20" fill="none" stroke="{D}" stroke-width="5"/>"#);
            let _ = write!(
                s,
                r#"<path d="{}" fill="none" stroke="{hull_colour}" stroke-width="5"/>"#,
                arc(
                    46.0,
                    60.0,
                    20.0,
                    -std::f64::consts::FRAC_PI_2,
                    -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * 1.999 * hull / 100.0
                )
            );
            s += &arrow(46.0, 60.0, 0.8, W);
            s += &text(92.0, 48.0, 15.0, M, "Schild", "start");
            let shield_text = if gone { "weg".to_string() } else { pct(sh.shield) };
            s += &text(
                188.0,
                50.0,
                if gone { fit("weg", 50.0, 22.0) } else { 27.0 },
                &white_if_main(sf),
                &shield_text,
                "end",
            );
            s += &text(92.0, 72.0, 15.0, M, "Hülle", "start");
            s += &text(188.0, 74.0, 27.0, &white_if_main(hull_colour), &pct(sh.hull), "end");
            let (word, colour) = if gone {
                ("ausgefallen", R)
            } else if sh.charging {
                ("lädt auf", B)
            } else if sh.sides[0] < 60.0 && sh.shield.is_some() {
                ("vorn schwach", O)
            } else if sh.shield.is_some() && sh.sides.iter().any(|w| *w < 60.0) {
                ("schwach", O)
            } else if sh.shield.is_some() {
                ("rundum gut", M)
            } else {
                (DASH, M)
            };
            s + &text(92.0, 94.0, 15.0, colour, word, "start")
        }
        2 => {
            let mut s = String::new();
            for (j, (n, w)) in [("Wasserstoff", sh.hydrogen), ("Quantum", sh.quantum)].iter().enumerate() {
                let y = j as f64 * 36.0;
                s += &text(14.0, 46.0 + y, 15.0, M, n, "start");
                if w.is_some_and(|w| w < 20.0) {
                    let _ = write!(
                        s,
                        r#"<rect x="102" y="{}" width="42" height="17" rx="8" fill="{R}" opacity="{}"/>"#,
                        num(33.0 + y),
                        num(blink(ctx))
                    );
                    s += &text(123.0, 46.0 + y, 12.0, W, "LEER", "middle");
                }
                let shown = w.map_or_else(|| DASH.to_string(), |w| format!("{} %", num(round(w))));
                s += &text(188.0, 48.0 + y, 23.0, if w.is_some_and(|w| w < 20.0) { R } else { W }, &shown, "end");
                let share = w.unwrap_or(0.0) / 100.0;
                let colour = w.map_or(M, |w| level(ctx, w));
                let _ = write!(
                    s,
                    r#"<rect x="14" y="{}" width="174" height="10" rx="5" fill="{D}"/><rect x="14" y="{}" width="{}" height="10" rx="5" fill="{colour}"/>"#,
                    num(52.0 + y),
                    num(52.0 + y),
                    num(174.0 * share)
                );
            }
            s
        }
        _ if !sh.weapons.is_empty() => {
            let mut s = String::new();
            for (j, line) in weapon_lines(&sh.weapons).iter().enumerate() {
                s += &text(14.0, 46.0 + j as f64 * 21.0, fit(line, 176.0, 17.0), W, line, "start");
            }
            for (j, (n, w)) in [("Täusch", &sh.countermeasures), ("Stör", &sh.jammers)].iter().enumerate() {
                let x = 14.0 + j as f64 * 96.0;
                s += &text(x, 92.0, 14.0, M, n, "start");
                s += &text(x + 80.0, 92.0, 20.0, W, w, "end");
            }
            s
        }
        _ => {
            let mut s = text(14.0, 48.0, 15.0, M, "Gruppe", "start")
                + &text(14.0, 82.0, fit(&format!("{} Waffen", sh.group), 90.0, 26.0), W, &sh.group, "start");
            for (j, (n, w)) in [("Täusch", &sh.countermeasures), ("Stör", &sh.jammers)].iter().enumerate() {
                let x = 124.0 + j as f64 * 46.0;
                s += &text(x, 48.0, 14.0, M, n, "middle");
                s += &text(x, 84.0, 32.0, W, w, "middle");
            }
            s
        }
    };
    d.frame(
        &(wall + &inner),
        if gone || empty {
            R
        } else if sh.shield.is_some() {
            level(ctx, v)
        } else {
            g
        },
    )
}

// ---------------------------------------------------------------------------------------------------------------
// Performance and VerseKit

/// How the game runs, for the field of the performance.
pub enum Game {
    Running,
    Off,
}

/// What the field of the performance shows.
pub struct PerformanceIn {
    pub game: Game,
    pub fps: Option<f64>,
    pub series: Vec<f64>,
    pub load: Vec<(String, String, f64)>,
    pub ping: String,
    pub server: String,
    pub status_line: String,
    /// The note that stands in place of the readings where the game sends none.
    pub note: Option<String>,
}

/// `INFO.fps`.
pub fn performance(d: &Dial, p: &PerformanceIn) -> String {
    let ctx = d.ctx;
    let g = d.g();
    let state = match p.game {
        Game::Off => Some((big("Spiel aus", M, "wartet auf Star Citizen"), D)),
        Game::Running => None,
    };
    if let Some((inner, f)) = state {
        return d.frame(&inner, f);
    }
    if d.tab == 3 {
        return d.frame(&big("Im Spiel", g, &p.status_line), g);
    }
    if let Some(note) = &p.note {
        return d.frame(&note_lines(note), M);
    }
    match d.tab {
        0 => {
            let fps = p.fps.unwrap_or(0.0);
            let f = if p.fps.is_none() {
                M
            } else if fps < 30.0 {
                R
            } else if fps < 50.0 {
                O
            } else {
                g
            };
            let shown = pct(p.fps);
            let mut s = text(14.0, 70.0, 50.0, if f == g { W } else { f }, &shown, "start");
            if !p.series.is_empty() {
                let low = p.series.iter().copied().fold(f64::INFINITY, f64::min);
                let high = p.series.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                s += &text(14.0, 92.0, 15.0, M, &format!("min {} · max {}", reading(low), reading(high)), "start");
                let mut path = String::new();
                for (j, y) in p.series.iter().enumerate() {
                    let _ = write!(
                        path,
                        "{}{} {}",
                        if j == 0 { "M" } else { "L" },
                        num(98.0 + j as f64 * 90.0 / 39.0),
                        num(88.0 - y * 0.62)
                    );
                }
                let _ = write!(s, r#"<path d="{path}" fill="none" stroke="{f}" stroke-width="4"/>"#);
            }
            d.frame(&s, f)
        }
        1 => d.frame(&rows(ctx, &p.load).replace(R, g), g),
        _ => {
            let ms = p.ping.as_str();
            let x = if ms.chars().count() <= 2 { 62.0 } else { 14.0 + ms.chars().count() as f64 * 22.0 };
            let s = text(14.0, 62.0, 36.0, W, ms, "start")
                + &text(x, 62.0, 17.0, M, "ms", "start")
                + &text(188.0, 62.0, 36.0, g, &p.server, "end")
                + &text(14.0, 88.0, 16.0, M, "Ping", "start")
                + &text(188.0, 88.0, 16.0, M, "Server-FPS", "end");
            d.frame(&s, g)
        }
    }
}

/// A calm note of up to two lines in the middle of a field.
pub fn note_lines(note: &str) -> String {
    let words: Vec<&str> = note.split_whitespace().collect();
    let (mut a, mut b) = (String::new(), String::new());
    for w in words {
        if b.is_empty() && a.chars().count() + w.chars().count() < 22 {
            if !a.is_empty() {
                a.push(' ');
            }
            a += w;
        } else {
            if !b.is_empty() {
                b.push(' ');
            }
            b += w;
        }
    }
    if b.is_empty() {
        text(100.0, 62.0, fit(&a, 176.0, 22.0), M, &a, "middle")
    } else {
        text(100.0, 52.0, fit(&a, 176.0, 19.0), M, &a, "middle")
            + &text(100.0, 78.0, fit(&b, 176.0, 19.0), M, &b, "middle")
    }
}

/// What the field of VerseKit shows: the large value, its colour and the line under it, for each tab.
pub struct VerseIn {
    pub value: String,
    pub line: String,
    pub tone: Tone,
}

/// The colour of the large value of the field of VerseKit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    White,
    Orange,
    Main,
}

/// `INFO.vk`.
pub fn verse(d: &Dial, v: &VerseIn) -> String {
    let g = d.g();
    let colour = match v.tone {
        Tone::White => W,
        Tone::Orange => O,
        Tone::Main => g,
    };
    // The line of the balance says by its sign whether money came in or went out.
    let sign = if d.tab != 0 {
        None
    } else if v.line.contains('+') {
        Some(super::GAIN)
    } else if v.line.contains('−') {
        Some(R)
    } else {
        None
    };
    let inner = match sign {
        Some(ink) => big(&v.value, colour, "") + &text(14.0, 87.0, fit(&v.line, 172.0, 18.0), ink, &v.line, "start"),
        None => big(&v.value, colour, &v.line),
    };
    d.frame(&inner, if d.tab == 1 { O } else { g })
}

// ---------------------------------------------------------------------------------------------------------------
// Adjusting

/// What a dial that adjusts shows: a value between − and + with its bar, or a name between ‹ and › from a list.
pub enum Adjust {
    /// A value with its share where it is one; the bar stands empty without.
    Value { value: String, share: Option<f64> },
    /// A name, and its place in the list where the list is known.
    Choice { name: String, position: Option<(usize, usize)> },
}

/// `regelt`.
pub fn adjust(d: &Dial, a: &Adjust) -> String {
    let g = d.g();
    let inner = match a {
        Adjust::Choice { name, position } => {
            // The names to choose from are the game's own words: they are not run through the name lists.
            let mut s =
                super::text_raw(100.0, 64.0, super::fit_raw(name, 122.0, 30.0), W, &super::escape(name), "middle")
                    + &text(20.0, 66.0, 38.0, g, "‹", "middle")
                    + &text(180.0, 66.0, 38.0, g, "›", "middle");
            if let Some((at, count)) = position {
                s += &text(100.0, 90.0, 16.0, M, &format!("{} von {}", at + 1, count), "middle");
            }
            s
        }
        Adjust::Value { value, share } => {
            text(100.0, 62.0, 38.0, W, value, "middle")
                + &text(22.0, 64.0, 38.0, g, "−", "middle")
                + &text(178.0, 64.0, 38.0, g, "+", "middle")
                + &track(14.0, 76.0, 174.0, 14.0, share.unwrap_or(0.0).clamp(0.0, 1.0), g)
        }
    };
    d.frame(&inner, g)
}

// ---------------------------------------------------------------------------------------------------------------
// Body

/// What the field of the body shows.
pub struct VitalsIn {
    pub oxygen: Option<f64>,
    pub hunger: Option<f64>,
    pub thirst: Option<f64>,
    pub health: String,
    pub pulse: String,
    pub body_temperature: String,
    pub outside_temperature: String,
    pub radiation: String,
    pub air: String,
    /// A need is critical: the frame blinks red.
    pub alert: bool,
}

/// The field of the body: the needs as bars, oxygen large, hunger and thirst as bars, the temperatures.
pub fn vitals(d: &Dial, v: &VitalsIn) -> String {
    let ctx = d.ctx;
    let g = d.g();
    let share_text = |x: Option<f64>| x.map_or_else(|| DASH.to_string(), |x| format!("{} %", num(round(x))));
    let inner = match d.tab {
        0 => {
            let need = |name: &str, x: Option<f64>| {
                (name.to_string(), x.map_or_else(|| DASH.to_string(), |x| num(round(x))), x.unwrap_or(0.0))
            };
            rows(ctx, &[need("Sauerstoff", v.oxygen), need("Hunger", v.hunger), need("Durst", v.thirst)])
        }
        1 => {
            let x = v.oxygen.unwrap_or(0.0);
            let mut s = text(
                14.0,
                62.0,
                fit(&share_text(v.oxygen), 120.0, 38.0),
                if x < 20.0 && v.oxygen.is_some() { R } else { W },
                &share_text(v.oxygen),
                "start",
            );
            s += &track(14.0, 74.0, 174.0, 12.0, x / 100.0, v.oxygen.map_or(M, |x| level(ctx, x)));
            if !v.air.is_empty() {
                s += &text(188.0, 62.0, 18.0, M, &v.air, "end");
            }
            s
        }
        2 => {
            let mut s = String::new();
            for (j, (n, w)) in [("Hunger", v.hunger), ("Durst", v.thirst)].iter().enumerate() {
                let y = j as f64 * 36.0;
                s += &text(14.0, 46.0 + y, 15.0, M, n, "start");
                s += &text(
                    188.0,
                    48.0 + y,
                    23.0,
                    if w.is_some_and(|w| w < 20.0) { R } else { W },
                    &share_text(*w),
                    "end",
                );
                let _ = write!(
                    s,
                    r#"<rect x="14" y="{}" width="174" height="10" rx="5" fill="{D}"/><rect x="14" y="{}" width="{}" height="10" rx="5" fill="{}"/>"#,
                    num(52.0 + y),
                    num(52.0 + y),
                    num(174.0 * w.unwrap_or(0.0) / 100.0),
                    w.map_or(M, |w| level(ctx, w))
                );
            }
            s
        }
        _ => {
            let mut s = String::new();
            for (j, (n, w)) in
                [("Körper", &v.body_temperature), ("Außen", &v.outside_temperature), ("Strahlung", &v.radiation)]
                    .iter()
                    .enumerate()
            {
                let x = 14.0 + j as f64 * 62.0;
                s += &text(x, 44.0, 13.0, M, n, "start");
                s += &text(x, 66.0, fit(w, 56.0, 24.0), W, w, "start");
            }
            s += &text(14.0, 92.0, 16.0, M, &format!("Puls {}", v.pulse), "start");
            s += &text(188.0, 92.0, 16.0, M, &format!("Leben {}", v.health), "end");
            s
        }
    };
    let alert = if v.alert {
        format!(
            r#"<rect x="2" y="2" width="196" height="96" rx="10" fill="none" stroke="{R}" stroke-width="4" opacity="{}"/>"#,
            num(blink(ctx))
        )
    } else {
        String::new()
    };
    d.frame(&(inner + &alert), if v.alert { R } else { g })
}
