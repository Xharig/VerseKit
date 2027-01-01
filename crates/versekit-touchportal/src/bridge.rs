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

//! What the messages of Touch Portal do (https://www.touch-portal.com/api/, sections `communication_*`): one JSON
//! object per line; `action` on a press, `down` and `up` while an action stands On Hold, `closePlugin` at the end. A
//! game action goes to VerseKit the way the Stream Deck plugin sends it ([`Command::GameAction`], down and up).

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use versekit_core::language::Lang;
use versekit_core::streamdeck::{self, Command, Phase};

use crate::live;
use crate::pack::{PLUGIN_ID, STATE_CONNECTED};
use crate::verse::{Missing, Verse};

/// How long a dangerous game action must be held before it is sent, as on the Stream Deck.
pub const HOLD: Duration = Duration::from_secs(1);

/// A message of Touch Portal the plugin acts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    /// The answer to the pairing.
    Info,
    Press(String),
    Down(String),
    Up(String),
    Close,
    /// The stock search with what the player typed.
    Search(String),
    /// A press on a tile of VerseKit itself ([`crate::vk`]).
    VerseKit(Command),
    /// A device of Touch Portal opened a page (`broadcast`, event `pageChange`).
    PageChange,
}

/// The name of the game action of the Touch Portal id `id`; only those the plugin offers.
fn game_action(id: &str, known: &HashSet<String>) -> Option<String> {
    let name = id.strip_prefix(PLUGIN_ID)?.strip_prefix(".act.")?;
    known.contains(name).then(|| name.to_string())
}

/// Reads one line; `None` for anything else (another plugin, an unknown type or action, no JSON).
pub fn parse(line: &str, known: &HashSet<String>) -> Option<Message> {
    let value: Value = serde_json::from_str(line.trim()).ok()?;
    let kind = value["type"].as_str()?;
    if kind == "info" {
        return Some(Message::Info);
    }
    // Sent to every plugin, without a plugin id.
    if kind == "broadcast" {
        return (value["event"].as_str() == Some("pageChange")).then_some(Message::PageChange);
    }
    // The close comes on our own connection: only one that names another plugin is not meant for us.
    if kind == "closePlugin" {
        return value["pluginId"].as_str().is_none_or(|id| id == PLUGIN_ID).then_some(Message::Close);
    }
    if value["pluginId"].as_str() != Some(PLUGIN_ID) {
        return None;
    }
    if value["actionId"].as_str() == Some(crate::pack::search_action_id().as_str()) {
        let query = value["data"]
            .as_array()?
            .iter()
            .find(|d| d["id"].as_str() == Some(crate::pack::search_data_id().as_str()))?["value"]
            .as_str()?;
        return matches!(kind, "action" | "down").then(|| Message::Search(query.to_string()));
    }
    if let Some(action) = crate::vk::from_action_id(value["actionId"].as_str()?) {
        let command = crate::vk::command(action, &value["data"])?;
        // A tile on a page sends `action`, one On Hold `down`.
        return matches!(kind, "action" | "down").then_some(Message::VerseKit(command));
    }
    let action = game_action(value["actionId"].as_str()?, known)?;
    match kind {
        "action" => Some(Message::Press(action)),
        "down" => Some(Message::Down(action)),
        "up" => Some(Message::Up(action)),
        _ => None,
    }
}

/// The first line to Touch Portal.
pub fn pair() -> Value {
    json!({"type": "pair", "id": PLUGIN_ID})
}

fn state_update(connected: bool) -> Value {
    json!({"type": "stateUpdate", "id": STATE_CONNECTED, "value": if connected { "yes" } else { "no" }})
}

/// What the plugin asks VerseKit: the interface of the Stream Deck, and the own stock.
pub trait Source: Verse {
    /// # Errors
    ///
    /// [`Missing`].
    fn own_stock(&mut self) -> Result<Value, Missing>;
}

impl Source for crate::verse::Http {
    fn own_stock(&mut self) -> Result<Value, Missing> {
        self.stock()
    }
}

/// Every how many polls the stock of the last search is read again.
const SEARCH_EVERY: u32 = 10;

