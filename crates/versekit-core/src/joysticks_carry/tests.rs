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

//! The excerpts are cut out of the real binding files of a LIVE 4.x and a PTU 5.0 installation (the doors in
//! `spaceship_general` there, no door line anywhere here); the factory settings are the two the game ships.

use super::*;
use crate::controls::Profile;
use crate::game_start;
use crate::joysticks::bindings_from_text;
use crate::paths::{ENV_INSTALL_DIR, Host};
use crate::pypath::Flavor;

/// `actionmaps.xml` of LIVE: the doors, the locks and the ports in `spaceship_general`.
const LIVE: &str = r#"<ActionMaps>
 <ActionProfiles version="1" optionsVersion="2" rebindVersion="2" profileName="default">
  <actionmap name="spaceship_general">
   <action name="v_close_all_doors">
    <rebind input="js2_ "/>
   </action>
   <action name="v_cooler_throttle_down">
    <rebind input="kb1_rctrl+6"/>
    <rebind input="js2_ "/>
   </action>
   <action name="v_lock_all_doors">
    <rebind input="js2_ "/>
   </action>
   <action name="v_self_destruct">
    <rebind input="js1_button31"/>
   </action>
   <action name="v_toggle_all_doorlocks">
    <rebind input="kb1_lalt+v"/>
   </action>
   <action name="v_toggle_all_doors">
    <rebind input="kb1_lalt+o"/>
    <rebind input="js2_button10"/>
   </action>
   <action name="v_toggle_all_portlocks">
    <rebind input="kb1_rctrl+np_1"/>
    <rebind input="js2_ "/>
   </action>
  </actionmap>
 </ActionProfiles>
</ActionMaps>
"#;

/// `actionmaps.xml` of the PTU: not one door or port action, neither here nor in the seat group.
const PTU: &str = r#"<ActionMaps>
 <ActionProfiles version="1" optionsVersion="2" rebindVersion="2" profileName="default">
  <actionmap name="seat_general">
   <action name="v_eject">
    <rebind input="js1_button31"/>
   </action>
   <action name="v_enter_remote_turret_1">
    <rebind input="kb1_np_7"/>
    <rebind input="js2_button13"/>
   </action>
  </actionmap>
  <actionmap name="spaceship_general">
   <action name="v_cooler_throttle_down">
    <rebind input="js2_ "/>
   </action>
   <action name="v_self_destruct">
    <rebind input="js1_button31"/>
   </action>
  </actionmap>
 </ActionProfiles>
</ActionMaps>
"#;

/// The factory setting of 5.0: the doors in the seat group.
fn ptu_profile() -> Profile {
    Profile::from_xml(
        r#"<ActionMaps>
          <actionmap name="spaceship_general" UILabel="@g">
            <action name="v_cooler_throttle_down" UILabel="@f" keyboard=" "/>
            <action name="v_self_destruct" UILabel="@g" keyboard=" "/>
          </actionmap>
          <actionmap name="seat_general" UILabel="@s">
            <action name="v_eject" UILabel="@h" keyboard=" "/>
            <action name="v_enter_remote_turret_1" UILabel="@t" keyboard=" "/>
            <action name="v_toggle_all_doors" UILabel="@a" keyboard=" "/>
            <action name="v_toggle_all_doorlocks" UILabel="@b" keyboard=" "/>
            <action name="v_toggle_all_portlocks" UILabel="@c" keyboard=" "/>
            <action name="v_close_all_doors" UILabel="@d" keyboard=" "/>
            <action name="v_lock_all_doors" UILabel="@e" keyboard=" "/>
          </actionmap>
        </ActionMaps>"#,
    )
    .expect("profile")
}

/// The inputs of an action in a group of a text.
fn inputs(text: &str, section: &str, action: &str) -> Vec<String> {
    bindings_from_text(text)
        .into_iter()
        .flat_map(|(id, list)| {
            list.into_iter()
                .filter(|b| b.action == action && b.section == section)
                .map(move |b| format!("{id}_{}", b.input))
        })
        .collect()
}

