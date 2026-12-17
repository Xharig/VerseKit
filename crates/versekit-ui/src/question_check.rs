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

//! The one check of every question that stands before something is deleted or overwritten: after the click a window
//! is open, its yes is in view, and Esc takes it away. The button that asks stands at the lower edge of a low window,
//! where a question written into the page would not be seen.

use std::cell::Cell;
use std::rc::Rc;

use egui::{Rect, Vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use versekit_core::language::t;

const WINDOW: Vec2 = egui::vec2(1000.0, 360.0);
/// The room left below the button that asks.
const EDGE: f32 = 8.0;

/// Draws `add` in a page that scrolls, clicks the buttons of `open` (a menu on the way) and then `trigger`, which is
/// put at the lower edge first where `at_the_edge` says so (a menu stays where its button is). `name` says in a
/// finding which question it is.
pub(crate) fn asks_in_a_window<S>(
    name: &str,
    state: S,
    add: impl FnMut(&mut egui::Ui, &mut S),
    open: &[&str],
    trigger: &str,
    at_the_edge: bool,
) {
    asks_in_a_window_with(name, state, add, open, trigger, at_the_edge, &t("s_mlg_bestaetigen"));
}

/// [`asks_in_a_window`] for a question with a word of its own for the yes.
pub(crate) fn asks_in_a_window_with<S>(
    name: &str,
    state: S,
    mut add: impl FnMut(&mut egui::Ui, &mut S),
    open: &[&str],
    trigger: &str,
    at_the_edge: bool,
    yes: &str,
) {
    // Room added above the page (a page shorter than the window), or how far it is scrolled, once.
    let above = Rc::new(Cell::new(0.0_f32));
    let scroll = Rc::new(Cell::new(None));
    let (room, offset) = (Rc::clone(&above), Rc::clone(&scroll));
    let mut harness = Harness::builder()
        .with_size(WINDOW)
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(
            move |ui, state: &mut S| {
                let mut area = egui::ScrollArea::vertical();
                if let Some(to) = offset.take() {
                    area = area.vertical_scroll_offset(to);
                }
                area.show(ui, |ui| {
                    ui.add_space(room.get());
                    add(ui, state);
                    ui.add_space(EDGE);
                });
            },
            state,
        );
    harness.run_steps(4);
    for label in open {
        harness.get_by_label(label).click();
        harness.run_steps(8);
    }
    if at_the_edge {
        let bottom = harness.get_by_label(trigger).rect().bottom();
        let edge = WINDOW.y - EDGE;
        if bottom < edge {
            above.set(edge - bottom);
        } else {
            scroll.set(Some(bottom - edge));
        }
        harness.run_steps(6);
        let bottom = harness.get_by_label(trigger).rect().bottom();
        assert!((bottom - edge).abs() < 2.0, "{name}: the button stands at the lower edge: {bottom}");
    }
    harness.get_by_label(trigger).click();
    harness.run_steps(12);
    let screen = Rect::from_min_size(egui::Pos2::ZERO, WINDOW);
    let rect = harness.query_by_label(yes).map(|node| node.rect());
    let in_view = rect.is_some_and(|rect| screen.contains_rect(rect));
    let window = harness.ctx.memory(|memory| memory.top_modal_layer().is_some());
    assert!(window, "{name}: the question is no window");
    assert!(in_view, "{name}: the yes is not in view: {rect:?}");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(8);
    assert!(harness.query_by_label(yes).is_none(), "{name}: Esc takes the question away");
}

/// The question about a VerseKit that does not answer, in both languages: its two buttons carry the words of the
/// language files (no "Yes" and "No" of the system), "wait" answers no and the other one yes.
#[test]
fn the_question_about_a_hanging_window_has_two_buttons_of_the_language_files() {
    use versekit_core::language::{Choice, set_thread_language};
    for choice in [Choice::De, Choice::En] {
        set_thread_language(choice);
        let (wait, restart) = (t("haengt_warten"), t("haengt_beenden_neu"));
        assert!(!wait.is_empty() && !restart.is_empty() && wait != restart, "{wait} / {restart}");
        for (press, expected) in [(&wait, false), (&restart, true)] {
            let (title, text) = (t("zweitstart_haengt_titel"), t("zweitstart_haengt_text"));
            let (no, yes) = (wait.clone(), restart.clone());
            let mut harness = Harness::builder()
                .with_size(egui::vec2(520.0, 380.0))
                .with_context_setup(crate::install)
                .with_accessibility_check(false)
                .allow_missing_glyphs()
                .build_ui_state(
                    move |ui, answer: &mut Option<bool>| {
                        let scheme = versekit_core::theme::by_id("original").unwrap();
                        let asked = crate::widgets::question_dialog_labelled(
                            ui.ctx(),
                            scheme,
                            "haenger",
                            &title,
                            &text,
                            true,
                            &no,
                            &yes,
                            None,
                        );
                        *answer = asked.or(*answer);
                    },
                    None,
                );
            harness.run_steps(4);
            for word in ["Yes", "No", "Ja", "Nein"] {
                assert!(harness.query_by_label(word).is_none(), "{word} stands in the window");
            }
            harness.get_by_label(press).click();
            harness.run_steps(4);
            assert_eq!(*harness.state(), Some(expected), "{press}");
        }
    }
    set_thread_language(Choice::Auto);
}

/// The longest question of the move in the least window the program can have, in pictures (kept where
/// `VERSEKIT_PICTURES` is set), dark and light.
#[test]
fn the_question_window_in_pictures() {
    use versekit_core::language::tf;
    let mut text = tf("s_mlu_frage", &[("ort", "Area18".into()), ("m", 3_i64.into())]);
    text.push(' ');
    text.push_str(&tf("s_mlf_frage_zuviel", &[("ort", "Area18".into())]));
    let (width, height) = versekit_core::font_size::BASE_MIN_SIZE;
    for (number, scheme) in crate::test_picture::dark_and_light().into_iter().enumerate() {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply_motion(&ctx, true);
        let image = crate::test_picture::frame(&ctx, scheme, egui::vec2(width, height), 1.0, |ui| {
            let title = t("s_mlg_aktion_umziehen");
            let _ = crate::widgets::question_dialog(ui.ctx(), scheme, "bild", &title, &text, true);
        });
        assert!(ctx.memory(|memory| memory.top_modal_layer().is_some()), "a window is open");
        crate::test_picture::keep(&image, &format!("rueckfrage-{number}.png"));
    }
}
