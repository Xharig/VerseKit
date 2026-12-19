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

//! The page "Job orders (Basetool)": the member's job orders in three lists, only to be read. Fetched on entering
//! the page and on a click, held in memory only (`basetool::joborders`). The page is there only with its switch,
//! which is off.

use egui::{RichText, Ui};
use versekit_core::basetool::error::ApiError;
use versekit_core::basetool::joborders::{self, JobOrder, View};
use versekit_core::basetool::sync::{Job, SyncHandle};
use versekit_core::formats;
use versekit_core::language::{Arg, current, t, tf};
use versekit_core::theme::Scheme;

use crate::color;
use crate::layout::GAP;
use crate::widgets::{self, ButtonKind};

const VIEWS: [(View, &str); 3] =
    [(View::Mine, "s_au_meine"), (View::Working, "s_au_arbeite"), (View::ToProcess, "s_au_bearbeiten")];

#[derive(Default)]
pub struct JobOrdersState {
    sync: Option<SyncHandle>,
    job: Option<Job<Result<Vec<JobOrder>, ApiError>>>,
    /// `None` until the first answer.
    orders: Option<Vec<JobOrder>>,
    /// The code of the last read that failed.
    error: Option<String>,
    view: usize,
    last_frame: Option<u64>,
}

impl JobOrdersState {
    pub fn new(sync: Option<SyncHandle>) -> JobOrdersState {
        JobOrdersState { sync, ..JobOrdersState::default() }
    }

    fn follow(&mut self, ui: &Ui) {
        let frame = ui.ctx().cumulative_frame_nr();
        let entered = self.last_frame.is_none_or(|last| frame > last + 1);
        self.last_frame = Some(frame);
        let Some(sync) = self.sync.as_ref().filter(|s| s.job_orders_visible()) else {
            (self.job, self.orders, self.error) = (None, None, None);
            return;
        };
        if let Some(job) = self.job.as_mut() {
            if let Some(answer) = job.poll() {
                self.job = None;
                match answer {
                    Ok(orders) => (self.orders, self.error) = (Some(orders), None),
                    // What was read is dropped: it may no longer be the member's.
                    Err(error) => (self.orders, self.error) = (None, Some(error.code)),
                }
            } else if job.lost() {
                self.job = None;
            }
        }
        if entered && self.job.is_none() {
            self.job = Some(sync.job(joborders::read));
        }
        if self.job.is_some() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }
    }
}

fn status_text(status: &str) -> String {
    match status {
        "OPEN" => t("s_au_offen"),
        "IN_PROGRESS" => t("s_au_in_arbeit"),
        "COMPLETED" => t("s_au_fertig"),
        "CANCELLED" => t("s_au_abgebrochen"),
        "REJECTED" => t("s_au_abgelehnt"),
        other => other.to_string(),
    }
}

fn error_text(code: &str) -> String {
    match code {
        "JOB_ORDER_EXCHANGE_DISABLED" => t("s_au_aus"),
        code => tf("s_au_fehler", &[("grund", Arg::from(code))]),
    }
}

fn amount(value: f64) -> String {
    formats::fixed(current(), value, if value.fract() == 0.0 { 0 } else { 2 })
}

pub fn show_page(ui: &mut Ui, scheme: &Scheme, state: &mut JobOrdersState) {
    state.follow(ui);
    widgets::hint(ui, scheme, &t("s_au_hinweis"));
    ui.add_space(GAP);
    let names: Vec<String> = VIEWS.iter().map(|(_, key)| t(key)).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    widgets::tab_bar(ui, scheme, &names, &mut state.view);
    ui.add_space(GAP);
    let busy = state.job.is_some().then(|| t("s_au_laedt"));
    let word = t("s_au_neu_laden");
    let button = widgets::Button::new(&word, ButtonKind::Normal, scheme).blocked(busy.as_deref());
    if ui.add(button).clicked() && busy.is_none() {
        state.job = state.sync.as_ref().map(|s| s.job(joborders::read));
    }
    ui.add_space(GAP);
    if let Some(code) = &state.error {
        ui.label(RichText::new(error_text(code)).color(color(scheme.red_text())));
        return;
    }
    let Some(orders) = &state.orders else {
        if let Some(busy) = busy {
            ui.label(busy);
        }
        return;
    };
    let view = VIEWS[state.view.min(VIEWS.len() - 1)].0;
    let shown: Vec<&JobOrder> = orders.iter().filter(|o| o.in_view(view)).collect();
    if shown.is_empty() {
        widgets::empty_state(ui, scheme, "clipboard-list", &t("s_au_leer"));
        return;
    }
    let room = crate::layout::list_room(ui, ui.text_style_height(&egui::TextStyle::Body) + 10.0);
    let area = egui::ScrollArea::vertical()
        .id_salt("auftraege")
        .max_height(room)
        .min_scrolled_height(room)
        .auto_shrink([false, false]);
    widgets::scroll_area(ui, scheme, area, |ui| {
        ui.set_max_width(ui.available_width() - crate::layout::SAFETY);
        for order in shown {
            ui.push_id(order.number, |ui| order_part(ui, scheme, order));
            ui.add_space(GAP);
        }
    });
}

