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

//! The page „Was ist neu“ on the user's own data (4.12 `pages._whats_new`): the versions from the change log
//! built into the program and from the release texts of GitHub, a filter by kind, only the newest version open.
//! Every point of an open version is a card of its own with a stripe in the color of its kind: its name, its first
//! sentence, and the rest behind a click.

use std::collections::HashSet;

use egui::{RichText, Sense, Ui};
use versekit_core::changelog::{self, Entry, Kind, MOST_ENTRIES, Point};
use versekit_core::language::{Arg, Lang, current, t, tf};
use versekit_core::theme::{BRAND_GREEN, IconTint, Scheme, WARNING_ORANGE};
use versekit_core::updater::Release;

use crate::color;
use crate::layout::GAP;
use crate::scrolling;
use crate::widgets::{self, ButtonKind};

/// One version of the page with what is read from its text once.
struct Shown {
    entry: Entry,
    lead: String,
    points: Vec<(Kind, Point)>,
}

/// What the page keeps: the filter, which versions were opened or closed by hand, and the history it built.
#[derive(Default)]
pub struct NewsState {
    /// `None`: everything.
    filter: Option<Kind>,
    /// The versions (by place in the list) whose state is the opposite of the one the filter gives them.
    flipped: HashSet<usize>,
    /// The points opened to their whole text: (place of the version, place of the point in it).
    whole: HashSet<(usize, usize)>,
    built: Option<(Lang, Vec<String>, Vec<Shown>)>,
    /// Made-up versions stand in (checks only): the history is not built again.
    #[cfg(test)]
    fixed: bool,
}

/// The kinds with their filter button, everything first.
fn filters() -> [(Option<Kind>, String); 4] {
    [
        (None, t("s_wn_f_alle")),
        (Some(Kind::New), t(Kind::New.key())),
        (Some(Kind::Better), t(Kind::Better.key())),
        (Some(Kind::Fix), t(Kind::Fix.key())),
    ]
}

/// The versions the page lists: at most [`MOST_ENTRIES`], each with its lead and its points read once.
fn shown_of(entries: Vec<Entry>) -> Vec<Shown> {
    entries
        .into_iter()
        .take(MOST_ENTRIES)
        .map(|entry| Shown {
            lead: changelog::intro(&entry.text),
            points: changelog::points_by_kind(&entry.text)
                .into_iter()
                .map(|(kind, line)| (kind, changelog::split_point(&line)))
                .collect(),
            entry,
        })
        .collect()
}

impl NewsState {
    /// The versions of the history in the language in force, newest first, at most [`MOST_ENTRIES`]. Built
    /// again only when the language or the list of releases changed.
    fn build(&mut self, releases: &[Release]) {
        #[cfg(test)]
        if self.fixed {
            return;
        }
        let lang = current();
        let stale = self
            .built
            .as_ref()
            .is_none_or(|(l, names, _)| *l != lang || !names.iter().eq(releases.iter().map(|r| &r.version)));
        if stale {
            let names: Vec<String> = releases.iter().map(|r| r.version.clone()).collect();
            let shown = shown_of(changelog::listed(lang, releases));
            self.flipped.clear();
            self.whole.clear();
            self.built = Some((lang, names, shown));
        }
    }

    /// The filter chosen now (for the checks).
    pub fn filter(&self) -> Option<Kind> {
        self.filter
    }

    /// How many versions the page lists now (checks only).
    #[cfg(test)]
    pub(crate) fn listed(&self) -> usize {
        self.built.as_ref().map_or(0, |(_, _, shown)| shown.len())
    }

    /// Puts made-up versions in the place of the history (checks only); the page draws them when it is given an
    /// empty list of releases.
    #[cfg(test)]
    pub(crate) fn set_entries(&mut self, entries: Vec<Entry>) {
        let shown = shown_of(entries);
        self.flipped.clear();
        self.whole.clear();
        self.fixed = true;
        self.built = Some((current(), Vec::new(), shown));
    }

    /// The page. ⚠ Only the newest version is open, or all of them while a filter is on: whoever reported a bug
    /// looks for exactly that.
    pub fn show(&mut self, ui: &mut Ui, scheme: &Scheme, releases: &[Release]) {
        ui.add(egui::Label::new(RichText::new(t("s_wn_lead")).small().color(color(scheme.sub))).wrap());
        ui.add_space(GAP);
        scrolling::pinned_head(
            ui,
            scheme,
            "wasistneu",
            scheme.bg,
            self,
            |head, news| news.filter_card(head, scheme, releases),
            |body, news, ()| news.versions(body, scheme),
        );
    }

