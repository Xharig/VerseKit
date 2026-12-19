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

//! The compass of the heading: a band with the directions, a stroke every 5°, the degrees every 15° and the heading
//! in the middle under an arrow (overlay), and a small compass rose for a tile (overview).

use egui::{Color32, Pos2, Rect, Response, Sense, Stroke, TextStyle, Ui, pos2, vec2};
use versekit_core::language::t;
use versekit_core::telemetry::compass;
use versekit_core::theme::Scheme;

use crate::color;

/// How high the band stands.
pub const BAND_HEIGHT: f32 = 40.0;
/// The degrees the band shows across its width: a third of its width in points, between these bounds.
const SPAN: (f64, f64) = (60.0, 180.0);

/// The degrees across a band `width` points wide.
pub fn span_for(width: f32) -> f64 {
    (f64::from(width) / 3.0).clamp(SPAN.0, SPAN.1)
}

/// The band at the full width of `ui`, with the heading in the middle; the response senses clicks and drags (a band
/// dragged out of the overlay stands in a window of its own).
pub fn band(ui: &mut Ui, scheme: &Scheme, heading: f64) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, BAND_HEIGHT), Sense::click_and_drag());
    paint_band(ui, scheme, rect, heading, response.hovered() || response.dragged());
    let reading = compass::shown_in(versekit_core::language::current(), heading);
    let name = format!("{}: {reading}", t("tm_w_kompass"));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &name));
    response
}

/// Paints the band into `rect`; `hovered` draws its edge in the accent, as the tabs do.
pub fn paint_band(ui: &Ui, scheme: &Scheme, rect: Rect, heading: f64, hovered: bool) {
    let painter = ui.painter_at(rect);
    let radius = crate::control_radius(scheme);
    let edge = if hovered { scheme.accent } else { scheme.line };
    painter.rect(rect, radius, color(scheme.surface), Stroke::new(1.0, color(edge)), egui::StrokeKind::Inside);
    let span = span_for(rect.width());
    let small = TextStyle::Small.resolve(ui.style());
    let body = crate::fonts::bold(TextStyle::Body.resolve(ui.style()).size);
    let (top, label_y) = (rect.top() + 2.0, rect.top() + 25.0);
    // The heading in a box in the middle; the labels it would cover, and those the edge would cut, are left out.
    let middle = rect.center().x;
    let degrees = format!("{}°", compass::normalized(heading.round()) as i64);
    let galley = painter.layout_no_wrap(degrees, body.clone(), color(scheme.accent));
    let box_rect = Rect::from_center_size(pos2(middle, label_y), galley.size() + vec2(10.0, 2.0));
    let inner = rect.shrink2(vec2(2.0, 0.0));
    for mark in compass::marks(heading, span) {
        let x = rect.center().x + mark.at * rect.width();
        let (length, tint) = match (mark.direction, mark.number) {
            (Some(_), _) => (11.0, scheme.fg),
            (None, Some(_)) => (8.0, scheme.sub),
            _ => (5.0, scheme.sub),
        };
        painter.line_segment([pos2(x, top), pos2(x, top + length)], Stroke::new(1.5, color(tint)));
        let label = match (mark.direction, mark.number) {
            (Some(key), _) => {
                let tint = if key == compass::DIRECTIONS[0] { scheme.accent } else { scheme.fg };
                Some((t(key), body.clone(), tint))
            }
            (None, Some(number)) => Some((number.to_string(), small.clone(), scheme.sub)),
            _ => None,
        };
        if let Some((text, font, tint)) = label {
            let shape = painter.layout_no_wrap(text, font, color(tint));
            let place = Rect::from_center_size(pos2(x, label_y), shape.size());
            if inner.contains_rect(place) && !place.intersects(box_rect.expand(2.0)) {
                painter.galley(place.min, shape, color(tint));
            }
        }
    }
    // The arrow from the top, and the box with the heading over the labels.
    let arrow = vec![pos2(middle - 6.0, rect.top()), pos2(middle + 6.0, rect.top()), pos2(middle, rect.top() + 9.0)];
    painter.add(egui::Shape::convex_polygon(arrow, color(scheme.accent), Stroke::NONE));
    painter.rect(
        box_rect,
        radius,
        color(scheme.surface),
        Stroke::new(1.0, color(scheme.accent)),
        egui::StrokeKind::Inside,
    );
    painter.galley(box_rect.center() - galley.size() / 2.0, galley, color(scheme.accent));
}

/// A small compass rose around `center`: a ring with a stroke at each of the four directions, turned against the
/// heading (the vehicle points up), north longer and in the accent.
pub fn rose(ui: &Ui, scheme: &Scheme, center: Pos2, radius: f32, heading: Option<f64>) {
    let painter = ui.painter();
    painter.circle_stroke(center, radius, Stroke::new(2.0, color(crate::tiles::bar_track(scheme))));
    let Some(heading) = heading else { return };
    for quarter in 0..4 {
        // A direction stands where it lies from the vehicle: north at minus the heading, clockwise from the top.
        let angle = ((f64::from(quarter) * 90.0 - heading).to_radians() - std::f64::consts::FRAC_PI_2) as f32;
        let out = vec2(angle.cos(), angle.sin());
        let north = quarter == 0;
        let (length, tint): (f32, Color32) = if north { (7.0, color(scheme.accent)) } else { (4.0, color(scheme.sub)) };
        let stroke = Stroke::new(if north { 3.0 } else { 2.0 }, tint);
        painter.line_segment([center + out * (radius + 2.0), center + out * (radius - length)], stroke);
    }
}
