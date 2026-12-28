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

//! What a search asks for. References go by the id of the catalog, so only what was picked from a list counts.

use std::sync::Arc;

use egui::{RichText, Ui};
use versekit_core::basetool::trade_routes::desk::Wait;
use versekit_core::basetool::trade_routes::model::{Catalog, Minutes};
use versekit_core::basetool::trade_routes::texts;
use versekit_core::basetool::trade_routes::wish::{self, Hull, Monitoring, Objective, Ship, Wish};
use versekit_core::formats;
use versekit_core::language::{Arg, current, t, tf};
use versekit_core::theme::Scheme;

use super::{BasetoolRoutes, scu, typed};
use crate::layout::{self, GAP};
use crate::trade;
use crate::widgets::{self, Button, ButtonKind};

/// The fewest stops of a route.
const STOPS_MIN: i64 = 2;
/// The stops a search starts with: enough for a chain, and quick to compute.
const STOPS_USUAL: i64 = 4;
/// Kinds of places and ways to load the search can be narrowed to.
const KINDS: [&str; 4] = ["SPACE_STATION", "CITY", "OUTPOST", "OTHER"];
const LOADING: [&str; 3] = ["AUTO_LOAD", "LOADING_DOCK", "FREIGHT_ELEVATOR"];
/// The limits for danger and bugs, in halves of a point.
const RATING_HALVES: std::ops::RangeInclusive<i64> = 2..=9;

/// One ship type of the convoy.
#[derive(Clone, PartialEq)]
struct Pick {
    bt: String,
    count: i64,
    drive: Option<String>,
}

/// A field for one place: what is typed, and the terminal picked from the list.
#[derive(Clone, Default, PartialEq)]
struct Place {
    text: String,
    bt: Option<String>,
}

#[derive(Clone, PartialEq)]
pub(super) struct Form {
    ship_text: String,
    ships: Vec<Pick>,
    start: Place,
    end: Place,
    round: bool,
    /// 0 the Basetool decides, 1 per hour, 2 the most profit, 3 the fastest.
    objective: usize,
    minutes: String,
    profit: String,
    stops: i64,
    runs: i64,
    money: String,
    reserved: String,
    systems: Vec<String>,
    kinds: Vec<String>,
    loading: Vec<String>,
    refuelling: bool,
    armistice: bool,
    monitoring: usize,
    forced_text: String,
    forced: Vec<String>,
    excluded_text: String,
    excluded: Vec<String>,
    categories: Vec<String>,
    goods_text: String,
    goods: Vec<String>,
    goods_excluded_text: String,
    goods_excluded: Vec<String>,
    illegal: bool,
    warnings: bool,
    probable: bool,
    danger: Option<i64>,
    bugs: Option<i64>,
    availability: Option<i64>,
    avoided_systems: Vec<String>,
    avoided_connections: Vec<[String; 2]>,
}

impl Default for Form {
    fn default() -> Form {
        Form {
            ship_text: String::new(),
            ships: Vec::new(),
            start: Place::default(),
            end: Place::default(),
            round: false,
            objective: 0,
            minutes: String::new(),
            profit: String::new(),
            stops: STOPS_USUAL,
            runs: 1,
            money: String::new(),
            reserved: String::new(),
            systems: Vec::new(),
            kinds: Vec::new(),
            loading: Vec::new(),
            refuelling: false,
            armistice: false,
            monitoring: 0,
            forced_text: String::new(),
            forced: Vec::new(),
            excluded_text: String::new(),
            excluded: Vec::new(),
            categories: Vec::new(),
            goods_text: String::new(),
            goods: Vec::new(),
            goods_excluded_text: String::new(),
            goods_excluded: Vec::new(),
            illegal: false,
            warnings: true,
            probable: false,
            danger: None,
            bugs: None,
            availability: None,
            avoided_systems: Vec::new(),
            avoided_connections: Vec::new(),
        }
    }
}

impl Form {
    pub(super) fn is_narrowed(&self) -> bool {
        *self != Form::default()
    }

