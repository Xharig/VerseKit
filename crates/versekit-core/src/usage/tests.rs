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

//! The daily report and the page counters, against a made-up receiver on the
//! own computer that takes what `tools/nutzung-worker/worker.js` (`check`)
//! takes, with the lists of `pages.js`. Nothing here reaches the network.

use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use super::*;
use crate::basetool::http::HttpTransport;
use crate::paths::Host;
use crate::pypath::Flavor;

// ------------------------------------------------------------ set-up

struct Setup {
    root: std::path::PathBuf,
    usage: PageUsage,
}

impl Setup {
    /// A player who agreed to the report (most tests are about what happens then).
    fn new(name: &str, vars: &[(&str, &str)], version: &str) -> Setup {
        let setup = Setup::undecided(name, vars, version);
        assert!(answer(setup.paths(), true));
        setup
    }

    /// A player who was not asked yet: no setting at all.
    fn undecided(name: &str, vars: &[(&str, &str)], version: &str) -> Setup {
        let root = std::env::temp_dir().join(format!("versekit-usage-{name}-{}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let data = root.to_string_lossy().into_owned();
        // A game folder that is not there, so that the game installed on this computer is not found.
        let game = root.join("kein-spiel").to_string_lossy().into_owned();
        let mut all =
            vec![("HOME", data.as_str()), ("VERSEKIT_HOME", data.as_str()), ("SC_INSTALL_DIR", game.as_str())];
        all.extend_from_slice(vars);
        let host = Host::new(Flavor::native(), &all, &data);
        Setup { usage: PageUsage::new(Paths::new(host), version), root }
    }

    fn paths(&self) -> &Paths {
        &self.usage.paths
    }

    fn file(&self) -> std::path::PathBuf {
        self.root.join(FILE)
    }

    fn file_text(&self) -> Option<String> {
        std::fs::read_to_string(self.file()).ok()
    }
}

impl Drop for Setup {
    fn drop(&mut self) {
        // A read-only settings file would keep the folder from going.
        let settings = self.root.join("einstellungen.json");
        if let Ok(meta) = std::fs::metadata(&settings) {
            let mut permissions = meta.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            permissions.set_readonly(false);
            let _ = std::fs::set_permissions(&settings, permissions);
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn obj(text: &str) -> Map {
    match jsonio::loads(text).unwrap() {
        Value::Object(map) => map,
        other => panic!("no object: {other:?}"),
    }
}

/// The translation goes out as the id of its source, an own address only as `eigene`, never anything else.
#[test]
fn the_translation_goes_out_as_the_id_of_its_source() {
    assert_eq!(translation_code(Some("dymerz_de")), "dymerz_de");
    assert_eq!(translation_code(Some("luftwerft_ptbr")), "luftwerft_ptbr");
    assert_eq!(translation_code(Some(crate::translation::ORIGINAL)), "original");
    assert_eq!(translation_code(Some(crate::translation::CUSTOM)), "eigene");
    assert_eq!(translation_code(None), "ungewaehlt", "never chosen");
    assert_eq!(translation_code(Some("")), "nicht_anfassen", "`leave_alone` stores an empty choice");
    assert_eq!(translation_code(Some("  ")), "nicht_anfassen");
    assert_eq!(translation_code(Some("https://example.org/global.ini")), "andere", "an address never goes out");
    assert_eq!(translation_code(Some(&"a".repeat(41))), "andere");
}

fn plain_facts() -> Facts {
    Facts {
        os: "windows",
        ui: "de".into(),
        game: "de".into(),
        translation: "dymerz_de".into(),
        rc: false,
        mods: vec!["basetool".into(), "schiffe".into()],
        overlay: "immer".into(),
        autostart: true,
        update: true,
        tiles_off: vec!["spielzeit".into()],
        age: Some(3),
    }
}

// ------------------------------------------------------------ the receiver

/// The lists the receiver takes, read from its source.
struct Lists {
    pages: BTreeSet<String>,
    routes: BTreeSet<String>,
    actions: BTreeSet<String>,
    tiles: BTreeSet<String>,
    /// The way and the two counts of the search, new with VerseKit 5.
    routes_v5: BTreeSet<String>,
    search: BTreeSet<String>,
    /// The lists of the fields new with 5.9.
    events: BTreeSet<String>,
    setup_steps: BTreeSet<String>,
    window_steps: BTreeSet<String>,
    numbers: Vec<(String, i64)>,
    /// Whether the receiver knows the fields of 5.9; one of before refuses them as unknown fields.
    new_fields: bool,
    /// Whether the receiver knows the fields about the plugins; one of before refuses them as unknown fields.
    plugins: bool,
}

/// The keys of `export const NAME = { … };` in `pages.js`, comments left out: a word or a quoted word right before
/// a `:`; what stands inside the quotes of a value is no key.
fn worker_lists() -> Lists {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/nutzung-worker/pages.js");
    let source = std::fs::read_to_string(file).unwrap();
    let plain: String =
        source.lines().map(|line| line.split("//").next().unwrap_or_default()).collect::<Vec<_>>().join("\n");
    let block = |name: &str| -> BTreeSet<String> {
        let start = plain.find(&format!("export const {name} = {{")).unwrap_or_else(|| panic!("{name} missing"));
        let body = &plain[start..];
        let body = &body[body.find('{').unwrap() + 1..body.find("};").unwrap()];
        let mut keys = BTreeSet::new();
        // The last word or quoted text, as long as nothing but blanks followed it.
        let mut last: Option<String> = None;
        let mut chars = body.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\'' {
                let mut text = String::new();
                for q in chars.by_ref() {
                    if q == '\'' {
                        break;
                    }
                    text.push(q);
                }
                last = Some(text);
            } else if c.is_ascii_alphanumeric() || c == '_' {
                let mut word = String::from(c);
                while let Some(&n) = chars.peek().filter(|n| n.is_ascii_alphanumeric() || **n == '_') {
                    word.push(n);
                    chars.next();
                }
                last = Some(word);
            } else if c == ':' {
                keys.extend(last.take());
            } else if !c.is_whitespace() {
                last = None;
            }
        }
        keys
    };
    let numbers = ["MAX_CLICKS", "MAX_COUNT", "MAX_MISS_PAIRS", "MAX_PAUSE"]
        .iter()
        .map(|name| {
            let at = plain.find(&format!("export const {name} = ")).unwrap() + name.len() + 16;
            let digits: String = plain[at..].chars().take_while(char::is_ascii_digit).collect();
            (name.to_string(), digits.parse().unwrap())
        })
        .collect();
    Lists {
        pages: block("PAGES"),
        routes: block("ROUTES"),
        actions: block("ACTIONS"),
        tiles: block("TILES"),
        routes_v5: block("ROUTES_V5"),
        search: block("SEARCH"),
        events: block("EVENTS"),
        setup_steps: block("SETUP_STEPS"),
        window_steps: block("WINDOW_STEPS"),
        numbers,
        new_fields: true,
        plugins: true,
    }
}

/// A receiver of 5.9 up to the fields about the plugins.
fn worker_lists_before_plugins() -> Lists {
    Lists { plugins: false, ..worker_lists() }
}

/// The lists of a receiver of before 5.9, which knows none of the new fields.
fn old_worker_lists() -> Lists {
    Lists { new_fields: false, ..worker_lists() }
}

const WORKER_FIELDS: [&str; 18] = [
    "actions",
    "alter",
    "autostart",
    "clicks",
    "entry",
    "game",
    "misses",
    "mods",
    "os",
    "overlay",
    "pages",
    "rc",
    "tiles_off",
    "tr",
    "ui",
    "update",
    "v",
    "view",
];
/// The fields new with 5.9; a receiver of before refuses them.
const NEW_WORKER_FIELDS: [&str; 4] = ["einrichtung", "fenster", "funktionen", "pause"];
/// The fields about the plugins; a receiver of before refuses them.
const PLUGIN_WORKER_FIELDS: [&str; 3] = ["sd_verbunden", "sd_version", "tp_verbunden"];
const MAX_BYTES: usize = 24576;

/// `VERSION_RE` of `worker.js`, `^\d{1,3}\.\d{1,3}\.\d{1,3}(?:-rc\d{1,4})?$`, written out on its own
/// so that the receiver does not take the program's own check.
fn worker_version(v: &str) -> bool {
    let digits = |s: &str, most: usize| (1..=most).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    let (core, rc) = match v.find("-rc") {
        Some(at) => (&v[..at], Some(&v[at + 3..])),
        None => (v, None),
    };
    let mut parts = core.split('.');
    let three = (0..3).all(|_| parts.next().is_some_and(|p| digits(p, 3))) && parts.next().is_none();
    three && rc.is_none_or(|rc| digits(rc, 4))
}

/// `worker.js` `check` and `navigation`: `Ok` or the status and text of the refusal.
fn check(text: &str, lists: &Lists) -> Result<(), (u16, String)> {
    let bad = |text: &str| Err((400, text.to_string()));
    if text.len() > MAX_BYTES {
        return Err((413, "zu gross".into()));
    }
    let Ok(Value::Object(d)) = jsonio::loads(text) else { return bad("Form") };
    let get = |key: &str| d.iter().find(|(k, _)| k == key).map(|(_, v)| v);
    let known = |k: &str| {
        WORKER_FIELDS.contains(&k)
            || (lists.new_fields && NEW_WORKER_FIELDS.contains(&k))
            || (lists.plugins && PLUGIN_WORKER_FIELDS.contains(&k))
    };
    if d.iter().any(|(k, _)| !known(k)) {
        return bad("Felder");
    }
    if !get("v").and_then(Value::as_str).is_some_and(worker_version) {
        return bad("Version");
    }
    if !matches!(get("os").and_then(Value::as_str), Some("windows" | "linux")) {
        return bad("System");
    }
    let lang = |s: &str| s.len() == 2 && s.bytes().all(|b| b.is_ascii_lowercase());
    for key in ["ui", "game"] {
        if get(key).is_some_and(|v| !v.as_str().is_some_and(lang)) {
            return bad(key);
        }
    }
    // `sd_version`: `^\d{1,3}\.\d{1,3}\.\d{1,3}(\.\d{1,5})?$`.
    if get("sd_version").is_some_and(|v| {
        !v.as_str().is_some_and(|s| {
            let parts: Vec<&str> = s.split('.').collect();
            (3..=4).contains(&parts.len())
                && parts.iter().enumerate().all(|(i, p)| {
                    (1..=if i == 3 { 5 } else { 3 }).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit())
                })
        })
    }) {
        return bad("sd_version");
    }
    for key in ["rc", "autostart", "update", "sd_verbunden", "tp_verbunden"] {
        if get(key).is_some_and(|v| !matches!(v, Value::Bool(_))) {
            return bad(key);
        }
    }
    if get("overlay").is_some_and(|v| !matches!(v.as_str(), Some("immer" | "popup"))) {
        return bad("overlay");
    }
    let source = |s: &str| {
        (1..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    };
    if get("tr").is_some_and(|v| !v.as_str().is_some_and(source)) {
        return bad("tr");
    }
    let unique_strings = |v: &Value, most: usize, ok: &dyn Fn(&str) -> bool| match v {
        Value::Array(items) if items.len() <= most => {
            let mut seen = BTreeSet::new();
            items.iter().all(|i| i.as_str().is_some_and(|s| ok(s) && seen.insert(s.to_string())))
        }
        _ => false,
    };
    let module = |s: &str| (1..=20).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase());
    if get("mods").is_some_and(|v| !unique_strings(v, 12, &module)) {
        return bad("mods");
    }
    if get("view").is_some_and(|v| !matches!(v.as_str(), Some("karten" | "reiter"))) {
        return bad("view");
    }
    if get("tiles_off").is_some_and(|v| !unique_strings(v, lists.tiles.len(), &|s| lists.tiles.contains(s))) {
        return bad("tiles_off");
    }
    if get("alter")
        .is_some_and(|v| !matches!(v, Value::Int(n) if n.parse::<i64>().is_ok_and(|n| (0..=60).contains(&n))))
    {
        return bad("alter");
    }
    let is_count = |v: &Value| matches!(v, Value::Int(n) if n.parse::<i64>().is_ok_and(|n| (1..=9999).contains(&n)));
    let page = |s: &str| lists.pages.contains(s);
    if let Some(v) = get("pages") {
        let Value::Object(map) = v else { return bad("pages") };
        if !map.iter().all(|(p, n)| page(p) && is_count(n)) {
            return bad("pages");
        }
    }
    let step = |k: &str| {
        (1..=2).contains(&k.len())
            && k.bytes().all(|b| b.is_ascii_digit())
            && k.parse::<i64>().is_ok_and(|n| n.to_string() == k && n <= 10)
    };
    for field in ["entry", "clicks"] {
        let Some(v) = get(field) else { continue };
        let Value::Object(map) = v else { return bad(field) };
        for (p, inner) in map {
            let Value::Object(inner) = inner else { return bad(field) };
            let key_ok = |k: &str| if field == "entry" { lists.routes.contains(k) } else { step(k) };
            if !page(p) || !inner.iter().all(|(k, n)| key_ok(k) && is_count(n)) {
                return bad(field);
            }
        }
    }
    if let Some(v) = get("misses") {
        let Value::Object(map) = v else { return bad("misses") };
        if map.len() > 20 {
            return bad("misses");
        }
        for (pair, n) in map {
            let parts: Vec<&str> = pair.split('>').collect();
            if parts.len() != 2 || !page(parts[0]) || !page(parts[1]) || parts[0] == parts[1] || !is_count(n) {
                return bad("misses");
            }
        }
    }
    if let Some(v) = get("actions") {
        let Value::Object(map) = v else { return bad("actions") };
        if !map.iter().all(|(k, n)| lists.actions.contains(k) && is_count(n)) {
            return bad("actions");
        }
    }
    // The fields of 5.9, as the section "ab VerseKit 5.9" of `pages.js` describes them.
    let max_pause = lists.numbers.iter().find(|(name, _)| name == "MAX_PAUSE").map(|(_, n)| *n).unwrap();
    let pause_ok =
        |v: &Value| matches!(v, Value::Int(n) if n.parse::<i64>().is_ok_and(|n| (0..=max_pause).contains(&n)));
    if get("pause").is_some_and(|v| !pause_ok(v)) {
        return bad("pause");
    }
    for (field, keys) in [("funktionen", &lists.events), ("fenster", &lists.window_steps)] {
        let Some(v) = get(field) else { continue };
        let Value::Object(map) = v else { return bad(field) };
        if !map.iter().all(|(k, n)| keys.contains(k) && is_count(n)) {
            return bad(field);
        }
    }
    let step = |s: &str| lists.setup_steps.contains(s);
    if get("einrichtung").is_some_and(|v| !unique_strings(v, lists.setup_steps.len(), &step)) {
        return bad("einrichtung");
    }
    Ok(())
}

/// What the made-up receiver saw of one request.
#[derive(Clone, Debug)]
struct Seen {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
    status: u16,
}

/// A receiver on `127.0.0.1` that answers as the real one would (204, or
/// 400/404/405/413 with its text); `forced` answers every request with that status.
struct Receiver {
    address: String,
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl Receiver {
    fn start(forced: Option<u16>) -> Receiver {
        Receiver::with(forced, worker_lists())
    }

    /// A receiver of before 5.9: refuses the new fields with 400, as `worker.js` refuses unknown fields.
    fn old() -> Receiver {
        Receiver::with(None, old_worker_lists())
    }

    fn with(forced: Option<u16>, lists: Lists) -> Receiver {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/ping", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&seen);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { break };
                serve(stream, &lists, forced, &log);
            }
        });
        Receiver { address, seen }
    }

    fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }
}

