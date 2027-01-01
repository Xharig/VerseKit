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

//! The order of the pages of the settings: every row of the tables the rows are drawn by stands on a page (or is
//! named here as drawn elsewhere), every page key a player may have stored opens a page of the menu, and the pages
//! of the settings draw what they list.

use egui::Pos2;
use versekit_core::language::t;

use super::controls::tests::Bench;
use super::real_data::real_page;
use super::{GENERAL, Groups, LOOK_ALL, NAV, OVERLAY_ALL, PAGE_SETTINGS, SIGNATURE_CARD};

/// Rows of the tables that no page lists, with where they are now: the general switch of the overlay with the game
/// (a heading that had no switch), the errors that are always written down (a sentence in the hint of the usage),
/// MangoHud (a card of the page Installation & Pfade, only on Linux).
const NOT_ON_A_PAGE: [&str; 2] = ["s_ei_ov_spiel", "s_ei_mango"];

/// Whether `key` is a row of a page of the menu or of the card of the signature window.
fn placed(key: &str) -> bool {
    let tables = PAGE_SETTINGS.iter().map(|(_, groups)| *groups).chain([SIGNATURE_CARD]);
    tables.flat_map(|groups: Groups| groups.iter()).any(|(_, rows)| rows.iter().any(|(name, ..)| *name == key))
}

/// The rows of a table that no page shows.
fn left_out(table: Groups) -> Vec<&'static str> {
    table
        .iter()
        .flat_map(|(_, rows)| rows.iter().map(|(name, ..)| *name))
        .filter(|name| !placed(name) && !NOT_ON_A_PAGE.contains(name))
        .collect()
}

/// Nothing of the settings is lost: every row of the three tables the rows are drawn by stands on a page.
#[test]
fn every_row_of_the_settings_stands_on_a_page() {
    for (name, table) in [("OVERLAY_ALL", OVERLAY_ALL), ("GENERAL", GENERAL), ("LOOK_ALL", LOOK_ALL)] {
        assert!(left_out(table).is_empty(), "{name}: rows on no page: {:?}", left_out(table));
    }
    // MangoHud is on the page of the folders where the system starts the game with it.
    let folders = PAGE_SETTINGS.iter().find(|(page, _)| *page == "hf_ordner").expect("the folders").1;
    let mango = folders.iter().any(|(_, rows)| rows.iter().any(|(name, ..)| *name == "s_ei_mango"));
    assert_eq!(mango, cfg!(target_os = "linux"));
    // Counter-check: a table with a row of its own that no page lists is found.
    const LOST: Groups = &[("x", &[("zeile-auf-keiner-seite", "", &[])])];
    assert_eq!(left_out(LOST), ["zeile-auf-keiner-seite"]);
}

/// Each row stands on one page of the menu only: two pages with the same switch would be two places to look for it.
#[test]
fn no_row_of_the_settings_stands_on_two_pages() {
    let mut seen: Vec<(&str, &str)> = Vec::new();
    for (page, groups) in PAGE_SETTINGS {
        for (_, rows) in groups.iter() {
            for (name, ..) in rows.iter() {
                if let Some((other, _)) = seen.iter().find(|(_, row)| row == name) {
                    panic!("{name} stands on {other} and on {page}");
                }
                seen.push((page, name));
            }
        }
    }
}

/// Page keys a player may have stored (the start page, the last page of a group, a pinned card, a jump of a hint),
/// of this and of earlier versions: each opens a page of the menu.
const STORED_KEYS: [&str; 20] = [
    "hf_spieldaten",
    "hf_verbindungen",
    "hf_allgemein",
    "hf_overlay",
    "hf_streamdeck",
    "hf_darstellung",
    "hf_ordner",
    "hf_module",
    "hf_startprogramme",
    "k_basetool_verbindung",
    "s_os_seite",
    "hf_sichern",
    "hf_erkennung",
    "hf_toene",
    "hf_spielwerte",
    "hf_tastenkuerzel",
    "hf_signatur",
    "hf_shader",
    "hf_beziehungen",
    "hf_raffinerien",
];

