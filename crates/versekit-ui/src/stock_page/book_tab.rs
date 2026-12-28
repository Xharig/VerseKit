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

//! The tab "Lager-Scans" of the stock page: the open questions of the stock scan (a reading the reader was not
//! sure of: the player picks the item) and the last scans with the stock each went to, the place, the amount and
//! what it came to, a button "Rückgängig" in each row that puts the value before the scan back at the place.
//! Whatever lies in the stock of the unit is booked back through the connection to it, in a thread of its own.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::SystemTime;

use egui::{RichText, Ui};
use versekit_core::language::SpawnWithLanguage as _;
use versekit_core::language::{self, Arg, t, tf};
use versekit_core::overlay;
use versekit_core::paths::Paths;
use versekit_core::scan_notice::Target;
use versekit_core::stock;
use versekit_core::stock_scan_book::org::OrgLink;
use versekit_core::stock_scan_book::{self, Journal, Scan, UndoError, UnitStock, What};
use versekit_core::theme::Scheme;

use super::modified;
use crate::blueprint_list::{GRID_GAP, GridColumns};
use crate::widgets::{self, ButtonKind};
use crate::{color, layout};

/// The picture of a question in the table: scaled to fill this box in points, keeping its shape.
const QUESTION_PICTURE: egui::Vec2 = egui::vec2(360.0, 90.0);

/// The picture of a question while the pointer is on it: scaled to fill this box in points, keeping its shape.
const QUESTION_PICTURE_LARGE: egui::Vec2 = egui::vec2(900.0, 260.0);

/// The column of the text read, at most this wide in points.
const READ_COLUMN: f32 = 220.0;

/// How often the file is looked at, in seconds.
const LOOK_SECONDS: f64 = 1.0;

/// What the tab does on a click.
#[derive(Clone, Debug, PartialEq)]
enum Work {
    /// Answers the question at the index (oldest first) with an item, or with none.
    Answer(usize, Option<String>, Option<f64>),
    /// Takes scan `id` back.
    Undo(i64),
    /// Makes the booking that waits at the index, taking what is set aside for orders.
    Confirm(usize),
    /// Lets the booking that waits at the index go.
    DropConfirm(usize),
}

/// What a piece of work came to, as a line for the player.
struct Done {
    text: String,
    good: bool,
}

/// What the tab keeps.
pub(super) struct BookTab {
    paths: Option<Paths>,
    journal: Journal,
    seen: Option<SystemTime>,
    looked_at: f64,
    /// The connection to the stock of the unit, where there is one.
    unit: Option<Arc<OrgLink>>,
    working: Option<Receiver<Done>>,
    note: Option<Done>,
    /// The pick that waits for its amount.
    asking: Option<Asking>,
}

/// A pick of a question whose amount was not read: the question (its place in the list and its time), the item
/// picked and what the amount field says.
struct Asking {
    index: usize,
    at: i64,
    name: String,
    typed: String,
}

impl Default for BookTab {
    fn default() -> BookTab {
        BookTab {
            paths: None,
            journal: Journal::default(),
            seen: None,
            looked_at: f64::NEG_INFINITY,
            unit: None,
            working: None,
            note: None,
            asking: None,
        }
    }
}

fn file_of(paths: &Paths) -> String {
    paths.app_file(stock_scan_book::FILE)
}

impl BookTab {
    /// Lets the tab read the journal of these paths (a copy of them is kept).
    pub(super) fn connect(&mut self, paths: &Paths) {
        self.paths = Some(paths.working_copy());
        self.reload();
    }

    /// Lets the tab book into the stock of the unit through this connection.
    pub(super) fn connect_unit(&mut self, link: Option<Arc<OrgLink>>) {
        self.unit = link;
    }

    fn reload(&mut self) {
        let Some(paths) = &self.paths else { return };
        self.seen = modified(&file_of(paths));
        self.journal = Journal::load(paths);
    }

    /// The number of open questions, for the tab.
    pub(super) fn open_questions(&self) -> usize {
        self.journal.questions.len() + self.journal.confirms.len()
    }

    /// Reads the journal again when its file changed (the overlay writes it), at most once a second.
    pub(super) fn follow(&mut self, now: f64) {
        self.take_finished();
        if now - self.looked_at < LOOK_SECONDS {
            return;
        }
        self.looked_at = now;
        let Some(paths) = &self.paths else { return };
        if modified(&file_of(paths)) != self.seen {
            self.reload();
        }
    }