fn serve(mut stream: TcpStream, lists: &Lists, forced: Option<u16>, log: &Mutex<Vec<Seen>>) {
    let mut raw = Vec::new();
    let mut chunk = [0u8; 4096];
    let head_end = loop {
        if let Some(at) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => return,
            Ok(n) => raw.extend_from_slice(&chunk[..n]),
        }
    };
    let head = String::from_utf8_lossy(&raw[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (method, path) = (first.next().unwrap_or_default().to_string(), first.next().unwrap_or_default().to_string());
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    let length: usize =
        headers.iter().find(|(k, _)| k == "content-length").and_then(|(_, v)| v.parse().ok()).unwrap_or(0);
    let mut body = raw[head_end + 4..].to_vec();
    while body.len() < length {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => body.extend_from_slice(&chunk[..n]),
        }
    }
    let body = String::from_utf8_lossy(&body).into_owned();
    let (status, text) = if let Some(status) = forced {
        (status, String::from("erzwungen"))
    } else if path != "/ping" {
        (404, "nicht hier".into())
    } else if method != "POST" {
        (405, "nur POST".into())
    } else if length > MAX_BYTES {
        (413, "zu gross".into())
    } else {
        match check(&body, lists) {
            Ok(()) => (204, String::new()),
            Err(refusal) => refusal,
        }
    };
    log.lock().unwrap().push(Seen { method, path, headers, body, status });
    let answer = if status == 204 {
        "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n".to_string()
    } else {
        format!("HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len())
    };
    let _ = stream.write_all(answer.as_bytes());
}

/// The real transport with the house switch "no network": only the own computer is reachable.
fn transport() -> HttpTransport {
    HttpTransport::new("", &Host::new(Flavor::native(), &[("VERSEKIT_NO_NET", "1")], "/")).unwrap()
}

fn post(transport: &HttpTransport, url: &str, body: &str) -> u16 {
    let request = Request {
        method: "POST".into(),
        url: url.into(),
        headers: vec![("Content-Type".into(), "application/json".into())],
        body: Some(body.as_bytes().to_vec()),
    };
    transport.send(&request).unwrap().status
}

// ------------------------------------------------------------ the receiver's rules

#[test]
fn the_lists_match_the_receiver() {
    let lists = worker_lists();
    let mut ours: BTreeSet<String> = PAGES.iter().map(|p| p.to_string()).collect();
    for older in ["lager", "handelslager", "bereich_schiffe"] {
        assert!(lists.pages.contains(older), "{older} is a page the receiver knows from older versions");
        ours.insert(older.into());
    }
    assert_eq!(ours, lists.pages, "the counted pages are the receiver's");
    assert_eq!(lists.routes, ROUTES.iter().map(|s| s.to_string()).collect());
    assert_eq!(lists.actions, ACTIONS.iter().map(|s| s.to_string()).collect());
    assert_eq!(lists.routes_v5, ROUTES_V5.iter().map(|s| s.to_string()).collect(), "the way of the search");
    assert_eq!(lists.search, SEARCH.iter().map(|s| s.to_string()).collect(), "the counts of the search");
    assert_eq!(lists.tiles, crate::overview::TILES.iter().map(|(id, _)| id.to_string()).collect());
    assert_eq!(
        lists.numbers,
        vec![
            ("MAX_CLICKS".to_string(), MAX_CLICKS),
            ("MAX_COUNT".to_string(), MAX_COUNT),
            ("MAX_MISS_PAIRS".to_string(), MAX_MISS_PAIRS as i64),
            ("MAX_PAUSE".to_string(), MAX_PAUSE)
        ]
    );
    assert_eq!(lists.events, EVENTS.iter().map(|s| s.to_string()).collect(), "the events of 5.9");
    assert_eq!(lists.setup_steps, SETUP_STEPS.iter().map(|s| s.to_string()).collect(), "the setup steps of 5.9");
    assert_eq!(lists.window_steps, WINDOW_STEPS.iter().map(|s| s.to_string()).collect(), "the window steps of 5.9");
    assert_eq!(lists.window_steps.len(), 5, "quoted keys as `'1_5'` are read too");
    assert_eq!(lists.pages.len(), 75);
    for new in ["signatur", "finanzen", "bank", "statistik_flugbuch", "streamdeck", "wikelo"] {
        assert!(PAGES.contains(&new) && lists.pages.contains(new), "{new} is counted and taken");
    }
    assert!(PAGES.contains(&"handlesuche") && lists.pages.contains("handlesuche"), "the handle search is counted");
}

#[test]
fn the_receiver_takes_a_version_5_and_refuses_a_build_of_the_source() {
    let receiver = Receiver::start(None);
    let t = transport();
    let report = |v: &str| format!("{{\"v\": \"{v}\", \"os\": \"windows\"}}");
    assert_eq!(post(&t, &receiver.address, &report("5.0.0")), 204);
    assert_eq!(post(&t, &receiver.address, &report("5.0.0-rc3")), 204);
    assert_eq!(post(&t, &receiver.address, &report("4.12.0")), 204);
    assert_eq!(post(&t, &receiver.address, &report("5.0.0-dev")), 400);
    assert_eq!(post(&t, &receiver.address, &report("5.0")), 400);
    assert_eq!(post(&t, &receiver.address, "{\"v\": \"5.0.0\", \"os\": \"mac\"}"), 400);
    assert_eq!(post(&t, &receiver.address, "{\"v\": \"5.0.0\", \"os\": \"linux\", \"id\": \"x\"}"), 400);
    let texts: Vec<u16> = receiver.seen().iter().map(|s| s.status).collect();
    assert_eq!(texts, vec![204, 204, 204, 400, 400, 400, 400]);
}

#[test]
fn the_receiver_refuses_wrong_counters() {
    let lists = worker_lists();
    let base = "\"v\": \"5.0.0\", \"os\": \"windows\"";
    let refused = |extra: &str| check(&format!("{{{base}, {extra}}}"), &lists).unwrap_err().1;
    assert!(check(&format!("{{{base}, \"pages\": {{\"liste\": 1}}}}"), &lists).is_ok());
    assert_eq!(refused("\"pages\": {\"geheim\": 1}"), "pages");
    assert_eq!(refused("\"pages\": {\"liste\": 10000}"), "pages");
    assert_eq!(refused("\"entry\": {\"liste\": {\"maus\": 1}}"), "entry");
    assert_eq!(refused("\"clicks\": {\"liste\": {\"11\": 1}}"), "clicks");
    assert_eq!(refused("\"clicks\": {\"liste\": {\"01\": 1}}"), "clicks");
    assert_eq!(refused("\"misses\": {\"liste>liste\": 1}"), "misses");
    assert_eq!(refused("\"actions\": {\"lager_geheim\": 1}"), "actions");
    assert_eq!(refused("\"mods\": [\"schiffe\", \"schiffe\"]"), "mods");
    assert_eq!(refused("\"tiles_off\": [\"keine\"]"), "tiles_off");
    assert_eq!(refused("\"rc\": 1"), "rc");
    assert_eq!(refused("\"ui\": \"deu\""), "ui");
    assert_eq!(refused("\"pause\": 93"), "pause");
    assert_eq!(refused("\"funktionen\": {\"geheim\": 1}"), "funktionen");
    assert_eq!(refused("\"fenster\": {\"1_5\": 0}"), "fenster");
    assert_eq!(refused("\"einrichtung\": [\"spielordner\", \"spielordner\"]"), "einrichtung");
    assert!(check(&format!("{{{base}, \"pause\": 92, \"fenster\": {{\"1_5\": 1}}}}"), &lists).is_ok());
    assert_eq!(check(&format!("{{{base}, \"pause\": 0}}"), &old_worker_lists()).unwrap_err().1, "Felder", "before 5.9");
}

// ------------------------------------------------------------ target, switches, version

#[test]
fn the_version_is_one_the_receiver_takes() {
    for good in ["5.0.0", "5.0.0-rc1", "123.456.789-rc9999", "0.0.0"] {
        assert!(version_ok(good), "{good}");
    }
    for bad in ["5.0.0-dev", "5.0", "5.0.0-rc", "5.0.0-rc12345", "1234.0.0", "", "5.0.0 ", "v5.0.0", "5.0.0-rc1-dev"] {
        assert!(!version_ok(bad), "{bad}");
    }
}

#[test]
fn the_target_is_the_built_in_one_unless_the_variable_names_another() {
    let host = |vars: &[(&str, &str)]| Host::new(Flavor::native(), vars, "/");
    assert_eq!(target(&host(&[])).as_deref(), Some(TARGET));
    assert_eq!(
        target(&host(&[(ENV_TARGET, "  https://probe.example/ping \n")])).as_deref(),
        Some("https://probe.example/ping")
    );
    assert_eq!(target(&host(&[(ENV_TARGET, "aus")])), None);
    assert_eq!(target(&host(&[(ENV_TARGET, "")])), None);
    assert_eq!(target(&host(&[(ENV_TARGET, "http://example.org/ping")])), None);
    assert_eq!(target(&host(&[(ENV_TARGET, "http://127.0.0.1:9/ping")])).as_deref(), Some("http://127.0.0.1:9/ping"));
}

#[test]
fn no_net_switches_report_and_counting_off() {
    let host = |vars: &[(&str, &str)]| Host::new(Flavor::native(), vars, "/");
    assert!(would_send(&host(&[]), "5.0.0"));
    assert!(would_send(&host(&[("VERSEKIT_NO_NET", "0")]), "5.0.0"));
    assert!(would_send(&host(&[("VERSEKIT_NO_NET", "")]), "5.0.0"));
    assert!(!would_send(&host(&[("VERSEKIT_NO_NET", "1")]), "5.0.0"));
    assert!(!would_send(&host(&[(ENV_TARGET, "aus")]), "5.0.0"));
    assert!(!would_send(&host(&[]), "5.0.0-dev"));
}

#[test]
fn the_day_is_counted_in_utc() {
    let at = |secs: u64| std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs);
    assert_eq!(today_utc(at(0)), "1970-01-01");
    assert_eq!(today_utc(at(1_792_713_599)), "2026-10-22");
    assert_eq!(today_utc(at(1_792_713_600)), "2026-10-23");
}