    /// The search as it goes out.
    pub(super) fn wish(&self) -> Wish {
        let (capital, reserved_scu) = (typed(&self.money), typed(&self.reserved));
        Wish {
            ships: self
                .ships
                .iter()
                .map(|p| Ship {
                    hull: Hull::Type { bt: p.bt.clone(), count: p.count },
                    drive: p.drive.clone(),
                    reserved_scu,
                    capital,
                })
                .collect(),
            max_stops: Some(self.stops),
            round_trip: self.round,
            start: self.start.bt.clone(),
            end: self.end.bt.clone().filter(|_| !self.round),
            objective: match self.objective {
                1 => Some(Objective::PerHour),
                2 => Some(Objective::MaxProfit { minutes: typed(&self.minutes) }),
                3 => Some(Objective::Fastest { profit: typed(&self.profit).unwrap_or(0) }),
                _ => None,
            },
            systems: self.systems.clone(),
            kinds: self.kinds.clone(),
            loading: self.loading.clone(),
            refuelling_only: self.refuelling,
            armistice_only: self.armistice,
            monitoring: [Monitoring::Any, Monitoring::Monitored, Monitoring::Unmonitored][self.monitoring.min(2)],
            forced: self.forced.clone(),
            excluded: self.excluded.clone(),
            categories: self.categories.clone(),
            goods: self.goods.clone(),
            goods_excluded: self.goods_excluded.clone(),
            illegal: self.illegal,
            warnings: self.warnings,
            probable_only: self.probable,
            max_danger: self.danger.map(|halves| halves as f64 / 2.0),
            max_bugs: self.bugs.map(|halves| halves as f64 / 2.0),
            min_availability: self.availability,
            avoided_connections: self.avoided_connections.clone(),
            avoided_systems: self.avoided_systems.clone(),
            runs: self.runs,
            // The member's own times count: they are kept in the Basetool.
            times: None,
        }
    }

    /// Why the search cannot go out yet, as a text key.
    fn missing(&self) -> Option<&'static str> {
        let loose = |place: &Place| place.bt.is_none() && !place.text.trim().is_empty();
        if loose(&self.start) || (loose(&self.end) && !self.round) {
            return Some("s_hr_u_ort_waehlen");
        }
        wish::check(&self.wish())
    }

    pub(super) fn add_ship(&mut self, bt: &str) {
        self.ships.push(Pick { bt: bt.into(), count: 1, drive: None });
    }
}

/// The form and the button that starts the search.
pub(super) fn show(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    let Some(catalog) = state.desk.catalog().cloned() else { return };
    let form = &mut state.form;
    ui.label(RichText::new(t("s_hr_u_schiff")).strong());
    convoy(ui, scheme, form, &catalog);
    ui.add_space(GAP);
    ends(ui, scheme, form, &catalog);
    ui.add_space(GAP);
    aim(ui, scheme, form);
    ui.add_space(GAP);
    numbers(ui, scheme, form);
    ui.add_space(4.0);
    widgets::collapsing(&t("s_hr_u_filter")).id_salt("basetool-routen-filter").show(ui, |ui| {
        filters(ui, scheme, form, &catalog);
    });
    if let Some(times) = &state.desk.times {
        trade::quiet(ui, scheme, &tf("s_hr_u_zeiten", &[("zeiten", Arg::from(minutes_text(&times.overheads)))]));
        if form.ships.iter().map(|s| s.count).sum::<i64>() > 1 {
            let text = minutes_text(&times.surcharges);
            trade::quiet(ui, scheme, &tf("s_hr_u_zeiten_konvoi", &[("zeiten", Arg::from(text))]));
        }
    }
    ui.add_space(GAP);
    let reason = super::start_waits(&state.desk, Wait::Search).or_else(|| state.form.missing().map(t));
    let word = t("s_hr_u_suche_starten");
    let button = Button::new(&word, ButtonKind::Strong, scheme).icon("search").blocked(reason.as_deref());
    if ui.add(button).clicked() {
        let wish = state.form.wish();
        state.desk.start_search(wish);
    }
    if let Some(reason) = reason {
        trade::quiet(ui, scheme, &reason);
    }
}

