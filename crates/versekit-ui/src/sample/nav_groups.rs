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
    let (_, at) =
        texts.iter().find(|(text, _)| text == label).unwrap_or_else(|| panic!("{label:?} not drawn: {texts:?}"));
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
    let (mut page, dir) = real_page("gruppen", "{\n  \"gruppe_zu_flotte_lager\": true\n}\n", &[]);
    page.open_overview();
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let (head, entry, other) = (t("hf_gruppe_flotte").to_uppercase(), t("hf_hangar"), t("hf_liste"));
    let texts = settle(&ctx, &mut page);
    assert!(shows(&texts, &other), "another group is open: {texts:?}");
    assert!(!shows(&texts, &entry), "the group folded in 4.12 starts folded: {texts:?}");

    let texts = click_arrow(&ctx, &mut page, &head);
    assert!(shows(&texts, &entry), "a click opens it: {texts:?}");
    assert_eq!(page.page_key(), "", "the arrow opens no page");
    let file = || std::fs::read_to_string(dir.join("einstellungen.json")).unwrap();
    assert!(file().contains("\"gruppe_zu_flotte_lager\": false"), "{}", file());

    let texts = click_arrow(&ctx, &mut page, &head);
    assert!(!shows(&texts, &entry), "folded again");
    assert!(file().contains("\"gruppe_zu_flotte_lager\": true"), "{}", file());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_order_of_the_groups_is_kept_and_starts_as_it_was() {
    let _language = crate::language_lock();
    let stored = "{\n  \"menue_gruppen_reihenfolge\": [\"info\", \"gibt_es_nicht\", \"handel_geld\", \"info\"]\n}\n";
    let (mut page, dir) = real_page("gruppen-reihe", stored, &[]);
    // Info and Handel first, an unknown or doubled id left out, the rest in the usual order.
    let names: Vec<&str> = page.group_order.iter().map(|&g| super::NAV[g].0).collect();
    assert_eq!(names[..3], ["hf_gruppe_info", "hf_gruppe_handelgeld", "hf_gruppe_industrie"], "{names:?}");
    assert_eq!(page.group_order.len(), super::NAV.len(), "every group once");
    page.open_overview();
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let texts = settle(&ctx, &mut page);
    let y = |key: &str| {
        let head = t(key).to_uppercase();
        texts.iter().find(|(text, _)| *text == head).map(|(_, at)| at.y).unwrap_or_else(|| panic!("{head}: {texts:?}"))
    };
    assert!(
        y("hf_gruppe_info") < y("hf_gruppe_handelgeld") && y("hf_gruppe_handelgeld") < y("hf_gruppe_industrie"),
        "drawn in that order"
    );

    // A new order (as a drag leaves it) is written with the ids of the groups.
    page.group_order.swap(0, 1);
    let _ = settle(&ctx, &mut page);
    let file = std::fs::read_to_string(dir.join("einstellungen.json")).unwrap();
    assert!(file.contains("\"handel_geld\",") && file.find("\"handel_geld\"") < file.find("\"info\""), "{file}");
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
    assert_eq!(page_after_head_click("kopf-erste", "", "hf_gruppe_flotte"), "hf_hangar");
    assert_eq!(page_after_head_click("kopf-erste-bp", "", "hf_gruppe_industrie"), "hf_liste");
}

#[test]
fn a_click_on_a_group_name_opens_the_page_used_last() {
    let _language = crate::language_lock();
    let stored = concat!(
        "{\"bereich_zuletzt\": {\"industrie\": \"hf_herstellung\"}, ",
        "\"bereich_zaehler\": {\"industrie\": {\"hf_liste\": 9}}}"
    );
    assert_eq!(page_after_head_click("kopf-zuletzt", stored, "hf_gruppe_industrie"), "hf_herstellung");
}

