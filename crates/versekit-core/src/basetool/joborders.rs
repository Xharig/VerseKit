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
    let number = number(entry, "number") as i64;
    let link = text(entry, "link");
    (number > 0).then(|| JobOrder {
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

    #[test]
    fn a_link_elsewhere_is_dropped() {
        let entry = r#"{"number": 1, "kind": "AUEC", "link": "https://example.org/orders/1"}"#;
        assert_eq!(parse(&crate::jsonio::loads(entry).expect("json")).expect("order").link, "");
    }
}