/// The plugin between Touch Portal and VerseKit.
#[derive(Default)]
pub struct Bridge {
    /// The actions held down at VerseKit.
    held: HashSet<String>,
    /// The dangerous actions held down on the tile, not sent yet.
    guarded: HashMap<String, Instant>,
    /// What the state of Touch Portal says; `None`: not told yet.
    connected: Option<bool>,
    /// The revision of the state of VerseKit seen last.
    rev: Option<u64>,
    /// The language VerseKit is set to, as its last state said.
    lang: Option<Lang>,
    /// The value of each state Touch Portal was told last.
    told: HashMap<String, String>,
    /// What the stock was searched for last.
    query: String,
    /// Polls since the stock was read.
    since_search: u32,
}

impl Bridge {
    pub fn connected(&self) -> bool {
        self.connected == Some(true)
    }

    /// Asks VerseKit for its state. The asking also keeps held keys down: VerseKit lets them go when the plugin is
    /// silent. Gives the lines for Touch Portal: the states whose value changed.
    pub fn poll(&mut self, verse: &mut dyn Source) -> Vec<Value> {
        let (connected, values) = match verse.state(self.rev) {
            // Nothing changed.
            Ok(None) => (true, None),
            Ok(Some(state)) => {
                self.rev = Some(state.rev);
                self.lang = Some(state.language());
                (true, Some(live::values(Some(&state))))
            }
            Err(_) => (false, Some(live::values(None))),
        };
        if !connected {
            self.rev = None;
            // VerseKit gone: it holds nothing of ours any more.
            self.held.clear();
        }
        let mut out = Vec::new();
        let came_back = self.connected != Some(connected);
        if came_back {
            self.connected = Some(connected);
            out.push(state_update(connected));
        }
        out.extend(self.changed(values.unwrap_or_default()));
        self.since_search += 1;
        if !self.query.is_empty() && (came_back || self.since_search >= SEARCH_EVERY) {
            out.extend(self.search(verse));
        }
        out
    }

    fn changed(&mut self, values: Vec<(String, String)>) -> Vec<Value> {
        values
            .into_iter()
            .filter(|(id, value)| self.told.insert(id.clone(), value.clone()).as_ref() != Some(value))
            .map(|(id, value)| json!({"type": "stateUpdate", "id": id, "value": value}))
            .collect()
    }

    fn search(&mut self, verse: &mut dyn Source) -> Vec<Value> {
        self.since_search = 0;
        let stock = verse.own_stock().ok();
        // A search before the first state reads it for the language.
        if self.lang.is_none() {
            self.lang = verse.state(None).ok().flatten().map(|state| state.language());
        }
        let values = live::search(stock.as_ref(), &self.query, self.lang.unwrap_or(Lang::En));
        self.changed(values)
    }

    /// Searches the stock for `query`; gives the lines for Touch Portal.
    pub fn on_search(&mut self, query: &str, verse: &mut dyn Source) -> Vec<Value> {
        self.query = query.trim().to_string();
        self.search(verse)
    }

    /// Makes every value of VerseKit reach the buttons again, after the pairing (`info`) and whenever a device opens a
    /// page (`pageChange`). Touch Portal runs the „On Event“ blocks of a button only when a state changes, and a page
    /// opened after the value came shows only its title. So each value state is set to the empty text first, which no
    /// block reacts to (a value is never empty, the value tiles react to „not empty“, the switches to their words);
    /// the next [`Bridge::poll`] reads the whole state of VerseKit and tells each value anew, a change for Touch Portal.
    /// The connection, the pictures and the search are told again as they are.
    pub fn refresh(&mut self) -> Vec<Value> {
        self.rev = None;
        let mut out: Vec<Value> = self.connected.map(state_update).into_iter().collect();
        for (id, _) in live::values(None) {
            if live::is_picture(&id) {
                continue;
            }
            out.push(json!({"type": "stateUpdate", "id": id, "value": ""}));
            self.told.insert(id, String::new());
        }
        out.extend(
            self.told
                .iter()
                .filter(|(_, value)| !value.is_empty())
                .map(|(id, value)| json!({"type": "stateUpdate", "id": id, "value": value})),
        );
        out
    }

    fn send(action: &str, phase: Phase, verse: &mut dyn Verse) -> bool {
        match verse.command(&Command::GameAction { action: action.to_string(), phase }) {
            Ok(()) => true,
            Err(Missing::Command(_, code)) => {
                // No key for the action: VerseKit opens its page of the keys, so a tile is never silently dead.
                if code == "nicht_sendbar" {
                    let _ = verse.command(&Command::Page(streamdeck::PAGE_KEYS.into()));
                }
                false
            }
            Err(_) => false,
        }
    }

