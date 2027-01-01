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

//! Checks of "Kontrast verstärken" and "Bewegung reduzieren": the rows on the page General, what they read and store,
//! and how spinners, blinking lamps and egui's own animations follow.

use super::SamplePage;
use super::docking::tests::draw;
use super::real_data::real_page;
use crate::widgets;
use versekit_core::jsonio::Value;
use versekit_core::language::t;
use versekit_core::{motion, theme};

fn stored(page: &SamplePage, key: &str) -> Option<Value> {
    page.setting_values().into_iter().find(|(k, _)| *k == key).map(|(_, v)| v)
}

/// Both switches stand in the look of the page General, under the size.
#[test]
fn both_switches_stand_under_the_size() {
    let _language = crate::language_lock();
    let (mut page, dir) = real_page("schalter-zeilen", "{}", &[]);
    page.go_to("hf_allgemein");
    let texts = draw(&mut page, 1280.0, 2400.0).1;
    let y_of = |name: &str| {
        texts.iter().find(|(text, _)| *text == name).map(|(_, at)| at.y).unwrap_or_else(|| panic!("{name}: {texts:?}"))
    };
    let (size, contrast, motion_row) = (y_of(&t("s_ei_groesse")), y_of(&t("s_ei_kontrast")), y_of(&t("s_ei_bewegung")));
    assert!(size < contrast && contrast < motion_row, "{size} {contrast} {motion_row}");
    let _ = std::fs::remove_dir_all(dir);
}

/// Stored as on, both are on at the start and stay stored; without a choice the contrast is off and motion is not
/// stored at all, so the system keeps deciding.
#[test]
fn the_switches_read_and_store_their_settings() {
    let _language = crate::language_lock();
    let file = "{\n  \"kontrast_verstaerken\": true,\n  \"bewegung_reduzieren\": true\n}\n";
    let (page, dir) = real_page("schalter-an", file, &[]);
    assert!(theme::high_contrast() && motion::reduced(), "read at the start");
    assert_eq!(theme::current(), &theme::by_id("original").expect("original").strengthened());
    assert_eq!(stored(&page, theme::CONTRAST_SETTING), Some(Value::Bool(true)));
    assert_eq!(stored(&page, motion::SETTING), Some(Value::Bool(true)));
    let _ = std::fs::remove_dir_all(dir);
    let (page, dir) = real_page("schalter-aus", "{}", &[]);
    assert!(!theme::high_contrast());
    assert_eq!(motion::reduced(), motion::system_reduces(), "without a choice as the system says");
    assert_eq!(stored(&page, theme::CONTRAST_SETTING), Some(Value::Bool(false)));
    assert_eq!(stored(&page, motion::SETTING), None, "no choice made: nothing stored");
    let _ = std::fs::remove_dir_all(dir);
}

/// What a frame of `add` paints.
fn shapes(add: impl FnMut(&mut egui::Ui)) -> Vec<egui::Shape> {
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let mut add = add;
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| add(ui));
    output.textures_delta.clear();
    output.shapes.into_iter().map(|clipped| clipped.shape).collect()
}

/// A spinner turns: egui draws it as a line along an arc. With motion reduced the arc is gone; an hourglass stands
/// still in its place.
#[test]
fn a_spinner_stands_still_while_motion_is_reduced() {
    let _language = crate::language_lock();
    let scheme = theme::current();
    let arcs = |reduced: bool| {
        motion::set_thread_reduced(reduced);
        shapes(|ui| {
            widgets::loading(ui, scheme, &t("s_pf_zieht_um"));
        })
        .iter()
        .filter(|shape| matches!(shape, egui::Shape::Path(_)))
        .count()
    };
    assert!(arcs(false) > 0, "the spinner turns");
    assert_eq!(arcs(true), 0, "nothing turns");
    motion::set_thread_reduced(false);
}

/// A blinking lamp is lit and dark in turn; with motion reduced it stays lit.
#[test]
fn a_blinking_lamp_stays_lit_while_motion_is_reduced() {
    let _language = crate::language_lock();
    motion::set_thread_reduced(false);
    let dark_time = 0.6;
    assert!(crate::telemetry_board::lamp_lit(0.1) && !crate::telemetry_board::lamp_lit(dark_time));
    motion::set_thread_reduced(true);
    assert!(crate::telemetry_board::lamp_lit(dark_time), "it stays lit");
    motion::set_thread_reduced(false);
}

