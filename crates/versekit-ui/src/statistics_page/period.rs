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

//! The period of the statistics pages: the bar at the top right, the line that names the period, the fields and the
//! calendar of the own period, and the line of a change under a figure.

use std::cmp::Ordering;

use egui::{RichText, TextStyle, Ui};
use versekit_core::finance::{self, DAY, Window};
use versekit_core::jsonio::Value;
use versekit_core::language::{self, Arg, t, tf};
use versekit_core::paths::{Host, Paths};
use versekit_core::stats_period::{self, Span};
use versekit_core::stats_report as report;
use versekit_core::theme::{IconTint, Scheme};

use crate::layout::GAP;
use crate::widgets::{self, ButtonKind};
use crate::{color, icons};

const SPAN_SETTING: &str = "statistik_zeitraum";
const FROM_SETTING: &str = "statistik_von";
const TO_SETTING: &str = "statistik_bis";

/// What the user chose.
#[derive(Clone, Debug, Default)]
pub(super) struct Choice {
    pub span: Span,
    /// The two days of the own period as typed.
    pub from: String,
    pub to: String,
}

impl Choice {
    pub fn of(paths: &Paths) -> Choice {
        Choice {
            span: paths.setting(SPAN_SETTING).and_then(|word| Span::from_word(&word)).unwrap_or_default(),
            from: paths.setting(FROM_SETTING).unwrap_or_default(),
            to: paths.setting(TO_SETTING).unwrap_or_default(),
        }
    }

    fn keep(&self, host: Option<&Host>) {
        let Some(host) = host else { return };
        let paths = Paths::new(host.clone());
        paths.set_setting(SPAN_SETTING, Value::str(self.span.word()));
        paths.set_setting(FROM_SETTING, Value::str(self.from.as_str()));
        paths.set_setting(TO_SETTING, Value::str(self.to.as_str()));
    }

    /// The window shown and the one before it; `None` for "all" and while the own period lacks a day.
    pub fn windows(&self, now: i64) -> Option<(Window, Window)> {
        let custom = day_of(&self.from).zip(day_of(&self.to));
        stats_period::windows(self.span, now, custom, &finance::local_offset)
    }
}

/// The start of the local day a text names.
fn day_of(text: &str) -> Option<i64> {
    let (year, month, day) = finance::parse_date(text)?;
    finance::day_of_date(year, month, day, &finance::local_offset)
}

fn name(span: Span) -> String {
    t(match span {
        Span::Week => "s_zr_woche",
        Span::Month => "s_zr_monat",
        Span::Year => "s_zr_jahr",
        Span::All => "s_zr_alles",
        Span::Custom => "s_zr_eigener",
    })
}

/// A line of text at the right, wrapped where it is too long.
fn right_line(ui: &mut Ui, scheme: &Scheme, text: &str) {
    let width = widgets::one_line_width(ui, RichText::new(text).small(), TextStyle::Small);
    let room = ui.available_width();
    ui.horizontal(|ui| {
        ui.add_space((room - width - 1.0).max(0.0));
        ui.add(egui::Label::new(RichText::new(text).small().color(color(scheme.sub))).wrap());
    });
}

/// The bar, the fields of the own period and the line that names the period. `since` is the first moment recorded,
/// for "all".
pub(super) fn bar(
    ui: &mut Ui,
    scheme: &Scheme,
    choice: &mut Choice,
    host: Option<&Host>,
    now: i64,
    since: Option<i64>,
) {
    let names = Span::ALL.map(name);
    let gap = ui.spacing().item_spacing.x;
    let wanted: f32 =
        names.iter().map(|n| widgets::button_size(ui, scheme, ButtonKind::Normal, n).x + gap).sum::<f32>();
    let room = ui.available_width();
    ui.horizontal_wrapped(|row| {
        if wanted < room {
            row.add_space(room - wanted);
        }
        for (span, text) in Span::ALL.into_iter().zip(&names) {
            let kind = if choice.span == span { ButtonKind::Strong } else { ButtonKind::Normal };
            if row.add(widgets::Button::new(text, kind, scheme)).clicked() && choice.span != span {
                choice.span = span;
                choice.keep(host);
            }
        }
    });
    if choice.span == Span::Custom {
        let before = (choice.from.clone(), choice.to.clone());
        ui.horizontal_wrapped(|row| {
            field(row, scheme, "von", &mut choice.from, ("s_fi_von", "s_fi_von_hint"), now);
            field(row, scheme, "bis", &mut choice.to, ("s_fi_bis", "s_fi_bis_hint"), now);
        });
        if before != (choice.from.clone(), choice.to.clone()) {
            choice.keep(host);
        }
    }
    let lang = language::current();
    let spanned = |from: i64, to: i64| {
        tf(
            "s_zr_spanne",
            &[("0", Arg::from(report::local_day(lang, from))), ("1", Arg::from(report::local_day(lang, to)))],
        )
    };
    match choice.windows(now) {
        Some((window, _)) => {
            let days = stats_period::days(window);
            let compared =
                if days == 1 { t("s_zr_vergleich_1") } else { tf("s_zr_vergleich", &[("0", Arg::from(days))]) };
            right_line(ui, scheme, &format!("{} · {compared}", spanned(window.from, window.to - 1)));
        }
        None if choice.span == Span::All => {
            if let Some(since) = since {
                right_line(ui, scheme, &spanned(since, now));
            }
        }
        None => right_line(ui, scheme, &t("s_zr_wahl")),
    }
    ui.add_space(GAP);
}

