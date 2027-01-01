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

//! The biometrics card of the overview: a figure drawn as a skeleton in a faint body, in the colour of the scheme,
//! each part while it is hurt filled with the colour of the medical bed it needs, the number of that bed beside it and
//! a cross over a severe injury (bed 1); the bed of the worst injury below it, a strip of five small fields (health,
//! body temperature, pulse, oxygen, intoxication) under it. It stands at the top left of the board of the telemetry in
//! the size the player drags it to; a smaller card shows the values beside the figure or the figure alone.

use std::time::Instant;

use egui::{Color32, Pos2, Rect, RichText, Sense, Stroke, Ui, vec2};
use versekit_core::language::{Arg, t, tf};
use versekit_core::telemetry::State;
use versekit_core::telemetry::biometrics::{Body, Part, STRIP};
use versekit_core::telemetry::catalog::{self, Entry};
use versekit_core::telemetry::look::{self, Tone};
use versekit_core::telemetry::warnings::Limits;
use versekit_core::theme::Scheme;

use crate::telemetry_board::{gauge_of, tone_colour};
use crate::{color, widgets};

mod picture;

use picture::{CUT, Drawing, Paint, SMALL_BELOW};

/// The bed of a severe injury: the figure crosses such a part out. The game log tells of no broken bone of its own.
const SEVERE: u8 = 1;
/// The sizes on the figure (cross, number, hover spot) are given for a figure this high.
const UNIT: f32 = 220.0;
/// How far a healthy figure leans from the accent to the surface, where the accent is no colour of a warning.
const PALE: f64 = 0.12;
/// Where the accent stands next to a warning, the figure is a light grey instead: so far from the muted text to the
/// plain one.
const NEUTRAL: f64 = 0.5;

/// The tone of a tier of the medical bed: tier 3 yellow, tier 2 orange, tier 1 red.
pub fn tier_tone(tier: u8) -> Tone {
    match tier {
        3.. => Tone::Yellow,
        2 => Tone::Orange,
        _ => Tone::Red,
    }
}

/// A part of the figure as it is drawn: the head with the neck, the torso, two arms, two legs. The figure faces the
/// player: its left arm and leg stand on the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Head,
    Torso,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

impl Piece {
    pub const ALL: [Piece; 6] =
        [Piece::Head, Piece::Torso, Piece::LeftArm, Piece::RightArm, Piece::LeftLeg, Piece::RightLeg];

    /// The parts of the body the piece shows.
    pub fn parts(self) -> &'static [Part] {
        match self {
            Piece::Head => &[Part::Head, Part::Neck],
            Piece::Torso => &[Part::Chest, Part::Belly],
            Piece::LeftArm => &[Part::LeftArm],
            Piece::RightArm => &[Part::RightArm],
            Piece::LeftLeg => &[Part::LeftLeg],
            Piece::RightLeg => &[Part::RightLeg],
        }
    }

    /// The tier its worst injury needs, `None` while unhurt.
    pub fn tier(self, body: &Body) -> Option<u8> {
        self.parts().iter().filter_map(|p| body.tier(*p)).min()
    }

    /// The text key of its name.
    pub fn text_key(self) -> &'static str {
        match self {
            Piece::Head => "tm_bio_kopf",
            Piece::Torso => "tm_bio_rumpf",
            Piece::LeftArm => "tm_bio_linker_arm",
            Piece::RightArm => "tm_bio_rechter_arm",
            Piece::LeftLeg => "tm_bio_linkes_bein",
            Piece::RightLeg => "tm_bio_rechtes_bein",
        }
    }

    /// The middle of the piece on the drawing, where its hint and its cross sit.
    fn middle(self) -> (f32, f32) {
        match self {
            Piece::Head => (509.0, 95.0),
            Piece::Torso => (509.0, 400.0),
            Piece::RightArm => (320.0, 400.0),
            Piece::LeftArm => (698.0, 400.0),
            Piece::RightLeg => (400.0, 870.0),
            Piece::LeftLeg => (618.0, 870.0),
        }
    }

    /// Where the number of the bed stands on the drawing: beside the piece, outside the body; on the torso itself.
    fn number_at(self) -> (f32, f32) {
        match self {
            Piece::Head => (660.0, 100.0),
            Piece::Torso => (509.0, 545.0),
            Piece::RightArm => (200.0, 420.0),
            Piece::LeftArm => (818.0, 420.0),
            Piece::RightLeg => (270.0, 990.0),
            Piece::LeftLeg => (748.0, 990.0),
        }
    }
}

/// The colour of a figure that is well: the accent of the scheme, a little paler, or a light grey where the accent
/// could be taken for a warning.
pub fn healthy_colour(scheme: &Scheme) -> Color32 {
    let accent = scheme.accent;
    let warnings = scheme.warnings();
    color(if accent.apart_from(&warnings) {
        accent.mix(scheme.surface, PALE)
    } else {
        scheme.sub.mix(scheme.fg, NEUTRAL)
    })
}

/// How each piece is painted, in the order of [`Piece::ALL`]: hurt in the colour of its bed and filled, else the bones
/// in the colour of a healthy figure and the body in `hull`.
fn paints(scheme: &Scheme, hull: Color32, body: &Body) -> [Paint; 6] {
    Piece::ALL.map(|piece| match piece.tier(body) {
        Some(tier) => {
            let tone = color(tone_colour(scheme, tier_tone(tier)));
            Paint { bone: tone, hull: tone, filled: true }
        }
        None => Paint { bone: healthy_colour(scheme), hull, filled: false },
    })
}

/// The size of the figure fitted into `room`.
fn fitted(room: egui::Vec2) -> egui::Vec2 {
    let height = room.y.min(room.x * CUT[3] / CUT[2]);
    vec2(height * CUT[2] / CUT[3], height)
}