    fn down(&mut self, action: &str, verse: &mut dyn Verse) {
        if Self::send(action, Phase::Down, verse) {
            self.held.insert(action.to_string());
        }
    }

    /// Acts on a message; `Close` is left to the caller.
    pub fn on_message(&mut self, message: &Message, verse: &mut dyn Verse, now: Instant) {
        match message {
            // The search gives lines for Touch Portal: [`Bridge::on_search`].
            // These give lines for Touch Portal: [`Bridge::refresh`].
            Message::Info | Message::PageChange | Message::Close | Message::Search(_) => {}
            Message::VerseKit(command) => {
                let _ = verse.command(command);
            }
            Message::Press(action) => {
                // A dangerous action never goes on a plain press.
                if !streamdeck::dangerous_by_itself(action) && Self::send(action, Phase::Down, verse) {
                    Self::send(action, Phase::Up, verse);
                }
            }
            Message::Down(action) => {
                if streamdeck::dangerous_by_itself(action) {
                    self.guarded.insert(action.clone(), now);
                } else {
                    self.down(action, verse);
                }
            }
            Message::Up(action) => {
                self.guarded.remove(action);
                if self.held.remove(action) {
                    Self::send(action, Phase::Up, verse);
                }
            }
        }
    }

    /// When [`Bridge::tick`] wants to be called next.
    pub fn due(&self) -> Option<Instant> {
        self.guarded.values().map(|since| *since + HOLD).min()
    }

    /// Sends the dangerous actions held long enough.
    pub fn tick(&mut self, verse: &mut dyn Verse, now: Instant) {
        let ready: Vec<String> = self
            .guarded
            .iter()
            .filter(|(_, since)| now.saturating_duration_since(**since) >= HOLD)
            .map(|(a, _)| a.clone())
            .collect();
        for action in ready {
            self.guarded.remove(&action);
            self.down(&action, verse);
        }
    }

