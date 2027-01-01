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

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use versekit_core::theme;

use super::*;
use crate::widgets;

const HEIGHT: f32 = 400.0;

/// What a frame of the stage left behind.
#[derive(Default)]
struct Stage {
    /// Height of the head and number of rows of the list.
    head: f32,
    rows: usize,
    head_top: f32,
    view_top: f32,
    view_bottom: f32,
    last_row: f32,
    jump: Option<usize>,
    jumped: Option<f32>,
    after: f32,
}

fn stage(head: f32, rows: usize) -> Harness<'static, Stage> {
    let mut harness = Harness::builder()
        .with_size(vec2(600.0, HEIGHT))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, stage: &mut Stage| {
                let scheme = theme::current();
                let area = egui::ScrollArea::vertical().id_salt("stage").auto_shrink([false, false]);
                widgets::scroll_area(ui, scheme, area, |ui| {
                    stage.view_top = ui.clip_rect().top();
                    stage.view_bottom = ui.clip_rect().bottom();
                    pinned_head(
                        ui,
                        scheme,
                        "list",
                        scheme.bg,
                        stage,
                        |ui, stage| {
                            let (_, rect) = ui.allocate_space(vec2(100.0, stage.head));
                            stage.head_top = rect.top();
                        },
                        |ui, stage, ()| {
                            for row in 0..stage.rows {
                                let (_, rect) = ui.allocate_space(vec2(100.0, 24.0));
                                stage.last_row = rect.bottom();
                                if stage.jump == Some(row) {
                                    let mut room = rect;
                                    room.min.y -= covered();
                                    ui.scroll_to_rect_animation(room, None, egui::style::ScrollAnimation::none());
                                    stage.jumped = Some(rect.top());
                                }
                            }
                        },
                    );
                    stage.after = ui.allocate_space(vec2(100.0, 2000.0)).1.top();
                });
            },
            Stage { head, rows, ..Stage::default() },
        );
    harness.run_steps(3);
    harness
}

fn wheel(harness: &mut Harness<'static, Stage>, points: f32) {
    harness.input_mut().events.push(egui::Event::PointerMoved(egui::pos2(300.0, 200.0)));
    harness.input_mut().events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -points),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(30);
}

fn button(harness: &Harness<'static, Stage>) -> bool {
    harness.query_by_role_and_label(Role::Button, &t("s_nach_oben")).is_some()
}

#[test]
fn the_head_stays_at_the_top_while_the_list_scrolls() {
    let mut harness = stage(80.0, 100);
    let start = harness.state().head_top;
    wheel(&mut harness, 900.0);
    let state = harness.state();
    assert!((state.head_top - state.view_top).abs() < 1.0, "head at {}, view at {}", state.head_top, state.view_top);
    assert!((start - state.head_top).abs() < 1.0);
}

#[test]
fn a_head_over_its_share_of_the_view_scrolls_with_the_page() {
    let mut harness = stage(HEIGHT * HEAD_SHARE + 20.0, 100);
    wheel(&mut harness, 900.0);
    let state = harness.state();
    assert!(state.head_top < state.view_top - 500.0, "head at {}", state.head_top);
}

#[test]
fn the_head_leaves_with_the_end_of_its_list() {
    let mut harness = stage(80.0, 40);
    wheel(&mut harness, 1500.0);
    let state = harness.state();
    assert!(state.head_top + state.head < state.view_top, "head at {}", state.head_top);
    assert!(state.head_top + state.head <= state.after);
}

#[test]
fn after_one_view_a_button_leads_back_to_the_top() {
    let mut harness = stage(80.0, 100);
    assert!(!button(&harness), "none at the top");
    wheel(&mut harness, 200.0);
    assert!(!button(&harness), "none before one view");
    wheel(&mut harness, 900.0);
    harness.get_by_role_and_label(Role::Button, &t("s_nach_oben")).click();
    harness.run_steps(4);
    assert!(!button(&harness));
    assert!((harness.state().head_top - harness.state().view_top).abs() < 1.0);
    assert!(harness.state().last_row > 2000.0, "the list starts at its top again");
}