    /// The head card: the filters and, when no version has a change of the kind chosen, the line that says so.
    fn filter_card(&mut self, ui: &mut Ui, scheme: &Scheme, releases: &[Release]) {
        widgets::card(ui, scheme, |ui| {
            widgets::card_title(ui, scheme, &t("s_wn_auswahl"));
            ui.horizontal_wrapped(|row| {
                for (kind, word) in filters() {
                    let button_kind = if self.filter == kind { ButtonKind::Strong } else { ButtonKind::Normal };
                    if row.add(widgets::Button::new(&word, button_kind, scheme)).clicked() && self.filter != kind {
                        self.filter = kind;
                        self.flipped.clear();
                        self.whole.clear();
                    }
                }
            });
            self.build(releases);
            let filter = self.filter;
            let entries = self.built.as_ref().map_or(&[][..], |(_, _, shown)| shown.as_slice());
            let any = entries
                .iter()
                .any(|shown| shown.points.iter().any(|(kind, _)| filter.is_none_or(|wanted| wanted == *kind)));
            if !any {
                ui.add_space(GAP);
                ui.label(RichText::new(t("s_wn_nichts")).small().color(color(scheme.sub)));
            }
        });
    }

    /// The versions that have a change of the kind chosen, each with its points while it is open.
    fn versions(&mut self, ui: &mut Ui, scheme: &Scheme) {
        ui.add_space(GAP);
        let filter = self.filter;
        let mut flip = None;
        let mut unfold = None;
        let mut drawn = 0;
        let entries = self.built.as_ref().map_or(&[][..], |(_, _, shown)| shown.as_slice());
        for (place, shown) in entries.iter().enumerate() {
            let points: Vec<(usize, &(Kind, Point))> = shown
                .points
                .iter()
                .enumerate()
                .filter(|(_, (kind, _))| filter.is_none_or(|wanted| wanted == *kind))
                .collect();
            if points.is_empty() {
                continue;
            }
            drawn += 1;
            // The first version that is listed, not the first of the history: one without a change of the kind is
            // left out and must not leave the page closed.
            let default_open = drawn == 1 || filter.is_some();
            let open = default_open != self.flipped.contains(&place);
            if version_head(ui, scheme, shown, points.len(), open) {
                flip = Some(place);
            }
            if open {
                for (at, (kind, point)) in &points {
                    ui.add_space(POINT_GAP);
                    if point_card(ui, scheme, *kind, point, self.whole.contains(&(place, *at))) {
                        unfold = Some((place, *at));
                    }
                }
                ui.add_space(POINT_GAP);
            }
            ui.add_space(4.0);
        }
        if let Some(place) = flip
            && !self.flipped.remove(&place)
        {
            self.flipped.insert(place);
        }
        if let Some(point) = unfold
            && !self.whole.remove(&point)
        {
            self.whole.insert(point);
        }
    }
}

/// The space between the cards of two points.
const POINT_GAP: f32 = 6.0;
/// The width of the stripe in the color of the kind, at the left of a card.
const STRIPE: f32 = 4.0;

fn kind_color(scheme: &Scheme, kind: Kind) -> versekit_core::theme::Color {
    match kind {
        Kind::New => BRAND_GREEN,
        Kind::Better => scheme.blue,
        Kind::Fix => WARNING_ORANGE,
    }
}

/// The release date as the language writes it (`2026-12-10` in the log).
fn shown_date(date: &str) -> String {
    let parts: Vec<&str> = date.split('-').collect();
    match parts.as_slice() {
        [year, month, day] if current() == Lang::De => format!("{day}.{month}.{year}"),
        _ => date.to_string(),
    }
}

/// A fill under the pointer and the focus ring for a card or a head that takes a click.
fn clickable(ui: &mut Ui, scheme: &Scheme, response: &egui::Response, background: egui::layers::ShapeIdx) {
    if response.hovered() {
        let fill = egui::Shape::rect_filled(response.rect, crate::control_radius(scheme), color(scheme.hover));
        ui.painter().set(background, fill);
    }
    widgets::focus_ring(ui, response, scheme, crate::control_radius(scheme));
}

