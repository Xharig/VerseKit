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

//! The biometrics card of the overview: a figure drawn part by part, flat and outlined as in the game, each part in a
//! faint colour of the health or, while it is hurt, filled with the colour of the medical bed it needs, the number of
//! that bed beside it and a cross over a severe injury (bed 1); the bed of the worst injury below it, a
//! strip of five small fields (health, body temperature, pulse, oxygen, intoxication) under it. It stands at the top
//! left of the board of the telemetry in the size the player drags it to; a smaller card shows the values beside the
//! figure or the figure alone.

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

/// The figure is drawn on a grid this wide and high, then scaled into its place.
const GRID: (f32, f32) = (100.0, 220.0);
/// The bed of a severe injury: the figure crosses such a part out. The game log tells of no broken bone of its own.
const SEVERE: u8 = 1;
/// The scale from which the number of the bed can be read beside a part.
const NUMBER_SCALE: f32 = 0.45;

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

    /// Its shapes on the grid, each convex and clockwise. The figure stands upright and faces the player: a round head,
    /// the torso a trapezoid, the arms narrow along it with the hands at the top of the thighs, the legs apart down to
    /// the ground.
    fn shapes(self) -> Vec<Shape> {
        let mirrored = |points: &[(f32, f32)]| points.iter().rev().map(|(x, y)| (GRID.0 - x, *y)).collect::<Vec<_>>();
        match self {
            Piece::Head => {
                vec![Shape::Polygon(NECK.to_vec()), Shape::Ellipse { center: (50.0, 18.0), radius: (11.5, 14.0) }]
            }
            Piece::Torso => vec![Shape::Polygon(TORSO.to_vec())],
            Piece::RightArm => vec![Shape::Polygon(ARM.to_vec())],
            Piece::LeftArm => vec![Shape::Polygon(mirrored(&ARM))],
            Piece::RightLeg => vec![Shape::Polygon(LEG.to_vec())],
            Piece::LeftLeg => vec![Shape::Polygon(mirrored(&LEG))],
        }
    }

    /// The middle of the piece on the grid, where its hint and its cross sit.
    fn middle(self) -> (f32, f32) {
        match self {
            Piece::Head => (50.0, 18.0),
            Piece::Torso => (50.0, 70.0),
            Piece::RightArm => (21.5, 80.0),
            Piece::LeftArm => (78.5, 80.0),
            Piece::RightLeg => (42.5, 158.0),
            Piece::LeftLeg => (57.5, 158.0),
        }
    }

    /// Where the number of the bed stands: beside the piece, outside the figure; on the torso itself.
    fn number_at(self) -> (f32, f32) {
        match self {
            Piece::Head => (70.0, 14.0),
            Piece::Torso => (50.0, 52.0),
            Piece::RightArm => (9.0, 70.0),
            Piece::LeftArm => (91.0, 70.0),
            Piece::RightLeg => (28.0, 160.0),
            Piece::LeftLeg => (72.0, 160.0),
        }
    }
}

/// One shape of a piece on the grid.
#[derive(Clone, Debug)]
enum Shape {
    Ellipse { center: (f32, f32), radius: (f32, f32) },
    Polygon(Vec<(f32, f32)>),
}

const NECK: [(f32, f32); 4] = [(45.5, 29.0), (54.5, 29.0), (54.5, 39.0), (45.5, 39.0)];
const TORSO: [(f32, f32); 4] = [(31.0, 41.0), (69.0, 41.0), (62.0, 105.0), (38.0, 105.0)];
/// The arm and the leg on the left of the screen; the other side is their mirror.
const ARM: [(f32, f32); 6] = [(28.5, 42.0), (29.5, 58.0), (22.0, 119.0), (14.0, 117.0), (19.0, 52.0), (23.0, 45.0)];
const LEG: [(f32, f32); 4] = [(36.5, 109.0), (49.2, 109.0), (46.0, 213.0), (35.5, 213.0)];