/// A list of its own inside a long area: how far each of the two is scrolled.
fn nested(virtual_rows: bool) -> Harness<'static, (f32, f32)> {
    let mut harness = Harness::builder()
        .with_size(vec2(600.0, HEIGHT))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .build_ui_state(
            move |ui, offsets: &mut (f32, f32)| {
                let scheme = theme::current();
                let area = egui::ScrollArea::vertical().id_salt("outer").auto_shrink([false, false]);
                let mut add = |ui: &mut Ui| {
                    let inner = egui::ScrollArea::vertical().id_salt("inner").max_height(100.0);
                    offsets.1 = widgets::scroll_area(ui, scheme, inner, |ui| {
                        for _ in 0..30 {
                            ui.allocate_space(vec2(100.0, 24.0));
                        }
                    })
                    .state
                    .clamped_offset()
                    .y;
                    for _ in 0..100 {
                        ui.allocate_space(vec2(100.0, 24.0));
                    }
                };
                offsets.0 = if virtual_rows {
                    widgets::scroll_viewport(ui, scheme, area, |ui, _| add(ui)).state.clamped_offset().y
                } else {
                    widgets::scroll_area(ui, scheme, area, add).state.clamped_offset().y
                };
            },
            (0.0, 0.0),
        );
    harness.run_steps(3);
    harness
}

#[test]
fn the_button_moves_its_own_area_and_no_list_inside_it() {
    for virtual_rows in [false, true] {
        let mut harness = nested(virtual_rows);
        let turn = |harness: &mut Harness<'static, (f32, f32)>, at: f32, points: f32| {
            harness.input_mut().events.push(egui::Event::PointerMoved(egui::pos2(50.0, at)));
            harness.input_mut().events.push(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -points),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            });
            harness.run_steps(30);
        };
        turn(&mut harness, 40.0, 60.0);
        let inner = harness.state().1;
        assert!(inner > 0.0, "the inner list is scrolled");
        turn(&mut harness, 300.0, 900.0);
        assert!(harness.state().0 > HEIGHT, "the outer area is scrolled");
        harness.get_by_role_and_label(Role::Button, &t("s_nach_oben")).click();
        harness.run_steps(6);
        assert_eq!(*harness.state(), (0.0, inner), "virtual rows: {virtual_rows}");
    }
}

#[test]
fn the_last_row_ends_above_the_button() {
    let mut harness = stage(80.0, 100);
    harness.state_mut().rows = 100;
    let mut alone = Harness::builder()
        .with_size(vec2(600.0, HEIGHT))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, last: &mut (f32, f32)| {
                let area = egui::ScrollArea::vertical().auto_shrink([false, false]);
                let shown = widgets::scroll_area(ui, theme::current(), area, |ui| {
                    let mut bottom = 0.0;
                    for _ in 0..100 {
                        bottom = ui.allocate_space(vec2(100.0, 24.0)).1.bottom();
                    }
                    bottom
                });
                *last = (shown.inner, shown.inner_rect.bottom());
            },
            (0.0, 0.0),
        );
    alone.run_steps(3);
    alone.input_mut().events.push(egui::Event::PointerMoved(egui::pos2(300.0, 200.0)));
    alone.input_mut().events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -100_000.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    alone.run_steps(30);
    let (last_row, view_bottom) = *alone.state();
    assert!(last_row <= view_bottom - TOP_BUTTON, "last row ends at {last_row}, view at {view_bottom}");
}

/// Long areas one below the other from the same place in the code, with something above them that can come and go.
#[derive(Default)]
struct Pile {
    above: f32,
    hidden: bool,
    offsets: [f32; 2],
}

