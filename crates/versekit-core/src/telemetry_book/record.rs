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

//! The recorder: takes a look at the values of the stream about once a second and writes into the book what
//! changed. It knows nothing of the network or of files; the time comes with each look.

use std::time::Instant;

use super::{Book, Change, Current, Death, Session, ShipLog};
use crate::telemetry::State;
use crate::telemetry::catalog::Reading;

/// The longest step of time a look counts for; a longer gap (the computer slept) counts as this much.
pub const MAX_STEP: i64 = 5;
/// How long a change of landed to flying or back must last before it counts, in seconds.
pub const SETTLE: i64 = 2;
/// How old the last look at the ship may be for a death to take its state from it, in seconds.
pub const LOOKBACK: i64 = 15;

/// The few values of the stream the book needs, at one moment.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sample {
    /// The balance; `None` while the stream sends none (0 counts as none).
    pub balance: Option<i64>,
    /// The class of the ship, while the player sits in one.
    pub class: Option<String>,
    pub seated: bool,
    pub landed: Option<bool>,
    pub speed: Option<f64>,
    pub health: Option<f64>,
    pub shields: Option<f64>,
    /// How many deaths came since the connection.
    pub deaths: Option<u32>,
}

impl Sample {
    /// The values of a state at `now`.
    pub fn of(state: &State, now: Instant) -> Sample {
        let read = |key: &str| state.read_key(key, now);
        let number = |key: &str| read(key).and_then(|r| r.number()).filter(|v| v.is_finite());
        let text = |key: &str| match read(key) {
            Some(Reading::Text(t)) => Some(t),
            _ => None,
        };
        Sample {
            balance: match read("konto") {
                Some(Reading::Whole(v)) if v != 0 => Some(v),
                _ => None,
            },
            class: text("schiff_klasse"),
            seated: matches!(read("fortbewegung"), Some(Reading::Choice("tm_c_sitzend"))),
            landed: match read("gelandet") {
                Some(Reading::Flag(on)) => Some(on),
                _ => None,
            },
            speed: number("tempo"),
            health: number("zustand"),
            shields: number("schilde"),
            deaths: match read("ereignis_tode") {
                Some(Reading::Whole(v)) => u32::try_from(v).ok(),
                _ => None,
            },
        }
    }

    fn in_ship(&self) -> Option<&str> {
        self.class.as_deref().filter(|_| self.seated)
    }
}

/// The last look at the ship the player sat in.
#[derive(Clone, Debug)]
struct Snap {
    class: String,
    health: Option<f64>,
    shields: Option<f64>,
    at: i64,
}

/// The ship the player sits in now, with the state of landed and flying.
#[derive(Clone, Debug)]
struct Boarded {
    class: String,
    landed: Option<bool>,
    pending: Option<(bool, i64)>,
}

#[derive(Clone, Debug)]
struct Live {
    start: i64,
    last_at: i64,
    balance: Option<i64>,
    deaths: Option<u32>,
    boarded: Option<Boarded>,
    snap: Option<Snap>,
}

/// Writes what the looks show into a book.
#[derive(Clone, Debug, Default)]
pub struct Recorder {
    pub book: Book,
    live: Option<Live>,
    /// Something changed since the last save.
    dirty: bool,
    /// Something changed that should not wait for the next save: a change of the balance, a death.
    urgent: bool,
}

impl Recorder {
    pub fn new(book: Book) -> Recorder {
        Recorder { book, ..Recorder::default() }
    }

    pub fn is_live(&self) -> bool {
        self.live.is_some()
    }

    /// Whether the book changed since the last call; the second is whether the change should be saved at once.
    pub fn take_dirty(&mut self) -> (bool, bool) {
        let out = (self.dirty, self.urgent);
        self.dirty = false;
        self.urgent = false;
        out
    }

    /// Puts the "changed" mark back after [`Recorder::take_dirty`] when the change was not saved.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// A connection begins at `at`.
    pub fn begin(&mut self, at: i64) {
        if self.live.is_some() {
            self.end();
        }
        self.book.sessions.push(Session {
            start: at,
            end: at,
            balance_start: None,
            balance_end: None,
            active: Vec::new(),
        });
        self.live = Some(Live { start: at, last_at: at, balance: None, deaths: None, boarded: None, snap: None });
        self.book.trim();
        self.dirty = true;
    }

    /// The connection ends; the session ends with its last look.
    pub fn end(&mut self) {
        if let Some(live) = self.live.take() {
            if let Some(session) = self.book.sessions.last_mut() {
                session.end = live.last_at.max(session.end);
            }
            if self.book.current.take().is_some() {
                self.urgent = true;
            }
            self.dirty = true;
        }
    }

