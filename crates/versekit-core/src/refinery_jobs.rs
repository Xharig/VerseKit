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

//! Running refinery jobs with their end time (`refinery_jobs.py`), as far as
//! the overlay needs them: which jobs are over now, each reported exactly
//! once, also across restarts.
//!
//! The game writes nothing about a job into the log. The end time comes from
//! the scan of the terminal (the rest time of the card plus the moment of the
//! scan) and is kept in `raffinerie-auftraege.json`:
//! `{"version": 1, "auftraege": [{"materials": [..], "total": "..", "ends": 1.5e9}]}`.
//! A job is reported once it is over and does not carry `notified` yet.
//!
//! Beyond that a job may carry what the Basetool sync needs, all of it optional and kept when the job is read
//! again: the refinery read at the top of the terminal ([`PLACE`]), the yield lines of the card ([`GOODS`]), the
//! own key of the order over there ([`KEY`]), the id of an order taken over from the Basetool ([`ORDER`]) and
//! when the yield was booked into the own stock ([`PICKED_UP`]).

use crate::jsonio::{self, Map, Newline, Value, map_set};
use crate::language::{Lang, current, tf};
use crate::paths::Paths;

pub const FILE: &str = "raffinerie-auftraege.json";

/// The refinery the job runs at, as the list of places writes it.
pub const PLACE: &str = "ort";
/// The yield lines: `[{"material", "qualitaet", "menge"}]`, the amount in cSCU (100 to the SCU).
pub const GOODS: &str = "gueter";
/// The own key of the order in the Basetool (`clientKey`).
pub const KEY: &str = "schluessel";
/// The id of an order that came from the Basetool (created in the web or by another installation).
pub const ORDER: &str = "basetool";
/// When the yield was booked into the own stock (seconds since 1970): the order is picked up.
pub const PICKED_UP: &str = "abgeholt";

/// When the job was read for the first time while running (seconds since 1970): how far it has come.
pub const STARTED: &str = "seit";

/// The fields a new reading of a job never brings and that stay with it.
const KEPT: [&str; 5] = [PLACE, GOODS, KEY, ORDER, PICKED_UP];

/// How far a running job has come, from 0 to 1; none where it does not tell when it began.
pub fn progress(job: &Map, now: f64) -> Option<f32> {
    let since = job.iter().find(|(k, _)| k == STARTED).and_then(|(_, v)| number(v))?;
    let ends = ends_of(job);
    (ends.is_finite() && ends > since).then(|| ((now - since) / (ends - since)).clamp(0.0, 1.0) as f32)
}

/// One yield line of a job.
#[derive(Clone, Debug, PartialEq)]
pub struct Good {
    pub material: String,
    pub quality: i64,
    /// cSCU, 100 to the SCU.
    pub amount: i64,
}

/// The yield lines of the card text (`Material Quality Amount [cSCU|SCU]` per line); lines that do not read so
/// are left out. An amount without unit is cSCU, as the terminal shows it.
pub fn goods_of_text(text: &str) -> Vec<Good> {
    let mut out: Vec<Good> = Vec::new();
    for line in text.lines() {
        let mut parts: Vec<&str> = line.split_whitespace().collect();
        let mut factor = 1.0;
        match parts.last().map(|p| p.to_lowercase()) {
            Some(unit) if unit == "cscu" => {
                parts.pop();
            }
            Some(unit) if unit == "scu" => {
                parts.pop();
                factor = 100.0;
            }
            _ => {}
        }
        if parts.len() < 3 {
            continue;
        }
        let number = |text: &str| text.replace(',', ".").parse::<f64>().ok().filter(|x| x.is_finite());
        let (Some(quality), Some(amount)) = (number(parts[parts.len() - 2]), number(parts[parts.len() - 1])) else {
            continue;
        };
        let amount = (amount * factor).round() as i64;
        let quality = quality.trunc() as i64;
        if amount <= 0 || !(0..=1000).contains(&quality) {
            continue;
        }
        let good = Good { material: parts[..parts.len() - 2].join(" "), quality, amount };
        if !out.contains(&good) {
            out.push(good);
        }
    }
    out
}

fn goods_value(goods: &[Good]) -> Value {
    Value::Array(
        goods
            .iter()
            .map(|g| {
                Value::Object(vec![
                    ("material".into(), Value::str(&g.material)),
                    ("qualitaet".into(), Value::int(g.quality)),
                    ("menge".into(), Value::int(g.amount)),
                ])
            })
            .collect(),
    )
}

/// The yield lines a job carries.
pub fn goods(job: &Map) -> Vec<Good> {
    let Some((_, Value::Array(items))) = job.iter().find(|(k, _)| k == GOODS) else { return Vec::new() };
    items
        .iter()
        .filter_map(|item| {
            let material = item.get("material").and_then(Value::as_str).filter(|m| !m.is_empty())?;
            let whole = |key: &str| item.get(key).and_then(number).map(|x| x as i64);
            Some(Good { material: material.to_string(), quality: whole("qualitaet")?, amount: whole("menge")? })
        })
        .collect()
}

/// A text field of a job, empty when it has none.
pub fn text(job: &Map, key: &str) -> String {
    job.iter().find(|(k, _)| k == key).and_then(|(_, v)| v.as_str()).unwrap_or_default().to_string()
}

