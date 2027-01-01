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

//! The catalogue against the fields of the stream as the game describes them (`fields.json`, written by
//! `tools/telemetry_fields.py` from `StarCitizen.exe`): every path leads to a field of the kind it is read as, and
//! every field of the stream is read or named here with the reason it is not.

use std::collections::BTreeSet;

use serde_json::Value;

use super::catalog::{ANNUNCIATOR, CATALOG, LAMPS, Source};

/// Fields of the stream no value of the catalogue reads, and why.
const NOT_READ: &[(&str, &str)] = &[
    ("ActorContract.revision", "not shown; the stream reads it to keep the details of a contract"),
    ("ContractDetails.contract_id", "the id of a contract definition, nothing to show"),
    ("FrameHeader.sequence", "the counter of the frames, nothing to show"),
    ("FrameHeader.game_time_unix_ms", "the clock of the frame; the debug values hold the universe time"),
    ("LocationName.id", "the record name of a place; its display name is shown"),
];

fn table() -> Value {
    serde_json::from_str(include_str!("fields.json")).expect("fields.json")
}

/// The name and type of the field at `path` of the frame, and the message the field stands in.
fn walk(table: &Value, path: &[u32]) -> Option<(String, String, String)> {
    let mut message = "TelemetryStreamResponse".to_string();
    let mut found = None;
    for number in path {
        let field = table["messages"][&message].get(number.to_string())?;
        let (name, kind) = (field[0].as_str()?.to_string(), field[1].as_str()?.to_string());
        found = Some((message.clone(), name, kind.clone()));
        message = kind.trim_start_matches("optional ").trim_start_matches("repeated ").to_string();
    }
    found
}

