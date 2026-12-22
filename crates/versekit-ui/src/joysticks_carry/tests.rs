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
use versekit_core::controls::Profile;
use versekit_core::joysticks_carry::{Held, Origin, diff};
use versekit_core::language::{Choice, set_thread_language};

use super::*;

const PROFILE: &str = r#"<ActionMaps>
  <actionmap name="seat_general" UILabel="@ui_CGGeneral">
    <action name="v_toggle_all_doors" UILabel="@ui_CIDoors" keyboard=" "/>
    <action name="v_toggle_all_portlocks" UILabel="@ui_CIPorts" keyboard=" "/>
    <action name="v_eject" UILabel="@ui_CIEject" keyboard=" "/>
    <action name="v_wave" UILabel="@ui_CIWave" keyboard=" "/>
  </actionmap>
  <actionmap name="spaceship_general" UILabel="@ui_CGShip">
    <action name="v_self_destruct" UILabel="@ui_CIBoom" keyboard=" "/>
  </actionmap>
</ActionMaps>"#;

fn held(action: &str, group: &str, lines: &[&str]) -> Held {
    Held {
        action: action.into(),
        group: group.into(),
        lines: lines.iter().map(|l| (*l).to_string()).collect(),
        ..Held::default()
    }
}

/// The bindings the file holds: the doors on the key of the port locks, the self destruct on the key the eject wants.
fn target() -> Vec<Held> {
    vec![
        held("v_toggle_all_doors", "seat_general", &["kb1_rctrl+np_1"]),
        held("v_self_destruct", "spaceship_general", &["kb1_rctrl+8"]),
        held("v_wave", "seat_general", &["js2_button3"]),
    ]
}

/// What the copy of the channel kept: three keys come back, one waits for its key, one action is gone, one sits on
/// another stick number.
fn kept() -> Vec<Held> {
    vec![
        held("v_toggle_all_doors", "spaceship_general", &["kb1_period", "js2_button10"]),
        held("v_toggle_all_portlocks", "spaceship_general", &["kb1_rctrl+np_1"]),
        held("v_toggle_all_portlocks", "vehicle_general", &["kb1_lalt+f3"]),
        held("v_eject", "spaceship_general", &["kb1_rctrl+8"]),
        held("v_dropped", "spaceship_general", &["kb1_x"]),
        held("v_wave", "spaceship_general", &["js1_button3"]),
    ]
}

fn profile() -> Profile {
    Profile::from_xml(PROFILE).expect("profile")
}

fn place(channel: &str, origin: Origin, own: bool, source: &[Held]) -> Source {
    let target = target();
    Source {
        channel: channel.into(),
        origin,
        own,
        gaps: diff(source, &target, &profile()),
        target: target.into(),
        deck: Vec::new(),
    }
}

fn state() -> CarryState {
    CarryState { found: vec![place("LIVE", Origin::Copy, true, &kept())], looked: true, ..CarryState::default() }
}

/// The plain name of an action in these tests is the key of its text, so the same name stands in both languages.
const DOORS: &str = "ui_CIDoors";
const PORTS: &str = "ui_CIPorts";
const EJECT: &str = "ui_CIEject";
const WAVE: &str = "ui_CIWave";
const BOOM: &str = "ui_CIBoom";

/// A text of the language file with one number in it.
fn said(key: &str, count: usize) -> String {
    tf(key, &[("0", Arg::from(count))])
}