/// When the job ends (seconds since 1970); infinity without a readable end.
pub fn ends(job: &Map) -> f64 {
    ends_of(job)
}

/// Whether the yield of a job was booked into the own stock.
pub fn picked_up(job: &Map) -> bool {
    job.iter().any(|(k, v)| k == PICKED_UP && number(v).is_some())
}

/// A number as Python counts one for `isinstance(x, (int, float))`.
fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Bool(b) => Some(f64::from(u8::from(*b))),
        Value::Int(text) => text.parse().ok(),
        Value::Float(x) => Some(*x),
        _ => None,
    }
}

/// All kept jobs: objects with a number as `ends`; jobs that are one (see [`join_doubles`]) come as one.
pub fn load(paths: &Paths) -> Vec<Map> {
    let Ok(Value::Object(data)) = jsonio::read_json(&paths.app_file(FILE)) else { return Vec::new() };
    match data.iter().find(|(k, _)| k == "auftraege") {
        Some((_, Value::Array(jobs))) => join_doubles(
            jobs.iter()
                .filter_map(|j| match j {
                    Value::Object(map) if map.iter().any(|(k, v)| k == "ends" && number(v).is_some()) => {
                        Some(map.clone())
                    }
                    _ => None,
                })
                .collect(),
            crate::export::now_unix() as f64,
        ),
        _ => Vec::new(),
    }
}

/// Jobs that are done at `now`, share their materials (in any order, without case) and their place (or have none
/// on one side) are one job read twice (22.11.2026: a wrong sum, then the right one, both booked): the newer one
/// (the later end) wins and keeps the pickup, the key and the place of the older one when it has none of its own.
/// Running jobs are never joined.
pub fn join_doubles(jobs: Vec<Map>, now: f64) -> Vec<Map> {
    let sorted = |job: &Map| {
        let materials = job.iter().find(|(k, _)| k == "materials").map(|(_, v)| v);
        let mut list = key_of(materials, None).0;
        list.sort();
        list
    };
    let mut kept: Vec<Map> = Vec::new();
    for job in jobs {
        let (materials, place) = (sorted(&job), text(&job, PLACE));
        let twin = if materials.is_empty() || ends_of(&job) > now {
            None
        } else {
            kept.iter().position(|known| {
                let there = text(known, PLACE);
                ends_of(known) <= now
                    && sorted(known) == materials
                    && (there.is_empty() || place.is_empty() || there.eq_ignore_ascii_case(&place))
            })
        };
        let Some(i) = twin else {
            kept.push(job);
            continue;
        };
        let (mut winner, loser) =
            if ends_of(&job) >= ends_of(&kept[i]) { (job, kept[i].clone()) } else { (kept[i].clone(), job) };
        for field in [PICKED_UP, KEY, PLACE] {
            if !winner.iter().any(|(k, _)| k == field)
                && let Some((_, value)) = loser.iter().find(|(k, _)| k == field)
            {
                winner.push((field.to_string(), value.clone()));
            }
        }
        kept[i] = winner;
    }
    kept
}

