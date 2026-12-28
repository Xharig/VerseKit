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

//! The trade routes of the Basetool on the page "Routen": the second calculation beside the one of VerseKit. The
//! page shows one of the two, never both and never mixed; every figure here is the one of the Basetool.
//!
//! The choice between the two is there only once the Basetool offered the area to this member and answered for it
//! ([`BasetoolRoutes::follow`]). Until then nothing is said about it. Nothing is computed over there by itself: a
//! search starts with a click, and what runs is only asked about.

mod flight;
mod form;
mod ratings;
mod results;
mod saved;
#[cfg(test)]
pub(crate) mod tests;

use std::collections::HashMap;

use egui::{RichText, Ui};
use versekit_core::basetool::sync::{Job, SyncHandle};
use versekit_core::basetool::trade_routes::desk::{Desk, Part, Reply, Wait};
use versekit_core::basetool::trade_routes::model::{Duration, Side};
use versekit_core::basetool::trade_routes::texts;
use versekit_core::basetool::trade_routes::write::{Write, check_label};
use versekit_core::formats;
use versekit_core::language::{Arg, current, t, tf};
use versekit_core::theme::Scheme;

use crate::links::Kind;
use crate::widgets::{self, Button, ButtonKind};
use crate::{color, layout, trade};

/// Where the names of this area may lead.
const STATION: &[Kind] = &[Kind::Station];
const GOOD: &[Kind] = &[Kind::Ore, Kind::Good];
const SHIP: &[Kind] = &[Kind::Ship];

/// A question before something is deleted or ended.
struct Ask {
    title: &'static str,
    text: String,
    write: Write,
}

/// What a name is typed for. ⚠ Holds the words of the member: no `Debug`.
struct Naming {
    /// The route of the job shown that is saved; without it the saved route `target` gets another name.
    route: Option<i64>,
    /// The saved route that is named anew or replaced.
    target: Option<String>,
    name: String,
    note: String,
}

/// What the page holds of the Basetool's calculation.
#[derive(Default)]
pub struct BasetoolRoutes {
    sync: Option<SyncHandle>,
    desk: Desk,
    /// The desk was opened for the connection there is.
    open: bool,
    job: Option<Job<Reply>>,
    /// The one question about the rights of the connection, where no sync asks it.
    rights: Option<Job<()>>,
    rights_asked: bool,
    /// The member chose the calculation of the Basetool.
    chosen: bool,
    tab: usize,
    form: form::Form,
    ask: Option<Ask>,
    naming: Option<Naming>,
    /// The share code typed; it goes out in a body only.
    code: String,
    /// Quantity and price typed for a loading job, by its id.
    actual: HashMap<String, (String, String)>,
    report: ratings::Draft,
    last_frame: Option<u64>,
}

impl BasetoolRoutes {
    /// Another connection: nothing of the one before stays.
    pub fn connect(&mut self, sync: Option<SyncHandle>) {
        *self = BasetoolRoutes { sync, ..BasetoolRoutes::default() };
    }