/// The figure in `rect`: each piece a flat area with a thin light outline, faint in `tint` (the colour of the health,
/// grey without one) or, while it is hurt, filled with the colour of its bed, with the number of the bed beside it and
/// a cross over a severe one. Gives each piece with its middle on the screen.
pub fn figure(ui: &Ui, scheme: &Scheme, rect: Rect, tint: Color32, body: &Body) -> Vec<(Piece, Pos2)> {
    let scale = (rect.width() / GRID.0).min(rect.height() / GRID.1);
    let origin = rect.center() - vec2(GRID.0, GRID.1) * scale / 2.0;
    let at = |(x, y): (f32, f32)| origin + vec2(x, y) * scale;
    let ground = color(scheme.surface);
    let painter = ui.painter();
    let outline = Stroke::new((1.2 * scale).clamp(0.75, 2.0), color(scheme.fg).gamma_multiply(0.75));
    for piece in Piece::ALL {
        let tier = piece.tier(body);
        let fill = match tier {
            Some(tier) => color(tone_colour(scheme, tier_tone(tier))),
            None => ground.lerp_to_gamma(tint, 0.22),
        };
        for shape in piece.shapes() {
            match shape {
                Shape::Ellipse { center, radius: (rx, ry) } => {
                    painter.add(egui::Shape::Ellipse(egui::epaint::EllipseShape {
                        center: at(center),
                        radius: vec2(rx, ry) * scale,
                        fill,
                        stroke: outline,
                        angle: 0.0,
                    }));
                }
                Shape::Polygon(points) => {
                    let points: Vec<Pos2> = points.into_iter().map(at).collect();
                    painter.add(egui::Shape::convex_polygon(points, fill, outline));
                }
            }
        }
        let Some(tier) = tier else { continue };
        if tier <= SEVERE {
            let middle = at(piece.middle());
            let arm = 5.0 * scale;
            let stroke = Stroke::new((2.6 * scale).max(1.0), color(scheme.fg));
            painter.line_segment([middle - vec2(arm, arm), middle + vec2(arm, arm)], stroke);
            painter.line_segment([middle + vec2(-arm, arm), middle + vec2(arm, -arm)], stroke);
        }
        if scale >= NUMBER_SCALE {
            let size = number_size(scale);
            // On the torso the number stands on the fill, beside the other pieces on the card.
            let ink = if piece == Piece::Torso { ground } else { color(tone_colour(scheme, tier_tone(tier))) };
            painter.text(
                at(piece.number_at()),
                egui::Align2::CENTER_CENTER,
                tier.to_string(),
                egui::FontId::proportional(size),
                ink,
            );
        }
    }
    Piece::ALL.into_iter().map(|piece| (piece, at(piece.middle()))).collect()
}