fn save(paths: &Paths, jobs: &[Map]) -> bool {
    let data = Value::Object(vec![
        ("version".into(), Value::int(1)),
        ("auftraege".into(), Value::Array(jobs.iter().cloned().map(Value::Object).collect())),
    ]);
    let path = paths.app_file(FILE);
    match jsonio::write_text_atomic(&path, &jsonio::dumps(&data, Some(1), false), Newline::Native) {
        Ok(()) => {
            // A new reading or a pickup: the refinery sync follows soon (its own writes do not count).
            crate::basetool::sync::store_saved(&path);
            true
        }
        Err(e) => {
            crate::errors::record("refinery_jobs.save", &e);
            false
        }
    }
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Int(n)) => n != "0",
        Some(Value::Float(x)) => *x != 0.0,
        Some(Value::Str(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

/// Done jobs fall out of the list after this many seconds.
pub const KEEP_DONE_SEC: f64 = 24.0 * 3600.0;

/// Two readings whose ends lie at most this far apart and that share two materials are one job, read before and
/// after scrolling its list (the terminal gives the time left in minutes).
pub const SAME_JOB_SEC: f64 = 120.0;

/// `_key`: a job is known by its materials (without case) and its sum.
fn key_of(materials: Option<&Value>, total: Option<&Value>) -> (Vec<String>, Value) {
    let materials = match materials {
        Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).map(str::to_lowercase).collect(),
        _ => Vec::new(),
    };
    let total = match total {
        Some(value) if truthy(Some(value)) => value.clone(),
        _ => Value::str(""),
    };
    (materials, total)
}

/// The kept job that is the one of a reading with the materials `materials` (lower case) at `place` without
/// looking at the sum: the same materials (in any order), at no other place. With `ends` (a running card) it must
/// end within [`SAME_JOB_SEC`] of it and not be picked up (a running job of the same materials is a new one);
/// without (a done card) the one whose end lies nearest to `now`, a picked up one (its yield is booked, the card
/// stays at the terminal until fetched) only when no other fits.
fn same_materials(
    by_key: &[((Vec<String>, Value), Map)],
    materials: &[String],
    place: &str,
    ends: Option<f64>,
    now: f64,
) -> Option<usize> {
    let sorted = |list: &[String]| {
        let mut list = list.to_vec();
        list.sort();
        list
    };
    let wanted = sorted(materials);
    if wanted.is_empty() {
        return None;
    }
    by_key
        .iter()
        .enumerate()
        .filter(|(_, (key, job))| {
            let there = text(job, PLACE);
            sorted(&key.0) == wanted
                && (ends.is_none() || !picked_up(job))
                && (there.is_empty() || place.is_empty() || there.eq_ignore_ascii_case(place))
                && ends.is_none_or(|ends| (ends_of(job) - ends).abs() <= SAME_JOB_SEC)
        })
        .min_by(|(_, (_, a)), (_, (_, b))| {
            let at = ends.unwrap_or(now);
            picked_up(a).cmp(&picked_up(b)).then_with(|| (ends_of(a) - at).abs().total_cmp(&(ends_of(b) - at).abs()))
        })
        .map(|(i, _)| i)
}

fn ends_of(job: &Map) -> f64 {
    job.iter().find(|(k, _)| k == "ends").and_then(|(_, v)| number(v)).unwrap_or(f64::INFINITY)
}

/// `merge`: kept jobs and a scan made into one, without the disk. Running jobs with a time left read get
/// `ends = now + time left`, jobs read as done `ends = now` (when they were known already) and `notified`: who sees
/// it done at the terminal needs no message any more. What is done longer than [`KEEP_DONE_SEC`] falls out.
pub fn merge(stored: &[Map], scanned: &[crate::refinery_scan::ScannedJob], now: f64) -> Vec<Map> {
    use crate::refinery_scan::State;
    let get = |job: &Map, key: &str| job.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone());
    let mut by_key: Vec<((Vec<String>, Value), Map)> = Vec::new();
    let slot = |by_key: &[((Vec<String>, Value), Map)], key: &(Vec<String>, Value)| {
        by_key.iter().position(|(k, _)| k.0 == key.0 && jsonio::py_eq_value(&k.1, &key.1))
    };
    for job in stored {
        let key = key_of(get(job, "materials").as_ref(), get(job, "total").as_ref());
        match slot(&by_key, &key) {
            Some(i) => by_key[i].1 = job.clone(),
            None => by_key.push((key, job.clone())),
        }
    }
    for job in scanned {
        let materials = Value::Array(job.materials.iter().map(|m| Value::str(m.clone())).collect());
        let key = key_of(Some(&materials), Some(&Value::str(job.total.clone())));
        if key.0.is_empty() {
            continue;
        }
        let place = crate::text::py_strip(&job.station).to_string();
        // The sum is shown, not a part of the job: it grows while the job runs. The same job is the one with the
        // same materials and sum, else the one with the same materials at the same place that ends with it.
        let found = slot(&by_key, &key)
            .or_else(|| same_materials(&by_key, &key.0, &place, job.remaining.map(|r| now + r as f64), now));
        match (job.remaining, job.state) {
            (Some(remaining), state) if state != State::Done => {
                let ends = now + remaining as f64;
                // The same job read again after scrolling: it ends at the same time and shares at least two
                // materials (a list long enough to scroll holds several). Its materials are joined, its sum is the
                // newer one.
                let scrolled = found.is_none().then(|| {
                    by_key.iter().position(|(k, known)| {
                        let shared = k.0.iter().filter(|m| key.0.contains(m)).count();
                        (ends_of(known) - ends).abs() <= SAME_JOB_SEC && shared >= 2
                    })
                });
                let mut all = job.materials.clone();
                if let Some(Some(i)) = scrolled
                    && let Some(Value::Array(known)) = get(&by_key[i].1, "materials")
                {
                    let before: Vec<String> = known.iter().filter_map(Value::as_str).map(str::to_string).collect();
                    all = before.clone();
                    all.extend(
                        job.materials.iter().filter(|m| !before.iter().any(|b| b.eq_ignore_ascii_case(m))).cloned(),
                    );
                }
                let materials = Value::Array(all.iter().map(|m| Value::str(m.clone())).collect());
                let key = key_of(Some(&materials), Some(&Value::str(job.total.clone())));
                let known = found.or(scrolled.flatten());
                // What the sync needs: the place and the lines read now, joined to those of the job read before,
                // and what the job carried for the Basetool. A reading without place or lines adds no field.
                let before = known.map(|i| by_key[i].1.clone()).unwrap_or_default();
                let mut entry = vec![
                    ("materials".to_string(), materials.clone()),
                    ("total".to_string(), Value::str(job.total.clone())),
                ];
                // A job seen for the first time began now; a job kept from an older version has no start.
                let since = match known {
                    Some(_) => get(&before, STARTED),
                    None => Some(Value::Float(now)),
                };
                entry.extend(since.map(|since| (STARTED.to_string(), since)));
                entry.push(("ends".to_string(), Value::Float(ends)));
                let mut lines = goods(&before);
                for good in goods_of_text(&job.text) {
                    if !lines.contains(&good) {
                        lines.push(good);
                    }
                }
                if !lines.is_empty() {
                    entry.push((GOODS.to_string(), goods_value(&lines)));
                }
                if !place.is_empty() {
                    entry.push((PLACE.to_string(), Value::str(place)));
                }
                for field in KEPT {
                    if !entry.iter().any(|(k, _)| k == field)
                        && let Some((_, value)) = before.iter().find(|(k, _)| k == field)
                    {
                        entry.push((field.to_string(), value.clone()));
                    }
                }
                match known {
                    Some(i) => by_key[i] = (key, entry),
                    None => by_key.push((key, entry)),
                }
            }
            (_, State::Done) => match found {
                Some(i) => {
                    let known = &mut by_key[i].1;
                    if now < ends_of(known) {
                        map_set(known, "ends", Value::Float(now));
                    }
                    map_set(known, "notified", Value::Bool(true));
                    if truthy(Some(&Value::str(job.total.clone()))) {
                        map_set(known, "total", Value::str(job.total.clone()));
                    }
                }
                // A card first read when it is done (never seen running): kept as a job that is over, with its
                // lines and place, so the pickup and the sync find it.
                None => {
                    let mut entry = vec![
                        (
                            "materials".to_string(),
                            Value::Array(job.materials.iter().map(|m| Value::str(m.clone())).collect()),
                        ),
                        ("total".to_string(), Value::str(job.total.clone())),
                        ("ends".to_string(), Value::Float(now)),
                        ("notified".to_string(), Value::Bool(true)),
                    ];
                    let lines = goods_of_text(&job.text);
                    if !lines.is_empty() {
                        entry.push((GOODS.to_string(), goods_value(&lines)));
                    }
                    if !place.is_empty() {
                        entry.push((PLACE.to_string(), Value::str(place)));
                    }
                    by_key.push((key, entry));
                }
            },
            _ => {}
        }
    }
    let mut kept: Vec<Map> =
        by_key.into_iter().map(|(_, job)| job).filter(|job| now - ends_of(job) <= KEEP_DONE_SEC).collect();
    kept.sort_by(|a, b| ends_of(a).total_cmp(&ends_of(b)));
    kept
}

