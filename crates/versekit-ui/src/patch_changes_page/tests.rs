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

use egui::Role;
use versekit_core::catalog_cache::CatalogCache;
use versekit_core::erkul_fetch::pack;
use versekit_core::language::{Choice, set_thread_language};
use versekit_core::paths::Host;
use versekit_core::pypath::Flavor;

use super::*;

fn german() -> crate::LanguageGuard {
    let guard = crate::language_lock();
    set_thread_language(Choice::De);
    guard
}

fn context() -> egui::Context {
    let ctx = egui::Context::default();
    crate::install(&ctx);
    ctx.enable_accesskit();
    ctx
}

/// One frame of the page; the accesskit nodes with role, label and the middle of their place.
fn frame(
    ctx: &egui::Context,
    state: &mut PatchChangesState,
    events: Vec<egui::Event>,
) -> Vec<(Role, String, egui::Pos2)> {
    frame_with(ctx, state, &CatalogCache::default(), events).0
}

/// A frame of the page with a blueprint catalog: the nodes, and what the page asked of the window.
fn frame_with(
    ctx: &egui::Context,
    state: &mut PatchChangesState,
    catalog: &CatalogCache,
    events: Vec<egui::Event>,
) -> (Vec<(Role, String, egui::Pos2)>, Option<Action>) {
    let scheme = versekit_core::theme::current();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 6000.0))),
        events,
        ..Default::default()
    };
    let mut action = None;
    // The whole page: its tabs one below the other, as if each stood open; the tab chosen stays.
    let mut output = ctx.run_ui(input, |ui| {
        let kept = state.tab;
        for (tab, ..) in Tab::ALL {
            state.tab = tab;
            action = show_page(ui, scheme, state, catalog).or(action.take());
        }
        state.tab = kept;
    });
    output.textures_delta.clear();
    let Some(update) = output.platform_output.accesskit_update else { return (Vec::new(), action) };
    let nodes = update
        .nodes
        .iter()
        .filter_map(|(_, n)| {
            let text = n.label().or(n.value())?.to_owned();
            let b = n.bounds()?;
            Some((n.role(), text, egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)))
        })
        .collect();
    (nodes, action)
}

/// A frame of another page: the page is left.
fn elsewhere(ctx: &egui::Context) {
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        ui.label("woanders");
    });
    output.textures_delta.clear();
}

fn click(at: egui::Pos2) -> Vec<egui::Event> {
    let press = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    };
    vec![egui::Event::PointerMoved(at), press(true), press(false)]
}

fn has(nodes: &[(Role, String, egui::Pos2)], text: &str) -> bool {
    nodes.iter().any(|(_, label, _)| label.contains(text))
}

fn folder(name: &str) -> (Paths, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("versekit-patches-seite-{}-{name}", versekit_core::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let home = dir.to_string_lossy().into_owned();
    let host = Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, home.as_str())], &home);
    (Paths::new(host), dir)
}

/// Keeps a patch in the data folder as the fetch does.
fn keep(paths: &Paths, version: &str, kind: &str) {
    let catalog = format!(
        r#"{{"patches": [{{"dataVersion": "{version}", "generatedAt": "2026-10-02T10:00:00Z",
            "summary": {{"modified": 1}}, "path": "c.bin"}}]}}"#
    );
    let changelog = format!(
        r#"{{"categories": [{{"kind": "{kind}", "modified": [{{"name": "Thing", "changes": [
            {{"path": "weapon.ammo.speed", "oldValue": 100, "newValue": 120}}]}}]}}]}}"#
    );
    let feed = FnFeed(move |path: &str| match path {
        "LIVE/catalog.bin" => Some(pack(&catalog)),
        "LIVE/c.bin" => Some(pack(&changelog)),
        _ => None,
    });
    assert_eq!(patch_changes::sync(paths, &feed).map(|v| v.len()), Ok(1));
}

