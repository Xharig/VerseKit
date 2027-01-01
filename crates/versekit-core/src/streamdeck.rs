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

//! The contract between VerseKit and its Stream Deck plugin: the key file the plugin finds the interface by, the
//! actions of the plugin, the commands it may send and the pages it may open.
//!
//! The interface is HTTP/1.1 on `127.0.0.1` ([`crate::streamdeck_server`]):
//!
//! | Request | Answer |
//! |---|---|
//! | `GET /v1/zustand?seit=<rev>` | 200 with the state ([`STATE_FIELDS`]), 304 when its `rev` is still `seit` |
//! | `POST /v1/befehl` with `{"id": …}` | 200 `{"ok": true}`, or 400 with the refusal ([`Refusal`]) |
//! | `GET /v1/belegung` | 200 with the bindings of the game actions |
//!
//! Every request carries `Authorization: Bearer <schluessel>` from the key file. Fields a side does not know are
//! ignored, so either side may add one without raising [`PROTOCOL`].
//!
//! ⚠ The key is a secret: it is never written to a log, a message or an answer.

use std::io;

use serde_json::{Map, Value, json};

use crate::contested;
use crate::language::Lang;
use crate::paths::Paths;

/// The version of the interface; both sides refuse another.
pub const PROTOCOL: u64 = 1;
/// The key file in the configuration folder ([`Paths::config_file`]).
pub const KEY_FILE: &str = "streamdeck.json";
/// Setting: the interface on or off (off unless the player switches it on).
pub const SETTING_ON: &str = "streamdeck_an";
/// The prefix of the plugin and of the ids of its actions.
pub const PLUGIN_UUID: &str = "com.xharig.versekit";

pub const PATH_STATE: &str = "/v1/zustand";
pub const PATH_COMMAND: &str = "/v1/befehl";
pub const PATH_BINDINGS: &str = "/v1/belegung";
/// The own stock ("My stock"), read only: [`stock_value`]. The Touch Portal plugin searches it.
pub const PATH_STOCK: &str = "/v1/lager";
/// What the page of VerseKit shows about the connection (asked by the main window, not by the plugin).
pub const PATH_REPORT: &str = "/v1/verbindung";

/// The most bytes a request body may have: room for a report of [`MAX_REPORTED_ACTIONS`] names of the longest form.
pub const MAX_BODY: usize = 64 * 1024;

/// The top-level fields of the state, in the order they are written.
pub const STATE_FIELDS: &[&str] = &[
    "version",
    "rev",
    "sprache",
    "farben",
    "overlay",
    "hauptfenster",
    "raffinerie",
    "contested",
    "konto",
    "belegung_stand",
    "spielaktion",
    FIELD_DEVICE_PAGE,
    FIELD_KEYS_SHOWN,
    FIELD_AUTO_PROFILE,
    FIELD_CONTRACTS,
    FIELD_CONTRACT_COUNT,
    FIELD_STATUS,
    FIELD_SHIP,
    FIELD_WEAPONS,
    FIELD_SHIP_WEAPONS,
    FIELD_HEALTH,
    FIELD_TELEMETRY,
    FIELD_SHIELD,
    FIELD_NUMBERS,
];

/// The field of the state with the kind of shield of the ship the player sits in: `"bubble"`, `"quadrant"`, or
/// `null` where the telemetry names no ship or the game data do not know it.
pub const FIELD_SHIELD: &str = "schild_art";

/// How the shield of a ship covers it (`SCItemShieldEmitterParams.FaceType` of the shield controller in its loadout).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShieldKind {
    /// One shield all around: nothing to move to the front or the back.
    Bubble,
    /// Faces that can be strengthened one by one.
    Quadrant,
}

impl ShieldKind {
    /// The word in the ships file of the game data and in the state.
    pub fn id(self) -> &'static str {
        match self {
            ShieldKind::Bubble => "bubble",
            ShieldKind::Quadrant => "quadrant",
        }
    }

    pub fn from_id(id: &str) -> Option<ShieldKind> {
        [ShieldKind::Bubble, ShieldKind::Quadrant].into_iter().find(|k| k.id().eq_ignore_ascii_case(id))
    }
}

/// The kinds of shield of the ships file of the game data (`erkul_slots::GAME_SHIPS_FILE`, `werte.schild`), by the
/// class name of the ship in lower case; empty for a missing file or one of another format.
pub fn shield_kinds_in(path: &str) -> std::collections::HashMap<String, ShieldKind> {
    use crate::jsonio::Value as J;
    let root = crate::ships::stored(path, crate::ships::ERKUL_FILE_FORMAT);
    let mut kinds = std::collections::HashMap::new();
    let Some(J::Object(ships)) = crate::hangar::get(&root, "schiffe") else { return kinds };
    for (_, ship) in ships {
        let Some(ship) = ship.as_object() else { continue };
        let class = crate::hangar::text(ship, "id");
        let kind = crate::hangar::get(ship, "werte")
            .and_then(J::as_object)
            .and_then(|values| crate::hangar::get(values, "schild"))
            .and_then(J::as_str)
            .and_then(ShieldKind::from_id);
        if let (false, Some(kind)) = (class.is_empty(), kind) {
            kinds.insert(class.to_ascii_lowercase(), kind);
        }
    }
    kinds
}

/// The field [`FIELD_SHIELD`] for a kind.
pub fn shield_value(kind: Option<ShieldKind>) -> Value {
    kind.map_or(Value::Null, |k| json!(k.id()))
}

/// The kind of shield a state carries.
pub fn shield_of(state: &State) -> Option<ShieldKind> {
    ShieldKind::from_id(state.get(FIELD_SHIELD)?.as_str()?)
}

/// The field of the state with the health of the player from the telemetry of the game (Star Citizen 5.0,
/// `ActorVitals.health`): `{"aktuell": n, "max": n}`, or `null` without it.
pub const FIELD_HEALTH: &str = "gesundheit";

/// The field [`FIELD_HEALTH`] for a health of `current` out of `max`.
pub fn health_value(health: Option<(f64, f64)>) -> Value {
    health.map_or(Value::Null, |(current, max)| json!({"aktuell": current, "max": max}))
}

/// The health a state carries, in per cent (0 to 100, rounded); `None` without it or without a maximum.
pub fn health_of(state: &State) -> Option<u8> {
    let field = state.get(FIELD_HEALTH)?;
    let (current, max) = (field["aktuell"].as_f64()?, field["max"].as_f64()?);
    (max > 0.0).then(|| (current / max * 100.0).clamp(0.0, 100.0).round() as u8)
}

/// The field of the state with every value of the game telemetry the game sends right now, by its key of the
/// catalogue (`telemetry::catalog`): `{"<key>": {"wert": "98 %", "kurz": "98 %", "anteil": 0.98}}`, `anteil` only
/// for shares; `null` while no telemetry comes.
pub const FIELD_TELEMETRY: &str = "telemetrie";

/// The setting of a key "Telemetriewert": the key of the value it shows.
pub const SETTING_VALUE: &str = "wert";
/// The setting of a dial "Telemetriewert": the keys of the values it turns through.
pub const SETTING_VALUES: &str = "werte";
/// The setting of a dial "Telemetriewert": the place of the value it shows in its list.
pub const SETTING_AT: &str = "stelle";

/// The values a key "Telemetriewert" shows first, in this order: what a player looks at most.
pub const SUGGESTED_KEYS: &[&str] =
    &["gesundheit", "sauerstoff", "hunger", "durst", "konto", "wasserstoff", "quantum", "schilde"];
/// The values a new dial "Telemetriewert" turns through.
pub const SUGGESTED_DIAL: &[&str] = &["tempo", "radarhoehe", "wasserstoff", "quantum", "zustand", "schilde"];

/// The field [`FIELD_TELEMETRY`] for the values of `state` at `now`, written in `lang`; `limits` colour the supplies
/// (`stufe`: `akzent`, `gelb`, `orange`, `rot`), and a value with a good middle carries its colour scale
/// (`skala`: `{"stelle": 0.5, "stufen": [[0.0, "rot"], [0.5, "gruen"], [1.0, "rot"]]}`).
pub fn telemetry_value(
    state: &crate::telemetry::State,
    now: std::time::Instant,
    lang: crate::language::Lang,
    limits: &crate::telemetry::warnings::Limits,
) -> Value {
    if state.messages() == 0 {
        return Value::Null;
    }
    let mut map = serde_json::Map::new();
    for entry in crate::telemetry::catalog::CATALOG {
        let Some(reading) = state.read(entry, now) else { continue };
        map.insert(entry.key.to_string(), telemetry_field(entry, &reading, lang, limits));
    }
    Value::Object(map)
}

/// The field of one value in [`telemetry_value`]: the reading written long and short, its share, its switch, the
/// level of a supply or the colour scale, and the direction of a heading.
pub fn telemetry_field(
    entry: &crate::telemetry::catalog::Entry,
    reading: &crate::telemetry::catalog::Reading,
    lang: crate::language::Lang,
    limits: &crate::telemetry::warnings::Limits,
) -> Value {
    use crate::telemetry::catalog::{self, Reading, Unit};
    use crate::telemetry::look::{self, Gauge};
    let share = match (entry.unit, reading) {
        (Unit::Share, Reading::Number(v)) => json!(v.clamp(0.0, 1.0)),
        _ => Value::Null,
    };
    let on = match reading {
        Reading::Flag(on) => json!(on),
        _ => Value::Null,
    };
    let (level, scale) = match look::gauge(entry, reading, limits) {
        Some(Gauge::Fill { tone, .. } | Gauge::Lamp { tone }) => (json!(tone.saved()), Value::Null),
        Some(Gauge::Range { at, scale }) => {
            let stops: Vec<Value> = scale.places().into_iter().map(|(p, t)| json!([p, t.saved()])).collect();
            (Value::Null, json!({"stelle": at, "stufen": stops}))
        }
        None => (Value::Null, Value::Null),
    };
    // A heading carries its direction, for the line under the degrees.
    let direction = match (entry.key, reading) {
        ("kurs" | "kompass", Reading::Number(heading)) => {
            json!(crate::language::t_in(lang, crate::telemetry::compass::direction_key(*heading)))
        }
        _ => Value::Null,
    };
    // A named state carries its key as the catalogue knows it (`tm_c_gross_an`), so a key reads the state without
    // depending on the language of the words.
    let choice = match reading {
        Reading::Choice(name) => json!(name),
        _ => Value::Null,
    };
    json!({
        "symbol": catalog::icon_of(entry, Some(reading)),
        "auswahl": choice,
        "zahl": reading.number().filter(|n| n.is_finite()),
        "wert": catalog::shown_in(lang, entry, reading),
        "kurz": catalog::short_in(lang, entry, reading),
        "anteil": share,
        "an": on,
        "stufe": level,
        "skala": scale,
        "richtung": direction,
    })
}

/// Keeps the last balance of the game while the game runs: the game sends the player group only now and then (not
/// in a loading screen), and a balance that is gone for a moment must not leave the key empty. A balance that came
/// is remembered in `held`; where `values` have none while the game runs, the remembered one goes in, marked
/// `"alt": true` (an older value, which the keys show muted). Where the game does not run nothing is held.
pub fn hold_balance(values: Value, held: &mut Option<Value>, game_runs: bool) -> Value {
    if !game_runs {
        *held = None;
        return values;
    }
    let mut map = match values {
        Value::Object(map) => map,
        Value::Null => Map::new(),
        other => return other,
    };
    match map.get("konto") {
        Some(field) if field.is_object() => *held = Some(field.clone()),
        _ => {
            if let Some(Value::Object(old)) = held.clone() {
                let mut old = old;
                old.insert("alt".into(), json!(true));
                map.insert("konto".into(), Value::Object(old));
            }
        }
    }
    if map.is_empty() { Value::Null } else { Value::Object(map) }
}

/// Is the value `key` of the telemetry a state carries an older one ([`hold_balance`])?
pub fn telemetry_old(state: &State, key: &str) -> bool {
    state.get(FIELD_TELEMETRY).and_then(|t| t.get(key)).and_then(|f| f.get("alt")).and_then(Value::as_bool)
        == Some(true)
}

/// The value `key` of the telemetry a state carries: its short text, and its share where it is one.
pub fn telemetry_of(state: &State, key: &str) -> Option<(String, Option<f64>)> {
    let field = state.get(FIELD_TELEMETRY)?.get(key)?;
    Some((field["kurz"].as_str()?.to_string(), field["anteil"].as_f64()))
}

/// The value `key` of the telemetry a state carries written whole, where [`telemetry_of`] has it short (a path of
/// names with its place alone).
pub fn telemetry_whole(state: &State, key: &str) -> Option<String> {
    Some(state.get(FIELD_TELEMETRY)?.get(key)?.get("wert")?.as_str()?.to_string())
}

/// The number behind the value `key` of the telemetry a state carries (seconds, metres, a level), where it is one.
pub fn telemetry_number(state: &State, key: &str) -> Option<f64> {
    state.get(FIELD_TELEMETRY)?.get(key)?.get("zahl")?.as_f64()
}

/// The symbol of the value `key` of the telemetry a state carries, as its reading calls for ([`catalog::icon_of`]).
///
/// [`catalog::icon_of`]: crate::telemetry::catalog::icon_of
pub fn telemetry_symbol(state: &State, key: &str) -> Option<String> {
    Some(state.get(FIELD_TELEMETRY)?.get(key)?.get("symbol")?.as_str()?.to_string())
}

/// The named state of the value `key` of the telemetry a state carries, by its key of the catalogue
/// (`tm_c_ausgefahren`); `None` for a value that is no named state.
pub fn telemetry_choice(state: &State, key: &str) -> Option<String> {
    Some(state.get(FIELD_TELEMETRY)?.get(key)?.get("auswahl")?.as_str()?.to_string())
}

/// The direction of a heading `key` of the telemetry a state carries (`NW`), for the line of a dial.
pub fn telemetry_direction(state: &State, key: &str) -> Option<String> {
    Some(state.get(FIELD_TELEMETRY)?.get(key)?.get("richtung")?.as_str()?.to_string())
}

/// How the ring or bar of the value `key` looks: the tone of a supply's level, or the colour scale of a value with
/// a good middle.
pub fn telemetry_gauge(state: &State, key: &str) -> Option<TelemetryGauge> {
    use crate::telemetry::look::Tone;
    let field = state.get(FIELD_TELEMETRY)?.get(key)?;
    if let Some(scale) = field.get("skala").filter(|s| !s.is_null()) {
        let at = scale["stelle"].as_f64()? as f32;
        let stops = scale["stufen"]
            .as_array()?
            .iter()
            .filter_map(|stop| Some((stop.get(0)?.as_f64()? as f32, Tone::of(stop.get(1)?.as_str()?)?)))
            .collect::<Vec<_>>();
        return (!stops.is_empty()).then_some(TelemetryGauge::Scale { at, stops });
    }
    let tone = Tone::of(field.get("stufe")?.as_str()?)?;
    Some(TelemetryGauge::Level(tone))
}

/// The look of a value of the telemetry on the Stream Deck, as [`telemetry_gauge`] reads it.
#[derive(Clone, Debug, PartialEq)]
pub enum TelemetryGauge {
    /// A supply at this level.
    Level(crate::telemetry::look::Tone),
    /// The value at `at` (0 to 1) on a scale with these stops (place, tone).
    Scale { at: f32, stops: Vec<(f32, crate::telemetry::look::Tone)> },
}

/// Whether the switch `key` of the telemetry a state carries is on; `None` without it or for a value that is no
/// switch.
pub fn telemetry_on(state: &State, key: &str) -> Option<bool> {
    state.get(FIELD_TELEMETRY)?.get(key)?["an"].as_bool()
}

/// The keys a dial "Telemetriewert" turns through, from its settings: the list the player chose, only keys of the
/// catalogue, each once; the suggested list where none is chosen.
pub fn dial_values(settings: &Value) -> Vec<String> {
    dial_values_on(settings, None)
}

/// [`dial_values`] of a dial on the page `page` of a shipped profile (its name): without a list of the player, the
/// list of that page ([`page_dial_values`]); the suggested list where the page has none or is not known.
pub fn dial_values_on(settings: &Value, page: Option<&str>) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    if let Some(list) = settings.get(SETTING_VALUES).and_then(Value::as_array) {
        for key in list.iter().filter_map(Value::as_str) {
            if crate::telemetry::catalog::entry(key).is_some() && !keys.iter().any(|k| k == key) {
                keys.push(key.to_string());
            }
        }
    }
    if keys.is_empty() {
        let factory = page.and_then(page_dial_values).unwrap_or(SUGGESTED_DIAL);
        keys = factory.iter().map(|k| k.to_string()).collect();
    }
    keys
}

/// [`dial_values_on`] as the dial turns through it with the telemetry of `state`: a list of the factory leaves out the
/// values the game does not send while it sends others of the list (the health and the shields of a ship in LIVE
/// 4.10.3); the list of the player stays whole, and so does a list of which nothing comes.
pub fn dial_values_shown(settings: &Value, page: Option<&str>, state: Option<&State>) -> Vec<String> {
    let keys = dial_values_on(settings, page);
    let own = settings.get(SETTING_VALUES).and_then(Value::as_array).is_some_and(|list| {
        list.iter().filter_map(Value::as_str).any(|k| crate::telemetry::catalog::entry(k).is_some())
    });
    let Some(sent) = state.and_then(|s| s.get(FIELD_TELEMETRY)).filter(|_| !own) else { return keys };
    let there: Vec<String> = keys.iter().filter(|k| sent.get(k.as_str()).is_some()).cloned().collect();
    if there.is_empty() { keys } else { there }
}

/// The lists a dial "Telemetriewert" turns through on the pages of the shipped profiles, by the names of the pages
/// (German, English; a page whose name begins with one is that page). What the telemetry gives for the work of the
/// page: flight the speed, the fuel, the shields, the hull and the compass; a fight the shields, the hull, the weapons ready and
/// the countermeasures; mining and salvage (the stream has no values of the laser or the beam) the hull and shields
/// under the strain of the work, the height over the ground and the speed for the slow work close to it, the fuel for
/// the long way home; on foot what keeps the player alive; a ground vehicle the speed, the hull, the shields and the
/// heading; a turret the shields, the hull, the weapons ready and the countermeasures.
pub const PAGE_DIAL_VALUES: &[(&[&str], &[&str])] = &[
    (&["Flug", "Flight"], &["tempo", "wasserstoff", "quantum", "schilde", "zustand", "kompass"]),
    (&["Dogfight"], &["schilde", "zustand", "waffen_bereit", "taeuschkoerper", "stoerer", "tempo"]),
    (&["Bergbau", "Mining"], &["zustand", "schilde", "radarhoehe", "tempo", "wasserstoff", "quantum"]),
    (&["Bergung", "Salvage"], &["zustand", "schilde", "radarhoehe", "tempo", "wasserstoff", "quantum"]),
    (
        &["Zu Fuß", "On Foot"],
        &["gesundheit", "sauerstoff", "hunger", "durst", "koerpertemperatur", "aussentemperatur", "strahlung"],
    ),
    (&["Fahrzeug", "Vehicle"], &["tempo", "zustand", "schilde", "kurs"]),
    (&["Geschütz", "Turret"], &["schilde", "zustand", "waffen_bereit", "taeuschkoerper", "stoerer"]),
];

/// The list of [`PAGE_DIAL_VALUES`] of the page with this name; `None` for a page without one (start, emotes, info).
pub fn page_dial_values(page: &str) -> Option<&'static [&'static str]> {
    let page = page.trim();
    PAGE_DIAL_VALUES.iter().find(|(names, _)| names.iter().any(|n| page.starts_with(n))).map(|(_, values)| *values)
}

/// The setting of a game action dial: which value of the telemetry it shows in place of its symbol. Missing or
/// [`SHOWN_AUTO`]: the value that belongs to its game action ([`auto_value`]); [`SHOWN_NONE`]: none; otherwise the
/// key of a value of the catalogue.
pub const SETTING_SHOWN: &str = "anzeige";
pub const SHOWN_AUTO: &str = "automatisch";
pub const SHOWN_NONE: &str = "keiner";

/// The value of the telemetry that belongs to a game action of a dial (also as `actionmap.action`): what the turn
/// changes or watches. `None` where the stream has no value for it (lasers, targets, missiles, the camera …).
pub fn auto_value(action: &str) -> Option<&'static str> {
    let plain = action.split_once('.').map_or(action, |(_, plain)| plain);
    let starts = |prefix: &str| plain.starts_with(prefix);
    if starts("v_ifcs_speed_limiter_") {
        Some("tempo")
    } else if starts("v_engineering_assignment_shields_") || moves_shield_faces(plain) {
        Some("schilde")
    } else if starts("v_engineering_assignment_engine_") {
        Some("strom_triebwerke")
    } else if starts("v_engineering_assignment_weapons_") {
        Some("strom_waffen")
    } else if starts("v_cooler_throttle_") {
        Some("strom_kuehler")
    } else {
        None
    }
}

/// The value a game action dial shows, from its settings ([`SETTING_SHOWN`]) and its game actions.
pub fn shown_value(settings: &Value, actions: &[String]) -> Option<String> {
    match settings.get(SETTING_SHOWN).and_then(Value::as_str).unwrap_or(SHOWN_AUTO) {
        SHOWN_AUTO => actions.iter().find_map(|a| auto_value(a)).map(String::from),
        SHOWN_NONE => None,
        key => crate::telemetry::catalog::entry(key).map(|e| e.key.to_string()),
    }
}

/// The place in a list of `count` values after turning `ticks` from `at` (around at both ends).
pub fn turned(at: usize, ticks: i64, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let count = count as i64;
    ((at as i64 % count + ticks % count + count) % count) as usize
}

/// The short names of the game actions on the keys of the profiles, `[de, en]` by action.
const SHORT_NAMES: &str = include_str!("../../../streamdeck-plugin/kurznamen.json");

/// The short name of the game action `action` (also as `actionmap.action`) in `lang`, as the profiles show it;
/// `None` for an action without one.
pub fn short_name(action: &str, lang: crate::language::Lang) -> Option<&'static str> {
    static TABLE: std::sync::OnceLock<std::collections::HashMap<String, [String; 2]>> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let source: Value = serde_json::from_str(SHORT_NAMES).expect("kurznamen.json");
        source["aktionen"]
            .as_object()
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(|(action, names)| {
                        Some((action.clone(), [names[0].as_str()?.to_string(), names[1].as_str()?.to_string()]))
                    })
                    .collect()
            })
            .unwrap_or_default()
    });
    let plain = action.split_once('.').map_or(action, |(_, plain)| plain);
    let names = table.get(plain)?;
    Some(if lang == crate::language::Lang::En { names[1].as_str() } else { names[0].as_str() })
}

/// The name of a game action as the deck and its page show it: the name of the game where it has one in `lang`
/// (`own_text`), else the short name of the profiles as the profiles write it ([`written`]), else what the game has
/// (English or technical); on one line.
pub fn game_action_name(action: &str, game_name: &str, own_text: bool, lang: crate::language::Lang) -> String {
    match if own_text { None } else { short_name(action, lang) } {
        Some(short) => crate::controls::one_line(&written(short, lang)),
        None => crate::controls::one_line(game_name),
    }
}

/// Words after the first that stay small in a short name.
const SMALL_WORDS: [&str; 17] = [
    "scannen",
    "sperren",
    "an/aus",
    "wischen",
    "anfordern",
    "zurück",
    "wechseln",
    "laden",
    "bündeln",
    "anpassen",
    "brechen",
    "zerlegen",
    "links",
    "rechts",
    "mitte",
    "reset",
    "euch",
];

/// Short names and words written as they are.
const FIXED_WORDS: [(&str, &str); 16] = [
    ("GRÜSSEN", "Grüßen"),
    ("VTOL", "VTOL"),
    ("NAV", "NAV"),
    ("SCM", "SCM"),
    ("E.S.P.", "E.S.P."),
    ("PIT-MENÜ", "PIT-Menü"),
    ("PIT MENU", "PIT Menu"),
    ("MOBIGLAS", "mobiGlas"),
    ("3RD", "3rd"),
    ("ON/OFF", "on/off"),
    ("CRUISE", "Cruise"),
    ("AUEC", "aUEC"),
    ("FAQ", "FAQ"),
    ("GITHUB", "GitHub"),
    ("BALKEN = HIER", "Balken = hier"),
    ("BAR = HERE", "Bar = here"),
];

