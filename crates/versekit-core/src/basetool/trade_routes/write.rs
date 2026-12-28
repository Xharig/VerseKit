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

//! The writes of the trade routes: each is one wish of the member under one `Idempotency-Key`.
//!
//! Two of them must not happen twice and are held until their outcome is known: saving a route (after a lost answer
//! the desk reads the list first, and nothing is saved while the route may be there already) and starting a flight
//! (its `startId` stays until a flight or `TRADE_ROUTE_FLIGHT_START_USED` came back, a refusal only changes the key).
//! All others carry a counter of the Basetool, so after a lost answer reading again tells what happened.

use std::collections::BTreeSet;

use crate::basetool::bank::path_segment;
use crate::basetool::connection::{Connection, new_idempotency_key};
use crate::basetool::error::ApiError;
use crate::basetool::trade_routes::model::{
    Flight, LoadingJob, Mark, Report, SavedRoute, Scale, Side, rows, text, whole,
};
use crate::basetool::trade_routes::wish::reference;
use crate::basetool::trade_routes::{FLIGHT, HISTORY, REPORTS, SAVED, quiet};
use crate::jsonio::{Map, Value};

/// The longest name and the longest note of a saved route.
pub const NAME_MAX: usize = 80;
pub const NOTE_MAX: usize = 500;
/// The most SCU and the highest price a tick can carry.
pub const TICK_SCU_MAX: i64 = 200_000;
pub const TICK_PRICE_MAX: i64 = 999_999_999;

/// The start id is used up: its flight has ended.
pub const START_USED: &str = "TRADE_ROUTE_FLIGHT_START_USED";
/// A flight runs already; it is never replaced.
pub const FLIGHT_RUNNING: &str = "TRADE_ROUTE_FLIGHT_RUNNING";

/// What is written. ⚠ Names and notes are the member's words: no `Debug`.
#[derive(Clone, PartialEq)]
pub enum Write {
    Save {
        job: String,
        route: i64,
        name: String,
        note: String,
    },
    Label {
        id: String,
        name: String,
        note: String,
        version: i64,
    },
    Content {
        id: String,
        job: String,
        route: i64,
        version: i64,
    },
    DeleteSaved {
        id: String,
        version: i64,
    },
    Start {
        start_id: String,
        job: String,
        route: i64,
    },
    /// One step on or back.
    Step {
        flight: String,
        from: i64,
        to: i64,
        counter: i64,
    },
    /// Without a quantity or a price the plan counts.
    Tick {
        job: String,
        ticked: bool,
        scu: Option<i64>,
        price: Option<i64>,
        version: i64,
    },
    /// Every mark of the flight: the list replaces the one over there.
    Marks {
        flight: String,
        marks: Vec<Mark>,
        counter: i64,
    },
    Undo {
        flight: String,
        counter: i64,
    },
    Redo {
        flight: String,
        counter: i64,
    },
    Finish {
        flight: String,
        counter: i64,
    },
    Abandon {
        flight: String,
        counter: i64,
    },
    DeleteFlown {
        id: String,
    },
    Report {
        scale: Scale,
        terminal: String,
        goods: Option<(String, Side)>,
        value: i64,
    },
    DeleteReport {
        id: String,
    },
}

impl Write {
    /// One step from where the flight stands, `None` where there is none.
    pub fn step(flight: &Flight, forward: bool) -> Option<Write> {
        let to = flight.step + if forward { 1 } else { -1 };
        (0..=flight.last_step()).contains(&to).then(|| Write::Step {
            flight: flight.id.clone(),
            from: flight.step,
            to,
            counter: flight.step_counter,
        })
    }

    /// Ticks a loading job, or takes the tick back. A quantity or price equal to the plan is left out.
    pub fn tick(job: &LoadingJob, ticked: bool, scu: Option<i64>, price: Option<i64>) -> Write {
        Write::Tick {
            job: job.id.clone(),
            ticked,
            scu: scu.filter(|s| ticked && Some(*s) != job.planned_scu),
            price: price.filter(|p| ticked && Some(*p) != job.planned_price),
            version: job.version,
        }
    }

