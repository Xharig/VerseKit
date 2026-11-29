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

//! The overview has two tabs: the cards with the telemetry, and "Anpassen" with the settings of the dashboard and the
//! hidden cards and telemetry values. The first tab has no setting and no button of anything hidden; the second one
//! has them, and a click brings a card or a value back.

use egui::{Pos2, Rect};
use versekit_core::language::{self, Arg, Choice, t, tf};
use versekit_core::telemetry::catalog::{self, Group};

use super::SamplePage;

thread_local! {
    static CTX: egui::Context = {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        ctx
    };
}

/// A window tall enough for the whole overview, so nothing is left out of the frame.
const SIZE: (f32, f32) = (1400.0, 5000.0);

/// One frame of `page` with `events`; every text drawn with its place.
fn frame(page: &mut SamplePage, events: Vec<egui::Event>) -> Vec<(String, Pos2)> {
    fn collect(shape: &egui::Shape, into: &mut Vec<(String, Pos2)>) {
        match shape {
            egui::Shape::Text(text) => into.push((text.galley.text().to_string(), text.pos)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, into)),
            _ => {}
        }
    }
    CTX.with(|ctx| {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(SIZE.0, SIZE.1))),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            page.show(ui);
        });
        output.textures_delta.clear();
        let mut texts = Vec::new();
        output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut texts));
        texts
    })
}

/// A few frames, so the layout settles; the texts of the last one.
fn settled(page: &mut SamplePage) -> Vec<(String, Pos2)> {
    let mut texts = Vec::new();
    for _ in 0..4 {
        texts = frame(page, Vec::new());
    }
    texts
}

/// How often `text` is drawn as a whole.
fn count(texts: &[(String, Pos2)], text: &str) -> usize {
    texts.iter().filter(|(shown, _)| shown == text).count()
}

/// Clicks the rightmost text that reads `text` (the content stands right of the menu) and lets the page settle.
fn click(page: &mut SamplePage, texts: &[(String, Pos2)], text: &str) -> Vec<(String, Pos2)> {
    let at = texts
        .iter()
        .filter(|(shown, _)| shown == text)
        .map(|(_, at)| *at)
        .max_by(|a, b| a.x.total_cmp(&b.x))
        .unwrap_or_else(|| panic!("`{text}` is not drawn: {texts:?}"));
    let pos = at + egui::vec2(4.0, 4.0);
    let button = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(page, vec![egui::Event::PointerMoved(pos)]);
    frame(page, vec![button(true)]);
    frame(page, vec![button(false)]);
    settled(page)
}

/// The setting of the tab the overview was left in.
fn stored_tab(page: &SamplePage) -> Option<String> {
    page.setting_values()
        .into_iter()
        .find(|(key, _)| *key == super::OVERVIEW_VIEW_SETTING)
        .and_then(|(_, value)| value.as_str().map(str::to_string))
}

/// The switches and the button of the settings of the dashboard, which stand on the tab "Anpassen" only.
const SETTINGS: [&str; 5] = ["tm_im_overlay", "tm_bio_zeigen", "tm_leere_aus", "tm_sitz_folgen", "tm_zuruecksetzen"];

#[test]
fn the_overview_shows_no_hidden_buttons_and_no_settings_and_its_tab_anpassen_has_them() {
    let _language = crate::language_lock();
    versekit_core::theme::set_thread_current("original");
    for choice in [Choice::De, Choice::En] {
        language::set_thread_language(choice);
        let mut page = SamplePage::preview();
        page.go_to("");
        page.overview_customize = false;
        let at = page.tiles.iter().position(|tile| !tile.pinned).expect("a card of the overview");
        page.tiles[at].hidden = true;
        let card_key = page.tiles[at].key.clone();
        let card = super::tile_of(&card_key).1;
        // A value of the catalogue the first preset of the sample does not show.
        let value = catalog::entry("tempo").expect("speed in the catalogue").name();
        assert!(!page.telemetry.board.presets[0].contains("tempo"), "speed is hidden on the first preset");

        // The tab of the cards: the tabs, the keys with the hint to the tab of the hidden, no hidden button.
        let overview = settled(&mut page);
        let hidden_tab = t("s_ub_reiter_anpassen");
        assert!(count(&overview, &t("hf_uebersicht")) >= 1 && count(&overview, &hidden_tab) == 1, "{overview:?}");
        assert!(count(&overview, &t("s_kt_tasten_reiter")) >= 1, "the keys name the tab of the hidden: {overview:?}");
        assert_eq!(count(&overview, &t("s_ke_ausgeblendet")), 0, "no label of hidden tiles: {overview:?}");
        assert_eq!(count(&overview, &value), 0, "no button of a hidden value on the tab of the cards");
        for key in SETTINGS {
            assert_eq!(count(&overview, &t(key)), 0, "{key} is not on the tab of the cards: {overview:?}");
        }
        let card_on_overview = count(&overview, &card);

        // The tab "Anpassen": the settings of the dashboard, the card and the value as buttons, remembered as the tab
        // of the overview.
        let hidden = click(&mut page, &overview, &hidden_tab);
        assert!(page.overview_customize, "the click on the tab chose it");
        assert_eq!(stored_tab(&page).as_deref(), Some(super::CUSTOMIZE_VIEW));
        for key in SETTINGS {
            assert_eq!(count(&hidden, &t(key)), 1, "{key} is on the tab Anpassen: {hidden:?}");
        }
        let heading = tf("s_ub_dashboard", &[("0", Arg::from(page.telemetry.board.presets[0].title()))]);
        assert_eq!(count(&hidden, &heading), 1, "the settings name the preset: {hidden:?}");
        assert_eq!(count(&hidden, &t("s_ub_karten")), 1, "{hidden:?}");
        assert_eq!(count(&hidden, &card), card_on_overview + 1, "the hidden card as a button: {hidden:?}");
        assert_eq!(count(&hidden, &value), 1, "the hidden value as a button");
        assert_eq!(count(&hidden, &t("s_ub_nichts")), 0);

        // A click brings each back.
        let after = click(&mut page, &hidden, &card);
        assert!(!page.tiles.iter().find(|tile| tile.key == card_key).expect("the card").hidden, "the card is back");
        assert_eq!(count(&after, &card), card_on_overview, "its button is gone");
        click(&mut page, &after, &value);
        assert!(page.telemetry.board.presets[0].contains("tempo"), "the value is back on the preset");

        // Nothing hidden: one sentence.
        let preset = &mut page.telemetry.board.presets[0];
        for group in Group::ALL {
            let keys: Vec<&str> = catalog::of_group(group).map(|entry| entry.key).collect();
            for key in keys {
                preset.show(key);
            }
        }
        let empty = settled(&mut page);
        assert_eq!(count(&empty, &t("s_ub_nichts")), 1, "{empty:?}");
        assert_eq!(count(&empty, &t("s_ub_karten")), 0);
    }
    language::set_thread_language(Choice::De);
}