#[test]
fn the_preview_shows_the_list_the_areas_and_the_fields() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    frame(&ctx, &mut state, Vec::new());
    let nodes = frame(&ctx, &mut state, Vec::new());
    for text in ["4.10.0-LIVE.12519617", "4.9.0-LIVE.12232306", "Drake Cutter", "MISC Starlancer TAC"] {
        assert!(has(&nodes, text), "missing: {text}");
    }
    assert!(!has(&nodes, "4.10.1-LIVE"), "a patch without changes is not listed");
    assert!(has(&nodes, &tf("s_pav_leere_weg", &[("n", Arg::from(2))])), "but counted");
    assert!(has(&nodes, &t("s_pa_nur_hier")), "the patch the source dropped");
    assert!(has(&nodes, &format!("{} 3", t("s_pa_alle"))) && has(&nodes, "ships 2") && has(&nodes, "weapons 1"));
    // Its name as an entry of the changes; the card of the biggest changes names it with a field.
    let entry = |nodes: &[(Role, String, egui::Pos2)]| nodes.iter().any(|(_, label, _)| label == "Behring M5A Cannon");
    assert!(!entry(&nodes), "the largest area stands chosen");
    assert!(has(&nodes, "30000 → 36000  (+20 %)"), "a field with its change");
    let weapons = nodes.iter().find(|(role, text, _)| *role == Role::Button && text == "weapons 1").expect("area");
    frame(&ctx, &mut state, click(weapons.2));
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(entry(&nodes) && has(&nodes, &tf("s_pa_weggefallen", &[("alt", Arg::from("2.5"))])));
    assert!(has(&nodes, &tf("s_pa_groesse", &[("n", Arg::from("5"))])));
}

#[test]
fn better_and_worse_are_blue_and_yellow_in_the_list_and_in_the_biggest_changes() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    let nodes = {
        frame(&ctx, &mut state, Vec::new());
        frame(&ctx, &mut state, Vec::new())
    };
    assert!(has(&nodes, &t("s_pag_farbe_besser")) && has(&nodes, &t("s_pag_farbe_schlechter")), "the legend");
    let scheme = versekit_core::theme::current();
    // Hydrogen tank up and fuel burn down are better; the speed of the cannon's ammunition down is worse.
    let by_path = |path: &str| state.moves.0.iter().chain(state.moves.1.iter()).find(|m| m.path == path).expect(path);
    assert_eq!(by_path("precomputed.fuel.hydrogenCapacity").verdict, Verdict::Better);
    assert_eq!(by_path("precomputed.fuel.burnRate.main").verdict, Verdict::Better, "a fall that is better");
    assert_eq!(by_path("weapon.ammo.speed").verdict, Verdict::Worse, "a fall that is worse");
    assert_eq!(bar_tone(Verdict::Better), RankTone::Better);
    assert_eq!(bar_tone(Verdict::Worse), RankTone::Worse);
    assert_eq!(bar_tone(Verdict::Neutral), RankTone::Muted);
    // Fixed colours, not the function under test: blue for better, yellow for worse, muted without a verdict.
    assert_eq!(tone_colour(scheme, &Tone::Better), scheme.blue);
    assert_eq!(tone_colour(scheme, &Tone::Worse), scheme.yellow);
    assert_eq!(tone_colour(scheme, &Tone::Plain), scheme.sub);
    assert_ne!(tone_colour(scheme, &Tone::Gone), scheme.yellow, "a field that went is not told from worse by gold");
    assert_ne!(tone_colour(scheme, &Tone::Better), tone_colour(scheme, &Tone::Worse));
    // Never the red of an error for a worse value: the colour-blind cannot tell it from green.
    assert_ne!(tone_colour(scheme, &Tone::Worse), scheme.red_text());
}

#[test]
fn the_search_narrows_the_items_of_the_area_by_part_or_field_whatever_the_case() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    let look = |state: &mut PatchChangesState, search: &str| {
        state.search = search.to_string();
        frame(&ctx, state, Vec::new());
        frame(&ctx, state, Vec::new())
    };
    // The largest area (ships) stands chosen: both ships are listed.
    let nodes = look(&mut state, "");
    assert!(has(&nodes, "MISC Starlancer TAC") && has(&nodes, "30000 → 36000  (+20 %)"), "all of the area");
    // By part, in any case.
    let nodes = look(&mut state, "  starLANCER ");
    assert!(has(&nodes, "MISC Starlancer TAC"));
    // The fields of the other ship are gone (the card of the biggest changes writes its value without brackets).
    assert!(!has(&nodes, "30000 → 36000  (+20 %)"), "the other ship is gone");
    // By the readable name of a changed field.
    let nodes = look(&mut state, "WASSERSTOFF-tank");
    assert!(has(&nodes, "30000 → 36000  (+20 %)") && !has(&nodes, "MISC Starlancer TAC"));
    // Nothing fits: the line says so and keeps the search.
    let nodes = look(&mut state, "zzz");
    assert!(has(&nodes, &tf("s_pag_suche_nichts", &[("suche", Arg::from("zzz"))])));
    assert!(!has(&nodes, "MISC Starlancer TAC"));
    // The search stays inside the area chosen: the cannon is in weapons.
    let nodes = look(&mut state, "cannon");
    assert!(has(&nodes, &tf("s_pag_suche_nichts", &[("suche", Arg::from("cannon"))])));
}

