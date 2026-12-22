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

//! The weapons the player carries on foot, from the lines of the Game.log.
//!
//! The log names every item that comes to a port of the player (`<AttachmentReceived> Player[…] Attachment[id, class,
//! number] … Port[…]`). A weapon in the hand sits at `weapon_attach_hand_right`, a stowed one at `wep_stocked_N` or
//! the hip (`wep_sidearm`). Drawing a weapon moves it from its stowed port to the hand, putting it away moves it back.
//! Magazines (`magazine_attach…`) and everything else are no weapons here. An item that comes to any other port
//! leaves the list; a new body (spawn, respawn) empties it.

use std::sync::LazyLock;

use regex::Regex;

/// The port of the weapon in the hand.
const HAND_PORT: &str = "weapon_attach_hand_right";
/// The mark of the lines that can say something about a weapon.
const ATTACHMENT_MARK: &str = "<AttachmentReceived>";
/// The port of the body: a new body is a spawn.
const BODY_PORT: &str = "Body_ItemPort";

static ATTACHMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<AttachmentReceived> Player\[([^\]]*)\] Attachment\[[^,\]]*, ([^,\]]*), (\d+)\].*?Port\[([^\]]*)\]")
        .expect("fester Ausdruck")
});

/// Where a weapon is carried, in the order the list shows them: the hand first, then the stowed ones by number, the
/// hip last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    Hand,
    Stocked(u32),
    Sidearm,
}

impl Place {
    fn of(port: &str) -> Option<Place> {
        if port == HAND_PORT {
            Some(Place::Hand)
        } else if port == "wep_sidearm" {
            Some(Place::Sidearm)
        } else {
            port.strip_prefix("wep_stocked_").and_then(|n| n.parse().ok()).map(Place::Stocked)
        }
    }
}

/// The weapons carried, taken line by line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Weapons {
    /// The item number, the class, and where it is carried.
    items: Vec<(String, String, Place)>,
}

impl Weapons {
    /// The classes of the weapons carried: the one in the hand first, then the stowed ones.
    pub fn carried(&self) -> Vec<String> {
        let mut items: Vec<&(String, String, Place)> = self.items.iter().collect();
        items.sort_by_key(|(_, _, place)| *place);
        items.into_iter().map(|(_, class, _)| class.clone()).collect()
    }

    /// Takes the lines of `text`; only the lines of the player `own` count, and none without a known name. Gives
    /// whether the list changed.
    pub fn take(&mut self, text: &str, own: Option<&str>) -> bool {
        let Some(own) = own else { return false };
        if !text.contains(ATTACHMENT_MARK) {
            return false;
        }
        let before = self.items.clone();
        for line in text.split(['\n', '\r']) {
            let Some(c) = ATTACHMENT.captures(line) else { continue };
            if !own.eq_ignore_ascii_case(&c[1]) {
                continue;
            }
            let (class, number, port) = (&c[2], &c[3], &c[4]);
            if port == BODY_PORT {
                self.items.clear();
                continue;
            }
            // The same item somewhere else is gone from its old place; so is whatever sat at the new place.
            self.items.retain(|(n, _, _)| n != number);
            if let Some(place) = Place::of(port)
                && !class.ends_with("_mag")
            {
                self.items.retain(|(_, _, p)| *p != place);
                self.items.push((number.to_string(), class.to_string(), place));
            }
        }
        self.items != before
    }
}

#[cfg(test)]
mod tests;
