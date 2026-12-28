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

//! Once a day "I am running", and which pages of the main window were opened
//! how (`usage_ping.py`, `page_usage.py`): the same fields in the same form
//! as 4.12, to the same receiver (`tools/nutzung-worker/`). No identifier, no
//! name, no handle, no paths; the counters are ids of pages, routes and
//! actions only, and the age of the installation is a number of days.
//!
//! Off until the player agreed (since 5.11 the question is asked once: [`needs_question`], [`answer`]): only
//! `nutzung_melden` (as in 4.12) on **and** `nutzung_gefragt` set count as an agreement, so a choice of before
//! 5.11 that says "on" is asked again and one that says "off" is never asked. Until then nothing is sent and
//! nothing is counted. `VERSEKIT_NO_NET` switches it off too, and with it the counting; a target that is
//! not `https://` (as `aus`) as well. Unlike 4.12, `http://` to the own
//! computer counts as a target, for the made-up receiver of the checks. A
//! version the receiver would not take (`5.0.0-dev`) sends nothing and
//! counts nothing, as the source start of 4.12.
//!
//! New with 5.9 (the section "ab VerseKit 5.9" of `pages.js`), four more fields, again only numbers and fixed ids:
//! `pause` (whole UTC days since the last report that arrived, at most [`MAX_PAUSE`]; missing before the first one),
//! `funktionen` (how often each of [`EVENTS`] happened since the last report), `einrichtung` (which of
//! [`SETUP_STEPS`] this installation has reached, a state kept in the settings) and `fenster` (how long the main
//! window stayed open, as counts per step of [`WINDOW_STEPS`]). A receiver of before 5.9 refuses unknown fields with
//! 400: then the same report goes out once more without the four, and their counters wait for the next one.

use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

use crate::basetool::http::{Request, Transport};
use crate::jsonio::{self, Map, Newline, Value};
use crate::paths::{Host, Paths};
use crate::text::py_strip;

/// Where the report goes (`usage_ping.TARGET`).
pub const TARGET: &str = "https://nutzung-versekit.xharig.com/ping";
/// Another target for checks; anything without `https://` switches off.
pub const ENV_TARGET: &str = "VERSEKIT_NUTZUNG_ZIEL";
/// The switch of the player (`usage_ping.SETTING`): on only after the player agreed, see [`ASKED_SETTING`].
pub const SETTING: &str = "nutzung_melden";
/// Set once the player has answered the question (or switched the report on by hand in the settings); only
/// together with [`SETTING`] on does anything go out.
pub const ASKED_SETTING: &str = "nutzung_gefragt";
/// The UTC day of the last report that arrived (`usage_ping.LAST`).
pub const LAST_SETTING: &str = "nutzung_zuletzt";
/// The counters until the next report (`page_usage.FILE`).
pub const FILE: &str = "seitennutzung.json";
/// The UTC day the installation was first seen, `YYYY-MM-DD`; only the days since go out, never this day.
pub const INSTALLED_SETTING: &str = "installiert_am";
/// The most days the report names: older installations send this (the receiver takes 0 to this).
/// Versions before 5.10.0 stopped at 31; the higher bound lets days 30 to 59 arrive exactly.
pub const MAX_AGE: i64 = 60;
/// How often the background looks whether a report is due (`CHECK_EVERY`).
pub const CHECK_EVERY: Duration = Duration::from_secs(3600);
/// The next try after a failed one (`RETRY_AFTER`).
pub const RETRY_AFTER: Duration = Duration::from_secs(600);

/// The routes a page is opened by (`page_usage.ROUTES`). The v5 window has no tray menu and no path
/// line, so `tray` and `pfad` do not come from it.
pub const ROUTES: [&str; 7] = ["seitenleiste", "sprung", "overlay", "tray", "start", "karte", "pfad"];
/// The actions counted, only how often (`page_usage.ACTIONS`). The v5 window counts `lager_hand`,
/// `lager_raffinerie`, `lager_scan`, `galerie_offen` and `galerie_sprung`; the others belong to parts v5
/// does not have yet (card view, sync button of the stock page) and stay in the list the receiver knows.
pub const ACTIONS: [&str; 12] = [
    "lager_hand",
    "lager_raffinerie",
    "lager_scan",
    "lager_sync",
    "abgleich_karte",
    "karte_raffinerie",
    "karte_scanner",
    "karte_tr_pruefen",
    "karte_tr_neu",
    "galerie_offen",
    "galerie_sprung",
    "galerie_karten",
];
/// New with VerseKit 5, apart from the lists of the Python version (`ROUTES_V5` in `pages.js`): a page opened
/// after typing in the menu filter.
pub const ROUTES_V5: [&str; 1] = ["suche"];
/// New with VerseKit 5 (`SEARCH` in `pages.js`): how often the menu filter was used and how often it found
/// nothing, once per search each, never the word searched for.
pub const SEARCH: [&str; 2] = ["suche_benutzt", "suche_ohne_treffer"];

/// New with 5.9 (`MAX_PAUSE` in `pages.js`): the most days the field `pause` names, meaning "this long or longer".
pub const MAX_PAUSE: i64 = 92;
/// New with 5.9 (`EVENTS` in `pages.js`): what happened outside the pages, only how often. No flights: the flight
/// log names nothing that sends (`the_flight_log_sends_nothing`); no rocks: a rock read repeats each frame.
pub const EVENTS: [&str; 7] = [
    "overlay_gezeigt",
    "streamdeck_taste",
    "bauplan_erkannt",
    "auftrag_erkannt",
    "signatur_gelesen",
    "raffinerie_gelesen",
    "uebersetzung_installiert",
];
/// New with 5.9 (`SETUP_STEPS` in `pages.js`): the steps of the beginning an installation has reached, in this order.
pub const SETUP_STEPS: [&str; 3] = ["spielordner", "spiel_gelesen", "erste_erkennung"];
/// New with 5.9 (`WINDOW_STEPS` in `pages.js`): how long the main window was open, in minutes.
pub const WINDOW_STEPS: [&str; 5] = ["unter_1", "1_5", "5_15", "15_60", "ueber_60"];
/// The steps of [`SETUP_STEPS`] reached, kept once each in the settings as a list of ids.
pub const SETUP_SETTING: &str = "nutzung_einrichtung";
/// The fields of the counter file new with 5.9; written only once they hold something, so that the file of an
/// installation without them stays as 4.12 writes it.
const NEW_FIELDS: [&str; 2] = ["funktionen", "fenster"];

/// The step of [`WINDOW_STEPS`] for a window open this many seconds.
fn window_step(seconds: f64) -> &'static str {
    let minutes = seconds / 60.0;
    if minutes < 1.0 {
        "unter_1"
    } else if minutes < 5.0 {
        "1_5"
    } else if minutes < 15.0 {
        "5_15"
    } else if minutes < 60.0 {
        "15_60"
    } else {
        "ueber_60"
    }
}

/// Whether `route` is a way a page is opened by, of the old list or of the new one.
fn known_route(route: &str) -> bool {
    ROUTES.contains(&route) || ROUTES_V5.contains(&route)
}

