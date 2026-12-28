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

//! The trade routes of the Basetool in the whole window: nothing sticks out at the right, in every size of the text
//! in its smallest window, in both languages, on every part.

use std::time::{Duration, Instant};

use versekit_core::basetool::scopes;
use versekit_core::font_size;
use versekit_core::language::{Choice, set_thread_language};

use super::SamplePage;
use super::docking::tests::draw;

/// Draws until every answer of the Basetool is there.
fn settle(page: &mut SamplePage, size: (f32, f32)) -> (f32, usize) {
    let end = Instant::now() + crate::wait_limit();
    loop {
        let (overflow, texts) = draw(page, size.0, size.1);
        if page.routes.basetool().answered() {
            return (overflow, texts.len());
        }
        assert!(Instant::now() < end, "answered in time");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn nothing_sticks_out_in_any_size_and_language() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let (_double, wire, _dir) = crate::basetool_routes::tests::over_double("groessen", scopes::SCOPES_ROUTES);
    let mut page = SamplePage::preview();
    page.connect_wire(wire);
    page.trade_trips = true;
    page.go_to("hf_verkauf");
    let usual = (1280.0, 820.0);
    settle(&mut page, usual);
    page.routes.basetool().choose(true);
    settle(&mut page, usual);
    page.routes.basetool().search_now();
    settle(&mut page, usual);
    page.routes.basetool().desk_mut().save(0, &["Abendrunde"; 5].join(" "), "Notiz");
    settle(&mut page, usual);
    page.routes.basetool().desk_mut().fly(0);
    settle(&mut page, usual);
    let mut wrong = Vec::new();
    let mut drawn = 0;
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        for points in font_size::POINTS_RANGE.0..=font_size::POINTS_RANGE.1 {
            page.size = points;
            for tab in 0..4 {
                page.routes.basetool().part_shown(tab);
                let (overflow, texts) = settle(&mut page, font_size::min_window(points));
                drawn += texts;
                assert!(page.routes.basetool().active());
                if overflow > 0.5 {
                    wrong.push(format!("{language:?} {points} part {tab}: {overflow:.0}"));
                }
            }
        }
    }
    set_thread_language(Choice::De);
    assert!(drawn > 1000 && wrong.is_empty(), "{drawn} {wrong:#?}");
}