/// Settings stored while "hf_auftragslog" stood in the industry group: the industry head opens the page of its own group
/// used most, and the pin of the log stays.
#[test]
fn settings_stored_with_the_log_in_the_industry_group_still_hold() {
    let _language = crate::language_lock();
    let stored = concat!(
        "{\"bereich_zuletzt\": {\"industrie\": \"hf_auftragslog\"}, ",
        "\"bereich_zaehler\": {\"industrie\": {\"hf_auftragslog\": 9, \"hf_herstellung\": 2}}, ",
        "\"karten_angeheftet\": [\"auftragslog\"], \"startseite\": \"hf_auftragslog\"}"
    );
    let (mut page, dir) = real_page("log-moved", stored, &[]);
    assert_eq!(page.start_page, "hf_auftragslog", "the start page stays");
    let file = std::fs::read_to_string(dir.join("einstellungen.json")).unwrap();
    assert!(file.contains("\"karten_angeheftet\": [\"auftragslog\"]"), "the pin stays: {file}");
    page.open_overview();
    let ctx = egui::Context::default();
    crate::install(&ctx);
    click(&ctx, &mut page, &t("hf_gruppe_industrie").to_uppercase());
    assert_eq!(page.page_key(), "hf_herstellung");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn without_a_last_page_a_click_on_a_group_name_opens_the_page_used_most() {
    let _language = crate::language_lock();
    let stored = concat!(
        "{\"bereich_zuletzt\": {\"industrie\": \"hf_gibt_es_nicht\"}, ",
        "\"bereich_zaehler\": {\"industrie\": {\"hf_liste\": 1, \"hf_herstellung\": 4}}}"
    );
    assert_eq!(page_after_head_click("kopf-meist", stored, "hf_gruppe_industrie"), "hf_herstellung");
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
    assert!(file().contains("\"auftraege_npcs\": \"hf_auftragslog\""), "{}", file());
    page.open_overview();
    click(&ctx, &mut page, &t("hf_gruppe_npcs").to_uppercase());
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
    let (head, entry) = (t("hf_gruppe_flotte").to_uppercase(), t("hf_meinlager"));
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
    let settings: Vec<&str> = super::NAV
        .iter()
        .find(|(group, _)| *group == "hf_gruppe_einst")
        .unwrap()
        .1
        .iter()
        .map(|(page, _)| *page)
        .collect();
    assert_eq!(
        settings,
        ["hf_allgemein", "hf_toene", "hf_overlay", "hf_streamdeck", "hf_spieldaten", "hf_verbindungen"]
    );
    assert_eq!(
        super::page_parts("hf_spieldaten"),
        ["hf_spieldaten", "hf_erkennung", "hf_ordner", "hf_module", "hf_startprogramme", "hf_sichern"]
    );
    assert_eq!(
        super::page_parts("hf_verbindungen"),
        ["k_basetool_verbindung", "s_kw_seite", "s_os_seite", "s_dienste"]
    );
    assert_eq!(super::page_parts("hf_streamdeck"), ["hf_tastenkuerzel", "s_reiter_streamdeck", "s_reiter_touchportal"]);
    // The tabs, in this order.
    let tabs = |page: &str| super::tabs_of(page).expect("tabs").1.iter().map(|(_, name, _)| *name).collect::<Vec<_>>();
    assert_eq!(tabs("hf_spieldaten"), ["hf_spieldaten", "hf_startprogramme", "hf_sichern"]);
    assert_eq!(tabs("hf_verbindungen"), ["s_kartell_reiter", "s_os_seite", "s_dienste"]);
    assert_eq!(tabs("hf_streamdeck"), ["hf_tastenkuerzel", "s_reiter_streamdeck", "s_reiter_touchportal"]);
    // The overlay: what it shows is used most, then when and how it shows, then the info bar.
    assert_eq!(super::page_parts("hf_overlay"), ["hf_overlay", "s_reiter_ov_sichtbar", "s_reiter_infoleiste"]);
    assert_eq!(tabs("hf_overlay"), ["s_ov_gruppe_inhalt", "s_reiter_ov_sichtbar", "s_reiter_infoleiste"]);
    assert_eq!(super::page_parts("hf_toene"), ["hf_toene"], "a page of its own is its one part");
    let blueprints = super::NAV.iter().find(|(group, _)| *group == "hf_gruppe_industrie").unwrap().1;
    assert!(!blueprints.iter().any(|(page, _)| *page == "hf_erkennung"), "not in the blueprint group");
    // Each new page has its name in both languages, and the side bar shows it once a page of the group is open.
    for key in [
        "hf_toene",
        "hf_spieldaten",
        "hf_verbindungen",
        "s_dienste",
        "s_reiter_ov_sichtbar",
        "s_reiter_infoleiste",
        "s_sw_helm",
    ] {
        for lang in [versekit_core::language::Lang::De, versekit_core::language::Lang::En] {
            assert_ne!(versekit_core::language::t_in(lang, key), key, "{key} {lang:?}");
        }
    }
    let (mut page, dir) = real_page("erkennung-menue", "", &[]);
    page.go_to("hf_toene");
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let texts = settle(&ctx, &mut page);
    assert!(shows(&texts, &t("hf_toene")), "the page has its tab: {texts:?}");
    let _ = std::fs::remove_dir_all(dir);
}

/// The menu is sorted by what the player does: the groups and their pages in this order, every page once, and the old
/// ids of the groups in the settings do no harm.
#[test]
fn the_menu_is_sorted_by_activity_and_every_page_stands_once() {
    let _language = crate::language_lock();
    let expected: [(&str, Vec<&str>); 9] = [
        ("hf_gruppe_industrie", vec!["hf_liste", "hf_herstellung", "hf_bergbau", "hf_bergung"]),
        ("hf_gruppe_handelgeld", vec!["hf_laeden", "hf_verkauf", "hf_finanzen", "hf_bank"]),
        ("hf_gruppe_flotte", vec!["hf_hangar", "hf_meinlager", "hf_staffellager", super::ORG_STOCK_PAGE]),
        (
            "hf_gruppe_npcs",
            vec![
                super::CONTRACT_FINDER_PAGE,
                "hf_auftragslog",
                "hf_wikelo",
                "hf_auftraege_bt",
                super::ORG_ORDERS_PAGE,
                "hf_bedarf",
                "hf_einkaufsliste",
            ],
        ),
        ("hf_gruppe_fps", vec!["hf_contested"]),
        ("hf_gruppe_statistik", vec![super::STATS_PAGE]),
        ("hf_gruppe_einst", SETTINGS_PAGES.to_vec()),
        (
            "hf_gruppe_spiel",
            vec!["hf_spiel", "hf_uebersetzung", "hf_grafik", "hf_blickwinkel", "hf_joysticks", "hf_achsen"],
        ),
        ("hf_gruppe_info", vec!["hf_ueber", "hf_patchaenderungen", "hf_serverstatus", "hf_handlesuche", "hf_danke"]),
    ];
    let actual: Vec<(&str, Vec<&str>)> =
        super::NAV.iter().map(|(group, pages)| (*group, pages.iter().map(|(page, _)| *page).collect())).collect();
    assert_eq!(actual, expected);
    let mut all: Vec<&str> = actual.iter().flat_map(|(_, pages)| pages.iter().copied()).collect();
    let count = all.len();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), count, "no page stands in two groups");
    for (group, _) in super::NAV {
        for lang in [versekit_core::language::Lang::De, versekit_core::language::Lang::En] {
            assert_ne!(versekit_core::language::t_in(lang, group), group, "{group} {lang:?}");
        }
    }
    // Ids of the groups the older versions stored (and a folded group of them) are left out; every group comes once.
    let stored = "{\n  \"gruppe_zu_logistik\": true,\n  \"menue_gruppen_reihenfolge\": [\"logistik\", \"bauplaene\", \"fps\"]\n}\n";
    let (mut page, dir) = real_page("gruppen-alt", stored, &[]);
    let names: Vec<&str> = page.group_order.iter().map(|&g| super::NAV[g].0).collect();
    assert_eq!(names[0], "hf_gruppe_fps", "only the known id of the stored order counts: {names:?}");
    assert_eq!(names.len(), super::NAV.len());
    page.open_overview();
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let texts = settle(&ctx, &mut page);
    assert!(page.groups_closed.iter().all(|closed| !closed), "an old folded group folds none of the new ones");
    assert!(shows(&texts, &t("hf_gruppe_fps").to_uppercase()), "{texts:?}");
    // A jump to a page opens the group the page stands in now, whichever group the caller names.
    page.open_page(&ctx, "hf_bergbau", "hf_gruppe_abbau");
    assert_eq!(page.page_key(), "hf_bergbau");
    let _ = std::fs::remove_dir_all(dir);
}

