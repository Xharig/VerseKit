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

//! The route the member flies, step by step, and the flights that ended. A flight is shown only while the Basetool
//! confirmed it; every figure of it is the one of the Basetool.

use std::sync::Arc;

use egui::{RichText, Ui};
use versekit_core::basetool::trade_routes::desk::Part;
use versekit_core::basetool::trade_routes::model::{Flight, Flown, LoadingJob, Mark, Position, Side};
use versekit_core::basetool::trade_routes::texts;
use versekit_core::basetool::trade_routes::write::Write;
use versekit_core::formats;
use versekit_core::language::{Arg, current, t, tf};
use versekit_core::theme::Scheme;

use super::{
    Ask, BasetoolRoutes, GOOD, SHIP, STATION, count, money, named_link, own_money, results, scu, side_word, typed,
};
use crate::layout::{self, GAP};
use crate::routes_page::captioned;
use crate::trade;
use crate::widgets::{self, Button, ButtonKind};

/// What was clicked.
enum Act {
    Step(bool),
    Tick(LoadingJob, bool),
    Write(Write),
    Ask(Ask),
}

pub(super) fn show(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    super::reload(ui, scheme, state, Part::Flight);
    ui.add_space(4.0);
    super::refusal(ui, scheme, &state.desk, Part::Flight);
    if state.desk.start_unclear() && !state.desk.writing() {
        trade::colored(ui, scheme.yellow, &t("s_hr_u_start_unklar"));
        let word = t("s_hr_u_noch_einmal");
        let busy = super::busy(&state.desk);
        if ui.add(Button::new(&word, ButtonKind::Normal, scheme).icon("rotate-cw").blocked(busy.as_deref())).clicked() {
            state.desk.fly_again();
        }
    }
    match state.desk.flight().map(|(flight, _)| flight.cloned()) {
        None => {
            if state.desk.busy() {
                widgets::loading(ui, scheme, &t("s_hr_u_laedt"));
            }
        }
        Some(None) => {
            widgets::empty_state(ui, scheme, "navigation", &t("s_hr_u_kein_flug"));
        }
        Some(Some(flight)) => running(ui, scheme, state, &flight),
    }
    ui.add_space(GAP);
    history(ui, scheme, state);
}

fn running(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes, flight: &Arc<Flight>) {
    let mut act = None;
    let busy = super::busy(&state.desk);
    widgets::list_frame(ui, scheme, |ui| {
        ui.set_min_width(ui.available_width() - layout::SAFETY);
        position(ui, flight);
        trade::quiet(ui, scheme, &tf("s_hr_u_flug_aus", &[("quelle", Arg::from(texts::source(&flight.source)))]));
        figures(ui, scheme, flight);
        if flight.prices_changed {
            trade::colored(ui, scheme.yellow, &t("s_hr_u_neue_preise"));
        }
        aboard(ui, scheme, state, flight);
        if !flight.route.marks.iter().all(Mark::known) {
            trade::colored(ui, scheme.yellow, &t("s_hr_u_marken_fremd"));
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|row| controls(row, scheme, flight, busy.as_deref(), &mut act));
    });
    ui.add_space(4.0);
    results::head(ui, scheme, &flight.route, false);
    ui.add_space(4.0);
    for (at, stop) in flight.route.stops.iter().enumerate() {
        ui.push_id(("stop", at), |ui| {
            widgets::list_frame(ui, scheme, |ui| {
                ui.set_min_width(ui.available_width() - layout::SAFETY);
                if flight.position() == Position::At(at) {
                    trade::colored(ui, scheme.accent, &t("s_hr_u_hier"));
                }
                results::stop(ui, scheme, at, stop);
                for job in flight.jobs.iter().filter(|job| job.stop == at) {
                    ui.push_id(&job.id, |ui| loading(ui, scheme, state, flight, job, busy.as_deref(), &mut act));
                }
                // What lies behind the convoy can no longer run out.
                if flight.step <= at as i64 * 2 {
                    marks(ui, scheme, flight, at, busy.as_deref(), &mut act);
                }
            });
        });
        if let Some(leg) = flight.route.legs.get(at) {
            results::leg(ui, scheme, leg);
        }
    }
    match act {
        None => {}
        Some(Act::Step(forward)) => state.desk.step(forward),
        Some(Act::Write(write)) => state.desk.write(write),
        Some(Act::Ask(ask)) => state.ask = Some(ask),
        Some(Act::Tick(job, ticked)) => {
            let (amount, price) = state.actual.remove(&job.id).unwrap_or_default();
            state.desk.tick(&job, ticked, typed(&amount), typed(&price));
        }
    }
}

