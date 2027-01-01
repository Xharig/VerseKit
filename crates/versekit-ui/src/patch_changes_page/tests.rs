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
use versekit_core::erkul_fetch::pack;
use versekit_core::language::{Choice, set_thread_language};
use versekit_core::paths::Host;
use versekit_core::pypath::Flavor;

use super::*;

type Nodes = Vec<(Role, String, egui::Pos2)>;

fn german() -> crate::LanguageGuard {
    let guard = crate::language_lock();
    set_thread_language(Choice::De);
    streamer::set_thread_active(Some(false));
    guard
}

fn context() -> egui::Context {
    let ctx = egui::Context::default();
    crate::install(&ctx);
    ctx.enable_accesskit();
    ctx
}

/// One frame of the page; role, label and the middle of the place of each node.
fn frame(ctx: &egui::Context, state: &mut PatchChangesState, events: Vec<egui::Event>) -> Nodes {
    let scheme = versekit_core::theme::current();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1300.0, 6000.0))),
        events,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| show_page(ui, scheme, state));
    output.textures_delta.clear();
    let Some(update) = output.platform_output.accesskit_update else { return Vec::new() };
    update
        .nodes
        .iter()
        .filter_map(|(_, n)| {
            let text = n.label().or(n.value())?.to_owned();
            let b = n.bounds()?;
            Some((n.role(), text, egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)))
        })
        .collect()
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

fn has(nodes: &Nodes, text: &str) -> bool {
    nodes.iter().any(|(_, label, _)| label.contains(text))
}

/// The place of the first node whose label starts with `text`.
fn place(nodes: &Nodes, text: &str) -> egui::Pos2 {
    nodes.iter().find(|(_, label, _)| label.starts_with(text)).unwrap_or_else(|| panic!("no {text} in {nodes:?}")).2
}

/// The place of the field of the head named `name`.
fn combo(nodes: &Nodes, name: &str) -> egui::Pos2 {
    nodes.iter().find(|(role, label, _)| *role == Role::ComboBox && label == name).expect("the field").2
}

/// Frames until the cards are there.
fn settled(ctx: &egui::Context, state: &mut PatchChangesState) -> Nodes {
    crate::wait_for(|| {
        frame(ctx, state, Vec::new());
        state.view_job.is_none()
    });
    frame(ctx, state, Vec::new())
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

/// Three kept stands of the live game with one shield whose points differ.
fn keep_stands(paths: &Paths) {
    for (build, hp) in [("4.8.0-LIVE.1111111", 90), ("4.9.0-LIVE.2222222", 100), ("4.10.0-LIVE.3333333", 120)] {
        let mut stand = stands::Stand::new("LIVE", build, "2026-11-17", "r");
        let entry = |fields: &[(&str, stands::Leaf)]| fields.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
        let text = |s: &str| stands::Leaf::Text(s.to_string());
        let mut area = stands::Area::default();
        area.entries.insert(
            "s1".into(),
            entry(&[("art", text("schild")), ("name", text("@item_name_x")), ("w.schild_hp", stands::Leaf::Int(hp))]),
        );
        stand.areas.insert("katalog.werte".into(), area);
        let mut items = stands::Area::default();
        items.entries.insert("s1".into(), entry(&[("name", text("Example Shield"))]));
        stand.areas.insert("werte.items".into(), items);
        stand.probe = stands::probe_of(&stand.areas);
        stands::save(paths, &stand).unwrap();
    }
    std::fs::write(paths.app_file(versekit_core::asop::NAMES_FILE), r#"{"item_name_x": "Example Shield"}"#).unwrap();
}

/// Every file below `dir` with its bytes.
fn files(dir: &std::path::Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        if entry.path().is_dir() {
            all.extend(files(&entry.path()));
        } else {
            all.push((entry.path(), std::fs::read(entry.path()).unwrap()));
        }
    }
    all.sort();
    all
}

#[test]
fn the_page_opens_with_the_current_patch_and_its_sections() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample_released();
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert_eq!(state.chosen.as_deref(), Some("4.10.0-LIVE.3"));
    assert_eq!(state.base.as_deref(), Some("4.9.0-LIVE.2"), "the version before");
    for word in ["s_cv_was_ist_neu", "s_cv_verglichen", "s_cv_uebersicht", "s_cv_gegenstaende", "s_cv_bauplaene"] {
        assert!(has(&nodes, &t(word)), "{word}");
    }
    assert!(has(&nodes, "FR-66"), "a card of the overview");
    assert!(!has(&nodes, "Example Pistol"), "blueprints are no part of the overview");
    let chip = place(&nodes, &format!("{} ", t("s_cv_bauplaene")));
    frame(&ctx, &mut state, click(chip));
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, "Example Pistol"), "{nodes:?}");
}

