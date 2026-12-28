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

//! What the page of the trade routes holds and what it asks next. The page calls [`Desk::next`], runs the [`Task`]
//! in a thread and gives the [`Reply`] to [`Desk::take`]; one task is out at a time, so answers never cross. The
//! desk itself knows neither the net nor a clock, which is what its tests stand on.

use std::collections::VecDeque;
use std::sync::Arc;

use crate::basetool::connection::Connection;
use crate::basetool::error::{Action, ApiError, backoff};
use crate::basetool::trade_routes::model::{
    Catalog, Flight, Flown, LoadingJob, Ratings, Report, RouteJob, SavedRoute, StopTimes,
};
use crate::basetool::trade_routes::wish::Wish;
use crate::basetool::trade_routes::write::{Held, OpenSaving, Write, Written, open_json, parse_open};
use crate::basetool::trade_routes::{self as api, Access, DISABLED, JOB_EXPIRED, JobAnswer, Tagged};
use crate::jsonio::Value;

/// The catalog is read again when the page is opened and the one held is older than this many seconds; with its
/// `ETag` that costs an empty answer as long as nothing changed.
pub const CATALOG_FRESH: f64 = 900.0;

/// The most starts of a flight held for a repeat.
const STARTS_MAX: usize = 8;

/// What a `Retry-After` keeps waiting: the kind of request that was refused, nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    Search,
    /// Opening a saved route.
    Open,
    /// Opening a shared one by its code.
    Code,
    Write,
    Read,
}

const WAITS: usize = 5;
/// The three that start a computation; the counts per day and per minute are one for all of them.
const STARTS: [Wait; 3] = [Wait::Search, Wait::Open, Wait::Code];

/// The parts of the page; each says its own last refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Search,
    Saved,
    Flight,
    Ratings,
}

/// One request. ⚠ Holds share codes and names: no `Debug`.
#[derive(Clone, PartialEq)]
pub enum Task {
    Catalog(Option<String>),
    Times,
    Search(Box<Wish>),
    OpenSaved(String),
    OpenShared(String),
    Poll(String),
    Stop(String),
    Saved,
    Flight(Option<String>),
    Flown,
    Ratings,
    Mine,
    Write(Box<Held>),
}

/// The answer to a [`Task`].
pub enum Reply {
    Catalog(Result<Tagged<Catalog>, ApiError>),
    Times(Result<StopTimes, ApiError>),
    /// A computation was started.
    Started(Result<JobAnswer, ApiError>),
    /// The job of this id was asked about or stopped.
    Job(String, Result<JobAnswer, ApiError>),
    Saved(Result<Vec<SavedRoute>, ApiError>),
    Flight(Result<Option<Tagged<Flight>>, ApiError>),
    Flown(Result<Vec<Flown>, ApiError>),
    Ratings(Result<Ratings, ApiError>),
    Mine(Result<Vec<Report>, ApiError>),
    Written(Box<Held>, Result<Written, ApiError>),
}

impl Task {
    fn starts(&self) -> bool {
        matches!(self, Task::Search(_) | Task::OpenSaved(_) | Task::OpenShared(_))
    }

    /// What a refusal of this task keeps waiting; a catalog and a running computation have a wait of their own.
    fn wait(&self) -> Option<Wait> {
        match self {
            Task::Search(_) => Some(Wait::Search),
            Task::OpenSaved(_) => Some(Wait::Open),
            Task::OpenShared(_) => Some(Wait::Code),
            Task::Write(_) => Some(Wait::Write),
            Task::Times | Task::Saved | Task::Flight(_) | Task::Flown | Task::Ratings | Task::Mine => Some(Wait::Read),
            Task::Catalog(_) | Task::Poll(_) | Task::Stop(_) => None,
        }
    }