#[test]
fn a_part_with_a_blueprint_in_the_catalog_has_a_chip_that_leads_to_the_list() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    // The catalog knows the cannon (its key as the catalog writes it) and a part the patch does not name.
    let blueprint = |name: &str| versekit_core::catalog_cache::Blueprint {
        key: versekit_core::paths::name_key(name),
        name: name.to_string(),
        ..Default::default()
    };
    let catalog = CatalogCache {
        blueprints: vec![blueprint("other part"), blueprint("behring m5a CANNON")],
        ..Default::default()
    };
    let chip = t("s_pag_bauplan");
    let button = |nodes: &[(Role, String, egui::Pos2)]| {
        nodes
            .iter()
            .filter(|(role, text, _)| *role == Role::Button && text.starts_with(&chip))
            .cloned()
            .collect::<Vec<_>>()
    };
    // Ships stand chosen: neither of them is in the catalog, so there is no chip.
    frame_with(&ctx, &mut state, &catalog, Vec::new());
    let (nodes, action) = frame_with(&ctx, &mut state, &catalog, Vec::new());
    assert!(button(&nodes).is_empty() && action.is_none(), "no blueprint, no chip");
    // Weapons: the cannon is changed and in the catalog, one chip.
    let weapons = nodes.iter().find(|(role, text, _)| *role == Role::Button && text == "weapons 1").expect("area");
    frame_with(&ctx, &mut state, &catalog, click(weapons.2));
    let (nodes, action) = frame_with(&ctx, &mut state, &catalog, Vec::new());
    assert!(action.is_none());
    let chips = button(&nodes);
    assert_eq!(chips.len(), 1, "{chips:?}");
    // Without the catalog knowing the part, the same page has no chip.
    let (bare, _) = frame_with(&ctx, &mut state, &CatalogCache::default(), Vec::new());
    assert!(button(&bare).is_empty(), "an empty catalog gives no chip");
    // A click asks for the blueprint by the name the catalog gives it (the chip was drawn in the frame before).
    let (nodes, _) = frame_with(&ctx, &mut state, &catalog, Vec::new());
    let chips = button(&nodes);
    assert_eq!(chips.len(), 1);
    let (_, action) = frame_with(&ctx, &mut state, &catalog, click(chips[0].2));
    assert_eq!(action, Some(Action::ToBlueprint("behring m5a CANNON".to_string())));
}

#[test]
fn a_part_that_is_gone_gets_no_chip_even_when_the_catalog_knows_it() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    // The older patch removed "Klaus & Werner Lumin V".
    state.choose("4.9.0-LIVE.12232306");
    let blueprint = versekit_core::catalog_cache::Blueprint {
        key: versekit_core::paths::name_key("Klaus & Werner Lumin V"),
        name: "Klaus & Werner Lumin V".into(),
        ..Default::default()
    };
    let catalog = CatalogCache { blueprints: vec![blueprint], ..Default::default() };
    frame_with(&ctx, &mut state, &catalog, Vec::new());
    let (nodes, _) = frame_with(&ctx, &mut state, &catalog, Vec::new());
    assert!(has(&nodes, "Klaus & Werner Lumin V"), "the item is listed");
    assert!(!nodes.iter().any(|(role, text, _)| *role == Role::Button && text.starts_with(&t("s_pag_bauplan"))));
}

