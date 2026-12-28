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

//! The live values as states of Touch Portal, from the same state of VerseKit the Stream Deck keys read
//! (`/v1/zustand`): ship, contract, every value of the telemetry catalogue, pictures of doors and power, and the
//! result of a search in the own stock. A value that is not there reads „–“.
//!
//! The telemetry says for the power of the ship only on or off per system; it carries no distribution of the power
//! (`telemetry.proto`, `VehiclePowerState`), so there is none here.

use std::sync::OnceLock;

use serde_json::Value;
use versekit_core::language::{self, Lang};
use versekit_core::streamdeck::{self, State};
use versekit_core::telemetry::catalog::{CATALOG, Unit};

use crate::icons;
use crate::pack::PLUGIN_ID;

/// What a state reads without a value.
pub const NONE: &str = "–";

/// One state of the plugin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Def {
    pub id: String,
    pub desc: String,
    /// The group in the menus of Touch Portal.
    pub group: String,
}

pub fn id(name: &str) -> String {
    format!("{PLUGIN_ID}.state.{name}")
}

/// The states of the stock search.
pub const SEARCH: [(&str, &str); 3] = [
    ("stock.name", "Stock search: item"),
    ("stock.total", "Stock search: amount"),
    ("stock.places", "Stock search: places"),
];

/// The pictures that follow a value: (state, telemetry key, symbol on, symbol off, opacity off, name).
const PICTURES: [(&str, &str, &str, &str, f32); 11] = [
    ("pic.doors", "tueren", "door-open", "door-closed", 1.0),
    ("pic.doorlock", "tuerschloss", "lock-open", "lock", 1.0),
    ("pic.power.plants", "strom_kraftwerke", "zap", "zap", 0.3),
    ("pic.power.engines", "strom_triebwerke", "mfd-triebwerke", "mfd-triebwerke", 0.3),
    ("pic.power.weapons", "strom_waffen", "mfd-waffen", "mfd-waffen", 0.3),
    ("pic.power.coolers", "strom_kuehler", "mfd-kuehler", "mfd-kuehler", 0.3),
    ("pic.power.life", "strom_lebenserhaltung", "mfd-lebenserhaltung", "mfd-lebenserhaltung", 0.3),
    ("pic.power.gravity", "strom_gravitation", "orbit", "orbit", 0.3),
    ("pic.power.sensors", "strom_sensoren", "mfd-radar", "mfd-radar", 0.3),
    ("pic.power.shieldgen", "strom_schildgeneratoren", "mfd-schilde", "mfd-schilde", 0.3),
    ("pic.power.shieldemit", "strom_schildemitter", "shield", "shield", 0.3),
];

/// The picture state that follows the same value as the switch state `flag` of [`FLAGS`], if there is one.
pub fn picture_of(flag: &str) -> Option<String> {
    let key = FLAGS.iter().find(|(name, ..)| *name == flag)?.1;
    PICTURES.iter().find(|(_, k, ..)| *k == key).map(|(state, ..)| id(state))
}

/// Whether the state `id` is one of the pictures of [`PICTURES`].
pub fn is_picture(id: &str) -> bool {
    PICTURES.iter().any(|(name, ..)| self::id(name) == id)
}

/// The value of the picture without a value of its own.
const UNKNOWN_SYMBOL: (&str, f32) = ("circle-question-mark", 0.3);

/// The switches as plain words that do not depend on the language of VerseKit, for the events of the buttons
/// („When <state> is <word>“): (state, telemetry key, word on, word off). The doors are one value for all of them, the
/// telemetry has no door of its own (`VehicleDoorState`).
pub const FLAGS: [(&str, &str, &str, &str); 12] = [
    ("flag.doors", "tueren", "open", "closed"),
    ("flag.doorlock", "tuerschloss", "unlocked", "locked"),
    ("flag.light", "licht", "on", "off"),
    ("flag.power.plants", "strom_kraftwerke", "on", "off"),
    ("flag.power.engines", "strom_triebwerke", "on", "off"),
    ("flag.power.weapons", "strom_waffen", "on", "off"),
    ("flag.power.coolers", "strom_kuehler", "on", "off"),
    ("flag.power.life", "strom_lebenserhaltung", "on", "off"),
    ("flag.power.gravity", "strom_gravitation", "on", "off"),
    ("flag.power.sensors", "strom_sensoren", "on", "off"),
    ("flag.power.shieldgen", "strom_schildgeneratoren", "on", "off"),
    ("flag.power.shieldemit", "strom_schildemitter", "on", "off"),
];

