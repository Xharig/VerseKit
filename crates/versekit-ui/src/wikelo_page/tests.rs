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

use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use versekit_core::language::{Choice, set_thread_language};
use versekit_core::theme;

use super::*;

fn harness(state: WikeloState, size: egui::Vec2) -> Harness<'static, WikeloState> {
    let mut harness = Harness::builder()
        .with_size(size)
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(|ui, state: &mut WikeloState| drop(show_page(ui, theme::current(), state)), state);
    harness.run_steps(3);
    harness
}

fn keys(state: &WikeloState) -> Vec<String> {
    state.passing().into_iter().map(|at| state.offers[at].key.clone()).collect()
}

/// The text of the game below a line of dashes, and the markup the game puts into it, stay off the page.
#[test]
fn the_description_loses_what_the_game_adds_below_its_text() {
    assert_eq!(clean_description("Bring me things.\n---\nSteps"), "Bring me things.");
    assert_eq!(clean_description("Bring me <EM4>things</EM4>"), "Bring me");
    assert_eq!(clean_description("  plain  "), "plain");
    assert_eq!(clean_description(""), "");
}

/// A blueprint reads by the name of the item it makes; without one, by its record name without the prefix.
#[test]
fn a_blueprint_reads_by_the_item_it_makes() {
    set_thread_language(Choice::En);
    let named = wikelo::Blueprint {
        class: "bp_craft_vgl_flightsuit_01_02_01".into(),
        name: Some(Text { en: "Tailwind Flight Suit Dominion Camo".into(), de: "Tailwind Fluganzug".into() }),
        ..wikelo::Blueprint::default()
    };
    assert_eq!(blueprint_name(&named), "Tailwind Flight Suit Dominion Camo");
    set_thread_language(Choice::De);
    assert_eq!(blueprint_name(&named), "Tailwind Fluganzug");
    let bare = wikelo::Blueprint { class: "BP_CRAFT_klwe_laser_repeater_s3".into(), ..wikelo::Blueprint::default() };
    assert_eq!(blueprint_name(&bare), "klwe laser repeater s3");
    set_thread_language(Choice::Auto);
}

/// The search looks into the title, the rewards and the demands, in both languages, and the filters narrow.
#[test]
fn search_and_filters_narrow_the_list() {
    let mut state = WikeloState::sample();
    assert_eq!(keys(&state), ["sample-ship", "sample-trade"]);
    state.text = "COURIER special".into();
    assert_eq!(keys(&state), ["sample-ship"], "a reward, in any case");
    state.text = "carinite".into();
    assert_eq!(keys(&state), ["sample-trade"], "a demand");
    state.text = "nothing like it".into();
    assert!(keys(&state).is_empty());
    assert!(state.is_narrowed());
    state.reset();
    assert!(!state.is_narrowed());
    state.filters[0] = 1 + KIND_TEXTS.iter().position(|(kind, _)| *kind == "tausch").unwrap();
    assert_eq!(keys(&state), ["sample-trade"], "the kind");
}

/// The kind "blueprint" keeps every offer that gives a blueprint, also one the game sorts under what else it gives.
#[test]
fn the_blueprint_kind_keeps_every_offer_with_a_blueprint() {
    let mut state = WikeloState::sample();
    state.filters[0] = 1 + KIND_TEXTS.iter().position(|(kind, _)| *kind == "bauplan").unwrap();
    assert!(keys(&state).is_empty(), "no offer of the sample gives a blueprint");
    let at = state.offers.iter().position(|offer| offer.key == "sample-trade").unwrap();
    assert_ne!(state.offers[at].kind, "bauplan");
    state.offers[at]
        .blueprints
        .push(wikelo::Blueprint { class: "bp_craft_vgl_flightsuit_01_02_01".into(), ..wikelo::Blueprint::default() });
    assert_eq!(keys(&state), ["sample-trade"]);
}

/// What the stock meets: an offer with every line recorded and only a little short is "almost there"; one with a
/// line the stock does not record is neither doable nor close.
#[test]
fn the_stock_filter_keeps_what_is_doable_or_close() {
    let mut state = WikeloState::sample();
    state.filters[1] = 1;
    assert!(keys(&state).is_empty(), "nothing is met in full");
    state.filters[1] = 2;
    assert_eq!(keys(&state), ["sample-ship"], "three of four boards and enough favors");
}

/// An offer can be put into the need and taken out again; a count never goes below zero or over the most.
#[test]
fn the_need_counts_offers() {
    let mut state = WikeloState::sample();
    assert_eq!(state.need.times("sample-ship"), 1);
    state.need.set("sample-trade", 2);
    assert_eq!(state.need.times("sample-trade"), 2);
    state.need.set("sample-trade", 0);
    assert_eq!(state.need.times("sample-trade"), 0);
    state.need.set("sample-ship", 100_000);
    assert!(state.need.times("sample-ship") <= wikelo_stock::MOST_TIMES);
}

/// Every tab draws in the smallest window and in a large one, in both languages, with the offer open.
#[test]
fn every_tab_draws_in_both_languages_and_sizes() {
    theme::set_thread_current("krt");
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        for size in [vec2(880.0, 700.0), vec2(1500.0, 900.0)] {
            for tab in [Tab::Offers, Tab::News, Tab::Need] {
                let mut state = WikeloState::sample();
                state.tab = tab;
                state.chosen = Some("sample-ship".into());
                let harness = harness(state, size);
                let titles = [t("s_wik_tab_angebote"), t("s_wik_tab_neu"), t("s_wik_tab_bedarf")];
                for title in titles {
                    assert!(
                        harness.query_all_by_label_contains(&title).next().is_some(),
                        "{language:?} {size:?}: {title}"
                    );
                }
            }
        }
    }
    set_thread_language(Choice::Auto);
}