/// The figure in `rect`: the skeleton in the colour of the scheme, its body in `hull` (see [`health_tint`]), each hurt
/// part filled with the colour of its bed, with the number of the bed beside it and a cross over a severe one. Gives
/// each piece with its middle on the screen.
pub fn figure(ui: &Ui, scheme: &Scheme, rect: Rect, hull: Color32, body: &Body) -> Vec<(Piece, Pos2)> {
    let size = fitted(rect.size());
    let origin = rect.center() - size / 2.0;
    let on_screen = |(x, y): (f32, f32)| origin + vec2(x - CUT[0], y - CUT[1]) * (size.y / CUT[3]);
    let unit = size.y / UNIT;
    let painter = ui.painter();
    let pixels = ui.ctx().pixels_per_point();
    let height = picture::texture_height(size.y * pixels);
    let drawing = Drawing::for_height(size.y);
    if size.y >= 1.0
        && let Some(made) = picture::texture(ui.ctx(), ui.scope_id(), drawing, height, paints(scheme, hull, body))
    {
        // On whole pixels, so the lines of the drawing stay sharp.
        let corner = ((origin.to_vec2() * pixels).round() / pixels).to_pos2();
        let whole = Rect::from_min_max(Pos2::ZERO, egui::pos2(1.0, 1.0));
        painter.image(made.id(), Rect::from_min_size(corner, size), whole, Color32::WHITE);
    }
    let ground = color(scheme.surface);
    for piece in Piece::ALL {
        let Some(tier) = piece.tier(body) else { continue };
        if tier <= SEVERE {
            let middle = on_screen(piece.middle());
            let arm = 4.5 * unit;
            let width = (2.4 * unit).max(1.2);
            // A rim in the colour of the card keeps the cross apart from the bones.
            for stroke in [Stroke::new(width + 2.0, ground), Stroke::new(width, color(scheme.fg))] {
                painter.line_segment([middle - vec2(arm, arm), middle + vec2(arm, arm)], stroke);
                painter.line_segment([middle + vec2(-arm, arm), middle + vec2(arm, -arm)], stroke);
            }
        }
        if size.y >= SMALL_BELOW {
            let letters = number_size(unit);
            let radius = letters * 0.62;
            let tone = color(tone_colour(scheme, tier_tone(tier)));
            let at = on_screen(piece.number_at());
            // The badge stays inside the place of the figure.
            let at = egui::pos2(
                at.x.clamp(rect.left() + radius + 1.0, (rect.right() - radius - 1.0).max(rect.left() + radius + 1.0)),
                at.y.clamp(rect.top() + radius + 1.0, (rect.bottom() - radius - 1.0).max(rect.top() + radius + 1.0)),
            );
            painter.circle(at, radius, ground, Stroke::new(1.0, tone));
            let font = egui::FontId::proportional(letters);
            painter.text(at, egui::Align2::CENTER_CENTER, tier.to_string(), font, tone);
        }
    }
    Piece::ALL.into_iter().map(|piece| (piece, on_screen(piece.middle()))).collect()
}

/// The colour of the body of the figure: that of a healthy figure, or the warning colour of the health once it is
/// under its threshold. The bones keep their colour.
pub fn health_tint(scheme: &Scheme, health: Option<f64>, limits: &Limits) -> Color32 {
    match health.map(|share| look::level(share, limits.health_below)) {
        Some(tone @ (Tone::Orange | Tone::Red)) => color(tone_colour(scheme, tone)),
        _ => healthy_colour(scheme),
    }
}

/// The most room the box of the card keeps around its content.
const CARD_PAD: f32 = 8.0;

/// The card in `rect`, in a box like a tile, its content fitted in by [`fit`]: the figure, the bed and the strip of five
/// values under it where there is room, the values beside the figure in a low card, the figure alone in a small one.
pub fn tile(ui: &mut Ui, scheme: &Scheme, rect: Rect, body: &Body, state: &State, now: Instant, limits: &Limits) {
    let radius = crate::box_radius(scheme);
    ui.painter().rect(
        rect,
        radius,
        color(scheme.surface),
        Stroke::new(1.0, color(scheme.line)),
        egui::StrokeKind::Inside,
    );
    widgets::paint_corner_marks(ui, scheme, rect, radius);
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    inner.style_mut().interaction.selectable_labels = false;
    // A low card keeps less room around its content, so the figure stays large enough to be made out.
    let pad = (rect.height() * 0.05).clamp(3.0, CARD_PAD);
    fit(&mut inner, scheme, rect.shrink(pad), body, state, now, limits);
}

/// The size of the number beside a hurt piece: the size of the interface that lies nearest to `15.0 * scale`,
/// so that no text of the overview has a size of its own.
fn number_size(scale: f32) -> f32 {
    [crate::SMALL_SIZE, crate::BODY_SIZE, crate::BODY_SIZE * crate::widgets::CARD_TITLE_SCALE, crate::HEADING_SIZE]
        .into_iter()
        .min_by(|a, b| (a - 15.0 * scale).abs().total_cmp(&(b - 15.0 * scale).abs()))
        .unwrap_or(crate::BODY_SIZE)
}

/// The name of the figure with the health.
fn figure_name(health: Option<f64>) -> String {
    let percent = health.map_or_else(|| "–".to_string(), |h| format!("{} %", (h * 100.0).round() as i64));
    tf("tm_bio_figur", &[("0", Arg::from(percent))])
}

/// What a piece says of itself: its name and the bed it needs, or that it is unhurt.
fn piece_said(piece: Piece, body: &Body) -> String {
    match piece.tier(body) {
        Some(tier) => tf("tm_bio_punkt", &[("0", Arg::from(t(piece.text_key()))), ("1", Arg::from(i64::from(tier)))]),
        None => tf("tm_bio_heil", &[("0", Arg::from(t(piece.text_key())))]),
    }
}

/// The figure, centred in its column and `height` high, and the bed needed under it (nothing while unhurt).
fn figure_with_line(ui: &mut Ui, scheme: &Scheme, body: &Body, health: Option<f64>, limits: &Limits, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    figure_at(ui, scheme, rect, body, health, limits);
    if let Some(worst) = body.worst() {
        let tint = color(tone_colour(scheme, tier_tone(worst)));
        ui.vertical_centered(|column| {
            column.add(egui::Label::new(RichText::new(bed_line(worst)).strong().color(tint)).wrap());
        });
    }
}

/// The figure in `rect`, named with the health, each piece naming itself and what it needs on hover.
fn figure_at(ui: &mut Ui, scheme: &Scheme, rect: Rect, body: &Body, health: Option<f64>, limits: &Limits) {
    let response = ui.interact(rect, ui.make_persistent_id("biometrie-figur"), Sense::hover());
    let tint = health_tint(scheme, health, limits);
    let pieces = figure(ui, scheme, rect, tint, body);
    let name = figure_name(health);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &name));
    // Each piece names itself and what it needs on hover.
    let scale = fitted(rect.size()).y / UNIT;
    for (piece, middle) in pieces {
        let spot = Rect::from_center_size(middle, vec2(18.0, 22.0) * scale.max(0.8));
        let id = ui.make_persistent_id(("biometrie-teil", piece.text_key()));
        let said = piece_said(piece, body);
        let hover = ui.interact(spot, id, Sense::hover());
        hover.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
        hover.on_hover_text(&said);
    }
}

/// The size of the symbol before the name of a field of the strip.
const STRIP_ICON: f32 = 12.0;
/// The room between the fields of the strip and between the symbol and the name.
const STRIP_GAP: f32 = 4.0;
/// The room inside a field of the strip, left and right.
const STRIP_PAD: f32 = 4.0;

