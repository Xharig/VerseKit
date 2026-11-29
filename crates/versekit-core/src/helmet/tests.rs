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
use crate::logtime::seconds;

/// Lines of a real Game.log (4.10.3, LIVE): a spawn, the helmet taken off to the hook, put on again.
const SPAWN: &str = "<2026-11-29T11:59:21.741Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[body_01_noMagicPocket_929477468895, body_01_noMagicPocket, 929477468895] Status[persistent] Port[Body_ItemPort] Elapsed[75.097527] [Team_CoreGameplayFeatures][Inventory]\n\
<2026-11-29T11:59:21.741Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[rrs_specialist_heavy_helmet_03_01_01_961661159459, rrs_specialist_heavy_helmet_03_01_01, 961661159459] Status[persistent] Port[Armor_Helmet] Elapsed[75.097618] [Team_CoreGameplayFeatures][Inventory]\n";
const TO_HAND: &str = "<2026-11-29T12:37:47.109Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[rrs_specialist_heavy_helmet_03_01_01_961661159459, rrs_specialist_heavy_helmet_03_01_01, 961661159459] Status[persistent] Port[weapon_attach_hand_left] Elapsed[41.563469] [Team_CoreGameplayFeatures][Inventory]\n";
const TO_HOOK: &str = "<2026-11-29T12:37:49.123Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[rrs_specialist_heavy_helmet_03_01_01_961661159459, rrs_specialist_heavy_helmet_03_01_01, 961661159459] Status[persistent] Port[helmethook_attach] Elapsed[43.578030] [Team_CoreGameplayFeatures][Inventory]\n";
const BACK_TO_HAND: &str = "<2026-11-29T12:53:52.180Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[rrs_specialist_heavy_helmet_03_01_01_961661159459, rrs_specialist_heavy_helmet_03_01_01, 961661159459] Status[persistent] Port[weapon_attach_hand_left] Elapsed[779.722473] [Team_CoreGameplayFeatures][Inventory]\n";
const PUT_ON: &str = "<2026-11-29T12:53:54.684Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[rrs_specialist_heavy_helmet_03_01_01_961661159459, rrs_specialist_heavy_helmet_03_01_01, 961661159459] Status[persistent] Port[Armor_Helmet] Elapsed[782.226807] [Team_CoreGameplayFeatures][Inventory]\n";
/// A weapon to the hand: says nothing about the helmet.
const WEAPON: &str = "<2026-10-18T13:26:41.757Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[behr_lmg_ballistic_01_000000000000, behr_lmg_ballistic_01, 000000000000] Status[persistent] Port[wep_stocked_2] Elapsed[36.286381] [Team_CoreGameplayFeatures][Inventory]\n";

fn at(stamp: &str) -> i64 {
    seconds(stamp).expect("a stamp")
}

#[test]
fn the_helmet_is_on_after_the_spawn_off_when_it_leaves_the_head_and_on_when_it_comes_back() {
    let mut helmet = Helmet::default();
    assert_eq!(helmet.worn(), Worn::Unknown);
    assert!(helmet.take(SPAWN, Some("Xharig"), 0));
    assert_eq!(helmet.worn(), Worn::On);
    // Taken off: off from the moment it left the head, the hook does not move that moment.
    assert!(helmet.take(TO_HAND, Some("Xharig"), 0));
    assert_eq!(helmet.worn(), Worn::Off { since: at("2026-11-29T12:37:47") });
    assert!(!helmet.take(TO_HOOK, Some("Xharig"), 0), "still off");
    assert_eq!(helmet.worn(), Worn::Off { since: at("2026-11-29T12:37:47") });
    assert!(!helmet.take(BACK_TO_HAND, Some("Xharig"), 0), "in the hand is still off");
    assert!(helmet.take(PUT_ON, Some("Xharig"), 0));
    assert_eq!(helmet.worn(), Worn::On);
}

#[test]
fn the_lines_count_in_one_piece_of_text_too() {
    let mut helmet = Helmet::default();
    helmet.take(&format!("{SPAWN}{WEAPON}{TO_HAND}{TO_HOOK}"), Some("Xharig"), 0);
    assert!(matches!(helmet.worn(), Worn::Off { .. }));
    helmet.take(&format!("{BACK_TO_HAND}{PUT_ON}"), Some("Xharig"), 0);
    assert_eq!(helmet.worn(), Worn::On);
}

