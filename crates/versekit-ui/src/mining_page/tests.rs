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

// The tests stand in a block of their own: the check of the fixed texts (tests/standards.rs) reads a file
// up to `mod tests {` and leaves the names and messages of the tests out.
mod tests {
    use super::super::*;
    use egui::{Rect, vec2};
    use versekit_core::language::{Choice, set_thread_language};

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

    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        ctx
    }

    /// One page drawn a few times inside the page frame of the window: the texts and how far it sticks out.
    fn draw(ctx: &egui::Context, width: f32, mut add: impl FnMut(&mut Ui)) -> (Vec<String>, f32) {
        let scheme = versekit_core::theme::current();
        let (mut shown, mut over) = (Vec::new(), 0.0);
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 3000.0))),
                    ..Default::default()
                },
                |ui| {
                    let page = crate::layout::page(ui, scheme, "bergbau-test", |ui| add(ui));
                    over = page.overflow;
                },
            );
            output.textures_delta.clear();
            shown = texts(&output.shapes);
        }
        (shown, over)
    }

    fn mining(ctx: &egui::Context, state: &mut MiningState, width: f32) -> (Vec<String>, f32) {
        let scheme = versekit_core::theme::current();
        draw(ctx, width, |ui| {
            show_page(ui, scheme, state);
        })
    }

    /// The places of the three systems as the game data name them (4.10: the points of a belt, never the belt).
    fn places_of_the_systems() -> MiningData {
        let dir = versekit_core::testdir::Dir::new("bergbau-systeme");
        let place = |system: &str, kind: &str, template: &str, name: &str| {
            format!(
                r#"{{"name": "{name}", "system": "{system}", "vorlage": "{template}", "art": "{kind}", "gruppen": [
                 {{"name": "SpaceShip_Mineables", "wahrscheinlichkeit": 1.0, "lagerstaetten": [{{"mischung": "c1", "anteil": 1.0}}]}}]}}"#
            )
        };
        let places = [
            place("Nyx", "Cluster", "HPP_Nyx_GlaciemRing", "Nyx"),
            place("Nyx", "Cluster", "HPP_Nyx_KeegerBelt", "Nyx · QV Breaker Station"),
            place("Nyx", "Cluster", "HPP_Pyro_DeepSpaceAsteroids", "QV Extraction Station"),
            place("Pyro", "Planet", "HPP_Pyro1", "Pyro I"),
            place("Pyro", "Cluster", "HPP_Pyro_Cool01", "PYR5 L1 · PYR5 L2"),
            place("Stanton", "Moon", "HPP_Stanton2b", "Daymar"),
            place("Stanton", "Cluster", "HPP_AaronHalo", "Mining Base"),
        ]
        .join(",");
        let text = format!(
            r#"{{"format": 1, "orte": [{places}], "mischungen": {{"c1": {{"name": "Rock", "teile": [
             {{"element": "e1", "erz": "Torite (Ore)", "min": 10.0, "max": 20.0, "wahrscheinlichkeit": 1.0}}]}}}}}}"#
        );
        std::fs::write(dir.path().join(mining_data::PLACES_FILE), text).unwrap();
        MiningData::load(&dir.path().join(mining_data::FILE).to_string_lossy())
    }

    #[test]
    fn a_search_for_a_system_lists_all_its_places_and_the_belts_carry_their_names() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let data = places_of_the_systems();
        let cases: [(&str, &[&str]); 5] = [
            ("nyx", &["Glaciem Ring", "Keeger Belt · QV Breaker Station", "QV Extraction Station"]),
            ("pyro", &["Pyro I", "PYR5 L1 · PYR5 L2"]),
            ("stanton", &["Daymar", "Aaron Halo · Mining Base"]),
            ("glaciem", &["Glaciem Ring"]),
            ("keeger", &["Keeger Belt · QV Breaker Station"]),
        ];
        for (search, expected) in cases {
            let mut state = MiningState { mining: data.clone(), search: search.to_string(), ..MiningState::default() };
            let (shown, _) = mining(&context(), &mut state, 1400.0);
            for name in expected {
                assert!(shown.contains(&name.to_string()), "{search}: {name}: {shown:?}");
            }
        }
    }

    /// Two moons share a name with their ring; two places hold both raw materials, others one.
    fn places_for_several() -> MiningData {
        let dir = versekit_core::testdir::Dir::new("bergbau-mehrere");
        let place = |system: &str, kind: &str, template: &str, name: &str, mix: &str| {
            format!(
                r#"{{"name": "{name}", "system": "{system}", "vorlage": "{template}", "art": "{kind}", "gruppen": [
                 {{"name": "SpaceShip_Mineables", "wahrscheinlichkeit": 1.0, "lagerstaetten": [{{"mischung": "{mix}", "anteil": 1.0}}]}}]}}"#
            )
        };
        let places = [
            place("Nyx", "Cluster", "HPP_Nyx_GlaciemRing", "Nyx", "both"),
            place("Nyx", "Cluster", "HPP_X", "Only Lindinium", "l"),
            place("Pyro", "Asteroid_ValidQT", "HPP_Pyro_AkiroCluster", "Akiro Cluster", "both"),
            place("Stanton", "Moon", "HPP_Stanton2c", "Yela", "s"),
            place("Stanton", "Cluster", "HPP_Stanton2c_Belt", "Yela", "s"),
            place("Stanton", "Cluster", "HPP_Lagrange_C", "ARC L1", "s"),
            place("Stanton", "Cluster", "AsteroidCluster_Low_Yield", "ARC L1", "s"),
        ]
        .join(",");
        let part = |ore: &str| format!(r#"{{"element": "{ore}", "erz": "{ore}", "min": 10.0, "max": 20.0}}"#);
        let (l, s) = (part("Lindinium (Ore)"), part("Savrilium (Ore)"));
        let text = format!(
            r#"{{"format": 1, "orte": [{places}], "mischungen": {{"l": {{"teile": [{l}]}}, "s": {{"teile": [{s}]}},
             "both": {{"teile": [{l}, {s}]}}}}}}"#
        );
        std::fs::write(dir.path().join(mining_data::PLACES_FILE), text).unwrap();
        MiningData::load(&dir.path().join(mining_data::FILE).to_string_lossy())
    }

    #[test]
    fn no_two_places_read_alike_and_the_kinds_are_words() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let data = places_for_several();
        let names: std::collections::BTreeSet<&str> = data.places().iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names.len(), data.places().len(), "{names:?}");
        assert!(names.contains("Yela") && names.contains("Yela Belt"), "{names:?}");
        let mut state = MiningState { mining: data, search: "akiro".to_string(), ..MiningState::default() };
        let (shown, _) = mining(&context(), &mut state, 1400.0);
        assert!(shown.contains(&"Pyro · Asteroidenfeld".to_string()), "{shown:?}");
    }

    #[test]
    fn several_words_with_commas_find_the_places_with_all_of_them_first() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let data = places_for_several();
        let search = |words: &str| {
            let mut state = MiningState { mining: data.clone(), search: words.to_string(), ..MiningState::default() };
            mining(&context(), &mut state, 1400.0).0
        };
        let at = |shown: &[String], text: &str| shown.iter().position(|s| s == text);
        let shown = search("Lindinium, Savrilium");
        for ore in ["Lindinium (Ore)", "Savrilium (Ore)"] {
            assert!(at(&shown, ore).is_some(), "{ore}: {shown:?}");
        }
        let full = at(&shown, "Glaciem Ring").expect("both").max(at(&shown, "Akiro Cluster").expect("both"));
        let part = at(&shown, "Only Lindinium").expect("one").min(at(&shown, "Yela").expect("one"));
        assert!(full < part, "{shown:?}");
        assert!(shown.contains(&"Nyx · Cluster · 2 von 2".to_string()), "{shown:?}");
        let shown = search("Nyx, Lindinium, Savrilium");
        assert!(at(&shown, "Glaciem Ring").is_some(), "{shown:?}");
        for name in ["Akiro Cluster", "Only Lindinium", "Yela"] {
            assert!(at(&shown, name).is_none(), "{name}: {shown:?}");
        }
    }

    #[test]
    fn the_sample_shows_the_method_the_ores_and_their_places() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let mut state = MiningState::default();
        let (shown, over) = mining(&context(), &mut state, 900.0);
        assert_eq!(over, 0.0);
        assert!(shown.contains(&t("s_bg_lead")), "{shown:?}");
        assert!(shown.contains(&tf("s_rm_nimm", &[("0", Arg::from("Dinyx Solventation"))])), "{shown:?}");
        assert!(shown.contains(&t("s_rm_zeit_laeuft")), "Dinyx is very slow: {shown:?}");
        // Without a search the raw materials stand there, the places do not.
        for ore in ["Gold (Ore)", "Hadanite", "Quantanium (Raw)", "Titanium (Ore)"] {
            assert!(shown.contains(&ore.to_string()), "{ore}: {shown:?}");
        }
        assert!(!shown.contains(&"Aaron Halo".to_string()), "{shown:?}");
        assert!(shown.contains(&tf("s_bg_orte", &[("0", Arg::from(3)), ("1", Arg::from(4))])), "{shown:?}");
        assert!(shown.contains(&t("s_bg_mehr_info")), "{shown:?}");
    }

    #[test]
    fn a_raw_material_from_another_page_opens_with_its_places_and_refineries() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let mut state = MiningState::default();
        // The recipe says "Quantanium", the mining data "Quantanium (Raw)": the key finds it.
        state.jump_to("Quantanium");
        assert_eq!(state.search, "Quantanium (Raw)");
        let (shown, _) = mining(&context(), &mut state, 900.0);
        assert!(shown.contains(&"Daymar".to_string()) && shown.contains(&"Aaron Halo".to_string()), "{shown:?}");
        // The refinery list is shut at first; its header names the best station and its bonus.
        assert!(shown.contains(&refinery_title()), "{shown:?}");
        assert!(!shown.contains(&t("s_bg_raff_alle")), "{shown:?}");
        let (shown, _) = mining(&context(), &mut state, 900.0);
        assert!(!shown.contains(&tf("s_bg_raff_spanne", &[("0", Arg::from(12))])), "{shown:?}");
        // A place opens its row, as a link on its name asks.
        state.jump_to("Daymar");
        assert_eq!((state.search.as_str(), state.open.as_deref()), ("Daymar", Some("ort:Daymar")));
        // A name without a match stands in the search and opens nothing.
        state.jump_to("Nowhere");
        assert_eq!((state.search.as_str(), state.open.as_deref()), ("Nowhere", None));
    }

    /// The header of the shut refinery list under Quantanium: the best station of the sample data.
    fn refinery_title() -> String {
        tf(
            "s_bg_raff_klappe_beste",
            &[("0", Arg::from(t("s_bg_raff_kopf"))), ("1", Arg::from("ARC-L1")), ("2", Arg::from(9))],
        )
    }

    /// One frame of the page with these events: the texts with their place on the screen.
    fn frame_with(ctx: &egui::Context, state: &mut MiningState, events: Vec<egui::Event>) -> Vec<(String, Rect)> {
        let scheme = versekit_core::theme::current();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, 3000.0))),
                events,
                ..Default::default()
            },
            |ui| {
                crate::layout::page(ui, scheme, "bergbau-test", |ui| {
                    show_page(ui, scheme, state);
                });
            },
        );
        output.textures_delta.clear();
        fn collect(shape: &egui::epaint::Shape, out: &mut Vec<(String, Rect)>) {
            match shape {
                egui::epaint::Shape::Text(text) => {
                    out.push((text.galley.text().to_string(), text.galley.rect.translate(text.pos.to_vec2())))
                }
                egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut out));
        out
    }

    /// Frames without input until the opening or closing animation of the list is over.
    fn settle(ctx: &egui::Context, state: &mut MiningState) -> Vec<(String, Rect)> {
        let mut last = Vec::new();
        for _ in 0..12 {
            last = frame_with(ctx, state, Vec::new());
        }
        last
    }

    fn click_on(ctx: &egui::Context, state: &mut MiningState, at: egui::Pos2) -> Vec<(String, Rect)> {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(ctx, state, vec![egui::Event::PointerMoved(at)]);
        frame_with(ctx, state, vec![button(true)]);
        frame_with(ctx, state, vec![button(false)]);
        settle(ctx, state)
    }

    #[test]
    fn the_refinery_list_is_shut_at_first_and_opens_and_shuts_with_a_click_on_its_header() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = context();
        let mut state = MiningState::default();
        state.jump_to("Quantanium");
        let has = |shown: &[(String, Rect)], text: &str| shown.iter().any(|(t, _)| t == text);
        let list = tf("s_bg_raff_spanne", &[("0", Arg::from(12))]);
        let shown = settle(&ctx, &mut state);
        // Shut: the header names the best station, the list and the button for all refineries stay away.
        let header = refinery_title();
        assert!(has(&shown, &header), "{shown:?}");
        assert!(!has(&shown, &list) && !has(&shown, &t("s_bg_raff_alle")), "{shown:?}");
        let at = shown.iter().find(|(t, _)| *t == header).expect("header").1.center();
        // A click opens it.
        let shown = click_on(&ctx, &mut state, at);
        assert!(has(&shown, &list) && has(&shown, &t("s_bg_raff_alle")), "{shown:?}");
        // A second click shuts it again.
        let shown = click_on(&ctx, &mut state, at);
        assert!(!has(&shown, &list) && !has(&shown, &t("s_bg_raff_alle")), "{shown:?}");
        assert!(has(&shown, &header), "{shown:?}");
    }

    #[test]
    fn showing_an_ore_or_a_place_sets_the_search_the_open_row_and_the_menu_like_the_menus_do() {
        let mut state = MiningState { tool: 1, ..MiningState::default() };
        state.show_place("Daymar");
        assert_eq!(state.search, "Daymar");
        assert_eq!(state.open.as_deref(), Some("ort:Daymar"));
        assert!(state.picked_place > 0 && state.picked_ore == 0);
        state.show_ore("Quantanium (Raw)");
        assert_eq!(state.search, "Quantanium (Raw)");
        assert_eq!(state.open.as_deref(), Some("erz:Quantanium (Raw)"));
        assert!(state.picked_ore > 0 && state.picked_place == 0);
        // The tool filter stays, an unknown name changes nothing.
        assert_eq!(state.tool, 1);
        state.show_ore("Nichts");
        state.show_place("Nirgends");
        assert_eq!(state.open.as_deref(), Some("erz:Quantanium (Raw)"));
    }

    #[test]
    fn a_click_on_a_place_under_an_ore_shows_the_place_and_one_on_an_ore_under_a_place_shows_the_ore() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = context();
        let mut state = MiningState::default();
        state.jump_to("Quantanium");
        let shown = settle(&ctx, &mut state);
        let at = shown.iter().find(|(t, _)| t == "Daymar").expect("place link").1.center();
        click_on(&ctx, &mut state, at);
        assert_eq!((state.search.as_str(), state.open.as_deref()), ("Daymar", Some("ort:Daymar")));
        let shown = settle(&ctx, &mut state);
        let found = shown.iter().find(|(t, _)| t.starts_with("Hadanite"));
        let at = found.unwrap_or_else(|| panic!("ore link {shown:?}")).1.center();
        click_on(&ctx, &mut state, at);
        assert!(state.search.starts_with("Hadanite"), "{}", state.search);
        assert_eq!(state.open, Some(format!("erz:{}", state.search)));
    }

    #[test]
    fn a_place_lists_its_ores_per_tool_and_the_only_one_says_so() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let mut state = MiningState {
            search: "daymar".to_string(),
            open: Some("ort:Daymar".to_string()),
            ..MiningState::default()
        };
        let (shown, _) = mining(&context(), &mut state, 900.0);
        assert!(shown.contains(&"Stanton · Mond".to_string()), "{shown:?}");
        // Two tools: each with its heading; by hand Hadanite is the only ore there.
        assert!(shown.contains(&t("s_bg_art_schiff")) && shown.contains(&t("s_bg_art_fps")), "{shown:?}");
        assert!(shown.contains(&t("s_bg_einziges")), "{shown:?}");
        // Only the vehicle: the ores of the ship stay away and so does Daymar.
        state.tool = 2;
        state.search.clear();
        let (shown, _) = mining(&context(), &mut state, 900.0);
        assert!(shown.contains(&"Gold (Ore)".to_string()), "{shown:?}");
        assert!(!shown.contains(&"Titanium (Ore)".to_string()), "{shown:?}");
        assert!(state.is_narrowed());
        state.reset();
        assert!(!state.is_narrowed() && state.open.is_none());
    }

    #[test]
    fn the_signature_names_the_ore_both_ways() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let mut state = MiningState { signature: "6.340".to_string(), ..MiningState::default() };
        let (shown, _) = mining(&context(), &mut state, 900.0);
        assert!(
            shown.contains(&tf("s_bg_sig_treffer", &[("0", Arg::from(2)), ("1", Arg::from("Quantanium (Raw)"))])),
            "{shown:?}"
        );
        assert!(shown.contains(&t("s_bg_sig_genau")), "{shown:?}");
        assert!(shown.contains(&t("s_bg_sig_anzahl_1")), "one match, in the singular: {shown:?}");
        state.signature = "8600".to_string();
        let (shown, _) = mining(&context(), &mut state, 900.0);
        assert!(shown.contains(&t("s_bg_sig_nichts")), "{shown:?}");
        // With a letter it is a name: its signatures per count of chunks.
        state.signature = "quant".to_string();
        let (shown, _) = mining(&context(), &mut state, 900.0);
        let series = format!(
            "{}   {}",
            tf("s_bg_sig_vielfach", &[("0", Arg::from(1)), ("1", Arg::from("3.170"))]),
            tf("s_bg_sig_vielfach", &[("0", Arg::from(2)), ("1", Arg::from("6.340"))])
        );
        assert!(shown.contains(&series), "{shown:?}");
    }

    #[test]
    fn the_axes_chosen_lead_to_their_method() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        // Speed first, then costs.
        let mut state = MiningState { first: 3, second: 2, ..MiningState::default() };
        let (shown, _) = mining(&context(), &mut state, 900.0);
        assert!(shown.contains(&tf("s_rm_nimm", &[("0", Arg::from("XCR Reaction"))])), "{shown:?}");
        assert!(!shown.contains(&t("s_rm_zeit_laeuft")), "a fast method: {shown:?}");
    }

    /// Each of the nine speed levels has its own word in both languages, and the line of a method says the word of
    /// its level.
    #[test]
    fn every_speed_level_has_its_own_word() {
        let _language = crate::language_lock();
        for choice in [Choice::De, Choice::En] {
            set_thread_language(choice);
            let words: std::collections::BTreeSet<String> = SPEED_WORDS.iter().map(|key| t(key)).collect();
            assert_eq!(words.len(), SPEED_WORDS.len(), "{words:?}");
            assert!(SPEED_WORDS.iter().all(|key| t(key) != *key), "a key without a text: {words:?}");
            let methods = refining::Methods::table();
            for (key, _, levels) in refining::METHODS {
                let said = t(SPEED_WORDS[usize::from(levels[1])]);
                assert!(method_line(&methods, key).contains(&format!("· {said} ·")), "{key}: {said}");
            }
        }
        set_thread_language(Choice::De);
    }

    /// The levels the reading of the game data keeps: those of 4.10.2 (the same as the table holds) with one made-up
    /// change, so that the page shows the file leads: Electrostarolysis is fast and cheap.
    const GAME_4_10_2: &str = r#"{"format": 2, "build": "4.10.2-LIVE.12913470", "kanal": "KANAL", "verfahren": [
        {"name": "Pyrometric Chromalysis", "ertrag": 3, "tempo": 5, "kosten": 1},
        {"name": "Gaskin Process", "ertrag": 2, "tempo": 6, "kosten": 1},
        {"name": "Dinyx Solventation", "ertrag": 3, "tempo": 0, "kosten": 3},
        {"name": "Ferron Exchange", "ertrag": 3, "tempo": 1, "kosten": 2},
        {"name": "Kazen Winnowing", "ertrag": 1, "tempo": 3, "kosten": 3},
        {"name": "Thermonatic Deposition", "ertrag": 2, "tempo": 2, "kosten": 3},
        {"name": "Electrostarolysis", "ertrag": 2, "tempo": 7, "kosten": 3},
        {"name": "Cormack Method", "ertrag": 1, "tempo": 7, "kosten": 2},
        {"name": "XCR Reaction", "ertrag": 1, "tempo": 8, "kosten": 1}]}"#;

    #[test]
    fn the_levels_kept_from_the_game_data_lead_the_advice_and_say_where_they_come_from() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;
        let dir = versekit_core::testdir::Dir::new("bergbau-spieldaten");
        let text = dir.path().to_string_lossy().into_owned();
        let paths = Paths::new(Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, &text)], &text));
        // Costs first, then speed: the table names Kazen Winnowing.
        let mut state = MiningState { first: 2, second: 3, ..MiningState::with_files(&paths) };
        assert_eq!(state.methods.origin, refining::Origin::Table, "no file: the table");
        let (shown, _) = mining(&context(), &mut state, 900.0);
        assert!(shown.contains(&tf("s_rm_nimm", &[("0", Arg::from("Kazen Winnowing"))])), "{shown:?}");
        // The file of the game data leads where it differs from the table: Electrostarolysis has the low costs and
        // the speed now. The page finds the new file by its time when it looks again.
        std::fs::write(paths.app_file(refining::GAME_FILE), GAME_4_10_2.replace("KANAL", "LIVE")).unwrap();
        state.looked_at = f64::NEG_INFINITY;
        let (shown, _) = mining(&context(), &mut state, 900.0);
        assert!(shown.contains(&tf("s_rm_nimm", &[("0", Arg::from("Electrostarolysis"))])), "{shown:?}");
        let build = Arg::from("4.10.2-LIVE.12913470");
        let live = [tf("s_rm_stand_spiel", &[("0", build.clone())])];
        assert_eq!(methods_origin(&state.methods), live, "LIVE says nothing more");
        // From a channel of test builds the page says what the pages that read the archive say of it.
        std::fs::write(paths.app_file(refining::GAME_FILE), GAME_4_10_2.replace("KANAL", "PTU")).unwrap();
        state.reload_methods();
        let said = methods_origin(&state.methods);
        assert_eq!(said, [tf("s_rm_stand_spiel", &[("0", build)]), tf("s_ak_testkanal", &[("0", Arg::from("PTU"))])]);
        // HOTFIX is a build of LIVE: it says nothing more either.
        std::fs::write(paths.app_file(refining::GAME_FILE), GAME_4_10_2.replace("KANAL", "HOTFIX")).unwrap();
        state.reload_methods();
        assert_eq!(
            methods_origin(&state.methods),
            [tf("s_rm_stand_spiel", &[("0", Arg::from("4.10.2-LIVE.12913470"))])]
        );
        // A file without a build says only where the levels come from.
        let without = GAME_4_10_2.replace("KANAL", "LIVE").replace("4.10.2-LIVE.12913470", "");
        std::fs::write(paths.app_file(refining::GAME_FILE), without).unwrap();
        state.reload_methods();
        assert_eq!(methods_origin(&state.methods), [t("s_rm_stand_spiel_ohne")]);
        // A file that does not fit leaves the table.
        std::fs::write(paths.app_file(refining::GAME_FILE), "{kaputt").unwrap();
        state.reload_methods();
        assert_eq!(state.methods, refining::Methods::table());
        let table = tf("s_rm_stand", &[("0", Arg::from(refining::PATCH)), ("1", Arg::from(refining::READ_ON))]);
        assert_eq!(methods_origin(&state.methods), [table]);
    }

    /// A supply that counts the readings it is asked for (`current_build` is asked once by each reading that finds
    /// no game folder) and can hold them back.
    #[derive(Default)]
    struct Counting {
        asked: std::sync::atomic::AtomicUsize,
        hold: std::sync::atomic::AtomicBool,
    }

    impl Counting {
        fn asked(&self) -> usize {
            self.asked.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    impl values_store::Supply for Counting {
        fn scmdb_values(&self, _build: &str) -> Result<versekit_gamedata::values::GameValues, String> {
            Err("test".into())
        }

        fn current_build(&self) -> Result<String, String> {
            self.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            while self.hold.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Err("test".into())
        }

        fn corrections(
            &self,
            _build: Option<&str>,
        ) -> (Vec<versekit_gamedata::corrections::Correction>, Option<String>) {
            (Vec::new(), None)
        }
    }

    /// A page on a throwaway data folder; `closed` makes the machine one where the archive may be read, else nobody
    /// can say whether the game runs.
    fn page_on_machine(name: &str, closed: bool) -> (MiningState, Paths, std::path::PathBuf) {
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;
        let dir = std::env::temp_dir().join(format!("versekit-bergbau-{}-{name}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("folder");
        let text = dir.to_string_lossy().into_owned();
        // ⚠ A game folder is given that does not exist: else the made-up Windows machine looks at the drives of
        // this computer and finds the real installation, and the reading would open its archive.
        let no_game = format!("{text}/kein-spiel");
        let mut vars = vec![
            (versekit_core::envvars::ENV_HOME, text.as_str()),
            (versekit_core::game_start::ENV_NO_PROCESS, "1"),
            (versekit_core::paths::ENV_INSTALL_DIR, no_game.as_str()),
        ];
        if closed {
            vars.push((versekit_core::paths::ENV_TEST_MACHINE, "x"));
        }
        let paths = Paths::new(Host::new(Flavor::native(), &vars, &text));
        (MiningState::with_files(&paths), paths, dir)
    }

    /// The tests about readings of the values run one after the other: `values_store::reading` counts the whole
    /// process, and a reading held back by one test would hide the wish of the other.
    static READINGS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Draws the page again and again until `done` holds or ten seconds are over (then `false`).
    fn draw_until(state: &mut MiningState, done: impl Fn() -> bool) -> bool {
        draw_for(state, 10.0, done)
    }

    /// Draws the page again and again until `done` holds or `seconds` are over (then `false`).
    fn draw_for(state: &mut MiningState, seconds: f64, done: impl Fn() -> bool) -> bool {
        let ctx = context();
        let end = std::time::Instant::now() + std::time::Duration::from_secs_f64(seconds);
        while std::time::Instant::now() < end {
            state.looked_at = f64::NEG_INFINITY;
            state.methods_checked = f64::NEG_INFINITY;
            mining(&ctx, state, 900.0);
            if done() {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        false
    }

    /// The page asks for the reading of the game data by itself when the file of the processing methods is missing:
    /// once, and not at all while the game may run, while a reading of the values runs, or when the file is there.
    #[test]
    fn the_page_starts_the_reading_of_the_methods_itself_once_when_their_file_is_missing() {
        let _language = crate::language_lock();
        let _readings = READINGS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        set_thread_language(Choice::De);
        // The file is missing and the game is closed: one reading, and no second one however often the page looks.
        let supply = std::sync::Arc::new(Counting::default());
        let (state, _paths, dir) = page_on_machine("verfahren-fehlt", true);
        let mut state = state.with_supply(supply.clone());
        assert!(draw_until(&mut state, || supply.asked() == 1), "no reading started");
        assert!(!draw_for(&mut state, 1.5, || supply.asked() > 1), "a second reading was started");
        let _ = std::fs::remove_dir_all(dir);

        // Nobody can say whether the game runs: nothing is read.
        let supply = std::sync::Arc::new(Counting::default());
        let (state, _paths, dir) = page_on_machine("verfahren-spiel", false);
        let mut state = state.with_supply(supply.clone());
        assert!(!draw_for(&mut state, 1.5, || supply.asked() > 0), "read while the game may run");
        let _ = std::fs::remove_dir_all(dir);

        // The file is there: nothing is read.
        let supply = std::sync::Arc::new(Counting::default());
        let (_, paths, dir) = page_on_machine("verfahren-da", true);
        std::fs::write(paths.app_file(refining::GAME_FILE), "{}").unwrap();
        let mut state = MiningState::with_files(&paths).with_supply(supply.clone());
        assert!(!draw_for(&mut state, 1.5, || supply.asked() > 0), "read although the file is there");
        let _ = std::fs::remove_dir_all(dir);

        // A file of an earlier format counts like a missing one: the table is shown and one reading starts.
        let supply = std::sync::Arc::new(Counting::default());
        let (_, paths, dir) = page_on_machine("verfahren-alt", true);
        std::fs::write(paths.app_file(refining::GAME_FILE), r#"{"format": 1, "verfahren": []}"#).unwrap();
        let mut state = MiningState::with_files(&paths).with_supply(supply.clone());
        assert_eq!(state.methods, refining::Methods::table());
        assert!(draw_until(&mut state, || supply.asked() == 1), "no reading for the old file");
        assert!(!draw_for(&mut state, 1.5, || supply.asked() > 1), "a second reading was started");
        let _ = std::fs::remove_dir_all(dir);

        // Without a supply the page never reads.
        let (mut state, _paths, dir) = page_on_machine("verfahren-ohne", true);
        assert!(!draw_for(&mut state, 1.5, || false) && !state.methods_asked, "read without a supply");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A reading of the values that runs already (the page Herstellung starts one at the start) is not doubled: the
    /// page waits, and asks for its own only after that one is over without the file.
    #[test]
    fn the_page_does_not_read_twice_while_the_values_are_being_read() {
        let _language = crate::language_lock();
        let _readings = READINGS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        set_thread_language(Choice::De);
        let supply = std::sync::Arc::new(Counting::default());
        supply.hold.store(true, std::sync::atomic::Ordering::SeqCst);
        let (state, paths, dir) = page_on_machine("verfahren-laeuft", true);
        let mut state = state.with_supply(supply.clone());
        // The reading of the other page, held back in its first question.
        let cache = paths.app_file(values_store::CACHE_FILE);
        let other = values_store::start(None, &cache, supply.clone()).rebuild.expect("due").spawn().expect("thread");
        let end = std::time::Instant::now() + crate::wait_limit();
        while supply.asked() < 1 && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(supply.asked(), 1, "the other reading runs");
        assert!(!draw_for(&mut state, 1.5, || supply.asked() > 1), "a second reading started beside the first");
        assert!(!state.methods_asked, "the page did not count its wish as met");
        // The other one is over and left no file: the page asks once for its own.
        supply.hold.store(false, std::sync::atomic::Ordering::SeqCst);
        let end = std::time::Instant::now() + crate::wait_limit();
        while !matches!(other.poll(), values_store::Progress::Done(_)) && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(draw_until(&mut state, || supply.asked() == 2), "the page did not ask after the other one");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn without_mining_data_the_page_offers_to_fetch_them() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        // Other tests switch the scheme of the whole run; a scheme with filled buttons writes them in capitals.
        versekit_core::theme::set_thread_current("original");
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;
        let dir = std::env::temp_dir().join(format!("versekit-bergbau-{}-leer", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("folder");
        let text = dir.to_string_lossy().into_owned();
        let paths = Paths::new(Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, &text)], &text));
        let mut state = MiningState::with_files(&paths);
        let ctx = context();
        let (shown, _) = mining(&ctx, &mut state, 900.0);
        assert!(shown.contains(&t("s_bg_keine_daten")) && shown.contains(&t("s_bg_jetzt_holen")), "{shown:?}");
        // The methods need no data and stand there anyway.
        assert!(shown.contains(&t("s_rm_kopf")), "{shown:?}");
        // The tests never ask the net: the fetch ends at once and says so.
        state.start_fetch(&ctx);
        let end = std::time::Instant::now() + crate::wait_limit();
        while state.fetching() && std::time::Instant::now() < end {
            state.poll_fetch();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(state.said(), Some((t("m_h_kein_netz").as_str(), true)));
        // A failure says how to try again.
        let (shown, _) = mining(&ctx, &mut state, 900.0);
        assert!(shown.contains(&t("s_bg_nochmal")), "{shown:?}");
        let (shown, _) = mining(&ctx, &mut state, 900.0);
        assert!(shown.contains(&t("m_h_kein_netz")), "{shown:?}");
        // The page of the refineries says the same without data.
        let scheme = versekit_core::theme::current();
        let (shown, _) = draw(&ctx, 900.0, |ui| crate::refineries_page::show_page(ui, scheme, &mut state));
        assert!(shown.contains(&t("s_rf_keine")), "{shown:?}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_refinery_table_bundles_per_system_and_names_every_station() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let mut state = MiningState::default();
        let scheme = versekit_core::theme::current();
        let (shown, over) = draw(&context(), 380.0, |ui| crate::refineries_page::show_page(ui, scheme, &mut state));
        assert_eq!(over, 0.0, "the table scrolls in its own area: {shown:?}");
        for word in ["Pyro", "Stanton", "Check\nmate", "ARC-L1", "CRU-L1", "+9", "·", "-4"] {
            assert!(shown.iter().any(|s| s == word), "{word:?}: {shown:?}");
        }
        assert!(shown.contains(&t("s_rf_quelle")), "{shown:?}");
        // No legend below the table: the stations of a column stand in nothing until its head is hovered.
        let station = "ARC-L1 Wide Forest Station\nPyro Gateway (Stanton)".to_string();
        assert!(!shown.iter().any(|s| s.starts_with("Welche Station")), "{shown:?}");
        assert!(!shown.contains(&station), "{shown:?}");
    }

    /// The page drawn on a wide screen for a few seconds with the pointer resting at `at` (or nowhere): the
    /// shapes of the last frame, tooltips included.
    fn rest_pointer(state: &mut MiningState, at: Option<egui::Pos2>) -> Vec<egui::epaint::ClippedShape> {
        let ctx = context();
        let scheme = versekit_core::theme::current();
        let mut shapes = Vec::new();
        for frame in 0..5 {
            let events = match at {
                Some(at) if frame == 0 => vec![egui::Event::PointerMoved(at)],
                _ => Vec::new(),
            };
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1400.0, 3000.0))),
                    time: Some(f64::from(frame)),
                    events,
                    ..Default::default()
                },
                |ui| {
                    crate::layout::page(ui, scheme, "raffinerie-test", |ui| {
                        crate::refineries_page::show_page(ui, scheme, state)
                    });
                },
            );
            output.textures_delta.clear();
            shapes = output.shapes;
        }
        shapes
    }

    /// Resting the pointer on the head of a column lists every station of that column; the head of a single
    /// station names that one, and the pointer elsewhere shows nothing.
    #[test]
    fn the_head_of_a_refinery_column_lists_all_its_stations_on_hover() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let mut state = MiningState::default();
        let scheme = versekit_core::theme::current();
        let plain = rest_pointer(&mut state, None);
        let (_, placed) = stripes_and_texts(&plain, color(scheme.bar));
        let head_at = |name: &str| placed.iter().find(|(text, _)| text == name).expect("head").1.center();
        let bundle = "ARC-L1 Wide Forest Station\nPyro Gateway (Stanton)".to_string();
        assert!(!texts(&plain).contains(&bundle));
        let hovered = texts(&rest_pointer(&mut state, Some(head_at("ARC-L1"))));
        assert!(hovered.contains(&bundle), "{hovered:?}");
        let hovered = texts(&rest_pointer(&mut state, Some(head_at("Check\nmate"))));
        let alone = hovered.iter().filter(|s| *s == "Checkmate").count();
        assert!(alone == 1 && !hovered.contains(&bundle), "{hovered:?}");
    }

    /// The stripes of a frame filled with `fill`, and every text with where it stands.
    fn stripes_and_texts(
        shapes: &[egui::epaint::ClippedShape],
        fill: egui::Color32,
    ) -> (Vec<Rect>, Vec<(String, Rect)>) {
        fn collect(
            shape: &egui::epaint::Shape,
            fill: egui::Color32,
            stripes: &mut Vec<Rect>,
            texts: &mut Vec<(String, Rect)>,
        ) {
            match shape {
                egui::epaint::Shape::Rect(rect) if rect.fill == fill => stripes.push(rect.rect),
                egui::epaint::Shape::Text(text) => {
                    texts.push((text.galley.text().to_string(), text.galley.rect.translate(text.pos.to_vec2())))
                }
                egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, fill, stripes, texts)),
                _ => {}
            }
        }
        let (mut stripes, mut texts) = (Vec::new(), Vec::new());
        shapes.iter().for_each(|clipped| collect(&clipped.shape, fill, &mut stripes, &mut texts));
        (stripes, texts)
    }

    /// The materials stand still beside the values that scroll: each stripe on the left lies on the same height
    /// as its stripe on the right, down to the last row, and each system stands centred over its columns.
    #[test]
    fn the_refinery_rows_stay_level_and_the_systems_stand_over_their_columns() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = context();
        let scheme = versekit_core::theme::current();
        let mut state = MiningState::default();
        let fill = color(scheme.bar);
        let mut shapes = Vec::new();
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1400.0, 3000.0))),
                    ..Default::default()
                },
                |ui| {
                    crate::layout::page(ui, scheme, "raffinerie-test", |ui| {
                        crate::refineries_page::show_page(ui, scheme, &mut state)
                    });
                },
            );
            output.textures_delta.clear();
            shapes = output.shapes;
        }
        let (stripes, texts) = stripes_and_texts(&shapes, fill);
        let (columns, rows) = refining::matrix(state.data());
        let table = rows.len() / 2;
        let material = |name: &str| texts.iter().find(|(text, _)| text == name).expect("material").1;
        let (first, last) = (material(&rows[0].material), material(&rows[rows.len() - 1].material));
        // The stripes of the table only; the left ones begin where the materials begin.
        let (mut left, mut right): (Vec<Rect>, Vec<Rect>) = stripes
            .into_iter()
            .filter(|r| r.min.y > first.min.y - 30.0 && r.max.y < last.max.y + 30.0)
            .partition(|r| r.min.x <= first.min.x + 1.0);
        left.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
        right.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
        left.truncate(table);
        right.truncate(table);
        assert_eq!((left.len(), right.len()), (table, table), "a stripe on each side: {left:?} {right:?}");
        for (k, (l, r)) in left.iter().zip(&right).enumerate() {
            assert!(
                (l.min.y - r.min.y).abs() < 0.5 && (l.max.y - r.max.y).abs() < 0.5,
                "stripe {k}: materials {:.1}..{:.1}, values {:.1}..{:.1}",
                l.min.y,
                l.max.y,
                r.min.y,
                r.max.y
            );
        }
        // The heads stand at the right of their columns: the right edges give the columns.
        let heads: Vec<Rect> = columns
            .iter()
            .map(|c| {
                let head = refining::head(&crate::refineries_page::short_name(c));
                texts.iter().find(|(text, _)| *text == head).map(|(_, rect)| *rect).expect("head")
            })
            .collect();
        let width = heads[1].max.x - heads[0].max.x;
        let mut start = 0;
        for (system, count) in refining::groups(&columns) {
            let name = texts.iter().find(|(text, _)| *text == system).map(|(_, rect)| *rect).expect("system");
            let span = (heads[start].max.x - width, heads[start + count - 1].max.x);
            let middle = (span.0 + span.1) / 2.0;
            assert!((name.center().x - middle).abs() < 1.0, "{system}: at {:.1}, columns {span:?}", name.center().x);
            start += count;
        }
    }

    /// The table of the refineries in a window of this size: the stripes of its rows and every text.
    fn refinery_table_in(width: f32, height: f32) -> (Vec<Rect>, Vec<(String, Rect)>) {
        let ctx = context();
        let scheme = versekit_core::theme::current();
        let mut state = MiningState::default();
        let mut shapes = Vec::new();
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, height))),
                    ..Default::default()
                },
                |ui| {
                    crate::layout::page(ui, scheme, "raffinerie-test", |ui| {
                        crate::refineries_page::show_page(ui, scheme, &mut state)
                    });
                },
            );
            output.textures_delta.clear();
            shapes = output.shapes;
        }
        stripes_and_texts(&shapes, color(scheme.bar))
    }

    /// The table grows with the window: its columns share the width, its rows the height down to the bottom.
    #[test]
    fn the_refinery_table_grows_with_the_window() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let (columns, _) = refining::matrix(MiningState::default().data());
        let last = refining::head(&crate::refineries_page::short_name(&columns[columns.len() - 1]));
        let right_edge = |texts: &[(String, Rect)]| texts.iter().find(|(t, _)| *t == last).expect("head").1.max.x;
        let stripe = |stripes: &[Rect]| stripes.iter().map(Rect::height).fold(0.0, f32::max);
        // The sample has three materials: a window this low leaves them one line each, a tall one the most.
        let (small_stripes, small) = refinery_table_in(1000.0, 160.0);
        let (big_stripes, big) = refinery_table_in(1800.0, 1400.0);
        assert!(right_edge(&big) > 1800.0 - 120.0, "the columns reach the right side: {}", right_edge(&big));
        assert!(right_edge(&big) > right_edge(&small) + 400.0, "{} {}", right_edge(&big), right_edge(&small));
        assert!(
            stripe(&big_stripes) > stripe(&small_stripes) + 4.0,
            "{} {}",
            stripe(&big_stripes),
            stripe(&small_stripes)
        );
    }

    #[test]
    fn an_ore_that_is_the_only_one_of_its_tool_at_a_place_says_so() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        // Hadanite is the only ore for the hand at Daymar: no "100 %", "the only one here".
        let mut state = MiningState::default();
        state.jump_to("Hadanite");
        let (shown, _) = mining(&context(), &mut state, 900.0);
        assert!(shown.contains(&t("s_bg_einziges")), "{shown:?}");
        assert!(!shown.iter().any(|s| s.contains("100 %")), "{shown:?}");
        assert!(shown.contains(&t("s_bg_nur_orte_1")), "one place, in the singular: {shown:?}");
    }

    /// The texts of a frame that were cut with "…" because they did not fit.
    fn cut_texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        fn collect(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
            match shape {
                egui::epaint::Shape::Text(text) if text.galley.elided => out.push(text.galley.text().to_string()),
                egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut out));
        out
    }

    /// One of the four pages, filled as far as it goes: an ore open with its refineries and a signature; the
    /// table; a wreck with its parts; a part taken apart.
    fn filled_page(which: usize) -> Box<dyn FnMut(&mut Ui)> {
        let scheme = versekit_core::theme::current();
        match which {
            0 => {
                let mut state = MiningState { signature: "~6400".to_string(), ..MiningState::default() };
                state.jump_to("Quantanium");
                Box::new(move |ui| {
                    show_page(ui, scheme, &mut state);
                })
            }
            1 => {
                let mut state = MiningState::default();
                Box::new(move |ui| crate::refineries_page::show_page(ui, scheme, &mut state))
            }
            2 => {
                let mut state = crate::salvage_page::SalvageState::default();
                let mut crafting = crate::crafting_page::CraftingState::default();
                state.typed = "Cutlass Black".into();
                state.look_up(&egui::Context::default());
                Box::new(move |ui| crate::salvage_page::show_page(ui, scheme, &mut state, &mut crafting))
            }
            5 => {
                // A place open, its ores clickable.
                let mut state = MiningState { signature: "~6400".to_string(), ..MiningState::default() };
                state.show_place("Daymar");
                Box::new(move |ui| {
                    show_page(ui, scheme, &mut state);
                })
            }
            4 => {
                // The tab Signatur with the scanner on, pictures taught (some of one number) and a suspect pattern.
                use versekit_core::paths::Host;
                use versekit_core::pypath::Flavor;
                use versekit_core::signature_scan::{self as scan, Gray, Variant};
                let dir = versekit_core::testdir::Dir::new("bergbau-groesse-signatur");
                let text = dir.path().to_string_lossy().into_owned();
                let paths =
                    Paths::new(Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, &text)], &text));
                let files = scan::OwnFiles::in_folder(|name| paths.app_file(name));
                let parent = std::path::Path::new(&files.shared).parent().map(|p| p.to_string_lossy().into_owned());
                let folder = format!("{}/{}", parent.unwrap_or_default(), scan::SAMPLE_FOLDER);
                for number in ["15600", "15600", "6740", "17080", "3170", "20975"] {
                    std::thread::sleep(std::time::Duration::from_millis(15));
                    let gray = Gray::new(90, 26, (0..90 * 26).map(|at| (at * 7 % 200) as u8).collect());
                    assert!(scan::save_sample_as(&folder, &gray, &scan::sample_name(number)));
                }
                let mut file = scan::own::OwnFile::open(files.of(Variant::Green)).unwrap();
                let mut block = [0u8; scan::NORM_W * scan::NORM_H];
                block[4 * scan::NORM_W..16 * scan::NORM_W].fill(1);
                file.add(scan::own::Kind::Taught, '4', &block, None, 24);
                file.save(files.of(Variant::Green)).unwrap();
                let mut state = MiningState::with_files(&paths);
                state.scanner.on = true;
                state.tab = 1;
                Box::new(move |ui| {
                    let _keep = &dir;
                    show_page(ui, scheme, &mut state);
                })
            }
            _ => {
                let mut crafting = crate::crafting_page::CraftingState::default();
                let name = crafting.parts().map(|(_, book, _)| book.items[0].basis.clone()).unwrap_or_default();
                let mut state = crate::salvage_page::SalvageState::default();
                state.open_part(&name);
                Box::new(move |ui| crate::salvage_page::show_page(ui, scheme, &mut state, &mut crafting))
            }
        }
    }

    /// A page on a made-up data folder, so that the scanner and the tabs are there.
    fn page_with_files(tag: &str) -> (versekit_core::testdir::Dir, MiningState) {
        use versekit_core::paths::Host;
        use versekit_core::pypath::Flavor;
        let dir = versekit_core::testdir::Dir::new(tag);
        let text = dir.path().to_string_lossy().into_owned();
        let paths = Paths::new(Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, &text)], &text));
        (dir, MiningState::with_files(&paths))
    }

    #[test]
    fn the_tab_signature_stands_beside_mining_and_equipment_and_holds_the_scanner_the_mining_tab_does_not() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let (_dir, state) = page_with_files("bergbau-reiter-signatur");
        let mut harness = Harness::builder()
            .with_size(vec2(1000.0, 1800.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, state: &mut MiningState| {
                    let scheme = versekit_core::theme::current();
                    let mut equipment = |_: &mut Ui| Vec::new();
                    show_page_with(ui, scheme, state, Some(&mut equipment));
                },
                state,
            );
        harness.run_steps(3);
        // The three tabs, in this order, and the mining tab without the card of the scanner.
        for name in ["Bergbau", "Ausrüstung", "Signatur"] {
            assert!(harness.query_by_label(name).is_some(), "{name}");
        }
        let at = |harness: &Harness<'_, MiningState>, name: &str| harness.get_by_label(name).rect().left();
        assert!(
            at(&harness, "Bergbau") < at(&harness, "Ausrüstung")
                && at(&harness, "Ausrüstung") < at(&harness, "Signatur")
        );
        assert!(harness.query_by_label(&t("s_bg_scan_kopf")).is_none(), "no scanner in the mining tab");
        harness.get_by_label("Signatur").click();
        harness.run_steps(4);
        assert_eq!(harness.state().tab, 2);
        assert!(harness.query_all_by_label_contains(&t("s_bg_scan_kopf")).count() > 0, "the scanner is in its tab");
        assert!(harness.query_by_label(&t("s_bg_lead")).is_none(), "the mining page is not drawn below it");
    }

    #[test]
    fn the_table_of_the_signatures_holds_the_values_of_the_data_by_group_and_a_seen_value_finds_them() {
        use versekit_core::mining_data::SignatureGroup;
        let data = super::super::sample_data();
        let rows = data.signature_rows();
        let row = |name: &str| rows.iter().find(|r| r.name == name).unwrap_or_else(|| panic!("{name}"));
        // The values of the sample data, one to four chunks; a legendary ore never lies in more than two.
        let values = |name: &str| (1..=4).map(|n| row(name).value(n)).collect::<Vec<_>>();
        assert_eq!(values("Titanium (Ore)"), [Some(4270.0), Some(8540.0), Some(12810.0), Some(17080.0)]);
        assert_eq!(values("Quantanium (Raw)"), [Some(3170.0), Some(6340.0), None, None]);
        assert_eq!(row("roc").group, SignatureGroup::Vehicle);
        assert_eq!(row("fps").group, SignatureGroup::Hand);
        assert_eq!(row("salvage").group, SignatureGroup::Salvage);
        let order: Vec<usize> =
            rows.iter().map(|r| SignatureGroup::ALL.iter().position(|g| *g == r.group).unwrap_or(9)).collect();
        assert!(order.windows(2).all(|pair| pair[0] <= pair[1]), "the groups stand together");
        let found =
            |query: &str| data.seen_signature(query).into_iter().map(|hit| (hit.name, hit.chunks)).collect::<Vec<_>>();
        let titanium = ("Titanium (Ore)".to_string(), 2);
        assert!(found("8540").contains(&titanium), "the exact value");
        assert!(found("8,540").contains(&titanium), "with the separator of the HUD");
        // 0.05 percent of 8,540 are 4.27.
        assert!(found("8544").contains(&titanium), "4 off");
        assert!(!found("8546").contains(&titanium), "6 off is another value");
    }

    #[test]
    fn the_tab_signatures_shows_the_table_sorts_it_and_searches_a_value() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let (_dir, mut state) = page_with_files("bergbau-reiter-signaturen");
        state.mining = super::super::sample_data();
        state.tab = 2;
        let mut harness = Harness::builder()
            .with_size(vec2(1000.0, 1800.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, state: &mut MiningState| {
                    let scheme = versekit_core::theme::current();
                    show_page_with(ui, scheme, state, None);
                },
                state,
            );
        harness.run_steps(3);
        assert!(harness.query_by_label("Titanium (Ore)").is_some(), "the table");
        assert!(harness.query_by_label("17.080").is_some(), "four chunks of titanium");
        let top = |harness: &Harness<'_, MiningState>, name: &str| harness.get_by_label(name).rect().top();
        assert!(top(&harness, "Gold (Ore)") < top(&harness, "Titanium (Ore)"), "by name at first");
        harness.get_by_label("1×").click();
        harness.run_steps(3);
        harness.get_by_label("1×").click();
        harness.run_steps(3);
        assert!(top(&harness, "Titanium (Ore)") < top(&harness, "Gold (Ore)"), "the largest value first");
        // The rectangles painted with an outline of this width in the accent.
        let outlined = |harness: &Harness<'_, MiningState>, width: f32| {
            let accent = crate::color(versekit_core::theme::current().accent);
            harness
                .output()
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(r) if r.stroke.width == width && r.stroke.color == accent => Some(r.rect),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        use super::super::signature_table::{CELL_OUTLINE, ROW_OUTLINE};
        assert!(outlined(&harness, ROW_OUTLINE).is_empty(), "nothing is marked without a value");
        assert!(harness.query_all_by_label(&t("s_bg_tab_klasse_gewoehnlich")).count() >= 2, "legend and row");
        harness.state_mut().table.search = "8540".to_string();
        harness.run_steps(3);
        let said = "Passt: Titanium (Ore) mit 2 Brocken";
        assert!(harness.query_by_label(said).is_some(), "the seen value, said above the table");
        assert!(harness.query_by_label("Gold (Ore)").is_some(), "the table stays");
        let rows = outlined(&harness, ROW_OUTLINE);
        assert_eq!(rows.len(), 1, "one row is outlined");
        let name = harness.get_by_label("Titanium (Ore)").rect();
        assert!(rows[0].contains(name.center()), "the row of titanium");
        let cells = outlined(&harness, CELL_OUTLINE);
        assert_eq!(cells.len(), 1, "one cell is filled");
        assert!(cells[0].contains(harness.get_by_label("8.540").rect().center()), "the cell of two chunks");
        harness.state_mut().table.search = "gold".to_string();
        harness.run_steps(3);
        assert!(harness.query_by_label("Gold (Ore)").is_some() && harness.query_by_label("Titanium (Ore)").is_none());
    }

    /// The tab as pictures: the table with its colours, and with a value typed in (the row and the cell that fit are
    /// outlined); kept where `VERSEKIT_PICTURES` names a folder, to be looked at.
    #[test]
    fn the_signature_table_in_pictures() {
        use crate::test_picture::{dark_and_light, frame, keep};
        let _language = crate::language_lock();
        for language in [Choice::De, Choice::En] {
            set_thread_language(language);
            for scheme in dark_and_light() {
                for (name, typed) in [("tabelle", ""), ("wert-8540", "8540")] {
                    let (_dir, mut state) = page_with_files("bergbau-tabelle-bild");
                    state.mining = super::super::sample_data();
                    state.tab = 2;
                    state.table.search = typed.to_string();
                    let ctx = egui::Context::default();
                    crate::install(&ctx);
                    crate::apply(&ctx, scheme);
                    let image = frame(&ctx, scheme, vec2(900.0, 640.0), 1.5, |ui| {
                        show_page_with(ui, scheme, &mut state, None);
                    });
                    let ground = *image.get_pixel(0, 0);
                    let drawn = image.pixels().filter(|p| **p != ground).count();
                    assert!(drawn > 5_000, "{language:?} {name}: the tab is drawn ({drawn})");
                    if let Some(path) = keep(&image, &format!("signatur-tabelle-{}-{name}-{language:?}.png", scheme.id))
                    {
                        eprintln!("picture: {}", path.display());
                    }
                }
            }
        }
    }

    #[test]
    fn without_the_equipment_the_tab_signature_is_the_second_and_the_card_of_the_rock_links_to_it() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let (_dir, mut state) = page_with_files("bergbau-reiter-stein");
        // The scanner is off: the card of the rock sends to the tab.
        state.tab = 1;
        let mut harness = Harness::builder()
            .with_size(vec2(1000.0, 1800.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, state: &mut MiningState| {
                    let scheme = versekit_core::theme::current();
                    show_page_with(ui, scheme, state, None);
                },
                state,
            );
        harness.run_steps(3);
        assert!(harness.query_all_by_label(&t("s_bg_scan_kopf")).count() > 0, "tab 1 is the signature scanner here");
        // With the equipment the card of the rock stands in the tab Equipment.
        let (_dir, mut state) = page_with_files("bergbau-reiter-stein-2");
        state.tab = 1;
        let mut harness = Harness::builder()
            .with_size(vec2(1000.0, 1800.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, state: &mut MiningState| {
                    let scheme = versekit_core::theme::current();
                    let mut equipment = |_: &mut Ui| Vec::new();
                    show_page_with(ui, scheme, state, Some(&mut equipment));
                },
                state,
            );
        harness.run_steps(3);
        assert!(
            harness.query_by_label(&t("s_stein_scanner_aus")).is_some(),
            "the hint stands while the scanner is off"
        );
        harness.get_by_label(&t("s_stein_zum_reiter")).click();
        harness.run_steps(4);
        assert_eq!(harness.state().tab, 2, "the link opens the tab Signatur");
        assert!(harness.query_all_by_label_contains(&t("s_bg_scan_kopf")).count() > 0);
    }

    /// The window names the page by the tab (the pin of the head, the card): the tab says whether it is shown, and a
    /// request (a pinned card) opens it, with and without the equipment tab.
    #[test]
    fn the_tab_signature_says_when_it_is_shown_and_a_request_opens_it() {
        use egui_kittest::Harness;
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        for (tag, with_equipment, at) in [("bergbau-reiter-bitte-a", true, 2), ("bergbau-reiter-bitte-b", false, 1)] {
            let (_dir, state) = page_with_files(tag);
            let mut harness = Harness::builder()
                .with_size(vec2(1000.0, 1800.0))
                .with_context_setup(crate::install)
                .with_accessibility_check(false)
                .allow_missing_glyphs()
                .build_ui_state(
                    move |ui, state: &mut MiningState| {
                        let scheme = versekit_core::theme::current();
                        let mut equipment = |_: &mut Ui| Vec::new();
                        show_page_with(ui, scheme, state, with_equipment.then_some(&mut equipment as Equipment<'_>));
                    },
                    state,
                );
            harness.run_steps(3);
            assert!(!harness.state().shows_signature, "the mining tab is not the signature tab");
            harness.state_mut().want_signature = true;
            harness.run_steps(4);
            assert_eq!(harness.state().tab, at, "the request opens the tab");
            assert!(harness.state().shows_signature, "and the tab says so");
            assert!(!harness.state().want_signature, "the request is done once");
        }
    }

    #[test]
    fn the_four_pages_fit_and_cut_nothing_at_every_size_and_width_in_both_languages() {
        if crate::skip_unless_full_run() {
            return;
        }
        let _language = crate::language_lock();
        let mut findings = Vec::new();
        for lang in [Choice::De, Choice::En] {
            set_thread_language(lang);
            for points in crate::test_sizes() {
                for width in [380.0, 520.0, 900.0] {
                    for which in 0..6 {
                        let ctx = context();
                        crate::apply_size(&ctx, points);
                        let mut page = filled_page(which);
                        let scheme = versekit_core::theme::current();
                        let (mut over, mut cut) = (0.0, Vec::new());
                        for _ in 0..3 {
                            let mut output = ctx.run_ui(
                                egui::RawInput {
                                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 3000.0))),
                                    ..Default::default()
                                },
                                |ui| over = crate::layout::page(ui, scheme, "abbau-groesse", |ui| page(ui)).overflow,
                            );
                            output.textures_delta.clear();
                            cut = cut_texts(&output.shapes);
                        }
                        let at = format!("Seite {which} {lang:?} Größe {points} Breite {width}");
                        if over > 0.5 {
                            findings.push(format!("{at}: {over:.0} zu breit"));
                        }
                        if !cut.is_empty() {
                            findings.push(format!("{at}: abgeschnitten {cut:?}"));
                        }
                    }
                }
            }
        }
        set_thread_language(Choice::De);
        assert!(findings.is_empty(), "{}", findings.join("\n"));
    }
}