fn order_part(ui: &mut Ui, scheme: &Scheme, order: &JobOrder) {
    let mut head =
        tf("s_au_kopf", &[("nummer", Arg::from(order.number)), ("status", Arg::from(status_text(&order.status)))]);
    if let Some(place) = order.priority {
        head.push_str(" · ");
        head.push_str(&tf("s_au_prio", &[("n", Arg::from(place))]));
    }
    ui.label(RichText::new(head).strong());
    let units = tf(
        "s_au_einheiten",
        &[("fuer", Arg::from(order.requesting.as_str())), ("von", Arg::from(order.responsible.as_str()))],
    );
    ui.label(RichText::new(units).small().color(color(scheme.sub)));
    for line in &order.lines {
        let progress = format!(
            "{} / {} {}",
            amount(line.done),
            amount(line.wanted),
            line.unit.replace("PIECE", &t("s_au_stueck"))
        );
        let shown = match line.name.as_str() {
            "" => progress,
            name => format!("{name}: {progress}"),
        };
        crate::links::name_link_text(
            ui,
            &[crate::links::Kind::Ore, crate::links::Kind::Item],
            &line.name,
            RichText::new(shown),
            None,
        );
    }
    if let Some(settlement) = &order.settlement {
        let money = |key: &str, value: i64| tf(key, &[("n", Arg::from(formats::count(current(), value)))]);
        let mut parts = Vec::new();
        if settlement.remaining > 0 {
            parts.push(money("s_au_rest", settlement.remaining));
        }
        if settlement.overpaid > 0 {
            parts.push(money("s_au_ueberzahlt", settlement.overpaid));
        }
        if settlement.open {
            parts.push(t("s_au_abrechnung"));
        }
        if !parts.is_empty() {
            ui.label(RichText::new(parts.join(" · ")).small().color(color(scheme.sub)));
        }
    }
    let mut facts = Vec::new();
    if !order.contact.is_empty() {
        facts.push(tf("s_au_kontakt", &[("name", Arg::from(order.contact.as_str()))]));
    }
    if !order.assignees.is_empty() {
        let names: Vec<String> = order
            .assignees
            .iter()
            .map(|a| if a.own { format!("{} ({})", a.name, t("s_au_du")) } else { a.name.clone() })
            .collect();
        facts.push(tf("s_au_bearbeiter", &[("namen", Arg::from(names.join(", ")))]));
    }
    if let Some(when) = order.updated {
        facts.push(tf("s_au_geaendert", &[("zeit", Arg::from(formats::date_time(current(), when)))]));
    }
    if !facts.is_empty() {
        // The words of other members: shown as text only.
        ui.label(RichText::new(facts.join(" · ")).small().color(color(scheme.sub)));
    }
    if !order.comment.is_empty() {
        // The author's words: shown as text only.
        ui.label(RichText::new(&order.comment).small());
    }
    if !order.link.is_empty() {
        let word = t("s_au_oeffnen");
        if ui.add(widgets::Button::new(&word, ButtonKind::Normal, scheme)).clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&order.link));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use versekit_core::basetool::exchange_double::ExchangeDouble;
    use versekit_core::basetool::scopes::SETTING_JOBORDERS;
    use versekit_core::jsonio::{self, Value};

    fn painted(ctx: &egui::Context, state: &mut JobOrdersState) -> String {
        fn collect(shape: &egui::Shape, into: &mut String) {
            match shape {
                egui::Shape::Text(text) => {
                    into.push_str(text.galley.text());
                    into.push('\n');
                }
                egui::Shape::Vec(all) => all.iter().for_each(|s| collect(s, into)),
                _ => {}
            }
        }
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 900.0))),
            ..Default::default()
        };
        let scheme = versekit_core::theme::current();
        let mut output = ctx.run_ui(input, |ui| show_page(ui, scheme, state));
        output.textures_delta.clear();
        let mut text = String::new();
        output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut text));
        text
    }

    /// With the switch off nothing is asked for and nothing shown; with it the member's orders are listed, and
    /// nothing of them is written into the data folder.
    #[test]
    fn the_job_orders_show_only_with_the_switch_and_stay_in_memory() {
        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let dir = std::env::temp_dir()
            .join(format!("versekit-auftraege-{}", versekit_core::testdir::run_tag()))
            .to_string_lossy()
            .replace('\\', "/");
        let _ = std::fs::remove_dir_all(&dir);
        let double = std::sync::Arc::new(ExchangeDouble::new());
        double.set_rights(&["exchange.joborders.read"]);
        let order = r#"{"id": "o1", "number": 412, "kind": "MATERIAL", "status": "OPEN",
            "requestingUnit": {"name": "Alpha"}, "responsibleUnit": {"name": "Beta"}, "relations": ["requesting"],
            "materials": [{"material": {"name": "Agricium"}, "unit": "SCU", "requested": 32, "handedOver": 12.5}],
            "priority": 3, "contact": "Kontakt#9", "updatedAt": "2026-11-20T08:15:30Z",
            "assignees": [{"name": "Miner Mira", "own": true, "note": null}, {"name": "Hauler Hank", "own": false}],
            "comment": "Geheimwort"}"#;
        double.add_job_order("o1", jsonio::loads(order).expect("order"));
        let money = r#"{"id": "o2", "number": 414, "kind": "AUEC", "status": "COMPLETED", "priority": null,
            "requestingUnit": {"name": "Alpha"}, "responsibleUnit": {"name": "Beta"}, "relations": ["requesting"],
            "target": 250000, "netHandedOver": 260000, "remaining": 0, "overpaid": 10000, "settlementOpen": true}"#;
        double.add_job_order("o2", jsonio::loads(money).expect("order"));
        let wire = crate::basetool_page::Wire::over_double(&double, &dir);
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut state = JobOrdersState::new(Some(wire.sync.clone()));
        assert!(!painted(&ctx, &mut state).contains("412"), "off by default");
        assert!(state.job.is_none(), "nothing asked");

        assert!(wire.sync.set_setting(SETTING_JOBORDERS, Value::Bool(true)));
        // The right comes with a token; the pass of this lone right has nothing to sync.
        let _ = wire.sync.pass_now();
        assert!(wire.sync.job_orders_visible(), "{:?}", wire.sync.granted());
        let mut page = String::new();
        for _ in 0..200 {
            // A fresh state each time would never get its answer; the same one is drawn until it has it.
            page = painted(&ctx, &mut state);
            if page.contains("412") {
                break;
            }
            if state.job.is_none() {
                state.last_frame = None;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(page.contains("412") && page.contains("Agricium: 12,50 / 32 SCU"), "{page} {:?}", state.error);
        for wanted in [
            "#412 · offen · Priorität 3",
            "Ansprechpartner: Kontakt#9 · Bearbeiter: Miner Mira (du), Hauler Hank · Zuletzt geändert: ",
        ] {
            assert!(page.contains(wanted), "{wanted}: {page}");
        }
        state.view = 0;
        let closed = painted(&ctx, &mut state);
        assert!(closed.contains("Überzahlt: 10.000 aUEC · Abrechnung im Basetool offen"), "{closed}");
        assert!(!closed.contains("Noch offen: 0"), "an amount of nothing is not said: {closed}");
        assert!(!closed.contains("#414 · abgeschlossen · Priorität"), "a closed order has no place: {closed}");
        let mut folders = vec![std::path::PathBuf::from(&dir)];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).expect("folder").flatten() {
                if entry.path().is_dir() {
                    folders.push(entry.path());
                } else {
                    let content =
                        String::from_utf8_lossy(&std::fs::read(entry.path()).unwrap_or_default()).into_owned();
                    for secret in ["Geheimwort", "Kontakt#9", "Miner Mira"] {
                        assert!(!content.contains(secret), "{secret}: {}", entry.path().display());
                    }
                }
            }
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
