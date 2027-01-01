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

//! One pass of the [`Engine`]: read both sides, change the own hangar, change the website, read again.
//!
//! ⚠⚠ Every step that takes a ship away follows an answer of the member ([`plan`]). A hangar that could not be read,
//! here or there, ends the pass before anything is changed.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::Arc;

use super::{Engine, Removals, State, View, lock, show_state};
use crate::basetool::connection::new_idempotency_key;
use crate::basetool::http::Response;
use crate::hangar;
use crate::jsonio::Map;
use crate::kartell::client;
use crate::kartell::compare::{self, Comparison, Row, Step};
use crate::kartell::data::{self, Me, WebEntry};
use crate::kartell::plan::{self, Answers, Op, Outcome, OwnChange, Todo};
use crate::kartell::state::{Agreed, Pending};
use crate::kartell::{E_FILE, E_LOCKED, E_REQUEST, E_SCOPE, E_UNFINISHED, KartellError};

/// The ship types are asked for this often (seconds).
const TYPES_EVERY: f64 = 86_400.0;
/// The website keeps the answer of a request for a day; a little less counts (seconds).
const KEY_LIVES: f64 = 82_800.0;
const CHANGES: &str = "/me/hangar/changes";
/// How often one pass sends changes: again after a conflict.
const ROUNDS: usize = 3;

thread_local! {
    static OWN_WRITE: Cell<bool> = const { Cell::new(false) };
}

/// While it lives, what this thread writes into the hangar is the work of a pass and starts no other one.
struct OwnWrite;

impl OwnWrite {
    fn begin() -> OwnWrite {
        OWN_WRITE.set(true);
        OwnWrite
    }
}

impl Drop for OwnWrite {
    fn drop(&mut self) {
        OWN_WRITE.set(false);
    }
}

/// Whether this thread writes the hangar for a pass.
pub(super) fn writes_itself() -> bool {
    OWN_WRITE.get()
}

/// What the member decided and the website refused, for this run of the program only.
#[derive(Default)]
pub(super) struct Memory {
    pub answers: Answers,
    /// Ship types the website does not take.
    pub refused: BTreeSet<String>,
    /// Ship types whose removal the website wants to have confirmed.
    pub asked: BTreeSet<String>,
    /// Ship types whose removal the member confirmed.
    pub confirmed: BTreeSet<String>,
    /// The member started the sync with this preview in view; it begins when both sides are still like that.
    pub approve: Option<Arc<Comparison>>,
    /// Ship types to leave out (or to take in again); the next pass keeps it.
    pub leave_out: Vec<(String, bool)>,
}

impl Engine {
    fn get(&self, path: &str) -> Result<serde_json::Value, KartellError> {
        let response = self.session.call("GET", path, &[], None)?;
        if response.status == 200 { client::json_of(&response) } else { Err(client::refusal(&response)) }
    }

    /// The ship types of the website, asked for at most once a day.
    fn refresh_types(&self, state: &mut State) -> Result<(), KartellError> {
        let now = (self.clock)();
        if !state.types.is_empty() && state.types_at.is_some_and(|at| (0.0..TYPES_EVERY).contains(&(now - at))) {
            return Ok(());
        }
        let known = [("If-None-Match", state.types_etag.as_str())];
        let extra: &[(&str, &str)] = if state.types.is_empty() || state.types_etag.is_empty() { &[] } else { &known };
        let response = self.session.call("GET", "/ship-types", extra, None)?;
        match response.status {
            200 => {
                state.types = data::parse_types(&client::json_of(&response)?)?;
                state.types_etag = client::header(&response, "ETag").unwrap_or_default();
                lock(&self.memory).refused.clear();
            }
            304 if !extra.is_empty() => {}
            _ => return Err(client::refusal(&response)),
        }
        state.types_at = Some(now);
        Ok(())
    }

    /// Who is connected. A state of another member is forgotten.
    fn member(&self, state: &mut State) -> Result<Me, KartellError> {
        let me = data::parse_me(&self.get("/me")?)?;
        crate::streamer::learn(&me.name);
        if !me.may(client::SCOPE_READ) {
            return Err(KartellError::new(E_SCOPE));
        }
        if state.member != me.name {
            if !state.member.is_empty() {
                state.forget_member();
                *lock(&self.memory) = Memory::default();
            }
            state.member.clone_from(&me.name);
        }
        state.connected_at.get_or_insert_with(|| (self.clock)());
        self.refresh_types(state)?;
        self.keep(state)?;
        Ok(me)
    }

    fn web(&self) -> Result<Vec<WebEntry>, KartellError> {
        data::parse_hangar(&self.get("/me/hangar")?)
    }

