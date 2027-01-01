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

//! What the website answers, read strictly: a list with one entry that is not of the contract is refused as a whole.
//! A left out entry would read as a ship the member removed.

use serde_json::Value;

use crate::kartell::{E_ANSWER, KartellError};

/// The most ships one entry of the website holds.
pub const MOST: u32 = 99;
/// The longest text taken from the website for a name.
const NAME_LENGTH: usize = 120;

/// How a ship was acquired.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Acquisition {
    Pledge,
    InGame,
    Unknown,
    /// One this version does not know. It is counted and never sent.
    Other,
}

impl Acquisition {
    pub const fn code(self) -> &'static str {
        match self {
            Acquisition::Pledge => "PLEDGE",
            Acquisition::InGame => "IN_GAME",
            Acquisition::Unknown => "UNKNOWN",
            Acquisition::Other => "",
        }
    }

    pub fn from_code(code: &str) -> Acquisition {
        match code {
            "PLEDGE" => Acquisition::Pledge,
            "IN_GAME" => Acquisition::InGame,
            "UNKNOWN" => Acquisition::Unknown,
            _ => Acquisition::Other,
        }
    }
}

/// A ship the website knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShipType {
    pub id: String,
    pub name: String,
    pub maker: String,
    /// The internal name of the game data; empty where the website does not give it.
    pub game_class: String,
}

/// One entry of the member's hangar on the website.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebEntry {
    pub id: String,
    pub version: i64,
    pub ship_type: String,
    pub acquisition: Acquisition,
    pub count: u32,
    pub names: Vec<String>,
    pub loaner: bool,
}

/// Who is connected and what the connection may do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Me {
    pub name: String,
    pub scopes: Vec<String>,
}

impl Me {
    pub fn may(&self, scope: &str) -> bool {
        self.scopes.iter().any(|s| s == scope)
    }
}

fn wrong() -> KartellError {
    KartellError::new(E_ANSWER)
}

/// A text without control characters, at most [`NAME_LENGTH`] characters.
fn clean(text: &str) -> String {
    let kept: String = text.chars().filter(|c| !c.is_control()).take(NAME_LENGTH).collect();
    crate::text::py_strip(&kept).to_string()
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_string)
}

/// A mark of the website (`id`): a text that is not empty.
fn mark(value: &Value, key: &str) -> Result<String, KartellError> {
    text(value, key).filter(|t| !t.is_empty() && t.len() <= 200).ok_or_else(wrong)
}

/// `GET /me`. Without a name one member could not be told from another.
pub fn parse_me(body: &Value) -> Result<Me, KartellError> {
    let name = clean(&text(body, "displayName").ok_or_else(wrong)?);
    if name.is_empty() {
        return Err(wrong());
    }
    let scopes = body.get("scopes").and_then(Value::as_array).ok_or_else(wrong)?;
    Ok(Me { name, scopes: scopes.iter().filter_map(Value::as_str).map(str::to_string).collect() })
}

/// `GET /ship-types`. A mark that stands twice refuses the list.
pub fn parse_types(body: &Value) -> Result<Vec<ShipType>, KartellError> {
    let list = body.get("shipTypes").and_then(Value::as_array).ok_or_else(wrong)?;
    let mut out: Vec<ShipType> = Vec::with_capacity(list.len());
    let mut seen = std::collections::HashSet::new();
    for item in list {
        let id = mark(item, "id")?;
        let name = clean(&text(item, "name").ok_or_else(wrong)?);
        if name.is_empty() || !seen.insert(id.clone()) {
            return Err(wrong());
        }
        out.push(ShipType {
            id,
            name,
            maker: clean(&text(item, "manufacturer").unwrap_or_default()),
            game_class: clean(&text(item, "gameClass").unwrap_or_default()),
        });
    }
    Ok(out)
}

/// The list as it is kept, in the form [`parse_types`] reads.
pub fn types_json(types: &[ShipType]) -> Value {
    let list: Vec<Value> = types
        .iter()
        .map(|t| serde_json::json!({"id": t.id, "name": t.name, "manufacturer": t.maker, "gameClass": t.game_class}))
        .collect();
    serde_json::json!({ "shipTypes": list })
}