/// Whether `key` is an action counted, of the old list or of the search.
fn known_action(key: &str) -> bool {
    ACTIONS.contains(&key) || SEARCH.contains(&key)
}
/// The page ids of the main window that are counted (`pages.page_ids()`);
/// the receiver knows these and three more of older versions. The one page "Dismantle & Salvage" is counted
/// by the view it shows: `bergung` for a wreck, `zerlegen` for the calculation of a part.
/// `statistik_auswertung` stays in the list: the receiver knows it, and the counts under it are added to
/// `statistik` by [`ALIASES`].
pub const PAGES: [&str; 72] = [
    "uebersicht",
    "liste",
    "fortschritt",
    "auftragslog",
    "hangar",
    "wunschliste",
    "asop",
    "meinlager",
    "staffellager",
    "herstellung",
    "farmliste",
    "bergbau",
    "raffinerien",
    "bergung",
    "zerlegen",
    "laeden",
    "verkauf",
    "routen",
    "bedarf",
    "einkaufsliste",
    "notizen",
    "contested",
    "statistik_auswertung",
    "statistik",
    "statistik_schiffe",
    "statistik_auftraege",
    "statistik_quantum",
    "statistik_stabil",
    "allgemein",
    "anzeige",
    "darstellung",
    "ordner",
    "module",
    "basetool",
    "bestand",
    "spiel",
    "uebersetzung",
    "grafik",
    "blickwinkel",
    "joysticks",
    "achsen",
    "shader",
    "wasistneu",
    "patchaenderungen",
    "ueber",
    "serverstatus",
    "handlesuche",
    "diagnose",
    "danke",
    "erkennung",
    "startprogramme",
    "auftragsfinder",
    "orgalager",
    "orgaauftraege",
    "orgaverbinden",
    "bereich_bauplaene",
    "bereich_logistik",
    "bereich_werkstatt",
    "bereich_bergung",
    "bereich_handel",
    "bereich_beschaffung",
    "bereich_statistiken",
    "bereich_einstellungen",
    "bereich_spiel_einst",
    "bereich_basetool",
    "bereich_info",
    // New pages of VerseKit 5.
    "signatur",
    "finanzen",
    "bank",
    "statistik_flugbuch",
    "streamdeck",
    "wikelo",
];

/// A page that is left within these seconds is a miss (`MISS_SECONDS`).
pub const MISS_SECONDS: f64 = 3.0;
/// The step for this many clicks and more (`MAX_CLICKS`).
pub const MAX_CLICKS: i64 = 10;
/// The highest value of a counter in a report (`MAX_COUNT`).
pub const MAX_COUNT: i64 = 9999;
/// So many pairs of misses go out at most (`MAX_MISS_PAIRS`).
pub const MAX_MISS_PAIRS: usize = 20;
/// So many pairs are kept at most (`MAX_STORED_PAIRS`).
pub const MAX_STORED_PAIRS: usize = 200;
/// Misses one way remembers at most (`MAX_MISSES_PER_TARGET`).
pub const MAX_MISSES_PER_TARGET: usize = 5;

const FIELDS: [&str; 5] = ["pages", "entry", "clicks", "misses", "actions"];
/// Old page names that count as their new page (`my_stock_page.ALIASES`); the evaluation page of the statistics
/// is part of the overview since 5.0, the shader cache a card of the graphics page since 5.1.4 (`shader` stays in
/// [`PAGES`], so that the counts of older versions are still taken).
const ALIASES: [(&str, &str); 4] = [
    ("lager", "meinlager"),
    ("handelslager", "meinlager"),
    ("statistik_auswertung", "statistik"),
    ("shader", "grafik"),
];
/// The language folders of the game and their codes (`usage_ping._GAME_LANGUAGES`).
const GAME_LANGUAGES: [(&str, &str); 11] = [
    ("english", "en"),
    ("german", "de"),
    ("french", "fr"),
    ("spanish", "es"),
    ("italian", "it"),
    ("portuguese", "pt"),
    ("polish", "pl"),
    ("chinese", "zh"),
    ("japanese", "ja"),
    ("korean", "ko"),
    ("russian", "ru"),
];
/// The names of a start with the system: the one of this program, and the earlier ones it takes over.
const AUTOSTART_NAMES: [&str; 3] =
    [crate::autostart::NAME, crate::autostart::EARLIER_NAMES[0], crate::autostart::EARLIER_NAMES[1]];

// ------------------------------------------------------------ target and switches

/// The target, if any: `VERSEKIT_NUTZUNG_ZIEL` (stripped) beats the built-in one.
pub fn target(host: &Host) -> Option<String> {
    let address = match host.var(ENV_TARGET) {
        Some(value) => py_strip(value).to_string(),
        None => TARGET.to_string(),
    };
    (address.starts_with("https://") || crate::report_send::loopback_http(&address)).then_some(address)
}

/// `VERSEKIT_NO_NET` set to anything but empty or `0`.
pub fn no_net(host: &Host) -> bool {
    host.var(crate::envvars::ENV_NO_NET).is_some_and(|value| !value.is_empty() && value != "0")
}

/// A version the receiver takes: `5.0.0`, `5.0.0-rc1` (`usage_ping.VERSION_RE`).
pub fn version_ok(version: &str) -> bool {
    let (core, rc) = match version.split_once("-rc") {
        Some((core, rc)) => (core, Some(rc)),
        None => (version, None),
    };
    let digits =
        |part: &str, most: usize| !part.is_empty() && part.len() <= most && part.bytes().all(|b| b.is_ascii_digit());
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| digits(p, 3)) && rc.is_none_or(|rc| digits(rc, 4))
}

/// Would a report go out at all (`usage_ping.would_send`)? Only then pages are counted.
pub fn would_send(host: &Host, version: &str) -> bool {
    !no_net(host) && target(host).is_some() && version_ok(version)
}

/// Did the player agree to the report? Off until the question was answered with yes (`usage_ping.enabled`).
pub fn enabled(paths: &Paths) -> bool {
    paths.setting_bool(SETTING, false) && paths.setting_bool(ASKED_SETTING, false)
}

/// Is the question still to be asked? Once for each installation: not after an answer, and not for a player
/// whose settings say "off" (a choice of before 5.11 that stays).
pub fn needs_question(paths: &Paths) -> bool {
    !paths.setting_bool(ASKED_SETTING, false) && paths.setting_bool(SETTING, true)
}

/// Keeps the answer of the player: the switch and that the question was answered. `false` where a setting could
/// not be written.
pub fn answer(paths: &Paths, agreed: bool) -> bool {
    let switch = paths.set_setting(SETTING, Value::Bool(agreed));
    let asked = paths.set_setting(ASKED_SETTING, Value::Bool(true));
    switch && asked
}

/// Today in UTC, as the receiver counts (`usage_ping.today`).
pub fn today_utc(now: std::time::SystemTime) -> String {
    let days = now.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400) as i64;
    crate::export::utc_text(days * 86_400, false)[..10].to_string()
}

// ------------------------------------------------------------ the fields

/// The settings and states the report names besides the counters (`usage_ping.payload`).
#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    pub os: &'static str,
    pub ui: String,
    pub game: String,
    /// The translation chosen for the main installation ([`translation_code`]).
    pub translation: String,
    pub rc: bool,
    pub mods: Vec<String>,
    pub overlay: String,
    pub autostart: bool,
    pub update: bool,
    pub tiles_off: Vec<String>,
    /// Whole days since the installation, at most [`MAX_AGE`].
    pub age: Option<i64>,
}

/// Days since 1970-01-01 of a date `YYYY-MM-DD`; `None` for anything else.
fn days_of(text: &str) -> Option<i64> {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts.as_slice() else { return None };
    if year.len() != 4 || month.len() != 2 || day.len() != 2 {
        return None;
    }
    let (year, month, day): (i64, i64, i64) = (year.parse().ok()?, month.parse().ok()?, day.parse().ok()?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some(era * 146_097 + day_of_era - 719_468)
}

fn day_text(days: i64) -> String {
    crate::export::utc_text(days * 86_400, false)[..10].to_string()
}

fn days_at(time: std::time::SystemTime) -> i64 {
    time.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| (d.as_secs() / 86_400) as i64)
}

/// The oldest day the data folder proves: the earliest creation or change time of the folder and of the files
/// directly in it.
fn oldest_proof(paths: &Paths) -> Option<i64> {
    let folder = crate::pypath::Flavor::native().dirname(&paths.app_file(FILE));
    let earliest = |meta: &std::fs::Metadata| match (meta.created().ok(), meta.modified().ok()) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    let mut oldest = std::fs::metadata(&folder).ok().and_then(|meta| earliest(&meta));
    if let Ok(entries) = std::fs::read_dir(&folder) {
        for meta in entries.flatten().take(2000).filter_map(|entry| entry.metadata().ok()) {
            oldest = match (oldest, earliest(&meta)) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
        }
    }
    oldest.map(days_at)
}

