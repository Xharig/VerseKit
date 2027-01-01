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

//! The requests every area shares (`basetool_sync._fetch_all`,
//! `_resolve_refs`, `_locations`, `exchange_orgstock.send`): snapshot and
//! feed to the end, resolving names to Basetool ids, the storage locations,
//! sending one change set.
//!
//! ⚠ Ids (`key`, `id`, `ref`, `bt`) are opaque: stored and sent back, never
//! taken apart.

use crate::basetool::config::Config;
use crate::basetool::connection::{Connection, get, get_str, new_idempotency_key};
use crate::basetool::error::{ApiError, truthy};
use crate::basetool::hold;
use crate::jsonio::{Map, Value, map_set};

pub const PAGE_LIMIT: usize = 500;
/// Most references per `catalog/resolve`.
pub const RESOLVE_MAX: usize = 500;
/// Something not resolvable is asked again at most twice a day: every request of `catalog/resolve` counts against
/// a daily limit per catalog domain (ten by default), and one domain has up to three caches that ask.
pub const RESOLVE_AGAIN: f64 = 43_200.0;
/// The storage locations change seldom; once an hour is enough.
pub const LOCATIONS_AGAIN: f64 = 3600.0;
pub const MASS_CHANGE: &str = "MASS_CHANGE_CONFIRMATION_REQUIRED";

/// Pages of a snapshot or feed and the cursor after the last one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fetched {
    pub pages: Vec<Map>,
    pub cursor: Option<String>,
}

impl Fetched {
    /// The items of all pages in order.
    pub fn items(&self) -> Vec<&Value> {
        self.pages.iter().flat_map(|p| list(p, "items")).collect()
    }

    /// The keys of the deletion marks of all pages in order.
    pub fn removed_keys(&self) -> Vec<String> {
        self.pages
            .iter()
            .flat_map(|p| list(p, "removed"))
            .filter_map(|stone| stone.get("key").and_then(Value::as_str))
            .map(str::to_string)
            .collect()
    }
}

/// A list value of an answer; anything else is empty.
pub fn list<'a>(map: &'a Map, key: &str) -> &'a [Value] {
    match get(map, key) {
        Some(Value::Array(items)) => items,
        _ => &[],
    }
}

/// The feed from `cursor` on, or the snapshot without one, to the end.
///
/// A page that says `hasMore` but brings no new cursor would be asked
/// for again and again; that ends with `FEED_STUCK`.
pub fn fetch_all(conn: &Connection, route: &str, cursor: Option<&str>) -> Result<Fetched, ApiError> {
    // The feed of the loadouts takes smaller pages than the others.
    let limit = if route == "/me/loadouts" { 100 } else { PAGE_LIMIT }.to_string();
    let mut cursor = cursor.filter(|c| !c.is_empty()).map(str::to_string);
    let mut pages = Vec::new();
    loop {
        let mut query: Vec<(&str, &str)> = vec![("limit", &limit)];
        if let Some(c) = &cursor {
            query.push(("cursor", c));
        }
        let page = conn.request("GET", route, None, &query, None)?;
        let next = get_str(&page, "nextCursor").filter(|c| !c.is_empty()).map(str::to_string);
        let more = get(&page, "hasMore").is_some_and(truthy);
        pages.push(page);
        if !more {
            return Ok(Fetched { pages, cursor: next.or(cursor) });
        }
        match next {
            Some(n) if Some(&n) != cursor.as_ref() => cursor = Some(n),
            _ => {
                let mut error = ApiError::new("FEED_STUCK", 0);
                error.path = format!("GET {route}");
                return Err(error);
            }
        }
    }
}

/// Like `fetch_all`; an expired cursor (`CURSOR_EXPIRED`) fetches the
/// snapshot instead. The flag says that this happened.
pub fn fetch_resuming(conn: &Connection, route: &str, cursor: Option<&str>) -> Result<(Fetched, bool), ApiError> {
    match cursor.filter(|c| !c.is_empty()) {
        None => Ok((fetch_all(conn, route, None)?, false)),
        Some(c) => match fetch_all(conn, route, Some(c)) {
            Err(e) if e.code == "CURSOR_EXPIRED" => Ok((fetch_all(conn, route, None)?, true)),
            other => other.map(|f| (f, false)),
        },
    }
}

