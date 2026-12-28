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

//! The page "Refineries" (`pages._refineries` of 4.12): what every refinery makes of every material, bonus
//! and penalty, one row per material and one column per bundle of stations with the same profile in one
//! system. The table scrolls sideways in an area of its own; the page itself never does. The head of a
//! column names the stations of it in a tooltip.
//!
//! It reads the same mining data as the mining page and shares its state; unlike 4.12 it shows the data as
//! soon as they arrive and offers to fetch them where they are missing.

use egui::{Align, Layout, RichText, Ui, vec2};
use versekit_core::language::t;
use versekit_core::refining::{self, Column};
use versekit_core::theme::Scheme;

use crate::color;
use crate::mining_page::{self, MiningState};
use crate::widgets;

/// The width of a column of values, at least: the short names stand on two lines of up to six letters.
const VALUE_MIN: f32 = 46.0;
const GAP: f32 = 8.0;
/// A row grows with the window up to this many lines.
const ROW_GROW: f32 = 1.8;

fn sub(scheme: &Scheme, text: impl Into<String>) -> RichText {
    RichText::new(text.into()).small().color(color(scheme.sub))
}

/// The width of the widest line of a text.
fn text_width(ui: &Ui, text: &str, style: egui::TextStyle) -> f32 {
    text.lines().map(|line| crate::joysticks_page::text_width(ui, line, style.clone())).fold(0.0, f32::max)
}

/// A value of the table: the bonus with its sign, a dot for none.
fn value_text(value: i64) -> String {
    if value == 0 { "·".to_string() } else { format!("{value:+}") }
}

/// The short name of a column; a column of stations without a name shows a question mark.
pub(crate) fn short_name(column: &Column) -> String {
    let short = refining::short_name(&column.names);
    if short == "—" { "?".to_string() } else { short }
}

/// One row of the table: its stripe and its cells side by side.
fn stripe_row(ui: &mut Ui, scheme: &Scheme, k: usize, add: impl FnOnce(&mut Ui)) {
    let fill = if k % 2 == 1 { color(scheme.bar) } else { egui::Color32::TRANSPARENT };
    egui::Frame::new().fill(fill).show(ui, |stripe| {
        stripe.horizontal(add);
    });
}

/// A cell of exactly this size with its content at the bottom, `lift` above it, at `side`: a taller text never
/// makes its row taller, so the materials and the values stay on the same rows. The response is the whole cell's.
fn cell(ui: &mut Ui, (width, height): (f32, f32), lift: f32, side: Align, text: RichText) -> egui::Response {
    let (rect, placed) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    let room = egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.max.y - lift));
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(room).layout(Layout::bottom_up(side)));
    inner.add(egui::Label::new(text).wrap_mode(egui::TextWrapMode::Extend));
    // Laid over the text: the pointer on the text belongs to the cell, so its tooltip shows there too.
    ui.interact(rect, placed.id.with("cell"), egui::Sense::hover())
}

/// The cell of a raw material: its name as the link to its page.
fn name_cell(ui: &mut Ui, (width, height): (f32, f32), lift: f32, name: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    let room = egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.max.y - lift));
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(room).layout(Layout::bottom_up(Align::Min)));
    inner.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
    crate::links::name_link(&mut inner, crate::links::Kind::Ore, name);
}

/// Draws the page.
pub fn show_page(ui: &mut Ui, scheme: &Scheme, state: &mut MiningState) {
    state.follow(ui);
    state.poll_fetch();
    ui.label(sub(scheme, t("s_rf_lead")));
    ui.add_space(8.0);
    let (columns, rows) = refining::matrix(state.data());
    if columns.is_empty() || rows.is_empty() {
        mining_page::no_data(ui, scheme, state, ("factory", "s_rf_keine"));
        return;
    }
    // The table stands in a list frame with the corner brackets; it is measured inside the frame.
    widgets::list_frame_marked(ui, scheme, |ui| table(ui, scheme, &columns, &rows));
    ui.add_space(10.0);
    ui.label(sub(scheme, t("s_rf_quelle")));
    mining_page::stand(ui, scheme, state);
}

