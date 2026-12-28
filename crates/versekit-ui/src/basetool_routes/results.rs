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

//! The computation that runs or ran last, its routes, and the drawing of a route the flight uses too.

use egui::{RichText, Ui};
use versekit_core::basetool::trade_routes::desk::Part;
use versekit_core::basetool::trade_routes::model::{
    Change, Deviations, Duration, Leg, Outcome, Rating, Route, RouteJob, Side, Stop, Trade,
};
use versekit_core::basetool::trade_routes::texts;
use versekit_core::formats;
use versekit_core::language::{Arg, current, t, tf};
use versekit_core::theme::Scheme;

use super::{BasetoolRoutes, GOOD, Naming, STATION, age, count, duration_text, money, named_link, scu, side_word};
use crate::color;
use crate::layout::{self, GAP};
use crate::routes_page::captioned;
use crate::trade;
use crate::widgets::{self, Button, ButtonKind};

/// What was clicked on a route.
enum Act {
    Save(i64),
    Fly(i64),
    Stop,
}

pub(super) fn show(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    super::refusal(ui, scheme, &state.desk, Part::Search);
    // A saving that went wrong is said where the button for it is.
    super::refusal(ui, scheme, &state.desk, Part::Saved);
    super::saved::unclear(ui, scheme, state);
    if state.desk.starting() && !state.desk.search().is_some_and(RouteJob::running) {
        widgets::loading(ui, scheme, &t("s_hr_u_moment"));
    }
    let Some(job) = state.desk.search().cloned() else { return };
    let mut act = None;
    status(ui, scheme, &job, &mut act);
    if let Some(result) = &job.result {
        outcome(ui, scheme, state, &job, result, &mut act);
    }
    match act {
        None => {}
        Some(Act::Stop) => state.desk.stop_search(),
        Some(Act::Fly(route)) => {
            state.desk.fly(route);
            state.go_to(Part::Flight);
        }
        Some(Act::Save(route)) => {
            // The list says which routes can be replaced.
            state.desk.look(Part::Saved);
            state.naming = Some(Naming { route: Some(route), target: None, name: String::new(), note: String::new() });
        }
    }
}

fn status(ui: &mut Ui, scheme: &Scheme, job: &RouteJob, act: &mut Option<Act>) {
    let mut text = tf("s_hr_u_stand", &[("stand", Arg::from(texts::status(&job.status)))]);
    if job.running() && job.ahead > 0 {
        text = format!("{text} · {}", tf("s_hr_u_davor", &[("n", Arg::from(job.ahead))]));
    }
    if job.improvements > 0 {
        text = format!("{text} · {}", tf("s_hr_u_verbessert", &[("n", Arg::from(job.improvements))]));
    }
    ui.horizontal_wrapped(|row| {
        if job.running() {
            widgets::spinner(row, scheme, None);
        }
        row.add(egui::Label::new(text).wrap());
        if job.running() {
            let word = t("s_hr_u_anhalten");
            if row.add(Button::new(&word, ButtonKind::Normal, scheme).icon("square")).clicked() {
                *act = Some(Act::Stop);
            }
        }
    });
}