// ------------------------------------------------------------ the fields

#[test]
fn the_game_language_becomes_a_code() {
    assert_eq!(game_code(Some("german_(germany)")), "de");
    assert_eq!(game_code(Some("English")), "en");
    assert_eq!(game_code(Some("chinese_(simplified)")), "zh");
    assert_eq!(game_code(Some("klingon")), "xx");
    assert_eq!(game_code(None), "en");
    assert_eq!(game_code(Some("")), "en", "an empty entry is English, as `or 'english'` reads it");
}

#[test]
fn the_facts_come_from_the_settings() {
    let s = Setup::new("facts", &[], "5.0.0");
    let f = facts(s.paths(), "DE-de");
    assert_eq!((f.ui.as_str(), f.rc, f.overlay.as_str(), f.update), ("de", false, "immer", true));
    assert_eq!(
        f.mods,
        vec!["basetool", "bergbau", "bergung", "beschaffung", "handel", "schiffe", "statistiken", "werkstatt"]
    );
    assert_eq!(f.tiles_off, vec!["spielzeit"]);
    assert_eq!(f.os, if cfg!(windows) { "windows" } else { "linux" });
    std::fs::write(
        s.root.join("einstellungen.json"),
        "{\"vorabversionen\": true, \"overlay_modus\": \"popup\", \"update_automatisch\": false, \"ansicht\": \"karten\", \
         \"modul_schiffe\": false, \"uebersicht_aus\": [\"rechner\", \"funde\"]}",
    )
    .unwrap();
    let f = facts(s.paths(), "1x");
    assert_eq!((f.ui.as_str(), f.rc, f.overlay.as_str(), f.update), ("xx", true, "popup", false));
    assert!(!f.mods.contains(&"schiffe".to_string()), "a switched-off module is not named: {:?}", f.mods);
    assert_eq!(f.tiles_off, vec!["funde", "rechner"]);
    let sent = payload("5.0.0", &f, &Map::new());
    assert!(!sent.iter().any(|(k, _)| k == "view"), "the view of the main window is gone and not sent");
    std::fs::write(s.root.join("einstellungen.json"), "{\"overlay_modus\": \"gross\"}").unwrap();
    assert_eq!(facts(s.paths(), "en").overlay, "immer", "an unknown mode goes out as the default");
}

#[test]
fn the_report_is_written_as_python_writes_it() {
    let counts =
        obj("{\"pages\": {\"liste\": 2, \"hangar\": 1}, \"entry\": {\"liste\": {\"start\": 1, \"seitenleiste\": 1}}, \
         \"clicks\": {\"liste\": {\"10\": 1, \"2\": 1}}, \"misses\": {}, \"actions\": {\"lager_sync\": 3}}");
    let text = payload_text(&payload("5.0.0", &plain_facts(), &counts));
    assert_eq!(
        text,
        "{\"v\": \"5.0.0\", \"os\": \"windows\", \"ui\": \"de\", \"game\": \"de\", \"rc\": false, \
         \"mods\": [\"basetool\", \"schiffe\"], \"overlay\": \"immer\", \"autostart\": true, \"update\": true, \
         \"tiles_off\": [\"spielzeit\"], \"alter\": 3, \"tr\": \"dymerz_de\", \"pages\": {\"hangar\": 1, \"liste\": 2}, \
         \"entry\": {\"liste\": {\"seitenleiste\": 1, \"start\": 1}}, \"clicks\": {\"liste\": {\"2\": 1, \"10\": 1}}, \
         \"misses\": {}, \"actions\": {\"lager_sync\": 3}}"
    );
    let mut odd = String::new();
    encode(&mut odd, &Value::str("ä\u{7f}😀\n"), (", ", ": "), true);
    assert_eq!(odd, "\"\\u00e4\\u007f\\ud83d\\ude00\\n\"", "beyond ASCII as json.dumps escapes it");
}

#[test]
fn the_report_holds_no_more_than_the_known_fields() {
    let map = payload("5.0.0", &plain_facts(), &Map::new());
    let keys: Vec<&str> = map.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        keys,
        vec![
            "v",
            "os",
            "ui",
            "game",
            "rc",
            "mods",
            "overlay",
            "autostart",
            "update",
            "tiles_off",
            "alter",
            "tr",
            "pages",
            "entry",
            "clicks",
            "misses",
            "actions"
        ]
    );
    assert!(check(&payload_text(&map), &worker_lists()).is_ok());
}

#[test]
fn the_largest_report_fits_and_is_taken() {
    let mut counts = empty();
    for page in PAGES {
        add(block_mut(&mut counts, "pages"), page, 50_000);
        for route in ROUTES {
            add(block_mut(block_mut(&mut counts, "entry"), page), route, 50_000);
        }
        for step in 0..=MAX_CLICKS {
            add(block_mut(block_mut(&mut counts, "clicks"), page), &step.to_string(), 50_000);
        }
    }
    for (i, page) in PAGES.iter().enumerate().take(40) {
        add(block_mut(&mut counts, "misses"), &format!("{page}>{}", PAGES[i + 1]), 50_000 + i as i64);
    }
    for action in ACTIONS {
        add(block_mut(&mut counts, "actions"), action, 50_000);
    }
    for event in EVENTS {
        add(block_mut(&mut counts, "funktionen"), event, 50_000);
    }
    for step in WINDOW_STEPS {
        add(block_mut(&mut counts, "fenster"), step, 50_000);
    }
    let mut facts = plain_facts();
    facts.tiles_off = crate::overview::TILES.iter().map(|(id, _)| id.to_string()).collect();
    let mut report = payload("123.456.789-rc9999", &facts, &counts);
    let steps: Vec<String> = SETUP_STEPS.iter().map(|s| s.to_string()).collect();
    report.extend(new_fields(Some(1000), &steps, &counts));
    let text = payload_text(&report);
    assert!(text.len() <= MAX_BYTES, "{} bytes", text.len());
    assert_eq!(check(&text, &worker_lists()), Ok(()));
    let sent = jsonio::loads(&text).unwrap();
    assert_eq!(sent.get("misses").and_then(Value::as_object).map(Vec::len), Some(MAX_MISS_PAIRS));
    assert_eq!(sent.get("pages").and_then(|p| p.get("liste")), Some(&Value::int(MAX_COUNT)));
}