/// A short name of the profiles (written in capitals in `kurznamen.json`) as the key pictures of the profiles write
/// it: each word with a capital first letter, also after a hyphen; some words after the first small (`MUNITION
/// BÜNDELN` → `Munition bündeln`), some written as they are (`MOBIGLAS` → `mobiGlas`).
pub fn written(text: &str, lang: crate::language::Lang) -> String {
    let fixed = |word: &str| FIXED_WORDS.iter().find(|(from, _)| *from == word).map(|(_, to)| (*to).to_string());
    if let Some(whole) = fixed(text) {
        return whole;
    }
    let english = lang == crate::language::Lang::En;
    let words: Vec<String> = text
        .split(' ')
        .enumerate()
        .map(|(i, word)| {
            if let Some(kept) = fixed(word) {
                return kept;
            }
            let low = word.to_lowercase();
            if i > 0
                && (SMALL_WORDS.contains(&low.as_str())
                    || (english && matches!(low.as_str(), "on/off" | "left" | "right")))
            {
                return low;
            }
            low.split('-')
                .map(|part| {
                    let mut chars = part.chars();
                    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
                })
                .collect::<Vec<_>>()
                .join("-")
        })
        .collect();
    words.join(" ")
}

/// A version of VerseKit as a key writes it: `5.7.0-beta.6` → `5.7.0 · Beta 6`, `5.7.0` stays.
pub fn version_word(version: &str) -> String {
    match version.split_once('-') {
        Some((numbers, rest)) => {
            let (stage, number) = rest.split_once('.').unwrap_or((rest, ""));
            // `rc` is written RC, `beta` Beta.
            let stage: String = if stage.len() <= 2 {
                stage.to_ascii_uppercase()
            } else {
                stage.chars().enumerate().map(|(i, c)| if i == 0 { c.to_ascii_uppercase() } else { c }).collect()
            };
            if number.is_empty() { format!("{numbers} · {stage}") } else { format!("{numbers} · {stage} {number}") }
        }
        None => version.to_string(),
    }
}

/// Does the game action `action` (also as `actionmap.action`) play only with a weapon drawn? The hand signals of the
/// emotes (`emote_cs_yes`, `emote_cs_stop` …, on the number block in the factory setting) do; the game does nothing
/// without one.
pub fn needs_weapon(action: &str) -> bool {
    let plain = action.split_once('.').map_or(action, |(_, plain)| plain);
    plain.starts_with("emote_cs_")
}

/// Does the game action `action` (also as `actionmap.action`) move the strength between the faces of the shield
/// (raise one face, reset all)? On a ship with a bubble shield it does nothing.
pub fn moves_shield_faces(action: &str) -> bool {
    let plain = action.split_once('.').map_or(action, |(_, plain)| plain);
    plain.starts_with("v_shield_raise_level_") || plain == "v_shield_reset_level"
}

/// The game actions that are dangerous by themselves (eject, emergency exit, self destruct, jettison): a key
/// with one of them sends it only after it was held, unless its profile says otherwise.
pub const DANGEROUS_ACTIONS: [&str; 4] =
    ["v_eject", "v_emergency_exit", "v_self_destruct", "v_jettison_volatile_cargo"];

/// Is the game action `action` (also as `actionmap.action`) dangerous by itself?
pub fn dangerous_by_itself(action: &str) -> bool {
    let plain = action.split_once('.').map_or(action, |(_, plain)| plain);
    DANGEROUS_ACTIONS.contains(&plain)
}

/// The answer of [`PATH_STOCK`]: every entry of the materials and of the goods and items of the own stock,
/// `{"posten": [{"name", "menge", "einheit": "scu" | "stueck", "ort", "qualitaet"}]}`. Reads the files, changes nothing.
pub fn stock_value(paths: &Paths) -> Value {
    use crate::stock;
    let data = crate::stock_data::StockData::load(|name| paths.app_file(name));
    let mut list = Vec::new();
    for (file, field) in [(stock::RAW_FILE, "material"), (stock::TRADE_FILE, "name")] {
        for entry in stock::load(&paths.app_file(file), "streamdeck.stock") {
            let name = entry.get(field).and_then(crate::jsonio::Value::as_str).unwrap_or("").trim();
            if name.is_empty() {
                continue;
            }
            let piece = stock::is_pieces(&entry) || (file == stock::RAW_FILE && data.is_piece(name));
            let place = entry.get("ort").and_then(crate::jsonio::Value::as_str).unwrap_or("").trim();
            let quality = stock::number_of(&entry, "qualitaet");
            list.push(json!({
                "name": name,
                "menge": stock::number_of(&entry, "menge"),
                "einheit": if piece { "stueck" } else { "scu" },
                "ort": place,
                "qualitaet": (quality > 0.0).then_some(quality),
            }));
        }
    }
    json!({"posten": list})
}

/// The field of the state with the figures of the key "Zahlen" (revenue and blueprints): `{"<id>": {"zahl": n,
/// "ungefaehr": bool, "von": n}}` by the ids of [`NUMBERS`], `null` while VerseKit has worked out nothing yet. `von` is
/// the total of the blueprints only.
pub const FIELD_NUMBERS: &str = "zahlen";
/// The ids of the figures a key or dial "Zahlen" can show: the revenue (income less spending) and the income of this
/// session, of today and of the last seven days, and the blueprints held of all, and those new in this session.
pub const NUMBERS: &[&str] = &[
    "umsatz_sitzung",
    "umsatz_heute",
    "umsatz_woche",
    "einnahmen_sitzung",
    "einnahmen_heute",
    "einnahmen_woche",
    "bauplaene_gesamt",
    "bauplaene_neu",
];
/// The figures a new dial "Zahlen" turns through.
pub const SUGGESTED_NUMBERS_DIAL: &[&str] =
    &["umsatz_sitzung", "umsatz_heute", "umsatz_woche", "bauplaene_gesamt", "bauplaene_neu"];
/// The figure a new key "Zahlen" shows.
pub const SUGGESTED_NUMBER: &str = "umsatz_heute";
/// The page a press on a blueprint figure opens (the catalog of the blueprints).
pub const PAGE_BLUEPRINTS: &str = "hf_liste";

/// Whether `id` is the id of a figure.
pub fn number_known(id: &str) -> bool {
    NUMBERS.contains(&id)
}

/// The text key of the name of the figure `id`.
pub fn number_name_key(id: &str) -> &'static str {
    match id {
        "umsatz_sitzung" => "sd_zahl_umsatz_sitzung",
        "umsatz_heute" => "sd_zahl_umsatz_heute",
        "umsatz_woche" => "sd_zahl_umsatz_woche",
        "einnahmen_sitzung" => "sd_zahl_einnahmen_sitzung",
        "einnahmen_heute" => "sd_zahl_einnahmen_heute",
        "einnahmen_woche" => "sd_zahl_einnahmen_woche",
        "bauplaene_gesamt" => "sd_zahl_bauplaene_gesamt",
        _ => "sd_zahl_bauplaene_neu",
    }
}

/// Whether the figure is about blueprints rather than money.
pub fn number_is_blueprints(id: &str) -> bool {
    id.starts_with("bauplaene_")
}

/// The page a press on the figure `id` opens: the finances for money, the catalog of the blueprints otherwise.
pub fn number_page(id: &str) -> &'static str {
    if number_is_blueprints(id) { PAGE_BLUEPRINTS } else { PAGE_FINANCES }
}

/// The figure a key "Zahlen" shows, from its settings: the one it chose, else the suggested one.
pub fn number_chosen(settings: &Value) -> String {
    settings
        .get(SETTING_VALUE)
        .and_then(Value::as_str)
        .filter(|id| number_known(id))
        .unwrap_or(SUGGESTED_NUMBER)
        .to_string()
}

/// The figures a dial "Zahlen" turns through, from its settings: the list the player chose, only known ids, each
/// once; the suggested list where none is chosen.
pub fn number_values(settings: &Value) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    if let Some(list) = settings.get(SETTING_VALUES).and_then(Value::as_array) {
        for id in list.iter().filter_map(Value::as_str) {
            if number_known(id) && !ids.iter().any(|i| i == id) {
                ids.push(id.to_string());
            }
        }
    }
    if ids.is_empty() {
        ids = SUGGESTED_NUMBERS_DIAL.iter().map(|id| id.to_string()).collect();
    }
    ids
}

/// The figure `id` a state carries, shown as the key writes it: `None` while the state has none.
pub fn number_of(state: &State, id: &str, lang: Lang) -> Option<(String, bool)> {
    let field = state.get(FIELD_NUMBERS)?.get(id)?;
    // Streamer mode: an amount of money is covered by the host and shows as a row of dots.
    if field.get("verborgen").and_then(Value::as_bool) == Some(true) {
        return Some(("•••".to_string(), false));
    }
    let number = field.get("zahl")?.as_f64()?;
    let approx = field.get("ungefaehr").and_then(Value::as_bool).unwrap_or(false);
    let text = match id {
        "umsatz_sitzung" | "umsatz_heute" | "umsatz_woche" => compact_signed(lang, number),
        "bauplaene_gesamt" => {
            let total = field.get("von")?.as_i64()?;
            format!("{}/{}", number as i64, total)
        }
        "bauplaene_neu" => compact_signed(lang, number),
        _ => compact_amount(lang, number),
    };
    Some((text, approx))
}

/// The field [`FIELD_NUMBERS`] with the amounts of money covered (`{"verborgen": true}` in place of the figure) while
/// streamer mode is on; the counts of the blueprints stay.
pub fn numbers_covered(numbers: &Value, covered: bool) -> Value {
    let (true, Value::Object(map)) = (covered, numbers) else { return numbers.clone() };
    let masked = map
        .iter()
        .map(|(id, field)| {
            let field = if number_is_blueprints(id) { field.clone() } else { json!({"verborgen": true}) };
            (id.clone(), field)
        })
        .collect();
    Value::Object(masked)
}

/// An amount in the short form of a key: below 1000 whole, then `k`, `M` and `B` with one decimal below ten
/// (`1,2M`); the sign only for a loss (`-1,2M`).
pub fn compact_amount(lang: Lang, value: f64) -> String {
    let mut shown = value.abs();
    let mut unit = 0;
    while unit < 3 && shown >= 999.5 {
        shown /= 1000.0;
        unit += 1;
    }
    // Beyond the largest unit the amount only says how big it is, so that it still fits the key.
    if shown >= 999.5 {
        return format!("{}999B+", if value < 0.0 { "-" } else { "" });
    }
    let mut text = if unit == 0 || shown >= 9.95 { format!("{shown:.0}") } else { format!("{shown:.1}") };
    if text.ends_with(".0") {
        text.truncate(text.len() - 2);
    }
    if lang == Lang::De {
        text = text.replace('.', ",");
    }
    let suffix = ["", "k", "M", "B"][unit];
    let sign = if value < 0.0 && text != "0" { "-" } else { "" };
    format!("{sign}{text}{suffix}")
}

/// [`compact_amount`] with a `+` for a gain.
pub fn compact_signed(lang: Lang, value: f64) -> String {
    let text = compact_amount(lang, value);
    if value > 0.0 && !text.starts_with('-') && text != "0" { format!("+{text}") } else { text }
}

/// The field of the state with the last ship of the running session: `{"name": text}`, or `null` without one.
pub const FIELD_SHIP: &str = "schiff";
/// The field of the state with the weapons the player carries on foot: `{"namen": [text, …]}`, the one in the hand
/// first, empty while none is known.
pub const FIELD_WEAPONS: &str = "waffen";
/// The field of the state with the weapons of the ship: `{"namen": [text, …]}`, one for each weapon fitted.
pub const FIELD_SHIP_WEAPONS: &str = "schiff_waffen";

/// The field [`FIELD_WEAPONS`] for the readable names of the weapons carried.
pub fn weapons_value(names: &[String]) -> Value {
    json!({ "namen": names })
}

/// The readable names of the weapons a state carries, the one in the hand first.
pub fn weapons_of(state: &State) -> Vec<String> {
    names_in(state, FIELD_WEAPONS)
}

/// The readable names of the weapons of the ship a state carries.
pub fn ship_weapons_of(state: &State) -> Vec<String> {
    names_in(state, FIELD_SHIP_WEAPONS)
}

/// The field of the state with the reward of the contract in view: `{"betrag": aUEC, "ca": bool}`, null while the
/// game data state none. `ca` marks a title that stands for contracts paying differently: the amount is the least.
pub const FIELD_CONTRACT_REWARD: &str = "auftrag_belohnung";

/// The field [`FIELD_CONTRACT_REWARD`] for a reward looked up.
pub fn contract_reward_value(reward: Option<crate::contract_rewards::Reward>) -> Value {
    reward.map_or(Value::Null, |r| json!({ "betrag": r.amount, "ca": r.approx }))
}

/// The reward of a state as it is written on the deck: the amount, or „ca.“ the least amount; `None` without one.
pub fn contract_reward_text(state: &State, lang: crate::language::Lang) -> Option<String> {
    let field = state.get(FIELD_CONTRACT_REWARD)?;
    let amount = crate::formats::money(lang, field["betrag"].as_i64()? as f64);
    Some(if field["ca"].as_bool()? {
        format!("{} {amount}", crate::language::t_in(lang, "sd_z_belohnung_ca"))
    } else {
        amount
    })
}

fn names_in(state: &State, field: &str) -> Vec<String> {
    state
        .get(field)
        .and_then(|v| v["namen"].as_array())
        .map(|list| list.iter().filter_map(|n| n.as_str().filter(|n| !n.is_empty()).map(String::from)).collect())
        .unwrap_or_default()
}

/// The page the ship dial opens.
pub const PAGE_SHIPS: &str = "hf_st_schiffe";

/// The field [`FIELD_SHIP`] for the readable name of a ship.
pub fn ship_value(name: Option<&str>) -> Value {
    name.map_or(Value::Null, |n| json!({ "name": n }))
}

/// The name of the ship a state carries; `None` without one.
pub fn ship_of(state: &State) -> Option<String> {
    state.get(FIELD_SHIP)?["name"].as_str().filter(|n| !n.is_empty()).map(String::from)
}

/// The field of the state that says whether all is ready: `{"spiel_laeuft": bool, "log_ok": bool | null,
/// "tasten_fehlen": n}` (`log_ok` is `null` while the watch of the log has not looked yet).
pub const FIELD_STATUS: &str = "status";

/// Whether all is ready, as the state carries it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Readiness {
    pub game_runs: bool,
    /// `None` while nobody looked yet.
    pub log_found: Option<bool>,
    /// Game actions on the deck without a key on the keyboard.
    pub keys_missing: usize,
}

impl Readiness {
    pub fn value(self) -> Value {
        json!({"spiel_laeuft": self.game_runs, "log_ok": self.log_found, "tasten_fehlen": self.keys_missing})
    }

    /// The readiness a state carries; `None` without it.
    pub fn of(state: &State) -> Option<Readiness> {
        let field = state.get(FIELD_STATUS)?;
        Some(Readiness {
            game_runs: field["spiel_laeuft"].as_bool()?,
            log_found: field["log_ok"].as_bool(),
            keys_missing: field["tasten_fehlen"].as_u64().unwrap_or(0) as usize,
        })
    }
}

/// A time left as a clock reads it: `12:05` (minutes and seconds), `1:02:05` from an hour on, as the page and the
/// overlay count down.
pub fn clock(seconds: u64) -> String {
    contested::countdown(i64::try_from(seconds).unwrap_or(i64::MAX))
}

/// The fields of the hangar in the state besides `offen` and `sekunden`: the phase and how far it has come (0 to 1).
pub const HANGAR_PHASE: &str = "phase";
pub const PROGRESS: &str = "fortschritt";

/// The phase of the hangar as the state names it.
pub fn phase_id(phase: contested::Phase) -> &'static str {
    match phase {
        contested::Phase::Closed => "zu",
        contested::Phase::Open => "offen",
        contested::Phase::Resetting => "reset",
    }
}

/// The phase of the hangar in the `contested` field of the state; a VerseKit that does not name it only says
/// whether the hangar is open.
pub fn hangar_phase(cycle: &Value) -> Option<contested::Phase> {
    match cycle[HANGAR_PHASE].as_str() {
        Some("zu") => Some(contested::Phase::Closed),
        Some("offen") => Some(contested::Phase::Open),
        Some("reset") => Some(contested::Phase::Resetting),
        _ => cycle["offen"].as_bool().map(|open| if open { contested::Phase::Open } else { contested::Phase::Closed }),
    }
}

/// The word of the phase on a key.
pub fn phase_word(phase: contested::Phase) -> &'static str {
    match phase {
        contested::Phase::Closed => "sd_z_zu",
        contested::Phase::Open => "sd_z_offen",
        contested::Phase::Resetting => "sd_z_reset",
    }
}

/// What the time left runs to, as the page says it below the countdown.
pub fn phase_until(phase: contested::Phase) -> &'static str {
    match phase {
        contested::Phase::Closed => "s_cz_bis_offen",
        contested::Phase::Open => "s_cz_bis_zu",
        contested::Phase::Resetting => "s_cz_bis_neu",
    }
}

/// The field of the state with the running contracts, in the order of the bar of the overlay: each
/// `{"titel", "schritt", "erledigt", "von"}` (the objective now, or `null`; objectives done and in all, or `null`).
pub const FIELD_CONTRACTS: &str = "auftraege";

/// The field of the state with the number of running contracts, as the head of the bar of the overlay says it
/// ([`crate::live_contracts::running`]).
pub const FIELD_CONTRACT_COUNT: &str = "auftraege_zahl";

/// One running contract as the objective dial shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractCard {
    pub title: String,
    /// The first open objective.
    pub objective: Option<String>,
    /// Objectives done and in all.
    pub steps: Option<(usize, usize)>,
}

impl ContractCard {
    /// The number of the objective now among all: one past the ones done, at most all.
    pub fn step_now(&self) -> Option<(usize, usize)> {
        self.steps.map(|(done, all)| ((done + 1).min(all), all))
    }
}

/// The field [`FIELD_CONTRACTS`] of the running contracts of the bar.
pub fn contracts_value(lines: &[crate::live_contracts::Line]) -> Value {
    Value::Array(
        lines
            .iter()
            .map(|line| {
                json!({
                    "titel": line.title,
                    "schritt": line.current_goal(),
                    "erledigt": line.steps.map(|(done, _)| done),
                    "von": line.steps.map(|(_, all)| all),
                })
            })
            .collect(),
    )
}

/// The running contracts a state carries; empty without them.
pub fn contracts_of(state: &State) -> Vec<ContractCard> {
    state
        .get(FIELD_CONTRACTS)
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|item| {
                    let title = item["titel"].as_str()?.to_string();
                    let objective = item["schritt"].as_str().filter(|s| !s.is_empty()).map(String::from);
                    let steps = match (item["erledigt"].as_u64(), item["von"].as_u64()) {
                        (Some(done), Some(all)) if all > 0 => Some((done as usize, all as usize)),
                        _ => None,
                    };
                    Some(ContractCard { title, objective, steps })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The field of the state that says whether every game action key shows its key of the game: `true` or `false`.
pub const FIELD_KEYS_SHOWN: &str = "tasten_anzeigen";

/// The field of the state that says whether the start of the game switches to the profile of the plugin.
pub const FIELD_AUTO_PROFILE: &str = "auto_profil";
/// The setting of VerseKit behind [`FIELD_AUTO_PROFILE`]; on unless the player switches it off.
pub const SETTING_AUTO_PROFILE: &str = "streamdeck_auto_profil";
/// Setting: every game action key shows its key of the game small below its name (off: only the keys that ask for
/// it themselves).
pub const SETTING_KEYS_SHOWN: &str = "streamdeck_tasten_anzeigen";

// ------------------------------------------------------------ key file

/// What the plugin needs to reach the interface.
#[derive(Clone, PartialEq, Eq)]
pub struct KeyFile {
    pub port: u16,
    /// 64 lower-case hex characters.
    pub key: String,
    /// The process that serves the interface.
    pub pid: u32,
}

impl std::fmt::Debug for KeyFile {
    // The key never shows in a debug print.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyFile").field("port", &self.port).field("key", &"…").field("pid", &self.pid).finish()
    }
}

impl KeyFile {
    /// The file as text.
    pub fn to_text(&self) -> String {
        let value = json!({"version": PROTOCOL, "port": self.port, "schluessel": self.key, "pid": self.pid});
        serde_json::to_string_pretty(&value).unwrap_or_default()
    }

    /// The file read back; `None` for another version, a port 0, a key of another form.
    pub fn parse(text: &str) -> Option<KeyFile> {
        let value: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
        if value.get("version")?.as_u64()? != PROTOCOL {
            return None;
        }
        let port = u16::try_from(value.get("port")?.as_u64()?).ok().filter(|p| *p > 0)?;
        let key = value.get("schluessel")?.as_str()?.to_string();
        if !valid_key(&key) {
            return None;
        }
        let pid = value.get("pid").and_then(Value::as_u64).and_then(|p| u32::try_from(p).ok()).unwrap_or(0);
        Some(KeyFile { port, key, pid })
    }
}

/// A new key: 32 random bytes as 64 lower-case hex characters.
pub fn new_key() -> Option<String> {
    crate::hangar_inbox::new_token()
}

/// 64 lower-case hex characters.
pub fn valid_key(key: &str) -> bool {
    crate::hangar_inbox::valid_token(key)
}

/// Compares two secrets without stopping at the first difference.
pub fn same_secret(a: &str, b: &str) -> bool {
    crate::hangar_inbox::same_secret(a, b)
}

/// Where the key file lies.
pub fn key_file_path(paths: &Paths) -> String {
    paths.config_file(KEY_FILE)
}

/// The keys of the game actions the plugin last got from VerseKit, kept by the plugin beside the key file: it presses
/// them itself while VerseKit does not run.
pub const KEY_TABLE_FILE: &str = "streamdeck_tasten.json";

/// Where the plugin keeps [`KEY_TABLE_FILE`].
pub fn key_table_path(paths: &Paths) -> String {
    paths.config_file(KEY_TABLE_FILE)
}

/// The factory keys of the game actions as the game data of this computer state them, written by VerseKit beside
/// [`KEY_TABLE_FILE`]: the plugin takes them before those it was built with.
pub const GAME_KEYS_FILE: &str = "streamdeck_werk.json";

/// The factory keys the plugin is built with: how long each is held, and the names with an `actionmap` before a dot.
pub const BUILT_IN_GAME_KEYS: &str = include_str!("../../../streamdeck-plugin/werkstasten.json");

/// Where [`GAME_KEYS_FILE`] lies.
pub fn game_keys_path(paths: &Paths) -> String {
    paths.config_file(GAME_KEYS_FILE)
}

fn game_keys_value(text: &str) -> Value {
    serde_json::from_str(text.trim_start_matches('\u{feff}')).unwrap_or(Value::Null)
}

fn actions_in(text: &str) -> usize {
    game_keys_value(text)["aktionen"].as_object().map_or(0, Map::len)
}

/// The mark of the game data [`GAME_KEYS_FILE`] was written from.
pub fn game_keys_mark(paths: &Paths) -> Option<String> {
    let text = std::fs::read_to_string(game_keys_path(paths)).ok()?;
    game_keys_value(&text)["stand"].as_str().map(String::from)
}

/// The factory key of every action of `profile` that has a safe one: `id` → `{eingabe, halten, karte}`.
pub fn game_keys_of(profile: &crate::controls::Profile) -> Map<String, Value> {
    use crate::game_binding::{self, How};
    let all = crate::controls::view(crate::controls::View::All, &[], profile);
    let mut resolved = game_binding::resolve_all(&[], profile);
    // The names with an `actionmap` the shipped profiles press.
    let built_in = game_keys_value(BUILT_IN_GAME_KEYS);
    for name in built_in["aktionen"].as_object().into_iter().flatten().map(|(n, _)| n).filter(|n| n.contains('.')) {
        if game_binding::qualified(name, profile).0.is_some() && game_binding::known(name, &[], profile) {
            resolved.push(game_binding::resolve(name, &[], profile));
        }
    }
    resolved
        .iter()
        .filter_map(|r| {
            let How::Keyboard { input, .. } = &r.how else { return None };
            if crate::streamdeck_fill::unsafe_input(&all, input) {
                return None;
            }
            let timing = profile.timing_of(&r.action).word();
            Some((r.action.clone(), json!({"eingabe": input, "halten": timing, "karte": r.group})))
        })
        .collect()
}

/// Writes [`GAME_KEYS_FILE`] from `profile`, read from the game data of the mark `mark`. A profile that gives nothing
/// or far fewer keys than the file so far (or than the built in ones) leaves the file as it is and says so in the
/// error log. Whether it was written.
pub fn write_game_keys(paths: &Paths, profile: &crate::controls::Profile, mark: &str) -> bool {
    let target = game_keys_path(paths);
    let keys = game_keys_of(profile);
    let kept = std::fs::read_to_string(&target).map_or(0, |t| actions_in(&t));
    let before = if kept == 0 { actions_in(BUILT_IN_GAME_KEYS) } else { kept };
    if crate::list_guard::refuses("streamdeck.game_keys", "Stream Deck", keys.len(), before) {
        return false;
    }
    let text =
        serde_json::to_string_pretty(&json!({"fassung": 1, "stand": mark, "aktionen": keys})).unwrap_or_default();
    match write_beside_key(&target, &text) {
        Ok(()) => true,
        Err(error) => {
            if !crate::writeguard::refused(&error) {
                crate::errors::record("streamdeck.game_keys_write", &error);
            }
            false
        }
    }
}

/// Writes the key file (whole or not at all).
///
/// # Errors
///
/// The error of the writing.
pub fn write_key_file(paths: &Paths, file: &KeyFile) -> io::Result<()> {
    write_key_file_at(&key_file_path(paths), file)
}

/// Writes a key file to `target` (whole or not at all).
///
/// # Errors
///
/// The error of the writing.
pub fn write_key_file_at(target: &str, file: &KeyFile) -> io::Result<()> {
    write_beside_key(target, &file.to_text())
}

/// Writes a file of the folder of the key file (whole or not at all). That folder lies outside the data folder and
/// is not there before the first write on a computer.
fn write_beside_key(target: &str, text: &str) -> io::Result<()> {
    if let Some(folder) = std::path::Path::new(target).parent() {
        crate::jsonio::make_dirs(&folder.to_string_lossy())?;
    }
    crate::jsonio::write_text_atomic(target, text, crate::jsonio::Newline::Keep)
}

/// Removes the key file, if it is the one of `pid` (another process may have written its own since).
pub fn remove_key_file(paths: &Paths, pid: u32) {
    remove_key_file_at(&key_file_path(paths), pid);
}

/// Removes the key file `target`, if it is the one of `pid`.
pub fn remove_key_file_at(target: &str, pid: u32) {
    let ours =
        std::fs::read_to_string(target).ok().and_then(|text| KeyFile::parse(&text)).is_some_and(|f| f.pid == pid);
    if ours {
        let _ = crate::jsonio::remove_file(target);
    }
}

/// Reads the key file; `None` when there is none or it is not valid.
pub fn read_key_file(paths: &Paths) -> Option<KeyFile> {
    read_key_file_at(&key_file_path(paths))
}

/// Reads the key file `target`; `None` when there is none or it is not valid.
pub fn read_key_file_at(target: &str) -> Option<KeyFile> {
    std::fs::read_to_string(target).ok().and_then(|text| KeyFile::parse(&text))
}

/// The folder in the per-user temporary folder where a run on a copy of the data leaves its key file.
pub const TEST_KEY_FOLDER: &str = "VerseKit-Testfassung";

/// Where a run on a copy of the data (`--daten`) leaves its key file for the plugin, below the per-user folder
/// `base`: a folder of its own, never the configuration folder of the real data, which the plugin reads first.
pub fn test_key_file_in(base: &std::path::Path) -> String {
    base.join(TEST_KEY_FOLDER).join(KEY_FILE).to_string_lossy().into_owned()
}

/// [`test_key_file_in`] for the folder of this system that only the user can read: the temporary folder of Windows;
/// where there is none (Linux without `XDG_RUNTIME_DIR`, whose `/tmp` is shared) there is no such file.
pub fn test_key_file() -> Option<String> {
    #[cfg(windows)]
    {
        Some(test_key_file_in(&std::env::temp_dir()))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_RUNTIME_DIR")
            .filter(|dir| !dir.is_empty())
            .map(|dir| test_key_file_in(std::path::Path::new(&dir)))
    }
}

/// The key file the plugin works with: the one of the real data while something answers on its port (`answers`),
/// else the one a run on a copy of the data left (`test`, [`test_key_file`]) while something answers on its port, else
/// whatever the real data left (a stale file is still told as one), else the other. The run on the real data always
/// goes first, so a forgotten test run never takes the keys from it.
pub fn find_key_file(paths: &Paths, test: Option<&str>, answers: impl Fn(&KeyFile) -> bool) -> Option<KeyFile> {
    let real = read_key_file(paths);
    if real.as_ref().is_some_and(&answers) {
        return real;
    }
    let other = test.and_then(read_key_file_at);
    if other.as_ref().is_some_and(&answers) {
        return other;
    }
    real.or(other)
}

/// Why game actions cannot be pressed with the rights the programs run with, from whether VerseKit and whether the
/// game run with administrator rights (`None`: unknown): `"admin"` while VerseKit does, `"spiel_admin"` while only the
/// game does (Windows keeps the keys of a program without the rights out of one with them), else none.
pub fn rights_block(verse_kit: Option<bool>, game: Option<bool>) -> Option<&'static str> {
    if verse_kit == Some(true) {
        Some("admin")
    } else if game == Some(true) {
        Some("spiel_admin")
    } else {
        None
    }
}

