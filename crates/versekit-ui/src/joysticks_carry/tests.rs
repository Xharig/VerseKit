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

//! The block is drawn without a window, on made-up places.

use egui::{Rect, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use versekit_core::joysticks_carry::{Gap, Kind};
use versekit_core::language::{Choice, set_thread_language};

use super::*;

fn doors() -> Gap {
    Gap {
        action: "v_toggle_all_doors".into(),
        to: "seat_general".into(),
        kind: Kind::Missing,
        wanted: vec!["kb1_lalt+o".into(), "js2_button10".into()],
        now: Vec::new(),
        conflicts: Vec::new(),
    }
}

fn locks() -> Gap {
    Gap {
        action: "v_toggle_all_doorlocks".into(),
        to: "seat_general".into(),
        kind: Kind::Missing,
        wanted: vec!["kb1_lalt+v".into()],
        now: Vec::new(),
        conflicts: vec![("kb1_lalt+v".into(), "v_eject".into())],
    }
}

fn state(copy: bool) -> CarryState {
    CarryState {
        found: vec![Source { channel: "LIVE".into(), copy, gaps: vec![doors(), locks()] }],
        ..CarryState::default()
    }
}

fn texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
    fn collect(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
        match shape {
            egui::epaint::Shape::Text(text) => out.push(text.galley.text().to_string()),
            egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut out));
    out
}

/// Draws the block a few times: its texts.
fn drawn(state: &mut CarryState, quiet: Option<&str>) -> Vec<String> {
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let scheme = versekit_core::theme::current();
    let mut shown = Vec::new();
    for _ in 0..3 {
        let mut output = ctx.run_ui(
            egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700.0, 1200.0))), ..Default::default() },
            |ui| {
                let _ = show(ui, scheme, &mut *state, quiet);
            },
        );
        output.textures_delta.clear();
        shown = texts(&output.shapes);
    }
    shown
}

/// Draws the block in a harness and clicks the button of the first place; gives what it asked.
fn clicked(mut state: CarryState, quiet: Option<String>) -> Option<usize> {
    let mut harness = Harness::builder()
        .with_size(vec2(700.0, 800.0))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(
            move |ui, asked: &mut Option<usize>| {
                let scheme = versekit_core::theme::current();
                if let Some(CarryAct::Carry(i)) = show(ui, scheme, &mut state, quiet.as_deref()) {
                    *asked = Some(i);
                }
            },
            None,
        );
    harness.run_steps(2);
    harness.get_by_label(&tf("s_bc_gewaehlt", &[("0", Arg::from(2_usize))])).click();
    harness.run_steps(2);
    *harness.state()
}

#[test]
fn the_block_says_how_many_bindings_are_missing_from_where_and_lists_them() {
    let _language = crate::language_lock();
    for (language, copy) in [(Choice::De, false), (Choice::En, false), (Choice::De, true)] {
        set_thread_language(language);
        let mut state = state(copy);
        let shown = drawn(&mut state, None);
        let sentence = tf("s_bc_fehlen", &[("0", Arg::from(3_usize)), ("1", Arg::from(place(&state.found[0]).as_str()))]);
        assert!(shown.iter().any(|s| s.contains(&sentence)), "{sentence:?} in {shown:?}");
        assert!(shown.iter().any(|s| s.contains(&line_of(&doors()))), "the list: {shown:?}");
        // The row whose key another action holds says so.
        assert!(shown.iter().any(|s| s.contains(&line_of(&locks())) && s.contains("v_eject")), "the conflict: {shown:?}");
    }
    set_thread_language(Choice::De);
    let shown = drawn(&mut state(true), None);
    let named = tf("s_bc_quelle_sicherung", &[("0", Arg::from("LIVE"))]);
    assert!(shown.iter().any(|s| s.contains(&named)), "the copy is named: {shown:?}");
    set_thread_language(Choice::Auto);
}