fn names() -> Names {
    let text = |key: &str| key.starts_with("ui_C").then(|| key.to_string());
    let profile = profile();
    let labels = versekit_core::controls::build_labels(&profile, &text);
    let groups = versekit_core::controls::build_group_labels(&profile, &text);
    Names::fixed(profile, labels, groups)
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

/// The right edge of every text drawn, for the check that nothing reaches over the edge.
fn right_edges(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, f32)> {
    fn collect(shape: &egui::epaint::Shape, out: &mut Vec<(String, f32)>) {
        match shape {
            egui::epaint::Shape::Text(text) => {
                out.push((text.galley.text().to_string(), text.pos.x + text.galley.rect.max.x));
            }
            egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut out));
    out
}

/// Draws the block a few times at a width and a size of the text: what it drew.
fn drawn_with(state: &mut CarryState, quiet: Option<&str>, width: f32, scale: f32) -> Vec<egui::epaint::ClippedShape> {
    let ctx = egui::Context::default();
    crate::install(&ctx);
    ctx.all_styles_mut(|style| style.text_styles.values_mut().for_each(|font| font.size *= scale));
    let scheme = versekit_core::theme::current();
    let names = names();
    let mut shapes = Vec::new();
    for _ in 0..3 {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 1600.0))),
                ..Default::default()
            },
            |ui| {
                let _ = show(ui, scheme, &mut *state, Some(&names), quiet);
            },
        );
        output.textures_delta.clear();
        shapes = output.shapes;
    }
    shapes
}

fn drawn(state: &mut CarryState, quiet: Option<&str>) -> Vec<String> {
    texts(&drawn_with(state, quiet, 760.0, 1.0))
}

/// Draws the block in a harness, clicks the labels in turn; gives what it asked last and which of the labels `look`
/// names are on the screen at the end.
fn clicked(
    mut state: CarryState,
    quiet: Option<String>,
    words: Vec<String>,
    look: &[&str],
) -> (Option<CarryAct>, Vec<String>) {
    let mut harness = Harness::builder()
        .with_size(vec2(760.0, 900.0))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(
            move |ui, asked: &mut (Option<CarryAct>, Vec<String>)| {
                let scheme = versekit_core::theme::current();
                if let Some(act) = show(ui, scheme, &mut state, Some(&names()), quiet.as_deref()) {
                    asked.0 = Some(act);
                }
            },
            (None, Vec::new()),
        );
    harness.run_steps(3);
    for word in words {
        harness.get_all_by_label(&word).next().unwrap_or_else(|| panic!("{word:?} is on the screen")).click();
        harness.run_steps(3);
    }
    let said = harness.state().0.clone();
    let seen = look.iter().filter(|label| harness.query_by_label(label).is_some()).map(|l| (*l).to_string()).collect();
    (said, seen)
}

