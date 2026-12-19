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

//! The book the game telemetry writes while VerseKit reads it (`telemetriebuch.json`): every change of the balance
//! with its time, the sessions with the time the balance was read, the flight time, starts, landings and top speed
//! per ship, and the deaths with the state of the ship and, where the `Game.log` tells it, the cause and who
//! destroyed the ship (the handle of another player can stand there).
//!
//! ⚠ Only what the stream shows is written. A balance of 0 counts as "not read" (the stream sends 0 outside the
//! game). The reason of a change comes from the bookings of the `Game.log` ([`profit`]); a change without a
//! matching booking has no reason. The file stays on this computer and nothing sends it anywhere.
//!
//! ⚠ Only one process writes it ([`service`]); the pages only read it.

pub mod causes;
pub mod profit;
pub mod record;
pub mod sample;
pub mod service;
pub mod ships;
pub mod spawns;

use crate::jsonio::{self, Map, Value};
use crate::mission_log::get;
use crate::paths::Paths;
use crate::playtime::{number, write_beside};

pub const FILE: &str = "telemetriebuch.json";
pub const FORMAT: i64 = 1;
/// The most changes of the balance the file keeps; the oldest go first.
pub const MAX_CHANGES: usize = 20_000;
/// The most deaths and sessions the file keeps.
pub const MAX_DEATHS: usize = 2_000;
pub const MAX_SESSIONS: usize = 2_000;
/// How long the ship the player sits in counts as the current one after it was last seen, in seconds.
pub const CURRENT_FRESH: i64 = 120;

/// A change of the balance (aUEC).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// Seconds since 1970 (UTC).
    pub at: i64,
    pub from: i64,
    pub to: i64,
    /// The start of the session it happened in.
    pub session: i64,
    /// The balance was different when the next session began than when the one before ended: the change
    /// happened while nothing was read, `at` is the start of that session.
    pub gap: bool,
}

impl Change {
    pub fn delta(&self) -> i64 {
        self.to - self.from
    }
}

/// One connection to the stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub start: i64,
    pub end: i64,
    /// The first and the last balance read.
    pub balance_start: Option<i64>,
    pub balance_end: Option<i64>,
    /// The stretches of time in which a balance was read: the time in the game.
    pub active: Vec<(i64, i64)>,
}

impl Session {
    pub fn active_seconds(&self) -> i64 {
        self.active.iter().map(|(from, to)| to - from).sum()
    }
}

/// What the book knows of one ship class.
#[derive(Clone, Debug, PartialEq)]
pub struct ShipLog {
    pub class: String,
    /// Seconds seated in it.
    pub seated: i64,
    /// Seconds seated in it and not landed.
    pub flying: i64,
    pub starts: u32,
    pub landings: u32,
    pub boardings: u32,
    /// The highest `speed` of the stream while seated, m/s.
    pub top_speed: f64,
    /// The last moment seated in it.
    pub last: i64,
}

impl ShipLog {
    pub fn new(class: &str) -> ShipLog {
        ShipLog {
            class: class.to_string(),
            seated: 0,
            flying: 0,
            starts: 0,
            landings: 0,
            boardings: 0,
            top_speed: 0.0,
            last: 0,
        }
    }
}

/// A death.
#[derive(Clone, Debug, PartialEq)]
pub struct Death {
    pub at: i64,
    /// The class of the ship the player sat in just before; `None` on foot.
    pub ship: Option<String>,
    /// The state (0 to 1) and the shields (0 to 1) of that ship at the last look before.
    pub health: Option<f64>,
    pub shields: Option<f64>,
    /// The word of the `Game.log` for why the ship was destroyed; `None` while unknown.
    pub cause: Option<String>,
    /// Who destroyed that ship, where the `Game.log` names someone else than the player.
    pub killer: Option<causes::Killer>,
    /// The logs were looked at and tell nothing.
    pub checked: bool,
    pub session: i64,
}

/// The ship the player sits in right now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Current {
    pub class: String,
    pub seen: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub changes: Vec<Change>,
    pub sessions: Vec<Session>,
    pub ships: Vec<ShipLog>,
    pub deaths: Vec<Death>,
    pub current: Option<Current>,
}

fn int(value: i64) -> Value {
    Value::int(value)
}

fn opt_int(value: Option<i64>) -> Value {
    value.map_or(Value::Null, Value::int)
}