#[test]
fn every_stored_page_key_opens_a_page_of_the_menu() {
    let _language = crate::language_lock();
    let in_menu = |key: &str| NAV.iter().any(|(_, pages)| pages.iter().any(|(page, _)| *page == key));
    for key in STORED_KEYS {
        let (page, dir) = real_page("seiten-schluessel", &format!("{{\"startseite\": \"{key}\"}}"), &[]);
        assert!(in_menu(page.page_key()), "{key} opens {:?}, no page of the menu", page.page_key());
        let _ = std::fs::remove_dir_all(dir);
        // A pinned card of the page has a page name that leads back to it.
        if let Some(name) = versekit_core::overview::page_name(key) {
            let back = versekit_core::overview::page_key(versekit_core::overview::resolve(name).0)
                .map(|back| super::SamplePage::successor_of(back).unwrap_or(back));
            assert!(back.is_some_and(in_menu), "{key}: the card {name} leads nowhere");
        }
    }
    // Counter-check: a key that never was a page does not count as one.
    assert!(!in_menu("seite-gibt-es-nicht"));
}

/// An old page of the settings that became a card or a part of another page opens that page with the card or the
/// heading of the part framed, as a jump of a hint or the menu does.
#[test]
fn an_old_page_of_the_settings_opens_its_page_with_its_card_framed() {
    let _language = crate::language_lock();
    let (page, dir) = real_page("alte-seiten", "{}", &[]);
    let mut bench = Bench::new(page);
    for (old, card) in super::controls::MOVED_SETTINGS {
        bench.page.highlight = None;
        bench.page.go_to(old);
        bench.settle();
        let to = super::SamplePage::successor_of(old).expect("a page took over");
        assert_eq!(bench.page.page_key(), to, "{old}");
        let framed = bench.page.highlight.as_ref().map(|(text, _)| text.clone());
        assert_eq!(framed, Some(t(card)), "{old}: the card {card} is framed");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// The tab "Das Kartell" has a sub-tab for the Basetool and one for the website, in this order. A jump, a pinned name,
/// a hit of the menu filter and a tab stored when the Basetool had one of its own lead to the right one; it is kept.
#[test]
fn the_kartell_tab_has_a_sub_tab_for_each_connection_and_every_way_leads_to_the_right_one() {
    let _language = crate::language_lock();
    let parts = ["k_basetool_verbindung", "s_kw_seite"];
    assert_eq!(super::KARTELL_PARTS, parts);
    let framed = |page: &super::SamplePage| page.highlight.as_ref().map(|(text, _)| text.clone());
    for (stored, sub, wanted, open) in [
        ("basetool", "", "s_kartell_reiter", 0),
        ("kartell", "", "s_kartell_reiter", 0),
        ("kartell", "basetool", "s_kartell_reiter", 0),
        ("kartell", "webseite", "s_kartell_reiter", 1),
        ("kartell", "gibt-es-nicht", "s_kartell_reiter", 0),
        ("orga", "webseite", "s_os_seite", 1),
        ("dienste", "", "s_dienste", 0),
    ] {
        let settings = format!("{{\"verbindungen_ansicht\": \"{stored}\", \"kartell_ansicht\": \"{sub}\"}}");
        let (page, dir) = real_page("kartell-reiter", &settings, &[]);
        assert_eq!(super::TABBED_PAGES[2].2[page.current_tab(2)].1, wanted, "{stored}");
        assert_eq!(page.current_kartell_tab(), open, "{stored} {sub}");
        let _ = std::fs::remove_dir_all(dir);
    }
    let (page, dir) = real_page("kartell-spruenge", "{}", &[]);
    let mut bench = Bench::new(page);
    bench.height = 3000.0;
    // The website has its own card of what is kept; the page of the Basetool begins with its own sentence.
    let own = |texts: &[(String, egui::Pos2)]| {
        (shows(texts, &t("s_btv_ohne")) || shows(texts, &t("s_btv_lead")), shows(texts, &t("s_kw_datenschutz")))
    };
    for (at, part) in parts.into_iter().enumerate() {
        // A stored last page and the wish of the Stream Deck go through the list of moved pages.
        assert_eq!(versekit_core::navigation::moved(part), "hf_verbindungen");
        bench.page.tab_of = [9; 4];
        bench.page.kartell_tab = 1 - at;
        bench.page.go_to(part);
        let texts = bench.settle();
        assert_eq!((bench.page.page_key(), bench.page.tab_of[2]), ("hf_verbindungen", 0), "{part}");
        assert_eq!(own(&texts), (at == 0, at == 1), "{part} stands alone: {texts:?}");
        let card = ["s_btv_verbindung", "s_kw_verbindung"][at];
        assert_eq!(framed(&bench.page), Some(t(card)), "{part}: its first card is framed");
        // Both names stand once, as tabs, not again as a heading.
        for name in parts {
            assert_eq!(texts.iter().filter(|(text, _)| *text == t(name)).count(), 1, "{part}: {name}");
        }
        // The choice comes back with the window.
        let again =
            super::SamplePage::with_settings(versekit_core::paths::Paths::new(super::real_data::host_in(&dir, &[])));
        assert_eq!((again.current_tab(2), again.current_kartell_tab()), (0, at), "{part}");
        // The menu filter names the connection, and the hit lies in it.
        let hit = format!("{} › {}", t("hf_verbindungen"), t(part));
        for word in ["das kartell", "krt", &t(part).to_lowercase()] {
            assert!(super::nav_hits(word, "hf_gruppe_einst", "hf_verbindungen").contains(&hit), "{word}: {hit}");
            let found = super::part_of_hit(word, "hf_gruppe_einst", "hf_verbindungen", &hit, true);
            assert_eq!(found, Some(part), "{word}");
        }
    }
    // A click on a sub-tab opens it; the page itself opens at the one it was left in.
    bench.click(&t(parts[0]));
    bench.page.go_to("hf_allgemein");
    bench.settle();
    bench.page.go_to("hf_verbindungen");
    assert_eq!(own(&bench.settle()), (true, false));
    // Back and forward show the page as it was left at that visit, also after a jump to the other connection.
    bench.page.go_to("s_kw_seite");
    bench.settle();
    bench.page.go_to("hf_allgemein");
    bench.settle();
    bench.page.go_to("k_basetool_verbindung");
    bench.settle();
    let step = |bench: &mut Bench, key: egui::Key| {
        let modifiers = egui::Modifiers::ALT;
        bench.frame(vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }]);
        let texts = bench.settle();
        (bench.page.page_key().to_string(), own(&texts))
    };
    let website = ("hf_verbindungen".to_string(), (false, true));
    let basetool = ("hf_verbindungen".to_string(), (true, false));
    assert_eq!(step(&mut bench, egui::Key::ArrowLeft).0, "hf_allgemein");
    assert_eq!(step(&mut bench, egui::Key::ArrowLeft), website);
    assert_eq!(step(&mut bench, egui::Key::ArrowRight).0, "hf_allgemein");
    assert_eq!(step(&mut bench, egui::Key::ArrowRight), basetool);
    // A pinned card of the Basetool leads to it.
    assert_eq!(versekit_core::overview::page_key("basetool"), Some(parts[0]));
    // The other tabs have no sub-tabs.
    bench.page.go_to("s_dienste");
    let texts = bench.settle();
    assert!(!shows(&texts, &t(parts[0])) && !shows(&texts, &t(parts[1])), "{texts:?}");
    let _ = std::fs::remove_dir_all(dir);
}