// ------------------------------------------------------------ counting

#[test]
fn a_way_through_the_window_is_counted_as_4_12_counts_it() {
    let s = Setup::new("way", &[], "5.0.0");
    let u = &s.usage;
    u.window_opened();
    u.page_opened("uebersicht", Some("start"), Some(0.0));
    u.group_toggled();
    u.page_opened("verkauf", Some("seitenleiste"), Some(10.0));
    u.page_opened("routen", Some("seitenleiste"), Some(11.0));
    u.page_opened("laeden", Some("seitenleiste"), Some(12.0));
    u.page_opened("laeden", Some("sprung"), Some(13.0));
    u.page_opened("geheim", Some("sprung"), Some(14.0));
    u.page_opened("liste", None, Some(15.0));
    u.page_opened("liste", Some("maus"), Some(16.0));
    u.window_closed(Some(30.0));
    let stored = u.stored();
    assert_eq!(
        file_text(&stored),
        "{\"pages\":{\"uebersicht\":1,\"verkauf\":1,\"routen\":1,\"laeden\":1},\
         \"entry\":{\"uebersicht\":{\"start\":1},\"verkauf\":{\"seitenleiste\":1},\"routen\":{\"seitenleiste\":1},\
         \"laeden\":{\"seitenleiste\":1}},\"clicks\":{\"uebersicht\":{\"0\":1},\"laeden\":{\"4\":1}},\
         \"misses\":{\"verkauf>laeden\":1,\"routen>laeden\":1},\"actions\":{},\"fenster\":{\"unter_1\":1}}"
    );
    assert_eq!(s.file_text().as_deref(), Some(file_text(&stored).as_str()), "the file holds the same, compact");
}

/// The handle search is a page of the side bar and is counted like the others, also under its old name
/// "Beziehungen".
#[test]
fn the_handle_search_is_counted_as_a_page() {
    let s = Setup::new("handle-page", &[], "5.1.4");
    let u = &s.usage;
    u.window_opened();
    u.page_opened("handlesuche", Some("seitenleiste"), Some(0.0));
    u.page_opened("liste", Some("sprung"), Some(5.0));
    u.window_closed(Some(10.0));
    let stored = u.stored();
    assert_eq!(block(&stored, "pages"), &obj("{\"handlesuche\": 1, \"liste\": 1}"));
    assert_eq!(block(block(&stored, "entry"), "handlesuche"), &obj("{\"seitenleiste\": 1}"));
}

#[test]
fn the_search_counts_as_a_way_and_as_two_counts_and_an_unknown_one_not() {
    let s = Setup::new("suche", &[], "5.0.0");
    let u = &s.usage;
    u.window_opened();
    u.action("suche_benutzt");
    u.action("suche_ohne_treffer");
    u.action("suche_benutzt");
    u.action("suche_irgendwas");
    u.page_opened("laeden", Some("suche"), Some(1.0));
    u.page_opened("verkauf", Some("suchfeld"), Some(2.0));
    u.window_closed(Some(5.0));
    let stored = u.stored();
    assert_eq!(block(&stored, "actions").clone(), obj("{\"suche_benutzt\": 2, \"suche_ohne_treffer\": 1}"));
    assert_eq!(block(&stored, "entry").clone(), obj("{\"laeden\": {\"suche\": 1}}"), "an unknown way counts nothing");
}

#[test]
fn a_group_toggle_and_ten_clicks_and_more_count_on_the_way() {
    let s = Setup::new("clicks", &[], "5.0.0");
    let u = &s.usage;
    u.window_opened();
    u.group_toggled();
    u.group_toggled();
    u.page_opened("liste", Some("seitenleiste"), Some(0.0));
    for _ in 0..12 {
        u.group_toggled();
    }
    u.page_opened("hangar", Some("karte"), Some(5.0));
    u.window_closed(Some(10.0));
    let clicks = block(&u.stored(), "clicks").clone();
    assert_eq!(clicks, obj("{\"liste\": {\"3\": 1}, \"hangar\": {\"10\": 1}}"));
}

#[test]
fn misses_without_a_target_fall_away_and_only_five_are_remembered() {
    let s = Setup::new("misses", &[], "5.0.0");
    let u = &s.usage;
    u.window_opened();
    let quick = ["liste", "fortschritt", "auftragslog", "hangar", "wunschliste", "asop", "meinlager"];
    for (i, page) in quick.iter().enumerate() {
        u.page_opened(page, Some("seitenleiste"), Some(i as f64));
    }
    u.page_opened("laeden", Some("seitenleiste"), Some(7.0));
    u.page_opened("verkauf", Some("seitenleiste"), Some(20.0));
    u.window_closed(Some(21.0));
    let misses: Vec<String> = block(&u.stored(), "misses").iter().map(|(k, _)| k.clone()).collect();
    assert_eq!(
        misses,
        vec!["auftragslog>laeden", "hangar>laeden", "wunschliste>laeden", "asop>laeden", "meinlager>laeden"]
    );
    assert!(!block(&u.stored(), "clicks").iter().any(|(k, _)| k == "verkauf"), "verkauf was left within 3 s");
}

#[test]
fn a_page_left_before_three_seconds_is_a_miss_and_one_left_at_three_a_target() {
    let s = Setup::new("threshold", &[], "5.0.0");
    let u = &s.usage;
    u.window_opened();
    u.page_opened("liste", Some("seitenleiste"), Some(0.1));
    u.page_opened("hangar", Some("seitenleiste"), Some(3.0));
    u.page_opened("laeden", Some("seitenleiste"), Some(6.0));
    u.window_closed(Some(100.0));
    let stored = u.stored();
    assert_eq!(file_text(block(&stored, "misses")), "{\"liste>hangar\":1}", "2.9 s is a miss");
    assert_eq!(file_text(block(&stored, "clicks")), "{\"hangar\":{\"2\":1},\"laeden\":{\"1\":1}}", "3.0 s is a target");
}

#[test]
fn an_action_counts_how_often_only() {
    let s = Setup::new("action", &[], "5.0.0");
    s.usage.action("lager_hand");
    s.usage.action("lager_hand");
    s.usage.action("galerie_offen");
    s.usage.action("lager_geheim");
    assert_eq!(block(&s.usage.stored(), "actions").clone(), obj("{\"lager_hand\": 2, \"galerie_offen\": 1}"));
}

#[test]
fn without_network_nothing_is_counted_and_old_counters_go() {
    let s = Setup::new("off", &[("VERSEKIT_NO_NET", "1")], "5.0.0");
    std::fs::write(s.file(), "{\"pages\":{\"liste\":4}}").unwrap();
    s.usage.window_opened();
    assert!(s.file_text().is_none(), "a counter file of before is dropped");
    s.usage.page_opened("liste", Some("seitenleiste"), Some(0.0));
    s.usage.action("lager_hand");
    assert!(s.file_text().is_none());
    assert!(FIELDS.iter().all(|f| block(&s.usage.stored(), f).is_empty()));
    // Dropped once, not on every change of page.
    std::fs::write(s.file(), "{}").unwrap();
    s.usage.action("lager_hand");
    assert_eq!(s.file_text().as_deref(), Some("{}"));
    let dev = Setup::new("dev", &[], "5.0.0-dev");
    dev.usage.action("lager_hand");
    assert!(dev.file_text().is_none(), "a build of the source counts nothing");
}

#[test]
fn old_page_names_count_on_their_new_page() {
    let state = clean(&Value::Object(obj(
        "{\"pages\": {\"lager\": 2, \"handelslager\": 1, \"meinlager\": 1, \"Liste\": 4, \"liste\": true, \"hangar\": 1.0}, \
          \"entry\": {\"lager\": {\"sprung\": 1}, \"meinlager\": {\"sprung\": 2, \"maus\": 1}}, \
          \"clicks\": {\"handelslager\": {\"3\": 1, \"03\": 1, \"11\": 1}}, \
          \"misses\": {\"lager>meinlager\": 5, \"liste>lager\": 1, \"a>b>c\": 1}, \
          \"actions\": {\"lager_scan\": 1, \"weg\": 1}, \"extra\": {\"x\": 1}}",
    )));
    assert_eq!(
        file_text(&state),
        "{\"pages\":{\"meinlager\":4},\"entry\":{\"meinlager\":{\"sprung\":3}},\"clicks\":{\"meinlager\":{\"3\":1}},\
         \"misses\":{\"liste>meinlager\":1},\"actions\":{\"lager_scan\":1}}"
    );
}

#[test]
fn the_counts_of_the_former_evaluation_page_go_to_the_statistics_overview() {
    let state = clean(&Value::Object(obj("{\"pages\": {\"statistik_auswertung\": 3, \"statistik\": 2}, \
          \"entry\": {\"statistik_auswertung\": {\"sprung\": 1}, \"statistik\": {\"sprung\": 2, \"karte\": 1}}, \
          \"clicks\": {\"statistik_auswertung\": {\"2\": 1}, \"statistik\": {\"2\": 4}}, \
          \"misses\": {\"statistik_auswertung>statistik\": 5, \"liste>statistik_auswertung\": 2}}")));
    assert_eq!(
        file_text(&state),
        "{\"pages\":{\"statistik\":5},\"entry\":{\"statistik\":{\"sprung\":3,\"karte\":1}},\
         \"clicks\":{\"statistik\":{\"2\":5}},\"misses\":{\"liste>statistik\":2},\"actions\":{}}"
    );
}

