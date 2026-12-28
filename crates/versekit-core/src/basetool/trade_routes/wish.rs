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

//! What a search asks for, and its body. References go by the id of the Basetool (`bt`), never by a name.

use crate::basetool::trade_routes::model::StopTimes;
use crate::jsonio::{Map, Value};

/// The most ships of one search, counted together.
pub const SHIPS_MAX: i64 = 10;
/// The most stops the form offers; the Basetool names its own limit when it is lower.
pub const STOPS_MAX: i64 = 10;
/// How many runs can be planned at once.
pub const RUNS_MAX: i64 = 100;
/// The largest amount of money in a search.
pub const MONEY_MAX: i64 = 1_000_000_000_000;
/// The longest time limit, in minutes.
pub const MINUTES_MAX: i64 = 100_000;
/// The largest hold kept free.
pub const RESERVED_MAX: i64 = 200_000;
/// The longest share code.
pub const CODE_MAX: usize = 64;

pub(super) fn reference(bt: &str) -> Value {
    Value::Object(vec![("bt".into(), Value::str(bt))])
}

fn references(all: &[String]) -> Value {
    Value::Array(all.iter().map(|bt| reference(bt)).collect())
}

/// Which ship flies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hull {
    /// A ship type and how many of it.
    Type { bt: String, count: i64 },
    /// One ship of the member, by its exchange id; it counts with its default loadout.
    Hangar(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ship {
    pub hull: Hull,
    /// Another quantum drive than the ship's own.
    pub drive: Option<String>,
    pub reserved_scu: Option<i64>,
    /// The money the ship starts with; `None` is no limit.
    pub capital: Option<i64>,
}

impl Ship {
    pub fn of_type(bt: &str, count: i64) -> Ship {
        Ship { hull: Hull::Type { bt: bt.into(), count }, drive: None, reserved_scu: None, capital: None }
    }

    fn count(&self) -> i64 {
        match &self.hull {
            Hull::Type { count, .. } => *count,
            Hull::Hangar(_) => 1,
        }
    }

    fn json(&self) -> Value {
        let mut out: Map = match &self.hull {
            Hull::Type { bt, count } => {
                vec![("shipType".into(), reference(bt)), ("count".into(), Value::int(*count))]
            }
            Hull::Hangar(id) => vec![
                ("hangarShip".into(), Value::str(id)),
                ("loadout".into(), Value::Object(vec![("kind".into(), Value::str("DEFAULT"))])),
            ],
        };
        if let Some(drive) = &self.drive {
            out.push(("quantumDrive".into(), reference(drive)));
        }
        if let Some(scu) = self.reserved_scu {
            out.push(("reservedScu".into(), Value::int(scu)));
        }
        if let Some(money) = self.capital {
            out.push(("startingCapital".into(), Value::int(money)));
        }
        Value::Object(out)
    }
}

pub fn ships_json(ships: &[Ship]) -> Value {
    Value::Array(ships.iter().map(Ship::json).collect())
}

/// What the route is best at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Objective {
    /// The most profit, in a time if one is given (minutes).
    MaxProfit {
        minutes: Option<i64>,
    },
    PerHour,
    /// The shortest route that makes at least this profit.
    Fastest {
        profit: i64,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Monitoring {
    #[default]
    Any,
    Monitored,
    Unmonitored,
}

impl Monitoring {
    fn code(self) -> &'static str {
        match self {
            Monitoring::Any => "ANY",
            Monitoring::Monitored => "MONITORED",
            Monitoring::Unmonitored => "UNMONITORED",
        }
    }
}

/// A search as the member filled it in. Lists of ids that are empty narrow nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct Wish {
    pub ships: Vec<Ship>,
    /// `None`: the limit of the Basetool.
    pub max_stops: Option<i64>,
    pub round_trip: bool,
    pub start: Option<String>,
    pub end: Option<String>,
    /// `None`: the Basetool decides by the ships.
    pub objective: Option<Objective>,
    pub systems: Vec<String>,
    /// Of `SPACE_STATION`, `CITY`, `OUTPOST`, `OTHER`.
    pub kinds: Vec<String>,
    /// Of `AUTO_LOAD`, `LOADING_DOCK`, `FREIGHT_ELEVATOR`.
    pub loading: Vec<String>,
    pub refuelling_only: bool,
    pub armistice_only: bool,
    pub monitoring: Monitoring,
    pub forced: Vec<String>,
    pub excluded: Vec<String>,
    pub categories: Vec<String>,
    pub goods: Vec<String>,
    pub goods_excluded: Vec<String>,
    pub illegal: bool,
    pub warnings: bool,
    pub probable_only: bool,
    /// The highest mean of the danger in half steps, 1 to 4.5.
    pub max_danger: Option<f64>,
    pub max_bugs: Option<f64>,
    /// The lowest reliability in steps of ten, 10 to 90.
    pub min_availability: Option<i64>,
    /// Pairs of star systems whose connection is left out.
    pub avoided_connections: Vec<[String; 2]>,
    pub avoided_systems: Vec<String>,
    pub runs: i64,
    /// Other minutes than the member's own, for this route only. They replace all of them.
    pub times: Option<StopTimes>,
}

impl Default for Wish {
    fn default() -> Wish {
        Wish {
            ships: Vec::new(),
            max_stops: None,
            round_trip: false,
            start: None,
            end: None,
            objective: None,
            systems: Vec::new(),
            kinds: Vec::new(),
            loading: Vec::new(),
            refuelling_only: false,
            armistice_only: false,
            monitoring: Monitoring::Any,
            forced: Vec::new(),
            excluded: Vec::new(),
            categories: Vec::new(),
            goods: Vec::new(),
            goods_excluded: Vec::new(),
            illegal: false,
            warnings: true,
            probable_only: false,
            max_danger: None,
            max_bugs: None,
            min_availability: None,
            avoided_connections: Vec::new(),
            avoided_systems: Vec::new(),
            runs: 1,
            times: None,
        }
    }
}