    /// Asks the Basetool; blocks, so never in the thread of the window.
    pub fn run(self, conn: &Connection) -> Reply {
        match self {
            Task::Catalog(known) => Reply::Catalog(api::read_catalog(conn, known.as_deref())),
            Task::Times => Reply::Times(api::read_times(conn)),
            Task::Search(wish) => Reply::Started(api::search(conn, &wish)),
            Task::OpenSaved(id) => Reply::Started(api::open_saved(conn, &id, &[])),
            Task::OpenShared(code) => Reply::Started(api::open_shared(conn, &code, &[])),
            Task::Poll(id) => {
                let answer = api::read_job(conn, &id);
                Reply::Job(id, answer)
            }
            Task::Stop(id) => {
                let answer = api::stop_job(conn, &id);
                Reply::Job(id, answer)
            }
            Task::Saved => Reply::Saved(api::read_saved(conn)),
            Task::Flight(known) => Reply::Flight(api::read_flight(conn, known.as_deref())),
            Task::Flown => Reply::Flown(api::read_flown(conn)),
            Task::Ratings => Reply::Ratings(api::read_ratings(conn)),
            Task::Mine => Reply::Mine(api::read_mine(conn)),
            Task::Write(held) => {
                let answer = held.send(conn);
                Reply::Written(held, answer)
            }
        }
    }
}

/// A refusal as the page says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: String,
    /// The star systems out of reach, by name.
    pub systems: Vec<String>,
    /// Where in the search the unknown reference stands.
    pub pointer: Option<String>,
}

impl Refusal {
    fn of(error: &ApiError) -> Refusal {
        let systems = match error.problem.iter().find(|(k, _)| k == "starSystems") {
            Some((_, Value::Array(all))) => all.iter().filter_map(Value::as_str).map(str::to_string).collect(),
            _ => Vec::new(),
        };
        Refusal { code: error.code.clone(), systems, pointer: error.problem_text("pointer").map(str::to_string) }
    }
}

/// The computation shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Search {
    pub job: RouteJob,
    /// When it is asked about again.
    next_at: f64,
    fails: u32,
}

#[derive(Default)]
pub struct Desk {
    access: Access,
    queue: VecDeque<Task>,
    /// A task is out.
    out: bool,
    /// The task out starts a computation, or writes.
    out_starts: bool,
    out_writes: bool,
    out_wait: Option<Wait>,
    /// The task out was asked for a connection that has ended: its answer is dropped.
    stale: bool,
    /// The Basetool answered: the area may be shown.
    answered: bool,
    disabled: bool,
    catalog: Option<Arc<Catalog>>,
    catalog_tag: Option<String>,
    catalog_at: f64,
    /// When a catalog that did not come (no net, maintenance) is asked for again, and how often it failed.
    catalog_retry: Option<f64>,
    catalog_fails: u32,
    pub times: Option<StopTimes>,
    search: Option<Search>,
    /// Until when each [`Wait`] lasts.
    waits: [Option<f64>; WAITS],
    saved: Option<Vec<SavedRoute>>,
    flight: Option<Arc<Flight>>,
    flight_tag: Option<String>,
    /// When the Basetool last confirmed the flight, or that there is none. Without it the flight is not shown.
    flight_at: Option<f64>,
    flown: Option<Vec<Flown>>,
    ratings: Option<Ratings>,
    mine: Option<Vec<Report>>,
    /// The wishes to fly without a flight yet, each under its `startId`; the latest is the last.
    starts: Vec<Held>,
    /// The saving whose outcome is open, and what tells its route in the list. After a restart only the second.
    saving: Option<Held>,
    open_saving: Option<OpenSaving>,
    /// A saving that waits until the list was read.
    after_look: Option<Held>,
    /// The name of a route that turned out to be saved.
    saved_after_all: Option<String>,
    /// What of this is kept for the next start of the program.
    kept: Option<Value>,
    refusals: Vec<(Part, Refusal)>,
}

impl Desk {
    // ------------------------------------------------------------ what is there

    /// Whether the area is shown: the Basetool answered in this run and its route tool is on.
    pub fn visible(&self) -> bool {
        self.answered && !self.disabled
    }

    /// Whether the route tool over there was off when asked; it is asked again at the next start or after a new
    /// login.
    pub fn disabled(&self) -> bool {
        self.disabled
    }

    pub fn access(&self) -> Access {
        self.access
    }

    pub fn catalog(&self) -> Option<&Arc<Catalog>> {
        self.catalog.as_ref()
    }