/// The minutes per kind of place, in one line.
fn minutes_text(minutes: &Minutes) -> String {
    let of = |code: &str, value: Option<i64>| {
        let time = super::or_unknown(value, |minutes| formats::duration(minutes as f64 * 60.0));
        format!("{} {time}", texts::kind(code))
    };
    [
        of("SPACE_STATION", minutes.station),
        of("CITY", minutes.city),
        of("OUTPOST", minutes.outpost),
        of("OTHER", minutes.other),
    ]
    .join(" · ")
}

fn more(n: usize) -> String {
    tf("s_mlg_mehr", &[("n", Arg::from(n))])
}

/// A field with a list below it; gives the entry picked.
fn suggest(
    ui: &mut Ui,
    scheme: &Scheme,
    id: &str,
    hint: &str,
    text: &mut String,
    entries: &[String],
    waiting: bool,
) -> Option<usize> {
    let width = ui.available_width() - layout::SAFETY;
    widgets::SuggestField::new(id, hint, scheme, &more).width(width).attention(waiting).show(ui, text, entries).picked
}

fn convoy(ui: &mut Ui, scheme: &Scheme, form: &mut Form, catalog: &Catalog) {
    let labels: Vec<String> = catalog.ships.iter().map(|s| format!("{} · {}", s.name, scu(s.scu))).collect();
    let hint = t("s_hr_u_schiff_platz");
    let waiting = form.ships.is_empty();
    if let Some(at) = suggest(ui, scheme, "basetool-routen-schiff", &hint, &mut form.ship_text, &labels, waiting)
        && let Some(ship) = catalog.ships.get(at)
    {
        form.ship_text.clear();
        match form.ships.iter_mut().find(|p| p.bt == ship.bt) {
            Some(pick) => pick.count = (pick.count + 1).min(wish::SHIPS_MAX),
            None => form.ships.push(Pick { bt: ship.bt.clone(), count: 1, drive: None }),
        }
    }
    let mut gone = None;
    for (n, pick) in form.ships.iter_mut().enumerate() {
        let Some(ship) = catalog.ship(&pick.bt) else {
            gone = Some(n);
            continue;
        };
        ui.push_id(&ship.bt, |ui| {
            ui.horizontal_wrapped(|row| {
                super::named_link(row, super::SHIP, &ship.name, true);
                trade::quiet(row, scheme, &scu(ship.scu));
                widgets::number_field(row, scheme, &pick.bt, &mut pick.count, 1..=wish::SHIPS_MAX, "");
                if widgets::icon_button(row, scheme, "x", &t("s_hr_u_schiff_weg")).clicked() {
                    gone = Some(n);
                }
            });
            drive(ui, pick, ship.drive.as_deref(), catalog);
        });
    }
    if let Some(n) = gone {
        form.ships.remove(n);
    }
}

/// The quantum drive of a ship: its own, or one of the same size.
fn drive(ui: &mut Ui, pick: &mut Pick, own: Option<&str>, catalog: &Catalog) {
    let size = own.and_then(|bt| catalog.drives.iter().find(|d| d.bt == bt)).map(|d| d.size);
    let own_text = match own.and_then(|bt| catalog.name_of(bt)) {
        Some(drive) => tf("s_hr_u_antrieb_eigen", &[("antrieb", Arg::from(drive))]),
        None => t("s_hr_u_antrieb_ohne"),
    };
    let text = |bt: &str| catalog.name_of(bt).unwrap_or_default().to_string();
    let shown = pick.drive.as_deref().map_or(own_text.clone(), text);
    let label = t("s_hr_u_antrieb");
    ui.horizontal(|row| {
        row.label(&label);
        crate::settings::choice_box(row, "antrieb", &label, &shown, |list| {
            list.selectable_value(&mut pick.drive, None, own_text.as_str());
            for drive in catalog.drives.iter().filter(|d| size.is_none_or(|s| s == d.size)) {
                let entry = [drive.name.as_str(), drive.class.as_str(), drive.grade.as_str()];
                let entry: Vec<&str> = entry.into_iter().filter(|part| !part.is_empty()).collect();
                list.selectable_value(&mut pick.drive, Some(drive.bt.clone()), entry.join(" · "));
            }
        });
    });
}

