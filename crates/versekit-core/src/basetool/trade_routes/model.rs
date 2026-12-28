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

//! What the Basetool answers about trade routes, read into types. Nothing is calculated here: every figure is the
//! one of the Basetool, and what it does not know stays `None`. A code VerseKit does not know stays as it came; the
//! texts call it unknown.

use crate::basetool::refinery_sync::rfc3339;
use crate::jsonio::Value;

pub(super) fn text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn texts(value: &Value, key: &str) -> Vec<String> {
    rows(value, key).iter().filter_map(Value::as_str).map(str::to_string).collect()
}

/// A number the answer may leave open.
pub(super) fn number(value: &Value, key: &str) -> Option<f64> {
    match value.get(key) {
        Some(Value::Int(n)) => n.parse().ok(),
        Some(Value::Float(x)) => Some(*x),
        _ => None,
    }
}

/// A whole number the answer may leave open.
pub(super) fn whole(value: &Value, key: &str) -> Option<i64> {
    match value.get(key) {
        Some(Value::Int(n)) => n.parse().ok(),
        Some(Value::Float(x)) if x.is_finite() && x.fract() == 0.0 => Some(*x as i64),
        _ => None,
    }
}

fn flag(value: &Value, key: &str) -> bool {
    matches!(value.get(key), Some(Value::Bool(true)))
}

fn yes_no(value: &Value, key: &str) -> Option<bool> {
    match value.get(key) {
        Some(Value::Bool(on)) => Some(*on),
        _ => None,
    }
}

pub(super) fn rows<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    match value.get(key) {
        Some(Value::Array(items)) => items,
        _ => &[],
    }
}

/// A part that may be `null`.
fn part<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.get(key).filter(|v| matches!(v, Value::Object(_)))
}

fn time(value: &Value, key: &str) -> Option<f64> {
    value.get(key).and_then(Value::as_str).and_then(rfc3339)
}

fn whole_list(value: &Value, key: &str) -> Vec<Option<i64>> {
    rows(value, key)
        .iter()
        .map(|v| match v {
            Value::Int(n) => n.parse().ok(),
            _ => None,
        })
        .collect()
}

/// Something of the catalog with its id and its name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Named {
    pub bt: String,
    pub name: String,
}

impl Named {
    fn parse(value: &Value) -> Named {
        Named { bt: text(value, "bt"), name: text(value, "name") }
    }

    fn of(value: &Value, key: &str) -> Named {
        value.get(key).map(Named::parse).unwrap_or_default()
    }
}

// ------------------------------------------------------------ the catalog

#[derive(Clone, Debug, PartialEq)]
pub struct Terminal {
    pub bt: String,
    pub name: String,
    /// The place it stands at.
    pub place: String,
    pub system: Option<String>,
    /// `SPACE_STATION`, `CITY`, `OUTPOST`, `OTHER` or a new one.
    pub kind: String,
    pub loading: Vec<String>,
    pub refuelling: bool,
    pub armistice: Option<bool>,
    pub monitored: Option<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Commodity {
    pub bt: String,
    pub name: String,
    pub category: String,
    pub illegal: bool,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShipType {
    pub bt: String,
    pub name: String,
    pub scu: Option<i64>,
    pub drive: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Drive {
    pub bt: String,
    pub name: String,
    pub size: Option<i64>,
    pub class: String,
    pub grade: String,
}

/// A connection between two star systems, by their ids.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    pub systems: [String; 2],
}

/// What a search can name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Catalog {
    pub data_version: String,
    pub systems: Vec<Named>,
    pub connections: Vec<Connection>,
    pub terminals: Vec<Terminal>,
    pub categories: Vec<Named>,
    pub commodities: Vec<Commodity>,
    pub ships: Vec<ShipType>,
    pub drives: Vec<Drive>,
}

impl Catalog {
    pub fn parse(value: &Value) -> Catalog {
        Catalog {
            data_version: text(value, "dataVersion"),
            systems: rows(value, "starSystems").iter().map(Named::parse).collect(),
            connections: rows(value, "jumpConnections")
                .iter()
                .filter_map(|c| match rows(c, "ends") {
                    [a, b] => Some(Connection { systems: [text(a, "systemBt"), text(b, "systemBt")] }),
                    _ => None,
                })
                .collect(),
            terminals: rows(value, "terminals")
                .iter()
                .map(|t| Terminal {
                    bt: text(t, "bt"),
                    name: text(t, "name"),
                    place: t.get("place").map(|p| text(p, "name")).unwrap_or_default(),
                    system: Some(text(t, "starSystemBt")).filter(|s| !s.is_empty()),
                    kind: text(t, "locationKind"),
                    loading: texts(t, "loadingModes"),
                    refuelling: flag(t, "refuelling"),
                    armistice: yes_no(t, "armistice"),
                    monitored: yes_no(t, "monitored"),
                })
                .collect(),
            categories: rows(value, "categories").iter().map(Named::parse).collect(),
            commodities: rows(value, "commodities")
                .iter()
                .map(|c| Commodity {
                    bt: text(c, "bt"),
                    name: text(c, "name"),
                    category: text(c, "categoryBt"),
                    illegal: flag(c, "illegal"),
                    warnings: texts(c, "warnings"),
                })
                .collect(),
            ships: rows(value, "shipTypes")
                .iter()
                .map(|s| ShipType {
                    bt: text(s, "bt"),
                    name: text(s, "name"),
                    scu: whole(s, "scu"),
                    drive: Some(text(s, "defaultDriveBt")).filter(|d| !d.is_empty()),
                })
                .collect(),
            drives: rows(value, "quantumDrives")
                .iter()
                .map(|d| Drive {
                    bt: text(d, "bt"),
                    name: text(d, "name"),
                    size: whole(d, "size"),
                    class: text(d, "itemClass"),
                    grade: text(d, "grade"),
                })
                .collect(),
        }
    }