#[test]
fn an_empty_collection_says_how_to_fill_it_and_fetching_without_the_net_says_so() {
    let _german = german();
    let ctx = context();
    let (paths, dir) = folder("leer");
    let mut state = PatchChangesState::with_files(&paths);
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, &tf("s_pav_erst_holen", &[("knopf", Arg::from(t("s_pa_suchen")))])));
    let button =
        nodes.iter().find(|(role, text, _)| *role == Role::Button && *text == t("s_pa_suchen")).expect("button");
    frame(&ctx, &mut state, click(button.2));
    let mut nodes = Vec::new();
    crate::wait_for(|| {
        nodes = frame(&ctx, &mut state, Vec::new());
        if state.sync_job.is_none() {
            nodes = frame(&ctx, &mut state, Vec::new());
            return true;
        }
        false
    });
    assert!(has(&nodes, &t("s_pa_kein_netz")), "the tests never ask erkul: no net");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_new_visit_builds_again_only_when_the_files_changed() {
    let _german = german();
    let ctx = context();
    let (paths, dir) = folder("wache");
    keep(&paths, "4.10.0-LIVE.1", "ships");
    let mut state = PatchChangesState::with_files(&paths);
    frame(&ctx, &mut state, Vec::new());
    let built = state.builds();
    elsewhere(&ctx);
    elsewhere(&ctx);
    frame(&ctx, &mut state, Vec::new());
    assert_eq!(state.builds(), built, "the same files: nothing built again");
    keep(&paths, "4.11.0-LIVE.2", "weapons");
    frame(&ctx, &mut state, Vec::new());
    assert_eq!(state.builds(), built, "while the page stays open nothing is looked at");
    elsewhere(&ctx);
    elsewhere(&ctx);
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert_eq!(state.builds(), built + 1, "another file: built again");
    assert!(has(&nodes, "4.11.0-LIVE.2") && has(&nodes, &t("s_pa_nur_hier")));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_preview_names_the_biggest_changes_and_what_is_unread() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    frame(&ctx, &mut state, Vec::new());
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, &t("s_pag_kopf")), "the card of the biggest changes");
    let counter = tf(
        "s_pag_zaehler",
        &[("plus", Arg::from(1)), ("minus", Arg::from(0)), ("tilde", Arg::from(2)), ("gleich", Arg::from(9120))],
    );
    assert!(has(&nodes, &counter), "the counter with what stayed the same: {counter}");
    assert!(has(&nodes, &t("s_pag_gestiegen")) && has(&nodes, &t("s_pag_gefallen")));
    let row = |name: &str, path: &str, values: &str| format!("{name} · {}, {values}", pa_field(path));
    let rise = row("Drake Cutter", "precomputed.fuel.hydrogenCapacity", "30000 → 36000  +20 %");
    assert!(has(&nodes, &rise), "the largest rise: {rise}");
    let fall = row("Drake Cutter", "precomputed.fuel.burnRate.main", "0.00000125 → 0.00000027  -79 %");
    assert!(has(&nodes, &fall), "the largest fall: {fall}");
    let height = |text: &str| nodes.iter().find(|(_, label, _)| label.contains(text)).expect(text).2.y;
    let cannon = row("Behring M5A Cannon", "weapon.ammo.speed", "1600 → 1450  -9 %");
    assert!(height(&fall) < height(&cannon), "the larger fall above");
    // The newer patch was not looked at yet.
    let line = tf("s_pag_seit_besuch", &[("n", Arg::from(1))]);
    assert!(has(&nodes, &line) && has(&nodes, &t("s_pag_ungelesen")));
    let button = nodes
        .iter()
        .find(|(role, text, _)| *role == Role::Button && *text == t("s_pag_alle_gelesen"))
        .expect("the button that marks all as read");
    frame(&ctx, &mut state, click(button.2));
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(!has(&nodes, &line) && !has(&nodes, &t("s_pag_ungelesen")), "all read");
}

