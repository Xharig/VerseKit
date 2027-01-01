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

//! What the last sync left behind, in the data folder; each of the two systems has a file of its own. No token stands
//! in it.
//!
//! A state that is missing, of the other system or of another member is a fresh one: the member sees the preview
//! again before anything is changed, and without a remembered number nothing can read as removed.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::jsonio;
use crate::kartell::data::{self, ShipType};
use crate::kartell::site::Site;
use crate::kartell::{E_FILE, KartellError};
use crate::paths::Paths;

/// The state of the real website.
pub const FILE: &str = "kartell-abgleich.json";
/// The state of the test system.
pub const TEST_FILE: &str = "kartell-abgleich-test.json";
const FORMAT: u64 = 1;

/// What both sides agreed on for one ship type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agreed {
    pub count: u32,
    /// The name of the type, for the question when the ship is gone on both lists.
    pub name: String,
    /// Name and maker of the own entry that was matched: the match holds when the website renames the type.
    pub own: Option<(String, String)>,
}

const fn file_of(site: Site) -> &'static str {
    match site {
        Site::Real => FILE,
        Site::Test => TEST_FILE,
    }
}

/// A request that only adds ships and has no answer yet: the same bytes with the same key tell what became of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Pending {
    pub key: String,
    pub body: String,
    /// Seconds since 1970.
    pub at: f64,
}

fn numbers(list: &Value) -> Option<BTreeMap<String, Agreed>> {
    let read = |(id, a): (&String, &Value)| {
        let count = a.get("anzahl")?.as_u64().and_then(|c| u32::try_from(c).ok())?;
        let own = a.get("eigenes").and_then(Value::as_array).and_then(|own| match &own[..] {
            [name, maker] => Some((name.as_str()?.to_string(), maker.as_str()?.to_string())),
            _ => None,
        });
        Some((id.clone(), Agreed { count, name: a.get("name")?.as_str()?.to_string(), own }))
    };
    list.as_object()?.iter().map(read).collect()
}

/// The state ([module](self)).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub member: String,
    /// Seconds since 1970.
    pub connected_at: Option<f64>,
    pub last_sync: Option<f64>,
    /// The member saw the preview and started the sync.
    pub approved: bool,
    /// By the mark of the ship type.
    pub agreed: BTreeMap<String, Agreed>,
    /// What a change on its way makes of a ship type over there, until its answer is here.
    pub sent: BTreeMap<String, Agreed>,
    pub pending: Option<Pending>,
    /// Ship types the member keeps out of the sync.
    pub left_out: BTreeSet<String>,
    pub types: Vec<ShipType>,
    pub types_etag: String,
    /// When the ship types were last asked for.
    pub types_at: Option<f64>,
}

impl State {
    /// Everything about the member goes; the ship types stay.
    pub fn forget_member(&mut self) {
        *self = State {
            types: std::mem::take(&mut self.types),
            types_etag: std::mem::take(&mut self.types_etag),
            types_at: self.types_at,
            ..State::default()
        };
    }

    fn to_json(&self, site: Site) -> Value {
        let list = |all: &BTreeMap<String, Agreed>| -> serde_json::Map<String, Value> {
            let entry = |a: &Agreed| json!({"anzahl": a.count, "name": a.name, "eigenes": a.own});
            all.iter().map(|(id, a)| (id.clone(), entry(a))).collect()
        };
        json!({
            "format": FORMAT,
            "seite": site.host(),
            "mitglied": self.member,
            "verbunden_seit": self.connected_at,
            "letzter_abgleich": self.last_sync,
            "freigegeben": self.approved,
            "stand": list(&self.agreed),
            "unterwegs": list(&self.sent),
            "anfrage": self.pending.as_ref().map(|p| json!({"schluessel": p.key, "inhalt": p.body, "am": p.at})),
            "ausgelassen": self.left_out,
            "typen": data::types_json(&self.types),
            "typen_etag": self.types_etag,
            "typen_geholt": self.types_at,
        })
    }

    fn from_json(value: &Value, site: Site) -> Option<State> {
        if value.get("format").and_then(Value::as_u64) != Some(FORMAT)
            || value.get("seite").and_then(Value::as_str) != Some(site.host())
        {
            return None;
        }
        let text = |key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let number = |key: &str| value.get(key).and_then(Value::as_f64);
        let types = value.get("typen").and_then(|t| data::parse_types(t).ok());
        let pending = |p: &Value| {
            Some(Pending {
                key: p.get("schluessel")?.as_str()?.to_string(),
                body: p.get("inhalt")?.as_str()?.to_string(),
                at: p.get("am")?.as_f64()?,
            })
        };
        Some(State {
            member: text("mitglied"),
            connected_at: number("verbunden_seit"),
            last_sync: number("letzter_abgleich"),
            approved: value.get("freigegeben").and_then(Value::as_bool)?,
            agreed: numbers(value.get("stand")?)?,
            sent: value.get("unterwegs").map_or_else(|| Some(BTreeMap::new()), numbers)?,
            pending: value.get("anfrage").and_then(pending),
            left_out: match value.get("ausgelassen") {
                None => BTreeSet::new(),
                Some(list) => {
                    list.as_array()?.iter().map(|id| id.as_str().map(str::to_string)).collect::<Option<_>>()?
                }
            },
            // Without the list its mark would keep the website from sending it again.
            types_etag: if types.is_some() { text("typen_etag") } else { String::new() },
            types_at: types.is_some().then(|| number("typen_geholt")).flatten(),
            types: types.unwrap_or_default(),
        })
    }
}