/// The day the installation counts from: the one kept, else the oldest the data folder proves, else `today`.
fn install_day(paths: &Paths, today: i64) -> i64 {
    let kept = paths.setting(INSTALLED_SETTING).as_deref().and_then(days_of);
    kept.or_else(|| oldest_proof(paths)).map_or(today, |day| day.min(today))
}

/// Whole days since the installation on `now`, at most [`MAX_AGE`]; a clock that went back counts 0.
pub fn age(paths: &Paths, now: std::time::SystemTime) -> i64 {
    let today = days_at(now);
    (today - install_day(paths, today)).clamp(0, MAX_AGE)
}

/// Keeps the day of the installation once, as a date without a time. An installation that has no day yet gets
/// the oldest one its data folder proves, or `now`.
pub fn remember_install(paths: &Paths, now: std::time::SystemTime) {
    if paths.setting(INSTALLED_SETTING).as_deref().and_then(days_of).is_some() {
        return;
    }
    let day = install_day(paths, days_at(now));
    paths.set_setting(INSTALLED_SETTING, Value::str(day_text(day)));
}

/// `windows` or `linux` (`usage_ping.system`).
pub fn system() -> &'static str {
    if cfg!(windows) { "windows" } else { "linux" }
}

/// The language the game reads, as a code: `german_(germany)` → `de`, unknown `xx`, none or
/// empty `en`.
pub fn game_code(folder: Option<&str>) -> String {
    let folder = folder.filter(|f| !f.is_empty()).unwrap_or("english").to_lowercase();
    let stem = folder.split(['_', '(']).next().unwrap_or_default();
    GAME_LANGUAGES.iter().find(|(name, _)| *name == stem).map_or("xx", |(_, code)| code).to_string()
}

/// The translation chosen for the main installation as the id of its source (`dymerz_de`, `luftwerft_nl`,
/// `original`, `eigene` for an own address, never the address). No choice yet (the setting is missing) goes out as
/// `ungewaehlt`, "Nicht anfassen" (the setting is empty, see `game_texts::leave_alone`) as `nicht_anfassen`; before
/// 5.6 both were `keine`, which the receiver still takes. An id that is not a plain word of letters, digits and `_`
/// counts as `andere`.
pub fn translation_code(source: Option<&str>) -> String {
    let Some(source) = source else { return "ungewaehlt".into() };
    match source.trim() {
        "" => "nicht_anfassen".into(),
        id if id.len() <= 40 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') => {
            id.into()
        }
        _ => "andere".into(),
    }
}

/// Does the program start with the system (`autostart.is_on`)? An entry under the name of this program or
/// one of the earlier names. A made-up computer has no registry.
pub fn autostart_on(host: &Host) -> bool {
    #[cfg(windows)]
    {
        if !host.registry {
            return false;
        }
        AUTOSTART_NAMES.iter().any(|name| crate::paths::run_entry(name).is_some_and(|command| !command.is_empty()))
    }
    #[cfg(not(windows))]
    {
        let config = match host.var("XDG_CONFIG_HOME") {
            Some(folder) if !folder.is_empty() => folder.to_string(),
            _ => format!("{}/.config", host.home()),
        };
        AUTOSTART_NAMES.iter().any(|name| {
            let file = format!("{}.desktop", name.to_lowercase().replace(' ', "-"));
            std::path::Path::new(&config).join("autostart").join(file).is_file()
        })
    }
}

/// The facts as the settings and the system hold them now; `ui` is the
/// language of the window, of which the first two letters count.
pub fn facts(paths: &Paths, ui: &str) -> Facts {
    let ui: String = ui.chars().take(2).collect::<String>().to_lowercase();
    let ui = if ui.len() == 2 && ui.bytes().all(|b| b.is_ascii_lowercase()) { ui } else { "xx".into() };
    let mut mods: Vec<String> = crate::modules::SWITCHABLE
        .iter()
        .map(|(group, _)| group.to_string())
        .filter(|group| crate::modules::enabled(paths, group))
        .collect();
    mods.sort();
    let overlay = paths.setting("overlay_modus").filter(|m| m == "immer" || m == "popup").unwrap_or("immer".into());
    let mut tiles_off = crate::overview::hidden_tiles(paths);
    tiles_off.sort();
    Facts {
        os: system(),
        ui,
        game: game_code(crate::game_ini::game_language(paths).as_deref()),
        translation: translation_code(crate::game_texts::stored_source(paths).as_deref()),
        rc: paths.setting_bool("vorabversionen", false),
        mods,
        overlay,
        autostart: autostart_on(&paths.host),
        update: paths.setting_bool("update_pruefen", true) && paths.setting_bool("update_automatisch", true),
        tiles_off,
        age: Some(age(paths, std::time::SystemTime::now())),
    }
}

/// Exactly what goes out, in the order of 4.12 (`usage_ping.payload`) without the view of the main window (`view`,
/// gone with the cards and tabs), with the age of the installation in whole days after the tiles and never the day
/// itself.
pub fn payload(version: &str, facts: &Facts, counts: &Map) -> Map {
    let strings = |items: &[String]| Value::Array(items.iter().map(Value::str).collect());
    let mut out: Map = vec![
        ("v".into(), Value::str(version)),
        ("os".into(), Value::str(facts.os)),
        ("ui".into(), Value::str(&facts.ui)),
        ("game".into(), Value::str(&facts.game)),
        ("rc".into(), Value::Bool(facts.rc)),
        ("mods".into(), strings(&facts.mods)),
        ("overlay".into(), Value::str(&facts.overlay)),
        ("autostart".into(), Value::Bool(facts.autostart)),
        ("update".into(), Value::Bool(facts.update)),
        ("tiles_off".into(), strings(&facts.tiles_off)),
    ];
    if let Some(days) = facts.age {
        out.push(("alter".into(), Value::int(days.clamp(0, MAX_AGE))));
    }
    out.push(("tr".into(), Value::str(&facts.translation)));
    out.extend(outgoing(&Value::Object(counts.clone())));
    out
}

/// The report as Python's `json.dumps` writes it: ASCII only, `, ` and `: `.
pub fn payload_text(payload: &Map) -> String {
    let mut out = String::new();
    encode(&mut out, &Value::Object(payload.clone()), (", ", ": "), true);
    out
}

/// The counter file as 4.12 writes it: `,` and `:`, without escaping beyond ASCII.
pub fn file_text(counts: &Map) -> String {
    let mut out = String::new();
    encode(&mut out, &Value::Object(counts.clone()), (",", ":"), false);
    out
}

/// JSON with the given separators; `ascii` escapes everything beyond ASCII as `\uXXXX`.
fn encode(out: &mut String, value: &Value, separators: (&str, &str), ascii: bool) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(n) => out.push_str(n),
        Value::Float(x) => out.push_str(&jsonio::float_text(*x)),
        Value::Str(s) => {
            if ascii {
                out.push('"');
                for c in s.chars() {
                    match c {
                        '"' => out.push_str("\\\""),
                        '\\' => out.push_str("\\\\"),
                        '\n' => out.push_str("\\n"),
                        '\r' => out.push_str("\\r"),
                        '\t' => out.push_str("\\t"),
                        '\u{8}' => out.push_str("\\b"),
                        '\u{c}' => out.push_str("\\f"),
                        c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                            let mut units = [0u16; 2];
                            for unit in c.encode_utf16(&mut units) {
                                out.push_str(&format!("\\u{unit:04x}"));
                            }
                        }
                        c => out.push(c),
                    }
                }
                out.push('"');
            } else {
                jsonio::push_json_str(out, s);
            }
        }
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(separators.0);
                }
                encode(out, item, separators, ascii);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            for (i, (key, item)) in map.iter().enumerate() {
                if i > 0 {
                    out.push_str(separators.0);
                }
                encode(out, &Value::str(key), separators, ascii);
                out.push_str(separators.1);
                encode(out, item, separators, ascii);
            }
            out.push('}');
        }
    }
}

// ------------------------------------------------------------ the counters

fn empty() -> Map {
    FIELDS.iter().map(|f| (f.to_string(), Value::Object(Map::new()))).collect()
}