    /// Lets go of everything, at the end.
    pub fn release_all(&mut self, verse: &mut dyn Verse) {
        self.guarded.clear();
        for action in self.held.drain() {
            Self::send(&action, Phase::Up, verse);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verse::Http;
    use std::sync::{Arc, Mutex};
    use versekit_core::streamdeck_server::{self, Host, Refused, Server};

    const KEY: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

    fn known() -> HashSet<String> {
        crate::actions::all().into_iter().map(|a| a.id).collect()
    }

    fn line(kind: &str, action: &str) -> String {
        json!({"type": kind, "pluginId": PLUGIN_ID, "actionId": crate::pack::action_id(action), "data": []}).to_string()
    }

    #[test]
    fn the_messages_of_touch_portal_are_read() {
        let known = known();
        let read = |text: &str| parse(text, &known);
        assert_eq!(read(&line("action", "v_toggle_all_doors")), Some(Message::Press("v_toggle_all_doors".into())));
        assert_eq!(read(&line("down", "reload")), Some(Message::Down("reload".into())));
        assert_eq!(read(&(line("up", "reload") + "\r\n")), Some(Message::Up("reload".into())));
        assert_eq!(
            read(r#"{"type":"info","sdkVersion":13,"tpVersionString":"4.5","settings":[]}"#),
            Some(Message::Info)
        );
        assert_eq!(read(&json!({"type": "closePlugin", "pluginId": PLUGIN_ID}).to_string()), Some(Message::Close));
        assert_eq!(read(r#"{"type":"closePlugin","pluginId":"anderes"}"#), None);
        assert_eq!(read(r#"{"type":"closePlugin"}"#), Some(Message::Close), "without a plugin id");
        assert_eq!(read(&line("action", "v_gibt_es_nicht")), None);
        assert_eq!(read(&line("listChange", "reload")), None);
        assert_eq!(read("kein json"), None);
        let overlay = json!({"type": "action", "pluginId": PLUGIN_ID, "data": [],
            "actionId": crate::vk::action_id(streamdeck::Action::Overlay)});
        assert_eq!(read(&overlay.to_string()), Some(Message::VerseKit(Command::Overlay)));
        assert_eq!(pair().to_string(), format!(r#"{{"id":"{PLUGIN_ID}","type":"pair"}}"#));
    }

    /// Records what arrives; `v_target_under_reticle` has no key.
    #[derive(Default)]
    struct Fake(Mutex<Vec<String>>);

    impl Host for Fake {
        fn state(&self) -> serde_json::Map<String, Value> {
            serde_json::Map::new()
        }
        fn command(&self, command: &Command) -> Result<(), Refused> {
            let word = match command {
                Command::GameAction { action, phase } => format!("{action} {phase:?}"),
                other => format!("{other:?}"),
            };
            self.0.lock().expect("lock").push(word);
            match command {
                Command::GameAction { action, .. } if action == "v_target_under_reticle" => {
                    Err(Refused { status: 409, code: "nicht_sendbar" })
                }
                _ => Ok(()),
            }
        }
        fn bindings(&self) -> Value {
            json!({"aktionen": []})
        }
        fn stock(&self) -> Value {
            json!({"posten": [{"name": "Gold", "menge": 3.0, "einheit": "scu", "ort": "Area18"}]})
        }
    }

    /// The real server of VerseKit with a fake behind it, and the plugin's HTTP client finding it by a key file.
    fn server(name: &str) -> (Arc<Fake>, Http, versekit_core::testdir::Dir) {
        let listener = streamdeck_server::bind().expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let fake = Arc::new(Fake::default());
        let host: Arc<dyn Host> = fake.clone();
        let server = Server::new(KEY.into());
        // As patient as the client: these tests are about what arrives, not about how fast the computer is.
        server.set_read_timeout(Duration::from_secs(120));
        std::thread::spawn(move || streamdeck_server::serve(listener, server, host));
        let folder = versekit_core::testdir::Dir::new(name);
        let home = folder.path().to_string_lossy().into_owned();
        let host = versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[
                ("APPDATA", home.as_str()),
                ("XDG_CONFIG_HOME", home.as_str()),
                (versekit_core::envvars::ENV_HOME, home.as_str()),
            ],
            &home,
        );
        let paths = versekit_core::paths::Paths::new(host);
        let key = streamdeck::KeyFile { port, key: KEY.into(), pid: 1 };
        let verse = Http::with_reachable(paths, key, Arc::new(std::sync::atomic::AtomicBool::new(true)));
        (fake, verse, folder)
    }

    fn seen(fake: &Fake) -> Vec<String> {
        std::mem::take(&mut *fake.0.lock().expect("lock"))
    }

    #[test]
    fn an_action_of_touch_portal_arrives_at_verse_kit() {
        let (fake, mut verse, _folder) = server("tp-befehl");
        let mut bridge = Bridge::default();
        let now = Instant::now();
        let mut act = |bridge: &mut Bridge, text: String| {
            bridge.on_message(&parse(&text, &known()).expect("message"), &mut verse, now);
        };
        act(&mut bridge, line("action", "v_toggle_all_doors"));
        assert_eq!(seen(&fake), ["v_toggle_all_doors Down", "v_toggle_all_doors Up"]);
        act(&mut bridge, line("down", "v_brake"));
        assert_eq!(seen(&fake), ["v_brake Down"]);
        act(&mut bridge, line("up", "v_brake"));
        assert_eq!(seen(&fake), ["v_brake Up"]);
        // No key for the action: the page of the keys opens, and no release follows.
        act(&mut bridge, line("action", "v_target_under_reticle"));
        assert_eq!(
            seen(&fake),
            ["v_target_under_reticle Down".to_string(), format!("Page(\"{}\")", streamdeck::PAGE_KEYS)]
        );
    }

    #[test]
    fn a_dangerous_action_goes_only_after_it_was_held() {
        let (fake, mut verse, _folder) = server("tp-halten");
        let mut bridge = Bridge::default();
        let start = Instant::now();
        let eject = "v_eject".to_string();
        bridge.on_message(&Message::Press(eject.clone()), &mut verse, start);
        bridge.on_message(&Message::Down(eject.clone()), &mut verse, start);
        bridge.tick(&mut verse, start + HOLD / 2);
        bridge.on_message(&Message::Up(eject.clone()), &mut verse, start + HOLD / 2);
        bridge.tick(&mut verse, start + HOLD * 2);
        assert!(seen(&fake).is_empty(), "let go too early: nothing");
        bridge.on_message(&Message::Down(eject.clone()), &mut verse, start);
        assert_eq!(bridge.due(), Some(start + HOLD));
        bridge.tick(&mut verse, start + HOLD);
        assert_eq!(seen(&fake), ["v_eject Down"]);
        bridge.release_all(&mut verse);
        assert_eq!(seen(&fake), ["v_eject Up"]);
    }

    #[test]
    fn the_state_says_yes_with_verse_kit_and_no_without() {
        let (_fake, mut verse, folder) = server("tp-zustand");
        let mut bridge = Bridge::default();
        let first = bridge.poll(&mut verse);
        assert_eq!(first[0], state_update(true));
        assert!(first.len() > 100, "every state once");
        assert!(bridge.poll(&mut verse).is_empty(), "told once");
        let host = versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_HOME, "x")],
            &folder.path().to_string_lossy(),
        );
        let paths = versekit_core::paths::Paths::new(host);
        let gone = streamdeck::KeyFile { port: 1, key: KEY.into(), pid: 1 };
        let mut away = Http::with_reachable(paths, gone, Arc::new(std::sync::atomic::AtomicBool::new(false)));
        assert_eq!(bridge.poll(&mut away)[0], state_update(false));
        assert_eq!(bridge.refresh()[0], state_update(false));
    }

    #[test]
    fn a_page_change_of_touch_portal_is_read() {
        let page =
            r#"{"type":"broadcast","event":"pageChange","pageName":"\\VerseKit Energie.tml","deviceIp":"1.2.3.4"}"#;
        assert_eq!(parse(page, &known()), Some(Message::PageChange));
        assert_eq!(parse(r#"{"type":"broadcast","event":"other"}"#, &known()), None);
    }

    /// Touch Portal runs the blocks of a button only on a change, and the values came once at the start. After a page
    /// change every value is told again as a change: first empty, then the value, though VerseKit's state stayed the
    /// same.
    #[test]
    fn a_page_opened_after_the_values_came_gets_every_value_as_a_change() {
        let (_fake, mut verse, _folder) = server("tp-seite");
        let mut bridge = Bridge::default();
        let konto = live::id("tm.konto");
        let told = |lines: &[Value], id: &str| -> Vec<Value> {
            lines.iter().filter(|v| v["id"] == id).map(|v| v["value"].clone()).collect()
        };
        assert_eq!(told(&bridge.poll(&mut verse), &konto), [json!(live::NONE)]);
        assert!(bridge.poll(&mut verse).is_empty(), "nothing changed at VerseKit");
        let refreshed = bridge.refresh();
        assert_eq!(refreshed[0], state_update(true));
        assert_eq!(told(&refreshed, &konto), [json!("")], "first the empty text");
        for line in &refreshed {
            let id = line["id"].as_str().expect("id");
            if live::is_picture(id) {
                assert_ne!(line["value"], "", "a picture is never emptied: {id}");
            }
        }
        let flag = live::id("flag.doors");
        assert_eq!(told(&refreshed, &flag), [json!("")]);
        let again = bridge.poll(&mut verse);
        assert_eq!(told(&again, &konto), [json!(live::NONE)], "then the value itself");
        assert_eq!(told(&again, &flag), [json!(live::NONE)]);
        assert!(again.iter().all(|line| line["value"] != ""), "no value stays empty");
        assert!(bridge.poll(&mut verse).is_empty(), "told once");
        // Before the first answer of VerseKit, as at the pairing: the values come with the first poll all the same.
        let mut fresh = Bridge::default();
        assert!(told(&fresh.refresh(), &konto) == [json!("")]);
        assert_eq!(told(&fresh.poll(&mut verse), &konto), [json!(live::NONE)]);
    }

    #[test]
    fn a_search_of_touch_portal_reads_the_stock_of_verse_kit() {
        let (_fake, mut verse, _folder) = server("tp-lager");
        let text = json!({"type": "action", "pluginId": PLUGIN_ID, "actionId": crate::pack::search_action_id(),
            "data": [{"id": crate::pack::search_data_id(), "value": "gol"}]})
        .to_string();
        assert_eq!(parse(&text, &known()), Some(Message::Search("gol".into())));
        let mut bridge = Bridge::default();
        let out = bridge.on_search("gol", &mut verse);
        let value = |name: &str| out.iter().find(|v| v["id"] == live::id(name).as_str()).map(|v| v["value"].clone());
        assert_eq!(value("stock.name"), Some(json!("Gold")));
        assert!(value("stock.places").is_some_and(|v| v.as_str().is_some_and(|t| t.starts_with("Area18: "))));
        assert!(bridge.on_search("gol", &mut verse).is_empty(), "told once");
    }
}