fn gap<'a>(gaps: &'a [Gap], action: &str) -> &'a Gap {
    gaps.iter().find(|g| g.action == action).unwrap_or_else(|| panic!("no gap for {action}: {gaps:?}"))
}

#[test]
fn the_own_bindings_of_a_file_leave_out_what_the_player_emptied() {
    let own = own_of_text(LIVE);
    let mut names: Vec<&str> = own.iter().map(|h| h.action.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "v_cooler_throttle_down",
            "v_self_destruct",
            "v_toggle_all_doorlocks",
            "v_toggle_all_doors",
            "v_toggle_all_portlocks"
        ]
    );
    let doors = own.iter().find(|h| h.action == "v_toggle_all_doors").expect("doors");
    let mut lines = doors.lines.clone();
    lines.sort();
    assert_eq!(
        (doors.group.as_str(), lines.as_slice()),
        ("spaceship_general", &["js2_button10".to_string(), "kb1_lalt+o".to_string()][..])
    );
}

#[test]
fn what_the_ptu_lost_is_found_in_the_group_the_game_names_now() {
    let gaps = diff(&own_of_text(LIVE), &own_of_text(PTU), &ptu_profile());
    let doors = gap(&gaps, "v_toggle_all_doors");
    let mut wanted = doors.wanted.clone();
    wanted.sort();
    assert_eq!(
        (doors.to.as_str(), doors.kind, wanted.as_slice()),
        ("seat_general", Kind::Missing, &["js2_button10".to_string(), "kb1_lalt+o".to_string()][..])
    );
    assert_eq!(gap(&gaps, "v_toggle_all_doorlocks").wanted, ["kb1_lalt+v"]);
    assert_eq!(gap(&gaps, "v_toggle_all_portlocks").wanted, ["kb1_rctrl+np_1"]);
    // Not only the doors: the key of the cooler is gone from the PTU file too.
    assert_eq!(gap(&gaps, "v_cooler_throttle_down").wanted, ["kb1_rctrl+6"]);
    // What both files hold alike is no gap.
    assert!(gaps.iter().all(|g| g.action != "v_self_destruct"));
    assert_eq!(count(&gaps), 2 + 1 + 1 + 1);
}

#[test]
fn another_key_of_the_same_kind_is_a_difference_and_the_same_key_on_another_stick_a_renumbering() {
    let source = own_of_text(LIVE);
    let different = PTU.replace(
        "<action name=\"v_eject\">",
        "<action name=\"v_toggle_all_doors\">\n    <rebind input=\"kb1_lctrl+o\"/>\n   </action>\n   <action name=\"v_eject\">",
    );
    let gaps = diff(&source, &own_of_text(&different), &ptu_profile());
    let doors = gap(&gaps, "v_toggle_all_doors");
    assert_eq!(doors.kind, Kind::Different);
    assert_eq!(doors.now, ["kb1_lctrl+o"]);
    assert!(doors.lost());
    let swapped = PTU.replace(
        "<action name=\"v_eject\">",
        "<action name=\"v_toggle_all_doors\">\n    <rebind input=\"js1_button10\"/>\n   </action>\n   <action name=\"v_eject\">",
    );
    let source = own_of_text(&LIVE.replace("kb1_lalt+o", "js2_button10"));
    let gaps = diff(&source, &own_of_text(&swapped), &ptu_profile());
    let doors = gap(&gaps, "v_toggle_all_doors");
    assert_eq!(doors.kind, Kind::Renumbered, "{doors:?}");
    assert!(!doors.lost());
}

