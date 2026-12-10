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

//! The three loaner routes of the Basetool: the feed of the member's loaners,
//! their change sets and the loaner matrix.
//!
//! ⚠ The Basetool keeps the loaners itself. A loaner is never sent as a ship,
//! and one is changed only when the member asks for it.

use crate::basetool::config::Config;
use crate::basetool::connection::Connection;
use crate::basetool::error::{ApiError, truthy};
use crate::basetool::feed::{self, Sent, list};
use crate::jsonio::{Map, Value};

pub const ROUTE_LOANERS: &str = "/me/loaners";
pub const ROUTE_LOANER_CHANGES: &str = "/me/loaners/changes";
pub const ROUTE_LOANER_MATRIX: &str = "/loaner-matrix";

/// The switch that shows the Basetool's loaners in the hangar. On from the start (the Basetool released the read,
/// see `scopes::default_on`); an empty feed shows nothing. Changing a loaner is not offered.
pub const SETTING_LOANERS: &str = "basetool_leihschiffe";

/// The loaners the last sync stored in the sync state (`ships.loaners.server`); hidden ones only with
/// `with_hidden`.
pub fn held_in(state: &Map, with_hidden: bool) -> Vec<HeldLoaner> {
    let part = |map: &Map, key: &str| match crate::basetool::connection::get(map, key) {
        Some(Value::Object(inner)) => inner.clone(),
        _ => Map::new(),
    };
    held(&part(&part(&part(state, "ships"), "loaners"), "server"), with_hidden)
}

/// What the Basetool says about the types of the hangar's entries after a sync: identifier of the entry
/// (`ship_sync::external_id`) → whether it is a concept ship. From the `typeStatus` of the linked ship
/// (`ships.links`, `ships.server`) and from the concept types of `catalog/resolve` (`ships.concept_types`).
/// An entry not named here has no word from the Basetool.
pub fn type_concepts(state: &Map) -> std::collections::BTreeMap<String, bool> {
    let part = |map: &Map, key: &str| match crate::basetool::connection::get(map, key) {
        Some(Value::Object(inner)) => inner.clone(),
        _ => Map::new(),
    };
    let ships = part(state, "ships");
    let server = part(&ships, "server");
    let mut found = std::collections::BTreeMap::new();
    for (ext, id) in part(&ships, "links") {
        let linked = id.as_str().and_then(|id| crate::basetool::connection::get(&server, id));
        if let Some(ship) = linked.filter(|s| s.get("typeStatus").and_then(Value::as_str).is_some()) {
            found.insert(ext, crate::basetool::ship_sync::concept_type(ship));
        }
    }
    for (ext, concept) in part(&ships, "concept_types") {
        if concept == Value::Bool(true) {
            found.entry(ext).or_insert(true);
        }
    }
    found
}

/// What the member asks to be done with one loaner.
#[derive(Clone, Debug, PartialEq)]
pub enum LoanerChange {
    /// New fitted mark, place or unit; `None` keeps what the loaner has.
    /// `unit` = `Some("")` means expressly no unit.
    Update {
        location: Option<Value>,
        fitted: Option<bool>,
        unit: Option<String>,
    },
    Hide,
    Show,
}

/// The op of a change set for `loaner`, an entry of the feed. `None` without a `loanerId`.
///
/// ⚠ An `update` writes `location` as sent, so the loaner's current place goes
/// along with every one; only `name`, `uex` and `guid` of it.
pub fn loaner_op(loaner: &Value, change: &LoanerChange) -> Option<Value> {
    let id = loaner.get("loanerId").and_then(Value::as_str).filter(|id| !id.is_empty())?;
    let text = |key: &str, value: &str| (key.to_string(), Value::str(value));
    let count = |key: &str| (key.to_string(), loaner.get(key).cloned().unwrap_or_else(|| Value::int(0)));
    let op = match change {
        LoanerChange::Hide => vec![text("op", "hide"), text("loanerId", id)],
        LoanerChange::Show => vec![text("op", "show"), text("loanerId", id)],
        LoanerChange::Update { location, fitted, unit } => {
            let mut op = vec![text("op", "update"), text("loanerId", id), count("version")];
            if let Some(Value::Object(place)) = location.as_ref().or_else(|| loaner.get("location")) {
                let kept: Map = place
                    .iter()
                    .filter(|(k, v)| ["name", "uex", "guid"].contains(&k.as_str()) && truthy(v))
                    .cloned()
                    .collect();
                if !kept.is_empty() {
                    op.push(("location".to_string(), Value::Object(kept)));
                }
            }
            if let Some(fitted) = fitted {
                op.push(("fitted".to_string(), Value::Bool(*fitted)));
            }
            if let Some(unit) = unit {
                op.push(("orgUnit".to_string(), if unit.is_empty() { Value::Null } else { Value::str(unit) }));
                op.push(count("orgUnitVersion"));
            }
            op
        }
    };
    Some(Value::Object(op))
}