    /// Marks one thing at one terminal as sold out (`remaining` SCU left), or takes the mark away; every other
    /// mark of the flight goes along unchanged.
    ///
    /// ⚠ The list replaces the one over there, so a mark that is missing in it is deleted. `None` when the flight has
    /// one VerseKit does not understand in full: then the marks are changed in the Basetool only.
    pub fn mark(flight: &Flight, terminal: &str, commodity: &str, side: Side, remaining: Option<i64>) -> Option<Write> {
        if side == Side::Unknown || !flight.route.marks.iter().all(Mark::known) {
            return None;
        }
        let mut marks: Vec<Mark> = flight
            .route
            .marks
            .iter()
            .filter(|m| !(m.terminal == terminal && m.commodity == commodity && m.side == side))
            .cloned()
            .collect();
        if remaining.is_some() {
            marks.push(Mark { terminal: terminal.into(), commodity: commodity.into(), side, remaining });
        }
        Some(Write::Marks { flight: flight.id.clone(), marks, counter: flight.route_counter })
    }

    fn path(&self) -> String {
        match self {
            Write::Save { .. } => SAVED.to_string(),
            Write::Label { id, .. } => format!("{SAVED}/{}/label", path_segment(id)),
            Write::Content { id, .. } => format!("{SAVED}/{}/content", path_segment(id)),
            Write::DeleteSaved { id, .. } => format!("{SAVED}/{}/delete", path_segment(id)),
            Write::Start { .. } => FLIGHT.to_string(),
            Write::Step { .. } => format!("{FLIGHT}/position"),
            Write::Tick { job, .. } => format!("{FLIGHT}/loading-jobs/{}", path_segment(job)),
            Write::Marks { .. } => format!("{FLIGHT}/marks"),
            Write::Undo { .. } => format!("{FLIGHT}/undo"),
            Write::Redo { .. } => format!("{FLIGHT}/redo"),
            Write::Finish { .. } => format!("{FLIGHT}/finish"),
            Write::Abandon { .. } => format!("{FLIGHT}/abandon"),
            Write::DeleteFlown { id } => format!("{HISTORY}/{}/delete", path_segment(id)),
            Write::Report { .. } => REPORTS.to_string(),
            Write::DeleteReport { id } => format!("{REPORTS}/{}/delete", path_segment(id)),
        }
    }

    fn body(&self) -> Value {
        let int = |key: &str, n: i64| (key.to_string(), Value::int(n));
        let word = |key: &str, s: &str| (key.to_string(), Value::str(s));
        let label = |name: &str, note: &str| -> Map {
            let note = crate::text::py_strip(note);
            vec![
                word("name", crate::text::py_strip(name)),
                ("note".into(), if note.is_empty() { Value::Null } else { Value::str(note) }),
            ]
        };
        Value::Object(match self {
            Write::Save { job, route, name, note } => {
                let mut out = vec![word("jobId", job), int("routeIndex", *route)];
                out.extend(label(name, note));
                out
            }
            Write::Label { name, note, version, .. } => {
                let mut out = label(name, note);
                out.push(int("labelVersion", *version));
                out
            }
            Write::Content { job, route, version, .. } => {
                vec![word("jobId", job), int("routeIndex", *route), int("contentVersion", *version)]
            }
            Write::DeleteSaved { version, .. } => vec![int("contentVersion", *version)],
            Write::Start { start_id, job, route } => {
                vec![word("startId", start_id), word("jobId", job), int("routeIndex", *route)]
            }
            Write::Step { flight, from, to, counter } => {
                vec![word("flightId", flight), int("fromStep", *from), int("toStep", *to), int("stepCounter", *counter)]
            }
            Write::Tick { ticked, scu, price, version, .. } => {
                let mut out = vec![("ticked".into(), Value::Bool(*ticked))];
                out.extend(scu.map(|n| int("actualScu", n)));
                out.extend(price.map(|n| int("actualPrice", n)));
                out.push(int("version", *version));
                out
            }
            Write::Marks { flight, marks, counter } => {
                let marks = marks
                    .iter()
                    .map(|m| {
                        Value::Object(vec![
                            ("terminal".into(), reference(&m.terminal)),
                            ("commodity".into(), reference(&m.commodity)),
                            word("side", m.side.code()),
                            ("remainingScu".into(), m.remaining.map_or(Value::Null, Value::int)),
                        ])
                    })
                    .collect();
                vec![word("flightId", flight), ("marks".into(), Value::Array(marks)), int("routeCounter", *counter)]
            }
            Write::Undo { flight, counter }
            | Write::Redo { flight, counter }
            | Write::Finish { flight, counter }
            | Write::Abandon { flight, counter } => vec![word("flightId", flight), int("routeCounter", *counter)],
            Write::DeleteFlown { .. } | Write::DeleteReport { .. } => Vec::new(),
            Write::Report { scale, terminal, goods, value } => {
                let mut out = vec![word("scale", scale.code()), ("terminal".into(), reference(terminal))];
                if let Some((commodity, side)) = goods.as_ref().filter(|_| *scale == Scale::Availability) {
                    out.push(("commodity".into(), reference(commodity)));
                    out.push(word("side", side.code()));
                }
                out.push(int("value", *value));
                out
            }
        })
    }

