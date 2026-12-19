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

//! The job orders of the Basetool the member relates to (`GET /job-orders`, right `exchange.joborders.read`), only
//! to be read.
//!
//! ⚠ The Basetool allows job-order data in memory only as far as VerseKit goes: nothing of it is written into a
//! state file, a backup, a log or a diagnosis. Every read takes the whole snapshot.

use crate::basetool::connection::Connection;
use crate::basetool::error::ApiError;
use crate::basetool::feed;
use crate::jsonio::Value;

pub const ROUTE_JOB_ORDERS: &str = "/job-orders";

/// A link of an order is opened only where it begins like this.
const LINK_START: &str = "https://profit-base.online/";

/// One progress line: how much of it is there of how much is wanted.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// The material or item; empty on an aUEC order.
    pub name: String,
    /// `SCU`, `PIECE` or `aUEC`.
    pub unit: String,
    pub done: f64,
    pub wanted: f64,
}

/// A member who works on an order.
#[derive(Clone, Debug, PartialEq)]
pub struct Assignee {
    pub name: String,
    /// The entry of the acting member.
    pub own: bool,
}

/// What an aUEC order still owes and whether it is settled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settlement {
    pub remaining: i64,
    pub overpaid: i64,
    /// A closed order still holds funds or an overpayment, settled in the Basetool.
    pub open: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct JobOrder {
    pub number: i64,
    /// `MATERIAL`, `ITEM` or `AUEC`.
    pub kind: String,
    pub status: String,
    pub requesting: String,
    pub responsible: String,
    /// Of `requesting`, `responsible`, `supporting`, `assignee`.
    pub relations: Vec<String>,
    pub comment: String,
    /// Empty unless it leads to the Basetool.
    pub link: String,
    pub lines: Vec<Line>,
    /// The place in the queue; `None` once the order is closed.
    pub priority: Option<i64>,
    /// The handle of the author, as the Basetool carries it; empty when none.
    pub contact: String,
    pub assignees: Vec<Assignee>,
    /// The last change, in seconds since 1970; `None` when it is not a time.
    pub updated: Option<f64>,
    /// Only on an aUEC order.
    pub settlement: Option<Settlement>,
}

/// The three lists of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// Requested by a unit of the member.
    Mine,
    /// The member is an assignee.
    Working,
    /// A unit of the member is responsible or supports.
    ToProcess,
}

impl JobOrder {
    pub fn in_view(&self, view: View) -> bool {
        let has = |word: &str| self.relations.iter().any(|r| r == word);
        match view {
            View::Mine => has("requesting"),
            View::Working => has("assignee"),
            View::ToProcess => has("responsible") || has("supporting"),
        }
    }
}

fn text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn number(value: &Value, key: &str) -> f64 {
    match value.get(key) {
        Some(Value::Int(n)) => n.parse().unwrap_or(0.0),
        Some(Value::Float(x)) => *x,
        _ => 0.0,
    }
}

fn rows<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    match value.get(key) {
        Some(Value::Array(items)) => items,
        _ => &[],
    }
}

fn unit(value: &Value, key: &str) -> String {
    value.get(key).map(|u| text(u, "name")).unwrap_or_default()
}

/// One entry of the snapshot; `None` without a number or of a kind not known.
pub fn parse(entry: &Value) -> Option<JobOrder> {
    let kind = text(entry, "kind");
    let name = |row: &Value, key: &str| row.get(key).map(|i| text(i, "name")).unwrap_or_default();
    let lines = match kind.as_str() {
        "MATERIAL" => rows(entry, "materials")
            .iter()
            .map(|row| Line {
                name: name(row, "material"),
                unit: text(row, "unit"),
                done: number(row, "handedOver"),
                wanted: number(row, "requested"),
            })
            .collect(),
        "ITEM" => rows(entry, "items")
            .iter()
            .map(|row| Line {
                name: name(row, "item"),
                unit: "PIECE".into(),
                done: number(row, "delivered"),
                wanted: number(row, "ordered"),
            })
            .collect(),
        "AUEC" => vec![Line {
            name: String::new(),
            unit: "aUEC".into(),
            done: number(entry, "netHandedOver"),
            wanted: number(entry, "target"),
        }],
        _ => return None,
    };
    let settlement = (kind == "AUEC").then(|| Settlement {
        remaining: number(entry, "remaining") as i64,
        overpaid: number(entry, "overpaid") as i64,
        open: matches!(entry.get("settlementOpen"), Some(Value::Bool(true))),
    });
    let assignees = rows(entry, "assignees")
        .iter()
        .map(|row| Assignee { name: text(row, "name"), own: matches!(row.get("own"), Some(Value::Bool(true))) })
        .filter(|assignee| !assignee.name.is_empty())
        .collect();
    let priority = match entry.get("priority") {
        Some(Value::Int(n)) => n.parse().ok().filter(|p| *p > 0),
        _ => None,
    };
    let updated = crate::basetool::refinery_sync::rfc3339(&text(entry, "updatedAt"));
    let contact = text(entry, "contact");
    let number = number(entry, "number") as i64;
    let link = text(entry, "link");
    (number > 0).then(|| JobOrder {
        priority,
        contact,
        assignees,
        updated,
        settlement,
        number,
        status: text(entry, "status"),
        requesting: unit(entry, "requestingUnit"),
        responsible: unit(entry, "responsibleUnit"),
        relations: rows(entry, "relations").iter().filter_map(Value::as_str).map(str::to_string).collect(),
        comment: text(entry, "comment"),
        link: if link.starts_with(LINK_START) { link } else { String::new() },
        kind,
        lines,
    })
}