#[test]
fn only_patches_after_the_first_visit_are_unread_and_a_click_reads_them() {
    let _german = german();
    let ctx = context();
    let (paths, dir) = folder("gelesen");
    keep(&paths, "4.10.0-LIVE.1", "ships");
    let mut state = PatchChangesState::with_files(&paths);
    frame(&ctx, &mut state, Vec::new());
    assert_eq!(patch_changes::seen(&paths), None, "nothing kept before the source answered");
    // The source answered: what the list holds now counts as looked at.
    state.offered = Some(Vec::new());
    state.build();
    assert_eq!(patch_changes::seen(&paths), Some(BTreeSet::from(["4.10.0-LIVE.1".to_string()])));
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(!has(&nodes, &t("s_pag_ungelesen")), "the first visit brings no news");
    keep(&paths, "4.11.0-LIVE.2", "weapons");
    elsewhere(&ctx);
    elsewhere(&ctx);
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, &tf("s_pag_seit_besuch", &[("n", Arg::from(1))])), "the patch fetched since");
    let patch = nodes
        .iter()
        .find(|(role, text, _)| *role == Role::Button && text == "4.11.0-LIVE.2")
        .expect("the new patch in the list");
    frame(&ctx, &mut state, click(patch.2));
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(!has(&nodes, &t("s_pag_ungelesen")), "chosen is read");
    assert!(patch_changes::seen(&paths).is_some_and(|seen| seen.contains("4.11.0-LIVE.2")), "and kept");
    // The patch chosen: its rise in the card; the file says nothing of what stayed the same.
    let rise = format!("{} · {}, {}", "Thing", pa_field("weapon.ammo.speed"), "100 → 120  +20 %");
    assert!(has(&nodes, &rise), "{rise}");
    let template = t("s_pag_zaehler");
    let same_word = template.rsplit("} ").next().expect("the last word of the counter");
    assert!(!has(&nodes, same_word), "{same_word}");
    // A patch the source offers but not fetched yet: a click shows no values and leaves it unread.
    let summary = Summary { added: 0, removed: 0, modified: 1 };
    let offer = Offered { version: "4.12.0-LIVE.3".into(), date: String::new(), summary, path: String::new() };
    state.offered = Some(vec![offer]);
    state.build();
    let unread_line = tf("s_pag_seit_besuch", &[("n", Arg::from(1))]);
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, &unread_line), "offered, not fetched");
    let patch = nodes
        .iter()
        .find(|(role, text, _)| *role == Role::Button && text == "4.12.0-LIVE.3")
        .expect("the offered patch in the list");
    frame(&ctx, &mut state, click(patch.2));
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, &unread_line), "still unread after a click that showed no values");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_of_the_read_patches_that_cannot_be_read_or_written_loses_no_mark_and_resets_nothing() {
    let _german = german();
    let (paths, dir) = folder("sperre");
    keep(&paths, "4.10.0-LIVE.1", "ships");
    // A folder in the place of the file: it can be neither read nor written.
    std::fs::create_dir_all(std::path::Path::new(&paths.app_folder()).join(patch_changes::SEEN_FILE)).unwrap();
    let mut state = PatchChangesState::with_files(&paths);
    state.offered = Some(Vec::new());
    state.build();
    assert_eq!(state.seen, None, "a file that is there but unreadable does not start the list anew");
    assert!(state.unread().is_empty());
    // Marked in this run: the failed write does not bring the mark back.
    state.seen = Some(BTreeSet::new());
    assert_eq!(state.unread(), ["4.10.0-LIVE.1"]);
    state.mark_read(&["4.10.0-LIVE.1".to_string()]);
    state.build();
    assert!(state.unread().is_empty(), "the mark stays after the list is built again");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_own_comparison_shows_its_figures_gaps_scales_and_the_count_of_a_shared_change() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    frame(&ctx, &mut state, Vec::new());
    let nodes = frame(&ctx, &mut state, Vec::new());
    for text in [
        t("s_pv_kennzahlen_kopf"),
        t("s_pv_skalen"),
        tf("s_pv_skala", &[("stufen", Arg::from(89)), ("decke", Arg::from("250000"))]),
        t("s_pv_warn_kopf"),
        t("s_pv_klasse_anders"),
        tf(
            "s_pv_warn_zeile",
            &[("name", Arg::from(t("s_pv_zaehler_platzhalter"))), ("alt", Arg::from(2)), ("neu", Arg::from(7))],
        ),
        tf("s_pv_anzahl", &[("n", Arg::from(1892))]),
        tf("s_pv_beispiele", &[("liste", Arg::from("DRAK_Cutter, DRAK_Cutter_Rn, DRAK_Cutter_Scout"))]),
        t("s_pv_art_kopf"),
    ] {
        assert!(has(&nodes, &text), "missing: {text}");
    }
    assert!(has(&nodes, &format!("{} 1", t("s_pv_art_neu"))) && has(&nodes, &format!("{} 1", t("s_pv_art_wert"))));
}