    /// The writes of the flight, which another device may have moved on meanwhile.
    pub fn of_the_flight(&self) -> bool {
        matches!(
            self,
            Write::Start { .. }
                | Write::Step { .. }
                | Write::Tick { .. }
                | Write::Marks { .. }
                | Write::Undo { .. }
                | Write::Redo { .. }
                | Write::Finish { .. }
                | Write::Abandon { .. }
        )
    }

    pub fn of_the_saved(&self) -> bool {
        matches!(self, Write::Save { .. } | Write::Label { .. } | Write::Content { .. } | Write::DeleteSaved { .. })
    }
}

/// Why a name or a note cannot be saved, as a text key.
pub fn check_label(name: &str, note: &str) -> Option<&'static str> {
    let name = crate::text::py_strip(name);
    if name.is_empty() {
        return Some("s_hr_f_name");
    }
    (name.chars().count() > NAME_MAX || crate::text::py_strip(note).chars().count() > NOTE_MAX).then_some("s_hr_f_lang")
}

/// What a write answered.
#[derive(Clone, PartialEq)]
pub enum Written {
    Flight(Box<Flight>),
    /// The flight ended; the entry of the history it became.
    Ended(String),
    /// The saved route with its two counters.
    Saved {
        id: String,
        label: i64,
        content: i64,
    },
    Report(Report),
    /// Something was deleted.
    Gone,
}

/// A saving whose outcome is open, as it is kept over a restart: the name only as its fingerprint, for names are the
/// member's words and stay out of every file.
#[derive(Clone, PartialEq)]
pub struct OpenSaving {
    pub key: String,
    pub known: BTreeSet<String>,
    pub name: String,
}

/// What a name is told by without being written down; the key in it keeps it from being looked up in a list of names.
fn fingerprint(key: &str, name: &str) -> String {
    let words = format!("{key} {}", crate::text::py_strip(name));
    let hash = crate::basetool::jose::sha256(words.as_bytes());
    crate::basetool::jose::b64url_encode(&hash)
}

impl OpenSaving {
    pub fn of(held: &Held) -> Option<OpenSaving> {
        let Write::Save { name, .. } = &held.write else { return None };
        Some(OpenSaving { key: held.key.clone(), known: held.known.clone(), name: fingerprint(&held.key, name) })
    }

    /// The route that came of it: one that was not there before and has its name.
    pub fn found_in<'a>(&self, saved: &'a [SavedRoute]) -> Option<&'a SavedRoute> {
        saved.iter().find(|r| !self.known.contains(&r.id) && fingerprint(&self.key, &r.name) == self.name)
    }

    fn json(&self) -> Value {
        Value::Object(vec![
            ("schluessel".into(), Value::str(&self.key)),
            ("name".into(), Value::str(&self.name)),
            ("bekannt".into(), Value::Array(self.known.iter().map(Value::str).collect())),
        ])
    }

    fn parse(value: &Value) -> Option<OpenSaving> {
        let known = rows(value, "bekannt").iter().filter_map(Value::as_str).map(str::to_string).collect();
        let out = OpenSaving { key: text(value, "schluessel"), known, name: text(value, "name") };
        (!out.key.is_empty() && !out.name.is_empty()).then_some(out)
    }
}