/// A message in a status box goes on the clipboard by a right click and "Kopieren", both of its lines together.
#[test]
fn a_message_is_copied_by_the_right_click() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    let _language = crate::language_lock();
    let (head, line) = (t("s_pf_verschachtelt"), t("s_pf_neustart"));
    let mut harness = Harness::builder()
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui(|ui| {
            let scheme = theme::current();
            widgets::status_box(ui, scheme, scheme.yellow, "triangle-alert", &head, &line);
        });
    harness.run();
    harness.get_by_label(&t("s_pf_verschachtelt")).click_secondary();
    harness.run();
    harness.get_by_label(&t("e_text_kopieren")).click();
    harness.step();
    let copied: Vec<&str> = harness
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(copied, [format!("{}\n{}", t("s_pf_verschachtelt"), t("s_pf_neustart"))]);
}

/// The page General with both switches, plain and with stronger contrast, in German and English: kept where
/// `VERSEKIT_PICTURES` names a folder.
#[test]
fn the_switches_in_pictures() {
    use crate::test_picture::{frame, keep};
    use versekit_core::language::{Choice, set_thread_language};
    let _language = crate::language_lock();
    for (lang, word) in [(Choice::De, "de"), (Choice::En, "en")] {
        for strong in [false, true] {
            let (mut page, dir) = real_page(&format!("schalter-bild-{word}-{strong}"), "{}", &[]);
            set_thread_language(lang);
            theme::set_high_contrast(strong);
            page.high_contrast = strong;
            motion::set_thread_reduced(false);
            page.go_to("hf_allgemein");
            let ctx = egui::Context::default();
            crate::install(&ctx);
            let scheme = theme::current();
            let image = frame(&ctx, scheme, egui::vec2(1280.0, 1500.0), 1.0, |ui| {
                page.show(ui);
            });
            let differ = image.pixels().filter(|p| p.0[..3] != image.get_pixel(0, 0).0[..3]).count();
            assert!(differ > 5_000, "the page is drawn ({differ} pixels)");
            let name = format!("allgemein-{word}-{}.png", if strong { "kontrast" } else { "normal" });
            if let Some(path) = keep(&image, &name) {
                eprintln!("picture: {}", path.display());
            }
            let _ = std::fs::remove_dir_all(dir);
        }
    }
    theme::set_high_contrast(false);
    set_thread_language(Choice::De);
}

/// The page Overlay has the choice of what stands behind a contract: it shows the setting of the overlay and writes
/// the same one. The page is kept as a picture where `VERSEKIT_PICTURES` names a folder.
#[test]
fn the_page_overlay_holds_what_stands_behind_a_contract() {
    use crate::test_picture::{frame, keep};
    use versekit_core::language::{Choice, set_thread_language};
    use versekit_core::live_contracts::Behind;
    use versekit_core::overlay::keys::BEHIND_CONTRACT;
    let _language = crate::language_lock();
    for (lang, word, width) in [(Choice::De, "de", 1280.0), (Choice::En, "en", 1280.0), (Choice::De, "de", 720.0)] {
        let stored = "{\n  \"overlay_hinter_auftrag\": \"ziel\"\n}\n";
        let (mut page, dir) = real_page(&format!("hinter-auftrag-{word}-{width}"), stored, &[]);
        set_thread_language(lang);
        assert_eq!(page.overlay_behind, Behind::Objective, "read from the setting of the overlay");
        page.go_to("hf_overlay");
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let image = frame(&ctx, theme::current(), egui::vec2(width, 1700.0), 1.0, |ui| {
            page.show(ui);
        });
        if let Some(path) = keep(&image, &format!("seite-overlay-{word}-{width}.png")) {
            eprintln!("picture: {}", path.display());
        }
        page.save_changes();
        page.overlay_behind = Behind::Blueprints;
        page.save_changes();
        let paths = &page.store.as_ref().expect("a copy").paths;
        assert_eq!(paths.setting(BEHIND_CONTRACT).as_deref(), Some("bauplaene"));
        let _ = std::fs::remove_dir_all(dir);
    }
    set_thread_language(Choice::De);
}

/// egui's own animations take no time while motion is reduced, and their usual time again afterwards.
#[test]
fn egui_animations_follow_the_switch() {
    let ctx = egui::Context::default();
    let times = || [egui::Theme::Dark, egui::Theme::Light].map(|theme| ctx.style_of(theme).animation_time);
    crate::apply_motion(&ctx, true);
    assert_eq!(times(), [0.0; 2]);
    crate::apply_motion(&ctx, false);
    assert_eq!(times(), [crate::ANIMATION_SECONDS; 2]);
}