/// The terminals as a list writes them: name, place, star system.
pub(super) fn terminal_labels(catalog: &Catalog) -> Vec<String> {
    catalog
        .terminals
        .iter()
        .map(|terminal| {
            let system = terminal.system.as_deref().map_or("", |bt| catalog.system_name(bt));
            let mut label = terminal.name.clone();
            for part in [terminal.place.as_str(), system] {
                if !part.is_empty() && part != terminal.name {
                    label = format!("{label} · {part}");
                }
            }
            label
        })
        .collect()
}

fn place_field(
    ui: &mut Ui,
    scheme: &Scheme,
    id: &str,
    words: (&str, &str),
    place: &mut Place,
    lists: (&[String], &Arc<Catalog>),
) {
    ui.label(RichText::new(t(words.0)).strong());
    let before = place.text.clone();
    let picked = suggest(ui, scheme, id, &t(words.1), &mut place.text, lists.0, false);
    if let Some(terminal) = picked.and_then(|at| lists.1.terminals.get(at)) {
        *place = Place { text: terminal.name.clone(), bt: Some(terminal.bt.clone()) };
    } else if place.text != before {
        // What is typed over a pick is no terminal of the list any more.
        place.bt = None;
    }
}

fn ends(ui: &mut Ui, scheme: &Scheme, form: &mut Form, catalog: &Arc<Catalog>) {
    let labels = terminal_labels(catalog);
    let mut round = usize::from(form.round);
    let words = [t("s_rt_offen"), t("s_rt_rund")];
    trade::toggle_pair(ui, scheme, [&words[0], &words[1]], &mut round);
    form.round = round == 1;
    ui.add_space(4.0);
    let hint = "s_hr_u_ort_platz";
    let count = if form.round { 1 } else { 2 };
    layout::columns_or_stack(ui, 240.0, count, |ui, i| {
        if i == 0 {
            place_field(
                ui,
                scheme,
                "basetool-routen-start",
                ("s_hr_u_start", hint),
                &mut form.start,
                (&labels, catalog),
            );
        } else {
            place_field(ui, scheme, "basetool-routen-ziel", ("s_hr_u_ziel", hint), &mut form.end, (&labels, catalog));
        }
    });
}

/// What the route is best at, and the limit that belongs to it.
fn aim(ui: &mut Ui, scheme: &Scheme, form: &mut Form) {
    crate::routes_page::group_title(ui, scheme, &t("s_hr_u_ziel_art"));
    let words = [t("s_hr_u_z_auto"), t("s_hr_u_z_stunde"), t("s_hr_u_z_gewinn"), t("s_hr_u_z_schnell")];
    let refs: Vec<&str> = words.iter().map(String::as_str).collect();
    one_of(ui, scheme, &refs, &mut form.objective);
    let field = match form.objective {
        2 => Some(("s_hr_u_zeitgrenze", "s_hr_u_ohne_grenze", &mut form.minutes)),
        3 => Some(("s_hr_u_mindestgewinn", "s_hr_u_betrag", &mut form.profit)),
        _ => None,
    };
    if let Some((label, hint, text)) = field {
        ui.add_space(4.0);
        ui.label(t(label));
        ui.add(widgets::text_field(text, &t(hint), scheme).desired_width(ui.available_width().min(240.0)));
    }
}

/// Buttons of which one is on.
fn one_of(ui: &mut Ui, scheme: &Scheme, words: &[&str], chosen: &mut usize) {
    ui.horizontal_wrapped(|row| {
        for (n, word) in words.iter().enumerate() {
            let kind = if *chosen == n { ButtonKind::Strong } else { ButtonKind::Normal };
            if row.add(Button::new(word, kind, scheme)).clicked() {
                *chosen = n;
            }
        }
    });
}

/// Buttons of which any number is on; none narrows nothing.
fn any_of<T: Clone + PartialEq>(ui: &mut Ui, scheme: &Scheme, all: &[(T, String)], chosen: &mut Vec<T>) {
    ui.horizontal_wrapped(|row| {
        for (value, word) in all {
            let on = chosen.contains(value);
            let kind = if on { ButtonKind::Strong } else { ButtonKind::Normal };
            if row.add(Button::new(word, kind, scheme)).clicked() {
                if on {
                    chosen.retain(|v| v != value);
                } else {
                    chosen.push(value.clone());
                }
            }
        }
    });
}