/// Sends one loaner change set under `key`.
///
/// ⚠ After `409 HANGAR_LOANERS_BUSY` or a lost answer the same set goes again
/// under the same key; a changed set needs a new one.
pub fn send_loaner_changes(conn: &Connection, config: &Config, ops: Vec<Value>, key: &str) -> Result<Sent, ApiError> {
    let body = Value::Object(vec![("ops".to_string(), Value::Array(ops))]);
    feed::send_change_set_with(conn, config, ROUTE_LOANER_CHANGES, &body, key)
}

/// One granting ship type and the loaner types it stands for, by `bt`.
#[derive(Clone, Debug, PartialEq)]
pub struct Granting {
    pub ship_type: String,
    pub loaners: Vec<String>,
    /// The type's name, to recognise it in a file that holds names only.
    pub name: String,
    /// The names of the loaner types, in the order of `loaners`.
    pub loaner_names: Vec<String>,
}

/// The loaner matrix. `items` are the loaners the Basetool grants;
/// `possible` only serves to recognise loaner entries in exports of third
/// parties. The loaners the member holds come from the feed alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoanerMatrix {
    pub items: Vec<Granting>,
    pub possible: Vec<Granting>,
}

fn grantings(answer: &Map, key: &str) -> Vec<Granting> {
    let bt = |value: &Value| value.get("bt").and_then(Value::as_str).filter(|b| !b.is_empty()).map(str::to_string);
    list(answer, key)
        .iter()
        .filter_map(|entry| {
            let items: &[Value] = match entry.get("loaners") {
                Some(Value::Array(items)) => items,
                _ => &[],
            };
            let granting = entry.get("shipType")?;
            let (loaners, loaner_names) =
                items.iter().filter_map(|item| Some((bt(item)?, type_name(item)))).unzip();
            Some(Granting { ship_type: bt(granting)?, loaners, name: type_name(granting), loaner_names })
        })
        .collect()
}

/// The name of a ship type of an answer (`item-ref`), empty without one.
fn type_name(item: &Value) -> String {
    item.get("name").and_then(Value::as_str).unwrap_or_default().to_string()
}

fn same_type(a: &str, b: &str) -> bool {
    let (a, b) = (crate::text::py_strip(a), crate::text::py_strip(b));
    !a.is_empty() && a.to_lowercase() == b.to_lowercase()
}

/// Which entries of a Fleetview or Fleetyards file are loaners, by their place in `types` (the ship type names of
/// the file). `pairs` is `possibleLoaners`: only the file's own types grant, and at most one entry is set aside
/// per loaner type (the first), so a second ship of that type stays a ship of the member.
pub fn set_aside(types: &[String], pairs: &[Granting]) -> Vec<usize> {
    let mut wanted: Vec<&str> = Vec::new();
    for granting in pairs.iter().filter(|g| types.iter().any(|t| same_type(t, &g.name))) {
        for loaner in &granting.loaner_names {
            if !wanted.iter().any(|have| same_type(have, loaner)) {
                wanted.push(loaner);
            }
        }
    }
    let mut found: Vec<usize> =
        wanted.iter().filter_map(|loaner| types.iter().position(|t| same_type(t, loaner))).collect();
    found.sort_unstable();
    found
}

/// One loaner of the feed as a page lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct HeldLoaner {
    pub id: String,
    pub name: String,
    /// The types of the member's own ships that grant it.
    pub granted_by: Vec<String>,
    /// The name of its place, empty without one.
    pub location: String,
    pub hidden: bool,
    /// The entry of the feed, which a change is built from.
    pub raw: Value,
}