/// A counter: a whole number above 0, no truth value (`page_usage._count`);
/// one beyond `i64` stays the largest.
fn count(value: &Value) -> Option<i64> {
    match value {
        Value::Int(n) if !n.starts_with('-') && n.len() > 18 => Some(n.parse::<i64>().unwrap_or(i64::MAX)),
        Value::Int(n) => n.parse::<i64>().ok().filter(|n| *n > 0),
        _ => None,
    }
}

/// A page id: `^[a-z_]{1,32}$` as Python's `re.match` reads it, a final line
/// break included.
fn page_like(page: &str) -> bool {
    let page = page.strip_suffix('\n').unwrap_or(page);
    (1..=32).contains(&page.len()) && page.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
}

/// A step of clicks: `0` to `10`, written as such.
fn step_like(key: &str) -> bool {
    !key.is_empty()
        && key.bytes().all(|b| b.is_ascii_digit())
        && key.parse::<i64>().is_ok_and(|n| (0..=MAX_CLICKS).contains(&n) && n.to_string() == key)
}

fn block<'a>(data: &'a Map, field: &str) -> &'a Map {
    static NONE: Map = Vec::new();
    match data.iter().find(|(k, _)| k == field).map(|(_, v)| v) {
        Some(Value::Object(map)) => map,
        _ => &NONE,
    }
}

fn block_mut<'a>(data: &'a mut Map, field: &str) -> &'a mut Map {
    if !data.iter().any(|(k, _)| k == field) {
        data.push((field.to_string(), Value::Object(Map::new())));
    }
    let slot = &mut data.iter_mut().find(|(k, _)| k == field).expect("just added").1;
    if !matches!(slot, Value::Object(_)) {
        *slot = Value::Object(Map::new());
    }
    match slot {
        Value::Object(map) => map,
        _ => unreachable!("an object"),
    }
}

fn number(map: &Map, key: &str) -> i64 {
    map.iter().find(|(k, _)| k == key).and_then(|(_, v)| count(v)).unwrap_or(0)
}

fn add(map: &mut Map, key: &str, n: i64) {
    let value = Value::int(number(map, key).saturating_add(n));
    jsonio::map_set(map, key, value);
}

/// Only the known form: ids, routes and numbers above 0; old page names on
/// their new page (`page_usage.clean`).
pub fn clean(raw: &Value) -> Map {
    let mut out = empty();
    let Value::Object(raw) = raw else { return out };
    for (page, n) in block(raw, "pages") {
        if let (true, Some(n)) = (page_like(page), count(n)) {
            jsonio::map_set(block_mut(&mut out, "pages"), page, Value::int(n));
        }
    }
    for field in ["entry", "clicks"] {
        let key_ok = |k: &str| if field == "entry" { known_route(k) } else { step_like(k) };
        for (page, inner) in block(raw, field) {
            let Value::Object(inner) = inner else { continue };
            if !page_like(page) {
                continue;
            }
            let mut kept = Map::new();
            for (key, n) in inner {
                if let (true, Some(n)) = (key_ok(key), count(n)) {
                    jsonio::map_set(&mut kept, key, Value::int(n));
                }
            }
            if !kept.is_empty() {
                jsonio::map_set(block_mut(&mut out, field), page, Value::Object(kept));
            }
        }
    }
    for (pair, n) in block(raw, "misses") {
        let parts: Vec<&str> = pair.split('>').collect();
        if let (true, Some(n)) =
            (parts.len() == 2 && parts.iter().all(|p| page_like(p)) && parts[0] != parts[1], count(n))
            && block(&out, "misses").len() < MAX_STORED_PAIRS
        {
            jsonio::map_set(block_mut(&mut out, "misses"), pair, Value::int(n));
        }
    }
    for (key, n) in block(raw, "actions") {
        if let (true, Some(n)) = (known_action(key), count(n)) {
            jsonio::map_set(block_mut(&mut out, "actions"), key, Value::int(n));
        }
    }
    for (field, known) in [("funktionen", &EVENTS[..]), ("fenster", &WINDOW_STEPS[..])] {
        for (key, n) in block(raw, field) {
            if let (true, Some(n)) = (known.contains(&key.as_str()), count(n)) {
                jsonio::map_set(block_mut(&mut out, field), key, Value::int(n));
            }
        }
    }
    merge_aliases(out)
}

fn new_page(page: &str) -> &str {
    ALIASES.iter().find(|(old, _)| *old == page).map_or(page, |(_, new)| new)
}

/// Counted under an old page name goes to the new page, added up (`page_usage._merge_aliases`).
fn merge_aliases(state: Map) -> Map {
    let mut out = empty();
    for (page, n) in block(&state, "pages") {
        add(block_mut(&mut out, "pages"), new_page(page), count(n).unwrap_or(0));
    }
    for field in ["entry", "clicks"] {
        for (page, inner) in block(&state, field) {
            let Value::Object(inner) = inner else { continue };
            let target = block_mut(block_mut(&mut out, field), new_page(page));
            for (key, n) in inner {
                add(target, key, count(n).unwrap_or(0));
            }
        }
    }
    for (pair, n) in block(&state, "misses") {
        let Some((first, second)) = pair.split_once('>') else { continue };
        let (first, second) = (new_page(first), new_page(second));
        if first != second {
            add(block_mut(&mut out, "misses"), &format!("{first}>{second}"), count(n).unwrap_or(0));
        }
    }
    let actions = block(&state, "actions").clone();
    *block_mut(&mut out, "actions") = actions;
    for field in NEW_FIELDS {
        let kept = block(&state, field).clone();
        if !kept.is_empty() {
            *block_mut(&mut out, field) = kept;
        }
    }
    out
}

// ------------------------------------------------------------ the plugins

/// What the plugins of the Stream Deck and of Touch Portal did since this program started.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PluginsSeen {
    pub stream_deck: bool,
    /// The version the Stream Deck plugin named itself with (digits and dots only).
    pub stream_deck_version: Option<String>,
    pub touch_portal: bool,
}

const NOTHING_SEEN: PluginsSeen = PluginsSeen { stream_deck: false, stream_deck_version: None, touch_portal: false };
#[cfg(not(test))]
static PLUGINS_SEEN: Mutex<PluginsSeen> = Mutex::new(NOTHING_SEEN);
// In tests every thread keeps its own record: a test that talks to the plugin server does not change the report
// another test sends at the same time.
#[cfg(test)]
thread_local! {
    static PLUGINS_SEEN: std::cell::RefCell<PluginsSeen> = const { std::cell::RefCell::new(NOTHING_SEEN) };
}
static STARTED: OnceLock<Instant> = OnceLock::new();

/// How long the program runs before "no plugin asked yet" counts as "no plugin": the plugin of a running Stream
/// Deck or Touch Portal asks within moments, but the first report goes out at the start.
pub const PLUGIN_SETTLE: Duration = Duration::from_secs(180);

fn started() -> Instant {
    *STARTED.get_or_init(Instant::now)
}

/// Runs `change` on the record of what the plugins did.
fn with_seen<R>(change: impl FnOnce(&mut PluginsSeen) -> R) -> R {
    #[cfg(not(test))]
    {
        change(&mut PLUGINS_SEEN.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
    }
    #[cfg(test)]
    {
        PLUGINS_SEEN.with_borrow_mut(change)
    }
}

/// A plugin asked for the state: the Stream Deck plugin, or the one of Touch Portal.
pub fn note_plugin_contact(touch_portal: bool) {
    started();
    with_seen(|seen| {
        if touch_portal {
            seen.touch_portal = true;
        } else {
            seen.stream_deck = true;
        }
    });
}

/// The Stream Deck plugin told its version; kept only as digits and dots (at most four numbers).
pub fn note_plugin_version(version: &str) {
    if plugin_version_ok(version) {
        with_seen(|seen| seen.stream_deck_version = Some(version.to_string()));
    }
}

/// Three or four numbers with dots (`5.11.0` or `5.11.0.12345`), as the receiver takes them: the first three up to
/// three digits, the fourth up to five.
pub fn plugin_version_ok(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    (3..=4).contains(&parts.len())
        && parts
            .iter()
            .enumerate()
            .all(|(i, p)| (1..=if i == 3 { 5 } else { 3 }).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))
}

