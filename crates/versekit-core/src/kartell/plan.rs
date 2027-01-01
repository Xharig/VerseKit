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

//! What a sync changes, worked out from a [`Comparison`] and the answers of the member; no network and no file.
//!
//! * A ship that is missing on one side is taken away on the other one only with an answer [`Choice::Follow`] that
//!   was given for the very numbers there are now.
//! * More ships over there become an entry of the way of acquiring they have here. An entry of another way stays as
//!   it is: "not given" never replaces a known one.
//! * Loaners are no part of a [`Comparison`], so nothing here can touch one.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::hangar;
use crate::jsonio::Map;
use crate::kartell::compare::{self, Comparison, Row, Step};
use crate::kartell::data::{Acquisition, WebEntry};
use crate::kartell::{E_ANSWER, KartellError};

/// The most changes one request holds.
pub const MOST_OPS: usize = 200;

/// What the member answered about ships that are gone on one side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// They go on the other side too.
    Follow,
    /// They come back where they are gone.
    Keep,
}

/// An answer with what it was given for: the numbers, and the entries over there with their versions. An entry made
/// or changed since is another question, also with the same number of ships.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub own: u32,
    pub web: u32,
    pub entries: Vec<(String, i64)>,
    pub choice: Choice,
}

impl Answer {
    /// The answer to the question of `row`.
    pub fn to(row: &Row, choice: Choice) -> Answer {
        Answer { own: row.own_count(), web: row.web_count(), entries: row.versions(), choice }
    }
}

/// The answers by the mark of the ship type.
pub type Answers = BTreeMap<String, Answer>;

/// What happens to a ship type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Todo {
    Nothing,
    OwnMore(u32),
    OwnLess(u32),
    WebMore(u32),
    WebLess(u32),
}

/// What is done for a row. A question without a fitting answer changes nothing.
pub fn todo(row: &Row, answers: &Answers) -> Todo {
    let (own, web) = (row.own_count(), row.web_count());
    let fits = |a: &&Answer| (a.own, a.web) == (own, web) && a.entries == row.versions();
    let answer = answers.get(&row.type_id).filter(fits).map(|a| a.choice);
    let apart = own.abs_diff(web);
    match (row.step, answer) {
        (Step::ToOwn(count), _) => Todo::OwnMore(count),
        (Step::ToWeb(count), _) => Todo::WebMore(count),
        (Step::AskWeb, Some(Choice::Follow)) => Todo::WebLess(apart),
        (Step::AskWeb, Some(Choice::Keep)) => Todo::OwnMore(apart),
        (Step::AskOwn, Some(Choice::Follow)) => Todo::OwnLess(apart),
        (Step::AskOwn, Some(Choice::Keep)) => Todo::WebMore(apart),
        _ => Todo::Nothing,
    }
}

/// One change of `POST /me/hangar/changes`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Set {
        ship_type: String,
        acquisition: Acquisition,
        count: u32,
        /// `None` makes a new entry.
        version: Option<i64>,
        /// `None` leaves the names as they are.
        names: Option<Vec<String>>,
    },
    Remove {
        ship_type: String,
        id: String,
        version: i64,
    },
}

impl Op {
    pub fn ship_type(&self) -> &str {
        match self {
            Op::Set { ship_type, .. } | Op::Remove { ship_type, .. } => ship_type,
        }
    }

    pub fn removes(&self) -> bool {
        matches!(self, Op::Remove { .. })
    }

    fn json(&self) -> Value {
        match self {
            Op::Set { ship_type, acquisition, count, version, names } => {
                let mut op = json!({"op": "set", "shipTypeId": ship_type, "acquisition": acquisition.code(),
                                    "count": count, "version": version});
                if let Some(names) = names {
                    op["names"] = json!(names);
                }
                op
            }
            Op::Remove { id, version, .. } => json!({"op": "remove", "id": id, "version": version}),
        }
    }
}

/// The body of a request. Nothing but the fields of the contract stands in it.
pub fn body(ops: &[Op], confirm_removals: bool) -> Vec<u8> {
    let ops: Vec<Value> = ops.iter().map(Op::json).collect();
    json!({"dryRun": false, "confirmRemovals": confirm_removals, "ops": ops}).to_string().into_bytes()
}

/// `more` ships of the type over there, in the entry of the way they were acquired here.
fn more(row: &Row, more: u32) -> Op {
    let acquisition = row.own.as_ref().map_or(Acquisition::Unknown, |own| own.acquisition);
    let there = row.web.iter().find(|e| e.acquisition == acquisition);
    Op::Set {
        ship_type: row.type_id.clone(),
        acquisition,
        count: there.map_or(0, |e| e.count) + more,
        version: there.map(|e| e.version),
        names: None,
    }
}

