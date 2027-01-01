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

//! Color schemes (as in `theme.py` of 4.12), the one place where the program's colors
//! live.
//!
//! Values: all schemes from `theme.py` of pull request 12 (commit
//! `204c964d`), which `tools/parity_theme.py` reads and compares.
//!
//! Slimmed down compared to Python:
//! - `heat_low` is gone: it equals `bar` in every scheme.
//! - `line2` is gone: round boxes and fields use `line`.
//! - `control`, `control_border` and `hover_fg` are only set where a scheme
//!   differs (KRT); otherwise they are `surface`, `line` and `accent`.
//! - No icon set per scheme: icons are tinted at runtime ([`IconTint`]).
//!
//! Switching takes effect immediately ([`set_current`]); the UI reads the
//! scheme every frame.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::jsonio::{Map, Value};
use crate::paths::Paths;

/// An sRGB color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

const fn hex_digit(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => 0,
    }
}

impl Color {
    /// `#rrggbb`; for the tables below, so invalid digits count as 0.
    pub const fn hex(text: &str) -> Color {
        let b = text.as_bytes();
        Color {
            r: hex_digit(b[1]) * 16 + hex_digit(b[2]),
            g: hex_digit(b[3]) * 16 + hex_digit(b[4]),
            b: hex_digit(b[5]) * 16 + hex_digit(b[6]),
        }
    }

    /// Parses `#rrggbb`; `None` for anything else.
    pub fn parse(text: &str) -> Option<Color> {
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        Some(Color::hex(text))
    }

    /// `#rrggbb` in lower case, like `theme.py`.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// The color `share` (0…1) of the way to `other`, like Python's `_mix` in
    /// `pages.py`: each channel rounded, ties to even.
    pub fn mix(self, other: Color, share: f64) -> Color {
        let channel = |a: u8, b: u8| {
            let value = f64::from(a) + (f64::from(b) - f64::from(a)) * share;
            value.round_ties_even().clamp(0.0, 255.0) as u8
        };
        Color { r: channel(self.r, other.r), g: channel(self.g, other.g), b: channel(self.b, other.b) }
    }

    /// Relative luminance after WCAG 2.x (0 = black, 1 = white).
    pub fn luminance(self) -> f64 {
        let channel = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }

    /// Contrast ratio after WCAG 2.x, 1 … 21. Text needs 4.5, borders and
    /// icons 3.
    pub fn contrast(self, other: Color) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// The color in Oklab (lightness, a, b), a space where equal distances look about equally far apart.
    pub fn oklab(self) -> [f64; 3] {
        let channel = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        let (r, g, b) = (channel(self.r), channel(self.g), channel(self.b));
        let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
        let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
        let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
        [
            0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
            1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
            0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
        ]
    }