    pub fn ship(&self, bt: &str) -> Option<&ShipType> {
        self.ships.iter().find(|s| s.bt == bt)
    }

    /// The name of the ship type; empty when the catalog does not have it.
    pub fn ship_name(&self, bt: &str) -> &str {
        self.ship(bt).map_or("", |s| s.name.as_str())
    }

    pub fn terminal(&self, bt: &str) -> Option<&Terminal> {
        self.terminals.iter().find(|t| t.bt == bt)
    }

    pub fn system_name(&self, bt: &str) -> &str {
        self.systems.iter().find(|s| s.bt == bt).map_or("", |s| s.name.as_str())
    }

    pub fn commodity_name(&self, bt: &str) -> &str {
        self.commodities.iter().find(|c| c.bt == bt).map_or("", |c| c.name.as_str())
    }

    /// The name behind an id of any kind, for a refusal that names one.
    pub fn name_of(&self, bt: &str) -> Option<&str> {
        self.terminal(bt)
            .map(|t| t.name.as_str())
            .or_else(|| Some(self.commodity_name(bt)).filter(|n| !n.is_empty()))
            .or_else(|| Some(self.ship_name(bt)).filter(|n| !n.is_empty()))
            .or_else(|| Some(self.system_name(bt)).filter(|n| !n.is_empty()))
            .or_else(|| self.drives.iter().find(|d| d.bt == bt).map(|d| d.name.as_str()))
            .or_else(|| self.categories.iter().find(|c| c.bt == bt).map(|c| c.name.as_str()))
    }
}

/// Minutes per kind of place; `None` where the Basetool names none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Minutes {
    pub station: Option<i64>,
    pub city: Option<i64>,
    pub outpost: Option<i64>,
    pub other: Option<i64>,
}

impl Minutes {
    fn parse(value: Option<&Value>) -> Minutes {
        let of = |key: &str| value.and_then(|v| whole(v, key));
        Minutes { station: of("spaceStation"), city: of("city"), outpost: of("outpost"), other: of("other") }
    }

    pub(super) fn json(&self) -> Value {
        let all =
            [("spaceStation", self.station), ("city", self.city), ("outpost", self.outpost), ("other", self.other)];
        Value::Object(all.into_iter().filter_map(|(key, n)| Some((key.into(), Value::int(n?)))).collect())
    }
}

/// The member's own times: what a stop costs besides loading, and what each further ship of a convoy adds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StopTimes {
    pub overheads: Minutes,
    pub surcharges: Minutes,
}

impl StopTimes {
    pub fn parse(value: &Value) -> StopTimes {
        StopTimes {
            overheads: Minutes::parse(value.get("stopOverheads")),
            surcharges: Minutes::parse(value.get("convoySurcharges")),
        }
    }
}

// -------------------------------------------------------------- a route