#[test]
fn the_showcase_compares_the_two_live_builds() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::showcase();
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert_eq!(state.chosen.as_deref(), Some("5.0.0-LIVE.13468618"));
    assert_eq!(state.base.as_deref(), Some("4.10.3-LIVE.13220821"));
    assert!(has(&nodes, "FR-66") && has(&nodes, "MPUV Cargo"), "{nodes:?}");
    let Shown::Ready(view) = &state.shown else { panic!("{:?}", state.shown) };
    let cards = view.sections.iter().flat_map(|s| &s.parts).flat_map(|p| &p.cards);
    let hold = cards.into_iter().find(|c| c.title == "MPUV Cargo").expect("the ship");
    let [line] = hold.lines.as_slice() else { panic!("{hold:?}") };
    assert_eq!(line.label, t("s_cv_w_fracht"));
    assert_eq!((line.old.as_str(), line.new.as_str()), ("2 SCU", "4 SCU"));
}

#[test]
fn the_search_looks_in_every_section() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample_released();
    state.search = "example pistol".into();
    frame(&ctx, &mut state, Vec::new());
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, "Example Pistol") && !has(&nodes, "Castra"), "{nodes:?}");
    state.search = "nothing of this".into();
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, &tf("s_pag_suche_nichts", &[("suche", Arg::from("nothing of this"))])));
}