/// The member's job orders, newest number first.
pub fn read(conn: &Connection) -> Result<Vec<JobOrder>, ApiError> {
    let fetched = feed::fetch_all(conn, ROUTE_JOB_ORDERS, None)?;
    let mut orders: Vec<JobOrder> = fetched.items().into_iter().filter_map(parse).collect();
    orders.sort_by_key(|o| std::cmp::Reverse(o.number));
    Ok(orders)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The valid snapshot of the contract is read whole, with progress and the three lists.
    #[test]
    fn the_snapshot_of_the_contract_is_read() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tools/basetool-vertrag/v1/beispiele/page--jobOrderPage/valid/snapshot.json");
        let page = crate::jsonio::loads(&std::fs::read_to_string(path).expect("example")).expect("json");
        let entries = rows(&page, "items");
        let orders: Vec<JobOrder> = entries.iter().filter_map(parse).collect();
        assert_eq!(orders.len(), entries.len());
        let first = &orders[0];
        assert_eq!((first.number, first.kind.as_str()), (412, "MATERIAL"));
        assert_eq!(first.lines[0], Line { name: "Agricium".into(), unit: "SCU".into(), done: 12.5, wanted: 32.0 });
        assert!(first.in_view(View::Mine) && first.in_view(View::Working) && !first.in_view(View::ToProcess));
        for kind in ["ITEM", "AUEC"] {
            let order = orders.iter().find(|o| o.kind == kind).expect(kind);
            assert!(!order.lines.is_empty() && order.lines.iter().all(|l| l.wanted > 0.0), "{order:?}");
        }
    }

    /// The fields of v1.30.0 that help to work an order are read: queue place, contact, assignees, the last change
    /// and the settlement of an aUEC order; a closed order has no place and no contact.
    #[test]
    fn the_fields_of_the_current_contract_are_read() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tools/basetool-vertrag/v1/beispiele/page--jobOrderPage/valid/snapshot.json");
        let page = crate::jsonio::loads(&std::fs::read_to_string(path).expect("example")).expect("json");
        let orders: Vec<JobOrder> = rows(&page, "items").iter().filter_map(parse).collect();
        let material = orders.iter().find(|o| o.kind == "MATERIAL").expect("material");
        assert_eq!((material.priority, material.contact.as_str()), (Some(3), "Requester#1234"));
        assert_eq!(
            material.assignees,
            [Assignee { name: "Miner Mira".into(), own: true }, Assignee { name: "Hauler Hank".into(), own: false }]
        );
        assert_eq!(material.updated, Some(1_795_162_530.0));
        assert_eq!(material.settlement, None);
        let money = orders.iter().find(|o| o.kind == "AUEC").expect("aUEC");
        assert_eq!(money.priority, None);
        assert_eq!(money.contact, "");
        assert_eq!(money.settlement, Some(Settlement { remaining: 0, overpaid: 10_000, open: true }));
    }

    /// An answer without the new fields, or with odd ones, still parses.
    #[test]
    fn an_order_without_the_new_fields_still_reads() {
        let entry = r#"{"number": 7, "kind": "AUEC", "target": 10, "priority": 0, "updatedAt": "gestern",
            "assignees": [{"name": ""}, {"own": true}]}"#;
        let order = parse(&crate::jsonio::loads(entry).expect("json")).expect("order");
        assert_eq!((order.priority, order.updated, order.assignees.len()), (None, None, 0));
        assert_eq!(order.settlement, Some(Settlement { remaining: 0, overpaid: 0, open: false }));
    }

    #[test]
    fn a_link_elsewhere_is_dropped() {
        let entry = r#"{"number": 1, "kind": "AUEC", "link": "https://example.org/orders/1"}"#;
        assert_eq!(parse(&crate::jsonio::loads(entry).expect("json")).expect("order").link, "");
    }
}