/// The pages Tasten & Stream Deck, Spiel & Daten, Verbindungen and Overlay have tabs. An old page key, a hit of the
/// menu filter, the Stream Deck and the stored tab open the tab that shows the part.
#[test]
fn the_tabs_of_the_pages_hold_their_parts_and_old_keys_open_them() {
    let _language = crate::language_lock();
    for (part, at) in [
        ("hf_overlay", (3, 0)),
        (super::SHOWING_PART, (3, 1)),
        (super::INFO_BAR_PART, (3, 2)),
        ("hf_tastenkuerzel", (0, 0)),
        ("s_reiter_streamdeck", (0, 1)),
        ("s_reiter_touchportal", (0, 2)),
        ("hf_spieldaten", (1, 0)),
        ("hf_erkennung", (1, 0)),
        ("hf_ordner", (1, 0)),
        ("hf_module", (1, 0)),
        ("hf_startprogramme", (1, 1)),
        ("hf_sichern", (1, 2)),
        ("k_basetool_verbindung", (2, 0)),
        ("s_os_seite", (2, 1)),
        ("s_kw_seite", (2, 0)),
        ("s_dienste", (2, 2)),
    ] {
        assert_eq!(super::tab_of_part(part), Some(at), "{part}");
    }
    let (page, dir) = real_page("spieldaten-reiter", "{}", &[]);
    let mut bench = Bench::new(page);
    bench.height = 3000.0;
    for (old, page, which, tab, shown, hidden) in [
        ("hf_startprogramme", "hf_spieldaten", 1, 1, "s_pg_kopf", "s_takt"),
        ("hf_sichern", "hf_spieldaten", 1, 2, "s_si_sicherung", "s_pg_kopf"),
        ("hf_ordner", "hf_spieldaten", 1, 0, "s_ei_spielordner", "s_pg_kopf"),
        ("hf_tastenkuerzel", "hf_streamdeck", 0, 0, "s_hk_bild", "sd_s_gruppe"),
        ("s_os_seite", "hf_verbindungen", 2, 1, "s_os_neu", "s_uex_token"),
        ("s_kw_seite", "hf_verbindungen", 2, 0, "s_kw_datenschutz", "s_os_neu"),
        ("k_basetool_verbindung", "hf_verbindungen", 2, 0, "k_basetool_verbindung", "s_os_neu"),
        // The old page of the game values: the tab Inhalt with the card of the telemetry displays.
        ("hf_spielwerte", "hf_overlay", 3, 0, "s_ov_zeige_dashboard", "s_ov_bei_bauplan"),
        (super::SHOWING_PART, "hf_overlay", 3, 1, "s_ov_bei_bauplan", "s_ov_zeige_dashboard"),
        (super::INFO_BAR_PART, "hf_overlay", 3, 2, "s_ov_infoleiste_ohne_spiel", "s_ov_ohne_spiel"),
    ] {
        bench.page.tab_of = [9; 4];
        bench.page.go_to(old);
        let texts = bench.settle();
        assert_eq!((bench.page.page_key(), bench.page.tab_of[which]), (page, tab), "{old}");
        assert!(shows(&texts, &t(shown)) && !shows(&texts, &t(hidden)), "{old}: {texts:?}");
        for (_, name, _) in super::TABBED_PAGES[which].2 {
            assert!(shows(&texts, &t(name)), "{old}: the tab {name}");
        }
    }
    // The Stream Deck asks for its page: the tab with its cards opens.
    bench.page.tab_of = [0; 4];
    bench.page.go_to("hf_streamdeck");
    bench.page.open_tab_of(super::STREAMDECK_PART);
    let texts = bench.settle();
    assert!(shows(&texts, &t("sd_s_gruppe")) && !shows(&texts, &t("s_hk_bild")), "{texts:?}");
    // The tab is stored and comes back with the window.
    bench.page.tab_of = [1, 2, 2, 1];
    bench.settle();
    let again =
        super::SamplePage::with_settings(versekit_core::paths::Paths::new(super::real_data::host_in(&dir, &[])));
    assert_eq!(again.tab_of, [1, 2, 2, 1]);
    let _ = std::fs::remove_dir_all(dir);
    // With the module Basetool off its sub-tab is gone; the tab stays with the website.
    let (page, dir) = real_page("verbindungen-ohne-basetool", "{\"modul_basetool\": false}", &[]);
    let mut bench = Bench::new(page);
    bench.page.go_to("hf_verbindungen");
    let texts = bench.settle();
    assert_eq!((bench.page.shown_tabs(2), bench.page.current_tab(2)), (vec![0, 1, 2], 0));
    assert!(!shows(&texts, &t("k_basetool_verbindung")) && shows(&texts, &t("s_kw_seite")), "{texts:?}");
    let _ = std::fs::remove_dir_all(dir);
    // A hit of the menu filter lies in the part that has it.
    let program = super::part_of_hit(
        "startprog",
        "hf_gruppe_einst",
        "hf_spieldaten",
        &format!("{} › {}", t("hf_spieldaten"), t("hf_startprogramme")),
        true,
    );
    assert_eq!(program, Some("hf_startprogramme"));
    let interval = format!("{} › {}", t("hf_spieldaten"), t("s_takt"));
    assert_eq!(
        super::part_of_hit(&t("s_takt"), "hf_gruppe_einst", "hf_spieldaten", &interval, true),
        Some("hf_erkennung")
    );
    // A setting of the overlay found by the filter opens the tab that has it.
    for (row, part) in [
        ("s_ov_infoleiste_ohne_spiel", super::INFO_BAR_PART),
        ("e_deckkraft", super::SHOWING_PART),
        ("s_ov_zeige_kompass", "hf_overlay"),
    ] {
        let hit = format!("{} › {}", t("hf_overlay"), t(row));
        assert_eq!(super::part_of_hit(&t(row), "hf_gruppe_einst", "hf_overlay", &hit, true), Some(part), "{row}");
    }
}