    /// How far apart two colors look: the distance in Oklab, times 100 (0 = the same; the yellow and the orange of
    /// the warnings stand about 13 apart).
    pub fn distance(self, other: Color) -> f64 {
        let (a, b) = (self.oklab(), other.oklab());
        100.0 * ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    /// The hue in Oklab, in degrees from 0 to 360 (red about 30, yellow about 100, green about 140, blue about 260).
    pub fn hue(self) -> f64 {
        let [_, a, b] = self.oklab();
        b.atan2(a).to_degrees().rem_euclid(360.0)
    }

    /// Whether the color stands at least [`GOOD_APART`] from each of `warnings`.
    pub fn apart_from(self, warnings: &[Color]) -> bool {
        warnings.iter().all(|w| self.distance(*w) >= GOOD_APART)
    }
}

/// The least distance ([`Color::distance`]) between the color of a good value and each color of a warning.
pub const GOOD_APART: f64 = 12.0;
/// The least contrast of the color of a good value against the grounds (WCAG for parts that are no text).
pub const GOOD_CONTRAST: f64 = 3.0;
/// The orange between the yellow and the red of the warnings; the same in every scheme.
pub const WARNING_ORANGE: Color = Color::hex("#ff7a1a");
/// The green of the brand.
pub const BRAND_GREEN: Color = Color::hex("#9ce430");

/// Contrast text needs after WCAG 2.x (what [`Scheme::red_text`] reaches).
const RED_TEXT_CONTRAST: f64 = 4.5;
/// Contrast muted text reaches on every ground with "Kontrast verstärken" (WCAG 2.x, level AAA for text).
pub const STRONG_TEXT_CONTRAST: f64 = 7.0;
/// Contrast borders reach on every ground with "Kontrast verstärken" (WCAG for parts that are no text).
pub const STRONG_LINE_CONTRAST: f64 = 3.0;

/// `color` mixed towards white just far enough that it reaches `need` on each of `grounds`; white if nothing does.
fn lifted(color: Color, grounds: &[Color], need: f64) -> Color {
    let white = Color { r: 255, g: 255, b: 255 };
    (0..=100)
        .map(|step| color.mix(white, f64::from(step) / 100.0))
        .find(|c| grounds.iter().all(|ground| c.contrast(*ground) >= need))
        .unwrap_or(white)
}

/// How far the border of a search line goes from the field to the accent.
const SEARCH_BORDER_SHARE: f64 = 0.75;
/// How far the ground of a search line goes from the field to white.
const SEARCH_GROUND_SHARE: f64 = 0.05;

/// One color scheme.
#[derive(Clone, Debug, PartialEq)]
pub struct Scheme {
    /// Value of the setting `farbschema`.
    pub id: &'static str,
    /// Text key of the scheme's name.
    pub label: &'static str,
    /// Window and page background.
    pub bg: Color,
    /// Boxes, cards, rows.
    pub surface: Color,
    /// Bars and headers; lowest shade of the heat map.
    pub bar: Color,
    pub fg: Color,
    /// Muted text; normal color of icons.
    pub sub: Color,
    /// House color: chosen tab, progress, hover border, highlighted icons.
    pub accent: Color,
    /// Dark accent area: emphasized buttons, chosen or hovered list row.
    pub accent_dark: Color,
    /// A value that is well (a full supply, the good middle of a scale): always a green, the accent where that is
    /// one, else a green of its own, clearly apart from yellow, orange and red.
    pub good: Color,
    /// Base line for borders.
    pub line: Color,
    /// Input and choice fields.
    pub field: Color,
    pub gold: Color,
    /// Hints and warnings.
    pub yellow: Color,
    /// New in the game (craftable since the last patch). Each scheme's value
    /// reaches at least 5:1 on its boxes.
    pub blue: Color,
    /// Errors; text and border of danger buttons.
    pub red: Color,
    pub red_pale: Color,
    /// Hovered or edited row; track of progress bars.
    pub hover: Color,
    /// Background of a chosen entry.
    pub selected: Color,
    pub danger_fill: Color,
    /// Toggle switch, off and on.
    pub track: Color,
    pub track_on: Color,
    pub scroll_groove: Color,
    pub scroll_grip: Color,
    pub scroll_grip_light: Color,
    control: Option<Color>,
    control_border: Option<Color>,
    hover_fg: Option<Color>,
    /// Square boxes with corner brackets in the accent color.
    pub square: bool,
    /// Rounding of buttons and choice fields in points (not in a square scheme).
    pub radius_control: u8,
    /// Rounding of boxes and windows in points (not in a square scheme).
    pub radius_box: u8,
    /// An accent line along the lower edge of the head bar.
    pub head_rule: bool,
    /// Gauges and progress bars without rounding, whatever the boxes do.
    pub flat_gauges: bool,
    pub upper_headings: bool,
    pub accent_headings: bool,
    /// Buttons filled with the accent, text in the background color.
    pub filled_buttons: bool,
}

impl Scheme {
    /// Fill of controls (buttons, choice and input fields).
    pub fn control(&self) -> Color {
        self.control.unwrap_or(self.surface)
    }

    /// Visible border of controls.
    pub fn control_border(&self) -> Color {
        self.control_border.unwrap_or(self.line)
    }

    /// Border of a search line without the cursor: the accent, muted towards the field.
    pub fn search_border(&self) -> Color {
        self.field.mix(self.accent, SEARCH_BORDER_SHARE)
    }

    /// Ground of a search line: the field, a little lighter.
    pub fn search_ground(&self) -> Color {
        self.field.mix(Color { r: 255, g: 255, b: 255 }, SEARCH_GROUND_SHARE)
    }

    /// The red for text on the boxes, fields, bars and the fill of a danger button: `red` itself where that reads
    /// at 4.5:1 on all of them (every scheme but `krt`, whose boxes are light), else `red` mixed towards white just
    /// far enough, so it keeps the hue and is as strong as the contrast allows. Dots, borders, fills and the text on
    /// the overlay ground keep the strong `red`.
    pub fn red_text(&self) -> Color {
        let grounds = [self.bg, self.surface, self.field, self.bar, self.danger_fill];
        let white = Color { r: 255, g: 255, b: 255 };
        (0..=100)
            .map(|step| self.red.mix(white, f64::from(step) / 100.0))
            .find(|text| grounds.iter().all(|ground| text.contrast(*ground) >= RED_TEXT_CONTRAST))
            .unwrap_or(white)
    }

    /// The colors of the warnings of a value, from mild to strong: yellow, orange, red.
    pub fn warnings(&self) -> [Color; 3] {
        [self.yellow, WARNING_ORANGE, self.red]
    }

    /// Text color of a hovered button.
    pub fn hover_fg(&self) -> Color {
        self.hover_fg.unwrap_or(self.accent)
    }

    /// Lowest shade of the heat map (Python's `heat_low`).
    pub fn heat_low(&self) -> Color {
        self.bar
    }