/// The file the plugin is installed from, beside the program of VerseKit.
pub const PLUGIN_FILE: &str = "VerseKit.streamDeckPlugin";
/// Where the Stream Deck program is offered.
pub const ELGATO_URL: &str = "https://www.elgato.com/downloads";

/// Is the Stream Deck program of Elgato installed? See [`app_found`].
pub fn app_installed(host: &crate::paths::Host) -> bool {
    app_found(host).is_some()
}

/// Where the Stream Deck program was found: its program file or, found only by its data, its data folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppFound {
    pub path: String,
    /// How: `programme`, `app_paths`, `deinstallation`, `prozess`, `daten`.
    pub by: &'static str,
}

/// What the system says about the Stream Deck program, gathered by [`app_found`].
#[derive(Clone, Debug, Default)]
pub struct AppHints {
    /// The folders of the programs (`ProgramFiles`, `ProgramW6432`).
    pub program_folders: Vec<String>,
    /// The program files the registry names under `App Paths\StreamDeck.exe`.
    pub app_paths: Vec<String>,
    /// The folders the uninstall entries named „Stream Deck“ give (`InstallLocation`).
    pub uninstall: Vec<String>,
    /// The program file of a running `StreamDeck.exe`.
    pub running: Option<String>,
    /// The data folder `%APPDATA%\Elgato\StreamDeck`.
    pub data_folder: Option<String>,
}

/// The Stream Deck program by the hints, the first that holds: the folder under the programs, the registry, a
/// running process, then its data folder (installed elsewhere, where the program file is not known). The plugin is
/// installed by opening its file, which works wherever the program lies.
pub fn app_from(
    hints: &AppHints,
    is_file: impl Fn(&std::path::Path) -> bool,
    is_dir: impl Fn(&std::path::Path) -> bool,
) -> Option<AppFound> {
    use std::path::Path;
    let exe = "StreamDeck.exe";
    let found = |path: std::path::PathBuf, by| Some(AppFound { path: path.to_string_lossy().into_owned(), by });
    for base in &hints.program_folders {
        let path = Path::new(base).join("Elgato").join("StreamDeck").join(exe);
        if is_file(&path) {
            return found(path, "programme");
        }
    }
    for file in &hints.app_paths {
        let path = Path::new(file.trim().trim_matches('"'));
        if is_file(path) {
            return found(path.to_path_buf(), "app_paths");
        }
    }
    for folder in &hints.uninstall {
        let path = Path::new(folder.trim().trim_matches('"')).join(exe);
        if is_file(&path) {
            return found(path, "deinstallation");
        }
    }
    if let Some(running) = &hints.running {
        return found(Path::new(running).to_path_buf(), "prozess");
    }
    hints
        .data_folder
        .as_deref()
        .filter(|f| is_dir(Path::new(f)))
        .and_then(|f| found(Path::new(f).to_path_buf(), "daten"))
}

/// Looks for the Stream Deck program: under the programs, in the registry (`App Paths`, the uninstall entries), as
/// a running process and by its data folder ([`app_from`]).
pub fn app_found(host: &crate::paths::Host) -> Option<AppFound> {
    let hints = AppHints {
        program_folders: ["ProgramFiles", "ProgramW6432"]
            .iter()
            .filter_map(|n| host.var_set(n).map(String::from))
            .collect(),
        data_folder: host
            .var_set("APPDATA")
            .map(|a| std::path::Path::new(a).join("Elgato").join("StreamDeck").to_string_lossy().into_owned()),
        ..AppHints::default()
    };
    #[cfg(windows)]
    let hints = {
        let mut hints = hints;
        use crate::paths::registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, open};
        for root in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
            if let Some(key) = open(root, r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\StreamDeck.exe") {
                hints.app_paths.extend(key.value(""));
            }
            for list in [
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
                r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            ] {
                let Some(key) = open(root, list) else { continue };
                for index in 0..key.subkey_count().unwrap_or(0) {
                    let Some(entry) = key.enum_key(index).and_then(|name| key.sub(&name)) else { continue };
                    if entry.value("DisplayName").is_some_and(|n| n.to_ascii_lowercase().contains("stream deck")) {
                        hints.uninstall.extend(entry.value("InstallLocation").filter(|l| !l.trim().is_empty()));
                    }
                }
            }
        }
        hints.running = running_program("streamdeck.exe");
        hints
    };
    app_from(&hints, std::path::Path::is_file, std::path::Path::is_dir)
}

/// The folders where the Stream Deck program keeps its profiles (`%APPDATA%\Elgato\StreamDeck\ProfilesV3`, the
/// older `ProfilesV2`).
pub fn elgato_profile_folders(host: &crate::paths::Host) -> Vec<std::path::PathBuf> {
    let Some(appdata) = host.var_set("APPDATA") else { return Vec::new() };
    let base = std::path::Path::new(appdata).join("Elgato").join("StreamDeck");
    ["ProfilesV3", "ProfilesV2"].iter().map(|name| base.join(name)).collect()
}

/// A profile of the Stream Deck program, as the `manifest.json` of its folder says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElgatoProfile {
    pub name: String,
    /// The device it belongs to (`Device.UUID`).
    pub device: String,
    /// The program it is bound to (`AppIdentifier`), empty when none.
    pub app: String,
    /// When its manifest was written (nanoseconds since 1970).
    pub changed: u128,
    /// The edition of the shipped profile it was installed from (`PreconfiguredName`); 0 for a profile that no
    /// plugin brought.
    pub edition: u32,
    /// The kind of device the shipped profile was made for (see [`profile_base`]); `None` for any other profile.
    pub base: Option<&'static str>,
}

/// The kinds of device with a profile of their own: the kind (as `deviceInfo.type` and the manifest say), the name
/// of the shipped file without the language, and the model the Stream Deck program writes into such a profile
/// (`None` while no profile of that kind was exported). The model of the + XL comes from the standard profile of
/// the Stream Deck program, not yet from a device. A kind whose size the player sets has a line per size
/// ([`PROFILE_SIZES`]); the first line of a kind is the one a device without a size gets.
pub const PROFILE_DEVICES: [(u64, &str, Option<&str>); 14] = [
    (0, "VerseKit-StreamDeck-MK2", Some("20GBA9901")),
    (1, "VerseKit-StreamDeck-Mini", Some("20GAI9901")),
    (2, "VerseKit-StreamDeck-XL", Some("20GAT9901")),
    (3, "VerseKit-StreamDeck-Mobile", Some("VSD2/WiFi")),
    (7, "VerseKit-StreamDeck-Plus", Some("20GBD9901")),
    (9, "VerseKit-StreamDeck-Neo", Some("20GBJ9901")),
    (13, "VerseKit-StreamDeck-PlusXL", Some("20GBX9901")),
    (3, "VerseKit-StreamDeck-Mobile5x3", Some("VSD2/WiFi")),
    (3, "VerseKit-StreamDeck-Mobile3x4", Some("VSD2/WiFi")),
    (3, "VerseKit-StreamDeck-Mobile3x2", Some("VSD2/WiFi")),
    (11, "VerseKit-StreamDeck-Virtual8x4", Some("UI Stream Deck")),
    (11, "VerseKit-StreamDeck-Virtual5x3", Some("UI Stream Deck")),
    (11, "VerseKit-StreamDeck-Virtual3x4", Some("UI Stream Deck")),
    (11, "VerseKit-StreamDeck-Virtual3x2", Some("UI Stream Deck")),
];

/// The size (columns, rows) of each profile of a kind whose size the player sets: Stream Deck Mobile and the virtual
/// deck.
pub const PROFILE_SIZES: [(&str, (u64, u64)); 8] = [
    ("VerseKit-StreamDeck-Mobile", (8, 4)),
    ("VerseKit-StreamDeck-Mobile5x3", (5, 3)),
    ("VerseKit-StreamDeck-Mobile3x4", (3, 4)),
    ("VerseKit-StreamDeck-Mobile3x2", (3, 2)),
    ("VerseKit-StreamDeck-Virtual8x4", (8, 4)),
    ("VerseKit-StreamDeck-Virtual5x3", (5, 3)),
    ("VerseKit-StreamDeck-Virtual3x4", (3, 4)),
    ("VerseKit-StreamDeck-Virtual3x2", (3, 2)),
];

/// The name of the first profile shipped for a kind of device, without the language; `None` for a kind without one.
pub fn profile_base(kind: u64) -> Option<&'static str> {
    profile_bases(kind).next()
}

/// The names of all profiles shipped for a kind of device: one, or one per size.
pub fn profile_bases(kind: u64) -> impl Iterator<Item = &'static str> {
    PROFILE_DEVICES.iter().filter(move |(k, _, _)| *k == kind).map(|(_, base, _)| *base)
}

/// The kinds of device with a profile, each once in the order of [`PROFILE_DEVICES`], with their first profile.
pub fn profile_kinds() -> impl Iterator<Item = (u64, &'static str)> {
    PROFILE_DEVICES.iter().filter(|(kind, base, _)| profile_base(*kind) == Some(*base)).map(|(k, base, _)| (*k, *base))
}

/// The kind of device of a profile (see [`profile_base`]).
fn kind_of_base(base: &str) -> Option<u64> {
    PROFILE_DEVICES.iter().find(|(_, b, _)| *b == base).map(|(kind, _, _)| *kind)
}

/// Whether the player sets the size of this kind of device.
pub fn resizable(kind: u64) -> bool {
    profile_bases(kind).nth(1).is_some()
}

/// The profile for a device of a kind and a size (columns, rows), without the language: of a kind whose size the
/// player sets the largest that fits, `None` where even the smallest does not. Without a size it is the first one of
/// the kind; for every other kind the size does not count.
pub fn profile_base_for(kind: u64, size: Option<(u64, u64)>) -> Option<&'static str> {
    let Some((columns, rows)) = size.filter(|_| resizable(kind)) else { return profile_base(kind) };
    let of_kind: Vec<&str> = profile_bases(kind).collect();
    PROFILE_SIZES
        .iter()
        .filter(|(base, (c, r))| of_kind.contains(base) && *c <= columns && *r <= rows)
        .max_by_key(|(_, (c, r))| c * r)
        .map(|(base, _)| *base)
}

/// A device with a profile of its own as the plugin tells it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeckDevice {
    pub id: String,
    pub name: String,
    /// The kind (`deviceInfo.type`).
    pub kind: Option<u64>,
    /// Columns and rows of its keys, where the Stream Deck program says them.
    pub size: Option<(u64, u64)>,
}

impl DeckDevice {
    /// The profile it gets ([`profile_base_for`]).
    pub fn base(&self) -> Option<&'static str> {
        profile_base_for(self.kind?, self.size)
    }

    /// As the command and the report carry it.
    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id, "name": self.name, "art": self.kind,
            "spalten": self.size.map(|s| s.0), "zeilen": self.size.map(|s| s.1),
        })
    }
}

/// The edition of the shipped profiles. The Stream Deck program never updates an installed profile, and the plugin
/// can only give its own keys other settings (its tables of key updates). A layout it cannot bring that way
/// (new keys, another kind of action, other pages) needs a new edition: the files get the name of
/// [`shipped_profile`] with the edition, the program knows no profile of that name, and the switch the plugin offers
/// once per device and edition makes it ask whether to install it. The old profile stays until the player removes it.
/// Every change of a shipped profile raises the number (a test of the plugin's `pack` holds the two together).
pub const PROFILE_EDITION: u32 = 13;

/// The edition of every profile whose content did not change since: its device is not asked again.
const KEPT_EDITION: u32 = 11;

/// The profiles that changed after [`KEPT_EDITION`]. A profile that changes is listed here with the same change.
const CHANGED_SINCE: [&str; 11] = [
    "-XL",
    "-Mobile",
    "-Virtual8x4",
    "-MK2",
    "-Mini",
    "-Mobile5x3",
    "-Mobile3x4",
    "-Mobile3x2",
    "-Virtual5x3",
    "-Virtual3x4",
    "-Virtual3x2",
];

/// The edition of the profile of a kind of device (`base`) when the newest one is `edition`: a profile that did not
/// change keeps its number, so only the devices with a new layout are offered it.
pub fn edition_for(base: &str, edition: u32) -> u32 {
    if CHANGED_SINCE.iter().any(|end| base.ends_with(end)) { edition } else { edition.min(KEPT_EDITION) }
}

/// The file name (without extension) of the profile shipped for a kind of device (`base`, see [`profile_base`]) in
/// a language and an edition; the first edition has no number.
pub fn shipped_profile(base: &str, lang: Lang, edition: u32) -> String {
    let lang = if lang == Lang::En { "EN" } else { "DE" };
    let edition = edition_for(base, edition);
    if edition <= 1 { format!("{base}-{lang}") } else { format!("{base}-{lang}-{edition}") }
}

/// The kind of device (as [`profile_base`] names it) of a shipped profile, from its `PreconfiguredName`.
fn base_of(preconfigured: &str) -> Option<&'static str> {
    let name = preconfigured.strip_prefix("profiles/")?;
    PROFILE_DEVICES
        .iter()
        .map(|(_, base, _)| *base)
        .find(|base| name.strip_prefix(base).is_some_and(|rest| rest.starts_with('-')))
}

/// The kinds of device whose installed shipped profiles are all older than `edition`: one name per kind, sorted.
/// The Stream Deck program never updates an installed profile, so these players still see the old one. A current
/// profile of another size counts for the device too.
pub fn outdated_profiles(profiles: &[ElgatoProfile], edition: u32) -> Vec<&'static str> {
    let mut outdated: Vec<&'static str> = profiles
        .iter()
        .filter_map(|p| p.base.map(|base| (p.device.as_str(), base)))
        .filter(|(device, base)| {
            let kind = kind_of_base(base);
            !profiles.iter().any(|p| {
                p.device == *device
                    && p.base.is_some_and(|b| kind_of_base(b) == kind && p.edition >= edition_for(b, edition))
            })
        })
        .map(|(_, base)| base)
        .collect();
    outdated.sort_unstable();
    outdated.dedup();
    outdated
}

/// The folder of the profiles the installed plugin brought (`%APPDATA%\Elgato\StreamDeck\Plugins\…\profiles`).
pub fn installed_profiles_folder(host: &crate::paths::Host) -> Option<std::path::PathBuf> {
    let appdata = host.var_set("APPDATA")?;
    let plugins = std::path::Path::new(appdata).join("Elgato").join("StreamDeck").join("Plugins");
    Some(plugins.join(format!("{PLUGIN_UUID}.sdPlugin")).join("profiles"))
}

/// The profile files to open for these kinds of device, out of the installed plugin's folder; `None` while one of
/// them is not there, which means the installed plugin is older: then the plugin file is what has to be opened.
pub fn profile_files(
    folder: &std::path::Path,
    bases: &[&str],
    lang: Lang,
    edition: u32,
) -> Option<Vec<std::path::PathBuf>> {
    let files: Vec<std::path::PathBuf> = bases
        .iter()
        .map(|base| folder.join(format!("{}.streamDeckProfile", shipped_profile(base, lang, edition))))
        .collect();
    (!files.is_empty() && files.iter().all(|file| file.is_file())).then_some(files)
}

/// The edition a `PreconfiguredName` such as `profiles/VerseKit-StreamDeck-XL-DE-7` names (the first has no number).
fn edition_of(preconfigured: &str) -> u32 {
    match preconfigured.strip_prefix("profiles/VerseKit-") {
        Some(rest) => rest.rsplit('-').next().and_then(|n| n.parse().ok()).unwrap_or(1),
        None => 0,
    }
}

/// The profiles in the folders `*.sdProfile` of `folders`; folders without a readable manifest are left out.
pub fn elgato_profiles(folders: &[std::path::PathBuf]) -> Vec<ElgatoProfile> {
    let mut out = Vec::new();
    for folder in folders {
        let Ok(entries) = std::fs::read_dir(folder) else { continue };
        for entry in entries.flatten() {
            if !entry.file_name().to_string_lossy().to_ascii_lowercase().ends_with(".sdprofile") {
                continue;
            }
            let manifest = entry.path().join("manifest.json");
            let Ok(text) = std::fs::read_to_string(&manifest) else { continue };
            let Ok(value) = serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}')) else { continue };
            let changed = std::fs::metadata(&manifest)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_nanos());
            out.push(ElgatoProfile {
                name: value["Name"].as_str().unwrap_or("").to_string(),
                device: value["Device"]["UUID"].as_str().unwrap_or("").to_string(),
                app: value["AppIdentifier"].as_str().unwrap_or("").to_string(),
                changed,
                edition: edition_of(value["PreconfiguredName"].as_str().unwrap_or("")),
                base: base_of(value["PreconfiguredName"].as_str().unwrap_or("")),
            });
        }
    }
    out
}

/// Is the profile bound to the game?
fn bound_to_game(profile: &ElgatoProfile) -> bool {
    profile.app.to_ascii_lowercase().ends_with("starcitizen.exe")
}

/// The old VerseKit profiles of one device beside the one to keep there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OldProfiles {
    /// The device (`Device.UUID` of the manifests).
    pub device: String,
    /// The kind of device of the old profiles (see [`profile_base`]).
    pub base: &'static str,
    /// The profile to keep.
    pub keep: String,
    /// The profiles that can go, sorted by name.
    pub old: Vec<String>,
    /// Is one of the old ones bound to the game? Then it may show instead of the kept one.
    pub bound: bool,
}