#[test]
fn the_card_says_in_one_sentence_how_many_keys_come_back_and_lists_them_in_plain_words() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        let shown = drawn(&mut state(), None);
        let wanted = [
            t("s_bc_titel"),
            said("s_bc_zurueck", 3),
            DOORS.to_string(),
            PORTS.to_string(),
            versekit_core::joysticks_carry::readable("kb1_rctrl+np_1"),
            said("s_bc_uebernehmen", 3),
            t("s_bc_k_aktion"),
            t("s_bc_k_jetzt"),
            t("s_bc_k_danach"),
        ];
        for wanted in wanted {
            assert!(shown.iter().any(|s| s.contains(&wanted)), "{wanted:?} in {shown:?} ({language:?})");
        }
        // The technical names are for the hover text only.
        assert!(shown.iter().all(|s| !s.contains("v_toggle_all_doors")), "{shown:?}");
        // What cannot go in is folded, not in the list.
        assert!(shown.contains(&t("s_bc_nicht_eins")), "{shown:?}");
        assert!(shown.iter().all(|s| !s.contains(EJECT)), "{shown:?}");
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn the_column_now_says_what_the_file_holds_and_not_bound_where_it_holds_nothing() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        let shown = drawn(&mut state(), None);
        // The port locks hold nothing now; the doors hold the key the port locks come back on.
        assert!(shown.contains(&t("s_bc_leer")), "{shown:?} ({language:?})");
        let key = versekit_core::joysticks_carry::readable("kb1_rctrl+np_1");
        let on_screen = shown.iter().filter(|s| **s == key).count();
        assert_eq!(on_screen, 2, "the doors now, the port locks after: {shown:?} ({language:?})");
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn one_key_says_key_and_not_keys() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        let mut one = state();
        one.found[0].gaps.retain(|gap| gap.action == "v_toggle_all_portlocks");
        one.found[0].target = vec![held("v_self_destruct", "spaceship_general", &["kb1_rctrl+8"])].into();
        let shown = drawn(&mut one, None);
        assert!(shown.contains(&t("s_bc_zurueck_eins")), "{shown:?}");
        assert!(shown.contains(&t("s_bc_uebernehmen_eins")), "{shown:?}");
        assert_ne!(t("s_bc_zurueck_eins"), said("s_bc_zurueck", 1));
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn the_places_that_do_not_belong_to_this_channel_are_only_to_choose_and_the_card_stays_quiet() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let mut quiet = CarryState {
        found: vec![place("PTU", Origin::Channel, false, &kept())],
        looked: true,
        ..CarryState::default()
    };
    assert_eq!(quiet.current(), None);
    let shown = drawn(&mut quiet, None);
    assert!(shown.iter().any(|s| s.starts_with(&t("s_bc_alles_da"))), "{shown:?}");
    assert!(shown.iter().all(|s| !s.contains(&said("s_bc_uebernehmen", 3)) && !s.contains(DOORS)), "{shown:?}");
    // The place is reachable: once chosen it is drawn as any other.
    quiet.picked = Some(source_key(&quiet.found[0]));
    assert_eq!(quiet.current(), Some(0));
    let shown = drawn(&mut quiet, None);
    assert!(shown.iter().any(|s| s.contains(DOORS)), "{shown:?}");
    let named = tf("s_bc_q_kanal", &[("0", Arg::from("PTU"))]);
    assert!(shown.contains(&named), "the place is named in the list: {shown:?}");
    set_thread_language(Choice::Auto);
}

#[test]
fn the_remembered_state_comes_first_then_the_copy_of_this_channel_then_the_other_channel() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let found = versekit_core::joysticks_carry::arrange(vec![
        place("PTU", Origin::Channel, false, &kept()),
        place("LIVE", Origin::Copy, true, &kept()[..2]),
        place("LIVE", Origin::Remembered("10.12.2026".into()), true, &kept()),
    ]);
    let state = CarryState { found, looked: true, ..CarryState::default() };
    let names: Vec<String> = state.found.iter().map(source_name).collect();
    assert_eq!(names[0], tf("s_bc_q_stand", &[("0", Arg::from("10.12.2026"))]));
    assert_eq!(state.current(), Some(0));
    assert_eq!(names.len(), 1, "the same content stands once: {names:?}");
    set_thread_language(Choice::Auto);
}

#[test]
fn a_click_on_the_button_asks_for_the_carrying_once_and_while_the_game_runs_it_does_not() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let button = said("s_bc_uebernehmen", 3);
    let (asked, _) = clicked(state(), None, vec![button.clone()], &[]);
    assert_eq!(asked, Some(CarryAct::Carry(0)));
    let reason = t("s_bc_weg");
    let (asked, _) = clicked(state(), Some(reason.clone()), vec![button], &[]);
    assert_eq!(asked, None);
    // The reason stands once, next to the button, and not once per row.
    let shown = drawn(&mut state(), Some(&reason));
    assert_eq!(shown.iter().filter(|s| **s == reason).count(), 1, "{shown:?}");
    set_thread_language(Choice::Auto);
}

