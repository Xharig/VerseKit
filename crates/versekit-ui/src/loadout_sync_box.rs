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

//! The loadouts part of the hangar card of the connection page: the preview of the first sync, the
//! questions, and what stays here. The sync itself is in `versekit_core::basetool::loadout_area`.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

use egui::{RichText, Ui};
use versekit_core::basetool::loadout_area::{self, BuildHook, NameHook, RecipeHook, STATE};
use versekit_core::basetool::loadout_sync::{Answer, Ask, Seen};
use versekit_core::basetool::sync::Change;
use versekit_core::jsonio::{Map, Value};
use versekit_core::language::{Arg, t, tf};
use versekit_core::theme::Scheme;
use versekit_gamedata::values::GameValues;
use versekit_gamedata::values_store;

use crate::color;
use crate::widgets::{self, ButtonKind};

/// What a button of the part asks for.
pub enum LoadoutAct {
    /// The member agrees to the preview of the first sync, as it was shown.
    Approve(Value),
    /// The answer to a question, with what the question was about.
    Answer(String, Answer, Seen),
}

impl LoadoutAct {
    /// The change of the sync state the button stands for.
    pub fn change(self) -> Change {
        match self {
            Self::Approve(shown) => Arc::new(move |state: &mut Map| loadout_area::approve(state, &shown)),
            Self::Answer(id, answer, seen) => {
                Arc::new(move |state: &mut Map| loadout_area::answer(state, &id, answer, &seen))
            }
        }
    }
}

/// The hooks of the sync into the values read from the game files, loaded when first asked for and again
/// when the file changed.
pub fn hooks(cache_file: String) -> (RecipeHook, BuildHook, NameHook) {
    type Held = Option<(Option<SystemTime>, Option<Arc<GameValues>>)>;
    let held: Arc<Mutex<Held>> = Arc::default();
    let values = move || {
        let stamp = std::fs::metadata(&cache_file).and_then(|m| m.modified()).ok();
        let mut held = held.lock().unwrap_or_else(PoisonError::into_inner);
        if held.as_ref().is_none_or(|(at, _)| *at != stamp) {
            *held = Some((stamp, values_store::kept(&cache_file).map(Arc::new)));
        }
        held.as_ref().and_then(|(_, values)| values.clone())
    };
    let values = Arc::new(values);
    let (for_recipes, for_build) = (values.clone(), values.clone());
    let build: BuildHook = Arc::new(move || for_build()?.build.clone());
    let recipes: RecipeHook = Arc::new(move |key: &str| {
        let values = for_recipes()?;
        let recipe = values.recipe(key).or_else(|| {
            values.recipes.iter().find(|r| r.product.as_deref().is_some_and(|p| p.eq_ignore_ascii_case(key)))
        })?;
        recipe.tiers.first().map(|tier| crate::equipment_box::recipe_slots(&tier.slots))
    });
    let names: NameHook = Arc::new(move |guid: &str| {
        let item = values().and_then(|v| v.items.get(&guid.to_lowercase()).and_then(|i| i.name.clone()));
        item.unwrap_or_else(|| guid.to_string())
    });
    (recipes, build, names)
}

fn word<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn lines(area: &Map, key: &str) -> Vec<Value> {
    match area.iter().find(|(k, _)| k == key) {
        Some((_, Value::Array(items))) => items.clone(),
        _ => Vec::new(),
    }
}

fn entries<'a>(item: &'a Value, key: &str) -> &'a [Value] {
    match item.get(key) {
        Some(Value::Array(entries)) => entries,
        _ => &[],
    }
}

/// The quality of one ingredient, in the preview or on both sides of a question.
fn quality_line(key: &str, item: &Value) -> String {
    let number = |key: &str| match item.get(key) {
        Some(Value::Int(number)) => number.to_string(),
        _ => t("s_btv_ausst_wert_unbekannt"),
    };
    let args = [
        ("platz", Arg::from(crate::equipment_box::plain_port(word(item, "slot")))),
        ("zutat", Arg::from(word(item, "ingredient"))),
        ("wert", Arg::from(number("value"))),
        ("hier", Arg::from(number("here"))),
        ("dort", Arg::from(number("there"))),
    ];
    tf(key, &args)
}

fn small(ui: &mut Ui, text: &str, tone: versekit_core::theme::Color) {
    widgets::reading(ui, RichText::new(text).small().color(color(tone)));
}

fn line(key: &str, item: &Value) -> String {
    let args = [("schiff", Arg::from(word(item, "ship"))), ("name", Arg::from(word(item, "name")))];
    tf(key, &args)
}