/// Where the convoy is, in words.
fn position(ui: &mut Ui, flight: &Flight) {
    let stops = &flight.route.stops;
    let (key, at) = match flight.position() {
        Position::At(at) => ("s_hr_u_am_stopp", at),
        Position::After(at) => ("s_hr_u_unterwegs", at + 1),
    };
    ui.horizontal_wrapped(|line| {
        let words = [("n", Arg::from(at + 1)), ("von", Arg::from(stops.len()))];
        line.label(RichText::new(tf(key, &words)).strong());
        if let Some(stop) = stops.get(at) {
            named_link(line, STATION, &stop.terminal.name, true);
        }
    });
}

fn figures(ui: &mut Ui, scheme: &Scheme, flight: &Flight) {
    ui.horizontal_wrapped(|line| {
        line.spacing_mut().item_spacing.x = 18.0;
        captioned(line, scheme, &t("s_hr_u_verdient"), &own_money(flight.earned), scheme.accent)
            .on_hover_text(t("s_hr_u_verdient_tip"));
        captioned(line, scheme, &t("s_hr_u_geplant"), &money(flight.planned), scheme.fg)
            .on_hover_text(t("s_hr_u_geplant_tip"));
        captioned(line, scheme, &t("s_hr_u_an_bord_wert"), &money(flight.aboard_value), scheme.fg)
            .on_hover_text(t("s_hr_u_an_bord_wert_tip"));
    });
}

/// What each ship has aboard, and its money where it is known.
fn aboard(ui: &mut Ui, scheme: &Scheme, state: &BasetoolRoutes, flight: &Flight) {
    for (n, ship) in flight.states.iter().enumerate() {
        if ship.aboard.is_empty() && ship.cash.is_none() && !ship.gone {
            continue;
        }
        ui.horizontal_wrapped(|line| {
            hull(line, scheme, state, flight, n);
            if ship.gone {
                trade::quiet(line, scheme, &t("s_hr_u_ausgeschieden"));
            }
            for (good, amount, _) in &ship.aboard {
                line.label(scu(*amount));
                named_link(line, GOOD, &good.name, false);
            }
            if let Some(cash) = ship.cash {
                trade::quiet(line, scheme, &tf("s_hr_u_kasse", &[("betrag", Arg::from(own_money(Some(cash))))]));
            }
        });
    }
}

/// The ship of this place in the convoy, with its number when there are several.
fn hull(ui: &mut Ui, scheme: &Scheme, state: &BasetoolRoutes, flight: &Flight, n: usize) {
    let Some(ship) = flight.ships.get(n) else { return };
    if flight.ships.len() > 1 {
        trade::quiet(ui, scheme, &format!("{}.", n + 1));
    }
    named_link(ui, SHIP, state.desk.catalog().map_or("", |c| c.ship_name(&ship.ship)), false);
}

fn controls(ui: &mut Ui, scheme: &Scheme, flight: &Flight, busy: Option<&str>, act: &mut Option<Act>) {
    let at_stop = matches!(flight.position(), Position::At(_));
    let button = |ui: &mut Ui, key: &str, icon: &str, kind: ButtonKind, blocked: Option<&str>| {
        ui.add(Button::new(&t(key), kind, scheme).icon(icon).blocked(busy.or(blocked))).clicked()
    };
    let first = t("s_hr_u_erster_stopp");
    if button(ui, "s_hr_u_zurueck", "arrow-left", ButtonKind::Normal, (flight.step <= 0).then_some(first.as_str())) {
        *act = Some(Act::Step(false));
    }
    if flight.at_the_end() {
        if button(ui, "s_hr_u_beenden", "flag", ButtonKind::Strong, None) {
            *act = Some(Act::Ask(Ask {
                title: "s_hr_u_beenden",
                text: t("s_hr_u_beenden_frage"),
                write: Write::Finish { flight: flight.id.clone(), counter: flight.route_counter },
            }));
        }
    } else {
        let key = if at_stop { "s_hr_u_abflug" } else { "s_hr_u_angekommen" };
        if button(ui, key, "arrow-right", ButtonKind::Strong, None) {
            *act = Some(Act::Step(true));
        }
    }
    let nothing = t("s_hr_u_nichts_zurueck");
    if button(ui, "s_hr_u_rueckgaengig", "undo-2", ButtonKind::Normal, (flight.undo_steps == 0).then_some(&nothing)) {
        *act = Some(Act::Write(Write::Undo { flight: flight.id.clone(), counter: flight.route_counter }));
    }
    let nothing = t("s_hr_u_nichts_vor");
    if button(ui, "s_hr_u_wiederholen", "rotate-cw", ButtonKind::Normal, (flight.redo_steps == 0).then_some(&nothing)) {
        *act = Some(Act::Write(Write::Redo { flight: flight.id.clone(), counter: flight.route_counter }));
    }
    if button(ui, "s_hr_u_abbrechen", "octagon-x", ButtonKind::Danger, None) {
        *act = Some(Act::Ask(Ask {
            title: "s_hr_u_abbrechen",
            text: t("s_hr_u_abbrechen_frage"),
            write: Write::Abandon { flight: flight.id.clone(), counter: flight.route_counter },
        }));
    }
}

