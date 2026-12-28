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

//! The tab "Signatures" of the mining page: the signature of every raw material for one to four chunks, by group,
//! sortable by each column, and one search for a value seen in the game or for a name.

use egui::{Align, Layout, Rect, RichText, Shape, Stroke, StrokeKind, Ui, vec2};
use versekit_core::language::{Arg, t, tf};
use versekit_core::mining_data::{SignatureGroup, SignatureHit, SignatureRow, ValueClass};
use versekit_core::signature_window::display_name;
use versekit_core::stock_data::lower;
use versekit_core::theme::{Scheme, VALUE_CLASS_COLORS};

use super::{MiningState, no_data, stand, sub};
use crate::color;
use crate::widgets;

/// The room left of a name for the stripe of its class.
const STRIPE: f32 = 4.0;
/// The room right of the last column, for the outline of a row.
const EDGE: f32 = 4.0;
/// The width of the outline of a row and of a cell that fit the value typed.
pub(super) const ROW_OUTLINE: f32 = 2.0;
pub(super) const CELL_OUTLINE: f32 = 1.5;

/// The columns of chunks.
const CHUNKS: u32 = 4;

/// What the tab keeps: the search and the order.
#[derive(Default)]
pub struct TableState {
    pub search: String,
    /// The column sorted by: 0 the name, else that many chunks.
    column: u32,
    descending: bool,
}

fn group_key(group: SignatureGroup) -> &'static str {
    match group {
        SignatureGroup::Ore => "s_bg_tab_erze",
        SignatureGroup::Asteroid => "s_bg_tab_asteroiden",
        SignatureGroup::Vehicle => "s_bg_tab_fahrzeug",
        SignatureGroup::Hand => "s_bg_art_fps",
        SignatureGroup::Salvage => "s_bg_tab_bergung",
    }
}

pub(super) fn show(ui: &mut Ui, scheme: &Scheme, state: &mut MiningState) {
    if state.mining.elements().is_empty() {
        widgets::card(ui, scheme, |ui| {
            widgets::card_title(ui, scheme, &t("s_bg_daten_kopf"));
            no_data(ui, scheme, state, ("compass", "s_bg_keine_daten"));
        });
        return;
    }
    ui.add(egui::Label::new(sub(scheme, t("s_bg_tab_lead"))).wrap());
    ui.add_space(8.0);
    // The search, what it says, the colors and the column heads stay while the rows scroll below them.
    crate::scrolling::pinned_head(
        ui,
        scheme,
        "signaturen",
        scheme.bg,
        state,
        |head, state| table_head(head, scheme, state),
        |body, state, above| table(body, scheme, state, above),
    );
    ui.add_space(8.0);
    stand(ui, scheme, state);
}

/// What the head of the table hands to its rows.
struct Above {
    /// The rows that pass, with their shown names.
    rows: Vec<(String, SignatureRow)>,
    /// What the value typed can be.
    found: Vec<SignatureHit>,
    /// The width of a number column.
    number: f32,
    /// The column head clicked.
    clicked: Option<u32>,
}

/// The search, the lines on a value seen, the colors and the column heads.
fn table_head(ui: &mut Ui, scheme: &Scheme, state: &mut MiningState) -> Above {
    let width = ui.available_width() - crate::layout::SAFETY;
    widgets::search_field(ui, &mut state.table.search, &t("s_bg_tab_suche"), scheme, width);
    let typed = state.table.search.trim().to_string();
    // A name narrows the table; a value seen in the game keeps it and marks what fits.
    let named = typed.chars().any(char::is_alphabetic);
    let found = if typed.is_empty() || named { Vec::new() } else { state.mining.seen_signature(&typed) };
    if !typed.is_empty() && !named {
        fits(ui, scheme, &found);
    }
    legend(ui, scheme);
    let text = if named { lower(&typed) } else { String::new() };
    let rows: Vec<(String, SignatureRow)> = state
        .mining
        .signature_rows()
        .into_iter()
        .filter(|row| versekit_core::signature_window::name_matches(&row.name, &text))
        .map(|row| (display_name(&row.name), row))
        .collect();
    if rows.is_empty() {
        return Above { rows, found, number: 0.0, clicked: None };
    }
    ui.add(egui::Label::new(sub(scheme, t("s_bg_tab_hilfe"))).wrap());
    // Wide enough for the largest value there is in bold (the row that fits), the frame round its cell and the arrow
    // beside a head.
    let number = widgets::one_line_width(ui, RichText::new("000000").strong(), egui::TextStyle::Body).max(52.0) + 8.0;
    let clicked = column_heads(ui, scheme, &state.table, number);
    Above { rows, found, number, clicked }
}