/// The old profiles of every device that has some, in the order of [`PROFILE_DEVICES`]. Of the profiles named
/// VerseKit on a device, the one in use is kept (bound to the game, else of the newest edition, else written last).
/// Old is another one a plugin brought whose edition is not newer than the kept one's: a newer one and one the player
/// made are never said to go. A device whose size the player sets keeps one profile per size. VerseKit never removes
/// them itself.
pub fn old_profiles(profiles: &[ElgatoProfile]) -> Vec<OldProfiles> {
    let ours: Vec<&ElgatoProfile> = profiles.iter().filter(|p| p.name.starts_with("VerseKit")).collect();
    let sized = |base: Option<&'static str>| base.filter(|b| kind_of_base(b).is_some_and(resizable));
    let mut devices: Vec<(&str, Option<&'static str>)> =
        ours.iter().map(|p| (p.device.as_str(), sized(p.base))).collect();
    devices.sort_unstable();
    devices.dedup();
    let mut found = Vec::new();
    for (device, size) in devices {
        let here: Vec<&ElgatoProfile> = ours
            .iter()
            .copied()
            .filter(|p| p.device == device && (sized(p.base) == size || p.base.is_none()))
            .collect();
        let Some(kept) = here.iter().copied().max_by_key(|p| (bound_to_game(p), p.edition, p.changed)) else {
            continue;
        };
        let mut old: Vec<&ElgatoProfile> = here
            .iter()
            .copied()
            .filter(|p| !std::ptr::eq(*p, kept) && p.base.is_some() && p.edition <= kept.edition)
            .collect();
        old.sort_by(|a, b| a.name.cmp(&b.name));
        let Some(base) = old.first().and_then(|p| p.base) else { continue };
        found.push(OldProfiles {
            device: device.to_string(),
            base,
            keep: kept.name.clone(),
            old: old.iter().map(|p| p.name.clone()).collect(),
            bound: old.iter().any(|p| bound_to_game(p)),
        });
    }
    found.sort_by_key(|d| PROFILE_DEVICES.iter().position(|(_, base, _)| *base == d.base));
    found
}

/// The program file of a running process whose file is called `name` (small letters); `None` without one.
#[cfg(windows)]
pub(crate) fn running_program(name: &str) -> Option<String> {
    crate::game_start::note_process_list();
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    // SAFETY: a snapshot handle that is closed below.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return None;
    }
    // SAFETY: an all-zero entry is a valid empty one; its size is set as the call wants.
    let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
    let mut found = None;
    // SAFETY: `entry` carries its size; the snapshot is valid until closed.
    let mut more = unsafe { Process32FirstW(snapshot, &mut entry) } != 0;
    while more {
        let end = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
        if String::from_utf16_lossy(&entry.szExeFile[..end]).to_ascii_lowercase() == name {
            // SAFETY: the handle has the least rights and is closed below.
            let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID) };
            if !handle.is_null() {
                let mut buffer = [0u16; 1024];
                let mut size = buffer.len() as u32;
                // SAFETY: the buffer is as large as `size` says and lives during the call.
                if unsafe { QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &raw mut size) } != 0 {
                    found = Some(String::from_utf16_lossy(&buffer[..size as usize]));
                }
                // SAFETY: opened above.
                unsafe { CloseHandle(handle) };
            }
            if found.is_some() {
                break;
            }
        }
        // SAFETY: as above.
        more = unsafe { Process32NextW(snapshot, &mut entry) } != 0;
    }
    // SAFETY: the handle from above, closed once.
    unsafe { CloseHandle(snapshot) };
    found
}

/// The header a plugin names itself with. The Touch Portal plugin sends [`PLUGIN_TOUCH_PORTAL`]; the Stream Deck
/// plugin sends none. The interface tells the two apart by it in its report ([`REPORT_TOUCH_PORTAL`]).
pub const PLUGIN_HEADER: &str = "X-VerseKit-Plugin";
pub const PLUGIN_TOUCH_PORTAL: &str = "touchportal";
/// The field of the report that says whether the Touch Portal plugin asks (`verbunden` is the Stream Deck plugin).
pub const REPORT_TOUCH_PORTAL: &str = "verbunden_touchportal";

/// The plugin file beside the running program; `None` where there is none.
pub fn plugin_file() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let file = exe.parent()?.join(PLUGIN_FILE);
    file.is_file().then(|| file.to_string_lossy().into_owned())
}

/// The setting that remembers the version of the plugin file VerseKit opened once by itself after an update, so it
/// does not open it again (the player may have declined it in the Stream Deck program).
pub const SETTING_PLUGIN_OFFERED: &str = "streamdeck_plugin_angeboten";

/// The setting with the last asking for the plugin file: the version it brought and when (`version|seconds`).
pub const SETTING_PLUGIN_ASKED: &str = "streamdeck_plugin_gefragt";
/// The setting with the askings for a shipped profile: `base|edition|seconds|who`, separated by `;`. `who` is
/// [`BY_VERSEKIT`] or [`BY_PLUGIN`].
pub const SETTING_PROFILE_ASKED: &str = "streamdeck_profil_gefragt";
/// VerseKit opened the profile file.
pub const BY_VERSEKIT: char = 'v';
/// The plugin asked the Stream Deck program to install its profile.
pub const BY_PLUGIN: char = 'p';
/// How long an asking counts where the system cannot say when the Stream Deck program started.
const ASK_HOLDS_UNKNOWN: u64 = 24 * 60 * 60;

/// The running Stream Deck program. A question of it is open at most as long as it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppRun {
    /// The system does not say.
    Unknown,
    /// It does not run: no question of it is open.
    Off,
    /// It runs since this time (seconds since 1970).
    Since(u64),
}

/// The running Stream Deck program, as the list of processes says.
pub fn app_run() -> AppRun {
    #[cfg(windows)]
    {
        let Some(processes) = crate::edition::running_processes() else { return AppRun::Unknown };
        let mut since: Option<u64> = None;
        for process in processes.iter().filter(|p| p.name.eq_ignore_ascii_case("StreamDeck.exe")) {
            let Some(at) = crate::telemetry::variable::process_start(process.pid) else { return AppRun::Unknown };
            since = Some(since.map_or(at, |was| was.min(at)));
        }
        since.map_or(AppRun::Off, AppRun::Since)
    }
    #[cfg(not(windows))]
    AppRun::Unknown
}

/// Whether a question asked at `at` can still be open.
pub fn ask_still_open(at: u64, app: AppRun, now: u64) -> bool {
    match app {
        AppRun::Unknown => now.saturating_sub(at) < ASK_HOLDS_UNKNOWN,
        AppRun::Off => false,
        AppRun::Since(start) => start <= at,
    }
}

/// Whether the question for the plugin file may still be open: it was asked, the installed plugin is still older
/// than the one asked for (or there is none) and the Stream Deck program has run since.
pub fn plugin_ask_open(paths: &crate::paths::Paths, installed: Option<&str>, app: AppRun, now: u64) -> bool {
    let Some(record) = paths.setting(SETTING_PLUGIN_ASKED) else { return false };
    let Some((version, at)) = record.split_once('|') else { return false };
    let Ok(at) = at.parse::<u64>() else { return false };
    installed.is_none_or(|installed| version_older(installed, version)) && ask_still_open(at, app, now)
}

/// The step for the plugin file of an installed plugin ([`plugin_step`]). `complete` is whether the installed
/// plugin has every profile file that is needed: a damaged one is opened again whatever its version, and a question
/// for it may then be open as for a missing plugin.
pub fn plugin_step_now(
    paths: &crate::paths::Paths,
    installed: Option<&str>,
    shipped: Option<&str>,
    complete: bool,
    again: bool,
    app: AppRun,
    now: u64,
) -> PluginStep {
    let installed = installed.filter(|_| complete);
    plugin_step(installed, shipped, plugin_ask_open(paths, installed, app, now), again)
}

/// Keeps that the plugin file of `version` was opened now.
pub fn note_plugin_ask(paths: &crate::paths::Paths, version: &str, now: u64) {
    paths.set_setting(SETTING_PLUGIN_ASKED, crate::jsonio::Value::Str(format!("{version}|{now}")));
}

/// An asking for a shipped profile of one kind of device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileAsk {
    pub base: &'static str,
    pub edition: u32,
    pub at: u64,
    pub by: char,
}

fn profile_asks(paths: &crate::paths::Paths) -> Vec<ProfileAsk> {
    let record = paths.setting(SETTING_PROFILE_ASKED).unwrap_or_default();
    record
        .split(';')
        .filter_map(|entry| {
            let mut parts = entry.split('|');
            let name = parts.next()?;
            let base = PROFILE_DEVICES.iter().map(|(_, base, _)| *base).find(|base| *base == name)?;
            let edition = parts.next()?.parse().ok()?;
            let at = parts.next()?.parse().ok()?;
            let by = parts.next()?.chars().next()?;
            Some(ProfileAsk { base, edition, at, by })
        })
        .collect()
}

/// The askings for a profile of this edition whose question may still be open.
pub fn open_profile_asks(paths: &crate::paths::Paths, app: AppRun, now: u64) -> Vec<ProfileAsk> {
    profile_asks(paths)
        .into_iter()
        .filter(|ask| ask.edition == edition_for(ask.base, PROFILE_EDITION) && ask_still_open(ask.at, app, now))
        .collect()
}

/// Keeps that the profile of this kind of device was asked for now; the last asking of a kind stands.
pub fn note_profile_ask(paths: &crate::paths::Paths, base: &str, by: char, now: u64) {
    let mut asks = profile_asks(paths);
    let Some(base) = PROFILE_DEVICES.iter().map(|(_, b, _)| *b).find(|b| *b == base) else { return };
    asks.retain(|ask| ask.base != base);
    asks.push(ProfileAsk { base, edition: edition_for(base, PROFILE_EDITION), at: now, by });
    let text: Vec<String> = asks.iter().map(|a| format!("{}|{}|{}|{}", a.base, a.edition, a.at, a.by)).collect();
    paths.set_setting(SETTING_PROFILE_ASKED, crate::jsonio::Value::Str(text.join(";")));
}

/// The version of the installed plugin, as its manifest says; `None` without one.
pub fn installed_plugin_version(host: &crate::paths::Host) -> Option<String> {
    let manifest = installed_profiles_folder(host)?.parent()?.join("manifest.json");
    let text = std::fs::read_to_string(manifest).ok()?;
    let value: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    value["Version"].as_str().filter(|v| plausible_version(v)).map(String::from)
}

/// The field of the state with the kinds of device whose profile VerseKit opened and whose question may be open.
pub const FIELD_PROFILE_ASKED: &str = "profil_gefragt";

/// The kinds of device a state names in [`FIELD_PROFILE_ASKED`].
pub fn profile_asked_of(state: &State) -> Vec<String> {
    let list = state.get(FIELD_PROFILE_ASKED).and_then(Value::as_array);
    list.map_or_else(Vec::new, |l| l.iter().filter_map(|v| v.as_str().map(String::from)).collect())
}

/// The kind of device as its profile and the messages name it.
pub fn device_label(base: &str) -> &str {
    match base.strip_prefix("VerseKit-StreamDeck-").unwrap_or(base) {
        "PlusXL" => "+ XL",
        "Plus" => "+",
        "MK2" => "MK.2",
        "Mobile5x3" => "Mobile 5×3",
        "Mobile3x4" => "Mobile 3×4",
        "Mobile3x2" => "Mobile 3×2",
        "Virtual8x4" => "Virtual 8×4",
        "Virtual5x3" => "Virtual 5×3",
        "Virtual3x4" => "Virtual 3×4",
        "Virtual3x2" => "Virtual 3×2",
        other => other,
    }
}

/// The kind of device alone, without the size its profile is for.
pub fn kind_label(base: &str) -> &str {
    let label = device_label(base);
    if label.contains('×') { label.rsplit_once(' ').map_or(label, |(kind, _)| kind) } else { label }
}

/// [`device_label`] or [`kind_label`] as a page of VerseKit writes it in `lang`. The name of a profile keeps the
/// label as it is.
pub fn shown_label(label: &str, lang: Lang) -> String {
    if lang == Lang::De { label.replacen("Virtual", "Virtuell", 1) } else { label.to_string() }
}

/// The field of the list of the bindings with the actions the game has switched off ([`crate::emotes`]).
pub const FIELD_SWITCHED_OFF: &str = "abgeschaltet";

/// What a press that would open the plugin file does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginStep {
    /// The installed plugin is at least the shipped one: only profiles are left.
    Installed,
    /// The question may still be open: say so; the next press opens the file again.
    Waiting,
    Open,
}

/// The step for the plugin file: `asked` is whether a question may be open ([`plugin_ask_open`]), `again` whether
/// the player was told so and pressed once more.
pub fn plugin_step(installed: Option<&str>, shipped: Option<&str>, asked: bool, again: bool) -> PluginStep {
    match (installed, shipped) {
        (Some(installed), Some(shipped)) if !version_older(installed, shipped) => PluginStep::Installed,
        _ if asked && !again => PluginStep::Waiting,
        _ => PluginStep::Open,
    }
}

/// The kinds of device of a press for profiles, split by what happens to them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfilePlan {
    pub open: Vec<&'static str>,
    /// Held back: the question may still be open.
    pub asked: Vec<&'static str>,
    /// Held back: every device of this kind has the profile.
    pub installed: Vec<&'static str>,
}

impl ProfilePlan {
    /// What the next press has to name to open the held back ones after all.
    pub fn held_key(&self) -> Option<String> {
        let held: Vec<&str> = self.asked.iter().chain(&self.installed).copied().collect();
        (!held.is_empty()).then(|| held.join("|"))
    }
}

/// Which profile files a press opens. `again` is the [`ProfilePlan::held_key`] the player was told about.
pub fn profile_plan(bases: &[&'static str], asked: &[&str], installed: &[&str], again: Option<&str>) -> ProfilePlan {
    let mut plan = ProfilePlan::default();
    for &base in bases {
        if installed.contains(&base) {
            plan.installed.push(base);
        } else if asked.contains(&base) {
            plan.asked.push(base);
        } else {
            plan.open.push(base);
        }
    }
    if plan.held_key().is_some_and(|key| again == Some(key.as_str())) {
        plan.open.append(&mut plan.asked);
        plan.open.append(&mut plan.installed);
    }
    plan
}

/// The profiles every connected device that gets them has in this edition; `devices` are the profiles of the connected
/// ones ([`DeckDevice::base`]).
pub fn installed_bases(devices: &[&str], profiles: &[ElgatoProfile]) -> Vec<&'static str> {
    PROFILE_DEVICES
        .iter()
        .filter(|(_, base, _)| {
            let connected = devices.iter().filter(|d| *d == base).count();
            let mut with: Vec<&str> = profiles
                .iter()
                .filter(|p| p.base == Some(*base) && p.edition >= edition_for(base, PROFILE_EDITION))
                .map(|p| p.device.as_str())
                .collect();
            with.sort_unstable();
            with.dedup();
            !with.is_empty() && with.len() >= connected
        })
        .map(|(_, base, _)| *base)
        .collect()
}

/// The version a plugin file names in its manifest (`Version`); `None` for a file that is none.
pub fn plugin_file_version(bytes: &[u8]) -> Option<String> {
    let entries = crate::zip::entries(bytes).ok()?;
    let manifest = entries.iter().find(|e| {
        let mut parts = e.name.split('/');
        matches!((parts.next(), parts.next(), parts.next()), (Some(folder), Some("manifest.json"), None) if folder.ends_with(".sdPlugin"))
    })?;
    let value: Value = serde_json::from_slice(&crate::zip::read(bytes, manifest).ok()?).ok()?;
    value["Version"].as_str().filter(|v| plausible_version(v)).map(String::from)
}

/// A version as the manifest writes it: one to four numbers with dots, at most 40 characters.
pub fn plausible_version(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 40
        && text.split('.').count() <= 4
        && text.split('.').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

/// Is version `installed` older than `shipped`? Compared number by number, a missing number counts as 0; an
/// implausible version is never older.
pub fn version_older(installed: &str, shipped: &str) -> bool {
    if !plausible_version(installed) || !plausible_version(shipped) {
        return false;
    }
    let numbers = |v: &str| -> Vec<u64> {
        let mut n: Vec<u64> = v.split('.').map(|p| p.parse().unwrap_or(u64::MAX)).collect();
        n.resize(4, 0);
        n
    };
    numbers(installed) < numbers(shipped)
}

// ------------------------------------------------------------ main window

/// The main window as the key of the Stream Deck shows it: every press does what the key shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainWindow {
    /// Not open: a press opens it and brings it to the front.
    Closed,
    /// Open, but another window is in front: a press brings it to the front.
    Behind,
    /// Open and in front: a press closes it.
    Front,
}

/// What a press on the key of the main window does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainPress {
    Open,
    ToFront,
    Close,
}

impl MainWindow {
    /// The window from whether it is there and shown, and whether it is the window in front.
    pub fn of(shown: bool, in_front: bool) -> MainWindow {
        match (shown, in_front) {
            (false, _) => MainWindow::Closed,
            (true, false) => MainWindow::Behind,
            (true, true) => MainWindow::Front,
        }
    }

    /// The word in the state (`hauptfenster`).
    pub fn id(self) -> &'static str {
        match self {
            MainWindow::Closed => "zu",
            MainWindow::Behind => "hinten",
            MainWindow::Front => "offen",
        }
    }

    pub fn from_id(id: &str) -> Option<MainWindow> {
        [MainWindow::Closed, MainWindow::Behind, MainWindow::Front].into_iter().find(|w| w.id() == id)
    }

    pub fn press(self) -> MainPress {
        match self {
            MainWindow::Closed => MainPress::Open,
            MainWindow::Behind => MainPress::ToFront,
            MainWindow::Front => MainPress::Close,
        }
    }
}

// ------------------------------------------------------------ actions

/// An action of the plugin: one kind of key on the Stream Deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Overlay,
    Main,
    RefineryScan,
    Blueprint,
    Stock,
    UnitStock,
    Search,
    Picture,
    Refinery,
    Page,
    Contested,
    Wallet,
    GameAction,
    /// An emote of the game: a tap goes back to a page afterwards, a hold stays.
    Emote,
    /// Opens the folder of the `actionmaps.xml`.
    BindingsFolder,
    /// The mining (signature) scanner on and off, as its hotkey and the eye of the bar; shows its state.
    MiningScanner,
    /// Clicks through the overlay into the game on and off, as the lock of the bar; shows its state.
    ClickThrough,
    /// The sounds of the overlay on and off; shows their state.
    Sounds,
    /// The deck's switching to the page of the task on and off; shows its state.
    AutoPage,
    /// A key that picks the main colour of all keys from a short list; drawn by the plugin, no command.
    Colour,
    /// The memos over the game on and off, as their hotkey and their button in the bar; shows their state.
    StickyNotes,
    /// A dial that shows the running contracts: turning goes through them, a press opens the contract log.
    Objective,
    /// A dial that shows whether all is ready: the game runs, the log is found, the keys of the deck are bound; a
    /// press opens the page of the keys.
    Status,
    /// A dial that shows the last ship of the running session; a press opens the statistics of the ships.
    Ship,
    /// A key or a dial that shows the health of the player from the telemetry of the game; a press does nothing.
    Health,
    /// A key that shows the version of VerseKit the plugin came with; also without VerseKit, a press does nothing.
    Version,
    /// A key that shows one value of the game telemetry the player chose, or a dial that turns through a list of
    /// them; a press does nothing.
    Telemetry,
    /// A key that switches the deck to another page of the profile it stands in (`seite_nr`, counted from 0), also
    /// without VerseKit; drawn by the plugin, so it takes the colours the player chose.
    PageSwitch,
    /// A key that shows the CrimeStat from the telemetry of the game: the shield of the game with its stars and,
    /// from level 1 on, "CS" and the level; a press does nothing.
    CrimeStat,
    /// A dial with tabs on its field: the player (name, CrimeStat, law, seat). Turning changes the tab, a tap on the
    /// field picks one, a press changes the view; it never sends a game action.
    Pilot,
    /// A dial with tabs on its field: the tracked contract (title, client, objective, time left).
    ContractCard,
    /// A dial with tabs on its field: the place and the quantum travel (destination, arrival, distance).
    Navigation,
    /// A dial with tabs on its field: the flight instruments (all, heading, speed, altitude, atmosphere, g-force).
    Instruments,
    /// A key that shows one figure of the revenue or the blueprints, or a dial that turns through a list of them; a
    /// press opens the page of the figure (finances, catalog of the blueprints).
    Numbers,
    /// A dial with tabs on its field: the ship (overview, defence, tanks, weapons).
    ShipCard,
    /// A dial with tabs on its field: how the game runs (frames per second, load, network, state of the game).
    Performance,
    /// A dial with tabs on its field: VerseKit itself (balance, executive hangar, refinery, readiness).
    VerseCard,
    /// A dial with tabs on its field: the body (all, oxygen, hunger and thirst, temperature).
    Vitals,
    /// A key for a profile of the player: switches its device to the profile of the plugin, so the Stream Deck program
    /// knows the profile to go back to; also without VerseKit, also as a step of a multi action.
    OpenProfile,
}

impl Action {
    /// Whether the action is one of the dials with tabs ([`crate::streamdeck_panel`]).
    pub fn is_panel(self) -> bool {
        matches!(
            self,
            Action::Pilot
                | Action::ContractCard
                | Action::Navigation
                | Action::Instruments
                | Action::ShipCard
                | Action::Performance
                | Action::VerseCard
                | Action::Vitals
        )
    }

    pub const ALL: [Action; 39] = [
        Action::Overlay,
        Action::Main,
        Action::RefineryScan,
        Action::Blueprint,
        Action::Stock,
        Action::UnitStock,
        Action::Search,
        Action::Picture,
        Action::Refinery,
        Action::Page,
        Action::Contested,
        Action::Wallet,
        Action::GameAction,
        Action::Emote,
        Action::BindingsFolder,
        Action::MiningScanner,
        Action::ClickThrough,
        Action::Sounds,
        Action::AutoPage,
        Action::Colour,
        Action::StickyNotes,
        Action::Objective,
        Action::Status,
        Action::Ship,
        Action::Health,
        Action::Version,
        Action::Telemetry,
        Action::PageSwitch,
        Action::CrimeStat,
        Action::Pilot,
        Action::ContractCard,
        Action::Navigation,
        Action::Instruments,
        Action::Numbers,
        Action::ShipCard,
        Action::Performance,
        Action::VerseCard,
        Action::Vitals,
        Action::OpenProfile,
    ];

    /// The id in the commands and in the manifest.
    pub fn id(self) -> &'static str {
        match self {
            Action::Overlay => "overlay",
            Action::Main => "haupt",
            Action::RefineryScan => "scan",
            Action::Blueprint => "bauplan",
            Action::Stock => "lager",
            Action::UnitStock => "staffellager",
            Action::Search => "suche",
            Action::Picture => "bild",
            Action::Refinery => "raffinerie",
            Action::Page => "seite",
            Action::Contested => "contested",
            Action::Wallet => "konto",
            Action::GameAction => "spielaktion",
            Action::Emote => "emote",
            Action::BindingsFolder => "belegungsordner",
            Action::MiningScanner => "mining_scanner",
            Action::ClickThrough => "durchklick",
            Action::Sounds => "toene",
            Action::AutoPage => "seite_auto",
            Action::Colour => "farbe",
            Action::StickyNotes => "haftzettel",
            Action::Objective => "auftrag",
            Action::Status => "status",
            Action::Ship => "schiff",
            Action::Health => "gesundheit",
            Action::Version => "version",
            Action::Telemetry => "telemetriewert",
            Action::PageSwitch => "seitenwechsel",
            Action::CrimeStat => "crimestat",
            Action::Pilot => "pilot",
            Action::ContractCard => "auftragskarte",
            Action::Navigation => "navigation",
            Action::Instruments => "instrumente",
            Action::Numbers => "zahlen",
            Action::ShipCard => "schiffskarte",
            Action::Performance => "leistung",
            Action::VerseCard => "versekit_karte",
            Action::Vitals => "vitals",
            Action::OpenProfile => "profil",
        }
    }

    pub fn from_id(id: &str) -> Option<Action> {
        Action::ALL.into_iter().find(|a| a.id() == id)
    }

    /// The UUID of the action in the manifest (`com.xharig.versekit.<id>`, lower case, no underscore).
    pub fn uuid(self) -> String {
        format!("{PLUGIN_UUID}.{}", self.id().replace('_', "-"))
    }

    pub fn from_uuid(uuid: &str) -> Option<Action> {
        Action::ALL.into_iter().find(|a| a.uuid() == uuid)
    }

    /// The Lucide symbol on the key.
    pub fn icon(self) -> &'static str {
        match self {
            Action::Overlay => "layers",
            // The symbols of the keys of the profiles.
            Action::Main => "layout-dashboard",
            Action::RefineryScan => "scan-text",
            Action::Blueprint => "file-scan",
            Action::Stock => "package",
            Action::UnitStock => "boxes",
            Action::Search => "user-round-search",
            Action::Picture => "camera",
            Action::Refinery => "flask-conical",
            Action::Page => "panel-left",
            Action::Contested => "timer",
            Action::Wallet => "wallet",
            Action::GameAction => "keyboard",
            Action::Emote => "hand",
            Action::BindingsFolder => "folder-open",
            Action::MiningScanner => "pickaxe",
            Action::ClickThrough => "lock",
            Action::Sounds => "volume-2",
            Action::AutoPage => "layout-dashboard",
            Action::Colour => "palette",
            Action::StickyNotes => "sticky-note",
            Action::Objective => "clipboard-list",
            Action::Status => "activity",
            Action::Ship => "rocket",
            Action::Health => "heart-pulse",
            Action::Version => "info",
            Action::Telemetry => "gauge",
            Action::PageSwitch => "arrow-right-left",
            Action::CrimeStat => "cig-crimestat-0",
            Action::Pilot => "user-round",
            Action::ContractCard => "scroll-text",
            Action::Navigation => "compass",
            Action::Instruments => "gauge",
            Action::Numbers => "coins",
            Action::ShipCard => "rocket",
            Action::Performance => "activity",
            Action::VerseCard => "layout-dashboard",
            Action::Vitals => "heart-pulse",
            Action::OpenProfile => "log-in",
        }
    }

    /// The text key of the name of the action.
    pub fn label_key(self) -> String {
        format!("sd_a_{}", self.id())
    }

    /// The text key of the tooltip of the action in the Stream Deck program.
    pub fn tooltip_key(self) -> String {
        format!("sd_t_{}", self.id())
    }
}