#[test]
fn the_calm_button_keeps_the_state_of_now_by_the_same_act_as_remembering_and_warns_about_the_ticked_rows() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        let (asked, _) = clicked(state(), None, vec![t("s_bc_so_lassen")], &[]);
        assert_eq!(asked, Some(CarryAct::Remember), "the same act as the button of the memory");
        let shown = drawn(&mut state(), None);
        assert!(shown.contains(&said("s_bc_so_lassen_haken", 3)), "the ticked rows are named: {shown:?}");
        // With every tick taken off nothing is said about ticked rows.
        let mut off = state();
        let key = source_key(&off.found[0]);
        for gap in off.found[0].gaps.clone() {
            off.off.insert((key.clone(), gap.action));
        }
        let shown = drawn(&mut off, None);
        assert!(shown.iter().all(|s| !s.contains(&said("s_bc_so_lassen_haken", 0))), "{shown:?}");
        assert!(shown.contains(&t("s_bc_so_lassen")), "the button stays: {shown:?}");
    }
    set_thread_language(Choice::Auto);
}

/// Draws the block of the keys an older version took, clicks `words`; gives what was asked and what was drawn.
fn taken_after(state: CarryState, words: Vec<String>) -> (Option<CarryAct>, Vec<String>) {
    let mut harness = Harness::builder()
        .with_size(vec2(760.0, 700.0))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(
            move |ui, asked: &mut Option<CarryAct>| {
                let scheme = versekit_core::theme::current();
                if let Some(act) = show_taken(ui, scheme, &state, Some(&names()), None) {
                    *asked = Some(act);
                }
            },
            None,
        );
    harness.run_steps(3);
    for word in words {
        harness.get_all_by_label(&word).next().unwrap_or_else(|| panic!("{word:?} is on the screen")).click();
        harness.run_steps(3);
    }
    (harness.state().clone(), Vec::new())
}

#[test]
fn a_row_whose_key_another_action_holds_is_no_dead_end_but_can_be_shared_or_taken_by_a_click() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        // Only the eject is lost, and its key is the self destruct's: nothing can go in by the plain button.
        let only = || CarryState {
            found: vec![place("LIVE", Origin::Copy, true, &[held("v_eject", "spaceship_general", &["kb1_rctrl+8"])])],
            looked: true,
            ..CarryState::default()
        };
        let shown = drawn(&mut only(), None);
        assert!(shown.contains(&tf("s_bc_nur_belegt", &[("0", Arg::from(1_usize))])), "{shown:?}");
        assert!(shown.contains(&t("s_bc_zusaetzlich")) && shown.contains(&t("s_bc_ersetzen")), "{shown:?}");
        let (asked, _) = clicked(only(), None, vec![t("s_bc_zusaetzlich")], &[]);
        assert!(matches!(asked, Some(CarryAct::Share { index: 0, replace: false, .. })), "{asked:?}");
        let (asked, _) = clicked(only(), None, vec![t("s_bc_ersetzen")], &[]);
        assert!(matches!(asked, Some(CarryAct::Share { index: 0, replace: true, .. })), "{asked:?}");
        // While the game runs nothing is asked.
        let (asked, _) = clicked(only(), Some(t("s_bc_weg")), vec![t("s_bc_ersetzen")], &[]);
        assert_eq!(asked, None);
    }
    set_thread_language(Choice::Auto);
}