    /// The own hangar; one that cannot be read is no empty one, and one that is gone is empty only while both sides
    /// agreed on nothing and no copy of it is left. Hold [`hangar::lock`].
    fn own(&self, state: &State) -> Result<Map, KartellError> {
        let path = self.paths.app_file(hangar::FILE);
        if let Some(own) = hangar::as_it_lies(&path) {
            return Ok(own);
        }
        let there = |path: &str| std::path::Path::new(path).exists();
        if there(&path) || there(&crate::jsonio::backup_name(&path)) || !state.agreed.is_empty() {
            return Err(KartellError::new(E_FILE));
        }
        Ok(hangar::empty())
    }

    fn compared(&self, state: &State, own: &Map, web: &[WebEntry]) -> Comparison {
        let mut comparison = compare::compare(&compare::own_ships(own), web, &state.types, &state.agreed);
        comparison.set_aside(&state.left_out, &lock(&self.memory).refused);
        comparison
    }

    /// Keeps what the member asked for since the last pass.
    fn take_wishes(&self, state: &mut State) -> Result<(), KartellError> {
        let leave_out = std::mem::take(&mut lock(&self.memory).leave_out);
        if leave_out.is_empty() {
            return Ok(());
        }
        for (ship_type, out) in leave_out {
            if out {
                state.left_out.insert(ship_type);
            } else {
                state.left_out.remove(&ship_type);
            }
        }
        self.keep(state)
    }

    /// Both hangars side by side, after the own one got what it is to get. `started` is the preview the member started
    /// the sync with: where both sides are no longer like that, nothing is changed and the new comparison comes back
    /// with the state still not approved.
    fn change_own(
        &self,
        state: &mut State,
        web: &[WebEntry],
        started: Option<&Comparison>,
    ) -> Result<Comparison, KartellError> {
        let _own = OwnWrite::begin();
        let _lock = hangar::lock();
        let path = self.paths.app_file(hangar::FILE);
        let mut own = self.own(state)?;
        let comparison = self.compared(state, &own, web);
        if let Some(seen) = started {
            if !comparison.shows_the_same(seen) {
                return Ok(comparison);
            }
            state.approved = true;
        }
        // Kept before anything is changed: what is equal now counts also when the pass breaks off later.
        remember(state, &comparison, web.is_empty());
        self.keep(state)?;
        let answers = lock(&self.memory).answers.clone();
        let done = plan::change_own(&mut own, &comparison, &answers);
        if done == OwnChange::default() {
            return Ok(comparison);
        }
        // A copy before every change. The next one replaces it, so the one before the first change of a connection and
        // those before ships are taken away have names of their own.
        let now = crate::jsonio::time_stamp();
        let first = state.last_sync.is_some() || keep_copy(&path, FIRST_COPY, &now, usize::MAX);
        let kept = first && (done.removed == 0 || keep_copy(&path, REMOVAL_COPY, &now, REMOVAL_COPIES));
        if !(kept && hangar::backup(&path)) {
            return Err(KartellError::new(E_FILE));
        }
        if !hangar::save(&path, &mut own) {
            return Err(KartellError::new(E_FILE));
        }
        taken_over(state, &comparison, &answers, &own);
        let comparison = self.compared(state, &own, web);
        remember(state, &comparison, web.is_empty());
        self.keep(state)?;
        Ok(comparison)
    }

    /// What the website is to change now: without what it refused and without removals that wait for the member.
    fn ops(&self, comparison: &Comparison) -> Vec<Op> {
        let memory = lock(&self.memory);
        let mut ops = plan::ops(comparison, &memory.answers);
        ops.retain(|op| !memory.refused.contains(op.ship_type()) && !memory.asked.contains(op.ship_type()));
        ops
    }