/// `remember`: take a scan over and keep it. Gives the new list; a scan without a time left and without a job
/// done changes nothing.
pub fn remember(paths: &Paths, scanned: &[crate::refinery_scan::ScannedJob], now: f64) -> Vec<Map> {
    use crate::refinery_scan::State;
    if !scanned.iter().any(|j| j.remaining.is_some() || j.state == State::Done) {
        return load(paths);
    }
    // Read, merged and written under the lock of the saves: the watcher reports due jobs from the same file.
    let _saves = jsonio::lock_saves();
    let jobs = merge(&load(paths), scanned, now);
    save(paths, &jobs);
    jobs
}

/// `(due, all)`: due are the jobs that are over and not yet `notified`; in
/// `all` they carry `notified: true` afterwards. No disk.
pub fn due(stored: &[Map], now: f64) -> (Vec<Map>, Vec<Map>) {
    let (mut found, mut jobs) = (Vec::new(), Vec::new());
    for job in stored {
        let mut job = job.clone();
        let ends = job.iter().find(|(k, _)| k == "ends").and_then(|(_, v)| number(v)).unwrap_or(f64::INFINITY);
        if ends <= now && !truthy(job.iter().find(|(k, _)| k == "notified").map(|(_, v)| v)) {
            map_set(&mut job, "notified", Value::Bool(true));
            found.push(job.clone());
        }
        jobs.push(job);
    }
    (found, jobs)
}

/// The jobs that became over since the last call, each exactly once, also
/// across a restart.
pub fn announce_due(paths: &Paths, now: f64) -> Vec<Map> {
    // Read, changed and written under the write lock: the main window writes the same file.
    let _lock = crate::jsonio::lock_saves();
    let (found, jobs) = due(&load(paths), now);
    if !found.is_empty() {
        save(paths, &jobs);
    }
    found
}

/// Changes the kept jobs under the write lock; `change` says whether it changed anything, and only then the file is
/// written. False when the write failed.
pub fn update(paths: &Paths, change: impl FnOnce(&mut Vec<Map>) -> bool) -> bool {
    let _lock = crate::jsonio::lock_saves();
    let mut jobs = load(paths);
    if !change(&mut jobs) {
        return true;
    }
    save(paths, &jobs)
}

/// The job whose yield was just booked into the own stock, by the materials booked: the one not yet picked up
/// that shares the most of its materials with them (without case), at least half of its own; of equal ones the one
/// with the larger part of its own booked, then the one that ended first. `None` when no job fits.
pub fn booked_job(jobs: &[Map], booked: &[String]) -> Option<usize> {
    let booked: Vec<String> = booked.iter().map(|m| m.to_lowercase()).collect();
    let mut best: Option<(usize, usize, f64, f64)> = None;
    for (index, job) in jobs.iter().enumerate() {
        if picked_up(job) {
            continue;
        }
        let Some((_, Value::Array(items))) = job.iter().find(|(k, _)| k == "materials") else { continue };
        let own: Vec<String> = items.iter().filter_map(Value::as_str).map(str::to_lowercase).collect();
        let shared = own.iter().filter(|m| booked.contains(m)).count();
        if own.is_empty() || shared == 0 || shared * 2 < own.len() {
            continue;
        }
        let (end, part) = (ends_of(job), shared as f64 / own.len() as f64);
        let better = match best {
            None => true,
            Some((_, most, larger, first)) => {
                shared > most || (shared == most && (part > larger || (part == larger && end < first)))
            }
        };
        if better {
            best = Some((index, shared, part, end));
        }
    }
    best.map(|(index, ..)| index)
}