/// Why a search cannot go out, as a text key.
pub fn check(wish: &Wish) -> Option<&'static str> {
    if wish.ships.is_empty() {
        return Some("s_hr_f_schiff");
    }
    let count: i64 = wish.ships.iter().map(Ship::count).sum();
    if count > SHIPS_MAX || wish.ships.iter().any(|s| s.count() < 1) {
        return Some("s_hr_f_zu_viele_schiffe");
    }
    let money_fits = |money: Option<i64>| money.is_none_or(|m| (0..=MONEY_MAX).contains(&m));
    if wish.ships.iter().any(|s| !money_fits(s.capital)) {
        return Some("s_hr_f_geld");
    }
    if wish.ships.iter().any(|s| s.reserved_scu.is_some_and(|r| !(0..=RESERVED_MAX).contains(&r))) {
        return Some("s_hr_f_frei");
    }
    match wish.objective {
        Some(Objective::Fastest { profit }) if !(1..=MONEY_MAX).contains(&profit) => {
            return Some("s_hr_f_mindestgewinn");
        }
        Some(Objective::MaxProfit { minutes: Some(minutes) }) if !(1..=MINUTES_MAX).contains(&minutes) => {
            return Some("s_hr_f_zeitgrenze");
        }
        _ => {}
    }
    if wish.end.is_some() && !wish.round_trip && wish.end.as_ref().is_some_and(|e| wish.excluded.contains(e)) {
        return Some("s_hr_c_ziel_ausgeschlossen");
    }
    (!(1..=RUNS_MAX).contains(&wish.runs)).then_some("s_hr_f_laeufe")
}

/// The body of `POST …/jobs/search`.
pub fn body(wish: &Wish) -> Value {
    fn flag(on: bool) -> Value {
        Value::Bool(on)
    }
    fn words(all: &[String]) -> Value {
        Value::Array(all.iter().map(Value::str).collect())
    }
    let mut out: Map = vec![("ships".into(), ships_json(&wish.ships))];
    if let Some(stops) = wish.max_stops {
        out.push(("maxStops".into(), Value::int(stops)));
    }
    out.push(("roundTrip".into(), flag(wish.round_trip)));
    if let Some(start) = &wish.start {
        out.push(("startTerminal".into(), reference(start)));
    }
    // A round trip ends where it starts.
    if let Some(end) = wish.end.as_ref().filter(|_| !wish.round_trip) {
        out.push(("endTerminal".into(), reference(end)));
    }
    match wish.objective {
        None => {}
        Some(Objective::PerHour) => out.push(("objective".into(), Value::str("PROFIT_PER_HOUR"))),
        Some(Objective::MaxProfit { minutes }) => {
            out.push(("objective".into(), Value::str("MAX_PROFIT")));
            if let Some(minutes) = minutes {
                out.push(("timeLimitMinutes".into(), Value::int(minutes)));
            }
        }
        Some(Objective::Fastest { profit }) => {
            out.push(("objective".into(), Value::str("FASTEST")));
            out.push(("minimumProfit".into(), Value::int(profit)));
        }
    }
    let mut places: Map = vec![("starSystems".into(), references(&wish.systems))];
    // These two may not be empty: left out they mean all.
    if !wish.kinds.is_empty() {
        places.push(("locationKinds".into(), words(&wish.kinds)));
    }
    if !wish.loading.is_empty() {
        places.push(("loadingModes".into(), words(&wish.loading)));
    }
    places.push(("refuellingOnly".into(), flag(wish.refuelling_only)));
    places.push(("armisticeOnly".into(), flag(wish.armistice_only)));
    places.push(("monitoring".into(), Value::str(wish.monitoring.code())));
    out.push(("places".into(), Value::Object(places)));
    out.push(("forcedTerminals".into(), references(&wish.forced)));
    out.push(("excludedTerminals".into(), references(&wish.excluded)));
    out.push((
        "commodities".into(),
        Value::Object(vec![
            ("categories".into(), references(&wish.categories)),
            ("included".into(), references(&wish.goods)),
            ("excluded".into(), references(&wish.goods_excluded)),
            ("illegalAllowed".into(), flag(wish.illegal)),
            ("warningAllowed".into(), flag(wish.warnings)),
        ]),
    ));
    let mut offers: Map = vec![("probablyAvailableOnly".into(), flag(wish.probable_only))];
    if let Some(danger) = wish.max_danger {
        offers.push(("maxDanger".into(), Value::Float(danger)));
    }
    if let Some(bugs) = wish.max_bugs {
        offers.push(("maxBugs".into(), Value::Float(bugs)));
    }
    if let Some(percent) = wish.min_availability {
        offers.push(("minAvailabilityPercent".into(), Value::int(percent)));
    }
    out.push(("offers".into(), Value::Object(offers)));
    let connections = wish
        .avoided_connections
        .iter()
        .map(|[a, b]| Value::Object(vec![("systems".into(), Value::Array(vec![reference(a), reference(b)]))]))
        .collect();
    out.push((
        "avoided".into(),
        Value::Object(vec![
            ("connections".into(), Value::Array(connections)),
            ("starSystems".into(), references(&wish.avoided_systems)),
        ]),
    ));
    out.push(("plannedRuns".into(), Value::int(wish.runs)));
    if let Some(times) = &wish.times {
        out.push((
            "stopTimes".into(),
            Value::Object(vec![
                ("stopOverheads".into(), times.overheads.json()),
                ("convoySurcharges".into(), times.surcharges.json()),
            ]),
        ));
    }
    Value::Object(out)
}