fn number(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Float(x)) => *x,
        Some(Value::Int(n)) => n.parse().unwrap_or(0.0),
        _ => 0.0,
    }
}

/// Whether the entry found is the ship type of the reference ([`same_type_name`](crate::hangar::same_type_name)).
/// A reference without a name has none to compare.
fn same_name(asked: &Value, found: Option<&Value>) -> bool {
    fn name(v: Option<&Value>) -> Option<&str> {
        v.and_then(|v| v.get("name")).and_then(Value::as_str)
    }
    name(Some(asked))
        .is_none_or(|wanted| name(found).is_some_and(|got| crate::hangar::same_type_name(wanted, "", got, "")))
}

/// The rule by which an answer counted as another name; an answer remembered by an older one is asked again at once.
const NAME_RULE: i64 = 2;

/// References to Basetool ids through `POST /catalog/resolve`.
///
/// `refs`: local key and its item reference. `cache` keeps the results:
/// the id as text, or `{status, at}` for something not found, asked again
/// after `RESOLVE_AGAIN`. Returns every resolved key of the cache.
pub fn resolve_refs(
    conn: &Connection,
    kind: &str,
    refs: &[(String, Value)],
    cache: &mut Map,
    now: f64,
) -> Result<Vec<(String, String)>, ApiError> {
    resolve_refs_noting(conn, kind, refs, cache, now, &mut Vec::new(), &mut Vec::new())
}

/// [`resolve_refs`] that also adds to `closed` every key asked now whose entry nobody may take into possession
/// (`holdable: false`), and to `typed` every key asked now with whether its ship type is a concept
/// ([`concept_type`](crate::basetool::ship_sync::concept_type)).
pub fn resolve_refs_noting(
    conn: &Connection,
    kind: &str,
    refs: &[(String, Value)],
    cache: &mut Map,
    now: f64,
    closed: &mut Vec<String>,
    typed: &mut Vec<(String, bool)>,
) -> Result<Vec<(String, String)>, ApiError> {
    resolve_into(conn, kind, refs, cache, now, closed, typed, &mut Vec::new())
}

/// [`resolve_refs`] for blueprints: a product keyed by the GUID of the item it produces is kept under its `guid`,
/// which `guids` gets as well; `bt` only where there is no `guid`.
pub fn resolve_blueprint_refs(
    conn: &Connection,
    refs: &[(String, Value)],
    cache: &mut Map,
    now: f64,
    guids: &mut Vec<String>,
) -> Result<Vec<(String, String)>, ApiError> {
    resolve_into(conn, "BLUEPRINT", refs, cache, now, &mut Vec::new(), &mut Vec::new(), guids)
}

/// The `guid` of a resolved blueprint reference.
pub fn guid_of(reference: Option<&Value>) -> Option<&str> {
    reference.and_then(|r| r.get("guid")).and_then(Value::as_str).filter(|g| !g.is_empty())
}

