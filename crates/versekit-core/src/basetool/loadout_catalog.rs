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

//! The two catalog domains the loadouts need, `items` (the ids of the parts and their own ports) and
//! `loadouts` (the ports of each ship type with the factory parts). Each is a snapshot: the entry names
//! the version and its pages. Only what the sync needs is kept, in one file next to the data; a version
//! that did not change (`304`) is not fetched again.

use std::collections::BTreeMap;

use crate::basetool::connection::{Connection, get};
use crate::basetool::error::ApiError;
use crate::basetool::feed::list;
use crate::basetool::loadout_sync::{Catalog, Port};
use crate::jsonio::{self, Map, Value, map_set};
use crate::paths::Paths;

/// The file with what was kept of the catalog.
pub const FILE: &str = "basetool_katalog.json";
/// What the paths of the pages begin with; the address of the API ends with the same.
const PREFIX: &str = "/exchange/v1";

fn str_of<'a>(map: &'a Value, key: &str) -> &'a str {
    map.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn has_kind(port: &Value) -> bool {
    !str_of(port, "slotKind").is_empty()
}

/// A port as kept: path in the spelling of the game, factory part, offered.
fn kept(path: &str, factory: &str, offered: bool) -> Value {
    Value::Array(vec![Value::str(path), Value::str(factory), Value::Bool(offered)])
}

fn ports_of(value: Option<&Value>) -> BTreeMap<String, Port> {
    let mut out = BTreeMap::new();
    if let Some(Value::Object(ports)) = value {
        for (name, port) in ports {
            if let Value::Array(fields) = port {
                let text = |at: usize| fields.get(at).and_then(Value::as_str).unwrap_or_default().to_string();
                let offered = fields.get(2) == Some(&Value::Bool(true));
                out.insert(name.clone(), Port { path: text(0), factory: text(1), offered });
            }
        }
    }
    out
}

/// What is kept of a row of `items`: `[bt, {port name: port}]`, under its GUID.
fn item_row(row: &Value) -> Option<(String, Value)> {
    let (guid, bt) = (str_of(row, "guid").to_lowercase(), str_of(row, "bt"));
    if guid.is_empty() || bt.is_empty() {
        return None;
    }
    let mut ports: BTreeMap<String, (String, String, bool)> = BTreeMap::new();
    let arrays = |key: &str| match row.get(key) {
        Some(Value::Array(items)) => items.as_slice(),
        _ => &[],
    };
    for port in arrays("ports") {
        let name = str_of(port, "name");
        if !name.is_empty() {
            let entry = ports.entry(name.to_lowercase()).or_insert((name.to_string(), String::new(), false));
            entry.2 |= has_kind(port);
        }
    }
    for port in arrays("defaultLoadout") {
        let path = str_of(port, "path");
        // Only the ports of the part itself; those deeper down belong to the parts in them.
        if !path.is_empty() && !path.contains('/') {
            let entry = ports.entry(path.to_lowercase()).or_insert((path.to_string(), String::new(), false));
            entry.1 = str_of(port, "itemGuid").to_lowercase();
            entry.2 |= has_kind(port);
        }
    }
    let ports = ports.into_iter().map(|(name, (path, factory, offered))| (name, kept(&path, &factory, offered)));
    Some((guid, Value::Array(vec![Value::str(bt), Value::Object(ports.collect())])))
}

/// What is kept of a row of `loadouts`: `{path: port}`, under the `bt` of the ship type.
fn type_row(row: &Value) -> Option<(String, Value)> {
    let bt = str_of(row, "bt");
    if bt.is_empty() {
        return None;
    }
    let ports = match row.get("ports") {
        Some(Value::Array(ports)) => ports.as_slice(),
        _ => &[],
    };
    let ports = ports.iter().filter_map(|port| {
        let path = str_of(port, "path");
        (!path.is_empty())
            .then(|| (path.to_lowercase(), kept(path, &str_of(port, "itemGuid").to_lowercase(), has_kind(port))))
    });
    Some((bt.to_string(), Value::Object(ports.collect())))
}