/// The fields of the report about the plugins: whether each was connected while the program ran, and the version
/// of the Stream Deck plugin. Nothing else about them: no device, no key, no identifier. A plugin that did not
/// ask yet says nothing before [`PLUGIN_SETTLE`] has passed (unknown, not "no").
pub fn plugin_fields(seen: &PluginsSeen, uptime: Duration) -> Map {
    let settled = uptime >= PLUGIN_SETTLE;
    let mut out = Map::new();
    if seen.stream_deck || settled {
        out.push(("sd_verbunden".into(), Value::Bool(seen.stream_deck)));
    }
    if let (true, Some(version)) = (seen.stream_deck, &seen.stream_deck_version) {
        out.push(("sd_version".into(), Value::str(version)));
    }
    if seen.touch_portal || settled {
        out.push(("tp_verbunden".into(), Value::Bool(seen.touch_portal)));
    }
    out
}

/// [`plugin_fields`] for now.
pub fn plugin_fields_now() -> Map {
    let uptime = started().elapsed();
    with_seen(|seen| plugin_fields(seen, uptime))
}

/// The setting that keeps what the plugins did in an earlier run: the daily report goes out at the start, before a
/// plugin had a chance to ask.
pub const PLUGINS_SETTING: &str = "nutzung_plugins";

/// The fields of the report about the plugins with what an earlier run knew where this one knows nothing yet, kept
/// for the next run.
pub fn plugin_report(paths: &Paths, seen: &PluginsSeen, uptime: Duration) -> Map {
    let now = plugin_fields(seen, uptime);
    let kept = paths.setting(PLUGINS_SETTING).and_then(|text| jsonio::loads(&text).ok());
    let earlier = |key: &str| match &kept {
        Some(Value::Object(kept)) => kept.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()),
        _ => None,
    };
    let field = |key: &str| now.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()).or_else(|| earlier(key));
    let mut out = Map::new();
    if let Some(connected) = field("sd_verbunden") {
        let there = connected == Value::Bool(true);
        out.push(("sd_verbunden".into(), connected));
        if let Some(Value::Str(version)) = field("sd_version")
            && there
            && plugin_version_ok(&version)
        {
            out.push(("sd_version".into(), Value::Str(version)));
        }
    }
    if let Some(connected) = field("tp_verbunden") {
        out.push(("tp_verbunden".into(), connected));
    }
    if !out.is_empty() {
        let text = jsonio::dumps(&Value::Object(out.clone()), None, false);
        if paths.setting(PLUGINS_SETTING).as_deref() != Some(text.as_str()) {
            paths.set_setting(PLUGINS_SETTING, Value::str(text));
        }
    }
    out
}

fn plugin_report_now(paths: &Paths) -> Map {
    let uptime = started().elapsed();
    with_seen(|seen| plugin_report(paths, seen, uptime))
}

/// The fields of the report: pairs cut to the most frequent ones, every
/// counter at most [`MAX_COUNT`], sorted as 4.12 sorts (`page_usage.outgoing`).
pub fn outgoing(state: &Value) -> Map {
    let state = clean(state);
    let cap = |n: &Value| Value::Int(count(n).unwrap_or(0).min(MAX_COUNT).to_string());
    let sorted = |map: &Map| {
        let mut entries = map.clone();
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        entries
    };
    let pages: Map = sorted(block(&state, "pages")).iter().map(|(p, n)| (p.clone(), cap(n))).collect();
    let nested = |field: &str, numeric: bool| -> Map {
        sorted(block(&state, field))
            .into_iter()
            .map(|(page, inner)| {
                let Value::Object(inner) = inner else { return (page, Value::Object(Map::new())) };
                let mut entries = inner.clone();
                if numeric {
                    entries.sort_by_key(|(k, _)| k.parse::<i64>().unwrap_or(0));
                } else {
                    entries.sort_by(|a, b| a.0.cmp(&b.0));
                }
                (page, Value::Object(entries.iter().map(|(k, n)| (k.clone(), cap(n))).collect()))
            })
            .collect()
    };
    let mut top = block(&state, "misses").clone();
    top.sort_by(|a, b| count(&b.1).cmp(&count(&a.1)).then(a.0.cmp(&b.0)));
    let misses: Map = top.iter().take(MAX_MISS_PAIRS).map(|(p, n)| (p.clone(), cap(n))).collect();
    let actions: Map = sorted(block(&state, "actions")).iter().map(|(k, n)| (k.clone(), cap(n))).collect();
    vec![
        ("pages".into(), Value::Object(pages)),
        ("entry".into(), Value::Object(nested("entry", false))),
        ("clicks".into(), Value::Object(nested("clicks", true))),
        ("misses".into(), Value::Object(misses)),
        ("actions".into(), Value::Object(actions)),
    ]
}

/// The four fields new with 5.9, in the order of `pages.js`: `pause` only where a report arrived before, the
/// counters of `funktionen` and `fenster` at most [`MAX_COUNT`] and sorted, `einrichtung` in the order of
/// [`SETUP_STEPS`].
pub fn new_fields(pause: Option<i64>, setup: &[String], state: &Map) -> Map {
    let state = clean(&Value::Object(state.clone()));
    let counted = |field: &str, order: &[&str]| -> Value {
        let kept = block(&state, field);
        Value::Object(
            order
                .iter()
                .filter_map(|key| {
                    let n = number(kept, key);
                    (n > 0).then(|| (key.to_string(), Value::int(n.min(MAX_COUNT))))
                })
                .collect(),
        )
    };
    let mut out = Map::new();
    if let Some(days) = pause {
        out.push(("pause".into(), Value::int(days.clamp(0, MAX_PAUSE))));
    }
    let mut events: Vec<&str> = EVENTS.to_vec();
    events.sort_unstable();
    out.push(("funktionen".into(), counted("funktionen", &events)));
    let steps = SETUP_STEPS.iter().filter(|step| setup.iter().any(|s| s == *step)).map(|s| Value::str(*s)).collect();
    out.push(("einrichtung".into(), Value::Array(steps)));
    out.push(("fenster".into(), counted("fenster", &WINDOW_STEPS)));
    out
}

/// Whole UTC days from the last report that arrived to `day`, at most [`MAX_PAUSE`]; `None` before the first one or
/// for a day that cannot be read. A clock that went back counts 0.
pub fn pause(paths: &Paths, day: &str) -> Option<i64> {
    let last = days_of(paths.setting(LAST_SETTING).as_deref()?)?;
    Some((days_of(day)? - last).clamp(0, MAX_PAUSE))
}

/// The steps of the beginning reached ([`SETUP_SETTING`]), in the order of [`SETUP_STEPS`]; an installation that
/// finds its game folder ([`Paths::game_folder`]) has reached `spielordner` also when it never noted it (those of
/// before 5.9).
pub fn setup_steps(paths: &Paths) -> Vec<String> {
    let kept: Vec<String> = match paths.settings_value(SETUP_SETTING) {
        Some(Value::Array(items)) => items.iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
        _ => Vec::new(),
    };
    let derived = |step: &str| step == "spielordner" && paths.game_folder().is_some();
    SETUP_STEPS
        .iter()
        .filter(|step| kept.iter().any(|k| k == *step) || derived(step))
        .map(|step| step.to_string())
        .collect()
}

/// The way through the open main window (`page_usage._session`).
#[derive(Clone, Debug, Default)]
struct Session {
    /// When the window opened, on the clock of [`PageUsage::now`].
    opened: f64,
    page: Option<String>,
    since: f64,
    clicks: i64,
    clicks_at_entry: i64,
    misses: Vec<String>,
}

#[derive(Default)]
struct State {
    data: Option<Map>,
    session: Option<Session>,
    /// The counter file of before was dropped once; while counting is off nothing is asked again.
    dropped: bool,
    /// The day of the last report taken in this run, should the settings file refuse it.
    sent_day: Option<String>,
    /// The setup steps known to be kept in the settings, so that a step reached again asks nothing.
    setup_noted: Vec<String>,
}