// ------------------------------------------------------------ pages

/// The pages a key may open: the page above the menu and those of the menu, in the order of the menu.
/// A test of the user interface keeps this list equal to its menu.
pub const PAGES: &[&str] = &[
    "hf_notizen",
    "hf_liste",
    "hf_herstellung",
    "hf_bergbau",
    "hf_bergung",
    "hf_laeden",
    "hf_verkauf",
    "hf_finanzen",
    "hf_bank",
    "hf_hangar",
    "hf_meinlager",
    "hf_staffellager",
    "s_ol_seite",
    "s_af_seite",
    "hf_auftragslog",
    "hf_wikelo",
    "hf_auftraege_bt",
    "s_oa_seite",
    "hf_bedarf",
    "hf_einkaufsliste",
    "hf_contested",
    // The statistics are one page; a key made for one of its former pages still opens that tab (`page_allowed`).
    "hf_st_uebersicht",
    "hf_allgemein",
    "hf_toene",
    "hf_overlay",
    "hf_streamdeck",
    "hf_spieldaten",
    "hf_verbindungen",
    "hf_spiel",
    "hf_uebersetzung",
    "hf_grafik",
    "hf_blickwinkel",
    "hf_joysticks",
    "hf_achsen",
    "hf_ueber",
    "hf_patchaenderungen",
    "hf_serverstatus",
    "hf_handlesuche",
    "hf_danke",
];

/// The page of the contested zones (the key of the hangar cycle opens it).
pub const PAGE_CONTESTED: &str = "hf_contested";
/// The page of the finances (the key of the balance opens it).
pub const PAGE_FINANCES: &str = "hf_finanzen";
/// The page of the keys and the Stream Deck (a key without a binding opens it, where the missing keys are put in).
pub const PAGE_KEYS: &str = "hf_streamdeck";
/// The page of the controls (the hint of a game action opens it).
pub const PAGE_CONTROLS: &str = "hf_joysticks";

pub fn page_allowed(page: &str) -> bool {
    // A key made before a page became a view of another (`hf_routen`) still opens it: the window shows that view.
    PAGES.contains(&page) || crate::navigation::moved(page) != page
}

// ------------------------------------------------------------ page of the device

/// Setting: the plugin switches the page of the device when the player takes or leaves a seat (game telemetry), or
/// leaves the seat of the pilot (game log without telemetry); on unless the player switches it off.
pub const SETTING_AUTO_PAGE: &str = "streamdeck_seite_auto";
/// Setting: the plugin also switches the page when the working mode of the ship changes (fight, mining, salvage,
/// scanning, refuelling); on unless the player switches it off. Without [`SETTING_AUTO_PAGE`] it switches nothing.
pub const SETTING_AUTO_PAGE_MODE: &str = "streamdeck_seite_modus";
/// The field of the state that asks the plugin for a page of the device: `{"nr": n, "seite": id}`, `nr` going up
/// with every wish, so the plugin switches once per wish and never again for the same one.
pub const FIELD_DEVICE_PAGE: &str = "geraeteseite";

/// A page of the shipped profiles the plugin switches to by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevicePage {
    OnFoot,
    Flight,
    Turret,
    Vehicle,
    /// The pages of the working modes of a ship.
    Combat,
    Mining,
    Salvage,
    Scanning,
    Ship,
    /// The page the device showed before the plugin last switched it by itself; the page on foot where that is not
    /// known.
    Back,
}

impl DevicePage {
    pub const ALL: [DevicePage; 10] = [
        DevicePage::OnFoot,
        DevicePage::Flight,
        DevicePage::Turret,
        DevicePage::Vehicle,
        DevicePage::Combat,
        DevicePage::Mining,
        DevicePage::Salvage,
        DevicePage::Scanning,
        DevicePage::Ship,
        DevicePage::Back,
    ];

    /// Is this the page of a working mode (it is asked for by the mode, not by the seat)?
    pub fn is_work(self) -> bool {
        matches!(
            self,
            DevicePage::Combat | DevicePage::Mining | DevicePage::Salvage | DevicePage::Scanning | DevicePage::Ship
        )
    }

    /// The word in the state.
    pub fn id(self) -> &'static str {
        match self {
            DevicePage::OnFoot => "zu_fuss",
            DevicePage::Flight => "flug",
            DevicePage::Turret => "geschuetz",
            DevicePage::Vehicle => "fahrzeug",
            DevicePage::Combat => "kampf",
            DevicePage::Mining => "bergbau",
            DevicePage::Salvage => "bergung",
            DevicePage::Scanning => "scannen",
            DevicePage::Ship => "schiff",
            DevicePage::Back => "zurueck",
        }
    }

    pub fn from_id(id: &str) -> Option<DevicePage> {
        DevicePage::ALL.into_iter().find(|p| p.id() == id)
    }

    /// The names the page has in the shipped profiles, German and English. A page whose name begins with one of
    /// them is this page (`Zu Fuß 1` on a device with several pages of one kind). [`DevicePage::Back`] has none.
    pub fn names(self) -> &'static [&'static str] {
        match self {
            DevicePage::OnFoot => &["Zu Fuß", "On Foot", "Körper", "Body"],
            DevicePage::Flight => &["Flug", "Flight"],
            DevicePage::Turret => &["Geschütz", "Turret"],
            DevicePage::Vehicle => &["Fahrzeug", "Vehicle"],
            DevicePage::Combat => &["Kampf", "Combat"],
            DevicePage::Mining => &["Bergbau", "Mining"],
            DevicePage::Salvage => &["Bergung", "Salvage"],
            DevicePage::Scanning => &["Scannen", "Scanning"],
            DevicePage::Ship => &["Schiff", "Ship"],
            DevicePage::Back => &[],
        }
    }

    /// The number of the first page of this kind among the names of the pages of a profile, in their order.
    pub fn number_in(self, pages: &[String]) -> Option<usize> {
        // The exact name, or the name with a number after it (`Zu Fuß 1`, `Flug 2/4`); never a longer word, so
        // `Flug` is not `Flughilfe` and `Flight` not `Flight aids`.
        let matches = |page: &str, name: &str| {
            let page = page.trim();
            page == name
                || page.strip_prefix(name).is_some_and(|rest| {
                    rest.strip_prefix(' ').is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()))
                })
        };
        pages.iter().position(|name| self.names().iter().any(|n| matches(name, n)))
    }
}

/// Where the player sits, as the game telemetry tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    /// On foot or in EVA, or seated without a vehicle (a chair).
    None,
    /// A seat of a ship that is not a gunner's seat (pilot, copilot, crew).
    Ship,
    /// A seat of a ground vehicle.
    Ground,
    /// A gunner's seat (`crew_role` gunner).
    Gunner,
}

impl Seat {
    /// The seat at `now`; `None` while the telemetry tells no way of moving (no stream, or no actor values).
    pub fn of(state: &crate::telemetry::State, now: std::time::Instant) -> Option<Seat> {
        use crate::telemetry::catalog::Reading;
        let choice = |key: &str| match state.read_key(key, now) {
            Some(Reading::Choice(name)) => Some(name),
            _ => None,
        };
        let moving = choice("fortbewegung")?;
        if moving != "tm_c_sitzend" {
            return Some(Seat::None);
        }
        // The game gives a remote turret seat or a torpedo console the role crew, not gunner: the name of the seat
        // tells it too.
        let seat_name = match state.read_key("sitz", now) {
            Some(Reading::Text(name)) => name.to_ascii_lowercase(),
            _ => String::new(),
        };
        let weapon_seat = ["gunner", "turret", "torpedo"].iter().any(|word| seat_name.contains(word));
        if choice("rolle") == Some("tm_c_schuetze") || weapon_seat {
            return Some(Seat::Gunner);
        }
        if !state.has_group(3, now) {
            return Some(Seat::None);
        }
        Some(if choice("schiff_art") == Some("tm_c_bodenfahrzeug") { Seat::Ground } else { Seat::Ship })
    }

    /// The page for taking this seat; `None` for no seat.
    pub fn page(self) -> Option<DevicePage> {
        match self {
            Seat::None => None,
            Seat::Ship => Some(DevicePage::Flight),
            Seat::Ground => Some(DevicePage::Vehicle),
            Seat::Gunner => Some(DevicePage::Turret),
        }
    }
}

/// How long a new seat must stay before it counts: the stream changes its values one by one while the player sits
/// down, gets up or dies.
pub const SEAT_STEADY: std::time::Duration = std::time::Duration::from_millis(1000);

/// Follows the seat of the player and tells the page of the device to switch to when it changed: the page of the new
/// seat, or [`DevicePage::Back`] when the player left the seats. The first seat seen only sets where it stands, so a
/// new start of VerseKit or of the stream switches nothing.
#[derive(Clone, Debug, Default)]
pub struct SeatWatch {
    held: Option<Seat>,
    coming: Option<(Seat, std::time::Instant)>,
}

impl SeatWatch {
    /// The seat at `now` (`None` without telemetry, which changes nothing); the page to switch to, once per change.
    pub fn step(&mut self, seat: Option<Seat>, now: std::time::Instant) -> Option<DevicePage> {
        let seat = seat?;
        if self.held == Some(seat) {
            self.coming = None;
            return None;
        }
        let since = match self.coming {
            Some((coming, since)) if coming == seat => since,
            _ => {
                self.coming = Some((seat, now));
                now
            }
        };
        if now.saturating_duration_since(since) < SEAT_STEADY {
            return None;
        }
        let before = self.held.replace(seat);
        self.coming = None;
        let before = before?;
        match seat.page() {
            Some(page) => Some(page),
            // Getting out goes to the page on foot, not back to the page before.
            None if before != Seat::None => Some(DevicePage::OnFoot),
            None => None,
        }
    }
}

/// The first seat the telemetry tells, once, after it stayed for [`SEAT_STEADY`]: the deck goes to its page without
/// waiting for a change ([`SeatWatch`] tells changes only). Start anew with a default one when the game has ended.
#[derive(Clone, Debug, Default)]
pub struct FirstPage {
    coming: Option<(Seat, std::time::Instant)>,
    told: bool,
}

impl FirstPage {
    /// The seat at `now` (`None` without telemetry, which changes nothing); the first seat and its page, once.
    pub fn step(&mut self, seat: Option<Seat>, now: std::time::Instant) -> Option<(Seat, DevicePage)> {
        let seat = seat?;
        if self.told {
            return None;
        }
        let since = match self.coming {
            Some((coming, since)) if coming == seat => since,
            _ => {
                self.coming = Some((seat, now));
                now
            }
        };
        if now.saturating_duration_since(since) < SEAT_STEADY {
            return None;
        }
        self.told = true;
        Some((seat, seat.page().unwrap_or(DevicePage::OnFoot)))
    }
}

/// The page of the working mode of the ship now, as the telemetry tells it: `None` without a reading of the mode,
/// `Some(None)` for a mode that has no page of its own (idle, turret, missile, quantum navigation).
pub fn work_page(state: &crate::telemetry::State, now: std::time::Instant) -> Option<Option<DevicePage>> {
    use crate::telemetry::catalog::Reading;
    let Some(Reading::Choice(mode)) = state.read_key("arbeitsmodus", now) else { return None };
    Some(match mode {
        "tm_c_am_flug" | "tm_c_am_quantennav" => Some(DevicePage::Flight),
        "tm_c_am_kampf" | "tm_c_am_rakete" => Some(DevicePage::Combat),
        "tm_c_am_scan" => Some(DevicePage::Scanning),
        "tm_c_am_bergbau" => Some(DevicePage::Mining),
        "tm_c_am_bergung" => Some(DevicePage::Salvage),
        "tm_c_am_tanken" => Some(DevicePage::Ship),
        _ => None,
    })
}

/// Follows the working mode of the ship and tells the page of the device to switch to when it changed. Like
/// [`SeatWatch`]: a mode must stay for [`SEAT_STEADY`] before it counts, and the first mode seen only sets where it
/// stands.
#[derive(Clone, Debug, Default)]
pub struct WorkWatch {
    held: Option<Option<DevicePage>>,
    coming: Option<(Option<DevicePage>, std::time::Instant)>,
}

impl WorkWatch {
    /// The page of the mode at `now` (see [`work_page`]); the page to switch to, once per change.
    pub fn step(&mut self, page: Option<Option<DevicePage>>, now: std::time::Instant) -> Option<DevicePage> {
        let page = page?;
        if self.held == Some(page) {
            self.coming = None;
            return None;
        }
        let since = match self.coming {
            Some((coming, since)) if coming == page => since,
            _ => {
                self.coming = Some((page, now));
                now
            }
        };
        if now.saturating_duration_since(since) < SEAT_STEADY {
            return None;
        }
        let before = self.held.replace(page);
        self.coming = None;
        before?;
        page
    }
}

/// The wish of the newest line of `text` that asks for a page of the device, with its stamp (seconds, UTC; `None`
/// for a line without one): the player released the control of a ship (left the seat of the pilot) → on foot.
/// Other lines ask for nothing.
pub fn device_page_in(text: &str) -> Option<(DevicePage, Option<i64>)> {
    text.split(['\n', '\r']).rev().find_map(|line| {
        let released = line.contains("releasing control token") && crate::play_stats::CONTROL.is_match(line);
        released.then(|| {
            let at = crate::logtime::seconds(crate::logtime::time_of(line)).filter(|s| *s != 0);
            (DevicePage::OnFoot, at)
        })
    })
}

/// The field [`FIELD_DEVICE_PAGE`] of the state: the newest wish and its number; `null` before the first.
pub fn device_page_value(wish: Option<(u64, DevicePage)>) -> Value {
    wish.map_or(Value::Null, |(nr, page)| json!({"nr": nr, "seite": page.id()}))
}

/// The wish a state carries: its number and the page; `None` without one or with a page this side does not know.
pub fn device_page_of(state: &State) -> Option<(u64, DevicePage)> {
    let field = state.get(FIELD_DEVICE_PAGE)?;
    Some((field["nr"].as_u64()?, DevicePage::from_id(field["seite"].as_str()?)?))
}

/// The field of the state with the newest wish to offer the profiles again.
pub const FIELD_PROFILE_WISH: &str = "profil_wunsch";
/// At most this many devices are reported or listed.
pub const MAX_DEVICES: usize = 16;

/// The wish to offer the profile again, as the state carries it: its number and the device, `null` for all devices.
pub fn profile_wish_value(wish: Option<&(u64, Option<String>)>) -> Value {
    wish.map_or(Value::Null, |(nr, device)| json!({"nr": nr, "geraet": device}))
}

/// The wish to offer profiles a state carries: its number and the device (`None`: all).
pub fn profile_wish_of(state: &State) -> Option<(u64, Option<String>)> {
    let field = state.get(FIELD_PROFILE_WISH)?;
    Some((field["nr"].as_u64()?, field["geraet"].as_str().map(String::from)))
}

/// A device id or name fit to be passed on.
fn device_text(text: &str) -> bool {
    !text.is_empty() && text.chars().count() <= 64 && !text.chars().any(char::is_control)
}

// ------------------------------------------------------------ commands

/// Pressed or released: a game action follows the key of the Stream Deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Up,
}

/// A command of the plugin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// The overlay shown or hidden, as its hotkey.
    Overlay,
    /// The main window: started, brought to the front, or closed when it is in front.
    Main,
    RefineryScan,
    Blueprint,
    Stock,
    UnitStock,
    Search,
    Picture,
    /// The mining scanner switched over, the way of its hotkey.
    MiningScanner,
    /// Clicking through the overlay switched over, as the lock of the bar.
    ClickThrough,
    /// The sounds of the overlay switched over.
    Sounds,
    /// The switching to the page of the task switched over.
    AutoPage,
    /// The memos over the game shown or hidden, the way of their hotkey.
    StickyNotes,
    /// A page of the main window.
    Page(String),
    /// A game action pressed or released, by its name in the `actionmaps.xml`.
    GameAction {
        action: String,
        phase: Phase,
    },
    /// The game actions on the keys of the plugin, for the page that adds missing keys.
    GameActionsInUse(Vec<String>),
    /// The plugin says that the device has no profile of its own.
    DeviceHint(Option<String>),
    /// The folder of the `actionmaps.xml` opened in the file manager.
    BindingsFolder,
    /// The plugin says its version, so VerseKit can tell an older one from the plugin it brings.
    PluginVersion(String),
    /// The plugin says whether a key or dial "Zahlen" is on a deck: only then VerseKit works the figures out.
    NumbersInUse(bool),
    /// The plugin says which devices with a profile of their own are connected.
    Devices(Vec<DeckDevice>),
    /// The settings page asks the plugin to offer the profile again, to one device or to all.
    OfferProfile(Option<String>),
    /// The plugin asked the Stream Deck program to install its profile on this device.
    ProfileAsked(String),
}

impl Command {
    /// The action whose limit of commands per second counts this command.
    pub fn limit_key(&self) -> String {
        match self {
            Command::Overlay => "overlay".into(),
            Command::Main => "haupt".into(),
            Command::RefineryScan => "scan".into(),
            Command::Blueprint => "bauplan".into(),
            Command::Stock => "lager".into(),
            Command::UnitStock => "staffellager".into(),
            Command::Search => "suche".into(),
            Command::Picture => "bild".into(),
            Command::MiningScanner => "mining_scanner".into(),
            Command::ClickThrough => "durchklick".into(),
            Command::Sounds => "toene".into(),
            Command::AutoPage => "seite_auto".into(),
            Command::StickyNotes => "haftzettel".into(),
            Command::Page(_) => "seite".into(),
            // A press and its release are one press: only the press counts.
            Command::GameAction { action, phase: Phase::Down } => format!("spielaktion:{action}"),
            Command::GameAction { phase: Phase::Up, .. } => String::new(),
            Command::GameActionsInUse(_) => "spielaktionen_melden".into(),
            Command::DeviceHint(_) => "geraet".into(),
            Command::BindingsFolder => "belegungsordner".into(),
            Command::PluginVersion(_) => "plugin_version".into(),
            Command::NumbersInUse(_) => "zahlen_melden".into(),
            Command::Devices(_) => "geraete_melden".into(),
            Command::OfferProfile(_) => "profil_anbieten".into(),
            Command::ProfileAsked(_) => "profil_gefragt".into(),
        }
    }
}

/// Why a command or a request was refused: the code in the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Not JSON, or not an object.
    Json,
    /// No `id`, or one that is no command.
    Id,
    /// A page that may not be opened.
    Page,
    /// A game action name that is not one of the game, or no name.
    GameAction,
    /// No or another `phase`.
    Phase,
    /// The list of game actions is not a list of names, or too long.
    List,
}

impl Refusal {
    pub fn code(self) -> &'static str {
        match self {
            Refusal::Json => "json",
            Refusal::Id => "id",
            Refusal::Page => "seite",
            Refusal::GameAction => "aktion",
            Refusal::Phase => "phase",
            Refusal::List => "liste",
        }
    }
}

/// The most game actions one report may name.
pub const MAX_REPORTED_ACTIONS: usize = 512;

/// A name of a game action as the `actionmaps.xml` writes it: letters, digits, `_`, `-`, `.`, at most 96.
pub fn plausible_action_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 96
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

/// Reads a command body. The names of game actions are only checked for their form here; whether the game knows
/// them decides the server.
///
/// # Errors
///
/// The [`Refusal`].
pub fn parse_command(body: &[u8]) -> Result<Command, Refusal> {
    let value: Value = serde_json::from_slice(body).map_err(|_| Refusal::Json)?;
    let Some(map) = value.as_object() else { return Err(Refusal::Json) };
    let id = map.get("id").and_then(Value::as_str).ok_or(Refusal::Id)?;
    let command = match id {
        "overlay" => Command::Overlay,
        "haupt" => Command::Main,
        "scan" => Command::RefineryScan,
        "bauplan" => Command::Blueprint,
        "lager" => Command::Stock,
        "staffellager" => Command::UnitStock,
        "suche" => Command::Search,
        "bild" => Command::Picture,
        "mining_scanner" => Command::MiningScanner,
        "durchklick" => Command::ClickThrough,
        "toene" => Command::Sounds,
        "seite_auto" => Command::AutoPage,
        "haftzettel" => Command::StickyNotes,
        "belegungsordner" => Command::BindingsFolder,
        "seite" => {
            let page = map.get("seite").and_then(Value::as_str).ok_or(Refusal::Page)?;
            if !page_allowed(page) {
                return Err(Refusal::Page);
            }
            Command::Page(page.to_string())
        }
        "contested" => Command::Page(PAGE_CONTESTED.into()),
        "konto" => Command::Page(PAGE_FINANCES.into()),
        "spielaktion" => {
            let action = map.get("aktion").and_then(Value::as_str).ok_or(Refusal::GameAction)?;
            if !plausible_action_name(action) {
                return Err(Refusal::GameAction);
            }
            let phase = match map.get("phase").and_then(Value::as_str) {
                Some("runter") => Phase::Down,
                Some("hoch") => Phase::Up,
                _ => return Err(Refusal::Phase),
            };
            Command::GameAction { action: action.to_string(), phase }
        }
        "spielaktionen_melden" => {
            let list = map.get("aktionen").and_then(Value::as_array).ok_or(Refusal::List)?;
            if list.len() > MAX_REPORTED_ACTIONS {
                return Err(Refusal::List);
            }
            let mut names = Vec::new();
            for item in list {
                let name = item.as_str().filter(|n| plausible_action_name(n)).ok_or(Refusal::List)?;
                if !names.iter().any(|n: &String| n == name) {
                    names.push(name.to_string());
                }
            }
            Command::GameActionsInUse(names)
        }
        "plugin_version" => {
            let version =
                map.get("version").and_then(Value::as_str).filter(|v| plausible_version(v)).ok_or(Refusal::Json)?;
            Command::PluginVersion(version.to_string())
        }
        "zahlen_melden" => {
            Command::NumbersInUse(map.get("in_benutzung").and_then(Value::as_bool).ok_or(Refusal::Json)?)
        }
        "geraete_melden" => {
            let list = map.get("geraete").and_then(Value::as_array).ok_or(Refusal::List)?;
            if list.len() > MAX_DEVICES {
                return Err(Refusal::List);
            }
            let mut devices = Vec::new();
            for item in list {
                let id = item["id"].as_str().filter(|t| device_text(t)).ok_or(Refusal::List)?;
                let name = item["name"].as_str().filter(|t| device_text(t)).ok_or(Refusal::List)?;
                devices.push(DeckDevice {
                    id: id.to_string(),
                    name: name.to_string(),
                    kind: item["art"].as_u64(),
                    size: item["spalten"].as_u64().zip(item["zeilen"].as_u64()),
                });
            }
            Command::Devices(devices)
        }
        "profil_anbieten" => Command::OfferProfile(match map.get("geraet") {
            None | Some(Value::Null) => None,
            Some(Value::String(id)) if device_text(id) => Some(id.clone()),
            _ => return Err(Refusal::Json),
        }),
        "profil_gefragt" => Command::ProfileAsked(
            map.get("geraet").and_then(Value::as_str).filter(|t| device_text(t)).ok_or(Refusal::Json)?.to_string(),
        ),
        "geraet" => {
            let hint = match map.get("hinweis") {
                None | Some(Value::Null) => None,
                Some(Value::String(text)) if text.len() <= 64 => Some(text.clone()),
                _ => return Err(Refusal::Json),
            };
            Command::DeviceHint(hint)
        }
        _ => return Err(Refusal::Id),
    };
    Ok(command)
}

