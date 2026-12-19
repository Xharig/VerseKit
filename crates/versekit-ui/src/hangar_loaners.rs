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

//! The part of the hangar page about the Basetool's loaners: the list with hide, show and location, and the two
//! offers about entries of Fleetview and Fleetyards files. Everything only with the switch
//! (`loaners::SETTING_LOANERS`) and the hangar area on; a loaner is changed and a ship removed only on a click.

use std::collections::BTreeMap;

use egui::{RichText, Ui};
use versekit_core::basetool::connection::new_idempotency_key;
use versekit_core::basetool::error::ApiError;
use versekit_core::basetool::loaners::{self, Granting, HeldLoaner, LoanerChange, SETTING_LOANERS};
use versekit_core::basetool::scopes::SETTING_SHIPS;
use versekit_core::basetool::ship_sync;
use versekit_core::basetool::sync::Job;
use versekit_core::jsonio::{Map, Value};
use versekit_core::language::{Arg, t, tf};
use versekit_core::theme::Scheme;

use crate::color;
use crate::layout::GAP;
use crate::stock_share::Link;
use crate::widgets::{self, ButtonKind};

/// Set once the member answered the offer about former loaners; it is not made again.
pub(crate) const SETTING_OFFERED: &str = "basetool_leih_angebot";

/// Whether the buttons that change a loaner (hide, show, place) are there. They are, since the Basetool releases
/// the writes (v1.30.0); each change goes out on a click of the member only.
const WRITES_OFFERED: bool = true;

/// The sentence of `key` with the ships `names` filled in: where the hangar knows one of them, each is a link.
fn named_sentence(ui: &mut Ui, scheme: &Scheme, key: &str, names: &[&str]) {
    use crate::links::{Kind, leads};
    if !names.iter().any(|name| leads(ui.ctx(), Kind::Ship, name)) {
        ui.label(RichText::new(tf(key, &[("namen", Arg::from(names.join(", ")))])).color(color(scheme.gold)));
        return;
    }
    const HERE: &str = "\u{1}";
    let sentence = tf(key, &[("namen", Arg::from(HERE))]);
    let (before, after) = sentence.split_once(HERE).unwrap_or((sentence.as_str(), ""));
    let gold = color(scheme.gold);
    ui.horizontal_wrapped(|line| {
        line.spacing_mut().item_spacing.x = 0.0;
        line.label(RichText::new(before).color(gold));
        for (n, name) in names.iter().enumerate() {
            if n > 0 {
                line.label(RichText::new(", ").color(gold));
            }
            crate::links::name_link_text(line, &[Kind::Ship], name, RichText::new(*name), Some(gold));
        }
        line.label(RichText::new(after).color(gold));
    });
}

