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

//! The keys of the rows of the new deck: a value (large number, bar, ring, scale, trace, boost), a warning lamp, a
//! switch that shows the state the game reports, an action, a hold key of a dangerous action, the quantum key and a
//! page key with its dots. What they look like is drawn by [`crate::draft`] after the design page; this file turns
//! what the telemetry knows into the parameters of those drawings. A value that is not known stands as a dash, never
//! as a zero; a colour never stands alone, the state is always a word.

use super::*;
use crate::draft::{self, Ctx};
use crate::render::Tone;

/// How well a value is: the colour of its number and of its mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// No colour of its own: the white of the number.
    Plain,
    Good,
    Attention,
    Critical,
    /// Money that came in: green whatever the main colour is.
    Gain,
}

/// How a value is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// The number large, the unit below.
    Number,
    /// The number and a bar below it.
    Bar,
    /// The number in a ring that fills with the share.
    Ring,
    /// The number and a colour scale with a mark.
    Scale,
    /// The number above a filled trace of its last readings (speed).
    Trace,
    /// The number above a running heart curve whose beat follows the value (pulse).
    Pulse,
    /// The boost: the number and its word on the left, a vertical bar on the right that sinks and rises.
    Boost,
    /// The flight mode: its word large in the colour of attention, the two modes (SCM, NAV) as small chips below.
    Mode,
    /// The four sectors of the shields round the number.
    Shield,
    /// A ring with a red mark at the heading and the degrees in the middle.
    Compass,
    /// The colours to choose the main colour from as dots round the key; `share` is the chosen one (its place in
    /// [`draft::PALETTE`]) and `value` its name.
    Palette,
    /// The name and a dot that is lit while the part is on.
    Dot,
}

/// The phase of the boost.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoostPhase {
    /// Full, ready.
    #[default]
    Full,
    /// Firing now.
    Firing,
    /// Almost empty.
    Critical,
    /// Charging again.
    Charging,
}

/// What a value key shows.
#[derive(Clone, Debug, PartialEq)]
pub struct ValueLook {
    pub name: String,
    /// The number as written (`312`, `71 %`); `None` where the game gives none: a dash stands there.
    pub value: Option<String>,
    /// The unit under the number (`m/s`, `aUEC`).
    pub unit: String,
    pub face: Face,
    pub level: Level,
    /// The share of a bar or a ring, 0 to 1; `None` where there is none.
    pub share: Option<f32>,
    /// The colour scale of a [`Face::Scale`]: its stops and the mark in per cent.
    pub scale: Option<(Vec<(u8, &'static str)>, u8)>,
    /// The last readings of a [`Face::Trace`], 0 to 1.
    pub series: Vec<f32>,
    /// The counted beats of a [`Face::Pulse`]; `None` for a pulse that has not changed yet.
    pub beats: Option<draft::Beats>,
    pub boost: BoostPhase,
    /// The word under the number of the boost (full, firing, charging).
    pub word: String,
    /// The moment of the blinking and of the running curves: the frame counter of the design page (100 ms a step).
    pub moment: f64,
}

impl ValueLook {
    /// A value of a name, nothing known yet.
    pub fn new(name: &str, face: Face) -> ValueLook {
        ValueLook {
            name: name.to_string(),
            value: None,
            unit: String::new(),
            face,
            level: Level::Plain,
            share: None,
            scale: None,
            series: Vec::new(),
            beats: None,
            boost: BoostPhase::Full,
            word: String::new(),
            moment: 0.0,
        }
    }
}

/// The lamps of the warning of the game: off, well, attention, warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LampState {
    Off,
    Good,
    Attention,
    Warning,
}

/// What a warning lamp shows.
#[derive(Clone, Debug, PartialEq)]
pub struct LampLook {
    /// The word in the middle of the lamp.
    pub name: String,
    /// `None` where the game gives no state: a dash stands there.
    pub state: Option<LampState>,
    /// The Lucide symbol of a warning lamp of the ship, drawn above the word; empty for a light of anything else.
    pub symbol: String,
    pub moment: f64,
}

/// The state of a switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchState {
    On,
    Off,
    /// Pressed, the game has not yet reported the new state: a running frame.
    Moving,
    /// The game refused the action.
    Refused,
    /// The ship has no such part.
    Missing,
    /// No telemetry.
    Unknown,
}