/// The table of yields: the materials on the left, standing still, the values beside them, scrolling sideways.
fn table(ui: &mut Ui, scheme: &Scheme, columns: &[Column], rows: &[refining::Row]) {
    let heads: Vec<String> = columns.iter().map(|c| refining::head(&short_name(c))).collect();
    let body = egui::TextStyle::Body;
    let line = ui.text_style_height(&body);
    let material_width = rows
        .iter()
        .map(|r| text_width(ui, &r.material, egui::TextStyle::Body))
        .chain([text_width(ui, &t("s_rf_material"), egui::TextStyle::Small)])
        .fold(0.0, f32::max)
        + GAP;
    let value_width = heads
        .iter()
        .map(|h| text_width(ui, h, body.clone()))
        .chain(rows.iter().flat_map(|r| r.values.iter().map(|v| text_width(ui, &value_text(*v), body.clone()))))
        .fold(VALUE_MIN, f32::max)
        + GAP;
    let (value_width, row) = table_size(ui, (material_width, value_width), line, (columns.len(), rows.len()));
    // A row taller than a line keeps its text in the middle.
    let lift = ((row - line) / 2.0).floor();
    // A row of cells is as high as its cells, not as high as a button.
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    ui.spacing_mut().interact_size.y = 0.0;
    // How far the values are scrolled sideways: the heads above them follow.
    let offset_id = ui.make_persistent_id("raffinerie-versatz");
    let drawn_at = ui.data(|d| d.get_temp::<f32>(offset_id)).unwrap_or(0.0);
    let mut offset = drawn_at;
    // Where the wheel over the heads wants the values to stand.
    let wish_id = ui.make_persistent_id("raffinerie-wunsch");
    // The heads stay while the rows scroll below them.
    crate::scrolling::pinned_head(
        ui,
        scheme,
        "raffinerien",
        scheme.field,
        &mut offset,
        |head, offset| {
            head.horizontal_top(|top| {
                top.vertical(|left| {
                    cell(left, (material_width, line), 0.0, Align::Min, RichText::new(""));
                    cell(left, (material_width, line * 2.0), 0.0, Align::Min, sub(scheme, t("s_rf_material")));
                });
                if let Some(wish) = column_heads(top, scheme, (columns, &heads), (value_width, line), *offset) {
                    top.data_mut(|d| d.insert_temp(wish_id, wish));
                    top.ctx().request_repaint();
                }
            });
        },
        |body, offset, ()| {
            body.horizontal_top(|table| {
                // The materials stand still: who scrolls sideways keeps the row.
                table.vertical(|left| {
                    for (k, item) in rows.iter().enumerate() {
                        stripe_row(left, scheme, k, |cells| {
                            // As large as the values beside it: the names are read from a distance too.
                            name_cell(cells, (material_width, row), lift, &item.material);
                        });
                    }
                });
                // The area of the values gets the height of all rows.
                let height = row * rows.len() as f32 + widgets::SCROLL_WIDTH;
                let room = vec2(table.available_width(), height);
                table.allocate_ui_with_layout(room, Layout::top_down(Align::Min), |values| {
                    let mut area =
                        egui::ScrollArea::horizontal().id_salt("raffinerie-tafel").auto_shrink([false, true]);
                    if let Some(wish) = values.data_mut(|d| d.remove_temp::<f32>(wish_id)) {
                        area = area.horizontal_scroll_offset(wish);
                    }
                    *offset = values_table(values, scheme, area, rows, (value_width, row, lift));
                });
            });
        },
    );
    if (offset - drawn_at).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(offset_id, offset));
        ui.ctx().request_repaint();
    }
}

/// The systems above their columns and the short names, moved sideways by `offset` as the values below them are.
/// Gives the offset the wheel over the heads asks for.
fn column_heads(
    ui: &mut Ui,
    scheme: &Scheme,
    (columns, heads): (&[Column], &[String]),
    (value_width, line): (f32, f32),
    offset: f32,
) -> Option<f32> {
    let (shown, _) = ui.allocate_exact_size(vec2(ui.available_width(), line * 3.0), egui::Sense::hover());
    let whole = vec2(value_width * columns.len() as f32 + 1.0, shown.height());
    let place = egui::Rect::from_min_size(shown.min - vec2(offset, 0.0), whole);
    let mut right = ui.new_child(
        egui::UiBuilder::new().id_salt("raffinerie-kopf").max_rect(place).layout(Layout::top_down(Align::Min)),
    );
    right.set_clip_rect(shown.intersect(ui.clip_rect()));
    // The systems above their columns: only runs of columns, never sorted anew.
    right.horizontal(|row| {
        for (system, count) in refining::groups(columns) {
            let name = RichText::new(system).color(color(scheme.accent));
            cell(row, (value_width * count as f32, line), 0.0, Align::Center, name);
        }
    });
    right.horizontal(|row| {
        // The head of a column names every station of it when the pointer rests on it.
        for (column, head) in columns.iter().zip(heads) {
            cell(row, (value_width, line * 2.0), 0.0, Align::Max, RichText::new(head))
                .on_hover_text(column.names.join("\n"));
        }
    });
    if !ui.rect_contains_pointer(shown) {
        return None;
    }
    // The sideways wheel is taken here: the heads are outside the area that would follow it.
    let moved = ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta.x));
    (moved != 0.0).then(|| (offset - moved).max(0.0))
}

