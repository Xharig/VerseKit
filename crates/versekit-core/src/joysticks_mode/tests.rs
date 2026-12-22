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

//! Made-up files in the shape of the case of a player: one button of a stick holds mining and salvage (both on a tap
//! at the factory), another holds the doors with `activationMode="press"` of its own.

use super::*;

const PROFILE: &str = r#"<profile>
 <ActivationMode name="tap" onPress="0" onRelease="1" pressTriggerThreshold="-1" releaseTriggerThreshold="0.25"/>
 <ActivationMode name="press" onPress="1" onRelease="0" pressTriggerThreshold="-1" releaseTriggerThreshold="-1"/>
 <ActivationMode name="delayed_press" onPress="1" multiTap="1" pressTriggerThreshold="0.25" releaseTriggerThreshold="-1"/>
 <actionmap name="seat_general" UILabel="@g">
  <action name="v_toggle_mining_mode" UILabel="@a" activationMode="tap"/>
  <action name="v_toggle_salvage_mode" UILabel="@b" activationMode="tap"/>
  <action name="v_toggle_all_doors" UILabel="@c" activationMode="tap"/>
  <action name="v_eject" UILabel="@d" activationMode="press"/>
  <action name="v_long" UILabel="@e" activationMode="delayed_press"/>
 </actionmap></profile>"#;

const FILE: &str = "<ActionMaps version=\"1\">\r\n <ActionProfiles version=\"1\" profileName=\"default\">\r\n  <actionmap name=\"seat_general\">\r\n   <action name=\"v_toggle_mining_mode\">\r\n    <rebind input=\"js1_button5\"/>\r\n   </action>\r\n   <action name=\"v_toggle_salvage_mode\">\r\n    <rebind input=\"js1_button5\"/>\r\n   </action>\r\n   <action name=\"v_toggle_all_doors\">\r\n    <rebind input=\"js1_button10\" activationMode=\"press\"/>\r\n    <rebind input=\"kb1_period\"/>\r\n   </action>\r\n   <action name=\"v_eject\">\r\n    <rebind input=\"js1_button9\"/>\r\n   </action>\r\n   <action name=\"v_long\">\r\n    <rebind input=\"js1_button3\" activationMode=\"made_up\"/>\r\n   </action>\r\n  </actionmap>\r\n </ActionProfiles>\r\n</ActionMaps>\r\n";

fn profile() -> Profile {
    Profile::from_xml(PROFILE).expect("profile")
}

fn how(text: &str, action: &str, line: &str) -> Behaviour {
    let profile = profile();
    let found = read(text).into_iter().find(|l| l.action == action && l.line == line).expect("the line");
    behaviour(&profile, action, &found)
}

#[test]
fn the_mode_of_a_line_is_the_one_it_names_else_the_factory_one_and_an_unknown_one_says_so() {
    assert_eq!(how(FILE, "v_toggle_mining_mode", "js1_button5"), Behaviour::Tap(250));
    assert_eq!(how(FILE, "v_toggle_salvage_mode", "js1_button5"), Behaviour::Tap(250));
    assert_eq!(how(FILE, "v_toggle_all_doors", "js1_button10"), Behaviour::Press, "his own value counts");
    assert_eq!(how(FILE, "v_toggle_all_doors", "kb1_period"), Behaviour::Tap(250), "the other line of the action");
    assert_eq!(how(FILE, "v_eject", "js1_button9"), Behaviour::Press);
    assert_eq!(how(FILE, "v_long", "js1_button3"), Behaviour::Other("made_up".into()), "nothing is guessed");
    // Only what is worth a look is listed: the plain press of the eject is not.
    let shown: Vec<String> = shown(FILE, &profile()).into_iter().map(|(l, _)| l.action + ":" + &l.line).collect();
    assert_eq!(
        shown,
        [
            "v_toggle_mining_mode:js1_button5",
            "v_toggle_salvage_mode:js1_button5",
            "v_toggle_all_doors:js1_button10",
            "v_toggle_all_doors:kb1_period",
            "v_long:js1_button3"
        ]
    );
}

#[test]
fn setting_the_press_changes_only_that_attribute_of_that_line_and_taking_it_away_restores_the_file() {
    let set = set_text(FILE, "v_toggle_mining_mode", "seat_general", "js1_button5", Some(PRESS)).expect("set");
    assert_eq!(
        set,
        FILE.replace(
            "<action name=\"v_toggle_mining_mode\">\r\n    <rebind input=\"js1_button5\"/>",
            "<action name=\"v_toggle_mining_mode\">\r\n    <rebind input=\"js1_button5\" activationMode=\"press\"/>"
        ),
        "{set}"
    );
    // The salvage on the same button stays as it was: one line is changed, not the button.
    assert_eq!(how(&set, "v_toggle_salvage_mode", "js1_button5"), Behaviour::Tap(250));
    assert_eq!(how(&set, "v_toggle_mining_mode", "js1_button5"), Behaviour::Press);
    // Back to the factory setting: the attribute goes and the file is what it was.
    let back = set_text(&set, "v_toggle_mining_mode", "seat_general", "js1_button5", None).expect("back");
    assert_eq!(back, FILE);
    // His own value is replaced in place, and taking it away leaves the line with its key.
    let own = set_text(FILE, "v_toggle_all_doors", "seat_general", "js1_button10", None).expect("removed");
    assert!(own.contains("<rebind input=\"js1_button10\"/>"), "{own}");
    assert_eq!(
        own.replace("<rebind input=\"js1_button10\"/>", "<rebind input=\"js1_button10\" activationMode=\"press\"/>"),
        FILE
    );
    let changed = set_text(FILE, "v_long", "seat_general", "js1_button3", Some(PRESS)).expect("replaced");
    assert!(changed.contains("<rebind input=\"js1_button3\" activationMode=\"press\"/>"), "{changed}");
    // Nothing to change and a line that is not there are told, nothing is written.
    assert!(matches!(set_text(FILE, "v_eject", "seat_general", "js1_button9", None), Err(Failure::Same)));
    assert!(matches!(set_text(FILE, "v_eject", "seat_general", "js1_button1", Some(PRESS)), Err(Failure::Nothing)));
}