/// Every state besides „connected“.
pub fn definitions() -> Vec<Def> {
    let def =
        |name: &str, desc: &str, group: &str| Def { id: id(name), desc: desc.to_string(), group: group.to_string() };
    let mut out = vec![
        def("ship.name", "Ship", "Ship and contract"),
        def("contract.count", "Contracts running", "Ship and contract"),
        def("contract.title", "Contract", "Ship and contract"),
        def("contract.objective", "Contract objective", "Ship and contract"),
        def("contract.step", "Contract step", "Ship and contract"),
    ];
    for entry in CATALOG {
        let group = language::t_in(Lang::En, entry.group.text_key());
        let name = entry.name_in(Lang::En);
        out.push(def(&format!("tm.{}", entry.key), &name, &group));
        if entry.unit == Unit::Share {
            out.push(def(&format!("tm.{}.pct", entry.key), &format!("{name} (number 0-100)"), &group));
        }
    }
    for (state, key, ..) in PICTURES {
        let name = CATALOG.iter().find(|e| e.key == key).map_or_else(|| key.to_string(), |e| e.name_in(Lang::En));
        out.push(def(state, &format!("{name} (picture)"), "Pictures"));
    }
    for (state, key, on, off) in FLAGS {
        let name = CATALOG.iter().find(|e| e.key == key).map_or_else(|| key.to_string(), |e| e.name_in(Lang::En));
        out.push(def(state, &format!("{name} ({on}/{off})"), "Switches"));
    }
    out.extend(SEARCH.iter().map(|(name, desc)| def(name, desc, "Stock search")));
    out.extend(crate::vk::STATES.iter().map(|(name, desc)| def(name, desc, "VerseKit")));
    out
}

/// The pictures rendered once: per entry of [`PICTURES`] on and off.
fn pictures() -> &'static (Vec<(String, String)>, String) {
    static DRAWN: OnceLock<(Vec<(String, String)>, String)> = OnceLock::new();
    DRAWN.get_or_init(|| {
        let list = PICTURES
            .iter()
            .map(|(_, _, on, off, faded)| (icons::state_value(on, 1.0), icons::state_value(off, *faded)))
            .collect();
        (list, icons::state_value(UNKNOWN_SYMBOL.0, UNKNOWN_SYMBOL.1))
    })
}

/// Is the value of `key` on (a switch), or open or unlocked (a door)? `None` where the telemetry does not say.
fn switched(state: &State, key: &str) -> Option<bool> {
    if let Some(on) = streamdeck::telemetry_on(state, key) {
        return Some(on);
    }
    let (text, _) = streamdeck::telemetry_of(state, key)?;
    let word = |text_key: &str| {
        let long = state.get(streamdeck::FIELD_TELEMETRY)?.get(key)?.get("wert")?.as_str()?;
        let wanted = language::t_in(state.language(), text_key);
        Some(long == wanted || text == wanted)
    };
    let (on, off) = match key {
        "tueren" => ("tm_c_offen", "tm_c_zu"),
        "tuerschloss" => ("tm_c_entriegelt", "tm_c_verriegelt"),
        _ => return None,
    };
    if word(on)? {
        Some(true)
    } else if word(off)? {
        Some(false)
    } else {
        None
    }
}

/// The value of every state of [`definitions`], in that order; without a state of VerseKit everything is empty.
/// The search states are not part of it (see [`search`]).
pub fn values(state: Option<&State>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut put = |name: &str, value: Option<String>| {
        out.push((id(name), value.filter(|v| !v.is_empty()).unwrap_or_else(|| NONE.to_string())));
    };
    put("ship.name", state.and_then(streamdeck::ship_of));
    let contracts = state.map(streamdeck::contracts_of);
    let first = contracts.as_ref().and_then(|list| list.first());
    // The number of the overlay; the list also holds the standing bounty contracts and names a title once.
    let count = state.and_then(|s| s.get(streamdeck::FIELD_CONTRACT_COUNT)).and_then(Value::as_u64);
    put("contract.count", count.map(|n| n.to_string()));
    put("contract.title", first.map(|c| c.title.clone()));
    put("contract.objective", first.and_then(|c| c.objective.clone()));
    put("contract.step", first.and_then(|c| c.step_now()).map(|(now, all)| format!("{now}/{all}")));
    for entry in CATALOG {
        let reading = state.and_then(|s| streamdeck::telemetry_of(s, entry.key));
        put(&format!("tm.{}", entry.key), reading.as_ref().map(|(text, _)| text.clone()));
        if entry.unit == Unit::Share {
            let percent = reading.and_then(|(_, share)| share).map(|s| format!("{}", (s * 100.0).round()));
            put(&format!("tm.{}.pct", entry.key), percent);
        }
    }
    let (drawn, unknown) = pictures();
    for ((name, key, ..), (on, off)) in PICTURES.iter().zip(drawn) {
        let picture = match state.and_then(|s| switched(s, key)) {
            Some(true) => on,
            Some(false) => off,
            None => unknown,
        };
        out.push((id(name), picture.clone()));
    }
    for (name, key, on, off) in FLAGS {
        let word = match state.and_then(|s| switched(s, key)) {
            Some(true) => on,
            Some(false) => off,
            None => NONE,
        };
        out.push((id(name), word.to_string()));
    }
    for ((name, _), value) in crate::vk::STATES.iter().zip(crate::vk::values(state)) {
        out.push((id(name), value.unwrap_or_else(|| NONE.to_string())));
    }
    out
}