fn numbers(ui: &mut Ui, scheme: &Scheme, form: &mut Form) {
    layout::columns_or_stack(ui, 200.0, 4, |ui, i| {
        let width = ui.available_width() - layout::SAFETY;
        match i {
            0 => {
                ui.label(t("s_hr_u_stopps"));
                let range = STOPS_MIN..=wish::STOPS_MAX;
                widgets::number_field(ui, scheme, "basetool-routen-stopps", &mut form.stops, range, "");
            }
            1 => {
                ui.label(t("s_hr_u_laeufe")).on_hover_text(t("s_hr_u_laeufe_tip"));
                let range = 1..=wish::RUNS_MAX;
                widgets::number_field(ui, scheme, "basetool-routen-laeufe", &mut form.runs, range, "");
            }
            2 => {
                ui.label(t("s_hr_u_geld"));
                ui.add(widgets::text_field(&mut form.money, &t("s_hr_u_ohne_grenze"), scheme).desired_width(width));
            }
            _ => {
                ui.label(t("s_hr_u_frei"));
                ui.add(widgets::text_field(&mut form.reserved, &t("s_hr_u_nichts_frei"), scheme).desired_width(width));
            }
        }
    });
}

/// Things picked from a list, each with a button that takes it away again.
fn picks(ui: &mut Ui, scheme: &Scheme, catalog: &Catalog, chosen: &mut Vec<String>) {
    let mut gone = None;
    ui.horizontal_wrapped(|row| {
        for (n, bt) in chosen.iter().enumerate() {
            let word = catalog.name_of(bt).map_or_else(|| t("s_hr_unbekannt"), str::to_string);
            let spoken = tf("s_hr_u_entfernen", &[("was", Arg::from(word.as_str()))]);
            if row.add(Button::new(&word, ButtonKind::Normal, scheme).icon("x").spoken(&spoken)).clicked() {
                gone = Some(n);
            }
        }
    });
    if let Some(n) = gone {
        chosen.remove(n);
    }
}

/// A field whose picks are collected below it.
#[allow(clippy::too_many_arguments)]
fn pick_field(
    ui: &mut Ui,
    scheme: &Scheme,
    id: &str,
    words: (&str, &str),
    text: &mut String,
    chosen: &mut Vec<String>,
    labels: &[String],
    catalog: &Catalog,
    bt_of: impl Fn(usize) -> Option<String>,
) {
    ui.label(t(words.0));
    if let Some(bt) = suggest(ui, scheme, id, &t(words.1), text, labels, false).and_then(bt_of) {
        text.clear();
        if !chosen.contains(&bt) {
            chosen.push(bt);
        }
    }
    picks(ui, scheme, catalog, chosen);
}

/// A limit chosen from a list, "any" first.
fn limit(
    ui: &mut Ui,
    id: &str,
    key: &str,
    value: &mut Option<i64>,
    values: impl Iterator<Item = i64>,
    text: impl Fn(i64) -> String,
) {
    let label = t(key);
    ui.label(&label);
    let any = t("s_hr_u_egal");
    let shown = value.map_or(any.clone(), &text);
    crate::settings::choice_box(ui, id, &label, &shown, |list| {
        list.selectable_value(value, None, any.as_str());
        for v in values {
            list.selectable_value(value, Some(v), text(v));
        }
    });
}

