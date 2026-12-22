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

//! A date on a page in German reads `20.12.2026`, never `2026-12-20`: every page of the main window with the
//! sample data, drawn without a window, is searched for the year-first form. File names, formats of files and
//! exports are not drawn as dates and keep their form.

use egui::epaint::Shape;
use egui::vec2;
use egui_kittest::Harness;
use versekit_core::language::{Choice, set_thread_language};
use versekit_core::theme;
use versekit_ui::sample::SamplePage;

/// Frames a page gets to settle before it is read.
const SETTLE_FRAMES: usize = 6;

/// A window like the usual one, in interface points.
const WINDOW: egui::Vec2 = vec2(1280.0, 820.0);

/// Texts that show the year-first form on purpose: the page, how the text begins and the reason.
const ALLOWED: [(&str, &str, &str); 1] = [(
    "hf_st_flugbuch",
    "Flugbuch · Sitzung vom ",
    "the text of the export of a session, in the form of the files (UTC stamps)",
)];

/// Adds the text of `shape` to `into`, one entry per drawn piece of text.
fn add_texts(shape: &Shape, into: &mut Vec<String>) {
    match shape {
        Shape::Text(text) => into.push(text.galley.job.text.clone()),
        Shape::Vec(shapes) => shapes.iter().for_each(|inner| add_texts(inner, into)),
        _ => {}
    }
}

/// True where `text` holds four digits, a dash, two digits, a dash and two digits that stand alone as a date.
fn has_year_first_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() < 10 {
        return false;
    }
    (0..=bytes.len() - 10).any(|at| {
        let part = &bytes[at..at + 10];
        let digits = |range: std::ops::Range<usize>| part[range].iter().all(u8::is_ascii_digit);
        let before = at == 0 || !bytes[at - 1].is_ascii_digit();
        let after = at + 10 == bytes.len() || !bytes[at + 10].is_ascii_digit();
        before && after && digits(0..4) && part[4] == b'-' && digits(5..7) && part[7] == b'-' && digits(8..10)
    })
}

/// The drawn texts of one page, as the German interface shows them.
fn texts_of(key: &str) -> Vec<String> {
    let mut page = SamplePage::preview();
    page.go_to(key);
    let mut harness = Harness::builder()
        .with_size(WINDOW)
        .with_context_setup(versekit_ui::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(
            |ui, page: &mut SamplePage| {
                let _ = page.show(ui);
            },
            page,
        );
    for _ in 0..SETTLE_FRAMES {
        harness.step();
    }
    let mut texts = Vec::new();
    for clipped in &harness.output().shapes {
        add_texts(&clipped.shape, &mut texts);
    }
    texts
}

/// The texts of every page in German that read a date year first.
fn year_first_dates() -> Vec<String> {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let mut found = Vec::new();
    for key in SamplePage::page_keys() {
        let name = if key.is_empty() { "(overview)" } else { key };
        for text in texts_of(key) {
            let allowed = ALLOWED.iter().any(|(page, start, _)| *page == name && text.starts_with(start));
            if has_year_first_date(&text) && !allowed {
                found.push(format!("{name}: {text:?}"));
            }
        }
    }
    set_thread_language(Choice::Auto);
    found
}

#[test]
fn no_page_in_german_shows_a_date_year_first() {
    let found = year_first_dates();
    assert!(found.is_empty(), "Datum als JJJJ-MM-TT auf einer deutschen Seite:\n{}", found.join("\n"));
}

/// The scan sees the form in a drawn text, with the text around it, and leaves other numbers alone.
#[test]
fn the_date_scan_finds_the_year_first_form() {
    assert!(has_year_first_date("Gemerkt am 2026-12-20 15:57, Sticks: 3."));
    assert!(has_year_first_date("2026-12-20"));
    assert!(!has_year_first_date("Gemerkt am 20.12.2026 15:57"));
    assert!(!has_year_first_date("Version 5.13.0, 2026-12 und 12-20-2026"));
    assert!(!has_year_first_date("12026-12-201"));
    let mut harness = Harness::builder().with_accessibility_check(false).allow_missing_glyphs().build_ui(|ui| {
        versekit_ui::install(ui.ctx());
        ui.label("Gemerkt am 2026-12-20 15:57, Sticks: 3.");
    });
    harness.step();
    let mut texts = Vec::new();
    for clipped in &harness.output().shapes {
        add_texts(&clipped.shape, &mut texts);
    }
    assert!(texts.iter().any(|text| has_year_first_date(text)), "{texts:?}");
}