/// `less` ships of the type over there. Entries of another way of acquiring than here go first, "not given" before
/// the others.
fn less(row: &Row, mut less: u32) -> Vec<Op> {
    let own = row.own.as_ref().map(|own| own.acquisition);
    let mut entries: Vec<&WebEntry> = row.web.iter().collect();
    entries.sort_by_key(|e| (own == Some(e.acquisition), e.acquisition != Acquisition::Unknown, e.acquisition));
    let mut out = Vec::new();
    for entry in entries {
        let here = less.min(entry.count);
        let left = entry.count - here;
        // One whose way of acquiring cannot be named goes whole or stays.
        if left > 0 && entry.acquisition == Acquisition::Other {
            continue;
        }
        less -= here;
        if here == 0 {
            break;
        }
        out.push(if left == 0 {
            Op::Remove { ship_type: row.type_id.clone(), id: entry.id.clone(), version: entry.version }
        } else {
            // More names than ships are refused: the names of the newest ships go.
            let names = (entry.names.len() > left as usize).then(|| entry.names[..left as usize].to_vec());
            Op::Set {
                ship_type: row.type_id.clone(),
                acquisition: entry.acquisition,
                count: left,
                version: Some(entry.version),
                names,
            }
        });
    }
    // Half of it would read as the member's wish the next time.
    if less > 0 { Vec::new() } else { out }
}

/// Everything the website is to change.
pub fn ops(comparison: &Comparison, answers: &Answers) -> Vec<Op> {
    let of = |row: &Row| match todo(row, answers) {
        Todo::WebMore(count) => vec![more(row, count)],
        Todo::WebLess(count) => less(row, count),
        _ => Vec::new(),
    };
    comparison.rows.iter().flat_map(of).collect()
}

/// What the website did with one change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Applied, or it was so already.
    Done,
    /// Something changed there in between: read again.
    Conflict,
    /// The website does not take the ship.
    Refused,
}

/// The results of an answer, one per change in their order; an answer that misses one or names another is refused.
pub fn outcomes(answer: &Value, count: usize) -> Result<Vec<Outcome>, KartellError> {
    let wrong = || KartellError::new(E_ANSWER);
    let results = answer.get("results").and_then(Value::as_array).filter(|r| r.len() == count).ok_or_else(wrong)?;
    let one = |(at, result): (usize, &Value)| {
        if result.get("index").and_then(Value::as_u64) != Some(at as u64) {
            return Err(wrong());
        }
        match result.get("result").and_then(Value::as_str) {
            Some("applied" | "unchanged") => Ok(Outcome::Done),
            Some("conflict") => Ok(Outcome::Conflict),
            Some("unknown_type" | "not_allowed") => Ok(Outcome::Refused),
            _ => Err(wrong()),
        }
    };
    results.iter().enumerate().map(one).collect()
}

/// What [`change_own`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnChange {
    pub added: u32,
    pub removed: u32,
}

/// Works the changes of the own hangar into `data`. A ship that would land on another entry than its own type is
/// left out: it stays a row of the next comparison.
pub fn change_own(data: &mut Map, comparison: &Comparison, answers: &Answers) -> OwnChange {
    let mut done = OwnChange::default();
    let mut gone = Vec::new();
    // The entries that are there keep their places until the end; new ones come behind them.
    for row in &comparison.rows {
        match (todo(row, answers), &row.own) {
            (Todo::OwnMore(count), Some(own)) if hangar::add_pieces(data, own.index, count) => done.added += count,
            (Todo::OwnMore(count), None) if add_new(data, row, count) => done.added += count,
            (Todo::OwnLess(count), Some(own)) => {
                if count >= own.count {
                    gone.push(own.index);
                } else if !hangar::drop_pieces(data, own.index, count) {
                    continue;
                }
                done.removed += count;
            }
            _ => {}
        }
    }
    if !gone.is_empty() {
        hangar::remove_at(data, &gone);
    }
    done
}

/// Adds the ship of a row that is not there yet; false, and nothing changed, when it is not a new entry.
fn add_new(data: &mut Map, row: &Row, count: u32) -> bool {
    // The way of acquiring most of them have; a known one before "not given".
    let most =
        row.web.iter().max_by_key(|e| (!matches!(e.acquisition, Acquisition::Unknown | Acquisition::Other), e.count));
    let origin = match most.map(|e| e.acquisition) {
        Some(Acquisition::Pledge) => hangar::PLEDGE,
        Some(Acquisition::InGame) => hangar::INGAME,
        Some(Acquisition::Unknown | Acquisition::Other) | None => hangar::LIST,
    };
    let before = compare::own_ships(data);
    let mut changed = data.clone();
    let new = hangar::add_ship(&mut changed, &row.name, &row.maker, origin, &Map::new());
    let place = hangar::ships(&changed).len().wrapping_sub(1);
    let after = compare::own_ships(&changed);
    if !new || after.len() != before.len() + 1 || after[..before.len()] != before[..] {
        return false;
    }
    if count > 1 && !hangar::add_pieces(&mut changed, place, count - 1) {
        return false;
    }
    *data = changed;
    true
}

#[cfg(test)]
mod tests;