/// Own comparison with entries told by text keys: the plain names stand in the list (the key only under the
/// pointer), the areas have names for the player, entries without a plain name are counted in a line and not
/// listed, entries in two tables stand once, and no table name or key is on the page. Without the game texts
/// the list says so instead of showing keys.
#[test]
fn entries_told_by_text_keys_show_plain_names_plain_areas_and_a_count_of_the_rest() {
    let _german = german();
    let ctx = context();
    let own = |kind: &str, id: &str, fate: Fate| Change {
        kind: kind.into(),
        fate,
        id: id.into(),
        name: id.into(),
        size: None,
        fields: vec![FieldChange {
            path: "gewicht".into(),
            old: Some(versekit_core::jsonio::Value::Float(1.0)),
            new: Some(versekit_core::jsonio::Value::Float(2.0)),
        }],
    };
    let mut state = PatchChangesState::sample();
    state.loaded = vec![
        own("katalog.werte", "item_Name_rrs_specialist_heavy_core_01_05_01", Fate::Changed),
        own("werte.items", "item_Name_rrs_specialist_heavy_core_01_05_01", Fate::Changed),
        own("werte.items", "item_Name_unknown_key_01", Fate::Changed),
        own("wikelo.angebote", "item_Name_wikelo_offer_01", Fate::New),
    ];
    let texts = "item_Name_rrs_specialist_heavy_core_01_05_01=Morozov-SH First Legion\n\
                 item_Name_wikelo_offer_01=Wikelo Favor\n";
    state.names = Names::Ready(Some(std::sync::Arc::new(change_names::Names::parse(texts))));
    state.chosen = Some("4.10.0-LIVE.12519617".into());
    state.chosen_kept = true;
    state.apply_names();
    state.area = 0;
    frame(&ctx, &mut state, Vec::new());
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, "Morozov-SH First Legion") && has(&nodes, "Wikelo Favor"));
    let once = state.changes.iter().filter(|c| c.name == "Morozov-SH First Legion").count();
    assert_eq!(once, 1, "the same entry of two tables stands once");
    let drawn = nodes.iter().filter(|(role, label, _)| *role == Role::Label && label == "Morozov-SH First Legion");
    assert_eq!(drawn.count(), 1, "and is drawn once");
    assert!(has(&nodes, &tf("s_pa_ohne_namen", &[("n", Arg::from(1))])), "the rest is counted");
    assert!(has(&nodes, &format!("{} 1", t("s_pa_bereich_wikelo"))), "an area for the player");
    assert!(has(&nodes, &format!("{} 1", t("s_pa_bereich_gegenstaende"))));
    for raw in ["item_Name", "katalog.", "werte.items", "wikelo.angebote"] {
        assert!(!has(&nodes, raw), "not on the page: {raw}");
    }
    // The search finds the plain name.
    state.search = "morozov".into();
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, "Morozov-SH First Legion") && !has(&nodes, "Wikelo Favor"));
    // Without the game texts: no keys, an honest line.
    state.search.clear();
    state.names = Names::Ready(None);
    state.apply_names();
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(!has(&nodes, "item_Name") && has(&nodes, &tf("s_pa_ohne_texte", &[("n", Arg::from(3))])));
}

#[test]
fn in_the_preview_the_button_shows_every_state_of_the_line_beside_it() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    let first = frame(&ctx, &mut state, Vec::new());
    let button = first.iter().find(|(role, text, _)| *role == Role::Button && *text == t("s_pv_vergleichen"));
    let at = button.expect("the button of the comparison").2;
    let version = Arg::from("4.10.0-LIVE.12519617");
    let wanted = [
        t("s_pv_vergl_laeuft"),
        tf("s_pv_vergl_fertig", &[("version", version)]),
        t("s_pv_vergl_gleich"),
        t("s_pv_vergl_fehler"),
        t("s_pv_vergl_laeuft"),
    ];
    for text in wanted {
        frame(&ctx, &mut state, click(at));
        let nodes = frame(&ctx, &mut state, Vec::new());
        assert!(has(&nodes, &text), "the line says: {text}");
    }
}