    /// Sends changes, first those that add ships, then in requests of their own those that take some away. Removals
    /// the website wants confirmed are noted and wait, those of the requests after it too: a small rest must not slip
    /// through.
    fn send(&self, state: &mut State, comparison: &Comparison, ops: &[Op]) -> Result<(), KartellError> {
        let mut failed: BTreeSet<&str> = BTreeSet::new();
        let mut waiting = false;
        let takes =
            |op: &Op| comparison.rows.iter().any(|r| r.type_id == op.ship_type() && r.own_count() < r.web_count());
        let (less, more): (Vec<Op>, Vec<Op>) = ops.iter().cloned().partition(takes);
        let adding = more.chunks(plan::MOST_OPS).len();
        let parts: Vec<&[Op]> = more.chunks(plan::MOST_OPS).chain(less.chunks(plan::MOST_OPS)).collect();
        for (at, part) in parts.iter().copied().enumerate() {
            let mut removed = types_of(part.iter().filter(|op| op.removes()));
            if at >= adding && removed.is_empty() {
                // Lower counts only: should the website want those confirmed too, it is asked with the same yes.
                let lowered = types_of(part.iter());
                if lowered.is_subset(&lock(&self.memory).confirmed) {
                    removed = lowered;
                }
            }
            let confirmed = !removed.is_empty() && removed.is_subset(&lock(&self.memory).confirmed);
            if waiting && !removed.is_empty() && !confirmed {
                lock(&self.memory).asked.extend(removed);
                failed.extend(part.iter().map(Op::ship_type));
                continue;
            }
            for row in &comparison.rows {
                if part.iter().any(|op| op.ship_type() == row.type_id) {
                    state.sent.insert(row.type_id.clone(), agreed_of(row, row.own_count()));
                }
            }
            let body = plan::body(part, confirmed);
            let key = new_idempotency_key();
            state.pending = (at < adding).then(|| Pending {
                key: key.clone(),
                body: String::from_utf8_lossy(&body).into_owned(),
                at: (self.clock)(),
            });
            self.keep(state)?;
            let response = self.session.change(CHANGES, &key, &body)?;
            if refused_as_a_whole(response.status) {
                state.sent.clear();
                state.pending = None;
                self.keep(state)?;
            }
            if wants_confirmation(&response) {
                if confirmed || at < adding {
                    return Err(KartellError::new(E_REQUEST).with_status(response.status));
                }
                waiting = true;
                let asked = if removed.is_empty() { types_of(part.iter()) } else { removed };
                lock(&self.memory).asked.extend(asked);
                failed.extend(part.iter().map(Op::ship_type));
                continue;
            }
            if response.status != 200 {
                return Err(client::refusal(&response));
            }
            let outcomes = plan::outcomes(&client::json_of(&response)?, part.len())?;
            for (op, outcome) in part.iter().zip(outcomes) {
                if outcome != Outcome::Done {
                    failed.insert(op.ship_type());
                }
                if outcome == Outcome::Refused {
                    lock(&self.memory).refused.insert(op.ship_type().to_string());
                    // The list of ships may be an old one.
                    state.types_at = None;
                }
            }
            // Both sides have the same now. Kept at once: what the member changes from here on counts against it.
            for row in &comparison.rows {
                let among = |ops: &[Op]| ops.iter().any(|op| op.ship_type() == row.type_id);
                let later = parts[at + 1..].iter().any(|ops| among(ops));
                if among(part) && !later && !failed.contains(row.type_id.as_str()) {
                    agree(state, row, row.own_count());
                }
            }
            state.sent.clear();
            state.pending = None;
            self.keep(state)?;
        }
        Ok(())
    }

    /// Clears up a request whose answer never came, with the same bytes and the same key: the website does it now or
    /// tells what it did then. What it did is agreed on, whatever became of the ships since. What it refuses now never
    /// arrived; where that stays unclear, [`arrived`] looks at the ships.
    fn clear_up(&self, state: &mut State) -> Result<(), KartellError> {
        let Some(pending) = state.pending.clone() else { return Ok(()) };
        if (0.0..KEY_LIVES).contains(&((self.clock)() - pending.at)) {
            let response = self.session.change(CHANGES, &pending.key, pending.body.as_bytes())?;
            if refused_as_a_whole(response.status) {
                state.sent.clear();
            } else if response.status != 200 {
                return Err(client::refusal(&response));
            } else if let Some(done) = done_of(&pending.body, &response) {
                for (ship_type, agreed) in std::mem::take(&mut state.sent) {
                    if done.contains(&ship_type) {
                        note(state, &ship_type, agreed);
                    }
                }
            }
        }
        state.pending = None;
        self.keep(state)
    }

    /// Shows a comparison with everything that belongs to it.
    fn show(&self, state: &State, comparison: Comparison) {
        let confirm = {
            let mut memory = lock(&self.memory);
            tidy(&mut memory, &comparison);
            let ships = comparison.rows.iter().filter(|r| memory.asked.contains(&r.type_id)).map(|r| r.group().1);
            (!memory.asked.is_empty()).then(|| Removals { ships: ships.sum(), types: memory.asked.clone() })
        };
        self.change(|view: &mut View| {
            show_state(view, state);
            view.read_at = Some((self.clock)());
            view.comparison = Some(Arc::new(comparison));
            view.confirm = confirm;
        });
    }

