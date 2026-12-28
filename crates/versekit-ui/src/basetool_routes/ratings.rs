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

//! What the members report about the stops: danger, bugs, whether a good was there. A report goes out only for what
//! the member chose here; VerseKit never derives one from anything it sees.

use egui::{RichText, Ui};
use versekit_core::basetool::trade_routes::desk::Part;
use versekit_core::basetool::trade_routes::model::{Catalog, Rating, Report, Scale, Side};
use versekit_core::basetool::trade_routes::write::Write;
use versekit_core::formats;
use versekit_core::language::{Arg, current, relative_age_in, t, tf};
use versekit_core::theme::Scheme;

use super::{Ask, BasetoolRoutes, GOOD, STATION, age, named_link, results};
use crate::layout::{self, GAP};
use crate::trade;
use crate::widgets::{self, Button, ButtonKind};

/// The report being filled in.
#[derive(Default)]
pub(super) struct Draft {
    scale: usize,
    place_text: String,
    place: Option<String>,
    good_text: String,
    good: Option<String>,
    side: usize,
    value: Option<i64>,
}

impl Draft {
    /// The report, once everything of it is chosen.
    fn write(&self) -> Option<Write> {
        let scale = *Scale::ALL.get(self.scale)?;
        let side = if self.side == 0 { Side::Purchase } else { Side::Sale };
        let goods = match scale {
            Scale::Availability => Some((self.good.clone()?, side)),
            _ => None,
        };
        Some(Write::Report { scale, terminal: self.place.clone()?, goods, value: self.value? })
    }
}

fn scale_key(scale: Scale) -> &'static str {
    match scale {
        Scale::Danger => "s_hr_u_gefahr",
        Scale::Bugs => "s_hr_u_bugs",
        Scale::Availability => "s_hr_u_verlass",
    }
}

/// A value of a scale in words.
fn value_text(scale: Scale, value: i64) -> String {
    let key = match (scale, value) {
        (Scale::Availability, 100) => "s_hr_u_v_voll",
        (Scale::Availability, 50) => "s_hr_u_v_weniger",
        (Scale::Availability, 0) => "s_hr_u_v_nichts",
        (Scale::Danger, 1) => "s_hr_u_v_sicher",
        (Scale::Danger, 5) => "s_hr_u_v_gefaehrlich",
        (Scale::Bugs, 1) => "s_hr_u_v_geht",
        (Scale::Bugs, 5) => "s_hr_u_v_kaputt",
        _ => return value.to_string(),
    };
    if scale == Scale::Availability { t(key) } else { format!("{value} · {}", t(key)) }
}

pub(super) fn show(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    super::reload(ui, scheme, state, Part::Ratings);
    ui.add_space(4.0);
    super::refusal(ui, scheme, &state.desk, Part::Ratings);
    if state.desk.access().report {
        report(ui, scheme, state);
        ui.add_space(GAP);
    }
    mine(ui, scheme, state);
    ui.add_space(GAP);
    everyone(ui, scheme, state);
}

fn report(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    let Some(catalog) = state.desk.catalog().cloned() else { return };
    let busy = super::busy(&state.desk);
    let draft = &mut state.report;
    let mut send = false;
    ui.label(RichText::new(t("s_hr_u_melden")).strong());
    trade::quiet(ui, scheme, &t("s_hr_u_melden_h"));
    ui.add_space(4.0);
    let before = draft.scale;
    ui.horizontal_wrapped(|row| {
        for (n, scale) in Scale::ALL.into_iter().enumerate() {
            let kind = if draft.scale == n { ButtonKind::Strong } else { ButtonKind::Normal };
            if row.add(Button::new(&t(scale_key(scale)), kind, scheme)).clicked() {
                draft.scale = n;
            }
        }
    });
    if draft.scale != before {
        // A value of one scale means nothing on another.
        draft.value = None;
    }
    let scale = Scale::ALL[draft.scale.min(Scale::ALL.len() - 1)];
    ui.add_space(4.0);
    terminal(ui, scheme, draft, &catalog);
    if scale == Scale::Availability {
        good(ui, scheme, draft, &catalog);
    }
    ui.add_space(4.0);
    ui.horizontal_wrapped(|row| {
        for value in scale.values() {
            let kind = if draft.value == Some(*value) { ButtonKind::Strong } else { ButtonKind::Normal };
            if row.add(Button::new(&value_text(scale, *value), kind, scheme)).clicked() {
                draft.value = Some(*value);
            }
        }
    });
    ui.add_space(4.0);
    let write = draft.write();
    let reason = busy.or_else(|| write.is_none().then(|| t("s_hr_u_melden_fehlt")));
    let word = t("s_hr_u_absenden");
    if ui.add(Button::new(&word, ButtonKind::Strong, scheme).icon("send").blocked(reason.as_deref())).clicked() {
        send = true;
    }
    if send && let Some(write) = write {
        // The place stays: there is often more than one thing to say about it.
        draft.value = None;
        state.desk.write(write);
    }
}

/// A field that takes an entry of a list; what is typed over a pick is no entry any more.
fn pick(
    ui: &mut Ui,
    scheme: &Scheme,
    id: &str,
    hint: &str,
    field: (&mut String, &mut Option<String>),
    labels: &[String],
    entry: impl Fn(usize) -> Option<(String, String)>,
) {
    let (text, chosen) = field;
    let before = text.clone();
    let more = |n: usize| tf("s_mlg_mehr", &[("n", Arg::from(n))]);
    let width = ui.available_width() - layout::SAFETY;
    let picked = widgets::SuggestField::new(id, hint, scheme, &more).width(width).show(ui, text, labels).picked;
    if let Some((bt, label)) = picked.and_then(entry) {
        (*text, *chosen) = (label, Some(bt));
    } else if *text != before {
        *chosen = None;
    }
}