#[test]
fn an_action_the_game_has_not_any_more_has_no_place_to_go() {
    let source = own_of_text(&LIVE.replace("v_toggle_all_doors", "v_gone_with_the_patch"));
    let gaps = diff(&source, &own_of_text(PTU), &ptu_profile());
    let gone = gap(&gaps, "v_gone_with_the_patch");
    assert_eq!(gone.kind, Kind::Gone);
    assert!(!gone.restorable() && !gone.lost());
    assert_eq!(count(&gaps), 1 + 1 + 1, "the gone action is not counted");
    let (new, written) = restore_text(PTU, &gaps.iter().collect::<Vec<_>>()).expect("restored");
    assert_eq!(written, 3);
    assert!(!new.contains("v_gone_with_the_patch"));
}

#[test]
fn the_doors_of_live_go_into_the_seat_group_of_the_ptu_with_keyboard_and_stick() {
    let gaps = diff(&own_of_text(LIVE), &own_of_text(PTU), &ptu_profile());
    let (new, written) = restore_text(PTU, &gaps.iter().collect::<Vec<_>>()).expect("restored");
    assert_eq!(written, 5);
    assert_eq!(inputs(&new, "seat_general", "v_toggle_all_doors"), ["kb1_lalt+o", "js2_button10"]);
    assert_eq!(inputs(&new, "seat_general", "v_toggle_all_doorlocks"), ["kb1_lalt+v"]);
    assert_eq!(inputs(&new, "seat_general", "v_toggle_all_portlocks"), ["kb1_rctrl+np_1"]);
    assert!(inputs(&new, "spaceship_general", "v_toggle_all_doors").is_empty(), "nothing goes into the old group");
    assert!(inputs(&new, "spaceship_general", "v_cooler_throttle_down").contains(&"kb1_rctrl+6".to_string()));
    // What stood in the file stays as it was.
    assert_eq!(inputs(&new, "seat_general", "v_enter_remote_turret_1"), ["kb1_np_7", "js2_button13"]);
    // Nothing is left to do afterwards.
    assert!(diff(&own_of_text(LIVE), &own_of_text(&new), &ptu_profile()).iter().all(|g| !g.lost()));
}

#[test]
fn a_key_another_action_holds_is_shown_as_a_conflict_and_not_written_over() {
    // In the PTU file the eject action holds the key the doors had.
    let taken = PTU.replace("js1_button31", "kb1_lalt+v");
    let gaps = diff(&own_of_text(LIVE), &own_of_text(&taken), &ptu_profile());
    let locks = gap(&gaps, "v_toggle_all_doorlocks");
    assert_eq!(locks.conflicts, [("kb1_lalt+v".to_string(), "v_eject".to_string())]);
    assert!(!locks.free());
    let (new, written) = restore_text(&taken, &gaps.iter().collect::<Vec<_>>()).expect("restored");
    assert!(inputs(&new, "seat_general", "v_toggle_all_doorlocks").is_empty());
    assert_eq!(inputs(&new, "seat_general", "v_eject"), ["kb1_lalt+v"]);
    assert_eq!(written, 5, "the doors, the port locks, the cooler and the self destruct; not the locked key");
}

fn held(action: &str, group: &str, lines: &[&str]) -> Held {
    Held {
        action: action.into(),
        group: group.into(),
        lines: lines.iter().map(|l| (*l).to_string()).collect(),
        ..Held::default()
    }
}

/// The PTU file with one more action in the seat group.
fn ptu_with(action: &str, inputs: &[&str]) -> String {
    let rebinds: String = inputs.iter().map(|i| format!("    <rebind input=\"{i}\"/>\n")).collect();
    PTU.replace(
        "<action name=\"v_eject\">",
        &format!("<action name=\"{action}\">\n{rebinds}   </action>\n   <action name=\"v_eject\">"),
    )
}

/// The port locks stood in two groups of 5.0, each with a key of the keyboard; now both belong to the seat group.
fn two_groups() -> Vec<Held> {
    vec![
        held("v_toggle_all_portlocks", "spaceship_general", &["kb1_rctrl+np_1"]),
        held("v_toggle_all_portlocks", "vehicle_general", &["kb1_lalt+f3"]),
    ]
}