    /// One pass ([module](self)). Before the member started the sync it only reads.
    pub(super) fn pass(&self) -> Result<(), KartellError> {
        if !lock(&self.view).access.open() {
            return Err(KartellError::new(E_LOCKED));
        }
        let mut state = self.state()?;
        self.take_wishes(&mut state)?;
        let me = self.member(&mut state)?;
        let may_write = me.may(client::SCOPE_WRITE);
        self.change(|view| view.may_write = may_write);
        let started = if state.approved { None } else { lock(&self.memory).approve.clone() };
        let working = may_write && (state.approved || started.is_some());
        if working {
            self.clear_up(&mut state)?;
        }
        let mut web = self.web()?;
        if working && arrived(&mut state, &web) {
            self.keep(&state)?;
        }
        if !working {
            lock(&self.memory).approve = None;
            let own = {
                let _own = OwnWrite::begin();
                let _lock = hangar::lock();
                self.own(&state)?
            };
            self.show(&state, self.compared(&state, &own, &web));
            return Ok(());
        }
        let mut comparison = self.change_own(&mut state, &web, started.as_deref())?;
        lock(&self.memory).approve = None;
        self.change(|view| view.preview_changed = !state.approved);
        if !state.approved {
            self.show(&state, comparison);
            return Ok(());
        }
        let mut ops = self.ops(&comparison);
        for _ in 0..ROUNDS {
            if ops.is_empty() {
                break;
            }
            self.show(&state, comparison.clone());
            self.send(&mut state, &comparison, &ops)?;
            web = self.web()?;
            comparison = self.change_own(&mut state, &web, None)?;
            ops = self.ops(&comparison);
        }
        if ops.is_empty() {
            state.last_sync = Some((self.clock)());
            self.keep(&state)?;
        }
        self.show(&state, comparison);
        // Whatever is left to be done was not done.
        if ops.is_empty() { Ok(()) } else { Err(KartellError::new(E_UNFINISHED)) }
    }
}

/// The start of the name of the copy made before the first sync changes the own hangar.
pub(super) const FIRST_COPY: &str = "hangar.vor-kartell-";
/// The start of the names of the copies made before a sync takes ships out of the own hangar.
pub(super) const REMOVAL_COPY: &str = "hangar.vor-entfernen-";
/// How many of those stay.
pub(super) const REMOVAL_COPIES: usize = 5;

/// Copies the hangar beside itself as `start` with the time `stamp`, never over an earlier copy, and lets the new copy
/// and the newest others of that start stay, `most` in all; true also when there is no hangar yet.
pub(super) fn keep_copy(path: &str, start: &str, stamp: &str, most: usize) -> bool {
    if !std::path::Path::new(path).exists() {
        return true;
    }
    let flavor = crate::pypath::Flavor::native();
    let folder = flavor.dirname(path);
    // By the time and the number behind it; a name without a number is the first of its second. A file with another
    // name is none of them.
    let mut copies: Vec<(String, u32)> = std::fs::read_dir(&folder)
        .map(|all| all.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect::<Vec<_>>())
        .unwrap_or_default()
        .iter()
        .filter_map(|name| name.strip_prefix(start)?.strip_suffix(".json"))
        .filter_map(|rest| {
            let (at, behind) = rest.split_at_checked(stamp.len())?;
            let like = |(a, b): (u8, u8)| a == b || (a.is_ascii_digit() && b.is_ascii_digit());
            let number = if behind.is_empty() { 1 } else { behind.strip_prefix('-')?.parse().ok()? };
            at.bytes().zip(stamp.bytes()).all(like).then(|| (at.to_string(), number))
        })
        .collect();
    copies.sort();
    let name = |(at, number): &(String, u32)| {
        let behind = if *number > 1 { format!("-{number}") } else { String::new() };
        flavor.join(&folder, &format!("{start}{at}{behind}.json"))
    };
    // Behind the last one of the same second, also when earlier ones of it are gone already.
    let last = copies.iter().filter(|(at, _)| at == stamp).map(|(_, number)| *number).max();
    let target = name(&(stamp.to_string(), last.map_or(1, |number| number + 1)));
    if let Err(error) = crate::jsonio::copy2(path, &target) {
        crate::errors::record("kartell.copy", &error);
        return false;
    }
    let surplus = (copies.len() + 1).saturating_sub(most);
    for old in copies.iter().take(surplus) {
        if let Err(error) = crate::jsonio::remove_file(&name(old)) {
            crate::errors::record("kartell.copy", &error);
        }
    }
    true
}

fn types_of<'a>(ops: impl Iterator<Item = &'a Op>) -> BTreeSet<String> {
    ops.map(|op| op.ship_type().to_string()).collect()
}