/// How many fields of the strip stand in each row: as many in one row as fit `width` at `need` each, the rest in
/// further rows, the rows filled as evenly as they can be (five in two rows: three and two).
pub fn strip_rows(count: usize, need: f32, width: f32) -> Vec<usize> {
    if count == 0 {
        return Vec::new();
    }
    let fit = (((width + STRIP_GAP) / (need + STRIP_GAP)).floor() as usize).clamp(1, count);
    let rows = count.div_ceil(fit);
    let per = count.div_ceil(rows);
    let mut left = count;
    let mut shape = Vec::with_capacity(rows);
    for row in 0..rows {
        let here = per.min(left - (rows - row - 1));
        shape.push(here);
        left -= here;
    }
    shape
}

/// The strip under the figure: health, body temperature, pulse, oxygen and intoxication, in the order of the game,
/// each in a small field with its symbol, the value in the colour of its level or of its scale. Where the names fit
/// in at most two rows, each name stands small above its value; else the symbol stands beside the value and the name
/// shows on hover. The fields that do not fit beside each other go into further rows. [`fit`] chooses the same way.
#[cfg(test)]
fn strip(ui: &mut Ui, scheme: &Scheme, state: &State, now: Instant, limits: &Limits) {
    let width = ui.available_width();
    let named = strip_plan(ui, scheme, state, now, limits, width, true);
    let plan = if named.rows.len() <= 2 && named.fits(width) {
        named
    } else {
        strip_plan(ui, scheme, state, now, limits, width, false)
    };
    draw_strip(ui, scheme, plan, width);
}

/// The strip as `plan` sets it out, `width` wide.
fn draw_strip(ui: &mut Ui, scheme: &Scheme, plan: StripPlan, width: f32) {
    ui.add_space(STRIP_TOP);
    let StripPlan { fields, rows, cell, height, named, .. } = plan;
    let mut fields = fields.into_iter();
    // The rows stand exactly as [`StripPlan::total`] counts them: their own gap, no spacing of the column besides.
    ui.vertical(|column| {
        column.spacing_mut().item_spacing.y = 0.0;
        for (number, count) in rows.into_iter().enumerate() {
            if number > 0 {
                column.add_space(STRIP_GAP);
            }
            column.horizontal(|row| {
                row.spacing_mut().item_spacing.x = STRIP_GAP;
                // A shorter row stands in the middle under the full one.
                let used = cell * count as f32 + STRIP_GAP * (count as f32 - 1.0);
                row.add_space(((width - used) / 2.0).max(0.0));
                for (entry, name, value, tint) in fields.by_ref().take(count) {
                    strip_field(row, scheme, (entry, &name, &value, tint), vec2(cell, height), named);
                }
            });
        }
    });
}

/// The room above the strip.
const STRIP_TOP: f32 = 4.0;

/// A value of the strip: its entry, its name, the value as shown and its colour.
type StripValue = (&'static Entry, String, String, Color32);

/// The fields of the strip and how they stand: the fields in their order, the number of fields in each row, the width
/// and the height of a field, the width a field needs, whether the names stand above the values.
struct StripPlan {
    fields: Vec<StripValue>,
    rows: Vec<usize>,
    cell: f32,
    height: f32,
    need: f32,
    named: bool,
}

impl StripPlan {
    /// The height of the whole strip with the room above it.
    fn total(&self) -> f32 {
        let rows = self.rows.len() as f32;
        STRIP_TOP + rows * self.height + (rows - 1.0).max(0.0) * STRIP_GAP
    }

    /// Whether every field gets the width it needs in `width`.
    fn fits(&self, width: f32) -> bool {
        self.need <= width
    }
}

/// The five values of the strip with their names, as read now.
fn strip_values(scheme: &Scheme, state: &State, now: Instant, limits: &Limits) -> Vec<StripValue> {
    STRIP
        .iter()
        .filter_map(|key| catalog::entry(key))
        .map(|entry| {
            let reading = state.read(entry, now);
            let value = reading.as_ref().map_or_else(|| "–".to_string(), |r| catalog::shown(entry, r));
            let tint = gauge_of(entry, reading.as_ref(), limits).map_or(scheme.fg, |g| tone_colour(scheme, g.tone()));
            (entry, entry.name(), value, color(tint))
        })
        .collect()
}

/// How the strip stands in `width`, the names above the values or not.
fn strip_plan(
    ui: &Ui,
    scheme: &Scheme,
    state: &State,
    now: Instant,
    limits: &Limits,
    width: f32,
    named: bool,
) -> StripPlan {
    let fields = strip_values(scheme, state, now, limits);
    let measure = |text: RichText, style: egui::TextStyle| {
        egui::WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, style).size().x
    };
    let need = fields
        .iter()
        .map(|(_, name, value, _)| {
            let value = measure(RichText::new(value).strong(), egui::TextStyle::Body);
            let wide = if named {
                (STRIP_ICON + STRIP_GAP + measure(RichText::new(name).small(), egui::TextStyle::Small)).max(value)
            } else {
                STRIP_ICON + STRIP_GAP + value
            };
            wide + STRIP_PAD * 2.0 + 2.0
        })
        .fold(0.0, f32::max);
    let rows = strip_rows(fields.len(), need, width);
    let widest = rows.iter().copied().max().unwrap_or(1) as f32;
    let cell = ((width - STRIP_GAP * (widest - 1.0)) / widest).max(1.0);
    let small = ui.text_style_height(&egui::TextStyle::Small).max(STRIP_ICON);
    let body = ui.text_style_height(&egui::TextStyle::Body);
    let height = if named { small + body + 10.0 } else { body.max(STRIP_ICON) + 8.0 };
    StripPlan { fields, rows, cell, height, need, named }
}

/// One field of the strip in a place of `size`: the symbol, and the name small above the value when `named`, else
/// the symbol beside the value.
fn strip_field(row: &mut Ui, scheme: &Scheme, field: (&Entry, &str, &str, Color32), size: egui::Vec2, named: bool) {
    let (entry, name, value, tint) = field;
    let (rect, response) = row.allocate_exact_size(size, Sense::hover());
    let radius = crate::control_radius(scheme);
    row.painter().rect(
        rect,
        radius,
        color(scheme.surface),
        Stroke::new(1.0, color(scheme.line)),
        egui::StrokeKind::Inside,
    );
    let text = row.text_style_height(&egui::TextStyle::Body);
    let pad = if named { 3.0 } else { ((size.y - text.max(STRIP_ICON)) / 2.0).clamp(0.0, 3.0) };
    let inner = rect.shrink2(vec2(STRIP_PAD, pad));
    let layout = if named {
        egui::Layout::top_down(egui::Align::Center)
    } else {
        egui::Layout::left_to_right(egui::Align::Center)
    };
    let mut place = row.new_child(egui::UiBuilder::new().max_rect(inner).layout(layout));
    place.spacing_mut().item_spacing = vec2(STRIP_GAP, 0.0);
    // The symbol and a text beside it, together in the middle of the line.
    let with_symbol = |line: &mut Ui, text: RichText, style: egui::TextStyle| {
        line.spacing_mut().item_spacing.x = STRIP_GAP;
        let wide = STRIP_ICON
            + STRIP_GAP
            + egui::WidgetText::from(text.clone())
                .into_galley(line, Some(egui::TextWrapMode::Extend), f32::INFINITY, style)
                .size()
                .x;
        line.add_space(((line.available_width() - wide) / 2.0).max(0.0));
        if let Some(symbol) = crate::icons::image(catalog::icon(entry), scheme.sub, STRIP_ICON) {
            line.add(symbol);
        }
        line.add(egui::Label::new(text).truncate());
    };
    if named {
        place.horizontal(|head| {
            with_symbol(head, RichText::new(name).small().color(color(scheme.sub)), egui::TextStyle::Small)
        });
        place.add(egui::Label::new(RichText::new(value).strong().color(tint)).truncate());
    } else {
        with_symbol(&mut place, RichText::new(value).strong().color(tint), egui::TextStyle::Body);
    }
    let said = format!("{name}: {value}");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
    response.on_hover_text(value_hint(entry, &said));
}

