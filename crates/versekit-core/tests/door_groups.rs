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

//! Actions a patch moved to another `actionmap` (5.0 moved the doors from `spaceship_general` and `vehicle_general` to
//! `seat_general`): an own line in the old one is no binding, a key put in goes to the new one, and the lines move
//! there. On a channel whose factory setting still has them in the old place nothing changes.

use versekit_core::controls::{self, Profile};
use versekit_core::game_binding::{self, How};
use versekit_core::joysticks::{Binding, bindings_from_text};
use versekit_core::joysticks_write::move_home_text;
use versekit_core::streamdeck_fill::{self, Outcome};

/// The factory setting of 4.x: the doors in the ship and the vehicle group.
fn live() -> Profile {
    Profile::from_xml(
        r#"<ActionMaps>
          <actionmap name="spaceship_general" UILabel="@g">
            <action name="v_toggle_all_doors" UILabel="@doors" keyboard=" "/>
            <action name="v_toggle_all_doorlocks" UILabel="@locks" keyboard=" "/>
            <action name="v_toggle_all_portlocks" UILabel="@ports" keyboard="ralt+k"/>
            <action name="v_eject" UILabel="@eject" keyboard="ralt+y"/>
          </actionmap>
          <actionmap name="vehicle_general" UILabel="@v">
            <action name="v_toggle_all_doors" UILabel="@doors" keyboard=" "/>
            <action name="visor_wipe" UILabel="@wipe" keyboard="lalt+x"/>
          </actionmap>
          <actionmap name="seat_general" UILabel="@s">
            <action name="v_set_scan_mode" UILabel="@scan" keyboard=" "/>
          </actionmap>
        </ActionMaps>"#,
    )
    .expect("profile")
}

/// The factory setting of 5.0: the doors moved to the seat group.
fn ptu() -> Profile {
    Profile::from_xml(
        r#"<ActionMaps>
          <actionmap name="spaceship_general" UILabel="@g">
            <action name="v_eject" UILabel="@eject" keyboard="ralt+y"/>
          </actionmap>
          <actionmap name="vehicle_general" UILabel="@v">
            <action name="visor_wipe" UILabel="@wipe" keyboard="lalt+x"/>
          </actionmap>
          <actionmap name="seat_general" UILabel="@s">
            <action name="v_set_scan_mode" UILabel="@scan" keyboard=" "/>
            <action name="v_toggle_all_doors" UILabel="@doors" keyboard=" "/>
            <action name="v_toggle_all_doorlocks" UILabel="@locks" keyboard=" "/>
            <action name="v_toggle_all_portlocks" UILabel="@ports" keyboard="ralt+k"/>
          </actionmap>
        </ActionMaps>"#,
    )
    .expect("profile")
}

/// The doors as the player bound them in 4.x: Alt+O and stick 2 button 10, Alt+V, Ctrl right + Num 1, the stick
/// button also in the vehicle group, and the eject left as it was.
const OWN: &str = r#"<ActionMaps version="1" optionsVersion="2" rebindVersion="2" profileName="default">
 <ActionProfiles version="1" optionsVersion="2" rebindVersion="2" profileName="default">
  <actionmap name="spaceship_general">
   <action name="v_eject">
    <rebind input="kb1_ralt+u"/>
   </action>
   <action name="v_toggle_all_doors">
    <rebind input="kb1_lalt+o"/>
    <rebind input="js2_button10"/>
   </action>
   <action name="v_toggle_all_doorlocks">
    <rebind input="kb1_lalt+v"/>
   </action>
   <action name="v_toggle_all_portlocks">
    <rebind input="kb1_rctrl+np_1"/>
   </action>
  </actionmap>
  <actionmap name="vehicle_general">
   <action name="v_toggle_all_doors">
    <rebind input="js2_button10"/>
   </action>
  </actionmap>
 </ActionProfiles>
</ActionMaps>
"#;

fn own() -> Vec<(String, Vec<Binding>)> {
    bindings_from_text(OWN)
}

fn key(resolved: &game_binding::Resolved) -> Option<&str> {
    match &resolved.how {
        How::Keyboard { input, .. } => Some(input.as_str()),
        _ => None,
    }
}

#[test]
fn on_live_the_own_door_keys_count_where_they_stand() {
    let profile = live();
    let own = own();
    assert_eq!(controls::counting(&own, &profile), own, "on 4.x every own line counts");
    let doors = game_binding::resolve("v_toggle_all_doors", &own, &profile);
    assert_eq!((key(&doors), doors.own, doors.group.as_str()), (Some("lalt+o"), true, "spaceship_general"));
    let locks = game_binding::resolve("v_toggle_all_doorlocks", &own, &profile);
    assert_eq!(key(&locks), Some("lalt+v"));
    let ports = game_binding::resolve("v_toggle_all_portlocks", &own, &profile);
    assert_eq!(key(&ports), Some("rctrl+np_1"));
}

