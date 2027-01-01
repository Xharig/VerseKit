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

//! A made-up website in memory that answers by the contract and is as strict as it: a token it does not know and
//! unknown fields refuse a request, every entry has a version of a counter that only grows. The checks and the
//! preview of the page speak to it; it opens no connection.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Map, Value, json};

use crate::basetool::error::ApiError;
use crate::basetool::http::{Request, Response, Transport};
use crate::kartell::client::TOKEN_HEADER;
use crate::kartell::site::Site;

/// An entry of the hangar over there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub version: i64,
    pub ship_type: String,
    pub acquisition: String,
    pub count: u64,
    pub names: Vec<String>,
    pub hidden: bool,
    pub loaner: bool,
}

/// What happens to the next request at a path.
#[derive(Clone, Debug)]
pub enum Fault {
    /// It never arrives.
    Unsent,
    /// It is worked off, the answer gets lost.
    AnswerLost,
    /// This answer comes instead.
    Answer(u16, Value, Option<u64>),
}

struct Inner {
    site: Site,
    counter: u64,
    versions: i64,
    /// The token the member made; no other one is known. `None` once it was revoked.
    token: Option<String>,
    faults: VecDeque<(String, Fault)>,
    requests: Vec<Request>,
    /// The body and the answer of every change by its key.
    replies: HashMap<String, (Vec<u8>, Response)>,
    /// Changes of the member that happen right before the next change of the program.
    between: Vec<Entry>,
    member: String,
    scopes: Vec<String>,
    types: Vec<Value>,
    entries: Vec<Entry>,
    /// Ship types the website refuses to take.
    forbidden: Vec<String>,
}

/// The made-up website; cheap to clone, every clone is the same one.
#[derive(Clone)]
pub struct Double {
    inner: Arc<Mutex<Inner>>,
}

/// The token of the member on the made-up website.
pub const TOKEN: &str = "kv_erfundener-Token-nur-fuer-Tests_00000000000";
/// A token of the right form the website does not know, unless [`Double::set_token`] makes it so.
pub const OTHER_TOKEN: &str = "kv_anderer-Token-nur-fuer-Tests_00000000000000";

/// The way of acquiring of a ship rented in the game.
pub const RENTED: &str = "RENTED";

fn answer(status: u16, body: &Value) -> Response {
    Response {
        status,
        headers: vec![("Content-Type".into(), "application/json".into()), ("Cache-Control".into(), "no-store".into())],
        body: body.to_string().into_bytes(),
    }
}

fn refused(status: u16, code: &str) -> Response {
    answer(status, &json!({"code": code, "message": "Text"}))
}

/// Whether `body` has exactly the fields `needed` and none but these and `free`.
fn fields_ok(body: &Map<String, Value>, needed: &[&str], free: &[&str]) -> bool {
    needed.iter().all(|k| body.contains_key(*k))
        && body.keys().all(|k| needed.contains(&k.as_str()) || free.contains(&k.as_str()))
}

