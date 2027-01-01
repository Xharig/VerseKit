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

//! The loadouts of the made-up Basetool: the two catalog domains, the feed and the change sets.

use super::*;

/// The loadouts over there.
#[derive(Default)]
pub(super) struct Loadouts {
    /// Rows of the domain `items`.
    pub items: Vec<Value>,
    /// Rows of the domain `loadouts`.
    pub types: Vec<Value>,
    /// The version of both domains.
    pub version: i64,
    /// The game build the Basetool runs on; what is saved carries it.
    pub build: Option<String>,
    /// The build the entries of the two domains name.
    pub catalog_build: Option<String>,
    pub entries: Vec<(String, Map)>,
    pub log: Vec<Log>,
    pub revision: u64,
    pub next: u64,
    /// Identifiers removed by another client; a `create` without `override` is refused for them.
    pub removed: Vec<String>,
}

fn field<'a>(map: &'a Map, key: &str) -> &'a str {
    map.iter().find(|(k, _)| k == key).and_then(|(_, v)| v.as_str()).unwrap_or_default()
}

fn number(map: &Map, key: &str) -> i64 {
    match map.iter().find(|(k, _)| k == key) {
        Some((_, Value::Int(n))) => n.parse().unwrap_or(0),
        _ => 0,
    }
}

fn set(map: &mut Map, key: &str, value: Value) {
    jsonio::map_set(map, key, value);
}

fn list<'a>(map: &'a Map, key: &str) -> &'a [Value] {
    match map.iter().find(|(k, _)| k == key) {
        Some((_, Value::Array(items))) => items,
        _ => &[],
    }
}

fn path_of(slot: &Value) -> String {
    slot.get("slot").and_then(Value::as_str).unwrap_or_default().to_lowercase()
}

/// A slot entry as it is stored, with its state.
fn stored(slot: &Value) -> Value {
    let Value::Object(fields) = slot else { return slot.clone() };
    let mut fields = fields.clone();
    set(&mut fields, "status", Value::str("FITS"));
    Value::Object(fields)
}

/// The build a loadout was last saved against.
fn stamp(map: &mut Map, build: Option<&String>) {
    set(map, "build", build.map_or(Value::Null, Value::str));
}

impl Loadouts {
    fn touch(&mut self, id: &str) {
        self.revision += 1;
        self.log.push(Log { revision: self.revision, key: id.into(), gone_by: None });
    }

    fn at(&self, id: &str) -> Option<usize> {
        self.entries.iter().position(|(i, _)| i == id)
    }

    /// Whether the port of the ship type takes an entry (only the ports of the type itself).
    fn offered(&self, type_bt: &str, path: &str) -> bool {
        self.types.iter().filter(|row| row.get("bt").and_then(Value::as_str) == Some(type_bt)).any(|row| {
            matches!(row.get("ports"), Some(Value::Array(ports)) if ports.iter().any(|port| {
                port.get("path").and_then(Value::as_str).is_some_and(|p| p.eq_ignore_ascii_case(path))
                    && port.get("slotKind").and_then(Value::as_str).is_some()
            }))
        })
    }