#[test]
fn on_5_0_an_own_door_key_in_the_old_group_is_no_binding() {
    let profile = ptu();
    let own = own();
    let doors = game_binding::resolve("v_toggle_all_doors", &own, &profile);
    assert_eq!(key(&doors), None, "Alt+O in spaceship_general does not reach the game: {doors:?}");
    assert_eq!(doors.how, How::Unbound);
    assert_eq!(doors.group, "seat_general", "a key put in goes where the game reads it");
    // The factory key of the ports counts again, the own one in the old group does not.
    let ports = game_binding::resolve("v_toggle_all_portlocks", &own, &profile);
    assert_eq!((key(&ports), ports.own), (Some("ralt+k"), false));
    // The eject stays where 5.0 has it too.
    assert_eq!(key(&game_binding::resolve("v_eject", &own, &profile)), Some("ralt+u"));
    // The deck counts the doors as missing and puts the key into the seat group.
    assert!(streamdeck_fill::missing("v_toggle_all_doors", &own, &profile));
    let plan = streamdeck_fill::plan(&["v_toggle_all_doors".to_string()], &own, &profile, &[], false);
    assert_eq!(plan[0].group, "seat_general");
    assert!(matches!(plan[0].outcome, Outcome::Add(_)), "{:?}", plan[0].outcome);
}

#[test]
fn on_5_0_the_door_lines_move_to_the_seat_group_with_the_same_keys() {
    let (text, moved) = move_home_text(OWN, &ptu()).expect("moved");
    let names: Vec<(&str, &str, &str)> =
        moved.iter().map(|m| (m.action.as_str(), m.from.as_str(), m.to.as_str())).collect();
    assert_eq!(
        names,
        [
            ("v_toggle_all_doors", "spaceship_general", "seat_general"),
            ("v_toggle_all_doorlocks", "spaceship_general", "seat_general"),
            ("v_toggle_all_portlocks", "spaceship_general", "seat_general"),
            ("v_toggle_all_doors", "vehicle_general", "seat_general"),
        ]
    );
    // The stick button of the vehicle group is the same as the one of the ship: it stands once.
    assert_eq!(moved[3].kept_there, ["js2_button10"]);
    let after = bindings_from_text(&text);
    let lines: Vec<(&str, &str, &str)> = after
        .iter()
        .flat_map(|(_, list)| list.iter())
        .map(|b| (b.section.as_str(), b.action.as_str(), b.input.as_str()))
        .collect();
    for wanted in [
        ("seat_general", "v_toggle_all_doors", "lalt+o"),
        ("seat_general", "v_toggle_all_doors", "button10"),
        ("seat_general", "v_toggle_all_doorlocks", "lalt+v"),
        ("seat_general", "v_toggle_all_portlocks", "rctrl+np_1"),
        ("spaceship_general", "v_eject", "ralt+u"),
    ] {
        assert!(lines.contains(&wanted), "{wanted:?} in {lines:?}");
    }
    assert!(
        !lines.iter().any(|(section, action, _)| action.starts_with("v_toggle_all") && *section != "seat_general"),
        "nothing stays in the old groups: {lines:?}"
    );
    assert!(!text.contains("vehicle_general"), "a group left empty goes:\n{text}");
    // Read with 5.0, the keys are the player's again.
    let doors = game_binding::resolve("v_toggle_all_doors", &after, &ptu());
    assert_eq!((key(&doors), doors.own), (Some("lalt+o"), true));
    // A second run finds nothing to move.
    assert!(move_home_text(&text, &ptu()).expect("again").1.is_empty());
}

#[test]
fn on_live_nothing_moves() {
    let (text, moved) = move_home_text(OWN, &live()).expect("read");
    assert!(moved.is_empty(), "{moved:?}");
    assert_eq!(text, OWN, "the file stays byte for byte");
}