fn outcome(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &BasetoolRoutes,
    job: &RouteJob,
    result: &Outcome,
    act: &mut Option<Act>,
) {
    trade::quiet(ui, scheme, &tf("s_hr_u_preise_stand", &[("alter", Arg::from(age(result.data_at)))]));
    if job.default_loadouts {
        trade::quiet(ui, scheme, &t("s_hr_u_standard"));
    }
    if job.frozen_ships {
        trade::quiet(ui, scheme, &t("s_hr_u_schiffe_damals"));
    }
    if let Some(code) = &result.refusal {
        super::alarm(ui, scheme, &texts::error_text(code));
        let what = result.unknown_reference.as_deref();
        if let Some(what) = what.and_then(|bt| state.desk.catalog().and_then(|c| c.name_of(bt))) {
            super::alarm(ui, scheme, &tf("s_hr_u_betrifft", &[("was", Arg::from(what))]));
        }
    }
    if let Some(deviations) = &result.deviations {
        changes(ui, scheme, deviations);
    }
    if result.routes.is_empty() {
        if result.refusal.is_none() && !job.running() {
            widgets::empty_state(ui, scheme, "route", &t("s_hr_u_keine"));
        }
        return;
    }
    ui.add_space(GAP);
    let access = state.desk.access();
    let busy = super::busy(&state.desk);
    for (n, route) in result.routes.iter().enumerate() {
        ui.push_id(("route", n), |ui| {
            widgets::list_frame(ui, scheme, |ui| {
                ui.set_min_width(ui.available_width() - layout::SAFETY);
                head(ui, scheme, route, n == 0);
                ui.add_space(4.0);
                for (at, stop) in route.stops.iter().enumerate() {
                    self::stop(ui, scheme, at, stop);
                    if let Some(leg) = route.legs.get(at) {
                        self::leg(ui, scheme, leg);
                    }
                }
                // The interim result of a running search can be neither saved nor flown.
                if let Some(index) = route.index.filter(|_| job.usable() && (access.save || access.fly)) {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|row| {
                        let (fly, save) = (t("s_hr_u_fliegen"), t("s_hr_u_speichern"));
                        let button =
                            |word, icon, kind| Button::new(word, kind, scheme).icon(icon).blocked(busy.as_deref());
                        if access.fly && row.add(button(&fly, "navigation", ButtonKind::Strong)).clicked() {
                            *act = Some(Act::Fly(index));
                        }
                        if access.save && row.add(button(&save, "save", ButtonKind::Normal)).clicked() {
                            *act = Some(Act::Save(index));
                        }
                    });
                }
            });
        });
        ui.add_space(4.0);
    }
}

/// How an opened route differs from the stored one.
fn changes(ui: &mut Ui, scheme: &Scheme, deviations: &Deviations) {
    if !deviations.computable {
        super::alarm(ui, scheme, &t("s_hr_u_nicht_mehr"));
        return;
    }
    let line = |ui: &mut Ui, key: &str, change: Option<Change>, text: &dyn Fn(f64) -> String| {
        let Some(change) = change.filter(|c| c.before != c.now) else { return };
        let side = |value: Option<f64>| value.map_or_else(|| t("s_hr_unbekannt"), text);
        let words = [("damals", Arg::from(side(change.before))), ("jetzt", Arg::from(side(change.now)))];
        trade::quiet(ui, scheme, &format!("{}: {}", t(key), tf("s_hr_u_damals_jetzt", &words)));
    };
    let sum = |value: f64| formats::money(current(), value);
    line(ui, "s_hr_u_gewinn", deviations.profit, &sum);
    line(ui, "s_hr_u_je_stunde", deviations.profit_per_hour, &sum);
    line(ui, "s_hr_u_dauer", deviations.seconds, &formats::duration);
}

/// The figures of a route in one line.
pub(super) fn head(ui: &mut Ui, scheme: &Scheme, route: &Route, first: bool) {
    ui.horizontal_wrapped(|line| {
        line.spacing_mut().item_spacing.x = 18.0;
        let tone = if first { scheme.accent } else { scheme.fg };
        captioned(line, scheme, &t("s_hr_u_gewinn"), &money(route.profit), tone).on_hover_text(t("s_hr_u_gewinn_tip"));
        captioned(line, scheme, &t("s_hr_u_je_stunde"), &money(route.profit_per_hour), scheme.fg);
        let dauer = captioned(line, scheme, &t("s_hr_u_dauer"), &duration_text(&route.duration), scheme.fg);
        why(dauer, &route.duration);
        captioned(line, scheme, &t("s_hr_u_einsatz"), &money(route.capital), scheme.fg)
            .on_hover_text(t("s_hr_u_einsatz_tip"));
        if let Some(runs) = route.runs_covered {
            captioned(line, scheme, &t("s_hr_u_reicht"), &formats::count(current(), runs), scheme.fg)
                .on_hover_text(t("s_hr_u_reicht_tip"));
        }
        captioned(line, scheme, &t("s_hr_u_aeltester"), &age(route.oldest_price), scheme.fg);
        if route.round_trip {
            captioned(line, scheme, &t("s_rt_g_weg"), &t("s_rt_rund"), scheme.fg);
        }
    });
}

/// Why a time is an estimate or unknown, on hover.
fn why(shown: egui::Response, duration: &Duration) {
    let reasons = texts::reasons(&duration.reasons);
    if !reasons.is_empty() {
        shown.on_hover_text(reasons);
    }
}