    /// The slots, paint and resets of an operation; `Err` with the reason.
    fn write_slots(&self, entry: &mut Map, type_bt: &str, op: &Map) -> Result<(), &'static str> {
        let mut slots: Vec<Value> = list(entry, "slots").to_vec();
        for slot in list(op, "slots") {
            let path = path_of(slot);
            if !self.offered(type_bt, &path) {
                return Err("SLOT_NOT_OFFERED");
            }
            slots.retain(|s| path_of(s) != path);
            slots.push(stored(slot));
        }
        for reset in list(op, "resetSlots") {
            let path = reset.as_str().unwrap_or_default().to_lowercase();
            slots.retain(|s| path_of(s) != path);
        }
        set(entry, "slots", Value::Array(slots));
        if let Some((_, paint)) = op.iter().find(|(k, _)| k == "paint") {
            if paint.get("itemBt").and_then(Value::as_str).is_some() {
                set(entry, "paint", paint.clone());
            } else {
                entry.retain(|(k, _)| k != "paint");
            }
        }
        Ok(())
    }

    fn name_taken(&self, ship: &str, name: &str, but: &str) -> Option<String> {
        self.entries
            .iter()
            .find(|(id, e)| {
                id != but && field(e, "shipId") == ship && field(e, "name").to_lowercase() == name.to_lowercase()
            })
            .map(|(id, _)| id.clone())
    }

    /// One operation: `Ok(true)` applied, `Ok(false)` unchanged, `Err` rejected with its reason.
    fn apply(&mut self, op: &Map, type_of: &dyn Fn(&str) -> Option<String>) -> Result<bool, &'static str> {
        let external = field(op, "externalId").to_string();
        match field(op, "op") {
            "link" => {
                let at = self.at(field(op, "loadoutId")).ok_or("UNMATCHED")?;
                let (id, entry) = &mut self.entries[at];
                if field(entry, "externalId") == external {
                    return Ok(false);
                }
                if !field(entry, "externalId").is_empty() {
                    return Err("LINK_TARGET_TAKEN");
                }
                set(entry, "externalId", Value::str(&external));
                let id = id.clone();
                self.touch(&id);
                Ok(true)
            }
            "create" => {
                if self.removed.contains(&external)
                    && !matches!(op.iter().find(|(k, _)| k == "override"), Some((_, Value::Bool(true))))
                {
                    return Err("REMOVED_ELSEWHERE");
                }
                if self.entries.iter().any(|(_, e)| field(e, "externalId") == external) {
                    return Err("VERSION_CONFLICT");
                }
                let ship = field(op, "shipId").to_string();
                let type_bt = type_of(&ship).ok_or("UNMATCHED")?;
                let name = field(op, "name").to_string();
                if name.chars().count() > 60 || name.is_empty() {
                    return Err("NAME_NOT_ALLOWED");
                }
                if self.name_taken(&ship, &name, "").is_some() {
                    return Err("NAME_TAKEN");
                }
                if self.entries.iter().filter(|(_, e)| field(e, "shipId") == ship).count() >= 10 {
                    return Err("LOADOUT_LIMIT");
                }
                let mut entry: Map = vec![
                    ("externalId".to_string(), Value::str(&external)),
                    ("shipId".to_string(), Value::str(&ship)),
                    ("name".to_string(), Value::str(&name)),
                    ("version".to_string(), Value::int(0)),
                    ("slotsVersion".to_string(), Value::int(0)),
                    ("activeVersion".to_string(), Value::int(0)),
                    ("active".to_string(), Value::Bool(false)),
                    ("slots".to_string(), Value::Array(Vec::new())),
                ];
                self.write_slots(&mut entry, &type_bt, op)?;
                stamp(&mut entry, self.build.as_ref());
                self.next += 1;
                let id = format!("lo-{}", self.next);
                entry.insert(0, ("loadoutId".to_string(), Value::str(&id)));
                self.entries.push((id.clone(), entry));
                self.removed.retain(|r| r != &external);
                self.touch(&id);
                Ok(true)
            }
            "update" => {
                let at = self.at(field(op, "loadoutId")).ok_or("UNMATCHED")?;
                let entry = &self.entries[at].1;
                if number(entry, "version") != number(op, "version") {
                    return Err("VERSION_CONFLICT");
                }
                if field(entry, "dormant") == "true" {
                    return Err("LOADOUT_DORMANT");
                }
                let name = field(op, "name").to_string();
                let id = self.entries[at].0.clone();
                if self.name_taken(field(entry, "shipId"), &name, &id).is_some() {
                    return Err("NAME_TAKEN");
                }
                let entry = &mut self.entries[at].1;
                set(entry, "name", Value::str(name));
                let version = number(entry, "version") + 1;
                set(entry, "version", Value::int(version));
                self.touch(&id);
                Ok(true)
            }
            "slots" => {
                let at = self.at(field(op, "loadoutId")).ok_or("UNMATCHED")?;
                let (id, mut entry) = self.entries[at].clone();
                if number(&entry, "slotsVersion") != number(op, "slotsVersion") {
                    return Err("VERSION_CONFLICT");
                }
                let type_bt = type_of(field(&entry, "shipId")).ok_or("UNMATCHED")?;
                self.write_slots(&mut entry, &type_bt, op)?;
                stamp(&mut entry, self.build.as_ref());
                let version = number(&entry, "slotsVersion") + 1;
                set(&mut entry, "slotsVersion", Value::int(version));
                self.entries[at].1 = entry;
                self.touch(&id);
                Ok(true)
            }
            "delete" => {
                let at = self.at(field(op, "loadoutId")).ok_or("UNMATCHED")?;
                let entry = &self.entries[at].1;
                if number(entry, "version") != number(op, "version")
                    || number(entry, "slotsVersion") != number(op, "slotsVersion")
                {
                    return Err("VERSION_CONFLICT");
                }
                let (id, _) = self.entries.remove(at);
                self.touch(&id);
                Ok(true)
            }
            _ => Err("UNKNOWN_OP"),
        }
    }

    /// A change set: at most 100 operations and 2000 changes.
    pub fn change(&mut self, body: &Value, type_of: &dyn Fn(&str) -> Option<String>) -> Response {
        let ops = ops_of(body);
        let changes: usize = ops
            .iter()
            .map(|op| match op {
                Value::Object(op) => list(op, "slots").len() + list(op, "resetSlots").len(),
                _ => 0,
            })
            .sum();
        if ops.is_empty() || ops.len() > 100 || changes > 2000 {
            return problem(413, "BATCH_TOO_LARGE");
        }
        let (mut applied, mut unchanged) = (0, 0);
        let mut said = Vec::new();
        for (index, op) in ops.iter().enumerate() {
            let Value::Object(op) = op else { continue };
            match self.apply(op, type_of) {
                Ok(true) => applied += 1,
                Ok(false) => unchanged += 1,
                Err(reason) => said.push(object(vec![
                    ("index", Value::int(index as i64)),
                    ("result", Value::str(if reason == "UNMATCHED" { "unmatched" } else { "rejected" })),
                    ("reason", Value::str(reason)),
                ])),
            }
        }
        results(applied, unchanged, said, self.revision)
    }

    /// The two catalog domains: the entry and its one page.
    pub fn catalog(&self, route: &str) -> Option<Response> {
        let rest = route.strip_prefix("/catalog/")?;
        let (name, page) = rest.split_once('/').unwrap_or((rest, ""));
        let rows = match name {
            "items" => &self.items,
            "loadouts" => &self.types,
            _ => return None,
        };
        if page.is_empty() {
            let path = format!("/exchange/v1/catalog/{name}/v/{}/1", self.version);
            let build = self.catalog_build.as_ref().map_or(Value::Null, |build| {
                let number = build.rsplit('.').next().and_then(|n| n.parse().ok()).unwrap_or(0);
                object(vec![("version", Value::str(build)), ("changeNumber", Value::int(number))])
            });
            return Some(answer(
                200,
                object(vec![
                    ("version", Value::int(self.version)),
                    ("build", build),
                    ("pages", Value::Array(vec![Value::str(path)])),
                ]),
            ));
        }
        Some(answer(200, object(vec![("rows", Value::Array(rows.clone()))])))
    }

    pub fn feed(&self, cursor: &Option<String>, expire: bool) -> Response {
        let items: Vec<(String, Value)> =
            self.entries.iter().map(|(id, e)| (id.clone(), Value::Object(e.clone()))).collect();
        feed(cursor, &items, &self.log, self.revision, expire)
    }
}

