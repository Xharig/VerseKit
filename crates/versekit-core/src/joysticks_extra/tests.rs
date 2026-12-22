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

//! The attributes of a line (`activationMode`, `multiTap`) through the ways of writing: a made-up file with a stick
//! button that carries `activationMode="press"` (and one with two attributes).

use super::*;
use crate::controls::Profile;
use crate::joysticks_carry::{self as carry, Gap, Held, Kind};
use crate::joysticks_write::{bind_action_text, move_home_text, unbind_lines_text};

const FILE: &str = "<ActionMaps version=\"1\">\n <ActionProfiles version=\"1\" profileName=\"default\">\n  <actionmap name=\"vehicle_general\">\n   <action name=\"v_toggle_all_doors\">\n    <rebind input=\"js1_button10\" activationMode=\"press\" multiTap=\"2\"/>\n    <rebind input=\"kb1_period\"/>\n   </action>\n  </actionmap>\n  <actionmap name=\"seat_general\">\n   <action name=\"v_eject\">\n    <rebind input=\"js1_button9\" activationMode=\"press\"/>\n   </action>\n  </actionmap>\n </ActionProfiles>\n</ActionMaps>\n";

fn press() -> Attrs {
    vec![("activationMode".into(), "press".into())]
}

#[test]
fn the_attributes_are_read_by_action_and_line_and_put_back_where_a_line_lacks_them() {
    let read = of_text(FILE);
    assert_eq!(read.len(), 2, "{read:?}");
    assert_eq!(
        read[&key("v_toggle_all_doors", "js1_button10")],
        vec![("activationMode".to_string(), "press".to_string()), ("multiTap".to_string(), "2".to_string())]
    );
    let bare = FILE.replace(" activationMode=\"press\" multiTap=\"2\"", "");
    assert_eq!(put_map(&bare, "", &read), FILE);
    assert_eq!(
        put_text(&bare, "v_eject", "seat_general", "js1_button9", &press()).matches("activationMode").count(),
        1
    );
    assert_eq!(put_map(FILE, "", &read), FILE, "what is there is not doubled");
}

#[test]
fn the_card_puts_a_line_back_with_its_attribute() {
    let bare = "<ActionMaps version=\"1\">\n <ActionProfiles version=\"1\" profileName=\"default\">\n  <actionmap name=\"seat_general\">\n   <action name=\"v_eject\">\n    <rebind input=\"kb1_f\"/>\n   </action>\n  </actionmap>\n </ActionProfiles>\n</ActionMaps>\n";
    let gap = Gap {
        action: "v_eject".into(),
        to: "seat_general".into(),
        kind: Kind::Missing,
        wanted: vec!["js1_button9".into()],
        now: Vec::new(),
        conflicts: Vec::new(),
        spare: Vec::new(),
        extras: vec![("js1_button9".into(), press())],
    };
    let (written, count) = carry::restore_text(bare, &[&gap]).expect("restored");
    assert_eq!(count, 1);
    assert!(written.contains("<rebind input=\"js1_button9\" activationMode=\"press\"/>"), "{written}");
    // The same gap without the attribute (a state of an older version) writes the plain line.
    let plain = Gap { extras: Vec::new(), ..gap };
    let (written, _) = carry::restore_text(bare, &[&plain]).expect("restored");
    assert!(written.contains("<rebind input=\"js1_button9\"/>"), "{written}");
}