#[test]
fn two_old_lines_of_one_kind_that_fall_into_one_group_are_one_wish_offered_once() {
    let gaps = diff(&two_groups(), &own_of_text(PTU), &ptu_profile());
    assert_eq!(gaps.len(), 1, "{gaps:?}");
    let ports = &gaps[0];
    assert_eq!(
        (ports.wanted.as_slice(), ports.spare.as_slice()),
        (&["kb1_rctrl+np_1".to_string()][..], &["kb1_lalt+f3".to_string()][..])
    );
    assert_eq!(count(&gaps), 1, "one key, not two");
    // Putting it back: nothing is left to offer, however often one looks.
    let (new, written) = restore_text(PTU, &gaps.iter().collect::<Vec<_>>()).expect("restored");
    assert_eq!(written, 1);
    assert_eq!(inputs(&new, "seat_general", "v_toggle_all_portlocks"), ["kb1_rctrl+np_1"]);
    assert!(diff(&two_groups(), &own_of_text(&new), &ptu_profile()).is_empty());
    // The file holds the other one of the two: that is there as well.
    let other = ptu_with("v_toggle_all_portlocks", &["kb1_lalt+f3"]);
    assert!(diff(&two_groups(), &own_of_text(&other), &ptu_profile()).is_empty());
    // The file holds a third key: that is a difference to the line of the ship group, listed once.
    let third = ptu_with("v_toggle_all_portlocks", &["kb1_lalt+f9"]);
    let gaps = diff(&two_groups(), &own_of_text(&third), &ptu_profile());
    assert_eq!(
        (gaps.len(), gaps[0].kind, gaps[0].wanted.as_slice()),
        (1, Kind::Different, &["kb1_rctrl+np_1".to_string()][..])
    );
}

#[test]
fn the_line_of_the_ship_group_wins_whichever_group_the_source_names_first() {
    let mut source = two_groups();
    source.reverse();
    let gaps = diff(&source, &own_of_text(PTU), &ptu_profile());
    assert_eq!(gaps[0].wanted, ["kb1_rctrl+np_1"]);
}

#[test]
fn lines_of_other_kinds_of_the_same_action_stay_wanted_next_to_the_folded_one() {
    let mut source = two_groups();
    source.push(held("v_toggle_all_portlocks", "vehicle_general", &["js2_button4", "mo1_mouse3"]));
    let gaps = diff(&source, &own_of_text(PTU), &ptu_profile());
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].wanted, ["kb1_rctrl+np_1", "js2_button4", "mo1_mouse3"]);
    assert_eq!(count(&gaps), 3);
}

#[test]
fn a_key_that_the_same_writing_moves_away_is_no_conflict_and_one_click_does_it_all() {
    // In the file the doors hold the key of the port locks; the source has the doors on another key.
    let target = ptu_with("v_toggle_all_doors", &["kb1_rctrl+np_1"]);
    let source = vec![
        held("v_toggle_all_doors", "spaceship_general", &["kb1_period"]),
        held("v_toggle_all_portlocks", "spaceship_general", &["kb1_rctrl+np_1"]),
    ];
    let gaps = diff(&source, &own_of_text(&target), &ptu_profile());
    let ports = gap(&gaps, "v_toggle_all_portlocks");
    assert!(!ports.free(), "the file as it is holds the key: {ports:?}");
    let all: Vec<&Gap> = gaps.iter().collect();
    let resolution = resolve(&own_of_text(&target), &all);
    assert!(resolution.blocked.is_empty(), "{resolution:?}");
    let (new, written) = restore_text(&target, &all).expect("restored");
    assert_eq!(written, 2);
    assert_eq!(inputs(&new, "seat_general", "v_toggle_all_doors"), ["kb1_period"]);
    assert_eq!(inputs(&new, "seat_general", "v_toggle_all_portlocks"), ["kb1_rctrl+np_1"]);
    assert!(diff(&source, &own_of_text(&new), &ptu_profile()).iter().all(|g| !g.lost()));
}