fn chevron(ui: &mut Ui, scheme: &Scheme, open: bool) {
    let name = if open { "chevron-down" } else { "chevron-right" };
    if let Some(image) = crate::icons::themed(name, scheme, IconTint::Normal, 16.0) {
        ui.add(image);
    }
}

/// The head of a version (a click on any part of it folds it): its number, its date and how much it changed, below
/// them the first sentence of its lead while closed and the whole lead while open. Returns true when clicked.
fn version_head(ui: &mut Ui, scheme: &Scheme, shown: &Shown, changes: usize, open: bool) -> bool {
    let mut clicked = false;
    widgets::card(ui, scheme, |ui| {
        ui.set_width(ui.available_width());
        let background = ui.painter().add(egui::Shape::Noop);
        let head = ui.scope_builder(egui::UiBuilder::new().sense(Sense::click()), |ui| {
            // A label that can be selected takes the click away from the head.
            ui.style_mut().interaction.selectable_labels = false;
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|row| {
                chevron(row, scheme, open);
                row.label(RichText::new(&shown.entry.version).strong().color(color(scheme.accent)));
                if !shown.entry.date.is_empty() {
                    row.label(RichText::new(shown_date(&shown.entry.date)).small().color(color(scheme.sub)));
                }
                let count = if changes == 1 {
                    t("s_wn_aenderung_eins")
                } else {
                    tf("s_wn_aenderungen", &[("0", Arg::from(changes as i64))])
                };
                row.label(RichText::new(count.trim()).small().color(color(scheme.sub)));
            });
            let lead = if open { shown.lead.as_str() } else { changelog::first_sentence(&shown.lead) };
            if !lead.is_empty() {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(lead).small().color(color(scheme.sub))).wrap());
            }
        });
        let response = head.response.on_hover_cursor(egui::CursorIcon::PointingHand);
        response
            .widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, shown.entry.version.clone()));
        clickable(ui, scheme, &response, background);
        clicked = response.clicked();
    });
    clicked
}

/// One change as a card: the stripe of its kind, its name, its first sentence and, when `whole`, the rest. A card
/// with a rest takes a click; returns true then.
fn point_card(ui: &mut Ui, scheme: &Scheme, kind: Kind, point: &Point, whole: bool) -> bool {
    let more = !point.rest.is_empty();
    let word = t(kind.key());
    let spoken = if point.name.is_empty() { &point.first } else { &point.name };
    let spoken = format!("{word}: {spoken}");
    let mut clicked = false;
    let card = widgets::card(ui, scheme, |ui| {
        ui.set_width(ui.available_width());
        let background = ui.painter().add(egui::Shape::Noop);
        let sense = if more { Sense::click() } else { Sense::hover() };
        let body = ui.scope_builder(egui::UiBuilder::new().sense(sense), |ui| {
            ui.style_mut().interaction.selectable_labels = !more;
            ui.set_width(ui.available_width());
            ui.horizontal_top(|row| {
                if more {
                    chevron(row, scheme, whole);
                } else {
                    row.add_space(16.0 + row.spacing().item_spacing.x);
                }
                row.vertical(|text| {
                    if !point.name.is_empty() {
                        text.add(
                            egui::Label::new(
                                widgets::bold(text, &point.name, egui::TextStyle::Body).color(color(scheme.fg)),
                            )
                            .wrap(),
                        );
                    }
                    text.add(egui::Label::new(&point.first).wrap());
                    if more && whole {
                        text.add_space(4.0);
                        text.add(egui::Label::new(&point.rest).wrap());
                    }
                });
            });
        });
        let mut response = body.response;
        if more {
            response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, whole, spoken.clone()));
            clickable(ui, scheme, &response, background);
            clicked = response.clicked();
            let hint = if whole { "s_wn_weniger_h" } else { "s_wn_mehr_h" };
            response.on_hover_text(tf(hint, &[("0", Arg::from(word.clone()))]));
        } else {
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &spoken));
            response.on_hover_text(word.as_str());
        }
    });
    let rect = card.response.rect;
    let radius = crate::control_radius(scheme);
    let stripe = egui::Rect::from_min_size(rect.min, egui::vec2(STRIPE, rect.height()));
    let corners = egui::CornerRadius { nw: radius.nw, sw: radius.sw, ne: 0, se: 0 };
    ui.painter().rect_filled(stripe, corners, color(kind_color(scheme, kind)));
    clicked
}
