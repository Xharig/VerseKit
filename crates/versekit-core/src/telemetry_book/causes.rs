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

//! The cause of a death with a ship, from the `Game.log`.
//!
//! The telemetry tells that the player died and in which ship; the log tells why the ship went:
//! `<Vehicle Destroyed> Vehicle '…' [id] class 'ANVL_Lightning_F8C' (owner player [id], driver [0]) destroyed:
//! reason [Collision] level [0] -> [2] flags [4066] killer '…' [id] …`. The word after `reason` is taken as the
//! cause. Only a ship of the class the player sat in, owned by a player, within [`WINDOW`] seconds of the death
//! counts.
//!
//! The killer is kept as [`Killer`]: the handle of another player, the group of a ship or turret of the game, or
//! the class of another ship. `none`, the owner of the ship and the ship itself name nobody; the name of a ship of
//! the game whose group is not in [`NPC_GROUPS`] is left out.
//!
//! A death on foot has no such line; its cause stays unknown, nothing is guessed.

use std::sync::LazyLock;

use regex::Regex;

use super::{Book, Death};
use crate::logread;
use crate::logtime::{seconds, time_of};
use crate::paths::Paths;
use crate::play_stats;
use crate::text::decode_replace;

/// How far the destruction of the ship may lie from the death, in seconds.
pub const WINDOW: i64 = 60;
/// How long after a death the log is looked at the first time: the game writes its lines within seconds.
pub const WAIT: i64 = 45;
/// How long a death is looked at in the logs at all, in seconds.
pub const GIVE_UP: i64 = 3 * 86_400;

const MARK: &str = "<Vehicle Destroyed>";

static DESTROYED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<Vehicle Destroyed> Vehicle '[^']*' \[(\d+)\] class '([^']*)' \(owner player \[(\d+)\][^)]*\) destroyed: reason \[([^\]]*)\]")
        .expect("pattern")
});
static KILLER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"killer '([^']*)' \[(\d+)\]").expect("pattern"));
/// The serial number the game puts after the class of a ship or the name of a ship of the game.
static SERIAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"_\d{6,}$").expect("pattern"));

/// The groups the name of a ship or turret of the game can tell, as (word of the name, stored group); the first
/// one found counts.
pub const NPC_GROUPS: [(&str, &str); 10] = [
    ("PDC", "pdc"),
    ("SecurityNetwork", "sicherheitsnetz"),
    ("NineTails", "ninetails"),
    ("Vanduul", "vanduul"),
    ("VNCL", "vanduul"),
    ("Headhunters", "headhunters"),
    ("ShatteredBlade", "shatteredblade"),
    ("UEE", "uee"),
    ("Criminal", "kriminelle"),
    ("CRIM", "kriminelle"),
];

/// Who destroyed a ship.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Killer {
    /// Another player, by the handle the log names.
    Player(String),
    /// A ship or turret of the game, by its group (the second word of [`NPC_GROUPS`]).
    Npc(String),
    /// Another ship without a pilot the log names, by its class.
    Ship(String),
}

impl Killer {
    /// The kind in the file.
    pub fn kind(&self) -> &'static str {
        match self {
            Killer::Player(_) => "spieler",
            Killer::Npc(_) => "npc",
            Killer::Ship(_) => "schiff",
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Killer::Player(name) | Killer::Npc(name) | Killer::Ship(name) => name,
        }
    }

    pub fn of_stored(kind: &str, name: &str) -> Option<Killer> {
        if name.is_empty() {
            return None;
        }
        Some(match kind {
            "spieler" => Killer::Player(name.to_string()),
            "npc" => Killer::Npc(name.to_string()),
            "schiff" => Killer::Ship(name.to_string()),
            _ => return None,
        })
    }
}

/// A ship destroyed, as the log tells it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destroyed {
    /// Seconds since 1970 (UTC).
    pub at: i64,
    pub class: String,
    /// The word after `reason`: `Collision`, `Combat`, `SelfDestruct` …
    pub reason: String,
    pub killer: Option<Killer>,
}

fn all_zero(id: &str) -> bool {
    id.chars().all(|c| c == '0')
}