/// How long something takes, as the Basetool says it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Duration {
    /// `None`: unknown.
    pub seconds: Option<i64>,
    pub estimated: bool,
    pub reasons: Vec<String>,
}

impl Duration {
    fn parse(value: Option<&Value>) -> Duration {
        let Some(value) = value else { return Duration::default() };
        Duration {
            seconds: whole(value, "seconds"),
            estimated: flag(value, "estimated"),
            reasons: texts(value, "reasons"),
        }
    }
}

/// What members report about something, from three members on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rating {
    pub value: f64,
    pub members: Option<i64>,
    pub age_days: Option<i64>,
}

impl Rating {
    fn parse(value: &Value) -> Option<Rating> {
        Some(Rating {
            value: number(value, "value")?,
            members: whole(value, "members"),
            age_days: whole(value, "ageDays"),
        })
    }

    fn of(value: &Value, key: &str) -> Option<Rating> {
        part(value, key).and_then(Rating::parse)
    }
}

/// Buying or selling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Purchase,
    Sale,
    /// Something VerseKit does not know, or nothing said. It is shown as unknown and never sent.
    Unknown,
}

impl Side {
    pub fn code(self) -> &'static str {
        match self {
            Side::Purchase => "PURCHASE",
            Side::Sale => "SALE",
            Side::Unknown => "UNKNOWN",
        }
    }

    pub fn from_code(code: &str) -> Side {
        [Side::Purchase, Side::Sale].into_iter().find(|s| s.code() == code).unwrap_or(Side::Unknown)
    }

    fn of(value: &Value) -> Side {
        Side::from_code(&text(value, "side"))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Trade {
    pub commodity: Named,
    pub side: Side,
    pub scu: Option<i64>,
    pub scu_per_ship: Vec<Option<i64>>,
    pub price: Option<i64>,
    /// Stock at a purchase, demand at a sale; `None` is unknown, not nought.
    pub offered: Option<i64>,
    /// `FRESH`, `STALE`, `EXPIRED` or a new one.
    pub price_age: String,
    pub reported: Option<f64>,
    pub likely: bool,
    pub availability: Option<Rating>,
}

impl Trade {
    fn parse(value: &Value) -> Trade {
        Trade {
            commodity: Named::of(value, "commodity"),
            side: Side::of(value),
            scu: whole(value, "scu"),
            scu_per_ship: whole_list(value, "scuPerShip"),
            price: whole(value, "price"),
            offered: whole(value, "offeredScu"),
            price_age: text(value, "priceAge"),
            reported: time(value, "priceReportedAt"),
            likely: flag(value, "likely"),
            availability: Rating::of(value, "availability"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub terminal: Named,
    pub place: String,
    pub system: Option<String>,
    pub kind: String,
    pub danger: Option<Rating>,
    pub bugs: Option<Rating>,
    pub markers: Vec<String>,
    pub violations: Vec<String>,
    pub trades: Vec<Trade>,
    pub overhead: Option<i64>,
    pub surcharge: Option<i64>,
    pub loading: Option<i64>,
    pub estimates: Vec<String>,
    pub loading_modes: Vec<String>,
    /// What the terminal asks for automatic loading. ⚠ Not part of the profit.
    pub auto_load_fee: Option<i64>,
}

impl Stop {
    fn parse(value: &Value) -> Stop {
        Stop {
            terminal: Named::of(value, "terminal"),
            place: value.get("place").map(|p| text(p, "name")).unwrap_or_default(),
            system: Some(text(value, "starSystemName")).filter(|s| !s.is_empty()),
            kind: text(value, "locationKind"),
            danger: Rating::of(value, "danger"),
            bugs: Rating::of(value, "bugs"),
            markers: texts(value, "markers"),
            violations: texts(value, "violations"),
            trades: rows(value, "trades").iter().map(Trade::parse).collect(),
            overhead: whole(value, "overheadSeconds"),
            surcharge: whole(value, "surchargeSeconds"),
            loading: whole(value, "loadingSeconds"),
            estimates: texts(value, "estimates"),
            loading_modes: texts(value, "loadingModes"),
            auto_load_fee: whole(value, "autoLoadFee"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Leg {
    pub duration: Duration,
    pub metres: Option<f64>,
    /// The way goes around connections the search leaves out.
    pub detour: bool,
}

/// The share of one ship of the convoy.
#[derive(Clone, Debug, PartialEq)]
pub struct ShipShare {
    pub ship: String,
    pub capital: Option<i64>,
    pub revenue: Option<i64>,
    pub profit: Option<i64>,
    pub profit_per_hour: Option<i64>,
}

/// A thing sold out or no longer wanted at a terminal, as the member marked it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub terminal: String,
    pub commodity: String,
    pub side: Side,
    pub remaining: Option<i64>,
}

impl Mark {
    fn parse(value: &Value) -> Mark {
        Mark {
            terminal: text(value, "terminalBt"),
            commodity: text(value, "commodityBt"),
            side: Side::of(value),
            remaining: whole(value, "remainingScu"),
        }
    }

    /// Whether VerseKit understands all of it and could send it back as it is.
    pub fn known(&self) -> bool {
        !self.terminal.is_empty()
            && !self.commodity.is_empty()
            && self.side != Side::Unknown
            && self.remaining.is_some()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    /// What saving and flying name it by; without it neither is possible.
    pub index: Option<i64>,
    pub profit: Option<i64>,
    pub duration: Duration,
    pub profit_per_hour: Option<i64>,
    pub capital: Option<i64>,
    pub revenue: Option<i64>,
    /// How many of the planned runs today's stock covers.
    pub runs_covered: Option<i64>,
    pub oldest_price: Option<f64>,
    pub round_trip: bool,
    pub stops: Vec<Stop>,
    pub legs: Vec<Leg>,
    pub ships: Vec<ShipShare>,
    pub marks: Vec<Mark>,
}

impl Route {
    pub fn parse(value: &Value) -> Route {
        Route {
            index: whole(value, "index"),
            profit: whole(value, "profit"),
            duration: Duration::parse(value.get("duration")),
            profit_per_hour: whole(value, "profitPerHour"),
            capital: whole(value, "capital"),
            revenue: whole(value, "revenue"),
            runs_covered: whole(value, "runsCovered"),
            oldest_price: time(value, "oldestPriceAt"),
            round_trip: flag(value, "roundTrip"),
            stops: rows(value, "stops").iter().map(Stop::parse).collect(),
            legs: rows(value, "legs")
                .iter()
                .map(|leg| Leg {
                    duration: Duration::parse(leg.get("duration")),
                    metres: number(leg, "metres"),
                    detour: part(leg, "detour").is_some(),
                })
                .collect(),
            ships: rows(value, "ships")
                .iter()
                .map(|s| ShipShare {
                    ship: text(s, "shipTypeBt"),
                    capital: whole(s, "capital"),
                    revenue: whole(s, "revenue"),
                    profit: whole(s, "profit"),
                    profit_per_hour: whole(s, "profitPerHour"),
                })
                .collect(),
            marks: rows(value, "marks").iter().map(Mark::parse).collect(),
        }
    }
}

// ---------------------------------------------------------------- a job

/// A figure of a stored route before and now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    pub before: Option<f64>,
    pub now: Option<f64>,
}

impl Change {
    fn of(value: &Value, key: &str) -> Option<Change> {
        let part = part(value, key)?;
        Some(Change { before: number(part, "before"), now: number(part, "now") })
    }
}

/// How an opened route differs from the stored one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deviations {
    /// `false`: the stops make no route any more; the route shown is the stored one with its old figures.
    pub computable: bool,
    pub profit: Option<Change>,
    pub seconds: Option<Change>,
    pub profit_per_hour: Option<Change>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// When the prices were last synced; `None` when nobody knows.
    pub data_at: Option<f64>,
    pub routes: Vec<Route>,
    pub refusal: Option<String>,
    pub unknown_reference: Option<String>,
    pub deviations: Option<Deviations>,
}

impl Outcome {
    fn parse(value: &Value) -> Outcome {
        Outcome {
            data_at: time(value, "dataAt"),
            routes: rows(value, "routes").iter().map(Route::parse).collect(),
            refusal: Some(text(value, "refusal")).filter(|r| !r.is_empty()),
            unknown_reference: Some(text(value, "unknownReferenceBt")).filter(|r| !r.is_empty()),
            deviations: part(value, "deviations").map(|d| Deviations {
                computable: flag(d, "computable"),
                profit: Change::of(d, "profit"),
                seconds: Change::of(d, "seconds"),
                profit_per_hour: Change::of(d, "profitPerHour"),
            }),
        }
    }
}

/// A ship as a job or a flight counts it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobShip {
    pub ship: String,
    pub planned_scu: Option<i64>,
    pub drive: Option<String>,
}

fn job_ships(value: &Value) -> Vec<JobShip> {
    rows(value, "ships")
        .iter()
        .map(|s| JobShip {
            ship: text(s, "shipTypeBt"),
            planned_scu: whole(s, "plannedScu"),
            drive: Some(text(s, "quantumDriveBt")).filter(|d| !d.is_empty()),
        })
        .collect()
}

/// A computation over there.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteJob {
    pub id: String,
    pub kind: String,
    pub status: String,
    /// What the job computes, every reference by its id: the base of a later edit.
    pub request: Value,
    pub ships: Vec<JobShip>,
    pub default_loadouts: bool,
    pub frozen_ships: bool,
    pub ahead: i64,
    pub improvements: i64,
    /// While it runs the best route found so far.
    pub result: Option<Outcome>,
}

impl RouteJob {
    pub fn parse(value: &Value) -> RouteJob {
        RouteJob {
            id: text(value, "id"),
            kind: text(value, "kind"),
            status: text(value, "status"),
            request: value.get("request").cloned().unwrap_or(Value::Null),
            ships: job_ships(value),
            default_loadouts: flag(value, "defaultLoadouts"),
            frozen_ships: flag(value, "frozenShipValues"),
            ahead: whole(value, "ahead").unwrap_or(0),
            improvements: whole(value, "improvements").unwrap_or(0),
            result: part(value, "result").map(Outcome::parse),
        }
    }

    /// Whether it still computes. A status VerseKit does not know counts as ended: nobody asks forever.
    pub fn running(&self) -> bool {
        matches!(self.status.as_str(), "QUEUED" | "RUNNING")
    }

    /// Whether its routes can be saved and flown: it ended with one.
    pub fn usable(&self) -> bool {
        matches!(self.status.as_str(), "COMPLETED" | "DEADLINE" | "STOPPED")
            && self.result.as_ref().is_some_and(|r| !r.routes.is_empty() && r.deviations.is_none_or(|d| d.computable))
    }
}

// --------------------------------------------------------- saved routes

/// A stop of a list entry: the terminal and the place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListStop {
    pub terminal: Named,
    pub place: String,
}

fn list_stops(value: &Value) -> Vec<ListStop> {
    rows(value, "stops")
        .iter()
        .map(|s| ListStop {
            terminal: Named::of(s, "terminal"),
            place: s.get("place").map(|p| text(p, "name")).unwrap_or_default(),
        })
        .collect()
}

fn list_ships(value: &Value) -> Vec<(String, i64)> {
    rows(value, "ships").iter().map(|s| (text(s, "shipTypeBt"), whole(s, "count").unwrap_or(1))).collect()
}

/// A saved route of the member. ⚠ Name and note are the member's words: never into a log (no `Debug`).
#[derive(Clone, PartialEq)]
pub struct SavedRoute {
    pub id: String,
    pub name: String,
    pub note: String,
    /// The counter of name and note, apart from the one of the content.
    pub label_version: i64,
    pub content_version: i64,
    pub last_opened: Option<f64>,
    pub data_at: Option<f64>,
    pub stops: Vec<ListStop>,
    /// Ship type and how many of it.
    pub ships: Vec<(String, i64)>,
    /// The Basetool holds the figures back (a hangar ship or a loadout VerseKit may not read).
    pub withheld: bool,
    pub profit: Option<i64>,
    pub duration: Option<Duration>,
    pub profit_per_hour: Option<i64>,
}

impl SavedRoute {
    pub fn parse(value: &Value) -> SavedRoute {
        SavedRoute {
            id: text(value, "id"),
            name: text(value, "name"),
            note: text(value, "note"),
            label_version: whole(value, "labelVersion").unwrap_or(0),
            content_version: whole(value, "contentVersion").unwrap_or(0),
            last_opened: time(value, "lastOpenedAt"),
            data_at: time(value, "dataAt"),
            stops: list_stops(value),
            ships: list_ships(value),
            withheld: flag(value, "figuresWithheld"),
            profit: whole(value, "profit"),
            duration: part(value, "duration").map(|d| Duration::parse(Some(d))),
            profit_per_hour: whole(value, "profitPerHour"),
        }
    }
}

// --------------------------------------------------------------- flight

/// Loading or unloading one ship at one stop.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadingJob {
    pub id: String,
    /// Index into the stops of the route.
    pub stop: usize,
    /// Index into the ships of the flight.
    pub ship: usize,
    pub commodity: Named,
    pub side: Side,
    pub planned_scu: Option<i64>,
    pub planned_price: Option<i64>,
    /// What was really traded; `None` while it is not ticked.
    pub actual_scu: Option<i64>,
    pub actual_price: Option<i64>,
    /// Its own counter, apart from those of the flight.
    pub version: i64,
}

impl LoadingJob {
    fn parse(value: &Value) -> Option<LoadingJob> {
        Some(LoadingJob {
            id: text(value, "id"),
            stop: usize::try_from(whole(value, "stop")?).ok()?,
            ship: usize::try_from(whole(value, "ship")?).ok()?,
            commodity: Named::of(value, "commodity"),
            side: Side::of(value),
            planned_scu: whole(value, "plannedScu"),
            planned_price: whole(value, "plannedPrice"),
            actual_scu: whole(value, "actualScu"),
            actual_price: whole(value, "actualPrice"),
            version: whole(value, "version").unwrap_or(0),
        })
    }

    pub fn ticked(&self) -> bool {
        self.actual_scu.is_some()
    }
}

/// How a ship stands right now.
#[derive(Clone, Debug, PartialEq)]
pub struct ShipState {
    pub cash: Option<i64>,
    /// Commodity, SCU and what it cost.
    pub aboard: Vec<(Named, Option<i64>, Option<i64>)>,
    pub gone: bool,
}

/// Where the convoy is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    /// At the stop of this index.
    At(usize),
    /// On the leg after the stop of this index.
    After(usize),
}

/// The route the member flies.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    pub id: String,
    pub source: String,
    pub started: Option<f64>,
    pub step: i64,
    /// Moves with every step only.
    pub step_counter: i64,
    /// Moves with every change of the route only.
    pub route_counter: i64,
    pub request: Value,
    pub ships: Vec<JobShip>,
    pub route: Route,
    pub data_at: Option<f64>,
    /// Newer prices wait; nothing is planned anew by itself.
    pub prices_changed: bool,
    pub jobs: Vec<LoadingJob>,
    pub states: Vec<ShipState>,
    pub earned: Option<i64>,
    pub planned: Option<i64>,
    pub aboard_value: Option<i64>,
    pub undo_steps: i64,
    pub redo_steps: i64,
}