/// The list "Tap or press" at the usual widths and a narrow one, in both languages: in a wide window one line per
/// binding with the button in the same line, all buttons at the same place and as wide as each other; sticks come
/// before the keyboard; narrow, nothing runs out of the window.
#[test]
fn the_list_tap_or_press_has_one_line_per_binding_with_equal_buttons_at_every_width() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        let line = |action: &str, line: &str, mode: Option<&str>| mode::ModeLine {
            action: action.into(),
            group: "seat_general".into(),
            line: line.into(),
            mode: mode.map(str::to_string),
        };
        for width in [1960.0_f32, 1412.0, 420.0] {
            let state = CarryState {
                modes: vec![
                    (line("v_toggle_mining_mode", "kb1_m", None), mode::Behaviour::Tap(250)),
                    (line("v_toggle_all_doors", "js1_button5", None), mode::Behaviour::Tap(250)),
                    (line("v_toggle_flight_mode", "js2_button7", Some("tap")), mode::Behaviour::Tap(250)),
                    (line("v_toggle_scan_mode", "kb1_n", None), mode::Behaviour::Tap(250)),
                ],
                looked: true,
                ..CarryState::default()
            };
            let mut harness = Harness::builder()
                .with_size(vec2(width, 900.0))
                .with_context_setup(crate::install)
                .with_accessibility_check(false)
                .allow_missing_glyphs()
                .build_ui_state(
                    move |ui, _: &mut ()| {
                        let scheme = versekit_core::theme::current();
                        show_modes(ui, scheme, &state, Some(&names()), None);
                    },
                    (),
                );
            harness.run_steps(4);
            let buttons: Vec<Rect> =
                harness.get_all_by_label(&t("s_bz_auf_druecken")).map(|node| node.rect()).collect();
            assert_eq!(buttons.len(), 4, "{language:?} {width}: a button for every binding");
            for rect in &buttons {
                assert!(rect.right() <= width + 0.5 && rect.left() >= 0.0, "{language:?} {width}: inside the window");
            }
            if width >= 560.0 {
                let (left, wide) = (buttons[0].left(), buttons[0].width());
                for rect in &buttons {
                    assert!((rect.left() - left).abs() < 0.6, "{language:?} {width}: buttons stand under each other");
                    assert!(
                        (rect.width() - wide).abs() < 0.6,
                        "{language:?} {width}: buttons are as wide as each other"
                    );
                }
                // Sticks first (js1, js2), then the keyboard: the buttons stand top to bottom in that order, one
                // line apart and no line twice as high as needed.
                let tops: Vec<f32> = buttons.iter().map(|rect| rect.top()).collect();
                assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{language:?} {width}: in order {tops:?}");
                let height = buttons[0].height();
                assert!(
                    // A binding with a value of its own has a second button below the first: two buttons high at most.
                    tops.windows(2).all(|pair| pair[1] - pair[0] < height * 2.0 + 12.0),
                    "{language:?} {width}: one line per binding, not two {tops:?} (button {height})"
                );
                let (stick_text, keyboard_text) = (carry::readable("js1_button5"), carry::readable("kb1_m"));
                let stick = harness.get_all_by_label_contains(&stick_text).next().expect("stick line");
                let keyboard = harness.get_all_by_label_contains(&keyboard_text).next().expect("keyboard line");
                assert!(stick.rect().top() < keyboard.rect().top(), "{language:?} {width}: sticks before the keyboard");
            }
        }
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn the_list_tap_or_press_says_how_each_line_is_taken_and_asks_for_one_line_only() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        let line = |action: &str, mode: Option<&str>| mode::ModeLine {
            action: action.into(),
            group: "seat_general".into(),
            line: "js1_button5".into(),
            mode: mode.map(str::to_string),
        };
        let with = || CarryState {
            modes: vec![
                (line("v_toggle_mining_mode", None), mode::Behaviour::Tap(250)),
                (line("v_toggle_all_doors", Some("press")), mode::Behaviour::Press),
                (line("v_target_cycle", None), mode::Behaviour::Tap(250)),
            ],
            looked: true,
            ..CarryState::default()
        };
        let mut drawn = Vec::new();
        let state = with();
        let mut harness = Harness::builder()
            .with_size(vec2(760.0, 700.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(
                move |ui, asked: &mut Option<CarryAct>| {
                    let scheme = versekit_core::theme::current();
                    if let Some(act) = show_modes(ui, scheme, &state, Some(&names()), None) {
                        *asked = Some(act);
                    }
                },
                None,
            );
        harness.run_steps(3);
        drawn.push(harness.query_by_label(&t("s_bz_auf_druecken")).is_some());
        drawn.push(harness.query_by_label(&t("s_bz_zurueck")).is_some());
        assert_eq!(drawn, [true, true], "one line offers press, the other the way back");
        assert!(harness.query_by_label(&t("s_bz_seit_5")).is_some(), "the ones 5.0 moved come first");
        assert!(
            harness.query_by_label_contains(&tf("s_bz_rest", &[("0", Arg::from(1usize))])).is_some(),
            "an action that was always on the tap stands folded below"
        );
        harness.get_all_by_label(&t("s_bz_auf_druecken")).next().expect("button").click();
        harness.run_steps(3);
        assert_eq!(harness.state().clone(), Some(CarryAct::SetMode { at: 0, press: true }));
        harness.get_all_by_label(&t("s_bz_zurueck")).next().expect("button").click();
        harness.run_steps(3);
        assert_eq!(harness.state().clone(), Some(CarryAct::SetMode { at: 1, press: false }));
        assert!(!CarryState::default().shows_modes());
        assert!(with().shows_modes());
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn the_keys_an_older_version_took_come_with_two_buttons_and_nothing_where_there_are_none() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        let gap = carry::Gap {
            action: "v_toggle_all_doors".into(),
            to: "seat_general".into(),
            kind: carry::Kind::Different,
            wanted: vec!["kb1_lshift+r".into()],
            now: vec!["kb1_lalt+1".into()],
            conflicts: Vec::new(),
            spare: Vec::new(),
            extras: Vec::new(),
        };
        let with = || CarryState { taken: vec![gap.clone()], looked: true, ..CarryState::default() };
        assert_eq!(taken_after(with(), vec![t("s_bt_zurueck")]).0, Some(CarryAct::TakenBack));
        assert_eq!(taken_after(with(), vec![t("s_bt_lassen")]).0, Some(CarryAct::TakenLeave));
        assert_eq!(taken_after(with(), Vec::new()).0, None, "nothing happens by itself");
        assert!(with().shows_taken());
        assert!(!CarryState::default().shows_taken(), "after the decision the list is empty and nothing shows");
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn after_remembering_no_older_place_is_offered_by_itself_but_a_pick_by_hand_shows_everything() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    // A remembered state exists and has nothing lost; an older copy of this channel does.
    let mut state = CarryState {
        found: vec![place("LIVE", Origin::Copy, true, &kept())],
        memory: Some(found(true)),
        looked: true,
        ..CarryState::default()
    };
    assert_eq!(state.current(), None, "the decision of the player stands");
    assert!(state.marks().iter().all(|(_, mark)| matches!(mark, Mark::Moved { .. })), "no orange for older losses");
    assert_eq!(state.stick_lost().total, 0);
    let shown = drawn(&mut state, None);
    assert!(shown.iter().any(|s| s.starts_with(&t("s_bc_alles_da"))), "{shown:?}");
    assert!(shown.iter().all(|s| !s.contains(DOORS)), "{shown:?}");
    // By hand the player picks the older place and sees all of it.
    state.picked = Some(source_key(&state.found[0]));
    assert_eq!(state.current(), Some(0));
    assert!(drawn(&mut state, None).iter().any(|s| s.contains(DOORS)));
    // What is lost after remembering shows up again.
    let after = CarryState {
        found: vec![place("LIVE", Origin::Remembered("10.12.2026".into()), true, &kept())],
        memory: Some(found(true)),
        looked: true,
        ..CarryState::default()
    };
    assert_eq!(after.current(), Some(0));
    // Without a remembered state the copy is offered as before.
    let mut before = CarryState { found: vec![place("LIVE", Origin::Copy, true, &kept())], ..CarryState::default() };
    before.memory = Some(found(false));
    assert_eq!(before.current(), Some(0));
    set_thread_language(Choice::Auto);
}

/// With nothing ticked the button is locked and says why on hover (not only silent); a click asks for nothing.
#[test]
fn the_button_is_locked_with_nothing_ticked_and_says_why_on_hover() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let none = || {
        let mut none = state();
        let key = source_key(&none.found[0]);
        for action in ["v_toggle_all_doors", "v_toggle_all_portlocks", "v_eject"] {
            none.off.insert((key.clone(), action.into()));
        }
        none
    };
    let zero = said("s_bc_uebernehmen", 0);
    let reason = t("s_bc_nichts");
    // The click asks for nothing.
    let (asked, seen) = clicked(none(), None, vec![zero.clone()], &[zero.as_str()]);
    assert_eq!(asked, None, "nothing to carry over, nothing asked");
    assert_eq!(seen, std::slice::from_ref(&zero), "the button stands there with its zero");
    // Hovered, it says why.
    let hovered = |state: CarryState| {
        let mut state = state;
        let mut harness = Harness::builder()
            .with_size(vec2(760.0, 900.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui(move |ui| {
                let scheme = versekit_core::theme::current();
                let _ = show(ui, scheme, &mut state, Some(&names()), None);
            });
        harness.run_steps(3);
        harness.get_all_by_label(&zero).next().expect("button").hover();
        harness.run_steps(5);
        harness.query_by_label(&reason).is_some()
    };
    assert!(hovered(none()), "the reason shows on hover");
    // With something ticked there is no such reason on hover.
    let ticked = said("s_bc_uebernehmen", 3);
    let (asked, _) = clicked(state(), None, vec![ticked], &[]);
    assert_eq!(asked, Some(CarryAct::Carry(0)));
    set_thread_language(Choice::Auto);
}

/// Choosing another place in the list shows what that place holds, and the choice stays.
#[test]
fn choosing_another_place_changes_the_card_to_what_that_place_holds() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    // Its own loss, which the first place does not put back: the doors on another key.
    let few = vec![held("v_toggle_all_doors", "spaceship_general", &["kb1_g"])];
    let found = versekit_core::joysticks_carry::arrange(vec![
        place("LIVE", Origin::Copy, true, &kept()),
        place("PTU", Origin::Channel, false, &few),
    ]);
    let both = CarryState { found, looked: true, ..CarryState::default() };
    assert_eq!(both.found.len(), 2);
    assert_eq!(both.current(), Some(0), "the own channel comes first");
    let (first, other) = (source_key(&both.found[0]), source_key(&both.found[1]));
    let three = said("s_bc_uebernehmen", 3);
    let one = said("s_bc_uebernehmen_eins", 1);
    let mut harness = Harness::builder()
        .with_size(vec2(760.0, 900.0))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(
            |ui, state: &mut CarryState| {
                let scheme = versekit_core::theme::current();
                let _ = show(ui, scheme, state, Some(&names()), None);
            },
            both,
        );
    harness.run_steps(3);
    assert!(harness.query_by_label(&three).is_some(), "the first place brings three keys");
    harness.get_by_role_and_label(egui::accesskit::Role::ComboBox, &t("s_bc_quelle")).click();
    harness.run_steps(3);
    let named = source_name(&harness.state().found[1]);
    harness.get_all_by_label(&named).last().expect("the place in the list").click();
    harness.run_steps(5);
    assert_eq!(harness.state().picked.as_deref(), Some(other.as_str()), "the choice is kept");
    assert_ne!(first, other);
    assert_eq!(harness.state().current(), Some(1));
    assert!(harness.query_by_label(&three).is_none(), "nothing of the first place stays");
    assert!(harness.query_by_label(&one).is_some(), "the other place brings its one key");
    set_thread_language(Choice::Auto);
}

#[test]
fn taking_the_tick_off_a_row_that_gives_its_key_away_leaves_the_other_row_waiting() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    // The doors give the key of the port locks away; without the doors the port locks cannot have it.
    let (zero, three) = (said("s_bc_uebernehmen", 0), said("s_bc_uebernehmen", 3));
    let (asked, seen) = clicked(state(), None, vec![DOORS.to_string()], &[zero.as_str(), three.as_str()]);
    assert_eq!(asked, None);
    assert_eq!(seen, [zero], "the doors give the key away, the port locks wait");
    let mut off = state();
    off.off.insert((source_key(&off.found[0]), "v_toggle_all_doors".into()));
    let shown = drawn(&mut off, None);
    let waits = tf("s_bc_wartet", &[("0", Arg::from(DOORS))]);
    assert!(shown.iter().any(|s| s.contains(&waits)), "{shown:?}");
    set_thread_language(Choice::Auto);
}