/// The six pages of the settings, in the order of their tabs.
const SETTINGS_PAGES: [&str; 6] =
    ["hf_allgemein", "hf_toene", "hf_overlay", "hf_streamdeck", "hf_spieldaten", "hf_verbindungen"];

/// The menu keeps one entry for the settings, whichever page is open, and every other group its entries.
#[test]
fn the_menu_has_one_entry_for_the_settings_and_leaves_the_other_groups_as_they_are() {
    let hits_of = |group: &str| -> Vec<(&'static str, &'static str, String)> {
        let pages = super::NAV.iter().find(|(own, _)| *own == group).expect("the group").1;
        pages.iter().map(|(page, icon)| (*page, *icon, t(page))).collect()
    };
    let six = hits_of(super::SETTINGS_GROUP);
    assert_eq!(six.len(), SETTINGS_PAGES.len());
    for open in ["", "hf_liste", "hf_toene", "hf_verbindungen"] {
        let entries = super::menu_entries(super::SETTINGS_GROUP, six.clone(), false, open, None);
        assert_eq!(entries.len(), 1, "one entry for the settings with {open:?} open: {entries:?}");
        let leads_to = if SETTINGS_PAGES.contains(&open) { open } else { "hf_allgemein" };
        assert_eq!(entries[0].0, leads_to, "the entry leads to the open page, else to the first");
    }
    let last = super::menu_entries(super::SETTINGS_GROUP, six.clone(), false, "", Some("hf_overlay"));
    assert_eq!(last[0].0, "hf_overlay", "the page used last");
    let gone = super::menu_entries(super::SETTINGS_GROUP, six.clone(), false, "", Some("seite_gibt_es_nicht"));
    assert_eq!(gone[0].0, "hf_allgemein", "a last page of the group that is not shown leads to the first");
    // A search shows every hit, each leading to its own page.
    assert_eq!(super::menu_entries(super::SETTINGS_GROUP, six, true, "", None).len(), SETTINGS_PAGES.len());
    for (group, pages) in super::NAV.iter().filter(|(group, _)| *group != super::SETTINGS_GROUP) {
        let hits = hits_of(group);
        let entries = super::menu_entries(group, hits.clone(), false, "", None);
        assert_eq!(entries, hits, "{group} stays as it is");
        assert_eq!(entries.len(), pages.len());
    }
}