    /// Takes answers over and sends what is due; every frame of the page does it, whichever calculation shows.
    /// Gives whether the choice between the two is there.
    pub fn follow(&mut self, ctx: &egui::Context) -> bool {
        let now = trade::now();
        let frame = ctx.cumulative_frame_nr();
        let entered = self.last_frame.is_none_or(|last| frame > last + 1);
        self.last_frame = Some(frame);
        if let Some(sync) = self.sync.as_ref().filter(|sync| !self.rights_asked && sync.trade_rights_open()) {
            self.rights_asked = true;
            // The rights come with the token; what the answer itself says is of no interest here.
            self.rights = Some(sync.job(|conn| drop(conn.service_document())));
        }
        if self.rights.as_mut().is_some_and(|job| job.poll().is_some() || job.lost()) {
            self.rights = None;
        } else if self.rights.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        let access = self.sync.as_ref().and_then(SyncHandle::trade_routes);
        match access {
            None if self.open => {
                self.desk.close();
                self.forget();
                self.open = false;
            }
            None => {}
            Some(access) if !self.open || access != self.desk.access() => {
                if self.open {
                    self.desk.close();
                    self.forget();
                }
                self.desk.open(access, now);
                self.desk.restore(self.sync.as_ref().and_then(SyncHandle::open_routes));
                self.open = true;
                self.look();
            }
            Some(access) if entered => {
                self.desk.open(access, now);
                self.look();
            }
            Some(_) => {}
        }
        if let Some(job) = self.job.as_mut() {
            if let Some(reply) = job.poll() {
                self.job = None;
                self.desk.take(reply, now);
            } else if job.lost() {
                self.job = None;
                self.desk.lost();
            }
        }
        if self.open
            && let Some(sync) = &self.sync
        {
            let task = if self.job.is_none() { self.desk.next(now) } else { None };
            // What goes out is kept before it does: an end of the program in between leaves its outcome open.
            if let Some(open) = self.desk.to_keep() {
                sync.keep_open_routes(open);
            }
            if let Some(task) = task {
                self.job = Some(sync.job(move |conn| task.run(conn)));
            }
        }
        if self.job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        } else if let Some(wait) = self.desk.due_in(now) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait.clamp(0.05, 60.0)));
        }
        self.open && self.desk.visible()
    }

    /// Fills the page for a picture, step by step: a search, a saved route, a flight; then shows a part of it. Only
    /// for a made-up Basetool. Gives whether everything is there.
    pub(crate) fn fill(&mut self, part: usize) -> bool {
        self.chosen = true;
        self.tab = part;
        let waits = self.job.is_some() || self.desk.busy() || self.desk.search().is_some_and(|j| j.running());
        if !self.active() || waits {
            return false;
        }
        if self.desk.search().is_none() {
            let Some(ship) = self.desk.catalog().and_then(|c| c.ships.first()).map(|s| s.bt.clone()) else {
                return false;
            };
            self.form.add_ship(&ship);
            self.desk.start_search(self.form.wish());
        } else if self.desk.saved().is_none() {
            self.desk.look(Part::Saved);
        } else if self.desk.saved().is_some_and(<[_]>::is_empty) {
            self.desk.save(0, "Abendrunde", "");
        } else if self.desk.flight().is_none() {
            self.desk.look(Part::Flight);
        } else if self.desk.flight().is_some_and(|(flight, _)| flight.is_none()) {
            self.desk.fly(0);
        } else if self.desk.ratings().is_none() {
            self.desk.look(Part::Ratings);
        } else {
            return true;
        }
        false
    }

    /// The connection is gone: what was typed with its data goes too.
    fn forget(&mut self) {
        self.form = form::Form::default();
        (self.ask, self.naming) = (None, None);
        self.code.clear();
        self.actual.clear();
        self.report = ratings::Draft::default();
        self.tab = 0;
    }

    /// Whether the calculation of the Basetool is the one shown.
    pub fn active(&self) -> bool {
        self.chosen && self.open && self.desk.visible()
    }

    /// Chooses the calculation that is shown.
    pub fn choose(&mut self, basetool: bool) {
        self.chosen = basetool;
        self.look();
    }

    /// Is something of the search filled in that "Reset" would undo?
    pub fn is_narrowed(&self) -> bool {
        self.form.is_narrowed()
    }

    pub fn reset(&mut self) {
        self.form = form::Form::default();
    }

    /// The parts this connection may use.
    fn parts(&self) -> Vec<(Part, &'static str)> {
        let access = self.desk.access();
        let mut parts = vec![(Part::Search, "s_hr_u_suchen")];
        if access.saved {
            parts.push((Part::Saved, "s_hr_u_gespeichert"));
        }
        if access.fly {
            parts.push((Part::Flight, "s_hr_u_flug"));
        }
        if access.ratings {
            parts.push((Part::Ratings, "s_hr_u_meldungen"));
        }
        parts
    }

    fn part(&self) -> Part {
        let parts = self.parts();
        parts.get(self.tab).unwrap_or(&parts[0]).0
    }

    /// Asks for what the part in front shows.
    fn look(&mut self) {
        if self.chosen {
            let part = self.part();
            self.desk.look(part);
        }
    }

    fn go_to(&mut self, part: Part) {
        if let Some(at) = self.parts().iter().position(|(p, _)| *p == part) {
            self.tab = at;
            self.look();
        }
    }
}