    /// Color of a heat map cell (`stats_pages.heatmap`): from `heat_low` to
    /// the accent along the square root of `share` (linear would make only the
    /// strongest cells stand out). Channels are cut off like Python's `int()`.
    pub fn heat(&self, share: f64) -> Color {
        // `powf`, not `sqrt`: Python writes `share ** 0.5`, the C library's pow.
        let share = share.max(0.0).powf(0.5);
        let (low, high) = (self.heat_low(), self.accent);
        let channel = |a: u8, b: u8| {
            let value = f64::from(a) + (f64::from(b) - f64::from(a)) * share;
            value.trunc().clamp(0.0, 255.0) as u8
        };
        Color { r: channel(low.r, high.r), g: channel(low.g, high.g), b: channel(low.b, high.b) }
    }

    /// Heat map cell for `amount` out of the largest value: empty cells take
    /// the line color.
    pub fn heat_cell(&self, amount: f64, highest: f64) -> Color {
        if amount == 0.0 {
            return self.line;
        }
        let highest = if highest == 0.0 { 1.0 } else { highest };
        self.heat(amount / highest)
    }

    /// Fill and border of a control that carries the base line as border
    /// (`theme.control_colors`): becomes the control colors of the scheme.
    pub fn control_colors(&self, fill: Option<Color>, border: Option<Color>) -> (Option<Color>, Option<Color>) {
        match border {
            Some(line) if line == self.line => {
                let fill = match fill {
                    Some(surface) if surface == self.surface => Some(self.control()),
                    other => other,
                };
                (fill, Some(self.control_border()))
            }
            _ => (fill, border),
        }
    }

    /// A heading as the scheme writes it.
    pub fn heading(&self, text: &str) -> String {
        if self.upper_headings { text.to_uppercase() } else { text.to_string() }
    }

    /// The scheme with stronger contrast ("Kontrast verstärken"): muted text reaches [`STRONG_TEXT_CONTRAST`], borders
    /// of boxes and controls and the grip of the scroll bar [`STRONG_LINE_CONTRAST`] on every ground, each lightened
    /// only as far as needed. Accent, good color and warnings stay as they are, so the brand green stays the one green.
    pub fn strengthened(&self) -> Scheme {
        let grounds = [self.bg, self.surface, self.bar, self.field, self.control()];
        let mut s = self.clone();
        s.sub = lifted(self.sub, &grounds, STRONG_TEXT_CONTRAST);
        s.line = lifted(self.line, &grounds, STRONG_LINE_CONTRAST);
        s.control_border = Some(lifted(self.control_border(), &grounds, STRONG_LINE_CONTRAST));
        s.scroll_grip = lifted(self.scroll_grip, &[self.scroll_groove, self.bg], STRONG_LINE_CONTRAST);
        s
    }

    /// Color of an icon in a given state.
    pub fn icon(&self, tint: IconTint) -> Color {
        match tint {
            IconTint::Normal => self.sub,
            IconTint::Highlight => self.accent,
            IconTint::Hover => self.fg,
        }
    }
}

/// State of an icon; the scheme gives the color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconTint {
    Normal,
    Highlight,
    Hover,
}

/// House color of the Profit Basetool, for buttons that lead there; the same
/// in every scheme.
pub const KRT_ORANGE: Color = Color::hex("#e77e23");

/// The colors of the value classes of the mining signatures (legendary, epic, rare, uncommon, common, asteroid), the
/// same in every scheme: apart in lightness and hue also for the colour blind, and the class stands as a word too.
pub const VALUE_CLASS_COLORS: [Color; 6] = [
    Color::hex("#e69f00"),
    Color::hex("#cc79a7"),
    Color::hex("#56b4e9"),
    BRAND_GREEN,
    Color::hex("#9aa1ab"),
    Color::hex("#d55e00"),
];

/// Setting that stores the scheme.
pub const SETTING: &str = "farbschema";

pub const DEFAULT: &str = "original";

const fn rounded(id: &'static str, label: &'static str, c: [&str; 21]) -> Scheme {
    Scheme {
        id,
        label,
        bg: Color::hex(c[0]),
        surface: Color::hex(c[1]),
        bar: Color::hex(c[2]),
        fg: Color::hex(c[3]),
        sub: Color::hex(c[4]),
        accent: Color::hex(c[5]),
        good: BRAND_GREEN,
        line: Color::hex(c[6]),
        field: Color::hex(c[7]),
        gold: Color::hex(c[8]),
        red: Color::hex(c[9]),
        red_pale: Color::hex(c[10]),
        yellow: Color::hex(c[11]),
        blue: Color::hex("#4aa3d8"),
        accent_dark: Color::hex(c[12]),
        hover: Color::hex(c[13]),
        track: Color::hex(c[14]),
        track_on: Color::hex(c[15]),
        selected: Color::hex(c[16]),
        danger_fill: Color::hex(c[17]),
        scroll_groove: Color::hex(c[18]),
        scroll_grip: Color::hex(c[19]),
        scroll_grip_light: Color::hex(c[20]),
        control: None,
        control_border: None,
        hover_fg: None,
        square: false,
        radius_control: 5,
        radius_box: 8,
        head_rule: false,
        flat_gauges: false,
        upper_headings: false,
        accent_headings: false,
        filled_buttons: false,
    }
}