#[test]
fn a_binding_that_is_not_chosen_is_never_written_over_and_a_key_is_never_given_twice() {
    let target = ptu_with("v_toggle_all_doors", &["kb1_rctrl+np_1"]);
    let source = vec![
        held("v_toggle_all_doors", "spaceship_general", &["kb1_period"]),
        held("v_toggle_all_portlocks", "spaceship_general", &["kb1_rctrl+np_1", "js2_button4"]),
    ];
    let gaps = diff(&source, &own_of_text(&target), &ptu_profile());
    // Only the port locks are chosen: the doors keep the key, the key line stays out, the stick line goes in.
    let only: Vec<&Gap> = gaps.iter().filter(|g| g.action == "v_toggle_all_portlocks").collect();
    let resolution = resolve(&own_of_text(&target), &only);
    assert_eq!(resolution.blocked, [(0, "kb1_rctrl+np_1".to_string(), "v_toggle_all_doors".to_string())]);
    assert_eq!(resolution.applied, [(0, "js2_button4".to_string())]);
    let (new, written) = restore_text(&target, &only).expect("restored");
    assert_eq!(written, 1);
    assert_eq!(inputs(&new, "seat_general", "v_toggle_all_doors"), ["kb1_rctrl+np_1"]);
    assert_eq!(inputs(&new, "seat_general", "v_toggle_all_portlocks"), ["js2_button4"]);
    // Two chosen actions want one key: neither gets it.
    let both = vec![
        held("v_toggle_all_doors", "spaceship_general", &["kb1_period"]),
        held("v_toggle_all_doorlocks", "spaceship_general", &["kb1_period"]),
    ];
    let gaps = diff(&both, &own_of_text(PTU), &ptu_profile());
    let all: Vec<&Gap> = gaps.iter().collect();
    let resolution = resolve(&own_of_text(PTU), &all);
    assert!(resolution.applied.is_empty(), "{resolution:?}");
    assert_eq!(resolution.blocked.len(), 2);
    let (same, written) = restore_text(PTU, &all).expect("restored");
    assert_eq!((same.as_str(), written), (PTU, 0));
}

fn place(channel: &str, origin: Origin, own: bool, source: &[Held]) -> Source {
    let target = own_of_text(PTU);
    Source {
        channel: channel.into(),
        origin,
        own,
        gaps: diff(source, &target, &ptu_profile()),
        target: target.into(),
        deck: Vec::new(),
    }
}

#[test]
fn the_places_stand_in_the_order_remembered_state_copy_of_this_channel_other_channel() {
    let doors = own_of_text(LIVE);
    let sources = vec![
        place("LIVE", Origin::Channel, false, &doors),
        place("PTU", Origin::Copy, true, &doors[..2]),
        place("PTU", Origin::Remembered("10.12.2026".into()), true, &doors[..3]),
    ];
    let ranks: Vec<u8> = sources.iter().map(Source::rank).collect();
    assert_eq!(ranks, [2, 1, 0]);
    let arranged = arrange(sources);
    // The copy holds nothing the remembered state does not hold: it is left out.
    assert_eq!(arranged.iter().map(Source::rank).collect::<Vec<_>>(), [0, 2], "{arranged:?}");
}

#[test]
fn places_with_the_same_content_are_there_once_and_the_first_in_order_stays() {
    let doors = own_of_text(LIVE);
    let arranged = arrange(vec![
        place("LIVE", Origin::Channel, false, &doors),
        place("PTU", Origin::Copy, true, &doors),
        place("PTU", Origin::Remembered("10.12.2026".into()), true, &doors),
    ]);
    assert_eq!(arranged.len(), 1, "{arranged:?}");
    assert_eq!(arranged[0].origin, Origin::Remembered("10.12.2026".into()));
    // A place that holds nothing lost is not kept.
    let none = arrange(vec![place("PTU", Origin::Copy, true, &own_of_text(PTU))]);
    assert!(none.is_empty());
}