/// The choice between the two calculations.
pub fn source_choice(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    let words = [t("s_hr_u_quelle_versekit"), t("s_hr_u_quelle_basetool")];
    let mut chosen = usize::from(state.chosen);
    if trade::toggle_pair(ui, scheme, [&words[0], &words[1]], &mut chosen) {
        state.choose(chosen == 1);
    }
}

/// The calculation of the Basetool.
pub fn show(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    trade::quiet(ui, scheme, &t("s_hr_u_lead"));
    ui.add_space(layout::GAP);
    if state.desk.waits(trade::now()) {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
    }
    let parts = state.parts();
    let words: Vec<String> = parts.iter().map(|(_, key)| t(key)).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    state.tab = state.tab.min(parts.len() - 1);
    if widgets::tab_bar(ui, scheme, &words, &mut state.tab) {
        state.look();
    }
    ui.add_space(layout::GAP);
    match state.part() {
        Part::Search => {
            form::show(ui, scheme, state);
            ui.add_space(layout::GAP);
            results::show(ui, scheme, state);
        }
        Part::Saved => saved::show(ui, scheme, state),
        Part::Flight => flight::show(ui, scheme, state),
        Part::Ratings => ratings::show(ui, scheme, state),
    }
    ask_dialog(ui, scheme, state);
    naming_dialog(ui, scheme, state);
}

fn ask_dialog(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    let Some(ask) = &state.ask else { return };
    let answer = widgets::question_dialog(ui.ctx(), scheme, "basetool-routen-frage", &t(ask.title), &ask.text, true);
    if let Some(yes) = answer
        && let Some(ask) = state.ask.take()
        && yes
    {
        state.desk.write(ask.write);
    }
}

/// Name and note of a route: for saving one, for replacing a saved one, for naming one anew.
fn naming_dialog(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes) {
    let Some(mut naming) = state.naming.take() else { return };
    let saved = state.desk.saved().unwrap_or_default();
    let title = t(if naming.route.is_some() { "s_hr_u_speichern" } else { "s_hr_u_umbenennen" });
    let (done, beside) = widgets::dialog(ui.ctx(), scheme, "basetool-routen-name", |ui| {
        widgets::heading(ui, scheme, &title);
        ui.add_space(4.0);
        if naming.route.is_some() && !saved.is_empty() {
            let as_new = t("s_hr_u_als_neue");
            let chosen = saved.iter().find(|s| Some(&s.id) == naming.target.as_ref());
            let shown = chosen.map_or(as_new.clone(), |s| s.name.clone());
            ui.label(t("s_hr_u_wohin"));
            crate::settings::choice_box(ui, "basetool-routen-ziel", &t("s_hr_u_wohin"), &shown, |list| {
                list.selectable_value(&mut naming.target, None, &as_new);
                for route in saved {
                    list.selectable_value(&mut naming.target, Some(route.id.clone()), &route.name);
                }
            });
            ui.add_space(4.0);
        }
        let replaces = naming.route.is_some() && naming.target.is_some();
        if replaces {
            trade::quiet(ui, scheme, &t("s_hr_u_ersetzen_h"));
        } else {
            ui.label(t("s_hr_u_name"));
            let width = ui.available_width() - layout::SAFETY;
            let field = ui.add(widgets::text_field(&mut naming.name, &t("s_hr_u_name"), scheme).desired_width(width));
            if naming.name.is_empty() && ui.memory(|m| m.focused().is_none()) {
                field.request_focus();
            }
            ui.label(t("s_hr_u_notiz"));
            ui.add(widgets::text_area(&mut naming.note, &t("s_hr_u_notiz"), scheme).desired_width(width));
        }
        ui.add_space(8.0);
        let reason = if replaces { None } else { check_label(&naming.name, &naming.note).map(t) };
        let mut done = None;
        layout::columns_or_stack(ui, 140.0, 2, |ui, cell| {
            if cell == 0 {
                if ui.add(Button::new(&t("abbrechen"), ButtonKind::Normal, scheme).wide()).clicked() {
                    done = Some(false);
                }
            } else {
                let word = t(if replaces { "s_hr_u_ersetzen" } else { "s_hr_u_speichern" });
                let button = Button::new(&word, ButtonKind::Strong, scheme).wide().blocked(reason.as_deref());
                if ui.add(button).clicked() {
                    done = Some(true);
                }
            }
        });
        done
    });
    match done.or(beside.then_some(false)) {
        None => state.naming = Some(naming),
        Some(false) => {}
        Some(true) => named(state, naming),
    }
}