/// The heads of the columns, inset as the rows are by the frame of their list. Gives the column clicked.
fn column_heads(ui: &mut Ui, scheme: &Scheme, table: &TableState, number: f32) -> Option<u32> {
    let (column, descending) = (table.column, table.descending);
    let sorted = |own: u32| (own == column).then_some(!descending);
    let mut name_clicked = false;
    let mut chunk_clicked = None;
    let inset = (widgets::LIST_FRAME_EXTRA / 2.0) as i8;
    egui::Frame::new().inner_margin(egui::Margin::symmetric(inset, 0)).show(ui, |inner| {
        inner.set_width(inner.available_width());
        line(
            inner,
            number,
            |cell| name_clicked = widgets::sort_head(cell, scheme, &t("s_bg_tab_name"), sorted(0), false),
            |cell, chunks| {
                // The cell lays out from the right, as the numbers below the head.
                if widgets::sort_head(cell, scheme, &format!("{chunks}×"), sorted(chunks), false) {
                    chunk_clicked = Some(chunks);
                }
            },
        );
    });
    chunk_clicked.or(name_clicked.then_some(0))
}

/// What a value seen in the game can be, one line for each answer.
fn fits(ui: &mut Ui, scheme: &Scheme, hits: &[SignatureHit]) {
    if hits.is_empty() {
        ui.label(RichText::new(t("s_bg_sig_nichts")).color(color(scheme.yellow)));
        return;
    }
    for hit in hits {
        let name = display_name(&hit.name);
        let mut said = if hit.chunks == 1 {
            tf("s_bg_tab_passt_1", &[("0", Arg::from(name.as_str()))])
        } else {
            tf("s_bg_tab_passt", &[("0", Arg::from(name.as_str())), ("1", Arg::from(hit.chunks))])
        };
        if let Some(off) = super::off_text(hit.deviation) {
            said += &format!(" ({off})");
        }
        let text = widgets::bold(ui, said, egui::TextStyle::Body).color(color(scheme.accent));
        ui.add(egui::Label::new(text).wrap());
    }
}

fn class_key(class: ValueClass) -> &'static str {
    match class {
        ValueClass::Legendary => "s_bg_tab_klasse_legendaer",
        ValueClass::Epic => "s_bg_tab_klasse_episch",
        ValueClass::Rare => "s_bg_tab_klasse_selten",
        ValueClass::Uncommon => "s_bg_tab_klasse_ungewoehnlich",
        ValueClass::Common => "s_bg_tab_klasse_gewoehnlich",
        ValueClass::Asteroid => "s_bg_tab_klasse_asteroid",
    }
}

fn class_color(class: ValueClass) -> egui::Color32 {
    let at = ValueClass::ALL.iter().position(|c| *c == class).unwrap_or(0);
    color(VALUE_CLASS_COLORS[at])
}

/// Which color is which class.
fn legend(ui: &mut Ui, scheme: &Scheme) {
    ui.add_space(6.0);
    ui.horizontal_wrapped(|row| {
        for class in ValueClass::ALL {
            // The square and its word stay together when the line breaks.
            row.horizontal(|pair| {
                let (rect, _) = pair.allocate_exact_size(vec2(10.0, 10.0), egui::Sense::hover());
                pair.painter().rect_filled(rect, 0.0, class_color(class));
                pair.label(sub(scheme, t(class_key(class))));
            });
            row.add_space(6.0);
        }
    });
    ui.add_space(4.0);
}

/// One line of the table: the name takes what the number columns leave and wraps.
fn line(ui: &mut Ui, number: f32, name: impl FnOnce(&mut Ui), mut value: impl FnMut(&mut Ui, u32)) {
    let spacing = ui.spacing().item_spacing.x;
    let rest = (ui.available_width()
        - (number + spacing) * CHUNKS as f32
        - STRIPE
        - spacing * 2.0
        - EDGE
        - crate::layout::SAFETY)
        .max(60.0);
    let height = ui.spacing().interact_size.y;
    ui.horizontal(|row| {
        row.add_space(STRIPE);
        row.allocate_ui_with_layout(
            vec2(rest, height),
            Layout::left_to_right(Align::Center).with_main_wrap(true),
            |cell| {
                cell.set_min_width(rest);
                cell.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                name(cell);
            },
        );
        for chunks in 1..=CHUNKS {
            row.allocate_ui_with_layout(vec2(number, height), Layout::right_to_left(Align::Center), |cell| {
                cell.set_min_width(number);
                value(cell, chunks);
            });
        }
        // The outline of a row that fits must not cover the last digit.
        row.add_space(EDGE);
    });
}