/// In the window: the settings are one entry in the side bar, a click on it opens a page with a tab for each of the six
/// pages, a click on a tab opens that page, and a page with tabs of its own keeps them in a second row.
#[test]
fn the_settings_stand_as_one_entry_and_their_pages_as_tabs() {
    let _language = crate::language_lock();
    let (mut page, dir) = real_page("einst-eintrag", "", &[]);
    page.open_overview();
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let entry = t("hf_gruppe_einst");
    // The other groups folded, so that the settings stand within the height of the window.
    for (group, _) in super::NAV.iter().filter(|(group, _)| *group != super::SETTINGS_GROUP) {
        crate::widgets::set_nav_section_open(&ctx, &t(group), false);
    }
    let texts = settle(&ctx, &mut page);
    assert!(shows(&texts, &entry), "the one entry: {texts:?}");
    for key in SETTINGS_PAGES {
        assert!(!shows(&texts, &t(key)), "{key} has no entry of its own in the side bar: {texts:?}");
    }
    click(&ctx, &mut page, &entry);
    assert_eq!(page.page_key(), "hf_allgemein", "the entry opens the first page while nothing is known");
    let texts = settle(&ctx, &mut page);
    for key in SETTINGS_PAGES {
        assert!(shows(&texts, &t(key)), "{key} is a tab: {texts:?}");
    }
    // Each tab opens its page; the entry stays lit by the page being one of the group.
    for key in SETTINGS_PAGES {
        page.go_to("hf_allgemein");
        let texts = settle(&ctx, &mut page);
        // The tab, not the heading of the page: the last text of that name above the first card.
        let at = texts
            .iter()
            .filter(|(text, at)| *text == t(key) && at.x > 240.0)
            .map(|(_, at)| *at)
            .next_back()
            .unwrap_or_else(|| panic!("{key}: {texts:?}"));
        let at = at + vec2(4.0, 4.0);
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(&ctx, &mut page, vec![Event::PointerMoved(at)]);
        frame(&ctx, &mut page, vec![button(true)]);
        frame(&ctx, &mut page, vec![button(false)]);
        settle(&ctx, &mut page);
        assert_eq!(page.page_key(), key, "the tab of {key} opens it");
    }
    // A page with tabs of its own shows them as well.
    page.go_to("hf_streamdeck");
    let texts = settle(&ctx, &mut page);
    let own_tabs = ["hf_tastenkuerzel", "s_reiter_streamdeck", "s_reiter_touchportal"];
    for key in SETTINGS_PAGES.iter().copied().chain(own_tabs) {
        assert!(shows(&texts, &t(key)), "{key}: {texts:?}");
    }
    // The search still finds the pages one by one.
    page.open_overview();
    page.nav_filter = t("hf_toene");
    let texts = settle(&ctx, &mut page);
    assert!(shows(&texts, &t("hf_toene")), "the search shows the page: {texts:?}");
    let _ = std::fs::remove_dir_all(dir);
}