#[test]
fn a_binding_reads_as_in_the_list_of_the_actions_in_both_languages() {
    use crate::language::{Choice, set_thread_language};
    set_thread_language(Choice::De);
    assert_eq!(readable("kb1_rctrl+np_1"), "Strg rechts + Ziffernblock 1");
    assert!(readable("js2_button10").ends_with("(Stick 2)"), "{}", readable("js2_button10"));
    set_thread_language(Choice::En);
    assert_eq!(readable("kb1_rctrl+np_1"), "Right Ctrl + Numpad 1");
    assert!(readable("js2_button10").ends_with("(stick 2)"), "{}", readable("js2_button10"));
    set_thread_language(Choice::Auto);
}

/// A made-up installation under a throwaway home with a binding file; the game is quiet.
fn world(tag: &str, body: &str) -> (Paths, String) {
    let dir = crate::testdir::Dir::new(tag);
    let home = dir.path().to_string_lossy().replace('\\', "/");
    std::mem::forget(dir);
    let game = format!("{home}/StarCitizen/PTU");
    let profile = format!("{game}/USER/Client/0/Profiles/default");
    std::fs::create_dir_all(&profile).expect("folder");
    std::fs::write(format!("{profile}/actionmaps.xml"), body).expect("maps");
    std::fs::write(format!("{game}/Game.log"), "x").expect("log");
    let at = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
    std::fs::File::options()
        .write(true)
        .open(format!("{game}/Game.log"))
        .and_then(|f| f.set_modified(at))
        .expect("age");
    let vars = [
        ("VERSEKIT_HOME", home.as_str()),
        ("HOME", home.as_str()),
        (ENV_INSTALL_DIR, game.as_str()),
        (game_start::ENV_NO_PROCESS, "1"),
    ];
    (Paths::new(Host::new(Flavor::native(), &vars, &home)), format!("{profile}/actionmaps.xml"))
}

#[test]
fn the_file_gets_the_bindings_with_a_copy_beside_and_a_second_try_finds_nothing_to_do() {
    let (paths, file) = world("tueren-uebernahme", PTU);
    let source = own_of_text(LIVE);
    let gaps = plan(&paths, &ptu_profile(), &source, None, None).expect("plan");
    assert_eq!(count(&gaps), 5, "{gaps:?}");
    assert_eq!(std::fs::read_to_string(&file).expect("file"), PTU, "the plan writes nothing");
    let (done, written) = restore(&paths, &gaps.iter().collect::<Vec<_>>(), None, None).expect("written");
    assert_eq!(written, 5);
    let backup = done.backup.expect("a copy was made");
    assert_eq!(std::fs::read_to_string(&backup).expect("copy"), PTU, "the copy is the old file");
    let text = std::fs::read_to_string(&file).expect("file");
    assert_eq!(inputs(&text, "seat_general", "v_toggle_all_doors"), ["kb1_lalt+o", "js2_button10"]);
    let again = plan(&paths, &ptu_profile(), &source, None, None).expect("plan");
    assert_eq!(count(&again), 0);
    assert!(matches!(restore(&paths, &again.iter().collect::<Vec<_>>(), None, None), Err(Failure::Same)));
}