/// What a switch shows.
#[derive(Clone, Debug, PartialEq)]
pub struct SwitchLook {
    pub name: String,
    pub state: SwitchState,
    /// Where the running frame of [`SwitchState::Moving`] stands, 0 to 1.
    pub phase: f32,
    /// The words of the states, in the language of VerseKit.
    pub words: SwitchWords,
    pub moment: f64,
}

/// The state words of a switch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchWords {
    pub on: String,
    pub off: String,
    pub moving: String,
    pub refused: String,
    pub missing: String,
}

/// What a key of a page (the column on the left) shows.
#[derive(Clone, Debug, PartialEq)]
pub struct SideLook {
    /// The area, large.
    pub name: String,
    /// The page of the area, small under it.
    pub sub: String,
    /// The page of this key is the one shown.
    pub here: bool,
    /// How many subpages there are (the dots), and which one is shown.
    pub dots: u8,
    pub dot: u8,
}

/// What a key of an action shows: its name, its symbol, and for a dangerous action how far it is held.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionLook {
    pub name: String,
    /// The Lucide symbol of the key; empty where it has none.
    pub symbol: String,
    /// A dangerous action: it is sent only after a hold, the key stands in red.
    pub danger: bool,
    /// How far a dangerous action is held, 0 to 1.
    pub hold: f32,
    /// The key was pressed a moment ago.
    pub pressed: bool,
}

/// The phase of the quantum drive as the key shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct QuantumLook {
    pub phase: draft::QuantumPhase,
    /// How far the phase is, 0 to 1.
    pub progress: f32,
    /// The word or time inside the ring (`lädt`, `2:08`).
    pub label: String,
    pub moment: f64,
}

/// The ground and the card of the info dials: darker than the older keys, so they stand clear beside the keys of
/// other plugins.
pub(super) const GROUND: Color = Color { r: 0x09, g: 0x0c, b: 0x12 };
pub(super) const CARD: Color = Color { r: 0x12, g: 0x18, b: 0x24 };

/// The drawing context of a key: the main colour of the deck as the colours of the key give it, and the moment.
fn context(colours: &KeyColours, moment: f64) -> Ctx {
    Ctx { g: colours.resolve("gruen").to_hex(), t: moment }
}

/// The picture of a drawing in the size of a key.
fn picture(svg: &str, colours: &KeyColours) -> Vec<u8> {
    let size = style().size;
    draft::png(svg, &context(colours, 0.0).g, size, size)
}

/// The number of a text: its first run of digits and separators (`71 %` → 71, `1,5` → 1.5).
pub(crate) fn number_of(text: &str) -> Option<f64> {
    let start = text.find(|c: char| c.is_ascii_digit())?;
    let run: String = text[start..].chars().take_while(|c| c.is_ascii_digit() || *c == ',' || *c == '.').collect();
    run.replace(',', ".").parse().ok()
}

fn round_number(v: f64) -> f64 {
    draft::round(v)
}