fn pile(areas: usize) -> Harness<'static, Pile> {
    let mut harness = Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .build_ui_state(
            move |ui, pile: &mut Pile| {
                if pile.above > 0.0 {
                    ui.allocate_space(vec2(100.0, pile.above));
                }
                if pile.hidden {
                    return;
                }
                for (number, offset) in pile.offsets.iter_mut().enumerate().take(areas) {
                    let area =
                        egui::ScrollArea::vertical().id_salt(number).max_height(200.0).auto_shrink([false, false]);
                    let shown = widgets::scroll_area(ui, theme::current(), area, |ui| {
                        for _ in 0..100 {
                            ui.allocate_space(vec2(100.0, 24.0));
                        }
                    });
                    *offset = shown.state.clamped_offset().y;
                }
            },
            Pile::default(),
        );
    harness.run_steps(3);
    harness
}

fn scroll_down(harness: &mut Harness<'static, Pile>, at: f32) {
    harness.input_mut().events.push(egui::Event::PointerMoved(egui::pos2(50.0, at)));
    harness.input_mut().events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -900.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(30);
}

/// A click on the lowest button, up to the frame that sees it and no further.
fn click_the_lowest_button(harness: &mut Harness<'static, Pile>) {
    let label = t("s_nach_oben");
    let buttons = harness.get_all_by_role_and_label(Role::Button, &label).map(|button| button.rect().center());
    let at = buttons.max_by(|a, b| a.y.total_cmp(&b.y)).expect("a button");
    harness.input_mut().events.push(egui::Event::PointerMoved(at));
    harness.step();
    for pressed in [true, false] {
        harness.input_mut().events.push(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        harness.step();
    }
}

#[test]
fn a_list_that_moves_after_the_click_still_gets_to_its_top() {
    let mut harness = pile(1);
    scroll_down(&mut harness, 100.0);
    click_the_lowest_button(&mut harness);
    harness.state_mut().above = 23.0;
    harness.run_steps(4);
    assert_eq!(harness.state().offsets[0], 0.0, "with the list moved down");
    scroll_down(&mut harness, 100.0);
    let scrolled = harness.state().offsets[0];
    harness.state_mut().above = 0.0;
    harness.run_steps(4);
    assert_eq!(harness.state().offsets[0], scrolled, "nothing left over once it moves back");
}

#[test]
fn a_click_whose_area_is_gone_does_nothing_later() {
    let mut harness = pile(1);
    scroll_down(&mut harness, 100.0);
    let scrolled = harness.state().offsets[0];
    click_the_lowest_button(&mut harness);
    harness.state_mut().hidden = true;
    harness.run_steps(4);
    harness.state_mut().hidden = false;
    harness.run_steps(4);
    assert_eq!(harness.state().offsets[0], scrolled);
}

#[test]
fn of_two_areas_one_below_the_other_only_the_clicked_one_moves() {
    for moved in [0.0, 23.0] {
        let mut harness = pile(2);
        scroll_down(&mut harness, 100.0);
        scroll_down(&mut harness, 300.0);
        let upper = harness.state().offsets[0];
        assert!(upper >= 200.0 && harness.state().offsets[1] >= 200.0, "both are scrolled");
        click_the_lowest_button(&mut harness);
        harness.state_mut().above = moved;
        harness.run_steps(4);
        assert_eq!(harness.state().offsets, [upper, 0.0], "moved by {moved}");
    }
}

#[test]
fn a_jump_to_a_row_above_keeps_it_below_the_head() {
    let mut harness = stage(80.0, 100);
    wheel(&mut harness, 1500.0);
    harness.state_mut().jump = Some(10);
    harness.run_steps(1);
    harness.state_mut().jump = None;
    harness.run_steps(3);
    harness.state_mut().jump = Some(10);
    harness.run_steps(1);
    let state = harness.state();
    let at = state.jumped.expect("the row was drawn");
    assert!(at >= state.view_top + state.head - 1.0, "row at {at}, head ends at {}", state.view_top + state.head);
}