/// The page Overlay has cards with clear names, each setting once: the telemetry displays, and on the page Töne &
/// Warnungen the warnings and the helmet reminder are each a card of their own that holds only its rows.
#[test]
fn the_telemetry_the_warnings_and_the_helmet_have_cards_of_their_own() {
    let card = |table: Groups, title: &str| -> Vec<&str> {
        let rows = table.iter().find(|(name, _)| *name == title).unwrap_or_else(|| panic!("no card {title}")).1;
        rows.iter().map(|(name, ..)| *name).collect()
    };
    let sounds = super::settings_of("hf_toene");
    assert_eq!(
        card(sounds, "s_sw_warnungen"),
        ["s_ov_zeige_hunger_durst", "s_ov_schwelle_hunger_durst", "s_ov_zeige_gesundheit", "s_ov_schwelle_gesundheit"]
    );
    assert_eq!(card(sounds, "s_sw_helm"), ["s_ov_helm", "s_ov_helm_nach"]);
    let overlay = super::settings_of("hf_overlay");
    assert_eq!(
        card(overlay, "s_sw_im_overlay"),
        [
            "s_ov_zeige_dashboard",
            "s_ov_dashboard_namen",
            "s_ov_dashboard_zeilen",
            "s_ov_zeige_kompass",
            "s_ov_zeige_kontostand",
            "s_ov_zeige_heute_verdient"
        ]
    );
    // Every card title stands once on the three tabs of the overlay, and the tabs show every card of the page.
    let titles: Vec<&str> = super::page_parts("hf_overlay")
        .iter()
        .flat_map(|part| super::settings_of(part).iter().map(|(title, _)| *title))
        .collect();
    assert_eq!(
        titles,
        ["s_ov_gruppe_inhalt", "s_sw_im_overlay", "s_ov_gruppe_wann", "s_ov_gruppe_verhalten", "s_ov_infoleiste_titel"]
    );
}