fn terminal(ui: &mut Ui, scheme: &Scheme, draft: &mut Draft, catalog: &Catalog) {
    let labels = super::form::terminal_labels(catalog);
    let entry = |at: usize| catalog.terminals.get(at).map(|t| (t.bt.clone(), t.name.clone()));
    let field = (&mut draft.place_text, &mut draft.place);
    pick(ui, scheme, "basetool-routen-melden", &t("s_hr_u_ort_platz"), field, &labels, entry);
}

fn good(ui: &mut Ui, scheme: &Scheme, draft: &mut Draft, catalog: &Catalog) {
    let labels: Vec<String> = catalog.commodities.iter().map(|c| c.name.clone()).collect();
    let entry = |at: usize| catalog.commodities.get(at).map(|c| (c.bt.clone(), c.name.clone()));
    let field = (&mut draft.good_text, &mut draft.good);
    ui.add_space(4.0);
    pick(ui, scheme, "basetool-routen-melden-ware", &t("s_hr_u_ware_platz"), field, &labels, entry);
    ui.add_space(4.0);
    let words = [t("s_hr_u_beim_kauf"), t("s_hr_u_beim_verkauf")];
    trade::toggle_pair(ui, scheme, [&words[0], &words[1]], &mut draft.side);
}

/// The own reports that still count.
fn mine(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    let Some(mine) = state.desk.mine() else { return };
    ui.label(RichText::new(t("s_hr_u_eigene")).strong());
    if mine.is_empty() {
        trade::quiet(ui, scheme, &t("s_hr_u_keine_eigenen"));
        return;
    }
    let busy = super::busy(&state.desk);
    let may = state.desk.access().report;
    let mut gone = None;
    for report in mine {
        ui.push_id(&report.id, |ui| {
            ui.horizontal_wrapped(|row| {
                own(row, scheme, report);
                let word = t("s_hr_u_loeschen");
                let delete = Button::new(&word, ButtonKind::Danger, scheme).icon("trash-2").blocked(busy.as_deref());
                if may && row.add(delete).clicked() {
                    gone = Some(report.id.clone());
                }
            });
        });
    }
    if let Some(id) = gone {
        state.ask =
            Some(Ask { title: "s_hr_u_loeschen", text: t("s_hr_u_meldung_frage"), write: Write::DeleteReport { id } });
    }
}

fn own(ui: &mut Ui, scheme: &Scheme, report: &Report) {
    named_link(ui, STATION, &report.about, false);
    if let Some(good) = &report.commodity {
        named_link(ui, GOOD, &good.name, false);
    }
    let mut facts = Vec::new();
    if let Some(side) = report.side {
        facts.push(super::side_word(side, "s_hr_u_beim_kauf", "s_hr_u_beim_verkauf"));
    }
    facts.push(match report.scale {
        Some(scale) => {
            format!("{}: {}", t(scale_key(scale)), super::or_unknown(report.value, |v| value_text(scale, v)))
        }
        None => t("s_hr_unbekannt"),
    });
    facts.push(age(report.reported));
    if let Some(weight) = report.weight {
        facts.push(tf("s_hr_u_gewicht", &[("n", Arg::from(formats::percent(weight as f64)))]));
    }
    trade::quiet(ui, scheme, &facts.join(" · "));
}

/// The means of all members; the Basetool gives none for less than three of them.
fn everyone(ui: &mut Ui, scheme: &Scheme, state: &BasetoolRoutes) {
    let Some(ratings) = state.desk.ratings() else {
        if state.desk.busy() {
            widgets::loading(ui, scheme, &t("s_hr_u_laedt"));
        }
        return;
    };
    ui.label(RichText::new(t("s_hr_u_alle")).strong());
    trade::quiet(ui, scheme, &t("s_hr_u_alle_h"));
    if ratings.places.is_empty() && ratings.terminals.is_empty() {
        widgets::empty_state(ui, scheme, "flag", &t("s_hr_u_keine_meldungen"));
        return;
    }
    let mean = |ui: &mut Ui, key: &str, rating: &Rating, text: String| {
        let words = [("wert", Arg::from(text)), ("n", Arg::from(super::count(rating.members)))];
        // Whole days are all the Basetool says.
        let days = match rating.age_days {
            None => t("s_hr_unbekannt"),
            Some(0) => t("s_hr_u_tag_0"),
            Some(days) => relative_age_in(current(), days as f64 * 86_400.0),
        };
        trade::quiet(ui, scheme, &format!("{} {} · {days}", t(key), tf("s_hr_u_wert_von", &words)));
    };
    for (place, danger) in &ratings.places {
        ui.horizontal_wrapped(|row| {
            named_link(row, STATION, place, false);
            mean(row, "s_hr_u_gefahr", danger, results::points(danger.value));
        });
    }
    for terminal in &ratings.terminals {
        ui.horizontal_wrapped(|row| {
            named_link(row, STATION, &terminal.terminal.name, false);
            if let Some(bugs) = &terminal.bugs {
                mean(row, "s_hr_u_bugs", bugs, results::points(bugs.value));
            }
        });
        for (good, side, rating) in &terminal.availability {
            ui.horizontal_wrapped(|row| {
                named_link(row, GOOD, &good.name, false);
                trade::quiet(row, scheme, &super::side_word(*side, "s_hr_u_beim_kauf", "s_hr_u_beim_verkauf"));
                mean(row, "s_hr_u_verlass", rating, formats::percent(rating.value));
            });
        }
    }
}