impl Flight {
    pub fn parse(value: &Value) -> Flight {
        Flight {
            id: text(value, "id"),
            source: text(value, "source"),
            started: time(value, "startedAt"),
            step: whole(value, "step").unwrap_or(0),
            step_counter: whole(value, "stepCounter").unwrap_or(0),
            route_counter: whole(value, "routeCounter").unwrap_or(0),
            request: value.get("request").cloned().unwrap_or(Value::Null),
            ships: job_ships(value),
            route: value.get("route").map_or_else(|| Route::parse(&Value::Null), Route::parse),
            data_at: time(value, "dataAt"),
            prices_changed: flag(value, "pricesChanged"),
            jobs: rows(value, "loadingJobs").iter().filter_map(LoadingJob::parse).collect(),
            states: rows(value, "shipStates")
                .iter()
                .map(|s| ShipState {
                    cash: whole(s, "cash"),
                    aboard: rows(s, "aboard")
                        .iter()
                        .map(|a| {
                            let of = |key: &str| whole(a, key);
                            (Named::of(a, "commodity"), of("scu"), of("value"))
                        })
                        .collect(),
                    gone: flag(s, "gone"),
                })
                .collect(),
            earned: whole(value, "earned"),
            planned: whole(value, "planned"),
            aboard_value: whole(value, "aboardValue"),
            undo_steps: whole(value, "undoSteps").unwrap_or(0),
            redo_steps: whole(value, "redoSteps").unwrap_or(0),
        }
    }