    /// One look at the values at `at` (seconds since 1970, UTC).
    pub fn observe(&mut self, sample: &Sample, at: i64) {
        let Some(mut live) = self.live.take() else { return };
        let step = (at - live.last_at).clamp(0, MAX_STEP);
        self.balance(&mut live, sample, at);
        self.ship(&mut live, sample, at, step);
        self.deaths(&mut live, sample, at);
        live.last_at = at;
        if let Some(session) = self.book.sessions.last_mut() {
            session.end = at;
        }
        self.dirty = true;
        self.live = Some(live);
    }

    fn balance(&mut self, live: &mut Live, sample: &Sample, at: i64) {
        let Some(now) = sample.balance else { return };
        let before = live.balance;
        if before.is_none() {
            // The first balance of the session: a change only when it is not the one the last session ended with.
            if let Some(last) = self.book.sessions.iter().rev().skip(1).find_map(|s| s.balance_end)
                && last != now
            {
                self.book.changes.push(Change { at, from: last, to: now, session: live.start, gap: true });
                self.urgent = true;
            }
            if let Some(session) = self.book.sessions.last_mut() {
                session.balance_start = Some(now);
            }
        } else if before != Some(now) {
            self.book.changes.push(Change {
                at,
                from: before.unwrap_or(now),
                to: now,
                session: live.start,
                gap: false,
            });
            self.urgent = true;
        }
        live.balance = Some(now);
        if let Some(session) = self.book.sessions.last_mut() {
            session.balance_end = Some(now);
            match session.active.last_mut() {
                Some((_, to)) if at - *to <= MAX_STEP => *to = at.max(*to),
                _ => session.active.push((at, at)),
            }
        }
    }

    fn ship(&mut self, live: &mut Live, sample: &Sample, at: i64, step: i64) {
        let Some(class) = sample.in_ship() else {
            live.boarded = None;
            if self.book.current.take().is_some() {
                self.urgent = true;
            }
            return;
        };
        let index = match self.book.ships.iter().position(|s| s.class == class) {
            Some(i) => i,
            None => {
                self.book.ships.push(ShipLog::new(class));
                self.book.ships.len() - 1
            }
        };
        let boarded_now = live.boarded.as_ref().is_none_or(|b| b.class != class);
        if boarded_now {
            live.boarded = Some(Boarded { class: class.to_string(), landed: None, pending: None });
            self.book.ships[index].boardings += 1;
        }
        let ship = &mut self.book.ships[index];
        ship.seated += step;
        ship.last = at;
        if let Some(speed) = sample.speed.filter(|s| *s > ship.top_speed) {
            ship.top_speed = speed;
        }
        if let Some(boarded) = live.boarded.as_mut() {
            Self::settle(boarded, sample.landed, at, ship);
            if boarded.landed == Some(false) {
                ship.flying += step;
            }
        }
        let now_current = Current { class: class.to_string(), seen: at };
        if self.book.current.as_ref().is_none_or(|c| c.class != class) {
            self.urgent = true;
        }
        self.book.current = Some(now_current);
        live.snap = Some(Snap { class: class.to_string(), health: sample.health, shields: sample.shields, at });
    }

    /// Counts a start or a landing once the new state has lasted [`SETTLE`] seconds.
    fn settle(boarded: &mut Boarded, landed: Option<bool>, at: i64, ship: &mut ShipLog) {
        let Some(raw) = landed else { return };
        match boarded.landed {
            None => {
                boarded.landed = Some(raw);
                boarded.pending = None;
            }
            Some(confirmed) if confirmed == raw => boarded.pending = None,
            Some(_) => match boarded.pending {
                Some((state, since)) if state == raw => {
                    if at - since >= SETTLE {
                        if raw {
                            ship.landings += 1;
                        } else {
                            ship.starts += 1;
                        }
                        boarded.landed = Some(raw);
                        boarded.pending = None;
                    }
                }
                _ => boarded.pending = Some((raw, at)),
            },
        }
    }

    fn deaths(&mut self, live: &mut Live, sample: &Sample, at: i64) {
        let Some(count) = sample.deaths else { return };
        let Some(seen) = live.deaths else {
            live.deaths = Some(count);
            return;
        };
        for _ in seen..count {
            let snap = live.snap.as_ref().filter(|s| at - s.at <= LOOKBACK);
            self.book.deaths.push(Death {
                at,
                ship: snap.map(|s| s.class.clone()),
                health: snap.and_then(|s| s.health),
                shields: snap.and_then(|s| s.shields),
                cause: None,
                killer: None,
                checked: false,
                session: live.start,
            });
            self.urgent = true;
        }
        live.deaths = Some(count.max(seen));
    }
}