/// The state of `site`. A file that is there and cannot be opened now is an error; one that is no state of this
/// system is a fresh one.
pub fn load(paths: &Paths, site: Site) -> Result<State, KartellError> {
    match jsonio::read_json(&paths.app_file(file_of(site))) {
        Ok(value) => {
            let value: Value = serde_json::from_str(&jsonio::dumps(&value, None, false)).unwrap_or(Value::Null);
            Ok(State::from_json(&value, site).unwrap_or_default())
        }
        Err(jsonio::ReadError::Os(error)) if !jsonio::is_not_found(&error) => Err(KartellError::new(E_FILE)),
        Err(_) => Ok(State::default()),
    }
}

/// Writes the state atomically.
pub fn save(paths: &Paths, site: Site, state: &State) -> Result<(), KartellError> {
    let value = jsonio::loads(&state.to_json(site).to_string()).map_err(|_| KartellError::new(E_FILE))?;
    jsonio::save_json(&paths.app_file(file_of(site)), &value, 1, false).map_err(|error| {
        crate::errors::record("kartell.state", &error);
        KartellError::new(E_FILE)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::Host;

    fn paths(dir: &crate::testdir::Dir) -> Paths {
        let folder = dir.path().to_string_lossy().into_owned();
        Paths::new(Host::new(crate::pypath::Flavor::native(), &[(crate::envvars::ENV_HOME, &folder)], &folder))
    }

    fn sample() -> State {
        State {
            member: "MusterPilot".into(),
            connected_at: Some(1.0),
            last_sync: Some(2.5),
            approved: true,
            agreed: [(
                "17".to_string(),
                Agreed { count: 2, name: "300i".into(), own: Some(("300i".into(), "Origin".into())) },
            )]
            .into(),
            sent: [("30".to_string(), Agreed { count: 0, name: "Gladius".into(), own: None })].into(),
            pending: Some(Pending { key: "k".into(), body: "{}".into(), at: 4.0 }),
            left_out: ["30".to_string()].into(),
            types: vec![ShipType {
                id: "17".into(),
                name: "300i".into(),
                maker: "Origin Jumpworks".into(),
                game_class: String::new(),
            }],
            types_etag: "\"abc\"".into(),
            types_at: Some(3.0),
        }
    }

    #[test]
    fn the_state_comes_back_and_one_of_the_other_system_is_fresh() {
        let dir = crate::testdir::Dir::new("kartell-stand");
        let paths = paths(&dir);
        assert_eq!(load(&paths, Site::Real).unwrap(), State::default(), "missing");
        save(&paths, Site::Test, &sample()).unwrap();
        assert_eq!(load(&paths, Site::Test).unwrap(), sample());
        assert_eq!(load(&paths, Site::Real).unwrap(), State::default());
        // What one system writes leaves the state of the other as it is.
        save(&paths, Site::Real, &State { member: "Andere".into(), ..sample() }).unwrap();
        assert_eq!(load(&paths, Site::Test).unwrap(), sample());
        assert_eq!(load(&paths, Site::Real).unwrap().member, "Andere");
    }

    #[test]
    fn a_broken_state_is_fresh_and_one_that_cannot_be_opened_is_an_error() {
        let dir = crate::testdir::Dir::new("kartell-stand-kaputt");
        let paths = paths(&dir);
        let file = paths.app_file(FILE);
        std::fs::create_dir_all(std::path::Path::new(&file).parent().unwrap()).unwrap();
        for broken in ["{", "[]", r#"{"format":1,"seite":"das-kartell.org","freigegeben":true,"stand":{"17":{}}}"#] {
            std::fs::write(&file, broken).unwrap();
            assert_eq!(load(&paths, Site::Real).unwrap(), State::default(), "{broken}");
        }
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        assert_eq!(load(&paths, Site::Real).unwrap_err().code, E_FILE);
    }

    #[test]
    fn another_member_keeps_only_the_ship_types() {
        let mut state = sample();
        state.forget_member();
        assert_eq!(
            state,
            State { types: sample().types, types_etag: sample().types_etag, types_at: Some(3.0), ..State::default() }
        );
    }
}