/// The shader cache is a card of the graphics page since 5.1.4: what older versions counted under `shader` goes to
/// `grafik`, added up, and the name stays a known page so that their reports are still taken.
#[test]
fn the_counts_of_the_former_shader_page_go_to_the_graphics_page() {
    assert!(PAGES.contains(&"shader") && PAGES.contains(&"grafik"));
    let state = clean(&Value::Object(obj("{\"pages\": {\"shader\": 3, \"grafik\": 2}, \
          \"entry\": {\"shader\": {\"karte\": 1}, \"grafik\": {\"seitenleiste\": 2}}, \
          \"clicks\": {\"shader\": {\"1\": 2}}, \
          \"misses\": {\"shader>grafik\": 4, \"liste>shader\": 1}}")));
    assert_eq!(
        file_text(&state),
        "{\"pages\":{\"grafik\":5},\"entry\":{\"grafik\":{\"karte\":1,\"seitenleiste\":2}},\
         \"clicks\":{\"grafik\":{\"1\":2}},\"misses\":{\"liste>grafik\":1},\"actions\":{}}"
    );
}

#[test]
fn outgoing_caps_sorts_and_keeps_the_most_frequent_misses() {
    let mut raw =
        obj("{\"pages\": {\"liste\": 12345, \"hangar\": 2}, \"clicks\": {\"liste\": {\"10\": 1, \"9\": 1, \"0\": 2}}}");
    let mut misses = Map::new();
    // (old names count as their new page: their pairs would add up with the pairs of that page)
    let current: Vec<&str> = PAGES.iter().copied().filter(|page| new_page(page) == *page).collect();
    for i in 0..25 {
        let page = current[i + 1];
        misses.push((format!("{page}>liste"), Value::int(if i < 3 { 1 } else { 5 })));
    }
    raw.push(("misses".into(), Value::Object(misses)));
    let out = outgoing(&Value::Object(raw));
    assert_eq!(file_text(block_ref(&out, "pages")), "{\"hangar\":2,\"liste\":9999}");
    assert_eq!(file_text(block_ref(&out, "clicks")), "{\"liste\":{\"0\":2,\"9\":1,\"10\":1}}");
    let kept = block_ref(&out, "misses");
    assert_eq!(kept.len(), MAX_MISS_PAIRS);
    assert!(kept.iter().all(|(_, n)| *n == Value::int(5)), "the rare pairs fall away first");
    let names: Vec<&String> = kept.iter().map(|(k, _)| k).collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted, "equal counts by name");
}

fn block_ref<'a>(map: &'a Map, field: &str) -> &'a Map {
    block(map, field)
}

#[test]
fn forget_takes_off_only_what_was_sent() {
    let s = Setup::new("forget", &[], "5.0.0");
    s.usage.action("lager_hand");
    s.usage.action("lager_sync");
    let sent = s.usage.stored();
    s.usage.action("lager_hand");
    s.usage.forget(&sent);
    assert_eq!(
        s.file_text().as_deref(),
        Some("{\"pages\":{},\"entry\":{},\"clicks\":{},\"misses\":{},\"actions\":{\"lager_hand\":1}}")
    );
    let rest = s.usage.stored();
    s.usage.forget(&rest);
    assert!(s.file_text().is_none(), "all sent: the file goes");
}

// ------------------------------------------------------------ sending

fn send_setup(name: &str, receiver: &Receiver, version: &str, extra: &[(&str, &str)]) -> Setup {
    let mut vars = vec![(ENV_TARGET, receiver.address.as_str())];
    vars.extend_from_slice(extra);
    Setup::new(name, &vars, version)
}

#[test]
fn once_a_day_the_report_goes_out_and_the_counters_are_emptied() {
    let receiver = Receiver::start(None);
    let s = send_setup("send", &receiver, "5.0.0", &[]);
    s.usage.window_opened();
    s.usage.page_opened("uebersicht", Some("start"), Some(0.0));
    s.usage.window_closed(Some(10.0));
    s.usage.action("galerie_offen");
    let t = transport();
    assert_eq!(send_if_due(&t, &s.usage, &plain_facts(), "2026-10-23"), Sent::Sent);
    let seen = receiver.seen();
    assert_eq!(seen.len(), 1);
    let one = &seen[0];
    assert_eq!((one.method.as_str(), one.path.as_str(), one.status), ("POST", "/ping", 204));
    let header = |name: &str| one.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str());
    assert_eq!(header("content-type"), Some("application/json"));
    assert_eq!(header("user-agent"), Some("VerseKit/5.0.0"));
    assert_eq!(
        one.body,
        "{\"v\": \"5.0.0\", \"os\": \"windows\", \"ui\": \"de\", \"game\": \"de\", \"rc\": false, \
         \"mods\": [\"basetool\", \"schiffe\"], \"overlay\": \"immer\", \"autostart\": true, \"update\": true, \
         \"tiles_off\": [\"spielzeit\"], \"alter\": 3, \"tr\": \"dymerz_de\", \"pages\": {\"uebersicht\": 1}, \
         \"entry\": {\"uebersicht\": {\"start\": 1}}, \"clicks\": {\"uebersicht\": {\"0\": 1}}, \"misses\": {}, \
         \"actions\": {\"galerie_offen\": 1}, \"funktionen\": {}, \"einrichtung\": [], \"fenster\": {\"unter_1\": 1}}",
        "the first report names no pause"
    );
    assert_eq!(s.paths().setting(LAST_SETTING).as_deref(), Some("2026-10-23"));
    assert!(s.file_text().is_none(), "the counters went out and are gone");
    assert_eq!(send_if_due(&t, &s.usage, &plain_facts(), "2026-10-23"), Sent::Already);
    assert_eq!(receiver.seen().len(), 1, "once a day");
    assert_eq!(send_if_due(&t, &s.usage, &plain_facts(), "2026-10-24"), Sent::Sent);
    assert_eq!(receiver.seen().len(), 2);
    let next = jsonio::loads(&receiver.seen()[1].body).unwrap();
    assert_eq!(next.get("pause"), Some(&Value::int(1)), "one day since the last report that arrived");
}

/// The four fields of 5.9: events and window steps counted and taken off after the report, the pause since the
/// last report that arrived (cut at `MAX_PAUSE`), the setup steps as a state that stays.
#[test]
fn the_fields_of_5_9_go_out_and_are_taken() {
    let receiver = Receiver::start(None);
    let s = send_setup("neu59", &receiver, "5.9.0", &[]);
    let u = &s.usage;
    u.event("bauplan_erkannt");
    u.event("bauplan_erkannt");
    u.event("overlay_gezeigt");
    u.event("geheim");
    u.window_opened();
    u.window_closed(Some(1.0e6));
    u.setup_reached("spiel_gelesen");
    u.setup_reached("erste_erkennung");
    u.setup_reached("spiel_gelesen");
    u.setup_reached("irgendwas");
    assert!(s.paths().set_setting(LAST_SETTING, Value::str("2026-01-01")));
    assert_eq!(send_if_due(&transport(), u, &plain_facts(), "2026-10-23"), Sent::Sent);
    let seen = receiver.seen();
    assert_eq!(seen[0].status, 204, "{}", seen[0].body);
    let sent = jsonio::loads(&seen[0].body).unwrap();
    assert_eq!(sent.get("pause"), Some(&Value::int(MAX_PAUSE)), "a long pause goes out as the bound");
    assert_eq!(
        sent.get("funktionen"),
        Some(&Value::Object(obj("{\"bauplan_erkannt\": 2, \"overlay_gezeigt\": 1}"))),
        "an unknown event counts nothing"
    );
    assert_eq!(
        sent.get("einrichtung"),
        Some(&Value::Array(vec![Value::str("spiel_gelesen"), Value::str("erste_erkennung")]))
    );
    assert_eq!(sent.get("fenster"), Some(&Value::Object(obj("{\"ueber_60\": 1}"))));
    assert!(s.file_text().is_none(), "what was sent is taken off");
    assert_eq!(setup_steps(s.paths()), ["spiel_gelesen", "erste_erkennung"], "the steps are a state and stay");
    // An installation of before 5.9 that finds its game folder has reached the first step without noting it.
    std::fs::create_dir_all(s.root.join("kein-spiel")).unwrap();
    std::fs::write(s.root.join("kein-spiel").join("Game.log"), "").unwrap();
    assert_eq!(setup_steps(s.paths()), ["spielordner", "spiel_gelesen", "erste_erkennung"]);
    for (seconds, step) in [
        (0.0, "unter_1"),
        (59.9, "unter_1"),
        (60.0, "1_5"),
        (299.0, "1_5"),
        (300.0, "5_15"),
        (900.0, "15_60"),
        (3599.0, "15_60"),
        (3600.0, "ueber_60"),
    ] {
        assert_eq!(window_step(seconds), step, "{seconds} s");
    }
    assert_eq!(pause(s.paths(), "2026-10-24"), Some(1));
    assert_eq!(pause(s.paths(), "2030-01-01"), Some(MAX_PAUSE), "cut at the bound already here");
    assert_eq!(pause(s.paths(), "2026-10-20"), Some(0), "a clock that went back counts 0");
}

/// A receiver of before 5.9 refuses the new fields with 400: the same report goes out once more without them, is
/// taken, and what the new fields counted waits for the next report.
#[test]
fn an_old_receiver_gets_the_report_without_the_new_fields() {
    let receiver = Receiver::old();
    let s = send_setup("alter-empfaenger", &receiver, "5.9.0", &[]);
    s.usage.action("galerie_offen");
    s.usage.event("auftrag_erkannt");
    assert_eq!(send_if_due(&transport(), &s.usage, &plain_facts(), "2026-10-23"), Sent::Sent);
    let seen = receiver.seen();
    assert_eq!(seen.iter().map(|one| one.status).collect::<Vec<_>>(), [400, 204], "refused once, then taken");
    assert!(seen[0].body.contains("\"funktionen\""));
    assert!(seen[1].body.contains("\"galerie_offen\"") && !seen[1].body.contains("\"funktionen\""), "{}", seen[1].body);
    assert_eq!(s.paths().setting(LAST_SETTING).as_deref(), Some("2026-10-23"));
    assert_eq!(
        s.file_text().as_deref(),
        Some(
            "{\"pages\":{},\"entry\":{},\"clicks\":{},\"misses\":{},\"actions\":{},\
             \"funktionen\":{\"auftrag_erkannt\":1}}"
        ),
        "the event waits for the next report"
    );
}

/// The main window and the overlay are two processes on one counter file: each builds on what the other wrote.
#[test]
fn two_processes_count_into_one_file() {
    let s = Setup::new("zwei-prozesse", &[], "5.9.0");
    let other = PageUsage::new(Paths::new(s.paths().host.clone()), "5.9.0");
    s.usage.action("galerie_offen");
    other.event("signatur_gelesen");
    s.usage.action("galerie_offen");
    let stored = other.stored();
    assert_eq!(block(&stored, "actions"), &obj("{\"galerie_offen\": 2}"));
    assert_eq!(block(&stored, "funktionen"), &obj("{\"signatur_gelesen\": 1}"));
}

