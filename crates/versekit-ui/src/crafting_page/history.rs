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

//! The tab "History" of the crafting page: what "Deduct from stock" took, newest first, each to be taken back once.

use std::time::SystemTime;

use egui::{RichText, Ui};
use versekit_core::jsonio::Value;
use versekit_core::language::{self, Arg, Lang, t, tf};
use versekit_core::stock_data::truthy;
use versekit_core::stock_deductions::{self, Deduction, Taken};
use versekit_core::theme::Scheme;
use versekit_core::{formats, stock_use};

use super::{CraftingState, g, rounded3};
use crate::color;
use crate::widgets::{self, ButtonKind};

/// The widest the card gets, in lines of body text.
const CARD_EM: f32 = 30.0;
/// The least height the entries have to scroll in.
const ROW_ROOM: f32 = 120.0;

/// What the page keeps of the history between frames.
#[derive(Default)]
pub(super) struct History {
    /// As read from the file; `None` reads it again.
    pub(super) entries: Option<Vec<Deduction>>,
    /// When the file was written, as last read.
    seen: Option<SystemTime>,
    /// The last taking back failed.
    failed: bool,
}

/// When it was, as the language writes a day and a time.
fn when(at: i64) -> String {
    let format = match language::current() {
        Lang::De => "%d.%m. %H:%M",
        Lang::En => "%Y-%m-%d %H:%M",
    };
    formats::local_time(at).map_or(String::new(), |time| formats::strftime_shown(format, &time))
}

/// One good of an entry: "Iron: 0.5 SCU · Q 700 · Levski".
fn good(state: &CraftingState, taken: &Taken) -> String {
    let text = |key: &str| taken.entry.get(key).and_then(Value::as_str).unwrap_or_default();
    let material = text("material");
    let unit = if state.data.is_piece(material) { t("s_mz_stueck") } else { "SCU".to_string() };
    let mut line = format!("{material}: {} {unit}", g(rounded3(taken.amount)));
    if stock_use::quality_of(&taken.entry) > 0.0 {
        line = format!("{line} · Q {}", g(stock_use::quality_of(&taken.entry)));
    }
    let place = text("ort");
    if !place.is_empty() {
        line = format!("{line} · {place}");
    }
    if truthy(taken.entry.get("gestohlen")) {
        line = format!("{line} · {}", t("s_lg_verlauf_gestohlen"));
    }
    line
}

/// Draws the card of the tab: the entries newest first, each with its goods and its button.
pub(super) fn show(ui: &mut Ui, scheme: &Scheme, state: &mut CraftingState) {
    let entries = match &state.paths {
        Some(paths) => {
            // Written elsewhere (a backup restored, the data removed): read again.
            let seen = CraftingState::file_time(&paths.app_file(stock_deductions::FILE));
            if seen != state.history.seen {
                state.history.seen = seen;
                state.history.entries = None;
            }
            state.history.entries.get_or_insert_with(|| stock_deductions::load(paths)).clone()
        }
        None => Vec::new(),
    };
    if entries.is_empty() {
        widgets::empty_state(ui, scheme, "undo-2", &t("s_lg_verlauf_leer"));
        return;
    }
    // Above the scrolling entries: in sight wherever the click was.
    if state.history.failed {
        let said = RichText::new(t("s_lg_verlauf_fehler")).color(color(scheme.red_text()));
        ui.add(egui::Label::new(said).wrap());
    }
    let mut undo = None;
    let height = (ui.clip_rect().bottom() - ui.cursor().min.y - 8.0).max(ROW_ROOM);
    let area = egui::ScrollArea::vertical().id_salt("abzug-verlauf").max_height(height).auto_shrink([false, false]);
    widgets::scroll_area(ui, scheme, area, |ui| {
        // No wider than a line reads well: the card is not stretched over a wide window.
        ui.set_max_width(ui.available_width().min(CARD_EM * ui.text_style_height(&egui::TextStyle::Body)));
        widgets::card(ui, scheme, |ui| {
            widgets::card_title(ui, scheme, &tf("s_lg_verlauf", &[("0", Arg::from(entries.len() as i64))]));
            for (k, entry) in entries.iter().rev().enumerate() {
                if k > 0 {
                    ui.separator();
                }
                if row(ui, scheme, state, entry) {
                    undo = Some(entry.id);
                }
            }
        });
    });
    if let Some(id) = undo {
        take_back(state, id);
    }
}

/// One entry; gives whether it is to be taken back.
fn row(ui: &mut Ui, scheme: &Scheme, state: &CraftingState, entry: &Deduction) -> bool {
    let name = format!("{}× {}", entry.count, entry.blueprint);
    let head = format!("{} · {name}", when(entry.at));
    crate::links::name_link_text(
        ui,
        &[crate::links::Kind::Blueprint],
        &entry.blueprint,
        RichText::new(head),
        Some(color(scheme.fg)),
    );
    for taken in &entry.taken {
        let material = taken.entry.get("material").and_then(Value::as_str).unwrap_or_default();
        let shown = RichText::new(good(state, taken)).small();
        crate::links::name_link_text(ui, &[crate::links::Kind::Ore], material, shown, Some(color(scheme.sub)));
    }
    if entry.undone {
        ui.label(RichText::new(t("s_lg_verlauf_erledigt")).small().color(color(scheme.accent)));
        return false;
    }
    let word = t("s_lg_verlauf_zurueck");
    let spoken =
        tf("s_lg_verlauf_zurueck_n", &[("0", Arg::from(name.as_str())), ("1", Arg::from(when(entry.at).as_str()))]);
    let button = widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("undo-2").spoken(&spoken);
    ui.add(button).on_hover_text(t("s_lg_verlauf_zurueck_h")).clicked()
}

fn take_back(state: &mut CraftingState, id: i64) {
    let Some(paths) = &state.paths else { return };
    state.history.failed = stock_deductions::undo(paths, &state.data, id) == Err(stock_deductions::UndoError::Failed);
    state.history.entries = None;
    state.reload_stock();
    state.reload_notes();
    // "Taken out of the stock" no longer holds.
    if let Some(detail) = state.detail.as_mut() {
        detail.feedback = None;
    }
}