    pub fn search(&self) -> Option<&RouteJob> {
        self.search.as_ref().map(|s| &s.job)
    }

    pub fn saved(&self) -> Option<&[SavedRoute]> {
        self.saved.as_deref()
    }

    /// The flight and when the Basetool confirmed it; `None` while that is not known.
    pub fn flight(&self) -> Option<(Option<&Arc<Flight>>, f64)> {
        self.flight_at.map(|at| (self.flight.as_ref(), at))
    }

    pub fn flown(&self) -> Option<&[Flown]> {
        self.flown.as_deref()
    }

    pub fn ratings(&self) -> Option<&Ratings> {
        self.ratings.as_ref()
    }

    pub fn mine(&self) -> Option<&[Report]> {
        self.mine.as_deref()
    }

    pub fn refusal(&self, part: Part) -> Option<&Refusal> {
        self.refusals.iter().find(|(p, _)| *p == part).map(|(_, r)| r)
    }

    /// Whether anything is out or waits for its turn.
    pub fn busy(&self) -> bool {
        self.out || !self.queue.is_empty()
    }

    /// Whether a computation is being started: its answer is open.
    pub fn starting(&self) -> bool {
        (self.out && self.out_starts) || self.queue.iter().any(Task::starts)
    }

    /// Whether a write is on its way: another one would go out with counters that are about to move.
    pub fn writing(&self) -> bool {
        (self.out && self.out_writes)
            || self.after_look.is_some()
            || self.queue.iter().any(|t| matches!(t, Task::Write(_)))
    }

    /// The seconds this kind of request has to wait yet.
    pub fn wait(&self, kind: Wait, now: f64) -> Option<f64> {
        self.waits[kind as usize].map(|until| until - now).filter(|left| *left > 0.0)
    }

    /// Whether anything has to wait: the page counts the seconds down.
    pub fn waits(&self, now: f64) -> bool {
        self.waits.iter().flatten().any(|until| *until > now)
    }

    fn take_wait(&mut self, kind: Wait, error: Option<&ApiError>, now: f64) {
        let Some(error) = error else {
            self.waits[kind as usize] = None;
            return;
        };
        let Some(seconds) = error.retry_after else { return };
        let counted = matches!(error.code.as_str(), "TRADE_ROUTE_DAILY_CAP" | "TRADE_ROUTE_BUDGET_EXCEEDED");
        let kinds: &[Wait] = if counted && STARTS.contains(&kind) { &STARTS } else { &[kind] };
        for kind in kinds {
            self.waits[*kind as usize] = Some(now + seconds as f64);
        }
    }

    /// The outcome of the start of a flight is open and no flight is known: the member can send it again.
    pub fn start_unclear(&self) -> bool {
        self.flight.is_none() && self.starts.iter().any(|h| h.unclear)
    }

    /// The name of a route whose saving had no clear answer.
    pub fn saving_unclear(&self) -> Option<&str> {
        match self.saving.as_ref().map(|h| &h.write) {
            Some(Write::Save { name, .. }) => Some(name),
            _ => None,
        }
    }

    /// The name of the route that turned out to be saved after all.
    pub fn saved_after_all(&self) -> Option<&str> {
        self.saved_after_all.as_deref()
    }

    /// A saving from before a restart that the list read does not have: it did not arrive.
    pub fn saving_missing(&self) -> bool {
        self.open_saving.is_some() && self.saving.is_none() && self.saved.is_some() && !self.writing()
    }

    /// The member read it.
    pub fn forget_saving(&mut self) {
        (self.saving, self.open_saving, self.saved_after_all) = (None, None, None);
    }

    // ------------------------------------------------------------ what outlives the program

    /// What is to be kept for the next start, when that changed. The page asks before it runs a task: what goes out
    /// is kept first.
    pub fn to_keep(&mut self) -> Option<Option<Value>> {
        let open = open_json(self.open_saving.as_ref(), &self.starts);
        (open != self.kept).then(|| {
            self.kept.clone_from(&open);
            open
        })
    }