/// The drawing of a value key.
pub fn value_svg(look: &ValueLook, ctx: &Ctx) -> String {
    let name = look.name.as_str();
    // Without a value nothing is drawn for the face: a dash and the name, never a zero or an empty bar.
    let Some(text) = look.value.as_deref() else { return draft::unknown_key(ctx, name) };
    let percent = look.share.map(|s| s as f64 * 100.0).or_else(|| number_of(text));
    let level_ink = match look.level {
        Level::Plain => draft::W,
        Level::Good => ctx.g.as_str(),
        Level::Attention => draft::O,
        Level::Critical => draft::R,
        Level::Gain => draft::GAIN,
    };
    match look.face {
        Face::Number => draft::value_key_in(ctx, name, text, &look.unit, level_ink),
        Face::Bar => match percent {
            Some(v) => draft::bar_key(ctx, name, v),
            None => draft::unknown_key(ctx, name),
        },
        Face::Ring => match percent {
            Some(v) => {
                let colour = match look.level {
                    Level::Plain => None,
                    _ => Some(level_ink),
                };
                draft::ring_key(ctx, name, v, text, colour)
            }
            None => draft::unknown_key(ctx, name),
        },
        Face::Scale => {
            let at = look.scale.as_ref().map(|(_, at)| *at as f64 / 100.0).or(look.share.map(f64::from));
            match at {
                Some(share) => draft::scale_key(ctx, name, text, share),
                None => draft::unknown_key(ctx, name),
            }
        }
        Face::Trace => {
            // The page keeps its trace on the lower third of the key: 4 to 30 pixels above the foot.
            let ys: Vec<f64> = look.series.iter().map(|s| 4.0 + 26.0 * f64::from(*s)).collect();
            draft::trace_key(ctx, name, text, &ys)
        }
        Face::Pulse => match number_of(text) {
            Some(v) => {
                let steady = || draft::Beats::steady(v);
                draft::pulse_key(ctx, v, &look.beats.clone().unwrap_or_else(steady))
            }
            None => draft::unknown_key(ctx, name),
        },
        Face::Boost => match percent {
            Some(v) => draft::boost_key(ctx, v, look.boost == BoostPhase::Firing, &look.word),
            None => draft::unknown_key(ctx, name),
        },
        Face::Shield => match percent {
            Some(v) => draft::shield_key(ctx, name, round_number(v)),
            None => draft::unknown_key(ctx, name),
        },
        Face::Compass => match number_of(text) {
            Some(heading) => draft::compass_key(ctx, name, heading),
            None => draft::unknown_key(ctx, name),
        },
        Face::Dot => draft::dot_key(name, if look.level == Level::Good { Some(ctx.g.as_str()) } else { None }),
        Face::Palette => {
            let hex: Vec<&str> = draft::PALETTE.to_vec();
            draft::colour_key(ctx, name, &hex, look.share.map_or(0, |s| s as usize), text)
        }
        Face::Mode => draft::mode_key(name, if text.eq_ignore_ascii_case("NAV") { "NAV" } else { "SCM" }),
    }
}

/// The picture of a value key as PNG.
pub fn value_png(look: &ValueLook, colours: &KeyColours) -> Vec<u8> {
    picture(&value_svg(look, &context(colours, look.moment)), colours)
}

/// The drawing of a warning lamp.
pub fn lamp_svg(look: &LampLook, ctx: &Ctx) -> String {
    // The page writes the word of a lamp in capitals before it looks up its name.
    let name = look.name.to_uppercase();
    if !look.symbol.is_empty() {
        let step = look.state.map(|state| match state {
            LampState::Good => 0,
            LampState::Attention => 1,
            LampState::Warning => 2,
            LampState::Off => 3,
        });
        return draft::warning_key(ctx, &name, step, crate::render::icon_body(&look.symbol));
    }
    match look.state {
        None => draft::unknown_lamp(&name),
        Some(LampState::Off | LampState::Good) => draft::lamp_key(ctx, &name, 0),
        Some(LampState::Attention) => draft::lamp_key(ctx, &name, 1),
        Some(LampState::Warning) => draft::lamp_key(ctx, &name, 2),
    }
}

/// The picture of a warning lamp as PNG.
pub fn lamp_png(look: &LampLook, colours: &KeyColours) -> Vec<u8> {
    picture(&lamp_svg(look, &context(colours, look.moment)), colours)
}

