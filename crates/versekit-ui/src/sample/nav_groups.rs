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

//! The folded groups of the menu are kept in the settings file under the names of 4.12 (`gruppe_zu_<id>`): a group
//! folded there starts folded, and a click on its head is written.

use egui::{Event, Pos2, Rect, vec2};
use versekit_core::language::t;

use super::SamplePage;
use super::real_data::real_page;

const SIZE: (f32, f32) = (1300.0, 820.0);

/// One frame with `events`; the texts it drew with their places.
fn frame(ctx: &egui::Context, page: &mut SamplePage, events: Vec<Event>) -> Vec<(String, Pos2)> {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(SIZE.0, SIZE.1))),
        events,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        page.show(ui);
    });
    output.textures_delta.clear();
    let mut texts = Vec::new();
    fn collect(shape: &egui::Shape, into: &mut Vec<(String, Pos2)>) {
        match shape {
            egui::Shape::Text(text) => into.push((text.galley.text().to_string(), text.pos)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, into)),
            _ => {}
        }
    }
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut texts);
    }
    texts
}

/// A few quiet frames (the fold takes its time); the texts of the last.
fn settle(ctx: &egui::Context, page: &mut SamplePage) -> Vec<(String, Pos2)> {
    let mut texts = Vec::new();
    for _ in 0..30 {
        texts = frame(ctx, page, Vec::new());
    }
    texts
}

fn click(ctx: &egui::Context, page: &mut SamplePage, label: &str) -> Vec<(String, Pos2)> {
    click_beside(ctx, page, label, vec2(4.0, 4.0))
}

/// The arrow at the right edge of a group head: a click there folds the group, whatever its name is.
fn click_arrow(ctx: &egui::Context, page: &mut SamplePage, label: &str) -> Vec<(String, Pos2)> {
    click_beside(ctx, page, label, vec2(ARROW_FROM_NAME, 4.0))
}

/// How far right of the start of its name the arrow of a group head stands (the menu is 220 points wide in this
/// window, the arrow area its last 28).
const ARROW_FROM_NAME: f32 = 196.0;

fn click_beside(ctx: &egui::Context, page: &mut SamplePage, label: &str, by: egui::Vec2) -> Vec<(String, Pos2)> {
    let texts = settle(ctx, page);
    let (_, at) = texts
        .iter()
        .find(|(text, _)| text == label)
        .unwrap_or_else(|| panic!("{label:?} not drawn: {texts:?}"));
    let at = *at + by;
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(ctx, page, vec![Event::PointerMoved(at)]);
    frame(ctx, page, vec![button(true)]);
    frame(ctx, page, vec![button(false)]);
    settle(ctx, page)
}

fn shows(texts: &[(String, Pos2)], text: &str) -> bool {
    texts.iter().any(|(shown, _)| shown == text)
}