    /// Takes over what was kept. It counts alone: after a disconnect nothing of the one before is left. The list is
    /// read when a saving is open.
    pub fn restore(&mut self, kept: Option<Value>) {
        let (open, starts) = kept.as_ref().map(parse_open).unwrap_or_default();
        self.saving = self.saving.take().filter(|held| open.as_ref().is_some_and(|o| o.key == held.key));
        if open.is_some() && self.access.saved {
            self.push(Task::Saved);
        }
        (self.open_saving, self.starts, self.kept) = (open, starts, kept);
    }

    // ------------------------------------------------------------ what the member does

    fn clear_refusal(&mut self, part: Part) {
        self.refusals.retain(|(p, _)| *p != part);
    }

    fn refuse(&mut self, part: Part, error: &ApiError) {
        self.clear_refusal(part);
        self.refusals.push((part, Refusal::of(error)));
    }

    fn push(&mut self, task: Task) {
        if !self.queue.contains(&task) {
            self.queue.push_back(task);
        }
    }

    /// The page was opened, or the rights changed: the catalog is read when none is held or it is old.
    pub fn open(&mut self, access: Access, now: f64) {
        self.access = access;
        if !self.disabled && (self.catalog.is_none() || now - self.catalog_at > CATALOG_FRESH) {
            self.push(Task::Catalog(self.catalog_tag.clone()));
        }
    }

    /// The connection ended or a right went: everything held goes, except what is open over there.
    pub fn close(&mut self) {
        *self = Desk {
            out: self.out,
            stale: self.out,
            starts: std::mem::take(&mut self.starts),
            saving: self.saving.take(),
            open_saving: self.open_saving.take(),
            kept: self.kept.take(),
            ..Desk::default()
        };
    }

    /// A part is looked at: what it shows is asked for.
    pub fn look(&mut self, part: Part) {
        match part {
            Part::Search => {
                if self.times.is_none() {
                    self.push(Task::Times);
                }
            }
            Part::Saved if self.access.saved => self.push(Task::Saved),
            Part::Flight if self.access.fly => {
                self.flight_at = None;
                self.push(Task::Flight(self.flight_tag.clone()));
                self.push(Task::Flown);
            }
            Part::Ratings if self.access.ratings => {
                self.push(Task::Ratings);
                self.push(Task::Mine);
            }
            _ => {}
        }
    }

    /// The member asks for a part again.
    pub fn reload(&mut self, part: Part) {
        self.clear_refusal(part);
        self.look(part);
    }

    fn begin(&mut self, task: Task) {
        self.clear_refusal(Part::Search);
        self.push(task);
    }

    pub fn start_search(&mut self, wish: Wish) {
        self.begin(Task::Search(Box::new(wish)));
    }

    pub fn open_saved(&mut self, id: &str) {
        self.begin(Task::OpenSaved(id.into()));
    }

    pub fn open_shared(&mut self, code: &str) {
        self.begin(Task::OpenShared(crate::text::py_strip(code).to_string()));
    }

    /// Stops the running computation; the best route found stays.
    pub fn stop_search(&mut self) {
        if let Some(search) = self.search.as_ref().filter(|s| s.job.running()) {
            let task = Task::Stop(search.job.id.clone());
            self.push(task);
        }
    }

    /// Saves a route of the job shown under a name.
    ///
    /// While the outcome of an earlier saving is open, the list is read first. When its route is there, this one does
    /// not go out, whatever it is called and whatever it holds: the member sees the route and decides. ⚠ One at a
    /// time: the page waits while [`Desk::writing`].
    pub fn save(&mut self, route: i64, name: &str, note: &str) {
        let Some(job) = self.search.as_ref().map(|s| s.job.id.clone()) else { return };
        let write = Write::Save { job, route, name: name.into(), note: note.into() };
        let held = match &self.saving {
            // The same once more is the repeat of the one with the open outcome.
            Some(held) if held.write == write => held.clone(),
            _ => Held::new(write, self.saved.as_deref().unwrap_or_default()),
        };
        self.saved_after_all = None;
        // Without the list read a lost answer could not be told from an older route of the same name either.
        if self.open_saving.is_some() || self.saved.is_none() {
            self.look_first(held);
        } else {
            self.write_held(Part::Saved, held);
        }
    }