#[allow(clippy::too_many_arguments)]
fn resolve_into(
    conn: &Connection,
    kind: &str,
    refs: &[(String, Value)],
    cache: &mut Map,
    now: f64,
    closed: &mut Vec<String>,
    typed: &mut Vec<(String, bool)>,
    guids: &mut Vec<String>,
) -> Result<Vec<(String, String)>, ApiError> {
    let mut sorted: Vec<&(String, Value)> = refs.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    sorted.dedup_by(|a, b| a.0 == b.0);
    let mut todo: Vec<&(String, Value)> = Vec::new();
    let mut not_yet: Vec<&(String, Value)> = Vec::new();
    let again = conn.resolve_again();
    for pair in sorted {
        match get(cache, &pair.0) {
            Some(Value::Str(_)) => {}
            Some(Value::Object(entry))
                if now - number(get(entry, "at")) < again
                    && (get(entry, "status").and_then(Value::as_str) != Some("other_name")
                        || number(get(entry, "rule")) as i64 == NAME_RULE) =>
            {
                not_yet.push(pair);
            }
            _ => todo.push(pair),
        }
    }
    // A request costs the same however full it is: the misses that are not due yet ride along in the room left,
    // so they all fall due together again instead of one request each.
    if !todo.is_empty() {
        let room = todo.len().next_multiple_of(RESOLVE_MAX) - todo.len();
        todo.extend(not_yet.into_iter().take(room));
    }
    for chunk in todo.chunks(RESOLVE_MAX) {
        let body = Value::Object(vec![
            ("kind".into(), Value::str(kind)),
            ("refs".into(), Value::Array(chunk.iter().map(|(_, r)| r.clone()).collect())),
        ]);
        let answer = conn.request("POST", "/catalog/resolve", Some(&body), &[], None)?;
        for result in list(&answer, "results") {
            let Some(Value::Int(index)) = result.get("index") else { continue };
            let Some((key, asked)) = index.parse::<usize>().ok().and_then(|i| chunk.get(i)) else { continue };
            let status = result.get("status").and_then(Value::as_str);
            let guid = guid_of(result.get("ref")).filter(|_| kind == "BLUEPRINT");
            if status == Some("resolved")
                && let Some(guid) = guid
            {
                guids.push(guid.to_string());
            }
            let bt = guid.or_else(|| {
                result.get("ref").and_then(|r| r.get("bt")).and_then(Value::as_str).filter(|b| !b.is_empty())
            });
            // A ship type counts only when both names mean the same type: `scRecord` goes before the name over
            // there and may give a variant. Anything else is left to the member.
            if kind == "SHIP_TYPE" && status == Some("resolved") && !same_name(asked, result.get("ref")) {
                let entry = vec![
                    ("status".into(), Value::str("other_name")),
                    ("at".into(), Value::Float(now)),
                    ("rule".into(), Value::int(NAME_RULE)),
                ];
                map_set(cache, key, Value::Object(entry));
                continue;
            }
            if result.get("ref").and_then(|r| r.get("holdable")) == Some(&Value::Bool(false)) {
                closed.push(key.clone());
            }
            let concept = result.get("ref").is_some_and(crate::basetool::ship_sync::concept_type);
            typed.push((key.clone(), concept));
            let entry = match (status, bt) {
                (Some("resolved"), Some(bt)) => Value::str(bt),
                _ => Value::Object(vec![
                    ("status".into(), status.map_or(Value::Null, Value::str)),
                    ("at".into(), Value::Float(now)),
                ]),
            };
            map_set(cache, key, entry);
        }
    }
    Ok(cache.iter().filter_map(|(k, v)| v.as_str().map(|bt| (k.clone(), bt.to_string()))).collect())
}

/// What `catalog/resolve` said to one reference.
#[derive(Clone, Debug, PartialEq)]
pub enum Resolved {
    /// The id and the name of the entry.
    Found { bt: String, name: String },
    /// `unmatched`, `ambiguous` or anything else, as said.
    Not(String),
}

/// Asks `catalog/resolve` for a few references, without a cache (at most [`RESOLVE_MAX`]); one answer per
/// reference, in order.
pub fn resolve_now(conn: &Connection, kind: &str, refs: &[Value]) -> Result<Vec<Resolved>, ApiError> {
    let refs = &refs[..refs.len().min(RESOLVE_MAX)];
    let mut out = vec![Resolved::Not(String::new()); refs.len()];
    if refs.is_empty() {
        return Ok(out);
    }
    let body = Value::Object(vec![("kind".into(), Value::str(kind)), ("refs".into(), Value::Array(refs.to_vec()))]);
    let answer = conn.request("POST", "/catalog/resolve", Some(&body), &[], None)?;
    for result in list(&answer, "results") {
        let Some(Value::Int(index)) = result.get("index") else { continue };
        let Some(slot) = index.parse::<usize>().ok().and_then(|i| out.get_mut(i)) else { continue };
        let status = result.get("status").and_then(Value::as_str).unwrap_or_default();
        let found = result.get("ref");
        let bt = found.and_then(|r| r.get("bt")).and_then(Value::as_str).filter(|b| !b.is_empty());
        *slot = match (status, bt) {
            ("resolved", Some(bt)) => Resolved::Found {
                bt: bt.to_string(),
                name: found.and_then(|r| r.get("name")).and_then(Value::as_str).unwrap_or_default().to_string(),
            },
            _ => Resolved::Not(status.to_string()),
        };
    }
    Ok(out)
}