#[test]
fn only_the_own_player_counts_and_other_items_change_nothing() {
    let mut helmet = Helmet::default();
    assert!(!helmet.take(SPAWN, Some("Someone"), 0), "another player");
    assert_eq!(helmet.worn(), Worn::Unknown);
    helmet.take(SPAWN, Some("xharig"), 0);
    assert_eq!(helmet.worn(), Worn::On, "the name without regard to case");
    assert!(!helmet.take(WEAPON, Some("Xharig"), 0), "a weapon");
    assert!(!helmet.take("nothing\n", Some("Xharig"), 0));
    // Without a known name every line counts.
    let mut anyone = Helmet::default();
    anyone.take(&format!("{SPAWN}{TO_HAND}"), None, 0);
    assert!(matches!(anyone.worn(), Worn::Off { .. }));
}

#[test]
fn a_new_body_or_the_own_corpse_makes_the_helmet_unknown() {
    let mut helmet = Helmet::default();
    helmet.take(&format!("{SPAWN}{TO_HAND}"), Some("Xharig"), 0);
    // A new body without a helmet: nothing known, no reminder.
    let body = SPAWN.lines().next().unwrap();
    assert!(helmet.take(body, Some("Xharig"), 0));
    assert_eq!(helmet.worn(), Worn::Unknown);
    // The helmet that was off before does not count any more when it moves.
    assert!(!helmet.take(TO_HOOK, Some("Xharig"), 0));
    assert_eq!(helmet.worn(), Worn::Unknown);
    // Dead while the helmet was off: unknown until the next helmet line.
    helmet.take(&format!("{SPAWN}{TO_HAND}"), Some("Xharig"), 0);
    let corpse = "<2026-11-29T03:33:20.297Z> [Notice] <Adding non kept item [CSCActorCorpseUtils::PopulateItemPortForItemRecoveryEntitlement]> Item 'body_01_noMagicPocket_929477468895 - Class(body_01_noMagicPocket) - Context(Streamable Runtime-spawned) - Socpak()', Recorded data is: Port Name 'Body_ItemPort', Class GUID: 'dbaa8a7d-755f-4104-8b24-7b58fd1e76f6', KeptId: '929477468895' [Team_CoreGameplayFeatures][Unknown]\n";
    assert!(helmet.take(corpse, Some("Xharig"), 0));
    assert_eq!(helmet.worn(), Worn::Unknown);
    // The corpse of another body changes nothing.
    helmet.take(&format!("{SPAWN}{TO_HAND}"), Some("Xharig"), 0);
    let other = corpse.replace("929477468895", "111111111111");
    assert!(!helmet.take(&other, Some("Xharig"), 0));
}

#[test]
fn the_reminder_is_due_after_its_seconds_and_only_while_the_helmet_is_off() {
    let reminder = Reminder::default();
    let off = Worn::Off { since: 1000 };
    assert_eq!(off.due_in(&reminder, 1000), Some(60));
    assert_eq!(off.due_in(&reminder, 1059), Some(1));
    assert_eq!(off.due_in(&reminder, 1060), Some(0));
    assert_eq!(off.due_in(&reminder, 5000), Some(0));
    assert_eq!(Worn::On.due_in(&reminder, 5000), None);
    assert_eq!(Worn::Unknown.due_in(&reminder, 5000), None);
    assert_eq!(off.due_in(&Reminder { on: false, ..reminder }, 5000), None, "switched off");
    assert_eq!(off.due_in(&Reminder { after: 10, ..reminder }, 1010), Some(0));
}

#[test]
fn a_line_without_a_stamp_counts_from_now() {
    let mut helmet = Helmet::default();
    helmet.take(SPAWN, None, 0);
    let bare = TO_HAND.split_once("> ").unwrap().1;
    helmet.take(bare, None, 4242);
    assert_eq!(helmet.worn(), Worn::Off { since: 4242 });
}

#[test]
fn the_settings_come_back_inside_their_range_and_the_line_has_both_languages() {
    use crate::paths::Host;
    use crate::pypath::Flavor;
    let dir = crate::testdir::Dir::new("helm-erinnerung");
    let home = dir.path().to_string_lossy().into_owned();
    let paths = Paths::new(Host::new(Flavor::Posix, &[("HOME", &home)], &home));
    assert_eq!(Reminder::read(&paths), Reminder { on: true, after: 60, sound: false });
    paths.set_setting(keys::ON, crate::jsonio::Value::Bool(false));
    paths.set_setting(keys::AFTER, crate::jsonio::Value::int(5000));
    paths.set_setting(keys::SOUND, crate::jsonio::Value::Bool(true));
    assert_eq!(Reminder::read(&paths), Reminder { on: false, after: AFTER_RANGE.1, sound: true });
    assert_eq!(text_in(Lang::De), "Helm ab: wieder aufsetzen");
    assert_eq!(text_in(Lang::En), "Helmet off: put it back on");
}
