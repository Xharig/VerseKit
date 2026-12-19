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

//! What the book of the game telemetry shows on the pages "Finanzen" (the account history with reasons, the profit
//! per hour by session and by activity) and "Flugbuch" (flight time, takeoffs, landings and top speed per ship,
//! the deaths with the state of the ship, the cause and who destroyed the ship). Both sections stay out of sight while the book has
//! nothing to show: without the telemetry the pages are as they were.

use egui::Ui;
use versekit_core::finance::{Entry, Window};
use versekit_core::formats;
use versekit_core::language::{self, Arg, Lang, t, tf};
use versekit_core::playtime;
use versekit_core::telemetry_book::causes::Killer;
use versekit_core::telemetry_book::profit;
use versekit_core::telemetry_book::spawns::{self, Spawn};
use versekit_core::telemetry_book::{Book, Death};
use versekit_core::theme::Scheme;

use crate::finance_page::{money, signed};
use crate::layout::GAP;
use crate::statistics_page::{Cell, CellLink, TILE_MIN, moment, section, small, table, table_with_links, tile, tiles};
use crate::widgets;

/// How many lines of the changes show at first, and how many more a click adds.
pub const PAGE: usize = 12;
/// How many sessions the table shows at most.
const SESSIONS: usize = 8;
/// The longest word of the log shown as a cause; a longer one is cut so the table stays on the page.
const LONGEST_WORD: usize = 18;
/// What stands for a value that is not there.
const NONE: &str = "-";

/// The book with the bookings of the log the changes of the balance are explained by.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ledger {
    pub book: Book,
    pub bookings: Vec<Entry>,
    /// For each change of the book the booking that explains it.
    pub reasons: Vec<Option<usize>>,
    /// The names of the ships brought out at a fleet terminal ([`spawns`]), `None` where the log names no class.
    pub spawned: Vec<Option<String>>,
    /// For each change without a booking the ship brought out that probably explains it (an index of `spawned`).
    pub probable: Vec<Option<usize>>,
    /// The starts of the sessions of the game (the first stamp of each log) and the time in the game: what the
    /// tabs of the page count with. Without them the connections of the telemetry are the sessions.
    pub starts: Vec<i64>,
    pub spans: Vec<(i64, i64)>,
}

impl Ledger {
    pub fn new(book: Book, bookings: Vec<Entry>) -> Ledger {
        let reasons = profit::explain(&book.changes, &bookings);
        Ledger {
            book,
            bookings,
            reasons,
            spawned: Vec::new(),
            probable: Vec::new(),
            starts: Vec::new(),
            spans: Vec::new(),
        }
    }

    /// The sessions and the time in the game of the page.
    pub fn with_log(mut self, starts: Vec<i64>, spans: Vec<(i64, i64)>) -> Ledger {
        self.starts = starts;
        self.spans = spans;
        self
    }

    /// The time in the game within `window`: the same the tiles of the page say; the time with a balance read
    /// where the page has no play time.
    pub fn play(&self, window: Window) -> i64 {
        if self.spans.is_empty() {
            profit::profit(&self.book, window.from, window.to).active
        } else {
            versekit_core::finance::play_seconds(&self.spans, window)
        }
    }

    /// The sessions of the table, the newest first.
    pub fn sessions(&self) -> Vec<profit::LogSession> {
        profit::per_log_session(&self.book, &self.starts, &self.spans)
    }

    /// The moments of the changes downwards without a booking at `now`: the logs written then are worth reading
    /// for ships brought out.
    pub fn open(&self, now: i64) -> Vec<i64> {
        spawns::open(&self.book.changes, &self.reasons, now)
    }

    /// The ships brought out, as probable reasons of the changes without a booking; `name_of` turns a class into the
    /// name shown.
    pub fn with_spawns(mut self, found: &[Spawn], name_of: &dyn Fn(&str) -> String) -> Ledger {
        self.probable = spawns::explain(&self.book.changes, &self.reasons, found);
        self.spawned = found.iter().map(|s| s.class.as_deref().map(name_of)).collect();
        self
    }

    /// Whether there is anything to show.
    pub fn shows(&self) -> bool {
        !self.book.changes.is_empty() || self.book.sessions.iter().any(|s| s.balance_start.is_some())
    }
}

/// The local time of day (hours and minutes) of a moment.
fn clock(seconds: i64) -> String {
    versekit_core::formats::local_time(seconds)
        .map(|t| versekit_core::formats::strftime_shown("%H:%M", &t))
        .unwrap_or_default()
}

