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

//! The trade routes of the Basetool (`/trade-routes`): searching, the saved routes, the route in flight and the
//! reports of the members about the stops.
//!
//! | Module | Does |
//! |---|---|
//! | `model` | the answers read into types; no figure is calculated here |
//! | `wish` | what a search asks for |
//! | `write` | everything that changes something over there, each under its own key |
//! | `desk` | what the page holds and asks next: one request after the other, without the net |
//! | `texts` | the codes in words; an unknown one is called unknown |
//!
//! ⚠⚠ **A share code opens the route for anyone who has it, and the names of saved routes are the member's words.**
//! Neither goes into a log, an error report or an address: they travel in bodies only, the types that hold them have
//! no `Debug`, and [`quiet`] takes the texts out of every error.
//!
//! ⚠ **Nothing runs by a timer.** A search, an opening and every write follow a click; only a job that runs is asked
//! about again, after the wait the Basetool names. All of it lives in memory only; over a restart the settings keep
//! what is open of a saving or a start (`write::open_json`), as ids and without any name.

pub mod desk;
pub mod model;
pub mod texts;
pub mod wish;
pub mod write;

use crate::basetool::bank::path_segment;
use crate::basetool::connection::{Answer, Connection};
use crate::basetool::error::ApiError;
use crate::basetool::scopes::{self, all_in};
use crate::basetool::trade_routes::model::{
    Catalog, Flight, Flown, Ratings, Report, RouteJob, SavedRoute, StopTimes, rows,
};
use crate::basetool::trade_routes::wish::{Ship, Wish, ships_json};
use crate::jsonio::Value;

pub const CATALOG: &str = "/trade-routes/catalog";
pub const TIMES: &str = "/trade-routes/settings";
pub const JOBS: &str = "/trade-routes/jobs";
pub const SAVED: &str = "/trade-routes/saved-routes";
pub const FLIGHT: &str = "/trade-routes/flight";
pub const HISTORY: &str = "/trade-routes/flight/history";
pub const RATINGS: &str = "/trade-routes/stop-ratings";
pub const MINE: &str = "/trade-routes/stop-ratings/mine";
pub const REPORTS: &str = "/trade-routes/stop-ratings/reports";

/// The route tool of the Basetool is switched off.
pub const DISABLED: &str = "TRADE_ROUTES_DISABLED";
/// A job is over for good.
pub const JOB_EXPIRED: &str = "TRADE_ROUTE_JOB_EXPIRED";
/// The member flies nothing.
pub const NO_FLIGHT: &str = "TRADE_ROUTE_NO_FLIGHT";
/// Seconds between two questions about a job when the Basetool names none.
pub const POLL: f64 = 2.0;

/// What the member may do here, by the rights granted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Access {
    /// Read the saved routes.
    pub saved: bool,
    /// Save, rename, replace and delete them.
    pub save: bool,
    pub fly: bool,
    /// Read what the members report about the stops.
    pub ratings: bool,
    pub report: bool,
    /// Name an own ship of the hangar over there.
    pub hangar: bool,
}

impl Access {
    /// `None` without the right to plan: the area is not there then.
    pub fn of(rights: &[String]) -> Option<Access> {
        let has = |all: &[&str]| all_in(all, rights);
        has(&[scopes::ROUTES_PLAN]).then(|| Access {
            saved: has(&[scopes::ROUTES_READ]),
            save: has(&[scopes::ROUTES_READ, scopes::ROUTES_WRITE]),
            fly: has(&[scopes::ROUTES_FLY]),
            ratings: has(&[scopes::RATINGS_READ]),
            report: has(&[scopes::RATINGS_READ, scopes::RATINGS_WRITE]),
            hangar: has(&["exchange.hangar.read"]),
        })
    }
}

/// An error of this area for the outside: without the ids of its path and without any text of the answer, except the
/// place of a wrong reference and the star systems out of reach, which the page names.
pub fn quiet(error: &ApiError) -> ApiError {
    let kept = |key: &str| error.problem.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone());
    let mut out = error.private();
    if let Some(systems) = kept("starSystems") {
        out.problem.push(("starSystems".into(), systems));
    }
    let pointer = kept("errors").and_then(|errors| match &errors {
        Value::Array(all) => all.first().and_then(|e| e.get("pointer")).cloned(),
        _ => None,
    });
    if let Some(pointer) = pointer {
        out.problem.push(("pointer".into(), pointer));
    }
    out
}

fn ask(conn: &Connection, method: &str, path: &str, body: Option<&Value>) -> Result<Answer, ApiError> {
    conn.exchange(method, path, body, &[], None, None).map_err(|e| quiet(&e))
}

fn read(conn: &Connection, path: &str) -> Result<Value, ApiError> {
    ask(conn, "GET", path, None).map(|answer| Value::Object(answer.body))
}