/// The job a reading of the terminal stands for: the same materials (without case), not picked up; of several the
/// one with the same sum, else the one that ended first. The sum only decides between jobs: it grows while a job
/// runs, so a reading of the same job may show another one.
pub fn read_job(jobs: &[Map], materials: &[String], total: &str) -> Option<usize> {
    let key = key_of(
        Some(&Value::Array(materials.iter().map(|m| Value::str(m.clone())).collect())),
        Some(&Value::str(total)),
    );
    let own = |job: &Map| {
        let get = |name: &str| job.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone());
        key_of(get("materials").as_ref(), get("total").as_ref())
    };
    let fitting: Vec<usize> = (0..jobs.len()).filter(|&i| !picked_up(&jobs[i]) && own(&jobs[i]).0 == key.0).collect();
    fitting
        .iter()
        .copied()
        .find(|&i| jsonio::py_eq_value(&own(&jobs[i]).1, &key.1))
        .or_else(|| fitting.iter().copied().min_by(|&a, &b| ends_of(&jobs[a]).total_cmp(&ends_of(&jobs[b]))))
}

/// Whether a reading holds nothing new: every job of it with materials stands already in `stored` (the same
/// materials, not picked up, as [`read_job`] finds it). A reading without any job with materials is not.
pub fn all_known(stored: &[Map], scanned: &[crate::refinery_scan::ScannedJob]) -> bool {
    let read: Vec<_> = scanned.iter().filter(|job| !job.materials.is_empty()).collect();
    !read.is_empty() && read.iter().all(|job| read_job(stored, &job.materials, &job.total).is_some())
}

/// The yield of a job was booked into the own stock: the job is picked up (and needs no message any more). `read`
/// names the reading the field was filled from (materials and sum): that job counts first; without one, or when
/// it is gone, the job is found by the materials booked. Gives whether a job was found. The stock itself is booked
/// by the caller; the Basetool sync only closes the order.
pub fn mark_picked_up(paths: &Paths, booked: &[String], read: Option<(&[String], &str)>, now: f64) -> bool {
    let mut found = false;
    update(paths, |jobs| {
        let by_reading = read.and_then(|(materials, total)| read_job(jobs, materials, total));
        let Some(index) = by_reading.or_else(|| booked_job(jobs, booked)) else { return false };
        map_set(&mut jobs[index], PICKED_UP, Value::Float(now));
        map_set(&mut jobs[index], "notified", Value::Bool(true));
        found = true;
        true
    });
    found
}