#[test]
fn two_stands_of_two_channels_or_the_same_one_twice_are_told_and_the_button_is_blocked() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    let test = state.stands.iter().position(|s| s.channel == "PTU").expect("a stand of a test channel");
    state.compare_from = test;
    state.compare_to = 0;
    frame(&ctx, &mut state, Vec::new());
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, &t("s_pv_vergl_kanal")), "two channels");
    let before = state.sample_round;
    let button = nodes.iter().find(|(role, text, _)| *role == Role::Button && *text == t("s_pv_vergleichen"));
    frame(&ctx, &mut state, click(button.expect("button").2));
    assert_eq!(state.sample_round, before, "a blocked button does nothing");
    state.compare_from = 0;
    state.compare_to = 0;
    frame(&ctx, &mut state, Vec::new());
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, &t("s_pv_vergl_selbst")), "the same stand twice");
}

#[test]
fn the_comparison_of_a_test_channel_shows_every_class_of_gap_and_the_note_of_a_reader_that_changed() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    assert!(state.choose_test_comparison());
    frame(&ctx, &mut state, Vec::new());
    let nodes = frame(&ctx, &mut state, Vec::new());
    for key in ["s_pv_klasse_bricht", "s_pv_klasse_anders", "s_pv_klasse_neu", "s_pv_leser_geaendert", "s_pv_warn_kopf"]
    {
        assert!(has(&nodes, &t(key)), "missing: {key}");
    }
    assert!(
        has(
            &nodes,
            &tf(
                "s_pv_skala_zeile",
                &[
                    ("alt", Arg::from(tf("s_pv_skala_ohne", &[("stufen", Arg::from(89))]))),
                    ("neu", Arg::from(tf("s_pv_skala_ohne", &[("stufen", Arg::from(89))]))),
                ]
            )
        ),
        "a scale that stayed, without an upper limit"
    );
    versekit_core::streamer::set_thread_active(Some(true));
    frame(&ctx, &mut state, Vec::new());
    let nodes = frame(&ctx, &mut state, Vec::new());
    versekit_core::streamer::set_thread_active(None);
    assert!(has(&nodes, &t("s_pv_verborgen")));
    assert!(!has(&nodes, &t("s_pv_leser_geaendert")), "nothing of the content in the streamer mode");
}

#[test]
fn in_the_streamer_mode_a_test_channel_is_told_nowhere_neither_in_the_lists_nor_in_the_line_beside_the_button() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    assert!(state.stands.iter().any(|s| s.channel == "PTU"), "a stand of a test channel is there");
    // Two stands of the channel LIVE are asked for, the last comparison made was that of the test channel.
    state.compare_from = 1;
    state.compare_to = 0;
    state.compared = Some(Compared::Done("5.0.0-PTU.1".into()));
    let seen = |ctx: &egui::Context, state: &mut PatchChangesState, streamer: bool| {
        versekit_core::streamer::set_thread_active(Some(streamer));
        frame(ctx, state, Vec::new());
        let nodes = frame(ctx, state, Vec::new());
        versekit_core::streamer::set_thread_active(None);
        nodes
    };
    // Shown: the build stands in the list, in the lists of the comparison and in the line.
    let open = seen(&ctx, &mut state, false);
    assert!(has(&open, "5.0.0-PTU.1"), "the build is shown when the streamer mode is off");
    assert!(has(&open, &tf("s_pv_vergl_fertig", &[("version", Arg::from("5.0.0-PTU.1"))])));
    // Hidden: nothing says the build or the channel, the line says only that it is done.
    let covered = seen(&ctx, &mut state, true);
    for secret in ["5.0.0-PTU.1", "PTU"] {
        assert!(!has(&covered, secret), "told in the streamer mode: {secret}");
    }
    assert!(has(&covered, &t("s_pv_vergl_fertig_still")));
    assert!(has(&covered, &t("s_pv_testkanal")), "the list names the comparison only as a test channel");
    // A stand of the channel LIVE stays as it is.
    assert!(has(&covered, "4.10.0-LIVE.12519617"), "a patch of the channel LIVE stays as it is");
}

#[test]
fn every_symbol_the_page_names_exists_in_the_set() {
    let source = include_str!("../patch_changes_page.rs");
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/symbol-vorlagen");
    let mut seen = 0;
    for part in source.split(".icon(\"").skip(1) {
        let name = part.split('"').next().unwrap_or_default();
        seen += 1;
        assert!(folder.join(format!("{name}.svg")).is_file(), "the page names a symbol that is not in the set: {name}");
    }
    assert!(seen > 0, "the page names at least one symbol");
}

