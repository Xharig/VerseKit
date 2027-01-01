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

//! Every page of the window that says how many blueprints one has says the same number, each drawn or worked out on
//! its own way. The overlay, the crafting page and the Stream Deck are checked in the overlay's crate.

use versekit_core::collection;
use versekit_core::jsonio::Value;
use versekit_core::language::{Arg, Lang, t, tf};
use versekit_core::paths::{Paths, name_key};

use super::SamplePage;

/// The texts of one frame of `page`.
fn shown(ctx: &egui::Context, page: &mut SamplePage) -> Vec<String> {
    fn collect(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
        match shape {
            egui::epaint::Shape::Text(text) => out.push(text.galley.text().to_string()),
            egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, out)),
            _ => {}
        }
    }
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1226.0, 900.0))),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        page.show(ui);
    });
    output.textures_delta.clear();
    let mut texts = Vec::new();
    output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut texts));
    texts
}

/// Five blueprints held: a normal one, one with no known way, one of a name two items bear, one the catalog does
/// not know and one more; the catalog holds one more with no known way that is not held.
#[test]
fn every_page_says_the_same_number_of_blueprints() {
    let _language = crate::language_lock();
    let catalog = r#"{"version": "4.3.1", "bauplaene": {
        "a": {"n": "Arrow", "a": "Rifle"},
        "b": {"n": "Glacier", "a": "Cooler", "ohne_weg": true},
        "c": {"n": "Main Powerplant", "a": "PowerPlant"},
        "d": {"n": "Parallax Energy Assault Rifle", "a": "Rifle"},
        "e": {"n": "Never Held", "a": "Rifle", "ohne_weg": true}}}"#;
    for all in [false, true] {
        let dir = std::env::temp_dir().join(format!("versekit-zahlen-{}-{all}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("folder");
        let paths = Paths::new(super::real_data::host_apart(&dir));
        paths.set_setting("alle_bauplaene", Value::Bool(all));
        std::fs::write(paths.app_file(versekit_core::injection::sources::CATALOG_412), catalog).expect("catalog");
        let entries: Vec<String> =
            ["Arrow", "Glacier", "Main Powerplant", "Mystery Thing", "Parallax Energy Assault Rifle"]
                .iter()
                .map(|name| {
                    let key = name_key(name);
                    format!(r#""{key}": {{"name": "{name}", "quelle": "log", "zeit": "2026-10-22 10:00:00"}}"#)
                })
                .collect();
        let file = format!(r#"{{"version": 4, "bauplaene": {{{}}}}}"#, entries.join(","));
        std::fs::write(paths.app_file(collection::FILE_NAME), file).expect("collection");

        let report = versekit_core::report_facts::collection_line(&paths, Lang::De).expect("line");
        assert!(report.starts_with("5 "), "alle={all}: report {report}");

        let mut page = SamplePage::with_settings(paths);
        let ctx = egui::Context::default();
        crate::install(&ctx);
        // The catalog of the data folder stands at once; a build without any source changes nothing.
        let total = page.blueprints.catalog.blueprints.len();
        assert_eq!(total, if all { 5 } else { 4 }, "alle={all}");

        page.page = "hf_liste".to_string();
        page.list_progress = false;
        // "All" is the catalog's rows and the one without an entry; it parts into "mine" and "missing".
        let of = total + 1;
        let share = (100.0 * 5.0 / of as f64).round_ties_even() as i64;
        let line = tf("von_gesamt", &[("0", Arg::from(5)), ("1", Arg::from(of)), ("2", Arg::from(share))]);
        let texts = shown(&ctx, &mut page);
        for (key, n) in [("filter_alle", of), ("filter_habe", 5), ("filter_fehlt", of - 5)] {
            let chip = format!("{} {n}", t(key));
            assert!(texts.contains(&chip), "alle={all}: chip {chip:?} in {texts:?}");
        }
        assert!(texts.contains(&line), "alle={all}: list {line:?} in {texts:?}");
        assert!(texts.contains(&tf("s_bp_davon_ohne_katalog_1", &[("0", Arg::from(1))])), "alle={all}: {texts:?}");

        // "Mine" lists every one of the number, the one without an entry under a head of its own.
        page.blueprint_view.state = 1;
        let texts = shown(&ctx, &mut page);
        let head = t("s_bp_ohne_katalog_kopf").to_uppercase();
        for wanted in ["Mystery Thing", head.as_str(), "1/1"] {
            assert!(texts.iter().any(|x| x == wanted), "alle={all}: {wanted:?} in {texts:?}");
        }
        let hits = tf("ff_treffer", &[("0", Arg::from(5)), ("1", Arg::from(of))]);
        assert!(texts.contains(&hits), "alle={all}: {hits:?} in {texts:?}");
        page.blueprint_view.state = 2;
        assert!(!shown(&ctx, &mut page).iter().any(|x| x == "Mystery Thing"), "alle={all}: it is not missing");
        page.blueprint_view.state = 0;
        page.blueprint_view.search = "mystery".into();
        assert!(shown(&ctx, &mut page).iter().any(|x| x == "Mystery Thing"), "alle={all}: the search finds it");
        page.blueprint_view.search.clear();

        page.list_progress = true;
        let texts = shown(&ctx, &mut page);
        let areas = format!("{}  1 / 1", t("s_bp_ohne_katalog_kopf"));
        assert!(texts.contains(&areas), "alle={all}: the areas add up to the head: {texts:?}");
        let head = texts
            .iter()
            .position(|x| x.contains(&format!("{of} Blueprints")) || x.contains(&format!("{of} Bauplänen")));
        assert!(head.is_some_and(|at| at > 0 && texts[at - 1] == "5"), "alle={all}: progress {texts:?}");

        page.page = "hf_ueber".to_string();
        let texts = shown(&ctx, &mut page);
        let at = texts.iter().position(|x| *x == t("s_ub_davon"));
        assert!(at.is_some_and(|at| texts.get(at + 1).is_some_and(|x| x == "5")), "alle={all}: update {texts:?}");
        let known = texts.iter().position(|x| *x == t("s_ub_bekannt"));
        let of_text = of.to_string();
        assert!(known.is_some_and(|at| texts.get(at + 1) == Some(&of_text)), "alle={all}: update {texts:?}");

        let store = page.store.as_ref().expect("store");
        let now = 1_800_000_000;
        let tiles = page.tiles_of_4_12(&store.paths, Lang::De, now);
        let tile = &tiles["bauplaene"].line;
        assert!(tile.starts_with("5 "), "alle={all}: tile {tile}");
        let own = super::glance_tiles::own_blueprints(&store.paths);
        let (list, progress) = super::page_glance::blueprint_pages(&page, &own, Lang::De, now).expect("pages");
        assert!(list.line.starts_with("5 ") && progress.line.starts_with("5 "), "alle={all}: {}", list.line);
        // One of the catalog is missing only with the switch, whatever stands outside the catalog.
        let missing =
            versekit_core::language::tf_in(Lang::De, "s_uv_fehlen", &[("count", Arg::from(usize::from(all)))]);
        assert!(list.details.contains(&missing), "alle={all}: {:?}", list.details);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// The blueprint catalogue names the maker the crafting page shows where its own catalog has none.
#[test]
fn the_blueprint_catalogue_gets_the_makers_of_the_crafting_page() {
    let mut page = SamplePage::new();
    let ctx = egui::Context::default();
    crate::install(&ctx);
    page.page = "hf_liste".to_string();
    page.list_progress = false;
    assert!(page.blueprints.makers.is_empty());
    shown(&ctx, &mut page);
    let makers = page.crafting.makers();
    assert_eq!(makers.get(&name_key("Frostline")).map(String::as_str), Some("Aegis Dynamics"));
    assert_eq!(page.blueprints.makers, makers);
}