/// The label of a job: the first materials and the sum (`refinery_scan.job_label`).
pub fn job_label(job: &Map, most: usize) -> String {
    let get = |key: &str| job.iter().find(|(k, _)| k == key).map(|(_, v)| v);
    let mut seen: Vec<&str> = Vec::new();
    if let Some(Value::Array(items)) = get("materials") {
        for name in items.iter().filter_map(Value::as_str) {
            if !seen.contains(&name) {
                seen.push(name);
            }
        }
    }
    let mut names = if seen.is_empty() { "?".to_string() } else { seen[..most.min(seen.len())].join(", ") };
    if seen.len() > most {
        names.push_str(" …");
    }
    if let Some(Value::Str(total)) = get("total").filter(|v| truthy(Some(v))) {
        let total = if current() == Lang::De { total.replace('.', ",") } else { total.clone() };
        names = tf("s_rf_auftrag_summe", &[("0", names.into()), ("1", total.into())]);
    }
    match get("state").and_then(Value::as_str) {
        Some("fertig") => tf("s_rf_auftrag_fertig", &[("0", names.into())]),
        Some("laeuft") => tf("s_rf_auftrag_laeuft", &[("0", names.into())]),
        _ => names,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(text: &str) -> Map {
        match jsonio::loads(text).expect("Beispiel") {
            Value::Object(map) => map,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_job_is_due_once_when_its_time_has_come() {
        let stored = [job(r#"{"materials": ["Gold"], "total": "12.5", "ends": 100.0}"#), job(r#"{"ends": 300}"#)];
        let (found, all) = due(&stored, 150.0);
        assert_eq!(found.len(), 1);
        assert!(all[0].iter().any(|(k, v)| k == "notified" && *v == Value::Bool(true)));
        assert!(!all[1].iter().any(|(k, _)| k == "notified"));
        // The second time nothing is due any more.
        assert!(due(&all, 150.0).0.is_empty());
    }

    fn scanned(
        materials: &[&str],
        total: &str,
        state: crate::refinery_scan::State,
        remaining: Option<i64>,
    ) -> crate::refinery_scan::ScannedJob {
        crate::refinery_scan::ScannedJob {
            text: String::new(),
            unsure: Vec::new(),
            materials: materials.iter().map(|m| m.to_string()).collect(),
            total: total.into(),
            state,
            remaining,
            cells: Vec::new(),
            station: String::new(),
            covered: false,
        }
    }

    fn ends(job: &Map) -> f64 {
        super::ends_of(job)
    }

    #[test]
    fn a_job_read_before_and_after_scrolling_is_one_job_and_two_jobs_stay_two() {
        use crate::refinery_scan::State;
        let now = 1_000_000.0;
        let first =
            merge(&[], &[scanned(&["Iron", "Quantainium", "Laranite"], "3.63", State::Running, Some(19_800))], now);
        // Scrolled a minute later: one more material, a newer sum, the time left a minute less.
        let both = merge(
            &first,
            &[scanned(&["Iron", "Quantainium", "Laranite", "Tungsten"], "4.96", State::Running, Some(19_740))],
            now + 30.0,
        );
        assert_eq!(both.len(), 1, "{both:?}");
        let materials = both[0].iter().find(|(k, _)| k == "materials").map(|(_, v)| v.clone());
        assert_eq!(
            materials,
            Some(Value::Array(["Iron", "Quantainium", "Laranite", "Tungsten"].map(Value::str).to_vec()))
        );
        // A second job that ends at the same time with one material in common stays a job of its own.
        let other = merge(&both, &[scanned(&["Iron", "Gold"], "2.00", State::Running, Some(19_740))], now + 30.0);
        assert_eq!(other.len(), 2);
    }

    /// Levski, 22.11.2026: the sum under a running card grows while it runs (122, later 230 cSCU). The sum is shown,
    /// not a part of what makes the job: a job of one material read again with a larger sum stays one job, and the
    /// card read as done marks it done.
    #[test]
    fn a_growing_sum_keeps_the_job_and_the_done_card_finds_it() {
        use crate::refinery_scan::State;
        let now = 1_000_000.0;
        let first = merge(&[], &[scanned(&["Gold"], "1.22", State::Running, Some(600))], now);
        let grown = merge(&first, &[scanned(&["Gold"], "2.30", State::Running, Some(540))], now + 60.0);
        assert_eq!(grown.len(), 1, "{grown:?}");
        assert_eq!(text(&grown[0], "total"), "2.30", "the newest sum is shown");
        let done = merge(&grown, &[scanned(&["Gold"], "230", State::Done, None)], now + 700.0);
        assert_eq!(done.len(), 1, "{done:?}");
        assert!(done[0].iter().any(|(k, v)| k == "notified" && *v == Value::Bool(true)), "{done:?}");
        // Known with another sum: still this job.
        assert!(all_known(&grown, &[scanned(&["gold"], "1.80", State::Running, Some(500))]));
        let names = vec!["Gold".to_string()];
        assert_eq!(read_job(&grown, &names, "230"), Some(0));
        // A job of the same material that ends far apart is another one.
        let later = merge(&grown, &[scanned(&["Gold"], "0.40", State::Running, Some(9000))], now + 60.0);
        assert_eq!(later.len(), 2);
    }

    /// How far a job has come is counted from its first reading; reading it again keeps that start, and a job
    /// kept without one says nothing.
    #[test]
    fn a_job_keeps_the_start_of_its_first_reading() {
        use crate::refinery_scan::State;
        let running = |left| scanned(&["Gold"], "1", State::Running, Some(left));
        let first = merge(&[], &[running(100)], 1_000.0);
        let again = merge(&first, &[running(60)], 1_040.0);
        assert_eq!(progress(&again[0], 1_050.0), Some(0.5), "{again:?}");
        let old = [job(r#"{"materials": ["Gold"], "total": "1", "ends": 1100.0}"#)];
        assert_eq!(progress(&merge(&old, &[running(60)], 1_040.0)[0], 1_050.0), None);
    }

    /// Levski, 22.11.2026: the first reading (122) was booked, the card read again (230): the same job, not a second.
    #[test]
    fn a_done_card_read_again_belongs_to_the_booked_job_and_a_running_one_stays_new() {
        use crate::refinery_scan::State;
        let now = 1_795_380_000.0;
        let stored =
            [job(r#"{"materials": ["Bexalite", "Bexalite", "Gold", "Borase"], "total": "122", "ends": 1795330508.8,
                "ort": "Levski", "abgeholt": 1795330036.0, "notified": true}"#)];
        let mut done = scanned(&["Bexalite", "Bexalite", "Gold", "Borase"], "230", State::Done, None);
        done.station = "Levski".into();
        let jobs = merge(&stored, &[done.clone()], now);
        assert_eq!(jobs.len(), 1, "{jobs:?}");
        assert_eq!(text(&jobs[0], "total"), "230", "the new reading");
        assert!(picked_up(&jobs[0]), "still booked");
        // Another place is another job.
        done.station = "Port Tressler".into();
        assert_eq!(merge(&stored, &[done], now).len(), 2);
        // A job still running with the same materials is a job of its own.
        let running = scanned(&["Bexalite", "Bexalite", "Gold", "Borase"], "230", State::Running, Some(600));
        assert_eq!(merge(&stored, &[running], now).len(), 2);
    }

    #[test]
    fn doubles_of_done_jobs_in_the_saved_data_become_one_and_the_newer_wins() {
        let now = 1_795_380_000.0;
        let first =
            job(r#"{"materials": ["Bexalite", "Bexalite", "Gold", "Borase"], "total": "122", "ends": 1795330508.8,
                "ort": "Levski", "abgeholt": 1795330036.0}"#);
        let second =
            job(r#"{"materials": ["Borase", "Gold", "bexalite", "Bexalite"], "total": "230", "ends": 1795379273.7,
                "ort": "Levski", "schluessel": "vk-rf-6ec1", "abgeholt": 1795379466.0}"#);
        for jobs in [vec![first.clone(), second.clone()], vec![second.clone(), first.clone()]] {
            let one = join_doubles(jobs, now);
            assert_eq!(one.len(), 1, "{one:?}");
            assert_eq!(text(&one[0], "total"), "230");
            assert_eq!(text(&one[0], KEY), "vk-rf-6ec1");
            assert!(picked_up(&one[0]));
        }
        // Another place, a running job and a job without materials are not joined.
        let mut elsewhere = second.clone();
        map_set(&mut elsewhere, PLACE, Value::str("Port Tressler"));
        assert_eq!(join_doubles(vec![first.clone(), elsewhere], now).len(), 2);
        let mut running = second.clone();
        map_set(&mut running, "ends", Value::Float(now + 60.0));
        assert_eq!(join_doubles(vec![first, running], now).len(), 2);
    }

    /// A card read only when it is done already (never seen running) is kept as a job that is over: the pickup
    /// and the sync find it.
    #[test]
    fn a_card_first_read_as_done_is_kept_as_over() {
        use crate::refinery_scan::State;
        let now = 1_000_000.0;
        let mut done = scanned(&["Bexalite", "Gold", "Borase"], "230", State::Done, None);
        done.text = "Bexalite 302 181 cSCU\nGold 553 10 cSCU\nBorase 584 21 cSCU".into();
        done.station = "Levski".into();
        let jobs = merge(&[], &[done.clone()], now);
        assert_eq!(jobs.len(), 1, "{jobs:?}");
        assert_eq!(ends(&jobs[0]), now);
        assert!(jobs[0].iter().any(|(k, v)| k == "notified" && *v == Value::Bool(true)));
        assert_eq!(text(&jobs[0], PLACE), "Levski");
        assert_eq!(goods(&jobs[0]).len(), 3);
        // Read again a minute later: still one job, its end stays.
        let again = merge(&jobs, &[done], now + 60.0);
        assert_eq!(again.len(), 1);
        assert_eq!(ends(&again[0]), now);
    }

    #[test]
    fn a_scan_sets_the_end_replaces_it_marks_done_and_forgets_after_a_day() {
        use crate::refinery_scan::State;
        let now = 1_000_000.0;
        let jobs = merge(&[], &[scanned(&["Gold", "Iron"], "12.76", State::Running, Some(600))], now);
        assert_eq!(jobs.len(), 1);
        assert_eq!(ends(&jobs[0]), now + 600.0);
        // The same job scanned again: the new time left counts, case does not matter.
        let again = merge(&jobs, &[scanned(&["gold", "IRON"], "12.76", State::Unknown, Some(60))], now + 100.0);
        assert_eq!(again.len(), 1);
        assert_eq!(ends(&again[0]), now + 160.0);
        // Read as done: over now and needs no message any more.
        let done = merge(&again, &[scanned(&["Gold", "Iron"], "12.76", State::Done, None)], now + 120.0);
        assert_eq!(ends(&done[0]), now + 120.0);
        assert!(done[0].iter().any(|(k, v)| k == "notified" && *v == Value::Bool(true)));
        // Without materials: nothing new. A done card never seen running is kept as over (it was dropped before,
        // and the pickup did not find it).
        assert_eq!(merge(&done, &[scanned(&[], "1", State::Running, Some(5))], now).len(), 1);
        assert_eq!(merge(&done, &[scanned(&["Quarz"], "", State::Done, None)], now).len(), 2);
        // A day after its end it falls out; the list stands by the end.
        assert!(merge(&done, &[], now + 120.0 + KEEP_DONE_SEC + 1.0).is_empty());
        let two = merge(
            &[],
            &[scanned(&["A"], "", State::Running, Some(900)), scanned(&["B"], "", State::Running, Some(30))],
            now,
        );
        assert_eq!(two.iter().map(ends).collect::<Vec<_>>(), [now + 30.0, now + 900.0]);
    }

    fn read(materials: &[&str], text: &str, station: &str, remaining: i64) -> crate::refinery_scan::ScannedJob {
        let mut job = scanned(materials, "", crate::refinery_scan::State::Running, Some(remaining));
        job.text = text.into();
        job.station = station.into();
        job
    }

    #[test]
    fn the_lines_and_the_place_of_a_reading_stay_with_the_job_and_join_after_scrolling() {
        let now = 1_000_000.0;
        let first =
            merge(&[], &[read(&["Gold", "Iron"], "Gold 512 1200\nIron 300 4,5 SCU\nkaputt", "CRU-L1", 600)], now);
        assert_eq!(text(&first[0], PLACE), "CRU-L1");
        assert_eq!(
            goods(&first[0]),
            [
                Good { material: "Gold".into(), quality: 512, amount: 1200 },
                Good { material: "Iron".into(), quality: 300, amount: 450 }
            ]
        );
        // The sync wrote its key; a new reading without place or lines keeps all of it.
        let mut keyed = first.clone();
        map_set(&mut keyed[0], KEY, Value::str("vk-rf-1"));
        let again = merge(&keyed, &[read(&["Gold", "Iron"], "", "", 540)], now + 60.0);
        assert_eq!(text(&again[0], KEY), "vk-rf-1");
        assert_eq!(text(&again[0], PLACE), "CRU-L1");
        assert_eq!(goods(&again[0]).len(), 2);
        // Scrolled: one more line joins.
        let more =
            merge(&again, &[read(&["Gold", "Iron", "Tin"], "Iron 300 4,5 SCU\nTin 10 80 cSCU", "", 540)], now + 60.0);
        assert_eq!(more.len(), 1);
        assert_eq!(goods(&more[0]).len(), 3);
        assert_eq!(text(&more[0], KEY), "vk-rf-1");
        // A reading without place and lines adds no field (as 4.12 writes it).
        let bare = merge(&[], &[read(&["Gold"], "", "", 60)], now);
        assert!(bare[0].iter().all(|(k, _)| !KEPT.contains(&k.as_str())), "{bare:?}");
    }

    #[test]
    fn the_booked_materials_find_the_job_they_came_from() {
        let jobs = [
            job(r#"{"materials": ["Gold", "Iron"], "ends": 100}"#),
            job(r#"{"materials": ["Gold", "Iron", "Tin", "Copper"], "ends": 50}"#),
            job(r#"{"materials": ["Quartz"], "ends": 10, "abgeholt": 5}"#),
        ];
        let booked = |names: &[&str]| booked_job(&jobs, &names.iter().map(|n| n.to_string()).collect::<Vec<_>>());
        assert_eq!(booked(&["gold", "IRON"]), Some(0), "both of the first, half of the second");
        assert_eq!(booked(&["Gold", "Iron", "Tin"]), Some(1), "the most shared");
        assert_eq!(booked(&["Quartz"]), None, "picked up already");
        assert_eq!(booked(&["Gold"]), Some(0), "half of the first, a quarter of the second");
        assert_eq!(booked(&["Laranite"]), None);
    }

    #[test]
    fn the_reading_the_field_came_from_names_its_job_before_the_materials_do() {
        let jobs = [
            job(r#"{"materials": ["Gold", "Iron"], "total": "15", "ends": 100}"#),
            job(r#"{"materials": ["Gold", "Iron"], "total": "9", "ends": 50}"#),
        ];
        let names = |list: &[&str]| list.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        assert_eq!(read_job(&jobs, &names(&["gold", "IRON"]), "15"), Some(0));
        assert_eq!(read_job(&jobs, &names(&["Gold", "Iron"]), "9"), Some(1));
        assert_eq!(read_job(&jobs, &names(&["Gold"]), "15"), None);
        // By the materials alone both fit: the one that ended first is taken.
        assert_eq!(booked_job(&jobs, &names(&["Gold", "Iron"])), Some(1));
    }

    #[test]
    fn a_reading_is_known_when_every_job_of_it_stands_in_the_list_already() {
        use crate::refinery_scan::State;
        let stored = [
            job(r#"{"materials": ["Gold", "Iron"], "total": "15", "ends": 100}"#),
            job(r#"{"materials": ["Tin"], "total": "3", "ends": 50, "abgeholt": 40}"#),
        ];
        let running = |materials: &[&str], total: &str| scanned(materials, total, State::Running, Some(60));
        assert!(all_known(&stored, &[running(&["gold", "IRON"], "15")]));
        // Another sum is the same job grown; one more job is new, so is a job picked up already.
        assert!(all_known(&stored, &[running(&["Gold", "Iron"], "16")]));
        assert!(!all_known(&stored, &[running(&["Gold", "Iron"], "15"), running(&["Quartz"], "2")]));
        assert!(!all_known(&stored, &[running(&["Tin"], "3")]));
        // Lines without a material do not count; a reading of nothing is not known.
        assert!(all_known(&stored, &[running(&["Gold", "Iron"], "15"), running(&[], "1")]));
        assert!(!all_known(&stored, &[]));
        assert!(!all_known(&stored, &[running(&[], "1")]));
        assert!(!all_known(&[], &[running(&["Gold"], "1")]));
    }

    #[test]
    fn the_label_names_two_materials_and_the_sum() {
        crate::language::set_thread_language(crate::language::Choice::De);
        let label = job(r#"{"materials": ["Gold", "Gold", "Iron", "Quarz"], "total": "12.5"}"#);
        assert_eq!(job_label(&label, 2), "Gold, Iron … · 12,5 cSCU");
        assert_eq!(job_label(&job(r#"{"materials": []}"#), 2), "?");
        assert_eq!(job_label(&job(r#"{"materials": ["Gold"], "state": "fertig"}"#), 2), "Fertig: Gold");
    }
}