/// The counting of pages and actions (`page_usage`), for one data folder and
/// one version. Safe to share between the window and the background.
pub struct PageUsage {
    paths: Paths,
    version: String,
    started: Instant,
    state: Mutex<State>,
    queue: Queue,
}

/// One step of counting waiting for the worker of [`PageUsage::submit`]; `at` is the time of the call on the clock of
/// [`PageUsage::now`], so a step that waits for the write lock counts as when it happened.
enum Step {
    WindowOpened { at: f64 },
    GroupToggled,
    PageOpened { page: String, route: Option<String>, at: f64 },
    Action(String),
    Event(String),
    WindowClosed { at: f64 },
    SetupReached(String),
}

/// The steps of counting that wait for the worker thread, in the order they were handed over.
#[derive(Default)]
struct Queue {
    /// The way to the worker, started with the first step.
    sender: Mutex<Option<mpsc::Sender<Step>>>,
    /// Steps handed over and not done yet.
    pending: Mutex<usize>,
    done: Condvar,
}

/// Every counting that started a worker, so the end of the program can wait for the steps still pending ([`finish`]).
static WORKING: Mutex<Vec<Weak<PageUsage>>> = Mutex::new(Vec::new());

/// Marks one step done, also when it panicked.
struct StepDone<'a>(&'a PageUsage);

impl Drop for StepDone<'_> {
    fn drop(&mut self) {
        let mut pending = self.0.queue.pending.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *pending = pending.saturating_sub(1);
        self.0.queue.done.notify_all();
    }
}

impl PageUsage {
    pub fn new(paths: Paths, version: &str) -> PageUsage {
        PageUsage {
            paths,
            version: version.to_string(),
            started: Instant::now(),
            state: Mutex::new(State::default()),
            queue: Queue::default(),
        }
    }

    /// Hands a step to the worker thread and returns at once: every step takes [`jsonio::lock_saves`], which waits
    /// up to 15 seconds for the other process, and the window must never stand for that. The steps run one after
    /// the other in the order they came. Only where no worker can be started (or its way is gone) the step runs
    /// here.
    fn submit(self: &Arc<Self>, step: Step) {
        *self.queue.pending.lock().unwrap_or_else(std::sync::PoisonError::into_inner) += 1;
        let rejected = {
            let mut sender = self.queue.sender.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if sender.is_none() {
                *sender = self.start_worker();
            }
            match sender.as_ref() {
                Some(way) => way.send(step).err().map(|failed| failed.0),
                None => Some(step),
            }
        };
        if let Some(step) = rejected {
            let _done = StepDone(self);
            self.apply(step);
        }
    }