/// Whether an answer with this status says that nothing of the request was done, now or at an earlier try with the
/// same key. A refusal of the token, the member or the pace says nothing about an earlier try.
fn refused_as_a_whole(status: u16) -> bool {
    (400..500).contains(&status) && !matches!(status, 401 | 403 | 429)
}

fn wants_confirmation(response: &Response) -> bool {
    response.status == 409 && client::refusal_code(response) == "CONFIRM_REMOVALS"
}

fn agreed_of(row: &Row, count: u32) -> Agreed {
    let own = row.own.as_ref().map(|own| (own.name.clone(), own.maker.clone()));
    Agreed { count, name: row.name.clone(), own }
}

fn note(state: &mut State, ship_type: &str, agreed: Agreed) {
    if agreed.count == 0 {
        state.agreed.remove(ship_type);
    } else {
        state.agreed.insert(ship_type.to_string(), agreed);
    }
}

/// Notes how many ships of the row both sides have.
fn agree(state: &mut State, row: &Row, count: u32) {
    note(state, &row.type_id, agreed_of(row, count));
}

/// The ship types a repeated request was done for; `None` when the answer does not tell.
fn done_of(body: &str, response: &Response) -> Option<BTreeSet<String>> {
    if response.status != 200 {
        return None;
    }
    let body: serde_json::Value = serde_json::from_str(body).ok()?;
    let ops = body.get("ops")?.as_array()?;
    let outcomes = plan::outcomes(&client::json_of(response).ok()?, ops.len()).ok()?;
    let done = ops.iter().zip(outcomes).filter(|(_, outcome)| *outcome == Outcome::Done);
    done.map(|(op, _)| op.get("shipTypeId")?.as_str().map(str::to_string)).collect()
}

/// Notes the ships the own hangar just got with their new entries: the match holds also when another type of the
/// website has the same name.
fn taken_over(state: &mut State, comparison: &Comparison, answers: &Answers, own: &Map) {
    let ships = compare::own_ships(own);
    for row in &comparison.rows {
        if row.own.is_none()
            && matches!(plan::todo(row, answers), Todo::OwnMore(_))
            && let Some(ship) = ships.iter().find(|s| s.name == row.name && s.maker == row.maker)
        {
            let own = Some((ship.name.clone(), ship.maker.clone()));
            note(state, &row.type_id, Agreed { count: ship.count, name: row.name.clone(), own });
        }
    }
}

/// Changes whose answer never came and that could not be cleared up. They count as agreed on only where the website
/// shows them: more ships where it has at least as many as were sent, fewer where it has the number that was sent.
/// ⚠ A ship that may never have arrived is no ship taken away over there: it is still to be added. An empty list shows
/// nothing. Gives whether there were any.
fn arrived(state: &mut State, web: &[WebEntry]) -> bool {
    let sent = std::mem::take(&mut state.sent);
    let any = !sent.is_empty() || state.pending.take().is_some();
    for (ship_type, agreed) in sent {
        let there = web.iter().filter(|e| !e.loaner && e.ship_type == ship_type).map(|e| e.count).sum::<u32>();
        let more = agreed.count > state.agreed.get(&ship_type).map_or(0, |a| a.count);
        if !web.is_empty() && (there == agreed.count || (more && there > agreed.count)) {
            note(state, &ship_type, agreed);
        }
    }
    any
}

/// What both sides agree on now. A type with an open question keeps the number of before, and so do one that is left
/// out and one that is left alone because its ships could not be matched. A website without any entry (`empty`) takes
/// no number away.
fn remember(state: &mut State, comparison: &Comparison, empty: bool) {
    for row in &comparison.rows {
        if row.step == Step::Equal {
            agree(state, row, row.own_count().min(row.web_count()));
        }
    }
    let known: BTreeSet<&str> = state.types.iter().map(|t| t.id.as_str()).collect();
    let listed: BTreeSet<&str> = comparison.rows.iter().map(|r| r.type_id.as_str()).collect();
    state.agreed.retain(|id, _| {
        empty || listed.contains(id.as_str()) || comparison.left_alone.contains(id) || !known.contains(id.as_str())
    });
}

/// Forgets answers whose question is gone.
fn tidy(memory: &mut Memory, comparison: &Comparison) {
    let asks = |id: &String, answers: &Answers| {
        comparison.rows.iter().any(|r| r.type_id == *id && plan::todo(r, answers) != Todo::Nothing)
    };
    let answers = memory.answers.clone();
    memory.answers.retain(|id, _| asks(id, &answers));
    let answers = memory.answers.clone();
    memory.asked.retain(|id| asks(id, &answers));
    memory.confirmed.retain(|id| asks(id, &answers));
}