    pub fn position(&self) -> Position {
        let stop = usize::try_from(self.step / 2).unwrap_or(0);
        if self.step % 2 == 0 { Position::At(stop) } else { Position::After(stop) }
    }

    /// The last step there is: at the last stop.
    pub fn last_step(&self) -> i64 {
        (self.route.stops.len().max(1) as i64 - 1) * 2
    }

    /// Whether the flight can be finished: the convoy is at the last stop.
    pub fn at_the_end(&self) -> bool {
        self.step >= self.last_step()
    }

    /// Whether this loading job can be ticked now: the convoy is at its stop.
    pub fn can_tick(&self, job: &LoadingJob) -> bool {
        self.position() == Position::At(job.stop)
    }
}

/// An ended flight.
#[derive(Clone, Debug, PartialEq)]
pub struct Flown {
    pub id: String,
    pub source: String,
    /// `FINISHED`, `ABANDONED` or a new one.
    pub outcome: String,
    pub stop_reached: Option<i64>,
    pub ended: Option<f64>,
    pub stops: Vec<ListStop>,
    pub ships: Vec<(String, i64)>,
    pub withheld: bool,
    pub earned: Option<i64>,
    pub planned: Option<i64>,
}

impl Flown {
    pub fn parse(value: &Value) -> Flown {
        Flown {
            id: text(value, "id"),
            source: text(value, "source"),
            outcome: text(value, "outcome"),
            stop_reached: whole(value, "stopReached"),
            ended: time(value, "endedAt"),
            stops: list_stops(value),
            ships: list_ships(value),
            withheld: flag(value, "figuresWithheld"),
            earned: whole(value, "earned"),
            planned: whole(value, "planned"),
        }
    }
}