#[test]
fn what_cannot_go_in_the_gone_actions_and_the_moved_sticks_open_with_their_reasons() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let mut harness = Harness::builder()
        .with_size(vec2(760.0, 1000.0))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(
            move |ui, _: &mut ()| {
                let scheme = versekit_core::theme::current();
                let mut state = state();
                let _ = show(ui, scheme, &mut state, Some(&names()), None);
            },
            (),
        );
    harness.run_steps(3);
    for title in [t("s_bc_nicht_eins"), t("s_bc_weg_eins"), t("s_bc_nummer_eins")] {
        harness.get_by_label(&title).click();
        harness.run_steps(3);
    }
    let held = tf(
        "s_bc_belegt",
        &[
            ("0", Arg::from(EJECT)),
            ("1", Arg::from(versekit_core::joysticks_carry::readable("kb1_rctrl+8").as_str())),
            ("2", Arg::from(BOOM)),
        ],
    );
    let moved = format!(
        "{WAVE}: {} ({})",
        versekit_core::joysticks_carry::readable("js1_button3"),
        tf("s_bc_jetzt", &[("0", Arg::from(versekit_core::joysticks_carry::readable("js2_button3").as_str()))])
    );
    for wanted in [held, moved] {
        assert!(harness.query_by_label_contains(&wanted).is_some(), "{wanted:?} is on the screen");
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn nothing_is_cut_off_in_a_narrow_window_with_big_text_in_both_languages() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        for (width, scale) in [(340.0, 1.0), (340.0, 1.6), (760.0, 1.0), (760.0, 1.6)] {
            let shapes = drawn_with(&mut state(), Some(&t("s_bc_weg")), width, scale);
            for (text, right) in right_edges(&shapes) {
                assert!(right <= width + 0.75, "{text:?} reaches {right} in {width} wide at {scale}x ({language:?})");
            }
        }
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn the_message_after_carrying_says_binding_for_one_and_bindings_for_more() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        let with = |key: &str, count: usize| tf(key, &[("0", Arg::from(count)), ("1", Arg::from("k.xml"))]);
        let one = with("s_bc_fertig_eins", 1);
        assert_eq!(carried_text(1, "k.xml"), one);
        assert_eq!(carried_text(3, "k.xml"), with("s_bc_fertig", 3));
        assert_ne!(one, with("s_bc_fertig", 1));
        // Without a copy of the old file the message does not end on "Copy of the old file: ".
        assert_eq!(carried_text(1, ""), t("s_bc_fertig_ohne_eins"));
        assert_eq!(carried_text(3, ""), tf("s_bc_fertig_ohne", &[("0", Arg::from(3_usize))]));
        assert!(one.starts_with("1 "), "{one}");
    }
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
fn the_keyboard_marks_take_the_lost_and_the_moved_keys_only_of_this_channel() {
    let mut state = state();
    state.memory = Some(found(false));
    let marks = state.marks();
    let keys: Vec<&str> = marks.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(keys, ["period", "rctrl+np_1", "rctrl+8", "n"], "no stick lines, none of the spare keys: {marks:?}");
    assert_eq!(marks.last().expect("a mark").1, Mark::Moved { action: "v_toggle_all_doors".into(), to: "g".into() });
    // A place of another channel marks nothing.
    state.found[0].own = false;
    let marks = state.marks();
    assert!(marks.iter().all(|(_, mark)| matches!(mark, Mark::Moved { .. })), "{marks:?}");
}