impl ExchangeDouble {
    /// A part of the catalog: `ports` are `(name, factory GUID, offered)`.
    pub fn add_part(&self, guid: &str, bt: &str, ports: &[(&str, &str, bool)]) {
        let ports = ports
            .iter()
            .map(|(name, factory, offered)| {
                let mut pairs = vec![("path", Value::str(*name)), ("itemGuid", Value::str(*factory))];
                if *offered {
                    pairs.push(("slotKind", Value::str("WEAPON_GUN")));
                }
                object(pairs)
            })
            .collect();
        let row =
            object(vec![("guid", Value::str(guid)), ("bt", Value::str(bt)), ("defaultLoadout", Value::Array(ports))]);
        let mut world = self.world();
        world.loadouts.items.push(row);
        world.loadouts.version += 1;
    }

    /// The default loadout of a ship type: `(path, factory GUID, offered)`.
    pub fn add_type_ports(&self, type_bt: &str, ports: &[(&str, &str, bool)]) {
        let ports = ports
            .iter()
            .map(|(path, factory, offered)| {
                let mut pairs = vec![("path", Value::str(*path)), ("itemGuid", Value::str(*factory))];
                if *offered {
                    pairs.push(("slotKind", Value::str("WEAPON_GUN")));
                }
                object(pairs)
            })
            .collect();
        let row = object(vec![("bt", Value::str(type_bt)), ("ports", Value::Array(ports))]);
        let mut world = self.world();
        world.loadouts.types.push(row);
        world.loadouts.version += 1;
    }