/// A command as the plugin writes it.
pub fn command_body(command: &Command) -> String {
    let value = match command {
        Command::Page(page) => json!({"id": "seite", "seite": page}),
        Command::GameAction { action, phase } => json!({
            "id": "spielaktion",
            "aktion": action,
            "phase": if *phase == Phase::Down { "runter" } else { "hoch" },
        }),
        Command::GameActionsInUse(names) => json!({"id": "spielaktionen_melden", "aktionen": names}),
        Command::DeviceHint(hint) => json!({"id": "geraet", "hinweis": hint}),
        Command::PluginVersion(version) => json!({"id": "plugin_version", "version": version}),
        Command::NumbersInUse(used) => json!({"id": "zahlen_melden", "in_benutzung": used}),
        Command::Devices(devices) => json!({
            "id": "geraete_melden",
            "geraete": devices.iter().map(DeckDevice::to_json).collect::<Vec<_>>(),
        }),
        Command::OfferProfile(device) => json!({"id": "profil_anbieten", "geraet": device}),
        Command::ProfileAsked(device) => json!({"id": "profil_gefragt", "geraet": device}),
        other => json!({"id": other.limit_key()}),
    };
    value.to_string()
}

/// The answer to a refused command.
pub fn refusal_body(refusal: Refusal) -> String {
    json!({"ok": false, "code": refusal.code()}).to_string()
}

// ------------------------------------------------------------ state

/// The state as the plugin reads it: only the fields it knows, the rest kept for later versions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub rev: u64,
    pub fields: Map<String, Value>,
}

impl State {
    /// Reads a state answer; `None` for another version.
    pub fn parse(text: &str) -> Option<State> {
        let value: Value = serde_json::from_str(text).ok()?;
        let map = value.as_object()?.clone();
        if map.get("version").and_then(Value::as_u64) != Some(PROTOCOL) {
            return None;
        }
        let rev = map.get("rev").and_then(Value::as_u64).unwrap_or(0);
        Some(State { rev, fields: map })
    }

    pub fn get(&self, field: &str) -> Option<&Value> {
        self.fields.get(field).filter(|v| !v.is_null())
    }

    /// The language of VerseKit (`de` or `en`); German where it is missing.
    pub fn language(&self) -> crate::language::Lang {
        self.get("sprache")
            .and_then(Value::as_str)
            .and_then(crate::language::Lang::from_code)
            .unwrap_or(crate::language::Lang::De)
    }

