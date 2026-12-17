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

//! The fields of a telemetry message that `telemetry.proto` does not name, as they stand on the wire: the path of
//! field numbers and the value. The probe shows them, so that the numbers of new fields can be read off a stream.

use std::collections::HashMap;

use super::wire::{self, Raw};

/// The messages VerseKit knows; the field numbers and the types of the fields are taken from this file.
const PROTO: &str = include_str!("telemetry.proto");
/// The message of the stream.
const TOP: &str = "TelemetryStreamResponse";
/// How deep an unknown field is opened.
const DEEPEST: usize = 6;

/// Per message of [`PROTO`] the type of each field number.
fn schema() -> HashMap<&'static str, HashMap<u32, &'static str>> {
    let mut found = HashMap::new();
    let code: Vec<&'static str> =
        PROTO.lines().map(|line| line.split("//").next().unwrap_or_default().trim()).collect();
    let words: Vec<&'static str> = code
        .into_iter()
        .flat_map(|line| line.split_inclusive(['{', '}', ';']))
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    let mut message = None;
    for part in words {
        if let Some(head) = part.strip_suffix('{') {
            message = head.trim().strip_prefix("message ").map(str::trim);
            if let Some(name) = message {
                found.insert(name, HashMap::new());
            }
        } else if part == "}" {
            message = None;
        } else if let (Some(name), Some(field)) = (message, part.strip_suffix(';'))
            && let Some((declared, number)) = field.split_once('=')
            && let Ok(number) = number.trim().parse::<u32>()
        {
            let mut declared = declared.split_whitespace().rev().skip(1);
            if let (Some(kind), Some(fields)) = (declared.next(), found.get_mut(name)) {
                fields.insert(number, kind);
            }
        }
    }
    found
}

/// A value as text: numbers with what else they could be, printable bytes as text.
fn shown(raw: Raw<'_>) -> String {
    match raw {
        Raw::Varint(value) => format!("varint {value}"),
        Raw::Fixed32(bits) => format!("fixed32 {bits} (float {})", f32::from_bits(bits)),
        Raw::Fixed64(bits) => format!("fixed64 {bits} (double {})", f64::from_bits(bits)),
        Raw::Bytes(bytes) => match std::str::from_utf8(bytes) {
            Ok(text) if !text.chars().any(char::is_control) => format!("text \"{text}\""),
            _ => {
                let hex: Vec<String> = bytes.iter().take(24).map(|b| format!("{b:02x}")).collect();
                format!("{} bytes: {}", bytes.len(), hex.join(" "))
            }
        },
    }
}

/// An unknown field and, where its bytes are a message of their own, the fields in it.
fn open(path: &str, raw: Raw<'_>, depth: usize, found: &mut Vec<(String, String)>) {
    if let Raw::Bytes(bytes) = raw
        && depth < DEEPEST
        && std::str::from_utf8(bytes).map_or(true, |text| text.chars().any(char::is_control))
        && let Some(inner) = wire::fields(bytes)
    {
        for (number, raw) in inner {
            open(&format!("{path}.{number}"), raw, depth + 1, found);
        }
        return;
    }
    found.push((path.to_string(), shown(raw)));
}

fn walk(
    schema: &HashMap<&str, HashMap<u32, &str>>,
    message: &str,
    path: &str,
    data: &[u8],
    found: &mut Vec<(String, String)>,
) {
    let (Some(known), Some(fields)) = (schema.get(message), wire::fields(data)) else { return };
    for (number, raw) in fields {
        let path = if path.is_empty() { number.to_string() } else { format!("{path}.{number}") };
        match (known.get(&number), raw) {
            (Some(kind), Raw::Bytes(bytes)) if schema.contains_key(kind) => walk(schema, kind, &path, bytes, found),
            (Some(_), _) => {}
            (None, raw) => open(&path, raw, 0, found),
        }
    }
}

/// The unknown fields of one message of the stream: path of field numbers and value, in the order they stand.
pub fn fields_of(message: &[u8]) -> Vec<(String, String)> {
    let mut found = Vec::new();
    walk(&schema(), TOP, "", message, &mut found);
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telemetry::wire::Writer;

    #[test]
    fn only_what_the_proto_does_not_name_is_shown_with_its_number_and_value() {
        let schema = schema();
        assert_eq!(schema[TOP][&6], "ActorFrame");
        assert_eq!(schema["VehicleFlightState"][&2], "int32");
        assert_eq!(schema["VehicleShields"][&2], "float");

        // Known: the balance (6.2.4) and a vital value (6.1.1.1).
        let vitals = Writer::new().message(1, Writer::new().float(1, 80.0));
        let state = Writer::new().int(4, 1000).int(70, 3).text(80, "Lorville");
        let actor = Writer::new().message(1, vitals).message(2, state);
        // A group of its own at the top, with a number inside.
        let game = Writer::new().message(2, Writer::new().float(1, 59.5));
        let message = Writer::new().message(6, actor).message(90, game).finish();
        let found = fields_of(&message);
        let found: Vec<(&str, &str)> = found.iter().map(|(p, v)| (p.as_str(), v.as_str())).collect();
        assert_eq!(
            found,
            [
                ("6.2.70", "varint 3"),
                ("6.2.80", "text \"Lorville\""),
                ("90.2.1", "fixed32 1114505216 (float 59.5)"),
            ]
        );
        assert!(fields_of(&Writer::new().message(6, Writer::new()).finish()).is_empty());
    }
}