const fn krt() -> Scheme {
    // Colors of the Design System 3.0 of the Profit Basetool (krt-profit/design-system, tokens.json): canvas
    // #0d0f12, bar and input fields #14171c, box #1a1e24, hairline #2a3038, text #d7dade, muted text #9aa1ab, house
    // orange #e77e23, control #2f3640, control hover #353c48.
    let mut s = rounded(
        "krt",
        "s_da_krt",
        [
            "#0d0f12", "#1a1e24", "#14171c", "#d7dade", "#9aa1ab", "#e77e23", "#2a3038", "#14171c", "#ffd23f",
            "#fe3d51", "#d98a82", "#eeb64b", "#473321", "#353c48", "#2f3640", "#784a23", "#594839", "#3a1a1c",
            "#1a1e24", "#8f9399", "#eeb64b",
        ],
    );
    // The red is the strong one of the other schemes (#fe3d51): dots, borders and the overlay show it in full; on
    // the dark boxes of 3.0 it reads at 4.5:1 too (`Scheme::red_text`).
    // Controls have their own fill and a visible border; hovered button text
    // is the light accent.
    s.control = Some(Color::hex("#2f3640"));
    s.control_border = Some(Color::hex("#8f9399"));
    s.hover_fg = Some(Color::hex("#eeb64b"));
    // Lighter than elsewhere, so it reads on the controls too.
    s.blue = Color::hex("#5cb0e6");
    // The orange accent stands next to the orange of the warnings: a good value takes a calm mint green.
    s.good = Color::hex("#4ade80");
    // Design System 3.0 rounds: boxes 10 px, controls 6 px; the corner brackets follow the rounding, the head bar
    // keeps its accent rule and gauges stay flat (`radius-none` of the system).
    s.square = false;
    s.radius_control = 6;
    s.radius_box = 10;
    s.head_rule = true;
    s.flat_gauges = true;
    s.upper_headings = true;
    s.accent_headings = true;
    s.filled_buttons = true;
    s
}

// Order of the colors in `rounded`: bg, surface, bar, fg, sub, accent, line,
// field, gold, red, red_pale, yellow, accent_dark, hover, track,
// track_on, selected, danger_fill, scroll_groove, scroll_grip,
// scroll_grip_light.
/// The accent of the scheme `blau`. The icon set `azur` (`tools/symbole_bauen.py`) and the tour of the website
/// (`assets/seite.js`) repeat it, a test holds them to this value.
const BLUE_ACCENT: &str = "#3b90ff";