fn plain(text: String) -> Cell {
    (text, None)
}

/// The account history of the telemetry: figures of the period, the profit by activity and by session, and the
/// changes of the balance with their reasons.
pub fn ledger_section(
    ui: &mut Ui,
    scheme: &Scheme,
    ledger: &Ledger,
    window: Window,
    shown: &mut usize,
    booking_text: &dyn Fn(&Entry) -> String,
) {
    if !ledger.shows() {
        return;
    }
    let lang = language::current();
    let book = &ledger.book;
    section(ui, scheme, &t("tb_f_titel"), "");
    small(ui, scheme, &t("tb_f_lead"));
    ui.add_space(GAP);
    let mut money_of = profit::profit(book, window.from, window.to);
    money_of.active = ledger.play(window);
    let last = book.sessions.iter().rev().find_map(|s| s.balance_end.map(|b| (b, s.end)));
    let mut cards = Vec::new();
    if let Some((balance, at)) = last {
        cards.push(tile(
            t("tb_f_stand"),
            money(balance as f64),
            tf("tb_f_stand_h", &[("0", Arg::from(moment(lang, at)))]),
        ));
    }
    cards.push(tile(
        t("tb_f_ergebnis"),
        signed(money_of.net() as f64),
        tf(
            "tb_f_ergebnis_h",
            &[("0", Arg::from(money(money_of.income as f64))), ("1", Arg::from(money(money_of.spent as f64)))],
        ),
    ));
    let below = if money_of.per_hour().is_some() {
        tf("tb_f_stunde_h", &[("0", Arg::from(playtime::as_text(money_of.active)))])
    } else {
        t("tb_f_zu_kurz")
    };
    cards.push(tile(t("tb_f_stunde"), money_of.per_hour().map_or_else(|| NONE.to_string(), signed), below));
    let wide = ui.available_width() >= cards.len() as f32 * TILE_MIN + (cards.len() as f32 - 1.0) * GAP;
    tiles(ui, scheme, &cards, if wide { cards.len() } else { 2 });
    let sessions: Vec<_> = ledger.sessions().into_iter().filter(|s| window.contains(s.start)).take(SESSIONS).collect();
    if !sessions.is_empty() {
        section(ui, scheme, &t("tb_f_sitzungen"), "");
        let rows: Vec<Vec<Cell>> = sessions
            .iter()
            .map(|session| {
                let p = &session.profit;
                let mut begin = format!(
                    "{}\n{}: {}",
                    moment(lang, session.start),
                    t("tb_k_spielzeit"),
                    playtime::as_text(p.active)
                );
                if let Some(from) = session.late() {
                    begin += &format!("\n{}", tf("tb_k_ab_gelesen", &[("0", Arg::from(clock(from)))]));
                }
                vec![
                    plain(begin),
                    plain(signed(p.net() as f64)),
                    plain(p.per_hour().map_or_else(|| NONE.to_string(), signed)),
                ]
            })
            .collect();
        let headers = [t("tb_k_beginn"), t("tb_k_ergebnis"), t("tb_k_je_stunde")];
        table(ui, "telemetrie-sitzungen", &headers, &rows, &[false, true, true]);
    }
    changes(ui, scheme, ledger, window, shown, booking_text, lang);
    ui.add_space(4.0);
    small(ui, scheme, &t("tb_f_hinweis"));
    ui.add_space(GAP);
}

/// The changes of the balance in the window, the newest first, each with its reason or the word that there is none.
fn changes(
    ui: &mut Ui,
    scheme: &Scheme,
    ledger: &Ledger,
    window: Window,
    shown: &mut usize,
    booking_text: &dyn Fn(&Entry) -> String,
    lang: Lang,
) {
    let inside: Vec<usize> =
        (0..ledger.book.changes.len()).filter(|i| window.contains(ledger.book.changes[*i].at)).rev().collect();
    if inside.is_empty() {
        return;
    }
    section(ui, scheme, &t("tb_f_verlauf"), "");
    let rows: Vec<Vec<Cell>> = inside
        .iter()
        .take(*shown)
        .map(|i| {
            let change = &ledger.book.changes[*i];
            let reason = reason_text(ledger, *i, booking_text);
            vec![
                plain(format!("{reason}\n{}", moment(lang, change.at))),
                plain(signed(change.delta() as f64)),
                plain(money(change.to as f64)),
            ]
        })
        .collect();
    let headers = [t("tb_k_aenderung"), t("s_fi_k_betrag"), t("s_fi_k_stand")];
    table(ui, "telemetrie-verlauf", &headers, &rows, &[false, true, true]);
    let left = inside.len().saturating_sub(*shown);
    if left > 0 {
        ui.add_space(4.0);
        let word = tf("s_af_mehr", &[("n", Arg::Int(left.min(PAGE) as i64))]);
        if ui.add(widgets::Button::new(&word, widgets::ButtonKind::Normal, scheme)).clicked() {
            *shown += PAGE;
        }
    }
}