/// The hover of a value: its name and value, for the intoxication with the note that the telemetry gives a level,
/// not the share the game shows.
fn value_hint(entry: &Entry, said: &str) -> String {
    if entry.key == "rausch" { format!("{said}\n{}", t("tm_bio_rausch_h")) } else { said.to_string() }
}

/// The line under the figure that names the bed the worst injury needs.
fn bed_line(tier: u8) -> String {
    tf("tm_bio_bett", &[("0", Arg::from(i64::from(tier)))])
}

/// The smallest place in which the figure can still be made out, its injuries told apart by colour. [`fit`] draws
/// into smaller places too, the figure then smaller still.
pub const SMALLEST: egui::Vec2 = egui::vec2(28.0, 50.0);
/// The room between the rows of the values beside the figure.
const SIDE_GAP: f32 = 2.0;
/// The least height the figure keeps above the strip; with less room the card shows the figure alone.
const FIGURE_WITH_STRIP: f32 = 90.0;

/// How [`fit`] fills a place of `size`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    /// The figure, the bed and the strip with the names above the values.
    Named,
    /// The figure, the bed and the strip with the symbols beside the values, the names on hover.
    Short,
    /// The figure on the left, the values one under the other beside it with their symbols, the bed below them where
    /// it fits; the names on hover.
    Side,
    /// The figure alone; the bed, the injuries and the values on hover.
    Alone,
}

/// The figure, the bed under it and the strip, fitted into `rect`: the strip and the bed take what they need, the
/// figure the rest of the height, so it grows with the place it is given. A place too small for the strip shows the
/// figure alone, which tells the rest on hover. Gives how it filled the place.
pub fn fit(
    ui: &mut Ui,
    scheme: &Scheme,
    rect: Rect,
    body: &Body,
    state: &State,
    now: Instant,
    limits: &Limits,
) -> Fill {
    let mut inner =
        ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    inner.set_clip_rect(rect.intersect(ui.clip_rect()));
    let health = state.read_key("gesundheit", now).and_then(|r| r.number()).filter(|v| v.is_finite());
    let width = rect.width();
    let spacing = inner.spacing().item_spacing.y;
    let bed = body.worst().map_or(0.0, |worst| {
        let line = egui::WidgetText::from(RichText::new(bed_line(worst)).strong()).into_galley(
            &inner,
            Some(egui::TextWrapMode::Wrap),
            width,
            egui::TextStyle::Body,
        );
        // A bed line that would break inside a word does not fit.
        if line.rows.len() > 2 || line.size().x > width { f32::INFINITY } else { line.size().y + spacing }
    });
    let room = |plan: &StripPlan| rect.height() - plan.total() - bed - spacing;
    let named = strip_plan(&inner, scheme, state, now, limits, width, true);
    let chosen = if named.rows.len() <= 2 && named.fits(width) && room(&named) >= FIGURE_WITH_STRIP {
        Some(named)
    } else {
        let short = strip_plan(&inner, scheme, state, now, limits, width, false);
        (short.fits(width) && room(&short) >= FIGURE_WITH_STRIP).then_some(short)
    };
    match chosen {
        Some(plan) => {
            let fill = if plan.named { Fill::Named } else { Fill::Short };
            figure_with_line(&mut inner, scheme, body, health, limits, room(&plan));
            draw_strip(&mut inner, scheme, plan, width);
            fill
        }
        None => {
            if figure_beside(&mut inner, scheme, rect, body, health, (state, now, limits)) {
                return Fill::Side;
            }
            let values = strip_values(scheme, state, now, limits);
            figure_alone(&mut inner, scheme, rect, body, health, limits, &alone_hint(body, health, &values));
            Fill::Alone
        }
    }
}

/// The figure on the left of `rect` as high as it, the five values one under the other beside it, the bed below them
/// where there is room; nothing and `false` when the values do not fit beside the figure.
fn figure_beside(
    ui: &mut Ui,
    scheme: &Scheme,
    rect: Rect,
    body: &Body,
    health: Option<f64>,
    (state, now, limits): (&State, Instant, &Limits),
) -> bool {
    let plan = strip_plan(ui, scheme, state, now, limits, f32::INFINITY, false);
    let row = ui.text_style_height(&egui::TextStyle::Body).max(STRIP_ICON) + 2.0;
    let count = plan.fields.len() as f32;
    let list = count * row + (count - 1.0).max(0.0) * SIDE_GAP;
    let figure_width = (rect.height() * CUT[2] / CUT[3]).ceil() + STRIP_GAP;
    let rest = rect.width() - figure_width - STRIP_GAP;
    if rest < plan.need || rect.height() < list || figure_width < SMALLEST.x {
        return false;
    }
    let bed = body.worst().and_then(|worst| {
        let line = egui::WidgetText::from(RichText::new(bed_line(worst)).strong()).into_galley(
            ui,
            Some(egui::TextWrapMode::Wrap),
            rest,
            egui::TextStyle::Body,
        );
        (line.rows.len() <= 2 && line.size().x <= rest && list + SIDE_GAP + line.size().y <= rect.height())
            .then(|| (worst, line.size().y))
    });
    let figure_rect = Rect::from_min_size(rect.min, vec2(figure_width, rect.height()));
    figure_at(ui, scheme, figure_rect, body, health, limits);
    let used = list + bed.map_or(0.0, |(_, high)| SIDE_GAP + high);
    let top = rect.top() + ((rect.height() - used) / 2.0).max(0.0);
    let column = Rect::from_min_max(egui::pos2(rect.right() - rest, top), rect.max);
    let mut place =
        ui.new_child(egui::UiBuilder::new().max_rect(column).layout(egui::Layout::top_down(egui::Align::Min)));
    place.spacing_mut().item_spacing.y = SIDE_GAP;
    for (entry, name, value, tint) in &plan.fields {
        strip_field(&mut place, scheme, (entry, name, value, *tint), vec2(rest, row), false);
    }
    if let Some((worst, _)) = bed {
        let tint = color(tone_colour(scheme, tier_tone(worst)));
        place.add(egui::Label::new(RichText::new(bed_line(worst)).strong().color(tint)).wrap());
    }
    true
}