// -------------------------------------------------------------- ratings

/// What a report rates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scale {
    /// The place the terminal stands at.
    Danger,
    /// The terminal.
    Bugs,
    /// A commodity there.
    Availability,
}

impl Scale {
    pub const ALL: [Scale; 3] = [Scale::Danger, Scale::Bugs, Scale::Availability];

    pub fn code(self) -> &'static str {
        match self {
            Scale::Danger => "DANGER",
            Scale::Bugs => "BUGS",
            Scale::Availability => "AVAILABILITY",
        }
    }

    pub fn from_code(code: &str) -> Option<Scale> {
        Scale::ALL.into_iter().find(|s| s.code() == code)
    }

    /// The values a report can hold.
    pub fn values(self) -> &'static [i64] {
        match self {
            Scale::Availability => &[100, 50, 0],
            _ => &[1, 2, 3, 4, 5],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TerminalRating {
    pub terminal: Named,
    pub bugs: Option<Rating>,
    pub availability: Vec<(Named, Side, Rating)>,
}

/// The reports of all members, as aggregates. A read replaces the one before as a whole.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ratings {
    /// Place and its danger.
    pub places: Vec<(String, Rating)>,
    pub terminals: Vec<TerminalRating>,
}

impl Ratings {
    pub fn parse(value: &Value) -> Ratings {
        Ratings {
            places: rows(value, "places")
                .iter()
                .filter_map(|p| Some((p.get("place").map(|n| text(n, "name"))?, Rating::of(p, "danger")?)))
                .collect(),
            terminals: rows(value, "terminals")
                .iter()
                .map(|t| TerminalRating {
                    terminal: Named::of(t, "terminal"),
                    bugs: Rating::of(t, "bugs"),
                    availability: rows(t, "availability")
                        .iter()
                        .filter_map(|a| Some((Named::of(a, "commodity"), Side::of(a), Rating::of(a, "rating")?)))
                        .collect(),
                })
                .collect(),
        }
    }
}

/// An own report that still counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub id: String,
    /// A scale VerseKit does not know stays `None`.
    pub scale: Option<Scale>,
    /// The place or the terminal it is about.
    pub about: String,
    pub commodity: Option<Named>,
    pub side: Option<Side>,
    pub value: Option<i64>,
    pub reported: Option<f64>,
    pub weight: Option<i64>,
    pub counts_until: Option<f64>,
}

impl Report {
    pub fn parse(value: &Value) -> Report {
        let name = |key: &str| part(value, key).map(|p| text(p, "name")).filter(|n| !n.is_empty());
        Report {
            id: text(value, "id"),
            scale: Scale::from_code(&text(value, "scale")),
            about: name("terminal").or_else(|| name("place")).unwrap_or_default(),
            commodity: part(value, "commodity").map(Named::parse),
            side: Some(text(value, "side")).filter(|s| !s.is_empty()).map(|s| Side::from_code(&s)),
            value: whole(value, "value"),
            reported: time(value, "reportedAt"),
            weight: number(value, "weightPercent").map(|w| w.round() as i64),
            counts_until: time(value, "countsUntil"),
        }
    }
}