/// The reason of the change `i` as the account history says it: the booking that explains it, the word that it
/// happened while nothing was read, the ship brought out as a guess, or the word that the log has none.
pub fn reason_text(ledger: &Ledger, i: usize, booking_text: &dyn Fn(&Entry) -> String) -> String {
    match ledger.reasons.get(i).copied().flatten().and_then(|k| ledger.bookings.get(k)) {
        Some(entry) => booking_text(entry),
        None if ledger.book.changes.get(i).is_some_and(|c| c.gap) => t("tb_g_luecke"),
        None => probable_text(ledger, i).unwrap_or_else(|| t("tb_g_unbekannt")),
    }
}

/// The probable reason of the change `i` without a booking: a ship brought out at a fleet terminal close in time,
/// said as a guess (a claim or its expedite costs money, bringing a ship out alone does not, and the log tells
/// neither the one nor the amount).
pub fn probable_text(ledger: &Ledger, i: usize) -> Option<String> {
    let k = ledger.probable.get(i).copied().flatten()?;
    Some(match ledger.spawned.get(k).cloned().flatten() {
        Some(ship) => tf("tb_g_schiff_vermutlich", &[("0", Arg::from(ship))]),
        None => t("tb_g_schiff_vermutlich_ohne_name"),
    })
}

/// The text of the cause of a death.
pub fn cause_text(death: &Death) -> String {
    match (&death.cause, &death.ship) {
        (Some(word), _) => {
            let key = format!("tb_u_{}", word.to_lowercase());
            if language::text_in(language::current(), &key).is_some() {
                t(&key)
            } else if word.chars().count() > LONGEST_WORD {
                format!("{}…", word.chars().take(LONGEST_WORD - 1).collect::<String>())
            } else {
                word.clone()
            }
        }
        (None, None) => t("tb_u_zu_fuss"),
        (None, Some(_)) if death.checked => t("tb_u_unbekannt"),
        (None, Some(_)) => t("tb_u_offen"),
    }
}

/// Who destroyed the ship of a death, as a sentence; `None` where the log names nobody else or a group this version
/// has no name for. `name_of` turns the class of a ship into the name shown.
pub fn killer_text(death: &Death, name_of: &dyn Fn(&str) -> String) -> Option<String> {
    let name = match death.killer.as_ref()? {
        Killer::Player(handle) => handle.clone(),
        Killer::Npc(group) => {
            let key = format!("tb_v_g_{group}");
            language::text_in(language::current(), &key)?;
            tf("tb_v_npc", &[("0", Arg::from(t(&key)))])
        }
        Killer::Ship(class) => name_of(class),
    };
    Some(tf("tb_v_durch", &[("0", Arg::from(name))]))
}

/// The sentence of a death whose ship another player destroyed, split around the handle: the handle is a link to
/// the handle search. `None` for every other killer.
fn killer_link(death: &Death) -> Option<CellLink> {
    let Some(Killer::Player(handle)) = &death.killer else { return None };
    const MARK: &str = "\u{1}";
    let sentence = tf("tb_v_durch", &[("0", Arg::from(MARK.to_string()))]);
    let (before, after) = sentence.split_once(MARK)?;
    Some(CellLink {
        before: before.to_string(),
        name: handle.clone(),
        after: after.to_string(),
        tip: t("tb_v_suche_tip"),
    })
}

/// The first cell of a death: the ship, the moment and, below them, who destroyed the ship; a player as a link
/// (on a line of its own the table draws), anyone else as text. It is the column of the table that wraps.
fn death_cell(lang: Lang, death: &Death, name_of: &dyn Fn(&str) -> String) -> (String, Option<CellLink>) {
    let ship = death.ship.as_deref().map_or_else(|| NONE.to_string(), name_of);
    let head = format!("{ship}\n{}", moment(lang, death.at));
    if let Some(link) = killer_link(death) {
        return (head, Some(link));
    }
    match killer_text(death, name_of) {
        Some(killer) => (format!("{head}\n{killer}"), None),
        None => (head, None),
    }
}