#[test]
fn another_build_is_compared_at_once_and_nothing_is_written() {
    let _german = german();
    let ctx = context();
    let (paths, dir) = folder("freiwahl");
    keep_stands(&paths);
    // The kept comparison of the newest build with the one before it.
    let load = |b: &str| stands::load(&paths, "LIVE", b).unwrap();
    let comparison = versekit_core::stand_diff::compare(&load("4.9.0-LIVE.2222222"), &load("4.10.0-LIVE.3333333"));
    versekit_core::stand_diff::write_patch(&paths, &comparison).unwrap();
    let mut state = PatchChangesState::with_files(&paths);
    let nodes = settled(&ctx, &mut state);
    assert_eq!(state.base.as_deref(), Some("4.9.0-LIVE.2222222"));
    assert!(has(&nodes, "120") && has(&nodes, "100"), "{nodes:?}");
    let before = files(&dir);
    frame(&ctx, &mut state, click(combo(&nodes, &t("s_cv_verglichen"))));
    let nodes = frame(&ctx, &mut state, Vec::new());
    frame(&ctx, &mut state, click(place(&nodes, "4.8.0:")));
    let nodes = settled(&ctx, &mut state);
    assert_eq!(state.base.as_deref(), Some("4.8.0-LIVE.1111111"), "{nodes:?}");
    assert!(has(&nodes, "90"), "{nodes:?}");
    assert_eq!(files(&dir), before, "a comparison chosen by hand stays in memory");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn without_stands_the_list_of_changes_shows_and_nothing_else_can_be_chosen() {
    let _german = german();
    let ctx = context();
    let (paths, dir) = folder("erkul");
    keep(&paths, "4.10.0-LIVE.1", "ships");
    let mut state = PatchChangesState::with_files(&paths);
    let nodes = settled(&ctx, &mut state);
    assert!(state.bases("4.10.0-LIVE.1").is_empty());
    assert!(has(&nodes, "Thing"), "{nodes:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_comparison_that_cannot_be_read_says_so() {
    let _german = german();
    let ctx = context();
    let (paths, dir) = folder("unlesbar");
    keep(&paths, "4.10.0-LIVE.1", "ships");
    let mut state = PatchChangesState::with_files(&paths);
    settled(&ctx, &mut state);
    for (path, _) in files(&dir) {
        if path.to_string_lossy().contains("patch") {
            std::fs::write(path, "broken").unwrap();
        }
    }
    state.start();
    let nodes = settled(&ctx, &mut state);
    assert!(has(&nodes, &t("s_cv_unlesbar")), "{nodes:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_new_visit_builds_again_only_when_the_files_changed() {
    let _german = german();
    let ctx = context();
    let (paths, dir) = folder("wache");
    keep(&paths, "4.10.0-LIVE.1", "ships");
    let mut state = PatchChangesState::with_files(&paths);
    settled(&ctx, &mut state);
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
    frame(&ctx, &mut state, Vec::new());
    assert_eq!(state.builds(), built + 1, "another file: built again");
    assert_eq!(state.list().len(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn only_patches_after_the_first_visit_are_new_and_choosing_reads_them() {
    let _german = german();
    let ctx = context();
    let (paths, dir) = folder("gelesen");
    keep(&paths, "4.10.0-LIVE.1", "ships");
    let mut state = PatchChangesState::with_files(&paths);
    settled(&ctx, &mut state);
    assert_eq!(patch_changes::seen(&paths), None, "nothing kept before the source answered");
    state.offered = Some(Vec::new());
    state.build();
    assert_eq!(patch_changes::seen(&paths), Some(BTreeSet::from(["4.10.0-LIVE.1".to_string()])));
    keep(&paths, "4.11.0-LIVE.2", "weapons");
    elsewhere(&ctx);
    elsewhere(&ctx);
    let nodes = settled(&ctx, &mut state);
    assert_eq!(state.unread(), ["4.11.0-LIVE.2"]);
    frame(&ctx, &mut state, click(combo(&nodes, &t("s_cv_was_ist_neu"))));
    let nodes = frame(&ctx, &mut state, Vec::new());
    frame(&ctx, &mut state, click(place(&nodes, "4.11.0:")));
    settled(&ctx, &mut state);
    assert_eq!(state.chosen.as_deref(), Some("4.11.0-LIVE.2"));
    assert!(state.unread().is_empty());
    assert!(patch_changes::seen(&paths).is_some_and(|seen| seen.contains("4.11.0-LIVE.2")), "and kept");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_of_the_read_patches_that_cannot_be_read_loses_no_mark_and_resets_nothing() {
    let _german = german();
    let (paths, dir) = folder("sperre");
    keep(&paths, "4.10.0-LIVE.1", "ships");
    let marks = paths.app_file("patches-gelesen.json");
    std::fs::write(&marks, "broken").unwrap();
    let mut state = PatchChangesState::with_files(&paths);
    state.offered = Some(Vec::new());
    state.build();
    assert_eq!(std::fs::read_to_string(&marks).unwrap(), "broken");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_empty_collection_says_so() {
    let _german = german();
    let ctx = context();
    let (paths, dir) = folder("leer");
    let mut state = PatchChangesState::with_files(&paths);
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, &t("s_cv_leer")), "{nodes:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_streamer_mode_hides_the_comparison_of_a_test_channel() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample();
    assert!(state.choose_test_comparison());
    let nodes = frame(&ctx, &mut state, Vec::new());
    assert!(has(&nodes, "FR-66"), "{nodes:?}");
    streamer::set_thread_active(Some(true));
    let nodes = frame(&ctx, &mut state, Vec::new());
    streamer::set_thread_active(Some(false));
    assert!(has(&nodes, &t("s_pv_verborgen")) && !has(&nodes, "FR-66") && !has(&nodes, "PTU"), "{nodes:?}");
}

#[test]
fn the_language_switched_builds_the_cards_anew() {
    let _german = german();
    let ctx = context();
    let mut state = PatchChangesState::sample_released();
    assert!(has(&frame(&ctx, &mut state, Vec::new()), &t("s_cv_w_schild_hp")));
    let german = t("s_cv_w_schild_hp");
    set_thread_language(Choice::En);
    let english = t("s_cv_w_schild_hp");
    frame(&ctx, &mut state, Vec::new());
    let nodes = frame(&ctx, &mut state, Vec::new());
    set_thread_language(Choice::De);
    assert!(has(&nodes, &english) && !has(&nodes, &german), "{nodes:?}");
}

/// Draws one piece of the page in a frame `width` wide; the text and place of every node.
fn drawn(width: f32, mut draw: impl FnMut(&mut egui::Ui)) -> Vec<(String, egui::Rect)> {
    let ctx = context();
    let mut nodes = Vec::new();
    for _ in 0..2 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 2000.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| draw(ui));
        output.textures_delta.clear();
        let Some(update) = output.platform_output.accesskit_update else { continue };
        nodes = update
            .nodes
            .iter()
            // The text runs inside a label lie within it.
            .filter(|(_, n)| n.role() != Role::TextRun)
            .filter_map(|(_, n)| {
                let text = n.label().or(n.value())?.to_owned();
                let b = n.bounds()?;
                let rect = egui::Rect::from_min_max(
                    egui::pos2(b.x0 as f32, b.y0 as f32),
                    egui::pos2(b.x1 as f32, b.y1 as f32),
                );
                Some((text, rect))
            })
            .collect();
    }
    nodes
}

#[test]
fn the_names_of_a_list_never_lie_over_each_other() {
    let _german = german();
    let scheme = versekit_core::theme::current();
    let long = ["Armour", "Core", "Desert", "Camo"].join("\u{20}");
    let names = (0..30).map(|i| format!("{long}\u{20}{i}")).collect();
    let list = NameList { label: tf("s_cv_neu_n", &[("n", Arg::from(30usize))]), names, shown: 6 };
    for width in [240.0, 300.0, 370.0, 450.0, 520.0] {
        let nodes = drawn(width, |ui| {
            name_list(ui, scheme, SectionId::Items, &list, "k", "", &mut BTreeSet::new());
        });
        assert!(nodes.len() > 7, "{nodes:?}");
        for (i, (text, rect)) in nodes.iter().enumerate() {
            for (other, next) in &nodes[i + 1..] {
                let shared = rect.shrink(1.0).intersect(next.shrink(1.0));
                assert!(!shared.is_positive(), "at {width}: '{text}' lies over '{other}'");
            }
        }
    }
}

/// The page's cards of a made comparison under a search.
fn searched(view: &View, search: &str) -> Vec<String> {
    let scheme = versekit_core::theme::current();
    drawn(900.0, |ui| sections(ui, scheme, view, None, search, &mut BTreeSet::new()))
        .into_iter()
        .map(|(text, _)| text)
        .collect()
}

fn two_parts() -> View {
    let part = |title: &str, card: &str| Part {
        title: title.into(),
        cards: vec![versekit_core::change_view::Card { title: card.into(), ..Default::default() }],
        shown: 4,
        ..Default::default()
    };
    View {
        sections: vec![Section {
            id: SectionId::Items,
            title: t("s_cv_gegenstaende"),
            counts: String::new(),
            total: 2,
            parts: vec![part("Schilde", "Alpha"), part("Raketen", "Beta")],
        }],
    }
}

#[test]
fn a_search_leaves_no_heading_without_a_match() {
    let _german = german();
    let texts = searched(&two_parts(), "alpha");
    assert!(texts.iter().any(|t| t == "Schilde") && texts.iter().any(|t| t == "Alpha"), "{texts:?}");
    assert!(!texts.iter().any(|t| t == "Raketen"), "{texts:?}");
}

#[test]
fn a_search_without_a_match_names_what_was_typed() {
    let _german = german();
    let texts = searched(&two_parts(), "  HerMes ");
    let said = tf("s_pag_suche_nichts", &[("suche", Arg::from("HerMes"))]);
    assert!(texts.contains(&said), "{texts:?}");
}

/// Draws one card `width` wide.
fn card_drawn(
    width: f32,
    card: &versekit_core::change_view::Card,
    open: &mut BTreeSet<String>,
) -> Vec<(String, egui::Rect)> {
    let scheme = versekit_core::theme::current();
    drawn(width, |ui| one_card(ui, scheme, SectionId::Blueprints, card, "k", "", open))
}

#[test]
fn a_card_with_many_lines_shows_eight_and_opens_the_rest() {
    let _german = german();
    let line = |i| versekit_core::change_view::Line { label: format!("plan-{i}"), ..Default::default() };
    let card = versekit_core::change_view::Card {
        title: "Waffen".into(),
        lines: (0..36).map(line).collect(),
        shown_lines: 8,
        ..Default::default()
    };
    let mut open = BTreeSet::new();
    let shown = |nodes: &[(String, egui::Rect)]| nodes.iter().filter(|(t, _)| t.starts_with("plan-")).count();
    let nodes = card_drawn(400.0, &card, &mut open);
    assert_eq!(shown(&nodes), 8, "{nodes:?}");
    let more = tf("s_cv_mehr_zeilen", &[("n", Arg::from(28usize))]);
    assert!(nodes.iter().any(|(t, _)| *t == more), "{nodes:?}");
    open.insert("k-Waffen".into());
    let nodes = card_drawn(400.0, &card, &mut open);
    assert_eq!(shown(&nodes), 36, "{nodes:?}");
}

#[test]
fn the_label_beside_a_long_value_keeps_one_line_in_english() {
    let _german = german();
    set_thread_language(Choice::En);
    let line = |key: &str| versekit_core::change_view::Line {
        label: t(key),
        new: "1,000 (Contractor)".into(),
        wrap: true,
        ..Default::default()
    };
    let card = versekit_core::change_view::Card {
        title: "Contract".into(),
        lines: vec![line("s_cv_vorher_ab"), line("s_cv_jetzt_ab")],
        ..Default::default()
    };
    let nodes = card_drawn(370.0, &card, &mut BTreeSet::new());
    let labels = [t("s_cv_vorher_ab"), t("s_cv_jetzt_ab")];
    set_thread_language(Choice::De);
    let height = |text: &str| nodes.iter().find(|(t, _)| t == text).map(|(_, r)| r.height()).expect("the label");
    let one = height("Contract");
    for label in &labels {
        assert!(height(label) < one * 1.5, "'{label}' wraps: {nodes:?}");
    }
}

#[test]
fn no_single_card_is_left_behind_the_button() {
    for columns in 1..=4 {
        for all in 1..30 {
            let shown = open_count(all, 4, columns);
            assert_ne!(all - shown, 1, "{all} cards in {columns} columns");
            assert!(shown == all || shown.is_multiple_of(columns), "{all} cards in {columns} columns: {shown}");
        }
    }
}

#[test]
fn every_symbol_of_the_page_exists() {
    for name in ["chevron-down", "chevron-right"] {
        assert!(crate::icons::image(name, versekit_core::theme::current().accent, 14.0).is_some(), "{name}");
    }
}
