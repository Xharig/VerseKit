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

//! The legs of a session: a stay at a place, or the way from one place to the next, each with what happened in it.
//! The changes of place make the legs and are no line of their own; a way ends with the arrival at a place, and
//! every "on the way" one after the other is the same way.

use std::collections::HashMap;

use super::{Book, Event, Item, Kind, Row, Session, Topic};
use crate::location;

/// A place of a leg: what tells it apart (the learned key, or the number while the key is unknown) and its readable
/// name, `None` while the book has not learned the number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    pub key: String,
    pub name: Option<String>,
}

/// What a leg is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stretch {
    /// Before the first change of place of the session.
    Opening,
    /// At a place; `before` is the arrival of the last earlier stay at it, in this session or an earlier one.
    Stay { at: Stop, before: Option<i64> },
    /// On the way: from where it set out (`None` when the session began on the way) to where it arrived (`None`
    /// when the session ended on the way).
    Travel { from: Option<Stop>, to: Option<Stop> },
}

/// One leg of a session: from when to when, the own jumps in it and every line of the timeline in it but the
/// changes of place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leg {
    pub stretch: Stretch,
    pub from: i64,
    pub to: i64,
    pub jumps: usize,
    pub rows: Vec<Row>,
}

impl Leg {
    fn new(stretch: Stretch, from: i64) -> Leg {
        Leg { stretch, from, to: from, jumps: 0, rows: Vec::new() }
    }

    fn take(&mut self, row: Row) {
        if matches!(row.item, Item::Event(Event { kind: Kind::Jump, .. })) {
            self.jumps += 1;
        }
        self.rows.push(row);
    }
}

/// What the page shows of the lines of a leg.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lens {
    All,
    /// Only the stays at places: no way between them, no line under them. The head of a session keeps the places,
    /// the jumps and the ships.
    Travel,
    Contracts,
    Danger,
}

impl Lens {
    pub const ALL: [Lens; 4] = [Lens::All, Lens::Travel, Lens::Contracts, Lens::Danger];

    /// The name in the settings.
    pub fn stored(self) -> &'static str {
        match self {
            Lens::All => "alles",
            Lens::Travel => "reisen",
            Lens::Contracts => "auftraege",
            Lens::Danger => "gefahr",
        }
    }

    /// The view of a stored name; "stationen" is the name of the view of the versions before, which is the travels
    /// now.
    pub fn from_stored(name: &str) -> Option<Lens> {
        if name == "stationen" {
            return Some(Lens::Travel);
        }
        Lens::ALL.into_iter().find(|lens| lens.stored() == name)
    }

    /// Whether a line of `topic` stands under its leg. The changes of place make the legs and are no line; the
    /// technical lines stand in every view once `technical` is on.
    pub fn shows(self, topic: Topic, technical: bool) -> bool {
        if topic == Topic::Place || self == Lens::Travel {
            return false;
        }
        if topic.technical() {
            return technical;
        }
        match self {
            Lens::All => true,
            Lens::Travel => false,
            Lens::Contracts => matches!(topic, Topic::Contract | Topic::Find),
            Lens::Danger => matches!(topic, Topic::Death | Topic::Injury),
        }
    }

    /// Whether a leg without a line of this view still stands: the whole way is the point of everything and of the
    /// places, the others show only the legs where something of theirs happened.
    pub fn keeps_quiet_legs(self) -> bool {
        matches!(self, Lens::All | Lens::Travel)
    }

    /// Whether a leg of this kind can stand in the view at all: the travels show only the stays at places.
    pub fn shows_leg(self, stretch: &Stretch) -> bool {
        self != Lens::Travel || matches!(stretch, Stretch::Stay { .. })
    }
}

impl Topic {
    /// The lines that tell how the game ran, not what the player did: off unless asked for.
    pub fn technical(self) -> bool {
        matches!(self, Topic::Connection | Topic::Shard | Topic::Loading | Topic::Ship)
    }
}

/// Ends `leg` at `at` and keeps it; an opening with nothing in it is dropped.
fn close(out: &mut Vec<Leg>, mut leg: Leg, at: i64) {
    leg.to = at.max(leg.from);
    if leg.stretch == Stretch::Opening && leg.rows.is_empty() {
        return;
    }
    out.push(leg);
}

impl Book {
    fn stop(&self, number: &str) -> Stop {
        Stop {
            key: self.learned.get(number).cloned().unwrap_or_else(|| number.to_string()),
            name: self.place_name(number),
        }
    }

    /// The legs of a session in time order. The same place again without a change in between, every "on the way"
    /// after the first, and a way back to the place it set out from without an own jump (out of the hangar and in
    /// again) make no new leg.
    pub fn legs(&self, session: &Session) -> Vec<Leg> {
        let mut out: Vec<Leg> = Vec::new();
        let mut current = Leg::new(Stretch::Opening, session.start);
        for row in self.rows(session) {
            let number = match &row.item {
                Item::Event(Event { kind: Kind::Place, data, .. }) => data.place.clone(),
                _ => {
                    current.take(row);
                    continue;
                }
            };
            let Some(number) = number else { continue };
            let at = row.at;
            if number == location::NOWHERE {
                let from = match &current.stretch {
                    Stretch::Travel { .. } => continue,
                    Stretch::Stay { at: here, .. } => Some(here.clone()),
                    Stretch::Opening => None,
                };
                close(&mut out, current, at);
                current = Leg::new(Stretch::Travel { from, to: None }, at);
                continue;
            }
            let stop = self.stop(&number);
            match &current.stretch {
                Stretch::Stay { at: here, .. } if here.key == stop.key => continue,
                Stretch::Travel { from: Some(from), .. } if current.jumps == 0 && from.key == stop.key => {
                    let back = matches!(out.last(), Some(Leg { stretch: Stretch::Stay { at: here, .. }, .. }) if here.key == stop.key);
                    if back && let Some(mut stay) = out.pop() {
                        stay.rows.append(&mut current.rows);
                        current = stay;
                        continue;
                    }
                }
                _ => {}
            }
            if let Stretch::Travel { to, .. } = &mut current.stretch {
                *to = Some(stop.clone());
            }
            close(&mut out, current, at);
            current = Leg::new(Stretch::Stay { at: stop, before: None }, at);
        }
        close(&mut out, current, session.end);
        self.mark_earlier_stays(session, &mut out);
        out
    }

    /// Writes into each stay the arrival of the last earlier stay at the same place.
    fn mark_earlier_stays(&self, session: &Session, legs: &mut [Leg]) {
        let mut earlier: Vec<&Session> = self.sessions.iter().filter(|s| s.start < session.start).collect();
        earlier.sort_by_key(|s| s.start);
        let mut seen: HashMap<String, i64> = HashMap::new();
        for before in earlier {
            for (key, _, from, _) in self.stays(before) {
                seen.insert(key, from);
            }
        }
        for leg in legs {
            if let Stretch::Stay { at, before } = &mut leg.stretch {
                *before = seen.insert(at.key.clone(), leg.from);
            }
        }
    }
}

#[cfg(test)]
mod tests;