#[test]
fn a_kept_state_carries_the_attributes_and_an_older_one_without_them_still_reads() {
    let own = carry::own_of_text(FILE);
    let doors = own.iter().find(|h| h.action == "v_toggle_all_doors").expect("doors");
    assert_eq!(doors.extras.len(), 1, "only the line with attributes: {own:?}");
    let value = carry::held_value(&own);
    assert_eq!(carry::held_list(Some(&value)), own, "what was kept is what is read");
    // The old shape: no field at all.
    let old = crate::jsonio::Value::Array(vec![crate::jsonio::Value::Object(vec![
        ("aktion".into(), crate::jsonio::Value::str("v_eject")),
        ("gruppe".into(), crate::jsonio::Value::str("seat_general")),
        ("linien".into(), crate::jsonio::Value::Array(vec![crate::jsonio::Value::str("js1_button9")])),
    ])]);
    let read = carry::held_list(Some(&old));
    assert_eq!(
        read,
        vec![Held {
            action: "v_eject".into(),
            group: "seat_general".into(),
            lines: vec!["js1_button9".into()],
            extras: Vec::new()
        }]
    );
    // And a state that only differs in the attribute is no missing binding.
    let target = carry::own_of_text(&FILE.replace(" activationMode=\"press\"", ""));
    let profile = Profile::from_xml(
        r#"<profile><actionmap name="seat_general" UILabel="@g"><action name="v_eject" UILabel="@a"/></actionmap>
           <actionmap name="vehicle_general" UILabel="@h"><action name="v_toggle_all_doors" UILabel="@b"/></actionmap></profile>"#,
    )
    .expect("profile");
    assert!(carry::diff(&own, &target, &profile).is_empty(), "the same keys, another attribute");
}

#[test]
fn writings_that_keep_or_move_a_line_keep_its_attributes() {
    // The line of another action goes (a replacing share): the doors line keeps both attributes.
    let (without, _) = unbind_lines_text(FILE, &[("v_eject".into(), "js1_button9".into())]).expect("unbound");
    assert!(keep(FILE, &without).contains("activationMode=\"press\" multiTap=\"2\""));
    // A line rewritten by the writer of a binding: the attribute stays where the line stays.
    let bare = FILE.replace(" activationMode=\"press\" multiTap=\"2\"", "").replace(" activationMode=\"press\"", "");
    assert_eq!(keep(FILE, &bare), FILE, "put back by the one function that keeps");
    let rebound = bind_action_text(&bare, "v_toggle_all_doors", "vehicle_general", "kb1", "comma").expect("bound");
    assert_eq!(keep(FILE, &rebound).matches("activationMode").count(), 2);
    // An action moved into another actionmap (the home of the game changed) keeps them.
    let profile = Profile::from_xml(
        r#"<profile><actionmap name="seat_general" UILabel="@g"><action name="v_toggle_all_doors" UILabel="@b"/>
           <action name="v_eject" UILabel="@a"/></actionmap></profile>"#,
    )
    .expect("profile");
    let (moved, list) = move_home_text(FILE, &profile).expect("moved");
    assert!(!list.is_empty(), "the doors moved");
    let kept = keep(FILE, &moved);
    assert!(kept.contains("js1_button10\" activationMode=\"press\" multiTap=\"2\""), "{kept}");
    assert!(!moved.contains("multiTap"), "the move itself loses it, the writing keeps it: {moved}");
}

#[test]
fn a_mouse_line_hands_its_attribute_to_the_key_of_the_deck_and_gets_it_back_on_undo() {
    use crate::joysticks_write::{fill_text, unfill_text};
    let mouse = "<ActionMaps version=\"1\">\n <ActionProfiles version=\"1\" profileName=\"default\">\n  <actionmap name=\"seat_general\">\n   <action name=\"v_eject\">\n    <rebind input=\"mo1_mouse4\" activationMode=\"press\"/>\n   </action>\n  </actionmap>\n </ActionProfiles>\n</ActionMaps>\n";
    let put = fill_text(
        mouse,
        &[("v_eject".into(), "seat_general".into(), "f9".into())],
        &[],
        &[("v_eject".into(), "mo1_mouse4".into())],
    )
    .expect("filled");
    assert!(put.contains("<rebind input=\"kb1_f9\" activationMode=\"press\"/>"), "the key carries it now: {put}");
    assert!(!put.contains("mo1_mouse4"), "{put}");
    let (back, found) = unfill_text(
        &put,
        &[("v_eject".into(), "f9".into())],
        &[],
        &[("v_eject".into(), "seat_general".into(), "mo1_mouse4".into(), "f9".into())],
        &[],
        &[],
    )
    .expect("undone");
    assert_eq!(found, ["v_eject"]);
    assert!(
        back.contains("<rebind input=\"mo1_mouse4\" activationMode=\"press\"/>"),
        "the mouse line has it again: {back}"
    );
}