    /// The Basetool goes over to a game build (`None`: it names none), and both domains are published with it.
    pub fn set_build(&self, build: Option<&str>) {
        let mut world = self.world();
        world.loadouts.build = build.map(str::to_string);
        world.loadouts.catalog_build = build.map(str::to_string);
        world.loadouts.version += 1;
    }

    /// The Basetool goes over to a game build that changed no row of the two domains: their entries stay.
    pub fn set_build_without_rows(&self, build: &str) {
        self.world().loadouts.build = Some(build.to_string());
    }

    /// The catalog of the ship types is published without any type.
    pub fn clear_type_ports(&self) {
        let mut world = self.world();
        world.loadouts.types.clear();
        world.loadouts.version += 1;
    }

    /// A loadout the member made over there; `fields` are further keys (`slots`, `paint`, `dormant`).
    pub fn add_loadout(&self, ship_id: &str, name: &str, fields: Vec<(&str, Value)>) -> String {
        let mut world = self.world();
        world.loadouts.next += 1;
        let id = format!("lo-{}", world.loadouts.next);
        let mut entry: Map = vec![
            ("loadoutId".to_string(), Value::str(&id)),
            ("shipId".to_string(), Value::str(ship_id)),
            ("name".to_string(), Value::str(name)),
            ("version".to_string(), Value::int(0)),
            ("slotsVersion".to_string(), Value::int(0)),
            ("slots".to_string(), Value::Array(Vec::new())),
        ];
        stamp(&mut entry, world.loadouts.build.as_ref());
        for (key, value) in fields {
            set(&mut entry, key, value);
        }
        world.loadouts.entries.push((id.clone(), entry));
        world.loadouts.touch(&id);
        id
    }

    /// The member changes a loadout over there; the counter of what changed goes up.
    pub fn change_loadout(&self, id: &str, key: &str, value: Value) {
        let mut world = self.world();
        let Some(at) = world.loadouts.at(id) else { return };
        let build = world.loadouts.build.clone();
        let entry = &mut world.loadouts.entries[at].1;
        set(entry, key, value);
        if key != "name" {
            stamp(entry, build.as_ref());
        }
        let counter = if key == "name" { "version" } else { "slotsVersion" };
        let next = number(entry, counter) + 1;
        set(entry, counter, Value::int(next));
        world.loadouts.touch(id);
    }

    /// The member deletes a loadout over there.
    pub fn delete_loadout(&self, id: &str) {
        let mut world = self.world();
        let Some(at) = world.loadouts.at(id) else { return };
        let (_, entry) = world.loadouts.entries.remove(at);
        let external = field(&entry, "externalId").to_string();
        if !external.is_empty() {
            world.loadouts.removed.push(external);
        }
        world.loadouts.touch(id);
    }

    /// The Basetool keeps the identifier as one removed over there.
    pub fn remember_removed(&self, external_id: &str) {
        self.world().loadouts.removed.push(external_id.to_string());
    }

    /// The loadouts over there as they are.
    pub fn loadouts(&self) -> Vec<Map> {
        self.world().loadouts.entries.iter().map(|(_, e)| e.clone()).collect()
    }
}