    /// The thread that does the steps; it ends with the counting (it holds no more than a weak hold on it).
    fn start_worker(self: &Arc<Self>) -> Option<mpsc::Sender<Step>> {
        let (way, steps) = mpsc::channel::<Step>();
        let counting = Arc::downgrade(self);
        std::thread::Builder::new()
            .name("nutzung-zaehlen".into())
            .spawn(move || {
                while let Ok(step) = steps.recv() {
                    let Some(usage) = counting.upgrade() else { break };
                    let _done = StepDone(&usage);
                    // A step that panics must not end the worker: the steps after it would be lost.
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| usage.apply(step)));
                }
            })
            .ok()?;
        let mut working = WORKING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        working.retain(|other| other.strong_count() > 0);
        working.push(Arc::downgrade(self));
        Some(way)
    }

    fn apply(&self, step: Step) {
        match step {
            Step::WindowOpened { at } => self.window_opened_at(at),
            Step::GroupToggled => self.group_toggled(),
            Step::PageOpened { page, route, at } => self.page_opened(&page, route.as_deref(), Some(at)),
            Step::Action(key) => self.action(&key),
            Step::Event(key) => self.event(&key),
            Step::WindowClosed { at } => self.window_closed(Some(at)),
            Step::SetupReached(step) => self.setup_reached(&step),
        }
    }

    /// Waits until every step handed over so far is done, but no longer than `limit`. `false` when steps are left.
    pub fn drain(&self, limit: Duration) -> bool {
        let deadline = Instant::now() + limit;
        let mut pending = self.queue.pending.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        while *pending > 0 {
            let Some(left) = deadline.checked_duration_since(Instant::now()) else { return false };
            pending = self.queue.done.wait_timeout(pending, left).unwrap_or_else(std::sync::PoisonError::into_inner).0;
        }
        true
    }

    /// [`Self::window_opened`], without waiting for the write lock.
    pub fn queue_window_opened(self: &Arc<Self>) {
        let at = self.now(None);
        self.submit(Step::WindowOpened { at });
    }

    /// [`Self::group_toggled`], without waiting.
    pub fn queue_group_toggled(self: &Arc<Self>) {
        self.submit(Step::GroupToggled);
    }

    /// [`Self::page_opened`], without waiting for the write lock; a call without a route counts nothing and is not
    /// handed over.
    pub fn queue_page_opened(self: &Arc<Self>, page: &str, route: Option<&str>, clock: Option<f64>) {
        let Some(route) = route else { return };
        let at = self.now(clock);
        self.submit(Step::PageOpened { page: page.to_string(), route: Some(route.to_string()), at });
    }

    /// [`Self::action`], without waiting for the write lock.
    pub fn queue_action(self: &Arc<Self>, key: &str) {
        self.submit(Step::Action(key.to_string()));
    }

    /// [`Self::event`], without waiting for the write lock.
    pub fn queue_event(self: &Arc<Self>, key: &str) {
        self.submit(Step::Event(key.to_string()));
    }

    /// [`Self::window_closed`], without waiting for the write lock.
    pub fn queue_window_closed(self: &Arc<Self>, clock: Option<f64>) {
        let at = self.now(clock);
        self.submit(Step::WindowClosed { at });
    }

    /// [`Self::setup_reached`], without waiting for the write lock.
    pub fn queue_setup_reached(self: &Arc<Self>, step: &str) {
        self.submit(Step::SetupReached(step.to_string()));
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Is counting on? Only while a report would go out (`page_usage.active`); on a copy of the data
    /// (the test mode) only to a receiver on this computer.
    pub fn active(&self) -> bool {
        enabled(&self.paths)
            && would_send(&self.paths.host, &self.version)
            && target(&self.paths.host).is_some_and(|address| crate::testmode::usage_allowed(&self.paths, &address))
    }

    /// Could a report go out at all, with or without the agreement of the player?
    pub fn possible(&self) -> bool {
        would_send(&self.paths.host, &self.version)
            && target(&self.paths.host).is_some_and(|address| crate::testmode::usage_allowed(&self.paths, &address))
    }

    fn file(&self) -> String {
        self.paths.app_file(FILE)
    }

    /// Reads the counters as the file holds them now, once at the start of each step of counting: the main window
    /// counts its pages in one process, the overlay counts what happens in the game and sends the report in another,
    /// and each must build on what the other wrote. Each step runs under [`jsonio::lock_saves`], which both processes
    /// share, taken before the lock of this counting. `false` for a file that is there but cannot be read (held by
    /// the other process, a scanner, no access): the step then counts nothing, so that it never writes over what the
    /// file holds. A file that is no JSON is broken for good and counting starts anew, as 4.12 does.
    fn refresh(&self, state: &mut State) -> bool {
        match jsonio::read_json(&self.file()) {
            Ok(value) => state.data = Some(clean(&value)),
            Err(jsonio::ReadError::Os(_)) => return false,
            Err(_) => state.data = Some(empty()),
        }
        true
    }

    /// The counters of this step ([`Self::refresh`] read them at its start).
    fn load<'a>(&self, state: &'a mut State) -> &'a mut Map {
        state.data.get_or_insert_with(empty)
    }

    /// Writes the counters as 4.12 does: compact, `ensure_ascii=False`; a
    /// failure stays silent, as there.
    fn save(&self, state: &State) {
        let Some(data) = &state.data else { return };
        let _ = jsonio::write_text_atomic(&self.file(), &file_text(data), Newline::Keep);
    }

    /// Counters dropped, in memory and on disk (`page_usage._drop`); the file only the first time,
    /// not again on every change of page.
    fn drop_all(&self, state: &mut State) {
        state.data = Some(empty());
        state.session = None;
        if !state.dropped {
            state.dropped = true;
            let _ = jsonio::remove_file(&self.file());
        }
    }

    /// Seconds of this counting's own clock.
    fn now(&self, clock: Option<f64>) -> f64 {
        clock.unwrap_or_else(|| self.started.elapsed().as_secs_f64())
    }

    /// A new main window: the way starts at no clicks (`page_usage.window_opened`).
    pub fn window_opened(&self) {
        self.window_opened_at(self.now(None));
    }

    /// [`Self::window_opened`] for a window that opened at `at` on the clock of [`Self::now`].
    fn window_opened_at(&self, at: f64) {
        let _saves = jsonio::lock_saves();
        let mut state = self.lock();
        if !self.active() {
            self.drop_all(&mut state);
            return;
        }
        state.session = Some(Session { opened: at, ..Session::default() });
    }

    /// A group of the side bar was opened or closed by a click (`page_usage.group_toggled`).
    pub fn group_toggled(&self) {
        if let Some(session) = &mut self.lock().session {
            session.clicks += 1;
        }
    }

    /// The page open until now: a target or a miss (`page_usage._finish_page`).
    fn finish_page(&self, state: &mut State, now: f64) -> bool {
        let Some(session) = state.session.clone() else { return false };
        let Some(page) = session.page.clone() else { return false };
        if now - session.since < MISS_SECONDS {
            if let Some(session) = &mut state.session
                && !session.misses.contains(&page)
            {
                session.misses.push(page);
                let excess = session.misses.len().saturating_sub(MAX_MISSES_PER_TARGET);
                session.misses.drain(..excess);
            }
            return false;
        }
        let data = self.load(state);
        let steps = session.clicks_at_entry.min(MAX_CLICKS);
        add(block_mut(block_mut(data, "clicks"), &page), &steps.to_string(), 1);
        for miss in &session.misses {
            let pair = format!("{miss}>{page}");
            let misses = block_mut(data, "misses");
            if *miss != page && (misses.iter().any(|(k, _)| *k == pair) || misses.len() < MAX_STORED_PAIRS) {
                add(misses, &pair, 1);
            }
        }
        if let Some(session) = &mut state.session {
            session.misses.clear();
            session.clicks -= session.clicks_at_entry;
        }
        true
    }

    /// A page stands, opened by `route`; `None` is the program showing it anew,
    /// which counts nothing (`page_usage.page_opened`).
    pub fn page_opened(&self, page: &str, route: Option<&str>, clock: Option<f64>) {
        let Some(route) = route else { return };
        let _saves = jsonio::lock_saves();
        let mut state = self.lock();
        if !self.active() {
            self.drop_all(&mut state);
            return;
        }
        let known = PAGES.contains(&page);
        match &state.session {
            Some(session) if known_route(route) && known && session.page.as_deref() != Some(page) => {}
            _ => return,
        }
        let now = self.now(clock);
        if !self.refresh(&mut state) {
            return;
        }
        self.finish_page(&mut state, now);
        if let Some(session) = &mut state.session
            && route != "start"
        {
            session.clicks += 1;
        }
        let data = self.load(&mut state);
        add(block_mut(data, "pages"), page, 1);
        add(block_mut(block_mut(data, "entry"), page), route, 1);
        if let Some(session) = &mut state.session {
            session.page = Some(page.to_string());
            session.since = now;
            session.clicks_at_entry = session.clicks;
        }
        self.save(&state);
    }

    /// An action of [`ACTIONS`] or [`SEARCH`] once, only how often (`page_usage.action`).
    pub fn action(&self, key: &str) {
        let _saves = jsonio::lock_saves();
        let mut state = self.lock();
        if !self.active() {
            self.drop_all(&mut state);
            return;
        }
        if !known_action(key) || !self.refresh(&mut state) {
            return;
        }
        add(block_mut(self.load(&mut state), "actions"), key, 1);
        self.save(&state);
    }

    /// Something of [`EVENTS`] happened once, only how often (new with 5.9).
    pub fn event(&self, key: &str) {
        let _saves = jsonio::lock_saves();
        let mut state = self.lock();
        if !self.active() {
            self.drop_all(&mut state);
            return;
        }
        if !EVENTS.contains(&key) || !self.refresh(&mut state) {
            return;
        }
        add(block_mut(self.load(&mut state), "funktionen"), key, 1);
        self.save(&state);
    }

    /// The main window closes: the last page counts; misses without a following
    /// target fall away (`page_usage.window_closed`). How long it was open counts in a step of [`WINDOW_STEPS`].
    pub fn window_closed(&self, clock: Option<f64>) {
        let _saves = jsonio::lock_saves();
        let mut state = self.lock();
        let Some(opened) = state.session.as_ref().map(|session| session.opened) else { return };
        let now = self.now(clock);
        if self.active() && self.refresh(&mut state) {
            self.finish_page(&mut state, now);
            add(block_mut(self.load(&mut state), "fenster"), window_step(now - opened), 1);
            self.save(&state);
        }
        state.session = None;
    }

    /// Notes once in the settings that this installation reached `step` of [`SETUP_STEPS`] (new with 5.9); nothing
    /// while counting is off.
    pub fn setup_reached(&self, step: &str) {
        // The settings are written under the same lock: taken first, as in every step of counting.
        let _saves = jsonio::lock_saves();
        let mut state = self.lock();
        if !SETUP_STEPS.contains(&step) || state.setup_noted.iter().any(|s| s == step) || !self.active() {
            return;
        }
        let mut kept: Vec<Value> = match self.paths.settings_value(SETUP_SETTING) {
            Some(Value::Array(items)) => {
                items.into_iter().filter(|v| v.as_str().is_some_and(|s| SETUP_STEPS.contains(&s))).collect()
            }
            _ => Vec::new(),
        };
        if !kept.iter().any(|v| v.as_str() == Some(step)) {
            kept.push(Value::str(step));
            if !self.paths.set_setting(SETUP_SETTING, Value::Array(kept)) {
                return;
            }
        }
        state.setup_noted.push(step.to_string());
    }

    /// A copy of the kept counters, not yet cut (`page_usage.stored`).
    pub fn stored(&self) -> Map {
        // What was handed over to the worker counts too, as far as it is done soon.
        self.drain(DRAIN_BEFORE_REPORT);
        let _saves = jsonio::lock_saves();
        let mut state = self.lock();
        if !self.active() || !self.refresh(&mut state) {
            return empty();
        }
        self.load(&mut state).clone()
    }

    /// After a report: exactly what it held is taken off; what came meanwhile
    /// stays for the next one (`page_usage.forget`).
    pub fn forget(&self, sent: &Map) {
        let sent = clean(&Value::Object(sent.clone()));
        let _saves = jsonio::lock_saves();
        let mut state = self.lock();
        // A file that cannot be read now keeps what it holds; sent twice is better than counted over.
        if !self.refresh(&mut state) {
            return;
        }
        let data = self.load(&mut state);
        for (page, n) in block(&sent, "pages") {
            take(block_mut(data, "pages"), page, count(n).unwrap_or(0));
        }
        for field in ["entry", "clicks"] {
            for (page, inner) in block(&sent, field) {
                let Value::Object(inner) = inner else { continue };
                let blocks = block_mut(data, field);
                let Some(slot) = blocks.iter_mut().find(|(k, _)| k == page) else { continue };
                if let Value::Object(kept) = &mut slot.1 {
                    for (key, n) in inner {
                        take(kept, key, count(n).unwrap_or(0));
                    }
                }
                let now_empty = matches!(&slot.1, Value::Object(kept) if kept.is_empty());
                if now_empty {
                    blocks.retain(|(k, _)| k != page);
                }
            }
        }
        for (pair, n) in block(&sent, "misses") {
            take(block_mut(data, "misses"), pair, count(n).unwrap_or(0));
        }
        for field in ["actions", "funktionen", "fenster"] {
            for (key, n) in block(&sent, field) {
                take(block_mut(data, field), key, count(n).unwrap_or(0));
            }
        }
        data.retain(|(field, value)| {
            !NEW_FIELDS.contains(&field.as_str()) || matches!(value, Value::Object(kept) if !kept.is_empty())
        });
        if FIELDS.iter().chain(NEW_FIELDS.iter()).any(|field| !block(data, field).is_empty()) {
            self.save(&state);
        } else {
            let _ = jsonio::remove_file(&self.file());
        }
    }
}

