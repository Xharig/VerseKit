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

use super::*;
use crate::joysticks_carry::own_of_text;
use crate::paths::{ENV_INSTALL_DIR, Host};
use crate::pypath::Flavor;

/// A game whose factory setting moves the key of the gear from `n` to `g`, and the lights onto the old `n`.
const OLD: &str = r#"<p><actionmap name="seat_general">
  <action name="v_gear" UILabel="@g" keyboard="n" joystick="button1"/>
  <action name="v_lights" UILabel="@l" keyboard="l"/>
  <action name="v_horn" UILabel="@h" keyboard="h"/>
 </actionmap></p>"#;
const NEW: &str = r#"<p><actionmap name="seat_general">
  <action name="v_gear" UILabel="@g" keyboard="g" joystick="button1"/>
  <action name="v_lights" UILabel="@l" keyboard="n"/>
  <action name="v_horn" UILabel="@h" keyboard=" "/>
 </actionmap></p>"#;

fn profile(xml: &str) -> Profile {
    Profile::from_xml(xml).expect("profile")
}

fn file(lines: &str) -> String {
    format!(
        "<ActionMaps>\n <ActionProfiles profileName=\"default\">\n  <actionmap name=\"seat_general\">\n{lines}  </actionmap>\n </ActionProfiles>\n</ActionMaps>\n"
    )
}

fn own(action: &str, input: &str) -> String {
    format!("   <action name=\"{action}\">\n    <rebind input=\"{input}\"/>\n   </action>\n")
}