fn rating(key: &str, rating: Option<Rating>, text: impl Fn(f64) -> String) -> String {
    match rating {
        Some(rating) => {
            let words = [("wert", Arg::from(text(rating.value))), ("n", Arg::from(count(rating.members)))];
            format!("{} {}", t(key), tf("s_hr_u_wert_von", &words))
        }
        None => format!("{} {}", t(key), t("s_hr_u_zu_wenige")),
    }
}

/// A mean of the scale from 1 to 5.
pub(super) fn points(value: f64) -> String {
    formats::fixed(current(), value, 1)
}

/// One stop with what is traded there.
pub(super) fn stop(ui: &mut Ui, scheme: &Scheme, at: usize, stop: &Stop) {
    ui.horizontal_wrapped(|line| {
        line.label(RichText::new(format!("{}.", at + 1)).strong());
        named_link(line, STATION, &stop.terminal.name, true);
        let mut facts: Vec<String> = Vec::new();
        if !stop.place.is_empty() && stop.place != stop.terminal.name {
            facts.push(stop.place.clone());
        }
        facts.push(texts::kind(&stop.kind));
        facts.extend(stop.system.clone());
        trade::quiet(line, scheme, &facts.join(" · "));
    });
    for trade in &stop.trades {
        trade_line(ui, scheme, trade);
    }
    let mut facts = Vec::new();
    let mut time = |key: &str, seconds: Option<i64>| {
        if seconds != Some(0) {
            let shown = super::or_unknown(seconds, |s| formats::duration(s as f64));
            facts.push(format!("{} {shown}", t(key)));
        }
    };
    time(if stop.estimates.is_empty() { "s_hr_u_laden" } else { "s_hr_u_laden_etwa" }, stop.loading);
    time("s_hr_u_aufenthalt", stop.overhead);
    time("s_hr_u_konvoi", stop.surcharge);
    facts.push(rating("s_hr_u_gefahr", stop.danger, points));
    facts.push(rating("s_hr_u_bugs", stop.bugs, points));
    trade::quiet(ui, scheme, &facts.join(" · "));
    if let Some(fee) = stop.auto_load_fee {
        // Beside the profit, never taken off it: the Basetool does not count it.
        trade::quiet(ui, scheme, &tf("s_hr_u_gebuehr", &[("betrag", Arg::from(money(Some(fee))))]));
    }
    if !stop.violations.is_empty() || stop.markers.iter().any(|m| m == "FAILS_FILTER") {
        trade::colored(ui, scheme.yellow, &t("s_hr_u_filter_verletzt"));
    }
}

fn trade_line(ui: &mut Ui, scheme: &Scheme, trade: &Trade) {
    ui.horizontal_wrapped(|line| {
        trade::quiet(line, scheme, &side_word(trade.side, "s_hr_u_kaufen", "s_hr_u_verkaufen"));
        line.label(scu(trade.scu));
        named_link(line, GOOD, &trade.commodity.name, false);
        line.label(tf("s_hr_u_je_scu", &[("preis", Arg::from(money(trade.price)))]));
        let mut facts = Vec::new();
        // Whether it is stock or demand hangs on the side.
        if trade.side != Side::Unknown {
            let what = side_word(trade.side, "s_hr_u_bestand", "s_hr_u_bedarf");
            facts.push(format!("{what} {}", scu(trade.offered)));
        }
        if !trade.likely {
            facts.push(t("s_hr_u_unwahrscheinlich"));
        }
        if let Some(rating) = trade.availability {
            facts.push(self::rating("s_hr_u_verlass", Some(rating), formats::percent));
        }
        trade::quiet(line, scheme, &facts.join(" · "));
        let price = format!("{} ({})", texts::price_age(&trade.price_age), age(trade.reported));
        let tone = if trade.price_age == "FRESH" { scheme.sub } else { scheme.yellow };
        line.add(egui::Label::new(RichText::new(price).small().color(color(tone))).wrap());
    });
}

/// The way to the next stop.
pub(super) fn leg(ui: &mut Ui, scheme: &Scheme, leg: &Leg) {
    let mut text = tf("s_hr_u_strecke", &[("zeit", Arg::from(duration_text(&leg.duration)))]);
    if leg.detour {
        text = format!("{text} · {}", t("s_hr_u_umweg"));
    }
    let shown = ui.add(egui::Label::new(RichText::new(format!("↓ {text}")).small().color(color(scheme.sub))).wrap());
    why(shown, &leg.duration);
}