/// One loading job: at the stop of the convoy it can be ticked, with what was really traded.
fn loading(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut BasetoolRoutes,
    flight: &Flight,
    job: &LoadingJob,
    busy: Option<&str>,
    act: &mut Option<Act>,
) {
    let here = flight.can_tick(job);
    let row = |ui: &mut Ui, add: &mut dyn FnMut(&mut Ui)| {
        if here {
            super::button_row(ui, scheme, add);
        } else {
            ui.horizontal_wrapped(add);
        }
    };
    row(ui, &mut |line| {
        if job.ticked() {
            if let Some(image) = crate::icons::image("check", scheme.accent, 16.0) {
                line.add(image);
            }
            trade::quiet(line, scheme, &t("s_hr_u_erledigt"));
        }
        hull(line, scheme, state, flight, job.ship);
        trade::quiet(line, scheme, &side_word(job.side, "s_hr_u_kaufen", "s_hr_u_verkaufen"));
        line.label(scu(job.actual_scu.or(job.planned_scu)));
        named_link(line, GOOD, &job.commodity.name, false);
        let price = job.actual_price.or(job.planned_price);
        line.label(tf("s_hr_u_je_scu", &[("preis", Arg::from(money(price)))]));
        if job.actual_scu.is_some() && job.actual_scu != job.planned_scu {
            let words = [("menge", Arg::from(scu(job.planned_scu)))];
            trade::quiet(line, scheme, &tf("s_hr_u_geplant_waren", &words));
        }
        if !here {
            return;
        }
        if job.ticked() {
            let word = t("s_hr_u_haken_weg");
            if line.add(Button::new(&word, ButtonKind::Normal, scheme).icon("undo-2").blocked(busy)).clicked() {
                *act = Some(Act::Tick(job.clone(), false));
            }
            return;
        }
        let (amount, price) = state.actual.entry(job.id.clone()).or_default();
        let field = widgets::text_field(amount, &count(job.planned_scu), scheme).desired_width(70.0);
        line.add(field).on_hover_text(t("s_hr_u_wirklich_menge"));
        let field = widgets::text_field(price, &count(job.planned_price), scheme).desired_width(90.0);
        line.add(field).on_hover_text(t("s_hr_u_wirklich_preis"));
        let wrong = [&*amount, &*price].into_iter().any(|text| typed(text) == Some(-1)).then(|| t("s_hr_u_keine_zahl"));
        let word = t("s_hr_u_abhaken");
        let button = Button::new(&word, ButtonKind::Strong, scheme).icon("check").blocked(busy.or(wrong.as_deref()));
        if line.add(button).clicked() {
            *act = Some(Act::Tick(job.clone(), true));
        }
    });
}