/// The loaners of the feed (`server`: loanerId → loaner), sorted by name; hidden ones only with `with_hidden`.
pub fn held(feed: &Map, with_hidden: bool) -> Vec<HeldLoaner> {
    let mut held: Vec<HeldLoaner> = feed
        .iter()
        .map(|(id, loaner)| HeldLoaner {
            id: id.clone(),
            name: loaner.get("shipType").map(type_name).unwrap_or_default(),
            granted_by: match loaner.get("grantedBy") {
                Some(Value::Array(types)) => types.iter().map(type_name).collect(),
                _ => Vec::new(),
            },
            location: loaner.get("location").map(type_name).unwrap_or_default(),
            hidden: loaner.get("hidden") == Some(&Value::Bool(true)),
            raw: loaner.clone(),
        })
        .filter(|loaner| with_hidden || !loaner.hidden)
        .collect();
    held.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.id.cmp(&b.id)));
    held
}

/// Ships of the hangar that were read from a Fleetview or Fleetyards file (field `quelle`) and whose type the
/// member holds as a loaner: they may be removed in the Basetool, which only the member decides. Gives their
/// places in `ships`.
pub fn former_loaners(ships: &[&Map], held: &[HeldLoaner]) -> Vec<usize> {
    ships
        .iter()
        .enumerate()
        .filter(|(_, ship)| from_third_party(ship))
        .filter(|(_, ship)| held.iter().any(|loaner| same_type(&loaner.name, &ship_text(ship, "name"))))
        .map(|(place, _)| place)
        .collect()
}

/// The entries of the hangar read from Fleetview or Fleetyards files that the matrix (`possibleLoaners`) takes for
/// loaners, by their place in `ships`. Only the types of those entries count as granting.
pub fn file_loaners(ships: &[&Map], possible: &[Granting]) -> Vec<usize> {
    let from_file: Vec<(usize, String)> = ships
        .iter()
        .enumerate()
        .filter(|(_, ship)| from_third_party(ship))
        .map(|(place, ship)| (place, ship_text(ship, "name")))
        .collect();
    let names: Vec<String> = from_file.iter().map(|(_, name)| name.clone()).collect();
    set_aside(&names, possible).into_iter().map(|i| from_file[i].0).collect()
}

