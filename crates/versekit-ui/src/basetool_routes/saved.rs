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

//! The routes the member saved, and opening a shared one by its code.

use egui::{RichText, Ui};
use versekit_core::basetool::trade_routes::desk::{Part, Wait};
use versekit_core::basetool::trade_routes::model::SavedRoute;
use versekit_core::basetool::trade_routes::wish::CODE_MAX;
use versekit_core::basetool::trade_routes::write::Write;
use versekit_core::language::{Arg, t, tf};
use versekit_core::theme::Scheme;

use super::{Ask, BasetoolRoutes, Naming, age, duration_text, money};
use crate::layout::{self, GAP};
use crate::routes_page::captioned;
use crate::trade;
use crate::widgets::{self, Button, ButtonKind};

enum Act {
    Open,
    Rename,
    Delete,
}

pub(super) fn show(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    shared(ui, scheme, state);
    ui.add_space(GAP);
    super::reload(ui, scheme, state, Part::Saved);
    ui.add_space(4.0);
    super::refusal(ui, scheme, &state.desk, Part::Saved);
    unclear(ui, scheme, state);
    let Some(saved) = state.desk.saved() else {
        if state.desk.busy() {
            widgets::loading(ui, scheme, &t("s_hr_u_laedt"));
        }
        return;
    };
    if saved.is_empty() {
        widgets::empty_state(ui, scheme, "route", &t("s_hr_u_nichts_gespeichert"));
        return;
    }
    let mut act = None;
    for route in saved {
        ui.push_id(&route.id, |ui| {
            widgets::list_frame(ui, scheme, |ui| {
                ui.set_min_width(ui.available_width() - layout::SAFETY);
                if let Some(what) = entry(ui, scheme, state, route) {
                    act = Some((what, route.clone()));
                }
            });
        });
        ui.add_space(4.0);
    }
    match act {
        None => {}
        Some((Act::Open, route)) => {
            state.desk.open_saved(&route.id);
            state.go_to(Part::Search);
        }
        Some((Act::Rename, route)) => {
            state.naming = Some(Naming { route: None, target: Some(route.id), name: route.name, note: route.note });
        }
        Some((Act::Delete, route)) => {
            state.ask = Some(Ask {
                title: "s_hr_u_loeschen",
                text: tf("s_hr_u_loeschen_frage", &[("name", Arg::from(route.name.as_str()))]),
                write: Write::DeleteSaved { id: route.id, version: route.content_version },
            });
        }
    }
}

/// The field for a share code. The code goes out in the body of the request only.
fn shared(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    ui.label(RichText::new(t("s_hr_u_code")).strong());
    let empty = state.code.trim().is_empty();
    let waits = super::start_waits(&state.desk, Wait::Code);
    let reason = waits.or_else(|| empty.then(|| t("s_hr_u_code_leer")));
    let mut sent = false;
    super::button_row(ui, scheme, |row| {
        let width = row.available_width().min(260.0);
        let field = widgets::text_field(&mut state.code, &t("s_hr_u_code_platz"), scheme).char_limit(CODE_MAX);
        // Who sees the code can open the route.
        let field = field.password(versekit_core::streamer::active());
        let field = row.add(field.desired_width(width));
        let entered = field.lost_focus() && row.input(|i| i.key_pressed(egui::Key::Enter));
        let word = t("s_hr_u_oeffnen");
        let button = Button::new(&word, ButtonKind::Normal, scheme).icon("folder-open").blocked(reason.as_deref());
        sent = row.add(button).clicked() || (entered && reason.is_none());
    });
    if sent {
        state.desk.open_shared(&std::mem::take(&mut state.code));
        state.go_to(Part::Search);
    }
}

/// A saving without a clear answer: looked for first, then sent again. Once the list answers it, the member reads
/// what became of it.
pub(super) fn unclear(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    if state.desk.writing() {
        return;
    }
    let arrived = state.desk.saved_after_all().map(|name| tf("s_hr_u_doch_da", &[("name", Arg::from(name))]));
    let missing = state.desk.saving_missing().then(|| t("s_hr_u_nicht_da"));
    if let Some(text) = arrived.or(missing) {
        trade::colored(ui, scheme.yellow, &text);
        let word = t("s_stest_gesehen");
        if ui.add(Button::new(&word, ButtonKind::Normal, scheme).icon("check")).clicked() {
            state.desk.forget_saving();
        }
        return;
    }
    let Some(called) = state.desk.saving_unclear().map(str::to_string) else { return };
    trade::colored(ui, scheme.yellow, &tf("s_hr_u_unklar", &[("name", Arg::from(called))]));
    let word = t("s_hr_u_noch_einmal");
    let busy = super::busy(&state.desk);
    if ui.add(Button::new(&word, ButtonKind::Normal, scheme).icon("rotate-cw").blocked(busy.as_deref())).clicked() {
        state.desk.save_again();
    }
}

fn entry(ui: &mut Ui, scheme: &Scheme, state: &BasetoolRoutes, route: &SavedRoute) -> Option<Act> {
    // The words of the member: text, no name of the game.
    let words = RichText::new(&route.name).strong();
    ui.add(egui::Label::new(words).wrap());
    if !route.note.is_empty() {
        trade::quiet(ui, scheme, &route.note);
    }
    super::way(ui, route.stops.iter().map(|s| s.terminal.name.as_str()));
    super::ships(ui, scheme, &state.desk, &route.ships);
    if route.withheld {
        trade::quiet(ui, scheme, &t("s_hr_u_zurueckgehalten"));
    } else {
        ui.horizontal_wrapped(|line| {
            line.spacing_mut().item_spacing.x = 18.0;
            captioned(line, scheme, &t("s_hr_u_gewinn"), &money(route.profit), scheme.fg);
            captioned(line, scheme, &t("s_hr_u_je_stunde"), &money(route.profit_per_hour), scheme.fg);
            let time = route.duration.as_ref().map_or_else(|| t("s_hr_unbekannt"), duration_text);
            captioned(line, scheme, &t("s_hr_u_dauer"), &time, scheme.fg);
        });
    }
    trade::quiet(ui, scheme, &tf("s_hr_u_gerechnet_mit", &[("alter", Arg::from(age(route.data_at)))]));
    let access = state.desk.access();
    let busy = super::busy(&state.desk);
    let start = super::start_waits(&state.desk, Wait::Open);
    let mut act = None;
    ui.horizontal_wrapped(|row| {
        let words = [t("s_hr_u_oeffnen"), t("s_hr_u_umbenennen"), t("s_hr_u_loeschen")];
        let open = Button::new(&words[0], ButtonKind::Strong, scheme).icon("folder-open").blocked(start.as_deref());
        if row.add(open).clicked() {
            act = Some(Act::Open);
        }
        if access.save {
            let rename = Button::new(&words[1], ButtonKind::Normal, scheme).icon("pencil").blocked(busy.as_deref());
            if row.add(rename).clicked() {
                act = Some(Act::Rename);
            }
            let delete = Button::new(&words[2], ButtonKind::Danger, scheme).icon("trash-2").blocked(busy.as_deref());
            if row.add(delete).clicked() {
                act = Some(Act::Delete);
            }
        }
    });
    act
}