/// A data folder and a quiet game with the binding file `text`.
fn world(name: &str, text: &str) -> (String, Paths, String) {
    let home = std::env::temp_dir().join(format!("versekit-memory-{}-{name}", crate::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&home);
    let home = home.to_string_lossy().replace('\\', "/");
    let game = format!("{home}/StarCitizen/LIVE");
    let folder = format!("{game}/user/client/0/Profiles/default");
    std::fs::create_dir_all(&folder).expect("folder");
    let path = format!("{folder}/actionmaps.xml");
    std::fs::write(&path, text).expect("bindings");
    std::fs::write(format!("{game}/Game.log"), "x").expect("log");
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    std::fs::File::options().write(true).open(format!("{game}/Game.log")).expect("log").set_modified(old).expect("age");
    let vars = [
        ("VERSEKIT_HOME", home.as_str()),
        ("HOME", home.as_str()),
        (ENV_INSTALL_DIR, game.as_str()),
        (crate::game_start::ENV_NO_PROCESS, "1"),
    ];
    let paths = Paths::new(Host::new(Flavor::native(), &vars, &home));
    (home, paths, path)
}

#[test]
fn changed_factory_keys_are_listed_with_the_conflicts_and_own_keys_hide_them() {
    let new = profile(NEW);
    let then = factory_of(&profile(OLD));
    let changes = factory_changes(&then, &[], &new);
    let said: Vec<(&str, &str, &str)> =
        changes.iter().map(|c| (c.action.as_str(), c.old.as_str(), c.new.as_str())).collect();
    assert_eq!(said, [("v_gear", "kb1_n", "kb1_g"), ("v_horn", "kb1_h", ""), ("v_lights", "kb1_l", "kb1_n")]);
    // The old key of the gear is the new factory key of the lights: named, and still keepable.
    assert_eq!(changes[0].old_taken.as_deref(), Some("v_lights"));
    assert!(changes[0].keepable() && changes[0].as_gap().conflicts.is_empty());
    // An own key of the player for the action keeps the change away; an own key of another action on the old key
    // blocks putting it back, and one on the new key is named.
    let mine = own_of_text(&file(&(own("v_gear", "kb1_j") + &own("v_other", "kb1_h") + &own("v_else", "kb1_n"))));
    let changes = factory_changes(&then, &mine, &new);
    assert_eq!(changes.iter().map(|c| c.action.as_str()).collect::<Vec<_>>(), ["v_horn", "v_lights"]);
    assert_eq!(changes[1].new_taken.as_deref(), Some("v_else"));
    assert!(!changes[0].keepable());
    assert_eq!(changes[0].as_gap().conflicts, [("kb1_h".to_string(), "v_other".to_string())]);
    // Nothing changed, nothing said.
    assert!(factory_changes(&factory_of(&new), &[], &new).is_empty());
}

#[test]
fn the_old_key_is_written_as_an_own_binding_and_taken_back_again() {
    let start = file(&own("v_other", "kb1_o"));
    let (home, paths, path) = world("keep-old", &start);
    let new = profile(NEW);
    let changes = factory_changes(&factory_of(&profile(OLD)), &own_of_text(&start), &new);
    let gap = changes[0].as_gap();
    let (done, written) = carry::restore(&paths, &[&gap], None, None).expect("written");
    assert_eq!(written, 1);
    let after = std::fs::read_to_string(&path).expect("file");
    assert!(after.contains("v_gear") && after.contains("kb1_n"), "{after}");
    assert!(
        factory_changes(&factory_of(&profile(OLD)), &own_of_text(&after), &new).iter().all(|c| c.action != "v_gear")
    );
    let undo = Undo::after(&paths, &done, None, None).expect("a way back");
    // A file written since is left alone.
    std::fs::write(&path, format!("{after} ")).expect("write");
    assert!(matches!(undo.run(&paths), Err(Failure::Changed)));
    std::fs::write(&path, &after).expect("write");
    undo.run(&paths).expect("back");
    assert_eq!(std::fs::read_to_string(&path).expect("file"), start);
    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn the_remembered_state_survives_and_shows_what_is_lost_changed_and_new() {
    let then = file(&(own("v_gear", "kb1_j") + &own("v_lights", "kb1_k")));
    let (home, paths, _) = world("remember", &then);
    let profile = profile(NEW);
    assert!(channel(&paths, "LIVE").remembered.is_none());
    assert!(remember(&paths, "LIVE", "10.12.2026", own_of_text(&then)));
    let kept = channel(&paths, "LIVE").remembered.expect("kept");
    assert_eq!(kept.stamp, "10.12.2026");
    assert!(compare(&kept.held, &own_of_text(&then), &profile).same());
    let now = own_of_text(&file(&(own("v_gear", "kb1_m") + &own("v_horn", "kb1_h"))));
    let found = compare(&kept.held, &now, &profile);
    let gaps: Vec<(&str, Kind)> = found.gaps.iter().map(|g| (g.action.as_str(), g.kind)).collect();
    assert_eq!(gaps, [("v_gear", Kind::Different), ("v_lights", Kind::Missing)]);
    assert_eq!(found.added.iter().map(|h| h.action.as_str()).collect::<Vec<_>>(), ["v_horn"]);
    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn the_setting_of_before_a_patch_stays_and_the_player_is_told_once_per_archive() {
    let (home, paths, _) = world("factory", &file(""));
    let (old, new) = (factory_of(&profile(OLD)), factory_of(&profile(NEW)));
    keep_factory(&paths, "LIVE", "one", &old);
    assert!(channel(&paths, "LIVE").before.is_empty());
    keep_factory(&paths, "LIVE", "two", &new);
    assert_eq!(channel(&paths, "LIVE").before, old);
    // A patch that leaves the keys alone does not push the older setting out.
    keep_factory(&paths, "LIVE", "three", &new);
    assert_eq!(channel(&paths, "LIVE").before, old);
    assert_eq!(channel(&paths, "LIVE").mark, "three");
    assert!(untold(&paths, "LIVE", "three"));
    assert!(told(&paths, "LIVE", "three"));
    assert!(!untold(&paths, "LIVE", "three") && untold(&paths, "LIVE", "four"));
    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn the_lines_of_two_stick_numbers_change_places_and_the_heads_stay() {
    let text = "<ActionMaps>\n <ActionProfiles>\n  <options type=\"joystick\" instance=\"1\" Product=\"Left {A}\"/>\n  <actionmap name=\"seat_general\">\n   <action name=\"v_a\">\n    <rebind input=\"js1_button1\"/>\n   </action>\n   <action name=\"v_b\">\n    <rebind input=\"js2_button2\"/>\n   </action>\n   <action name=\"v_c\">\n    <rebind input=\"kb1_c\"/>\n   </action>\n  </actionmap>\n </ActionProfiles>\n</ActionMaps>\n";
    let (new, moved) = swap_numbers_text(text, 1, 2).expect("swapped");
    assert_eq!(moved, 2);
    assert!(new.contains("js2_button1\"") && new.contains("js1_button2\"") && new.contains("kb1_c"));
    assert!(new.contains("instance=\"1\" Product=\"Left {A}\""), "the head stays");
    assert!(matches!(swap_numbers_text(text, 1, 1), Err(Failure::Nothing)));
    assert!(swap_numbers_text(text, 3, 4).is_err());
}

#[test]
fn the_look_keeps_the_factory_setting_and_compares_with_the_remembered_state() {
    let start = file(&own("v_other", "kb1_o"));
    let (home, paths, path) = world("look", &start);
    assert_eq!(channel_name(&paths), "LIVE");
    let first = look(&paths, &profile(OLD), "one").expect("a look");
    assert!(first.changes.is_empty() && first.remembered.is_none(), "nothing to compare with yet: {first:?}");
    assert!(remember(&paths, "LIVE", "10.12.2026", own_of_text(&start)));
    std::fs::write(&path, file("")).expect("the patch took the line");
    let after = look(&paths, &profile(NEW), "two").expect("a look");
    assert_eq!(after.mark, "two");
    assert!(after.changes.iter().any(|c| c.action == "v_gear"), "{:?}", after.changes);
    let (stamp, compare) = after.remembered.expect("compared");
    assert_eq!(stamp, "10.12.2026");
    assert_eq!(compare.gaps.iter().map(|g| g.action.as_str()).collect::<Vec<_>>(), ["v_other"]);
    assert!(look(&paths, &Profile::default(), "two").is_none(), "no factory setting, nothing to say");
    let _ = std::fs::remove_dir_all(home);
}