    /// Sends the saving with the open outcome again; it is looked for first.
    pub fn save_again(&mut self) {
        if let Some(held) = self.saving.clone() {
            self.look_first(held);
        }
    }

    fn look_first(&mut self, held: Held) {
        self.clear_refusal(Part::Saved);
        self.after_look = Some(held);
        self.push(Task::Saved);
    }

    /// The list was read: it answers what is open, and a saving that waited for it goes out.
    fn take_saved(&mut self, saved: Vec<SavedRoute>) {
        if let Some(found) = self.open_saving.as_ref().and_then(|open| open.found_in(&saved)) {
            let name = found.name.clone();
            self.forget_saving();
            self.saved_after_all = Some(name);
            self.after_look = None;
            self.clear_refusal(Part::Saved);
        }
        self.saved = Some(saved);
        if let Some(held) = self.after_look.take() {
            self.queue.push_front(Task::Write(Box::new(held)));
        }
    }

    /// The member wants to fly a route of the job shown.
    pub fn fly(&mut self, route: i64) {
        let Some(job) = self.search.as_ref().map(|s| s.job.id.clone()) else { return };
        let held = Held::start(&self.starts, &job, route);
        self.hold_start(held.clone());
        self.write_held(Part::Flight, held);
    }

    /// Sends the start with the open outcome again, under the same start id.
    pub fn fly_again(&mut self) {
        if let Some(held) = self.starts.iter().rfind(|h| h.unclear).cloned() {
            self.write_held(Part::Flight, held);
        }
    }

    /// Holds a wish to fly as the latest, in the place of its earlier state.
    fn hold_start(&mut self, held: Held) {
        self.starts.retain(|h| h.write != held.write);
        self.starts.push(held);
        let over = self.starts.len().saturating_sub(STARTS_MAX);
        self.starts.drain(..over);
    }

    /// Any other write; those with a name of their own above go there.
    pub fn write(&mut self, write: Write) {
        let part = part_of(&write);
        let held = Held::new(write, &[]);
        self.write_held(part, held);
    }

    pub fn step(&mut self, forward: bool) {
        if let Some(write) = self.flight.as_ref().and_then(|f| Write::step(f, forward)) {
            self.write(write);
        }
    }

    pub fn tick(&mut self, job: &LoadingJob, ticked: bool, scu: Option<i64>, price: Option<i64>) {
        self.write(Write::tick(job, ticked, scu, price));
    }

    fn write_held(&mut self, part: Part, held: Held) {
        self.clear_refusal(part);
        self.queue.push_back(Task::Write(Box::new(held)));
    }

    // ------------------------------------------------------------ asking and answering

    /// The next task, if none is out. A running computation is asked about once its wait is over and nothing else
    /// waits.
    pub fn next(&mut self, now: f64) -> Option<Task> {
        if self.out {
            return None;
        }
        if self.catalog_retry.is_some_and(|at| now >= at) {
            self.catalog_retry = None;
            self.push(Task::Catalog(self.catalog_tag.clone()));
        }
        // A read that has to wait stands back; what the member clicked goes past it.
        let reading_waits = self.wait(Wait::Read, now).is_some();
        let ready = self.queue.iter().position(|task| !(reading_waits && task.wait() == Some(Wait::Read)));
        if let Some(mut task) = ready.and_then(|at| self.queue.remove(at)) {
            if let Task::Write(held) = &mut task {
                self.goes_out(held);
            }
            self.out = true;
            (self.out_starts, self.out_writes) = (task.starts(), matches!(task, Task::Write(_)));
            self.out_wait = task.wait();
            return Some(task);
        }
        let search = self.search.as_ref().filter(|s| s.job.running() && now >= s.next_at)?;
        self.out = true;
        (self.out_starts, self.out_writes, self.out_wait) = (false, false, None);
        Some(Task::Poll(search.job.id.clone()))
    }

    /// From here on the outcome is open until an answer says otherwise, also when none ever comes.
    fn goes_out(&mut self, held: &mut Held) {
        match held.write {
            Write::Save { .. } => {
                if !held.unclear {
                    // The routes known when it goes out, not when it was asked for.
                    held.known = self.saved.iter().flatten().map(|r| r.id.clone()).collect();
                }
                self.open_saving = OpenSaving::of(held);
                self.saving = Some(Held { unclear: true, ..held.clone() });
            }
            Write::Start { .. } => self.hold_start(Held { unclear: true, ..held.clone() }),
            _ => {}
        }
    }