/// The drawing of a switch.
pub fn switch_svg(look: &SwitchLook, ctx: &Ctx) -> String {
    let words = draft::switch_words(&look.name);
    let on_word = words.map_or(look.words.on.as_str(), |w| w.0);
    let off_word = words.map_or(look.words.off.as_str(), |w| w.1);
    match look.state {
        SwitchState::On => draft::switch_key(ctx, &look.name, true, on_word),
        SwitchState::Off => draft::switch_key(ctx, &look.name, false, off_word),
        SwitchState::Moving => draft::switch_key(ctx, &look.name, false, &look.words.moving),
        SwitchState::Refused => draft::switch_key(ctx, &look.name, false, &look.words.refused),
        SwitchState::Missing => draft::switch_key(ctx, &look.name, false, &look.words.missing),
        SwitchState::Unknown => draft::switch_key(ctx, &look.name, false, "–"),
    }
}

/// The picture of a switch as PNG.
pub fn switch_png(look: &SwitchLook, colours: &KeyColours) -> Vec<u8> {
    picture(&switch_svg(look, &context(colours, look.moment)), colours)
}

/// The width a note below a face may take, its size, and the size below which it takes two lines.
const NOTE_WIDTH: f64 = 132.0;
const NOTE_SIZE: f64 = 18.0;
const NOTE_SMALL: f64 = 14.0;
/// The part of the path of the corner brackets that draws the lower one (see the corners of a key).
const CORNER_BOTTOM: &str = "M136 114V124A12 12 0 0 1 124 136H114";

/// A drawing with a note under it: the face drawn smaller, the note in the strip that frees below. A long key of
/// several parts takes two lines, so that it stays readable.
fn noted(svg: &str, note: &str, colour: &str) -> String {
    let parts: Vec<&str> = note.split(" + ").collect();
    let halves = |at: usize| [format!("{} +", parts[..at].join(" + ")), parts[at..].join(" + ")];
    // Broken where the longer line is shortest.
    let broken = (1..parts.len()).map(halves).min_by_key(|lines| lines.iter().map(|l| l.chars().count()).max());
    let lines = match broken {
        Some(lines) if draft::fit_raw(note, NOTE_WIDTH, NOTE_SIZE) < NOTE_SMALL => lines.to_vec(),
        _ => vec![note.to_string()],
    };
    let (scale, first): (f64, f64) = if lines.len() == 1 { (0.86, 137.0) } else { (0.74, 122.0) };
    // The ground of the key stays whole; everything on it moves up. The corner bracket at the top stays at its
    // place, the one at the bottom gives way to the note.
    let svg = svg.replacen(CORNER_BOTTOM, "", 1);
    let Some(mut ground) = svg.find("/>").map(|at| at + 2) else { return svg };
    if svg[ground..].starts_with("<path d=\"M8 30") {
        ground += svg[ground..].find("/>").map_or(0, |at| at + 2);
    }
    let Some(end) = svg.rfind("</svg>") else { return svg };
    // Both lines in the size of the longer one.
    let size = lines.iter().map(|line| draft::fit_raw(line, NOTE_WIDTH, NOTE_SIZE)).fold(NOTE_SIZE, f64::min);
    let words: String = lines
        .iter()
        .zip([first, first + 17.0])
        .map(|(line, y)| draft::text(72.0, y, size, colour, line, "middle"))
        .collect();
    format!(
        r#"{}<g transform="translate({:.2} 0) scale({scale})">{}</g>{words}</svg>"#,
        &svg[..ground],
        72.0 * (1.0 - scale),
        &svg[ground..end]
    )
}

/// The picture of a face with a note under it as PNG, in the colour of its tone.
pub fn noted_png(
    colours: &KeyColours,
    moment: f64,
    note: &str,
    tone: Tone,
    on_colour: bool,
    face: impl FnOnce(&Ctx) -> String,
) -> Vec<u8> {
    let colour = match tone {
        _ if on_colour => draft::DARK,
        Tone::Warning => draft::O,
        Tone::Error => draft::R,
        _ => draft::M,
    };
    picture(&noted(&face(&context(colours, moment)), note, colour), colours)
}

