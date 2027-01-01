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

//! The rule of long lists, over every page of the menu and every tab: search fields and column heads stay while
//! the list scrolls, and a long page leads back to its top. A new page of the menu is checked by itself; a new
//! file with a search field or a column head is found by the look at the sources.

use std::collections::BTreeSet;
use std::path::Path;

use egui::{Event, MouseWheelUnit, Pos2, RawInput, Rect, vec2};

use super::{ASOP_PAGE, NAV, SamplePage, TABBED_PAGES, TOP_PAGE};
use crate::scrolling::probe;

/// Fields that ask something and filter no list, so they may scroll with their page: (page, text key, reason).
const SCROLLS_ALONG: &[(&str, &str, &str)] = &[
    ("hf_bergbau", "s_pl_signatur", "the calculator of a signature answers in its own card"),
    ("hf_handlesuche", "s_hq_feld_hinweis", "the query that is sent to look a handle up"),
];

/// Source files that draw a search field or a column head without a head that stays: (file, reason).
const WITHOUT_HEAD: &[(&str, &str)] = &[
    ("widgets.rs", "draws the two controls itself"),
    ("handle_search.rs", "the query that is sent to look a handle up filters no list"),
    ("shopping_page.rs", "the search inside a template adds a part and belongs to its card"),
    ("stick_map_page.rs", "the search marks bindings in the drawing of a stick; the page has no list"),
];

/// Sources with a scroll area that does not go through [`crate::widgets::scroll_area`]: (file, reason).
const OWN_SCROLL_AREA: &[(&str, &str)] = &[
    ("widgets.rs", "the shared area and short drop-down lists"),
    ("memo_view.rs", "the note that also stands over the game"),
    ("question_check.rs", "the stage of a test"),
];

/// The usual sizes of the window: a head has to stay in each of them.
const SIZES: [(f32, f32); 2] = [(1280.0, 720.0), (1100.0, 600.0)];

fn pages() -> Vec<&'static str> {
    let mut pages = vec!["", "hf_wasistneu", "hf_diagnose", ASOP_PAGE, TOP_PAGE.0];
    pages.extend(NAV.iter().flat_map(|(_, entries)| entries.iter().map(|(page, _)| *page)));
    pages
}

fn frame(ctx: &egui::Context, page: &mut SamplePage, size: egui::Vec2, events: Vec<Event>) {
    let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), events, ..Default::default() };
    let mut output = ctx.run_ui(input, |ui| {
        page.show(ui);
    });
    output.textures_delta.clear();
}

