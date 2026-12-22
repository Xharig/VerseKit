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

/// Lines of a real Game.log (LIVE): the weapons stowed at the spawn, the rifle drawn, put away again, the sniper
/// drawn; a magazine and a helmet in between.
const SNIPER_STOWED: &str = "<2026-12-20T19:56:28.890Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[behr_sniper_ballistic_01_black01_1003117717625, behr_sniper_ballistic_01_black01, 1003117717625] Status[persistent] Port[wep_stocked_3] Elapsed[0.000038] [Team_CoreGameplayFeatures][Inventory]\n";
const LMG_STOWED: &str = "<2026-12-20T19:56:28.890Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[behr_lmg_ballistic_01_1003117717630, behr_lmg_ballistic_01, 1003117717630] Status[persistent] Port[wep_stocked_2] Elapsed[0.000120] [Team_CoreGameplayFeatures][Inventory]\n";
const LMG_DRAWN: &str = "<2026-12-20T20:26:25.562Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[behr_lmg_ballistic_01_1003117717630, behr_lmg_ballistic_01, 1003117717630] Status[persistent] Port[weapon_attach_hand_right] Elapsed[8.231434] [Team_CoreGameplayFeatures][Inventory]\n";
const SNIPER_DRAWN: &str = "<2026-12-20T20:28:37.030Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[behr_sniper_ballistic_01_black01_1003117717625, behr_sniper_ballistic_01_black01, 1003117717625] Status[persistent] Port[weapon_attach_hand_right] Elapsed[139.699875] [Team_CoreGameplayFeatures][Inventory]\n";
const LMG_AWAY: &str = "<2026-12-20T20:28:36.880Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[behr_lmg_ballistic_01_1003117717630, behr_lmg_ballistic_01, 1003117717630] Status[persistent] Port[wep_stocked_2] Elapsed[139.550034] [Team_CoreGameplayFeatures][Inventory]\n";
const MAGAZINE: &str = "<2026-12-20T19:56:29.100Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[behr_lmg_ballistic_01_mag_1003117717999, behr_lmg_ballistic_01_mag, 1003117717999] Status[persistent] Port[magazine_attach_2] Elapsed[0.1] [Team_CoreGameplayFeatures][Inventory]\n";
const MAGAZINE_AT_HAND: &str = "<2026-12-20T19:56:29.200Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[behr_lmg_ballistic_01_mag_1003117717998, behr_lmg_ballistic_01_mag, 1003117717998] Status[persistent] Port[weapon_attach_hand_right] Elapsed[0.2] [Team_CoreGameplayFeatures][Inventory]\n";
const HELMET: &str = "<2026-12-20T19:56:29.300Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[rrs_specialist_heavy_helmet_03_01_01_961661159459, rrs_specialist_heavy_helmet_03_01_01, 961661159459] Status[persistent] Port[weapon_attach_hand_left] Elapsed[0.3] [Team_CoreGameplayFeatures][Inventory]\n";
const SPAWN: &str = "<2026-12-20T21:00:00.000Z> [Notice] <AttachmentReceived> Player[Xharig] Attachment[body_01_noMagicPocket_929477468895, body_01_noMagicPocket, 929477468895] Status[persistent] Port[Body_ItemPort] Elapsed[1.0] [Team_CoreGameplayFeatures][Inventory]\n";

fn carried(text: &str) -> Vec<String> {
    let mut weapons = Weapons::default();
    weapons.take(text, Some("Xharig"));
    weapons.carried()
}

#[test]
fn the_weapon_in_the_hand_comes_first_then_the_stowed_ones() {
    assert_eq!(
        carried(&format!("{SNIPER_STOWED}{LMG_STOWED}")),
        ["behr_lmg_ballistic_01", "behr_sniper_ballistic_01_black01"]
    );
    assert_eq!(
        carried(&format!("{SNIPER_STOWED}{LMG_STOWED}{LMG_DRAWN}")),
        ["behr_lmg_ballistic_01", "behr_sniper_ballistic_01_black01"],
        "drawn: the same weapons, the one in the hand first"
    );
    // The rifle goes away, the sniper is drawn: the sniper leads, the rifle is stowed.
    assert_eq!(
        carried(&format!("{SNIPER_STOWED}{LMG_STOWED}{LMG_DRAWN}{LMG_AWAY}{SNIPER_DRAWN}")),
        ["behr_sniper_ballistic_01_black01", "behr_lmg_ballistic_01"]
    );
}

#[test]
fn magazines_and_other_items_are_no_weapons() {
    assert_eq!(carried(&format!("{LMG_STOWED}{MAGAZINE}{MAGAZINE_AT_HAND}{HELMET}")), ["behr_lmg_ballistic_01"]);
}

#[test]
fn only_the_own_player_counts_and_none_without_a_name() {
    let mut weapons = Weapons::default();
    assert!(!weapons.take(LMG_STOWED, Some("Someone")), "another player");
    assert!(!weapons.take(LMG_STOWED, None), "no name known: nothing counts");
    assert!(weapons.carried().is_empty());
    assert!(weapons.take(LMG_STOWED, Some("xharig")), "the name without regard to case");
    assert!(!weapons.take(LMG_STOWED, Some("Xharig")), "the same line again changes nothing");
}

#[test]
fn a_new_body_empties_the_list_and_a_weapon_moved_elsewhere_leaves_it() {
    assert!(carried(&format!("{SNIPER_STOWED}{LMG_STOWED}{SPAWN}")).is_empty());
    assert_eq!(carried(&format!("{SNIPER_STOWED}{LMG_STOWED}{SPAWN}{LMG_STOWED}")), ["behr_lmg_ballistic_01"]);
    let to_backpack = LMG_STOWED.replace("wep_stocked_2", "backpack");
    assert_eq!(carried(&format!("{SNIPER_STOWED}{LMG_STOWED}{to_backpack}")), ["behr_sniper_ballistic_01_black01"]);
}