    /// Takes the result of the booking that ran on its thread, once it is there.
    fn take_finished(&mut self) {
        if let Some(finished) = self.working.as_ref().map(Receiver::try_recv) {
            match finished {
                Ok(done) => {
                    self.note = Some(done);
                    self.working = None;
                    self.reload();
                }
                Err(mpsc::TryRecvError::Disconnected) => self.working = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    fn start(&mut self, ctx: &egui::Context, work: Work) {
        let Some(paths) = self.paths.as_ref().map(Paths::working_copy) else { return };
        let into_unit = match &work {
            Work::Undo(id) => self.journal.scans.iter().find(|s| s.id == *id).map(|s| s.target),
            Work::Answer(index, ..) => self.journal.questions.get(*index).map(|q| q.target),
            Work::Confirm(_) => Some(Target::Unit),
            Work::DropConfirm(_) => None,
        } == Some(Target::Unit);
        let unit = if into_unit { self.unit.clone() } else { None };
        if self.working.is_some() {
            return;
        }
        // On a thread of its own, also for the own stock: the page holds the lock of the stock files for the whole
        // frame, and the booking takes that lock.
        let (sender, receiver) = mpsc::channel();
        self.working = Some(receiver);
        let ctx = ctx.clone();
        let started = std::thread::Builder::new().name("lagerscan-buchen".into()).spawn_with_language(move || {
            let link: Option<&dyn UnitStock> = unit.as_deref().map(|l| l as &dyn UnitStock);
            let _ = sender.send(execute(&paths, link, &work));
            ctx.request_repaint();
        });
        if started.is_err() {
            self.working = None;
        }
    }
}

/// Does the work against the stocks and says what came of it.
fn execute(paths: &Paths, unit: Option<&dyn UnitStock>, work: &Work) -> Done {
    let now = versekit_core::export::now_unix();
    match work {
        Work::Answer(index, chosen, typed) => {
            match stock_scan_book::answer_with(paths, unit, *index, chosen.as_deref(), *typed, now) {
                Some(outcome) => {
                    let notice = outcome.notice_in(language::current());
                    let good = matches!(
                        outcome,
                        stock_scan_book::Outcome::Booked(_)
                            | stock_scan_book::Outcome::Same(_)
                            | stock_scan_book::Outcome::Added(_)
                    );
                    Done { text: format!("{}: {}", notice.title, notice.detail), good }
                }
                None => Done { text: t("s_lsc_msg_verworfen"), good: true },
            }
        }
        Work::Confirm(index) => match stock_scan_book::confirm_reserved(paths, unit, *index, now) {
            Some(outcome) => {
                let notice = outcome.notice_in(language::current());
                let good = matches!(
                    outcome,
                    stock_scan_book::Outcome::Booked(_)
                        | stock_scan_book::Outcome::Same(_)
                        | stock_scan_book::Outcome::Added(_)
                );
                Done { text: format!("{}: {}", notice.title, notice.detail), good }
            }
            None => Done { text: t("s_lsc_msg_verworfen"), good: true },
        },
        Work::DropConfirm(index) => {
            stock_scan_book::drop_confirm(paths, *index);
            Done { text: t("s_lsc_msg_verworfen"), good: true }
        }
        Work::Undo(id) => {
            let scan = Journal::load(paths).scans.into_iter().find(|s| s.id == *id);
            match stock_scan_book::undo(paths, unit, *id) {
                Ok(()) => Done { text: back_text(scan.as_ref()), good: true },
                Err(error) => Done { text: undo_error_text(&error), good: false },
            }
        }
    }
}

fn back_text(scan: Option<&Scan>) -> String {
    let Some(scan) = scan else { return t("s_lsc_msg_zurueck_ohne") };
    let before = match scan.before {
        Some(amount) => {
            let mut item = scan.item.clone();
            item.quantity = amount;
            stock_scan_book::amount_in(language::current(), &item)
        }
        None => t("s_lsc_kein_eintrag"),
    };
    tf(
        "s_lsc_msg_zurueck",
        &[("0", Arg::from(scan.item.name.as_str())), ("1", Arg::from(scan.place.as_str())), ("2", Arg::from(before))],
    )
}

fn undo_error_text(error: &UndoError) -> String {
    t(match error {
        UndoError::Gone => "s_lsc_zurueck_schon",
        UndoError::Newer => "s_lsc_zurueck_neuer",
        UndoError::NoRight => "s_lsc_zurueck_recht",
        UndoError::Failed => "s_lsc_zurueck_fehler",
    })
}

/// `13:53` for a Unix time, empty where it is not known.
fn clock(at: i64) -> String {
    versekit_core::formats::local_time(at).map_or(String::new(), |time| format!("{:02}:{:02}", time.hour, time.minute))
}

/// The name of a stock with its colour: the own stock in the accent, the stock of the unit in gold, as the notice
/// over the game shows them.
fn target_label(ui: &mut Ui, scheme: &Scheme, target: Target) -> egui::Response {
    let tint = match target {
        Target::Own => scheme.accent,
        Target::Unit => scheme.gold,
    };
    ui.label(RichText::new(t(stock_scan_book::target_title_key(target))).strong().color(color(tint)))
}

/// A text in a cell of a table that wraps between its words only: the cell is at least as wide as its longest word.
fn words_cell(ui: &mut Ui, text: &str, tint: Option<egui::Color32>) -> egui::Response {
    let galley = words_galley(ui, text, tint);
    ui.add(egui::Label::new(galley))
}

/// `text` laid out for [`words_cell`].
fn words_galley(ui: &Ui, text: &str, tint: Option<egui::Color32>) -> Arc<egui::Galley> {
    let rich = |part: &str| {
        let rich = RichText::new(part);
        match tint {
            Some(tint) => rich.color(tint),
            None => rich,
        }
    };
    // Each word with the space behind it: the wrapping counts that space to the row.
    let longest = text
        .split_inclusive(char::is_whitespace)
        .map(|word| widgets::one_line_width(ui, rich(word), egui::TextStyle::Body))
        .fold(0.0, f32::max);
    // Laid out here at a width of never less than the longest word, so the label does not wrap it again narrower.
    let width = ui.available_width().max(longest.ceil() + 1.0);
    egui::WidgetText::from(rich(text)).into_galley(ui, Some(egui::TextWrapMode::Wrap), width, egui::TextStyle::Body)
}

/// Why the button of a scan is blocked, `None` where it works.
fn blocked_reason(tab: &BookTab, scan: &Scan) -> Option<String> {
    if let Some(error) = stock_scan_book::undo_blocked(&tab.journal, scan.id) {
        return Some(undo_error_text(&error));
    }
    if scan.target == Target::Unit {
        let logistician = tab.paths.as_ref().is_some_and(overlay::is_logistician);
        if !logistician || tab.unit.is_none() {
            return Some(undo_error_text(&UndoError::NoRight));
        }
    }
    None
}

fn result_text(scan: &Scan) -> String {
    if scan.undone {
        return t("s_lsc_e_zurueck");
    }
    match (scan.what, scan.before) {
        (What::Same, _) => t("s_lsc_e_gleich"),
        (What::Added, before) => {
            let mut item = scan.item.clone();
            item.quantity = before.unwrap_or(0.0);
            tf("s_lsc_e_dazu", &[("0", Arg::from(stock_scan_book::amount_in(language::current(), &item)))])
        }
        (What::Set, None) => t("s_lsc_e_neu"),
        (What::Set, Some(before)) => {
            let mut item = scan.item.clone();
            item.quantity = before;
            tf("s_lsc_e_gesetzt", &[("0", Arg::from(stock_scan_book::amount_in(language::current(), &item)))])
        }
    }
}

/// The tab: the questions, then the last scans.
pub(super) fn show(ui: &mut Ui, scheme: &Scheme, tab: &mut BookTab) {
    let now = ui.input(|i| i.time);
    tab.follow(now);
    let mut work: Option<Work> = None;
    let mut discard = false;
    ui.add(egui::Label::new(RichText::new(t("s_lsc_lead")).small().color(color(scheme.sub))).wrap());
    ui.add_space(4.0);
    if tab.working.is_some() {
        widgets::loading(ui, scheme, &t("s_lsc_arbeitet"));
        ui.add_space(4.0);
    }
    if let Some(note) = &tab.note {
        let tint = if note.good { scheme.accent } else { scheme.red_text() };
        ui.add(egui::Label::new(RichText::new(&note.text).color(color(tint))).wrap());
        ui.add_space(4.0);
    }
    crate::widgets::scroll_area(
        ui,
        scheme,
        egui::ScrollArea::vertical().id_salt("lager-scans").auto_shrink([false, false]),
        |ui| {
            if !tab.journal.confirms.is_empty() {
                widgets::card_title(ui, scheme, &t("s_lsc_bestaetigen_kopf"));
                ui.label(RichText::new(t("s_lsc_bestaetigen_text")).color(color(scheme.sub)));
                ui.add_space(4.0);
                let mut heads = [
                    "s_lsc_sp_zeit",
                    "s_lsc_sp_ziel",
                    "s_lsc_sp_gegenstand",
                    "s_lsc_sp_ort",
                    "s_lsc_sp_soll",
                    "s_lsc_sp_vorgemerkt",
                ]
                .map(t)
                .to_vec();
                heads.push(String::new());
                let mut columns = GridColumns::new(ui, "lager-bestaetigen", &heads);
                crate::scrolling::pinned_head(
                    ui,
                    scheme,
                    "lager-bestaetigen",
                    scheme.bg,
                    &mut columns,
                    |head, columns| columns.heads(head, scheme, &heads),
                    |body, columns, ()| {
                        let grid = egui::Grid::new("lager-bestaetigen").num_columns(7).striped(true).start_row(1);
                        grid.spacing([GRID_GAP, 8.0]).show(body, |grid| {
                            for (i, waiting) in tab.journal.confirms.iter().enumerate() {
                                let item = &waiting.pending.item;
                                columns.cell(grid, 0, |cell| cell.label(clock(waiting.at)));
                                columns.cell(grid, 1, |cell| target_label(cell, scheme, waiting.target));
                                columns.cell(grid, 2, |cell| words_cell(cell, &item.name, None));
                                columns.cell(grid, 3, |cell| {
                                    words_cell(cell, &waiting.pending.place, Some(color(scheme.sub)))
                                });
                                let mut after = item.clone();
                                after.quantity = waiting.pending.wanted;
                                columns.cell(grid, 4, |cell| {
                                    cell.label(stock_scan_book::amount_in(language::current(), &after))
                                });
                                let mut held = item.clone();
                                held.quantity = waiting.reserved;
                                columns.cell(grid, 5, |cell| {
                                    cell.label(stock_scan_book::amount_in(language::current(), &held))
                                });
                                columns.cell(grid, 6, |cell| {
                                    cell.horizontal(|cell| {
                                        let word = t("s_lsc_trotzdem");
                                        let spoken = tf("s_lsc_trotzdem_n", &[("0", Arg::from(item.name.as_str()))]);
                                        let book = widgets::Button::new(&word, ButtonKind::Normal, scheme)
                                            .icon("check")
                                            .spoken(&spoken);
                                        if cell.add(book).clicked() {
                                            work = Some(Work::Confirm(i));
                                        }
                                        let word = t("s_lsc_verwerfen");
                                        let spoken = tf("s_lsc_verwerfen_n", &[("0", Arg::from(item.name.as_str()))]);
                                        let drop = widgets::Button::new(&word, ButtonKind::Normal, scheme)
                                            .icon("x")
                                            .spoken(&spoken);
                                        if cell.add(drop).clicked() {
                                            work = Some(Work::DropConfirm(i));
                                        }
                                    })
                                    .response
                                });
                                grid.end_row();
                            }
                        });
                    },
                );
                columns.keep(ui);
                ui.add_space(layout::GAP + 6.0);
            }
            widgets::card_title(ui, scheme, &t("s_lsc_fragen_kopf"));
            if tab.journal.questions.is_empty() {
                ui.label(RichText::new(t("s_lsc_keine_fragen")).color(color(scheme.sub)));
            } else {
                ui.label(RichText::new(t("s_lsc_frage_text")).color(color(scheme.sub)));
                ui.add_space(4.0);
                let mut asking = tab.asking.take();
                let heads = [
                    "s_lsc_sp_zeit",
                    "s_lsc_sp_ziel",
                    "s_lsc_sp_bild",
                    "s_lsc_sp_gelesen",
                    "s_lsc_sp_ort",
                    "s_lsc_sp_wahl",
                ]
                .map(t);
                let mut columns = GridColumns::new(ui, "lager-fragen", &heads);
                crate::scrolling::pinned_head(
                    ui,
                    scheme,
                    "lager-fragen",
                    scheme.bg,
                    &mut columns,
                    |head, columns| columns.heads(head, scheme, &heads),
                    |body, columns, ()| {
                        let grid = egui::Grid::new("lager-fragen").num_columns(6).striped(true).start_row(1);
                        grid.spacing([GRID_GAP, 8.0]).show(body, |grid| {
                            for (i, asked) in tab.journal.questions.iter().enumerate() {
                                columns.cell(grid, 0, |cell| cell.label(clock(asked.at)));
                                columns.cell(grid, 1, |cell| target_label(cell, scheme, asked.target));
                                columns.cell(grid, 2, |cell| match &asked.picture {
                                    Some(picture) => {
                                        let uri = format!("bytes://lager-frage/{}-{i}-{}.png", asked.at, picture.len());
                                        let image = egui::Image::from_bytes(uri, picture.clone());
                                        cell.add(image.clone().fit_to_exact_size(QUESTION_PICTURE)).on_hover_ui(|tip| {
                                            tip.add(image.fit_to_exact_size(QUESTION_PICTURE_LARGE));
                                        })
                                    }
                                    None => cell.label("–"),
                                });
                                columns.cell(grid, 3, |cell| {
                                    cell.vertical(|cell| {
                                        cell.set_max_width(READ_COLUMN);
                                        // An amount the scan did not read (0) is no number: it shows as a question mark.
                                        let read = if asked.item.quantity > 0.0 {
                                            stock_scan_book::amount_in(language::current(), &asked.item)
                                        } else {
                                            "?".to_string()
                                        };
                                        let text = if asked.item.name.is_empty() {
                                            read
                                        } else {
                                            format!("{read} {}", asked.item.name)
                                        };
                                        words_cell(cell, &text, Some(color(scheme.sub)));
                                    })
                                    .response
                                });
                                columns.cell(grid, 4, |cell| words_cell(cell, &asked.place, Some(color(scheme.sub))));
                                columns.cell(grid, 5, |cell| {
                                    cell.vertical(|cell| {
                                        if let Some(open) = asking.as_mut().filter(|a| a.index == i && a.at == asked.at)
                                        {
                                            let label = cell.label(tf(
                                                "s_lsc_menge_frage",
                                                &[("0", Arg::from(open.name.as_str()))],
                                            ));
                                            cell.add(egui::TextEdit::singleline(&mut open.typed).desired_width(90.0))
                                                .labelled_by(label.id);
                                            let amount = stock::parse_number(&open.typed)
                                                .filter(|a| stock_scan_book::usable_amount(asked.item.measure, *a));
                                            let missing = t("s_lsc_menge_fehlt");
                                            let word = t("s_lsc_menge_buchen");
                                            let book = widgets::Button::new(&word, ButtonKind::Normal, scheme)
                                                .icon("check")
                                                .blocked(amount.is_none().then_some(missing.as_str()));
                                            if cell.add(book).clicked() && amount.is_some() {
                                                work = Some(Work::Answer(i, Some(open.name.clone()), amount));
                                            }
                                            let word = t("s_lsc_menge_abbrechen");
                                            let cancel =
                                                widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("x");
                                            if cell.add(cancel).clicked() || work.is_some() {
                                                asking = None;
                                            }
                                            return;
                                        }
                                        for name in &asked.candidates {
                                            let button = widgets::Button::new(name, ButtonKind::Normal, scheme);
                                            if cell.add(button).clicked() {
                                                if asked.item.quantity > 0.0 {
                                                    work = Some(Work::Answer(i, Some(name.clone()), None));
                                                } else {
                                                    asking = Some(Asking {
                                                        index: i,
                                                        at: asked.at,
                                                        name: name.clone(),
                                                        typed: String::new(),
                                                    });
                                                }
                                            }
                                        }
                                        let word = t("s_lsc_keiner_davon");
                                        let button = widgets::Button::new(&word, ButtonKind::Normal, scheme);
                                        if cell.add(button).clicked() {
                                            work = Some(Work::Answer(i, None, None));
                                        }
                                    })
                                    .response
                                });
                                grid.end_row();
                            }
                        });
                    },
                );
                columns.keep(ui);
                tab.asking = asking;
                ui.add_space(6.0);
                let word = t("s_lsc_alle_verwerfen");
                discard = ui.add(widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("x")).clicked();
            }
            ui.add_space(layout::GAP + 6.0);
            widgets::card_title(ui, scheme, &t("s_lsc_zuletzt"));
            if tab.journal.scans.is_empty() {
                ui.label(RichText::new(t("s_lsc_keine_scans")).color(color(scheme.sub)));
                return;
            }
            let mut heads = [
                "s_lsc_sp_zeit",
                "s_lsc_sp_ziel",
                "s_lsc_sp_gegenstand",
                "s_lsc_sp_menge",
                "s_lsc_sp_ort",
                "s_lsc_sp_ergebnis",
            ]
            .map(t)
            .to_vec();
            heads.push(String::new());
            let mut columns = GridColumns::new(ui, "lager-scans-liste", &heads);
            crate::scrolling::pinned_head(
                ui,
                scheme,
                "lager-scans-liste",
                scheme.bg,
                &mut columns,
                |head, columns| columns.heads(head, scheme, &heads),
                |body, columns, ()| {
                    let grid = egui::Grid::new("lager-scans-liste").num_columns(7).striped(true).start_row(1);
                    grid.spacing([GRID_GAP, 4.0]).show(body, |grid| {
                        for scan in tab.journal.newest_first() {
                            columns.cell(grid, 0, |cell| cell.label(clock(scan.at)));
                            columns.cell(grid, 1, |cell| target_label(cell, scheme, scan.target));
                            columns.cell(grid, 2, |cell| words_cell(cell, &scan.item.name, None));
                            columns.cell(grid, 3, |cell| {
                                cell.label(stock_scan_book::amount_in(language::current(), &scan.item))
                            });
                            columns.cell(grid, 4, |cell| words_cell(cell, &scan.place, Some(color(scheme.sub))));
                            columns.cell(grid, 5, |cell| words_cell(cell, &result_text(scan), Some(color(scheme.sub))));
                            columns.cell(grid, 6, |cell| {
                                if scan.undone {
                                    return cell.label("");
                                }
                                let reason = blocked_reason(tab, scan);
                                let word = t("s_lsc_rueckgaengig");
                                let spoken = tf("s_lsc_rueckgaengig_n", &[("0", Arg::from(scan.item.name.as_str()))]);
                                let button = widgets::Button::new(&word, ButtonKind::Normal, scheme)
                                    .icon("undo-2")
                                    .spoken(&spoken)
                                    .blocked(reason.as_deref());
                                let hover = tf(
                                    "s_lsc_rueckgaengig_h",
                                    &[
                                        ("0", Arg::from(scan.place.as_str())),
                                        ("1", Arg::from(t(stock_scan_book::target_title_key(scan.target)))),
                                    ],
                                );
                                // A blocked button says why on hover by itself.
                                let response = cell.add(button);
                                let response = if reason.is_none() { response.on_hover_text(hover) } else { response };
                                if response.clicked() && reason.is_none() {
                                    work = Some(Work::Undo(scan.id));
                                }
                                response
                            });
                            grid.end_row();
                        }
                    });
                },
            );
            columns.keep(ui);
        },
    );
    if discard {
        if let Some(paths) = &tab.paths {
            stock_scan_book::discard_questions(paths);
        }
        tab.reload();
    } else if let Some(work) = work {
        tab.start(ui.ctx(), work);
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::Queryable;
    use versekit_core::scan_notice::Target;
    use versekit_core::stock_scan_book::{Measure, Reading, Run, ScannedItem};
    use versekit_core::testdir::Dir;

    use super::*;

    fn paths_in(dir: &Dir) -> Paths {
        let home = dir.path().to_string_lossy().into_owned();
        let vars = [(versekit_core::envvars::ENV_HOME, home.as_str()), (versekit_core::envvars::ENV_NO_NET, "1")];
        Paths::new(versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &vars, &home))
    }

    fn scan(paths: &Paths, target: Target, name: &str, quantity: f64, now: i64) {
        let item = ScannedItem::new(name, quantity, Measure::Pieces, None);
        let context = Run { paths, target, place: Some("Orison".into()), place_since: None, unit: None, now };
        stock_scan_book::run(&context, Reading::Sure(item));
    }

    fn harness(tab: BookTab) -> egui_kittest::Harness<'static, BookTab> {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1100.0, 700.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(|ui, tab: &mut BookTab| show(ui, versekit_core::theme::current(), tab), tab);
        harness.run_steps(3);
        harness
    }

    /// The tab as the page shows it: the frame holds the lock of the stock files.
    fn harness_in_page(tab: BookTab) -> egui_kittest::Harness<'static, BookTab> {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1100.0, 700.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, tab: &mut BookTab| {
                    let _lock = stock::lock();
                    show(ui, versekit_core::theme::current(), tab);
                },
                tab,
            );
        harness.run_steps(3);
        harness
    }

    /// Runs frames until the booking on its thread came back (at most a minute: the stock lock is one for the whole
    /// process, and the other checks of the stock take it too).
    fn finish_work(harness: &mut egui_kittest::Harness<'static, BookTab>) {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
        harness.run_steps(1);
        while harness.state().working.is_some() {
            assert!(std::time::Instant::now() < until, "the booking came back");
            std::thread::sleep(std::time::Duration::from_millis(10));
            harness.run_steps(1);
        }
        harness.run_steps(2);
    }

    /// An open question about the own stock at Orison: read "Parallx", 4 pieces.
    fn ask(paths: &Paths) {
        let item = ScannedItem::new("Parallx", 4.0, Measure::Pieces, None);
        let context =
            Run { paths, target: Target::Own, place: Some("Orison".into()), place_since: None, unit: None, now: 1 };
        let unsure = Reading::Unsure { item, candidates: vec!["Parallax".into(), "Parallel".into()], picture: None };
        stock_scan_book::run(&context, unsure);
    }

    /// The page holds the lock of the stock files for the whole frame: an answer for the own stock picked there
    /// books all the same, and the frame does not wait for it (Mein Lager hung there on 26.11.).
    #[test]
    fn an_answer_picked_while_the_page_holds_the_stock_lock_books_and_does_not_hang() {
        let (done, finished) = mpsc::channel();
        std::thread::spawn(move || {
            let dir = Dir::new("lagerscan-reiter-sperre");
            let paths = paths_in(&dir);
            language::set_thread_language(language::Choice::De);
            ask(&paths);
            let mut harness = harness_in_page(open_tab(&paths));
            harness.get_by_label("Parallax").click();
            finish_work(&mut harness);
            let entries = stock::load(&paths.app_file(stock::TRADE_FILE), "test");
            let _ = done.send(entries.first().map(|entry| stock::number_of(entry, "menge")));
        });
        let booked =
            finished.recv_timeout(std::time::Duration::from_secs(120)).expect("the frame does not wait for ever");
        assert_eq!(booked, Some(4.0));
    }

    fn open_tab(paths: &Paths) -> BookTab {
        let mut tab = BookTab::default();
        tab.connect(paths);
        tab
    }

    fn has(harness: &egui_kittest::Harness<'static, BookTab>, text: &str) -> bool {
        harness.query_all_by_label_contains(text).next().is_some()
    }

    /// The buttons that take a scan back, newest row first (their name for a screen reader).
    fn undo_buttons<'a>(harness: &'a egui_kittest::Harness<'static, BookTab>) -> Vec<egui_kittest::Node<'a>> {
        harness.query_all_by_label_contains("rückgängig machen").collect()
    }

    /// A long place wraps between its words, never inside one, also where the table is narrow ("People's Service
    /// Station Alpha" stood as "People / 's / Servic / e" on 26.11.).
    #[test]
    fn a_long_place_wraps_between_words_only() {
        let dir = Dir::new("lagerscan-reiter-ort");
        let paths = paths_in(&dir);
        language::set_thread_language(language::Choice::De);
        let place = "People's Service Station Alpha";
        let item = ScannedItem::new("Parallx", 4.0, Measure::Pieces, None);
        let context = Run {
            paths: &paths,
            target: Target::Own,
            place: Some(place.into()),
            place_since: None,
            unit: None,
            now: 1,
        };
        let candidates = vec!["Parallax".into(), "Parallel".into()];
        stock_scan_book::run(&context, Reading::Unsure { item, candidates, picture: None });
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(420.0, 700.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(|ui, tab: &mut BookTab| show(ui, versekit_core::theme::current(), tab), open_tab(&paths));
        harness.run_steps(4);
        // The rows of the place as they are painted.
        fn rows_of(shape: &egui::Shape, place: &str, found: &mut Vec<Vec<String>>) {
            match shape {
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|inner| rows_of(inner, place, found)),
                egui::Shape::Text(text) if text.galley.job.text == place => found.push(
                    text.galley.rows.iter().map(|row| row.glyphs.iter().map(|g| g.chr).collect::<String>()).collect(),
                ),
                _ => {}
            }
        }
        let mut found = Vec::new();
        for clipped in &harness.output().shapes {
            rows_of(&clipped.shape, place, &mut found);
        }
        assert!(!found.is_empty(), "the place is painted");
        let whole: Vec<&str> = place.split_whitespace().collect();
        for rows in found {
            assert!(rows.len() > 1, "the narrow table wraps the place: {rows:?}");
            assert_eq!(rows.concat(), place, "every letter is painted once");
            for row in &rows {
                assert!(row.split_whitespace().all(|word| whole.contains(&word)), "a row cut a word: {rows:?}");
            }
        }
    }

    /// The column heads stand apart from the rows so that they can stay; each one is exactly over its column.
    #[test]
    fn the_heads_stand_over_their_columns() {
        let dir = Dir::new("lagerscan-reiter-spalten");
        let paths = paths_in(&dir);
        language::set_thread_language(language::Choice::De);
        scan(&paths, Target::Own, "Parallax", 5.0, 1);
        let harness = harness(open_tab(&paths));
        fn places(shape: &egui::Shape, found: &mut Vec<(String, f32)>) {
            match shape {
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|inner| places(inner, found)),
                egui::Shape::Text(text) => found.push((text.galley.job.text.clone(), text.pos.x)),
                _ => {}
            }
        }
        let mut found = Vec::new();
        for clipped in &harness.output().shapes {
            places(&clipped.shape, &mut found);
        }
        let x = |wanted: &str| {
            found.iter().find(|(text, _)| text == wanted).unwrap_or_else(|| panic!("painted: {wanted}")).1
        };
        for (head, cell) in [("Zeit", clock(1)), ("Gegenstand", "Parallax".to_string()), ("Ort", "Orison".to_string())]
        {
            assert!((x(head) - x(&cell)).abs() < 1.0, "{head} at {}, its cell at {}", x(head), x(&cell));
        }
    }

    /// The tab names the stock of each scan, the amount and the place, and the button takes the scan back: the
    /// value before stands at the place again, and the row says so.
    #[test]
    fn the_button_takes_a_scan_back_and_the_rows_name_their_stock() {
        let dir = Dir::new("lagerscan-reiter");
        let paths = paths_in(&dir);
        language::set_thread_language(language::Choice::De);
        scan(&paths, Target::Own, "Parallax", 5.0, 1);
        // A new round: the amount is set, not added.
        scan(&paths, Target::Own, "Parallax", 3.0, 5_000);
        let mut harness = harness(open_tab(&paths));
        assert!(has(&harness, "Mein Lager"), "the stock stands in the row");
        assert!(has(&harness, "Parallax") && has(&harness, "Orison"));
        assert!(has(&harness, "gesetzt, vorher 5\u{d7}"), "the value before is told");
        assert!(has(&harness, "Keine offenen Rückfragen"));
        // The older scan stands under the newer one: its button is blocked, the newer one is not.
        assert_eq!(undo_buttons(&harness).len(), 2);
        assert!(harness.state().journal.scans.iter().all(|s| !s.undone));
        undo_buttons(&harness).first().expect("newest row first").click();
        finish_work(&mut harness);
        let entries = stock::load(&paths.app_file(stock::TRADE_FILE), "test");
        assert_eq!(stock::number_of(&entries[0], "menge"), 5.0, "back to the value before the scan");
        assert!(has(&harness, "zurückgenommen"), "the row says it was taken back");
        assert!(has(&harness, "Zurückgenommen: Parallax"), "the line above says what came back");
    }

    /// While the booking into the stock of the unit runs on its thread, the tab says so where the result will stand.
    #[test]
    fn the_tab_says_that_a_booking_into_the_unit_runs() {
        let dir = Dir::new("lagerscan-reiter-arbeit");
        let paths = paths_in(&dir);
        language::set_thread_language(language::Choice::De);
        let mut tab = open_tab(&paths);
        let said = t("s_lsc_arbeitet");
        let (sender, receiver) = mpsc::channel::<Done>();
        tab.working = Some(receiver);
        let mut harness = harness(tab);
        assert!(has(&harness, &said), "the booking runs");
        // The answer came: the line is gone.
        sender.send(Done { text: "fertig".into(), good: true }).unwrap();
        harness.state_mut().looked_at = f64::NEG_INFINITY;
        harness.run_steps(3);
        assert!(!has(&harness, &said), "the booking ended");
        assert!(has(&harness, "fertig"));
    }

    /// An open question shows its candidates and takes the pick as a booking; none of them books nothing.
    #[test]
    fn a_question_is_answered_in_the_tab() {
        let dir = Dir::new("lagerscan-reiter-frage");
        let paths = paths_in(&dir);
        language::set_thread_language(language::Choice::De);
        ask(&paths);
        let mut harness = harness(open_tab(&paths));
        assert!(has(&harness, "Welcher Gegenstand?"));
        assert!(has(&harness, "Keiner davon") && has(&harness, "Parallel"));
        harness.get_by_label("Parallax").click();
        finish_work(&mut harness);
        let entries = stock::load(&paths.app_file(stock::TRADE_FILE), "test");
        assert_eq!(stock::number_of(&entries[0], "menge"), 4.0);
        assert!(has(&harness, "Keine offenen Rückfragen"), "the question is gone");
        assert!(has(&harness, "Mein Lager"), "and the booking stands in the list");
    }

    /// A question without a read amount asks for it: nothing books without one, cancelling leaves the question, and
    /// the typed amount is booked.
    #[test]
    fn a_question_without_an_amount_asks_for_it_and_cancelling_keeps_it() {
        let dir = Dir::new("lagerscan-reiter-menge");
        let paths = paths_in(&dir);
        language::set_thread_language(language::Choice::De);
        let item = ScannedItem::new("Parallx", 0.0, Measure::Pieces, None);
        let context = Run {
            paths: &paths,
            target: Target::Own,
            place: Some("Orison".into()),
            place_since: None,
            unit: None,
            now: 1,
        };
        let unsure = Reading::Unsure { item, candidates: vec!["Parallax".into()], picture: None };
        stock_scan_book::run(&context, unsure);
        // The core keeps the question where no usable amount comes with the pick.
        for typed in [None, Some(0.0), Some(1.5)] {
            let outcome = stock_scan_book::answer_with(&paths, None, 0, Some("Parallax"), typed, 2);
            assert!(matches!(outcome, Some(stock_scan_book::Outcome::Nothing(_))), "{typed:?}");
            assert_eq!(Journal::load(&paths).questions.len(), 1, "{typed:?}");
        }
        let mut harness = harness(open_tab(&paths));
        harness.get_by_label("Parallax").click();
        harness.run_steps(3);
        assert!(has(&harness, "Menge für Parallax"));
        assert!(harness.state().asking.as_ref().is_some_and(|a| a.typed.is_empty()), "the field starts empty");
        harness.get_by_label("Buchen").click();
        harness.run_steps(3);
        assert!(
            harness.state().working.is_none() && harness.state().asking.is_some(),
            "nothing books without an amount"
        );
        harness.get_by_label("Abbrechen").click();
        harness.run_steps(3);
        assert!(harness.state().asking.is_none());
        assert_eq!(harness.state().journal.questions.len(), 1, "cancelling keeps the question");
        harness.get_by_label("Parallax").click();
        harness.run_steps(3);
        harness.state_mut().asking.as_mut().expect("asking").typed = "7".into();
        harness.run_steps(2);
        harness.get_by_label("Buchen").click();
        finish_work(&mut harness);
        let entries = stock::load(&paths.app_file(stock::TRADE_FILE), "test");
        assert_eq!(stock::number_of(&entries[0], "menge"), 7.0);
        assert!(harness.state().journal.questions.is_empty());
    }

    /// A scan into the stock of the unit is told as such, in its own name, and its button needs the setting and the
    /// connection: without them it is blocked and says why.
    #[test]
    fn a_scan_of_the_unit_stock_needs_the_logistician_to_be_taken_back() {
        struct Pool;
        impl UnitStock for Pool {
            fn set(
                &self,
                _: &stock_scan_book::ScannedItem,
                _: &str,
                _: Option<f64>,
                _: bool,
            ) -> Result<Option<f64>, stock_scan_book::UnitError> {
                Ok(None)
            }
        }
        let dir = Dir::new("lagerscan-reiter-einheit");
        let paths = paths_in(&dir);
        language::set_thread_language(language::Choice::De);
        paths.set_setting(overlay::keys::LOGISTICIAN, versekit_core::jsonio::Value::Bool(true));
        let item = ScannedItem::new("Parallax", 3.0, Measure::Pieces, None);
        let context = Run {
            paths: &paths,
            target: Target::Unit,
            place: Some("Orison".into()),
            place_since: None,
            unit: Some(&Pool),
            now: 1,
        };
        stock_scan_book::run(&context, Reading::Sure(item));
        let harness = harness(open_tab(&paths));
        assert!(has(&harness, "Staffellager"), "the row names the stock of the unit");
        assert!(!has(&harness, "Mein Lager"));
        let tab = harness.state();
        let scan = &tab.journal.scans[0];
        // The setting is on, but there is no connection to the unit: blocked, and it says what is missing.
        assert_eq!(blocked_reason(tab, scan), Some(t("s_lsc_zurueck_recht")));
        paths.set_setting(overlay::keys::LOGISTICIAN, versekit_core::jsonio::Value::Bool(false));
        assert_eq!(blocked_reason(tab, scan), Some(t("s_lsc_zurueck_recht")), "and without the setting too");
        // An own scan has no such condition.
        scan_own_free(&paths);
    }

    fn scan_own_free(paths: &Paths) {
        scan(paths, Target::Own, "Scrap", 2.0, 5);
        let tab = open_tab(paths);
        let own = tab.journal.scans.iter().find(|s| s.target == Target::Own).expect("own scan");
        assert_eq!(blocked_reason(&tab, own), None);
    }
}