/// The figure filling `rect`, without its line and strip: `hint` on hover.
fn figure_alone(
    ui: &mut Ui,
    scheme: &Scheme,
    rect: Rect,
    body: &Body,
    health: Option<f64>,
    limits: &Limits,
    hint: &str,
) {
    let response = ui.allocate_rect(rect, Sense::hover());
    figure(ui, scheme, rect, health_tint(scheme, health, limits), body);
    let name = figure_name(health);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &name));
    response.on_hover_text(hint);
}

/// The hover of the figure alone: its name, the bed of the worst injury, each hurt piece, then the five values.
fn alone_hint(body: &Body, health: Option<f64>, values: &[StripValue]) -> String {
    let mut lines = vec![figure_name(health)];
    if let Some(worst) = body.worst() {
        lines.push(bed_line(worst));
        lines.extend(Piece::ALL.into_iter().filter(|p| p.tier(body).is_some()).map(|p| piece_said(p, body)));
    }
    lines.extend(values.iter().map(|(entry, name, value, _)| value_hint(entry, &format!("{name}: {value}"))));
    lines.join("\n")
}

/// How badly the body of the sample page is hurt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SampleBody {
    /// Nothing is hurt.
    Healthy,
    /// Only the left arm, tier 3.
    Slight,
    /// The left arm tier 3 and the torso tier 2.
    #[default]
    Severe,
}

/// The body of the sample page in the state `state`.
pub fn sample_body(state: SampleBody) -> Body {
    let mut body = Body::default();
    if state != SampleBody::Healthy {
        body.hurt(Part::LeftArm, 3, Some(0.8));
    }
    if state == SampleBody::Severe {
        body.hurt(Part::Chest, 2, Some(0.8));
        body.hurt(Part::Belly, 2, Some(0.8));
    }
    body
}

#[cfg(test)]
mod tests {
    use super::{Drawing, Piece, color, healthy_colour, paints, picture, tier_tone, tone_colour};
    use egui::Color32;

    /// The colour of the pixel of the composed large drawing at a point of the drawing.
    fn pixel(image: &egui::ColorImage, (x, y): (f32, f32)) -> Color32 {
        let [width, height] = image.resolution();
        let at = |v: f32, low: f32, long: f32, pixels: usize| ((v - low) / long * pixels as f32) as usize;
        let cut = picture::CUT;
        image.pixels()[at(y, cut[1], cut[3], height) * width + at(x, cut[0], cut[2], width)]
    }

    /// The strongest pixel around a point: a bone beside a gap.
    fn strongest(image: &egui::ColorImage, (x, y): (f32, f32)) -> Color32 {
        (-20..=20).map(|d| pixel(image, (x + d as f32, y))).max_by_key(|c| c.a()).expect("pixels")
    }

    fn scheme_of(colour: Color32) -> versekit_core::theme::Color {
        let [r, g, b, _] = colour.to_srgba_unmultiplied();
        versekit_core::theme::Color { r, g, b }
    }

    /// The three bodies of the sample page hurt nothing, the left arm alone, and the arm with the torso.
    #[test]
    fn the_sample_bodies_differ_in_their_hurt_pieces() {
        use super::{SampleBody, sample_body};
        let hurt = |state| {
            let body = sample_body(state);
            Piece::ALL.into_iter().filter(|p| p.tier(&body).is_some()).count()
        };
        assert_eq!(hurt(SampleBody::Healthy), 0);
        assert_eq!(hurt(SampleBody::Slight), 1);
        assert!(hurt(SampleBody::Severe) > 1);
        assert_eq!(SampleBody::default(), SampleBody::Severe);
    }

    /// A hurt part is painted in the colour of its bed and filled, the others stay in the colour of a healthy figure.
    #[test]
    fn a_hurt_part_takes_the_colour_of_its_bed() {
        use versekit_core::telemetry::biometrics::{Body, Part};
        let scheme = versekit_core::theme::by_id("original").expect("scheme");
        let mut body = Body::default();
        body.hurt(Part::LeftArm, 3, Some(0.5));
        body.hurt(Part::Chest, 2, Some(0.5));
        body.hurt(Part::RightLeg, 1, Some(0.5));
        let healthy = healthy_colour(scheme);
        let image = picture::compose(Drawing::Large, 1200, &paints(scheme, healthy, &body)).expect("picture");
        let near = |colour: Color32, wanted: Color32| scheme_of(colour).distance(scheme_of(wanted)) < 3.0;
        for piece in Piece::ALL {
            let wanted = piece.tier(&body).map_or(healthy, |t| color(tone_colour(scheme, tier_tone(t))));
            let found = strongest(&image, piece.middle());
            assert!(found.a() > 100, "{piece:?}: a bone at its middle, {found:?}");
            assert!(near(found, wanted), "{piece:?}: {found:?} instead of {wanted:?}");
        }
    }

    /// Under the threshold of the health the body takes its warning colour, the bones keep theirs; above it and
    /// without a health both are alike.
    #[test]
    fn low_health_colours_the_body_and_leaves_the_bones() {
        use versekit_core::telemetry::biometrics::Body;
        let scheme = versekit_core::theme::by_id("original").expect("scheme");
        let limits = versekit_core::telemetry::warnings::Limits::default();
        let healthy = healthy_colour(scheme);
        assert_eq!(super::health_tint(scheme, None, &limits), healthy);
        assert_eq!(super::health_tint(scheme, Some(1.0), &limits), healthy);
        let hull = super::health_tint(scheme, Some(0.1), &limits);
        assert_eq!(hull, color(scheme.red));
        let image = picture::compose(Drawing::Small, 420, &paints(scheme, hull, &Body::default())).expect("picture");
        let near = |colour: Color32, wanted: Color32| scheme_of(colour).distance(scheme_of(wanted)) < 3.0;
        // The belly beside the spine is body, the spine is bone.
        assert!(near(pixel(&image, (470.0, 530.0)), hull), "{:?}", pixel(&image, (470.0, 530.0)));
        assert!(near(pixel(&image, (511.0, 530.0)), healthy), "{:?}", pixel(&image, (511.0, 530.0)));
    }