/// The width of a column of values and the height of a row, grown with the window: the columns share the width
/// beside the materials (never narrower than their text, `value_width`), the rows share the height down to the
/// bottom of the window less the heads, the bar and the two lines below the table (one line at least,
/// [`ROW_GROW`] at most).
fn table_size(
    ui: &Ui,
    (material_width, value_width): (f32, f32),
    line: f32,
    (columns, rows): (usize, usize),
) -> (f32, f32) {
    let beside = ui.available_width() - material_width - widgets::SCROLL_WIDTH - crate::layout::SAFETY;
    let width = value_width.max((beside / columns.max(1) as f32).floor());
    let below = 10.0 + 2.0 * ui.text_style_height(&egui::TextStyle::Small) + crate::layout::SAFETY;
    let left = ui.clip_rect().bottom() - ui.cursor().min.y - line * 3.0 - widgets::SCROLL_WIDTH - below;
    let height = (left / rows.max(1) as f32).clamp(line, line * ROW_GROW).floor();
    (width, height.max(line))
}

/// The values of the table in their area that scrolls sideways, one row per material. Gives how far it is
/// scrolled.
fn values_table(
    ui: &mut Ui,
    scheme: &Scheme,
    area: egui::ScrollArea,
    rows: &[refining::Row],
    (value_width, row_height, lift): (f32, f32, f32),
) -> f32 {
    // Scrolls sideways only: no button back to the top and no room for one below the rows.
    let shown = widgets::scroll_area_bare(ui, scheme, area, |right| {
        right.spacing_mut().item_spacing = vec2(0.0, 0.0);
        right.spacing_mut().interact_size.y = 0.0;
        for (k, item) in rows.iter().enumerate() {
            stripe_row(right, scheme, k, |row| {
                for (i, value) in item.values.iter().enumerate() {
                    // A 0 is no advice; the best value of a row stands out in bold.
                    let mut text =
                        RichText::new(value_text(*value)).color(color(mining_page::bonus_color(scheme, *value as f64)));
                    if item.is_best(i) && *value > 0 {
                        text = widgets::bold(row, value_text(*value), egui::TextStyle::Body)
                            .color(color(mining_page::bonus_color(scheme, *value as f64)));
                    }
                    cell(row, (value_width, row_height), lift, Align::Max, text);
                }
            });
        }
    });
    shown.state.clamped_offset().x
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the head of the column `wanted` is painted.
    fn head_x(harness: &egui_kittest::Harness<'_>, wanted: &str) -> f32 {
        fn find(shape: &egui::Shape, wanted: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Vec(shapes) => shapes.iter().find_map(|inner| find(inner, wanted)),
                egui::Shape::Text(text) if text.galley.job.text == wanted => Some(text.pos),
                _ => None,
            }
        }
        harness.output().shapes.iter().find_map(|c| find(&c.shape, wanted)).expect("the system is painted").x
    }

    /// The area of the values scrolls sideways only: it needs no button and keeps no room for one below the rows.
    #[test]
    fn a_table_that_scrolls_sideways_keeps_no_room_below_its_rows() {
        let columns = vec![Column { names: vec!["Station".into()], system: "S".into() }];
        let rows: Vec<refining::Row> =
            (0..80).map(|i| refining::Row { material: format!("M{i}"), values: vec![1], best: None }).collect();
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(500.0, 300.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(
                move |ui, gap: &mut f32| {
                    let scheme = versekit_core::theme::current();
                    widgets::scroll_area(ui, scheme, egui::ScrollArea::vertical(), |ui| {
                        let top = ui.cursor().top();
                        table(ui, scheme, &columns, &rows);
                        let line = ui.text_style_height(&egui::TextStyle::Body);
                        let (_, row) = table_size(ui, (30.0, VALUE_MIN), line, (1, rows.len()));
                        *gap = ui.cursor().top() - top - line * 3.0 - row * rows.len() as f32;
                    });
                },
                0.0,
            );
        harness.run_steps(4);
        let gap = *harness.state();
        assert!(gap < widgets::SCROLL_WIDTH + 8.0, "{gap} points below the rows");
    }

    /// The heads stand outside the area that scrolls sideways: the wheel over them moves the table all the same.
    #[test]
    fn the_sideways_wheel_over_the_heads_scrolls_the_table() {
        let columns: Vec<Column> =
            (0..30).map(|i| Column { names: vec![format!("Station {i}")], system: format!("S{i}") }).collect();
        let rows = vec![refining::Row { material: "Gold".into(), values: vec![1; 30], best: None }];
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(500.0, 500.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui(move |ui| {
                widgets::scroll_area(ui, versekit_core::theme::current(), egui::ScrollArea::vertical(), |ui| {
                    table(ui, versekit_core::theme::current(), &columns, &rows);
                });
            });
        harness.run_steps(4);
        let before = head_x(&harness, "S3");
        harness.hover_at(egui::pos2(before, 12.0));
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(-100.0, 0.0),
            source: egui::MouseWheelSource::Unknown,
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run_steps(30);
        let after = head_x(&harness, "S3");
        assert!(after < before - 50.0, "the heads moved: {before} -> {after}");
    }
}