/// Every way of jumping to a page, from a tile of the overview, a clicked name, the menu of the overlay and a page name
/// of 4.12: with the switch on the group of the page folds, with it off every group stays as it was, open or folded.
#[test]
fn a_jump_folds_the_group_of_the_page_only_while_the_switch_is_on() {
    use crate::widgets::{nav_section_open, set_nav_section_open};

    type Jump = fn(&egui::Context, &mut SamplePage);
    let tile: Jump = |ctx, page| {
        page.open_overview();
        let texts = settle(ctx, page);
        let title = t("hf_hangar");
        // Right of the menu, which names the page too.
        let (_, at) = texts
            .iter()
            .find(|(text, at)| *text == title && at.x > 260.0)
            .unwrap_or_else(|| panic!("no tile: {texts:?}"));
        let at = *at + vec2(6.0, 6.0);
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(ctx, page, vec![Event::PointerMoved(at)]);
        frame(ctx, page, vec![button(true)]);
        frame(ctx, page, vec![button(false)]);
    };
    let name: Jump = |ctx, _| crate::links::ask(ctx, crate::links::Kind::Ore, "Gold");
    let overlay: Jump = |ctx, page| {
        let signals = super::MainSignals::default();
        signals.note(super::Signal::OpenMining);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| signals.apply(ui.ctx(), page));
        output.textures_delta.clear();
    };
    let old_name: Jump = |ctx, page| assert!(page.open_page_named(ctx, "lager"));
    let ways = [("tile", tile), ("name", name), ("overlay", overlay), ("old name", old_name)];

    let _language = crate::language_lock();
    for folds in [true, false] {
        for (way, jump) in ways {
            // Off, a group folded before the jump stays folded too.
            for open_before in [true, false] {
                let settings = format!(
                    "{{\n  \"karten_angeheftet\": [\"hangar\"], \"menue_beim_sprung_zuklappen\": {folds}\n}}\n"
                );
                let (mut page, dir) = real_page("sprung", &settings, &[]);
                page.open_overview();
                let ctx = egui::Context::default();
                crate::install(&ctx);
                settle(&ctx, &mut page);
                for (group, _) in super::NAV {
                    set_nav_section_open(&ctx, &t(group), open_before);
                }
                jump(&ctx, &mut page);
                settle(&ctx, &mut page);
                assert_ne!(page.page_key(), "", "{way}: a page was jumped to");
                let target = super::group_of(page.page_key()).expect("a page of the menu");
                let what = format!("{way}, switch {folds}, open before {open_before}");
                assert_eq!(nav_section_open(&ctx, &t(target)), open_before && !folds, "{what}");
                for (group, _) in super::NAV.iter().filter(|(group, _)| *group != target) {
                    assert_eq!(nav_section_open(&ctx, &t(group)), open_before, "{what}: {group}");
                }
                let _ = std::fs::remove_dir_all(dir);
            }
        }
    }
}

/// The switch is on unless switched off, is written with the settings and read again at the next start.
#[test]
fn the_switch_of_the_folding_on_a_jump_is_kept() {
    let _language = crate::language_lock();
    let (mut page, dir) = real_page("sprung-schalter", "", &[]);
    assert!(page.jump_folds, "on as before");
    let ctx = egui::Context::default();
    crate::install(&ctx);
    settle(&ctx, &mut page);
    page.jump_folds = false;
    settle(&ctx, &mut page);
    let file = std::fs::read_to_string(dir.join("einstellungen.json")).unwrap();
    assert!(file.contains("\"menue_beim_sprung_zuklappen\": false"), "{file}");
    let (again, other) = real_page("sprung-gelesen", &file, &[]);
    assert!(!again.jump_folds, "read again");
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(other);
}