    /// In every scheme a healthy figure is told from each bed, also where the accent is orange, red or yellow.
    #[test]
    fn a_hurt_part_is_told_from_a_healthy_one_in_every_scheme() {
        for scheme in versekit_core::theme::schemes() {
            let healthy = scheme_of(healthy_colour(scheme));
            for tier in 1..=3 {
                let apart = healthy.distance(tone_colour(scheme, tier_tone(tier)));
                assert!(apart >= versekit_core::theme::GOOD_APART, "{} tier {tier}: {apart:.1}", scheme.id);
            }
        }
    }

    /// Where the accent stands next to a warning, a healthy figure is a plain grey, not a brown mixed from the accent.
    #[test]
    fn a_healthy_figure_is_grey_where_the_accent_is_near_a_warning() {
        let mut seen = Vec::new();
        for scheme in versekit_core::theme::schemes() {
            if scheme.accent.apart_from(&scheme.warnings()) {
                continue;
            }
            seen.push(scheme.id);
            let c = scheme_of(healthy_colour(scheme));
            let spread = c.r.max(c.g).max(c.b) - c.r.min(c.g).min(c.b);
            assert!(spread <= 16, "{}: {} is no grey", scheme.id, c.to_hex());
        }
        assert_eq!(seen, ["krt", "glut", "kontrast"]);
    }

    /// The contour of the armpits is body, not bone: under a low health it warns with the rest of the body.
    #[test]
    fn the_armpits_warn_with_the_body() {
        use versekit_core::telemetry::biometrics::Body;
        let scheme = versekit_core::theme::by_id("original").expect("scheme");
        let healthy = healthy_colour(scheme);
        let hull = color(scheme.red);
        let image = picture::compose(Drawing::Large, 1200, &paints(scheme, hull, &Body::default())).expect("picture");
        let grey = &picture::decoded(Drawing::Large).expect("picture").grey;
        let [width, height] = image.resolution();
        let (mut looked, mut bone) = (0, 0);
        for (at, found) in image.pixels().iter().enumerate() {
            let (x, y) = ((at % width) as u32, (at / width) as u32);
            let (px, py) = picture::point_of(x, y, width as u32, height as u32);
            let value = grey.get_pixel(x, y)[0];
            if !Drawing::Large.contour_at(px, py) || !(30..130).contains(&value) {
                continue;
            }
            looked += 1;
            if scheme_of(*found).distance(scheme_of(healthy)) < scheme_of(*found).distance(scheme_of(hull)) {
                bone += 1;
            }
        }
        assert!(looked > 500, "{looked} pixels of the contour");
        assert_eq!(bone, 0, "of {looked}");
    }