#[test]
fn a_line_the_new_group_has_already_stays_and_the_old_one_goes() {
    let own = OWN.replace(
        "  <actionmap name=\"vehicle_general\">",
        "  <actionmap name=\"seat_general\">\n   <action name=\"v_toggle_all_doors\">\n    <rebind input=\"kb1_lalt+p\"/>\n   </action>\n  </actionmap>\n  <actionmap name=\"vehicle_general\">",
    );
    let (text, moved) = move_home_text(&own, &ptu()).expect("moved");
    assert_eq!(moved[0].kept_there, ["kb1_lalt+o"], "the key bound in 5.0 already stays");
    let doors = game_binding::resolve("v_toggle_all_doors", &bindings_from_text(&text), &ptu());
    assert_eq!(key(&doors), Some("lalt+p"));
    assert!(!text.contains("lalt+o"));
}

#[test]
fn an_action_in_several_groups_is_at_home_in_each() {
    let profile = live();
    assert!(profile.stands_in("v_toggle_all_doors", "spaceship_general"));
    assert!(profile.stands_in("v_toggle_all_doors", "vehicle_general"));
    assert!(!profile.stands_in("v_toggle_all_doors", "seat_general"));
    assert!(profile.stands_in("not_an_action", "anywhere"), "an action the profile does not know is not judged");
    assert!(Profile::default().stands_in("v_toggle_all_doors", "seat_general"), "an empty profile judges nothing");
    assert_eq!(ptu().home_for("v_toggle_all_doors", "spaceship_general"), "seat_general");
    assert_eq!(live().home_for("v_toggle_all_doors", "vehicle_general"), "vehicle_general");
}

/// Every line of a stick, a pad or a mouse of the text, with its action, wherever it stands.
fn stick_lines(text: &str) -> std::collections::BTreeSet<(String, String)> {
    let mut found = std::collections::BTreeSet::new();
    let mut action = String::new();
    for line in text.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("<action name=\"") {
            action = rest.split('"').next().unwrap_or("").to_string();
        }
        if let Some(rest) = line.strip_prefix("<rebind input=\"") {
            let input = rest.split('"').next().unwrap_or("");
            if ["js", "gp", "mo"].iter().any(|kind| input.starts_with(kind)) {
                found.insert((action.clone(), input.to_string()));
            }
        }
    }
    found
}

#[test]
fn moving_the_lines_to_the_seat_group_never_loses_a_stick_line_also_where_the_new_group_holds_another() {
    // The seat group holds a stick line of the doors already, and the old groups hold two more of the same kind:
    // before, the one of the new group won and the others were dropped without a word.
    let own = OWN
        .replace(
            "  <actionmap name=\"vehicle_general\">",
            "  <actionmap name=\"seat_general\">\n   <action name=\"v_toggle_all_doors\">\n    <rebind input=\"js1_button4\"/>\n   </action>\n  </actionmap>\n  <actionmap name=\"vehicle_general\">",
        )
        .replace("<rebind input=\"kb1_lalt+v\"/>", "<rebind input=\"kb1_lalt+v\"/>\n    <rebind input=\"js1_button7\"/>\n    <rebind input=\"gp1_button2\"/>");
    let before = stick_lines(&own);
    assert!(before.len() >= 4, "{before:?}");
    let (text, moved) = move_home_text(&own, &ptu()).expect("moved");
    assert!(!moved.is_empty());
    let after = stick_lines(&text);
    let lost: Vec<_> = before.difference(&after).collect();
    assert!(lost.is_empty(), "stick lines lost: {lost:?}\n{text}");
    assert!(
        after.contains(&("v_toggle_all_doors".to_string(), "js1_button4".to_string())),
        "the one of the new group stays: {after:?}"
    );
    // The keyboard line of the new group still wins over the carried one.
    let doors = game_binding::resolve("v_toggle_all_doors", &bindings_from_text(&text), &ptu());
    assert!(!doors.how.eq(&How::Unbound), "{doors:?}");
}

#[test]
fn a_change_that_would_lose_a_stick_line_is_refused() {
    // A stick line of its own action that the new text no longer has (the button also stands elsewhere: not enough).
    let with_line = OWN.replace(
        "<rebind input=\"kb1_lalt+v\"/>",
        "<rebind input=\"kb1_lalt+v\"/>\n    <rebind input=\"js1_button7\"/>",
    );
    assert_ne!(with_line, OWN);
    assert!(versekit_core::joysticks_write::other_inputs_kept(&with_line, OWN).is_err(), "a lost line is found");
    assert!(versekit_core::joysticks_write::other_inputs_kept(&with_line, &with_line).is_ok());
    let more = OWN.replace(
        "<rebind input=\"kb1_lalt+o\"/>",
        "<rebind input=\"kb1_lalt+o\"/>\n    <rebind input=\"js1_button1\"/>",
    );
    assert!(versekit_core::joysticks_write::other_inputs_kept(OWN, &more).is_ok(), "an added line is no loss");
}