/// One day of the own period: its name, the field and the button of the calendar.
fn field(ui: &mut Ui, scheme: &Scheme, id: &str, text: &mut String, keys: (&str, &str), now: i64) {
    let label = ui.label(t(keys.0));
    let unreadable = (!text.trim().is_empty() && day_of(text).is_none()).then(|| t("s_fi_datum_falsch"));
    widgets::checked_field(ui, scheme, text, &t(keys.1), 130.0, unreadable.as_deref()).labelled_by(label.id);
    let button = ui.add(widgets::Button::new(&t("s_zr_kalender"), ButtonKind::Normal, scheme));
    egui::Popup::from_toggle_button_response(&button)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| calendar(ui, scheme, id, text, now));
}

/// A month to pick a day of, with the arrows to the months around it.
fn calendar(ui: &mut Ui, scheme: &Scheme, id: &str, text: &mut String, now: i64) {
    let offset = &finance::local_offset;
    let key = ui.make_persistent_id(("statistik-kalender", id));
    let shown = day_of(text).unwrap_or(now);
    let back: i64 = ui.data(|data| data.get_temp(key)).unwrap_or(0);
    let first = finance::month_start(shown, back, offset);
    let next = finance::month_start(shown, back - 1, offset);
    let months = t("s_zr_monate");
    let Some(date) = versekit_core::formats::local_time(first) else { return };
    ui.horizontal(|ui| {
        if widgets::icon_button(ui, scheme, "chevron-left", &t("s_zr_monat_zurueck")).clicked() {
            ui.data_mut(|data| data.insert_temp(key, back + 1));
        }
        let month = months.split(',').nth(date.month.saturating_sub(1) as usize).unwrap_or_default();
        ui.label(RichText::new(format!("{month} {}", date.year)).strong());
        if widgets::icon_button(ui, scheme, "chevron-right", &t("s_zr_monat_vor")).clicked() {
            ui.data_mut(|data| data.insert_temp(key, back - 1));
        }
    });
    let days = t("s_sx_tage");
    let lead = report::local_weekday(first);
    egui::Grid::new(key).spacing(egui::vec2(2.0, 2.0)).show(ui, |grid| {
        for day in days.split(',') {
            grid.label(RichText::new(day).small().color(color(scheme.sub)));
        }
        grid.end_row();
        for _ in 0..lead {
            grid.label("");
        }
        let mut column = lead;
        let mut day = first;
        let mut number = 1;
        while day < next {
            let chosen = day_of(text) == Some(day);
            if grid.add(egui::Button::selectable(chosen, number.to_string())).clicked() {
                *text = report::local_day(language::current(), day);
                egui::Popup::close_all(grid.ctx());
            }
            column += 1;
            if column == 7 {
                column = 0;
                grid.end_row();
            }
            number += 1;
            day = finance::day_start(day + DAY / 2 * 3, offset);
        }
    });
}

/// How a figure changed against the period before: the direction and the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Change {
    way: Ordering,
    text: String,
}

/// The change from `then` to `now`, the amount written by `write`.
pub(super) fn change(now: i64, then: i64, write: impl Fn(i64) -> String) -> Change {
    let way = now.cmp(&then);
    let sign = match way {
        Ordering::Greater => "+",
        Ordering::Less => "−",
        Ordering::Equal => "±",
    };
    Change { way, text: format!("{sign}{}", write(now.saturating_sub(then).abs())) }
}

/// The arrow and the text of a change.
pub(super) fn change_line(ui: &mut Ui, scheme: &Scheme, change: &Change) {
    let icon = match change.way {
        Ordering::Greater => "arrow-up-right",
        Ordering::Less => "arrow-down-right",
        Ordering::Equal => "minus",
    };
    // A row as tall as its text: a layout over the whole room would push the rest of the page away.
    ui.horizontal_wrapped(|ui| {
        let size = ui.text_style_height(&TextStyle::Small);
        if let Some(image) = icons::themed(icon, scheme, IconTint::Normal, size) {
            ui.add(image);
        }
        ui.label(RichText::new(&change.text).small().color(color(scheme.sub)));
    });
}