    /// From 100 to 200 per cent the drawing is composed in the pixels of the screen, not in points, and stands on
    /// whole pixels.
    #[test]
    fn the_drawing_is_as_fine_as_the_screen() {
        use versekit_core::telemetry::biometrics::Body;
        let _guard = crate::language_lock();
        let scheme = versekit_core::theme::by_id("original").expect("scheme");
        for scale in [1.0_f32, 1.5, 2.0] {
            for points in [90.0_f32, 300.0] {
                let place = egui::Rect::from_min_size(egui::pos2(10.3, 10.7), egui::vec2(200.0, points));
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(260.0, 340.0))
                    .with_pixels_per_point(scale)
                    .build_ui(|ui| {
                        super::figure(ui, scheme, place, healthy_colour(scheme), &Body::default());
                    });
                harness.run();
                let (id, rect) = harness
                    .output()
                    .shapes
                    .iter()
                    .find_map(|clipped| match &clipped.shape {
                        egui::Shape::Rect(shape) => shape.brush.as_ref().map(|b| (b.fill_texture_id, shape.rect)),
                        egui::Shape::Mesh(mesh) => Some((mesh.texture_id, mesh.calc_bounds())),
                        _ => None,
                    })
                    .expect("the drawing");
                let [width, height] = harness.ctx.tex_manager().read().meta(id).expect("texture").resolution;
                let pixels = rect.size() * scale;
                assert_eq!(height as u32, picture::texture_height(points * scale), "{scale} {points}");
                assert!((height as f32 - pixels.y).abs() <= 8.0, "{scale} {points}: {height} for {}", pixels.y);
                assert!((width as f32 - pixels.x).abs() <= 5.0, "{scale} {points}: {width} for {}", pixels.x);
                for corner in [rect.left() * scale, rect.top() * scale] {
                    assert!((corner - corner.round()).abs() < 0.01, "{scale} {points}: between pixels at {corner}");
                }
            }
        }
    }

    /// While the size of the figure changes from frame to frame it keeps its texture; the new size is composed once
    /// it stands, and a change of colour at once.
    #[test]
    fn a_figure_being_dragged_is_composed_once_it_stands() {
        use versekit_core::telemetry::biometrics::{Body, Part};
        let _guard = crate::language_lock();
        let scheme = versekit_core::theme::by_id("original").expect("scheme");
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let draw = |time: f64, height: f32, body: &Body| {
            let input = egui::RawInput { time: Some(time), ..Default::default() };
            let place = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, height));
            let mut output = ctx.run_ui(input, |ui| {
                super::figure(ui, scheme, place, healthy_colour(scheme), body);
            });
            output.textures_delta.clear();
            let id = output
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(shape) => shape.brush.as_ref().map(|b| b.fill_texture_id),
                    egui::Shape::Mesh(mesh) => Some(mesh.texture_id),
                    _ => None,
                })
                .expect("the drawing");
            ctx.tex_manager().read().meta(id).expect("texture").resolution[1]
        };
        let well = Body::default();
        assert_eq!(draw(0.0, 300.0, &well), 304);
        for step in 1..20 {
            let height = 300.0 + 10.0 * step as f32;
            assert_eq!(draw(0.02 * f64::from(step), height, &well), 304, "stretched at {height}");
        }
        assert_eq!(draw(1.0, 490.0, &well), 496, "composed once it stands");
        let mut hurt = Body::default();
        hurt.hurt(Part::LeftArm, 2, Some(0.5));
        assert_eq!(draw(1.02, 400.0, &hurt), 400, "a new colour at once");
    }

    /// The picture: one drawing, the number of the bed beside a hurt part and a cross over a severe one only, the
    /// same texture as long as nothing changes.
    #[test]
    fn a_hurt_part_is_numbered_and_a_severe_one_crossed_out() {
        use versekit_core::telemetry::biometrics::{Body, Part};
        let _guard = crate::language_lock();
        let scheme = versekit_core::theme::by_id("original").expect("scheme");
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let draw = |body: &Body| {
            let place = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(200.0, 440.0));
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                super::figure(ui, scheme, place, healthy_colour(scheme), body);
            });
            output.textures_delta.clear();
            let (mut pictures, mut texts, mut lines) = (Vec::new(), Vec::new(), 0);
            for clipped in &output.shapes {
                match &clipped.shape {
                    egui::Shape::Rect(rect) => {
                        if let Some(brush) = &rect.brush {
                            pictures.push(brush.fill_texture_id);
                        }
                    }
                    egui::Shape::Mesh(mesh) => pictures.push(mesh.texture_id),
                    egui::Shape::Text(text) => texts.push(text.galley.text().to_string()),
                    egui::Shape::LineSegment { .. } => lines += 1,
                    _ => {}
                }
            }
            (pictures, texts, lines)
        };
        let (unhurt, texts, lines) = draw(&Body::default());
        assert_eq!(unhurt.len(), 1, "one drawing");
        assert!(texts.is_empty() && lines == 0);
        assert_eq!(draw(&Body::default()).0, unhurt, "the texture is kept");
        let mut body = Body::default();
        body.hurt(Part::LeftArm, 2, Some(0.5));
        let (hurt, texts, lines) = draw(&body);
        assert_ne!(hurt, unhurt, "another picture for another body");
        assert_eq!(texts, ["2"]);
        assert_eq!(lines, 0, "no cross without a severe injury");
        body.hurt(Part::RightLeg, 1, Some(0.5));
        let (_, texts, lines) = draw(&body);
        assert!(texts.contains(&"1".to_string()) && texts.contains(&"2".to_string()));
        assert_eq!(lines, 4, "one cross with its rim");
    }

    #[test]
    fn the_strip_breaks_into_rows_filled_evenly() {
        use super::strip_rows;
        assert_eq!(strip_rows(5, 60.0, 340.0), [5]);
        assert_eq!(strip_rows(5, 105.0, 340.0), [3, 2]);
        assert_eq!(strip_rows(5, 105.0, 220.0), [2, 2, 1]);
        assert_eq!(strip_rows(5, 105.0, 50.0), [1, 1, 1, 1, 1]);
        assert_eq!(strip_rows(4, 105.0, 340.0), [2, 2]);
        assert!(strip_rows(0, 105.0, 340.0).is_empty());
    }

    /// The five values of the strip in the order of the game, every name and value whole at every width of the
    /// column, in both languages; a narrow column takes a second row.
    #[test]
    fn the_strip_shows_five_values_whole_at_every_width() {
        use versekit_core::language::{Choice, set_thread_language, t};
        let _guard = crate::language_lock();
        let reader = versekit_core::telemetry::Reader::sample();
        let limits = versekit_core::telemetry::warnings::Limits::default();
        let scheme = versekit_core::theme::by_id("original").expect("scheme");
        for language in [Choice::De, Choice::En] {
            set_thread_language(language);
            let names: Vec<String> =
                ["tm_w_gesundheit", "tm_w_koerpertemperatur", "tm_w_puls", "tm_w_sauerstoff", "tm_w_rausch"]
                    .map(t)
                    .to_vec();
            let mut rows_seen = Vec::new();
            for width in [340.0, 300.0, 240.0, 180.0, 120.0] {
                let ctx = egui::Context::default();
                crate::install(&ctx);
                ctx.enable_accesskit();
                let mut cut = Vec::new();
                let mut fields = Vec::new();
                for _ in 0..3 {
                    let now = std::time::Instant::now();
                    reader.refresh_sample(now);
                    let (state, _) = reader.snapshot();
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 600.0))),
                        ..Default::default()
                    };
                    let mut output = ctx.run_ui(input, |ui| super::strip(ui, scheme, &state, now, &limits));
                    output.textures_delta.clear();
                    cut = output
                        .shapes
                        .iter()
                        .filter_map(|s| match &s.shape {
                            egui::Shape::Text(text) if text.galley.elided => Some(text.galley.text().to_string()),
                            _ => None,
                        })
                        .collect();
                    let Some(update) = output.platform_output.accesskit_update else { continue };
                    fields = update
                        .nodes
                        .iter()
                        .filter_map(|(_, n)| {
                            let label = n.label().or(n.value())?;
                            let at = n.bounds()?;
                            names.iter().position(|name| label.starts_with(&format!("{name}: "))).map(|i| (i, at))
                        })
                        .collect();
                }
                assert!(cut.is_empty(), "{language:?} at {width}: cut {cut:?}");
                fields.sort_by(|a, b| (a.1.y0, a.1.x0).partial_cmp(&(b.1.y0, b.1.x0)).expect("numbers"));
                let order: Vec<usize> = fields.iter().map(|f| f.0).collect();
                assert_eq!(order, [0, 1, 2, 3, 4], "{language:?} at {width}: the order of the game");
                assert!(
                    fields.iter().all(|f| f.1.x0 >= -0.5 && f.1.x1 <= f64::from(width) + 0.5),
                    "{language:?} at {width}: inside"
                );
                let mut tops: Vec<i64> = fields.iter().map(|f| f.1.y0.round() as i64).collect();
                tops.dedup();
                rows_seen.push(tops.len());
            }
            assert!(
                rows_seen.iter().any(|&r| r >= 2),
                "{language:?}: a narrow column takes a second row ({rows_seen:?})"
            );
        }
    }

    /// The card in a place of the board, from the smallest place to large ones, hurt, in both languages: all of it
    /// stays inside its place and no text is cut; the figure alone in small places, from one tile wide and two high
    /// on with its five values below, and the figure grows with the place.
    #[test]
    fn the_card_fits_its_place_and_the_figure_grows_with_it() {
        use super::{Fill, SMALLEST};
        use versekit_core::language::{Choice, set_thread_language, t};
        use versekit_core::telemetry::biometrics::{Body, Part};
        let _guard = crate::language_lock();
        let reader = versekit_core::telemetry::Reader::sample();
        let limits = versekit_core::telemetry::warnings::Limits::default();
        let scheme = versekit_core::theme::by_id("original").expect("scheme");
        let mut body = Body::default();
        body.hurt(Part::Neck, 1, Some(0.5));
        body.hurt(Part::LeftArm, 3, Some(0.5));
        body.hurt(Part::RightLeg, 2, Some(0.5));
        for language in [Choice::De, Choice::En] {
            set_thread_language(language);
            let names: Vec<String> =
                ["tm_w_gesundheit", "tm_w_koerpertemperatur", "tm_w_puls", "tm_w_sauerstoff", "tm_w_rausch"]
                    .map(t)
                    .to_vec();
            let mut heights = Vec::new();
            let sizes = [
                (SMALLEST, Some(Fill::Alone)),
                (egui::vec2(55.0, 110.0), Some(Fill::Alone)),
                (egui::vec2(110.0, 55.0), Some(Fill::Alone)),
                (egui::vec2(110.0, 110.0), Some(Fill::Alone)),
                (egui::vec2(220.0, 110.0), Some(Fill::Side)),
                (egui::vec2(220.0, 226.0), None),
                (egui::vec2(240.0, 300.0), None),
                (egui::vec2(460.0, 460.0), Some(Fill::Named)),
            ];
            for (size, expected) in sizes {
                let place = egui::Rect::from_min_size(egui::pos2(20.0, 30.0), size);
                let ctx = egui::Context::default();
                crate::install(&ctx);
                ctx.enable_accesskit();
                let (mut outside, mut cut, mut figure, mut values) = (Vec::new(), Vec::new(), None, 0);
                let mut fill = Fill::Alone;
                for _ in 0..3 {
                    let now = std::time::Instant::now();
                    reader.refresh_sample(now);
                    let (state, _) = reader.snapshot();
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 800.0))),
                        ..Default::default()
                    };
                    let mut output =
                        ctx.run_ui(input, |ui| fill = super::fit(ui, scheme, place, &body, &state, now, &limits));
                    output.textures_delta.clear();
                    let inside = place.expand(1.0);
                    outside = output
                        .shapes
                        .iter()
                        .map(|s| s.shape.visual_bounding_rect())
                        .filter(|r| r.is_positive() && !inside.contains_rect(*r))
                        .collect();
                    cut = output
                        .shapes
                        .iter()
                        .filter_map(|s| match &s.shape {
                            egui::Shape::Text(text) if text.galley.elided => Some(text.galley.text().to_string()),
                            _ => None,
                        })
                        .collect();
                    let Some(update) = output.platform_output.accesskit_update else { continue };
                    figure = update
                        .nodes
                        .iter()
                        .filter(|(_, n)| n.role() == egui::accesskit::Role::Image)
                        .filter_map(|(_, n)| n.bounds())
                        .map(|b| b.y1 - b.y0)
                        .reduce(f64::max);
                    values = update
                        .nodes
                        .iter()
                        .filter(|(_, n)| {
                            n.label()
                                .or(n.value())
                                .is_some_and(|l| names.iter().any(|name| l.starts_with(&format!("{name}: "))))
                        })
                        .count();
                }
                assert!(outside.is_empty(), "{language:?} {size:?}: outside its place {outside:?}");
                assert!(cut.is_empty(), "{language:?} {size:?}: cut {cut:?}");
                match expected {
                    Some(expected) => assert_eq!(fill, expected, "{language:?} {size:?}"),
                    None => assert_ne!(
                        fill,
                        Fill::Alone,
                        "{language:?} {size:?}: one tile wide and two high has its values"
                    ),
                }
                let shown = if fill == Fill::Alone { 0 } else { 5 };
                assert_eq!(values, shown, "{language:?} {size:?}: the five values below the figure");
                let figure = figure.expect("the figure");
                if matches!(fill, Fill::Alone | Fill::Side) {
                    assert!(
                        (figure - f64::from(size.y)).abs() < 1.0,
                        "{language:?} {size:?}: the figure as high as its place, {figure}"
                    );
                } else {
                    heights.push(figure);
                }
            }
            assert!(heights.windows(2).all(|w| w[1] > w[0] + 10.0), "{language:?}: the figure grows {heights:?}");
            assert!(heights[0] >= 90.0, "{language:?}: the figure above the values stays large enough {heights:?}");
        }
    }

    /// The figure alone tells on hover what the card would show: the bed, each hurt piece, the five values, and that
    /// the intoxication is a level.
    #[test]
    fn the_figure_alone_tells_the_rest_on_hover() {
        use versekit_core::language::{Choice, set_thread_language, t};
        use versekit_core::telemetry::biometrics::{Body, Part};
        let _guard = crate::language_lock();
        let scheme = versekit_core::theme::by_id("original").expect("scheme");
        let limits = versekit_core::telemetry::warnings::Limits::default();
        let mut body = Body::default();
        body.hurt(Part::LeftArm, 2, Some(0.5));
        for language in [Choice::De, Choice::En] {
            set_thread_language(language);
            let state = versekit_core::telemetry::State::default();
            let values = super::strip_values(scheme, &state, std::time::Instant::now(), &limits);
            let hint = super::alone_hint(&body, Some(0.5), &values);
            assert!(hint.contains(&super::bed_line(2)), "{hint}");
            assert!(hint.contains(&super::piece_said(Piece::LeftArm, &body)), "{hint}");
            assert!(!hint.contains(&super::piece_said(Piece::Head, &body)), "unhurt pieces stay out: {hint}");
            for key in ["tm_w_gesundheit", "tm_w_koerpertemperatur", "tm_w_puls", "tm_w_sauerstoff", "tm_w_rausch"] {
                assert!(hint.contains(&format!("{}: –", t(key))), "{key} without telemetry: {hint}");
            }
            assert!(hint.contains(&t("tm_bio_rausch_h")), "{hint}");
        }
    }

    /// Pictures of the card: unhurt, and hurt (left leg tier 1, right arm tier 2, head tier 3), in the darkest and the
    /// lightest scheme. The colours of the beds must be in the picture; with `VERSEKIT_PICTURES` set the pictures are kept
    /// in that folder, to be looked at.
    #[test]
    fn the_card_in_pictures() {
        use crate::test_picture::{dark_and_light, frame, keep};
        use versekit_core::language::{Choice, set_thread_language};
        use versekit_core::telemetry::biometrics::{Body, Part};
        let _guard = crate::language_lock();
        set_thread_language(Choice::De);
        let reader = versekit_core::telemetry::Reader::sample();
        let limits = versekit_core::telemetry::warnings::Limits::default();
        let mut hurt = Body::default();
        hurt.hurt(Part::LeftLeg, 1, Some(0.5));
        hurt.hurt(Part::RightArm, 2, Some(0.5));
        hurt.hurt(Part::Head, 3, Some(0.5));
        for scheme in dark_and_light() {
            for (name, body) in [("gesund", Body::default()), ("verletzt", hurt.clone())] {
                let ctx = egui::Context::default();
                crate::install(&ctx);
                crate::apply(&ctx, scheme);
                let now = std::time::Instant::now();
                reader.refresh_sample(now);
                let (state, _) = reader.snapshot();
                let size = egui::vec2(360.0, 560.0);
                let image = frame(&ctx, scheme, size, 2.0, |ui| {
                    let place = egui::Rect::from_min_size(egui::pos2(20.0, 20.0), size - egui::vec2(40.0, 40.0));
                    super::tile(ui, scheme, place, &body, &state, now, &limits);
                });
                let has = |tone: Color32| image.pixels().any(|p| p.0[..3] == tone.to_array()[..3]);
                for tier in 1..=3u8 {
                    let tone = color(tone_colour(scheme, tier_tone(tier)));
                    assert_eq!(has(tone), name == "verletzt", "{} {name}: the colour of tier {tier}", scheme.id);
                }
                if let Some(path) = keep(&image, &format!("figur-{}-{name}.png", scheme.id)) {
                    eprintln!("picture: {}", path.display());
                }
            }
        }
    }
}