/// A counter file that is no JSON is broken for good: counting starts anew instead of standing still (a file that
/// is there but cannot be read just now counts nothing in that step, see `refresh`).
#[test]
fn a_broken_counter_file_does_not_stop_the_counting() {
    let s = Setup::new("kaputt", &[], "5.9.0");
    std::fs::write(s.file(), "kaputt").unwrap();
    s.usage.event("signatur_gelesen");
    assert_eq!(block(&s.usage.stored(), "funktionen"), &obj("{\"signatur_gelesen\": 1}"));
}

#[test]
fn a_refused_report_keeps_the_counters_and_the_day_open() {
    for status in [500, 400, 429] {
        let receiver = Receiver::start(Some(status));
        let s = send_setup(&format!("refused{status}"), &receiver, "5.0.0", &[]);
        s.usage.action("lager_hand");
        let before = s.file_text();
        assert_eq!(send_if_due(&transport(), &s.usage, &plain_facts(), "2026-10-23"), Sent::Failed);
        // A 400 may be a receiver of before 5.9: the report without the new fields is tried once more.
        assert_eq!(receiver.seen().len(), if status == 400 { 2 } else { 1 });
        assert_eq!(s.paths().setting(LAST_SETTING), None);
        assert_eq!(s.file_text(), before);
        assert_eq!(wait_after(Sent::Failed), RETRY_AFTER);
    }
    let receiver = Receiver::start(Some(200));
    let s = send_setup("ok200", &receiver, "5.0.0", &[]);
    assert_eq!(send_if_due(&transport(), &s.usage, &plain_facts(), "2026-10-23"), Sent::Sent, "200 counts as taken");
    assert_eq!(wait_after(Sent::Sent), CHECK_EVERY);
}

#[test]
fn no_net_a_switched_off_target_and_a_source_build_send_nothing() {
    let receiver = Receiver::start(None);
    let t = transport();
    let off = send_setup("nonet", &receiver, "5.0.0", &[("VERSEKIT_NO_NET", "1")]);
    assert_eq!(send_if_due(&t, &off.usage, &plain_facts(), "2026-10-23"), Sent::Off);
    let dev = send_setup("srcbuild", &receiver, "5.0.0-dev", &[]);
    assert_eq!(send_if_due(&t, &dev.usage, &plain_facts(), "2026-10-23"), Sent::Version);
    let aus = Setup::new("aus", &[(ENV_TARGET, "aus")], "5.0.0");
    assert_eq!(send_if_due(&t, &aus.usage, &plain_facts(), "2026-10-23"), Sent::Off);
    assert!(receiver.seen().is_empty(), "nothing reached the receiver");
    assert_eq!(dev.paths().setting(LAST_SETTING), None);
}

/// The switch `nutzung_melden` of 4.12: off sends nothing and counts nothing; on counts once the player agreed.
#[test]
fn the_switch_off_sends_no_ping_and_counts_nothing() {
    let receiver = Receiver::start(None);
    let t = transport();
    let s = send_setup("schalter", &receiver, "5.0.0", &[]);
    assert!(enabled(s.paths()), "on after the agreement");
    s.usage.window_opened();
    s.usage.page_opened("uebersicht", Some("start"), Some(0.0));
    assert!(s.file_text().is_some(), "counted while on");
    s.paths().set_setting(SETTING, Value::Bool(false));
    assert!(!enabled(s.paths()) && !s.usage.active());
    assert_eq!(send_if_due(&t, &s.usage, &plain_facts(), "2026-10-23"), Sent::Off);
    assert!(receiver.seen().is_empty(), "no ping went out");
    assert_eq!(s.paths().setting(LAST_SETTING), None, "the day stays open");
    s.usage.page_opened("liste", Some("seitenleiste"), Some(1.0));
    s.usage.action("galerie_offen");
    s.usage.event("bauplan_erkannt");
    s.usage.setup_reached("spiel_gelesen");
    assert!(s.file_text().is_none(), "the counters are gone and nothing new is counted");
    assert!(s.paths().settings_value(SETUP_SETTING).is_none(), "no setup step is noted while off");
    // On again: the report goes out.
    s.paths().set_setting(SETTING, Value::Bool(true));
    assert_eq!(send_if_due(&t, &s.usage, &plain_facts(), "2026-10-23"), Sent::Sent);
    assert_eq!(receiver.seen().len(), 1);
}

/// The question of 5.11: nothing goes out and nothing is counted before the answer, whatever the old settings say.
#[test]
fn nothing_is_sent_or_counted_before_the_player_agreed() {
    let receiver = Receiver::start(None);
    let t = transport();
    // A new installation: no setting at all.
    let fresh = Setup::undecided("zustimmung-neu", &[(ENV_TARGET, receiver.address.as_str())], "5.0.0");
    assert!(!enabled(fresh.paths()) && !fresh.usage.active() && needs_question(fresh.paths()));
    fresh.usage.window_opened();
    fresh.usage.page_opened("uebersicht", Some("start"), Some(0.0));
    fresh.usage.action("galerie_offen");
    assert!(fresh.file_text().is_none(), "nothing is counted");
    assert_eq!(send_if_due(&t, &fresh.usage, &plain_facts(), "2026-10-23"), Sent::Off);
    // An update of a player who had it on (the old switch says "on", nobody was asked): asked, not counted.
    let old = Setup::undecided("zustimmung-alt-an", &[(ENV_TARGET, receiver.address.as_str())], "5.0.0");
    assert!(old.paths().set_setting(SETTING, Value::Bool(true)));
    assert!(!enabled(old.paths()) && needs_question(old.paths()));
    assert_eq!(send_if_due(&t, &old.usage, &plain_facts(), "2026-10-23"), Sent::Off);
    // An update of a player who had it off: not asked, stays off.
    let off = Setup::undecided("zustimmung-alt-aus", &[(ENV_TARGET, receiver.address.as_str())], "5.0.0");
    assert!(off.paths().set_setting(SETTING, Value::Bool(false)));
    assert!(!enabled(off.paths()) && !needs_question(off.paths()));
    assert_eq!(send_if_due(&t, &off.usage, &plain_facts(), "2026-10-23"), Sent::Off);
    assert!(receiver.seen().is_empty(), "not a single ping before an answer");
    // The answer "yes" is kept, never asked again, and then the report goes out.
    assert!(answer(old.paths(), true));
    assert!(enabled(old.paths()) && !needs_question(old.paths()));
    assert_eq!(send_if_due(&t, &old.usage, &plain_facts(), "2026-10-23"), Sent::Sent);
    // The answer "no" is kept, never asked again, and nothing goes out.
    assert!(answer(fresh.paths(), false));
    assert!(!enabled(fresh.paths()) && !needs_question(fresh.paths()));
    assert_eq!(send_if_due(&t, &fresh.usage, &plain_facts(), "2026-10-23"), Sent::Off);
    assert_eq!(receiver.seen().len(), 1, "only the one who agreed");
    // Only half an agreement is none: the switch alone (as 5.10 left it) or the mark alone.
    assert!(off.paths().set_setting(SETTING, Value::Bool(true)));
    assert!(!enabled(off.paths()));
    assert!(off.paths().set_setting(SETTING, Value::Bool(false)));
    assert!(off.paths().set_setting(ASKED_SETTING, Value::Bool(true)));
    assert!(!enabled(off.paths()));
}

#[test]
fn a_settings_file_that_refuses_the_day_sends_no_second_report() {
    let receiver = Receiver::start(None);
    let s = send_setup("refuses", &receiver, "5.0.0", &[]);
    // The settings file cannot be written (read-only): the day stays in memory.
    let file = s.root.join("einstellungen.json");
    let mut permissions = std::fs::metadata(&file).expect("the agreement wrote the settings").permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&file, permissions).unwrap();
    let t = transport();
    assert_eq!(send_if_due(&t, &s.usage, &plain_facts(), "2026-10-23"), Sent::Sent);
    assert_eq!(send_if_due(&t, &s.usage, &plain_facts(), "2026-10-23"), Sent::Already);
    assert_eq!(receiver.seen().len(), 1, "once a day, also then");
}

#[test]
fn the_made_up_receiver_reads_the_version_as_the_worker_does() {
    for good in ["5.0.0", "5.0.0-rc1", "123.456.789-rc9999"] {
        assert!(worker_version(good), "{good}");
    }
    for bad in ["5.0.0-dev", "5.0", "5.0.0-rc", "5.0.0-rc12345", "1234.0.0", "", "5.0.0.1"] {
        assert!(!worker_version(bad), "{bad}");
    }
}

#[test]
fn a_report_of_a_release_candidate_is_taken() {
    let receiver = Receiver::start(None);
    let s = send_setup("rc", &receiver, "5.0.0-rc2", &[]);
    let mut f = plain_facts();
    f.rc = true;
    f.os = "linux";
    assert_eq!(send_if_due(&transport(), &s.usage, &f, "2026-10-23"), Sent::Sent);
    assert_eq!(receiver.seen()[0].status, 204);
}

/// Takes every request as the receiver would (204) and keeps its address; nothing leaves the process.
#[derive(Default)]
struct Recorder(Mutex<Vec<String>>);

impl Transport for Recorder {
    fn send(&self, request: &Request) -> Result<crate::basetool::http::Response, crate::basetool::error::ApiError> {
        self.0.lock().unwrap().push(request.url.clone());
        Ok(crate::basetool::http::Response { status: 204, ..Default::default() })
    }
}

/// A copy of the data as `--daten` makes it, with `vars` on its host.
fn copy_usage(name: &str, vars: &[(&str, &str)]) -> (PageUsage, std::path::PathBuf) {
    let root = crate::testdir::fresh(&format!("nutzung-kopie-{name}"));
    std::fs::create_dir_all(root.join(crate::paths::COPY_DATA_FOLDER)).unwrap();
    let text = root.to_string_lossy().into_owned();
    let paths = Paths::for_copy(Host::new(Flavor::native(), vars, &text), &text).expect("a copy");
    assert!(answer(&paths, true), "the copy agreed, so that only its target holds it back");
    (PageUsage::new(paths, "5.0.0"), root)
}