#[test]
fn a_click_on_the_button_asks_for_the_carrying_and_while_the_game_runs_it_does_not() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    assert_eq!(clicked(state(false), None), Some(0));
    let reason = t("s_bc_weg");
    assert_eq!(clicked(state(false), Some(reason.clone())), None);
    let shown = drawn(&mut state(false), Some(&reason));
    assert!(shown.contains(&reason), "{shown:?}");
    set_thread_language(Choice::Auto);
}

#[test]
fn without_anything_missing_the_block_draws_nothing() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let mut empty = CarryState::default();
    assert!(!empty.shows());
    let shown = drawn(&mut empty, None);
    assert!(!shown.iter().any(|s| s.contains(&t("s_bc_titel"))), "{shown:?}");
    set_thread_language(Choice::Auto);
}

fn found(remembered: bool) -> Found {
    Found {
        channel: "LIVE".into(),
        mark: "one".into(),
        remembered: remembered.then(|| ("10.12.2026".into(), versekit_core::joysticks_memory::Compare::default())),
        changes: vec![Changed {
            action: "v_toggle_all_doors".into(),
            group: "seat_general".into(),
            old: "kb1_n".into(),
            new: "kb1_g".into(),
            new_taken: None,
            old_taken: None,
            old_own: false,
        }],
        against: String::new(),
    }
}

fn with_memory(remembered: bool) -> CarryState {
    CarryState { memory: Some(found(remembered)), remind: true, looked: true, ..CarryState::default() }
}

/// Draws the memory and the changed keys, clicks `words` one after the other; gives what was asked last.
fn asked_after(state: CarryState, words: Vec<String>) -> Option<CarryAct> {
    let mut state = state;
    let mut harness = Harness::builder()
        .with_size(vec2(800.0, 900.0))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(
            move |ui, asked: &mut Option<CarryAct>| {
                let scheme = versekit_core::theme::current();
                let one = show_changes(ui, scheme, &mut state, None, None);
                let two = show_memory(ui, scheme, &state, None, None);
                if let Some(act) = one.or(two) {
                    *asked = Some(act);
                }
            },
            None,
        );
    harness.run_steps(2);
    for word in words {
        // The switch and its name carry the same words: the switch stands last.
        harness.get_all_by_label(&word).last().expect("on the screen").click();
        harness.run_steps(2);
    }
    harness.state().clone()
}

#[test]
fn a_changed_factory_key_is_kept_only_when_it_is_ticked() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let line = change_line(&found(false).changes[0], None);
    assert!(line.contains("kb1_n → kb1_g"), "{line}");
    let none = tf("s_bs_behalten", &[("0", Arg::from(0_usize))]);
    assert_eq!(asked_after(with_memory(false), vec![none]), None, "nothing ticked, nothing asked");
    let one = tf("s_bs_behalten", &[("0", Arg::from(1_usize))]);
    assert_eq!(asked_after(with_memory(false), vec![line, one]), Some(CarryAct::KeepOld));
    set_thread_language(Choice::Auto);
}

#[test]
fn the_memory_asks_to_remember_and_switches_the_reminder() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    assert_eq!(asked_after(with_memory(false), vec![t("s_bm_merken")]), Some(CarryAct::Remember));
    assert_eq!(asked_after(with_memory(true), vec![t("s_bm_neu_merken")]), Some(CarryAct::Remember));
    assert_eq!(asked_after(with_memory(true), vec![t("s_be_schalter")]), Some(CarryAct::Remind(false)));
    set_thread_language(Choice::Auto);
}

#[test]
fn the_keyboard_marks_take_the_lost_and_the_moved_keys_only() {
    let mut state = state(false);
    state.memory = Some(found(false));
    let marks = state.marks();
    let keys: Vec<&str> = marks.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(keys, ["lalt+o", "lalt+v", "n"], "no stick lines: {marks:?}");
    assert_eq!(marks[2].1, Mark::Moved { action: "v_toggle_all_doors".into(), to: "g".into() });
}
