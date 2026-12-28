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

//! The trade routes of a made-up Basetool, for the stand-in of the tests and for the preview: a small catalog,
//! searches that need a few questions, saved routes with their two counters, a flight with its own three, reports.
//! The figures are made up. It keeps to the rules the interface names, and every answer fits the schemas of the
//! contract (`tests/basetool_trade_routes.rs`).

use crate::basetool::refinery_sync::rfc3339_text;
use crate::basetool::scopes::{self, all_in};
use crate::jsonio::{self, Value};

/// A code that opens a shared route here.
pub const SHARE_CODE: &str = "K7QM-2XVD";

/// An answer: status, body, `Retry-After`.
pub struct Reply {
    pub status: u16,
    pub body: Value,
    pub retry_after: Option<u64>,
}

fn ok(body: Value) -> Reply {
    Reply { status: 200, body, retry_after: None }
}

fn created(body: Value) -> Reply {
    Reply { status: 201, body, retry_after: None }
}

fn refuse(status: u16, code: &str) -> Reply {
    Reply {
        status,
        body: object(vec![("status", Value::int(status.into())), ("code", Value::str(code))]),
        retry_after: None,
    }
}

fn object(pairs: Vec<(&str, Value)>) -> Value {
    Value::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn list(items: Vec<Value>) -> Value {
    Value::Array(items)
}

fn int(value: &Value, key: &str) -> i64 {
    match value.get(key) {
        Some(Value::Int(n)) => n.parse().unwrap_or(0),
        _ => 0,
    }
}

fn text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn array(value: &Value, key: &str) -> Vec<Value> {
    match value.get(key) {
        Some(Value::Array(items)) => items.clone(),
        _ => Vec::new(),
    }
}

fn set(value: &mut Value, key: &str, new: Value) {
    if let Value::Object(pairs) = value {
        match pairs.iter_mut().find(|(k, _)| k == key) {
            Some((_, old)) => *old = new,
            None => pairs.push((key.to_string(), new)),
        }
    }
}

fn id(kind: u32, n: u64) -> String {
    format!("{kind:08x}-0000-4000-8000-{n:012x}")
}

const SYSTEM: u32 = 0x5e;
const TERMINAL: u32 = 0x7e;
const CATEGORY: u32 = 0xca;
const GOOD: u32 = 0xc0;
const SHIP: u32 = 0x51;
const DRIVE: u32 = 0xd1;

/// System, terminal, place, kind, ways to load.
const TERMINALS: [(u64, &str, &str, &str, &[&str]); 7] = [
    (1, "Admin - Baijini Point", "Baijini Point", "SPACE_STATION", &["AUTO_LOAD", "LOADING_DOCK"]),
    (1, "TDD - Trade and Development Division - Area 18", "Area 18", "CITY", &["AUTO_LOAD"]),
    (1, "Admin - CRU-L1", "CRU-L1 Ambitious Dream Station", "SPACE_STATION", &["AUTO_LOAD", "LOADING_DOCK"]),
    (1, "Shubin Mining Facility SMO-18", "SMO-18", "OUTPOST", &["FREIGHT_ELEVATOR"]),
    (1, "CBD Lorville", "Lorville", "CITY", &["AUTO_LOAD"]),
    (2, "Admin - Ruin Station", "Ruin Station", "SPACE_STATION", &["AUTO_LOAD"]),
    (2, "Rayari Livestock Depot", "Rayari Livestock Depot", "OTHER", &["FREIGHT_ELEVATOR"]),
];
/// Name, category, illegal.
const GOODS: [(&str, u64, bool); 6] = [
    ("Iron", 1, false),
    ("Titanium", 1, false),
    ("Laranite", 1, false),
    ("Medical Supplies", 2, false),
    ("Agricultural Supplies", 2, false),
    ("WiDoW", 3, true),
];
const CATEGORIES: [&str; 3] = ["Metal", "Supplies", "Drug"];
/// Name, SCU, drive.
const SHIPS: [(&str, i64, u64); 4] =
    [("Freelancer MAX", 120, 1), ("C2 Hercules", 696, 2), ("Caterpillar", 576, 2), ("Cutlass Black", 46, 3)];
/// Name, size.
const DRIVES: [(&str, i64); 3] = [("Odyssey", 2), ("Kama", 3), ("Atlas", 1)];

/// A trade of the made-up market: commodity, from, to, SCU, purchase and sale price, seconds of the way.
type Hop = (u64, u64, u64, i64, i64, i64, i64);
/// The routes a search finds, the best first.
const ROUTES: [&[Hop]; 3] = [
    &[(3, 4, 1, 400, 2450, 2790, 540), (4, 1, 4, 400, 1710, 1905, 380)],
    &[(2, 4, 2, 400, 690, 812, 610)],
    &[(5, 5, 4, 300, 118, 141, 0)],
];

fn terminal_ref(n: u64) -> Value {
    let (_, name, ..) = TERMINALS[n as usize - 1];
    object(vec![("bt", Value::str(id(TERMINAL, n))), ("uexId", Value::int(n as i64)), ("name", Value::str(name))])
}

fn place(n: u64) -> Value {
    let (_, _, name, kind, _) = TERMINALS[n as usize - 1];
    let mut place = object(vec![("name", Value::str(name)), ("starmapName", Value::Null)]);
    // Only stations and cities carry their id of UEX.
    if matches!(kind, "SPACE_STATION" | "CITY") {
        set(&mut place, "uex", object(vec![("kind", Value::str(kind)), ("id", Value::int(n as i64))]));
    }
    place
}

fn good_ref(n: u64) -> Value {
    object(vec![
        ("bt", Value::str(id(GOOD, n))),
        ("uexId", Value::int(n as i64)),
        ("name", Value::str(GOODS[n as usize - 1].0)),
    ])
}

fn rating(value: f64, members: i64, days: i64) -> Value {
    object(vec![
        ("value", Value::Float(value)),
        ("members", Value::int(members)),
        ("ageDays", Value::int(days)),
        ("distribution", Value::Null),
    ])
}

fn danger(n: u64) -> Value {
    match n {
        1 => rating(1.5, 7, 1),
        6 => rating(4.2, 5, 0),
        _ => Value::Null,
    }
}

fn duration(seconds: Option<i64>, reason: Option<&str>) -> Value {
    object(vec![
        ("seconds", seconds.map_or(Value::Null, Value::int)),
        ("estimated", Value::Bool(seconds.is_some() && reason.is_some())),
        ("reasons", list(reason.into_iter().map(Value::str).collect())),
    ])
}

fn per_hour(profit: i64, seconds: Option<i64>) -> Value {
    seconds.filter(|s| *s > 0).map_or(Value::Null, |s| Value::int(profit * 3600 / s))
}

struct Job {
    body: Value,
    /// Questions until it is done.
    left: u32,
    routes: Vec<Value>,
}

struct Flying {
    start_id: String,
    body: Value,
    undo: Vec<Value>,
    redo: Vec<Value>,
}

/// The state of the made-up trade routes.
pub struct TradeDouble {
    /// The switch of the route tool over there.
    pub on: bool,
    /// Questions a search needs until it is done.
    pub polls: u32,
    /// Moves with a price sync; the catalog changes with it.
    pub data_version: String,
    now: f64,
    next: u64,
    jobs: Vec<(String, Job)>,
    saved: Vec<Value>,
    flight: Option<Flying>,
    history: Vec<(String, Value)>,
    mine: Vec<Value>,
    /// How many searches were started.
    pub starts: u32,
}

impl TradeDouble {
    /// `now` is the time its dates lie before.
    pub fn new(now: f64) -> TradeDouble {
        TradeDouble {
            on: true,
            polls: 1,
            data_version: "daten-1".into(),
            now,
            next: 1,
            jobs: Vec::new(),
            saved: Vec::new(),
            flight: None,
            history: Vec::new(),
            mine: Vec::new(),
            starts: 0,
        }
    }

    fn ago(&self, hours: f64) -> Value {
        Value::str(rfc3339_text(self.now - hours * 3600.0))
    }

    fn fresh(&mut self, kind: u32) -> String {
        self.next += 1;
        id(kind, self.next)
    }

    /// The saved routes with every field.
    pub fn saved(&self) -> &[Value] {
        &self.saved
    }

    /// The flight as it is answered.
    pub fn flight(&self) -> Option<&Value> {
        self.flight.as_ref().map(|f| &f.body)
    }

    /// A route saved in the web: its name and whether its figures are held back.
    pub fn save_elsewhere(&mut self, name: &str, route: usize, withheld: bool) -> String {
        let route = self.route(0, ROUTES[route], &[(1, 1)]);
        self.keep(name, Value::Null, &route, withheld)
    }

    /// Somebody renames a saved route in the web.
    pub fn rename_elsewhere(&mut self, id: &str, name: &str) {
        if let Some(route) = self.saved.iter_mut().find(|r| text(r, "id") == id) {
            let version = int(route, "labelVersion") + 1;
            set(route, "name", Value::str(name));
            set(route, "labelVersion", Value::int(version));
        }
    }

    /// The flight has this one mark now, set in the web.
    pub fn mark_elsewhere(&mut self, mark: Value) {
        if let Some(flight) = &mut self.flight {
            let counter = int(&flight.body, "routeCounter");
            flight.write_marks(list(vec![mark]), counter + 1);
        }
    }

    /// Another device moves the convoy on by one step.
    pub fn step_elsewhere(&mut self) {
        if let Some(flight) = &mut self.flight {
            let (step, counter) = (int(&flight.body, "step"), int(&flight.body, "stepCounter"));
            set(&mut flight.body, "step", Value::int(step + 1));
            set(&mut flight.body, "stepCounter", Value::int(counter + 1));
        }
    }

    pub fn catalog(&self) -> Value {
        let system = |n: u64, name: &str| {
            object(vec![("bt", Value::str(id(SYSTEM, n))), ("uexId", Value::int(n as i64)), ("name", Value::str(name))])
        };
        let end = |n: u64, name: &str| {
            let gateway = object(vec![
                ("name", Value::str(name)),
                ("uex", object(vec![("kind", Value::str("SPACE_STATION")), ("id", Value::int(70 + n as i64))])),
                ("starmapName", Value::Null),
            ]);
            object(vec![("systemBt", Value::str(id(SYSTEM, n))), ("gateway", gateway)])
        };
        let numbered = |n: usize| n as u64 + 1;
        object(vec![
            ("dataVersion", Value::str(&self.data_version)),
            ("starSystems", list(vec![system(1, "Stanton"), system(2, "Pyro")])),
            (
                "jumpConnections",
                list(vec![object(vec![
                    ("ends", list(vec![end(1, "Pyro Gateway"), end(2, "Stanton Gateway")])),
                    ("largestShipSize", Value::Null),
                ])]),
            ),
            (
                "terminals",
                list(
                    TERMINALS
                        .iter()
                        .enumerate()
                        .map(|(n, (system, name, _, kind, loading))| {
                            object(vec![
                                ("bt", Value::str(id(TERMINAL, numbered(n)))),
                                ("uexId", Value::int(n as i64 + 1)),
                                ("name", Value::str(*name)),
                                ("place", place(numbered(n))),
                                ("starSystemBt", Value::str(id(SYSTEM, *system))),
                                ("locationKind", Value::str(*kind)),
                                ("loadingModes", list(loading.iter().map(|l| Value::str(*l)).collect())),
                                ("maxBoxScu", Value::int(32)),
                                ("refuelling", Value::Bool(*kind != "OTHER")),
                                ("armistice", if *system == 1 { Value::Bool(true) } else { Value::Null }),
                                ("monitored", Value::Null),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "categories",
                list(
                    CATEGORIES
                        .iter()
                        .enumerate()
                        .map(|(n, name)| {
                            object(vec![
                                ("bt", Value::str(id(CATEGORY, numbered(n)))),
                                ("name", Value::str(*name)),
                                ("parentBt", Value::Null),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "commodities",
                list(
                    GOODS
                        .iter()
                        .enumerate()
                        .map(|(n, (name, category, illegal))| {
                            object(vec![
                                ("bt", Value::str(id(GOOD, numbered(n)))),
                                ("uexId", Value::int(n as i64 + 1)),
                                ("name", Value::str(*name)),
                                ("categoryBt", Value::str(id(CATEGORY, *category))),
                                ("illegal", Value::Bool(*illegal)),
                                ("warnings", list(Vec::new())),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "shipTypes",
                list(
                    SHIPS
                        .iter()
                        .enumerate()
                        .map(|(n, (name, scu, drive))| {
                            object(vec![
                                ("bt", Value::str(id(SHIP, numbered(n)))),
                                ("uexId", Value::int(n as i64 + 1)),
                                ("name", Value::str(*name)),
                                ("scu", Value::int(*scu)),
                                ("defaultDriveBt", Value::str(id(DRIVE, *drive))),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "quantumDrives",
                list(
                    DRIVES
                        .iter()
                        .enumerate()
                        .map(|(n, (name, size))| {
                            object(vec![
                                ("bt", Value::str(id(DRIVE, numbered(n)))),
                                ("uexId", Value::int(n as i64 + 1)),
                                ("name", Value::str(*name)),
                                ("size", Value::int(*size)),
                                ("itemClass", Value::str("CIVILIAN")),
                                ("grade", Value::str("A")),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }

    /// A route from its hops for ships given as catalog number and count.
    fn route(&self, index: usize, hops: &[Hop], ships: &[(u64, i64)]) -> Value {
        let hulls: Vec<(u64, i64)> =
            ships.iter().flat_map(|(ship, count)| (0..*count).map(|_| (*ship, SHIPS[*ship as usize - 1].1))).collect();
        // Each ship takes its part of what is offered, the first one first.
        let loads = |offered: i64| -> Vec<i64> {
            let mut left = offered;
            hulls
                .iter()
                .map(|(_, hold)| {
                    let scu = left.min(*hold);
                    left -= scu;
                    scu
                })
                .collect()
        };
        let count = hops.len() + 1;
        let round_trip = hops.first().map(|h| h.1) == hops.last().map(|h| h.2);
        let at = |stop: usize| if stop == 0 { hops[0].1 } else { hops[stop - 1].2 };
        let trade = |hop: &Hop, sale: bool| {
            let per_ship = loads(hop.3);
            object(vec![
                ("commodity", good_ref(hop.0)),
                ("side", Value::str(if sale { "SALE" } else { "PURCHASE" })),
                ("scu", Value::int(per_ship.iter().sum())),
                ("scuPerShip", list(per_ship.into_iter().map(Value::int).collect())),
                ("price", Value::int(if sale { hop.5 } else { hop.4 })),
                ("offeredScu", if sale { Value::Null } else { Value::int(hop.3) }),
                ("priceAge", Value::str(if index == 0 { "FRESH" } else { "STALE" })),
                ("priceReportedAt", self.ago(if index == 0 { 2.0 } else { 40.0 })),
                ("likely", Value::Bool(true)),
                ("availability", if index == 0 && !sale { rating(85.0, 3, 0) } else { Value::Null }),
            ])
        };
        let stops: Vec<Value> = (0..count)
            .map(|stop| {
                let n = at(stop);
                let (_, _, _, kind, loading) = TERMINALS[n as usize - 1];
                let mut trades = Vec::new();
                if stop > 0 {
                    trades.push(trade(&hops[stop - 1], true));
                }
                if stop < hops.len() {
                    trades.push(trade(&hops[stop], false));
                }
                object(vec![
                    ("terminal", terminal_ref(n)),
                    ("place", place(n)),
                    ("starSystemName", Value::str(if TERMINALS[n as usize - 1].0 == 1 { "Stanton" } else { "Pyro" })),
                    ("locationKind", Value::str(kind)),
                    ("danger", danger(n)),
                    ("bugs", Value::Null),
                    ("markers", list(Vec::new())),
                    ("violations", list(Vec::new())),
                    ("trades", list(trades)),
                    ("overheadSeconds", Value::int(600)),
                    ("surchargeSeconds", Value::int(if hulls.len() > 1 { 120 } else { 0 })),
                    ("loadingSeconds", Value::int(300)),
                    ("estimates", list(Vec::new())),
                    ("loadingModes", list(loading.iter().map(|l| Value::str(*l)).collect())),
                    ("autoLoadFee", if loading.contains(&"AUTO_LOAD") { Value::int(1200) } else { Value::Null }),
                ])
            })
            .collect();
        let known = hops.iter().all(|h| h.6 > 0);
        let stop_time = if hulls.len() > 1 { 1020 } else { 900 };
        let seconds =
            known.then(|| hops.iter().map(|h| h.6).sum::<i64>() + stop_time * i64::try_from(count).unwrap_or(0));
        let legs: Vec<Value> = hops
            .iter()
            .map(|hop| {
                let (time, metres, reason) = if hop.6 > 0 {
                    (Some(hop.6), Some(hop.6 * 50_000_000), (hop.6 > 500).then_some("ORBIT_DISTANCE"))
                } else {
                    (None, None, Some("NO_DISTANCE"))
                };
                object(vec![
                    ("duration", duration(time, reason)),
                    ("metres", metres.map_or(Value::Null, Value::int)),
                    ("path", list(vec![place(hop.1), place(hop.2)])),
                    ("sections", list(Vec::new())),
                    ("detour", Value::Null),
                ])
            })
            .collect();
        let share = |ship: usize| -> (i64, i64, i64) {
            // The money of the first purchases, then what each hop adds.
            let mut cash = 0;
            let mut need = 0;
            let mut revenue = 0;
            for hop in hops {
                let scu = loads(hop.3)[ship];
                cash -= scu * hop.4;
                need = need.min(cash);
                cash += scu * hop.5;
                revenue += scu * hop.5;
            }
            (-need, revenue, cash)
        };
        let shares: Vec<(i64, i64, i64)> = (0..hulls.len()).map(share).collect();
        let sum = |f: fn(&(i64, i64, i64)) -> i64| shares.iter().map(f).sum::<i64>();
        let profit = sum(|s| s.2);
        object(vec![
            ("index", Value::int(index as i64)),
            ("profit", Value::int(profit)),
            ("duration", duration(seconds, if known { Some("ORBIT_DISTANCE") } else { Some("NO_DISTANCE") })),
            ("profitPerHour", per_hour(profit, seconds)),
            ("capital", Value::int(sum(|s| s.0))),
            ("revenue", Value::int(sum(|s| s.1))),
            ("runsCovered", if index == 0 { Value::int(1) } else { Value::Null }),
            ("oldestPriceAt", self.ago(if index == 0 { 2.0 } else { 40.0 })),
            ("roundTrip", Value::Bool(round_trip)),
            ("stops", list(stops)),
            ("legs", list(legs)),
            (
                "lots",
                list(
                    hops.iter()
                        .enumerate()
                        .map(|(n, hop)| {
                            object(vec![
                                ("commodityBt", Value::str(id(GOOD, hop.0))),
                                ("buyStop", Value::int(n as i64)),
                                ("sellStop", Value::int(n as i64 + 1)),
                                ("scuPerShip", list(loads(hop.3).into_iter().map(Value::int).collect())),
                                ("purchasePrice", Value::int(hop.4)),
                                ("salePrice", Value::int(hop.5)),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "ships",
                list(
                    hulls
                        .iter()
                        .zip(&shares)
                        .map(|((ship, _), (capital, revenue, profit))| {
                            object(vec![
                                ("shipTypeBt", Value::str(id(SHIP, *ship))),
                                ("capital", Value::int(*capital)),
                                ("revenue", Value::int(*revenue)),
                                ("profit", Value::int(*profit)),
                                ("profitPerHour", per_hour(*profit, seconds)),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("marks", list(Vec::new())),
            ("removedTerminalBts", list(Vec::new())),
            ("missingForcedTerminalBts", list(Vec::new())),
            ("change", Value::Null),
        ])
    }

    /// The ships of a request as catalog number and count.
    fn fleet(&self, request: &Value) -> Result<Vec<(u64, i64)>, Reply> {
        let mut fleet = Vec::new();
        for (at, ship) in array(request, "ships").iter().enumerate() {
            // A hangar ship is a Freelancer MAX here.
            let bt = ship.get("shipType").map_or_else(|| id(SHIP, 1), |s| text(s, "bt"));
            let Some(n) = (1..=SHIPS.len() as u64).find(|n| id(SHIP, *n) == bt) else {
                let mut reply = refuse(400, "TRADE_ROUTE_UNKNOWN_REFERENCE");
                let error = object(vec![("pointer", Value::str(format!("/ships/{at}/shipType")))]);
                set(&mut reply.body, "errors", list(vec![error]));
                return Err(reply);
            };
            fleet.push((n, int(ship, "count").max(1)));
        }
        Ok(fleet)
    }

    fn add_job(&mut self, kind: &str, request: Value, fleet: &[(u64, i64)], routes: Vec<Value>, more: Value) -> Reply {
        self.starts += 1;
        // A new computation of the client replaces the one that still runs.
        for (_, job) in &mut self.jobs {
            if job.left > 0 {
                job.left = 0;
                set(&mut job.body, "status", Value::str("DISCARDED"));
            }
        }
        let job_id = self.fresh(0x10b);
        let ships = fleet
            .iter()
            .flat_map(|(ship, count)| (0..*count).map(|_| *ship))
            .map(|ship| {
                let (_, scu, drive) = SHIPS[ship as usize - 1];
                object(vec![
                    ("shipTypeBt", Value::str(id(SHIP, ship))),
                    ("plannedScu", Value::int(scu)),
                    ("quantumDriveBt", Value::str(id(DRIVE, drive))),
                ])
            })
            .collect();
        let body = object(vec![
            ("id", Value::str(&job_id)),
            ("kind", Value::str(kind)),
            ("status", Value::str("QUEUED")),
            ("createdAt", self.ago(0.0)),
            ("startedAt", Value::Null),
            ("endedAt", Value::Null),
            ("deadlineSeconds", Value::int(60)),
            ("request", request),
            ("ships", list(ships)),
            ("defaultLoadouts", Value::Bool(true)),
            ("frozenShipValues", Value::Bool(false)),
            ("droppedAvoidances", Value::int(0)),
            ("ahead", Value::int(1)),
            ("improvements", Value::int(0)),
            ("result", Value::Null),
        ]);
        let mut job = Job { body, left: self.polls.max(1), routes };
        // What an opened route changed goes into the result when it is done.
        if !matches!(more, Value::Null) {
            set(&mut job.body, "deviations", more);
        }
        let answer = Reply { status: 202, body: self.shown(&job), retry_after: Some(2) };
        self.jobs.push((job_id, job));
        answer
    }

    /// The job as it is answered: without what is only kept here.
    fn shown(&self, job: &Job) -> Value {
        match &job.body {
            Value::Object(pairs) => Value::Object(pairs.iter().filter(|(k, _)| k != "deviations").cloned().collect()),
            other => other.clone(),
        }
    }

    fn result(&self, routes: Vec<Value>, deviations: Value) -> Value {
        object(vec![
            ("dataVersion", Value::str(&self.data_version)),
            ("dataAt", self.ago(0.5)),
            ("routes", list(routes)),
            ("refusal", Value::Null),
            ("unknownReferenceBt", Value::Null),
            ("deviations", deviations),
            ("candidates", Value::Null),
            ("alternatives", Value::Null),
        ])
    }

    fn job_answer(&mut self, job_id: &str, stop: bool) -> Reply {
        let Some(at) = self.jobs.iter().position(|(i, _)| i == job_id) else {
            return refuse(404, "TRADE_ROUTE_JOB_EXPIRED");
        };
        if self.jobs[at].1.left > 0 {
            let done = stop || self.jobs[at].1.left == 1;
            let routes = self.jobs[at].1.routes.clone();
            let deviations = self.jobs[at].1.body.get("deviations").cloned().unwrap_or(Value::Null);
            let shown = if done { routes } else { routes.into_iter().take(1).collect() };
            let result = self.result(shown, if done { deviations } else { Value::Null });
            let (start, end) = (self.ago(0.0), self.ago(0.0));
            let job = &mut self.jobs[at].1;
            job.left = if done { 0 } else { job.left - 1 };
            let status = match (done, stop) {
                (true, true) => "STOPPED",
                (true, false) => "COMPLETED",
                _ => "RUNNING",
            };
            set(&mut job.body, "status", Value::str(status));
            set(&mut job.body, "startedAt", start);
            set(&mut job.body, "endedAt", if done { end } else { Value::Null });
            set(&mut job.body, "ahead", Value::int(0));
            set(&mut job.body, "improvements", Value::int(1));
            set(&mut job.body, "result", result);
        }
        let job = &self.jobs[at].1;
        Reply { status: 200, body: self.shown(job), retry_after: (job.left > 0).then_some(2) }
    }

    fn search(&mut self, body: &Value) -> Reply {
        let fleet = match self.fleet(body) {
            Ok(fleet) if !fleet.is_empty() => fleet,
            Ok(_) => return refuse(400, "SCHEMA_INVALID"),
            Err(reply) => return reply,
        };
        let wanted = |key: &str| body.get(key).map(|r| text(r, "bt"));
        let (start, end) = (wanted("startTerminal"), wanted("endTerminal"));
        let excluded: Vec<String> = array(body, "excludedTerminals").iter().map(|t| text(t, "bt")).collect();
        if [&start, &end].into_iter().flatten().any(|t| excluded.contains(t)) {
            return refuse(400, "TRADE_ROUTE_END_EXCLUDED");
        }
        let round = matches!(body.get("roundTrip"), Some(Value::Bool(true)));
        let max_stops = body.get("maxStops").map_or(10, |_| int(body, "maxStops"));
        let mut routes = Vec::new();
        for hops in ROUTES {
            let (first, last) = (hops[0].1, hops[hops.len() - 1].2);
            let fits = start.as_ref().is_none_or(|t| *t == id(TERMINAL, first))
                && end.as_ref().is_none_or(|t| *t == id(TERMINAL, last))
                && (!round || first == last)
                && max_stops > hops.len() as i64
                && !hops.iter().any(|h| excluded.contains(&id(TERMINAL, h.1)) || excluded.contains(&id(TERMINAL, h.2)));
            if fits {
                routes.push(self.route(routes.len(), hops, &fleet));
            }
        }
        self.add_job("SEARCH", body.clone(), &fleet, routes, Value::Null)
    }

    fn open(&mut self, route: Value, body: &Value) -> Reply {
        let fleet = match self.fleet(body) {
            Ok(fleet) if fleet.is_empty() => vec![(1, 1)],
            Ok(fleet) => fleet,
            Err(reply) => return reply,
        };
        let (profit, seconds) = (int(&route, "profit"), route.get("duration").map_or(0, |d| int(d, "seconds")));
        let change = |before: i64, now: i64| {
            let percent =
                if before == 0 { 0.0 } else { ((now - before) as f64 * 1000.0 / before as f64).round() / 10.0 };
            object(vec![("before", Value::int(before)), ("now", Value::int(now)), ("percent", Value::Float(percent))])
        };
        let deviations = object(vec![
            ("computable", Value::Bool(true)),
            ("profit", change(profit + 8000, profit)),
            ("seconds", change(seconds, seconds)),
            ("profitPerHour", change(int(&route, "profitPerHour") + 9000, int(&route, "profitPerHour"))),
            ("stops", list(Vec::new())),
            ("ships", list(Vec::new())),
            ("changedLegs", list(Vec::new())),
        ]);
        let request = object(vec![("ships", list(vec![ship_of(fleet[0])]))]);
        self.add_job("REPLAN", request, &fleet, vec![route], deviations)
    }

    /// The route of a finished computation.
    fn result_route(&self, body: &Value) -> Result<(Value, Value), Reply> {
        let job = text(body, "jobId");
        let Some((_, job)) = self.jobs.iter().find(|(i, _)| *i == job) else {
            return Err(refuse(404, "TRADE_ROUTE_JOB_EXPIRED"));
        };
        let index = int(body, "routeIndex");
        let usable = job.left == 0 && text(&job.body, "status") != "DISCARDED";
        match job.routes.get(usize::try_from(index).unwrap_or(usize::MAX)).filter(|_| usable) {
            Some(route) => Ok((route.clone(), job.body.clone())),
            None => Err(refuse(409, "TRADE_ROUTE_BASE_NOT_USABLE")),
        }
    }

    fn list_stops(route: &Value) -> Value {
        let stop = |s: &Value| {
            let part = |key: &str| s.get(key).cloned().unwrap_or(Value::Null);
            object(vec![("terminal", part("terminal")), ("place", part("place"))])
        };
        list(array(route, "stops").iter().map(stop).collect())
    }

    fn list_ships(ships: &[Value]) -> Value {
        let mut found: Vec<(String, i64)> = Vec::new();
        for ship in ships.iter().map(|s| text(s, "shipTypeBt")) {
            match found.iter_mut().find(|(s, _)| *s == ship) {
                Some((_, count)) => *count += 1,
                None => found.push((ship, 1)),
            }
        }
        list(
            found
                .into_iter()
                .map(|(s, n)| object(vec![("shipTypeBt", Value::str(s)), ("count", Value::int(n))]))
                .collect(),
        )
    }

    fn keep(&mut self, name: &str, note: Value, route: &Value, withheld: bool) -> String {
        let new = self.fresh(0x5a);
        let or_null = |v: Value| if withheld { Value::Null } else { v };
        let of = |key: &str| or_null(route.get(key).cloned().unwrap_or(Value::Null));
        self.saved.push(object(vec![
            ("id", Value::str(&new)),
            ("name", Value::str(name)),
            ("note", note),
            ("labelVersion", Value::int(0)),
            ("contentVersion", Value::int(0)),
            ("lastOpenedAt", self.ago(3.0)),
            ("dataVersion", Value::str(&self.data_version)),
            ("dataAt", self.ago(3.0)),
            ("stops", Self::list_stops(route)),
            ("ships", Self::list_ships(&array(route, "ships"))),
            ("figuresWithheld", Value::Bool(withheld)),
            ("profit", of("profit")),
            ("duration", of("duration")),
            ("profitPerHour", of("profitPerHour")),
            // Kept here for opening it; the list leaves it out.
            ("route", route.clone()),
        ]));
        new
    }

    fn saved_answer(&mut self, method: &str, rest: &str, body: &Value) -> Reply {
        let counters = |route: &Value| {
            object(vec![
                ("id", Value::str(text(route, "id"))),
                ("labelVersion", Value::int(int(route, "labelVersion"))),
                ("contentVersion", Value::int(int(route, "contentVersion"))),
            ])
        };
        if method == "GET" && rest.is_empty() {
            let without = |route: &Value| match route {
                Value::Object(pairs) => Value::Object(pairs.iter().filter(|(k, _)| k != "route").cloned().collect()),
                other => other.clone(),
            };
            return ok(object(vec![("items", list(self.saved.iter().map(without).collect()))]));
        }
        if method == "POST" && rest.is_empty() {
            let (route, _) = match self.result_route(body) {
                Ok(found) => found,
                Err(reply) => return reply,
            };
            if self.saved.len() >= 50 {
                return refuse(409, "TRADE_ROUTE_SAVED_LIMIT_REACHED");
            }
            let note = body.get("note").cloned().unwrap_or(Value::Null);
            self.keep(&text(body, "name"), note, &route, false);
            return created(self.saved.last().map_or(Value::Null, counters));
        }
        let mut parts = rest.trim_start_matches('/').split('/');
        let (route_id, action) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
        let Some(at) = self.saved.iter().position(|r| text(r, "id") == route_id) else {
            return refuse(404, "TRADE_ROUTE_NOT_FOUND");
        };
        let counter = if action == "label" { "labelVersion" } else { "contentVersion" };
        if method == "POST" && int(body, counter) != int(&self.saved[at], counter) {
            return refuse(409, "VERSION_CONFLICT");
        }
        match (method, action) {
            ("GET", "") => {
                let mut whole = self.saved[at].clone();
                set(&mut whole, "request", object(vec![("ships", list(vec![ship_of((1, 1))]))]));
                set(&mut whole, "frozenShipValues", Value::Bool(false));
                let ships = object(vec![
                    ("shipTypeBt", Value::str(id(SHIP, 1))),
                    ("plannedScu", Value::int(120)),
                    ("quantumDriveBt", Value::str(id(DRIVE, 1))),
                ]);
                set(&mut whole, "ships", list(vec![ships]));
                if let Value::Object(pairs) = &mut whole {
                    pairs.retain(|(k, _)| {
                        !matches!(k.as_str(), "stops" | "figuresWithheld" | "profit" | "duration" | "profitPerHour")
                    });
                }
                ok(whole)
            }
            ("POST", "label") => {
                set(&mut self.saved[at], "name", Value::str(text(body, "name")));
                set(&mut self.saved[at], "note", body.get("note").cloned().unwrap_or(Value::Null));
                set(&mut self.saved[at], counter, Value::int(int(body, counter) + 1));
                ok(counters(&self.saved[at]))
            }
            ("POST", "content") => {
                let (route, _) = match self.result_route(body) {
                    Ok(found) => found,
                    Err(reply) => return reply,
                };
                for key in ["profit", "duration", "profitPerHour"] {
                    set(&mut self.saved[at], key, route.get(key).cloned().unwrap_or(Value::Null));
                }
                set(&mut self.saved[at], "stops", Self::list_stops(&route));
                set(&mut self.saved[at], "ships", Self::list_ships(&array(&route, "ships")));
                set(&mut self.saved[at], "figuresWithheld", Value::Bool(false));
                set(&mut self.saved[at], "route", route);
                set(&mut self.saved[at], counter, Value::int(int(body, counter) + 1));
                ok(counters(&self.saved[at]))
            }
            ("POST", "delete") => {
                self.saved.remove(at);
                ok(object(vec![("id", Value::str(route_id))]))
            }
            _ => refuse(404, "NOT_FOUND"),
        }
    }

    fn start(&mut self, body: &Value) -> Reply {
        let start_id = text(body, "startId");
        if let Some(flight) = &self.flight {
            return if flight.start_id == start_id {
                created(flight.body.clone())
            } else {
                refuse(409, "TRADE_ROUTE_FLIGHT_RUNNING")
            };
        }
        if self.history.iter().any(|(s, _)| *s == start_id) {
            return refuse(409, "TRADE_ROUTE_FLIGHT_START_USED");
        }
        let (mut route, job) = match self.result_route(body) {
            Ok(found) => found,
            Err(reply) => return reply,
        };
        // The one route of a flight has no place in a list.
        set(&mut route, "index", Value::int(0));
        let mut jobs = Vec::new();
        for (stop, at) in array(&route, "stops").iter().enumerate() {
            for trade in array(at, "trades") {
                for (ship, scu) in array(&trade, "scuPerShip").iter().enumerate() {
                    let Value::Int(scu) = scu else { continue };
                    let part = |key: &str| trade.get(key).cloned().unwrap_or(Value::Null);
                    jobs.push(object(vec![
                        ("id", Value::str(self.fresh(0x10ad))),
                        ("stop", Value::int(stop as i64)),
                        ("ship", Value::int(ship as i64)),
                        ("commodity", part("commodity")),
                        ("side", part("side")),
                        ("plannedScu", Value::Int(scu.clone())),
                        ("plannedPrice", part("price")),
                        ("actualScu", Value::Null),
                        ("actualPrice", Value::Null),
                        ("version", Value::int(0)),
                    ]));
                }
            }
        }
        let ships = array(&job, "ships");
        let states = ships
            .iter()
            .map(|_| {
                object(vec![
                    ("cash", Value::Null),
                    ("aboard", list(Vec::new())),
                    ("gone", Value::Bool(false)),
                    ("valuesChanged", Value::Bool(false)),
                ])
            })
            .collect();
        let planned = route.get("profit").cloned().unwrap_or(Value::Null);
        let part = |key: &str| job.get(key).cloned().unwrap_or(Value::Null);
        let source = if text(&job, "kind") == "SEARCH" { "COMPUTED" } else { "SAVED" };
        let body = object(vec![
            ("id", Value::str(self.fresh(0xf1))),
            ("source", Value::str(source)),
            ("startedAt", self.ago(0.0)),
            ("lastWriteAt", self.ago(0.0)),
            ("step", Value::int(0)),
            ("stepCounter", Value::int(0)),
            ("routeCounter", Value::int(0)),
            ("request", part("request")),
            ("frozenShipValues", Value::Bool(false)),
            ("ships", part("ships")),
            ("route", route),
            ("dataVersion", Value::str(&self.data_version)),
            ("dataAt", self.ago(0.5)),
            ("pricesChanged", Value::Bool(false)),
            ("loadingJobs", list(jobs)),
            ("shipStates", list(states)),
            ("earned", Value::int(0)),
            ("planned", planned),
            ("aboardValue", Value::int(0)),
            ("undoSteps", Value::int(0)),
            ("redoSteps", Value::int(0)),
            ("change", Value::Null),
        ]);
        let mut flight = Flying { start_id, body, undo: Vec::new(), redo: Vec::new() };
        count_up(&mut flight.body);
        let answer = created(flight.body.clone());
        self.flight = Some(flight);
        answer
    }

    fn tick(&mut self, job_id: &str, body: &Value) -> Reply {
        let Some(flight) = self.flight.as_mut() else { return refuse(404, "TRADE_ROUTE_NO_FLIGHT") };
        let mut jobs = array(&flight.body, "loadingJobs");
        let Some(at) = jobs.iter().position(|j| text(j, "id") == job_id) else {
            return refuse(404, "TRADE_ROUTE_NO_FLIGHT");
        };
        if int(&jobs[at], "version") != int(body, "version") {
            return refuse(409, "VERSION_CONFLICT");
        }
        if int(&jobs[at], "stop") * 2 != int(&flight.body, "step") {
            return refuse(400, "TRADE_ROUTE_POSITION_INVALID");
        }
        let planned = int(&jobs[at], "plannedScu");
        let ticked = matches!(body.get("ticked"), Some(Value::Bool(true)));
        let scu = body.get("actualScu").map_or(planned, |_| int(body, "actualScu"));
        let price = body.get("actualPrice").map_or(int(&jobs[at], "plannedPrice"), |_| int(body, "actualPrice"));
        if scu > planned {
            return refuse(400, "TRADE_ROUTE_TICK_OUT_OF_BOUNDS");
        }
        let version = int(&jobs[at], "version") + 1;
        set(&mut jobs[at], "actualScu", if ticked { Value::int(scu) } else { Value::Null });
        set(&mut jobs[at], "actualPrice", if ticked { Value::int(price) } else { Value::Null });
        set(&mut jobs[at], "version", Value::int(version));
        if ticked && scu != planned {
            // The rest is planned anew: what was not bought is not sold.
            let (ship, good) = (int(&jobs[at], "ship"), jobs[at].get("commodity").cloned());
            for job in jobs.iter_mut().skip(at + 1) {
                if int(job, "ship") == ship && job.get("commodity") == good.as_ref() && text(job, "side") == "SALE" {
                    set(job, "plannedScu", Value::int(scu));
                }
            }
            let counter = int(&flight.body, "routeCounter") + 1;
            set(&mut flight.body, "routeCounter", Value::int(counter));
        }
        set(&mut flight.body, "loadingJobs", list(jobs));
        flight.undo.clear();
        flight.redo.clear();
        count_up(&mut flight.body);
        ok(flight.body.clone())
    }

    fn flight_answer(&mut self, method: &str, rest: &str, body: &Value) -> Reply {
        match (method, rest) {
            ("GET", "") => match &self.flight {
                Some(flight) => ok(flight.body.clone()),
                None => refuse(404, "TRADE_ROUTE_NO_FLIGHT"),
            },
            ("POST", "") => self.start(body),
            ("GET", "/history") => {
                ok(object(vec![("items", list(self.history.iter().rev().map(|(_, e)| e.clone()).collect()))]))
            }
            ("POST", rest) if rest.starts_with("/history/") => {
                let entry = rest.trim_start_matches("/history/").trim_end_matches("/delete").to_string();
                let before = self.history.len();
                self.history.retain(|(_, e)| text(e, "id") != entry);
                if self.history.len() == before {
                    refuse(404, "TRADE_ROUTE_NO_FLIGHT")
                } else {
                    ok(object(vec![("historyId", Value::str(entry))]))
                }
            }
            ("POST", rest) if rest.starts_with("/loading-jobs/") => {
                self.tick(rest.trim_start_matches("/loading-jobs/"), body)
            }
            ("POST", action) => self.flight_write(action, body),
            _ => refuse(404, "NOT_FOUND"),
        }
    }

    fn flight_write(&mut self, action: &str, body: &Value) -> Reply {
        let Some(flight) = self.flight.as_mut().filter(|f| text(&f.body, "id") == text(body, "flightId")) else {
            return refuse(404, "TRADE_ROUTE_NO_FLIGHT");
        };
        let step = int(&flight.body, "step");
        let last = (array(flight.body.get("route").unwrap_or(&Value::Null), "stops").len() as i64 - 1) * 2;
        if action == "/position" {
            let (from, to) = (int(body, "fromStep"), int(body, "toStep"));
            if to == step {
                return ok(flight.body.clone());
            }
            if from != step || int(body, "stepCounter") != int(&flight.body, "stepCounter") {
                return refuse(409, "VERSION_CONFLICT");
            }
            if (to - from).abs() != 1 || !(0..=last).contains(&to) {
                return refuse(400, "TRADE_ROUTE_POSITION_INVALID");
            }
            let counter = int(&flight.body, "stepCounter") + 1;
            set(&mut flight.body, "step", Value::int(to));
            set(&mut flight.body, "stepCounter", Value::int(counter));
            return ok(flight.body.clone());
        }
        let counter = int(&flight.body, "routeCounter");
        if int(body, "routeCounter") != counter {
            return refuse(409, "VERSION_CONFLICT");
        }
        let marks_of =
            |flight: &Value| flight.get("route").and_then(|r| r.get("marks")).cloned().unwrap_or(Value::Null);
        match action {
            "/marks" => {
                let stops = array(flight.body.get("route").unwrap_or(&Value::Null), "stops");
                let marks: Vec<Value> = array(body, "marks");
                let on_route = |mark: &Value| {
                    let wanted = mark.get("terminal").map(|t| text(t, "bt"));
                    stops.iter().any(|s| s.get("terminal").map(|t| text(t, "bt")) == wanted)
                };
                if !marks.iter().all(on_route) {
                    return refuse(400, "TRADE_ROUTE_MARK_INVALID");
                }
                flight.undo.push(marks_of(&flight.body));
                flight.redo.clear();
                let bt = |mark: &Value, key: &str| Value::str(mark.get(key).map(|t| text(t, "bt")).unwrap_or_default());
                let kept = marks
                    .iter()
                    .map(|m| {
                        object(vec![
                            ("terminalBt", bt(m, "terminal")),
                            ("commodityBt", bt(m, "commodity")),
                            ("side", Value::str(text(m, "side"))),
                            ("remainingScu", Value::int(int(m, "remainingScu"))),
                        ])
                    })
                    .collect();
                flight.write_marks(list(kept), counter + 1);
            }
            "/undo" => {
                if let Some(old) = flight.undo.pop() {
                    flight.redo.push(marks_of(&flight.body));
                    flight.write_marks(old, counter + 1);
                }
            }
            "/redo" => {
                if let Some(newer) = flight.redo.pop() {
                    flight.undo.push(marks_of(&flight.body));
                    flight.write_marks(newer, counter + 1);
                }
            }
            "/finish" | "/abandon" => {
                if action == "/finish" && step != last {
                    return refuse(400, "TRADE_ROUTE_POSITION_INVALID");
                }
                return self.end_flight(action == "/finish");
            }
            _ => return refuse(404, "NOT_FOUND"),
        }
        ok(flight.body.clone())
    }

    fn end_flight(&mut self, finished: bool) -> Reply {
        let Some(flight) = self.flight.take() else { return refuse(404, "TRADE_ROUTE_NO_FLIGHT") };
        let entry = self.fresh(0x415);
        let part = |key: &str| flight.body.get(key).cloned().unwrap_or(Value::Null);
        let route = part("route");
        let value = object(vec![
            ("id", Value::str(&entry)),
            ("source", part("source")),
            ("outcome", Value::str(if finished { "FINISHED" } else { "ABANDONED" })),
            ("stopReached", Value::int(int(&flight.body, "step") / 2 + 1)),
            ("endedAt", self.ago(0.0)),
            ("stops", Self::list_stops(&route)),
            ("ships", Self::list_ships(&array(&flight.body, "ships"))),
            ("figuresWithheld", Value::Bool(false)),
            ("earned", part("earned")),
            ("planned", route.get("profit").cloned().unwrap_or(Value::Null)),
        ]);
        self.history.push((flight.start_id, value));
        ok(object(vec![("historyId", Value::str(entry))]))
    }

    fn ratings(&self) -> Value {
        let terminal = object(vec![
            ("terminal", terminal_ref(4)),
            ("bugs", rating(2.3, 4, 3)),
            (
                "availability",
                list(vec![object(vec![
                    ("commodity", good_ref(3)),
                    ("side", Value::str("PURCHASE")),
                    ("rating", rating(85.0, 3, 0)),
                ])]),
            ),
        ]);
        let place = |n: u64| object(vec![("place", place(n)), ("danger", danger(n))]);
        object(vec![
            ("dataVersion", Value::str(&self.data_version)),
            ("places", list(vec![place(1), place(6)])),
            ("terminals", list(vec![terminal])),
        ])
    }

    fn report(&mut self, body: &Value) -> Reply {
        let bt = body.get("terminal").map(|t| text(t, "bt")).unwrap_or_default();
        let Some(n) = (1..=TERMINALS.len() as u64).find(|n| id(TERMINAL, *n) == bt) else {
            return refuse(400, "TRADE_ROUTE_UNKNOWN_REFERENCE");
        };
        let scale = text(body, "scale");
        let goods = body
            .get("commodity")
            .and_then(|c| (1..=GOODS.len() as u64).find(|n| id(GOOD, *n) == text(c, "bt")))
            .map_or(Value::Null, good_ref);
        let of_place = scale == "DANGER";
        let report = object(vec![
            ("id", Value::str(self.fresh(0x4e9))),
            ("scale", Value::str(&scale)),
            ("place", if of_place { place(n) } else { Value::Null }),
            ("terminal", if of_place { Value::Null } else { terminal_ref(n) }),
            ("commodity", goods.clone()),
            ("side", body.get("side").cloned().unwrap_or(Value::Null)),
            ("value", Value::int(int(body, "value"))),
            ("reportedAt", self.ago(0.0)),
            ("weightPercent", Value::int(100)),
            ("countsUntil", self.ago(-168.0)),
        ]);
        // The same thing on the same day replaces the first.
        let same = |old: &Value| {
            ["scale", "place", "terminal", "commodity", "side"].iter().all(|k| old.get(k) == report.get(k))
        };
        self.mine.retain(|old| !same(old));
        self.mine.insert(0, report.clone());
        ok(report)
    }

    /// Answers a request below `/trade-routes` (`route` with it).
    pub fn answer(&mut self, method: &str, route: &str, body: &Value, rights: &[String]) -> Reply {
        if !self.on {
            return refuse(404, "TRADE_ROUTES_DISABLED");
        }
        let route = route.trim_start_matches("/trade-routes");
        let write = method == "POST";
        let needed: &[&str] = match route {
            "/jobs/open-saved" => &[scopes::ROUTES_PLAN, scopes::ROUTES_READ],
            r if r.starts_with("/saved-routes") && write => &[scopes::ROUTES_READ, scopes::ROUTES_WRITE],
            r if r.starts_with("/saved-routes") => &[scopes::ROUTES_READ],
            r if r.starts_with("/flight") => &[scopes::ROUTES_FLY],
            r if r.starts_with("/stop-ratings") && write => &[scopes::RATINGS_READ, scopes::RATINGS_WRITE],
            r if r.starts_with("/stop-ratings") => &[scopes::RATINGS_READ],
            _ => &[scopes::ROUTES_PLAN],
        };
        if !all_in(needed, rights) {
            return refuse(403, "SCOPE_MISSING");
        }
        match (method, route) {
            ("GET", "/catalog") => ok(self.catalog()),
            ("GET", "/settings") => {
                let minutes = |city: i64, other: i64| {
                    object(vec![
                        ("spaceStation", Value::int(other)),
                        ("city", Value::int(city)),
                        ("outpost", Value::int(other)),
                        ("other", Value::int(other)),
                    ])
                };
                ok(object(vec![
                    ("version", Value::int(3)),
                    ("stopOverheads", minutes(20, 10)),
                    ("convoySurcharges", minutes(2, 2)),
                ]))
            }
            ("POST", "/jobs/search") => self.search(body),
            ("POST", "/jobs/open-saved") => {
                let wanted = text(body, "savedRouteId");
                match self.saved.iter().find(|r| text(r, "id") == wanted).and_then(|r| r.get("route").cloned()) {
                    Some(route) => self.open(route, body),
                    None => refuse(404, "TRADE_ROUTE_NOT_FOUND"),
                }
            }
            ("POST", "/jobs/open-shared") => {
                let plain = |code: &str| -> String {
                    code.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_uppercase()).collect()
                };
                if plain(&text(body, "code")) == plain(SHARE_CODE) {
                    let route = self.route(0, ROUTES[0], &[(1, 1)]);
                    self.open(route, body)
                } else {
                    refuse(404, "TRADE_ROUTE_SHARE_NOT_FOUND")
                }
            }
            (_, job) if job.starts_with("/jobs/") => {
                let job = job.trim_start_matches("/jobs/");
                match (method, job.strip_suffix("/stop")) {
                    ("GET", None) => self.job_answer(job, false),
                    ("POST", Some(job)) => self.job_answer(job, true),
                    _ => refuse(404, "NOT_FOUND"),
                }
            }
            (_, saved) if saved.starts_with("/saved-routes") => {
                self.saved_answer(method, saved.trim_start_matches("/saved-routes"), body)
            }
            (_, flight) if flight.starts_with("/flight") => {
                self.flight_answer(method, flight.trim_start_matches("/flight"), body)
            }
            ("GET", "/stop-ratings") => ok(self.ratings()),
            ("GET", "/stop-ratings/mine") => ok(object(vec![("items", list(self.mine.clone()))])),
            ("POST", "/stop-ratings/reports") => self.report(body),
            ("POST", report) if report.starts_with("/stop-ratings/reports/") => {
                let gone = report.trim_start_matches("/stop-ratings/reports/").trim_end_matches("/delete").to_string();
                let before = self.mine.len();
                self.mine.retain(|r| text(r, "id") != gone);
                if self.mine.len() == before {
                    refuse(404, "NOT_FOUND")
                } else {
                    ok(object(vec![("id", Value::str(gone))]))
                }
            }
            _ => refuse(404, "NOT_FOUND"),
        }
    }
}

impl Flying {
    fn write_marks(&mut self, marks: Value, counter: i64) {
        if let Value::Object(pairs) = &mut self.body
            && let Some((_, route)) = pairs.iter_mut().find(|(k, _)| k == "route")
        {
            set(route, "marks", marks);
        }
        set(&mut self.body, "routeCounter", Value::int(counter));
        set(&mut self.body, "undoSteps", Value::int(self.undo.len() as i64));
        set(&mut self.body, "redoSteps", Value::int(self.redo.len() as i64));
    }
}

fn ship_of((ship, count): (u64, i64)) -> Value {
    object(vec![("shipType", object(vec![("bt", Value::str(id(SHIP, ship)))])), ("count", Value::int(count))])
}

/// Earned, planned and aboard from the loading jobs.
fn count_up(flight: &mut Value) {
    let jobs = array(flight, "loadingJobs");
    let ships = array(flight, "ships").len();
    let (mut earned, mut planned, mut aboard_value) = (0, 0, 0);
    let mut states = Vec::new();
    for ship in 0..ships as i64 {
        let mut aboard: Vec<(Value, i64, i64)> = Vec::new();
        for job in jobs.iter().filter(|j| int(j, "ship") == ship) {
            let good = job.get("commodity").cloned().unwrap_or(Value::Null);
            let sale = text(job, "side") == "SALE";
            if matches!(job.get("actualScu"), Some(Value::Null)) {
                let value = int(job, "plannedScu") * int(job, "plannedPrice");
                planned += if sale { value } else { 0 };
                continue;
            }
            let (scu, price) = (int(job, "actualScu"), int(job, "actualPrice"));
            let held = aboard.iter_mut().find(|(g, _, _)| *g == good);
            match (sale, held) {
                (false, Some(held)) => (held.1, held.2) = (held.1 + scu, held.2 + scu * price),
                (false, None) => aboard.push((good, scu, scu * price)),
                (true, held) => {
                    earned += scu * price;
                    if let Some(held) = held {
                        held.2 -= held.2 * scu / held.1.max(1);
                        held.1 -= scu;
                    }
                }
            }
        }
        aboard.retain(|(_, scu, _)| *scu > 0);
        aboard_value += aboard.iter().map(|(_, _, v)| v).sum::<i64>();
        let aboard = aboard
            .into_iter()
            .map(|(good, scu, value)| {
                object(vec![("commodity", good), ("scu", Value::int(scu)), ("value", Value::int(value))])
            })
            .collect();
        states.push(object(vec![
            ("cash", Value::Null),
            ("aboard", list(aboard)),
            ("gone", Value::Bool(false)),
            ("valuesChanged", Value::Bool(false)),
        ]));
    }
    set(flight, "shipStates", list(states));
    set(flight, "earned", Value::int(earned));
    set(flight, "planned", Value::int(planned));
    set(flight, "aboardValue", Value::int(aboard_value));
}

/// The strong `ETag` of an answer.
pub fn etag(body: &Value) -> String {
    let hash = jsonio::dumps(body, None, false)
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    format!("\"{hash:016x}\"")
}

/// Whether an answer to this path carries an `ETag`.
pub fn tagged(route: &str) -> bool {
    matches!(route, "/trade-routes/catalog" | "/trade-routes/flight")
}