static SCHEMES: [Scheme; 7] = [
    rounded(
        "original",
        "s_da_original",
        // Red stronger than Python's #e05252 (the error color of the dark schemes below too): error text reaches
        // 4.5:1 on every ground, and the red is clearly apart from gold, yellow and the orange of the brand buttons
        // (`versekit-ui/tests/red_check.rs`). Listed in CHANGED of `tools/parity_theme.py`.
        [
            "#10141c", "#161c28", "#1b2230", "#e6edf3", "#8b98a5", "#9ce430", "#232c3d", "#0c1017", "#e8c353",
            "#fe3d51", "#c98a8a", "#d8a03a", "#1d2a14", "#222b3b", "#2b3547", "#2a3a1c", "#1d2634", "#2a1414",
            "#0b0e14", "#5a6b85", "#7d90ad",
        ],
    ),
    krt(),
    // Blue leans to violet here so it stands apart from the cyan accent.
    with_blue(
        rounded(
            "eis",
            "s_da_eis",
            [
                "#0b1219", "#111b25", "#15212d", "#e3f1f7", "#86a0ae", "#38d6f5", "#1d2c3a", "#081017", "#e8c353",
                "#fe3d51", "#c98a8a", "#d8a03a", "#0e2a33", "#1b2836", "#243446", "#12394a", "#162633", "#2a1414",
                "#070c11", "#4f7184", "#78a6bb",
            ],
        ),
        "#8fa8ff",
    ),
    // Blue is the accent here, so the colour of what is new leans to turquoise and stands apart from it.
    with_blue(
        rounded(
            "blau",
            "s_da_blau",
            [
                "#0c1122",
                "#121930",
                "#17203c",
                "#e6ebfa",
                "#8e99b8",
                BLUE_ACCENT,
                "#222e50",
                "#090d1b",
                "#e8c353",
                "#fe3d51",
                "#c98a8a",
                "#d8a03a",
                "#132552",
                "#1c2644",
                "#263255",
                "#1a3575",
                "#182750",
                "#2a1414",
                "#080b16",
                "#4a5f94",
                "#758cc2",
            ],
        ),
        "#5fd6d0",
    ),
    rounded(
        "nebel",
        "s_da_nebel",
        [
            "#131020", "#1a1629", "#201b32", "#ece8f5", "#9a93ad", "#a78bfa", "#2a2440", "#0e0c18", "#e8c353",
            "#fe3d51", "#c98a8a", "#d8a03a", "#241c3d", "#262040", "#2f2847", "#352a5c", "#221c36", "#2a1418",
            "#0c0a14", "#6b6190", "#8f84b6",
        ],
    ),
    // Red is the accent here, so the error color is a rose red: it is clearly apart from gold and yellow (the
    // warnings) and no longer the orange that was hardly told from them. Its pale shade and the fill of a danger
    // button follow it.
    // The red accent stands next to the red and the orange of the warnings: a good value takes a soft leaf green.
    with_good(
        rounded(
            "glut",
            "s_da_glut",
            [
                "#151515", "#1c1c1d", "#222223", "#ebe6e4", "#9d9592", "#ff5a4f", "#2c2a2a", "#0f0f0f", "#e8c353",
                "#ff4a7a", "#d98a9a", "#d8a03a", "#3a1614", "#2a2727", "#353131", "#4a1d1a", "#2a2222", "#2e0f18",
                "#0c0c0c", "#6a6260", "#9a8e8a",
            ],
        ),
        "#5cd65c",
    ),
    // The yellow accent stands next to the yellow of the warnings: a good value takes a bright pure green.
    with_good(
        with_blue(
            rounded(
                "kontrast",
                "s_da_kontrast",
                [
                    "#000000", "#0d0d0d", "#141414", "#ffffff", "#c8c8c8", "#ffd400", "#5a5a5a", "#000000", "#ffb000",
                    "#ff3b3b", "#ffa3a3", "#ffb000", "#332b00", "#262626", "#444444", "#665500", "#2b2600", "#330000",
                    "#000000", "#9a9a9a", "#ffffff",
                ],
            ),
            "#66b8ff",
        ),
        "#00ff66",
    ),
];

const fn with_blue(mut s: Scheme, blue: &str) -> Scheme {
    s.blue = Color::hex(blue);
    s
}

const fn with_good(mut s: Scheme, good: &str) -> Scheme {
    s.good = Color::hex(good);
    s
}

/// All schemes, in the order of the settings page.
pub fn schemes() -> &'static [Scheme] {
    &SCHEMES
}

pub fn by_id(id: &str) -> Option<&'static Scheme> {
    SCHEMES.iter().find(|s| s.id == id)
}

fn default_scheme() -> &'static Scheme {
    &SCHEMES[0]
}

/// The scheme stored in the settings; anything unknown is `original`.
pub fn choice_of(settings: &Map) -> &'static Scheme {
    match settings.iter().find(|(k, _)| k == SETTING).map(|(_, v)| v) {
        Some(Value::Str(id)) => by_id(id).unwrap_or_else(default_scheme),
        _ => default_scheme(),
    }
}

/// Index into `SCHEMES` + 1; 0 = not decided yet.
static CURRENT: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    /// A scheme only this thread uses (index into `SCHEMES` + 1, 0 = none), for checks that draw in
    /// every scheme while other threads go on in theirs.
    static THREAD_SCHEME: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The scheme in use, strengthened while "Kontrast verstärken" is on. Decided once from the settings.
pub fn current() -> &'static Scheme {
    let index = current_index();
    if high_contrast() { &STRENGTHENED[index] } else { &SCHEMES[index] }
}

/// Where the scheme in use stands in `SCHEMES`.
fn current_index() -> usize {
    if let Some(index) = THREAD_SCHEME.with(std::cell::Cell::get).checked_sub(1).filter(|i| *i < SCHEMES.len()) {
        return index;
    }
    match CURRENT.load(Ordering::Relaxed) {
        0 => {
            let scheme = choice_of(&crate::paths::global().settings());
            set_current(scheme.id);
            SCHEMES.iter().position(|s| s.id == scheme.id).unwrap_or(0)
        }
        n if n <= SCHEMES.len() => n - 1,
        _ => 0,
    }
}

/// All schemes strengthened ([`Scheme::strengthened`]), in the order of `SCHEMES`.
static STRENGTHENED: std::sync::LazyLock<Vec<Scheme>> =
    std::sync::LazyLock::new(|| SCHEMES.iter().map(Scheme::strengthened).collect());

/// Setting that stores whether "Kontrast verstärken" is on.
pub const CONTRAST_SETTING: &str = "kontrast_verstaerken";

/// 0 = not decided yet, 1 = off, 2 = on.
static CONTRAST: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