/// One domain: the kept rows of the current version. `held` is `{etag, build, rows}` of the last time; one without
/// `build` is fetched once more.
fn domain(
    conn: &Connection,
    name: &str,
    held: Option<&Value>,
    keep: fn(&Value) -> Option<(String, Value)>,
) -> Result<Map, ApiError> {
    let tag = held
        .filter(|h| h.get("build").is_some())
        .map(|h| str_of(h, "etag"))
        .filter(|t| !t.is_empty())
        .map(str::to_string);
    let entry = conn.exchange("GET", &format!("/catalog/{name}"), None, &[], None, tag.as_deref())?;
    if entry.unchanged
        && let Some(Value::Object(held)) = held
    {
        return Ok(held.clone());
    }
    let mut rows = Map::new();
    for page in list(&entry.body, "pages") {
        let Some(path) = page.as_str() else { continue };
        let path = path.strip_prefix(PREFIX).unwrap_or(path);
        let page = conn.request("GET", path, None, &[], None)?;
        rows.extend(list(&page, "rows").iter().filter_map(keep));
    }
    let mut out = Map::new();
    map_set(&mut out, "etag", Value::str(entry.etag.unwrap_or_default()));
    let build = get(&entry.body, "build").and_then(|b| b.get("changeNumber")).cloned().unwrap_or(Value::Null);
    map_set(&mut out, "build", build);
    map_set(&mut out, "rows", Value::Object(rows));
    Ok(out)
}

/// The catalog from what is kept.
fn read(data: &Map) -> Catalog {
    let mut out = Catalog::default();
    let rows = |name: &str| match data.iter().find(|(k, _)| k == name).and_then(|(_, v)| v.get("rows")) {
        Some(Value::Object(rows)) => rows.as_slice(),
        _ => &[],
    };
    let number = |domain: &Value| match domain.get("build") {
        Some(Value::Int(number)) => number.parse().ok(),
        _ => None,
    };
    out.build = data.iter().filter_map(|(_, domain)| number(domain)).max();
    for (guid, row) in rows("items") {
        let Value::Array(fields) = row else { continue };
        let Some(bt) = fields.first().and_then(Value::as_str) else { continue };
        out.items.insert(guid.clone(), bt.to_string());
        out.guids.insert(bt.to_string(), guid.clone());
        let ports = ports_of(fields.get(1));
        if !ports.is_empty() {
            out.item_ports.insert(guid.clone(), ports);
        }
    }
    for (bt, row) in rows("loadouts") {
        out.types.insert(bt.clone(), ports_of(Some(row)));
    }
    out
}

/// The catalog as it is now: kept versions that are still current cost one short request each.
pub fn fetch(conn: &Connection, paths: &Paths) -> Result<Catalog, ApiError> {
    let file = paths.app_file(FILE);
    let held = match jsonio::read_json(&file) {
        Ok(Value::Object(map)) => map,
        _ => Map::new(),
    };
    let get = |name: &str| held.iter().find(|(k, _)| k == name).map(|(_, v)| v);
    let mut now = Map::new();
    for (name, keep) in [("items", item_row as fn(&Value) -> Option<(String, Value)>), ("loadouts", type_row)] {
        let rows = domain(conn, name, get(name), keep)?;
        map_set(&mut now, name, Value::Object(rows));
    }
    if now != held {
        // A file that cannot be written only costs the next pass the fetching.
        let _ = jsonio::save_json(&file, &Value::Object(now.clone()), 0, false);
    }
    Ok(read(&now))
}

/// The catalog as kept in the file, without a request; empty without one.
pub fn kept_catalog(paths: &Paths) -> Catalog {
    match jsonio::read_json(&paths.app_file(FILE)) {
        Ok(Value::Object(map)) => read(&map),
        _ => Catalog::default(),
    }
}