/// The three search states for `query` in the answer of `/v1/lager`: the names holding every word of the query
/// (without case), their amount (SCU and pieces apart) and the amount per place, the largest first. Amounts are
/// written in `lang`, as the stock page writes them.
pub fn search(stock: Option<&Value>, query: &str, lang: Lang) -> Vec<(String, String)> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let found: Vec<&Value> = stock
        .and_then(|s| s["posten"].as_array())
        .into_iter()
        .flatten()
        .filter(|e| {
            let name = e["name"].as_str().unwrap_or("").to_lowercase();
            !words.is_empty() && words.iter().all(|w| name.contains(w.as_str()))
        })
        .collect();
    let mut names: Vec<&str> = found.iter().filter_map(|e| e["name"].as_str()).collect();
    names.sort_unstable();
    names.dedup();
    let sum = |entries: &mut dyn Iterator<Item = &&Value>| {
        let (mut scu, mut pieces) = (0.0, 0.0);
        for e in entries {
            let number = e["menge"].as_f64().unwrap_or(0.0);
            if e["einheit"] == "stueck" { pieces += number } else { scu += number }
        }
        (scu, pieces)
    };
    let written = |(scu, pieces): (f64, f64)| {
        let parts: Vec<String> = [(scu, false), (pieces, true)]
            .into_iter()
            .filter(|(n, _)| *n > 0.0)
            .map(|(n, p)| versekit_core::formats::quantity(lang, n, p))
            .collect();
        parts.join(" + ")
    };
    let mut places: Vec<(&str, (f64, f64))> = Vec::new();
    let mut seen: Vec<&str> = found.iter().map(|e| e["ort"].as_str().unwrap_or("")).collect();
    seen.sort_unstable();
    seen.dedup();
    for place in seen {
        places.push((place, sum(&mut found.iter().filter(|e| e["ort"].as_str().unwrap_or("") == place))));
    }
    places.sort_by(|a, b| (b.1.0 + b.1.1).total_cmp(&(a.1.0 + a.1.1)));
    let name = match names.as_slice() {
        [] if stock.is_some() && !words.is_empty() => "not in stock".to_string(),
        [] => NONE.to_string(),
        [one] => (*one).to_string(),
        [one, rest @ ..] => format!("{one} +{}", rest.len()),
    };
    let total = if found.is_empty() { NONE.to_string() } else { written(sum(&mut found.iter())) };
    let lines: Vec<String> = places
        .iter()
        .map(|(place, n)| format!("{}: {}", if place.is_empty() { NONE } else { place }, written(*n)))
        .collect();
    let lines = if lines.is_empty() { NONE.to_string() } else { lines.join("\n") };
    SEARCH.iter().map(|(s, _)| id(s)).zip([name, total, lines]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::HashMap;

    fn state(telemetry: Value) -> State {
        let text = json!({"version": streamdeck::PROTOCOL, "rev": 1, "sprache": "de", "schiff": {"name": "Cutter"},
            "auftraege": [{"titel": "Fracht", "schritt": "Laden", "erledigt": 0, "von": 2}], "telemetrie": telemetry});
        State::parse(&text.to_string()).expect("state")
    }

    fn map(list: Vec<(String, String)>) -> HashMap<String, String> {
        list.into_iter().collect()
    }

    #[test]
    fn the_values_of_the_state_become_states_and_missing_ones_read_a_dash() {
        let s = state(json!({
            "wasserstoff": {"wert": "42 %", "kurz": "42 %", "anteil": 0.42},
            "strom_waffen": {"wert": "an", "kurz": "an", "an": true},
            "tueren": {"wert": "Offen", "kurz": "Offen"},
        }));
        let live = map(values(Some(&s)));
        assert_eq!(live[&id("ship.name")], "Cutter");
        assert_eq!(live[&id("contract.step")], "1/2");
        assert_eq!(live[&id("tm.wasserstoff")], "42 %");
        assert_eq!(live[&id("tm.wasserstoff.pct")], "42");
        assert_eq!(live[&id("tm.quantum")], NONE);
        let none = map(values(None));
        assert_eq!(none[&id("ship.name")], NONE);
        assert_eq!(none[&id("tm.wasserstoff")], NONE);
        assert_ne!(live[&id("pic.power.weapons")], none[&id("pic.power.weapons")]);
        assert_ne!(live[&id("pic.doors")], none[&id("pic.doors")]);
        assert!(live[&id("pic.doors")].len() > 100, "a picture");
    }

    #[test]
    fn the_switches_read_a_plain_word_whatever_the_language_and_a_dash_without_a_value() {
        let s = state(json!({
            "tueren": {"wert": "Offen", "kurz": "Offen"},
            "tuerschloss": {"wert": "Verriegelt", "kurz": "Verriegelt"},
            "strom_waffen": {"wert": "an", "kurz": "an", "an": true},
            "strom_triebwerke": {"wert": "aus", "kurz": "aus", "an": false},
        }));
        let live = map(values(Some(&s)));
        assert_eq!(live[&id("flag.doors")], "open");
        assert_eq!(live[&id("flag.doorlock")], "locked");
        assert_eq!(live[&id("flag.power.weapons")], "on");
        assert_eq!(live[&id("flag.power.engines")], "off");
        assert_eq!(live[&id("flag.power.sensors")], NONE);
        assert_eq!(map(values(None))[&id("flag.doors")], NONE);
    }

    #[test]
    fn every_value_has_a_definition_with_a_name_and_every_picture_symbol_exists() {
        let defs = definitions();
        let ids: Vec<&String> = defs.iter().map(|d| &d.id).collect();
        for (name, _) in values(None).into_iter().chain(search(None, "", Lang::En)) {
            assert!(ids.contains(&&name), "no definition: {name}");
        }
        for def in &defs {
            assert!(!def.desc.is_empty() && !def.desc.starts_with("tm_"), "{def:?}");
            assert!(!def.group.is_empty() && !def.group.starts_with("tm_"), "{def:?}");
        }
        for (_, key, on, off, _) in PICTURES {
            assert!(CATALOG.iter().any(|e| e.key == key), "{key}");
            assert!(icons::png(on, 24, 1.0).is_some() && icons::png(off, 24, 1.0).is_some(), "{on} {off}");
        }
        assert!(icons::png(UNKNOWN_SYMBOL.0, 24, 1.0).is_some());
    }

    #[test]
    fn the_search_adds_up_per_place_and_says_when_there_is_nothing() {
        let stock = json!({"posten": [
            {"name": "Quantainium", "menge": 2.0, "einheit": "scu", "ort": "Area18"},
            {"name": "Quantainium", "menge": 5.0, "einheit": "scu", "ort": "Levski"},
            {"name": "Quantainium", "menge": 1.0, "einheit": "scu", "ort": "Levski"},
            {"name": "Gold", "menge": 9.0, "einheit": "scu", "ort": "Levski"},
        ]});
        let found: Vec<String> = search(Some(&stock), "quant", Lang::En).into_iter().map(|(_, v)| v).collect();
        assert_eq!(found[0], "Quantainium");
        assert_eq!(found[1], "8 SCU");
        assert_eq!(found[2], "Levski: 6 SCU\nArea18: 2 SCU");
        let none: Vec<String> = search(Some(&stock), "diamant", Lang::En).into_iter().map(|(_, v)| v).collect();
        assert_eq!(none, ["not in stock", NONE, NONE]);
        assert_eq!(search(None, "gold", Lang::En)[0].1, NONE);
    }

    /// The number of running contracts is the one of the overlay, not the number of cards.
    #[test]
    fn the_contract_count_is_the_one_of_the_overlay() {
        let text = json!({"version": streamdeck::PROTOCOL, "rev": 1, "auftraege_zahl": 3,
            "auftraege": [{"titel": "Haul"}, {"titel": "Bounty"}]});
        let live = map(values(Some(&State::parse(&text.to_string()).expect("state"))));
        assert_eq!(live[&id("contract.count")], "3");
        assert_eq!(live[&id("contract.title")], "Haul");
    }

    /// Touch Portal writes an amount as the stock page does: in the set language, with its separators.
    #[test]
    fn the_search_writes_amounts_as_the_stock_page_does() {
        let stock = json!({"posten": [
            {"name": "Agricium", "menge": 1234.125, "einheit": "scu", "ort": "Levski"},
            {"name": "Agricium", "menge": 3.0, "einheit": "stueck", "ort": "Levski"},
        ]});
        for (lang, total) in [(Lang::De, "1.234,125 SCU + 3 Stück"), (Lang::En, "1,234.125 SCU + 3 pcs")] {
            let found = search(Some(&stock), "agri", lang);
            assert_eq!(found[1].1, total);
        }
    }
}