fn named(state: &mut BasetoolRoutes, naming: Naming) {
    let target =
        naming.target.and_then(|id| state.desk.saved().unwrap_or_default().iter().find(|s| s.id == id).cloned());
    match (naming.route, target) {
        (Some(route), None) => state.desk.save(route, &naming.name, &naming.note),
        (Some(route), Some(saved)) => {
            let Some(job) = state.desk.search().map(|j| j.id.clone()) else { return };
            state.desk.write(Write::Content { id: saved.id, job, route, version: saved.content_version });
        }
        (None, Some(saved)) => state.desk.write(Write::Label {
            id: saved.id,
            name: naming.name,
            note: naming.note,
            version: saved.label_version,
        }),
        (None, None) => {}
    }
}

// ------------------------------------------------------------ what every part draws

/// Text in the red of an error.
fn alarm(ui: &mut Ui, scheme: &Scheme, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).color(color(scheme.red_text()))).wrap());
}

/// The last refusal of a part, in words.
fn refusal(ui: &mut Ui, scheme: &Scheme, desk: &Desk, part: Part) {
    if let Some(refusal) = desk.refusal(part) {
        alarm(ui, scheme, &texts::refusal_text(refusal));
        ui.add_space(4.0);
    }
}

/// The button that asks for a part again.
fn reload(ui: &mut Ui, scheme: &Scheme, state: &mut BasetoolRoutes, part: Part) {
    let word = t("s_hr_u_neu_laden");
    let waits = waits(&state.desk, Wait::Read);
    if ui.add(Button::new(&word, ButtonKind::Normal, scheme).icon("rotate-cw").blocked(waits.as_deref())).clicked() {
        state.desk.reload(part);
    }
}

/// How long the Basetool takes no request of this kind, in words.
fn waits(desk: &Desk, kind: Wait) -> Option<String> {
    let left = desk.wait(kind, trade::now())?;
    let key = if kind == Wait::Search { "s_hr_u_warte" } else { "s_hr_u_warte_kurz" };
    Some(tf(key, &[("zeit", Arg::from(formats::duration(left.ceil())))]))
}

/// Why a button that writes waits: another write is out, or the Basetool takes none yet.
fn busy(desk: &Desk) -> Option<String> {
    if desk.writing() { Some(t("s_hr_u_moment")) } else { waits(desk, Wait::Write) }
}

/// Why a button that starts a computation waits.
fn start_waits(desk: &Desk, kind: Wait) -> Option<String> {
    if desk.starting() { Some(t("s_hr_u_moment")) } else { waits(desk, kind) }
}