/// `GET /me/hangar`.
pub fn parse_hangar(body: &Value) -> Result<Vec<WebEntry>, KartellError> {
    let list = body.get("entries").and_then(Value::as_array).ok_or_else(wrong)?;
    let mut out: Vec<WebEntry> = Vec::with_capacity(list.len());
    let mut groups = std::collections::HashSet::new();
    let mut ids = std::collections::HashSet::new();
    for item in list {
        let count = item.get("count").and_then(Value::as_u64).filter(|c| (1..=u64::from(MOST)).contains(c));
        let names = match item.get("names") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(names)) => {
                names.iter().map(|n| n.as_str().map(str::to_string).ok_or_else(wrong)).collect::<Result<_, _>>()?
            }
            Some(_) => return Err(wrong()),
        };
        let acquisition = text(item, "acquisition").ok_or_else(wrong)?;
        let entry = WebEntry {
            id: mark(item, "id")?,
            version: item.get("version").and_then(Value::as_i64).ok_or_else(wrong)?,
            ship_type: mark(item, "shipTypeId")?,
            acquisition: Acquisition::from_code(&acquisition),
            count: count.ok_or_else(wrong)? as u32,
            names,
            // Without the mark nobody can say whether the ship may be touched.
            loaner: item.get("loaner").and_then(Value::as_bool).ok_or_else(wrong)?,
        };
        if !ids.insert(entry.id.clone()) || !groups.insert((entry.ship_type.clone(), acquisition, entry.loaner)) {
            return Err(wrong());
        }
        out.push(entry);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn entry() -> Value {
        json!({"id": "4711", "version": 57, "shipTypeId": "17", "acquisition": "PLEDGE", "count": 2,
               "names": ["Brummer"], "hidden": true, "loaner": false, "neu": 1})
    }

    #[test]
    fn a_hangar_of_the_contract_is_read_and_unknown_fields_are_ignored() {
        let read = parse_hangar(&json!({"updatedAt": "2026-12-30T18:05:00Z", "entries": [entry()]})).unwrap();
        assert_eq!(read.len(), 1);
        assert_eq!((read[0].count, read[0].acquisition, read[0].names.len()), (2, Acquisition::Pledge, 1));
        assert_eq!(parse_hangar(&json!({"entries": [], "neu": {"a": 1}})).unwrap(), []);
        let me = parse_me(&json!({"displayName": "Vega", "scopes": ["hangar.read", "neu.read"], "neu": true})).unwrap();
        assert_eq!((me.name.as_str(), me.scopes.len()), ("Vega", 2));
    }

    /// A single entry that cannot be read must not read as "the member removed this ship".
    #[test]
    fn one_wrong_entry_refuses_the_whole_hangar() {
        for (key, value) in [
            ("id", json!(null)),
            ("id", json!(4711)),
            ("version", json!("57")),
            ("shipTypeId", json!("")),
            ("acquisition", json!(3)),
            ("count", json!(0)),
            ("count", json!(100)),
            ("names", json!("x")),
            ("loaner", json!(null)),
        ] {
            let mut wrong = entry();
            wrong[key] = value.clone();
            let body = json!({"entries": [entry_with_id("1", "20"), wrong]});
            assert_eq!(parse_hangar(&body).unwrap_err().code, E_ANSWER, "{key}: {value}");
        }
        for body in [json!({}), json!({"entries": null}), json!([]), json!({"entries": {}})] {
            assert_eq!(parse_hangar(&body).unwrap_err().code, E_ANSWER, "{body}");
        }
    }

    fn entry_with_id(id: &str, ship_type: &str) -> Value {
        let mut e = entry();
        e["id"] = json!(id);
        e["shipTypeId"] = json!(ship_type);
        e
    }

    #[test]
    fn two_entries_of_one_group_or_with_one_mark_are_refused() {
        let twice = json!({"entries": [entry_with_id("1", "17"), entry_with_id("2", "17")]});
        assert!(parse_hangar(&twice).is_err());
        let same = json!({"entries": [entry_with_id("1", "17"), entry_with_id("1", "18")]});
        assert!(parse_hangar(&same).is_err());
    }

    #[test]
    fn the_ship_types_come_back_as_they_were_kept() {
        let body = json!({"shipTypes": [
            {"id": "17", "name": "300i", "manufacturer": "Origin Jumpworks", "gameClass": "ORIG_300i"},
            {"id": "88", "name": " A2 Hercules\u{7} ", "manufacturer": "Crusader Industries"}]});
        let types = parse_types(&body).unwrap();
        assert_eq!((types[1].name.as_str(), types[1].game_class.as_str()), ("A2 Hercules", ""));
        assert_eq!(parse_types(&types_json(&types)).unwrap(), types);
        assert!(parse_types(&json!({"shipTypes": [{"id": "1", "name": "A"}, {"id": "1", "name": "B"}]})).is_err());
        assert!(parse_types(&json!({"shipTypes": [{"id": "1"}]})).is_err());
        // Without an internal name the website sends `null`: the ship counts, matched by its name.
        let body = json!({"shipTypes": [
            {"id": "17", "name": "300i", "manufacturer": "Origin Jumpworks", "gameClass": null},
            {"id": "18", "name": "315p", "manufacturer": null, "gameClass": "ORIG_315p"}]});
        let types = parse_types(&body).unwrap();
        assert_eq!((types[0].game_class.as_str(), types[1].maker.as_str()), ("", ""));
        assert_eq!(types[1].game_class, "ORIG_315p");
    }
}