/// Marks what a terminal no longer sells or buys; the route is planned anew over there.
fn marks(ui: &mut Ui, scheme: &Scheme, flight: &Flight, at: usize, busy: Option<&str>, act: &mut Option<Act>) {
    let Some(stop) = flight.route.stops.get(at) else { return };
    let place = &stop.terminal.bt;
    // The marks go over as a whole: with one VerseKit does not understand it changes none (`Write::mark`).
    let all_known = flight.route.marks.iter().all(Mark::known);
    ui.horizontal_wrapped(|row| {
        for trade in stop.trades.iter().filter(|t| all_known && t.side != Side::Unknown) {
            let good = trade.commodity.name.as_str();
            let set = flight
                .route
                .marks
                .iter()
                .any(|m| m.terminal == *place && m.commodity == trade.commodity.bt && m.side == trade.side);
            if set {
                continue;
            }
            let key = if trade.side == Side::Purchase { "s_hr_u_ausverkauft" } else { "s_hr_u_kein_bedarf" };
            let word = tf(key, &[("ware", Arg::from(good))]);
            if row.add(Button::new(&word, ButtonKind::Normal, scheme).icon("ban").blocked(busy)).clicked() {
                *act = Write::mark(flight, place, &trade.commodity.bt, trade.side, Some(0)).map(Act::Write);
            }
        }
    });
    // A mark can be about something the new plan no longer trades here: it is listed by itself.
    for mark in flight.route.marks.iter().filter(|m| m.terminal == *place) {
        ui.push_id((&mark.commodity, mark.side), |ui| {
            ui.horizontal_wrapped(|row| {
                let good = flight
                    .route
                    .stops
                    .iter()
                    .flat_map(|s| &s.trades)
                    .map(|t| &t.commodity)
                    .chain(flight.jobs.iter().map(|j| &j.commodity))
                    .find(|c| c.bt == mark.commodity);
                let key = match mark.side {
                    Side::Purchase => "s_hr_u_marke_kauf",
                    Side::Sale => "s_hr_u_marke_verkauf",
                    Side::Unknown => "s_hr_u_marke_unbekannt",
                };
                trade::quiet(row, scheme, &t(key));
                named_link(row, GOOD, good.map_or("", |c| c.name.as_str()), false);
                if !all_known {
                    return;
                }
                let word = t("s_hr_u_marke_weg");
                if row.add(Button::new(&word, ButtonKind::Normal, scheme).icon("x").blocked(busy)).clicked() {
                    *act = Write::mark(flight, place, &mark.commodity, mark.side, None).map(Act::Write);
                }
            });
        });
    }
}

/// The flights that ended.
fn history(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    let Some(flown) = state.desk.flown().filter(|all| !all.is_empty()) else { return };
    let busy = super::busy(&state.desk);
    let mut ask = None;
    widgets::collapsing(&tf("s_hr_u_verlauf", &[("n", Arg::from(flown.len()))]))
        .id_salt("basetool-routen-verlauf")
        .show(ui, |ui| {
            for flight in flown {
                ui.push_id(&flight.id, |ui| {
                    widgets::list_frame(ui, scheme, |ui| {
                        ui.set_min_width(ui.available_width() - layout::SAFETY);
                        if past(ui, scheme, state, flight, busy.as_deref()) {
                            ask = Some(Ask {
                                title: "s_hr_u_loeschen",
                                text: t("s_hr_u_verlauf_frage"),
                                write: Write::DeleteFlown { id: flight.id.clone() },
                            });
                        }
                    });
                });
                ui.add_space(4.0);
            }
        });
    if ask.is_some() {
        state.ask = ask;
    }
}

/// One ended flight; gives whether it is to be deleted.
fn past(ui: &mut Ui, scheme: &Scheme, state: &BasetoolRoutes, flight: &Flown, busy: Option<&str>) -> bool {
    let when = flight.ended.map_or_else(|| t("s_hr_unbekannt"), |at| formats::date_time(current(), at));
    let outcome = texts::outcome(&flight.outcome);
    let reached = [("n", Arg::from(count(flight.stop_reached))), ("von", Arg::from(flight.stops.len()))];
    ui.label(RichText::new(format!("{when} · {outcome} · {}", tf("s_hr_u_erreicht", &reached))).strong());
    super::way(ui, flight.stops.iter().map(|s| s.terminal.name.as_str()));
    super::ships(ui, scheme, &state.desk, &flight.ships);
    if flight.withheld {
        trade::quiet(ui, scheme, &t("s_hr_u_zurueckgehalten"));
    } else {
        ui.horizontal_wrapped(|line| {
            line.spacing_mut().item_spacing.x = 18.0;
            captioned(line, scheme, &t("s_hr_u_verdient"), &own_money(flight.earned), scheme.fg);
            captioned(line, scheme, &t("s_hr_u_war_geplant"), &money(flight.planned), scheme.fg);
        });
    }
    let word = t("s_hr_u_loeschen");
    ui.add(Button::new(&word, ButtonKind::Danger, scheme).icon("trash-2").blocked(busy)).clicked()
}