/// The word for a side; what VerseKit does not know is called unknown.
fn side_word(side: Side, purchase: &str, sale: &str) -> String {
    t(match side {
        Side::Purchase => purchase,
        Side::Sale => sale,
        Side::Unknown => "s_hr_unbekannt",
    })
}

/// A name that leads to its page of VerseKit where there is one.
fn named_link(ui: &mut Ui, kinds: &[Kind], shown: &str, strong: bool) -> egui::Response {
    let text = if shown.is_empty() { t("s_hr_unbekannt") } else { shown.to_string() };
    let rich = if strong { RichText::new(text).strong() } else { RichText::new(text) };
    crate::links::name_link_text(ui, kinds, shown, rich, None)
}

/// The places of a way, each a link, with arrows between them.
fn way<'a>(ui: &mut Ui, places: impl Iterator<Item = &'a str>) {
    ui.horizontal_wrapped(|line| {
        for (n, place) in places.enumerate() {
            if n > 0 {
                line.label("→");
            }
            named_link(line, STATION, place, false);
        }
    });
}

/// Ship types with their number, each a link.
fn ships(ui: &mut Ui, scheme: &Scheme, desk: &Desk, all: &[(String, i64)]) {
    let Some(catalog) = desk.catalog() else { return };
    ui.horizontal_wrapped(|line| {
        trade::quiet(line, scheme, &t("s_hr_u_schiffe"));
        for (bt, count) in all {
            if *count > 1 {
                line.label(format!("{count} ×"));
            }
            named_link(line, SHIP, catalog.ship_name(bt), false);
        }
    });
}

/// A duration as the Basetool says it: an estimate is called one, an unknown one too.
fn duration_text(duration: &Duration) -> String {
    match duration.seconds {
        None => t("s_hr_unbekannt"),
        Some(seconds) if duration.estimated => {
            tf("s_hr_u_etwa", &[("zeit", Arg::from(formats::duration(seconds as f64)))])
        }
        Some(seconds) => formats::duration(seconds as f64),
    }
}

/// A figure in words; one the Basetool did not give is unknown, never 0.
fn or_unknown(value: Option<i64>, text: impl Fn(i64) -> String) -> String {
    value.map_or_else(|| t("s_hr_unbekannt"), text)
}

fn money(value: Option<i64>) -> String {
    or_unknown(value, |sum| formats::money(current(), sum as f64))
}

/// Money of the member itself: covered in the streamer mode.
fn own_money(value: Option<i64>) -> String {
    if versekit_core::streamer::active() { versekit_core::streamer::placeholder() } else { money(value) }
}

fn scu(value: Option<i64>) -> String {
    or_unknown(value, |amount| formats::quantity(current(), amount as f64, false))
}

fn count(value: Option<i64>) -> String {
    or_unknown(value, |n| formats::count(current(), n))
}

/// A wrapped row with fields and buttons: its first line is as tall as a button, so texts and fields stand in the
/// middle beside it instead of at its top.
fn button_row(ui: &mut Ui, scheme: &Scheme, add: impl FnOnce(&mut Ui)) {
    ui.scope(|ui| {
        let usual = ui.spacing().interact_size.y;
        ui.spacing_mut().interact_size.y = widgets::switch_row_height(ui, scheme);
        ui.horizontal_wrapped(|row| {
            row.spacing_mut().interact_size.y = usual;
            add(row);
        });
    });
}

/// How old something is; a time nobody knows is called unknown.
fn age(at: Option<f64>) -> String {
    at.map_or_else(|| t("s_hr_unbekannt"), |at| trade::age_text(Some((trade::now() - at).max(0.0))))
}

/// The number typed into a field: `None` for an empty one, `-1` for one that is no number.
fn typed(text: &str) -> Option<i64> {
    let text = text.trim();
    // Below nought is no quantity and no sum; it must not turn into nought in silence.
    (!text.is_empty()).then(|| if text.contains('-') { -1 } else { crate::routes_page::as_int(text, -1) })
}