impl Double {
    pub fn new(site: Site) -> Double {
        Double {
            inner: Arc::new(Mutex::new(Inner {
                site,
                counter: 0,
                versions: 0,
                token: Some(TOKEN.into()),
                faults: VecDeque::new(),
                requests: Vec::new(),
                replies: HashMap::new(),
                between: Vec::new(),
                member: "MusterPilot".into(),
                scopes: vec!["hangar.read".into(), "hangar.write".into()],
                types: Vec::new(),
                entries: Vec::new(),
                forbidden: Vec::new(),
            })),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds a ship type; one without an internal name (`class`) says so with `null`.
    pub fn with_type(self, id: &str, name: &str, maker: &str, class: &str) -> Double {
        let class = (!class.is_empty()).then_some(class);
        let kind = json!({"id": id, "name": name, "manufacturer": maker, "gameClass": class});
        self.lock().types.push(kind);
        self
    }

    /// Adds or changes an entry as the member does it on the website. One rented in the game ([`RENTED`]) is there
    /// and never read.
    pub fn put(&self, ship_type: &str, acquisition: &str, count: u64, names: &[&str], hidden: bool, loaner: bool) {
        let mut inner = self.lock();
        inner.versions += 1;
        let version = inner.versions;
        let names: Vec<String> = names.iter().map(|n| (*n).to_string()).collect();
        if let Some(entry) = inner
            .entries
            .iter_mut()
            .find(|e| e.ship_type == ship_type && e.acquisition == acquisition && e.loaner == loaner)
        {
            (entry.version, entry.count, entry.names, entry.hidden) = (version, count, names, hidden);
            return;
        }
        inner.counter += 1;
        let id = format!("e{}", inner.counter);
        inner.entries.push(Entry {
            id,
            version,
            ship_type: ship_type.into(),
            acquisition: acquisition.into(),
            count,
            names,
            hidden,
            loaner,
        });
    }

    /// Takes every entry of a ship type away as the member does it on the website.
    pub fn drop_type(&self, ship_type: &str) {
        self.lock().entries.retain(|e| e.ship_type != ship_type);
    }

    pub fn drop_ship_type(&self, id: &str) {
        self.lock().types.retain(|t| t["id"] != id);
    }

    pub fn entries(&self) -> Vec<Entry> {
        self.lock().entries.clone()
    }

    /// The next change of the program finds this entry changed by the member after it was read.
    pub fn change_in_between(&self, ship_type: &str, acquisition: &str, count: u64) {
        self.lock().between.push(Entry {
            id: String::new(),
            version: 0,
            ship_type: ship_type.into(),
            acquisition: acquisition.into(),
            count,
            names: Vec::new(),
            hidden: false,
            loaner: false,
        });
    }

    pub fn forbid(&self, ship_type: &str) {
        self.lock().forbidden.push(ship_type.into());
    }

    pub fn set_scopes(&self, scopes: &[&str]) {
        self.lock().scopes = scopes.iter().map(|s| (*s).to_string()).collect();
    }

    pub fn set_member(&self, name: &str) {
        self.lock().member = name.into();
    }

    /// The member made another token: the one of before is worth nothing.
    pub fn set_token(&self, token: &str) {
        self.lock().token = Some(token.into());
    }

    /// The next request at a path that ends with `path` meets `fault`; several wait in their order.
    pub fn fault(&self, path: &str, fault: Fault) {
        self.lock().faults.push_back((path.into(), fault));
    }

    /// Every request that arrived, the lost ones too.
    pub fn requests(&self) -> Vec<Request> {
        self.lock().requests.clone()
    }

    /// The JSON bodies of the requests at `path`.
    pub fn bodies(&self, path: &str) -> Vec<Value> {
        self.lock()
            .requests
            .iter()
            .filter(|r| r.url.ends_with(path))
            .filter_map(|r| serde_json::from_slice(r.body.as_deref()?).ok())
            .collect()
    }

    pub fn forget_requests(&self) {
        self.lock().requests.clear();
    }
}

impl Inner {
    fn next(&mut self, start: &str) -> String {
        self.counter += 1;
        format!("{start}{}", self.counter)
    }

    fn hangar(&self) -> Response {
        let entries: Vec<Value> = self
            .entries
            .iter()
            .filter(|e| e.acquisition != RENTED)
            .map(|e| {
                json!({"id": e.id, "version": e.version, "shipTypeId": e.ship_type, "acquisition": e.acquisition,
                       "count": e.count, "names": e.names, "hidden": e.hidden, "loaner": e.loaner})
            })
            .collect();
        answer(200, &json!({"updatedAt": "2026-12-30T18:05:00Z", "entries": entries}))
    }

    fn ship_types(&self, request: &Request) -> Response {
        let etag = format!("\"{}\"", self.types.len());
        let known = request.headers.iter().any(|(n, v)| n == "If-None-Match" && *v == etag);
        let mut response =
            if known { answer(304, &Value::Null) } else { answer(200, &json!({ "shipTypes": self.types })) };
        if known {
            response.body.clear();
        }
        response.headers.push(("ETag".into(), etag));
        response
    }

    /// Whether a change has the form of the contract.
    fn op_ok(op: &Value) -> bool {
        let Some(op) = op.as_object() else { return false };
        let text = |key: &str| op.get(key).and_then(Value::as_str).is_some_and(|t| !t.is_empty());
        match op.get("op").and_then(Value::as_str) {
            Some("set") => {
                let names = op.get("names").map(|n| n.as_array().cloned().unwrap_or_default());
                let count = op.get("count").and_then(Value::as_u64).unwrap_or(0);
                fields_ok(op, &["op", "shipTypeId", "acquisition", "count", "version"], &["names"])
                    && text("shipTypeId")
                    && matches!(op["acquisition"].as_str(), Some("PLEDGE" | "IN_GAME" | "UNKNOWN"))
                    && (1..=99).contains(&count)
                    && (op["version"].is_null() || op["version"].is_i64())
                    && names.is_none_or(|n| n.len() as u64 <= count)
            }
            Some("remove") => fields_ok(op, &["op", "id", "version"], &[]) && text("id") && op["version"].is_i64(),
            _ => false,
        }
    }

    fn place(&self, op: &Value) -> Option<usize> {
        if op["op"] == "remove" {
            return self.entries.iter().position(|e| op["id"] == e.id.as_str());
        }
        self.entries.iter().position(|e| {
            op["shipTypeId"] == e.ship_type.as_str() && op["acquisition"] == e.acquisition.as_str() && !e.loaner
        })
    }

    fn change(&mut self, op: &Value, index: usize) -> Value {
        let place = self.place(op);
        let known = place.map(|p| (self.entries[p].id.clone(), self.entries[p].version));
        let with = |result: &str, fields: bool| match &known {
            Some((id, version)) if fields => json!({"index": index, "result": result, "id": id, "version": version}),
            _ => json!({"index": index, "result": result}),
        };
        if op["op"] == "remove" {
            let Some(place) = place else { return json!({"index": index, "result": "unchanged", "id": op["id"]}) };
            if self.entries[place].loaner {
                return json!({"index": index, "result": "not_allowed", "id": op["id"]});
            }
            if op["version"] != self.entries[place].version {
                return with("conflict", true);
            }
            self.entries.remove(place);
            return json!({"index": index, "result": "applied", "id": op["id"]});
        }
        let kind = op["shipTypeId"].as_str().unwrap_or_default();
        if !self.types.iter().any(|t| t["id"] == kind) {
            return with("unknown_type", false);
        }
        if self.forbidden.iter().any(|f| f == kind) {
            return with("not_allowed", false);
        }
        let count = op["count"].as_u64().unwrap_or_default();
        let names: Option<Vec<String>> = op.get("names").and_then(|n| serde_json::from_value(n.clone()).ok());
        let Some(place) = place else {
            if !op["version"].is_null() {
                return with("conflict", false);
            }
            self.versions += 1;
            let (id, version) = (self.next("e"), self.versions);
            self.entries.push(Entry {
                id: id.clone(),
                version,
                ship_type: kind.into(),
                acquisition: op["acquisition"].as_str().unwrap_or_default().into(),
                count,
                names: names.unwrap_or_default(),
                hidden: false,
                loaner: false,
            });
            return json!({"index": index, "result": "applied", "id": id, "version": version});
        };
        let entry = &mut self.entries[place];
        if entry.count == count && names.as_ref().is_none_or(|n| *n == entry.names) {
            return with("unchanged", true);
        }
        if op["version"] != entry.version {
            return with("conflict", true);
        }
        self.versions += 1;
        (entry.count, entry.version) = (count, self.versions);
        if let Some(names) = names {
            entry.names = names;
        }
        json!({"index": index, "result": "applied", "id": entry.id, "version": entry.version})
    }

    fn changes(&mut self, request: &Request) -> Response {
        if !self.scopes.iter().any(|s| s == "hangar.write") {
            return refused(403, "SCOPE_MISSING");
        }
        for entry in std::mem::take(&mut self.between) {
            self.versions += 1;
            let version = self.versions;
            let same =
                |e: &&mut Entry| e.ship_type == entry.ship_type && e.acquisition == entry.acquisition && !e.loaner;
            if let Some(there) = self.entries.iter_mut().find(same) {
                (there.count, there.version) = (entry.count, version);
            } else {
                let id = self.next("e");
                self.entries.push(Entry { id, version, ..entry });
            }
        }
        let bytes = request.body.clone().unwrap_or_default();
        let key = request.headers.iter().find(|(n, _)| n == "Idempotency-Key").map(|(_, v)| v.clone());
        let Some(key) = key.filter(|k| k.len() == 36) else { return refused(400, "INVALID_REQUEST") };
        if let Some((before, answer)) = self.replies.get(&key) {
            return if *before == bytes { answer.clone() } else { refused(409, "IDEMPOTENCY_MISMATCH") };
        }
        if bytes.len() > 256 * 1024 {
            return refused(413, "TOO_LARGE");
        }
        let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        let ops = body["ops"].as_array().cloned().unwrap_or_default();
        let form = body.as_object().is_some_and(|b| fields_ok(b, &["ops"], &["dryRun", "confirmRemovals"]))
            && (1..=200).contains(&ops.len())
            && ops.iter().all(Inner::op_ok);
        let places: Vec<usize> = if form { ops.iter().filter_map(|op| self.place(op)).collect() } else { Vec::new() };
        let twice = places.iter().enumerate().any(|(n, p)| places[..n].contains(p));
        // Fewer ships than names need the names, when the entry is the one that was read.
        let nameless = form
            && ops.iter().any(|op| {
                self.place(op).map(|p| &self.entries[p]).is_some_and(|e| {
                    op["op"] == "set"
                        && op["version"] == e.version
                        && op.get("names").is_none()
                        && op["count"].as_u64().unwrap_or(0) < e.names.len() as u64
                })
            });
        if !form || twice || nameless {
            return refused(400, "INVALID_REQUEST");
        }
        let own = self.entries.iter().filter(|e| !e.loaner).count();
        let gone = ops
            .iter()
            .filter(|op| op["op"] == "remove")
            .filter_map(|op| self.place(op).map(|p| (op, &self.entries[p])))
            .filter(|(op, e)| !e.loaner && op["version"] == e.version)
            .count();
        if gone > 5 && gone * 5 > own && body["confirmRemovals"] != true {
            return refused(409, "CONFIRM_REMOVALS");
        }
        let results: Vec<Value> = ops.iter().enumerate().map(|(index, op)| self.change(op, index)).collect();
        let response = answer(200, &json!({"dryRun": false, "results": results}));
        self.replies.insert(key, (bytes, response.clone()));
        response
    }

    fn work(&mut self, request: &Request) -> Response {
        let Some(path) = request.url.strip_prefix(self.site.api()) else { return answer(404, &Value::Null) };
        let sent = |name: &str| request.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v);
        if sent("Authorization").is_some() || sent(TOKEN_HEADER).is_none() || sent(TOKEN_HEADER) != self.token.as_ref()
        {
            return refused(401, "TOKEN_INVALID");
        }
        match (request.method.as_str(), path) {
            ("GET", "/me") => answer(
                200,
                &json!({"apiVersion": "1.0", "displayName": self.member, "scopes": self.scopes,
                        "limits": {"maxOps": 200, "requestsPerMinute": 60}}),
            ),
            ("GET", "/ship-types") => self.ship_types(request),
            ("GET", "/me/hangar") => self.hangar(),
            ("POST", "/me/hangar/changes") => self.changes(request),
            ("POST", "/auth/revoke") if request.body.is_some() => refused(400, "INVALID_REQUEST"),
            ("POST", "/auth/revoke") => {
                self.token = None;
                answer(200, &json!({}))
            }
            _ => answer(404, &Value::Null),
        }
    }
}

impl Transport for Double {
    fn send(&self, request: &Request) -> Result<Response, ApiError> {
        let mut inner = self.lock();
        let at = inner.faults.iter().position(|(path, _)| request.url.ends_with(path.as_str()));
        let fault = at.and_then(|at| inner.faults.remove(at)).map(|(_, fault)| fault);
        if matches!(fault, Some(Fault::Unsent)) {
            return Err(ApiError::network("ConnectionError"));
        }
        inner.requests.push(request.clone());
        match fault {
            Some(Fault::Answer(status, body, retry)) => {
                let mut response = answer(status, &body);
                response.headers.extend(retry.map(|s| ("Retry-After".to_string(), s.to_string())));
                Ok(response)
            }
            Some(_) => {
                inner.work(request);
                Err(ApiError::network("IncompleteRead"))
            }
            None => Ok(inner.work(request)),
        }
    }
}