fn percent(lang: Lang, share: Option<f64>) -> String {
    share.map_or_else(|| NONE.to_string(), |s| format!("{} %", formats::count(lang, (s * 100.0).round() as i64)))
}

/// The health of the ship of a death: unknown where the game sent none (LIVE before 5.0), a dash without a ship.
fn death_health(lang: Lang, death: &versekit_core::telemetry_book::Death) -> String {
    match (death.health, &death.ship) {
        (None, Some(_)) => versekit_core::language::t_in(lang, "tb_z_unbekannt"),
        (health, _) => percent(lang, health),
    }
}

/// The ships and the deaths of the telemetry in two tables. `name_of` turns a class into the name shown;
/// `only_destroyed` is the switch that shows only the deaths with someone who destroyed the ship. Returns the
/// handle whose link was clicked.
pub fn flight_section(
    ui: &mut Ui,
    scheme: &Scheme,
    book: &Book,
    name_of: &dyn Fn(&str) -> String,
    only_destroyed: &mut bool,
    window: Option<versekit_core::finance::Window>,
) -> Option<String> {
    if book.ships.is_empty() && book.deaths.is_empty() {
        return None;
    }
    let mut clicked = None;
    let lang = language::current();
    widgets::card_title(ui, scheme, &t("tb_b_titel"));
    ui.add_space(4.0);
    small(ui, scheme, &t("tb_b_lead"));
    ui.add_space(GAP);
    let mut ships: Vec<_> = book.ships.iter().collect();
    ships.sort_by_key(|s| std::cmp::Reverse((s.flying, s.last)));
    if !ships.is_empty() {
        for s in ships {
            ui.add(egui::Label::new(egui::RichText::new(name_of(&s.class)).strong()).wrap());
            let mut parts = vec![
                format!("{}: {}", t("tb_k_flugzeit"), playtime::as_text(s.flying)),
                format!("{}: {}", t("tb_k_sitzzeit"), playtime::as_text(s.seated)),
                format!("{}: {}", t("tb_k_starts"), formats::count(lang, i64::from(s.starts))),
                format!("{}: {}", t("tb_k_landungen"), formats::count(lang, i64::from(s.landings))),
            ];
            if s.top_speed > 0.0 {
                parts.push(format!("{}: {} m/s", t("tb_k_tempo"), formats::count(lang, s.top_speed.round() as i64)));
            }
            if s.last > 0 {
                parts.push(format!("{}: {}", t("tb_k_zuletzt"), moment(lang, s.last)));
            }
            // The times and counts of a ship are kept as sums only: they stay as they are in a period.
            if window.is_some() {
                parts.push(t("s_zr_nur_gesamt"));
            }
            small(ui, scheme, &parts.join("  ·  "));
            ui.add_space(4.0);
        }
    }
    if !book.deaths.is_empty() {
        ui.add_space(GAP);
        ui.label(egui::RichText::new(t("tb_b_tode")).strong());
        widgets::switch_row_help(ui, scheme, &t("tb_v_nur"), &t("tb_v_nur_tip"), only_destroyed);
        ui.add_space(4.0);
        let deaths: Vec<&Death> = book
            .deaths
            .iter()
            .rev()
            .filter(|d| window.is_none_or(|w| w.contains(d.at)))
            .filter(|d| !*only_destroyed || killer_text(d, name_of).is_some())
            .take(30)
            .collect();
        if deaths.is_empty() {
            small(ui, scheme, &t(if window.is_some() && !*only_destroyed { "s_zr_nichts" } else { "tb_v_nur_leer" }));
        } else {
            let (rows, links): (Vec<Vec<Cell>>, Vec<Option<CellLink>>) = deaths
                .iter()
                .map(|d| {
                    let (first, link) = death_cell(lang, d, name_of);
                    (vec![plain(first), plain(death_health(lang, d)), plain(cause_text(d))], link)
                })
                .unzip();
            let headers = [t("tb_k_schiff"), t("tb_k_zustand"), t("tb_k_ursache")];
            let hit = table_with_links(ui, "telemetrie-tode", &headers, &rows, &[false, true, false], &links);
            clicked = hit.and_then(|row| links.get(row).cloned().flatten()).map(|link| link.name);
        }
    }
    ui.add_space(4.0);
    small(ui, scheme, &t("tb_b_hinweis"));
    clicked
}

/// The window of the whole book: from the first moment to the end of time.
pub fn everything() -> Window {
    Window { from: 0, to: i64::MAX }
}

#[cfg(test)]
mod tests;