thread_local! {
    /// "Kontrast verstärken" only for this thread (0 = none, 1 = off, 2 = on), like [`THREAD_SCHEME`].
    static THREAD_CONTRAST: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

/// Whether "Kontrast verstärken" is stored as on in `settings`.
pub fn contrast_of(settings: &Map) -> bool {
    settings.iter().any(|(k, v)| k == CONTRAST_SETTING && *v == Value::Bool(true))
}

/// Whether "Kontrast verstärken" is on. Decided once from the settings.
pub fn high_contrast() -> bool {
    match THREAD_CONTRAST.with(std::cell::Cell::get) {
        1 => return false,
        2 => return true,
        // A thread with a scheme of its own draws as that scheme is, unless it switched the contrast itself.
        _ if THREAD_SCHEME.with(std::cell::Cell::get) != 0 => return false,
        _ => {}
    }
    match CONTRAST.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => {
            let on = contrast_of(&crate::paths::global().settings());
            CONTRAST.store(if on { 2 } else { 1 }, Ordering::Relaxed);
            on
        }
    }
}

/// Switches "Kontrast verstärken" for this run, at once. A thread with a scheme or a contrast of its own (a check,
/// never the program) switches only its own.
pub fn set_high_contrast(on: bool) {
    let own = THREAD_CONTRAST.with(std::cell::Cell::get) != 0 || THREAD_SCHEME.with(std::cell::Cell::get) != 0;
    if own {
        set_thread_high_contrast(on);
    } else {
        CONTRAST.store(if on { 2 } else { 1 }, Ordering::Relaxed);
    }
}

/// Switches "Kontrast verstärken" for this thread only.
pub fn set_thread_high_contrast(on: bool) {
    THREAD_CONTRAST.with(|c| c.set(if on { 2 } else { 1 }));
}

/// Switches the scheme for this run, at once. Returns `false` for an unknown
/// id (nothing changes).
pub fn set_current(id: &str) -> bool {
    match SCHEMES.iter().position(|s| s.id == id) {
        // A thread with a scheme of its own (a check, never the program) switches only that one.
        Some(index) if THREAD_SCHEME.with(std::cell::Cell::get) != 0 => {
            THREAD_SCHEME.with(|s| s.set(index + 1));
            true
        }
        Some(index) => {
            CURRENT.store(index + 1, Ordering::Relaxed);
            true
        }
        None => false,
    }
}

/// Switches the scheme for this thread only; the scheme of the program and of all other threads
/// stays as it is. Returns `false` for an unknown id (nothing changes).
pub fn set_thread_current(id: &str) -> bool {
    match SCHEMES.iter().position(|s| s.id == id) {
        Some(index) => {
            THREAD_SCHEME.with(|s| s.set(index + 1));
            true
        }
        None => false,
    }
}