/// The drawing of a key of the column of pages.
pub fn side_svg(look: &SideLook, ctx: &Ctx) -> String {
    draft::side_key(ctx, &look.name, &look.sub, look.here, look.dots, look.dot)
}

/// The picture of a key of the column of pages as PNG.
pub fn side_png(look: &SideLook, colours: &KeyColours) -> Vec<u8> {
    picture(&side_svg(look, &context(colours, 0.0)), colours)
}

/// The drawing of an action key, or of a dangerous one.
pub fn action_svg(look: &ActionLook, ctx: &Ctx) -> String {
    let symbol = (!look.symbol.is_empty()).then(|| crate::render::icon_body(&look.symbol)).filter(|b| !b.is_empty());
    if look.danger {
        draft::hold_key(&look.name, symbol, f64::from(look.hold))
    } else {
        draft::action_key(&look.name, symbol, &ctx.g, look.pressed)
    }
}

/// The picture of an action key as PNG.
pub fn action_png(look: &ActionLook, colours: &KeyColours) -> Vec<u8> {
    picture(&action_svg(look, &context(colours, 0.0)), colours)
}

/// The drawing of the quantum key.
pub fn quantum_svg(look: &QuantumLook, ctx: &Ctx) -> String {
    draft::quantum_key(ctx, look.phase, f64::from(look.progress), &look.label, "Quantum")
}

