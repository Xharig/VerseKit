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

//! What the mining data say is the same in every display: the page Mining, the table of the signatures, the
//! overlay, the farm list and the stock.

use egui::{Rect, vec2};
use versekit_core::language::{Choice, set_thread_language};
use versekit_core::signature_window;

use super::*;

fn mining() -> MiningData {
    MiningData::of(
        &jsonio::loads(
            r#"{"format": 1, "elemente": {
                "q": {"name": "Quantainium", "scanSignature": 3170, "rarity": "legendary"},
                "f": {"name": "Fifthite", "scanSignature": 3170, "rarity": "legendary"},
                "t": {"name": "Taranite", "scanSignature": 6340, "rarity": "uncommon"},
                "o": {"name": "Fourthite", "scanSignature": 6340, "rarity": "uncommon"},
                "n": {"name": "Nearite", "scanSignature": 6342, "rarity": "uncommon"}},
              "locations": [
                {"locationName": "Solo", "system": "Stanton", "groups": [
                  {"groupName": "SpaceShip_Mineables", "deposits": [{"compositionGuid": "c", "relativeProbability": 1}]}]},
                {"locationName": "Cave", "system": "Stanton", "groups": [
                  {"groupName": "FPS_Mineables", "deposits": [{"compositionGuid": "h", "relativeProbability": 1}]}]}],
              "compositions": {
                "c": {"parts": [{"elementName": "Taranite", "probability": 1, "minPercent": 100, "maxPercent": 100}]},
                "h": {"parts": [{"elementName": "Hadanite", "probability": 1, "minPercent": 100, "maxPercent": 100}]}}}"#,
        )
        .unwrap_or(Value::Null),
    )
}

/// The texts of one drawing of the page, in the order they are painted.
fn shown(state: &mut MiningState) -> Vec<String> {
    drawn(state, |ui, scheme, state| {
        show_page(ui, scheme, state);
    })
}

/// The texts of the table of the signatures for `state`.
fn table_shown(state: &mut MiningState) -> Vec<String> {
    drawn(state, signature_table::show)
}

fn drawn(state: &mut MiningState, add: impl Fn(&mut Ui, &Scheme, &mut MiningState)) -> Vec<String> {
    fn collect(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
        match shape {
            egui::epaint::Shape::Text(text) => out.push(text.galley.text().to_string()),
            egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, out)),
            _ => {}
        }
    }
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let scheme = versekit_core::theme::current();
    let mut texts = Vec::new();
    for _ in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1000.0, 3000.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            crate::layout::page(ui, scheme, "one-source", |ui| add(ui, scheme, state));
        });
        output.textures_delta.clear();
        texts.clear();
        output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut texts));
    }
    texts
}

fn state() -> MiningState {
    MiningState { mining: mining(), ..MiningState::default() }
}

/// The names of the ores among `texts` that the calculator of the signature lists, in order.
fn calculator(value: &str) -> Vec<String> {
    let mut state = MiningState { signature: value.to_string(), ..state() };
    let texts = shown(&mut state);
    let names = ["Fifthite", "Fourthite", "Nearite", "Quantainium", "Taranite"];
    texts
        .iter()
        .filter(|text| text.contains('×'))
        .filter_map(|text| names.iter().find(|name| text.contains(**name)))
        .map(|name| name.to_string())
        .collect()
}

/// The names the table of the signatures lists as fitting, in order.
fn table(value: &str) -> Vec<String> {
    let mut state = state();
    state.table.search = value.to_string();
    let texts = table_shown(&mut state);
    let start = t("s_bg_tab_passt").split("{0}").next().unwrap_or_default().to_string();
    let names = ["Fifthite", "Fourthite", "Nearite", "Quantainium", "Taranite"];
    texts
        .iter()
        .filter(|text| text.starts_with(&start))
        .filter_map(|text| names.iter().find(|name| text.contains(**name)))
        .map(|name| name.to_string())
        .collect()
}

#[test]
fn the_same_value_names_the_same_ores_on_the_page_in_the_table_and_in_the_overlay() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let data = mining();
    // 6,340 hits four ores exactly; the one at 6,342 lies near and is left out everywhere.
    let exact = ["Fifthite", "Fourthite", "Quantainium", "Taranite"];
    assert_eq!(calculator("6340"), exact);
    assert_eq!(table("6340"), exact);
    assert_eq!(signature_window::materials(6340, &data), exact[..3]);
    let overlay = signature_window::describe(6340, &data).material;
    assert!(overlay.ends_with(&tf("s_sg_mehr", &[("n", Arg::from(1))])), "{overlay}");
    assert!(!overlay.contains("Nearite"), "{overlay}");
    // 6,343 hits nothing exactly: all within reach, the nearest first, the same in all three.
    let near = ["Nearite", "Fifthite", "Fourthite", "Quantainium", "Taranite"];
    assert_eq!(calculator("6343"), near);
    assert_eq!(table("6343"), near);
    assert_eq!(signature_window::materials(6343, &data), near[..3]);
}