fn filters(ui: &mut Ui, scheme: &Scheme, form: &mut Form, catalog: &Catalog) {
    let title = |ui: &mut Ui, key: &str| {
        ui.add_space(4.0);
        crate::routes_page::group_title(ui, scheme, &t(key));
    };
    let systems: Vec<(String, String)> = catalog.systems.iter().map(|s| (s.bt.clone(), s.name.clone())).collect();
    title(ui, "s_hr_u_f_systeme");
    any_of(ui, scheme, &systems, &mut form.systems);
    title(ui, "s_hr_u_f_orte");
    let kinds: Vec<(String, String)> = KINDS.iter().map(|k| ((*k).to_string(), texts::kind(k))).collect();
    any_of(ui, scheme, &kinds, &mut form.kinds);
    title(ui, "s_hr_u_f_laden");
    let loading: Vec<(String, String)> = LOADING.iter().map(|k| ((*k).to_string(), texts::loading(k))).collect();
    any_of(ui, scheme, &loading, &mut form.loading);
    title(ui, "s_hr_u_f_ueberwachung");
    let words = [t("s_hr_u_egal"), t("s_hr_u_ueberwacht"), t("s_hr_u_unueberwacht")];
    let refs: Vec<&str> = words.iter().map(String::as_str).collect();
    one_of(ui, scheme, &refs, &mut form.monitoring);
    ui.add_space(4.0);
    widgets::switch_row(ui, scheme, &t("s_hr_u_f_tanken"), &mut form.refuelling);
    widgets::switch_row(ui, scheme, &t("s_hr_u_f_waffenruhe"), &mut form.armistice);

    title(ui, "s_hr_u_f_terminals");
    let terminals = terminal_labels(catalog);
    let terminal = |at: usize| catalog.terminals.get(at).map(|t| t.bt.clone());
    let place = "s_hr_u_ort_platz";
    layout::columns_or_stack(ui, 240.0, 2, |ui, i| {
        let (id, key, text, chosen) = if i == 0 {
            ("basetool-routen-muss", "s_hr_u_f_muss", &mut form.forced_text, &mut form.forced)
        } else {
            ("basetool-routen-nicht", "s_hr_u_f_nicht", &mut form.excluded_text, &mut form.excluded)
        };
        pick_field(ui, scheme, id, (key, place), text, chosen, &terminals, catalog, terminal);
    });

    title(ui, "s_hr_u_f_waren");
    let categories: Vec<(String, String)> = catalog.categories.iter().map(|c| (c.bt.clone(), c.name.clone())).collect();
    any_of(ui, scheme, &categories, &mut form.categories);
    let goods: Vec<String> = catalog.commodities.iter().map(|c| c.name.clone()).collect();
    let good = |at: usize| catalog.commodities.get(at).map(|c| c.bt.clone());
    let place = "s_hr_u_ware_platz";
    layout::columns_or_stack(ui, 240.0, 2, |ui, i| {
        let (id, key, text, chosen) = if i == 0 {
            ("basetool-routen-ware", "s_hr_u_f_nur_waren", &mut form.goods_text, &mut form.goods)
        } else {
            let (text, chosen) = (&mut form.goods_excluded_text, &mut form.goods_excluded);
            ("basetool-routen-ware-nicht", "s_hr_u_f_ohne_waren", text, chosen)
        };
        pick_field(ui, scheme, id, (key, place), text, chosen, &goods, catalog, good);
    });
    widgets::switch_row(ui, scheme, &t("s_hr_u_f_illegal"), &mut form.illegal);
    widgets::switch_row(ui, scheme, &t("s_hr_u_f_warnung"), &mut form.warnings);
    widgets::switch_row(ui, scheme, &t("s_hr_u_f_wahrscheinlich"), &mut form.probable);

    title(ui, "s_hr_u_f_meldungen");
    let halves = |v: i64| tf("s_hr_u_hoechstens", &[("n", Arg::from(formats::fixed(current(), v as f64 / 2.0, 1)))]);
    layout::columns_or_stack(ui, 180.0, 3, |ui, i| match i {
        0 => limit(ui, "basetool-routen-gefahr", "s_hr_u_f_gefahr", &mut form.danger, RATING_HALVES, halves),
        1 => limit(ui, "basetool-routen-bugs", "s_hr_u_f_bugs", &mut form.bugs, RATING_HALVES, halves),
        _ => {
            let text = |v: i64| tf("s_hr_u_mindestens", &[("n", Arg::from(formats::percent(v as f64)))]);
            let values = (10..=90).step_by(10);
            limit(ui, "basetool-routen-verlass", "s_hr_u_f_verlass", &mut form.availability, values, text);
        }
    });

    title(ui, "s_hr_u_f_meiden");
    any_of(ui, scheme, &systems, &mut form.avoided_systems);
    let connections: Vec<([String; 2], String)> = catalog
        .connections
        .iter()
        .map(|c| {
            let [a, b] = &c.systems;
            (c.systems.clone(), format!("{} – {}", catalog.system_name(a), catalog.system_name(b)))
        })
        .collect();
    any_of(ui, scheme, &connections, &mut form.avoided_connections);
}