/// The pointer over the middle of the page, and the wheel far down.
fn wheel(size: egui::Vec2) -> Vec<Event> {
    vec![
        Event::PointerMoved(Pos2::new(size.x * 0.6, size.y * 0.7)),
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, -100_000.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

/// The frames of a click: the pointer comes, presses, lets go, and the page follows.
fn click(at: Pos2) -> Vec<Vec<Event>> {
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    vec![vec![Event::PointerMoved(at)], vec![button(true)], vec![button(false)], Vec::new(), Vec::new(), Vec::new()]
}

/// What is wrong with one page (and tab): controls that scroll along, no way back to the top, or one that does
/// not lead there.
fn faults(key: &str, tab: usize, size: egui::Vec2) -> Vec<String> {
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let mut page = SamplePage::preview();
    page.page = key.to_string();
    if let Some(which) = TABBED_PAGES.iter().position(|(p, ..)| *p == key) {
        page.tab_of[which] = tab;
    }
    // A fixed state of the catalog build: another test of the same process may build one, and its strip would move
    // the list between two frames.
    page.show_catalog_build(None, None);
    for _ in 0..4 {
        probe::take();
        probe::take_areas();
        frame(&ctx, &mut page, size, Vec::new());
    }
    let mut faults: Vec<String> = probe::take()
        .into_iter()
        .filter(|control| control.in_scroll && !control.in_head)
        .filter(|control| {
            !SCROLLS_ALONG.iter().any(|(p, word, _)| *p == key && versekit_core::language::t(word) == control.text)
        })
        .map(|control| format!("{key}/{tab} {}x{} head:{}", size.x, size.y, control.text))
        .collect();
    // The wheel runs out over many frames: a click before its end would be undone by the rest of the turn.
    for _ in 0..4 {
        frame(&ctx, &mut page, size, wheel(size));
    }
    for _ in 0..120 {
        frame(&ctx, &mut page, size, Vec::new());
        if !ctx.input(|i| i.is_scrolling()) {
            break;
        }
    }
    probe::take_areas();
    frame(&ctx, &mut page, size, vec![Event::PointerGone]);
    let areas = probe::take_areas();
    for area in &areas {
        if area.offset >= area.view && area.view >= 160.0 && area.button.is_none() {
            faults.push(format!("{key}/{tab} {}x{} button:{:.0}", size.x, size.y, area.offset));
        }
    }
    let screen = Rect::from_min_size(Pos2::ZERO, size);
    for area in areas {
        let Some(at) = area.button.map(|button| button.center()).filter(|at| screen.contains(*at)) else { continue };
        for events in click(at) {
            frame(&ctx, &mut page, size, events);
        }
        probe::take_areas();
        frame(&ctx, &mut page, size, Vec::new());
        let now = probe::take_areas().into_iter().find(|shown| shown.id == area.id).map(|shown| shown.offset);
        if now != Some(0.0) {
            faults.push(format!("{key}/{tab} {}x{} click:{:.0} -> {now:?}", size.x, size.y, area.offset));
        }
    }
    faults
}

#[test]
fn no_long_list_scrolls_its_head_away_and_each_leads_back_up() {
    let mut views = Vec::new();
    for key in pages() {
        let tabs = TABBED_PAGES.iter().find(|(p, ..)| *p == key).map_or(1, |(_, _, tabs)| tabs.len());
        views.extend((0..tabs).flat_map(|tab| SIZES.map(|(width, height)| (key, tab, vec2(width, height)))));
    }
    // What the probe notes stays in its thread, so the pages can be looked at side by side.
    let next = std::sync::atomic::AtomicUsize::new(0);
    let look = || {
        // Language, scheme, contrast and motion are shared by all tests: each looker keeps its own, so no other test
        // changes the layout between two frames.
        let _language = crate::language_lock();
        let mut found = Vec::new();
        while let Some((key, tab, size)) = views.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            found.extend(faults(key, *tab, *size));
        }
        found
    };
    let found: BTreeSet<String> = std::thread::scope(|scope| {
        let lookers: Vec<_> = (0..4).map(|_| scope.spawn(look)).collect();
        lookers.into_iter().flat_map(|looker| looker.join().expect("a page panicked")).collect()
    });
    assert!(found.is_empty(), "{}:\n{}", found.len(), found.iter().cloned().collect::<Vec<_>>().join("\n"));
}

/// The sources of the UI without their tests, as (path under `src`, text).
fn sources(dir: &Path, root: &Path, into: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).expect("sources").flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, root, into);
            continue;
        }
        let name = path.strip_prefix(root).expect("below src").to_string_lossy().replace('\\', "/");
        if !name.ends_with(".rs") || name.ends_with("tests.rs") || name == "scrolling.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("source").replace("\r\n", "\n");
        let code = text.split("\n#[cfg(test)]\nmod ").next().unwrap_or_default().to_string();
        into.push((name, code));
    }
}

fn all_sources() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    sources(&root, &root, &mut found);
    found
}

#[test]
fn every_file_with_a_search_field_or_column_head_keeps_it_at_the_top() {
    // A file may draw its controls in a helper that another file puts into the head: the module counts.
    let files = all_sources();
    let module = |name: &str| name.trim_end_matches(".rs").split('/').next().unwrap_or_default().to_string();
    let with_head: BTreeSet<String> =
        files.iter().filter(|(_, code)| code.contains("pinned_head(")).map(|(name, _)| module(name)).collect();
    let without: Vec<&String> = files
        .iter()
        .filter(|(_, code)| code.contains("search_field(") || code.contains("sort_head("))
        .map(|(name, _)| name)
        .filter(|name| !with_head.contains(&module(name)))
        .filter(|name| !WITHOUT_HEAD.iter().any(|(file, _)| file == name))
        .collect();
    assert!(without.is_empty(), "ohne festen Kopf: {without:?}");
}

#[test]
fn every_scroll_area_of_a_page_is_the_shared_one() {
    let mut own = Vec::new();
    for (name, code) in all_sources() {
        if OWN_SCROLL_AREA.iter().any(|(file, _)| *file == name) {
            continue;
        }
        // An area shown by itself: its chain runs into `show` before the statement ends.
        let at_once = ["ScrollArea::vertical()", "ScrollArea::both()"].iter().any(|start| {
            code.match_indices(start).any(|(at, _)| {
                let chain = code[at..].split([';', '|']).next().unwrap_or_default();
                chain.contains(".show")
            })
        });
        // Or one that was built first.
        let later = ["area.show(", "area.show_viewport(", "area.show_rows(", "scroll.show("]
            .iter()
            .any(|shown| code.contains(shown));
        if at_once || later {
            own.push(name);
        }
    }
    assert!(own.is_empty(), "eigene Scrollbereiche ohne „Nach oben“: {own:?}");
}