    /// Seconds until there is something to do without a click: the running computation, or a read that waits.
    pub fn due_in(&self, now: f64) -> Option<f64> {
        let search = self.search.as_ref().filter(|s| s.job.running()).map(|s| (s.next_at - now).max(0.0));
        let read = self.wait(Wait::Read, now).filter(|_| !self.queue.is_empty());
        search.into_iter().chain(read).reduce(f64::min)
    }

    /// The task out ended without an answer (its thread broke off).
    pub fn lost(&mut self) {
        (self.out, self.stale, self.after_look) = (false, false, None);
    }

    /// Takes an answer over.
    pub fn take(&mut self, reply: Reply, now: f64) {
        self.out = false;
        if std::mem::take(&mut self.stale) {
            return;
        }
        if let Some(kind) = self.out_wait.take() {
            self.take_wait(kind, reply.error(), now);
        }
        if let Some(error) = reply.error()
            && error.code == DISABLED
        {
            // Only this area goes; the sync and every other page never hear of it. Nothing was written either.
            if let Reply::Written(held, _) = &reply {
                self.settle(held, Held::clone(held).after(error));
            }
            self.close();
            self.disabled = true;
            return;
        }
        match reply {
            Reply::Catalog(Ok(found)) => {
                self.answered = true;
                self.catalog_fails = 0;
                if let Some(catalog) = found.value {
                    self.catalog = Some(Arc::new(catalog));
                    self.catalog_tag = found.etag;
                }
                self.catalog_at = now;
            }
            // Without a first catalog the area stays hidden, so nothing is said either.
            Reply::Catalog(Err(error)) => {
                error.record("trade_routes.catalog");
                if error.action() == Action::Retry {
                    self.catalog_fails += 1;
                    self.catalog_retry = Some(now + backoff(self.catalog_fails, error.retry_after, 0.0));
                }
            }
            Reply::Times(answer) => {
                // The form shows the times only where they are known.
                if let Ok(times) = answer {
                    self.times = Some(times);
                }
            }
            Reply::Started(Ok(answer)) => self.show_job(answer, now),
            Reply::Started(Err(error)) => {
                error.record("trade_routes.start");
                if error.code == "TRADE_ROUTE_UNKNOWN_REFERENCE" || error.code.ends_with("_NOT_OFFERED") {
                    self.push(Task::Catalog(self.catalog_tag.clone()));
                }
                self.refuse(Part::Search, &error);
            }
            Reply::Job(id, answer) => self.take_job(&id, answer, now),
            Reply::Saved(answer) => match answer {
                Ok(saved) => self.take_saved(saved),
                Err(error) => {
                    // What is open stays open, and nothing is saved past it.
                    (self.saved, self.after_look) = (None, None);
                    self.refuse(Part::Saved, &error);
                }
            },
            Reply::Flight(answer) => match answer {
                Ok(None) => self.set_flight(None, None, now),
                Ok(Some(found)) => {
                    let flight = found.value.map(Arc::new).or_else(|| self.flight.clone());
                    let tag = found.etag.or_else(|| self.flight_tag.clone());
                    self.set_flight(flight, tag, now);
                }
                // Not confirmed: it is not shown as the current one.
                Err(error) => {
                    self.flight_at = None;
                    self.refuse(Part::Flight, &error);
                }
            },
            Reply::Flown(answer) => match answer {
                Ok(flown) => self.flown = Some(flown),
                Err(error) => self.refuse(Part::Flight, &error),
            },
            // The ratings held go in any case: a next read may hold fewer.
            Reply::Ratings(answer) => match answer {
                Ok(ratings) => self.ratings = Some(ratings),
                Err(error) => {
                    self.ratings = None;
                    self.refuse(Part::Ratings, &error);
                }
            },
            Reply::Mine(answer) => match answer {
                Ok(mine) => self.mine = Some(mine),
                Err(error) => self.refuse(Part::Ratings, &error),
            },
            Reply::Written(held, answer) => self.take_written(*held, answer, now),
        }
    }