#[cfg(test)]
thread_local! {
    /// A test that clicks the write buttons switches them on for its own thread.
    pub(crate) static WRITES_IN_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn writes_offered() -> bool {
    #[cfg(test)]
    if WRITES_IN_TEST.with(std::cell::Cell::get) {
        return true;
    }
    WRITES_OFFERED
}

/// A change on its way or one that can be sent again under its key.
#[derive(Clone)]
struct Sending {
    loaner: Value,
    change: LoanerChange,
    key: String,
}

/// What a click asks for.
enum Act {
    Send(Value, LoanerChange),
    Again,
    Edit(String, String),
    EndEdit,
    ShowHidden(bool),
    Remove(Vec<usize>),
    KeepFile,
    KeepFormer,
}

#[derive(Default)]
pub(crate) struct LoanerPart {
    held: Vec<HeldLoaner>,
    /// What the Basetool says about the types of the entries (`loaners::type_concepts`).
    concepts: BTreeMap<String, bool>,
    /// The filter: 0 all, 1 the own ships, 2 the loaners.
    filter: usize,
    seen: Option<u64>,
    on: bool,
    show_hidden: bool,
    /// The loaner whose location is being typed, and the text.
    edit: Option<(String, String)>,
    job: Option<Job<Result<Option<String>, ApiError>>>,
    sending: Option<Sending>,
    message: Option<String>,
    /// Set by an import: the entries of its files are to be held against the matrix.
    imported: bool,
    matrix_job: Option<Job<Result<Vec<Granting>, ApiError>>>,
    /// `possibleLoaners`, read once per session.
    matrix: Option<Vec<Granting>>,
    offered: bool,
}

impl LoanerPart {
    /// After an import: the next frame asks which of the entries read from a file are loaners.
    pub(crate) fn after_import(&mut self) {
        self.imported = true;
    }

    /// Reads the loaners again after entering the page and after every pass of the sync, and takes in what the jobs
    /// answered.
    pub(crate) fn follow(&mut self, link: Option<&Link>, entered: bool) {
        let on = |link: &&Link| {
            link.sync.area_visible(SETTING_SHIPS) && link.sync.paths().setting_bool(SETTING_LOANERS, true)
        };
        let Some(link) = link.filter(on) else {
            *self = LoanerPart { matrix: self.matrix.take(), ..LoanerPart::default() };
            return;
        };
        self.on = true;
        self.offered = link.sync.paths().setting_bool(SETTING_OFFERED, false);
        let pass = link.sync.status().generation();
        if entered || self.seen != Some(pass) {
            self.seen = Some(pass);
            let state = link.sync.state().unwrap_or_default();
            self.held = loaners::held_in(&state, true);
            self.concepts = loaners::type_concepts(&state);
        }
        if let Some(job) = self.job.as_mut() {
            if let Some(answer) = job.poll() {
                self.job = None;
                match answer {
                    Ok(None) => {
                        self.sending = None;
                        self.edit = None;
                        self.message = None;
                        link.sync.request_now();
                    }
                    Ok(Some(reason)) => {
                        self.sending = None;
                        self.message = Some(tf("s_hg_leih_abgelehnt", &[("grund", Arg::from(reason))]));
                        link.sync.request_now();
                    }
                    // The same set may go again under its key.
                    Err(error) => {
                        self.message = Some(tf("s_hg_leih_fehler", &[("grund", Arg::from(error.code))]));
                    }
                }
            } else if job.lost() {
                self.job = None;
            }
        }
        if self.imported && self.matrix.is_none() && self.matrix_job.is_none() {
            self.matrix_job = Some(link.sync.job(|conn| loaners::read_matrix(conn).map(|m| m.possible)));
        }
        if let Some(job) = self.matrix_job.as_mut() {
            if let Some(answer) = job.poll() {
                self.matrix_job = None;
                match answer {
                    Ok(possible) => self.matrix = Some(possible),
                    Err(_) => self.imported = false,
                }
            } else if job.lost() {
                self.matrix_job = None;
                self.imported = false;
            }
        }
    }

    /// Whether the Basetool calls the type of this entry a concept ship; `None` where it says nothing.
    pub(crate) fn concept(&self, entry: &Map) -> Option<bool> {
        if self.concepts.is_empty() {
            return None;
        }
        self.concepts.get(&ship_sync::external_id(entry)).copied()
    }

    /// The filter "All · Ships · Loaners", there once the member holds a loaner. Gives whether the own ships and
    /// whether the loaners show.
    pub(crate) fn filter(&mut self, ui: &mut Ui, scheme: &Scheme) -> (bool, bool) {
        if self.held.is_empty() {
            return (true, true);
        }
        let names = [t("s_hg_leih_filter_alle"), t("s_hg_leih_filter_schiffe"), t("s_hg_leih_filter_leih")];
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        widgets::tab_bar(ui, scheme, &names, &mut self.filter);
        ui.add_space(GAP);
        (self.filter != 2, self.filter != 1)
    }

    #[cfg(test)]
    pub(crate) fn choose(&mut self, filter: usize) {
        self.filter = filter;
    }

    #[cfg(test)]
    pub(crate) fn say_concept(&mut self, entry: &Map) {
        self.concepts.insert(ship_sync::external_id(entry), true);
    }

    fn send(&mut self, link: &Link, sending: Sending) {
        self.message = None;
        let wanted = sending.clone();
        self.sending = Some(sending);
        self.job = Some(link.sync.job(move |conn| loaners::change(conn, &wanted.loaner, &wanted.change, &wanted.key)));
    }

    /// Draws the part below the own ships and gives the places of the hangar entries the member asked to remove.
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        scheme: &Scheme,
        link: Option<&Link>,
        ships: &[&Map],
        listed: bool,
    ) -> Vec<usize> {
        let (Some(link), true) = (link, self.on) else { return Vec::new() };
        let mut acts: Vec<Act> = Vec::new();
        self.offers(ui, scheme, ships, &mut acts);
        if listed {
            self.list(ui, scheme, &mut acts);
        }
        let mut remove = Vec::new();
        for act in acts {
            match act {
                Act::Send(loaner, change) if self.job.is_none() => {
                    self.send(link, Sending { loaner, change, key: new_idempotency_key() });
                }
                Act::Send(..) => {}
                Act::Again => {
                    if let (None, Some(sending)) = (&self.job, self.sending.clone()) {
                        self.send(link, sending);
                    }
                }
                Act::Edit(id, text) => self.edit = Some((id, text)),
                Act::EndEdit => self.edit = None,
                Act::ShowHidden(on) => self.show_hidden = on,
                Act::Remove(places) => {
                    self.imported = false;
                    link.sync.set_setting(SETTING_OFFERED, Value::Bool(true));
                    remove = places;
                }
                Act::KeepFile => self.imported = false,
                Act::KeepFormer => {
                    link.sync.set_setting(SETTING_OFFERED, Value::Bool(true));
                    self.offered = true;
                }
            }
        }
        if self.job.is_some() || self.matrix_job.is_some() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }
        remove
    }

    /// The two offers: loaner entries of a file just imported, else once the ships of such files that are former
    /// loaners.
    fn offers(&self, ui: &mut Ui, scheme: &Scheme, ships: &[&Map], acts: &mut Vec<Act>) {
        let from_import = match (&self.matrix, self.imported) {
            (Some(possible), true) => loaners::file_loaners(ships, possible),
            _ => Vec::new(),
        };
        let (places, title, keep) = if !from_import.is_empty() {
            (from_import, "s_hg_leih_datei", Act::KeepFile)
        } else if !self.offered {
            (loaners::former_loaners(ships, &self.held), "s_hg_leih_ehemalig", Act::KeepFormer)
        } else {
            return;
        };
        if places.is_empty() {
            return;
        }
        let names: Vec<&str> = places.iter().map(|&i| versekit_core::hangar::field_text(ships[i], "name")).collect();
        named_sentence(ui, scheme, title, &names);
        let mut keep = Some(keep);
        ui.horizontal_wrapped(|line| {
            let word = t("s_hg_leih_entfernen");
            if line.add(widgets::Button::new(&word, ButtonKind::Normal, scheme)).clicked() {
                acts.push(Act::Remove(places.clone()));
            }
            let word = t("s_hg_leih_behalten");
            if line.add(widgets::Button::new(&word, ButtonKind::Normal, scheme)).clicked() {
                acts.extend(keep.take());
            }
        });
        ui.add_space(GAP);
    }

    fn list(&mut self, ui: &mut Ui, scheme: &Scheme, acts: &mut Vec<Act>) {
        let hidden = self.held.iter().filter(|l| l.hidden).count();
        if self.held.is_empty() {
            return;
        }
        let count = self.held.len() - hidden;
        widgets::heading(ui, scheme, &tf("s_hg_leih_titel", &[("n", Arg::from(count))]));
        ui.label(RichText::new(t("s_hg_leih_hinweis")).small().color(color(scheme.sub)));
        if hidden > 0 {
            let mut on = self.show_hidden;
            if ui.checkbox(&mut on, tf("s_hg_leih_versteckte", &[("n", Arg::from(hidden))])).changed() {
                acts.push(Act::ShowHidden(on));
            }
        }
        if let Some(message) = &self.message {
            ui.label(RichText::new(message).color(color(scheme.red_text())));
            if self.sending.is_some() {
                let word = t("s_hg_leih_nochmal");
                if ui.add(widgets::Button::new(&word, ButtonKind::Normal, scheme)).clicked() {
                    acts.push(Act::Again);
                }
            }
        }
        ui.add_space(4.0);
        let busy = self.job.is_some().then(|| t("s_hg_leih_sendet"));
        for loaner in self.held.iter().filter(|l| self.show_hidden || !l.hidden) {
            ui.push_id(&loaner.id, |ui| {
                crate::links::name_link_text(
                    ui,
                    &[crate::links::Kind::Ship],
                    &loaner.name,
                    RichText::new(&loaner.name).strong(),
                    None,
                );
                let mut line = Vec::new();
                if !loaner.granted_by.is_empty() {
                    line.push(tf("s_hg_leih_fuer", &[("namen", Arg::from(loaner.granted_by.join(", ")))]));
                }
                if !loaner.location.is_empty() {
                    line.push(tf("s_hg_leih_ort", &[("ort", Arg::from(loaner.location.as_str()))]));
                }
                if loaner.hidden {
                    line.push(t("s_hg_leih_versteckt"));
                }
                if !line.is_empty() {
                    ui.label(RichText::new(line.join(" · ")).small().color(color(scheme.sub)));
                }
                // Changing a loaner (hide, show, place): only by a click of the member, never by a rule.
                if writes_offered() {
                    ui.horizontal_wrapped(|row| {
                        let button = |row: &mut Ui, key: &str| {
                            let word = t(key);
                            let button =
                                widgets::Button::new(&word, ButtonKind::Normal, scheme).blocked(busy.as_deref());
                            row.add(button).clicked() && busy.is_none()
                        };
                        let (key, change) = match loaner.hidden {
                            true => ("s_hg_leih_zeigen", LoanerChange::Show),
                            false => ("s_hg_leih_ausblenden", LoanerChange::Hide),
                        };
                        if button(row, key) {
                            acts.push(Act::Send(loaner.raw.clone(), change));
                        }
                        match &mut self.edit {
                            Some((id, text)) if *id == loaner.id => {
                                let label = row.label(t("s_hg_leih_ort_feld"));
                                row.add(egui::TextEdit::singleline(text).desired_width(220.0)).labelled_by(label.id);
                                if button(row, "s_hg_leih_ort_senden") && !text.trim().is_empty() {
                                    let place = Value::Object(vec![("name".into(), Value::str(text.trim()))]);
                                    let change =
                                        LoanerChange::Update { location: Some(place), fitted: None, unit: None };
                                    acts.push(Act::Send(loaner.raw.clone(), change));
                                }
                                if button(row, "s_hg_leih_abbrechen") {
                                    acts.push(Act::EndEdit);
                                }
                            }
                            _ => {
                                if button(row, "s_hg_leih_ort_aendern") {
                                    acts.push(Act::Edit(loaner.id.clone(), loaner.location.clone()));
                                }
                            }
                        }
                    });
                }
            });
            ui.add_space(4.0);
        }
        ui.add_space(GAP);
    }
}