#[test]
fn the_folded_wish_is_written_once_and_the_file_asks_for_nothing_the_second_time() {
    let (paths, file) = world("tueren-gefaltet", PTU);
    let source = two_groups();
    let gaps = plan(&paths, &ptu_profile(), &source, None, None).expect("plan");
    assert_eq!(count(&gaps), 1);
    restore(&paths, &gaps.iter().collect::<Vec<_>>(), None, None).expect("written");
    let text = std::fs::read_to_string(&file).expect("file");
    assert_eq!(inputs(&text, "seat_general", "v_toggle_all_portlocks"), ["kb1_rctrl+np_1"]);
    let again = plan(&paths, &ptu_profile(), &source, None, None).expect("plan");
    assert!(again.is_empty(), "{again:?}");
    assert!(matches!(restore(&paths, &again.iter().collect::<Vec<_>>(), None, None), Err(Failure::Same)));
}

/// Two installed channels under a throwaway home: the game follows the PTU, LIVE is the other one.
fn two_channels(tag: &str) -> (Paths, String, String) {
    let dir = crate::testdir::Dir::new(tag);
    let home = dir.path().to_string_lossy().replace('\\', "/");
    std::mem::forget(dir);
    let (live, ptu) = (format!("{home}/StarCitizen/LIVE"), format!("{home}/StarCitizen/PTU"));
    for (game, body) in [(&live, LIVE), (&ptu, PTU)] {
        let profile = format!("{game}/USER/Client/0/Profiles/default");
        std::fs::create_dir_all(&profile).expect("folder");
        std::fs::write(format!("{profile}/actionmaps.xml"), body).expect("maps");
        std::fs::write(format!("{game}/Data.p4k"), "x").expect("archive");
        std::fs::write(format!("{game}/Game.log"), "x").expect("log");
        let at = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
        std::fs::File::options()
            .write(true)
            .open(format!("{game}/Game.log"))
            .and_then(|f| f.set_modified(at))
            .expect("age");
    }
    let vars = [
        ("VERSEKIT_HOME", home.as_str()),
        ("HOME", home.as_str()),
        (ENV_INSTALL_DIR, ptu.as_str()),
        (game_start::ENV_NO_PROCESS, "1"),
    ];
    (Paths::new(Host::new(Flavor::native(), &vars, &home)), live, ptu)
}

#[test]
fn the_look_offers_the_other_channel_keeps_its_bindings_and_offers_the_copy_after_its_patch() {
    let (paths, live, ptu) = two_channels("tueren-suche");
    let own = ptu_profile();
    let archive = std::cell::Cell::new(1u8);
    // Only the archive of LIVE changes with its patch.
    let mark = |folder: &str| format!("archive-{}", if folder.ends_with("LIVE") { archive.get() } else { 1 });
    let factory = Factory { own: &own, mark: &mark };
    let found = find(&paths, &factory);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        (found[0].channel.as_str(), &found[0].origin, found[0].own, found[0].lost()),
        ("LIVE", &Origin::Channel, false, 5)
    );
    // The bindings of LIVE are kept on the way.
    let store = kept(&paths);
    let of_live = store.iter().find(|k| k.channel == "LIVE").expect("kept");
    assert!(of_live.now.iter().any(|h| h.action == "v_toggle_all_doors"
        && h.lines.len() == 2
        && h.lines.contains(&"kb1_lalt+o".to_string())));
    // After putting them back nothing is offered.
    let (_, written) = restore(&paths, &found[0].gaps.iter().collect::<Vec<_>>(), None, None).expect("carried");
    assert_eq!(written, 5);
    assert!(find(&paths, &factory).is_empty(), "carried: nothing to offer");
    // LIVE gets its patch: the archive is another one and the game drops the doors from its file; the PTU file
    // loses them again. Only the copy of the state before the patch still has them.
    archive.set(2);
    let patched = LIVE.replace("v_toggle_all_doors", "v_unrelated").replace("kb1_lalt+o", "kb1_lalt+p");
    std::fs::write(format!("{live}/USER/Client/0/Profiles/default/actionmaps.xml"), patched).expect("maps");
    std::fs::write(format!("{ptu}/USER/Client/0/Profiles/default/actionmaps.xml"), PTU).expect("maps");
    let again = find(&paths, &factory);
    let copy = again.iter().find(|s| s.origin == Origin::Copy).expect("the copy offers them");
    assert_eq!(copy.channel, "LIVE");
    let doors = gap(&copy.gaps, "v_toggle_all_doors");
    assert!(doors.wanted.len() == 2 && doors.wanted.contains(&"kb1_lalt+o".to_string()), "{copy:?}");
    let store = kept(&paths);
    let of_live = store.iter().find(|k| k.channel == "LIVE").expect("kept");
    assert!(
        of_live.before.iter().any(|h| h.action == "v_toggle_all_doors" && h.lines.contains(&"kb1_lalt+o".to_string()))
    );
}