/// The offer shown says, for each line it asks, whether the stock has it, is short, or does not record it.
#[test]
fn each_demand_line_says_what_the_stock_holds() {
    theme::set_thread_current("krt");
    set_thread_language(Choice::De);
    let mut state = WikeloState::sample();
    state.chosen = Some("sample-ship".into());
    let harness = harness(state, vec2(1500.0, 900.0));
    assert!(harness.query_by_label_contains("15× Wikelo Favor").is_some());
    assert!(harness.query_by_label_contains("20 im Lager").is_some(), "the favors are held");
    assert!(harness.query_by_label_contains("fehlt: 1").is_some(), "one board is missing");
    let mut trade = WikeloState::sample();
    trade.chosen = Some("sample-trade".into());
    let harness = self::harness(trade, vec2(1500.0, 900.0));
    assert!(harness.query_by_label_contains("nicht im Lager erfasst").is_some(), "unrecorded is not zero");
    set_thread_language(Choice::Auto);
}

/// Without offers the page says where they come from and shows no tabs.
#[test]
fn without_offers_the_page_says_where_they_come_from() {
    theme::set_thread_current("krt");
    set_thread_language(Choice::De);
    let harness = harness(WikeloState::of(Vec::new(), Stock::default(), Need::default()), vec2(1100.0, 700.0));
    assert!(harness.query_by_label_contains("Noch keine Angebote geladen.").is_some());
    assert!(harness.query_by_label_contains("Mein Bedarf").is_none());
    set_thread_language(Choice::Auto);
}

/// A demand's pin leads to where the thing is found: goods by volume to the mining, the rest to the shops.
#[test]
fn the_pin_of_a_demand_asks_the_window_where_to_find_it() {
    theme::set_thread_current("krt");
    set_thread_language(Choice::En);
    let mut state = WikeloState::sample();
    state.chosen = Some("sample-trade".into());
    let mut harness = Harness::builder()
        .with_size(vec2(1500.0, 900.0))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(
            |ui, (state, asked): &mut (WikeloState, Option<Action>)| {
                if let Some(action) = show_page(ui, theme::current(), state) {
                    *asked = Some(action);
                }
            },
            (state, None),
        );
    harness.run_steps(3);
    harness.get_by_label("Where do I find Carinite?").click();
    harness.run_steps(3);
    let Some(Action::Where { thing, goods }) = harness.state().1.clone() else { panic!("no action") };
    assert_eq!((thing.class.as_str(), goods), ("ore", true), "asked in SCU: goods");
    set_thread_language(Choice::Auto);
}

/// The news of two stands: new, gone and changed offers by the name of the offer.
#[test]
fn the_tab_of_the_news_names_the_new_offers() {
    theme::set_thread_current("krt");
    set_thread_language(Choice::De);
    let mut state = WikeloState::sample();
    state.tab = Tab::News;
    let harness = harness(state, vec2(1100.0, 900.0));
    assert!(harness.query_by_label_contains("Vergleich von 4.10.2 mit 4.10.3").is_some());
    assert!(harness.query_all_by_label_contains("Favor Exchange").next().is_some());
    set_thread_language(Choice::Auto);
}

fn build_nothing(_: &Paths) -> Option<versekit_core::catalog_cache::CatalogCache> {
    None
}

fn build_without_offers(_: &Paths) -> Option<versekit_core::catalog_cache::CatalogCache> {
    Some(Default::default())
}

fn build_with_offers(paths: &Paths) -> Option<versekit_core::catalog_cache::CatalogCache> {
    let read = wikelo::Wikelo {
        build: "4.10.3-live.1".into(),
        offers: vec![Offer { key: "built".into(), ..Offer::default() }],
        ..wikelo::Wikelo::default()
    };
    wikelo::save(paths, &read);
    Some(Default::default())
}

/// The page without offers builds the catalog by its button and says how it went: no catalog, a catalog without offers,
/// and then the offers appear without a restart.
#[test]
fn the_empty_page_builds_the_catalog_by_a_button_and_says_how_it_went() {
    use versekit_core::paths::Host;
    use versekit_core::pypath::Flavor;
    let _language = crate::language_lock();
    theme::set_thread_current("krt");
    for choice in [Choice::De, Choice::En] {
        set_thread_language(choice);
        let home = versekit_core::testdir::fresh("wikelo-katalog").to_string_lossy().into_owned();
        let paths =
            Paths::new(Host::new(Flavor::Posix, &[("VERSEKIT_HOME", home.as_str()), ("HOME", home.as_str())], &home));
        let mut harness = harness(WikeloState::with_files(&paths).with_build(build_nothing), vec2(1100.0, 900.0));
        assert!(harness.query_by_label(&t("s_wik_leer")).is_some(), "no offers yet");
        let word = t("s_wik_leer_knopf");
        for (build, said) in [
            (build_nothing as crate::detection_page::BuildCatalog, "s_wik_leer_weg"),
            (build_without_offers, "s_wik_leer_nichts"),
        ] {
            harness.state_mut().build = build;
            harness.get_by_label(&word).click();
            assert!(
                crate::wait_for(|| {
                    harness.run_steps(2);
                    harness.query_by_label_contains(&t(said)).is_some()
                }),
                "{said} is told"
            );
        }
        harness.state_mut().build = build_with_offers;
        harness.get_by_label(&word).click();
        assert!(
            crate::wait_for(|| {
                harness.run_steps(2);
                !harness.state().offers.is_empty()
            }),
            "the offers appear after the build"
        );
        assert!(harness.query_by_label(&t("s_wik_leer")).is_none(), "the empty page is gone");
        let _ = std::fs::remove_dir_all(home);
    }
    set_thread_language(Choice::Auto);
}