/// The buttons that answer a question: what each says and what it sends.
fn answers(ask: Ask) -> &'static [(&'static str, Answer)] {
    match ask {
        Ask::Differs | Ask::Moved => &[("s_btv_ausst_meine", Answer::Mine), ("s_btv_ausst_fremde", Answer::Theirs)],
        Ask::RemovedThere => &[
            ("s_btv_ausst_hier_loeschen", Answer::Remove),
            ("s_btv_ausst_hier_behalten", Answer::Keep),
            ("s_btv_ausst_wieder", Answer::Again),
        ],
        Ask::RemovedHere => &[
            ("s_btv_ausst_dort_loeschen", Answer::Remove),
            ("s_btv_ausst_dort_behalten", Answer::Keep),
            ("s_btv_ausst_zurueck", Answer::Theirs),
        ],
        Ask::RemovedElsewhere => {
            &[("s_btv_ausst_trotzdem", Answer::Again), ("s_btv_ausst_hier_behalten", Answer::Keep)]
        }
    }
}

/// Draws the part from the state of the area; `None` while no pass has run.
pub fn show(ui: &mut Ui, scheme: &Scheme, state: &Map, out: &mut Vec<LoadoutAct>) {
    let Some(Value::Object(area)) = state.iter().find(|(k, _)| k == STATE).map(|(_, v)| v) else { return };
    let preview = lines(area, "preview");
    if area.iter().any(|(k, _)| k == "preview") {
        if area.iter().any(|(k, _)| k == "preview_changed") {
            small(ui, &t("s_btv_ausst_vorschau_neu"), scheme.yellow);
        }
        small(ui, &t("s_btv_ausst_vorschau"), scheme.yellow);
        for item in &preview {
            let key = match word(item, "what") {
                "link" => "s_btv_ausst_wird_verknuepft",
                "create" => "s_btv_ausst_wird_angelegt",
                _ => "s_btv_ausst_wird_uebernommen",
            };
            small(ui, &line(key, item), scheme.fg);
            for quality in entries(item, "qualities") {
                small(ui, &quality_line("s_btv_ausst_vorschau_qualitaet", quality), scheme.sub);
            }
        }
        if preview.is_empty() {
            small(ui, &t("s_btv_ausst_vorschau_leer"), scheme.sub);
        }
        let start = t("s_btv_ausst_start");
        if ui.add(widgets::Button::new(&start, ButtonKind::Strong, scheme).icon("arrow-left-right")).clicked() {
            out.push(LoadoutAct::Approve(Value::Array(preview.clone())));
        }
    }
    let answered: Vec<String> = match area.iter().find(|(k, _)| k == "answers") {
        Some((_, Value::Object(answers))) => answers.iter().map(|(k, _)| k.clone()).collect(),
        _ => Vec::new(),
    };
    for question in lines(area, "questions") {
        let id = word(&question, "id").to_string();
        let Some(ask) = Ask::parse(word(&question, "ask")) else { continue };
        ui.add_space(4.0);
        let key = match ask {
            Ask::Differs => "s_btv_ausst_frage_anders",
            Ask::RemovedThere => "s_btv_ausst_frage_dort_weg",
            Ask::RemovedHere => "s_btv_ausst_frage_hier_weg",
            Ask::RemovedElsewhere => "s_btv_ausst_frage_geloescht",
            Ask::Moved => "s_btv_ausst_frage_versetzt",
        };
        small(ui, &line(key, &question), scheme.yellow);
        for detail in entries(&question, "details") {
            small(ui, &quality_line("s_btv_ausst_frage_werte", detail), scheme.sub);
        }
        // While the preview is open nothing can be answered: the first sync has not happened yet.
        if !preview.is_empty() {
            continue;
        }
        if answered.contains(&id) {
            small(ui, &t("s_btv_vorgemerkt"), scheme.sub);
            continue;
        }
        ui.horizontal_wrapped(|row| {
            let only_mine = question.get("only_mine") == Some(&Value::Bool(true));
            for (label, answer) in answers(ask).iter().filter(|(_, a)| !only_mine || *a == Answer::Mine) {
                let label = t(label);
                if row.add(widgets::Button::new(&label, ButtonKind::Normal, scheme)).clicked() {
                    let seen = loadout_area::seen_of(&question);
                    out.push(LoadoutAct::Answer(id.clone(), *answer, seen));
                }
            }
        });
    }
    for item in lines(area, "skipped") {
        let key = match word(&item, "why") {
            "name_too_long" => "s_btv_ausst_name_lang",
            "name_twice" => "s_btv_ausst_name_doppelt",
            "too_many" => "s_btv_ausst_zu_viele",
            "dormant" => "s_btv_ausst_ruht",
            _ => "s_btv_ausst_teil_unbekannt",
        };
        small(ui, &line(key, &item), scheme.yellow);
    }
    let local = lines(area, "local_only");
    if !local.is_empty() {
        ui.add_space(4.0);
    }
    for item in local {
        let key = stays_key(word(&item, "why"));
        let args = [
            ("schiff", Arg::from(word(&item, "ship"))),
            ("name", Arg::from(word(&item, "name"))),
            ("platz", Arg::from(crate::equipment_box::plain_port(word(&item, "slot")))),
        ];
        small(ui, &tf(key, &args), scheme.sub);
    }
}