#[test]
fn a_signature_value_is_written_the_same_way_everywhere() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    assert_eq!(signature_window::describe(6340, &mining()).number, "6.340");
    let mut series = MiningState { signature: "taranite".to_string(), ..state() };
    let texts = shown(&mut series);
    assert!(texts.iter().any(|text| text.contains("6.340")), "{texts:?}");
    assert!(table_shown(&mut state()).contains(&"6.340".to_string()));
}

#[test]
fn a_name_is_found_by_the_data_name_and_by_the_shown_name() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let hand = t("s_bg_art_fps");
    for typed in ["fps", "handabbau"] {
        let found: Vec<String> = mining().signatures_of(typed).into_iter().map(|(name, _, _)| name).collect();
        assert_eq!(found, ["fps"], "{typed}");
        let mut calculator = MiningState { signature: typed.to_string(), ..state() };
        assert!(shown(&mut calculator).contains(&hand), "{typed}");
        let mut table = state();
        table.table.search = typed.to_string();
        let texts = table_shown(&mut table);
        assert!(texts.contains(&hand) && !texts.contains(&t("s_he_nichts")), "{typed}: {texts:?}");
    }
}

#[test]
fn a_way_of_mining_has_one_name_everywhere() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let data = mining();
    let hand = t("s_bg_art_fps");
    assert_eq!(crate::stock_page::mining_text(&data, "Hadanite"), hand);
    assert!(signature_window::describe(3000, &data).material.contains(&format!("1× {hand}")));
    // The filter, the place and the group of the table.
    let mut page = MiningState { search: "Hadanite".to_string(), open: Some("erz:Hadanite".to_string()), ..state() };
    let texts = shown(&mut page);
    assert!(texts.iter().any(|text| text.contains(&hand)), "{texts:?}");
    assert!(table_shown(&mut state()).contains(&hand));
}

/// Three refineries: two share the best bonus of gold, one of them is a gateway; one material is written
/// differently by the two profiles that name it.
fn refineries() -> MiningData {
    MiningData::of(
        &jsonio::loads(
            r#"{"format": 1,
              "refineries": [
                {"name": "ARC-L1 Wide Forest Station", "system": "Stanton", "profileId": "a"},
                {"name": "Pyro Gateway", "system": "Nyx", "profileId": "b"},
                {"name": "Checkmate", "system": "Pyro", "profileId": "c"}],
              "refineryProfiles": {
                "a": {"Gold (Ore)": 7}, "b": {"Gold": 7}, "c": {"Gold (Ore)": 2}},
              "locations": [{"locationName": "Daymar", "system": "Stanton", "groups": [
                {"groupName": "SpaceShip_Mineables", "deposits": [{"compositionGuid": "g"}]}]}],
              "compositions": {"g": {"parts": [
                {"elementName": "Gold (Ore)", "probability": 1, "minPercent": 10, "maxPercent": 30}]}}}"#,
        )
        .unwrap_or(Value::Null),
    )
}

#[test]
fn the_best_refinery_has_one_name_and_one_value_in_the_table_and_below_the_ore() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let data = refineries();
    let (columns, rows) = refining::matrix(&data);
    assert_eq!(rows.len(), 1, "one row for one material: {rows:?}");
    let best: Vec<(String, i64)> = columns
        .iter()
        .enumerate()
        .filter(|(at, _)| rows[0].is_best(*at))
        .map(|(at, column)| (crate::refineries_page::short_name(column), rows[0].values[at]))
        .collect();
    let mut names: Vec<&str> = best.iter().map(|(name, _)| name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["ARC-L1", "Pyro-Gate"]);
    assert!(best.iter().all(|(_, value)| *value == 7));
    let mut page = MiningState {
        mining: data,
        search: "Gold".to_string(),
        open: Some("erz:Gold (Ore)".to_string()),
        ..MiningState::default()
    };
    let title = tf(
        "s_bg_raff_klappe_beste",
        &[("0", Arg::from(t("s_bg_raff_kopf"))), ("1", Arg::from("Pyro-Gate, ARC-L1")), ("2", Arg::from(7.0))],
    );
    let texts = shown(&mut page);
    assert!(texts.contains(&title), "{title}: {texts:?}");
}

#[test]
fn the_only_ore_of_a_place_is_called_so_on_the_page_and_in_the_farm_list() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let only = t("s_bg_einziges");
    let mut page = MiningState { search: "Taranite".to_string(), open: Some("erz:Taranite".to_string()), ..state() };
    let texts = shown(&mut page);
    assert!(texts.iter().any(|text| text.contains(&only)), "{texts:?}");
    let found = versekit_gamedata::farm::locations(&["Taranite".to_string()], &mining());
    let line = crate::farm_page::spots_text(&found.per_ore["Taranite"]);
    assert_eq!(line, format!("Solo (Stanton) {only}"));
}
