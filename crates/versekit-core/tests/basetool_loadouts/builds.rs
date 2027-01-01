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

//! The qualities of built parts across game patches: a quality never lands at another ingredient, whichever side
//! has the new recipe first.

use std::sync::Mutex;

use super::*;

const OLD: &str = "4.10.2-live.100";
/// The same build as the Basetool writes it.
const OLD_THERE: &str = "4.10.2-LIVE.100";
const NEW: &str = "4.11.0-live.200";

/// The game installation: its build and the ingredients of the one recipe, in order.
#[derive(Clone)]
struct Game {
    build: Option<String>,
    recipe: Vec<RecipeSlot>,
}

fn ingredients(names: &[&str]) -> Vec<RecipeSlot> {
    (0..)
        .zip(names)
        .map(|(index, name)| RecipeSlot {
            name: (*name).to_string(),
            positions: vec![at(index)],
            ..RecipeSlot::default()
        })
        .collect()
}

fn at(index: u32) -> Position {
    Position::mandatory(0).child(index)
}

struct Patched {
    b: Bench,
    game: Arc<Mutex<Game>>,
}

impl std::ops::Deref for Patched {
    type Target = Bench;
    fn deref(&self) -> &Bench {
        &self.b
    }
}

fn patched(name: &str) -> Patched {
    let game = Arc::new(Mutex::new(Game { build: Some(OLD.into()), recipe: ingredients(&["Frame", "Barrel"]) }));
    let (for_recipes, for_build) = (game.clone(), game.clone());
    let recipes: RecipeHook =
        Arc::new(move |key: &str| (key == "bp-gun").then(|| for_recipes.lock().expect("game").recipe.clone()));
    let build: BuildHook = Arc::new(move || for_build.lock().expect("game").build.clone());
    let b = bench_at(name, Some(recipes), Some(build), RIGHTS);
    b.double.set_build(Some(OLD_THERE));
    Patched { b, game }
}

impl Patched {
    /// The game here is patched: the build and the order of the ingredients.
    fn patch_here(&self, build: &str, names: &[&str]) {
        *self.game.lock().expect("game") = Game { build: Some(build.into()), recipe: ingredients(names) };
    }

    /// Both sides at the new build, the ingredients in another order.
    fn patch_both(&self) {
        self.patch_here(NEW, &["Barrel", "Frame"]);
        self.double.set_build(Some(NEW));
    }

    fn loadout_id(&self) -> String {
        word(&Value::Object(self.double.loadouts()[0].clone()), "loadoutId")
    }

    /// The member writes the slots over there.
    fn change_there(&self, slots: &[Value]) {
        self.double.change_loadout(&self.loadout_id(), "slots", Value::Array(slots.to_vec()));
    }