/// Each shortcut stands in one line: its keys at the height of its name, in the usual window.
#[test]
fn each_shortcut_stands_in_one_line_with_its_keys() {
    let _language = crate::language_lock();
    let (page, dir) = real_page("kuerzel-zeile", "{}", &[]);
    let mut bench = Bench::new(page);
    bench.height = 1600.0;
    bench.page.go_to("hf_tastenkuerzel");
    let texts = bench.settle();
    let control = t("s_ei_taste_strg");
    let menu_x =
        texts.iter().find(|(text, _)| *text == t("hf_gruppe_industrie").to_uppercase()).map_or(0.0, |(_, at)| at.x)
            + 100.0;
    // The shortcuts that are on from the factory and can be had on every system show their keys.
    for name in ["s_ei_ov_taste", "s_hk_suche", "s_hk_haupt"] {
        let (_, at) = texts
            .iter()
            .find(|(text, at)| *text == t(name) && at.x > menu_x)
            .unwrap_or_else(|| panic!("{name} is drawn: {texts:?}"));
        let in_line = texts.iter().any(|(text, key)| *text == control && (key.y - at.y).abs() < 8.0 && key.x > at.x);
        assert!(in_line, "{name}: the keys stand beside the name: {texts:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

fn shows(texts: &[(String, Pos2)], text: &str) -> bool {
    texts.iter().any(|(shown, _)| shown == text)
}

/// The new pages draw the rows they list, on real data: the sounds with a button each, the values of the game with
/// the switch of the telemetry, the shortcuts with the seconds of the picture.
#[test]
fn the_new_pages_of_the_settings_draw_their_rows() {
    let _language = crate::language_lock();
    let (page, dir) = real_page("neue-seiten", "{}", &[]);
    let mut bench = Bench::new(page);
    bench.height = 3000.0;
    for (key, rows) in [
        (
            "hf_toene",
            &[
                "s_ei_lautstaerke",
                "s_ei_ton_bp",
                "s_ei_ton_raff",
                "s_ov_ton_gesundheit",
                "s_ov_helm_ton",
                "s_ton_taste",
                "s_sw_warnungen",
                "s_ov_schwelle_gesundheit",
                "s_sw_helm",
                "s_ov_helm_nach",
                "s_systemmeldung",
            ][..],
        ),
        (
            "hf_overlay",
            &[
                "s_ov_gruppe_inhalt",
                "s_ov_auftraege_max",
                "s_sw_im_overlay",
                "s_ov_zeige_dashboard",
                "s_ov_zeige_kontostand",
                "s_reiter_ov_sichtbar",
                "s_reiter_infoleiste",
            ][..],
        ),
        (
            super::SHOWING_PART,
            &["s_ov_gruppe_wann", "s_ov_ereignisse", "s_ov_gruppe_verhalten", "s_ov_ohne_spiel", "e_deckkraft"][..],
        ),
        (super::INFO_BAR_PART, &["s_ov_infoleiste_titel", "s_ov_infoleiste_ohne_spiel", "s_ov_spieler"][..]),
        (
            "hf_allgemein",
            &[
                "s_fg_startseite",
                "s_ei_uhr24",
                "hf_darstellung",
                "s_da_schema",
                "s_ei_gpu",
                "s_zeit",
                "s_ei_aufbau",
                "s_nutzung",
                "s_stern",
            ][..],
        ),
        ("hf_streamdeck", &["s_ov_gruppe_kuerzel", "s_hk_bild", "s_sg_bild_wartezeit", "s_reiter_streamdeck"][..]),
        ("hf_spieldaten", &["tm_titel", "s_sp_telemetrie", "hf_erkennung", "s_takt", "hf_ordner"][..]),
        ("hf_verbindungen", &["k_basetool_verbindung", "s_os_seite", "s_kw_seite", "s_dienste"][..]),
        ("s_dienste", &["s_uex_token", "s_scmdb"][..]),
    ] {
        // The tab Dienste of the page Verbindungen, the tabs of the page Overlay after the first.
        if let Some(page) = super::SamplePage::successor_of(key) {
            bench.page.go_to(page);
            bench.page.open_tab_of(key);
        } else {
            if key == "hf_overlay" {
                bench.page.open_tab_of(key);
            }
            bench.page.go_to(key);
        }
        let texts = bench.settle();
        for row in rows {
            assert!(shows(&texts, &t(row)), "{key}: {row} not drawn: {texts:?}");
        }
    }
    // Each sound with a switch has its button to listen, as the eight sounds of the scans: 4 + 8.
    bench.page.go_to("hf_toene");
    let texts = bench.settle();
    let buttons = texts.iter().filter(|(text, _)| *text == t("s_ton_anhoeren")).count();
    assert_eq!(buttons, 12, "{texts:?}");
    // No tab of the overlay page has the sounds or the warnings any more.
    for part in super::page_parts("hf_overlay") {
        bench.page.go_to("hf_overlay");
        bench.page.open_tab_of(part);
        let texts = bench.settle();
        // (The card of the handle search bears the name of its page in the menu: its first row stands for it.)
        for row in ["s_ton_taste", "s_ov_helm", "s_sw_warnungen", "s_sg_lage", "s_hq_einst_tage"] {
            assert!(!shows(&texts, &t(row)), "{part}: {row} still drawn");
        }
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// The button "Spielwerte & Warnungen" of the page Spiel leads to the card of the warnings, on the page that holds it.
#[test]
fn the_button_of_the_game_values_leads_to_the_card_of_the_warnings() {
    let (page, _, card) = super::game_page_jump(crate::game_texts_page::Jump::GameValues);
    assert_eq!(card, Some("s_sw_warnungen"));
    let groups =
        PAGE_SETTINGS.iter().find(|(key, _)| *key == page).map(|(_, groups)| *groups).expect("a page of settings");
    assert!(groups.iter().any(|(title, _)| Some(*title) == card), "{page} holds the card {card:?}");
    // The warnings are no row of the page Spiel & Daten, where the button used to lead.
    let data = PAGE_SETTINGS.iter().find(|(key, _)| *key == "hf_spieldaten").expect("the page of the game data").1;
    assert!(!data.iter().any(|(title, _)| *title == "s_sw_warnungen"));
}

/// The game picture stands in the main window on the page Bergbau, tab Signatur (the card of the signature window
/// under the scanner): the notes after taking it name that place, in both languages.
#[test]
fn the_notes_of_the_game_picture_name_where_it_stands() {
    use versekit_core::language::{Lang, t_in};
    for lang in [Lang::De, Lang::En] {
        for key in ["s_bild_wo", "ov_hk_bild_ok"] {
            let text = t_in(lang, key);
            let place = format!("{} › {}", t_in(lang, "hf_bergbau"), t_in(lang, "s_bg_reiter_signatur"));
            assert!(text.contains(&place), "{lang:?} {key}: {text}");
            assert!(!text.contains("Overlay"), "{lang:?} {key}: {text}");
        }
    }
}

/// The two switches "auch ohne laufendes Spiel" of the overlay and of the info bar can be told apart by their names.
#[test]
fn the_two_switches_without_the_game_have_names_of_their_own() {
    for lang in [versekit_core::language::Lang::De, versekit_core::language::Lang::En] {
        let overlay = versekit_core::language::t_in(lang, "s_ov_ohne_spiel");
        let bar = versekit_core::language::t_in(lang, "s_ov_infoleiste_ohne_spiel");
        assert_ne!(overlay, bar, "{lang:?}");
    }
}