/// Something read with its `ETag`; `value` is `None` when what is held is still the current one.
pub struct Tagged<T> {
    pub value: Option<T>,
    pub etag: Option<String>,
}

fn read_tagged<T>(
    conn: &Connection,
    path: &str,
    known: Option<&str>,
    parse: fn(&Value) -> T,
) -> Result<Tagged<T>, ApiError> {
    let answer = conn.exchange("GET", path, None, &[], None, known).map_err(|e| quiet(&e))?;
    Ok(Tagged { value: (!answer.unchanged).then(|| parse(&Value::Object(answer.body))), etag: answer.etag })
}

pub fn read_catalog(conn: &Connection, known: Option<&str>) -> Result<Tagged<Catalog>, ApiError> {
    read_tagged(conn, CATALOG, known, Catalog::parse)
}

pub fn read_times(conn: &Connection) -> Result<StopTimes, ApiError> {
    read(conn, TIMES).map(|v| StopTimes::parse(&v))
}

/// A job as it stands, and the seconds to wait before asking again.
#[derive(Clone, Debug, PartialEq)]
pub struct JobAnswer {
    pub job: RouteJob,
    pub wait: f64,
}

fn job_answer(answer: Answer) -> JobAnswer {
    let wait = answer.retry_after.map_or(POLL, |s| s as f64);
    JobAnswer { job: RouteJob::parse(&Value::Object(answer.body)), wait }
}

/// Starts a computation at `path` below the jobs. A start is no write: it has no key, and the same one twice joins
/// the first.
pub fn start_job(conn: &Connection, path: &str, body: &Value) -> Result<JobAnswer, ApiError> {
    ask(conn, "POST", &format!("{JOBS}/{path}"), Some(body)).map(job_answer)
}

pub fn search(conn: &Connection, wish: &Wish) -> Result<JobAnswer, ApiError> {
    start_job(conn, "search", &wish::body(wish))
}

fn with_ships(key: &str, value: &str, ships: &[Ship]) -> Value {
    let mut body = vec![(key.to_string(), Value::str(value))];
    if !ships.is_empty() {
        body.push(("ships".into(), ships_json(ships)));
    }
    Value::Object(body)
}

/// Opens a saved route: its stops planned anew on today's prices, with other ships when some are given.
pub fn open_saved(conn: &Connection, id: &str, ships: &[Ship]) -> Result<JobAnswer, ApiError> {
    start_job(conn, "open-saved", &with_ships("savedRouteId", id, ships))
}

/// Opens a route another member shared. ⚠ The code goes into the body only.
pub fn open_shared(conn: &Connection, code: &str, ships: &[Ship]) -> Result<JobAnswer, ApiError> {
    start_job(conn, "open-shared", &with_ships("code", code, ships))
}

pub fn read_job(conn: &Connection, id: &str) -> Result<JobAnswer, ApiError> {
    ask(conn, "GET", &format!("{JOBS}/{}", path_segment(id)), None).map(job_answer)
}

/// Stops a search; it keeps the best route it found.
pub fn stop_job(conn: &Connection, id: &str) -> Result<JobAnswer, ApiError> {
    ask(conn, "POST", &format!("{JOBS}/{}/stop", path_segment(id)), None).map(job_answer)
}

pub fn read_saved(conn: &Connection) -> Result<Vec<SavedRoute>, ApiError> {
    read(conn, SAVED).map(|v| rows(&v, "items").iter().map(SavedRoute::parse).collect())
}

/// One saved route with its stops, trades and figures.
pub fn read_saved_route(conn: &Connection, id: &str) -> Result<(SavedRoute, model::Route), ApiError> {
    let value = read(conn, &format!("{SAVED}/{}", path_segment(id)))?;
    let route = value.get("route").map_or_else(|| model::Route::parse(&Value::Null), model::Route::parse);
    Ok((SavedRoute::parse(&value), route))
}

/// The route in flight; `Ok(None)` when the member flies none.
pub fn read_flight(conn: &Connection, known: Option<&str>) -> Result<Option<Tagged<Flight>>, ApiError> {
    match read_tagged(conn, FLIGHT, known, Flight::parse) {
        Ok(found) => Ok(Some(found)),
        Err(error) if error.code == NO_FLIGHT => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn read_flown(conn: &Connection) -> Result<Vec<Flown>, ApiError> {
    read(conn, HISTORY).map(|v| rows(&v, "items").iter().map(Flown::parse).collect())
}

pub fn read_ratings(conn: &Connection) -> Result<Ratings, ApiError> {
    read(conn, RATINGS).map(|v| Ratings::parse(&v))
}

pub fn read_mine(conn: &Connection) -> Result<Vec<Report>, ApiError> {
    read(conn, MINE).map(|v| rows(&v, "items").iter().map(Report::parse).collect())
}