#[test]
fn every_value_of_the_catalogue_stands_where_the_game_describes_a_field_of_its_kind() {
    let table = table();
    let mut wrong = Vec::new();
    let kind_at = |path: &[u32]| walk(&table, path).map(|(_, _, kind)| kind).unwrap_or_default();
    let child = |path: &[u32], number: u32| kind_at(&[path, &[number]].concat());
    for entry in CATALOG {
        let fits = match entry.source {
            Source::Float(p) | Source::ShipFloat(p) | Source::OptFloat(p) => kind_at(p) == "float",
            Source::Double(p) => kind_at(p) == "double",
            Source::Int(p) | Source::IntFrom5(p) | Source::Level(p) => {
                ["int32", "int64", "uint32", "uint64"].contains(&kind_at(p).as_str())
            }
            Source::Until(p) => kind_at(p) == "int64",
            Source::Names(p) => kind_at(p) == "ActorLocation" && child(p, 1) == "repeated LocationName",
            Source::Progress(p, done, total) => child(p, done) == "uint32" && child(p, total) == "uint32",
            Source::Flag(p) => kind_at(p) == "bool",
            Source::AllFlags(p, numbers) => numbers.iter().all(|n| child(p, *n) == "bool"),
            Source::LightAmp(turret, ship) => kind_at(turret) == "bool" && kind_at(ship) == "bool",
            Source::Text(p) => kind_at(p) == "string",
            Source::FirstText(p, leaves) => leaves.iter().all(|leaf| child(p, *leaf) == "string"),
            Source::Choice(p, names) => table["enums"][kind_at(p)].as_object().is_some_and(|values| {
                values.keys().filter_map(|n| n.parse::<usize>().ok()).max() == Some(names.len() - 1)
            }),
            Source::Gauge(p, _) => kind_at(p) == "Gauge",
            Source::Availability(p) => kind_at(p) == "Availability",
            Source::Count(p) => kind_at(p).starts_with("repeated "),
            Source::CountWhere(p, flag) => kind_at(p).starts_with("repeated ") && child(p, flag) == "bool",
            Source::SmallestFloat(p) | Source::FloatCount(p) | Source::NthFloat(p, _) => kind_at(p) == "repeated float",
            Source::Lamps => {
                table["messages"]["VehicleAnnunciator"].as_object().is_some_and(|f| f.len() == LAMPS.len())
            }
            Source::Countermeasure(kind) => {
                table["enums"]["Countermeasures.CountermeasureType"].get(kind.to_string()).is_some()
            }
            Source::LastEvent | Source::EventCount(_) => child(&[5], 1) == "repeated GameEvent",
            // Worked out from other entries, which are checked themselves.
            Source::Landing => true,
        };
        if !fits {
            wrong.push(format!("{}: {:?}", entry.key, entry.source));
        }
    }
    let states = table["enums"]["VehicleAnnunciator.AnnunciatorState"].as_object().expect("states");
    assert_eq!(states.len(), ANNUNCIATOR.len(), "states of a lamp");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Every field of the stream that holds a value (no message of its own), as `Message.field`.
fn values_of(table: &Value, message: &str, found: &mut BTreeSet<String>) {
    for field in table["messages"][message].as_object().expect("a message").values() {
        let (name, kind) = (field[0].as_str().expect("name"), field[1].as_str().expect("type"));
        let plain = kind.trim_start_matches("optional ").trim_start_matches("repeated ");
        if table["messages"].get(plain).is_some() {
            values_of(table, plain, found);
        } else {
            found.insert(format!("{message}.{name}"));
        }
    }
}

#[test]
fn every_field_of_the_stream_is_read_or_named_with_the_reason_it_is_not() {
    let table = table();
    let mut stream = BTreeSet::new();
    values_of(&table, "TelemetryStreamResponse", &mut stream);
    let mut read = BTreeSet::new();
    let mut take = |path: &[u32]| {
        if let Some((message, name, kind)) = walk(&table, path) {
            let plain = kind.trim_start_matches("optional ").trim_start_matches("repeated ");
            if table["messages"].get(plain).is_some() {
                values_of(&table, plain, &mut read);
            } else {
                read.insert(format!("{message}.{name}"));
            }
        }
    };
    for entry in CATALOG {
        match entry.source {
            Source::Float(p)
            | Source::ShipFloat(p)
            | Source::OptFloat(p)
            | Source::Double(p)
            | Source::Int(p)
            | Source::IntFrom5(p)
            | Source::Until(p)
            | Source::Level(p)
            | Source::Flag(p)
            | Source::Text(p)
            | Source::Choice(p, _)
            | Source::Gauge(p, _)
            | Source::Availability(p)
            | Source::SmallestFloat(p)
            | Source::FloatCount(p)
            | Source::NthFloat(p, _) => take(p),
            // The names of the places are read, their ids are not.
            Source::Names(p) => take(&[p, &[1, 2]].concat()),
            Source::Progress(p, done, total) => {
                take(&[p, &[done]].concat());
                take(&[p, &[total]].concat());
            }
            Source::AllFlags(p, numbers) => numbers.iter().for_each(|n| take(&[p, &[*n]].concat())),
            Source::LightAmp(turret, ship) => {
                take(turret);
                take(ship);
            }
            Source::FirstText(p, leaves) => leaves.iter().for_each(|leaf| take(&[p, &[*leaf]].concat())),
            Source::Count(p) => take(&[p, &[1]].concat()),
            Source::CountWhere(p, flag) => take(&[p, &[flag]].concat()),
            Source::Lamps => take(&[3, 2, 7]),
            Source::Countermeasure(_) => take(&[4, 5]),
            Source::LastEvent | Source::EventCount(_) => take(&[5, 1]),
            Source::Landing => {}
        }
    }
    let named: BTreeSet<String> = NOT_READ.iter().map(|(field, _)| field.to_string()).collect();
    let forgotten: Vec<&String> = stream.difference(&read).filter(|f| !named.contains(*f)).collect();
    assert!(forgotten.is_empty(), "neither read nor named: {forgotten:#?}");
    let stale: Vec<&String> = named.iter().filter(|f| !stream.contains(*f) || read.contains(*f)).collect();
    assert!(stale.is_empty(), "named as unread, but read or gone: {stale:?}");
}