/// What is open, as it is kept over a restart: ids only. `None` when nothing is.
pub fn open_json(saving: Option<&OpenSaving>, starts: &[Held]) -> Option<Value> {
    let starts: Vec<Value> = starts
        .iter()
        .filter_map(|held| match &held.write {
            Write::Start { start_id, job, route } => Some(Value::Object(vec![
                ("start".into(), Value::str(start_id)),
                ("schluessel".into(), Value::str(&held.key)),
                ("auftrag".into(), Value::str(job)),
                ("route".into(), Value::int(*route)),
                ("unklar".into(), Value::Bool(held.unclear)),
            ])),
            _ => None,
        })
        .collect();
    let mut out = Vec::new();
    if let Some(saving) = saving {
        out.push(("speichern".into(), saving.json()));
    }
    if !starts.is_empty() {
        out.push(("fluege".into(), Value::Array(starts)));
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

/// What [`open_json`] wrote.
pub fn parse_open(value: &Value) -> (Option<OpenSaving>, Vec<Held>) {
    let starts = rows(value, "fluege").iter().filter_map(|entry| {
        let (start_id, key, job) = (text(entry, "start"), text(entry, "schluessel"), text(entry, "auftrag"));
        let whole_entry = !start_id.is_empty() && !key.is_empty() && !job.is_empty();
        let write = Write::Start { start_id, job, route: whole(entry, "route")? };
        let unclear = matches!(entry.get("unklar"), Some(Value::Bool(true)));
        whole_entry.then_some(Held { write, key, known: BTreeSet::new(), unclear })
    });
    (value.get("speichern").and_then(OpenSaving::parse), starts.collect())
}

/// A write with its key.
#[derive(Clone, PartialEq)]
pub struct Held {
    pub write: Write,
    pub key: String,
    /// The saved routes known when the write was made: a new one with the same name is the route of a lost answer.
    pub(super) known: BTreeSet<String>,
    /// It went out and no clear answer came back.
    pub unclear: bool,
}

/// An error that says for certain that nothing was written.
pub fn settled(error: &ApiError) -> bool {
    crate::basetool::bank::settled(error) && error.code != "PESSIMISTIC_LOCK"
}

impl Held {
    /// `saved` are the saved routes read so far.
    pub fn new(write: Write, saved: &[SavedRoute]) -> Held {
        let known = saved.iter().map(|r| r.id.clone()).collect();
        Held { write, key: new_idempotency_key(), known, unclear: false }
    }

    /// The wish to fly a route: the one still held for the same route goes on with its `startId`, anything else is
    /// a new wish.
    pub fn start(held: &[Held], job: &str, route: i64) -> Held {
        let same = |h: &&Held| matches!(&h.write, Write::Start { job: j, route: r, .. } if j == job && *r == route);
        if let Some(held) = held.iter().find(same) {
            return held.clone();
        }
        // The id of a wish has the form of a key: a random UUID.
        let start_id = new_idempotency_key();
        Held::new(Write::Start { start_id, job: job.into(), route }, &[])
    }

    /// Sends the write. Whether a route whose saving is open is there already is looked up before
    /// (`Desk::save`), not here.
    pub fn send(&self, conn: &Connection) -> Result<Written, ApiError> {
        let answer = conn
            .request("POST", &self.write.path(), Some(&self.write.body()), &[], Some(&self.key))
            .map_err(|e| quiet(&e))?;
        let value = Value::Object(answer);
        Ok(match &self.write {
            Write::Save { .. } | Write::Label { .. } | Write::Content { .. } => Written::Saved {
                id: text(&value, "id"),
                label: whole(&value, "labelVersion").unwrap_or(0),
                content: whole(&value, "contentVersion").unwrap_or(0),
            },
            Write::Finish { .. } | Write::Abandon { .. } => Written::Ended(text(&value, "historyId")),
            Write::Report { .. } => Written::Report(Report::parse(&value)),
            Write::DeleteSaved { .. } | Write::DeleteFlown { .. } | Write::DeleteReport { .. } => Written::Gone,
            _ => Written::Flight(Box::new(Flight::parse(&value))),
        })
    }

    /// What stays held after a refusal: the wish to fly under the same `startId`, with a new key once the refusal is
    /// certain; a route whose saving is unclear under the same key; nothing else.
    pub fn after(mut self, error: &ApiError) -> Option<Held> {
        let certain = settled(error);
        match self.write {
            Write::Start { .. } if error.code == START_USED => None,
            Write::Start { .. } => {
                if certain {
                    self.key = new_idempotency_key();
                }
                self.unclear = !certain;
                Some(self)
            }
            Write::Save { .. } if !certain => {
                self.unclear = true;
                Some(self)
            }
            _ => None,
        }
    }
}