/// Remembers the scheme in the settings (`theme.choose`) and switches to it.
pub fn choose(paths: &Paths, id: &str) -> bool {
    if by_id(id).is_none() {
        return false;
    }
    set_current(id);
    paths.set_setting(SETTING, Value::str(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scheme of a thread of its own is not the scheme of the others, whatever they switch.
    #[test]
    fn a_scheme_of_one_thread_does_not_reach_the_others() {
        let (own, other) = (SCHEMES[1].id, SCHEMES[2].id);
        assert!(set_thread_current(own));
        assert!(!set_thread_current("gibt-es-nicht"));
        std::thread::spawn(move || {
            assert!(set_thread_current(other));
            assert_eq!(current().id, other, "the other thread sees the scheme it set");
        })
        .join()
        .expect("thread");
        assert_eq!(current().id, own, "this thread keeps its own scheme");
    }

    /// "Kontrast verstärken": in every scheme muted text reads at 7:1 and borders stand at 3:1 on every ground, the
    /// accent, the good color and the warnings stay; the brand green of the original stays its one green.
    #[test]
    fn stronger_contrast_sets_text_and_borders_apart() {
        for plain in schemes() {
            let s = plain.strengthened();
            let grounds = [s.bg, s.surface, s.bar, s.field, s.control()];
            for ground in grounds {
                let text = s.sub.contrast(ground);
                assert!(
                    text >= STRONG_TEXT_CONTRAST,
                    "{}: sub {} at {text:.2}:1 on {}",
                    s.id,
                    s.sub.to_hex(),
                    ground.to_hex()
                );
                for (name, edge) in [("line", s.line), ("control_border", s.control_border())] {
                    let c = edge.contrast(ground);
                    assert!(
                        c >= STRONG_LINE_CONTRAST,
                        "{}: {name} {} at {c:.2}:1 on {}",
                        s.id,
                        edge.to_hex(),
                        ground.to_hex()
                    );
                }
            }
            assert!(s.scroll_grip.contrast(s.scroll_groove) >= STRONG_LINE_CONTRAST, "{}", s.id);
            assert!(s.sub.contrast(s.surface) >= plain.sub.contrast(plain.surface), "{}: never weaker", s.id);
            assert_eq!(
                (s.id, s.accent, s.good, s.warnings(), s.fg),
                (plain.id, plain.accent, plain.good, plain.warnings(), plain.fg)
            );
        }
        let original = by_id("original").expect("original").strengthened();
        assert_eq!((original.accent, original.good), (BRAND_GREEN, BRAND_GREEN));
    }

    #[test]
    fn stronger_contrast_is_switched_per_thread() {
        assert!(set_thread_current("original"));
        set_thread_high_contrast(false);
        let plain = current().clone();
        set_high_contrast(true);
        assert!(high_contrast());
        assert_eq!(current(), &plain.strengthened(), "the strengthened original");
        assert_eq!(current().id, "original");
        std::thread::spawn(|| {
            assert!(set_thread_current("original"));
            assert!(!high_contrast(), "another thread with a scheme of its own draws it plain");
        })
        .join()
        .expect("thread");
        set_high_contrast(false);
        assert_eq!(current(), &plain);
        let with = |v: Value| vec![(CONTRAST_SETTING.to_string(), v)];
        assert!(contrast_of(&with(Value::Bool(true))));
        assert!(
            !contrast_of(&with(Value::Bool(false))) && !contrast_of(&Vec::new()) && !contrast_of(&with(Value::int(1)))
        );
    }

    #[test]
    fn colors_round_trip() {
        assert_eq!(Color::parse("#9CE430"), Some(Color { r: 0x9c, g: 0xe4, b: 0x30 }));
        assert_eq!(Color::parse("#9ce43"), None);
        assert_eq!(Color::parse("9ce430"), None);
        assert_eq!(Color::hex("#0c1017").to_hex(), "#0c1017");
    }

    #[test]
    fn defaults_and_overrides() {
        let original = by_id("original").expect("original exists");
        assert_eq!(original.control(), original.surface);
        assert_eq!(original.control_border(), original.line);
        assert_eq!(original.hover_fg(), original.accent);
        let krt = by_id("krt").expect("krt exists");
        assert_eq!(krt.control().to_hex(), "#2f3640");
        assert!(!krt.square && krt.upper_headings);
        assert_eq!((krt.radius_control, krt.radius_box), (6, 10));
        assert_eq!((original.radius_control, original.radius_box), (5, 8));
        assert_eq!(krt.heading("Straße"), "STRASSE");
        assert_eq!(original.heading("Straße"), "Straße");
        assert_eq!(schemes().len(), 7);
    }

    #[test]
    fn control_colors_like_python() {
        let krt = krt();
        let (fill, border) = krt.control_colors(Some(krt.surface), Some(krt.line));
        assert_eq!((fill, border), (Some(krt.control()), Some(krt.control_border())));
        let (fill, border) = krt.control_colors(Some(krt.bg), Some(krt.line));
        assert_eq!((fill, border), (Some(krt.bg), Some(krt.control_border())));
        assert_eq!(krt.control_colors(Some(krt.surface), Some(krt.accent)), (Some(krt.surface), Some(krt.accent)));
        assert_eq!(krt.control_colors(None, None), (None, None));
    }

    #[test]
    fn choice_and_switch() {
        let with = |v: Value| vec![(SETTING.to_string(), v)];
        assert_eq!(choice_of(&with(Value::str("eis"))).id, "eis");
        assert_eq!(choice_of(&with(Value::str("EIS"))).id, "original");
        assert_eq!(choice_of(&with(Value::int(1))).id, "original");
        assert_eq!(choice_of(&Vec::new()).id, "original");
        assert!(!set_current("gibt-es-nicht"));
        assert!(set_current("glut"));
        assert_eq!(current().id, "glut");
        assert!(set_current("krt"));
        assert_eq!(current().accent.to_hex(), "#e77e23");
    }

    #[test]
    fn red_text_is_the_red_where_it_reads() {
        for s in schemes() {
            let grounds = [s.bg, s.surface, s.field, s.bar, s.danger_fill];
            assert!(grounds.iter().all(|g| s.red_text().contrast(*g) >= 4.5), "{}", s.id);
            // `krt`: the loud red falls just short of 4.5:1 on the dark fill of the danger button, so its text red is
            // a hair lighter; the others read with the red itself.
            if s.id != "krt" {
                assert_eq!(s.red_text(), s.red, "{}", s.id);
            }
        }
        assert_eq!(by_id("krt").expect("krt exists").red.to_hex(), "#fe3d51");
    }

    /// A good value is told from every warning and stands out on every ground, in every scheme; where the accent
    /// itself is apart from the warnings and green, the good value is the accent.
    #[test]
    fn good_is_a_green_apart_from_the_warnings_and_readable() {
        for s in schemes() {
            let good = s.good;
            for (warning, name) in s.warnings().into_iter().zip(["yellow", "orange", "red"]) {
                let apart = good.distance(warning);
                assert!(
                    apart >= GOOD_APART,
                    "{}: good {} only {apart:.1} from {name} {}",
                    s.id,
                    good.to_hex(),
                    warning.to_hex()
                );
            }
            for ground in [s.bg, s.surface, s.field, s.bar] {
                let contrast = good.contrast(ground);
                assert!(
                    contrast >= GOOD_CONTRAST,
                    "{}: good {} at {contrast:.2}:1 on {}",
                    s.id,
                    good.to_hex(),
                    ground.to_hex()
                );
            }
            assert!(
                (120.0..=170.0).contains(&good.hue()),
                "{}: good {} is no green (hue {:.0})",
                s.id,
                good.to_hex(),
                good.hue()
            );
            let green_accent = (120.0..=170.0).contains(&s.accent.hue()) && s.accent.apart_from(&s.warnings());
            if green_accent {
                assert_eq!(good, s.accent, "{}: a green accent is the good value", s.id);
            }
        }
        // The schemes whose accent stands next to a warning are the ones with a green of their own.
        let close: Vec<&str> = schemes().iter().filter(|s| !s.accent.apart_from(&s.warnings())).map(|s| s.id).collect();
        assert_eq!(close, ["krt", "glut", "kontrast"]);
        assert_eq!(by_id("original").expect("original exists").good, BRAND_GREEN);
    }

    /// Blue is clearly another accent than the cyan of ice and the violet of nebula, and what is new in the game
    /// does not look like the accent.
    #[test]
    fn blue_is_a_blue_of_its_own() {
        let accent = |id: &str| by_id(id).expect("scheme").accent;
        let blue = by_id("blau").expect("blau");
        for other in ["eis", "nebel"] {
            let apart = blue.accent.distance(accent(other));
            assert!(apart >= GOOD_APART, "{other}: only {apart:.1} apart");
        }
        assert!((250.0..=270.0).contains(&blue.accent.hue()), "hue {:.0}", blue.accent.hue());
        let apart = blue.accent.distance(blue.blue);
        assert!(apart >= GOOD_APART, "the colour of what is new only {apart:.1} from the accent");
        for ground in [blue.bg, blue.surface, blue.field, blue.bar] {
            assert!(blue.accent.contrast(ground) >= 4.5, "accent on {}", ground.to_hex());
        }
    }

    #[test]
    fn the_icons_and_the_website_use_the_blue_of_the_scheme() {
        let icons = include_str!("../../../tools/symbole_bauen.py");
        let tour = include_str!("../../../assets/seite.js");
        let accent = by_id("blau").expect("blau").accent.to_hex();
        let icon = icons.lines().find(|l| l.trim_start().starts_with("'azur':")).expect("the icon colour");
        assert!(icon.contains(&accent), "tools/symbole_bauen.py: {icon}");
        let entry = tour.lines().find(|l| l.contains("schema:\"blau\"")).expect("the entry of the tour");
        assert!(entry.contains(&format!("akzent:\"{accent}\"")), "assets/seite.js: {entry}");
    }

    #[test]
    fn distances_of_known_colors() {
        let white = Color::hex("#ffffff");
        assert!(white.distance(white).abs() < 1e-9);
        assert!((Color::hex("#000000").distance(white) - 100.0).abs() < 0.1, "black to white is the whole lightness");
        assert!(BRAND_GREEN.distance(WARNING_ORANGE) > 25.0);
        assert!(Color::hex("#e77e23").distance(WARNING_ORANGE) < 5.0, "the orange of krt is the orange of a warning");
        assert!((Color::hex("#ff0000").hue() - 29.0).abs() < 1.0);
    }

    #[test]
    fn the_krt_colors_are_those_of_design_system_3() {
        let s = by_id("krt").expect("krt exists");
        let got = [
            (s.bg, "#0d0f12"),
            (s.surface, "#1a1e24"),
            (s.bar, "#14171c"),
            (s.fg, "#d7dade"),
            (s.sub, "#9aa1ab"),
            (s.accent, "#e77e23"),
            (s.line, "#2a3038"),
            (s.field, "#14171c"),
            (s.accent_dark, "#473321"),
            (s.hover, "#353c48"),
            (s.track, "#2f3640"),
            (s.track_on, "#784a23"),
            (s.selected, "#594839"),
            (s.danger_fill, "#3a1a1c"),
            (s.scroll_groove, "#1a1e24"),
            (s.scroll_grip, "#8f9399"),
            (s.control(), "#2f3640"),
            (s.control_border(), "#8f9399"),
            (s.hover_fg(), "#eeb64b"),
        ];
        for (color, want) in got {
            assert_eq!(color.to_hex(), want);
        }
    }
}