#[test]
fn a_group_folded_in_4_12_starts_folded_and_a_click_on_its_arrow_is_kept() {
    let _language = crate::language_lock();
    let (mut page, dir) = real_page("gruppen", "{\n  \"gruppe_zu_logistik\": true\n}\n", &[]);
    page.open_overview();
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let (head, entry, other) = (t("hf_gruppe_logistik").to_uppercase(), t("hf_hangar"), t("hf_liste"));
    let texts = settle(&ctx, &mut page);
    assert!(shows(&texts, &other), "another group is open: {texts:?}");
    assert!(!shows(&texts, &entry), "the group folded in 4.12 starts folded: {texts:?}");

    let texts = click_arrow(&ctx, &mut page, &head);
    assert!(shows(&texts, &entry), "a click opens it: {texts:?}");
    assert_eq!(page.page_key(), "", "the arrow opens no page");
    let file = || std::fs::read_to_string(dir.join("einstellungen.json")).unwrap();
    assert!(file().contains("\"gruppe_zu_logistik\": false"), "{}", file());

    let texts = click_arrow(&ctx, &mut page, &head);
    assert!(!shows(&texts, &entry), "folded again");
    assert!(file().contains("\"gruppe_zu_logistik\": true"), "{}", file());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_order_of_the_groups_is_kept_and_starts_as_it_was() {
    let _language = crate::language_lock();
    let stored = "{\n  \"menue_gruppen_reihenfolge\": [\"info\", \"gibt_es_nicht\", \"handel\", \"info\"]\n}\n";
    let (mut page, dir) = real_page("gruppen-reihe", stored, &[]);
    // Info and Handel first, an unknown or doubled id left out, the rest in the usual order.
    let names: Vec<&str> = page.group_order.iter().map(|&g| super::NAV[g].0).collect();
    assert_eq!(names[..3], ["hf_gruppe_info", "hf_gruppe_handel", "hf_gruppe_bp"], "{names:?}");
    assert_eq!(page.group_order.len(), super::NAV.len(), "every group once");
    page.open_overview();
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let texts = settle(&ctx, &mut page);
    let y = |key: &str| {
        let head = t(key).to_uppercase();
        texts.iter().find(|(text, _)| *text == head).map(|(_, at)| at.y).unwrap_or_else(|| panic!("{head}: {texts:?}"))
    };
    assert!(y("hf_gruppe_info") < y("hf_gruppe_handel") && y("hf_gruppe_handel") < y("hf_gruppe_bp"), "drawn in that order");

    // A new order (as a drag leaves it) is written with the ids of the groups.
    page.group_order.swap(0, 1);
    let _ = settle(&ctx, &mut page);
    let file = std::fs::read_to_string(dir.join("einstellungen.json")).unwrap();
    assert!(file.contains("\"handel\",") && file.find("\"handel\"") < file.find("\"info\""), "{file}");
    let _ = std::fs::remove_dir_all(dir);
}

/// The page open after a click on the head named `head`, from the overview, with `stored` in the settings.
fn page_after_head_click(name: &str, stored: &str, head: &str) -> String {
    let (mut page, dir) = real_page(name, stored, &[]);
    page.open_overview();
    let ctx = egui::Context::default();
    crate::install(&ctx);
    click(&ctx, &mut page, &t(head).to_uppercase());
    let opened = page.page_key().to_string();
    let _ = std::fs::remove_dir_all(dir);
    opened
}

#[test]
fn a_click_on_a_group_name_opens_its_first_page_while_nothing_is_known() {
    let _language = crate::language_lock();
    assert_eq!(page_after_head_click("kopf-erste", "", "hf_gruppe_logistik"), "hf_hangar");
    assert_eq!(page_after_head_click("kopf-erste-bp", "", "hf_gruppe_bp"), "hf_liste");
}

#[test]
fn a_click_on_a_group_name_opens_the_page_used_last() {
    let _language = crate::language_lock();
    let stored = concat!(
        "{\"bereich_zuletzt\": {\"bauplaene\": \"hf_auftragslog\"}, ",
        "\"bereich_zaehler\": {\"bauplaene\": {\"hf_liste\": 9}}}"
    );
    assert_eq!(page_after_head_click("kopf-zuletzt", stored, "hf_gruppe_bp"), "hf_auftragslog");
}

#[test]
fn without_a_last_page_a_click_on_a_group_name_opens_the_page_used_most() {
    let _language = crate::language_lock();
    let stored = concat!(
        "{\"bereich_zuletzt\": {\"bauplaene\": \"hf_gibt_es_nicht\"}, ",
        "\"bereich_zaehler\": {\"bauplaene\": {\"hf_liste\": 1, \"hf_auftragslog\": 4}}}"
    );
    assert_eq!(page_after_head_click("kopf-meist", stored, "hf_gruppe_bp"), "hf_auftragslog");
}

#[test]
fn a_page_opened_by_the_menu_is_the_one_the_group_name_opens_next_time_and_is_written() {
    let _language = crate::language_lock();
    let (mut page, dir) = real_page("kopf-merken", "", &[]);
    page.open_overview();
    let ctx = egui::Context::default();
    crate::install(&ctx);
    click(&ctx, &mut page, &t("hf_auftragslog"));
    assert_eq!(page.page_key(), "hf_auftragslog");
    let file = || std::fs::read_to_string(dir.join("einstellungen.json")).unwrap();
    settle(&ctx, &mut page);
    assert!(file().contains("\"bauplaene\": \"hf_auftragslog\""), "{}", file());
    page.open_overview();
    click(&ctx, &mut page, &t("hf_gruppe_bp").to_uppercase());
    assert_eq!(page.page_key(), "hf_auftragslog", "the group name leads back to it");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_arrow_of_a_group_head_only_folds_and_the_name_opens_a_page_and_unfolds() {
    let _language = crate::language_lock();
    let (mut page, dir) = real_page("kopf-pfeil", "", &[]);
    page.open_overview();
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let (head, entry) = (t("hf_gruppe_logistik").to_uppercase(), t("hf_meinlager"));
    assert!(shows(&settle(&ctx, &mut page), &entry), "open at first");
    let texts = click_arrow(&ctx, &mut page, &head);
    assert!(!shows(&texts, &entry), "the arrow folds it: {texts:?}");
    assert_eq!(page.page_key(), "", "and opens nothing");
    // The name of the folded group opens its page and the group opens with it.
    let texts = click(&ctx, &mut page, &head);
    assert_eq!(page.page_key(), "hf_hangar");
    assert!(shows(&texts, &entry), "the group is open again: {texts:?}");
    let _ = std::fs::remove_dir_all(dir);
}

/// The six pages of the settings in their order, each with a row in the side bar; the parts of the two pages made of
/// parts in theirs, the most used first.
#[test]
fn the_settings_have_their_pages_in_the_order_of_the_menu() {
    let _language = crate::language_lock();
    let settings: Vec<&str> =
        super::NAV.iter().find(|(group, _)| *group == "hf_gruppe_einst").unwrap().1.iter().map(|(page, _)| *page).collect();
    assert_eq!(
        settings,
        ["hf_allgemein", "hf_toene", "hf_overlay", "hf_streamdeck", "hf_spieldaten", "hf_verbindungen"]
    );
    assert_eq!(
        super::page_parts("hf_spieldaten"),
        ["hf_spieldaten", "hf_erkennung", "hf_ordner", "hf_module", "hf_startprogramme", "hf_sichern"]
    );
    assert_eq!(super::page_parts("hf_verbindungen"), ["k_basetool_verbindung", "s_os_seite", "s_dienste"]);
    assert_eq!(super::page_parts("hf_streamdeck"), ["hf_tastenkuerzel", "s_reiter_streamdeck", "s_reiter_touchportal"]);
    // The tabs, in this order.
    let tabs = |page: &str| super::tabs_of(page).expect("tabs").1.iter().map(|(_, name, _)| *name).collect::<Vec<_>>();
    assert_eq!(tabs("hf_spieldaten"), ["hf_spieldaten", "hf_startprogramme", "hf_sichern"]);
    assert_eq!(tabs("hf_verbindungen"), ["k_basetool_verbindung", "s_os_seite", "s_dienste"]);
    assert_eq!(tabs("hf_streamdeck"), ["hf_tastenkuerzel", "s_reiter_streamdeck", "s_reiter_touchportal"]);
    // The overlay: what it shows is used most, then when and how it shows, then the info bar.
    assert_eq!(super::page_parts("hf_overlay"), ["hf_overlay", "s_reiter_ov_sichtbar", "s_reiter_infoleiste"]);
    assert_eq!(tabs("hf_overlay"), ["s_ov_gruppe_inhalt", "s_reiter_ov_sichtbar", "s_reiter_infoleiste"]);
    assert_eq!(super::page_parts("hf_toene"), ["hf_toene"], "a page of its own is its one part");
    let blueprints = super::NAV.iter().find(|(group, _)| *group == "hf_gruppe_bp").unwrap().1;
    assert!(!blueprints.iter().any(|(page, _)| *page == "hf_erkennung"), "not in the blueprint group");
    // Each new page has its name in both languages, and the side bar shows it once a page of the group is open.
    for key in ["hf_toene", "hf_spieldaten", "hf_verbindungen", "s_dienste", "s_reiter_ov_sichtbar", "s_reiter_infoleiste", "s_sw_helm"] {
        for lang in [versekit_core::language::Lang::De, versekit_core::language::Lang::En] {
            assert_ne!(versekit_core::language::t_in(lang, key), key, "{key} {lang:?}");
        }
    }
    let (mut page, dir) = real_page("erkennung-menue", "", &[]);
    page.go_to("hf_toene");
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let texts = settle(&ctx, &mut page);
    assert!(shows(&texts, &t("hf_toene")), "the page has its row in the side bar: {texts:?}");
    let _ = std::fs::remove_dir_all(dir);
}