#[test]
fn the_kind_of_change_narrows_the_items() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    frame(&ctx, &mut state, Vec::new());
    let nodes = frame(&ctx, &mut state, Vec::new());
    let shared = tf("s_pv_anzahl", &[("n", Arg::from(1892))]);
    assert!(has(&nodes, &shared) && has(&nodes, "MISC Starlancer TAC"));
    let only_new =
        nodes.iter().find(|(role, text, _)| *role == Role::Button && *text == format!("{} 1", t("s_pv_art_neu")));
    frame(&ctx, &mut state, click(only_new.expect("toggle").2));
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(!has(&nodes, &shared), "the changed ship is gone from the list");
    assert!(has(&nodes, "MISC Starlancer TAC"));
}

#[test]
fn a_comparison_of_a_test_channel_is_hidden_in_the_streamer_mode_and_marked_in_the_list() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    let chosen = state.chosen.clone().expect("the preview has a patch chosen");
    state.list.iter_mut().filter(|p| p.version == chosen).for_each(|p| p.confidential = true);
    versekit_core::streamer::set_thread_active(Some(true));
    frame(&ctx, &mut state, Vec::new());
    let nodes = frame(&ctx, &mut state, Vec::new());
    versekit_core::streamer::set_thread_active(None);
    assert!(has(&nodes, &t("s_pv_verborgen")), "the content is covered");
    for secret in ["Drake Cutter", "MISC Starlancer TAC", &tf("s_pv_anzahl", &[("n", Arg::from(1892))])] {
        assert!(!has(&nodes, secret), "hidden: {secret}");
    }
    assert!(has(&nodes, &t("s_pv_vertraulich")), "the mark stays in the list");
    versekit_core::streamer::set_thread_active(Some(false));
    let nodes = frame(&ctx, &mut state, Vec::new());
    versekit_core::streamer::set_thread_active(None);
    assert!(has(&nodes, "Drake Cutter") && !has(&nodes, &t("s_pv_verborgen")));
}

#[test]
fn two_stands_kept_are_compared_in_a_thread_and_the_comparison_is_chosen() {
    let _german = german();
    let ctx = context();
    let (paths, dir) = folder("vergleich");
    let make = |build: &str, hp: i64| {
        let mut stand = stands::Stand::new("LIVE", build, "2026-11-17", "r");
        let mut area = stands::Area::default();
        area.entries.insert("i1".into(), [("hp".to_string(), stands::Leaf::Int(hp))].into());
        stand.areas.insert("werte.items".into(), area);
        stand.probe = stands::probe_of(&stand.areas);
        stand
    };
    let mut state = PatchChangesState::with_files(&paths);
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, &t("s_pv_vergl_leer")), "less than two stands: it says so");
    stands::save(&paths, &make("4.9.0-LIVE.1111111", 10)).unwrap();
    stands::save(&paths, &make("4.10.0-LIVE.2222222", 12)).unwrap();
    state.build();
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert_eq!(state.stands.len(), 2);
    assert_ne!(state.compare_from, state.compare_to, "two different stands are chosen");
    assert_eq!(state.stands[state.compare_to].build, "4.10.0-LIVE.2222222", "the newest is the one to");
    assert_eq!(state.stands[state.compare_from].build, "4.9.0-LIVE.1111111", "the older is the one from");
    assert!(!has(&nodes, &t("s_pv_vergl_leer")), "two stands: the lists are shown");
    let button = nodes.iter().find(|(role, text, _)| *role == Role::Button && *text == t("s_pv_vergleichen"));
    frame(&ctx, &mut state, click(button.expect("button").2));
    crate::wait_for(|| {
        frame(&ctx, &mut state, Vec::new());
        state.compare_job.is_none()
    });
    assert_eq!(state.compared, Some(Compared::Done("4.10.0-LIVE.2222222".into())));
    assert_eq!(state.chosen.as_deref(), Some("4.10.0-LIVE.2222222"));
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, &t("s_pa_bereich_gegenstaende")), "the area of the change, named for the player");
    assert!(!has(&nodes, "werte.items"), "no table name on the page");
    assert!(state.list.iter().any(|p| p.own), "listed as an own comparison");
    // The same two again: nothing differs from what is kept, the comparison is written once more, not twice listed.
    assert_eq!(state.list.len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}