#[test]
fn a_copy_of_the_data_never_reports_to_a_receiver_elsewhere() {
    // A receiver that is not on this computer stands for the real one; the recorder keeps it from the net.
    let elsewhere = "https://nutzung.beispiel.invalid/ping";
    let recorder = Recorder::default();
    let (copy, root) = copy_usage("fremd", &[(ENV_TARGET, elsewhere)]);
    assert!(!copy.active(), "a copy counts nothing for a report elsewhere");
    assert_eq!(send_if_due(&recorder, &copy, &plain_facts(), "2026-10-23"), Sent::Off);
    assert!(recorder.0.lock().unwrap().is_empty(), "nothing went out from the copy");
    assert_eq!(copy.paths.setting(LAST_SETTING), None);
    let _ = std::fs::remove_dir_all(root);
    // Counter-check: the player's own data report to the same receiver, and a copy to one on this computer.
    let own = Setup::new("eigen-fremd", &[(ENV_TARGET, elsewhere)], "5.0.0");
    assert!(own.usage.active());
    assert_eq!(send_if_due(&recorder, &own.usage, &plain_facts(), "2026-10-23"), Sent::Sent);
    let (local, root) = copy_usage("lokal", &[(ENV_TARGET, "http://127.0.0.1:9/ping")]);
    assert!(local.active());
    assert_eq!(send_if_due(&recorder, &local, &plain_facts(), "2026-10-23"), Sent::Sent);
    assert_eq!(*recorder.0.lock().unwrap(), [elsewhere, "http://127.0.0.1:9/ping"]);
    let _ = std::fs::remove_dir_all(root);
}

// ------------------------------------------------------------ the age of the installation

fn noon_of(day: &str) -> std::time::SystemTime {
    std::time::UNIX_EPOCH + Duration::from_secs((days_of(day).unwrap() * 86_400 + 43_200) as u64)
}

#[test]
fn a_date_is_read_and_written_back_the_same() {
    assert_eq!(days_of("1970-01-01"), Some(0));
    assert_eq!(days_of("2000-03-01"), Some(11_017));
    for day in ["2026-02-28", "2026-03-01", "2024-02-29", "2026-11-06"] {
        assert_eq!(day_text(days_of(day).unwrap()), day);
    }
    for odd in ["", "gestern", "2026-13-01", "2026-00-10", "2026-10-32", "20261020", "2026-1-5", "2026-10-20 12:00"] {
        assert_eq!(days_of(odd), None, "{odd:?}");
    }
}

#[test]
fn the_age_counts_whole_days_since_the_installation_and_stops_at_60() {
    let s = Setup::new("alter-zaehlt", &[], "5.1.4");
    assert!(s.paths().set_setting(INSTALLED_SETTING, Value::str("2026-10-20")));
    for (today, days) in [
        ("2026-10-20", 0),
        ("2026-10-21", 1),
        ("2026-11-06", 17),
        ("2026-11-19", 30),
        ("2026-11-20", 31),
        ("2026-12-18", 59),
        ("2026-12-19", 60),
        ("2026-12-20", 60),
        ("2027-06-01", 60),
        ("2026-10-01", 0),
    ] {
        assert_eq!(age(s.paths(), noon_of(today)), days, "on {today}");
    }
    assert_eq!(MAX_AGE, 60);
    // The receiver takes the same upper bound.
    let worker = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/nutzung-worker/worker.js"),
    )
    .unwrap();
    let at = worker.find("export const MAX_AGE = ").expect("MAX_AGE in the receiver") + "export const MAX_AGE = ".len();
    let digits: String = worker[at..].chars().take_while(char::is_ascii_digit).collect();
    assert_eq!(digits.parse::<i64>().unwrap(), MAX_AGE);
}

#[test]
fn an_installation_without_a_date_gets_the_oldest_one_its_folder_proves_and_a_new_one_gets_today() {
    let s = Setup::new("alter-bestand", &[], "5.1.4");
    let now = std::time::SystemTime::now();
    // A file that is twenty days old stands for an installation that exists for a while.
    let old = s.root.join("rohstoffe.json");
    std::fs::write(&old, "{}").unwrap();
    let back = now - Duration::from_secs(20 * 86_400);
    std::fs::File::options().write(true).open(&old).unwrap().set_modified(back).unwrap();
    assert_eq!(s.paths().setting(INSTALLED_SETTING), None);
    assert_eq!(age(s.paths(), now), 20);
    assert_eq!(s.paths().setting(INSTALLED_SETTING), None, "asking stores nothing");
    remember_install(s.paths(), now);
    let kept = s.paths().setting(INSTALLED_SETTING).expect("a date is kept now");
    assert_eq!(kept, day_text(days_at(now) - 20));
    // The date stays: the age grows with the days and the date is not worked out again.
    std::fs::remove_file(&old).unwrap();
    assert_eq!(age(s.paths(), now + Duration::from_secs(5 * 86_400)), 25);
    remember_install(s.paths(), now + Duration::from_secs(9 * 86_400));
    assert_eq!(s.paths().setting(INSTALLED_SETTING), Some(kept));
    // A folder with nothing older than today starts at 0.
    let fresh = Setup::new("alter-neu", &[], "5.1.4");
    remember_install(fresh.paths(), now);
    assert_eq!(fresh.paths().setting(INSTALLED_SETTING), Some(day_text(days_at(now))));
    assert_eq!(age(fresh.paths(), now), 0);
    // A date that cannot be read counts as none.
    assert!(fresh.paths().set_setting(INSTALLED_SETTING, Value::str("gestern")));
    remember_install(fresh.paths(), now);
    assert_eq!(fresh.paths().setting(INSTALLED_SETTING), Some(day_text(days_at(now))));
}

#[test]
fn the_report_names_the_days_and_never_the_date() {
    let receiver = Receiver::start(None);
    let s = send_setup("alter-sendet", &receiver, "5.1.4", &[]);
    let today = today_utc(std::time::SystemTime::now());
    let installed = day_text(days_of(&today).unwrap() - 12);
    assert!(s.paths().set_setting(INSTALLED_SETTING, Value::str(&installed)));
    let f = facts(s.paths(), "de");
    assert_eq!(f.age, Some(12));
    assert_eq!(send_if_due(&transport(), &s.usage, &f, &today), Sent::Sent);
    let body = receiver.seen()[0].body.clone();
    let sent = jsonio::loads(&body).unwrap();
    assert_eq!(sent.get("alter"), Some(&Value::int(12)));
    assert!(!body.contains(&installed), "the day of the installation does not go out: {body}");
    assert!(!body.contains("installiert"), "{body}");
    assert_eq!(check(&body, &worker_lists()), Ok(()));
    // Older than the bound goes out as the bound.
    let old = send_setup("alter-alt", &receiver, "5.1.4", &[]);
    let long_ago = day_text(days_of(&today).unwrap() - 400);
    assert!(old.paths().set_setting(INSTALLED_SETTING, Value::str(&long_ago)));
    let f = facts(old.paths(), "de");
    assert_eq!(send_if_due(&transport(), &old.usage, &f, &today), Sent::Sent);
    let body = receiver.seen()[1].body.clone();
    assert_eq!(jsonio::loads(&body).unwrap().get("alter"), Some(&Value::int(60)));
    assert!(!body.contains(&long_ago), "{body}");
    assert_eq!(check(&body, &worker_lists()), Ok(()));
}

#[test]
fn the_date_is_kept_only_where_a_report_goes_out() {
    let receiver = Receiver::start(None);
    let t = transport();
    let off = send_setup("alter-aus", &receiver, "5.1.4", &[("VERSEKIT_NO_NET", "1")]);
    assert_eq!(send_if_due(&t, &off.usage, &plain_facts(), "2026-10-23"), Sent::Off);
    assert_eq!(off.paths().setting(INSTALLED_SETTING), None, "nothing is kept where nothing is sent");
    let dev = send_setup("alter-quelle", &receiver, "5.1.4-dev", &[]);
    assert_eq!(send_if_due(&t, &dev.usage, &plain_facts(), "2026-10-23"), Sent::Version);
    assert_eq!(dev.paths().setting(INSTALLED_SETTING), None);
    let on = send_setup("alter-an", &receiver, "5.1.4", &[]);
    assert_eq!(send_if_due(&t, &on.usage, &plain_facts(), "2026-10-23"), Sent::Sent);
    assert!(on.paths().setting(INSTALLED_SETTING).is_some(), "the date is kept with the first report");
}

#[test]
fn the_report_says_which_plugins_were_connected_and_the_version_of_the_stream_deck_plugin_and_nothing_else() {
    let seen = |sd: bool, version: Option<&str>, tp: bool| PluginsSeen {
        stream_deck: sd,
        stream_deck_version: version.map(String::from),
        touch_portal: tp,
    };
    fn keys(m: &Map) -> Vec<&str> {
        m.iter().map(|(k, _)| k.as_str()).collect()
    }
    let early = Duration::from_secs(5);
    let late = PLUGIN_SETTLE;
    // Early and nobody asked yet: unknown, nothing is said (not "no").
    assert!(plugin_fields(&seen(false, None, false), early).is_empty());
    // Early, but one asked: that one is yes; the other stays unknown.
    assert_eq!(keys(&plugin_fields(&seen(true, Some("5.11.0.100"), false), early)), ["sd_verbunden", "sd_version"]);
    assert_eq!(keys(&plugin_fields(&seen(false, None, true), early)), ["tp_verbunden"]);
    // Settled and nobody asked: no, twice; no version where the plugin was not there.
    let none = plugin_fields(&seen(false, Some("5.11.0.100"), false), late);
    assert_eq!(keys(&none), ["sd_verbunden", "tp_verbunden"]);
    assert!(none.iter().all(|(_, v)| *v == Value::Bool(false)));
    // The version only with the connection, and only these three fields ever.
    let both = plugin_fields(&seen(true, Some("5.11.0.100"), true), late);
    assert_eq!(keys(&both), ["sd_verbunden", "sd_version", "tp_verbunden"]);
    assert_eq!(both[1].1, Value::str("5.11.0.100"));
    // The receiver takes it all, a receiver of before the fields refuses it.
    let mut report = payload("5.11.0", &plain_facts(), &Map::new());
    report.extend(both);
    assert_eq!(check(&payload_text(&report), &worker_lists()), Ok(()));
    assert_eq!(check(&payload_text(&report), &worker_lists_before_plugins()).unwrap_err().1, "Felder");
    // A version the receiver would refuse is never kept, and a field of the wrong kind is refused.
    for bad in ["", "5.11", "5.11.0.1.2", "5.11.x", "5.1111.0", "5.11.0.123456", "5.11.0-rc1", "deck"] {
        assert!(!plugin_version_ok(bad), "{bad:?}");
    }
    assert!(plugin_version_ok("5.11.0") && plugin_version_ok("5.7.0.12345"));
    let text = |extra: &str| {
        payload_text(&{
            let mut r = payload("5.11.0", &plain_facts(), &Map::new());
            r.push((extra.split_once('=').unwrap().0.into(), jsonio::loads(extra.split_once('=').unwrap().1).unwrap()));
            r
        })
    };
    assert_eq!(check(&text("sd_verbunden=\"ja\""), &worker_lists()).unwrap_err().1, "sd_verbunden");
    assert_eq!(check(&text("sd_version=\"5.11\""), &worker_lists()).unwrap_err().1, "sd_version");
}