/// One raw material: the stripe and the tint of its class; where it fits the value typed it is bold and outlined, and
/// the cells of the numbers of chunks that fit are filled.
fn table_row(ui: &mut Ui, scheme: &Scheme, stripe: bool, number: f32, shown: &str, row: &SignatureRow, marked: &[u32]) {
    let ground = ui.painter().add(Shape::Noop);
    let edge = ui.painter().add(Shape::Noop);
    let hit = !marked.is_empty();
    let strong = |ui: &Ui, text: String| {
        if hit { widgets::bold(ui, text, egui::TextStyle::Body) } else { RichText::new(text) }
    };
    let rect: Rect = ui
        .scope(|ui| {
            line(
                ui,
                number,
                |cell| {
                    let name = strong(cell, shown.to_string());
                    crate::links::name_link_text(cell, &[crate::links::Kind::Ore], shown, name, None);
                    if let Some(class) = row.class {
                        cell.label(sub(scheme, t(class_key(class))));
                    }
                },
                |cell, chunks| {
                    let behind = cell.painter().add(Shape::Noop);
                    let response = match row.value(chunks) {
                        Some(value) => cell.label(strong(cell, super::whole(value))),
                        None => cell.label(sub(scheme, "–")),
                    };
                    if marked.contains(&chunks) {
                        let around = response.rect.expand2(vec2(4.0, 1.0));
                        let outline = Stroke::new(CELL_OUTLINE, color(scheme.accent));
                        let fill = color(scheme.accent_dark);
                        cell.painter()
                            .set(behind, egui::epaint::RectShape::new(around, 0.0, fill, outline, StrokeKind::Outside));
                    }
                },
            );
        })
        .response
        .rect;
    let rect = rect.expand2(vec2(0.0, 1.0));
    match row.class {
        Some(class) => {
            let tint = class_color(class);
            ui.painter().set(ground, Shape::rect_filled(rect, 0.0, tint.gamma_multiply(0.14)));
            let side = Rect::from_min_size(rect.min, vec2(STRIPE, rect.height()));
            ui.painter().set(edge, Shape::rect_filled(side, 0.0, tint));
        }
        None if stripe => ui.painter().set(ground, Shape::rect_filled(rect, 0.0, color(scheme.bar))),
        None => {}
    }
    if hit {
        let outline = Stroke::new(ROW_OUTLINE, color(scheme.accent));
        ui.painter().rect_stroke(rect, 0.0, outline, StrokeKind::Inside);
    }
}

/// The rows that pass, group by group, in the order chosen at the heads.
fn table(ui: &mut Ui, scheme: &Scheme, state: &mut MiningState, above: Above) {
    let Above { rows, found, number, clicked } = above;
    if rows.is_empty() {
        widgets::empty_state(ui, scheme, "scan-search", &t("s_he_nichts"));
        return;
    }
    let (column, descending) = (state.table.column, state.table.descending);
    widgets::list_frame_marked(ui, scheme, |inner| {
        inner.set_width(inner.available_width());
        for group in SignatureGroup::ALL {
            let mut own: Vec<&(String, SignatureRow)> = rows.iter().filter(|(_, row)| row.group == group).collect();
            if own.is_empty() {
                continue;
            }
            own.sort_by(|(a_name, a), (b_name, b)| {
                let order = match column {
                    0 => lower(a_name).cmp(&lower(b_name)),
                    chunks => match (a.value(chunks), b.value(chunks)) {
                        (Some(x), Some(y)) => x.total_cmp(&y),
                        // A row without so many chunks stands last in both directions.
                        (Some(_), None) => return std::cmp::Ordering::Less,
                        (None, Some(_)) => return std::cmp::Ordering::Greater,
                        (None, None) => std::cmp::Ordering::Equal,
                    },
                };
                let order = if descending { order.reverse() } else { order };
                order.then_with(|| lower(a_name).cmp(&lower(b_name)))
            });
            inner.add_space(6.0);
            inner.label(widgets::bold(inner, t(group_key(group)), egui::TextStyle::Body).color(color(scheme.accent)));
            for (n, (shown, row)) in own.into_iter().enumerate() {
                let marked: Vec<u32> = found.iter().filter(|hit| hit.name == row.name).map(|hit| hit.chunks).collect();
                table_row(inner, scheme, n % 2 == 1, number, shown, row, &marked);
            }
        }
    });
    if let Some(new) = clicked {
        state.table.descending = new == state.table.column && !state.table.descending;
        state.table.column = new;
    }
}
