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

//! The block "Füllstand der Orte" of the stock page: for every place the Game.log has named, how much of its
//! capacity the stock there uses (`versekit_core::stock_journal::fill`). The capacity comes from the log.

use egui::{RichText, Ui};
use versekit_core::formats;
use versekit_core::language::{self, Arg, t, tf};
use versekit_core::stock_journal::fill::{Level, PlaceFill};
use versekit_core::theme::Scheme;

use super::{StockState, fold};
use crate::color;
use crate::widgets;

/// The widest the bar of a place gets.
const BAR_WIDTH: f32 = 260.0;

impl StockState {
    /// Is there a fill of a place to show: the reading of the stock lines is on and the log named one.
    pub(super) fn fills_shown(&self) -> bool {
        self.sugg.paths.as_ref().is_some_and(versekit_core::stock_journal::enabled) && !self.sugg.fills.is_empty()
    }
}

/// The name a place is shown under: the name of the list, else its number.
fn place_name(place: &PlaceFill) -> String {
    match &place.name {
        Some(name) => name.clone(),
        None => tf("s_mlf_ort_nummer", &[("nummer", Arg::from(place.place.as_str()))]),
    }
}

fn level_text(scheme: &Scheme, level: Level) -> Option<(String, egui::Color32)> {
    match level {
        Level::Fine => None,
        Level::Nearly => Some((t("s_mlf_fast_voll"), color(scheme.yellow))),
        Level::Full => Some((t("s_mlf_voll"), color(scheme.red_text()))),
    }
}

/// Seconds since 1970 (UTC) now.
fn now_seconds() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// "Stand 14:05" for a reading of today, "Stand 30.11.2026 14:05" (German) or "As of 2026-11-30 14:05" for an older
/// one; the time as the clock setting shows it.
fn stand_text(lang: language::Lang, time: i64, now: i64) -> String {
    let day = |seconds: i64| {
        formats::local_time(seconds).map(|t| formats::strftime("%Y-%m-%d", &t)).unwrap_or_default()
    };
    let shown = if day(time) == day(now) {
        formats::local_time(time).map(|t| formats::strftime_shown("%H:%M", &t)).unwrap_or_default()
    } else {
        formats::date_time(lang, time as f64)
    };
    tf("s_mlf_stand", &[("zeit", Arg::from(shown))])
}

/// One place: name, numbers, the time of the reading, the word for a place that is nearly full or full, and the bar
/// below.
fn place_row(ui: &mut Ui, scheme: &Scheme, place: &PlaceFill) {
    let lang = language::current();
    let name = place_name(place);
    let numbers = tf(
        "s_mlf_zeile",
        &[
            ("belegt", Arg::from(super::relocation::scu_text(lang, place.used))),
            ("grenze", Arg::from(super::relocation::scu_text(lang, place.capacity))),
        ],
    );
    let stand = stand_text(lang, place.time, now_seconds());
    ui.horizontal_wrapped(|row| {
        row.label(RichText::new(&name).strong());
        row.add(egui::Label::new(RichText::new(numbers).color(color(scheme.sub))).wrap());
        // The value comes with a drag in the inventory of the place, not with storing or equipping: so it says when.
        row.add(egui::Label::new(RichText::new(stand).small().color(color(scheme.sub))).wrap());
        if let Some((word, tint)) = level_text(scheme, place.level()) {
            row.add(egui::Label::new(RichText::new(word).strong().color(tint)).wrap());
        }
    });
    let width = BAR_WIDTH.min(ui.available_width());
    widgets::progress(ui, scheme, place.share().min(1.0) as f32, width, &name);
    ui.add_space(4.0);
}

/// The folded block above the list; nothing while there is no fill to show.
pub(super) fn show(ui: &mut Ui, scheme: &Scheme, state: &mut StockState) {
    if !state.fills_shown() {
        return;
    }
    let total = state.sugg.fills.len();
    let warned = state.sugg.fills.iter().filter(|p| p.level() != Level::Fine).count();
    let title = if warned > 0 {
        tf("s_mlf_titel_warn", &[("n", Arg::from(total)), ("m", Arg::from(warned))])
    } else {
        tf("s_mlf_titel", &[("n", Arg::from(total))])
    };
    let places = &state.sugg.fills;
    fold(ui, &title, &mut state.fill_open, |ui| {
        widgets::hint(ui, scheme, &t("s_mlf_hilfe"));
        for place in places {
            place_row(ui, scheme, place);
        }
    });
    ui.add_space(super::GAP);
}

#[cfg(test)]
mod tests {
    use versekit_core::language::{Lang, with_language};

    use super::*;

    /// 2026-11-30 12:00 UTC: midday, so the same local day wherever the test runs within a few hours.
    const READ: i64 = 1_796_040_000;

    /// A reading of today shows only the time ("Stand 12:00" / "As of 12:00"), an older one the date as well, in both
    /// languages.
    #[test]
    fn the_stand_of_a_place_is_the_time_today_and_the_date_with_it_later() {
        let hhmm = formats::local_time(READ).map(|t| formats::strftime_shown("%H:%M", &t)).expect("time");
        let de_today = with_language(Lang::De, || stand_text(Lang::De, READ, READ + 60));
        let en_today = with_language(Lang::En, || stand_text(Lang::En, READ, READ + 60));
        assert_eq!(de_today, format!("Stand {hhmm}"));
        assert_eq!(en_today, format!("As of {hhmm}"));
        let later = READ + 3 * 86_400;
        let de_old = with_language(Lang::De, || stand_text(Lang::De, READ, later));
        let en_old = with_language(Lang::En, || stand_text(Lang::En, READ, later));
        assert!(de_old.starts_with("Stand ") && de_old.contains("2026") && de_old.contains(&hhmm), "{de_old}");
        assert!(en_old.starts_with("As of ") && en_old.contains("2026") && en_old.contains(&hhmm), "{en_old}");
        assert_ne!(de_old, de_today);
    }

    /// The help of the block says that the value comes only with a drag in the inventory of the place.
    #[test]
    fn the_help_says_that_the_value_comes_only_when_an_item_is_dragged() {
        let de = with_language(Lang::De, || t("s_mlf_hilfe"));
        let en = with_language(Lang::En, || t("s_mlf_hilfe"));
        assert!(de.contains("Ziehen") && de.contains("Einlagern"), "{de}");
        assert!(en.contains("dragged") && en.contains("storing"), "{en}");
    }
}