    fn set_flight(&mut self, flight: Option<Arc<Flight>>, tag: Option<String>, now: f64) {
        if flight.is_some() {
            // One flight at a time: no start is under way beside it.
            self.starts.iter_mut().for_each(|h| h.unclear = false);
        }
        (self.flight, self.flight_tag, self.flight_at) = (flight, tag, Some(now));
    }

    fn show_job(&mut self, answer: JobAnswer, now: f64) {
        self.search = Some(Search { job: answer.job, next_at: now + answer.wait, fails: 0 });
    }

    fn take_job(&mut self, id: &str, answer: Result<JobAnswer, ApiError>, now: f64) {
        // A newer computation took its place meanwhile.
        let Some(search) = self.search.as_mut().filter(|s| s.job.id == id) else { return };
        match answer {
            Ok(answer) => self.show_job(answer, now),
            Err(error) if error.action() == Action::Retry && error.code != JOB_EXPIRED => {
                search.fails += 1;
                search.next_at = now + backoff(search.fails, error.retry_after, 0.0);
            }
            Err(error) => {
                self.search = None;
                self.refuse(Part::Search, &error);
            }
        }
    }

    fn take_written(&mut self, held: Held, answer: Result<Written, ApiError>, now: f64) {
        let part = part_of(&held.write);
        match answer {
            Ok(Written::Flight(flight)) => {
                if matches!(held.write, Write::Start { .. }) {
                    self.settle(&held, None);
                }
                self.set_flight(Some(Arc::new(*flight)), None, now);
            }
            Ok(Written::Ended(_)) => {
                // The wish that led to this flight is fulfilled, also when its own answer was lost.
                self.starts.clear();
                self.set_flight(None, None, now);
                self.push(Task::Flown);
            }
            Ok(Written::Saved { .. }) => {
                self.settle(&held, None);
                self.push(Task::Saved);
            }
            Ok(Written::Report(_)) => self.push(Task::Mine),
            Ok(Written::Gone) => self.push(match held.write {
                Write::DeleteSaved { .. } => Task::Saved,
                Write::DeleteFlown { .. } => Task::Flown,
                _ => Task::Mine,
            }),
            Err(error) => {
                error.record("trade_routes.write");
                // What really is over there is read again: another device may have moved it, or the answer was lost.
                if held.write.of_the_flight() {
                    self.push(Task::Flight(None));
                } else if held.write.of_the_saved() {
                    self.push(Task::Saved);
                } else if matches!(held.write, Write::DeleteFlown { .. }) {
                    self.push(Task::Flown);
                } else {
                    self.push(Task::Mine);
                }
                let left = held.clone().after(&error);
                self.settle(&held, left);
                self.refuse(part, &error);
            }
        }
    }

    /// The outcome of a saving or a start: `left` is what stays held of it.
    fn settle(&mut self, held: &Held, left: Option<Held>) {
        match held.write {
            Write::Start { .. } => {
                self.starts.retain(|h| h.write != held.write);
                if let Some(left) = left {
                    self.hold_start(left);
                }
            }
            Write::Save { .. } => {
                self.open_saving = left.as_ref().and_then(OpenSaving::of);
                self.saving = left;
            }
            _ => {}
        }
    }
}

fn part_of(write: &Write) -> Part {
    if write.of_the_saved() {
        Part::Saved
    } else if write.of_the_flight() || matches!(write, Write::DeleteFlown { .. }) {
        Part::Flight
    } else {
        Part::Ratings
    }
}

impl Reply {
    fn error(&self) -> Option<&ApiError> {
        match self {
            Reply::Catalog(Err(e))
            | Reply::Times(Err(e))
            | Reply::Started(Err(e))
            | Reply::Job(_, Err(e))
            | Reply::Saved(Err(e))
            | Reply::Flight(Err(e))
            | Reply::Flown(Err(e))
            | Reply::Ratings(Err(e))
            | Reply::Mine(Err(e))
            | Reply::Written(_, Err(e)) => Some(e),
            _ => None,
        }
    }
}