#[test]
fn a_state_that_lost_most_of_the_stick_lines_does_not_replace_the_one_kept() {
    let dir = crate::testdir::Dir::new("steuerung-schwund");
    let paths =
        Paths::new(Host::new(Flavor::native(), &[(crate::envvars::ENV_HOME, dir.path().to_str().expect("path"))], "/"));
    let held = |lines: &[&str]| {
        vec![Held {
            action: "a".into(),
            group: "seat_general".into(),
            lines: lines.iter().map(|l| l.to_string()).collect(),
            ..Held::default()
        }]
    };
    let rich = held(&["kb1_f", "js1_button1", "js1_button2", "js2_button3", "js2_button4", "gp1_button1"]);
    assert!(remember(&paths, "LIVE", "archive-1", "stamp-1", rich.clone()));
    // The file came back with a single stick line (a launcher, a reset, a faulty writing): kept state stays.
    assert!(!remember(&paths, "LIVE", "archive-1", "stamp-2", held(&["kb1_f", "js1_button1"])));
    let now = kept(&paths);
    assert_eq!((now[0].stamp.as_str(), &now[0].now), ("stamp-1", &rich), "the state with the lines stays as it is");
    // Fewer, but not far fewer: the new state counts. A keyboard-only file is no loss of stick lines to kept.
    assert!(remember(
        &paths,
        "LIVE",
        "archive-1",
        "stamp-3",
        held(&["kb1_f", "js1_button1", "js1_button2", "js2_button3"])
    ));
    assert_eq!(kept(&paths)[0].stamp, "stamp-3");
    // The first keeping of a channel is never refused.
    assert!(remember(&paths, "PTU", "archive-9", "stamp-9", held(&["kb1_f"])));
}

#[test]
fn what_was_kept_before_the_patch_stays_and_grows() {
    let dir = crate::testdir::Dir::new("tueren-sicherung");
    let root = dir.path();
    let paths =
        Paths::new(Host::new(Flavor::native(), &[(crate::envvars::ENV_HOME, root.to_str().expect("path"))], "/"));
    assert!(kept(&paths).is_empty());
    let own = own_of_text(LIVE);
    assert!(remember(&paths, "LIVE", "archive-1", "stamp-1", own.clone()));
    let first = kept(&paths);
    assert_eq!((first.len(), first[0].channel.as_str(), first[0].stamp.as_str()), (1, "LIVE", "stamp-1"));
    assert_eq!(first[0].now, own);
    assert!(first[0].before.is_empty());
    // The same archive: the bindings are replaced and nothing is moved to "before".
    assert!(remember(&paths, "LIVE", "archive-1", "stamp-2", vec![]));
    assert!(kept(&paths)[0].before.is_empty());
    // Another archive (the patch): what was held moves to "before" and stays there, whatever comes next.
    assert!(remember(&paths, "LIVE", "archive-1", "stamp-3", own.clone()));
    assert!(remember(&paths, "LIVE", "archive-2", "stamp-4", vec![]));
    assert!(remember(&paths, "LIVE", "archive-3", "stamp-5", vec![]));
    let last = kept(&paths);
    assert_eq!(last[0].before, own);
    assert!(last[0].now.is_empty());
}