fn opt_float(value: Option<f64>) -> Value {
    value.map_or(Value::Null, Value::Float)
}

fn whole(value: Option<&Value>) -> Option<i64> {
    number(value).map(|n| n as i64)
}

fn items(map: &Map, key: &str) -> Vec<Value> {
    match get(map, key) {
        Some(Value::Array(items)) => items.clone(),
        _ => Vec::new(),
    }
}

impl Book {
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty() && self.sessions.is_empty() && self.ships.is_empty() && self.deaths.is_empty()
    }

    pub fn ship(&self, class: &str) -> Option<&ShipLog> {
        self.ships.iter().find(|s| s.class == class)
    }

    /// The class of the ship the player sits in at `now`, while the book saw it recently.
    pub fn current_class(&self, now: i64) -> Option<&str> {
        self.current.as_ref().filter(|c| (0..=CURRENT_FRESH).contains(&(now - c.seen))).map(|c| c.class.as_str())
    }

    /// The last moment the player sat in the ship of the hangar called `name`.
    pub fn last_flown(&self, name: &str) -> Option<i64> {
        self.ships.iter().filter(|s| s.last > 0 && ships::is_same(&s.class, name)).map(|s| s.last).max()
    }

    /// The seconds of the sessions in which a balance was read, within `from` (included) to `to` (excluded).
    pub fn active_seconds(&self, from: i64, to: i64) -> i64 {
        self.sessions.iter().flat_map(|s| &s.active).map(|(a, b)| (*b.min(&to) - *a.max(&from)).max(0)).sum()
    }

    pub fn to_map(&self) -> Map {
        let changes = self
            .changes
            .iter()
            .map(|c| Value::Array(vec![int(c.at), int(c.from), int(c.to), int(c.session), Value::Bool(c.gap)]))
            .collect();
        let sessions = self
            .sessions
            .iter()
            .map(|s| {
                let active = s.active.iter().map(|(a, b)| Value::Array(vec![int(*a), int(*b)])).collect();
                Value::Object(vec![
                    ("von".into(), int(s.start)),
                    ("bis".into(), int(s.end)),
                    ("konto_von".into(), opt_int(s.balance_start)),
                    ("konto_bis".into(), opt_int(s.balance_end)),
                    ("aktiv".into(), Value::Array(active)),
                ])
            })
            .collect();
        let ships = self
            .ships
            .iter()
            .map(|s| {
                Value::Object(vec![
                    ("klasse".into(), Value::str(s.class.as_str())),
                    ("sitzzeit".into(), int(s.seated)),
                    ("flugzeit".into(), int(s.flying)),
                    ("starts".into(), int(i64::from(s.starts))),
                    ("landungen".into(), int(i64::from(s.landings))),
                    ("einstiege".into(), int(i64::from(s.boardings))),
                    ("tempo_max".into(), Value::Float(s.top_speed)),
                    ("zuletzt".into(), int(s.last)),
                ])
            })
            .collect();
        let deaths = self
            .deaths
            .iter()
            .map(|d| {
                Value::Object(vec![
                    ("wann".into(), int(d.at)),
                    ("schiff".into(), d.ship.as_deref().map_or(Value::Null, Value::str)),
                    ("zustand".into(), opt_float(d.health)),
                    ("schilde".into(), opt_float(d.shields)),
                    ("ursache".into(), d.cause.as_deref().map_or(Value::Null, Value::str)),
                    (
                        "verursacher".into(),
                        d.killer.as_ref().map_or(Value::Null, |k| {
                            Value::Object(vec![
                                ("art".into(), Value::str(k.kind())),
                                ("name".into(), Value::str(k.name())),
                            ])
                        }),
                    ),
                    ("geprueft".into(), Value::Bool(d.checked)),
                    ("sitzung".into(), int(d.session)),
                ])
            })
            .collect();
        let current = match &self.current {
            Some(c) => {
                Value::Object(vec![("klasse".into(), Value::str(c.class.as_str())), ("gesehen".into(), int(c.seen))])
            }
            None => Value::Null,
        };
        vec![
            ("konto".into(), Value::Array(changes)),
            ("sitzungen".into(), Value::Array(sessions)),
            ("schiffe".into(), Value::Array(ships)),
            ("tode".into(), Value::Array(deaths)),
            ("aktuell".into(), current),
        ]
    }

    /// The book of a stored file; what cannot be read is left out.
    pub fn from_map(map: &Map) -> Book {
        let changes = items(map, "konto")
            .iter()
            .filter_map(|v| {
                let Value::Array(f) = v else { return None };
                Some(Change {
                    at: whole(f.first())?,
                    from: whole(f.get(1))?,
                    to: whole(f.get(2))?,
                    session: whole(f.get(3))?,
                    gap: matches!(f.get(4), Some(Value::Bool(true))),
                })
            })
            .collect();
        let sessions = items(map, "sitzungen")
            .iter()
            .filter_map(|v| {
                let Value::Object(m) = v else { return None };
                let active = items(m, "aktiv")
                    .iter()
                    .filter_map(|p| match p {
                        Value::Array(p) => Some((whole(p.first())?, whole(p.get(1))?)),
                        _ => None,
                    })
                    .collect();
                Some(Session {
                    start: whole(get(m, "von"))?,
                    end: whole(get(m, "bis"))?,
                    balance_start: whole(get(m, "konto_von")),
                    balance_end: whole(get(m, "konto_bis")),
                    active,
                })
            })
            .collect();
        let ships = items(map, "schiffe")
            .iter()
            .filter_map(|v| {
                let Value::Object(m) = v else { return None };
                let Some(Value::Str(class)) = get(m, "klasse") else { return None };
                let count = |key: &str| u32::try_from(whole(get(m, key)).unwrap_or(0).max(0)).unwrap_or(u32::MAX);
                Some(ShipLog {
                    class: class.clone(),
                    seated: whole(get(m, "sitzzeit")).unwrap_or(0),
                    flying: whole(get(m, "flugzeit")).unwrap_or(0),
                    starts: count("starts"),
                    landings: count("landungen"),
                    boardings: count("einstiege"),
                    top_speed: number(get(m, "tempo_max")).filter(|s| s.is_finite()).unwrap_or(0.0),
                    last: whole(get(m, "zuletzt")).unwrap_or(0),
                })
            })
            .collect();
        let deaths = items(map, "tode")
            .iter()
            .filter_map(|v| {
                let Value::Object(m) = v else { return None };
                let text = |key: &str| match get(m, key) {
                    Some(Value::Str(s)) => Some(s.clone()),
                    _ => None,
                };
                Some(Death {
                    at: whole(get(m, "wann"))?,
                    ship: text("schiff"),
                    health: number(get(m, "zustand")),
                    shields: number(get(m, "schilde")),
                    cause: text("ursache"),
                    killer: match get(m, "verursacher") {
                        Some(Value::Object(k)) => match (get(k, "art"), get(k, "name")) {
                            (Some(Value::Str(kind)), Some(Value::Str(name))) => causes::Killer::of_stored(kind, name),
                            _ => None,
                        },
                        _ => None,
                    },
                    checked: matches!(get(m, "geprueft"), Some(Value::Bool(true))),
                    session: whole(get(m, "sitzung")).unwrap_or(0),
                })
            })
            .collect();
        let current = match get(map, "aktuell") {
            Some(Value::Object(m)) => match (get(m, "klasse"), whole(get(m, "gesehen"))) {
                (Some(Value::Str(class)), Some(seen)) => Some(Current { class: class.clone(), seen }),
                _ => None,
            },
            _ => None,
        };
        Book { changes, sessions, ships, deaths, current }
    }

    /// Drops the oldest entries beyond the limits.
    pub fn trim(&mut self) {
        fn cut<T>(list: &mut Vec<T>, most: usize) {
            if list.len() > most {
                list.drain(..list.len() - most);
            }
        }
        cut(&mut self.changes, MAX_CHANGES);
        cut(&mut self.deaths, MAX_DEATHS);
        cut(&mut self.sessions, MAX_SESSIONS);
    }
}

/// Reads the book; an empty one where the file is missing or unreadable.
pub fn load(paths: &Paths) -> Book {
    let valid = |d: &Value| matches!(d, Value::Object(_));
    match jsonio::load_json(&paths.app_file(FILE), Some(&valid), "telemetriebuch.load") {
        Some(Value::Object(map)) => Book::from_map(&map),
        _ => Book::default(),
    }
}

/// Writes first beside, then renames; reports a failure.
pub fn save(paths: &Paths, book: &Book) -> bool {
    let _guard = jsonio::lock_saves();
    let mut map = book.to_map();
    write_beside(paths, FILE, &mut map, FORMAT, "telemetriebuch.save")
}

#[cfg(test)]
mod tests;