/// The text that says why a slot stays as it is.
fn stays_key(why: &str) -> &'static str {
    match why {
        "unplaced" => "s_btv_ausst_qualitaet_hier",
        "build" => "s_btv_ausst_qualitaet_stand",
        "ingredient" => "s_btv_ausst_qualitaet_zutat",
        "old" => "s_btv_ausst_qualitaet_alt",
        "choice" => "s_btv_ausst_qualitaet_auswahl",
        _ => "s_btv_ausst_nur_hier",
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use versekit_core::language::{Choice, set_thread_language};

    use super::*;

    #[test]
    fn every_reason_has_a_text_of_its_own() {
        use versekit_core::basetool::loadout_sync::Why;
        let reasons = [Why::NoRecipe, Why::Build, Why::Ingredient, Why::Old].map(Why::as_str);
        let keys: std::collections::BTreeSet<&str> =
            reasons.into_iter().chain(["choice", "local_only"]).map(stays_key).collect();
        assert_eq!(keys.len(), 6, "{keys:?}");
    }

    #[test]
    fn the_button_of_the_preview_approves_the_first_sync() {
        set_thread_language(Choice::De);
        let state: Map =
            vec![(STATE.to_string(), Value::Object(vec![("preview".to_string(), Value::Array(Vec::new()))]))];
        let mut installed = false;
        let mut harness = Harness::builder().build_ui_state(
            move |ui, pressed: &mut usize| {
                if !installed {
                    crate::install(ui.ctx());
                    installed = true;
                    return;
                }
                let mut out = Vec::new();
                show(ui, versekit_core::theme::current(), &state, &mut out);
                *pressed += out.iter().filter(|act| matches!(act, LoadoutAct::Approve(_))).count();
            },
            0,
        );
        harness.run();
        harness.get_by_label(&t("s_btv_ausst_start")).click();
        harness.run();
        assert_eq!(*harness.state(), 1);
    }

    /// A question about moved ingredients shows each with both values, the preview each with its value.
    #[test]
    fn the_ingredients_stand_with_their_values() {
        set_thread_language(Choice::De);
        let object = |fields: &[(&str, Value)]| {
            Value::Object(fields.iter().map(|(k, v)| ((*k).to_string(), v.clone())).collect::<Map>())
        };
        let place = [("slot", Value::str("hardpoint_gun")), ("ingredient", Value::str("Frame"))];
        let detail = object(&[&place[..], &[("here", Value::int(800)), ("there", Value::Null)]].concat());
        let question = object(&[
            ("id", Value::str("a")),
            ("ask", Value::str("moved")),
            ("details", Value::Array(vec![detail])),
            ("only_mine", Value::Bool(true)),
        ]);
        let quality = object(&[&place[..], &[("value", Value::int(640))]].concat());
        let take = object(&[("what", Value::str("take")), ("qualities", Value::Array(vec![quality]))]);
        for (area, shown, buttons) in [
            (object(&[("questions", Value::Array(vec![question]))]), "Frame: hier 800, im Basetool unbekannt", 1),
            (object(&[("preview", Value::Array(vec![take]))]), "Frame: 640", 0),
        ] {
            let state: Map = vec![(STATE.to_string(), area)];
            let mut installed = false;
            let mut harness = Harness::builder().build_ui(move |ui| {
                if !installed {
                    crate::install(ui.ctx());
                    installed = true;
                    return;
                }
                show(ui, versekit_core::theme::current(), &state, &mut Vec::new());
            });
            harness.run();
            assert_eq!(harness.query_all_by_label_contains(shown).count(), 1, "{shown}");
            assert_eq!(harness.query_all_by_label(&t("s_btv_ausst_meine")).count(), buttons, "{shown}");
            assert_eq!(harness.query_all_by_label(&t("s_btv_ausst_fremde")).count(), 0, "{shown}");
        }
    }

    #[test]
    fn a_slot_is_named_as_the_equipment_page_names_it_and_a_new_preview_is_said() {
        set_thread_language(Choice::De);
        let text = |v: &str| Value::str(v);
        let line = Value::Object(vec![
            ("why".to_string(), text("local_only")),
            ("ship".to_string(), text("Avenger Titan")),
            ("name".to_string(), text("Kampf")),
            ("slot".to_string(), text("hardpoint_remote_turret")),
        ]);
        let area = Value::Object(vec![
            ("preview".to_string(), Value::Array(Vec::new())),
            ("preview_changed".to_string(), Value::Bool(true)),
            ("local_only".to_string(), Value::Array(vec![line])),
        ]);
        let state: Map = vec![(STATE.to_string(), area)];
        let mut installed = false;
        let mut harness = Harness::builder().build_ui(move |ui| {
            if !installed {
                crate::install(ui.ctx());
                installed = true;
                return;
            }
            show(ui, versekit_core::theme::current(), &state, &mut Vec::new());
        });
        harness.run();
        let shown = |part: &str| harness.query_all_by_label_contains(part).count();
        assert_eq!(shown("remote turret"), 1);
        assert_eq!(shown("hardpoint_"), 0);
        assert_eq!(shown(&t("s_btv_ausst_vorschau_neu")), 1);
    }
}