/// A wait is split so that what the plugins did is kept soon.
#[test]
fn a_long_wait_is_split_into_short_stretches() {
    let stretches: Vec<Duration> = naps(Duration::from_secs(150)).collect();
    assert_eq!(stretches, [KEEP_EVERY, KEEP_EVERY, Duration::from_secs(30)]);
    assert_eq!(naps(Duration::ZERO).count(), 0);
}

/// The report at the start says what an earlier run saw of the plugins, and a settled run corrects it.
#[test]
fn the_report_at_the_start_says_what_an_earlier_run_saw_of_the_plugins() {
    let s = send_setup("plugins-spaeter", &Receiver::start(None), "5.12.0", &[]);
    let paths = s.paths();
    let early = Duration::from_secs(1);
    let seen = |sd: bool, version: Option<&str>, tp: bool| PluginsSeen {
        stream_deck: sd,
        stream_deck_version: version.map(String::from),
        touch_portal: tp,
    };
    let nothing = seen(false, None, false);
    fn text(m: &Map) -> String {
        jsonio::dumps(&Value::Object(m.clone()), None, false)
    }
    // The first run ever: nothing is known.
    assert!(plugin_report(paths, &nothing, early).is_empty());
    // A run that asked: kept.
    let run = plugin_report(paths, &seen(true, Some("5.12.0.133"), false), PLUGIN_SETTLE);
    assert!(text(&run).contains("\"sd_verbunden\": true"), "{}", text(&run));
    // The next run reports before the plugin asked: what the earlier one saw.
    let start = plugin_report(paths, &nothing, early);
    assert_eq!(text(&start), text(&run));
    // A settled run without the plugin corrects it, and no version is carried over.
    let gone = plugin_report(paths, &nothing, PLUGIN_SETTLE);
    let next = plugin_report(paths, &nothing, early);
    assert_eq!(text(&next), text(&gone));
    assert!(!text(&next).contains("sd_version"), "{}", text(&next));
}

// ------------------------------------------------------------ the worker of counting

/// The same counting as `s.usage`, in an `Arc` so that steps can be handed to the worker.
fn queued(s: &Setup) -> Arc<PageUsage> {
    Arc::new(PageUsage::new(Paths::new(s.paths().host.clone()), "5.0.0"))
}

/// The write lock held in a thread of its own until [`Holder::release`] (or 60 seconds), once it holds it.
struct Holder {
    free: std::sync::mpsc::Sender<()>,
    thread: std::thread::JoinHandle<()>,
}

impl Holder {
    fn release(self) {
        let _ = self.free.send(());
        self.thread.join().unwrap();
    }
}

fn hold_saves() -> Holder {
    let (ready, taken) = std::sync::mpsc::channel();
    let (free, wait) = std::sync::mpsc::channel::<()>();
    let thread = std::thread::spawn(move || {
        let _saves = jsonio::lock_saves();
        ready.send(()).unwrap();
        let _ = wait.recv_timeout(Duration::from_secs(60));
    });
    taken.recv().unwrap();
    Holder { free, thread }
}

fn counted(s: &Setup, field: &str) -> Map {
    block(&obj(&s.file_text().expect("the counter file stands")), field).clone()
}

/// ⚠ The first frame of the window counted its start under the write lock, which the overlay may hold for many
/// seconds at the first start: the window stood. The steps are handed over and the caller goes on.
#[test]
fn queued_steps_return_at_once_while_the_write_lock_is_held_and_count_afterwards() {
    let s = Setup::new("queue-sperre", &[], "5.0.0");
    let usage = queued(&s);
    let holder = hold_saves();
    let start = Instant::now();
    usage.queue_window_opened();
    usage.queue_page_opened("uebersicht", Some("start"), None);
    usage.queue_group_toggled();
    usage.queue_action("lager_hand");
    usage.queue_event("bauplan_erkannt");
    usage.queue_setup_reached("spiel_gelesen");
    let handing_over = start.elapsed();
    assert!(handing_over < Duration::from_millis(1000), "the caller waited for the lock: {handing_over:?}");
    assert!(!usage.drain(Duration::from_millis(100)), "the steps wait for the lock");
    assert!(s.file_text().is_none(), "nothing is written while the lock is held");
    holder.release();
    assert!(usage.drain(Duration::from_secs(30)), "the steps are done after the lock is free");
    assert_eq!(counted(&s, "pages"), obj("{\"uebersicht\": 1}"));
    assert_eq!(counted(&s, "entry"), obj("{\"uebersicht\": {\"start\": 1}}"));
    assert_eq!(counted(&s, "actions"), obj("{\"lager_hand\": 1}"));
    assert_eq!(counted(&s, "funktionen"), obj("{\"bauplan_erkannt\": 1}"));
}

/// The steps run one after the other as they were handed over, with the time of the call: the same result as the
/// steps taken by the caller (the test of misses and targets by the seconds above).
#[test]
fn queued_steps_count_in_order_and_by_the_time_of_the_call() {
    let s = Setup::new("queue-reihenfolge", &[], "5.0.0");
    let usage = queued(&s);
    let holder = hold_saves();
    usage.queue_window_opened();
    usage.queue_page_opened("liste", Some("seitenleiste"), Some(0.1));
    usage.queue_group_toggled();
    usage.queue_page_opened("hangar", Some("seitenleiste"), Some(3.0));
    usage.queue_group_toggled();
    usage.queue_page_opened("laeden", Some("seitenleiste"), Some(6.0));
    usage.queue_window_closed(Some(100.0));
    holder.release();
    let stored = usage.stored();
    assert_eq!(file_text(block(&stored, "misses")), "{\"liste>hangar\":1}", "2.9 s is a miss");
    // The same steps taken by the caller give the same counters, so the clicks stand in their order.
    let direct = Setup::new("queue-reihenfolge-direkt", &[], "5.0.0");
    let u = &direct.usage;
    u.window_opened();
    u.page_opened("liste", Some("seitenleiste"), Some(0.1));
    u.group_toggled();
    u.page_opened("hangar", Some("seitenleiste"), Some(3.0));
    u.group_toggled();
    u.page_opened("laeden", Some("seitenleiste"), Some(6.0));
    u.window_closed(Some(100.0));
    let expected = u.stored();
    for field in ["pages", "entry", "clicks", "misses"] {
        assert_eq!(file_text(block(&stored, field)), file_text(block(&expected, field)), "{field}");
    }
    assert_ne!(file_text(block(&stored, "clicks")), "{}", "something was counted");
}

/// The end of the program waits for what was handed over, no longer than asked: nothing is lost, and the end never
/// hangs on a lock that stays held.
#[test]
fn finish_waits_for_the_pending_steps_but_never_longer_than_asked() {
    let s = Setup::new("queue-beenden", &[], "5.0.0");
    let usage = queued(&s);
    // Held long: the end gives up after its limit and the steps are still pending.
    let holder = hold_saves();
    for _ in 0..20 {
        usage.queue_action("lager_hand");
    }
    let start = Instant::now();
    finish(Duration::from_millis(150));
    let waited = start.elapsed();
    assert!(waited < Duration::from_millis(1500), "the end hung on the lock: {waited:?}");
    assert!(!usage.drain(Duration::ZERO), "the steps are still pending");
    holder.release();
    assert!(usage.drain(Duration::from_secs(30)));
    assert_eq!(counted(&s, "actions"), obj("{\"lager_hand\": 20}"), "no step is lost");
    // Held shortly: the end waits for the lock and for the steps, and they stand in the file when it returns.
    let holder = hold_saves();
    for _ in 0..5 {
        usage.queue_action("galerie_offen");
    }
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(400));
        holder.release();
    });
    finish(Duration::from_secs(60));
    assert_eq!(counted(&s, "actions"), obj("{\"lager_hand\": 20, \"galerie_offen\": 5}"));
    letting_go.join().unwrap();
}

/// A step handed over writes nothing where nothing may be counted, as the step taken by the caller: no agreement,
/// no network, a build of the source. A counter file of before goes, once.
#[test]
fn queued_steps_write_nothing_while_counting_is_off() {
    let undecided = Setup::undecided("queue-ungefragt", &[], "5.0.0");
    let usage = queued(&undecided);
    usage.queue_window_opened();
    usage.queue_page_opened("liste", Some("seitenleiste"), Some(0.0));
    usage.queue_action("lager_hand");
    usage.queue_event("bauplan_erkannt");
    usage.queue_setup_reached("spiel_gelesen");
    assert!(usage.drain(Duration::from_secs(30)));
    assert!(undecided.file_text().is_none(), "no agreement, no counter file");
    assert!(undecided.paths().settings_value(SETUP_SETTING).is_none(), "no setup step is noted");

    let off = Setup::new("queue-aus", &[("VERSEKIT_NO_NET", "1")], "5.0.0");
    std::fs::write(off.file(), "{\"pages\":{\"liste\":4}}").unwrap();
    let usage = queued(&off);
    usage.queue_window_opened();
    usage.queue_page_opened("liste", Some("seitenleiste"), Some(0.0));
    usage.queue_action("lager_hand");
    assert!(usage.drain(Duration::from_secs(30)));
    assert!(off.file_text().is_none(), "a counter file of before is dropped, nothing is written");
    std::fs::write(off.file(), "{}").unwrap();
    usage.queue_action("lager_hand");
    assert!(usage.drain(Duration::from_secs(30)));
    assert_eq!(off.file_text().as_deref(), Some("{}"), "dropped once, not again");

    let dev = Setup::new("queue-dev", &[], "5.0.0-dev");
    let usage = Arc::new(PageUsage::new(Paths::new(dev.paths().host.clone()), "5.0.0-dev"));
    usage.queue_action("lager_hand");
    assert!(usage.drain(Duration::from_secs(30)));
    assert!(dev.file_text().is_none(), "a build of the source counts nothing");
}