/// The killer of a line: its name and id, and the ids of the ship destroyed and of its owner.
pub fn killer_of(name: &str, id: &str, ship: &str, owner: &str) -> Option<Killer> {
    let name = name.trim();
    if name.is_empty() || name.eq_ignore_ascii_case("none") || all_zero(id) || id == owner || id == ship {
        return None;
    }
    let Some(serial) = SERIAL.find(name) else { return Some(Killer::Player(name.to_string())) };
    let base = &name[..serial.start()];
    let words: Vec<&str> = base.split(['_', '-']).collect();
    if words.first() == Some(&"AIModule") || words.contains(&"PU") {
        return NPC_GROUPS
            .iter()
            .find(|(word, _)| words.contains(word))
            .map(|(_, group)| Killer::Npc((*group).to_string()));
    }
    Some(Killer::Ship(base.to_string()))
}

/// The destruction a line of the log tells, if it tells one of a ship that a player owns.
pub fn destroyed_in(line: &str) -> Option<Destroyed> {
    if !line.contains(MARK) {
        return None;
    }
    let found = DESTROYED.captures(line)?;
    if all_zero(&found[3]) {
        return None;
    }
    let reason = found[4].trim();
    if reason.is_empty() {
        return None;
    }
    let killer =
        KILLER.captures(&line[found.get(0)?.end()..]).and_then(|k| killer_of(&k[1], &k[2], &found[1], &found[3]));
    Some(Destroyed { at: seconds(time_of(line))?, class: found[2].to_string(), reason: reason.to_string(), killer })
}

/// The destructions in a text of a log, in the order they stand.
pub fn destroyed_all(text: &str) -> Vec<Destroyed> {
    text.lines().filter_map(destroyed_in).collect()
}

/// The destruction that belongs to a death: the one of the ship of its class closest to the death in time.
pub fn cause_of<'a>(death: &Death, found: &'a [Destroyed]) -> Option<&'a Destroyed> {
    let class = death.ship.as_deref()?;
    found
        .iter()
        .filter(|d| d.class.eq_ignore_ascii_case(class) && (d.at - death.at).abs() <= WINDOW)
        .min_by_key(|d| (d.at - death.at).abs())
}

/// Whether the log has to be looked at for this death at `now`.
fn wants_look(death: &Death, now: i64, ended: bool) -> bool {
    death.ship.is_some()
        && death.cause.is_none()
        && !death.checked
        && now - death.at <= GIVE_UP
        && (ended || now - death.at >= WAIT)
}

/// Looks for the cause of every death of the book that has none yet: reads the logs when one is due, files the
/// cause found and marks the others as looked at. `ended` is set when the game ended: the log is complete then.
/// Returns whether anything changed.
pub fn resolve(book: &mut Book, paths: &Paths, now: i64, ended: bool) -> bool {
    if !book.deaths.iter().any(|d| wants_look(d, now, ended)) {
        return false;
    }
    let oldest = book.deaths.iter().filter(|d| wants_look(d, now, ended)).map(|d| d.at).min().unwrap_or(now);
    let found = read_logs(paths, oldest - WINDOW);
    let mut changed = false;
    for death in book.deaths.iter_mut().filter(|d| wants_look(d, now, ended)) {
        match cause_of(death, &found) {
            Some(destroyed) => {
                death.cause = Some(destroyed.reason.clone());
                death.killer.clone_from(&destroyed.killer);
            }
            // The log of a death that is not old may not hold its line yet; the end of the game is the last look.
            None if ended || now - death.at >= WAIT * 4 => death.checked = true,
            None => continue,
        }
        changed = true;
    }
    changed
}

/// The destructions of every log whose last change is not before `since`.
fn read_logs(paths: &Paths, since: i64) -> Vec<Destroyed> {
    let mut found = Vec::new();
    for file in play_stats::log_files(paths) {
        let fresh = std::fs::metadata(&file)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
            .is_none_or(|d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX) >= since);
        if !fresh {
            continue;
        }
        let _ = logread::read_all(&file, |bytes| {
            found.extend(destroyed_all(&decode_replace(bytes)));
        });
    }
    found
}