fn ship_text(ship: &Map, key: &str) -> String {
    crate::basetool::connection::get(ship, key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn from_third_party(ship: &Map) -> bool {
    matches!(ship_text(ship, "quelle").as_str(), "Fleetview" | "Fleetyards")
}

/// Sends one change of one loaner under `key`. `None` when it is done, else the reason it was not applied.
pub fn change(conn: &Connection, loaner: &Value, change: &LoanerChange, key: &str) -> Result<Option<String>, ApiError> {
    let Some(op) = loaner_op(loaner, change) else { return Ok(Some("NOT_FOUND".into())) };
    Ok(match send_loaner_changes(conn, conn.config(), vec![op], key)? {
        Sent::Answer(answer) => list(&answer, "results")
            .iter()
            .find(|r| r.get("result").and_then(Value::as_str) != Some("unchanged"))
            .map(|r| r.get("reason").or_else(|| r.get("result")).and_then(Value::as_str).unwrap_or_default().into()),
        Sent::Held { error, .. } | Sent::Guarded(error) => Some(error.code),
    })
}

/// Reads the loaner matrix. It changes seldom: once per session is enough.
pub fn read_matrix(conn: &Connection) -> Result<LoanerMatrix, ApiError> {
    let answer = conn.request("GET", ROUTE_LOANER_MATRIX, None, &[], None)?;
    Ok(LoanerMatrix { items: grantings(&answer, "items"), possible: grantings(&answer, "possibleLoaners") })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(text: &str) -> Map {
        match crate::jsonio::loads(text).expect("json") {
            Value::Object(map) => map,
            other => panic!("no object: {other:?}"),
        }
    }

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|w| w.to_string()).collect()
    }

    fn pairs() -> Vec<Granting> {
        let matrix = object(
            r#"{"possibleLoaners": [
                {"shipType": {"bt": "a", "name": "Hull D"}, "loaners": [{"bt": "c", "name": "Hull C"}]},
                {"shipType": {"bt": "b", "name": "Hull E"}, "loaners": [{"bt": "c", "name": "Hull C"}]},
                {"shipType": {"bt": "d", "name": "Carrack"}, "loaners": [{"bt": "e", "name": "C8 Pisces"}]}]}"#,
        );
        grantings(&matrix, "possibleLoaners")
    }

    /// Only the file's own types grant, and one entry per loaner type goes, also where two ships grant it.
    #[test]
    fn loaner_entries_of_a_file_are_set_aside_once_per_type() {
        let file = words(&["hull c", "Hull D", "Hull C", "Hull E", "C8 Pisces"]);
        assert_eq!(set_aside(&file, &pairs()), [0], "no Carrack in the file, so the Pisces stays");
        assert!(set_aside(&words(&["Hull C"]), &pairs()).is_empty(), "nothing grants it");
        assert_eq!(set_aside(&words(&["Carrack", "C8 Pisces"]), &pairs()), [1]);
    }

    /// The linked ship's status decides, either way; a resolved concept type counts too; no status says nothing.
    #[test]
    fn the_type_status_of_the_basetool_is_read_per_entry() {
        let state = object(
            r#"{"ships": {"links": {"vk-a": "s1", "vk-b": "s2", "vk-c": "s3"},
                "server": {"s1": {"typeStatus": "CONCEPT_SHIP"}, "s2": {"typeStatus": "FLIGHT_READY"}, "s3": {}},
                "concept_types": {"vk-d": true}}}"#,
        );
        let found: Vec<(String, bool)> = type_concepts(&state).into_iter().collect();
        assert_eq!(found, [("vk-a".to_string(), true), ("vk-b".to_string(), false), ("vk-d".to_string(), true)]);
    }

    #[test]
    fn the_held_loaners_are_listed_with_their_granting_types_and_hidden_ones_only_when_asked() {
        let feed = object(
            r#"{"2": {"shipType": {"name": "Hull C"}, "grantedBy": [{"name": "Hull D"}, {"name": "Hull E"}],
                      "hidden": false, "location": {"name": "Everus Harbor"}},
                "1": {"shipType": {"name": "C8 Pisces"}, "grantedBy": [], "hidden": true}}"#,
        );
        let shown = held(&feed, false);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].granted_by, ["Hull D", "Hull E"]);
        assert_eq!(shown[0].location, "Everus Harbor");
        assert_eq!(held(&feed, true).iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["C8 Pisces", "Hull C"]);
    }

    /// Only ships read from those files are offered, and only where the member holds a loaner of the type.
    #[test]
    fn former_loaners_are_the_ships_of_those_files_whose_type_is_held() {
        let ships = [
            object(r#"{"name": "Hull C", "quelle": "Fleetyards"}"#),
            object(r#"{"name": "Hull C", "quelle": "Hangar-Exporter"}"#),
            object(r#"{"name": "Carrack", "quelle": "Fleetview"}"#),
            object(r#"{"name": "hull c", "quelle": "Fleetview"}"#),
        ];
        let feed = object(r#"{"1": {"shipType": {"name": "Hull C"}, "hidden": false}}"#);
        let refs: Vec<&Map> = ships.iter().collect();
        assert_eq!(former_loaners(&refs, &held(&feed, true)), [0, 3]);
        assert!(former_loaners(&refs, &[]).is_empty(), "no loaner held, nothing offered");
    }

    /// The hangar's own places come back, and a ship from elsewhere neither grants nor is set aside.
    #[test]
    fn only_entries_of_those_files_are_taken_for_loaners() {
        let ships = [
            object(r#"{"name": "Carrack", "quelle": "Hangar-Exporter"}"#),
            object(r#"{"name": "C8 Pisces", "quelle": "Fleetyards"}"#),
            object(r#"{"name": "Hull D", "quelle": "Fleetyards"}"#),
            object(r#"{"name": "Hull C", "quelle": "Fleetview"}"#),
        ];
        let refs: Vec<&Map> = ships.iter().collect();
        assert_eq!(file_loaners(&refs, &pairs()), [3]);
    }
}