/// Whether the catalog confirms that `old` was folded into `new`: it resolves `old` to `new`, or it no longer
/// knows `old` at all (`unmatched`). Anything else (still itself, another entry, no answer) is no merge.
///
/// `pairs` are `(old, new)`; one answer per pair, all asked in as few requests as they fit into.
pub fn confirms_merges(conn: &Connection, kind: &str, pairs: &[(&str, &str)]) -> Result<Vec<bool>, ApiError> {
    let ids: Vec<&str> = pairs.iter().map(|(old, _)| *old).collect();
    let answers = resolve_ids(conn, kind, &ids)?;
    Ok(pairs
        .iter()
        .zip(answers)
        .map(|((_, new), answer)| match answer {
            Resolved::Found { bt, .. } => bt == *new,
            Resolved::Not(status) => status == "unmatched",
        })
        .collect())
}

/// [`resolve_now`] for Basetool ids, however many: one answer per id, in order.
pub fn resolve_ids(conn: &Connection, kind: &str, ids: &[&str]) -> Result<Vec<Resolved>, ApiError> {
    let mut out = Vec::with_capacity(ids.len());
    for chunk in ids.chunks(RESOLVE_MAX) {
        let refs: Vec<Value> = chunk.iter().map(|id| Value::Object(vec![("bt".into(), Value::str(*id))])).collect();
        out.extend(resolve_now(conn, kind, &refs)?);
    }
    Ok(out)
}

/// Whether `error` is a catalog route turning the token away for a right it lacks.
pub fn catalog_refused(error: &ApiError) -> bool {
    error.code == "SCOPE_MISSING" && error.path.contains("/catalog/")
}

/// Whether `error` is the daily limit of `catalog/resolve`: it lasts until the next day.
pub fn catalog_quota(error: &ApiError) -> bool {
    error.code == "QUOTA_EXCEEDED" && error.path == "POST /catalog/resolve"
}

/// The storage locations of the Basetool, the only ones bookings may name:
/// lower-case name → `{name, uex}`.
#[derive(Clone, Debug, Default)]
pub struct Locations {
    pub at: f64,
    pub places: Map,
}

impl Locations {
    pub fn get(&mut self, conn: &Connection, now: f64) -> Result<&Map, ApiError> {
        if now - self.at > LOCATIONS_AGAIN || self.places.is_empty() {
            let answer = conn.request("GET", "/catalog/locations", None, &[], None)?;
            let mut places = Map::new();
            for item in list(&answer, "items") {
                let Some(name) = item.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()) else { continue };
                let kept: Map = ["name", "uex"]
                    .iter()
                    .filter_map(|k| item.get(k).filter(|v| truthy(v)).map(|v| ((*k).to_string(), v.clone())))
                    .collect();
                map_set(&mut places, &crate::text::py_strip(name).to_lowercase(), Value::Object(kept));
            }
            self.places = places;
            self.at = now;
        }
        Ok(&self.places)
    }
}

/// What became of a change set.
#[derive(Clone, Debug, PartialEq)]
pub enum Sent {
    /// Taken; the answer with `applied`, `results` …
    Answer(Map),
    /// Held until the member confirms it in the browser; nothing written.
    Held { confirm_url: Option<String>, error: ApiError },
    /// The write guard of a test (`VERSEKIT_BASETOOL_WRITE_MAX`) kept it back: nothing went out, and unlike
    /// [`Sent::Held`] nothing is remembered, so it goes as soon as the guard allows it.
    Guarded(ApiError),
}

/// One change set with a fresh `Idempotency-Key`.
pub fn send_change_set(conn: &Connection, config: &Config, route: &str, body: &Value) -> Result<Sent, ApiError> {
    send_change_set_with(conn, config, route, body, &new_idempotency_key())
}

/// One change set under `key`: a set sent again after a lost answer under the key it first went with is not
/// applied twice.
pub fn send_change_set_with(
    conn: &Connection,
    config: &Config,
    route: &str,
    body: &Value,
    key: &str,
) -> Result<Sent, ApiError> {
    match conn.request("POST", route, Some(body), &[], Some(key)) {
        Ok(answer) => Ok(Sent::Answer(answer)),
        Err(error) if error.code == MASS_CHANGE => {
            Ok(Sent::Held { confirm_url: hold::confirm_address(config, &error), error })
        }
        Err(error) if error.code == crate::testmode::WRITE_GUARD => Ok(Sent::Guarded(error)),
        Err(error) => Err(error),
    }
}
