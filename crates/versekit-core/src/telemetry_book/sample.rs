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

//! Made-up values for the preview pages: nothing of the player's.

use super::causes::Killer;
use super::{Book, Change, Death, Session, ShipLog};

/// A book of two sessions ending at `now`, with amounts that match the bookings of the finance sample page.
pub fn book(now: i64) -> Book {
    let first = now - 2 * 86_400 - 7200;
    let second = now - 6000;
    let change = |at: i64, from: i64, to: i64, session: i64| Change { at, from, to, session, gap: false };
    let ship = |class: &str, seated: i64, flying: i64, starts: u32, landings: u32, speed: f64, last: i64| ShipLog {
        class: class.to_string(),
        seated,
        flying,
        starts,
        landings,
        boardings: starts.max(1),
        top_speed: speed,
        last,
    };
    Book {
        changes: vec![
            change(first + 1800, 1_950_000, 2_590_000, first),
            change(first + 2200, 2_590_000, 2_678_000, first),
            change(first + 2400, 2_678_000, 2_653_500, first),
            change(second + 1000, 2_653_500, 3_048_500, second),
            change(second + 1500, 3_048_500, 3_038_700, second),
            change(second + 2500, 3_038_700, 3_059_700, second),
            change(second + 3000, 3_059_700, 3_009_700, second),
            change(second + 4000, 3_009_700, 2_983_500, second),
        ],
        sessions: vec![
            Session {
                start: first,
                end: first + 7200,
                balance_start: Some(1_950_000),
                balance_end: Some(2_653_500),
                active: vec![(first, first + 7200)],
            },
            Session {
                start: second,
                end: now,
                balance_start: Some(2_653_500),
                balance_end: Some(2_983_500),
                active: vec![(second, now)],
            },
        ],
        ships: vec![
            ship("MISC_Prospector", 5400, 4300, 2, 2, 118.0, now - 7000),
            ship("ANVL_Lightning_F8C", 3100, 2600, 3, 3, 350.0, now - 600),
            ship("DRAK_Cutlass_Black", 900, 700, 1, 1, 241.0, now - 3 * 86_400),
        ],
        deaths: vec![
            Death {
                at: now - 900,
                ship: Some("ANVL_Lightning_F8C".to_string()),
                health: Some(0.0),
                shields: Some(0.0),
                cause: Some("Collision".to_string()),
                killer: Some(Killer::Npc("ninetails".to_string())),
                checked: true,
                session: second,
            },
            Death {
                at: now - 86_400,
                ship: None,
                health: None,
                shields: None,
                cause: None,
                killer: None,
                checked: true,
                session: first,
            },
        ],
        current: None,
    }
}