/// The colour of the figure: the level of the health in the colours of the rings, grey without a health.
pub fn health_tint(scheme: &Scheme, health: Option<f64>, limits: &Limits) -> Color32 {
    match health {
        Some(share) => color(tone_colour(scheme, look::level(share, limits.health_below))),
        None => color(scheme.sub),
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
    let scale = (rect.width() / GRID.0).min(rect.height() / GRID.1);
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
    let figure_width = (rect.height() * GRID.0 / GRID.1).ceil() + STRIP_GAP;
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

/// A body with injuries for the sample of the preview: the left arm tier 3, the torso tier 2.
pub fn sample_body() -> Body {
    let mut body = Body::default();
    body.hurt(Part::LeftArm, 3, Some(0.8));
    body.hurt(Part::Chest, 2, Some(0.8));
    body.hurt(Part::Belly, 2, Some(0.8));
    body
}

#[cfg(test)]
mod tests {
    use super::{ARM, GRID, LEG, Piece, Shape, TORSO, color, tier_tone, tone_colour};
    use egui::Color32;

    /// The highest and lowest point of some points.
    fn reach(points: &[(f32, f32)]) -> (f32, f32) {
        points.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)))
    }

    /// What is wrong with the proportions: the hands stand at the hips or the top of the thighs, not lower.
    fn faults(arm: &[(f32, f32)], torso: &[(f32, f32)], leg: &[(f32, f32)]) -> Vec<String> {
        let (hip, ground) = (reach(torso).1, reach(leg).1);
        let tips = reach(arm).1;
        let mut wrong = Vec::new();
        if tips < hip || tips > hip + (ground - hip) * 0.15 {
            wrong.push(format!("hands at {tips}, not between the hips ({hip}) and the top of the thighs"));
        }
        if reach(leg).0 <= hip {
            wrong.push("the legs are not apart from the torso".to_string());
        }
        if leg.iter().any(|p| p.0 >= GRID.0 / 2.0) {
            wrong.push("the legs are not apart from each other".to_string());
        }
        wrong
    }

    #[test]
    fn the_arms_are_short_and_the_parts_stand_apart() {
        let wrong = faults(&ARM, &TORSO, &LEG);
        assert!(wrong.is_empty(), "{wrong:#?}");
        // The check catches the long arms of before (finger tips at 132, hips ending at 112).
        let long = [(33.0, 45.0), (11.0, 132.0), (5.0, 130.0)];
        let hips = [(36.0, 40.0), (40.0, 112.0)];
        assert!(faults(&long, &hips, &LEG).join(" ").contains("hands"));
        // Every polygon is convex and clockwise, so the painter fills and edges it cleanly.
        for piece in Piece::ALL {
            for shape in piece.shapes() {
                let Shape::Polygon(p) = shape else { continue };
                for i in 0..p.len() {
                    let (a, b, c) = (p[i], p[(i + 1) % p.len()], p[(i + 2) % p.len()]);
                    let turn = (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
                    assert!(turn > 0.0, "{piece:?} at corner {i}");
                }
            }
        }
    }

    /// The picture: a hurt part is filled with the colour of its bed and carries its number, only a severe one is
    /// crossed out, an unhurt one without a health stays grey.
    #[test]
    fn a_hurt_part_is_filled_numbered_and_a_severe_one_crossed_out() {
        use versekit_core::telemetry::biometrics::{Body, Part};
        let _guard = crate::language_lock();
        let scheme = versekit_core::theme::by_id("original").expect("scheme");
        let draw = |body: &Body| {
            let ctx = egui::Context::default();
            crate::install(&ctx);
            let place = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(200.0, 440.0));
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let grey = super::health_tint(scheme, None, &Default::default());
                super::figure(ui, scheme, place, grey, body);
            });
            output.textures_delta.clear();
            let (mut fills, mut texts, mut lines) = (Vec::new(), Vec::new(), 0);
            for clipped in &output.shapes {
                match &clipped.shape {
                    egui::Shape::Path(path) => fills.push(path.fill),
                    egui::Shape::Ellipse(ellipse) => fills.push(ellipse.fill),
                    egui::Shape::Text(text) => texts.push(text.galley.text().to_string()),
                    egui::Shape::LineSegment { .. } => lines += 1,
                    _ => {}
                }
            }
            (fills, texts, lines)
        };
        let lit = |tier| crate::color(crate::telemetry_board::tone_colour(scheme, super::tier_tone(tier)));
        let (unhurt, texts, lines) = draw(&Body::default());
        assert!((1..=3).all(|tier| !unhurt.contains(&lit(tier))), "nothing lit");
        assert!(unhurt.windows(2).all(|w| w[0] == w[1]), "all in the same grey");
        assert!(texts.is_empty() && lines == 0);
        let mut body = Body::default();
        body.hurt(Part::LeftArm, 2, Some(0.5));
        let (fills, texts, lines) = draw(&body);
        assert_eq!(fills.iter().filter(|f| **f == lit(2)).count(), 1, "one part filled");
        assert_eq!(texts, ["2"]);
        assert_eq!(lines, 0, "no cross without a severe injury");
        body.hurt(Part::RightLeg, 1, Some(0.5));
        let (fills, texts, lines) = draw(&body);
        assert!(fills.contains(&lit(1)));
        assert!(texts.contains(&"1".to_string()) && texts.contains(&"2".to_string()));
        assert_eq!(lines, 2, "one cross");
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

    /// The two sides mirror each other, the left arm and leg standing on the right of the screen.
    #[test]
    fn the_left_limbs_stand_on_the_right() {
        for (left, right) in [(Piece::LeftArm, Piece::RightArm), (Piece::LeftLeg, Piece::RightLeg)] {
            let points = |piece: Piece| match piece.shapes().remove(0) {
                Shape::Polygon(points) => points,
                Shape::Ellipse { .. } => Vec::new(),
            };
            let (l, mut r) = (points(left), points(right));
            r.reverse();
            assert!(!l.is_empty() && l.len() == r.len());
            for (l, r) in l.into_iter().zip(r) {
                assert!(l.0 > GRID.0 / 2.0 && r.0 < GRID.0 / 2.0, "{left:?} right of the middle");
                assert_eq!((l.0, l.1), (GRID.0 - r.0, r.1));
            }
        }
    }
}