fn take(map: &mut Map, key: &str, n: i64) {
    let left = number(map, key) - n;
    if left > 0 {
        add(map, key, -n);
    } else {
        map.retain(|(k, _)| k != key);
    }
}

// ------------------------------------------------------------ sending

/// What a look for the daily report did (`usage_ping.send_if_due`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// Switched off: no network, or no target.
    Off,
    /// A version the receiver does not take.
    Version,
    /// Sent today already.
    Already,
    Sent,
    Failed,
}

/// Seconds until the next look: soon after a failure, else hourly (`usage_ping.wait_after`).
pub fn wait_after(sent: Sent) -> Duration {
    if sent == Sent::Failed { RETRY_AFTER } else { CHECK_EVERY }
}

/// The report in the background (`usage_ping.start`): at once, then hourly, ten minutes after a failed try. A
/// thread of its own; nothing starts where no report would go out (switched off, a version the receiver
/// does not take). The program that is "the one start" calls this for the player's own data.
pub fn spawn_ping(paths: Paths, usage: std::sync::Arc<PageUsage>) {
    // Started without the agreement too: the hourly look sends only once the player said yes, which the
    // window (another process) may do while this one runs.
    if !usage.possible() {
        return;
    }
    register(&usage);
    started();
    let _ = std::thread::Builder::new().name("nutzung".into()).spawn(move || {
        let Ok(transport) = crate::basetool::http::HttpTransport::new("", &paths.host) else { return };
        loop {
            let facts = facts(&paths, crate::language::current().code());
            let day = today_utc(std::time::SystemTime::now());
            let mut wait = wait_after(send_if_due(&transport, &usage, &facts, &day));
            if enabled(&usage.paths) {
                // Keeps what the plugins did for the next start, also on a day that sends no further report.
                plugin_report_now(&usage.paths);
            }
            // The first look after the plugins had their time: what they did is kept, also in a run shorter than an hour.
            let uptime = started().elapsed();
            if uptime < PLUGIN_SETTLE {
                wait = wait.min(PLUGIN_SETTLE - uptime + Duration::from_secs(1));
            }
            for nap in naps(wait) {
                std::thread::sleep(nap);
                if enabled(&usage.paths) {
                    plugin_report_now(&usage.paths);
                }
            }
        }
    });
}

/// The longest stretch of a wait without keeping what the plugins did: a plugin that connects late is kept soon,
/// also in a run that ends before the next look.
const KEEP_EVERY: Duration = Duration::from_secs(60);

/// `wait` in stretches of at most [`KEEP_EVERY`].
fn naps(wait: Duration) -> impl Iterator<Item = Duration> {
    let mut left = wait;
    std::iter::from_fn(move || {
        let nap = left.min(KEEP_EVERY);
        left -= nap;
        (!nap.is_zero()).then_some(nap)
    })
}

/// Sends the report when today's has not gone out yet; the day is noted and
/// the sent counters are taken off only after the receiver took it (after a
/// receiver of before 5.9 took it without the new fields, all but `funktionen`
/// and `fenster`). As in 4.12 the whole kept counters are taken off, also what the report cut
/// (counters above [`MAX_COUNT`], pairs beyond [`MAX_MISS_PAIRS`]). Unlike
/// 4.12 the day is also kept in memory: a settings file that refuses it
/// sends no second report the same day.
pub fn send_if_due(transport: &dyn Transport, usage: &PageUsage, facts: &Facts, day: &str) -> Sent {
    let paths = &usage.paths;
    if !enabled(paths) {
        return Sent::Off;
    }
    // A copy of the data (the test mode) never reports to the real receiver: test runs would count as players.
    let Some(address) =
        target(&paths.host).filter(|a| !no_net(&paths.host) && crate::testmode::usage_allowed(paths, a))
    else {
        return Sent::Off;
    };
    if !version_ok(&usage.version) {
        return Sent::Version;
    }
    if paths.setting(LAST_SETTING).as_deref() == Some(day) || usage.lock().sent_day.as_deref() == Some(day) {
        return Sent::Already;
    }
    remember_install(paths, std::time::SystemTime::now());
    let state = usage.stored();
    let base = payload(&usage.version, facts, &state);
    let mut full = base.clone();
    full.extend(new_fields(pause(paths, day), &setup_steps(paths), &state));
    full.extend(plugin_report_now(paths));
    let post = |report: &Map| -> Option<u16> {
        let request = Request {
            method: "POST".into(),
            url: address.clone(),
            headers: vec![
                ("Content-Type".into(), "application/json".into()),
                ("User-Agent".into(), format!("VerseKit/{}", usage.version)),
            ],
            body: Some(payload_text(report).into_bytes()),
        };
        transport.send(&request).ok().map(|answer| answer.status)
    };
    // A receiver of before 5.9 refuses the unknown fields with 400: the same report once more without them, and
    // what they counted waits for the next report.
    let (status, sent) = match post(&full) {
        Some(400) => {
            let mut old = state.clone();
            old.retain(|(field, _)| !NEW_FIELDS.contains(&field.as_str()));
            (post(&base), old)
        }
        status => (status, state),
    };
    match status {
        Some(200 | 204) => {
            paths.set_setting(LAST_SETTING, Value::str(day));
            usage.lock().sent_day = Some(day.to_string());
            usage.forget(&sent);
            Sent::Sent
        }
        _ => Sent::Failed,
    }
}

// ------------------------------------------------------------ counting from anywhere in the process

/// The counting of this process, once the report runs ([`spawn_ping`] or the main window): what happens in the game
/// is counted where it is recognised, without each part holding the counting itself.
static COUNTING: OnceLock<Arc<PageUsage>> = OnceLock::new();

/// Makes `usage` the counting of this process; the first one stays.
pub fn register(usage: &Arc<PageUsage>) {
    let _ = COUNTING.set(Arc::clone(usage));
}

/// Something of [`EVENTS`] happened once ([`PageUsage::event`]); nothing in a process without a counting (checks,
/// tools, a copy of the data) or while counting is off.
pub fn count_event(key: &str) {
    if let Some(usage) = COUNTING.get() {
        usage.queue_event(key);
    }
}

/// This installation reached `step` of [`SETUP_STEPS`] ([`PageUsage::setup_reached`]); as [`count_event`].
pub fn count_setup(step: &str) {
    if let Some(usage) = COUNTING.get() {
        usage.queue_setup_reached(step);
    }
}

/// How long the end of the program waits for the steps of counting still pending, all countings together.
pub const FINISH_WAIT: Duration = Duration::from_secs(2);

/// How long a report waits for the steps of counting handed over before it reads the counters.
const DRAIN_BEFORE_REPORT: Duration = Duration::from_secs(5);

/// At the end of the program: waits for the steps of counting still pending, no longer than `limit` in all, so
/// nothing counted is lost and the end never hangs on the write lock of the other process.
pub fn finish(limit: Duration) {
    let deadline = Instant::now() + limit;
    let all: Vec<Arc<PageUsage>> =
        WORKING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().filter_map(Weak::upgrade).collect();
    for usage in all {
        if !usage.drain(deadline.saturating_duration_since(Instant::now())) {
            let left = *usage.queue.pending.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            crate::trail::step(&format!("Zaehlung: {left} Schritte beim Beenden noch offen (Schreibsperre gehalten)"));
        }
    }
}

#[cfg(test)]
mod tests;