    /// `(index, quality)` of the gun over there.
    fn there(&self) -> Vec<(u32, u16)> {
        let entry = Value::Object(self.double.loadouts()[0].clone());
        let json: serde_json::Value =
            serde_json::from_str(&versekit_core::jsonio::dumps(&entry, None, false)).expect("json");
        let slots = json["slots"].as_array().cloned().unwrap_or_default();
        let gun = slots.iter().find(|s| s["slot"] == "hardpoint_Gun").cloned().unwrap_or_default();
        gun["qualities"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .map(|q| {
                let index = q["position"]["slotPath"][1]["index"].as_u64().expect("an index");
                (u32::try_from(index).expect("small"), u16::try_from(q["quality"].as_u64().expect("q")).expect("q"))
            })
            .collect()
    }

    /// The quality of an ingredient here, as the page shows it.
    fn here(&self, ingredient: &str) -> u16 {
        let recipe = self.game.lock().expect("game").recipe.clone();
        let slot = recipe.iter().find(|s| s.name == ingredient).expect("an ingredient");
        self.equipment("Kampf").slot("hardpoint_gun").expect("the gun").quality_of(slot)
    }

    /// The member sets the quality of an ingredient here.
    fn set_here(&self, ingredient: &str, value: u16) {
        let recipe = self.game.lock().expect("game").recipe.clone();
        let slot = recipe.iter().find(|s| s.name == ingredient).expect("an ingredient");
        let path = self.paths.app_file(hangar::FILE);
        let mut data = hangar::load(&path);
        hangar::edit_ships(&mut data, |ships| {
            equipment::set_quality(&mut ships[0], &["hardpoint_gun".to_string()], slot, value, &[])
        });
        assert!(hangar::save(&path, &mut data));
    }

    /// What is asked.
    fn asked(&self) -> Vec<String> {
        self.questions().into_iter().map(|q| q.1).collect()
    }

    /// The state file as an earlier version left it.
    fn edit_state(&self, change: impl Fn(&str) -> String) {
        for file in std::fs::read_dir(self.paths.app_file("")).expect("the data folder").flatten() {
            if file.file_name().to_string_lossy().starts_with("basetool-") {
                let text = std::fs::read_to_string(file.path()).expect("the state");
                let changed = change(&text);
                assert_ne!(text, changed);
                std::fs::write(file.path(), changed).expect("written");
            }
        }
    }

    fn why(&self) -> Vec<(String, String)> {
        self.lines("local_only").iter().map(|l| (word(l, "why"), word(l, "slot"))).collect()
    }
}

fn reason(why: &str) -> Vec<(String, String)> {
    vec![(why.to_string(), "hardpoint_gun".to_string())]
}

/// The gun here, built, with these qualities by name.
fn built_gun(qualities: &str) -> String {
    format!(
        r#"{{"portPath":"hardpoint_gun","itemGuid":"gun-new","acquisition":"crafted","blueprintGuid":"bp-gun"{qualities}}}"#
    )
}

/// The gun over there, built, with `(index, quality)`.
fn gun_there(qualities: &[(u32, u16)]) -> Value {
    let list: Vec<serde_json::Value> =
        qualities.iter().map(|(i, q)| serde_json::json!({"position": at(*i).to_json(), "quality": q})).collect();
    let slot = serde_json::json!({"slot": "hardpoint_Gun", "itemBt": "bt-gun-new", "acquisition": "CRAFTED",
        "blueprintGuid": "bp-gun", "qualities": list});
    versekit_core::jsonio::loads(&slot.to_string()).expect("json")
}

fn shield_there(bt: &str) -> Value {
    let slot = serde_json::json!({"slot": "hardpoint_Shield", "itemBt": bt, "acquisition": "PURCHASED"});
    versekit_core::jsonio::loads(&slot.to_string()).expect("json")
}

/// The same equipment on both sides: the frame at 800.
fn shared(name: &str) -> Patched {
    let p = patched(name);
    p.ship(&[equipment_json("Kampf", true, &[built_gun(r#","quality":{"Frame":800}"#)])]);
    p.first_sync();
    assert_eq!(p.there(), [(0, 800)]);
    assert!(p.why().is_empty() && p.questions().is_empty(), "{:?} {:?}", p.why(), p.questions());
    p
}

/// The frame moved to the second place of the recipe. Over there the old place stands: it may also have been saved so
/// on purpose, so the member is asked and nothing goes out before the yes.
#[test]
fn a_moved_ingredient_is_asked_about_and_nothing_is_sent_before_the_yes() {
    let p = shared("moved");
    let sent = p.ops().len();
    p.patch_both();
    for _ in 0..2 {
        p.pass();
        assert_eq!((p.here("Frame"), p.here("Barrel")), (800, 500), "here it moves with its ingredient");
        assert_eq!(p.asked(), ["moved"]);
        assert_eq!((p.there(), p.ops().len()), (vec![(0, 800)], sent), "sent without a yes");
    }
    let question = &p.lines("questions")[0];
    let Some(Value::Array(details)) = question.get("details") else { panic!("{question:?}") };
    let shown = versekit_core::jsonio::dumps(&Value::Array(details.clone()), None, false);
    let expected = r#"[{"slot": "hardpoint_gun", "ingredient": "Barrel", "here": 500, "there": 800}, {"slot": "hardpoint_gun", "ingredient": "Frame", "here": 800, "there": 500}]"#;
    assert_eq!(shown, expected);
    p.answer(Answer::Mine);
    assert_eq!(p.there(), [(1, 800)]);
    assert!(p.questions().is_empty() && p.why().is_empty(), "{:?} {:?}", p.questions(), p.why());
    let sent = p.ops().len();
    p.pass();
    assert_eq!(p.ops().len(), sent, "corrected once");
}

#[test]
fn the_member_may_say_that_the_basetool_means_the_recipe_of_today() {
    let p = shared("moved-theirs");
    p.patch_both();
    p.pass();
    let sent = p.ops().len();
    p.answer(Answer::Theirs);
    assert_eq!((p.here("Barrel"), p.here("Frame")), (800, 500));
    p.pass();
    assert!(p.questions().is_empty() && p.why().is_empty(), "{:?} {:?}", p.questions(), p.why());
    assert_eq!((p.there(), p.ops().len()), (vec![(0, 800)], sent));
}

/// The rest of the loadout goes on while the question is open.
#[test]
fn a_moved_ingredient_holds_back_its_slot_alone() {
    let p = shared("moved-rest");
    p.patch_both();
    p.change_there(&[gun_there(&[(0, 800)]), shield_there("bt-gun-other")]);
    p.pass();
    let kampf = p.equipment("Kampf");
    assert_eq!(kampf.slot("hardpoint_shield").map(|s| s.item_guid.as_str()), Some("gun-other"));
    assert_eq!(p.asked(), ["moved"]);
}

#[test]
fn a_change_here_goes_to_the_ingredient_at_its_new_place() {
    let p = shared("moved-send");
    p.patch_both();
    p.set_here("Barrel", 300);
    p.pass();
    p.answer(Answer::Mine);
    assert_eq!(p.there(), [(0, 300), (1, 800)]);
    assert!(p.questions().is_empty(), "{:?}", p.questions());
}

#[test]
fn a_change_over_there_lands_at_the_ingredient_it_was_made_for() {
    let p = shared("moved-take");
    p.patch_both();
    p.change_there(&[gun_there(&[(0, 300), (1, 800)])]);
    p.pass();
    assert_eq!((p.here("Barrel"), p.here("Frame")), (300, 800));
    assert!(p.questions().is_empty(), "{:?}", p.questions());
}

/// Set anew here at the recipe of today, a value is clear: it goes out, but over a slot that cannot be told only with
/// a yes.
#[test]
fn a_value_set_anew_here_solves_an_old_slot_over_there() {
    for (answer, there, here) in [(Answer::Mine, 650, 650), (Answer::Theirs, 800, 800)] {
        let p = patched(if answer == Answer::Mine { "anew-mine" } else { "anew-theirs" });
        let ship = p.ship(&[equipment_json("Kampf", true, &[built_gun(r#","quality":{"Frame":640}"#)])]);
        let old = vec![("build", Value::str("4.9.0-LIVE.50")), ("slots", Value::Array(vec![gun_there(&[(0, 800)])]))];
        p.double.add_loadout(&ship, "Kampf", old);
        p.first_sync();
        p.pass();
        assert_eq!((p.why(), p.asked().len()), (reason("old"), 0), "{:?}", p.questions());
        p.set_here("Frame", 650);
        let sent = p.ops().len();
        p.pass();
        assert_eq!((p.asked(), p.ops().len()), (vec!["differs".to_string()], sent));
        p.answer(answer);
        assert_eq!((p.there(), p.here("Frame")), (vec![(0, there)], here));
        p.pass();
        assert!(p.questions().is_empty() && p.why().is_empty(), "{:?} {:?}", p.questions(), p.why());
    }
}

/// A state from before the origins and the names were kept: what stands over there counts as never understood, and
/// nobody is asked about it.
#[test]
fn a_state_without_the_new_fields_is_read_and_asks_nothing() {
    let p = shared("old-state");
    // The mark of the slot was made without the name of the ingredient, so it is another one.
    let slot = "\"hardpoint_gun\": \"";
    let marks = std::cell::Cell::new(0);
    p.edit_state(|text| {
        marks.set(marks.get() + text.matches(slot).count());
        let text = text.replace(slot, &format!("{slot}0"));
        text.replace("\"origins\"", "\"unused\"").replace("\"named\"", "\"unused\"")
    });
    assert!(marks.get() > 0, "the mark of the slot is in the state");
    p.patch_both();
    let sent = p.ops().len();
    p.pass();
    p.pass();
    assert_eq!((p.why(), p.asked().len(), p.ops().len()), (reason("old"), 0, sent));
    assert_eq!(p.here("Frame"), 800);
}

#[test]
fn the_preview_shows_each_quality_with_its_ingredient() {
    let p = patched("preview");
    let ship = p.ship(&[equipment_json("Kampf", true, &[built_gun(r#","quality":{"Frame":800}"#)])]);
    p.double.add_loadout(&ship, "Fracht", vec![("slots", Value::Array(vec![gun_there(&[(1, 300)])]))]);
    p.pass();
    let shown: Vec<String> = p
        .lines("preview")
        .iter()
        .map(|l| versekit_core::jsonio::dumps(l.get("qualities").expect("qualities"), None, false))
        .collect();
    let line =
        |name: &str, value: u16| format!(r#"[{{"slot": "hardpoint_gun", "ingredient": "{name}", "value": {value}}}]"#);
    assert_eq!(shown, [line("Frame", 800), line("Barrel", 300)]);
}

#[test]
fn an_ingredient_that_is_gone_is_shown_and_never_sent() {
    let p = shared("gone");
    p.patch_here(NEW, &["Barrel", "Grip"]);
    p.double.set_build(Some(NEW));
    let sent = p.ops().len();
    p.pass();
    assert_eq!(p.ops().len(), sent, "{:?}", p.ops());
    assert_eq!(p.why(), reason("ingredient"));
    assert_eq!((p.here("Barrel"), p.here("Grip")), (500, 500));
    assert!(p.questions().is_empty(), "{:?}", p.questions());
}

/// `Data.p4k` here is patched first, or the Basetool is: the slot waits, everything else goes on, and when both have
/// the same build again it goes on by itself.
#[test]
fn a_different_build_holds_the_quality_back_in_both_directions_and_nothing_else() {
    for here_first in [true, false] {
        let p = shared(if here_first { "build-here" } else { "build-there" });
        match here_first {
            true => p.patch_here(NEW, &["Barrel", "Frame"]),
            false => p.double.set_build(Some(NEW)),
        }
        // Here the quality changes, over there a part without one.
        p.set_here("Frame", 900);
        p.change_there(&[gun_there(&[(0, 800)]), shield_there("bt-gun-other")]);
        p.pass();
        assert_eq!(p.there(), [(0, 800)], "not written");
        assert_eq!(p.why(), reason("build"));
        assert!(p.questions().is_empty(), "{:?}", p.questions());
        let shield = p.equipment("Kampf").slot("hardpoint_shield").map(|s| s.item_guid.clone());
        assert_eq!(shield.as_deref(), Some("gun-other"), "the part without a quality comes in");
        p.patch_both();
        p.pass();
        assert_eq!(p.asked(), ["moved"]);
        p.answer(Answer::Mine);
        assert_eq!(p.there(), [(1, 900)], "sent once both have the build");
        assert!(p.why().is_empty() && p.questions().is_empty(), "{:?} {:?}", p.why(), p.questions());
    }
}

#[test]
fn a_quality_over_there_is_not_taken_over_at_a_different_build() {
    let p = shared("take-build");
    p.double.set_build(Some(NEW));
    p.change_there(&[gun_there(&[(0, 300), (1, 800)])]);
    p.pass();
    assert_eq!((p.here("Frame"), p.here("Barrel")), (800, 500), "not read with the old recipe");
    assert_eq!(p.why(), reason("build"));
    p.patch_both();
    p.pass();
    assert_eq!((p.here("Barrel"), p.here("Frame")), (300, 800));
    assert!(p.questions().is_empty(), "{:?}", p.questions());
}

/// The entries of the catalog keep the build of the last changed row; a loadout saved since names a newer one.
#[test]
fn a_loadout_saved_at_a_newer_build_shows_that_the_basetool_moved_on() {
    let p = shared("lag");
    p.double.set_build_without_rows(NEW);
    p.change_there(&[gun_there(&[(0, 800)]), shield_there("bt-gun-other")]);
    p.set_here("Barrel", 300);
    p.pass();
    assert_eq!(p.there(), [(0, 800)]);
    assert_eq!(p.why(), reason("build"));
    p.patch_here(NEW, &["Barrel", "Frame"]);
    p.pass();
    p.answer(Answer::Mine);
    assert_eq!(p.there(), [(0, 300), (1, 800)]);
}

/// A loadout nobody saved for long still carries an old build. What was the same on both sides once stays readable
/// through any number of patches.
#[test]
fn an_old_build_holds_nothing_back_that_was_common_once() {
    let p = shared("old-common");
    // The order stays, so nothing has to be corrected over there and its build stays the old one.
    for (number, build) in [NEW, "4.12.0-live.300"].into_iter().enumerate() {
        p.patch_here(build, &["Frame", "Barrel"]);
        p.double.set_build(Some(build));
        p.pass();
        assert!(p.why().is_empty() && p.questions().is_empty(), "{number}: {:?} {:?}", p.why(), p.questions());
    }
    assert_eq!(word(&Value::Object(p.double.loadouts()[0].clone()), "build"), OLD_THERE);
    p.set_here("Frame", 650);
    p.pass();
    assert_eq!(p.there(), [(0, 650)]);
}

#[test]
fn an_old_build_that_was_never_common_waits_and_comes_in_when_it_is_saved_anew() {
    let p = patched("old-new");
    let ship = p.ship(&[]);
    let old = vec![("build", Value::str("4.9.0-LIVE.50")), ("slots", Value::Array(vec![gun_there(&[(0, 800)])]))];
    p.double.add_loadout(&ship, "Kampf", old);
    p.first_sync();
    assert!(p.equipment("Kampf").slot("hardpoint_gun").is_none(), "{:?}", p.equipment("Kampf"));
    assert_eq!(p.why(), reason("old"));
    // Another slot saved lifts the build of the whole loadout; it says nothing about the gun.
    p.change_there(&[gun_there(&[(0, 800)]), shield_there("bt-gun-other")]);
    p.pass();
    assert_eq!(p.why(), reason("old"));
    assert!(p.equipment("Kampf").slot("hardpoint_shield").is_some(), "the rest comes in");
    // The quality is set anew over there: now it is known what it means.
    p.change_there(&[gun_there(&[(0, 810)]), shield_there("bt-gun-other")]);
    p.pass();
    assert!(p.why().is_empty(), "{:?}", p.why());
    p.answer(Answer::Theirs);
    assert_eq!(p.here("Frame"), 810);
}

#[test]
fn a_missing_build_on_either_side_counts_as_different() {
    for case in ["here", "catalog", "loadout"] {
        let p = patched(&format!("missing-{case}"));
        let ship = p.ship(&[]);
        let slots = ("slots", Value::Array(vec![gun_there(&[(0, 800)])]));
        match case {
            "here" => p.game.lock().expect("game").build = None,
            "catalog" => p.double.set_build(None),
            _ => {}
        }
        let mut fields = vec![slots];
        if case == "loadout" {
            fields.push(("build", Value::Null));
        }
        p.double.add_loadout(&ship, "Kampf", fields);
        p.first_sync();
        assert!(p.equipment("Kampf").slot("hardpoint_gun").is_none(), "{case}");
        assert_eq!(p.why().len(), 1, "{case}: {:?}", p.why());
    }
}

#[test]
fn nothing_with_a_quality_is_sent_while_a_side_names_no_build() {
    for (case, why) in [("here", "unplaced"), ("there", "build")] {
        let p = patched(&format!("missing-send-{case}"));
        match case {
            "here" => p.game.lock().expect("game").build = None,
            _ => p.double.set_build(None),
        }
        p.ship(&[equipment_json("Kampf", true, &[built_gun(r#","quality":{"Frame":800}"#)])]);
        p.first_sync();
        assert!(!format!("{:?}", p.ops()).contains("qualities"), "{case}: {:?}", p.ops());
        assert_eq!(p.why(), reason(why), "{case}");
    }
}

/// A hangar file with positions alone, from before the names were stored: it is read and shown, but what the values
/// belong to is not known.
#[test]
fn a_value_without_the_name_of_its_ingredient_is_not_sent() {
    let p = patched("nameless");
    let nameless = r#","qualities":[{"position":{"tierIndex":0,"slotPath":[{"type":"mandatory"},{"type":"option","index":0}]},"quality":700}]"#;
    p.ship(&[equipment_json("Kampf", true, &[built_gun(nameless)])]);
    p.first_sync();
    assert_eq!(p.why(), reason("ingredient"));
    assert!(!format!("{:?}", p.ops()).contains("700"), "{:?}", p.ops());
    assert_eq!(p.here("Frame"), 700, "still shown here");
    p.set_here("Frame", 710);
    p.pass();
    p.answer(Answer::Mine);
    assert_eq!(p.there(), [(0, 710)]);
}

/// A recipe with a choice between ingredients: the part goes, its qualities do not, and those over there stay.
#[test]
fn a_recipe_with_a_choice_sends_no_qualities() {
    let p = patched("choice");
    p.game.lock().expect("game").recipe[1].choice = true;
    p.ship(&[equipment_json("Kampf", true, &[built_gun(r#","quality":{"Frame":800}"#)])]);
    p.first_sync();
    let sent = format!("{:?}", p.ops());
    assert!(sent.contains("bt-gun-new") && !sent.contains("qualities"), "{sent}");
    assert_eq!(p.why(), reason("choice"));
    let before = p.ops().len();
    p.change_there(&[gun_there(&[(0, 640)]), shield_there("bt-gun-other")]);
    p.pass();
    assert_eq!((p.here("Frame"), p.there()), (800, vec![(0, 640)]), "each side keeps its own");
    assert_eq!(p.ops().len(), before);
    assert!(p.questions().is_empty(), "{:?}", p.questions());
}