/// The picture of the quantum key as PNG.
pub fn quantum_png(look: &QuantumLook, colours: &KeyColours) -> Vec<u8> {
    picture(&quantum_svg(look, &context(colours, look.moment)), colours)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colours() -> KeyColours {
        KeyColours::default()
    }

    fn words() -> SwitchWords {
        SwitchWords {
            on: "an".into(),
            off: "aus".into(),
            moving: "…".into(),
            refused: "nein".into(),
            missing: "fehlt".into(),
        }
    }

    #[test]
    fn a_value_without_a_reading_shows_a_dash_and_no_face() {
        let mut look = ValueLook::new("Tempo", Face::Ring);
        look.value = Some("312".into());
        look.share = Some(0.6);
        let known = value_svg(&look, &Ctx::default());
        look.value = None;
        let unknown = value_svg(&look, &Ctx::default());
        assert!(known.contains("circle"), "a ring stands where there is a value");
        assert!(!unknown.contains("circle") && !unknown.contains("<path d=\"M72"), "no ring without a value");
        assert!(unknown.contains('–'), "a dash stands for the missing value");
        for face in [Face::Bar, Face::Scale, Face::Trace, Face::Pulse, Face::Boost, Face::Number] {
            let mut look = ValueLook::new("Wert", face);
            look.value = None;
            let svg = value_svg(&look, &Ctx::default());
            assert!(svg.contains('–') && !svg.contains(">0<"), "{face:?} without a value shows a dash");
        }
    }

    #[test]
    fn a_switch_without_telemetry_shows_a_dash_and_a_missing_part_says_so() {
        let ctx = Ctx::default();
        let state = |state| SwitchLook { name: "Licht".into(), state, phase: 0.0, words: words(), moment: 0.0 };
        assert!(switch_svg(&state(SwitchState::Unknown), &ctx).contains('–'));
        assert!(switch_svg(&state(SwitchState::Missing), &ctx).contains("fehlt"));
        assert!(switch_svg(&state(SwitchState::On), &ctx).contains(">an<"));
        let landing = SwitchLook { name: "Fahrwerk".into(), ..state(SwitchState::On) };
        assert!(switch_svg(&landing, &ctx).contains("draußen"), "the landing gear says out, not on");
    }

    #[test]
    fn a_lamp_without_a_reading_is_not_a_warning() {
        let ctx = Ctx::default();
        let unknown = LampLook { name: "Treffer".into(), state: None, symbol: String::new(), moment: 0.0 };
        let warning =
            LampLook { name: "Treffer".into(), state: Some(LampState::Warning), symbol: String::new(), moment: 0.0 };
        assert!(lamp_svg(&unknown, &ctx).contains('–'));
        assert!(!lamp_svg(&unknown, &ctx).contains(draft::R));
        assert!(lamp_svg(&warning, &ctx).contains(draft::R));
    }

    /// A warning lamp of the ship: green when well whatever the main colour of the deck is, amber, red, grey when off,
    /// and a dash without a state; the symbol in every one.
    #[test]
    fn a_warning_lamp_is_green_amber_red_or_grey_and_carries_its_symbol() {
        let ctx = Ctx { g: "#ff8800".to_string(), t: 7.0 };
        let svg = |state| {
            lamp_svg(&LampLook { name: "Schilde".into(), state, symbol: "shield-alert".into(), moment: 0.0 }, &ctx)
        };
        let symbol = crate::render::icon_body("shield-alert");
        let cases = [
            (Some(LampState::Good), Some(draft::GAIN)),
            (Some(LampState::Attention), Some(draft::O)),
            (Some(LampState::Warning), Some(draft::R)),
            (Some(LampState::Off), None),
            (None, None),
        ];
        for (state, colour) in cases {
            let drawn = svg(state);
            if let Some(out) = std::env::var_os("VERSEKIT_DECK_BILDER") {
                let name = state.map_or_else(|| "ohne".to_string(), |s| format!("{s:?}"));
                let png = draft::png(&drawn, &ctx.g, 144, 144);
                std::fs::write(std::path::Path::new(&out).join(format!("taste-{name}.png")), png).expect("picture");
            }
            assert!(drawn.contains(symbol) && drawn.contains("SCHILDE"), "{state:?}");
            assert!(!drawn.contains(&ctx.g), "{state:?}: the main colour says nothing about a warning");
            for tone in [draft::GAIN, draft::O, draft::R] {
                assert_eq!(drawn.contains(tone), colour == Some(tone), "{state:?} {tone}");
            }
            assert_eq!(drawn.contains('–'), state.is_none(), "{state:?}");
        }
    }

    #[test]
    fn a_danger_key_fills_while_it_is_held_and_says_when_it_went_off() {
        let ctx = Ctx::default();
        let key =
            |hold| ActionLook { name: "Ausstieg!".into(), symbol: "x".into(), danger: true, hold, pressed: false };
        assert!(!action_svg(&key(0.0), &ctx).contains("opacity=\".45\""));
        assert!(action_svg(&key(0.5), &ctx).contains("opacity=\".45\""));
        assert!(action_svg(&key(1.0), &ctx).contains("ausgelöst"));
    }

    /// A long key of several parts takes two lines below its face; a short one stays on one.
    #[test]
    fn a_long_key_takes_two_lines_below_its_face() {
        let face = r##"<svg viewBox="0 0 144 144"><rect width="144" height="144"/></svg>"##;
        let lines = |note: &str| noted(face, note, draft::M).matches("<text ").count();
        assert_eq!(lines("F9"), 1);
        assert_eq!(lines("Strg rechts + ß"), 1);
        assert_eq!(lines("Strg rechts + Umschalt rechts + ß"), 2);
        let long = noted(face, "Strg rechts + Umschalt rechts + ß", draft::M);
        assert!(long.contains(">Strg rechts +<") && long.contains(">Umschalt rechts + ß<"), "{long}");
    }

    #[test]
    fn every_face_draws_a_picture() {
        let colours = colours();
        let mut look = ValueLook::new("Hülle", Face::Bar);
        look.value = Some("78 %".into());
        look.share = Some(0.78);
        assert!(!value_png(&look, &colours).is_empty());
        let side = SideLook { name: "Flug".into(), sub: "Flug".into(), here: true, dots: 4, dot: 0 };
        assert!(!side_png(&side, &colours).is_empty());
    }
}