    pub fn flag(&self, field: &str) -> Option<bool> {
        self.get(field).and_then(Value::as_bool)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reward_is_the_amount_or_the_least_amount_or_nothing() {
        use crate::contract_rewards::Reward;
        use crate::language::Lang;
        let state = |reward| {
            let value = json!({"version": PROTOCOL, "rev": 1, FIELD_CONTRACT_REWARD: contract_reward_value(reward)});
            State::parse(&value.to_string()).expect("state")
        };
        let exact = state(Some(Reward { amount: 12_000, approx: false }));
        assert_eq!(contract_reward_text(&exact, Lang::De).as_deref(), Some("12.000 aUEC"));
        assert_eq!(contract_reward_text(&exact, Lang::En).as_deref(), Some("12,000 aUEC"));
        let least = state(Some(Reward { amount: 12_000, approx: true }));
        assert_eq!(contract_reward_text(&least, Lang::De).as_deref(), Some("ca. 12.000 aUEC"));
        assert_eq!(contract_reward_text(&least, Lang::En).as_deref(), Some("approx. 12,000 aUEC"));
        for lang in [Lang::De, Lang::En] {
            assert_eq!(contract_reward_text(&state(None), lang), None);
        }
    }

    const KEY: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn the_game_keys_are_written_on_a_computer_without_the_configuration_folder() {
        let dir = crate::testdir::Dir::new("spieltasten-erster-start");
        let root = dir.path().to_string_lossy().into_owned();
        let config = dir.path().join("config").to_string_lossy().into_owned();
        let vars = [("APPDATA", config.as_str()), ("XDG_CONFIG_HOME", config.as_str())];
        let paths = Paths::new(crate::paths::Host::new(crate::pypath::Flavor::native(), &vars, &root));
        let actions: String = (0..actions_in(BUILT_IN_GAME_KEYS))
            .map(|n| format!(r#"<action name="v_test_{n}" UILabel="@a" keyboard="f8"/>"#))
            .collect();
        let profile = crate::controls::Profile::from_xml(&format!(
            r#"<ActionMaps><actionmap name="spaceship_general" UILabel="@g">{actions}</actionmap></ActionMaps>"#
        ))
        .expect("profile");
        assert!(!std::path::Path::new(&config).exists());

        assert!(write_game_keys(&paths, &profile, "stand"));
        assert_eq!(game_keys_mark(&paths).as_deref(), Some("stand"));
    }

    #[test]
    fn the_last_balance_stays_as_an_older_value_while_the_game_runs() {
        let fresh = json!({"konto": {"kurz": "1,2M", "wert": "1.250.000 aUEC"}, "tempo": {"kurz": "13 m/s"}});
        let without = json!({"tempo": {"kurz": "14 m/s"}});
        let mut held = None;
        // A balance that comes is passed on as it is and remembered.
        assert_eq!(hold_balance(fresh.clone(), &mut held, true), fresh);
        // The player group is missing (a loading screen): the old balance goes in, marked.
        let out = hold_balance(without.clone(), &mut held, true);
        assert_eq!(out["konto"]["kurz"], "1,2M");
        assert_eq!(out["konto"]["alt"], true);
        assert_eq!(out["tempo"]["kurz"], "14 m/s", "the other values are the new ones");
        // No values at all (no message yet): only the balance.
        let only = hold_balance(Value::Null, &mut held, true);
        assert_eq!(only["konto"]["alt"], true);
        // A new balance replaces the old one and is no older value.
        let newer = json!({"konto": {"kurz": "1,3M"}});
        assert_eq!(hold_balance(newer.clone(), &mut held, true), newer);
        assert_eq!(hold_balance(without.clone(), &mut held, true)["konto"]["kurz"], "1,3M");
        // The game left: nothing is held, nothing made up.
        assert_eq!(hold_balance(without.clone(), &mut held, false), without);
        assert_eq!(held, None);
        assert_eq!(hold_balance(Value::Null, &mut held, true), Value::Null, "nothing was ever told");
    }

    #[test]
    fn older_and_doubled_profiles_of_verse_kit_for_one_device_are_found_and_the_one_in_use_is_not() {
        let root = std::env::temp_dir().join(format!("versekit-elgato-profile-{}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&root);
        let v3 = root.join("ProfilesV3");
        let game = r"C:\\Games\\StarCitizen\\LIVE\\Bin64\\StarCitizen.exe";
        // (folder, name, device, app): the one bound to the game on the Plus XL, two older beside it, one with the
        // same name and no binding, the only one of the phone, a profile of the player, one without a manifest.
        let made = [
            ("A", "VerseKit Plus XL", "plus", game),
            ("B", "VerseKit Plus XL alt (26.11.)", "plus", ""),
            ("C", "VerseKit Plus XL alt 2 (26.11.)", "plus", ""),
            ("D", "VerseKit Plus XL", "plus", ""),
            ("E", "VerseKit Mobile", "phone", ""),
            ("F", "Main", "plus", "*"),
        ];
        for (folder, name, device, app) in made {
            let dir = v3.join(format!("{folder}.sdProfile"));
            std::fs::create_dir_all(&dir).expect("folder");
            let app = if app.is_empty() { String::new() } else { format!(r#""AppIdentifier":"{app}","#) };
            let text = format!(
                r#"{{{app}"Device":{{"Model":"20GBX9901","UUID":"{device}"}},"Name":"{name}","Version":"3.0"}}"#
            );
            std::fs::write(dir.join("manifest.json"), text).expect("manifest");
        }
        std::fs::create_dir_all(v3.join("G.sdProfile")).expect("folder");
        let profiles = elgato_profiles(&[v3.clone(), root.join("ProfilesV2")]);
        assert_eq!(profiles.len(), 6, "{profiles:?}");
        let _ = std::fs::remove_dir_all(&root);
        // None of them came with a plugin, so none is said to go.
        assert_eq!(old_profiles(&profiles), []);
    }

    /// A profile as installed from the shipped one of `kind` in `edition`; edition 0: made by the player.
    fn installed(name: &str, device: &str, kind: &str, edition: u32, bound: bool) -> ElgatoProfile {
        let preconfigured =
            if edition == 0 { String::new() } else { format!("profiles/VerseKit-StreamDeck-{kind}-DE-{edition}") };
        ElgatoProfile {
            name: name.into(),
            device: device.into(),
            app: if bound { "C:/StarCitizen.exe".into() } else { String::new() },
            changed: 1,
            edition: edition_of(&preconfigured),
            base: base_of(&preconfigured),
        }
    }

    /// Many editions on two devices, all bound to the game, the newest one named as a copy; a third device with one
    /// profile has no line.
    #[test]
    fn old_profiles_are_listed_per_device_beside_the_one_to_keep() {
        let mut profiles = vec![installed("VerseKit MK.2", "m", "MK2", 11, true)];
        for edition in [8, 9, 10] {
            profiles.push(installed(&format!("VerseKit + XL {edition}"), "x", "PlusXL", edition, true));
        }
        profiles.push(installed("VerseKit + XL 11 Kopie", "x", "PlusXL", 11, true));
        for edition in [4, 5, 6, 8, 9, 10] {
            profiles.push(installed(&format!("VerseKit Mobile {edition:02}"), "p", "Mobile", edition, true));
        }
        profiles.push(installed("VerseKit Mobile 11 Kopie", "p", "Mobile", 11, true));
        let found = old_profiles(&profiles);
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!((found[0].base, found[0].keep.as_str()), ("VerseKit-StreamDeck-Mobile", "VerseKit Mobile 11 Kopie"));
        assert_eq!(found[0].old.len(), 6, "{found:?}");
        assert_eq!((found[1].base, found[1].keep.as_str()), ("VerseKit-StreamDeck-PlusXL", "VerseKit + XL 11 Kopie"));
        assert_eq!(found[1].old, ["VerseKit + XL 10", "VerseKit + XL 8", "VerseKit + XL 9"]);
        assert!(found.iter().all(|d| d.bound));
    }

    /// A newer edition is never said to go, also while only an old one is bound to the game; a profile the player
    /// made or that no plugin brought is never said to go.
    #[test]
    fn a_newer_edition_and_a_profile_of_the_player_are_never_said_to_go() {
        let old = installed("VerseKit Neo 8", "n", "Neo", 8, true);
        let new = installed("VerseKit Neo 11", "n", "Neo", 11, false);
        assert_eq!(old_profiles(&[old.clone(), new.clone()]), []);
        let found = old_profiles(&[old, new, installed("VerseKit Neo 7", "n", "Neo", 7, false)]);
        assert_eq!((found[0].keep.as_str(), found[0].old.clone()), ("VerseKit Neo 8", vec!["VerseKit Neo 7".into()]));
        assert!(!found[0].bound, "the one that can go is not bound");
        let own = installed("VerseKit mine", "n", "Neo", 0, true);
        let new = installed("VerseKit Neo 11", "n", "Neo", 11, true);
        assert_eq!(old_profiles(&[own.clone(), new.clone()]), []);
        let found = old_profiles(&[own, new, installed("VerseKit Neo 9", "n", "Neo", 9, false)]);
        assert_eq!(found[0].old, ["VerseKit Neo 9"]);
        assert_eq!(found[0].keep, "VerseKit Neo 11");
    }

    /// A player with an older edition is told, one with the current one or with profiles of their own is not; a copy
    /// counts as a rival; the files to open come from the installed plugin and only when all of them are there.
    #[test]
    fn an_older_shipped_profile_is_found_and_its_new_file_is_opened_from_the_installed_plugin() {
        assert_eq!(base_of("profiles/VerseKit-StreamDeck-Plus-DE-6"), Some("VerseKit-StreamDeck-Plus"));
        assert_eq!(base_of("profiles/VerseKit-StreamDeck-PlusXL-EN-8"), Some("VerseKit-StreamDeck-PlusXL"));
        assert_eq!(base_of("profiles/Other-DE"), None);
        let profile = |name: &str, device: &str, preconfigured: &str| ElgatoProfile {
            name: name.into(),
            device: device.into(),
            app: "C:/StarCitizen.exe".into(),
            changed: 1,
            edition: edition_of(preconfigured),
            base: base_of(preconfigured),
        };
        let old = profile("VerseKit Mobile", "m", "profiles/VerseKit-StreamDeck-Mobile-DE-5");
        let copy = profile("VerseKit Mobile Kopie", "m", "profiles/VerseKit-StreamDeck-Mobile-DE-8");
        let xl = profile("VerseKit 5.13.0", "x", "profiles/VerseKit-StreamDeck-PlusXL-DE-8");
        let own = profile("VerseKit Mobile", "o", "");
        assert_eq!(outdated_profiles(&[old.clone(), xl.clone(), own.clone()], 8), ["VerseKit-StreamDeck-Mobile"]);
        assert_eq!(edition_of("profiles/VerseKit-StreamDeck-XL-DE-7"), 7);
        assert_eq!(edition_of("profiles/VerseKit-StreamDeck-XL-DE"), 1);
        assert_eq!(edition_of(""), 0);
        assert!(outdated_profiles(&[old.clone(), copy.clone(), xl.clone(), own], 8).is_empty());
        let found = old_profiles(&[old, copy]);
        assert_eq!(found[0].keep, "VerseKit Mobile Kopie", "the copy of the new edition is kept");
        assert_eq!(found[0].old, ["VerseKit Mobile"]);

        let folder = crate::testdir::Dir::new("sd-profildateien");
        let base = ["VerseKit-StreamDeck-Mobile"];
        assert_eq!(profile_files(folder.path(), &base, Lang::De, 8), None, "the installed plugin is older");
        let file = folder.path().join("VerseKit-StreamDeck-Mobile-DE-8.streamDeckProfile");
        std::fs::write(&file, b"x").expect("file");
        assert_eq!(profile_files(folder.path(), &base, Lang::De, 8), Some(vec![file]));
        assert_eq!(profile_files(folder.path(), &base, Lang::En, 8), None);
        assert_eq!(profile_files(folder.path(), &[], Lang::De, 8), None);
    }

    #[test]
    fn the_own_stock_goes_out_with_amount_unit_and_place() {
        let folder = crate::testdir::Dir::new("sd-lager");
        let paths = paths_in(&folder.path().to_string_lossy());
        assert_eq!(stock_value(&paths), json!({"posten": []}), "no files: empty");
        let raw = paths.app_file(crate::stock::RAW_FILE);
        std::fs::create_dir_all(std::path::Path::new(&raw).parent().expect("folder")).expect("folder");
        std::fs::write(
            &raw,
            r#"{"format": 1, "posten": [{"material": "Gold", "menge": 3.5, "qualitaet": 700, "ort": "Area18"}]}"#,
        )
        .expect("raw");
        let trade = paths.app_file(crate::stock::TRADE_FILE);
        std::fs::write(
            &trade,
            r#"{"format": 1, "posten": [{"name": "Medpen", "menge": 4, "stueck": true, "ort": "Levski"}]}"#,
        )
        .expect("trade");
        assert_eq!(
            stock_value(&paths)["posten"],
            json!([
                {"name": "Gold", "menge": 3.5, "einheit": "scu", "ort": "Area18", "qualitaet": 700.0},
                {"name": "Medpen", "menge": 4.0, "einheit": "stueck", "ort": "Levski", "qualitaet": null},
            ])
        );
    }

    #[test]
    fn the_key_file_goes_out_and_comes_back_and_refuses_what_it_is_not() {
        let file = KeyFile { port: 51234, key: KEY.into(), pid: 77 };
        assert_eq!(KeyFile::parse(&file.to_text()), Some(file.clone()));
        assert!(!format!("{file:?}").contains(KEY), "the key never in a debug print");
        let other = file.to_text().replace("\"version\": 1", "\"version\": 2");
        assert_eq!(KeyFile::parse(&other), None, "another version");
        assert_eq!(KeyFile::parse(&file.to_text().replace("51234", "0")), None, "port 0");
        assert_eq!(KeyFile::parse(&file.to_text().replace(KEY, "abc")), None, "short key");
        assert_eq!(KeyFile::parse(&file.to_text().replace(KEY, &KEY.to_uppercase())), None, "upper case");
        assert_eq!(KeyFile::parse("kein json"), None);
        let with_bom = format!("\u{feff}{}", file.to_text());
        assert_eq!(KeyFile::parse(&with_bom), Some(file), "a byte order mark is allowed");
    }

    /// Paths whose configuration folder lies in `home`.
    fn paths_in(home: &str) -> Paths {
        let host = crate::paths::Host::new(
            crate::pypath::Flavor::native(),
            &[("APPDATA", home), ("XDG_CONFIG_HOME", home), (crate::envvars::ENV_HOME, home)],
            home,
        );
        Paths::new(host)
    }

    #[test]
    fn the_plugin_takes_the_run_on_the_real_data_and_the_one_on_a_copy_only_where_the_real_one_is_silent() {
        let dir = crate::testdir::Dir::new("sd-testkey");
        let home = dir.path().join("echt").to_string_lossy().into_owned();
        let paths = paths_in(&home);
        let test = test_key_file_in(&dir.path().join("temp"));
        let key = |port: u16, pid: u32| KeyFile { port, key: KEY.into(), pid };
        let (real, copy) = (key(40001, 1), key(40002, 2));
        let found =
            |answering: &[u16]| find_key_file(&paths, Some(&test), |k| answering.contains(&k.port)).map(|k| k.port);
        assert_eq!(found(&[]), None, "no file at all");
        write_key_file_at(&test, &copy).expect("copy");
        assert_eq!(found(&[40002]), Some(40002), "only the copy runs: the plugin finds it");
        assert_eq!(found(&[]), Some(40002), "nothing answers: the file there is still told");
        write_key_file(&paths, &real).expect("real");
        assert_eq!(found(&[40001, 40002]), Some(40001), "both run: the real data first");
        assert_eq!(found(&[40002]), Some(40002), "the real file is stale: the copy that answers");
        assert_eq!(found(&[]), Some(40001), "neither answers: the real one is told");
        assert_eq!(
            find_key_file(&paths, None, |_| true).map(|k| k.port),
            Some(40001),
            "no place for a copy: as before"
        );
        // The copy never touches the folder of the real data: its file lies in a folder of its own.
        assert!(!test.starts_with(&home), "{test}");
        assert!(read_key_file_at(&key_file_path(&paths)) == Some(real), "the real file is what it was");
        // The copy takes its file away at its end, and only its own.
        remove_key_file_at(&test, 99);
        assert!(read_key_file_at(&test).is_some(), "another process' file stays");
        remove_key_file_at(&test, 2);
        assert!(read_key_file_at(&test).is_none());
    }

    #[test]
    fn the_key_file_of_a_copy_lies_in_a_folder_of_its_own_in_the_folder_only_the_user_reads() {
        let place = test_key_file_in(std::path::Path::new("base"));
        assert!(place.contains(TEST_KEY_FOLDER) && place.ends_with(KEY_FILE), "{place}");
        #[cfg(windows)]
        assert!(test_key_file().is_some_and(|p| p.starts_with(&*std::env::temp_dir().to_string_lossy())));
    }

    #[test]
    fn game_actions_are_blocked_by_the_rights_of_verse_kit_first_then_by_the_rights_of_the_game() {
        assert_eq!(rights_block(Some(true), Some(true)), Some("admin"));
        assert_eq!(rights_block(Some(true), None), Some("admin"));
        assert_eq!(rights_block(Some(false), Some(true)), Some("spiel_admin"));
        assert_eq!(rights_block(None, Some(true)), Some("spiel_admin"));
        assert_eq!(rights_block(Some(false), Some(false)), None);
        assert_eq!(rights_block(Some(false), None), None, "a game that cannot be asked blocks nothing");
        assert_eq!(rights_block(None, None), None);
    }

    #[test]
    fn a_new_key_is_valid_and_another_each_time() {
        let a = new_key().expect("random");
        let b = new_key().expect("random");
        assert!(valid_key(&a) && valid_key(&b));
        assert_ne!(a, b);
        assert!(same_secret(&a, &a.clone()));
        assert!(!same_secret(&a, &b));
        assert!(!same_secret(&a, &a[..63]));
    }

    #[test]
    fn every_action_has_its_own_id_uuid_and_a_known_symbol() {
        let mut ids: Vec<&str> = Action::ALL.iter().map(|a| a.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), Action::ALL.len());
        for action in Action::ALL {
            assert_eq!(Action::from_id(action.id()), Some(action));
            assert_eq!(Action::from_uuid(&action.uuid()), Some(action));
            assert!(
                action.uuid().bytes().all(|b| b.is_ascii_lowercase() || b == b'.' || b == b'-'),
                "{}",
                action.uuid()
            );
            // A symbol of the game from CIG, or a Lucide symbol of the repository.
            if crate::cig_icons::is_cig(action.icon()) {
                continue;
            }
            let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tools/symbol-vorlagen")
                .join(format!("{}.svg", action.icon()));
            assert!(file.is_file(), "Lucide symbol missing: {}", action.icon());
        }
    }

    #[test]
    fn every_action_has_a_name_and_a_tooltip_in_both_languages() {
        for lang in crate::language::Lang::ALL {
            for action in Action::ALL {
                for key in [action.label_key(), action.tooltip_key()] {
                    assert!(crate::language::text_in(lang, &key).is_some_and(|t| !t.is_empty()), "{key} {lang:?}");
                }
            }
        }
    }

    #[test]
    fn every_page_has_a_name_in_both_languages_and_stands_once() {
        let mut seen = PAGES.to_vec();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), PAGES.len());
        for lang in crate::language::Lang::ALL {
            for page in PAGES {
                assert!(crate::language::text_in(lang, page).is_some(), "{page} {lang:?}");
            }
        }
        for page in [PAGE_CONTESTED, PAGE_FINANCES, PAGE_CONTROLS] {
            assert!(page_allowed(page), "{page}");
        }
    }

    #[test]
    fn the_commands_of_the_plugin_are_read_and_written_the_same_way() {
        let all = [
            Command::Overlay,
            Command::Main,
            Command::RefineryScan,
            Command::Blueprint,
            Command::Stock,
            Command::UnitStock,
            Command::Search,
            Command::Picture,
            Command::MiningScanner,
            Command::ClickThrough,
            Command::Sounds,
            Command::AutoPage,
            Command::StickyNotes,
            Command::Page("hf_bergbau".into()),
            Command::GameAction { action: "v_toggle_mining_laser_type".into(), phase: Phase::Down },
            Command::GameAction { action: "v_toggle_mining_laser_type".into(), phase: Phase::Up },
            Command::GameActionsInUse(vec!["v_eject".into(), "pl_use".into()]),
            Command::DeviceHint(Some("Stream Deck Neo".into())),
            Command::DeviceHint(None),
            Command::BindingsFolder,
            Command::PluginVersion("5.7.0.12345".into()),
            Command::NumbersInUse(true),
            Command::NumbersInUse(false),
            Command::Devices(vec![
                DeckDevice { id: "A1".into(), name: "Stream Deck +".into(), kind: Some(7), size: None },
                DeckDevice { id: "V".into(), name: "Virtual".into(), kind: Some(11), size: Some((5, 3)) },
            ]),
            Command::Devices(Vec::new()),
            Command::OfferProfile(Some("A1".into())),
            Command::OfferProfile(None),
            Command::ProfileAsked("A1".into()),
        ];
        for command in all {
            assert_eq!(parse_command(command_body(&command).as_bytes()), Ok(command.clone()), "{command:?}");
        }
        assert_eq!(parse_command(br#"{"id":"contested"}"#), Ok(Command::Page(PAGE_CONTESTED.into())));
        assert_eq!(parse_command(br#"{"id":"konto"}"#), Ok(Command::Page(PAGE_FINANCES.into())));
    }

    #[test]
    fn every_press_on_the_main_window_does_what_the_key_shows() {
        assert_eq!(MainWindow::of(false, false).press(), MainPress::Open, "closed: open");
        assert_eq!(MainWindow::of(false, true).press(), MainPress::Open, "not shown counts as closed");
        assert_eq!(MainWindow::of(true, false).press(), MainPress::ToFront, "behind: to the front, not closed");
        assert_eq!(MainWindow::of(true, true).press(), MainPress::Close, "in front: closed with one press");
        for window in [MainWindow::Closed, MainWindow::Behind, MainWindow::Front] {
            assert_eq!(MainWindow::from_id(window.id()), Some(window));
        }
    }

    #[test]
    fn a_question_is_open_only_while_the_program_that_asked_it_runs() {
        assert!(ask_still_open(100, AppRun::Since(50), 100_000_000));
        assert!(!ask_still_open(100, AppRun::Since(101), 200), "started anew");
        assert!(!ask_still_open(100, AppRun::Off, 101));
        assert!(ask_still_open(100, AppRun::Unknown, 200));
        assert!(!ask_still_open(100, AppRun::Unknown, 100 + ASK_HOLDS_UNKNOWN));
    }

    #[test]
    fn an_asking_for_the_plugin_and_for_profiles_is_kept_over_a_new_start() {
        let root = crate::testdir::fresh("deck-gefragt");
        let text = root.to_string_lossy().into_owned();
        let env: [(&str, &str); 3] = [("HOME", &text), ("USERPROFILE", &text), ("APPDATA", &text)];
        let host = crate::paths::Host::new(crate::pypath::Flavor::native(), &env, &text).with_drives(&[]);
        let paths = crate::paths::Paths::new(host);
        let app = AppRun::Since(10);
        assert!(!plugin_ask_open(&paths, Some("5.13.0.1"), app, 100), "nothing asked");
        note_plugin_ask(&paths, "5.14.0.7", 100);
        let again = crate::paths::Paths::new(paths.host.clone());
        assert!(plugin_ask_open(&again, Some("5.13.0.1"), app, 200));
        assert!(plugin_ask_open(&again, None, app, 200), "a first installation");
        assert!(!plugin_ask_open(&again, Some("5.14.0.7"), app, 200), "confirmed");
        assert!(!plugin_ask_open(&again, Some("5.15.0.1"), app, 200), "confirmed with a newer file");
        assert!(!plugin_ask_open(&again, Some("5.13.0.1"), AppRun::Since(101), 200), "the program started anew");

        note_profile_ask(&paths, "VerseKit-StreamDeck-Mobile", BY_PLUGIN, 100);
        note_profile_ask(&paths, "VerseKit-StreamDeck-XL", BY_VERSEKIT, 100);
        note_profile_ask(&paths, "VerseKit-StreamDeck-Mobile", BY_VERSEKIT, 120);
        note_profile_ask(&paths, "not-a-device", BY_VERSEKIT, 120);
        let kept = open_profile_asks(&again, app, 200);
        let seen: Vec<(&str, u64, char)> = kept.iter().map(|a| (a.base, a.at, a.by)).collect();
        assert_eq!(
            seen,
            [("VerseKit-StreamDeck-XL", 100, BY_VERSEKIT), ("VerseKit-StreamDeck-Mobile", 120, BY_VERSEKIT)]
        );
        assert!(open_profile_asks(&again, AppRun::Off, 200).is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_plugin_that_lacks_a_profile_file_is_opened_again_and_not_asked_for_twice() {
        let root = crate::testdir::fresh("deck-beschaedigt");
        let text = root.to_string_lossy().into_owned();
        let env: [(&str, &str); 3] = [("HOME", &text), ("USERPROFILE", &text), ("APPDATA", &text)];
        let host = crate::paths::Host::new(crate::pypath::Flavor::native(), &env, &text).with_drives(&[]);
        let paths = crate::paths::Paths::new(host);
        let (version, app) = (Some("5.14.0.7"), AppRun::Since(10));
        let step = |complete, again| plugin_step_now(&paths, version, version, complete, again, app, 200);
        assert_eq!(step(true, false), PluginStep::Installed);
        assert_eq!(step(false, false), PluginStep::Open);
        note_plugin_ask(&paths, "5.14.0.7", 100);
        assert_eq!(step(false, false), PluginStep::Waiting, "the question may be open");
        assert_eq!(step(false, true), PluginStep::Open);
        assert_eq!(step(true, false), PluginStep::Installed);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_press_opens_no_question_twice_unless_pressed_once_more() {
        assert_eq!(plugin_step(Some("5.14.0.7"), Some("5.14.0.7"), false, false), PluginStep::Installed);
        assert_eq!(plugin_step(Some("5.13.0.1"), Some("5.14.0.7"), false, false), PluginStep::Open);
        assert_eq!(plugin_step(None, Some("5.14.0.7"), true, false), PluginStep::Waiting);
        assert_eq!(plugin_step(None, Some("5.14.0.7"), true, true), PluginStep::Open);
        let (xl, mobile, neo) = ("VerseKit-StreamDeck-XL", "VerseKit-StreamDeck-Mobile", "VerseKit-StreamDeck-Neo");
        let plan = profile_plan(&[xl, mobile, neo], &[mobile], &[neo], None);
        assert_eq!((&plan.open[..], &plan.asked[..], &plan.installed[..]), (&[xl][..], &[mobile][..], &[neo][..]));
        let key = plan.held_key().expect("held");
        let again = profile_plan(&[xl, mobile, neo], &[xl, mobile], &[neo], Some(&key));
        assert_eq!(again.asked, [xl, mobile], "another set of held ones: told anew");
        let again = profile_plan(&[mobile, neo], &[mobile], &[neo], Some(&key));
        assert_eq!(again.open, [mobile, neo]);
    }

    #[test]
    fn a_kind_of_device_counts_as_installed_when_every_one_of_it_has_the_profile() {
        let profile = |device: &str, edition| ElgatoProfile {
            name: String::new(),
            device: device.into(),
            app: String::new(),
            changed: 0,
            edition,
            base: Some("VerseKit-StreamDeck-XL"),
        };
        let one = [profile("a", PROFILE_EDITION)];
        let xl = "VerseKit-StreamDeck-XL";
        assert_eq!(installed_bases(&[xl], &one), ["VerseKit-StreamDeck-XL"]);
        assert!(installed_bases(&[xl, xl], &one).is_empty(), "the second one has none");
        assert!(installed_bases(&[xl], &[profile("a", PROFILE_EDITION - 1)]).is_empty());
        assert!(installed_bases(&[xl], &[]).is_empty());
    }

    #[test]
    fn the_size_counts_only_for_a_kind_whose_size_the_player_sets() {
        for (kind, base) in profile_kinds() {
            assert_eq!(profile_base_for(kind, None), Some(base), "without a size the first one");
            let small = profile_base_for(kind, Some((3, 2)));
            assert_eq!(small == Some(base), !resizable(kind), "kind {kind}");
        }
        assert_eq!([3, 11].map(resizable), [true, true]);
        assert_eq!(profile_base_for(3, Some((8, 4))), Some("VerseKit-StreamDeck-Mobile"), "the name it always had");
        assert_eq!(profile_base_for(11, Some((2, 2))), None, "too small");
        // Each size has its profile, and each profile of such a kind its size.
        let sized: Vec<&str> =
            PROFILE_DEVICES.iter().filter(|(kind, ..)| resizable(*kind)).map(|(_, base, _)| *base).collect();
        assert_eq!(sized.len(), PROFILE_SIZES.len());
        for (base, size) in PROFILE_SIZES {
            assert!(sized.contains(&base));
            assert_eq!(profile_base_for(kind_of_base(base).expect("kind"), Some(size)), Some(base));
            let label = format!("{}×{}", size.0, size.1);
            assert!(device_label(base).ends_with(&label) || base == "VerseKit-StreamDeck-Mobile", "{base}");
            assert!(!kind_label(base).contains('×'));
        }
    }

    /// The profiles of two sizes on one deck stay side by side: neither is an old one of the other.
    #[test]
    fn the_profiles_of_two_sizes_are_no_old_ones_of_each_other() {
        let installed = |base: &str, edition: u32| {
            let from = format!("profiles/{base}-DE-{edition}");
            ElgatoProfile {
                name: format!("VerseKit {base} {edition}"),
                device: "m".into(),
                app: String::new(),
                changed: u128::from(edition),
                edition,
                base: base_of(&from),
            }
        };
        let (large, small) = ("VerseKit-StreamDeck-Mobile", "VerseKit-StreamDeck-Mobile5x3");
        assert_eq!(base_of("profiles/VerseKit-StreamDeck-Mobile5x3-DE-11"), Some(small));
        let both = [installed(large, 11), installed(small, 11)];
        assert_eq!(old_profiles(&both), []);
        assert!(outdated_profiles(&both, 11).is_empty());
        // An old one of a size is told beside the current one of that size.
        let found = old_profiles(&[installed(large, 11), installed(small, 11), installed(large, 9)]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].old, ["VerseKit VerseKit-StreamDeck-Mobile 9"]);
        // The player has the current profile of the size in use: the old one of another size is nothing to say.
        assert!(outdated_profiles(&[installed(large, 9), installed(small, 11)], 11).is_empty());
        assert_eq!(outdated_profiles(&[installed(large, 9), installed(small, 9)], 11), [large, small]);
    }

    #[test]
    fn the_stream_deck_program_is_found_wherever_it_was_installed() {
        use std::path::Path;
        let files = [
            "D:/Apps/Elgato/StreamDeck/StreamDeck.exe",
            "E:/Tools/SD/StreamDeck.exe",
            "C:/Program Files/Elgato/StreamDeck/StreamDeck.exe",
        ];
        let is_file = |p: &Path| files.iter().any(|f| Path::new(f) == p);
        let is_dir = |p: &Path| p == Path::new("C:/Users/x/AppData/Roaming/Elgato/StreamDeck");
        let by = |hints: &AppHints| app_from(hints, is_file, is_dir).map(|f| f.by);
        let mut hints = AppHints { program_folders: vec!["C:/Programme".into()], ..AppHints::default() };
        assert_eq!(by(&hints), None, "not under the programs and nothing else");
        hints.app_paths = vec!["\"D:/Apps/Elgato/StreamDeck/StreamDeck.exe\"".into()];
        assert_eq!(by(&hints), Some("app_paths"), "installed elsewhere, named in App Paths");
        hints.app_paths.clear();
        hints.uninstall = vec!["E:/Tools/SD".into()];
        assert_eq!(by(&hints), Some("deinstallation"));
        hints.uninstall.clear();
        hints.running = Some("F:/x/StreamDeck.exe".into());
        assert_eq!(by(&hints), Some("prozess"), "a running program is there");
        hints.running = None;
        hints.data_folder = Some("C:/Users/x/AppData/Roaming/Elgato/StreamDeck".into());
        assert_eq!(by(&hints), Some("daten"), "only its data folder");
        hints.program_folders.push("C:/Program Files".into());
        assert_eq!(by(&hints), Some("programme"), "the usual place first");
        let path = app_from(&hints, is_file, is_dir).map(|f| f.path).expect("found");
        assert_eq!(Path::new(&path), Path::new("C:/Program Files/Elgato/StreamDeck/StreamDeck.exe"));
        hints.data_folder = Some("C:/nirgends".into());
        hints.program_folders.clear();
        assert_eq!(by(&hints), None, "a data folder that is not there is no hint");
    }

    /// What the search finds on this computer; run by hand with `--ignored --nocapture`.
    #[test]
    #[ignore = "looks at the programs of this computer"]
    fn the_stream_deck_program_of_this_computer() {
        println!("{:?}", app_found(&crate::paths::Host::current()));
    }

    #[test]
    fn plugin_versions_compare_number_by_number() {
        assert!(version_older("5.6.2.0", "5.6.2.12"));
        assert!(version_older("5.6.2.99999", "5.7.0.1"));
        assert!(version_older("5.7.0.9", "5.7.0.10"), "as numbers, not as letters");
        assert!(version_older("5.7", "5.7.0.1"), "a missing number counts as 0");
        assert!(!version_older("5.7.0.10", "5.7.0.9"));
        assert!(!version_older("5.7.0.10", "5.7.0.10"), "the same is not older");
        assert!(!version_older("unbekannt", "5.7.0.1"), "what is no version is never older");
    }

    #[test]
    fn the_version_of_a_plugin_file_is_read_from_its_manifest() {
        let mut zip = crate::zip::Builder::new((2026, 1, 1, 0, 0, 0));
        zip.add("com.xharig.versekit.sdPlugin/manifest.json", br#"{"Version":"5.7.0.123"}"#).expect("add");
        zip.add("com.xharig.versekit.sdPlugin/profiles/x/manifest.json", br#"{"Version":"9.9.9.9"}"#).expect("add");
        let file = zip.finish().expect("zip");
        assert_eq!(plugin_file_version(&file).as_deref(), Some("5.7.0.123"));
        assert_eq!(plugin_file_version(b"kein zip"), None);
    }

    #[test]
    fn a_command_that_is_not_one_is_refused_with_its_reason() {
        let cases: &[(&[u8], Refusal)] = &[
            (b"kein json", Refusal::Json),
            (b"[1,2]", Refusal::Json),
            (br#"{"ID":"overlay"}"#, Refusal::Id),
            (br#"{"id":"format_c"}"#, Refusal::Id),
            (br#"{"id":"seite"}"#, Refusal::Page),
            (br#"{"id":"seite","seite":"gibt_es_nicht"}"#, Refusal::Page),
            (br#"{"id":"seite","seite":"../etwas"}"#, Refusal::Page),
            (br#"{"id":"spielaktion","phase":"runter"}"#, Refusal::GameAction),
            (br#"{"id":"spielaktion","aktion":"v eject","phase":"runter"}"#, Refusal::GameAction),
            (br#"{"id":"spielaktion","aktion":"v_eject"}"#, Refusal::Phase),
            (br#"{"id":"spielaktion","aktion":"v_eject","phase":"halten"}"#, Refusal::Phase),
            (br#"{"id":"spielaktionen_melden","aktionen":"v_eject"}"#, Refusal::List),
            (br#"{"id":"spielaktionen_melden","aktionen":[1]}"#, Refusal::List),
            (br#"{"id":"zahlen_melden"}"#, Refusal::Json),
            (br#"{"id":"zahlen_melden","in_benutzung":"ja"}"#, Refusal::Json),
            (br#"{"id":"plugin_version"}"#, Refusal::Json),
            (br#"{"id":"plugin_version","version":"5.7.0.x"}"#, Refusal::Json),
            (br#"{"id":"plugin_version","version":"1.2.3.4.5"}"#, Refusal::Json),
        ];
        for (body, refusal) in cases {
            assert_eq!(parse_command(body), Err(*refusal), "{}", String::from_utf8_lossy(body));
        }
        let long: Vec<String> = (0..=MAX_REPORTED_ACTIONS).map(|n| format!("a{n}")).collect();
        let body = json!({"id": "spielaktionen_melden", "aktionen": long}).to_string();
        assert_eq!(parse_command(body.as_bytes()), Err(Refusal::List));
    }

    /// Names of the longest form a game action may have, each one different.
    fn longest_names(count: usize) -> Vec<String> {
        (0..count).map(|n| format!("v_{n:04}_{}", "x".repeat(96 - 7))).collect()
    }

    #[test]
    fn a_report_of_the_most_actions_with_the_longest_names_fits_into_one_body_and_one_more_is_refused() {
        let most = longest_names(MAX_REPORTED_ACTIONS);
        assert!(most.iter().all(|n| n.len() == 96 && plausible_action_name(n)));
        let body = command_body(&Command::GameActionsInUse(most.clone()));
        assert!(body.len() <= MAX_BODY, "{} bytes", body.len());
        assert_eq!(parse_command(body.as_bytes()), Ok(Command::GameActionsInUse(most)));
        let one_more = command_body(&Command::GameActionsInUse(longest_names(MAX_REPORTED_ACTIONS + 1)));
        assert_eq!(parse_command(one_more.as_bytes()), Err(Refusal::List));
        // The profiles of the + XL name 162 game actions; a report of more than that goes through whole.
        let xl = longest_names(200);
        let body = command_body(&Command::GameActionsInUse(xl.clone()));
        assert!(body.len() <= MAX_BODY, "{} bytes", body.len());
        assert_eq!(parse_command(body.as_bytes()), Ok(Command::GameActionsInUse(xl)));
    }

    #[test]
    fn a_press_and_its_release_count_as_one_press() {
        let down = Command::GameAction { action: "v_eject".into(), phase: Phase::Down };
        let up = Command::GameAction { action: "v_eject".into(), phase: Phase::Up };
        assert_eq!(down.limit_key(), "spielaktion:v_eject");
        assert_eq!(up.limit_key(), "", "the release is not counted");
    }

    /// Lines of a real game log (4.x): leaving the seat of the pilot after landing, choosing a quantum target in the
    /// same ship, and another line of the same ship.
    const RELEASED: &str = "<2026-11-25T20:26:33.338Z> [Notice] <Vehicle Control Flow> CVehicleMovementBase::ClearDriver: \
        Local client node [200000000001] releasing control token for 'RSI_Constellation_Andromeda_GS_465232524500' \
        [465232524500] [Team_CGP4][Vehicle]";
    const TARGET: &str = "<2026-11-25T20:05:53.305Z> [Notice] <Player Selected Quantum Target - Local> [ItemNavigation][CL][36044] \
        | NOT AUTH | RSI_Constellation_Andromeda_GS_465232524500[465232524500]|CSCItemNavigation::OnPlayerSelectedQuantumTarget\
        |Player has selected point rs_ext_nyx-castra_jp1 as their destination, routing locally [Team_CGP4][QuantumTravel]";
    const NOT_GRANTED: &str = "<2026-11-25T20:12:45.100Z> [Notice] <SCItemVehicleLandingGearSystem::OnEngineStateChange()> \
        Failed to detach vehicle due to control token not being granted [Team_CGP4][Docker]";

    #[test]
    fn leaving_the_seat_asks_for_the_page_on_foot_and_other_lines_ask_for_nothing() {
        assert_eq!(
            device_page_in(RELEASED),
            Some((DevicePage::OnFoot, crate::logtime::seconds("2026-11-25T20:26:33.338Z")))
        );
        assert!(device_page_in(RELEASED).is_some_and(|(_, at)| at.is_some()), "the stamp of the line");
        for other in [TARGET, NOT_GRANTED, "", "<Vehicle Control Flow> something else"] {
            assert_eq!(device_page_in(other), None, "{other}");
        }
        let section = format!("{TARGET}\n{RELEASED}\n{NOT_GRANTED}\n");
        assert_eq!(device_page_in(&section).map(|(page, _)| page), Some(DevicePage::OnFoot), "found among other lines");
    }

    #[test]
    fn the_page_on_foot_is_found_by_its_name_in_both_languages() {
        let names = |list: &[&str]| list.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        let plus_xl = names(&["", "Bergbau", "Bergung", "Dogfight", "Flug", "Zu Fuß", "Fahrzeug"]);
        assert_eq!(DevicePage::OnFoot.number_in(&plus_xl), Some(5));
        let mk2 = names(&["Pages", "Start 1", "Flight 3", "On Foot 1", "On Foot 2", "Vehicle 1"]);
        assert_eq!(DevicePage::OnFoot.number_in(&mk2), Some(3), "the first of several");
        assert_eq!(DevicePage::OnFoot.number_in(&names(&["Start", "Flug"])), None);
        assert_eq!(DevicePage::Flight.number_in(&plus_xl), Some(4));
        assert_eq!(DevicePage::Vehicle.number_in(&mk2), Some(5));
        let turret = names(&["Emotes 3", "Geschütz 1", "Geschütz 2", "Turret 1"]);
        assert_eq!(DevicePage::Turret.number_in(&turret), Some(1));
        assert_eq!(DevicePage::Back.number_in(&plus_xl), None, "the page before has no name");
        // The new layout: the exact names, never a longer word that begins with one.
        let fresh = names(&["Flug", "Kampf", "Flughilfe", "Fahrzeug", "Körper", "Flight aids", "Body"]);
        assert_eq!(DevicePage::Flight.number_in(&names(&["Flughilfe", "Flug"])), Some(1));
        assert_eq!(DevicePage::Flight.number_in(&fresh), Some(0));
        assert_eq!(DevicePage::OnFoot.number_in(&fresh), Some(4));
        assert_eq!(DevicePage::Combat.number_in(&fresh), Some(1));
        assert_eq!(DevicePage::Flight.number_in(&names(&["Flughilfe", "Flight aids"])), None);
    }

    fn state_of(messages: Vec<Vec<u8>>, now: std::time::Instant) -> crate::telemetry::State {
        let mut state = crate::telemetry::State::default();
        for message in messages {
            state.take(&message, now);
        }
        state
    }

    /// The seat from the samples of the stream: the pilot seat of a fighter (as the game sent it), on foot, a crash,
    /// and the made-up gunner, ground vehicle and chair.
    #[test]
    fn the_seat_is_read_from_the_telemetry() {
        use crate::telemetry::sample;
        let now = std::time::Instant::now();
        let seat = |messages| Seat::of(&state_of(messages, now), now);
        assert_eq!(seat(sample::flying()), Some(Seat::Ship));
        assert_eq!(seat(sample::on_foot()), Some(Seat::None));
        assert_eq!(seat(sample::crash()), Some(Seat::None));
        assert_eq!(seat(sample::seated(2, 1)), Some(Seat::Gunner));
        assert_eq!(seat(sample::seated(1, 2)), Some(Seat::Ground));
        assert_eq!(seat(sample::seated(0, 1)), Some(Seat::Ship), "a seat without a role in a ship");
        assert_eq!(seat(sample::seated(0, 0)), Some(Seat::None), "a chair: seated without a vehicle");
        // The seats of the Constellation Mk V as LIVE 4.10.3 sent them: the turret seats with the role crew.
        for (name, role, wanted) in [
            ("RSI_Constellation_Mk5_Gunner_SeatDashboard_100000000009", 3, Seat::Gunner),
            ("RSI_Perseus_Torpedo_Console_940910290160", 3, Seat::Gunner),
            ("RSI_Constellation_Mk5_Gunner_Right_SeatDashboard_100000000010", 3, Seat::Gunner),
            ("RSI_Constellation_Mk5_CoPilot_SeatDashboard_100000000011", 1, Seat::Ship),
            ("ANVL_Lightning_F8_SCItem_Seat_Pilot_100000000006", 1, Seat::Ship),
            ("SOME_TURRET_SEAT_100000000012", 3, Seat::Gunner),
        ] {
            assert_eq!(seat(sample::seated_in(name, role, 1)), Some(wanted), "{name}");
        }
        assert_eq!(seat(sample::seated_in("SEAT_100000000013", 3, 1)), Some(Seat::Ship), "crew elsewhere: the ship");
        assert_eq!(Seat::of(&crate::telemetry::State::default(), now), None, "no stream");
        let late = now + crate::telemetry::FRESH + std::time::Duration::from_millis(1);
        assert_eq!(Seat::of(&state_of(sample::flying(), now), late), None, "old values tell nothing");
        assert_eq!(Seat::Ship.page(), Some(DevicePage::Flight));
        assert_eq!(Seat::Gunner.page(), Some(DevicePage::Turret));
        assert_eq!(Seat::Ground.page(), Some(DevicePage::Vehicle));
        assert_eq!(Seat::None.page(), None);
    }

    /// The kinds of shield come from the ships file of the game data, by class name in any case; a ship without one,
    /// an unknown word and a file of another format give none.
    #[test]
    fn the_kind_of_shield_is_read_from_the_ships_file_and_goes_into_the_state() {
        let folder = std::env::temp_dir().join(format!("versekit-schild-{}", crate::testdir::run_tag()));
        std::fs::create_dir_all(&folder).expect("folder");
        let file = folder.join("spiel-schiffe.json");
        let format = crate::ships::ERKUL_FILE_FORMAT;
        let ships = format!(
            r#"{{"format": {format}, "werte_stand": 5, "schiffe": {{
            "rsimeteor": {{"id": "RSI_Meteor", "werte": {{"schild": "bubble"}}}},
            "anvlhornetf7cmk2": {{"id": "ANVL_Hornet_F7C_Mk2", "werte": {{"scm": 220.0, "schild": "Quadrant"}}}},
            "argomole": {{"id": "ARGO_MOLE", "werte": {{"fracht": 32.0}}}},
            "odd": {{"id": "ODD_Ship", "werte": {{"schild": "ring"}}}}}}}}"#
        );
        std::fs::write(&file, ships).expect("write");
        let kinds = shield_kinds_in(&file.to_string_lossy());
        assert_eq!(kinds.get("rsi_meteor"), Some(&ShieldKind::Bubble));
        assert_eq!(kinds.get("anvl_hornet_f7c_mk2"), Some(&ShieldKind::Quadrant), "any case");
        assert_eq!(kinds.len(), 2, "no kind for a ship without one or with an unknown word: {kinds:?}");
        std::fs::write(&file, r#"{"format": 1, "schiffe": {"a": {"id": "A", "werte": {"schild": "bubble"}}}}"#)
            .expect("write");
        assert!(shield_kinds_in(&file.to_string_lossy()).is_empty(), "another format");
        let _ = std::fs::remove_dir_all(&folder);
        let state = State::parse(
            &json!({"version": PROTOCOL, "rev": 1, FIELD_SHIELD: shield_value(Some(ShieldKind::Bubble))}).to_string(),
        );
        assert_eq!(shield_of(&state.expect("state")), Some(ShieldKind::Bubble));
        let state = State::parse(&json!({"version": PROTOCOL, "rev": 1, FIELD_SHIELD: shield_value(None)}).to_string());
        assert_eq!(shield_of(&state.expect("state")), None);
    }

    /// In LIVE 4.10.3 the factory list of the page Flug leaves out the health and the shields the game does not send;
    /// with the values of 5.0 it is whole, and so is the list of the player and a list of which nothing comes.
    #[test]
    fn the_factory_list_of_a_dial_leaves_out_what_the_game_does_not_send() {
        use crate::telemetry::sample;
        let now = std::time::Instant::now();
        let state_with = |messages: Vec<Vec<u8>>| {
            let limits = crate::telemetry::warnings::Limits::default();
            let values = telemetry_value(&state_of(messages, now), now, crate::language::Lang::De, &limits);
            State::parse(&json!({"version": PROTOCOL, "rev": 1, FIELD_TELEMETRY: values}).to_string()).expect("state")
        };
        let live = state_with(sample::flying_live());
        assert!(live.get(FIELD_TELEMETRY).and_then(|t| t.get("zustand")).is_none(), "no health of 0 % in the state");
        assert_eq!(
            dial_values_shown(&json!({}), Some("Flug"), Some(&live)),
            ["tempo", "wasserstoff", "kompass"],
            "no quantum either"
        );
        let ptu = state_with(sample::flying());
        assert_eq!(
            dial_values_shown(&json!({}), Some("Flug"), Some(&ptu)),
            page_dial_values("Flug").unwrap_or_default()
        );
        let own = json!({"werte": ["zustand", "tempo"]});
        assert_eq!(dial_values_shown(&own, Some("Flug"), Some(&live)), ["zustand", "tempo"], "the list of the player");
        let on_foot = state_with(sample::on_foot());
        assert_eq!(
            dial_values_shown(&json!({}), Some("Bergung"), Some(&on_foot)),
            page_dial_values("Bergung").unwrap_or_default(),
            "nothing of the list comes: the list stays"
        );
        assert_eq!(dial_values_shown(&json!({}), Some("Flug"), None), page_dial_values("Flug").unwrap_or_default());
    }

    /// Each page of the profiles that has a list names only values of the catalogue, each once; a dial without a list
    /// of its own takes the list of its page, and the suggested one elsewhere.
    #[test]
    fn the_pages_bring_their_lists_for_the_telemetry_dial() {
        for (names, values) in PAGE_DIAL_VALUES {
            for value in *values {
                assert!(crate::telemetry::catalog::entry(value).is_some(), "{names:?}: {value}");
            }
            let mut unique = values.to_vec();
            unique.dedup();
            assert_eq!(unique.len(), values.len(), "{names:?}");
        }
        assert_eq!(
            page_dial_values("Flug"),
            Some(&["tempo", "wasserstoff", "quantum", "schilde", "zustand", "kompass"][..])
        );
        assert_eq!(page_dial_values("Flight 2"), page_dial_values("Flug"), "English and numbered");
        assert!(page_dial_values("Zu Fuß 1").is_some_and(|v| v.contains(&"sauerstoff")));
        assert_eq!(page_dial_values("Info"), None);
        assert_eq!(dial_values_on(&json!({}), Some("Bergbau")), page_dial_values("Bergbau").unwrap_or_default());
        assert_eq!(
            dial_values_on(&json!({"werte": ["konto"]}), Some("Bergbau")),
            ["konto"],
            "the list of the player wins"
        );
        assert_eq!(dial_values_on(&json!({}), Some("Emotes")), SUGGESTED_DIAL);
        assert_eq!(dial_values_on(&json!({}), None), SUGGESTED_DIAL);
    }

    /// A game action dial shows the value of its game action unless the player chose another or none.
    #[test]
    fn a_game_action_dial_shows_the_value_of_its_action_or_the_one_chosen() {
        let actions = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for (action, value) in [
            ("v_ifcs_speed_limiter_decrement", Some("tempo")),
            ("v_engineering_assignment_shields_decrease", Some("schilde")),
            ("v_shield_raise_level_back", Some("schilde")),
            ("v_engineering_assignment_engine_increase", Some("strom_triebwerke")),
            ("v_engineering_assignment_weapons_decrease", Some("strom_waffen")),
            ("spaceship_general.v_cooler_throttle_down", Some("strom_kuehler")),
            ("v_decrease_mining_throttle", None),
            ("v_target_cycle_hostile_back", None),
            ("player.zoom_out", None),
        ] {
            assert_eq!(auto_value(action), value, "{action}");
            if let Some(value) = value {
                assert!(crate::telemetry::catalog::entry(value).is_some(), "{value}");
            }
        }
        let speed = actions(&["v_ifcs_speed_limiter_decrement", "v_ifcs_speed_limiter_increment"]);
        assert_eq!(shown_value(&json!({}), &speed).as_deref(), Some("tempo"));
        assert_eq!(shown_value(&json!({"anzeige": "automatisch"}), &speed).as_deref(), Some("tempo"));
        assert_eq!(shown_value(&json!({"anzeige": "keiner"}), &speed), None);
        assert_eq!(shown_value(&json!({"anzeige": "quantum"}), &speed).as_deref(), Some("quantum"));
        assert_eq!(shown_value(&json!({"anzeige": "gibt_es_nicht"}), &speed), None);
        assert_eq!(shown_value(&json!({}), &actions(&["player.zoom_out"])), None);
    }

    #[test]
    fn the_game_actions_of_the_faces_of_the_shield_are_known() {
        for action in [
            "v_shield_raise_level_back",
            "spaceship_shields.v_shield_raise_level_forward",
            "v_shield_reset_level",
            "v_shield_raise_level_left",
        ] {
            assert!(moves_shield_faces(action), "{action}");
        }
        for action in
            ["v_power_toggle_shields", "v_engineering_assignment_shields_increase", "v_shield_reset_level_x", ""]
        {
            assert!(!moves_shield_faces(action), "{action}");
        }
    }

    /// Taking a seat asks for its page once it stayed, leaving asks for the page before; the first seat seen, a
    /// flicker and a gap of the stream ask for nothing.
    #[test]
    fn the_watch_of_the_seat_asks_once_per_change_that_stays() {
        let start = std::time::Instant::now();
        let at = |ms: u64| start + std::time::Duration::from_millis(ms);
        let mut watch = SeatWatch::default();
        assert_eq!(watch.step(Some(Seat::None), at(0)), None);
        assert_eq!(watch.step(Some(Seat::None), at(1000)), None, "the first seat only sets where it stands");
        assert_eq!(watch.step(Some(Seat::Ship), at(1100)), None, "not yet steady");
        assert_eq!(watch.step(None, at(1300)), None, "a gap of the stream changes nothing");
        assert_eq!(watch.step(Some(Seat::Ship), at(2200)), Some(DevicePage::Flight));
        assert_eq!(watch.step(Some(Seat::Ship), at(3000)), None, "once per change");
        assert_eq!(watch.step(Some(Seat::None), at(3500)), None);
        assert_eq!(watch.step(Some(Seat::Ship), at(3700)), None, "a short flicker asks for nothing");
        assert_eq!(watch.step(Some(Seat::None), at(4000)), None, "the wait starts anew after a flicker");
        assert_eq!(watch.step(Some(Seat::Ship), at(4500)), None, "the seat held is the same: nothing");
        assert_eq!(watch.step(Some(Seat::Gunner), at(5500)), None);
        assert_eq!(watch.step(Some(Seat::Gunner), at(6600)), Some(DevicePage::Turret), "from seat to seat");
        assert_eq!(watch.step(Some(Seat::None), at(7000)), None);
        assert_eq!(watch.step(Some(Seat::None), at(8100)), Some(DevicePage::OnFoot), "getting out: on foot");
        assert_eq!(watch.step(Some(Seat::Ground), at(8500)), None);
        assert_eq!(watch.step(Some(Seat::Ground), at(9600)), Some(DevicePage::Vehicle));
        // The first seat told asks for its page once, on foot too; what comes after is left to the watch above.
        for (seat, page) in
            [(Seat::None, DevicePage::OnFoot), (Seat::Ship, DevicePage::Flight), (Seat::Gunner, DevicePage::Turret)]
        {
            let mut first = FirstPage::default();
            assert_eq!(first.step(None, at(0)), None, "no telemetry: nothing");
            assert_eq!(first.step(Some(seat), at(10)), None, "not yet steady");
            assert_eq!(first.step(Some(seat), at(1010)), Some((seat, page)));
            assert_eq!(first.step(Some(seat), at(2000)), None, "only once");
            assert_eq!(first.step(Some(Seat::Ground), at(3000)), None);
            assert_eq!(first.step(Some(Seat::Ground), at(5000)), None, "changes are not its matter");
        }
        let mut fresh = SeatWatch::default();
        assert_eq!(fresh.step(Some(Seat::Ship), at(0)), None);
        assert_eq!(fresh.step(Some(Seat::Ship), at(1000)), None, "already seated when the stream comes: no switch");
        assert_eq!(fresh.step(Some(Seat::None), at(1100)), None);
        assert_eq!(fresh.step(Some(Seat::None), at(2200)), Some(DevicePage::OnFoot), "leaving it goes on foot");
    }

    /// A working mode asks for its page once it stayed; the first mode seen, a flicker, a gap of the stream and a mode
    /// without a page of its own ask for nothing.
    #[test]
    fn the_watch_of_the_working_mode_asks_once_per_change_that_stays() {
        let start = std::time::Instant::now();
        let at = |ms: u64| start + std::time::Duration::from_millis(ms);
        let flight = Some(Some(DevicePage::Flight));
        let mining = Some(Some(DevicePage::Mining));
        let mut watch = WorkWatch::default();
        assert_eq!(watch.step(flight, at(0)), None);
        assert_eq!(watch.step(flight, at(1000)), None, "the first mode only sets where it stands");
        assert_eq!(watch.step(mining, at(1100)), None, "not yet steady");
        assert_eq!(watch.step(None, at(1300)), None, "a gap of the stream changes nothing");
        assert_eq!(watch.step(mining, at(2200)), Some(DevicePage::Mining));
        assert_eq!(watch.step(mining, at(3000)), None, "once per change");
        assert_eq!(watch.step(Some(None), at(3500)), None, "a mode without a page: wait");
        assert_eq!(watch.step(Some(None), at(4600)), None, "and then nothing is asked for");
        assert_eq!(watch.step(Some(Some(DevicePage::Salvage)), at(5000)), None);
        assert_eq!(watch.step(Some(Some(DevicePage::Salvage)), at(6100)), Some(DevicePage::Salvage));
        for page in
            [DevicePage::Combat, DevicePage::Mining, DevicePage::Salvage, DevicePage::Scanning, DevicePage::Ship]
        {
            assert!(page.is_work(), "{page:?}");
        }
        assert!(!DevicePage::Flight.is_work() && !DevicePage::Back.is_work());
    }

    #[test]
    fn the_wish_for_a_page_goes_into_the_state_and_comes_back() {
        let value = device_page_value(Some((3, DevicePage::OnFoot)));
        let state =
            State::parse(&json!({"version": PROTOCOL, "rev": 1, FIELD_DEVICE_PAGE: value}).to_string()).expect("state");
        assert_eq!(device_page_of(&state), Some((3, DevicePage::OnFoot)));
        let none = State::parse(
            &json!({"version": PROTOCOL, "rev": 1, FIELD_DEVICE_PAGE: device_page_value(None)}).to_string(),
        );
        assert_eq!(device_page_of(&none.expect("state")), None);
        let unknown = State::parse(
            &json!({"version": PROTOCOL, "rev": 1, FIELD_DEVICE_PAGE: {"nr": 1, "seite": "mond"}}).to_string(),
        );
        assert_eq!(device_page_of(&unknown.expect("state")), None, "a page this side does not know");
        for page in DevicePage::ALL {
            assert_eq!(DevicePage::from_id(page.id()), Some(page));
        }
    }

    #[test]
    fn the_running_contracts_go_into_the_state_and_come_back_with_the_objective_now() {
        let line = |title: &str, goals: &[&str], steps: Option<(usize, usize)>| crate::live_contracts::Line {
            title: title.into(),
            text: crate::overlay::Message::Plain(String::new()),
            goals: goals.iter().map(|g| g.to_string()).collect(),
            steps,
            grey: false,
            count: 1,
            complete: false,
            bounty: None,
            contract: None,
        };
        let value = contracts_value(&[
            line("Fracht", &["Fracht abholen bei Everus Harbour", "Abliefern"], Some((1, 3))),
            line("Jagd", &[], None),
        ]);
        let state =
            State::parse(&json!({"version": PROTOCOL, "rev": 1, FIELD_CONTRACTS: value}).to_string()).expect("state");
        let cards = contracts_of(&state);
        assert_eq!(cards.len(), 2);
        assert_eq!(
            cards[0].objective.as_deref(),
            Some("Fracht abholen bei Everus Harbour"),
            "the first open objective"
        );
        assert_eq!(cards[0].step_now(), Some((2, 3)), "one done: the second of three");
        assert_eq!(
            (cards[1].objective.as_deref(), cards[1].step_now()),
            (None, None),
            "nothing known, nothing made up"
        );
        assert_eq!(
            ContractCard { title: "x".into(), objective: None, steps: Some((3, 3)) }.step_now(),
            Some((3, 3)),
            "all done"
        );
        let none = State::parse(&json!({"version": PROTOCOL, "rev": 1}).to_string()).expect("state");
        assert!(contracts_of(&none).is_empty());
    }

    #[test]
    fn the_readiness_goes_into_the_state_and_comes_back_and_a_clock_reads_minutes_and_seconds() {
        let ready = Readiness { game_runs: true, log_found: Some(true), keys_missing: 3 };
        let state = State::parse(&json!({"version": PROTOCOL, "rev": 1, FIELD_STATUS: ready.value()}).to_string())
            .expect("state");
        assert_eq!(Readiness::of(&state), Some(ready));
        let unsure = Readiness { log_found: None, ..ready };
        let state = State::parse(&json!({"version": PROTOCOL, "rev": 1, FIELD_STATUS: unsure.value()}).to_string())
            .expect("state");
        assert_eq!(Readiness::of(&state).and_then(|r| r.log_found), None, "nobody looked yet");
        assert_eq!(clock(725), "12:05");
        assert_eq!(clock(59), "00:59");
        assert_eq!(clock(3725), "1:02:05");
    }

    #[test]
    fn a_game_action_without_a_text_of_its_own_takes_the_short_name_of_the_profiles() {
        use crate::language::Lang;
        assert_eq!(short_name("v_toggle_guns_mode", Lang::De), Some("WAFFEN MODUS"));
        assert_eq!(short_name("spaceship_weapons.v_toggle_guns_mode", Lang::En), Some("GUN MODE"));
        assert_eq!(short_name("v_nothing_known", Lang::De), None);
        // No German text: the short name before the English one; a German text of the game stays.
        assert_eq!(game_action_name("v_toggle_jump_request", "Toggle Jump Request", false, Lang::De), "Sprung");
        assert_eq!(
            game_action_name("v_ifcs_vector_decoupling_toggle", "Ifcs Vector Decoupling Toggle", false, Lang::De),
            "Entkoppelt"
        );
        // As the key pictures of the profiles write the short names.
        assert_eq!(written("MUNITION BÜNDELN", Lang::De), "Munition bündeln");
        assert_eq!(written("WAFFEN-MODUS", Lang::De), "Waffen-Modus");
        assert_eq!(written("MOBIGLAS", Lang::De), "mobiGlas");
        assert_eq!(written("LIGHTS ON/OFF", Lang::En), "Lights on/off");
        assert_eq!(written("TURN LEFT", Lang::En), "Turn left");
        assert_eq!(written("TURN LEFT", Lang::De), "Turn Left");
        // Capitals have no ß: the short name of the profiles writes it with SS, the key with ß.
        assert_eq!(game_action_name("emote_greet", "greet", false, Lang::De), "Grüßen");
        assert_eq!(game_action_name("emote_greet", "Greet", false, Lang::En), "Greet");
        // Both keys of the countermeasures say Flares.
        assert_eq!(short_name("v_weapon_countermeasure_decoy_launch", Lang::De), Some("FLARES"));
        assert_eq!(short_name("v_weapon_countermeasure_decoy_burst_increase", Lang::De), Some("FLARES +"));
    }

    /// Every short name written as the profile repository writes it: lines `de|en <tab> capitals <tab> written` in
    /// the file `VERSEKIT_WRITTEN_PAIRS` (made by its own script from `kurztasten.schreibweise`).
    #[test]
    #[ignore = "needs a list made by the profile repository"]
    fn the_short_names_are_written_as_the_profiles_write_them() {
        use crate::language::Lang;
        let Ok(file) = std::env::var("VERSEKIT_WRITTEN_PAIRS") else { return };
        let text = std::fs::read_to_string(file).expect("pairs");
        let mut wrong = Vec::new();
        for line in text.lines().filter(|l| !l.is_empty()) {
            let parts: Vec<&str> = line.split('\t').collect();
            let lang = if parts[0] == "en" { Lang::En } else { Lang::De };
            if written(parts[1], lang) != parts[2] {
                wrong.push(format!("{}: {} != {}", parts[1], written(parts[1], lang), parts[2]));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!(game_action_name("v_toggle_jump_request", "Sprung anfordern", true, Lang::De), "Sprung anfordern");
        assert_eq!(game_action_name("v_nothing_known", "Toggle Nothing", false, Lang::De), "Toggle Nothing");
        // A line break of the game is a space.
        assert_eq!(game_action_name("v_x", "Andocken\\n(Einleiten)", true, Lang::De), "Andocken (Einleiten)");
    }

    #[test]
    fn eject_emergency_exit_self_destruct_and_jettison_are_dangerous_by_themselves() {
        for action in
            ["v_eject", "v_emergency_exit", "v_self_destruct", "v_jettison_volatile_cargo", "seat_general.v_eject"]
        {
            assert!(dangerous_by_itself(action), "{action}");
        }
        for action in ["v_power_toggle", "v_power_toggle_shields", "v_eject_cinematic", "", "v_lights"] {
            assert!(!dangerous_by_itself(action), "{action}");
        }
    }

    #[test]
    fn the_health_goes_into_the_state_as_current_and_maximum_and_comes_back_in_per_cent() {
        let state = |value: Value| {
            State::parse(&json!({"version": PROTOCOL, "rev": 1, FIELD_HEALTH: value}).to_string()).expect("state")
        };
        assert_eq!(health_of(&state(health_value(Some((87.0, 100.0))))), Some(87));
        assert_eq!(health_of(&state(health_value(Some((45.0, 150.0))))), Some(30));
        assert_eq!(health_of(&state(health_value(Some((120.0, 100.0))))), Some(100), "never above all");
        assert_eq!(health_of(&state(health_value(None))), None, "no telemetry: none");
        assert_eq!(health_of(&state(health_value(Some((5.0, 0.0))))), None, "no maximum: none");
        assert_eq!(Action::from_uuid("com.xharig.versekit.gesundheit"), Some(Action::Health));
    }

    #[test]
    fn an_amount_is_short_enough_for_a_key_and_a_loss_keeps_its_sign() {
        use crate::language::Lang;
        assert_eq!(compact_amount(Lang::De, 950.0), "950");
        assert_eq!(compact_amount(Lang::De, 1_234.0), "1,2k");
        assert_eq!(compact_amount(Lang::En, 1_234.0), "1.2k");
        assert_eq!(compact_amount(Lang::De, 12_345.0), "12k");
        assert_eq!(compact_amount(Lang::De, 999_999.0), "1M", "rounds up into the next unit");
        assert_eq!(compact_amount(Lang::De, 1_260_000.0), "1,3M");
        assert_eq!(compact_amount(Lang::De, 123_456_789_012.0), "123B");
        assert_eq!(compact_signed(Lang::De, -1_260_000.0), "-1,3M");
        assert_eq!(compact_signed(Lang::De, 1_260_000.0), "+1,3M");
        assert_eq!(compact_signed(Lang::De, 0.0), "0", "a session without income shows a plain zero");
        assert_eq!(compact_signed(Lang::De, -0.2), "0", "no minus in front of a zero");
        // The largest amount stays within what a key holds.
        assert!(compact_signed(Lang::De, -999_999_999_999_999.0).chars().count() <= 6);
    }

    #[test]
    fn the_figures_come_out_of_the_state_as_the_key_shows_them() {
        use crate::language::Lang;
        let state = State::parse(
            &json!({"version": PROTOCOL, "rev": 1, FIELD_NUMBERS: {
                "umsatz_heute": {"zahl": -2_540_000.0, "ungefaehr": true},
                "bauplaene_gesamt": {"zahl": 312, "von": 1_204},
                "bauplaene_neu": {"zahl": 0}
            }})
            .to_string(),
        )
        .expect("state");
        assert_eq!(number_of(&state, "umsatz_heute", Lang::De), Some(("-2,5M".to_string(), true)));
        assert_eq!(compact_amount(Lang::De, 12_000.0), "12k");
        assert_eq!(number_of(&state, "bauplaene_gesamt", Lang::De), Some(("312/1204".to_string(), false)));
        assert_eq!(number_of(&state, "bauplaene_neu", Lang::De), Some(("0".to_string(), false)));
        assert_eq!(number_of(&state, "umsatz_woche", Lang::De), None, "a figure not sent is none");
        assert_eq!(number_page("umsatz_heute"), PAGE_FINANCES);
        assert_eq!(number_page("bauplaene_neu"), PAGE_BLUEPRINTS);
        assert!(page_allowed(PAGE_BLUEPRINTS));
    }

    #[test]
    fn the_list_of_a_dial_of_figures_keeps_known_ids_once_and_falls_back_to_the_suggestion() {
        let own = json!({SETTING_VALUES: ["bauplaene_neu", "umsatz_heute", "bauplaene_neu", "gesundheit"]});
        assert_eq!(number_values(&own), ["bauplaene_neu", "umsatz_heute"]);
        assert_eq!(number_values(&json!({})), SUGGESTED_NUMBERS_DIAL);
        assert_eq!(number_chosen(&json!({SETTING_VALUE: "einnahmen_woche"})), "einnahmen_woche");
        assert_eq!(number_chosen(&json!({SETTING_VALUE: "gesundheit"})), SUGGESTED_NUMBER);
    }

    #[test]
    fn the_ship_goes_into_the_state_and_comes_back_and_none_stays_none() {
        let state = State::parse(
            &json!({"version": PROTOCOL, "rev": 1, FIELD_SHIP: ship_value(Some("Aegis Sabre"))}).to_string(),
        )
        .expect("state");
        assert_eq!(ship_of(&state).as_deref(), Some("Aegis Sabre"));
        let none = State::parse(&json!({"version": PROTOCOL, "rev": 1, FIELD_SHIP: ship_value(None)}).to_string())
            .expect("state");
        assert_eq!(ship_of(&none), None);
        assert!(page_allowed(PAGE_SHIPS));
    }

    #[test]
    fn a_state_of_another_version_is_not_read_and_unknown_fields_are_kept() {
        let state = State::parse(r#"{"version":1,"rev":4,"sprache":"en","neu":{"x":1}}"#).expect("state");
        assert_eq!(state.rev, 4);
        assert_eq!(state.language(), crate::language::Lang::En);
        assert!(state.get("neu").is_some());
        assert_eq!(State::parse(r#"{"version":2,"rev":4}"#), None);
        assert_eq!(State::parse(r#"{"rev":4}"#), None);
    }
}
