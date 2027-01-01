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

use super::*;
use crate::render;

mod pulse;
mod sizes;

/// VerseKit as a test wants it: a state, bindings, and a list of the commands it got.
pub(super) struct FakeVerse {
    state: serde_json::Map<String, Value>,
    rev: u64,
    away: bool,
    bindings: Value,
    commands: Vec<Command>,
    refuse: bool,
    /// The code VerseKit gives when the game refused a game action it took through its telemetry.
    refusal: Option<&'static str>,
}

impl FakeVerse {
    pub(super) fn new() -> FakeVerse {
        let mut state = serde_json::Map::new();
        state.insert("version".into(), json!(1));
        state.insert("sprache".into(), json!("de"));
        state.insert("overlay".into(), json!(false));
        state.insert("hauptfenster".into(), json!("zu"));
        state.insert("belegung_stand".into(), json!("a"));
        FakeVerse {
            state,
            rev: 1,
            away: false,
            bindings: json!({"aktionen": [
                {"id": "v_lights", "art": "tastatur", "taste": "Alt rechts + Y", "name": "Licht", "gruppe": "Schiff"},
                {"id": "v_toggle_mining_laser_type", "art": "nur_maus", "taste": "", "name": "Bergbaulaser wechseln", "gruppe": "Bergbau"},
                {"id": "v_shield_up", "art": "tastatur", "taste": "F5", "name": "Schilde hoch", "gruppe": "Energie"},
                {"id": "v_shield_down", "art": "tastatur", "taste": "F6", "name": "Schilde runter", "gruppe": "Energie"},
                {"id": "v_eject", "art": "tastatur", "taste": "Alt rechts + Y", "name": "Aussteigen", "gruppe": "Schiff"},
                {"id": "v_self_destruct", "art": "tastatur", "taste": "Rück", "name": "Selbstzerstörung", "gruppe": "Schiff"},
                {"id": "emote_cs_yes", "art": "tastatur", "taste": "Ziffernblock 4", "name": "ja", "gruppe": "Emotes"},
                {"id": "emote_wave", "art": "tastatur", "taste": "Strg rechts + Y", "name": "Winken", "gruppe": "Emotes"}
            ]}),
            commands: Vec::new(),
            refuse: false,
            refusal: None,
        }
    }

    fn set(&mut self, field: &str, value: Value) {
        self.state.insert(field.into(), value);
        self.rev += 1;
    }
}

impl Verse for FakeVerse {
    fn state(&mut self, since: Option<u64>) -> Result<Option<State>, Missing> {
        if self.away {
            return Err(Missing::Unreachable);
        }
        if since == Some(self.rev) {
            return Ok(None);
        }
        let mut map = self.state.clone();
        map.insert("rev".into(), json!(self.rev));
        Ok(State::parse(&Value::Object(map).to_string()))
    }

    fn command(&mut self, command: &Command) -> Result<(), Missing> {
        if self.away {
            return Err(Missing::Unreachable);
        }
        if self.refuse {
            return Err(Missing::Command(400, "nein".into()));
        }
        if let (Some(code), Command::GameAction { phase: Phase::Down, .. }) = (self.refusal, command) {
            return Err(Missing::Command(409, code.into()));
        }
        self.commands.push(command.clone());
        Ok(())
    }

    fn bindings(&mut self) -> Result<Value, Missing> {
        Ok(self.bindings.clone())
    }
}

fn appear(context: &str, action: Action, settings: Value) -> Value {
    json!({"event": "willAppear", "action": action.uuid(), "context": context, "device": "D1",
           "payload": {"settings": settings, "controller": "Keypad"}})
}

fn dial(context: &str, settings: Value) -> Value {
    json!({"event": "willAppear", "action": Action::GameAction.uuid(), "context": context, "device": "D1",
           "payload": {"settings": settings, "controller": "Encoder"}})
}

/// The power dial: the press goes to the next tab and sends nothing; a tab of a power pool turns it, any other says
/// that nothing is bound.
#[test]
fn the_power_dial_presses_on_to_the_next_tab_and_turns_only_the_power_pools() {
    let (mut plugin, mut verse) = ready();
    let tabs = json!([
        {"name": "Waffen", "links": "v_lights", "rechts": "v_lights", "druck": "v_lights"},
        {"name": "Radar", "wert": "strom_sensoren"},
    ]);
    plugin.on_event(
        &dial(
            "E",
            json!({"name": "Waffen", "reiter": tabs, "druck_reiter": true, "aktion_links": "v_lights",
                          "aktion_rechts": "v_lights", "aktion_druck": "v_lights"}),
        ),
        &mut verse,
    );
    let start = Instant::now();
    plugin.fixed_now = Some(start);
    // Held, the press is the action of the tab; the tab stays.
    plugin.on_event(&json!({"event": "dialDown", "context": "E"}), &mut verse);
    plugin.fixed_now = Some(start + HOLD);
    plugin.on_event(&json!({"event": "dialUp", "context": "E"}), &mut verse);
    let held = game_presses(&verse);
    assert_eq!(held, [("v_lights".to_string(), Phase::Down), ("v_lights".to_string(), Phase::Up)]);
    assert_eq!(plugin.keys["E"].settings["name"], "Waffen");
    let turn = json!({"event": "dialRotate", "context": "E", "payload": {"ticks": 1}});
    plugin.on_event(&turn, &mut verse);
    let sent = game_presses(&verse).len();
    assert_eq!(sent, 4, "the pool of the weapons is turned");
    plugin.on_event(&json!({"event": "dialDown", "context": "E"}), &mut verse);
    plugin.on_event(&json!({"event": "dialUp", "context": "E"}), &mut verse);
    assert_eq!(plugin.keys["E"].settings["name"], "Radar");
    assert_eq!(plugin.keys["E"].settings["anzeige"], "strom_sensoren");
    let out = plugin.on_event(&turn, &mut verse);
    assert_eq!(game_presses(&verse).len(), sent, "nothing goes to the game");
    assert!(
        events(&out, "logMessage")
            .iter()
            .any(|m| { m["payload"]["message"].as_str().is_some_and(|l| l == "Drehen im Reiter Radar: nicht belegt") }),
        "{out:?}"
    );
    let face = plugin.dial_picture("E").expect("a picture").face;
    assert!(
        matches!(&face, new_dials::DialFace::Adjust(crate::draft::dials::Adjust::Value { value, .. }) if value == "nicht belegt"),
        "the dial says so"
    );
    plugin.on_event(&json!({"event": "dialDown", "context": "E"}), &mut verse);
    plugin.on_event(&json!({"event": "dialUp", "context": "E"}), &mut verse);
    assert_eq!(plugin.keys["E"].settings["name"], "Waffen", "round at the end");
}

/// The name a source profile (named as the first edition) has in the package of the edition the plugin brings.
fn ed(source: &str) -> String {
    crate::pack::packed_profile(source, PROFILE_EDITION).expect("a shipped profile")
}

fn events<'a>(out: &'a [Value], name: &str) -> Vec<&'a Value> {
    out.iter().filter(|m| m["event"] == name).collect()
}

fn ready() -> (Plugin, FakeVerse) {
    let mut plugin = Plugin::new("PLUGIN", Vec::new());
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    (plugin, verse)
}

fn without(commands: &[Command]) -> Vec<Command> {
    commands
        .iter()
        .filter(|c| {
            !matches!(
                c,
                Command::GameActionsInUse(_)
                    | Command::DeviceHint(_)
                    | Command::PluginVersion(_)
                    | Command::NumbersInUse(_)
                    | Command::ProfileAsked(_)
            )
        })
        .cloned()
        .collect()
}

/// The figures of the key "Zahlen" as VerseKit sends them: a session without income, a loss, a very large sum, an
/// estimate and the blueprints.
fn numbers_state() -> Value {
    json!({
        "umsatz_sitzung": {"zahl": 0.0, "ungefaehr": false},
        "umsatz_heute": {"zahl": -1_540_000.0, "ungefaehr": true},
        "umsatz_woche": {"zahl": 123_456_789_012_345.0, "ungefaehr": false},
        "bauplaene_gesamt": {"zahl": 312, "von": 1204},
        "bauplaene_neu": {"zahl": 4}
    })
}

fn numbers_dial(context: &str, settings: Value) -> Value {
    json!({"event": "willAppear", "action": Action::Numbers.uuid(), "context": context, "device": "D1",
           "payload": {"settings": settings, "controller": "Encoder"}})
}

#[test]
fn a_key_of_figures_shows_its_figure_as_it_fits_the_key() {
    let (mut plugin, mut verse) = ready();
    verse.set(streamdeck::FIELD_NUMBERS, numbers_state());
    plugin.poll(&mut verse);
    let shown = |plugin: &Plugin, id: &str| plugin.number_text(id);
    assert_eq!(shown(&plugin, "umsatz_sitzung"), Some(("0".to_string(), false)), "a session without income");
    assert_eq!(shown(&plugin, "umsatz_heute"), Some(("-1,5M".to_string(), true)), "a loss keeps its sign");
    let big = shown(&plugin, "umsatz_woche").expect("a figure").0;
    assert!(big.chars().count() <= 6, "a very large sum still fits the key: {big}");
    assert_eq!(shown(&plugin, "bauplaene_gesamt"), Some(("312/1204".to_string(), false)));
    assert_eq!(shown(&plugin, "einnahmen_heute"), None, "a figure not sent has no text");
    plugin.on_event(&appear("Z", Action::Numbers, json!({"wert": "umsatz_heute"})), &mut verse);
    let key = plugin.keys.get("Z").cloned().expect("key");
    assert_eq!(plugin.number_chosen(&key), "umsatz_heute");
    let look = plugin.look(&key);
    assert_eq!(look.badge.as_ref().map(|b| b.word.as_str()), Some("−1,5M"), "a loss with a minus sign");
    assert_eq!(look.label, "Ergebnis heute");
}

#[test]
fn every_figure_has_its_own_name_in_both_languages() {
    let mut keys = Vec::new();
    for id in streamdeck::NUMBERS {
        let key = streamdeck::number_name_key(id);
        assert!(!keys.contains(&key), "{id} shares its name");
        keys.push(key);
        for lang in [Lang::De, Lang::En] {
            assert_ne!(language::t_in(lang, key), key, "{key} has no text in {lang:?}");
        }
    }
}

#[test]
fn verse_kit_is_told_whether_a_key_of_figures_is_on_a_deck() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("O", Action::Overlay, json!({})), &mut verse);
    assert!(!verse.commands.iter().any(|c| matches!(c, Command::NumbersInUse(_))), "no such key: nothing told");
    plugin.on_event(&appear("Z", Action::Numbers, json!({})), &mut verse);
    assert_eq!(
        verse.commands.iter().filter(|c| matches!(c, Command::NumbersInUse(_))).collect::<Vec<_>>(),
        [&Command::NumbersInUse(true)]
    );
    plugin.on_event(&json!({"event": "willDisappear", "context": "Z", "payload": {}}), &mut verse);
    assert_eq!(verse.commands.last(), Some(&Command::NumbersInUse(false)), "the key is gone: told so");
}

#[test]
fn a_key_of_figures_without_data_shows_no_data() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("Z", Action::Numbers, json!({})), &mut verse);
    let key = plugin.keys.get("Z").cloned().expect("key");
    let look = plugin.look(&key);
    assert_eq!(look.badge.as_ref().map(|b| b.word.as_str()), Some("ohne Daten"));
}

#[test]
fn a_press_opens_the_page_of_the_figure() {
    let (mut plugin, mut verse) = ready();
    verse.set(streamdeck::FIELD_NUMBERS, numbers_state());
    plugin.poll(&mut verse);
    plugin.on_event(&appear("M", Action::Numbers, json!({"wert": "umsatz_heute"})), &mut verse);
    plugin.on_event(&appear("B", Action::Numbers, json!({"wert": "bauplaene_neu"})), &mut verse);
    plugin.on_event(&json!({"event": "keyDown", "context": "M", "payload": {}}), &mut verse);
    plugin.on_event(&json!({"event": "keyDown", "context": "B", "payload": {}}), &mut verse);
    let pages: Vec<String> =
        verse.commands.iter().filter_map(|c| if let Command::Page(p) = c { Some(p.clone()) } else { None }).collect();
    assert_eq!(pages, [streamdeck::PAGE_FINANCES, streamdeck::PAGE_BLUEPRINTS]);
}

#[test]
fn a_dial_of_figures_turns_round_through_its_list_and_keeps_its_place() {
    let (mut plugin, mut verse) = ready();
    verse.set(streamdeck::FIELD_NUMBERS, numbers_state());
    plugin.poll(&mut verse);
    let own = json!({"werte": ["umsatz_heute", "bauplaene_gesamt", "bauplaene_neu"]});
    plugin.on_event(&numbers_dial("R", own), &mut verse);
    let at = |plugin: &Plugin| plugin.keys["R"].settings["stelle"].as_u64().unwrap_or(0);
    let turn = |plugin: &mut Plugin, verse: &mut FakeVerse, ticks: i64| {
        plugin.on_event(&json!({"event": "dialRotate", "context": "R", "payload": {"ticks": ticks}}), verse)
    };
    let key = plugin.keys["R"].clone();
    assert_eq!(plugin.number_chosen(&key), "umsatz_heute");
    let out = turn(&mut plugin, &mut verse, 1);
    assert_eq!(at(&plugin), 1);
    assert!(
        events(&out, "setSettings").iter().any(|e| e["payload"]["stelle"] == 1),
        "the place is written, so that it stays after a restart"
    );
    turn(&mut plugin, &mut verse, 1);
    turn(&mut plugin, &mut verse, 1);
    assert_eq!(at(&plugin), 0, "round at the end");
    turn(&mut plugin, &mut verse, -1);
    assert_eq!(at(&plugin), 2, "round at the start");
    let key = plugin.keys["R"].clone();
    assert_eq!(plugin.number_chosen(&key), "bauplaene_neu");
    let look = plugin.numbers_dial_look(&key);
    assert_eq!((look.label.as_str(), look.value.as_str(), look.line.as_str()), ("Baupläne neu", "+4", "3/3"));
    // A tap on the field goes on by one.
    plugin.on_event(&json!({"event": "touchTap", "context": "R", "payload": {"tapPos": [100, 40]}}), &mut verse);
    assert_eq!(at(&plugin), 0);
    // A press on the dial opens the page of the figure it stands at.
    turn(&mut plugin, &mut verse, 1);
    plugin.on_event(&json!({"event": "dialDown", "context": "R", "payload": {}}), &mut verse);
    assert_eq!(verse.commands.last(), Some(&Command::Page(streamdeck::PAGE_BLUEPRINTS.into())));
}

#[test]
fn a_dial_of_figures_without_its_own_list_turns_through_the_suggested_five() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&numbers_dial("R", json!({})), &mut verse);
    let key = plugin.keys["R"].clone();
    assert_eq!(plugin.dial_values(&key), streamdeck::SUGGESTED_NUMBERS_DIAL);
    assert_eq!(plugin.dial_values(&key).len(), 5);
}

#[test]
fn a_dial_of_figures_covers_the_money_in_streamer_mode_and_keeps_the_blueprints() {
    let covered = streamdeck::numbers_covered(&numbers_state(), true);
    assert_eq!(covered["umsatz_heute"], json!({"verborgen": true}));
    assert_eq!(covered["bauplaene_neu"], json!({"zahl": 4}));
    assert_eq!(streamdeck::numbers_covered(&numbers_state(), false), numbers_state());
}

#[test]
fn a_key_that_appears_gets_its_picture_and_no_title() {
    let (mut plugin, mut verse) = ready();
    let out = plugin.on_event(&appear("K1", Action::Overlay, json!({})), &mut verse);
    assert_eq!(events(&out, "setTitle")[0]["payload"]["title"], "");
    let image = events(&out, "setImage")[0]["payload"]["image"].as_str().expect("image").to_string();
    assert!(image.starts_with("data:image/png;base64,"));
    // The log of the plugin says that the key appeared and got its first picture.
    let lines: Vec<&str> = events(&out, "logMessage").iter().filter_map(|m| m["payload"]["message"].as_str()).collect();
    assert!(lines.iter().any(|l| l.starts_with("willAppear overlay K1")), "{lines:?}");
    assert!(lines.iter().any(|l| l.starts_with("setImage overlay K1")), "{lines:?}");
    // The same state again sends no picture.
    assert!(plugin.poll(&mut verse).is_empty());
}

/// A key the player keeps his own picture on is never painted; one setImage without a picture gives him his picture back.
#[test]
fn a_key_with_its_own_picture_is_never_painted() {
    let (mut plugin, mut verse) = ready();
    let out = plugin.on_event(&appear("K1", Action::Overlay, json!({"eigenes_bild": true})), &mut verse);
    let sent = events(&out, "setImage");
    assert_eq!(sent.len(), 1, "one reset to his picture");
    assert!(sent[0]["payload"]["image"].is_null(), "without a picture of ours");
    // The state changes and the key is redrawn: nothing is sent over his picture.
    verse.set("overlay", json!(true));
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "K1", "payload": {}}), &mut verse);
    assert!(events(&out, "setImage").is_empty(), "{out:?}");
    assert!(events(&plugin.tick(&mut verse), "setImage").is_empty());
    // A key of another player is painted as before.
    let out = plugin.on_event(&appear("K2", Action::Overlay, json!({})), &mut verse);
    assert!(events(&out, "setImage")[0]["payload"]["image"].is_string());
    // Switched off again, the key is painted again.
    let off = json!({"event": "didReceiveSettings", "context": "K1", "payload": {"settings": {}}});
    assert!(events(&plugin.on_event(&off, &mut verse), "setImage")[0]["payload"]["image"].is_string());
    // And switched on later, it gives the picture back once.
    let on = json!({"event": "didReceiveSettings", "context": "K1", "payload": {"settings": {"eigenes_bild": true}}});
    let out = plugin.on_event(&on, &mut verse);
    assert!(events(&out, "setImage")[0]["payload"]["image"].is_null());
}

#[test]
fn a_press_sends_the_command_and_the_new_state_redraws_the_key() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::Overlay, json!({})), &mut verse);
    let before = plugin.look(&plugin.keys["K1"].clone());
    verse.set("overlay", json!(true));
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "K1", "payload": {}}), &mut verse);
    assert_eq!(without(&verse.commands), vec![Command::Overlay]);
    assert_eq!(events(&out, "setImage").len(), 1, "the key shows the new state at once");
    let after = plugin.look(&plugin.keys["K1"].clone());
    assert_ne!(before.badge, after.badge);
    assert!(after.badge.expect("badge").filled);
}

#[test]
fn the_main_window_shows_open_filled_and_closed_outlined() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::Main, json!({})), &mut verse);
    let closed = plugin.look(&plugin.keys["K1"].clone()).badge.expect("badge");
    assert_eq!((closed.word.as_str(), closed.filled), ("ZU", false));
    verse.set("hauptfenster", json!("offen"));
    plugin.poll(&mut verse);
    let open = plugin.look(&plugin.keys["K1"].clone()).badge.expect("badge");
    assert_eq!((open.word.as_str(), open.filled, open.tone), ("OFFEN", true, Tone::Accent));
    // Open behind another window: yellow HINTEN, the press brings it to the front.
    verse.set("hauptfenster", json!("hinten"));
    plugin.poll(&mut verse);
    let behind = plugin.look(&plugin.keys["K1"].clone()).badge.expect("badge");
    assert_eq!((behind.word.as_str(), behind.tone), ("HINTEN", Tone::Warning));
    // The three states differ without colour too.
    let mut pictures = Vec::new();
    for window in ["zu", "hinten", "offen"] {
        verse.set("hauptfenster", json!(window));
        plugin.poll(&mut verse);
        pictures.push(crate::paint::grey(&crate::paint::png(&plugin.look(&plugin.keys["K1"].clone()), Action::Main)));
    }
    pictures.dedup();
    assert_eq!(pictures.len(), 3);
}

#[test]
fn without_verse_kit_every_key_says_so_and_a_press_gives_a_warning() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::Overlay, json!({})), &mut verse);
    verse.away = true;
    let out = plugin.poll(&mut verse);
    assert_eq!(events(&out, "setImage").len(), 1);
    let look = plugin.look(&plugin.keys["K1"].clone());
    assert_eq!(look.icon, "unplug");
    assert_eq!(look.badge.expect("badge").word, "Kein VerseKit");
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    assert_eq!(events(&out, "showAlert").len(), 1);
    // Back again: the key shows the state.
    verse.away = false;
    plugin.poll(&mut verse);
    assert_eq!(plugin.look(&plugin.keys["K1"].clone()).icon, "layers");
}

/// The system as a test wants it: the game in front, every key event written down.
#[derive(Default)]
struct FakeKeys {
    sent: std::sync::Mutex<Vec<versekit_core::key_send::KeyEvent>>,
}

impl versekit_core::streamdeck_keys::KeySink for FakeKeys {
    fn game_in_front(&self) -> bool {
        true
    }
    fn send(&self, events: &[versekit_core::key_send::KeyEvent]) -> Result<(), versekit_core::key_send::SendError> {
        self.sent.lock().unwrap().extend_from_slice(events);
        Ok(())
    }
}

impl FakeKeys {
    /// The keys that went down, by the names of the game.
    fn downs(&self) -> Vec<String> {
        self.sent
            .lock()
            .unwrap()
            .iter()
            .filter(|e| !e.up)
            .map(|e| versekit_core::game_keys::name_of(e.key).unwrap_or("?").to_string())
            .collect()
    }
}

#[test]
fn without_verse_kit_the_game_actions_press_the_kept_keys_and_show_their_german_names() {
    let folder = std::env::temp_dir().join(format!("versekit-sd-ohne-{}", versekit_core::testdir::run_tag()));
    std::fs::create_dir_all(&folder).expect("folder");
    let file = folder.join(versekit_core::streamdeck::KEY_TABLE_FILE);
    let keys = std::sync::Arc::new(FakeKeys::default());
    let mut plugin = Plugin::new("PLUGIN", Vec::new());
    plugin.table_file = Some(file.clone());
    plugin.local = Some(keys.clone());
    let mut verse = FakeVerse::new();
    verse.bindings = json!({"aktionen": [
        {"id": "v_toggle_guns_mode", "art": "tastatur", "taste": "Strg rechts + Num 4", "eingabe": "rctrl+np_4", "halten": "folgen", "name": "Waffenmodus umschalten", "karte": "seat_general"},
        {"id": "v_ifcs_speed_limiter_increment", "art": "tastatur", "taste": "Strg rechts + F1", "eingabe": "rctrl+f1", "halten": "folgen", "name": "Begrenzer erhöhen", "karte": "spaceship_movement"},
        {"id": "v_ifcs_speed_limiter_decrement", "art": "tastatur", "taste": "Alt links + Z", "eingabe": "lalt+z", "halten": "folgen", "name": "Begrenzer senken", "karte": "spaceship_movement"}
    ]});
    plugin.poll(&mut verse);
    plugin.on_event(&appear("G", Action::GameAction, json!({"aktion": "v_toggle_guns_mode"})), &mut verse);
    plugin.on_event(&dial("R", json!({"aktion_links": "v_ifcs_speed_limiter_decrement", "aktion_rechts": "v_ifcs_speed_limiter_increment"})), &mut verse);
    plugin.on_event(&appear("O", Action::Overlay, json!({})), &mut verse);
    assert!(file.is_file(), "the plugin keeps the keys of VerseKit");
    // VerseKit is closed.
    verse.away = true;
    plugin.poll(&mut verse);
    let commands_before = verse.commands.len();
    let look = plugin.look(&plugin.keys["G"].clone());
    assert_eq!(look.label, "Waffenmodus umschalten", "the German name of the game, kept");
    assert!(look.badge.is_none() && look.icon_tone != Tone::Warning, "no „Kein VerseKit“ on a game action: {look:?}");
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "G"}), &mut verse);
    assert!(events(&out, "showAlert").is_empty(), "{out:?}");
    plugin.on_event(&json!({"event": "keyUp", "context": "G"}), &mut verse);
    plugin.on_event(&json!({"event": "dialRotate", "context": "R", "payload": {"ticks": -2}}), &mut verse);
    assert_eq!(keys.downs(), ["rctrl", "np_4", "lalt", "z", "lalt", "z"], "pressed by the plugin itself");
    assert_eq!(verse.commands.len(), commands_before, "nothing went to VerseKit");
    // A key of VerseKit itself says it needs VerseKit.
    assert_eq!(plugin.look(&plugin.keys["O"].clone()).badge.expect("badge").word, "Kein VerseKit");
    // A plugin started anew without VerseKit has the kept keys and their language.
    let mut again = Plugin::new("PLUGIN", Vec::new());
    again.table = crate::table::Table::load(Some(&file), None);
    again.local = Some(keys.clone());
    again.poll(&mut verse);
    again.on_event(&appear("G", Action::GameAction, json!({"aktion": "v_toggle_guns_mode"})), &mut verse);
    assert_eq!(again.look(&again.keys["G"].clone()).label, "Waffenmodus umschalten");
    let _ = std::fs::remove_dir_all(folder);
}

/// The plugin's own way to the game as a test wants it: what it takes and what it was asked to do.
#[derive(Clone, Default)]
struct FakeGame {
    sent: std::sync::Arc<std::sync::Mutex<Vec<(String, bool)>>>,
    active: std::sync::Arc<std::sync::Mutex<Vec<bool>>>,
    refuses: bool,
    remote: std::sync::Arc<std::sync::Mutex<(String, String)>>,
}

impl crate::own::Game for FakeGame {
    fn remote(&self) -> (String, bool) {
        let (address, pasted) = self.remote.lock().unwrap().clone();
        (address, !pasted.is_empty())
    }
    fn set_remote(&mut self, address: &str, pasted: &str) -> Result<(), &'static str> {
        *self.remote.lock().unwrap() = (address.to_string(), pasted.to_string());
        Ok(())
    }
    fn set_active(&mut self, on: bool) {
        self.active.lock().unwrap().push(on);
    }
    fn state(&mut self, _lang: Lang) -> State {
        let mut fields = serde_json::Map::new();
        fields.insert(streamdeck::FIELD_HEALTH.into(), streamdeck::health_value(Some((73.0, 100.0))));
        fields.insert(
            "spielaktion".into(),
            json!({"gesperrt": null, "ueber_spiel": ["v_toggle_cabin_lights", "v_ifcs_speed_limiter_up"]}),
        );
        State { rev: 0, fields }
    }
    fn takes(&self, name: &str) -> bool {
        ["v_toggle_cabin_lights", "v_ifcs_speed_limiter_up"].contains(&name)
    }
    fn send(&mut self, name: &str, held: Option<Duration>) -> Result<(), &'static str> {
        self.sent.lock().unwrap().push((name.to_string(), held.is_some()));
        if self.refuses { Err("tm_akt_aus") } else { Ok(()) }
    }
}

#[test]
fn without_verse_kit_the_plugin_goes_to_the_game_itself_and_shows_its_values() {
    let keys = std::sync::Arc::new(FakeKeys::default());
    let game = FakeGame::default();
    let mut plugin = Plugin::new("PLUGIN", Vec::new());
    plugin.local = Some(keys.clone());
    plugin.table = crate::table::Table::factory();
    plugin.own = Some(Box::new(game.clone()));
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    plugin.on_event(&appear("L", Action::GameAction, json!({"aktion": "v_toggle_cabin_lights"})), &mut verse);
    plugin.on_event(&appear("B", Action::GameAction, json!({"aktion": "v_ifcs_speed_limiter_up"})), &mut verse);
    plugin.on_event(&appear("W", Action::GameAction, json!({"aktion": "v_power_toggle_weapons"})), &mut verse);
    plugin.on_event(&appear("H", Action::Health, json!({})), &mut verse);
    plugin.on_event(&appear("O", Action::Overlay, json!({})), &mut verse);
    // While VerseKit answers, everything goes to it and the plugin leaves the game alone.
    plugin.on_event(&json!({"event": "keyDown", "context": "L"}), &mut verse);
    plugin.on_event(&json!({"event": "keyUp", "context": "L"}), &mut verse);
    assert!(game.sent.lock().unwrap().is_empty());
    assert!(game.active.lock().unwrap().iter().all(|on| !on));
    verse.away = true;
    plugin.poll(&mut verse);
    assert_eq!(game.active.lock().unwrap().last(), Some(&true));
    let commands = verse.commands.len();
    for context in ["L", "B", "W"] {
        let out = plugin.on_event(&json!({"event": "keyDown", "context": context}), &mut verse);
        assert!(events(&out, "showAlert").is_empty(), "{context}: {out:?}");
        plugin.on_event(&json!({"event": "keyUp", "context": context}), &mut verse);
    }
    assert_eq!(
        *game.sent.lock().unwrap(),
        [("v_toggle_cabin_lights".to_string(), false), ("v_ifcs_speed_limiter_up".to_string(), true)],
        "one over the game at once, one with the time it was held"
    );
    let downs = keys.downs();
    assert!(!downs.is_empty(), "what the game does not take is still a key");
    assert_eq!(verse.commands.len(), commands, "nothing went to VerseKit");
    let health = plugin.look(&plugin.keys["H"].clone());
    assert!(health.icon != "unplug", "the value of the game shows without VerseKit: {health:?}");
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "H"}), &mut verse);
    assert!(events(&out, "showAlert").is_empty(), "{out:?}");
    assert_eq!(plugin.look(&plugin.keys["O"].clone()).icon, "unplug", "a key of VerseKit needs VerseKit");
    // VerseKit is back: the plugin stops reading.
    verse.away = false;
    plugin.poll(&mut verse);
    assert_eq!(game.active.lock().unwrap().last(), Some(&false));
}

/// The picker offers every action of the game, with a name in both languages, also without VerseKit.
#[test]
fn the_picker_offers_every_action_of_the_game() {
    use versekit_core::telemetry::action::{HELD_DOWN, USUALLY_LISTED};
    let areas: std::collections::BTreeSet<&str> =
        crate::game_actions::AREAS.iter().flat_map(|(_, names)| names.iter().copied()).collect();
    let known: std::collections::BTreeSet<&str> = USUALLY_LISTED.iter().chain(HELD_DOWN).copied().collect();
    assert_eq!(areas, known);
    assert_eq!(areas.len(), 193);
    for name in &areas {
        for lang in [Lang::De, Lang::En] {
            assert!(streamdeck::short_name(name, lang).is_some(), "{name} has no short name in {lang:?}");
        }
    }
    let mut plugin = Plugin::new("PLUGIN", Vec::new());
    let mut verse = FakeVerse::new();
    verse.away = true;
    plugin.poll(&mut verse);
    plugin.on_event(&appear("G", Action::GameAction, json!({})), &mut verse);
    let out = plugin.on_event(
        &json!({"event": "propertyInspectorDidAppear", "context": "G", "action": Action::GameAction.uuid()}),
        &mut verse,
    );
    let offered = events(&out, "sendToPropertyInspector")[0]["payload"]["aktionen"].as_array().expect("list").clone();
    let ids: std::collections::BTreeSet<&str> = offered.iter().filter_map(|a| a["id"].as_str()).collect();
    assert_eq!(ids, known);
    let lights = offered.iter().find(|a| a["id"] == "v_lights_off").expect("lights");
    assert_eq!(lights["art"], "spiel");
    assert_eq!(lights["sendbar"], true);
    let talk = offered.iter().find(|a| a["id"] == "foip_pushtotalk").expect("talk");
    assert_eq!(talk["art"], "nicht_belegt", "what is held down needs its key");
}

#[test]
fn a_game_that_refuses_presses_no_key_instead() {
    let keys = std::sync::Arc::new(FakeKeys::default());
    let game = FakeGame { refuses: true, ..FakeGame::default() };
    let mut plugin = Plugin::new("PLUGIN", Vec::new());
    plugin.local = Some(keys.clone());
    plugin.own = Some(Box::new(game.clone()));
    let mut verse = FakeVerse::new();
    verse.away = true;
    plugin.poll(&mut verse);
    plugin.on_event(&appear("L", Action::GameAction, json!({"aktion": "v_toggle_cabin_lights"})), &mut verse);
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "L"}), &mut verse);
    assert_eq!(events(&out, "showAlert").len(), 1, "{out:?}");
    plugin.on_event(&json!({"event": "keyUp", "context": "L"}), &mut verse);
    assert!(keys.downs().is_empty());
    assert_eq!(game.sent.lock().unwrap().len(), 1);
}

#[test]
fn without_any_kept_keys_a_game_action_presses_its_factory_key_with_its_short_name() {
    let keys = std::sync::Arc::new(FakeKeys::default());
    let mut plugin = Plugin::new("PLUGIN", Vec::new());
    plugin.local = Some(keys.clone());
    let mut verse = FakeVerse::new();
    verse.away = true;
    plugin.poll(&mut verse);
    plugin.on_event(&appear("W", Action::GameAction, json!({"aktion": "v_power_toggle_weapons"})), &mut verse);
    plugin.on_event(
        &appear("E", Action::GameAction, json!({"aktion": "v_engineering_assignment_engine_decrease"})),
        &mut verse,
    );
    plugin.on_event(&appear("A", Action::GameAction, json!({"aktion": "ammoRepool"})), &mut verse);
    let look = plugin.look(&plugin.keys["A"].clone());
    assert_eq!(
        look.label,
        versekit_core::streamdeck::written("MUNITION BÜNDELN", Lang::De),
        "the German short name the plugin brings"
    );
    assert!(look.badge.is_none(), "{look:?}");
    for context in ["W", "E"] {
        plugin.on_event(&json!({"event": "keyDown", "context": context}), &mut verse);
        plugin.on_event(&json!({"event": "keyUp", "context": context}), &mut verse);
    }
    assert_eq!(keys.downs(), ["p", "lalt", "f6"], "the factory keys, Alt before F6");
    // An action the factory gives no key and nothing was kept for: it needs VerseKit once, and says so.
    plugin.on_event(&appear("N", Action::GameAction, json!({"aktion": "v_toggle_guns_mode"})), &mut verse);
    assert_eq!(plugin.look(&plugin.keys["N"].clone()).badge.expect("badge").word, "Kein VerseKit");
}

/// 5.0 takes the mode keys only tapped (LIVE pressed): the plugin, not knowing the channel, taps the factory key of
/// the industrial mode by itself, however long the key of the deck is held.
#[test]
fn without_verse_kit_a_mode_key_is_let_go_before_the_tap_limit_while_the_deck_key_is_held() {
    let keys = std::sync::Arc::new(FakeKeys::default());
    let mut plugin = Plugin::new("PLUGIN", Vec::new());
    plugin.local = Some(keys.clone());
    let start = Instant::now();
    plugin.fixed_now = Some(start);
    let mut verse = FakeVerse::new();
    verse.away = true;
    plugin.poll(&mut verse);
    let timing = plugin.table.get("v_cycle_industrial_mode").map(|e| e.timing);
    assert_eq!(timing, Some(versekit_core::controls::Timing::Within(250)), "the factory key taps");
    plugin.on_event(&appear("M", Action::GameAction, json!({"aktion": "v_cycle_industrial_mode"})), &mut verse);
    let ups = || keys.sent.lock().unwrap().iter().filter(|e| e.up).count();
    plugin.on_event(&json!({"event": "keyDown", "context": "M"}), &mut verse);
    assert_eq!((keys.downs(), ups()), (vec!["m".to_string()], 0));
    plugin.fixed_now = Some(start + Duration::from_millis(220));
    plugin.tick(&mut verse);
    assert_eq!(ups(), 1, "let go before 250 ms, the finger still on the key");
    plugin.fixed_now = Some(start + Duration::from_millis(1000));
    plugin.on_event(&json!({"event": "keyUp", "context": "M"}), &mut verse);
    assert_eq!(ups(), 1, "the late up of the deck sends nothing more");
}

#[test]
fn a_page_key_opens_its_page_and_an_unknown_page_warns_without_sending() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::Page, json!({"seite": "hf_bergbau"})), &mut verse);
    plugin.on_event(&appear("K2", Action::Page, json!({"seite": "gibt_es_nicht"})), &mut verse);
    assert_eq!(plugin.look(&plugin.keys["K1"].clone()).label, language::t_in(Lang::De, "hf_bergbau"));
    let unknown = plugin.look(&plugin.keys["K2"].clone());
    assert_eq!(unknown.icon, "triangle-alert");
    plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "K2"}), &mut verse);
    assert_eq!(events(&out, "showAlert").len(), 1);
    assert_eq!(without(&verse.commands), vec![Command::Page("hf_bergbau".into())]);
}

#[test]
fn a_refused_command_shows_a_warning() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::RefineryScan, json!({})), &mut verse);
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    assert_eq!(events(&out, "showOk").len(), 1);
    verse.refuse = true;
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    assert_eq!(events(&out, "showAlert").len(), 1);
}

#[test]
fn a_key_of_the_profiles_shows_its_short_name_symbol_and_colour_and_the_binding_below() {
    let (mut plugin, mut verse) = ready();
    let settings =
        json!({"aktion": "v_lights", "name": "Licht!", "symbol": "door-open", "farbe": "rot", "taste_anzeigen": true});
    plugin.on_event(&appear("K1", Action::GameAction, settings), &mut verse);
    let look = plugin.look(&plugin.keys["K1"].clone());
    assert_eq!((look.label.as_str(), look.icon, look.colour), ("Licht!", "door-open", Some("rot")), "the profile wins");
    assert_eq!(look.badge.expect("badge").word, "Alt rechts + Y", "the key asked for stays below the short name");
    // What is unknown or empty stays as the action draws it: the long name of the game, the symbol and the colour
    // the profiles give this action.
    let wrong = json!({"aktion": "v_lights", "name": " ", "symbol": "gibt-es-nicht", "farbe": "warnung"});
    plugin.on_event(&appear("K2", Action::GameAction, wrong), &mut verse);
    let look = plugin.look(&plugin.keys["K2"].clone());
    assert_eq!((look.label.as_str(), look.icon, look.colour), ("Licht", "sun", Some("gelb")));
    // A key that cannot be pressed keeps its short name and says why in the word below.
    let settings = json!({"aktion": "v_toggle_mining_laser_type", "name": "Laser", "symbol": "zap", "farbe": "pink"});
    plugin.on_event(&appear("K3", Action::GameAction, settings), &mut verse);
    let look = plugin.look(&plugin.keys["K3"].clone());
    assert_eq!(look.label, "Laser");
    assert_eq!(look.badge.expect("badge").tone, Tone::Warning);
}

#[test]
fn every_symbol_and_colour_a_shipped_profile_names_is_one_the_plugin_draws() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    for entry in std::fs::read_dir(&folder).expect("profiles").flatten() {
        if entry.path().extension().and_then(|e| e.to_str()) != Some("streamDeckProfile") {
            continue;
        }
        let bytes = std::fs::read(entry.path()).expect("profile");
        for entry_in in versekit_core::zip::entries(&bytes).expect("zip") {
            if !entry_in.name.to_ascii_lowercase().ends_with("/manifest.json") {
                continue;
            }
            let page: Value =
                serde_json::from_slice(&versekit_core::zip::read(&bytes, &entry_in).expect("read")).unwrap_or_default();
            for controller in page["Controllers"].as_array().into_iter().flatten() {
                for action in controller["Actions"].as_object().into_iter().flat_map(|m| m.values()) {
                    if let Some(symbol) = action["Settings"]["symbol"].as_str() {
                        assert!(
                            crate::render::known_icon(symbol).is_some(),
                            "{:?}: symbol {symbol}",
                            entry.file_name()
                        );
                    }
                    if let Some(colour) = action["Settings"]["farbe"].as_str() {
                        assert!(
                            crate::paint::style().key_colour(colour).is_some(),
                            "{:?}: farbe {colour}",
                            entry.file_name()
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn no_shipped_profile_presses_an_action_the_game_takes_no_key_for_or_a_helmet_the_game_does_not_take() {
    // The toggles of mining and salvage have keyboard="" (the game drops a keyboard line there), so they press M.
    // The game takes `toggleEquipHelmet` over its telemetry, `toggleAttachHelmet` only by key.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let mut wrong = Vec::new();
    let mut industrial = 0;
    for entry in std::fs::read_dir(&folder).expect("profiles").flatten() {
        if entry.path().extension().and_then(|e| e.to_str()) != Some("streamDeckProfile") {
            continue;
        }
        let bytes = std::fs::read(entry.path()).expect("profile");
        for entry_in in versekit_core::zip::entries(&bytes).expect("zip") {
            if !entry_in.name.to_ascii_lowercase().ends_with("/manifest.json") {
                continue;
            }
            let text =
                String::from_utf8_lossy(&versekit_core::zip::read(&bytes, &entry_in).expect("read")).into_owned();
            for old in ["\"v_toggle_mining_mode\"", "\"v_toggle_salvage_mode\"", "\"toggleAttachHelmet\""] {
                if text.contains(old) {
                    wrong.push(format!("{:?}: {old}", entry.file_name()));
                }
            }
            industrial += text.matches("\"v_cycle_industrial_mode\"").count();
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(industrial >= 24, "mining and salvage on every device and language press M: {industrial}");
}

#[test]
fn lock_target_stands_on_the_first_part_of_dogfight_on_the_devices_with_parts() {
    // „Ziel sperren“ stands on the first dogfight part of MK.2, Neo and Mini, „Raketen +“ behind it.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    for device in ["MK2", "Neo", "Mini"] {
        for lang in ["DE", "EN"] {
            let bytes = std::fs::read(super::edition5::old_profile_path(
                &folder,
                &format!("VerseKit-StreamDeck-{device}-{lang}.streamDeckProfile"),
            ))
            .expect("profile");
            let mut pages = Vec::new();
            for entry in versekit_core::zip::entries(&bytes).expect("zip") {
                if !entry.name.to_ascii_lowercase().ends_with("/manifest.json") {
                    continue;
                }
                let page: Value = serde_json::from_slice(&versekit_core::zip::read(&bytes, &entry).expect("read"))
                    .unwrap_or_default();
                let locks = page["Controllers"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .flat_map(|c| c["Actions"].as_object().into_iter().flat_map(|m| m.values()))
                    .any(|a| a["Settings"]["aktion"] == "v_target_lock_selected");
                if locks {
                    pages.push(page["Name"].as_str().unwrap_or("").to_string());
                }
            }
            assert_eq!(pages, ["Dogfight 1"], "{device} {lang}");
        }
    }
}

/// The game actions VerseKit was told to press, without the reports.
fn game_presses(verse: &FakeVerse) -> Vec<(String, Phase)> {
    verse
        .commands
        .iter()
        .filter_map(|c| match c {
            Command::GameAction { action, phase } => Some((action.clone(), *phase)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_dangerous_game_action_goes_to_the_game_only_after_it_was_held_for_a_second() {
    let start = Instant::now();
    let (mut plugin, mut verse) = ready();
    plugin.fixed_now = Some(start);
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights", "gefaehrlich": true})), &mut verse);
    let look = plugin.look(&plugin.keys["K1"].clone());
    assert_eq!(look.badge.expect("badge").word, "HALTEN", "the key says it must be held");
    let mut pictures =
        events(&plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse), "setImage").len();
    assert!(game_presses(&verse).is_empty(), "nothing sent on the press");
    // The ring fills: a picture at most every 75 ms, nothing sent before the second.
    for ms in (25..1000).step_by(25) {
        plugin.fixed_now = Some(start + Duration::from_millis(ms));
        pictures += events(&plugin.tick(&mut verse), "setImage").len();
    }
    assert!(game_presses(&verse).is_empty(), "nothing sent before the second");
    assert!((5..=14).contains(&pictures), "{pictures} pictures in the first second");
    plugin.fixed_now = Some(start + HOLD);
    plugin.tick(&mut verse);
    assert_eq!(game_presses(&verse), vec![("v_lights".to_string(), Phase::Down)], "held for a second: pressed");
    plugin.on_event(&json!({"event": "keyUp", "context": "K1"}), &mut verse);
    assert_eq!(game_presses(&verse).last(), Some(&("v_lights".to_string(), Phase::Up)), "let go with the key");
    assert!(!plugin.busy());
}

#[test]
fn a_dangerous_game_action_let_go_too_early_sends_nothing_and_says_hold() {
    let start = Instant::now();
    let (mut plugin, mut verse) = ready();
    plugin.fixed_now = Some(start);
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights", "gefaehrlich": true})), &mut verse);
    plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    plugin.fixed_now = Some(start + Duration::from_millis(400));
    plugin.tick(&mut verse);
    let out = plugin.on_event(&json!({"event": "keyUp", "context": "K1"}), &mut verse);
    assert_eq!(events(&out, "showAlert").len(), 1);
    assert_eq!(events(&out, "setImage").len(), 1, "the key says HALTEN in the colour of warnings");
    // Long after: still nothing sent, and the key is at rest again.
    for ms in (500..3000).step_by(100) {
        plugin.fixed_now = Some(start + Duration::from_millis(ms));
        plugin.tick(&mut verse);
    }
    assert!(game_presses(&verse).is_empty(), "{:?}", verse.commands);
    assert!(!plugin.busy(), "the hint is gone");
}

#[test]
fn the_press_of_a_dangerous_dial_waits_for_the_second_too_and_turning_does_not() {
    let start = Instant::now();
    let (mut plugin, mut verse) = ready();
    plugin.fixed_now = Some(start);
    let settings = json!({"aktion_links": "v_shield_down", "aktion_rechts": "v_shield_up", "aktion_druck": "v_lights", "gefaehrlich": true});
    plugin.on_event(&dial("R1", settings), &mut verse);
    plugin.on_event(&json!({"event": "dialRotate", "context": "R1", "payload": {"ticks": 1}}), &mut verse);
    assert_eq!(game_presses(&verse).len(), 2, "turning goes at once");
    plugin.on_event(&json!({"event": "dialDown", "context": "R1"}), &mut verse);
    plugin.fixed_now = Some(start + Duration::from_millis(500));
    plugin.tick(&mut verse);
    assert_eq!(game_presses(&verse).len(), 2, "the press waits");
    plugin.fixed_now = Some(start + HOLD);
    plugin.tick(&mut verse);
    plugin.on_event(&json!({"event": "dialUp", "context": "R1"}), &mut verse);
    let presses = game_presses(&verse);
    assert_eq!(&presses[2..], [("v_lights".to_string(), Phase::Down), ("v_lights".to_string(), Phase::Up)]);
}

#[test]
fn a_game_action_without_a_look_of_its_own_takes_the_one_of_the_profiles_or_of_its_actionmap() {
    let (mut plugin, mut verse) = ready();
    verse.bindings["aktionen"].as_array_mut().expect("list").extend([
        json!({"id": "v_power_toggle_shields", "art": "tastatur", "taste": "F7", "name": "Schilde an/aus", "gruppe": "Energie", "karte": "spaceship_power"}),
        json!({"id": "v_power_preset_front", "art": "tastatur", "taste": "F8", "name": "Vorne", "gruppe": "Energie", "karte": "spaceship_power"}),
        json!({"id": "v_flycam", "art": "tastatur", "taste": "F9", "name": "Kamera", "gruppe": "Kamera", "karte": "flycam"}),
    ]);
    verse.set("belegung_stand", json!("b"));
    plugin.poll(&mut verse);
    let look_of = |plugin: &mut Plugin, verse: &mut FakeVerse, action: &str| {
        plugin.on_event(&appear("K1", Action::GameAction, json!({ "aktion": action })), verse);
        let look = plugin.look(&plugin.keys["K1"].clone());
        (look.icon, look.colour)
    };
    assert_eq!(
        look_of(&mut plugin, &mut verse, "v_power_toggle_shields"),
        ("shield-half", Some("blau")),
        "as in the profiles"
    );
    assert_eq!(look_of(&mut plugin, &mut verse, "v_power_preset_front"), ("zap", Some("blau")), "by its actionmap");
    assert_eq!(
        look_of(&mut plugin, &mut verse, "v_flycam"),
        (Action::GameAction.icon(), None),
        "nothing known: as before"
    );
    let dial = plugin.on_event(&dial("R1", json!({"aktion_links": "v_power_toggle_shields"})), &mut verse);
    assert_eq!(events(&dial, "setFeedback").len(), 1, "a dial is drawn with it too");
}

#[test]
fn eject_self_destruct_emergency_exit_and_all_power_wait_for_the_hold_unless_the_profile_says_no() {
    let start = Instant::now();
    let (mut plugin, mut verse) = ready();
    plugin.fixed_now = Some(start);
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_self_destruct"})), &mut verse);
    plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    assert!(game_presses(&verse).is_empty(), "dangerous by itself: nothing sent on the press");
    plugin.fixed_now = Some(start + HOLD);
    plugin.tick(&mut verse);
    plugin.on_event(&json!({"event": "keyUp", "context": "K1"}), &mut verse);
    assert_eq!(game_presses(&verse).len(), 2, "held for the second: down and up");
    verse.commands.clear();
    plugin.on_event(&appear("K2", Action::GameAction, json!({"aktion": "v_eject", "gefaehrlich": false})), &mut verse);
    plugin.on_event(&json!({"event": "keyDown", "context": "K2"}), &mut verse);
    assert_eq!(game_presses(&verse), vec![("v_eject".to_string(), Phase::Down)], "the profile said no: at once");
    plugin.on_event(&json!({"event": "keyUp", "context": "K2"}), &mut verse);
    for action in ["v_eject", "v_emergency_exit", "v_jettison_volatile_cargo", "v_self_destruct"] {
        plugin.on_event(&appear("K3", Action::GameAction, json!({ "aktion": action })), &mut verse);
        assert!(Plugin::dangerous(&plugin.keys["K3"].clone()), "{action}");
    }
    plugin.on_event(&dial("R1", json!({"aktion_links": "v_shield_down", "aktion_druck": "v_eject"})), &mut verse);
    assert!(Plugin::dangerous(&plugin.keys["R1"].clone()), "the push of a dial");
    plugin.on_event(&dial("R2", json!({"aktion_links": "v_eject"})), &mut verse);
    assert!(!Plugin::dangerous(&plugin.keys["R2"].clone()), "turning is never held");
}

/// The mode key presses SCM while the ship is in NAV and NAV otherwise, also when the mode is not known.
#[test]
fn the_mode_key_switches_between_nav_and_scm_by_the_mode_shown() {
    let settings = json!({"wert": "modus", "aktion": "v_master_mode_set_nav", "aktion_zweite": "v_master_mode_set_scm",
                          "aktion_bei": "tm_c_nav"});
    let pressed = |mode: Option<&str>| {
        let (mut plugin, mut verse) = ready();
        verse.bindings["aktionen"].as_array_mut().expect("list").extend([
            json!({"id": "v_master_mode_set_nav", "art": "tastatur", "taste": "F1", "name": "NAV", "gruppe": "Schiff"}),
            json!({"id": "v_master_mode_set_scm", "art": "tastatur", "taste": "F2", "name": "SCM", "gruppe": "Schiff"}),
        ]);
        verse.set("belegung_stand", json!("b"));
        plugin.poll(&mut verse);
        plugin.on_event(&appear("M1", Action::Telemetry, settings.clone()), &mut verse);
        if let Some(mode) = mode {
            verse.set(
                streamdeck::FIELD_TELEMETRY,
                json!({"modus": {"wert": "x", "kurz": "x", "anteil": null, "auswahl": mode}}),
            );
            plugin.poll(&mut verse);
        }
        verse.commands.clear();
        plugin.on_event(&json!({"event": "keyDown", "context": "M1"}), &mut verse);
        verse.commands.iter().find_map(|c| match c {
            Command::GameAction { action, phase: Phase::Down } => Some(action.clone()),
            _ => None,
        })
    };
    assert_eq!(pressed(Some("tm_c_nav")).as_deref(), Some("v_master_mode_set_scm"), "from NAV to SCM");
    assert_eq!(pressed(Some("tm_c_scm")).as_deref(), Some("v_master_mode_set_nav"), "from SCM to NAV");
    assert_eq!(pressed(None).as_deref(), Some("v_master_mode_set_nav"), "no mode known: NAV");
}

#[test]
fn a_game_action_follows_the_key_down_and_up() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    let look = plugin.look(&plugin.keys["K1"].clone());
    assert_eq!(look.label, "Licht");
    assert_eq!(look.badge, None, "a key that works shows only its name");
    plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    plugin.on_event(&json!({"event": "keyUp", "context": "K1"}), &mut verse);
    assert_eq!(
        without(&verse.commands),
        vec![
            Command::GameAction { action: "v_lights".into(), phase: Phase::Down },
            Command::GameAction { action: "v_lights".into(), phase: Phase::Up },
        ]
    );
    assert!(verse.commands.contains(&Command::GameActionsInUse(vec!["v_lights".into()])), "VerseKit learns the action");
}

#[test]
fn a_key_held_with_alt_gr_says_unsafe_in_the_colour_of_warnings_whether_the_key_is_shown_or_not() {
    let (mut plugin, mut verse) = ready();
    verse.bindings = json!({"aktionen": [
        {"id": "v_quantum", "art": "tastatur", "taste": "Alt rechts + B", "unsicher": true, "name": "Quantum", "gruppe": "Flug"},
        {"id": "v_gear", "art": "tastatur", "taste": "N", "name": "Fahrwerk", "gruppe": "Flug"}
    ]});
    verse.set("belegung_stand", json!("u"));
    plugin.poll(&mut verse);
    for shown in [false, true] {
        plugin.on_event(
            &appear("K1", Action::GameAction, json!({"aktion": "v_quantum", "taste_anzeigen": shown})),
            &mut verse,
        );
        let look = plugin.look(&plugin.keys["K1"].clone());
        let badge = look.badge.expect("badge");
        assert_eq!(
            (badge.word.as_str(), badge.tone, look.icon_tone),
            ("Alt Gr unsicher", Tone::Warning, Tone::Warning)
        );
    }
    plugin.on_event(&appear("K2", Action::GameAction, json!({"aktion": "v_gear"})), &mut verse);
    assert_eq!(plugin.look(&plugin.keys["K2"].clone()).badge, None, "a safe key keeps the line empty");
}

#[test]
fn the_switch_of_verse_kit_shows_the_key_on_every_game_action_key_and_the_warnings_stay() {
    let (mut plugin, mut verse) = ready();
    verse.bindings = json!({"aktionen": [
        {"id": "v_gear", "art": "tastatur", "taste": "N", "name": "Fahrwerk", "gruppe": "Flug"},
        {"id": "v_lights", "art": "tastatur", "taste": "L", "name": "Licht", "gruppe": "Schiff"},
        {"id": "v_quantum", "art": "tastatur", "taste": "Alt rechts + B", "unsicher": true, "name": "Quantum", "gruppe": "Flug"},
        {"id": "v_free", "art": "nicht_belegt", "taste": "", "name": "Frei", "gruppe": "Flug"}
    ]});
    verse.set("belegung_stand", json!("t"));
    plugin.poll(&mut verse);
    for (context, action) in [("K1", "v_gear"), ("K2", "v_lights"), ("K3", "v_quantum"), ("K4", "v_free")] {
        plugin.on_event(&appear(context, Action::GameAction, json!({"aktion": action})), &mut verse);
    }
    let badge = |plugin: &Plugin, context: &str| plugin.look(&plugin.keys[context].clone()).badge.map(|b| b.word);
    // Off (the default): no key below the name.
    assert_eq!((badge(&plugin, "K1"), badge(&plugin, "K2")), (None, None));
    // On: every game action key shows its key; the warnings stay as they are.
    verse.set(streamdeck::FIELD_KEYS_SHOWN, json!(true));
    plugin.poll(&mut verse);
    assert_eq!(badge(&plugin, "K1").as_deref(), Some("N"));
    assert_eq!(badge(&plugin, "K2").as_deref(), Some("L"));
    assert_eq!(badge(&plugin, "K3").as_deref(), Some("Alt Gr unsicher"), "the warning of Alt Gr stays");
    assert_eq!(
        badge(&plugin, "K4").as_deref(),
        Some(language::t_in(Lang::De, "sd_ga_nicht_belegt").as_str()),
        "unbound stays"
    );
    // A key that chose not to show it keeps that choice while all keys show theirs.
    plugin.on_event(
        &appear("K6", Action::GameAction, json!({"aktion": "v_lights", "taste_anzeigen": false})),
        &mut verse,
    );
    assert_eq!(badge(&plugin, "K6"), None, "the choice of the key goes before the choice for all keys");
    // Off again: only a key that asks for it itself.
    verse.set(streamdeck::FIELD_KEYS_SHOWN, json!(false));
    plugin
        .on_event(&appear("K5", Action::GameAction, json!({"aktion": "v_lights", "taste_anzeigen": true})), &mut verse);
    plugin.poll(&mut verse);
    assert_eq!((badge(&plugin, "K2"), badge(&plugin, "K5").as_deref()), (None, Some("L")));
}

#[test]
fn the_property_inspector_learns_the_choice_for_all_keys_to_show_it_on_a_key_without_its_own() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    let all = |plugin: &mut Plugin, verse: &mut FakeVerse| {
        let out = plugin.on_event(&json!({"event": "propertyInspectorDidAppear", "context": "K1"}), verse);
        out[0]["payload"]["taste_alle"].clone()
    };
    assert_eq!(all(&mut plugin, &mut verse), json!(false), "off unless VerseKit says otherwise");
    verse.set(streamdeck::FIELD_KEYS_SHOWN, json!(true));
    plugin.poll(&mut verse);
    assert_eq!(all(&mut plugin, &mut verse), json!(true));
}

#[test]
fn the_switch_to_show_the_keys_is_kept_and_holds_without_verse_kit_also_after_a_new_start() {
    let folder =
        std::env::temp_dir().join(format!("versekit-sd-tasten-anzeigen-{}", versekit_core::testdir::run_tag()));
    std::fs::create_dir_all(&folder).expect("folder");
    let file = folder.join(versekit_core::streamdeck::KEY_TABLE_FILE);
    let mut plugin = Plugin::new("PLUGIN", Vec::new());
    let keys = std::sync::Arc::new(FakeKeys::default());
    plugin.table_file = Some(file.clone());
    plugin.local = Some(keys.clone());
    let mut verse = FakeVerse::new();
    verse.bindings = json!({"aktionen": [
        {"id": "v_toggle_guns_mode", "art": "tastatur", "taste": "Strg rechts + Num 4", "eingabe": "rctrl+np_4", "halten": "folgen", "name": "Waffenmodus umschalten", "karte": "seat_general"}
    ]});
    verse.set(streamdeck::FIELD_KEYS_SHOWN, json!(true));
    plugin.poll(&mut verse);
    plugin.on_event(&appear("G", Action::GameAction, json!({"aktion": "v_toggle_guns_mode"})), &mut verse);
    let badge = |plugin: &Plugin| plugin.look(&plugin.keys["G"].clone()).badge.map(|b| b.word);
    assert!(badge(&plugin).is_some(), "the key below the name");
    // VerseKit is closed: the line stays.
    verse.away = true;
    plugin.poll(&mut verse);
    assert!(badge(&plugin).is_some_and(|k| k.contains("4")), "without VerseKit: {:?}", badge(&plugin));
    // The plugin starts anew while VerseKit is away: the line stays as the switch was last.
    let mut again = Plugin::new("PLUGIN", Vec::new());
    again.table = crate::table::Table::load(Some(&file), None);
    again.table_file = Some(file.clone());
    again.local = Some(keys);
    again.poll(&mut verse);
    again.on_event(&appear("G", Action::GameAction, json!({"aktion": "v_toggle_guns_mode"})), &mut verse);
    assert!(badge(&again).is_some_and(|k| k.contains("4")), "after a new start without VerseKit: {:?}", badge(&again));
    // Switched off in VerseKit: kept too.
    verse.away = false;
    verse.set(streamdeck::FIELD_KEYS_SHOWN, json!(false));
    again.poll(&mut verse);
    assert!(!crate::table::Table::load(Some(&file), None).keys_shown, "off is kept");
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_game_action_off_the_keyboard_says_why_and_sends_nothing() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_toggle_mining_laser_type"})), &mut verse);
    plugin.on_event(&appear("K2", Action::GameAction, json!({"aktion": "gibt_es_nicht"})), &mut verse);
    let mouse = plugin.look(&plugin.keys["K1"].clone());
    assert_eq!((mouse.icon, mouse.badge.expect("badge").word.as_str()), ("mouse", "Nur Maus"));
    let unknown = plugin.look(&plugin.keys["K2"].clone());
    assert_eq!(unknown.icon, "circle-question-mark");
    for context in ["K1", "K2"] {
        let out = plugin.on_event(&json!({"event": "keyDown", "context": context}), &mut verse);
        assert_eq!(events(&out, "showAlert").len(), 1, "{context}");
        plugin.on_event(&json!({"event": "keyUp", "context": context}), &mut verse);
    }
    // Nothing goes to the game. The key that lacks its binding on the keyboard opens the page where it is put in;
    // the action the game does not know opens nothing.
    assert_eq!(without(&verse.commands), vec![Command::Page(streamdeck::PAGE_KEYS.into())], "{:?}", verse.commands);
}

#[test]
fn a_key_without_a_binding_opens_the_page_of_the_keys_on_every_way_it_is_pressed() {
    let (mut plugin, mut verse) = ready();
    verse.bindings = json!({"aktionen": [
        {"id": "v_frei", "art": "nicht_belegt", "taste": "", "name": "Fadenkreuz", "gruppe": "Ziele"},
        {"id": "v_stick", "art": "nur_joystick", "taste": "", "name": "Raketen", "gruppe": "Waffen"}
    ]});
    verse.set("belegung_stand", json!("b"));
    plugin.poll(&mut verse);
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_frei"})), &mut verse);
    plugin.on_event(&appear("K2", Action::GameAction, json!({"aktion": "v_stick", "umschalter": true})), &mut verse);
    plugin.on_event(&dial("R1", json!({"aktion_links": "v_frei", "aktion_rechts": "v_frei"})), &mut verse);
    let look = plugin.look(&plugin.keys["K1"].clone());
    let badge = look.badge.expect("badge");
    assert_eq!((look.icon, badge.word.as_str(), badge.tone), ("keyboard-off", "Nicht belegt", Tone::Warning));
    plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    plugin.on_event(&json!({"event": "keyDown", "context": "K2"}), &mut verse);
    plugin.on_event(&json!({"event": "dialRotate", "context": "R1", "payload": {"ticks": 1}}), &mut verse);
    let pages: Vec<Command> = without(&verse.commands);
    assert_eq!(pages, vec![Command::Page(streamdeck::PAGE_KEYS.into()); 3], "a key, a counted switch, a dial");
    assert!(streamdeck::page_allowed(streamdeck::PAGE_KEYS));
}

#[test]
fn a_game_action_the_game_takes_through_its_telemetry_needs_no_rights_and_no_binding_and_says_so() {
    let (mut plugin, mut verse) = ready();
    // Under administrator rights and for an action with no key on the keyboard: through the game it works.
    verse.set("spielaktion", json!({"gesperrt": "admin", "ueber_spiel": ["v_lights", "v_atc_request"]}));
    plugin.poll(&mut verse);
    for (context, action) in [("K1", "v_lights"), ("K2", "v_atc_request")] {
        plugin.on_event(&appear(context, Action::GameAction, json!({"aktion": action})), &mut verse);
        let look = plugin.look(&plugin.keys[context].clone());
        let badge = look.badge.expect("badge");
        assert_eq!((badge.word.as_str(), badge.tone), ("Über Spiel", Tone::Accent), "{action}");
        assert_eq!(look.icon_tone, Tone::Accent, "{action}: not blocked");
        let out = plugin.on_event(&json!({"event": "keyDown", "context": context}), &mut verse);
        assert!(events(&out, "showAlert").is_empty(), "{action}");
    }
    assert!(verse.commands.contains(&Command::GameAction { action: "v_atc_request".into(), phase: Phase::Down }));
    // An action the game does not take stays as it was: blocked by the rights.
    plugin.on_event(&appear("K3", Action::GameAction, json!({"aktion": "v_shield_up"})), &mut verse);
    let blocked = plugin.look(&plugin.keys["K3"].clone());
    assert_eq!(blocked.badge.expect("badge").word, "VerseKit als Admin");
}

#[test]
fn a_game_action_the_game_refused_says_why_on_the_key_for_a_moment() {
    for (code, word) in [
        ("tm_akt_karte", "JETZT NICHT"),
        ("tm_akt_zu_schnell", "ZU SCHNELL"),
        ("tm_akt_gefiltert", "GESPERRT"),
        ("tm_akt_halten", "KEIN HALTEN"),
        ("tm_akt_fehlgeschlagen", "FEHLER"),
    ] {
        let (mut plugin, mut verse) = ready();
        verse.set("spielaktion", json!({"gesperrt": null, "ueber_spiel": ["v_lights"]}));
        plugin.poll(&mut verse);
        plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
        let start = Instant::now();
        plugin.fixed_now = Some(start);
        verse.refusal = Some(code);
        let out = plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
        assert_eq!(events(&out, "showAlert").len(), 1, "{code}");
        assert!(events(&out, "setImage").len() == 1, "{code}: the key is drawn with the word");
        // The key says the word of the answer in the colour of warnings while it lasts, and its own look after.
        let said = plugin.look_of("K1").and_then(|look| look.badge).expect("badge");
        assert_eq!((said.word.as_str(), said.tone, said.filled), (word, Tone::Warning, true), "{code}");
        assert!(plugin.busy(), "{code}: the key is drawn again when the word is over");
        plugin.fixed_now = Some(start + REPLY_HINT - Duration::from_millis(10));
        assert!(events(&plugin.tick(&mut verse), "setImage").is_empty(), "{code}: still standing");
        plugin.fixed_now = Some(start + REPLY_HINT + Duration::from_millis(10));
        let later = plugin.tick(&mut verse);
        assert!(plugin.reply_hint.is_empty(), "{code}");
        assert_eq!(events(&later, "setImage").len(), 1, "{code}: drawn again without the word");
        let own = plugin.look_of("K1").and_then(|look| look.badge).expect("badge");
        assert_eq!(own.word, "Über Spiel", "{code}");
    }
}

#[test]
fn a_refusal_that_is_not_an_answer_of_the_game_says_no_word_of_the_game() {
    let (mut plugin, mut verse) = ready();
    verse.set("spielaktion", json!({"gesperrt": null, "ueber_spiel": ["v_lights"]}));
    plugin.poll(&mut verse);
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    verse.refusal = Some("taste_unbekannt");
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    assert_eq!(events(&out, "showAlert").len(), 1);
    assert!(plugin.reply_hint.is_empty(), "no word of the game for a refusal of the rights");
}

#[test]
fn a_press_while_the_game_is_not_in_front_says_so_on_the_key() {
    let (mut plugin, mut verse) = ready();
    verse.set("spielaktion", json!({"gesperrt": null, "ueber_spiel": ["v_lights"]}));
    plugin.poll(&mut verse);
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    verse.refusal = Some("nicht_vorne");
    plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    let said = plugin.look_of("K1").and_then(|look| look.badge).expect("badge");
    assert_eq!(said.word, "SPIEL NICHT VORN");
}

#[test]
fn a_game_action_is_blocked_while_verse_kit_runs_as_admin_and_the_key_says_why() {
    let (mut plugin, mut verse) = ready();
    verse.set("spielaktion", json!({"gesperrt": "admin"}));
    plugin.poll(&mut verse);
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    let look = plugin.look(&plugin.keys["K1"].clone());
    assert_eq!((look.icon, look.badge.expect("badge").word.as_str()), ("shield-alert", "VerseKit als Admin"));
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    assert_eq!(events(&out, "showAlert").len(), 1);
    assert!(without(&verse.commands).is_empty(), "the rights block it: no page of the keys");
}

/// On Linux without the right to `/dev/uinput` the key of a game action says so in a word of its own.
#[test]
fn a_game_action_without_the_right_to_send_keys_on_linux_says_so() {
    let (mut plugin, mut verse) = ready();
    verse.set("spielaktion", json!({"gesperrt": versekit_core::linux_keys::BLOCK}));
    plugin.poll(&mut verse);
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    let look = plugin.look(&plugin.keys["K1"].clone());
    assert_eq!((look.icon, look.badge.expect("badge").word.as_str()), ("shield-alert", "Kein Tastenrecht"));
}

#[test]
fn the_inspector_of_a_game_key_tells_the_way_out_where_the_rights_block_the_keys() {
    for (lang, blocked, word) in [
        ("de", "spiel_admin", "ohne „Als Administrator ausführen“"),
        ("de", "admin", "Starte VerseKit ohne"),
        ("en", "spiel_admin", "without \"Run as administrator\""),
        ("en", "admin", "start VerseKit without"),
        ("de", "linux_rechte", "sudo usermod -aG input $USER"),
        ("en", "linux_rechte", "/etc/udev/rules.d/60-versekit-uinput.rules"),
    ] {
        let (mut plugin, mut verse) = ready();
        verse.set("sprache", json!(lang));
        plugin.poll(&mut verse);
        plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
        plugin.on_event(&appear("O1", Action::Overlay, json!({})), &mut verse);
        let hint = |plugin: &mut Plugin, verse: &mut FakeVerse, context: &str| -> String {
            let out = plugin.on_event(&json!({"event": "propertyInspectorDidAppear", "context": context}), verse);
            events(&out, "sendToPropertyInspector")[0]["payload"]["rechte"].as_str().unwrap_or("?").to_string()
        };
        assert_eq!(hint(&mut plugin, &mut verse, "K1"), "", "{lang} {blocked}: nothing blocks yet");
        verse.set("spielaktion", json!({"gesperrt": blocked}));
        plugin.poll(&mut verse);
        let said = hint(&mut plugin, &mut verse, "K1");
        assert!(said.contains(word), "{lang} {blocked}: {said}");
        assert_eq!(
            hint(&mut plugin, &mut verse, "O1"),
            "",
            "{lang} {blocked}: a key that needs no game key says nothing"
        );
    }
}

#[test]
fn a_long_name_of_the_game_gives_way_to_the_short_name_of_the_profiles_in_both_languages() {
    for (lang, long, short) in [
        ("de", "Anzahl scharfer Raketen erhöhen", "Raketen +"),
        ("de", "Anzahl scharfer Raketen", "Raketen +"),
        ("en", "Increase the number of armed missiles", "Missiles +"),
    ] {
        let (mut plugin, mut verse) = ready();
        verse.set("sprache", json!(lang));
        verse.bindings = json!({"aktionen": [
            {"id": "v_weapon_increase_max_missiles", "art": "tastatur", "taste": "F", "name": long, "gruppe": "Waffen"},
            {"id": "v_lights", "art": "tastatur", "taste": "F", "name": "Licht", "gruppe": "Schiff"},
            {"id": "v_nothing_short", "art": "tastatur", "taste": "F", "name": long, "gruppe": "Schiff"}
        ]});
        verse.set("belegung_stand", json!("b"));
        plugin.poll(&mut verse);
        for (context, action) in
            [("K1", "v_weapon_increase_max_missiles"), ("K2", "v_lights"), ("K3", "v_nothing_short")]
        {
            plugin.on_event(&appear(context, Action::GameAction, json!({"aktion": action})), &mut verse);
        }
        let label = |context: &str| plugin.look(&plugin.keys[context].clone()).label;
        assert_eq!(label("K1"), short, "{lang}: the long name does not stand large, the short one does");
        assert_eq!(label("K2"), "Licht", "{lang}: a name that fits stays");
        assert_eq!(label("K3"), long, "{lang}: no short name: the key picture shrinks it");
    }
}

#[test]
fn a_key_that_goes_away_while_held_lets_go() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    plugin.on_event(&json!({"event": "willDisappear", "context": "K1"}), &mut verse);
    assert_eq!(
        without(&verse.commands).last(),
        Some(&Command::GameAction { action: "v_lights".into(), phase: Phase::Up })
    );
}

#[test]
fn a_dial_presses_its_left_and_right_action_once_per_step() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&dial("R1", json!({"aktion_links": "v_shield_down", "aktion_rechts": "v_shield_up"})), &mut verse);
    plugin.on_event(&json!({"event": "dialRotate", "context": "R1", "payload": {"ticks": 2}}), &mut verse);
    plugin.on_event(&json!({"event": "dialRotate", "context": "R1", "payload": {"ticks": -1}}), &mut verse);
    let presses: Vec<(String, Phase)> = without(&verse.commands)
        .into_iter()
        .filter_map(|c| match c {
            Command::GameAction { action, phase } => Some((action, phase)),
            _ => None,
        })
        .collect();
    let up = |a: &str| (a.to_string(), Phase::Up);
    let down = |a: &str| (a.to_string(), Phase::Down);
    assert_eq!(
        presses,
        vec![
            down("v_shield_up"),
            up("v_shield_up"),
            down("v_shield_up"),
            up("v_shield_up"),
            down("v_shield_down"),
            up("v_shield_down")
        ]
    );
    let out = plugin.on_event(&json!({"event": "didReceiveSettings", "context": "R1", "payload": {"settings": {"aktion_links": "v_shield_down", "aktion_rechts": "v_shield_up", "aktion_druck": "v_lights"}}}), &mut verse);
    assert_eq!(events(&out, "setFeedback").len(), 1, "a dial is drawn on the strip");
}

/// A dial with the clock of the test standing at `start`.
fn dial_at(start: Instant) -> (Plugin, FakeVerse) {
    let (mut plugin, mut verse) = ready();
    plugin.fixed_now = Some(start);
    plugin.on_event(&dial("R1", json!({"aktion_links": "v_shield_down", "aktion_rechts": "v_shield_up"})), &mut verse);
    (plugin, verse)
}

#[test]
fn a_dial_is_one_picture_in_the_layout_of_the_plugin() {
    let (mut plugin, mut verse) = ready();
    let out = plugin.on_event(&dial("R1", json!({"aktion_links": "v_shield_down"})), &mut verse);
    let feedback = events(&out, "setFeedback");
    assert_eq!(feedback.len(), 1);
    let picture = feedback[0]["payload"][crate::pack::DIAL_PICTURE].as_str().expect("picture");
    assert!(picture.starts_with("data:image/png;base64,"));
    assert!(feedback[0]["payload"]["title"].is_null(), "no title of the layout of Elgato");
    let layout = crate::pack::dial_layout();
    assert_eq!(layout["items"][0]["key"], crate::pack::DIAL_PICTURE);
    assert_eq!(layout["items"][0]["rect"], json!([0, 0, 200, 100]));
}

#[test]
fn a_turn_runs_through_its_pictures_once_and_comes_to_rest() {
    let start = Instant::now();
    let (mut plugin, mut verse) = dial_at(start);
    let out = plugin.on_event(&json!({"event": "dialRotate", "context": "R1", "payload": {"ticks": 1}}), &mut verse);
    assert_eq!(events(&out, "setFeedback").len(), 1, "the first picture at once");
    assert!(plugin.busy());
    let first = events(&out, "setFeedback")[0]["payload"].clone();
    let mut pictures = 1;
    let mut last = first.clone();
    for step in 1..=10u32 {
        plugin.fixed_now = Some(start + DIAL_FRAME * step);
        for feedback in events(&plugin.tick(&mut verse), "setFeedback") {
            pictures += 1;
            last = feedback["payload"].clone();
        }
    }
    assert_ne!(first, last, "lit first, at rest last");
    assert!(!plugin.busy(), "the series has ended");
    // The lit quarter for 300 ms (the same picture, sent once), then the dial at rest.
    assert_eq!(pictures, 2, "{pictures} pictures");
    plugin.fixed_now = Some(start + DIAL_FRAME * 20);
    assert!(plugin.tick(&mut verse).is_empty(), "at rest nothing is sent");
}

#[test]
fn a_dial_never_gets_more_than_ten_pictures_a_second_and_the_last_one_comes() {
    let start = Instant::now();
    let (mut plugin, mut verse) = dial_at(start);
    let mut sent: Vec<Instant> = vec![start];
    // Thirty turns within a second, each with its own series.
    for n in 0..30u32 {
        let now = start + Duration::from_millis(u64::from(n) * 33);
        plugin.fixed_now = Some(now);
        let turn = if n % 2 == 0 { 1 } else { -1 };
        let mut out =
            plugin.on_event(&json!({"event": "dialRotate", "context": "R1", "payload": {"ticks": turn}}), &mut verse);
        out.extend(plugin.tick(&mut verse));
        sent.extend(std::iter::repeat_n(now, events(&out, "setFeedback").len()));
    }
    for step in 0..40u32 {
        let now = start + Duration::from_millis(1000 + u64::from(step) * 50);
        plugin.fixed_now = Some(now);
        sent.extend(std::iter::repeat_n(now, events(&plugin.tick(&mut verse), "setFeedback").len()));
    }
    for (i, at) in sent.iter().enumerate() {
        let within = sent[i..].iter().filter(|later| later.duration_since(*at) < Duration::from_secs(1)).count();
        assert!(within <= DIAL_RATE, "{within} pictures within a second from picture {i}");
    }
    assert!(!plugin.busy(), "everything that waited was sent in the end");
}

#[test]
fn the_objective_dial_goes_through_the_running_contracts_and_opens_the_contract_log() {
    let (mut plugin, mut verse) = ready();
    let appear = json!({"event": "willAppear", "action": Action::Objective.uuid(), "context": "A1", "device": "D1",
                        "payload": {"settings": {}, "controller": "Encoder"}});
    let empty = plugin.on_event(&appear, &mut verse);
    assert_eq!(events(&empty, "setFeedback").len(), 1, "drawn without a contract too");
    verse.set(
        streamdeck::FIELD_CONTRACTS,
        json!([
            {"titel": "Fracht", "schritt": "Fracht abholen bei Everus Harbour", "erledigt": 1, "von": 3},
            {"titel": "Jagd", "schritt": null, "erledigt": null, "von": null}
        ]),
    );
    let first = plugin.poll(&mut verse);
    let picture = |out: &[Value]| events(out, "setFeedback")[0]["payload"][crate::pack::DIAL_PICTURE].clone();
    let fracht = picture(&first);
    assert_ne!(fracht, picture(&empty), "the contract shows");
    let turned = plugin.on_event(&json!({"event": "dialRotate", "context": "A1", "payload": {"ticks": 1}}), &mut verse);
    let jagd = picture(&turned);
    assert_ne!(jagd, fracht, "the next contract");
    let back = plugin.on_event(&json!({"event": "dialRotate", "context": "A1", "payload": {"ticks": 1}}), &mut verse);
    assert_eq!(picture(&back), fracht, "round at the end");
    assert!(without(&verse.commands).is_empty(), "turning presses nothing in the game");
    plugin.on_event(&json!({"event": "dialDown", "context": "A1"}), &mut verse);
    assert_eq!(without(&verse.commands), vec![Command::Page(PAGE_CONTRACT_LOG.into())]);
    assert!(streamdeck::page_allowed(PAGE_CONTRACT_LOG));
    // The second contract is gone: the dial stands at the one that is left.
    verse.set(
        streamdeck::FIELD_CONTRACTS,
        json!([{"titel": "Fracht", "schritt": "Fracht abholen bei Everus Harbour", "erledigt": 1, "von": 3}]),
    );
    plugin.on_event(&json!({"event": "dialRotate", "context": "A1", "payload": {"ticks": 1}}), &mut verse);
    let left = plugin.poll(&mut verse);
    assert!(events(&left, "setFeedback").iter().all(|f| f["payload"][crate::pack::DIAL_PICTURE] == fracht));
}

fn info_dial(context: &str, action: Action) -> Value {
    json!({"event": "willAppear", "action": action.uuid(), "context": context, "device": "D1",
           "payload": {"settings": {}, "controller": "Encoder"}})
}

#[test]
fn the_contested_dial_counts_down_live_and_opens_the_contested_page() {
    let (mut plugin, mut verse) = ready();
    let picture = |out: &[Value]| events(out, "setFeedback")[0]["payload"][crate::pack::DIAL_PICTURE].clone();
    let none = picture(&plugin.on_event(&info_dial("C1", Action::Contested), &mut verse));
    assert_eq!(plugin.info_look(Action::Contested).value, "—", "no cycle known");
    verse.set("contested", json!({"offen": true, "sekunden": 725}));
    let open = picture(&plugin.poll(&mut verse));
    assert_ne!(open, none);
    let look = plugin.info_look(Action::Contested);
    assert_eq!((look.value.as_str(), look.line.as_str(), look.tone), ("12:05", "OFFEN", Tone::Accent));
    verse.set("contested", json!({"offen": true, "sekunden": 724}));
    let later = plugin.poll(&mut verse);
    assert_eq!(events(&later, "setFeedback").len(), 1, "every second a new picture");
    assert_ne!(picture(&later), open);
    verse.set("contested", json!({"offen": false, "sekunden": 3725}));
    plugin.poll(&mut verse);
    let look = plugin.info_look(Action::Contested);
    assert_eq!((look.value.as_str(), look.line.as_str(), look.tone), ("1:02:05", "ZU", Tone::Muted));
    plugin.on_event(&json!({"event": "dialDown", "context": "C1"}), &mut verse);
    assert_eq!(without(&verse.commands), vec![Command::Page(streamdeck::PAGE_CONTESTED.into())]);
}

/// What every display of the deck says of the hangar and the refinery for one state of VerseKit.
fn deck_says(state: &Value) -> Vec<String> {
    use versekit_core::streamdeck_panel::{self, Body};
    let (mut plugin, mut verse) = ready();
    for (field, value) in state.as_object().expect("state") {
        verse.set(field, value.clone());
    }
    plugin.on_event(&appear("K", Action::Contested, json!({})), &mut verse);
    plugin.on_event(&appear("R", Action::Refinery, json!({})), &mut verse);
    plugin.poll(&mut verse);
    let held = plugin.values().cloned();
    let dial = plugin.info_look(Action::Contested);
    let verse_dial = plugin.verse_in(held.as_ref(), "exec");
    let badge = plugin.look_of("K").and_then(|look| look.badge).expect("badge").word;
    let panel = streamdeck_panel::build(
        streamdeck_panel::Kind::Verse,
        1,
        0,
        held.as_ref(),
        versekit_core::language::Lang::De,
        &mut Default::default(),
    );
    let Body::Big(big) = panel.body else { panic!("{:?}", panel.body) };
    let ring = |context: &str| {
        let key = plugin.keys[context].clone();
        match plugin.own_value_look(&key, held.as_ref()) {
            new_keys::KeyFace::Value(value) => {
                format!("{} {:?}", value.value.unwrap_or_default(), value.share)
            }
            _ => String::new(),
        }
    };
    vec![
        dial.value,
        dial.line,
        badge,
        verse_dial.value,
        verse_dial.line,
        big.value,
        big.line.unwrap_or_default(),
        ring("K"),
        ring("R"),
    ]
}

#[test]
fn every_display_of_the_deck_names_the_hangar_and_the_time_left_alike() {
    let state = |phase: Option<&str>| {
        let mut contested = json!({"offen": false, "sekunden": 250, "fortschritt": 0.25});
        if let Some(phase) = phase {
            contested["phase"] = json!(phase);
        }
        json!({"contested": contested, "raffinerie": {"anzahl": 1, "fertig": 0, "naechste": 3725, "fortschritt": 0.5}})
    };
    assert_eq!(
        deck_says(&state(Some("reset"))),
        [
            "04:10",
            "RESET",
            "4 min · RESET",
            "04:10",
            "bis Neustart",
            "04:10",
            "RESET",
            "4:10 Some(0.25)",
            "1:02:05 Some(0.5)"
        ]
    );
    // A VerseKit that names no phase: whether it is open is all there is.
    let old = deck_says(&state(None));
    assert_eq!(old[1..3], ["ZU".to_string(), "4 min · ZU".to_string()]);
    assert_eq!(old[4], "bis offen");
    // A VerseKit that gives no progress either: the ring goes by the usual length.
    let mut bare = state(None);
    bare["contested"].as_object_mut().expect("contested").remove("fortschritt");
    assert_eq!(deck_says(&bare)[7], format!("4:10 {:?}", Some(1.0_f32 - 250.0 / 7200.0)));
}

#[test]
fn the_refinery_line_of_the_dial_is_in_the_language_of_versekit() {
    let (mut plugin, mut verse) = ready();
    verse.set("raffinerie", json!({"anzahl": 3, "fertig": 1, "naechste": 90}));
    for (lang, line) in [("de", "1/3 fertig"), ("en", "1/3 done")] {
        verse.set("sprache", json!(lang));
        plugin.poll(&mut verse);
        let held = plugin.values().cloned();
        assert_eq!(plugin.verse_in(held.as_ref(), "raffinerie").line, line, "{lang}");
    }
}

#[test]
fn the_status_dial_says_game_log_and_keys_and_opens_the_page_of_the_keys() {
    let (mut plugin, mut verse) = ready();
    let picture = |out: &[Value]| events(out, "setFeedback")[0]["payload"][crate::pack::DIAL_PICTURE].clone();
    plugin.on_event(&info_dial("S1", Action::Status), &mut verse);
    assert_eq!(plugin.info_look(Action::Status).value, "—", "VerseKit gives no readiness");
    let ready_now = streamdeck::Readiness { game_runs: true, log_found: Some(true), keys_missing: 0 };
    verse.set(streamdeck::FIELD_STATUS, ready_now.value());
    let all_good = picture(&plugin.poll(&mut verse));
    let look = plugin.info_look(Action::Status);
    assert_eq!(
        (look.value.as_str(), look.line.as_str(), look.tone),
        ("Spiel läuft", "Log ok · Tasten belegt", Tone::Accent)
    );
    let trouble = streamdeck::Readiness { game_runs: false, log_found: Some(false), keys_missing: 3 };
    verse.set(streamdeck::FIELD_STATUS, trouble.value());
    assert_ne!(picture(&plugin.poll(&mut verse)), all_good);
    let look = plugin.info_look(Action::Status);
    assert_eq!(
        (look.value.as_str(), look.line.as_str(), look.tone),
        ("Spiel aus", "Log fehlt · 3 Tasten fehlen", Tone::Warning)
    );
    verse.set("sprache", json!("en"));
    plugin.poll(&mut verse);
    assert_eq!(plugin.info_look(Action::Status).line, "Log missing · 3 keys missing");
    // One key: the singular.
    verse.set(
        streamdeck::FIELD_STATUS,
        streamdeck::Readiness { keys_missing: 1, log_found: Some(true), ..trouble }.value(),
    );
    plugin.poll(&mut verse);
    assert_eq!(plugin.info_look(Action::Status).line, "1 key missing");
    verse.set("sprache", json!("de"));
    plugin.poll(&mut verse);
    assert_eq!(plugin.info_look(Action::Status).line, "1 Taste fehlt");
    plugin.on_event(&json!({"event": "dialRotate", "context": "S1", "payload": {"ticks": 1}}), &mut verse);
    assert!(without(&verse.commands).is_empty(), "turning does nothing");
    plugin.on_event(&json!({"event": "dialDown", "context": "S1"}), &mut verse);
    assert_eq!(without(&verse.commands), vec![Command::Page(streamdeck::PAGE_KEYS.into())]);
    assert!(streamdeck::page_allowed(streamdeck::PAGE_KEYS));
}

#[test]
fn the_log_tells_once_whether_the_balance_reaches_the_plugin() {
    let (mut plugin, mut verse) = ready();
    let told = |out: &[Value]| -> Vec<String> {
        events(out, "logMessage")
            .iter()
            .filter_map(|m| m["payload"]["message"].as_str())
            .filter(|l| l.starts_with("Telemetrie:"))
            .map(String::from)
            .collect()
    };
    verse.set(streamdeck::FIELD_SHIP, streamdeck::ship_value(Some("Aegis Sabre")));
    assert_eq!(told(&plugin.poll(&mut verse)), Vec::<String>::new(), "said already when VerseKit first answered");
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry(&[("tempo", "12 m/s", None)]));
    assert_eq!(told(&plugin.poll(&mut verse)), ["Telemetrie: 1 Werte, Kontostand fehlt"]);
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry(&[("tempo", "13 m/s", None), ("schilde", "90 %", None)]));
    assert!(told(&plugin.poll(&mut verse)).is_empty(), "more values alone say nothing again");
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry(&[("tempo", "13 m/s", None), ("konto", "27,4M", None)]));
    let lines = told(&plugin.poll(&mut verse));
    assert_eq!(lines, ["Telemetrie: 2 Werte, Kontostand da"], "never the amount");
    verse.set(streamdeck::FIELD_TELEMETRY, Value::Null);
    assert_eq!(
        told(&plugin.poll(&mut verse))[0],
        "Telemetrie: keine von VerseKit (Spiel ohne Telemetrie, oder in VerseKit aus)"
    );
}

#[test]
fn an_older_balance_is_shown_muted_on_the_key_and_the_dial() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&info_dial("K1", Action::Wallet), &mut verse);
    plugin.on_event(&appear("W1", Action::Wallet, json!({})), &mut verse);
    verse.set(
        streamdeck::FIELD_TELEMETRY,
        json!({"konto": {"wert": "27,4M", "kurz": "27,4M", "anteil": null, "alt": true}}),
    );
    plugin.poll(&mut verse);
    let look = plugin.info_look(Action::Wallet);
    assert_eq!((look.value.as_str(), look.tone), ("27,4M", Tone::Muted), "the dial: the old value, muted");
    let key = plugin.look_of("W1").expect("key");
    let badge = key.badge.expect("badge");
    assert_eq!((badge.word.as_str(), badge.tone, badge.filled), ("27,4M", Tone::Muted, false));
    // A balance of the game itself is as before.
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry(&[("konto", "27,5M", None)]));
    plugin.poll(&mut verse);
    assert_eq!(plugin.info_look(Action::Wallet).tone, Tone::Accent);
    assert_eq!(
        plugin.look_of("W1").expect("key").badge.map(|b| (b.word, b.tone)),
        Some(("27,5M".into(), Tone::Accent))
    );
}

#[test]
fn the_wallet_dial_makes_nothing_up_and_the_ship_dial_shows_the_last_ship() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&info_dial("K1", Action::Wallet), &mut verse);
    let look = plugin.info_look(Action::Wallet);
    assert_eq!((look.value.as_str(), look.line.as_str()), ("—", "ohne Daten"), "no money without telemetry");
    // With the telemetry the dial and the key show the balance the game tells.
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry(&[("konto", "27,4M", None)]));
    plugin.poll(&mut verse);
    let look = plugin.info_look(Action::Wallet);
    assert_eq!((look.value.as_str(), look.line.as_str(), look.tone), ("27,4M", "Kontostand", Tone::Accent));
    plugin.on_event(&appear("W1", Action::Wallet, json!({})), &mut verse);
    let key = plugin.look_of("W1").expect("key");
    assert_eq!(key.badge.map(|b| (b.word, b.tone)), Some(("27,4M".to_string(), Tone::Accent)), "the key too");
    verse.set(streamdeck::FIELD_TELEMETRY, Value::Null);
    plugin.poll(&mut verse);
    let picture = |out: &[Value]| events(out, "setFeedback")[0]["payload"][crate::pack::DIAL_PICTURE].clone();
    let none = picture(&plugin.on_event(&info_dial("F1", Action::Ship), &mut verse));
    let look = plugin.info_look(Action::Ship);
    assert_eq!((look.value.as_str(), look.line.as_str(), look.tone), ("—", "keins in dieser Sitzung", Tone::Muted));
    verse.set(streamdeck::FIELD_SHIP, streamdeck::ship_value(Some("Aegis Sabre")));
    let out = plugin.poll(&mut verse);
    let sabre = events(&out, "setFeedback")
        .iter()
        .find(|f| f["context"] == "F1")
        .map(|f| f["payload"][crate::pack::DIAL_PICTURE].clone());
    assert_ne!(sabre, Some(none), "the ship shows");
    let look = plugin.info_look(Action::Ship);
    assert_eq!((look.value.as_str(), look.line.as_str(), look.tone), ("Aegis Sabre", "zuletzt geflogen", Tone::Accent));
    plugin.on_event(&json!({"event": "dialDown", "context": "F1"}), &mut verse);
    plugin.on_event(&json!({"event": "dialDown", "context": "K1"}), &mut verse);
    assert_eq!(
        without(&verse.commands),
        vec![Command::Page(streamdeck::PAGE_SHIPS.into()), Command::Page(streamdeck::PAGE_FINANCES.into())]
    );
}

#[test]
fn the_health_shows_its_per_cent_in_green_yellow_or_red_and_without_telemetry_makes_nothing_up() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&info_dial("G1", Action::Health), &mut verse);
    plugin.on_event(&appear("G2", Action::Health, json!({})), &mut verse);
    let dial = plugin.info_look(Action::Health);
    assert_eq!((dial.value.as_str(), dial.line.as_str(), dial.tone), ("—", "ohne Daten", Tone::Muted), "no telemetry");
    assert_eq!(plugin.look(&plugin.keys["G2"].clone()).badge.expect("badge").word, "ohne Daten");
    for (current, value, line, tone) in [
        (87.0, "87 %", "gut", Tone::Accent),
        (45.0, "45 %", "angeschlagen", Tone::Warning),
        (12.0, "12 %", "kritisch", Tone::Error),
    ] {
        verse.set(streamdeck::FIELD_HEALTH, streamdeck::health_value(Some((current, 100.0))));
        plugin.poll(&mut verse);
        let dial = plugin.info_look(Action::Health);
        assert_eq!((dial.value.as_str(), dial.line.as_str(), dial.tone), (value, line, tone));
        let badge = plugin.look(&plugin.keys["G2"].clone()).badge.expect("badge");
        assert_eq!((badge.word.as_str(), badge.tone), (value, tone), "the key in the same colour");
    }
    // Only a display: a press sends nothing, to VerseKit or the game, and no alert.
    let before = verse.commands.len();
    let pressed = plugin.on_event(&json!({"event": "keyDown", "context": "G2"}), &mut verse);
    plugin.on_event(&json!({"event": "keyUp", "context": "G2"}), &mut verse);
    plugin.on_event(&json!({"event": "dialDown", "context": "G1"}), &mut verse);
    assert_eq!(verse.commands.len(), before, "{:?}", verse.commands);
    assert!(events(&pressed, "showAlert").is_empty());
    assert_eq!(crate::plugin::health_level(60).0, "sd_info_gesund");
    assert_eq!(crate::plugin::health_level(30).0, "sd_info_angeschlagen");
    assert_eq!(crate::plugin::health_level(29).0, "sd_info_kritisch");
}

#[test]
fn a_dial_named_as_energy_in_the_profile_shows_the_power_symbol() {
    let (mut plugin, mut verse) = ready();
    let plain = plugin.on_event(&dial("R1", json!({"aktion_links": "v_shield_down"})), &mut verse);
    let energy = plugin.on_event(&dial("R2", json!({"aktion_links": "v_shield_down", "energie": true})), &mut verse);
    let picture = |out: &[Value]| events(out, "setFeedback")[0]["payload"][crate::pack::DIAL_PICTURE].clone();
    assert_ne!(picture(&plain), picture(&energy));
}

/// A field of the state the plugin does not read, as another version of VerseKit may send it, changes no dial.
#[test]
fn an_unknown_field_about_the_dials_changes_no_picture() {
    let (mut plugin, mut verse) = ready();
    let first = plugin.on_event(&dial("R1", json!({"aktion_links": "v_shield_down"})), &mut verse);
    assert_eq!(events(&first, "setFeedback").len(), 1);
    verse.set("regler", json!({"kompakt": true}));
    assert!(events(&plugin.poll(&mut verse), "setFeedback").is_empty(), "the same picture is not sent again");
}

#[test]
fn the_profile_in_the_language_of_verse_kit_is_offered_once_and_a_device_without_one_is_told() {
    let mut plugin =
        Plugin::new("PLUGIN", vec![ed("VerseKit-StreamDeck-Mobile-DE"), ed("VerseKit-StreamDeck-Mobile-EN")]);
    let mut verse = FakeVerse::new();
    verse.set("sprache", json!("en"));
    plugin.poll(&mut verse);
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "IPAD", "deviceInfo": {"type": 3, "name": "iPad"}}),
        &mut verse,
    );
    let out = plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {}}}), &mut verse);
    let switch = events(&out, "switchToProfile");
    assert_eq!(switch.len(), 1);
    // The name as the manifest gives it: the path without the extension.
    assert_eq!(switch[0]["payload"]["profile"], profile_name(&ed("VerseKit-StreamDeck-Mobile-EN")));
    // The log of the plugin says when the profile was offered.
    assert!(
        events(&out, "logMessage")
            .iter()
            .any(|m| m["payload"]["message"].as_str().is_some_and(|l| l.starts_with("switchToProfile")))
    );
    assert_eq!(
        events(&out, "setGlobalSettings")[0]["payload"]["profil_angeboten"],
        json!([offer_mark("IPAD", PROFILE_EDITION)])
    );
    // Once only.
    let again = plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "IPAD", "deviceInfo": {"type": 3, "name": "iPad"}}),
        &mut verse,
    );
    assert!(events(&again, "switchToProfile").is_empty());
    // A device kind without a profile is told to VerseKit.
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "PED", "deviceInfo": {"type": 5, "name": "Stream Deck Pedal"}}),
        &mut verse,
    );
    assert!(verse.commands.contains(&Command::DeviceHint(Some("Stream Deck Pedal".into()))));
}

#[test]
fn a_profile_versekit_opened_is_not_asked_for_again() {
    let devices = |plugin: &mut Plugin, verse: &mut FakeVerse, ids: &[(&str, u64)]| {
        for (id, kind) in ids {
            let event = json!({"event": "deviceDidConnect", "device": id, "deviceInfo": {"type": kind, "name": id}});
            plugin.on_event(&event, verse);
        }
        plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {}}}), verse)
    };
    let start = |ids: &[(&str, u64)]| {
        let mut plugin =
            Plugin::new("PLUGIN", vec![ed("VerseKit-StreamDeck-PlusXL-DE"), ed("VerseKit-StreamDeck-Mobile-DE")]);
        plugin.fixed_now = Some(Instant::now());
        let mut verse = FakeVerse::new();
        verse.set(streamdeck::FIELD_PROFILE_ASKED, json!(["VerseKit-StreamDeck-PlusXL"]));
        plugin.poll(&mut verse);
        let out = devices(&mut plugin, &mut verse, ids);
        (out, verse)
    };
    let asked = |out: &[Value]| -> Vec<String> {
        events(out, "switchToProfile").iter().filter_map(|e| e["device"].as_str().map(String::from)).collect()
    };
    // The one + XL got its question from VerseKit; the other kind of device still gets its own.
    let (out, verse) = start(&[("XL", 13), ("IPAD", 3)]);
    assert_eq!(asked(&out), ["IPAD"]);
    assert!(verse.commands.contains(&Command::ProfileAsked("IPAD".into())), "VerseKit is told of the question");
    // Of two + XL only one can have been meant: both keep their question.
    let (out, _) = start(&[("XL", 13), ("XL2", 13)]);
    assert_eq!(asked(&out).len(), 1, "one offer at a time, and none is taken for VerseKit's");
}

#[test]
fn two_devices_are_offered_their_profiles_one_after_the_other() {
    // The Stream Deck program installs one profile at a time; a second offer in the same moment is dropped
    // („Another operation is already in progress“) and was marked as offered all the same.
    let mut plugin =
        Plugin::new("PLUGIN", vec![ed("VerseKit-StreamDeck-PlusXL-DE"), ed("VerseKit-StreamDeck-Mobile-DE")]);
    let start = Instant::now();
    plugin.fixed_now = Some(start);
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "XL", "deviceInfo": {"type": 13, "name": "Stream Deck + XL"}}),
        &mut verse,
    );
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "IPAD", "deviceInfo": {"type": 3, "name": "Mobile"}}),
        &mut verse,
    );
    let out = plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {}}}), &mut verse);
    let first = events(&out, "switchToProfile");
    assert_eq!(first.len(), 1, "one offer at a time: {first:?}");
    let first_device = first[0]["device"].as_str().expect("device").to_string();
    let other = if first_device == "XL" { "IPAD" } else { "XL" };
    // A key of the profile shown before, in the same moment, does not end the wait.
    let early = plugin.on_event(&appear_on("K0", &first_device), &mut verse);
    assert!(events(&early, "switchToProfile").is_empty(), "the installed profile has not shown yet");
    // A key appearing later on that device is its installed profile: the other device is offered its own.
    plugin.fixed_now = Some(start + OFFER_SETTLED);
    let shown = plugin.on_event(&appear_on("K1", &first_device), &mut verse);
    let second = events(&shown, "switchToProfile");
    assert_eq!(second.len(), 1);
    assert_eq!(second[0]["device"], other);
    assert_eq!(
        events(&shown, "setGlobalSettings")[0]["payload"]["profil_angeboten"],
        // The device "XL" is a Stream Deck + XL, whose profile keeps its edition.
        json!([first_device.as_str(), other].map(|d| {
            let base = if d == "XL" { "VerseKit-StreamDeck-PlusXL" } else { "VerseKit-StreamDeck-Mobile" };
            offer_mark(d, edition_for(base, PROFILE_EDITION))
        }))
    );
    // Without any key showing, the next device gets its offer after the pause.
    let mut plugin =
        Plugin::new("PLUGIN", vec![ed("VerseKit-StreamDeck-PlusXL-DE"), ed("VerseKit-StreamDeck-Mobile-DE")]);
    plugin.fixed_now = Some(start);
    plugin.poll(&mut verse);
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "XL", "deviceInfo": {"type": 13, "name": "Stream Deck + XL"}}),
        &mut verse,
    );
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "IPAD", "deviceInfo": {"type": 3, "name": "Mobile"}}),
        &mut verse,
    );
    assert_eq!(
        events(
            &plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {}}}), &mut verse),
            "switchToProfile"
        )
        .len(),
        1
    );
    plugin.fixed_now = Some(start + OFFER_PAUSE / 2);
    assert!(events(&plugin.poll(&mut verse), "switchToProfile").is_empty(), "still waiting");
    plugin.fixed_now = Some(start + OFFER_PAUSE);
    assert_eq!(events(&plugin.poll(&mut verse), "switchToProfile").len(), 1, "the pause is over");
    assert!(events(&plugin.poll(&mut verse), "switchToProfile").is_empty(), "each device once");
}

/// A key of the plugin appearing on `device`.
fn appear_on(context: &str, device: &str) -> Value {
    json!({"event": "willAppear", "action": Action::Overlay.uuid(), "context": context, "device": device,
           "payload": {"settings": {}, "controller": "Keypad", "coordinates": {"column": 0, "row": 0}}})
}

#[test]
fn the_deck_of_a_tool_gets_no_profile_and_no_hint() {
    // As the Stream Deck program reports the deck of a tool: kind 14, „MCP Deck“; beside it a real XL.
    let mut plugin = Plugin::new("PLUGIN", vec![ed("VerseKit-StreamDeck-XL-DE")]);
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {}}}), &mut verse);
    let out = plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "MCP", "deviceInfo": {"type": 14, "name": "MCP Deck"}}),
        &mut verse,
    );
    assert!(events(&out, "switchToProfile").is_empty(), "no profile for the virtual deck");
    assert!(!verse.commands.contains(&Command::DeviceHint(Some("MCP Deck".into()))), "no hint about it either");
    let out = plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "XL", "deviceInfo": {"type": 2, "name": "Stream Deck XL"}}),
        &mut verse,
    );
    assert_eq!(events(&out, "switchToProfile").len(), 1, "the real device beside it gets its profile");
    assert!(!verse.commands.iter().any(|c| matches!(c, Command::DeviceHint(Some(_)))), "{:?}", verse.commands);
}

#[test]
fn only_the_deck_of_a_tool_is_passed_over() {
    assert_eq!(streamdeck::profile_base(TOOL_DECK), None);
    // Without its profile files every other device is told to VerseKit, the virtual deck of the program too.
    for kind in [0u64, 1, 2, 3, 5, 7, 9, 10, 11, 13, TOOL_DECK] {
        let mut plugin = Plugin::new("PLUGIN", Vec::new());
        let mut verse = FakeVerse::new();
        plugin.poll(&mut verse);
        plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {}}}), &mut verse);
        plugin.on_event(
            &json!({"event": "deviceDidConnect", "device": "V", "deviceInfo": {"type": kind, "name": "Deck"}}),
            &mut verse,
        );
        let told = verse.commands.iter().any(|c| matches!(c, Command::DeviceHint(Some(_))));
        assert_eq!(told, kind != TOOL_DECK, "kind {kind}");
    }
}

#[test]
fn the_property_inspector_gets_pages_actions_and_texts_in_the_language_of_verse_kit() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    let out = plugin.on_event(&json!({"event": "propertyInspectorDidAppear", "context": "K1"}), &mut verse);
    let payload = &events(&out, "sendToPropertyInspector")[0]["payload"];
    assert_eq!(payload["sprache"], "de");
    assert_eq!(payload["verbunden"], true);
    assert_eq!(payload["seiten"].as_array().expect("pages").len(), streamdeck::PAGES.len());
    // The eight of the bindings and every other action of the game.
    let offered = payload["aktionen"].as_array().expect("actions");
    assert!(offered.len() >= 193, "{}", offered.len());
    assert_eq!(payload["texte"]["sd_ga_nur_maus"], "Nur Maus");
    let out = plugin
        .on_event(&json!({"event": "sendToPlugin", "context": "K1", "payload": {"frage": "steuerung"}}), &mut verse);
    assert!(out.is_empty());
    assert!(verse.commands.contains(&Command::Page(streamdeck::PAGE_CONTROLS.into())));
}

#[test]
fn the_choice_marks_what_the_deck_cannot_press_and_an_emote_key_chooses_among_the_emotes() {
    let (mut plugin, mut verse) = ready();
    let payload = |plugin: &mut Plugin, verse: &mut FakeVerse, context: &str| {
        let out = plugin.on_event(&json!({"event": "propertyInspectorDidAppear", "context": context}), verse);
        events(&out, "sendToPropertyInspector")[0]["payload"].clone()
    };
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    let all = payload(&mut plugin, &mut verse, "K1");
    let entry =
        |list: &Value, id: &str| list["aktionen"].as_array().expect("list").iter().find(|a| a["id"] == id).cloned();
    let laser = entry(&all, "v_toggle_mining_laser_type").expect("in the list");
    assert_eq!((laser["sendbar"].clone(), laser["art"].clone()), (json!(true), json!("spiel")), "the game takes it");
    // What the game does not take and only the mouse does says so.
    verse.bindings["aktionen"]
        .as_array_mut()
        .expect("list")
        .push(json!({"id": "v_view_zoom_in", "art": "nur_maus", "taste": "", "name": "Näher", "gruppe": "Sicht"}));
    verse.set("belegung_stand", json!("a2"));
    plugin.poll(&mut verse);
    let all = payload(&mut plugin, &mut verse, "K1");
    let zoom = entry(&all, "v_view_zoom_in").expect("in the list");
    assert_eq!((zoom["sendbar"].clone(), zoom["hinweis"].clone()), (json!(false), json!("Nur Maus")));
    let lights = entry(&all, "v_lights").expect("in the list");
    assert_eq!((lights["sendbar"].clone(), lights["hinweis"].clone()), (json!(true), json!("")));
    assert_eq!(all["texte"]["sd_pi_nur_sendbar"], "Nur Aktionen, die das Stream Deck drücken kann");
    // An emote key chooses among the emotes of the game and the one it has.
    plugin.on_event(&appear("E1", Action::Emote, json!({"aktion": "v_lights"})), &mut verse);
    let before = payload(&mut plugin, &mut verse, "E1");
    assert_eq!(before["aktionen"].as_array().expect("list").len(), 34);
    // Also with those the bindings bring.
    verse.bindings["aktionen"].as_array_mut().expect("list").extend([
        json!({"id": "emote_wave", "art": "tastatur", "taste": "", "name": "Winken", "gruppe": "Emotes", "karte": "player_emotes"}),
        json!({"id": "emote_bow", "art": "nicht_belegt", "taste": "", "name": "Verbeugen", "gruppe": "Emotes", "karte": "player_emotes"}),
        json!({"id": "v_horn", "art": "tastatur", "taste": "H", "name": "Hupe", "gruppe": "Schiff", "karte": "seat_general"}),
    ]);
    verse.set("belegung_stand", json!("b"));
    plugin.poll(&mut verse);
    let emotes = payload(&mut plugin, &mut verse, "E1");
    let ids: Vec<&str> = emotes["aktionen"].as_array().expect("list").iter().filter_map(|a| a["id"].as_str()).collect();
    assert_eq!(ids.len(), 35, "the emotes, one the bindings bring besides, and the one chosen");
    assert!(ids.contains(&"emote_wave") && ids.contains(&"v_lights") && !ids.contains(&"v_horn"), "{ids:?}");
    assert!(entry(&payload(&mut plugin, &mut verse, "K1"), "v_horn").is_some(), "a game action key still has all");
}

/// What VerseKit reads as switched off in the game is marked in the choice, on an emote key and on a game action key;
/// a key with one stays as it is and still goes to the game.
#[test]
fn an_emote_switched_off_in_the_game_is_marked_in_the_choice_and_its_key_stays() {
    let (mut plugin, mut verse) = ready();
    let settings = json!({"aktion": "emote_bow", "name": "Verbeugen"});
    plugin.on_event(&appear("E1", Action::Emote, settings.clone()), &mut verse);
    let marked = |plugin: &mut Plugin, verse: &mut FakeVerse| -> Vec<String> {
        let ask = json!({"event": "propertyInspectorDidAppear", "context": "E1"});
        let out = plugin.on_event(&ask, verse);
        let payload = events(&out, "sendToPropertyInspector")[0]["payload"].clone();
        assert_eq!(payload["texte"]["sd_pi_abgeschaltet"], "im Spiel abgeschaltet");
        let list = payload["aktionen"].as_array().expect("list").clone();
        assert!(list.iter().all(|a| a["abgeschaltet"].is_boolean()));
        let mut names: Vec<String> = list
            .iter()
            .filter(|a| a["abgeschaltet"] == true)
            .filter_map(|a| a["id"].as_str().map(String::from))
            .collect();
        names.sort();
        names
    };
    assert!(marked(&mut plugin, &mut verse).is_empty(), "nothing is said before the game data are read");
    verse.bindings["aktionen"].as_array_mut().expect("list").push(
        json!({"id": "emote_bow", "art": "tastatur", "taste": "F2", "name": "Verbeugen", "gruppe": "Emotes", "karte": "player_emotes"}),
    );
    verse.bindings[streamdeck::FIELD_SWITCHED_OFF] = json!(["emote_bow", "emote_dance", "emote_sleep", "emote_taunt"]);
    verse.set("belegung_stand", json!("b"));
    let out = plugin.poll(&mut verse);
    assert!(events(&out, "setSettings").is_empty(), "the key keeps its settings");
    assert_eq!(plugin.keys["E1"].settings, settings);
    assert_eq!(marked(&mut plugin, &mut verse), ["emote_bow", "emote_dance", "emote_sleep", "emote_taunt"]);
    press_for(&mut plugin, &mut verse, "E1", Duration::from_millis(120));
    assert!(game_commands(&verse).contains(&("emote_bow".to_string(), Phase::Down)), "it is still sent");
    // The game switches them on again: the mark goes with the next list.
    verse.bindings[streamdeck::FIELD_SWITCHED_OFF] = json!([]);
    verse.set("belegung_stand", json!("c"));
    plugin.poll(&mut verse);
    assert!(marked(&mut plugin, &mut verse).is_empty());
}

#[test]
fn the_log_tells_which_game_action_went_out_how_with_which_keys_and_how_long() {
    let (mut plugin, mut verse) = ready();
    verse.bindings["aktionen"].as_array_mut().expect("list").extend([
        json!({"id": "emote_bow", "art": "tastatur", "taste": "Strg rechts + E", "eingabe": "rctrl+e", "name": "Verbeugen", "gruppe": "Emotes", "karte": "player_emotes"}),
        json!({"id": "emote_sleep", "art": "nicht_belegt", "taste": "", "name": "Schlafen", "gruppe": "Emotes", "karte": "player_emotes"}),
    ]);
    verse.set("belegung_stand", json!("b"));
    plugin.poll(&mut verse);
    let lines = |out: &[Value]| -> Vec<String> {
        events(out, "logMessage").iter().filter_map(|m| m["payload"]["message"].as_str().map(String::from)).collect()
    };
    plugin.on_event(&appear("B1", Action::Emote, json!({"aktion": "emote_bow", "name": "Verbeugen"})), &mut verse);
    let start = Instant::now();
    plugin.fixed_now = Some(start);
    let down = lines(&plugin.on_event(&json!({"event": "keyDown", "context": "B1"}), &mut verse));
    assert!(down.iter().any(|l| l.starts_with("Spielaktion emote_bow gedrückt (über VerseKit, ")), "{down:?}");
    plugin.fixed_now = Some(start + Duration::from_millis(120));
    let up = lines(&plugin.on_event(&json!({"event": "keyUp", "context": "B1"}), &mut verse));
    assert!(up.contains(&"Spielaktion emote_bow losgelassen (nach 120 ms)".to_string()), "{up:?}");
    // A key the game has no keyboard key for says so instead of a press.
    plugin.on_event(&appear("S1", Action::Emote, json!({"aktion": "emote_sleep", "name": "Schlafen"})), &mut verse);
    let refused = lines(&plugin.on_event(&json!({"event": "keyDown", "context": "S1"}), &mut verse));
    assert!(refused.iter().any(|l| l.starts_with("Spielaktion emote_sleep nicht gesendet: ")), "{refused:?}");
    assert!(!refused.iter().any(|l| l.contains("gedrückt")), "{refused:?}");
}

#[test]
fn an_emote_sits_on_a_dial_too_left_right_and_push() {
    let (mut plugin, mut verse) = ready();
    verse.bindings["aktionen"].as_array_mut().expect("list").extend([
        json!({"id": "emote_wave", "art": "tastatur", "taste": "F1", "name": "Winken", "gruppe": "Emotes", "karte": "player_emotes"}),
        json!({"id": "emote_bow", "art": "tastatur", "taste": "F2", "name": "Verbeugen", "gruppe": "Emotes", "karte": "player_emotes"}),
        json!({"id": "emote_cheer", "art": "tastatur", "taste": "F3", "name": "Jubeln", "gruppe": "Emotes", "karte": "player_emotes"}),
    ]);
    verse.set("belegung_stand", json!("b"));
    plugin.poll(&mut verse);
    let appear = json!({"event": "willAppear", "action": Action::Emote.uuid(), "context": "R1", "device": "D1",
                        "payload": {"settings": {"aktion_links": "emote_wave", "aktion_rechts": "emote_bow", "aktion_druck": "emote_cheer"},
                                    "controller": "Encoder"}});
    let drawn = plugin.on_event(&appear, &mut verse);
    assert_eq!(events(&drawn, "setFeedback").len(), 1, "drawn as a dial");
    plugin.on_event(&json!({"event": "dialRotate", "context": "R1", "payload": {"ticks": -1}}), &mut verse);
    plugin.on_event(&json!({"event": "dialRotate", "context": "R1", "payload": {"ticks": 1}}), &mut verse);
    plugin.on_event(&json!({"event": "dialDown", "context": "R1"}), &mut verse);
    plugin.on_event(&json!({"event": "dialUp", "context": "R1"}), &mut verse);
    let sent: Vec<String> =
        game_presses(&verse).into_iter().filter(|(_, p)| *p == Phase::Down).map(|(a, _)| a).collect();
    assert_eq!(sent, ["emote_wave", "emote_bow", "emote_cheer"]);
    let look = plugin.look(&plugin.keys["R1"].clone());
    assert_eq!(
        (look.icon, look.colour),
        ("hand", Some("charakter")),
        "the look of the emote to the left, as in the profiles"
    );
}

#[test]
fn every_action_draws_in_both_languages_with_the_name_fitting() {
    for lang in ["de", "en"] {
        let (mut plugin, mut verse) = ready();
        verse.set("sprache", json!(lang));
        plugin.poll(&mut verse);
        for (i, action) in Action::ALL.iter().enumerate() {
            plugin.on_event(&appear(&format!("K{i}"), *action, json!({})), &mut verse);
            let look = plugin.look(&plugin.keys[&format!("K{i}")].clone());
            // In one or two lines, as small as the hard minimum at the worst, never cut with „…“.
            let (lines, size) = match &look.badge {
                Some(_) => crate::paint::state_name(&look.label, crate::paint::style().font),
                None => crate::paint::plain_name(&look.label, crate::paint::style().font),
            };
            let cut = lines.iter().any(|l| l.ends_with('…'));
            assert!(
                !cut && size >= crate::paint::style().font_hard_min,
                "{lang} {action:?}: {} as {lines:?} at {size}",
                look.label
            );
            assert!(render::icon_known(look.icon), "{action:?}: {}", look.icon);
        }
    }
}

#[test]
fn every_state_of_a_key_differs_without_color() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    let mut pictures = Vec::new();
    for kind in ["tastatur", "nur_maus", "nur_joystick", "nur_gamepad", "nicht_belegt", "nicht_sendbar", "unbekannt"] {
        verse.bindings["aktionen"][0]["art"] = json!(kind);
        verse.set("belegung_stand", json!(kind));
        plugin.poll(&mut verse);
        pictures
            .push(crate::paint::grey(&crate::paint::png(&plugin.look(&plugin.keys["K1"].clone()), Action::GameAction)));
    }
    let mut unique = pictures.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), pictures.len(), "two states look the same in grey");
}

fn game_commands(verse: &FakeVerse) -> Vec<(String, Phase)> {
    without(&verse.commands)
        .into_iter()
        .filter_map(|c| match c {
            Command::GameAction { action, phase } => Some((action, phase)),
            _ => None,
        })
        .collect()
}

fn press_for(plugin: &mut Plugin, verse: &mut FakeVerse, context: &str, held: Duration) -> Vec<Value> {
    let start = Instant::now();
    plugin.fixed_now = Some(start);
    plugin.on_event(&json!({"event": "keyDown", "context": context}), verse);
    plugin.fixed_now = Some(start + held);
    plugin.on_event(&json!({"event": "keyUp", "context": context}), verse)
}

/// A plugin with the shipped iPad profiles and the iPad connected.
fn ready_with_ipad() -> (Plugin, FakeVerse) {
    let mut plugin =
        Plugin::new("PLUGIN", vec![ed("VerseKit-StreamDeck-Mobile-DE"), ed("VerseKit-StreamDeck-Mobile-EN")]);
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "D1", "deviceInfo": {"type": 3, "name": "iPad"}}),
        &mut verse,
    );
    // The iPad shows the profile of the plugin: a key of it is there.
    plugin.on_event(&appear("K0", Action::Overlay, json!({})), &mut verse);
    (plugin, verse)
}

/// A profile entered starts on the page on foot, or on the seat the running game reports; a change of page inside it
/// is no entry. When the game ends the deck goes back to the profile before.
#[test]
fn an_entered_profile_starts_on_foot_and_stays_when_the_game_ends() {
    let profile = ed("VerseKit-StreamDeck-Mobile-DE");
    let mut plugin = Plugin::new("PLUGIN", vec![profile.clone()]);
    let start = Instant::now();
    plugin.fixed_now = Some(start);
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    ipad_pages(&mut plugin);
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "D1", "deviceInfo": {"type": 3, "name": "iPad"}}),
        &mut verse,
    );
    let column = appear("S0", Action::PageSwitch, json!({"seite_nr": 4, "profil": "VerseKit-StreamDeck-Mobile-DE"}));
    let gone = json!({"event": "willDisappear", "context": "S0", "payload": {}});
    let page_of =
        |out: &[Value]| events(out, "switchToProfile").iter().map(|e| e["payload"]["page"].clone()).collect::<Vec<_>>();
    let wait = |plugin: &mut Plugin, seconds: u64| plugin.fixed_now = Some(start + Duration::from_secs(seconds));

    assert_eq!(page_of(&plugin.on_event(&column, &mut verse)), vec![json!(5)], "on foot");
    // A change of page takes the keys away and brings them at once.
    plugin.on_event(&gone, &mut verse);
    assert!(page_of(&plugin.on_event(&column, &mut verse)).is_empty(), "no entry");

    // Back from another profile, the running game reporting a pilot seat.
    plugin.on_event(&gone, &mut verse);
    wait(&mut plugin, 10);
    verse.set(streamdeck::FIELD_STATUS, json!({"spiel_laeuft": true, "log_ok": true}));
    verse.set(streamdeck::FIELD_DEVICE_PAGE, json!({"nr": 1, "seite": "flug"}));
    plugin.poll(&mut verse);
    assert_eq!(page_of(&plugin.on_event(&column, &mut verse)), vec![json!(4)], "the seat");

    // The same report while the game does not run says nothing.
    plugin.on_event(&gone, &mut verse);
    wait(&mut plugin, 20);
    verse.set(streamdeck::FIELD_STATUS, json!({"spiel_laeuft": false, "log_ok": null}));
    plugin.poll(&mut verse);
    assert_eq!(page_of(&plugin.on_event(&column, &mut verse)), vec![json!(5)], "on foot again");

    let ended = |name: &str| json!({"event": "applicationDidTerminate", "payload": {"application": name}});
    assert!(page_of(&plugin.on_event(&ended("notepad.exe"), &mut verse)).is_empty());
    // A profile the player opened is not left: the plugin did not switch there.
    let out = plugin.on_event(&ended("StarCitizen.exe"), &mut verse);
    assert!(events(&out, "switchToProfile").is_empty(), "{out:?}");
}

/// The page names of the shipped iPad profiles, as [`profile_pages`] reads them.
fn ipad_pages(plugin: &mut Plugin) {
    let de = ["", "Bergbau", "Bergung", "Dogfight", "Flug", "Zu Fuß", "Fahrzeug", "Emotes"];
    let en = ["VerseKit", "Mining", "Salvage", "Dogfight", "Flight", "On Foot", "Vehicle", "Emotes"];
    plugin.pages.insert(ed("VerseKit-StreamDeck-Mobile-DE"), de.iter().map(|s| (*s).to_string()).collect());
    plugin.pages.insert(ed("VerseKit-StreamDeck-Mobile-EN"), en.iter().map(|s| (*s).to_string()).collect());
}

fn wish(nr: u64) -> Value {
    streamdeck::device_page_value(Some((nr, streamdeck::DevicePage::OnFoot)))
}

#[test]
fn a_new_wish_of_verse_kit_switches_the_device_to_the_page_on_foot_once() {
    let (mut plugin, mut verse) = ready_with_ipad();
    ipad_pages(&mut plugin);
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(1));
    let out = plugin.poll(&mut verse);
    let switch = events(&out, "switchToProfile");
    assert_eq!(switch.len(), 1);
    assert_eq!(switch[0]["device"], "D1");
    assert_eq!(switch[0]["payload"], json!({"profile": profile_name(&ed("VerseKit-StreamDeck-Mobile-DE")), "page": 5}));
    // Another field changes, the wish stays: no switch again.
    verse.set("overlay", json!(true));
    assert!(events(&plugin.poll(&mut verse), "switchToProfile").is_empty(), "never twice for one wish");
    // The next wish, in English: the page of the English profile.
    verse.set("sprache", json!("en"));
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(2));
    let out = plugin.poll(&mut verse);
    assert_eq!(
        events(&out, "switchToProfile")[0]["payload"],
        json!({"profile": profile_name(&ed("VerseKit-StreamDeck-Mobile-EN")), "page": 5})
    );
}

#[test]
fn the_wish_verse_kit_holds_when_it_is_reached_anew_is_passed_over() {
    let (mut plugin, mut verse) = ready_with_ipad();
    ipad_pages(&mut plugin);
    verse.away = true;
    plugin.poll(&mut verse);
    // While VerseKit did not answer, the player left the seat long ago: no switch when it answers again.
    verse.away = false;
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(7));
    assert!(events(&plugin.poll(&mut verse), "switchToProfile").is_empty());
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(8));
    assert_eq!(events(&plugin.poll(&mut verse), "switchToProfile").len(), 1, "the next one switches");
}

#[test]
fn a_wish_switches_nothing_without_a_shipped_profile_or_without_its_page() {
    let (mut plugin, mut verse) = ready_with_ipad();
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(1));
    assert!(events(&plugin.poll(&mut verse), "switchToProfile").is_empty(), "the page names are unknown");
    plugin.pages.insert(ed("VerseKit-StreamDeck-Mobile-DE"), vec!["Start".into(), "Flug".into()]);
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(2));
    assert!(events(&plugin.poll(&mut verse), "switchToProfile").is_empty(), "the profile has no page on foot");
    let (mut bare, mut verse) = ready();
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(1));
    assert!(events(&bare.poll(&mut verse), "switchToProfile").is_empty(), "no device, no switch");
}

fn wish_for(nr: u64, page: streamdeck::DevicePage) -> Value {
    streamdeck::device_page_value(Some((nr, page)))
}

/// The switches of `out` as (device, page).
fn switched(out: &[Value]) -> Vec<(String, u64)> {
    events(out, "switchToProfile")
        .iter()
        .map(|s| (s["device"].as_str().unwrap_or("").to_string(), s["payload"]["page"].as_u64().unwrap_or(u64::MAX)))
        .collect()
}

/// The iPad on the page `page`, switched there by a page switch key of the plugin and seen.
fn ipad_on_page(page: u64) -> (Plugin, FakeVerse) {
    let (mut plugin, mut verse) = ready_with_ipad();
    ipad_pages(&mut plugin);
    plugin.on_event(&page_switch("S1", page), &mut verse);
    plugin.on_event(&json!({"event": "keyDown", "context": "S1"}), &mut verse);
    plugin.on_event(&appear("K1", Action::Overlay, json!({})), &mut verse);
    (plugin, verse)
}

#[test]
fn taking_a_seat_switches_to_its_page_and_leaving_goes_back_to_the_page_before() {
    use streamdeck::DevicePage as P;
    let (mut plugin, mut verse) = ipad_on_page(1);
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish_for(1, P::Flight));
    assert_eq!(switched(&plugin.poll(&mut verse)), [("D1".to_string(), 4)], "the page Flug");
    plugin.on_event(&appear("K2", Action::Overlay, json!({})), &mut verse);
    // A change of seats keeps the way back to the page before the first seat.
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish_for(2, P::Vehicle));
    assert_eq!(switched(&plugin.poll(&mut verse)), [("D1".to_string(), 6)], "the page Fahrzeug");
    plugin.on_event(&appear("K3", Action::Overlay, json!({})), &mut verse);
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish_for(3, P::Back));
    assert_eq!(switched(&plugin.poll(&mut verse)), [("D1".to_string(), 1)], "back to Bergbau");
    plugin.on_event(&appear("K4", Action::Overlay, json!({})), &mut verse);
    // Without a page before (VerseKit started in the seat): the page on foot.
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish_for(4, P::Back));
    assert_eq!(switched(&plugin.poll(&mut verse)), [("D1".to_string(), 5)], "the page Zu Fuß");
    // The turret page of a profile without one switches nothing.
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish_for(5, P::Turret));
    assert!(switched(&plugin.poll(&mut verse)).is_empty(), "the iPad pages here have no Geschütz");
}

#[test]
fn a_wish_waits_while_a_key_is_held_and_a_page_chosen_by_hand_wins() {
    use streamdeck::DevicePage as P;
    let (mut plugin, mut verse) = ipad_on_page(1);
    let start = Instant::now();
    plugin.fixed_now = Some(start);
    plugin.on_event(&appear("G1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    plugin.on_event(&json!({"event": "keyDown", "context": "G1"}), &mut verse);
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish_for(1, P::Flight));
    assert!(switched(&plugin.poll(&mut verse)).is_empty(), "never in the middle of a press");
    assert!(plugin.busy(), "the wish waits");
    assert!(switched(&plugin.tick(&mut verse)).is_empty(), "still held");
    plugin.on_event(&json!({"event": "keyUp", "context": "G1"}), &mut verse);
    assert_eq!(switched(&plugin.tick(&mut verse)), [("D1".to_string(), 4)], "switched once the key came up");
    assert!(switched(&plugin.tick(&mut verse)).is_empty(), "once");
    plugin.on_event(&appear("K2", Action::Overlay, json!({})), &mut verse);
    // A page chosen by hand while a wish waits: the wish is dropped, the page of the player stays.
    plugin.on_event(&json!({"event": "keyDown", "context": "G1"}), &mut verse);
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish_for(2, P::Back));
    plugin.poll(&mut verse);
    plugin.on_event(&page_switch("S2", 2), &mut verse);
    assert_eq!(
        switched(&plugin.on_event(&json!({"event": "keyDown", "context": "S2"}), &mut verse)),
        [("D1".to_string(), 2)]
    );
    plugin.on_event(&json!({"event": "keyUp", "context": "G1"}), &mut verse);
    assert!(switched(&plugin.tick(&mut verse)).is_empty(), "the wish was dropped");
    // A key held too long: the wish is dropped, not carried out later.
    plugin.on_event(&json!({"event": "keyDown", "context": "G1"}), &mut verse);
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish_for(3, P::Flight));
    plugin.poll(&mut verse);
    plugin.fixed_now = Some(start + PAGE_WAIT_MOST + Duration::from_secs(1));
    plugin.tick(&mut verse);
    plugin.on_event(&json!({"event": "keyUp", "context": "G1"}), &mut verse);
    assert!(switched(&plugin.tick(&mut verse)).is_empty(), "dropped after the longest wait");
}

#[test]
fn every_shipped_profile_has_a_page_on_foot_the_plugin_finds_by_its_name() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let mut read = 0;
    for entry in super::edition5::old_profiles(&folder) {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".streamDeckProfile") {
            continue;
        }
        let bytes = std::fs::read(entry.path()).expect("profile");
        let pages = profile_pages(&bytes);
        assert!(pages.len() > 1, "{name}: {pages:?}");
        for page in [
            streamdeck::DevicePage::OnFoot,
            streamdeck::DevicePage::Flight,
            streamdeck::DevicePage::Turret,
            streamdeck::DevicePage::Vehicle,
        ] {
            assert!(page.number_in(&pages).is_some(), "{name} has no page {}: {pages:?}", page.id());
        }
        // As shipped: the same pages once the profile has UUIDs of its own.
        let shipped = crate::pack::with_own_uuids(&bytes).expect("shipped");
        assert_eq!(profile_pages(&shipped), pages, "{name}");
        read += 1;
    }
    assert!(read >= 2, "profiles were read");
    let plus_xl =
        std::fs::read(super::edition5::old_profile_path(&folder, "VerseKit-StreamDeck-PlusXL-DE.streamDeckProfile"))
            .expect("profile");
    assert_eq!(streamdeck::DevicePage::OnFoot.number_in(&profile_pages(&plus_xl)), Some(5));
    // The new layout of the Stream Deck + XL: the pages of the seats by their exact names, in both languages.
    for word in ["DE", "EN"] {
        let bytes = std::fs::read(folder.join(format!("VerseKit-StreamDeck-PlusXL-{word}.streamDeckProfile")))
            .expect("profile");
        let pages = profile_pages(&bytes);
        for (page, name) in [
            (streamdeck::DevicePage::Flight, ["Flug", "Flight"]),
            (streamdeck::DevicePage::Combat, ["Kampf", "Combat"]),
            (streamdeck::DevicePage::Mining, ["Bergbau", "Mining"]),
            (streamdeck::DevicePage::Salvage, ["Bergung", "Salvage"]),
            (streamdeck::DevicePage::Scanning, ["Scannen", "Scanning"]),
            (streamdeck::DevicePage::Ship, ["Schiff", "Ship"]),
            (streamdeck::DevicePage::Turret, ["Geschütz", "Turret"]),
            (streamdeck::DevicePage::Vehicle, ["Fahrzeug", "Vehicle"]),
            (streamdeck::DevicePage::OnFoot, ["Körper", "Body"]),
        ] {
            let found = page.number_in(&pages).unwrap_or_else(|| panic!("{word}: no page {page:?} in {pages:?}"));
            assert_eq!(pages[found], name[usize::from(word == "EN")], "{word} {page:?}");
        }
        assert_ne!(
            streamdeck::DevicePage::Flight.number_in(&pages),
            pages.iter().position(|p| p.starts_with("Flughilfe") || p.starts_with("Flight aids")),
            "{word}: Flight is not the flight aids"
        );
    }
    assert!(profile_pages(b"kein zip").is_empty());
}

#[test]
fn an_emote_tapped_goes_back_to_its_page_and_held_stays() {
    let (mut plugin, mut verse) = ready_with_ipad();
    plugin.on_event(&appear("E1", Action::Emote, json!({"aktion": "v_lights", "zurueck_seite": 5})), &mut verse);
    let tap = press_for(&mut plugin, &mut verse, "E1", Duration::from_millis(120));
    let switch = events(&tap, "switchToProfile");
    assert_eq!(switch.len(), 1, "a tap goes back");
    assert_eq!(switch[0]["device"], "D1");
    assert_eq!(switch[0]["payload"]["profile"], profile_name(&ed("VerseKit-StreamDeck-Mobile-DE")));
    assert_eq!(switch[0]["payload"]["page"], 5);
    let hold = press_for(&mut plugin, &mut verse, "E1", EMOTE_TAP + Duration::from_millis(50));
    assert!(events(&hold, "switchToProfile").is_empty(), "a hold stays");
    // Both times the emote went to the game, pressed and let go.
    let down = ("v_lights".to_string(), Phase::Down);
    let up = ("v_lights".to_string(), Phase::Up);
    assert_eq!(game_commands(&verse), vec![down.clone(), up.clone(), down, up]);
    assert!(verse.commands.contains(&Command::GameActionsInUse(vec!["v_lights".into()])), "VerseKit learns the emote");
}

#[test]
fn an_emote_goes_back_only_on_its_own_device_and_an_unlinked_profile_is_asked_once_only() {
    let (mut plugin, mut verse) = ready_with_ipad();
    // A second device of the same kind shows another profile: no key of the plugin appears there.
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "D2", "deviceInfo": {"type": 3, "name": "iPad 2"}}),
        &mut verse,
    );
    ipad_pages(&mut plugin);
    plugin.on_event(&appear("E1", Action::Emote, json!({"aktion": "v_lights", "zurueck_seite": 5})), &mut verse);
    // Linked: the tap sends the emote, the device goes back, the key of the page appears.
    let start = Instant::now();
    plugin.fixed_now = Some(start);
    let tap = press_for(&mut plugin, &mut verse, "E1", Duration::from_millis(120));
    let switch = events(&tap, "switchToProfile");
    assert_eq!((switch.len(), switch[0]["device"].as_str()), (1, Some("D1")), "only the device it was pressed on");
    plugin.on_event(&appear("P5", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    plugin.fixed_now = Some(start + SWITCH_WAIT * 2);
    plugin.tick(&mut verse);
    assert!(plugin.unlinked.is_empty(), "the switch was seen");
    // A wish of VerseKit goes to the device that shows the plugin, never to the one that shows another profile.
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(1));
    let out = plugin.poll(&mut verse);
    let devices: Vec<&str> = events(&out, "switchToProfile").iter().filter_map(|s| s["device"].as_str()).collect();
    assert_eq!(devices, ["D1"]);
    // Unlinked: the program asks to install the profile instead and shows no key; after the wait no switch goes
    // there again, while the emote still goes to the game.
    let tap = press_for(&mut plugin, &mut verse, "E1", Duration::from_millis(120));
    assert_eq!(events(&tap, "switchToProfile").len(), 1);
    let later = plugin.fixed_now.expect("now") + SWITCH_WAIT + Duration::from_millis(10);
    plugin.fixed_now = Some(later);
    plugin.tick(&mut verse);
    assert_eq!(plugin.unlinked, ["D1"]);
    let commands_before = game_commands(&verse).len();
    let again = press_for(&mut plugin, &mut verse, "E1", Duration::from_millis(120));
    assert!(events(&again, "switchToProfile").is_empty(), "no second question of the Stream Deck program");
    assert_eq!(game_commands(&verse).len(), commands_before + 2, "the emote went to the game");
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(2));
    assert!(events(&plugin.poll(&mut verse), "switchToProfile").is_empty(), "no wish goes there either");
}

/// A page switch key of the shipped iPad profile, as the profiles of the plugin carry it.
fn page_switch(context: &str, page: u64) -> Value {
    appear(
        context,
        Action::PageSwitch,
        json!({"seite_nr": page, "profil": "VerseKit-StreamDeck-Mobile-DE", "name": "Bergbau", "symbol": "pickaxe", "farbe": "gruen"}),
    )
}

#[test]
fn a_page_switch_key_switches_its_device_to_its_page_also_without_verse_kit() {
    let (mut plugin, mut verse) = ready_with_ipad();
    plugin.on_event(&page_switch("S1", 4), &mut verse);
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "S1"}), &mut verse);
    let switch = events(&out, "switchToProfile");
    assert_eq!(switch.len(), 1);
    assert_eq!(switch[0]["device"], "D1");
    // The profile of the edition the plugin brings, the page counted from 0.
    assert_eq!(switch[0]["payload"], json!({"profile": profile_name(&ed("VerseKit-StreamDeck-Mobile-DE")), "page": 4}));
    assert!(without(&verse.commands).is_empty(), "nothing goes to VerseKit");
    // Without VerseKit, too.
    verse.away = true;
    plugin.poll(&mut verse);
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "S1"}), &mut verse);
    assert_eq!(events(&out, "switchToProfile").len(), 1, "a page switch needs no VerseKit");
    assert!(events(&out, "showAlert").is_empty());
    // Its name, symbol and colour come from the profile, and the key draws without a warning offline.
    let look = plugin.look_of("S1").expect("key");
    assert_eq!((look.label.as_str(), look.icon, look.colour, look.badge), ("Bergbau", "pickaxe", Some("gruen"), None));
    // The key of the page it stands on (`aktiv` in the profile) carries the bar of the page shown: another picture.
    let mut here = json!({"seite_nr": 4, "profil": "VerseKit-StreamDeck-Mobile-DE", "name": "Bergbau", "symbol": "pickaxe", "farbe": "gruen"});
    here["aktiv"] = json!(true);
    let marked = picture_in(&plugin.on_event(&appear("S9", Action::PageSwitch, here), &mut verse));
    let plain = picture_in(&plugin.on_event(&page_switch("S8", 4), &mut verse));
    assert_ne!(marked, plain, "the bar shows");
    // A key that names no page or no profile of the plugin gives a warning and switches nothing.
    for (context, settings) in
        [("S2", json!({"profil": "VerseKit-StreamDeck-Mobile-DE"})), ("S3", json!({"seite_nr": 2, "profil": "Fremd"}))]
    {
        plugin.on_event(&appear(context, Action::PageSwitch, settings), &mut verse);
        let out = plugin.on_event(&json!({"event": "keyDown", "context": context}), &mut verse);
        assert!(events(&out, "switchToProfile").is_empty(), "{context}");
        assert_eq!(events(&out, "showAlert").len(), 1, "{context}");
    }
}

#[test]
fn a_page_switch_on_a_profile_not_linked_to_the_plugin_says_so_and_only_a_key_pressed_tries_again() {
    let (mut plugin, mut verse) = ready_with_ipad();
    ipad_pages(&mut plugin);
    plugin.on_event(&page_switch("S1", 4), &mut verse);
    let start = Instant::now();
    plugin.fixed_now = Some(start);
    plugin.on_event(&json!({"event": "keyDown", "context": "S1"}), &mut verse);
    // No key of the plugin appears on the page: the Stream Deck program does not link the profile.
    plugin.fixed_now = Some(start + SWITCH_WAIT + Duration::from_millis(10));
    let out = plugin.tick(&mut verse);
    assert_eq!(plugin.unlinked, ["D1"]);
    assert!(events(&out, "setImage").iter().any(|m| m["context"] == "S1"), "the page switch key is drawn anew");
    let look = plugin.look_of("S1").expect("key");
    assert_eq!(look.icon_tone, Tone::Warning);
    assert_eq!(
        look.badge.map(|b| (b.word, b.tone)),
        Some((language::t_in(Lang::De, "sd_z_nicht_verbunden"), Tone::Warning))
    );
    // No wish of VerseKit goes there while it stands unlinked.
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(2));
    assert!(events(&plugin.poll(&mut verse), "switchToProfile").is_empty(), "no automatic switch");
    // A key pressed by hand tries again: one slow switch does not stop every further one.
    let later = start + SWITCH_WAIT * 3;
    plugin.fixed_now = Some(later);
    let again = plugin.on_event(&json!({"event": "keyDown", "context": "S1"}), &mut verse);
    assert_eq!(events(&again, "switchToProfile").len(), 1, "the press switches");
    assert!(events(&again, "showAlert").is_empty());
    // A key of the plugin appears on the page: linked after all, the automatic switches go there again.
    plugin.on_event(&page_switch("S5", 4), &mut verse);
    assert!(plugin.unlinked.is_empty(), "linked again");
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(3));
    assert_eq!(events(&plugin.poll(&mut verse), "switchToProfile").len(), 1, "a wish goes there again");
}

/// The keys of one shipped profile: (page number, place, UUID of the action, settings).
fn keys_of_profile(bytes: &[u8]) -> Vec<(usize, String, String, Value)> {
    let entries = versekit_core::zip::entries(bytes).expect("zip");
    let read = |name: &str| -> Value {
        let entry = entries.iter().find(|e| e.name == name).expect(name);
        serde_json::from_slice(&versekit_core::zip::read(bytes, entry).expect("read")).expect("json")
    };
    let top =
        entries.iter().find(|e| e.name.split('/').count() == 2 && e.name.ends_with("/manifest.json")).expect("top");
    let root = top.name.trim_end_matches("manifest.json").to_string();
    let pages: Vec<String> = read(&top.name)["Pages"]["Pages"]
        .as_array()
        .expect("pages")
        .iter()
        .filter_map(|p| p.as_str().map(str::to_uppercase))
        .collect();
    let mut out = Vec::new();
    for (number, page) in pages.iter().enumerate() {
        let manifest = read(&format!("{root}Profiles/{page}/manifest.json"));
        for controller in manifest["Controllers"].as_array().into_iter().flatten() {
            for (place, key) in controller["Actions"].as_object().into_iter().flatten() {
                out.push((
                    number,
                    place.clone(),
                    key["UUID"].as_str().unwrap_or("").to_string(),
                    key["Settings"].clone(),
                ));
            }
        }
    }
    out
}

#[test]
fn the_profiles_of_the_plugin_switch_pages_with_keys_of_the_plugin_that_point_into_themselves() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let (mut switches, mut marked) = (0, 0);
    for entry in super::edition5::old_profiles(&folder) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(stem) = name.strip_suffix(".streamDeckProfile") else { continue };
        let bytes = std::fs::read(entry.path()).expect("profile");
        let names = profile_pages(&bytes);
        let pages = names.len();
        let mut marked_pages = std::collections::BTreeSet::new();
        for (page, place, uuid, settings) in keys_of_profile(&bytes) {
            // The Elgato keys that switch pages draw a picture of their own; in the profiles of the plugin none is left
            // but the way back to a profile of the player, which the plugin cannot reach.
            match uuid.as_str() {
                "com.elgato.streamdeck.page.next" | "com.elgato.streamdeck.page.previous" => {
                    panic!("{stem} page {page} {place}: {uuid} instead of the page switch of the plugin")
                }
                "com.elgato.streamdeck.profile.rotate" => {
                    assert_eq!(
                        settings["ProfileUUID"].as_str().unwrap_or(""),
                        "",
                        "{stem} page {page} {place}: a page switch of Elgato inside the profile"
                    )
                }
                _ => {}
            }
            if uuid == Action::PageSwitch.uuid() {
                switches += 1;
                let target = settings["seite_nr"].as_u64().expect("seite_nr") as usize;
                assert!(target < pages, "{stem} page {page} {place}: page {target} of {pages}");
                // The key marked as the page shown leads to the page it stands on, or it is the place shown of Mini and Neo,
                // which leads to the choice of the pages.
                if settings["aktiv"] == true {
                    marked += 1;
                    marked_pages.insert(page);
                    let choice = names[target].starts_with("Seiten") || names[target].starts_with("Pages");
                    assert!(
                        target == page || choice,
                        "{stem} page {page} {place}: marked, but leads to page {target} ({})",
                        names[target]
                    );
                }
                assert_eq!(settings["profil"], stem, "{stem} page {page} {place}");
                assert!(
                    settings["name"].as_str().is_some_and(|n| !n.trim().is_empty()),
                    "{stem} page {page} {place}: no name"
                );
                let icon = settings["symbol"].as_str().unwrap_or("");
                assert!(crate::render::known_icon(icon).is_some(), "{stem} page {page} {place}: symbol {icon}");
            }
        }
        // Every page shows where the deck stands: the plate of the navigation row, or the place shown of Mini and Neo.
        let unmarked: Vec<usize> = (0..pages).filter(|p| !marked_pages.contains(p)).collect();
        assert!(unmarked.is_empty(), "{stem}: pages without a mark {unmarked:?} of {names:?}");
    }
    assert!(switches > 100, "page switch keys were found: {switches}");
    assert!(marked >= 60, "keys of the page shown were marked: {marked}");
}

#[test]
fn every_value_shown_from_the_factory_stands_whole_on_a_key_and_a_dial_in_both_languages() {
    // The values on the keys and dials of the shipped profiles, the suggested ones and those of the lists of the pages.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let mut keys: Vec<String> =
        streamdeck::SUGGESTED_KEYS.iter().chain(streamdeck::SUGGESTED_DIAL).map(|k| k.to_string()).collect();
    keys.extend(streamdeck::PAGE_DIAL_VALUES.iter().flat_map(|(_, values)| values.iter().map(|k| k.to_string())));
    for entry in std::fs::read_dir(&folder).expect("profiles").flatten() {
        let bytes = std::fs::read(entry.path()).expect("profile");
        for (_, _, uuid, settings) in keys_of_profile(&bytes) {
            if uuid == Action::Telemetry.uuid() {
                keys.extend(named_values(&settings));
            }
        }
    }
    keys.sort();
    keys.dedup();
    assert!(keys.len() >= 25, "{keys:?}");
    let mut cut = Vec::new();
    for entry in keys.iter().filter_map(|k| catalog::entry(k)) {
        for lang in [Lang::De, Lang::En] {
            let name = entry.short_name_in(lang);
            if !crate::paint::name_fits(&name) {
                cut.push(format!("{} {lang:?}: {name}", entry.key));
            }
        }
    }
    assert!(cut.is_empty(), "names cut with „…“ (give them a short name tm_k_<key>): {cut:#?}");
}

/// The state of VerseKit with the one value `key` of the telemetry at `reading`, as VerseKit writes it.
fn telemetry_at(key: &str, reading: versekit_core::telemetry::catalog::Reading) -> Value {
    let entry = catalog::entry(key).expect("value");
    let limits = versekit_core::telemetry::warnings::Limits::default();
    json!({key: streamdeck::telemetry_field(entry, &reading, Lang::De, &limits)})
}

use crate::paint::value_key::SwitchState;

/// The state a switch with these settings draws while the telemetry says `values`.
fn switch_shows(settings: Value, values: &[(&str, versekit_core::telemetry::catalog::Reading)]) -> SwitchState {
    use crate::plugin::new_keys::KeyFace;
    let (mut plugin, mut verse) = ready();
    let mut telemetry = serde_json::Map::new();
    for (key, reading) in values {
        telemetry.extend(telemetry_at(key, reading.clone()).as_object().expect("object").clone());
    }
    verse.set(streamdeck::FIELD_TELEMETRY, Value::Object(telemetry));
    plugin.poll(&mut verse);
    plugin.on_event(&appear("K1", Action::GameAction, settings), &mut verse);
    match plugin.face_of("K1") {
        Some(KeyFace::Switch(look)) => look.state,
        _ => panic!("no switch"),
    }
}

#[test]
fn the_switch_of_the_advanced_hud_follows_the_mode_of_the_ship() {
    use versekit_core::telemetry::catalog::Reading;
    let settings = json!({"aktion": "v_flight_advanced_hud_toggle", "zustand": "hud_scm", "stil": "neu"});
    for (mode, scm, nav, shown) in [
        ("tm_c_scm", true, false, SwitchState::On),
        ("tm_c_scm", false, true, SwitchState::Off),
        ("tm_c_nav", true, false, SwitchState::Off),
        ("tm_c_nav", false, true, SwitchState::On),
    ] {
        let values =
            [("modus", Reading::Choice(mode)), ("hud_scm", Reading::Flag(scm)), ("hud_nav", Reading::Flag(nav))];
        assert_eq!(switch_shows(settings.clone(), &values), shown, "{mode} {scm} {nav}");
    }
}

#[test]
fn a_switch_shows_what_the_field_of_the_game_says() {
    use versekit_core::telemetry::catalog::Reading;
    for (field, turned, reading, shown) in [
        ("grosse_anzeige", false, Reading::Flag(true), SwitchState::On),
        ("grosse_anzeige", false, Reading::Flag(false), SwitchState::Off),
        ("gimbal_sperre", true, Reading::Flag(true), SwitchState::Off),
        ("gimbal_sperre", true, Reading::Flag(false), SwitchState::On),
        ("ifcs_gekoppelt", true, Reading::Choice("tm_c_an"), SwitchState::Off),
        ("ifcs_gekoppelt", true, Reading::Choice("tm_c_aus"), SwitchState::On),
        ("ifcs_wind", false, Reading::Choice("tm_c_an"), SwitchState::On),
        ("ifcs_wind", false, Reading::Choice("tm_c_aus"), SwitchState::Off),
        ("ifcs_wind", false, Reading::Choice("tm_c_nicht_da"), SwitchState::Missing),
    ] {
        let settings = json!({"aktion": "v_lights", "zustand": field, "umkehren": turned, "stil": "neu"});
        assert_eq!(switch_shows(settings, &[(field, reading.clone())]), shown, "{field} {reading:?}");
    }
}

#[test]
fn a_telemetry_key_shows_the_level_of_a_supply_and_the_scale_of_a_range_as_the_dial_does() {
    use crate::render::Bar;
    use versekit_core::telemetry::catalog::Reading;
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("H", Action::Telemetry, json!({"wert": "gesundheit"})), &mut verse);
    plugin.on_event(&appear("K", Action::Telemetry, json!({"wert": "koerpertemperatur"})), &mut verse);
    let bar = |plugin: &Plugin, context: &str| plugin.telemetry_key_bar(&plugin.keys[context].clone());
    assert_eq!(bar(&plugin, "H"), None, "without telemetry no bar");
    for (share, level) in [(0.9, None), (0.45, Some("gelb")), (0.22, Some("orange")), (0.08, Some("rot"))] {
        verse.set(streamdeck::FIELD_TELEMETRY, telemetry_at("gesundheit", Reading::Number(share)));
        plugin.poll(&mut verse);
        assert_eq!(
            bar(&plugin, "H"),
            Some(Bar::Fill { percent: (share * 100.0).round() as u8, colour: level }),
            "{share}"
        );
    }
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry_at("koerpertemperatur", Reading::Number(40.5)));
    plugin.poll(&mut verse);
    assert!(matches!(bar(&plugin, "K"), Some(Bar::Scale { at, .. }) if at > 80), "{:?}", bar(&plugin, "K"));
    // The picture: the bar and the value of 8 % in red, also where every key takes one white.
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry_at("gesundheit", Reading::Number(0.08)));
    plugin.poll(&mut verse);
    let red = crate::paint::style().colour("rot");
    for scheme in [
        crate::paint::Scheme::Categories,
        crate::paint::Scheme::One(versekit_core::theme::Color { r: 255, g: 255, b: 255 }),
    ] {
        let key = plugin.keys["H"].clone();
        let look = plugin.look(&key);
        let colours = crate::paint::KeyColours::of(&scheme, &key.settings);
        let png = crate::paint::png_gauged(&look, Action::Telemetry, &colours, false, bar(&plugin, "H").as_ref());
        let picture = image::load_from_memory(&png).expect("png").to_rgba8();
        let (left, _, y, _) = crate::paint::KEY_BAR;
        let at = picture.get_pixel(left as u32 + 3, y as u32);
        assert_eq!((at[0], at[1], at[2]), (red.r, red.g, red.b), "{scheme:?}: the filled part of the bar");
        let reds = picture.pixels().filter(|p| (p[0], p[1], p[2]) == (red.r, red.g, red.b)).count();
        assert!(reds > 40, "{scheme:?}: the value written in red besides the bar: {reds}");
    }
}

/// The numbers of the pages of a profile file that hold keys or dials "Telemetriewert".
fn telemetry_pages(bytes: &[u8]) -> Vec<usize> {
    let mut pages: Vec<usize> = keys_of_profile(bytes)
        .into_iter()
        .filter(|(_, _, uuid, _)| *uuid == Action::Telemetry.uuid())
        .map(|(p, ..)| p)
        .collect();
    pages.dedup();
    pages
}

/// The values of the catalogue a key "Telemetriewert" of a profile names: the one of a key, the list of a dial.
fn named_values(settings: &Value) -> Vec<String> {
    match settings.get(streamdeck::SETTING_VALUES).and_then(Value::as_array) {
        Some(list) => list.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect(),
        None => vec![settings[streamdeck::SETTING_VALUE].as_str().unwrap_or("").to_string()],
    }
}

#[test]
fn every_profile_of_the_plugin_has_a_telemetry_page_of_values_of_the_catalogue_reached_from_info_and_back() {
    use versekit_core::telemetry::catalog::Group;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let mut profiles = 0;
    for entry in super::edition5::old_profiles(&folder) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(stem) = name.strip_suffix(".streamDeckProfile") else { continue };
        let bytes = std::fs::read(entry.path()).expect("profile");
        let names = profile_pages(&bytes);
        let pages = telemetry_pages(&bytes);
        assert!(!pages.is_empty(), "{stem}: no telemetry page in {names:?}");
        for page in &pages {
            let name = &names[*page];
            assert!(
                name.starts_with("Telemetrie") || name.starts_with("Telemetry"),
                "{stem}: telemetry keys on {name}"
            );
        }
        let keys = keys_of_profile(&bytes);
        let telemetry = Action::Telemetry.uuid();
        let mut groups = Vec::new();
        for (page, place, uuid, settings) in &keys {
            if *uuid != telemetry {
                continue;
            }
            let values = named_values(settings);
            assert!(!values.is_empty(), "{stem} {} {place}: no value", names[*page]);
            for key in values {
                let entry = catalog::entry(&key)
                    .unwrap_or_else(|| panic!("{stem} {} {place}: {key:?} is no value of the catalogue", names[*page]));
                groups.push(entry.group);
            }
        }
        for page in &pages {
            let on_page = keys.iter().filter(|(p, _, u, _)| p == page && *u == telemetry).count();
            assert!(on_page >= 3, "{stem} {}: {on_page} telemetry keys", names[*page]);
        }
        // Player and vitals, ship, flight.
        for group in [Group::Vitals, Group::Ship, Group::Flight] {
            assert!(groups.contains(&group), "{stem}: no value of {group:?}");
        }
        // Only a key on the page Info leads to the telemetry page, and the telemetry page leads back to Info.
        let switches: Vec<(usize, u64)> = keys
            .iter()
            .filter(|(_, _, u, _)| *u == Action::PageSwitch.uuid())
            .map(|(p, _, _, s)| (*p, s["seite_nr"].as_u64().unwrap_or(u64::MAX)))
            .collect();
        let is_info = |page: usize| names[page].starts_with("Info");
        let into: Vec<usize> = switches
            .iter()
            .filter(|(p, t)| !pages.contains(p) && pages.contains(&(*t as usize)))
            .map(|(p, _)| *p)
            .collect();
        assert!(!into.is_empty(), "{stem}: no key leads to {}", names[pages[0]]);
        assert!(
            into.iter().all(|p| is_info(*p)),
            "{stem}: keys to the telemetry page on {:?}",
            into.iter().map(|p| &names[*p]).collect::<Vec<_>>()
        );
        for page in &pages {
            let back = switches.iter().any(|(p, t)| p == page && is_info(*t as usize));
            assert!(back, "{stem} {}: no way back to Info", names[*page]);
        }
        profiles += 1;
    }
    assert_eq!(profiles, 14, "seven devices in two languages");
}

#[test]
fn without_telemetry_every_key_of_the_telemetry_page_says_so() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../streamdeck-plugin/profiles/VerseKit-StreamDeck-PlusXL-DE.streamDeckProfile");
    let bytes = std::fs::read(path).expect("profile");
    let (mut plugin, mut verse) = ready();
    let mut seen = 0;
    for (n, (_, _, uuid, settings)) in keys_of_profile(&bytes).into_iter().enumerate() {
        if uuid != Action::Telemetry.uuid() || settings.get(streamdeck::SETTING_VALUES).is_some() {
            continue;
        }
        let context = format!("T{n}");
        plugin.on_event(&appear(&context, Action::Telemetry, settings), &mut verse);
        let look = plugin.look(&plugin.keys[&context].clone());
        assert_eq!(look.badge.expect("badge").word, "ohne Daten", "{}", look.label);
        seen += 1;
    }
    assert!(seen >= 24, "keys of the telemetry page: {seen}");
}

#[test]
fn the_page_of_a_seat_is_never_a_telemetry_page() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    for entry in super::edition5::old_profiles(&folder) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let bytes = std::fs::read(entry.path()).expect("profile");
        let names = profile_pages(&bytes);
        let pages = telemetry_pages(&bytes);
        assert!(!pages.is_empty(), "{name}");
        for page in streamdeck::DevicePage::ALL {
            // No telemetry page carries the name of a page the plugin switches to by itself, so none is ever taken for one.
            for telemetry in &pages {
                let named = page.names().iter().any(|n| names[*telemetry].trim().starts_with(n));
                assert!(!named, "{name}: {} as {page:?}", names[*telemetry]);
            }
            if let Some(found) = page.number_in(&names) {
                assert!(!pages.contains(&found), "{name}: {page:?} switches to {}", names[found]);
            }
        }
        // Nor does a dial there turn through the list of a page of work.
        for telemetry in &pages {
            assert_eq!(streamdeck::page_dial_values(&names[*telemetry]), None, "{name}: {}", names[*telemetry]);
        }
    }
}

#[test]
fn a_key_of_an_older_profile_gets_its_new_game_action_where_it_appears_and_one_of_the_player_stays() {
    let (mut plugin, mut verse) = ready();
    let old = json!({"aktion": "toggleAttachHelmet", "name": "Helm", "symbol": "hard-hat", "farbe": "charakter"});
    let out = plugin.on_event(&appear("C", Action::GameAction, old), &mut verse);
    let set = events(&out, "setSettings");
    assert_eq!(set.len(), 1, "kept by the Stream Deck program");
    assert_eq!(set[0]["context"], "C");
    assert_eq!(set[0]["payload"]["aktion"], "toggleEquipHelmet");
    assert_eq!(set[0]["payload"]["name"], "Helm");
    assert_eq!(set[0]["payload"]["symbol"], "hard-hat", "the rest of the key stays");
    assert_eq!(plugin.keys["C"].settings["aktion"], "toggleEquipHelmet", "and pressed so at once");
    // The same action under a name of the player, or the new key: nothing changes.
    let own = json!({"aktion": "toggleAttachHelmet", "name": "Kopf"});
    assert!(events(&plugin.on_event(&appear("D", Action::GameAction, own), &mut verse), "setSettings").is_empty());
    let cruise = json!({"aktion": "v_ifcs_throttle_swap_mode", "name": "Cruise", "zustand": "ifcs_tempomat"});
    assert!(events(&plugin.on_event(&appear("E", Action::GameAction, cruise), &mut verse), "setSettings").is_empty());
}

#[test]
fn a_cruise_key_an_older_version_turned_into_the_limiter_is_cruise_again_and_all_power_reads_all_power() {
    // Cruise that became the limiter: the limiter action with the cruise lamp and the limiter name.
    for (name, lang, now) in [("Begrenzer", Lang::De, "Tempomat"), ("Limiter", Lang::En, "Cruise")] {
        let key = json!({"aktion": "v_ifcs_speed_limiter_toggle", "name": name, "zustand": "ifcs_tempomat"});
        let new = updated_settings(&key, lang).expect("updated");
        assert_eq!(
            (new["aktion"].as_str(), new["name"].as_str(), new["zustand"].as_str()),
            (Some("v_ifcs_throttle_swap_mode"), Some(now), Some("ifcs_tempomat"))
        );
    }
    // A real limiter key stays.
    let limiter = json!({"aktion": "v_ifcs_speed_limiter_toggle", "name": "Begrenzer", "zustand": "ifcs_limiter"});
    assert!(updated_settings(&limiter, Lang::De).is_none());
    // The key of all power showed the power plants only.
    let power = json!({"aktion": "v_power_toggle", "name": "Energie", "zustand": "strom_kraftwerke"});
    assert_eq!(updated_settings(&power, Lang::De).expect("updated")["zustand"], "strom_alle");
}

#[test]
fn the_transform_key_asks_for_the_direction_the_state_of_the_ship_names_and_nothing_while_it_moves() {
    let (mut plugin, mut verse) = ready();
    let settings = json!({"aktion": "v_transform_cycle", "zustand": "umbau"});
    plugin.on_event(&appear("T", Action::GameAction, settings), &mut verse);
    let key = plugin.keys["T"].clone();
    let state_with_telemetry = |telemetry: Value| {
        let state = json!({"version": streamdeck::PROTOCOL, "rev": 1, "sprache": "de",
                           streamdeck::FIELD_TELEMETRY: telemetry});
        streamdeck::State::parse(&state.to_string())
    };
    for (word, wanted) in [
        ("tm_c_eingefahren", Some("v_transform_deploy")),
        ("tm_c_ausgefahren", Some("v_transform_retract")),
        ("tm_c_faehrt_aus", None),
        ("tm_c_faehrt_ein", None),
    ] {
        plugin.state = state_with_telemetry(json!({"umbau": {"auswahl": word}}));
        assert_eq!(plugin.transform_action(&key, "v_transform_cycle".into()).as_deref(), wanted, "{word}");
    }
    // Without a reading, and for another action, the key sends its own action.
    plugin.state = state_with_telemetry(json!({}));
    assert_eq!(plugin.transform_action(&key, "v_transform_cycle".into()).as_deref(), Some("v_transform_cycle"));
    assert_eq!(plugin.transform_action(&key, "v_lights".into()).as_deref(), Some("v_lights"));
}

/// The game action keys of every page of a profile of edition 5, or of the shipped one where that edition had none:
/// the place (column, row) and the settings.
fn shipped_game_keys(file: &str) -> Vec<((u64, u64), Value)> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let old = super::edition5::old_profile_path(&folder, file);
    let path = if old.exists() { old } else { folder.join(file) };
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut keys = Vec::new();
    for entry in versekit_core::zip::entries(&bytes).expect("zip") {
        let lower = entry.name.to_ascii_lowercase();
        if !lower.contains("/profiles/") || !lower.ends_with("/manifest.json") {
            continue;
        }
        let page: Value =
            serde_json::from_slice(&versekit_core::zip::read(&bytes, &entry).expect("read")).expect("json");
        for controller in page["Controllers"].as_array().into_iter().flatten().filter(|c| c["Type"] == "Keypad") {
            for (place, action) in controller["Actions"].as_object().into_iter().flatten() {
                if action["UUID"] != Action::GameAction.uuid() {
                    continue;
                }
                let (column, row) = place.split_once(',').expect("place");
                keys.push(((column.parse().expect("column"), row.parse().expect("row")), action["Settings"].clone()));
            }
        }
    }
    keys
}

/// Every game action dial of every shipped profile with its three settings: (profile file, place, left, right, push).
fn shipped_dial_actions() -> Vec<(String, String, String, String, String)> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let mut dials = Vec::new();
    for entry in super::edition5::old_profiles(&folder) {
        let file = entry.file_name().to_string_lossy().to_string();
        let bytes = std::fs::read(entry.path()).expect("profile");
        for zipped in versekit_core::zip::entries(&bytes).expect("zip") {
            let lower = zipped.name.to_ascii_lowercase();
            if !lower.contains("/profiles/") || !lower.ends_with("/manifest.json") {
                continue;
            }
            let page: Value =
                serde_json::from_slice(&versekit_core::zip::read(&bytes, &zipped).expect("read")).expect("json");
            for controller in page["Controllers"].as_array().into_iter().flatten().filter(|c| c["Type"] == "Encoder") {
                for (place, action) in controller["Actions"].as_object().into_iter().flatten() {
                    if action["UUID"] != Action::GameAction.uuid() {
                        continue;
                    }
                    let side = |field: &str| action["Settings"][field].as_str().unwrap_or("").to_string();
                    dials.push((
                        file.clone(),
                        place.clone(),
                        side("aktion_links"),
                        side("aktion_rechts"),
                        side("aktion_druck"),
                    ));
                }
            }
        }
    }
    dials
}

#[test]
fn every_shipped_dial_has_a_left_a_right_and_a_push_action_each_a_different_one() {
    let dials = shipped_dial_actions();
    assert!(dials.iter().any(|d| d.0.contains("PlusXL")), "the profile of the Stream Deck + XL has dials");
    for (file, place, left, right, push) in &dials {
        for (side, name) in [("left", left), ("right", right), ("push", push)] {
            assert!(streamdeck::plausible_action_name(name), "{file} {place}: {side} is {name:?}");
        }
        assert!(left != right && left != push && right != push, "{file} {place}: {left} {right} {push}");
    }
}

#[test]
fn every_shipped_profile_has_the_key_in_view_under_the_crosshair() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    for entry in std::fs::read_dir(&folder).expect("profiles").flatten() {
        let file = entry.file_name().to_string_lossy().to_string();
        let has = profile_game_actions(&std::fs::read(entry.path()).expect("profile"))
            .iter()
            .any(|n| n == "v_target_under_reticle");
        assert!(has, "{file}");
    }
}

fn appear_at(context: &str, device: &str, settings: Value, column: u64, row: u64) -> Value {
    json!({"event": "willAppear", "action": Action::GameAction.uuid(), "context": context, "device": device,
           "payload": {"settings": settings, "controller": "Keypad", "coordinates": {"column": column, "row": row}}})
}

#[test]
fn a_new_edition_of_the_profiles_is_offered_once_more_to_a_device_that_had_the_old_one() {
    // Edition 4 is shipped: edition 2 made the page switch keys of the profiles keys of the plugin, edition 3 added the
    // page of telemetry values, edition 4 offers it once more to the devices whose offer of edition 3 was dropped
    // while the Stream Deck program installed the profile of another device, edition 5 brings the four dials with tabs
    // (page Dials on the + XL, the profile of the +), edition 6 the new layout of all devices (pages by group, values,
    // lamps, switches that follow their state), edition 7 the ship page as second page of the flight group and the
    // way back on the key of the area VerseKit, edition 8 the power dial that changes its tab on a press, edition 9
    // the keys that the devices without dials lacked and the key for the G-Safe boost, edition 10 the key "Back",
    // edition 11 the names "Result today" and "Result this week" on the keys of the finances.
    // The plugin cannot add a page to an installed profile. A new edition is a decision of the maintainer.
    assert_eq!(PROFILE_EDITION, 13, "a new edition is a decision of the maintainer");
    // The Stream Deck + XL keeps its profile and its mark, so it is not asked again.
    let plus_xl = "VerseKit-StreamDeck-PlusXL";
    assert_eq!(edition_for(plus_xl, PROFILE_EDITION), 11);
    assert_eq!(shipped_profile(plus_xl, Lang::De, PROFILE_EDITION), "VerseKit-StreamDeck-PlusXL-DE-11");
    assert_eq!(shipped_profile("VerseKit-StreamDeck-XL", Lang::De, PROFILE_EDITION), "VerseKit-StreamDeck-XL-DE-13");
    // The first edition keeps the names and the marks from before editions: nothing is offered twice.
    assert_eq!(shipped_profile("VerseKit-StreamDeck-MK2", Lang::En, 1), "VerseKit-StreamDeck-MK2-EN");
    assert_eq!(offer_mark("IPAD", 1), "IPAD");
    let had_one = json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {"profil_angeboten": ["IPAD"]}}});
    let connect = json!({"event": "deviceDidConnect", "device": "IPAD", "deviceInfo": {"type": 3, "name": "iPad"}});
    let mut plugin = Plugin::new("PLUGIN", vec!["VerseKit-StreamDeck-Mobile-DE".into()]);
    plugin.edition = 1;
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    plugin.on_event(&connect, &mut verse);
    assert!(events(&plugin.on_event(&had_one, &mut verse), "switchToProfile").is_empty());
    // Edition 2: the file has the number, the device is offered it once, the old mark stays.
    let mut plugin = Plugin::new("PLUGIN", vec!["VerseKit-StreamDeck-Mobile-DE-2".into()]);
    plugin.edition = 2;
    plugin.poll(&mut verse);
    plugin.on_event(&connect, &mut verse);
    let out = plugin.on_event(&had_one, &mut verse);
    let switch = events(&out, "switchToProfile");
    assert_eq!(switch.len(), 1);
    assert_eq!(switch[0]["payload"]["profile"], "profiles/VerseKit-StreamDeck-Mobile-DE-2");
    assert_eq!(events(&out, "setGlobalSettings")[0]["payload"]["profil_angeboten"], json!(["IPAD", "IPAD#2"]));
    assert!(events(&plugin.on_event(&connect, &mut verse), "switchToProfile").is_empty(), "once only");
    // Edition 3: offered once more to the device that had edition 2.
    let had_two =
        json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {"profil_angeboten": ["IPAD", "IPAD#2"]}}});
    let mut plugin = Plugin::new("PLUGIN", vec!["VerseKit-StreamDeck-Mobile-DE-3".into()]);
    plugin.edition = 3;
    plugin.poll(&mut verse);
    plugin.on_event(&connect, &mut verse);
    let out = plugin.on_event(&had_two, &mut verse);
    let switch = events(&out, "switchToProfile");
    assert_eq!(switch.len(), 1);
    assert_eq!(switch[0]["payload"]["profile"], "profiles/VerseKit-StreamDeck-Mobile-DE-3");
    assert_eq!(
        events(&out, "setGlobalSettings")[0]["payload"]["profil_angeboten"],
        json!(["IPAD", "IPAD#2", "IPAD#3"])
    );
}

#[test]
fn a_key_that_moved_in_the_shipped_profile_gets_the_key_that_stands_there_now_and_one_of_the_player_stays() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "MK2", "deviceInfo": {"type": 0, "name": "Stream Deck"}}),
        &mut verse,
    );
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "XL", "deviceInfo": {"type": 2, "name": "Stream Deck XL"}}),
        &mut verse,
    );
    let missiles = json!({"aktion": "v_weapon_increase_max_missiles", "farbe": "rot", "name": "Raketen +", "symbol": "package-plus"});
    let out = plugin.on_event(&appear_at("A", "MK2", missiles.clone(), 3, 0), &mut verse);
    let set = events(&out, "setSettings");
    assert_eq!(set.len(), 1, "kept by the Stream Deck program");
    assert_eq!(
        set[0]["payload"],
        json!({"aktion": "v_target_lock_selected", "farbe": "orange", "name": "Ziel sperren", "symbol": "lock"})
    );
    assert_eq!(plugin.keys["A"].settings["aktion"], "v_target_lock_selected", "and pressed so at once");
    // Another place, another kind of device, a key the player changed, a key in a multi action: nothing changes.
    for (context, device, settings, column) in [
        ("B", "MK2", missiles.clone(), 2),
        ("C", "XL", missiles.clone(), 3),
        (
            "D",
            "MK2",
            json!({"aktion": "v_weapon_increase_max_missiles", "farbe": "rot", "name": "Mehr Raketen", "symbol": "package-plus"}),
            3,
        ),
        (
            "E",
            "MK2",
            json!({"aktion": "v_weapon_increase_max_missiles", "farbe": "rot", "name": "Raketen +", "symbol": "rocket"}),
            3,
        ),
        ("F", "UNKNOWN", missiles.clone(), 3),
    ] {
        assert!(
            events(&plugin.on_event(&appear_at(context, device, settings, column, 0), &mut verse), "setSettings")
                .is_empty(),
            "{context}"
        );
    }
    let mut multi = appear_at("G", "MK2", missiles, 3, 0);
    multi["payload"]["isInMultiAction"] = json!(true);
    assert!(events(&plugin.on_event(&multi, &mut verse), "setSettings").is_empty(), "multi action");
    // English names, and the other side of the swap.
    let lock = json!({"aktion": "v_target_lock_selected", "farbe": "orange", "name": "Lock Target", "symbol": "lock"});
    let swapped = place_updated_settings(&lock, 0, &json!({"column": 4, "row": 0}), Lang::En).expect("swapped");
    assert_eq!(
        (swapped["aktion"].as_str(), swapped["name"].as_str()),
        (Some("v_weapon_increase_max_missiles"), Some("Missiles +"))
    );
}

#[test]
fn every_place_update_brings_the_key_of_the_shipped_profile_and_no_shipped_key_is_touched() {
    for rule in PLACE_UPDATES {
        let base = profile_base(rule.kind).expect("kind with a profile");
        for (lang, index) in [("DE", 0), ("EN", 1)] {
            let keys = shipped_game_keys(&format!("{base}-{lang}.streamDeckProfile"));
            let here: Vec<&Value> = keys.iter().filter(|(p, _)| *p == rule.place).map(|(_, s)| s).collect();
            let wanted =
                json!({"aktion": rule.action, "farbe": rule.colour, "name": rule.names[index], "symbol": rule.symbol});
            assert!(here.iter().any(|s| **s == wanted), "{base}-{lang} {:?}: {wanted} not shipped there", rule.place);
            // A key of today's profile at that place must never count as an old one.
            let coordinates = json!({"column": rule.place.0, "row": rule.place.1});
            for settings in &here {
                let lang = if index == 1 { Lang::En } else { Lang::De };
                assert!(
                    place_updated_settings(settings, rule.kind, &coordinates, lang).is_none(),
                    "{base}-{lang:?} {settings}"
                );
            }
        }
    }
    // No key of an edition 5 profile is changed by a place update or a key update, but the helmet that went by key.
    for (kind, base, _) in PROFILE_DEVICES {
        for (lang, file_lang) in [(Lang::De, "DE"), (Lang::En, "EN")] {
            for (place, settings) in shipped_game_keys(&format!("{base}-{file_lang}.streamDeckProfile")) {
                let coordinates = json!({"column": place.0, "row": place.1});
                assert!(
                    place_updated_settings(&settings, kind, &coordinates, lang).is_none(),
                    "{base} {place:?} {settings}"
                );
                if settings["aktion"] != "toggleAttachHelmet" {
                    assert!(updated_settings(&settings, lang).is_none(), "{base} {place:?} {settings}");
                }
            }
        }
    }
}

#[test]
fn the_helmet_key_of_an_older_profile_goes_to_the_helmet_action_the_game_takes_and_names_are_put_right() {
    // German and English profile: the game takes `toggleEquipHelmet` over its telemetry.
    for (name, lang, now) in [("Helm", Lang::De, "Helm"), ("Helmet", Lang::En, "Helmet"), ("Helmet", Lang::De, "Helm")]
    {
        let old = json!({"aktion": "toggleAttachHelmet", "name": name, "symbol": "hard-hat", "farbe": "charakter"});
        let new = updated_settings(&old, lang).expect("updated");
        assert_eq!(
            (new["aktion"].as_str(), new["name"].as_str()),
            (Some("toggleEquipHelmet"), Some(now)),
            "{name} {lang:?}"
        );
        assert_eq!(new["symbol"], "hard-hat", "the rest of the key stays");
    }
    // Mining and salvage press M (cycle industrial mode): the game drops a keyboard line of the toggles.
    for (old, name, lang, now) in [
        ("v_toggle_mining_mode", "Bergbau", Lang::De, "Bergbau"),
        ("v_toggle_mining_mode", "Mining", Lang::En, "Mining"),
        ("v_toggle_salvage_mode", "Bergung", Lang::De, "Bergung"),
        ("v_toggle_salvage_mode", "Salvage", Lang::En, "Salvage"),
    ] {
        let new = updated_settings(&json!({"aktion": old, "name": name, "symbol": "pickaxe"}), lang).expect("updated");
        assert_eq!(
            (new["aktion"].as_str(), new["name"].as_str()),
            (Some("v_cycle_industrial_mode"), Some(now)),
            "{old} {name}"
        );
    }
    let greet = updated_settings(&json!({"aktion": "emote_greet", "name": "Grüssen"}), Lang::De).expect("greet");
    assert_eq!((greet["aktion"].as_str(), greet["name"].as_str()), (Some("emote_greet"), Some("Grüßen")));
    for burst in ["Salve +", "Burst +"] {
        let old = json!({"aktion": "v_weapon_countermeasure_decoy_burst_increase", "name": burst});
        assert_eq!(updated_settings(&old, Lang::De).expect("burst")["name"], "Flares +", "{burst}");
    }
    // A key the player named himself, and a key brought up to date, stay.
    assert!(updated_settings(&json!({"aktion": "toggleAttachHelmet", "name": "Kopf"}), Lang::De).is_none());
    assert!(updated_settings(&json!({"aktion": "toggleEquipHelmet", "name": "Helm"}), Lang::De).is_none());
    assert!(updated_settings(&json!({"aktion": "emote_greet", "name": "Grüßen"}), Lang::De).is_none());
    let factory: Value =
        serde_json::from_str(include_str!("../../../../streamdeck-plugin/werkstasten.json")).expect("json");
    assert_eq!(factory["aktionen"]["v_cycle_industrial_mode"]["eingabe"], "m");
    assert_eq!(versekit_core::streamdeck::short_name("toggleEquipHelmet", Lang::De), Some("HELM"));
}

#[test]
fn the_version_key_shows_the_version_of_verse_kit_also_without_it_and_a_press_does_nothing() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("V", Action::Version, json!({})), &mut verse);
    let word = versekit_core::streamdeck::version_word(env!("CARGO_PKG_VERSION"));
    let look = plugin.look(&plugin.keys["V"].clone());
    assert_eq!((look.label.as_str(), look.badge.expect("badge").word), ("VerseKit", word.clone()));
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "V"}), &mut verse);
    assert!(events(&out, "showAlert").is_empty() && without(&verse.commands).is_empty(), "nothing happens");
    verse.away = true;
    plugin.poll(&mut verse);
    assert_eq!(plugin.look(&plugin.keys["V"].clone()).badge.expect("badge").word, word, "without VerseKit too");
    assert_eq!(versekit_core::streamdeck::version_word("5.7.0-beta.6"), "5.7.0 · Beta 6");
    assert_eq!(versekit_core::streamdeck::version_word("5.7.0-rc.1"), "5.7.0 · RC 1");
    assert_eq!(versekit_core::streamdeck::version_word("5.7.0"), "5.7.0");
}

#[test]
fn a_hand_signal_says_below_its_name_that_it_plays_only_with_a_weapon_drawn() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(
        &appear("J", Action::Emote, json!({"aktion": "emote_cs_yes", "name": "Ja", "symbol": "check"})),
        &mut verse,
    );
    let look = plugin.look(&plugin.keys["J"].clone());
    assert_eq!(look.label, "Ja");
    let badge = look.badge.expect("badge");
    assert_eq!((badge.word.as_str(), badge.tone), ("mit Waffe", Tone::Muted), "a hint, no warning");
    // Another emote shows only its name; the key asked for stays the word below a hand signal too.
    plugin.on_event(&appear("W", Action::Emote, json!({"aktion": "emote_wave", "name": "Winken"})), &mut verse);
    assert_eq!(plugin.look(&plugin.keys["W"].clone()).badge, None);
    let shown = json!({"aktion": "emote_cs_yes", "name": "Ja", "taste_anzeigen": true});
    plugin.on_event(&appear("K", Action::Emote, shown), &mut verse);
    assert_eq!(plugin.look(&plugin.keys["K"].clone()).badge.expect("badge").word, "Ziffernblock 4");
    assert!(versekit_core::streamdeck::needs_weapon("player_emotes.emote_cs_stop"));
    assert!(!versekit_core::streamdeck::needs_weapon("emote_salute"));
}

/// The last list of game actions VerseKit was told.
fn last_reported(verse: &FakeVerse) -> Vec<String> {
    verse
        .commands
        .iter()
        .rev()
        .find_map(|c| match c {
            Command::GameActionsInUse(names) => Some(names.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

#[test]
fn the_game_actions_of_every_page_of_the_shipped_profile_are_reported_not_only_the_shown_keys() {
    let mut plugin =
        Plugin::new("PLUGIN", vec![ed("VerseKit-StreamDeck-Mobile-DE"), ed("VerseKit-StreamDeck-Mobile-EN")]);
    plugin
        .profile_actions
        .insert(ed("VerseKit-StreamDeck-Mobile-DE"), vec!["v_target_under_reticle".into(), "v_lights".into()]);
    plugin.profile_actions.insert(ed("VerseKit-StreamDeck-Mobile-EN"), vec!["v_english_only".into()]);
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "D1", "deviceInfo": {"type": 3, "name": "iPad"}}),
        &mut verse,
    );
    assert_eq!(last_reported(&verse), vec!["v_lights", "v_target_under_reticle"], "a page not shown yet counts");
    // A key of the player's own page: added, and it stays when the page changes.
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_shield_up"})), &mut verse);
    plugin.on_event(&json!({"event": "willDisappear", "context": "K1"}), &mut verse);
    assert_eq!(last_reported(&verse), vec!["v_lights", "v_shield_up", "v_target_under_reticle"]);
    // The language of VerseKit picks the profile.
    verse.set("sprache", json!("en"));
    plugin.poll(&mut verse);
    assert_eq!(last_reported(&verse), vec!["v_english_only", "v_shield_up"]);
}

#[test]
fn without_a_device_of_a_shipped_profile_only_the_shown_keys_count() {
    let (mut plugin, mut verse) = ready();
    plugin.profile_actions.insert(ed("VerseKit-StreamDeck-Mobile-DE"), vec!["v_target_under_reticle".into()]);
    plugin.on_event(&appear("K1", Action::GameAction, json!({"aktion": "v_lights"})), &mut verse);
    assert_eq!(last_reported(&verse), vec!["v_lights"]);
}

#[test]
fn the_report_of_the_game_actions_always_fits_into_one_command() {
    let mut plugin = Plugin::new("PLUGIN", vec![ed("VerseKit-StreamDeck-Mobile-DE")]);
    // More actions than a report may name, each with a name of the longest form.
    let long: Vec<String> =
        (0..streamdeck::MAX_REPORTED_ACTIONS + 40).map(|n| format!("v_{n:04}_{}", "x".repeat(89))).collect();
    plugin.profile_actions.insert(ed("VerseKit-StreamDeck-Mobile-DE"), long);
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "D1", "deviceInfo": {"type": 3, "name": "iPad"}}),
        &mut verse,
    );
    let names = last_reported(&verse);
    assert_eq!(names.len(), streamdeck::MAX_REPORTED_ACTIONS, "the most a report may name, all of them");
    let body = streamdeck::command_body(&Command::GameActionsInUse(names));
    assert!(body.len() <= streamdeck::MAX_BODY, "{}", body.len());
    assert!(streamdeck::parse_command(body.as_bytes()).is_ok());
}

#[test]
fn the_game_actions_of_a_profile_file_are_read_from_every_page_and_dial() {
    let mut zip = versekit_core::zip::Builder::new((2026, 1, 1, 0, 0, 0));
    let page = |actions: Value| json!({"Controllers": [{"Type": "Keypad", "Actions": actions}]}).to_string();
    zip.add("P.sdProfile/manifest.json", br#"{"Pages":{"Pages":["a","b"]}}"#).expect("add");
    let first = page(json!({
        "0,0": {"UUID": Action::GameAction.uuid(), "Settings": {"aktion": "v_target_under_reticle"}},
        "1,0": {"UUID": "com.elgato.streamdeck.system.hotkey", "Settings": {"aktion": "nicht_meins"}},
        "2,0": {"UUID": Action::Emote.uuid(), "Settings": {"aktion": "pc_emote_wave", "zurueck_seite": 1}}
    }));
    let second = page(json!({
        "0,0": {"UUID": Action::GameAction.uuid(), "Settings": {"aktion_links": "v_power_down", "aktion_rechts": "v_power_up", "aktion_druck": ""}},
        "1,0": {"UUID": Action::GameAction.uuid(), "Settings": {"aktion": "v_target_under_reticle"}}
    }));
    zip.add("P.sdProfile/Profiles/A/manifest.json", first.as_bytes()).expect("add");
    zip.add("P.sdProfile/Profiles/B/manifest.json", second.as_bytes()).expect("add");
    let file = zip.finish().expect("zip");
    let mut found = profile_game_actions(&file);
    found.sort();
    assert_eq!(found, vec!["pc_emote_wave", "v_power_down", "v_power_up", "v_target_under_reticle"]);
    assert!(profile_game_actions(b"kein zip").is_empty());
}

/// With real files, run by hand: the factory setting as XML (`VERSEKIT_PROBE_PROFILE`) and an `actionmaps.xml`
/// (`VERSEKIT_PROBE_ACTIONMAPS`, only read). Every game action of every shipped profile gets a key; nothing is left.
#[test]
#[ignore = "needs the files of a game, see the comment"]
fn every_game_action_of_the_shipped_profiles_gets_a_key_beside_real_bindings() {
    use versekit_core::streamdeck_fill::{Outcome, count, plan};
    let read = |name: &str| std::fs::read_to_string(std::env::var(name).expect(name)).expect(name);
    let profile = versekit_core::controls::Profile::from_xml(&read("VERSEKIT_PROBE_PROFILE")).expect("profile");
    let own = versekit_core::joysticks::bindings_from_text(&read("VERSEKIT_PROBE_ACTIONMAPS"));
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let mut names: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("profiles").flatten() {
        for name in profile_game_actions(&std::fs::read(entry.path()).expect("profile")) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names.sort();
    let items = plan(&names, &own, &profile, &[], false);
    let full = items.iter().filter(|i| i.outcome == Outcome::NoFreeKey).count();
    let counted = count(&items);
    println!(
        "{} actions, {} without a key, {} can be put in, {} with no free key",
        names.len(),
        counted.without_key,
        counted.addable,
        full
    );
    assert_eq!(full, 0);
    assert_eq!(counted.addable, counted.without_key, "one putting in leaves nothing missing");
}

#[test]
fn every_game_action_in_the_shipped_profiles_has_the_form_verse_kit_takes() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let mut files = 0;
    for entry in std::fs::read_dir(&folder).expect("profiles").flatten() {
        if entry.path().extension().and_then(|e| e.to_str()) != Some("streamDeckProfile") {
            continue;
        }
        files += 1;
        let names = profile_game_actions(&std::fs::read(entry.path()).expect("profile"));
        for name in &names {
            assert!(streamdeck::plausible_action_name(name), "{:?}: {name:?}", entry.file_name());
        }
        let body = streamdeck::command_body(&Command::GameActionsInUse(names.clone()));
        assert!(
            names.len() <= streamdeck::MAX_REPORTED_ACTIONS && body.len() <= streamdeck::MAX_BODY,
            "{:?}",
            entry.file_name()
        );
    }
    assert!(files >= 2);
}

#[test]
fn an_emote_without_a_page_or_without_a_shipped_profile_stays() {
    let (mut plugin, mut verse) = ready_with_ipad();
    plugin.on_event(&appear("E1", Action::Emote, json!({"aktion": "v_lights"})), &mut verse);
    let out = press_for(&mut plugin, &mut verse, "E1", Duration::from_millis(100));
    assert!(events(&out, "switchToProfile").is_empty());
    let (mut bare, mut verse) = ready();
    bare.on_event(&appear("E1", Action::Emote, json!({"aktion": "v_lights", "zurueck_seite": 2})), &mut verse);
    let out = press_for(&mut bare, &mut verse, "E1", Duration::from_millis(100));
    assert!(events(&out, "switchToProfile").is_empty(), "no shipped profile, no switch");
}

#[test]
fn a_counted_switch_switches_on_a_tap_is_unsure_and_a_long_hold_sets_it_back_without_sending() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("S1", Action::GameAction, json!({"aktion": "v_lights", "umschalter": true})), &mut verse);
    let badge = |p: &Plugin| p.look_of("S1").expect("key").badge.expect("badge");
    assert_eq!(badge(&plugin).word, "AUS?", "after a start the state is not known");
    press_for(&mut plugin, &mut verse, "S1", Duration::from_millis(150));
    let on = badge(&plugin);
    assert_eq!((on.word.as_str(), on.filled), ("AN?", true));
    assert_eq!(game_commands(&verse).len(), 2, "one press: down and up");
    let out = press_for(&mut plugin, &mut verse, "S1", SWITCH_RESET);
    assert_eq!(events(&out, "showOk").len(), 1);
    let back = badge(&plugin);
    assert_eq!((back.word.as_str(), back.filled), ("AUS", false), "set back and sure");
    assert_eq!(game_commands(&verse).len(), 2, "the hold sent nothing to the game");
    press_for(&mut plugin, &mut verse, "S1", Duration::from_millis(150));
    assert_eq!(badge(&plugin).word, "AN?", "counted again: unsure again");
}

#[test]
fn a_counted_switch_is_never_sent_while_it_is_held() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("S1", Action::GameAction, json!({"aktion": "v_lights", "umschalter": true})), &mut verse);
    plugin.on_event(&json!({"event": "keyDown", "context": "S1"}), &mut verse);
    assert!(game_commands(&verse).is_empty(), "the press waits for the key to come up");
    // The states of a counted switch differ without color.
    let mut pictures = Vec::new();
    for (on, sure) in [(false, false), (true, false), (false, true), (true, true)] {
        plugin.counted.insert("S1".into(), Counted { on, sure });
        pictures.push(crate::paint::grey(&crate::paint::png(&plugin.look_of("S1").expect("key"), Action::GameAction)));
    }
    let mut unique = pictures.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 4);
}

#[test]
fn the_bindings_folder_key_asks_verse_kit_and_says_ok() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("B1", Action::BindingsFolder, json!({})), &mut verse);
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "B1"}), &mut verse);
    assert_eq!(events(&out, "showOk").len(), 1);
    assert_eq!(without(&verse.commands), vec![Command::BindingsFolder]);
    verse.refuse = true;
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "B1"}), &mut verse);
    assert_eq!(events(&out, "showAlert").len(), 1);
}

#[test]
fn a_page_key_shows_the_symbol_of_its_page() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::Page, json!({"seite": "hf_hangar"})), &mut verse);
    assert_eq!(plugin.look(&plugin.keys["K1"].clone()).icon, "plane");
    for page in streamdeck::PAGES {
        assert!(render::icon_known(page_icon(page)), "{page}: {}", page_icon(page));
    }
}

#[test]
fn a_name_in_two_lines_is_split_where_the_lines_are_most_even() {
    let (lines, _) = crate::paint::lines_of("Key bindings folder", true).expect("fits");
    assert_eq!(lines, vec!["Key bindings".to_string(), "folder".to_string()]);
}

#[test]
fn the_plugin_tells_verse_kit_its_version_whenever_verse_kit_answers_anew() {
    let (mut plugin, mut verse) = ready();
    let told = |v: &FakeVerse| v.commands.iter().filter(|c| matches!(c, Command::PluginVersion(_))).count();
    assert_eq!(told(&verse), 1, "on the first answer");
    assert!(verse.commands.contains(&Command::PluginVersion(crate::pack::version())));
    plugin.poll(&mut verse);
    assert_eq!(told(&verse), 1, "not again while VerseKit keeps answering");
    verse.away = true;
    plugin.poll(&mut verse);
    verse.away = false;
    plugin.poll(&mut verse);
    assert_eq!(told(&verse), 2, "VerseKit started anew: told again");
}

#[test]
fn the_name_of_a_key_with_a_state_stands_at_18_pixels_or_more_in_one_or_two_lines_without_a_cut() {
    let mut problems = Vec::new();
    for lang in ["de", "en"] {
        let (mut plugin, mut verse) = ready();
        verse.set("sprache", json!(lang));
        verse.set("contested", json!({"offen": true, "sekunden": 3300}));
        plugin.poll(&mut verse);
        for (i, action) in Action::ALL.iter().enumerate() {
            plugin.on_event(&appear(&format!("Z{i}"), *action, json!({})), &mut verse);
            let look = plugin.look_of(&format!("Z{i}")).expect("key");
            if look.badge.is_none() {
                continue;
            }
            let (lines, size) = crate::paint::state_name(&look.label, crate::paint::style().font);
            if size < crate::paint::style().font_min || lines.iter().any(|l| l.ends_with('…')) {
                problems.push(format!("{lang} {action:?} „{}“: {lines:?} at {size}", look.label));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "names of keys with a state that stand smaller than 18 pixels or cut:\n{}",
        problems.join("\n")
    );
}

#[test]
fn the_mining_scanner_shows_its_state_and_switches_through_verse_kit() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("M1", Action::MiningScanner, json!({})), &mut verse);
    let off = plugin.look(&plugin.keys["M1"].clone()).badge.expect("badge");
    assert_eq!((off.word.as_str(), off.filled), ("AUS", false));
    verse.set("mining_scanner", json!({"an": true}));
    let out = plugin.on_event(&json!({"event": "keyDown", "context": "M1"}), &mut verse);
    assert_eq!(without(&verse.commands), vec![Command::MiningScanner], "the press goes to VerseKit, not as F22");
    assert_eq!(events(&out, "setImage").len(), 1, "the key shows the new state at once");
    let on = plugin.look(&plugin.keys["M1"].clone()).badge.expect("badge");
    assert_eq!((on.word.as_str(), on.filled), ("AN", true));
}

#[test]
fn click_through_and_sounds_show_their_state_and_switch_through_verse_kit() {
    for (action, field, command) in [
        (Action::ClickThrough, "durchklick", Command::ClickThrough),
        (Action::Sounds, "toene", Command::Sounds),
        (Action::StickyNotes, "haftzettel", Command::StickyNotes),
    ] {
        let (mut plugin, mut verse) = ready();
        plugin.on_event(&appear("S1", action, json!({})), &mut verse);
        let off = plugin.look(&plugin.keys["S1"].clone()).badge.expect("badge");
        assert_eq!((off.word.as_str(), off.filled), ("AUS", false), "{action:?}");
        verse.set(field, json!({"an": true}));
        let out = plugin.on_event(&json!({"event": "keyDown", "context": "S1"}), &mut verse);
        assert_eq!(without(&verse.commands), vec![command], "{action:?}");
        assert_eq!(events(&out, "setImage").len(), 1, "{action:?}: the new state at once");
        let on = plugin.look(&plugin.keys["S1"].clone()).badge.expect("badge");
        assert_eq!((on.word.as_str(), on.filled), ("AN", true), "{action:?}");
    }
}

#[test]
fn durations_read_as_hours_minutes_or_seconds() {
    assert_eq!(duration(45), "45 s");
    assert_eq!(duration(61), "1 min");
    assert_eq!(duration(3725), "1:02 h");
}

fn radar_state(on: bool) -> Value {
    json!({"strom_sensoren": {"wert": "", "kurz": "", "anteil": null, "an": on}})
}

#[test]
fn without_power_to_the_radar_ping_and_scan_say_so() {
    let mut plugin = Plugin::new("PLUGIN", Vec::new());
    let mut verse = FakeVerse::new();
    let bound = |id: &str| json!({"id": id, "art": "tastatur", "taste": "F1", "eingabe": "f1", "name": id, "karte": "spaceship_movement"});
    verse.bindings = json!({"aktionen": [bound("v_invoke_ping"), bound("v_set_scan_mode"), bound("v_eject")]});
    plugin.poll(&mut verse);
    for (context, action) in [("P", "v_invoke_ping"), ("S", "v_set_scan_mode"), ("E", "v_eject")] {
        plugin.on_event(&appear(context, Action::GameAction, json!({"aktion": action})), &mut verse);
    }
    for (on, shown) in [(false, true), (true, false)] {
        verse.set(streamdeck::FIELD_TELEMETRY, radar_state(on));
        plugin.poll(&mut verse);
        for context in ["P", "S", "E"] {
            let key = plugin.keys[context].clone();
            let off = plugin.t("sd_z_radar_aus");
            let says = shown && context != "E";
            let note = plugin.face_note(context).map(|b| b.word);
            assert_eq!(note.as_deref() == Some(off.as_str()), says, "{context}, radar {on}: {note:?}");
            assert_ne!(plugin.action_look(context, &key).name, off, "the name of the action stays");
            let badge = plugin.look(&key).badge.map(|b| b.word);
            assert_eq!(badge.as_deref() == Some(off.as_str()), says, "{context}, radar {on}: {badge:?}");
        }
    }
}

fn telemetry(values: &[(&str, &str, Option<f64>)]) -> Value {
    let map: serde_json::Map<String, Value> =
        values.iter().map(|(k, v, s)| (k.to_string(), json!({"wert": v, "kurz": v, "anteil": s}))).collect();
    Value::Object(map)
}

#[test]
fn a_telemetry_key_shows_the_value_the_player_chose_and_nothing_made_up_without_it() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("T1", Action::Telemetry, json!({"wert": "durst"})), &mut verse);
    plugin.on_event(&appear("T2", Action::Telemetry, json!({})), &mut verse);
    let look = plugin.look(&plugin.keys["T1"].clone());
    assert_eq!(look.label, "Durst");
    assert_eq!(look.icon, "cig-thirst", "the symbol of the game");
    assert_eq!(look.badge.expect("badge").word, "ohne Daten", "no telemetry, no value");
    verse.set(
        streamdeck::FIELD_TELEMETRY,
        telemetry(&[("durst", "64 %", Some(0.64)), ("gesundheit", "97 %", Some(0.97))]),
    );
    plugin.poll(&mut verse);
    assert_eq!(plugin.look(&plugin.keys["T1"].clone()).badge.expect("badge").word, "64 %");
    // Without a choice the key shows the first suggested value.
    let first = plugin.look(&plugin.keys["T2"].clone());
    assert_eq!((first.label.as_str(), first.badge.expect("badge").word.as_str()), ("Gesundheit", "97 %"));
    let before = verse.commands.len();
    let pressed = plugin.on_event(&json!({"event": "keyDown", "context": "T1"}), &mut verse);
    plugin.on_event(&json!({"event": "keyUp", "context": "T1"}), &mut verse);
    assert_eq!(verse.commands.len(), before);
    assert!(events(&pressed, "showAlert").is_empty());
}

#[test]
fn a_telemetry_dial_turns_through_the_list_of_the_player_and_keeps_its_place() {
    let (mut plugin, mut verse) = ready();
    let settings = json!({"werte": ["tempo", "konto", "gibt_es_nicht", "tempo"]});
    plugin.on_event(
        &json!({"event": "willAppear", "action": Action::Telemetry.uuid(), "context": "R1", "device": "D1",
                            "payload": {"settings": settings, "controller": "Encoder"}}),
        &mut verse,
    );
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry(&[("tempo", "123 m/s", None), ("konto", "1,3M", None)]));
    plugin.poll(&mut verse);
    let look = plugin.telemetry_dial_look(&plugin.keys["R1"].clone());
    assert_eq!((look.label.as_str(), look.value.as_str(), look.line.as_str()), ("Tempo", "123 m/s", "1/2"));
    for (ticks, label) in [(1, "Kontostand"), (1, "Tempo"), (-1, "Kontostand"), (-3, "Tempo")] {
        let out =
            plugin.on_event(&json!({"event": "dialRotate", "context": "R1", "payload": {"ticks": ticks}}), &mut verse);
        assert_eq!(events(&out, "setSettings").len(), 1, "the place is kept in the settings");
        assert_eq!(plugin.telemetry_dial_look(&plugin.keys["R1"].clone()).label, label, "after {ticks}");
    }
    let before = verse.commands.len();
    plugin.on_event(&json!({"event": "dialDown", "context": "R1"}), &mut verse);
    plugin.on_event(&json!({"event": "dialUp", "context": "R1"}), &mut verse);
    assert_eq!(verse.commands.len(), before, "a press does nothing");
    // A share draws its bar instead of the line.
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry(&[("tempo", "50 %", Some(0.5))]));
    plugin.poll(&mut verse);
    assert_eq!(
        plugin.telemetry_dial_look(&plugin.keys["R1"].clone()).share,
        Some(crate::render::Bar::Fill { percent: 50, colour: None })
    );
    // A supply low on its threshold fills in the colour of its level; a value with a good middle shows its scale.
    let mut low = telemetry(&[("tempo", "15 %", Some(0.15))]);
    low["tempo"]["stufe"] = json!("orange");
    verse.set(streamdeck::FIELD_TELEMETRY, low);
    plugin.poll(&mut verse);
    assert_eq!(
        plugin.telemetry_dial_look(&plugin.keys["R1"].clone()).share,
        Some(crate::render::Bar::Fill { percent: 15, colour: Some("orange") })
    );
    let mut scale = telemetry(&[("tempo", "1,00 atm", None)]);
    scale["tempo"]["skala"] = json!({"stelle": 0.5, "stufen": [[0.0, "rot"], [0.5, "gruen"], [1.0, "rot"]]});
    verse.set(streamdeck::FIELD_TELEMETRY, scale);
    plugin.poll(&mut verse);
    assert_eq!(
        plugin.telemetry_dial_look(&plugin.keys["R1"].clone()).share,
        Some(crate::render::Bar::Scale { at: 50, stops: vec![(0, "rot"), (50, "gruen"), (100, "rot")] })
    );
    // A heading shows its degrees large and its direction below them.
    let mut heading = telemetry(&[("tempo", "332° NW", None)]);
    heading["tempo"]["richtung"] = json!("NW");
    verse.set(streamdeck::FIELD_TELEMETRY, heading);
    plugin.poll(&mut verse);
    let look = plugin.telemetry_dial_look(&plugin.keys["R1"].clone());
    assert_eq!((look.value.as_str(), look.line.as_str()), ("332°", "NW"));
    // Without a list of its own the dial takes the suggested one.
    assert_eq!(streamdeck::dial_values(&json!({})), streamdeck::SUGGESTED_DIAL.to_vec());
}

/// The settings of every game action dial of the shipped profiles, all pages.
fn shipped_dials() -> Vec<(String, Value)> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let mut dials = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("profiles").flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let bytes = std::fs::read(entry.path()).expect("profile");
        let Ok(entries) = versekit_core::zip::entries(&bytes) else { continue };
        for file in &entries {
            if !file.name.to_ascii_lowercase().ends_with("/manifest.json") {
                continue;
            }
            let Some(page) =
                versekit_core::zip::read(&bytes, file).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            else {
                continue;
            };
            for controller in page["Controllers"].as_array().into_iter().flatten().filter(|c| c["Type"] == "Encoder") {
                for action in controller["Actions"].as_object().into_iter().flat_map(|m| m.values()) {
                    if action["UUID"] == Action::GameAction.uuid() {
                        dials.push((format!("{name} {}", page["Name"]), action["Settings"].clone()));
                    }
                }
            }
        }
    }
    dials
}

/// The picture of a game action dial with these settings in this plugin, drawn as a new dial each time (a dial gets
/// only so many pictures a second).
fn dial_picture(plugin: &mut Plugin, verse: &mut FakeVerse, settings: Value) -> String {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let context = format!("RX{}", NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    let out = plugin.on_event(&dial(&context, settings), verse);
    let picture = events(&out, "setFeedback").last().map(|e| e["payload"][crate::pack::DIAL_PICTURE].to_string());
    plugin.on_event(&json!({"event": "willDisappear", "context": context}), verse);
    picture.expect("a picture")
}

/// Without telemetry (the stream not switched on, or the game not running) every game action dial of the shipped
/// profiles looks exactly as without a value to show; with telemetry the dials of speed and shields show theirs.
#[test]
fn without_telemetry_every_dial_of_the_profiles_looks_as_before() {
    let dials = shipped_dials();
    assert!(dials.len() >= 40, "the dials of the Plus XL profiles: {}", dials.len());
    let (mut plugin, mut verse) = ready();
    // Every game action of the dials is bound, so each dial draws its symbol, not the warning of a missing key.
    if let Some(list) = verse.bindings["aktionen"].as_array_mut() {
        for (_, settings) in &dials {
            for field in ["aktion_links", "aktion_rechts", "aktion_druck"] {
                if let Some(id) = settings[field].as_str().filter(|id| !id.is_empty()) {
                    list.push(json!({"id": id, "art": "tastatur", "taste": "F1", "name": id, "gruppe": "Regler"}));
                }
            }
        }
    }
    verse.set("belegung_stand", json!("regler"));
    plugin.poll(&mut verse);
    let mut shown = 0;
    for (place, settings) in &dials {
        let mut none = settings.clone();
        none["anzeige"] = json!("keiner");
        let before = dial_picture(&mut plugin, &mut verse, none.clone());
        assert_eq!(dial_picture(&mut plugin, &mut verse, settings.clone()), before, "{place}: {settings}");
        // On foot: the telemetry runs, but sends no value of a ship.
        verse.set(streamdeck::FIELD_TELEMETRY, telemetry(&[("gesundheit", "97 %", Some(0.97))]));
        plugin.poll(&mut verse);
        assert_eq!(dial_picture(&mut plugin, &mut verse, settings.clone()), before, "{place} on foot");
        verse.set(streamdeck::FIELD_TELEMETRY, Value::Null);
        plugin.poll(&mut verse);
        let key = Key {
            action: Action::GameAction,
            settings: settings.clone(),
            device: "D1".into(),
            controller: Controller::Encoder,
            page: None,
        };
        if streamdeck::shown_value(settings, &Plugin::game_actions(&key)).is_some() {
            shown += 1;
        }
    }
    assert!(shown >= 10, "dials that will show a value with telemetry: {shown}");
}

#[test]
fn a_game_action_dial_shows_the_value_of_the_telemetry_or_its_switch() {
    let (mut plugin, mut verse) = ready();
    let speed = json!({"aktion_links": "v_ifcs_speed_limiter_decrement", "aktion_rechts": "v_ifcs_speed_limiter_increment", "name": "Tempo"});
    let weapons =
        json!({"aktion_links": "v_engineering_assignment_weapons_decrease", "name": "Waffen", "energie": true});
    plugin.on_event(&dial("R1", speed.clone()), &mut verse);
    plugin.on_event(&dial("R2", weapons), &mut verse);
    let mut none = speed.clone();
    none["anzeige"] = json!("keiner");
    plugin.on_event(&dial("R3", none), &mut verse);
    let mut chosen = speed;
    chosen["anzeige"] = json!("quantum");
    plugin.on_event(&dial("R4", chosen), &mut verse);
    let mut values = telemetry(&[("tempo", "123 m/s", None), ("quantum", "85 %", Some(0.85))]);
    values["strom_waffen"] = json!({"wert": "An", "kurz": "An", "anteil": null, "an": true});
    verse.set(streamdeck::FIELD_TELEMETRY, values);
    let out = plugin.poll(&mut verse);
    assert!(!events(&out, "setFeedback").is_empty(), "drawn anew with the values");
    let look = |plugin: &Plugin, context: &str| plugin.dial_look(context, &plugin.look(&plugin.keys[context].clone()));
    assert_eq!(look(&plugin, "R1").value.as_deref(), Some("123 m/s"));
    assert_eq!((look(&plugin, "R2").value, look(&plugin, "R2").on), (None, Some(true)), "a switch fills the ring");
    assert_eq!((look(&plugin, "R3").value, look(&plugin, "R3").on), (None, None), "none chosen");
    assert_eq!(look(&plugin, "R4").value.as_deref(), Some("85 %"), "another value chosen");
    // VerseKit gone: nothing is shown that is not known now.
    verse.away = true;
    plugin.poll(&mut verse);
    assert_eq!(look(&plugin, "R1").value, None);
}

#[test]
fn a_telemetry_dial_takes_the_list_of_the_page_it_stands_on() {
    let (mut plugin, mut verse) = ipad_on_page(4);
    plugin.on_event(
        &json!({"event": "willAppear", "action": Action::Telemetry.uuid(), "context": "T1", "device": "D1",
                            "payload": {"settings": {}, "controller": "Encoder"}}),
        &mut verse,
    );
    assert_eq!(plugin.keys["T1"].page.as_deref(), Some("Flug"));
    let all = [
        ("tempo", "12 m/s", None),
        ("wasserstoff", "99 %", Some(0.99)),
        ("quantum", "85 %", Some(0.85)),
        ("schilde", "100 %", Some(1.0)),
        ("zustand", "98 %", Some(0.98)),
    ];
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry(&all));
    plugin.poll(&mut verse);
    let look = plugin.telemetry_dial_look(&plugin.keys["T1"].clone());
    assert_eq!((look.label.as_str(), look.line.as_str()), ("Tempo", "1/5"), "the list of Flug");
    plugin.on_event(&json!({"event": "dialRotate", "context": "T1", "payload": {"ticks": 1}}), &mut verse);
    assert_eq!(plugin.telemetry_dial_look(&plugin.keys["T1"].clone()).label, "Wasserstoff");
    // LIVE 4.10.3 sends no quantum fuel, no health and no shields of the ship: the list of Flug leaves them out.
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry(&all[..2]));
    plugin.poll(&mut verse);
    plugin.on_event(&json!({"event": "dialRotate", "context": "T1", "payload": {"ticks": 1}}), &mut verse);
    let look = plugin.telemetry_dial_look(&plugin.keys["T1"].clone());
    assert_eq!((look.label.as_str(), look.line.as_str()), ("Tempo", "1/2"), "around after Wasserstoff");
    let out = plugin.on_event(&json!({"event": "propertyInspectorDidAppear", "context": "T1"}), &mut verse);
    let payload = &events(&out, "sendToPropertyInspector")[0]["payload"];
    assert_eq!(
        payload["vorschlag_regler"],
        json!(streamdeck::page_dial_values("Flug")),
        "the settings page starts from it"
    );
    // A page the plugin does not know: the suggested list.
    let (mut other, mut verse) = ready();
    other.on_event(
        &json!({"event": "willAppear", "action": Action::Telemetry.uuid(), "context": "T2", "device": "D1",
                           "payload": {"settings": {}, "controller": "Encoder"}}),
        &mut verse,
    );
    let suggested: Vec<(&str, &str, Option<f64>)> =
        streamdeck::SUGGESTED_DIAL.iter().map(|k| (*k, "1", None)).collect();
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry(&suggested));
    other.poll(&mut verse);
    assert_eq!(other.keys["T2"].page, None);
    assert_eq!(
        other.telemetry_dial_look(&other.keys["T2"].clone()).line,
        format!("1/{}", streamdeck::SUGGESTED_DIAL.len())
    );
}

#[test]
fn the_settings_page_of_a_game_action_dial_offers_what_it_shows() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&dial("R1", json!({"aktion_links": "v_ifcs_speed_limiter_decrement"})), &mut verse);
    let out = plugin.on_event(&json!({"event": "propertyInspectorDidAppear", "context": "R1"}), &mut verse);
    let payload = &events(&out, "sendToPropertyInspector")[0]["payload"];
    assert_eq!(payload["anzeige_auto"], "Tempo");
    for key in ["sd_pi_anzeige", "sd_pi_anzeige_h", "sd_pi_anzeige_auto", "sd_pi_anzeige_keine"] {
        assert!(!payload["texte"][key].as_str().unwrap_or("").is_empty(), "{key}");
    }
}

/// The keys and dials that move the faces of the shield say "Rundum" in a ship with a bubble shield; with faces, with
/// no ship known and on other keys they stay as they are.
#[test]
fn the_shield_faces_say_rundum_in_a_ship_with_a_bubble_shield() {
    let (mut plugin, mut verse) = ready();
    if let Some(list) = verse.bindings["aktionen"].as_array_mut() {
        for (id, key) in [
            ("v_shield_raise_level_back", "F1"),
            ("v_shield_raise_level_forward", "F2"),
            ("v_shield_reset_level", "F3"),
            ("v_power_toggle_shields", "O"),
        ] {
            list.push(json!({"id": id, "art": "tastatur", "taste": key, "name": id, "gruppe": "Schilde"}));
        }
    }
    verse.set("belegung_stand", json!("schilde"));
    plugin.poll(&mut verse);
    let faces = json!({"aktion_links": "v_shield_raise_level_back", "aktion_rechts": "v_shield_raise_level_forward",
                       "aktion_druck": "v_shield_reset_level", "name": "Schild V/H"});
    plugin.on_event(&dial("R1", faces), &mut verse);
    plugin.on_event(
        &appear("K1", Action::GameAction, json!({"aktion": "v_shield_raise_level_back", "name": "Hinten"})),
        &mut verse,
    );
    plugin.on_event(
        &appear("K2", Action::GameAction, json!({"aktion": "v_power_toggle_shields", "name": "Schilde"})),
        &mut verse,
    );
    let dial_value = |plugin: &Plugin| {
        let key = plugin.keys["R1"].clone();
        plugin.dial_look("R1", &plugin.look(&key)).value
    };
    let badge = |plugin: &Plugin, context: &str| plugin.look(&plugin.keys[context].clone()).badge.map(|b| b.word);
    assert_eq!(dial_value(&plugin), None, "no ship known");
    verse.set(streamdeck::FIELD_SHIELD, streamdeck::shield_value(Some(streamdeck::ShieldKind::Quadrant)));
    plugin.poll(&mut verse);
    assert_eq!(dial_value(&plugin), None, "faces to move");
    assert_ne!(badge(&plugin, "K1").as_deref(), Some("Rundum"));
    verse.set(streamdeck::FIELD_SHIELD, streamdeck::shield_value(Some(streamdeck::ShieldKind::Bubble)));
    let out = plugin.poll(&mut verse);
    assert_eq!(dial_value(&plugin).as_deref(), Some("Rundum"));
    assert_eq!(badge(&plugin, "K1").as_deref(), Some("Rundum"), "a key of one face");
    assert_ne!(badge(&plugin, "K2").as_deref(), Some("Rundum"), "the power of the shields stays");
    assert!(!events(&out, "setFeedback").is_empty(), "the dial is drawn anew");
    verse.set("sprache", json!("en"));
    plugin.poll(&mut verse);
    assert_eq!(dial_value(&plugin).as_deref(), Some("Bubble"));
    // A press still goes to the game: the hint changes only what the dial shows.
    plugin.on_event(&json!({"event": "dialDown", "context": "R1"}), &mut verse);
    assert!(game_presses(&verse).iter().any(|(a, _)| a == "v_shield_reset_level"));
}

#[test]
fn the_settings_page_of_a_telemetry_key_gets_every_value_of_the_catalogue() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("T1", Action::Telemetry, json!({})), &mut verse);
    let out = plugin.on_event(&json!({"event": "propertyInspectorDidAppear", "context": "T1"}), &mut verse);
    let payload = &events(&out, "sendToPropertyInspector")[0]["payload"];
    let values = payload["werte"].as_array().expect("values");
    assert_eq!(values.len(), versekit_core::telemetry::catalog::CATALOG.len());
    assert!(values.iter().any(|v| v["id"] == "durst" && v["name"] == "Durst" && v["gruppe"] == "Vitalwerte"));
    assert_eq!(payload["vorschlag_taste"], streamdeck::SUGGESTED_KEYS[0]);
    for key in ["sd_pi_wert", "sd_pi_werte", "sd_pi_hinzu", "sd_pi_weg", "sd_pi_hoch", "sd_pi_runter"] {
        assert!(!payload["texte"][key].as_str().unwrap_or("").is_empty(), "{key}");
    }
}

/// The picture a key was sent last in `out`.
fn picture_in(out: &[Value]) -> String {
    events(out, "setImage").last().and_then(|m| m["payload"]["image"].as_str()).expect("a picture").to_string()
}

#[test]
fn the_colours_of_all_keys_come_from_the_global_settings_and_every_key_is_drawn_anew() {
    let (mut plugin, mut verse) = ready();
    let colourful = picture_in(&plugin.on_event(&appear("K1", Action::Overlay, json!({})), &mut verse));
    let global = |settings: Value| json!({"event": "didReceiveGlobalSettings", "payload": {"settings": settings}});
    let white = plugin.on_event(&global(json!({"farbschema": "eine", "farbe_alle": "#ffffff"})), &mut verse);
    assert_eq!(plugin.scheme, crate::paint::Scheme::One(versekit_core::theme::Color::parse("#ffffff").expect("white")));
    assert_ne!(picture_in(&white), colourful, "the key is drawn white");
    // The same settings again draw nothing; back to colourful draws the first picture again.
    assert!(
        events(
            &plugin.on_event(&global(json!({"farbschema": "eine", "farbe_alle": "#ffffff"})), &mut verse),
            "setImage"
        )
        .is_empty()
    );
    assert_eq!(picture_in(&plugin.on_event(&global(json!({"farbschema": "bunt"})), &mut verse)), colourful);
}

#[test]
fn the_colour_of_a_key_goes_before_the_colour_of_all_keys() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {"farbschema": "eine", "farbe_alle": "#ffffff"}}}), &mut verse);
    let all_white = picture_in(&plugin.on_event(&appear("K1", Action::Overlay, json!({})), &mut verse));
    let own =
        json!({"event": "didReceiveSettings", "context": "K1", "payload": {"settings": {"eigene_farbe": "#ff6fae"}}});
    let pink = picture_in(&plugin.on_event(&own, &mut verse));
    assert_ne!(pink, all_white);
    let look = plugin.look_of("K1").expect("key");
    let colours = crate::paint::KeyColours {
        scheme: crate::paint::Scheme::default(),
        own: versekit_core::theme::Color::parse("#ff6fae"),
    };
    assert_eq!(
        pink,
        crate::paint::data_url(&crate::paint::png_in(&look, Action::Overlay, &colours)),
        "pink whatever the scheme"
    );
}

#[test]
fn the_property_inspector_chooses_the_colours_of_all_keys_and_nothing_else_of_the_global_settings_is_lost() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(
        &json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {"profil_angeboten": ["IPAD"]}}}),
        &mut verse,
    );
    let first = picture_in(&plugin.on_event(&appear("K1", Action::Overlay, json!({})), &mut verse));
    let shown = plugin.on_event(&json!({"event": "propertyInspectorDidAppear", "context": "K1"}), &mut verse);
    let colours = &events(&shown, "sendToPropertyInspector")[0]["payload"]["farben"];
    assert_eq!(colours["farbschema"], "bunt");
    assert_eq!(colours["palette"].as_array().expect("palette").len(), 11);
    assert_eq!(colours["palette"][0], json!({"farbe": "#9ce430", "name": "VerseKit-Grün"}));
    assert_eq!(colours["palette"][10], json!({"farbe": "#e77e23", "name": "Bernstein"}));
    assert_eq!(colours["arten"].as_array().expect("kinds").len(), crate::paint::KEY_COLOURS.len());
    assert!(colours["arten"].as_array().expect("kinds").iter().all(|k| !k["name"].as_str().unwrap_or("").is_empty()));
    let ask = |payload: Value| json!({"event": "sendToPlugin", "context": "K1", "payload": payload});
    let out = plugin.on_event(
        &ask(json!({"frage": "farben", "farbschema": "je_art", "farbe_alle": "#ffffff", "farben_je_art": {"gruen": "#4da3ff", "lila": "#000000", "rot": "kaputt"}})),
        &mut verse,
    );
    let saved = &events(&out, "setGlobalSettings")[0]["payload"];
    assert_eq!(saved["profil_angeboten"], json!(["IPAD"]), "the offered profiles stay");
    assert_eq!(saved["farbschema"], "je_art");
    assert_eq!(saved["farben_je_art"], json!({"gruen": "#4da3ff"}), "only categories with a colour");
    assert_ne!(picture_in(&out), first, "the green overlay key turns blue");
    // An unknown scheme changes nothing.
    assert!(plugin.on_event(&ask(json!({"frage": "farben", "farbschema": "grell"})), &mut verse).is_empty());
    // A profile offered later keeps the colours.
    plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "MK2", "deviceInfo": {"type": 0, "name": "Stream Deck"}}),
        &mut verse,
    );
    plugin.profiles = vec![ed("VerseKit-StreamDeck-MK2-DE")];
    let offered = plugin.on_event(
        &json!({"event": "deviceDidConnect", "device": "MK2", "deviceInfo": {"type": 0, "name": "Stream Deck"}}),
        &mut verse,
    );
    let saved = &events(&offered, "setGlobalSettings")[0]["payload"];
    assert_eq!(saved["farbschema"], "je_art");
    let mark = offer_mark("MK2", edition_for("VerseKit-StreamDeck-MK2", PROFILE_EDITION));
    assert_eq!(saved["profil_angeboten"], json!(["IPAD", mark]));
}

#[test]
fn every_key_has_the_settings_page_with_its_colour() {
    let manifest = crate::pack::manifest(&[]);
    for entry in manifest["Actions"].as_array().expect("actions") {
        assert_eq!(entry["PropertyInspectorPath"], "ui/inspector.html", "{}", entry["UUID"]);
    }
    for id in ["farbe_taste", "farbschema", "farbe_alle_wahl", "farben_je_art_wahl", "type = \"color\"", "eigene_farbe"]
    {
        assert!(include_str!("../inspector.html").contains(id), "{id}");
    }
}

/// The key of the CrimeStat at a level, or without telemetry: its look and its picture.
fn crimestat_key(level: Option<i64>) -> (Look, Vec<u8>) {
    use versekit_core::telemetry::catalog::Reading;
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("C", Action::CrimeStat, json!({})), &mut verse);
    if let Some(level) = level {
        verse.set(streamdeck::FIELD_TELEMETRY, telemetry_at("straftat", Reading::Whole(level)));
        plugin.poll(&mut verse);
    }
    let look = plugin.look(&plugin.keys["C"].clone());
    let png = crate::paint::png(&look, Action::CrimeStat);
    (look, png)
}

#[test]
fn the_crimestat_key_shows_the_shield_with_the_stars_and_wanted_from_level_one() {
    let (plugin, _) = ready();
    let (none, _) = crimestat_key(None);
    assert_eq!(none.icon, "cig-crimestat-0", "the shield without data");
    assert_eq!(none.badge.as_ref().map(|b| (b.word.clone(), b.tone)), Some((plugin.t("sd_z_ab"), Tone::Muted)));
    let (calm, calm_png) = crimestat_key(Some(0));
    assert_eq!((calm.icon, calm.badge.is_none()), ("cig-crimestat-0", true), "level 0: the tick, no word");
    for level in 1..=5 {
        let (look, _) = crimestat_key(Some(level));
        assert_eq!(look.icon, format!("cig-crimestat-{level}"), "level {level}");
        let badge = look.badge.expect("wanted");
        assert_eq!(
            (badge.word, badge.filled, badge.tone),
            (format!("CS {level}"), true, Tone::Accent),
            "level {level}"
        );
    }
    // The shield is drawn: the stars make a picture of its own, and the shield fills more than a few pixels.
    let (_, wanted_png) = crimestat_key(Some(3));
    assert_ne!(calm_png, wanted_png, "the picture of the stars is not the one of the tick");
    let calm = image::load_from_memory(&calm_png).expect("png").to_rgba8();
    let (size, _) = calm.dimensions();
    let shield = calm
        .enumerate_pixels()
        .filter(|(x, y, p)| *y < size / 2 && *x > size / 4 && *x < size * 3 / 4 && p[1] > 150)
        .count();
    assert!(shield > 150, "the shield in the green of the key: {shield} pixels");
    // A press does nothing.
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("C", Action::CrimeStat, json!({})), &mut verse);
    plugin.on_event(&json!({"event": "keyDown", "context": "C", "payload": {}}), &mut verse);
    assert!(without(&verse.commands).is_empty(), "{:?}", verse.commands);
}

/// Writes the CrimeStat key at every level and without data, in German and English, into `VERSEKIT_RENDER_OUT`.
#[test]
#[ignore = "writes pictures to look at"]
fn pictures_of_the_crimestat_key_to_look_at() {
    let Some(out) = std::env::var_os("VERSEKIT_RENDER_OUT") else { return };
    let out = std::path::Path::new(&out);
    std::fs::create_dir_all(out).expect("folder");
    let mut levels: Vec<Option<i64>> = vec![None];
    levels.extend((0..=5).map(Some));
    for lang in [Lang::De, Lang::En] {
        for level in &levels {
            let (mut look, _) = crimestat_key(*level);
            // The words in the language of the picture.
            look.label = versekit_core::language::t_in(lang, "sd_a_crimestat");
            if let Some(badge) = &mut look.badge
                && !badge.filled
            {
                badge.word = versekit_core::language::t_in(lang, "sd_z_ab");
            }
            let name = level.map_or_else(|| "ohne-daten".to_string(), |l| format!("stufe-{l}"));
            let png = crate::paint::png(&look, Action::CrimeStat);
            std::fs::write(out.join(format!("sd-crimestat-{}-{name}.png", lang.code())), png).expect("save");
        }
    }
}

/// The value key names the level of the CrimeStat, never a bare word.
#[test]
fn the_crimestat_value_key_names_the_level() {
    use versekit_core::telemetry::catalog::Reading;
    for level in 1..=5 {
        let (mut plugin, mut verse) = ready();
        let settings = json!({"wert": "straftat", "darstellung": "wert"});
        plugin.on_event(&appear("V", Action::Telemetry, settings), &mut verse);
        verse.set(streamdeck::FIELD_TELEMETRY, telemetry_at("straftat", Reading::Whole(level)));
        plugin.poll(&mut verse);
        let Some(crate::plugin::new_keys::KeyFace::Value(look)) = plugin.face_of("V") else {
            panic!("a value key");
        };
        assert_eq!((look.value.as_deref(), look.unit.as_str()), (Some(format!("CS {level}").as_str()), ""), "{level}");
    }
}

/// A dial with tabs on the touch strip of the action `action`, as the Stream Deck program starts it.
fn panel_dial(plugin: &mut Plugin, verse: &mut FakeVerse, context: &str, action: Action) {
    let appear = json!({"event": "willAppear", "action": action.uuid(), "context": context, "device": "D1",
                        "payload": {"settings": {}, "controller": "Encoder"}});
    let drawn = plugin.on_event(&appear, verse);
    assert_eq!(events(&drawn, "setFeedback").len(), 1, "{action:?}: drawn as a dial");
}

/// The telemetry of a flight, a contract and a place, for the dials with tabs.
fn panel_telemetry() -> Value {
    use versekit_core::telemetry::catalog::Reading;
    let readings = [
        ("spielername", Reading::Text("Xharig".into())),
        ("straftat", Reading::Whole(2)),
        ("ort", Reading::Text("Stanton › Hurston › Lorville".into())),
        ("auftrag", Reading::Text("Fracht nach Lorville".into())),
        ("auftrag_geber", Reading::Text("Covalex".into())),
        ("quantum_ziel", Reading::Text("Lorville".into())),
        ("quantum_ankunft", Reading::Number(80.0)),
        ("quantum_strecke", Reading::Number(50_000.0)),
        ("tempo", Reading::Number(180.0)),
        ("hoehe", Reading::Number(2400.0)),
        ("g_kraft", Reading::Number(1.1)),
    ];
    let mut all = serde_json::Map::new();
    for (key, reading) in readings {
        if let Some(entry) = telemetry_at(key, reading).as_object() {
            all.extend(entry.clone());
        }
    }
    Value::Object(all)
}

#[test]
fn the_dials_with_tabs_turn_to_the_next_tab_tap_to_a_tab_and_press_to_a_view_and_send_nothing_to_the_game() {
    for (action, tabs) in
        [(Action::Pilot, 3), (Action::ContractCard, 2), (Action::Navigation, 2), (Action::Instruments, 6)]
    {
        let (mut plugin, mut verse) = ready();
        verse.set(streamdeck::FIELD_TELEMETRY, panel_telemetry());
        plugin.poll(&mut verse);
        panel_dial(&mut plugin, &mut verse, "P", action);
        let first = plugin.panel_picture("P").expect("a picture");
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(0));
        // Turning: one tab on, round at the ends, and back.
        plugin.on_event(&json!({"event": "dialRotate", "context": "P", "payload": {"ticks": 1}}), &mut verse);
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(1), "{action:?}: one tab on");
        assert_ne!(plugin.panel_picture("P").expect("picture"), first, "{action:?}: the picture follows the tab");
        plugin.on_event(&json!({"event": "dialRotate", "context": "P", "payload": {"ticks": -2}}), &mut verse);
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(tabs - 1), "{action:?}: round at the start");
        plugin.on_event(&json!({"event": "dialRotate", "context": "P", "payload": {"ticks": 1}}), &mut verse);
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(0), "{action:?}: round at the end");
        // Tapping: the right third acts like turning up, the left third like turning down, the middle goes on.
        let tap = |x: u32| json!({"event": "touchTap", "context": "P", "payload": {"tapPos": [x, 50], "hold": false}});
        plugin.on_event(&tap(199), &mut verse);
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(1), "{action:?}: a tap at the right edge");
        plugin.on_event(&tap(1), &mut verse);
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(0), "{action:?}: a tap at the left edge");
        plugin.on_event(&tap(100), &mut verse);
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(1), "{action:?}: a tap in the middle");
        plugin.on_event(&tap(1), &mut verse);
        plugin.on_event(&tap(1), &mut verse);
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(tabs - 1), "{action:?}: round at the start");
        plugin.on_event(&tap(199), &mut verse);
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(0), "{action:?}: round at the end");
        // Pressing: the view of the tab changes and the tab stays; letting go changes nothing.
        let before = plugin.panel_picture("P").expect("picture");
        plugin.on_event(&json!({"event": "dialDown", "context": "P"}), &mut verse);
        plugin.on_event(&json!({"event": "dialUp", "context": "P"}), &mut verse);
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(0), "{action:?}: a press keeps the tab");
        let views = plugin.panel_of("P").map_or(1, |(kind, tab)| kind.views(tab));
        let after = plugin.panel_picture("P").expect("picture");
        assert_eq!(
            before != after,
            views > 1,
            "{action:?}: a press changes the view where the tab has more than one ({views})"
        );
        // None of it reached the game or VerseKit.
        assert!(game_presses(&verse).is_empty(), "{action:?}: {:?}", verse.commands);
        assert!(without(&verse.commands).is_empty(), "{action:?}: {:?}", verse.commands);
    }
}

#[test]
fn the_dial_of_the_body_jumps_to_a_critical_need_once_and_blinks_a_frame_until_it_is_fine_again() {
    use versekit_core::telemetry::catalog::Reading;
    let (mut plugin, mut verse) = ready();
    panel_dial(&mut plugin, &mut verse, "V", Action::Vitals);
    let tab = |plugin: &Plugin| plugin.panel_of("V").map(|(_, tab)| tab);
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry_at("sauerstoff", Reading::Number(0.9)));
    plugin.poll(&mut verse);
    plugin.panel_picture("V").expect("picture");
    assert_eq!(tab(&plugin), Some(0), "a need that is fine leaves the dial where it is");
    assert!(plugin.vitals_alarm.is_empty());
    // Oxygen runs low: the dial goes to the tab of oxygen and the frame is on its way.
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry_at("sauerstoff", Reading::Number(0.08)));
    plugin.poll(&mut verse);
    plugin.panel_picture("V").expect("picture");
    assert_eq!(tab(&plugin), Some(1), "the dial jumps to oxygen");
    assert!(plugin.vitals_alarm.contains_key("V"));
    assert!(plugin.busy(), "the blinking frame wants the clock");
    // The player turns to another tab: it stays there, the jump happens once per critical spell.
    plugin.on_event(&json!({"event": "dialRotate", "context": "V", "payload": {"ticks": 1}}), &mut verse);
    plugin.panel_picture("V").expect("picture");
    assert_eq!(tab(&plugin), Some(2), "no second jump while the need stays critical");
    // The need is fine again: no frame, nothing left to draw.
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry_at("sauerstoff", Reading::Number(0.9)));
    plugin.poll(&mut verse);
    plugin.panel_picture("V").expect("picture");
    assert!(plugin.vitals_alarm.is_empty());
    // A critical value that comes again sends the dial once more.
    verse.set(streamdeck::FIELD_TELEMETRY, telemetry_at("sauerstoff", Reading::Number(0.05)));
    plugin.poll(&mut verse);
    plugin.panel_picture("V").expect("picture");
    assert_eq!(tab(&plugin), Some(1));
    // A dial that leaves its page leaves no frame behind.
    plugin.on_event(&json!({"event": "willDisappear", "context": "V", "payload": {}}), &mut verse);
    assert!(plugin.vitals_alarm.is_empty());
}

#[test]
fn the_red_frame_of_a_critical_value_changes_the_picture_of_the_field() {
    use crate::draft::dials::{Dial, VitalsIn, vitals};
    let ctx = crate::draft::Ctx::default();
    let tabs: Vec<String> = ["ALL", "O2"].map(String::from).to_vec();
    let dial = Dial { ctx: &ctx, tabs: &tabs, tab: 1, adjusts: false };
    let body = |alert: bool| VitalsIn {
        oxygen: Some(10.0),
        hunger: Some(60.0),
        thirst: Some(60.0),
        health: "100".into(),
        pulse: "70".into(),
        body_temperature: "36,6".into(),
        outside_temperature: "20".into(),
        radiation: "0".into(),
        air: String::new(),
        alert,
    };
    assert_ne!(vitals(&dial, &body(true)), vitals(&dial, &body(false)));
    assert_eq!(vitals(&dial, &body(false)), vitals(&dial, &body(false)));
}

#[test]
fn the_tab_of_a_dial_stays_while_its_page_is_away() {
    let (mut plugin, mut verse) = ready();
    panel_dial(&mut plugin, &mut verse, "P", Action::Instruments);
    plugin.on_event(&json!({"event": "touchTap", "context": "P", "payload": {"tapPos": [100, 40]}}), &mut verse);
    assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(1));
    plugin.on_event(&json!({"event": "willDisappear", "context": "P", "payload": {}}), &mut verse);
    panel_dial(&mut plugin, &mut verse, "P", Action::Instruments);
    assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(1), "back on its page it stands where it stood");
}

#[test]
fn a_dial_with_tabs_starts_at_the_tab_of_its_setting_and_the_inspector_offers_the_tabs_in_both_languages() {
    for (action, wanted, index) in [
        (Action::Pilot, "sitz", 2),
        (Action::ContractCard, "ziel", 1),
        (Action::Navigation, "qt", 1),
        (Action::Instruments, "atm", 4),
    ] {
        let (mut plugin, mut verse) = ready();
        let appear = json!({"event": "willAppear", "action": action.uuid(), "context": "P", "device": "D1",
                            "payload": {"settings": {"startreiter": wanted}, "controller": "Encoder"}});
        plugin.on_event(&appear, &mut verse);
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(index), "{action:?}: starts at {wanted}");
        // Turning goes on from there.
        plugin.on_event(&json!({"event": "dialRotate", "context": "P", "payload": {"ticks": 1}}), &mut verse);
        let count = versekit_core::streamdeck_panel::Kind::of(action).expect("kind").tabs().len();
        assert_eq!(
            plugin.panel_of("P").map(|(_, tab)| tab),
            Some((index + 1) % count),
            "{action:?}: turning goes on from the start tab"
        );
        // A changed setting shows its tab at once, also after turning; a setting that names no tab means the first.
        let settings =
            |value: Value| json!({"event": "didReceiveSettings", "context": "P", "payload": {"settings": value}});
        plugin.on_event(&settings(json!({"startreiter": "gibt-es-nicht"})), &mut verse);
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(0), "{action:?}: an unknown tab means the first");
        plugin.on_event(&settings(json!({"startreiter": wanted})), &mut verse);
        assert_eq!(plugin.panel_of("P").map(|(_, tab)| tab), Some(index), "{action:?}: the new setting shows at once");
        // The inspector gets the tabs with their names in the language of VerseKit.
        for lang in ["de", "en"] {
            verse.set("sprache", json!(lang));
            plugin.poll(&mut verse);
            let shown = plugin.on_event(&json!({"event": "propertyInspectorDidAppear", "context": "P"}), &mut verse);
            let payload = &events(&shown, "sendToPropertyInspector")[0]["payload"];
            let tabs = payload["reiter"].as_array().expect("tabs");
            assert_eq!(tabs.len(), count, "{action:?} {lang}");
            assert_eq!(tabs[index]["id"], wanted);
            assert!(tabs.iter().all(|t| !t["name"].as_str().unwrap_or("").is_empty()), "{action:?} {lang}");
            for key in ["sd_pi_startreiter", "sd_pi_startreiter_h"] {
                assert!(!payload["texte"][key].as_str().unwrap_or("").is_empty(), "{lang} {key}");
            }
            assert_ne!(
                payload["texte"]["sd_pi_startreiter"],
                json!(if lang == "de" { "Tab at start" } else { "Reiter beim Start" }),
                "{lang}"
            );
        }
    }
    // Any other action offers no tabs.
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("K1", Action::Overlay, json!({})), &mut verse);
    let shown = plugin.on_event(&json!({"event": "propertyInspectorDidAppear", "context": "K1"}), &mut verse);
    assert_eq!(events(&shown, "sendToPropertyInspector")[0]["payload"]["reiter"], json!([]));
    // The inspector page has the choice.
    let page = include_str!("../inspector.html");
    for id in ["startreiter", "startreiter_titel", "startreiter_hinweis", "reiter_feld"] {
        assert!(page.contains(&format!("id=\"{id}\"")), "{id}");
    }
}

/// The switch "Keep my own picture" stands on every key (the plugin reads it for every key), so it sits outside the
/// block of the game actions (hidden unless the key is a game action or an emote) and is hidden only on a dial.
#[test]
fn the_switch_to_keep_the_own_picture_stands_outside_the_block_of_the_game_actions_and_hides_on_a_dial_only() {
    let page = include_str!("../inspector.html");
    let start = page.find("<div id=\"spiel\"").expect("the block of the game actions");
    // The end of the block: the `</div>` that closes the `<div` it opens.
    let mut depth = 0usize;
    let mut end = None;
    let mut at = start;
    while let Some(next) = page[at..].find('<').map(|i| at + i) {
        if page[next..].starts_with("<div") {
            depth += 1;
        } else if page[next..].starts_with("</div") {
            depth -= 1;
            if depth == 0 {
                end = Some(next);
                break;
            }
        }
        at = next + 1;
    }
    let end = end.expect("the block of the game actions ends");
    let field = page.find("id=\"eigenes_bild_feld\"").expect("the field of the switch");
    assert!(field > end, "the switch stands inside the block of the game actions");
    assert!(page.contains("$(\"eigenes_bild_feld\").hidden = data.regler;"), "hidden on a dial only");
}

/// Writes the four fields (every tab and view) with telemetry, and without, into `VERSEKIT_RENDER_OUT`, in both
/// languages; the names say that they are test pictures.
#[test]
#[ignore = "writes pictures to look at"]
fn pictures_of_the_dials_with_tabs_to_look_at() {
    let Some(out) = std::env::var_os("VERSEKIT_RENDER_OUT") else { return };
    let out = std::path::Path::new(&out);
    std::fs::create_dir_all(out).expect("folder");
    for lang in ["de", "en"] {
        for with in [true, false] {
            for (action, tabs, views) in [
                (Action::Pilot, 3, 2),
                (Action::ContractCard, 2, 2),
                (Action::Navigation, 2, 3),
                (Action::Instruments, 6, 2),
            ] {
                let (mut plugin, mut verse) = ready();
                verse.set("sprache", json!(lang));
                if with {
                    verse.set(streamdeck::FIELD_TELEMETRY, panel_telemetry());
                }
                plugin.poll(&mut verse);
                panel_dial(&mut plugin, &mut verse, "P", action);
                for tab in 0..tabs {
                    for view in 0..views {
                        plugin.panel_tab.insert("P".into(), tab);
                        plugin.panel_view.insert(("P".into(), tab), view);
                        let png = plugin.panel_picture("P").expect("picture");
                        let state = if with { "mit-telemetrie" } else { "ohne-telemetrie" };
                        std::fs::write(
                            out.join(format!(
                                "TESTBILD-regler-{}-{lang}-{state}-reiter{tab}-ansicht{view}.png",
                                action.id()
                            )),
                            png,
                        )
                        .expect("save");
                    }
                }
            }
        }
    }
}

/// Every token of the design of the profile: its kind, the game action it presses.
fn layout_actions() -> Vec<(String, char, String)> {
    fn walk(value: &Value, out: &mut Vec<(String, char, String)>) {
        match value {
            Value::Object(map) => {
                for (key, inner) in map {
                    if key == "rows" {
                        collect(inner, out);
                    } else {
                        walk(inner, out);
                    }
                }
            }
            Value::Array(list) => list.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    fn collect(value: &Value, out: &mut Vec<(String, char, String)>) {
        match value {
            Value::String(token) => {
                let mut parts = token.split('|');
                let (name, kind, ids) = (parts.next(), parts.next(), parts.next());
                if let (Some(name), Some(kind), Some(ids)) = (name, kind, ids)
                    && matches!(kind, "a" | "g" | "r" | "s" | "q")
                    && !ids.contains(':')
                {
                    let id = ids.split('+').next().unwrap_or("").trim_start_matches('!');
                    out.push((name.to_string(), kind.chars().next().unwrap_or('a'), id.to_string()));
                }
            }
            Value::Array(list) => list.iter().for_each(|v| collect(v, out)),
            _ => {}
        }
    }
    let layout: Value =
        serde_json::from_str(include_str!("../../../../streamdeck-plugin/layout-neu.json")).expect("layout");
    let mut out = Vec::new();
    walk(&layout, &mut out);
    out
}

/// The actions of the design that the reference plugin has no key for (same meaning under another action, or a
/// function only VerseKit has); every other action of the design is the action of the reference plugin.
const NOT_IN_REFERENCE: &[&str] = &[
    "ammoRepool",
    "belegungsordner",
    "crouch",
    "emote_cs_no",
    "emote_cs_stop",
    "emote_cs_yes",
    "fahrwerk",
    "farbe",
    "hf_bergbau",
    "hf_bergung",
    "hf_finanzen",
    "hf_hangar",
    "hf_herstellung",
    "hf_liste",
    "hf_meinlager",
    "hf_routen",
    "hf_verkauf",
    "jump_hold",
    "notification_accept",
    "notification_decline",
    "pc_interaction_mode",
    "pc_personal_thought",
    "pl_exit",
    "prone",
    "reloadSecondary",
    "seite_auto",
    "selectUnarmedCombat",
    "select_gadget_pit",
    "select_meleeweapon_pit",
    "select_primary_pit",
    "select_secondary_pit",
    "select_sidearm_pit",
    "thirdperson",
    "toggle_contact",
    "toggle_lowered",
    "turret_change_position",
    "turret_esp_toggle",
    "turret_gyromode",
    "turret_limiter_toggle",
    "turret_mouse_mode_cycle",
    "turret_recenter",
    "v_brake",
    "v_cycle_industrial_mode",
    "v_horn",
    "v_lock_rotation",
    "v_salvage_toggle_fire_disintegrate",
    "v_salvage_toggle_fire_fracture",
    "v_salvage_toggle_fire_left",
    "v_salvage_toggle_fire_right",
    "v_space_brake",
    "v_target_cycle_attacker_fwd",
    "v_target_cycle_friendly_fwd",
    "v_target_under_reticle",
    "v_toggle_guns_mode",
    "v_toggle_jump_request",
    "v_toggle_mining_laser_fire",
    "v_view_look_behind",
    "v_weapon_aim_type_cycle",
    "v_weapon_countermeasure_decoy_burst_increase",
    "v_weapon_cycle_missile_fwd",
    "v_weapon_suppress_aim_assists_hold",
    "weapon_auxiliary_action",
    // The helmet of the reference plugin is `toggleEquipHelmet`; the one here also works with a weapon in the hand.
    "toggleAttachHelmet",
];

/// Every key of the design that has a counterpart in the reference plugin presses the same game action and is held
/// exactly where the reference plugin asks for holding; an action without a counterpart must be on the list above.
#[test]
fn the_actions_of_the_design_are_the_actions_of_the_reference_plugin() {
    let reference: Value =
        serde_json::from_str(include_str!("../../../../streamdeck-plugin/stardeck-aktionen.json")).expect("list");
    let hold_of = |action: &str| reference["aktionen"][action].as_bool();
    let mut wrong = Vec::new();
    for (name, kind, id) in layout_actions() {
        match hold_of(&id) {
            Some(hold) => {
                if hold != (kind == 'g') {
                    wrong.push(format!("{name} {id}: reference holds={hold}, design kind {kind}"));
                }
            }
            None => {
                if !NOT_IN_REFERENCE.contains(&id.as_str()) {
                    wrong.push(format!("{name} {id}: not in the reference list and not an exception"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "differences to the reference plugin: {wrong:?}");
    for action in NOT_IN_REFERENCE {
        assert!(hold_of(action).is_none(), "{action} is in the reference list: no exception needed");
    }
}

/// No key of the design that stands for an action of the game is mute: pressed (and held where it is dangerous) it
/// sends exactly its game action to the game. Pure displays (values, lamps) are not in this list.
#[test]
fn no_key_of_the_design_that_stands_for_a_game_action_is_mute() {
    let tokens = layout_actions();
    assert!(tokens.len() > 60, "the design has many action keys: {}", tokens.len());
    let mut mute = Vec::new();
    for (name, kind, id) in &tokens {
        let start = Instant::now();
        let (mut plugin, mut verse) = ready();
        plugin.fixed_now = Some(start);
        verse.bindings["aktionen"]
            .as_array_mut()
            .expect("list")
            .push(json!({"id": id, "art": "tastatur", "taste": "F5", "name": name, "gruppe": "Schiff"}));
        verse.set("belegung_stand", json!("z"));
        plugin.poll(&mut verse);
        let mut settings = json!({"aktion": id, "name": name, "stil": "neu"});
        if *kind == 'g' {
            settings["gefaehrlich"] = json!(true);
        }
        if *kind == 'r' {
            settings["rot"] = json!(true);
            settings["gefaehrlich"] = json!(false);
        }
        plugin.on_event(&appear("K1", Action::GameAction, settings), &mut verse);
        verse.commands.clear();
        plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
        plugin.fixed_now = Some(start + HOLD);
        plugin.tick(&mut verse);
        plugin.on_event(&json!({"event": "keyUp", "context": "K1"}), &mut verse);
        if !game_presses(&verse).iter().any(|(sent, phase)| sent == id && *phase == Phase::Down) {
            mute.push(format!("{name} ({kind}) {id}"));
        }
    }
    assert!(mute.is_empty(), "keys that send nothing when held: {mute:?}");
}

/// Lamps of the telemetry and keys of VerseKit itself are not reported as game actions, so they are no missing keys.
#[test]
fn only_actions_of_the_game_are_reported_as_actions_in_use() {
    let (mut plugin, mut verse) = ready();
    for (context, action) in
        [("K1", "v_lights"), ("K2", "belegungsordner"), ("K3", "ifcs_bremse_boost"), ("K4", "ifcs_landehilfe")]
    {
        plugin.on_event(&appear(context, Action::GameAction, json!({ "aktion": action })), &mut verse);
    }
    plugin.poll(&mut verse);
    assert_eq!(last_reported(&verse), vec!["v_lights"]);
}

/// Weapons stand before shields, as in the warning lamps of the game and the order of the power dial: on the
/// shipped Stream Deck + XL the lamps of the page Flug and the power keys of the page Schiff.
#[test]
fn weapons_stand_before_shields_on_the_shipped_pages() {
    let bytes: &[u8] =
        include_bytes!("../../../../streamdeck-plugin/profiles/VerseKit-StreamDeck-PlusXL-DE.streamDeckProfile");
    let entries = versekit_core::zip::entries(bytes).expect("zip");
    let mut lamps = 0;
    let mut power = 0;
    for entry in entries.iter().filter(|e| e.name.contains("/Profiles/") && e.name.ends_with("/manifest.json")) {
        let page: Value = serde_json::from_slice(&versekit_core::zip::read(bytes, entry).expect("read")).expect("json");
        let place = |field: &str, id: &str| -> Option<(u32, u32)> {
            page["Controllers"].as_array()?.iter().filter_map(|c| c["Actions"].as_object()).flatten().find_map(
                |(place, action)| {
                    let (column, row) = place.split_once(',')?;
                    (action["Settings"][field] == id).then(|| (row.parse().unwrap_or(0), column.parse().unwrap_or(0)))
                },
            )
        };
        if let (Some(weapons), Some(shields)) = (place("wert", "warn_wpn"), place("wert", "warn_shld")) {
            assert!(weapons < shields, "lamps: {weapons:?} {shields:?}");
            lamps += 1;
        }
        let keys = ["v_power_toggle_weapons", "v_power_toggle_thrusters", "v_power_toggle_shields"];
        if let [Some(weapons), Some(thrusters), Some(shields)] = keys.map(|id| place("aktion", id)) {
            assert!(weapons < thrusters && thrusters < shields, "power: {weapons:?} {thrusters:?} {shields:?}");
            power += 1;
        }
    }
    assert!(lamps >= 1 && power >= 1, "lamps {lamps}, power {power}");
}

/// A page key switches as it goes down. A key of an older profile that still carries the setting of the way back by
/// holding it does the same: the plugin asks for no previous profile.
#[test]
fn a_page_key_switches_on_the_press_and_asks_for_no_previous_profile() {
    let (mut plugin, mut verse) = ready();
    let settings = json!({"zurueck_lang": true, "seite_nr": 0, "profil": "VerseKit-StreamDeck-PlusXL-DE"});
    plugin.on_event(&appear("K1", Action::PageSwitch, settings), &mut verse);
    let down = plugin.on_event(&json!({"event": "keyDown", "context": "K1", "payload": {}}), &mut verse);
    let up = plugin.on_event(&json!({"event": "keyUp", "context": "K1", "payload": {}}), &mut verse);
    let switches = events(&down, "switchToProfile");
    assert_eq!(switches.len(), 1, "{down:?}");
    assert!(switches[0]["payload"]["profile"].is_string(), "{down:?}");
    assert!(events(&up, "switchToProfile").is_empty(), "{up:?}");
}

/// „Einrichten“ and the button of a device offer the profile again, also to a device that had it, one after another.
#[test]
fn a_wish_of_the_player_offers_the_profile_again_to_the_devices_meant() {
    let mut plugin = Plugin::new("PLUGIN", vec![ed("VerseKit-StreamDeck-Mobile-DE"), ed("VerseKit-StreamDeck-MK2-DE")]);
    let start = Instant::now();
    plugin.fixed_now = Some(start);
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {}}}), &mut verse);
    let mut connected = Vec::new();
    for (id, kind) in [("IPAD", 3), ("MK2", 0)] {
        connected.extend(plugin.on_event(
            &json!({"event": "deviceDidConnect", "device": id, "deviceInfo": {"type": kind, "name": id}}),
            &mut verse,
        ));
    }
    let offered = |out: &[Value]| -> Vec<String> {
        events(out, "switchToProfile").iter().filter_map(|e| e["device"].as_str().map(String::from)).collect()
    };
    let step = |plugin: &mut Plugin, verse: &mut FakeVerse| {
        plugin.fixed_now = plugin.fixed_now.map(|at| at + OFFER_PAUSE);
        plugin.poll(verse)
    };
    let mut first = offered(&connected);
    first.extend(offered(&step(&mut plugin, &mut verse)));
    first.extend(offered(&step(&mut plugin, &mut verse)));
    assert_eq!(first, ["IPAD", "MK2"], "each device once, one after another");
    assert!(offered(&step(&mut plugin, &mut verse)).is_empty(), "had it: nothing");
    let wish = streamdeck::profile_wish_value(Some(&(1, Some("MK2".into()))));
    verse.set(streamdeck::FIELD_PROFILE_WISH, wish);
    assert_eq!(offered(&step(&mut plugin, &mut verse)), ["MK2"], "one device meant");
    assert!(offered(&step(&mut plugin, &mut verse)).is_empty(), "once per wish");
    let wish = streamdeck::profile_wish_value(Some(&(2, None)));
    verse.set(streamdeck::FIELD_PROFILE_WISH, wish);
    let mut all = offered(&step(&mut plugin, &mut verse));
    all.extend(offered(&step(&mut plugin, &mut verse)));
    assert_eq!(all, ["IPAD", "MK2"]);
}

/// The key „Farbe“ steps through the palette of the main colours and starts again after the last; the key „Auto-Seite“
/// sends its command and shows what VerseKit says.
#[test]
fn the_colour_key_steps_through_the_palette_and_the_auto_page_key_sends_its_command() {
    use crate::draft::PALETTE;
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&appear("C1", Action::Colour, json!({})), &mut verse);
    let shown = |plugin: &Plugin| match plugin.scheme {
        crate::paint::Scheme::One(colour) => Some(colour.to_hex()),
        _ => None,
    };
    for step in 1..=PALETTE.len() {
        plugin.on_event(&json!({"event": "keyDown", "context": "C1"}), &mut verse);
        plugin.on_event(&json!({"event": "keyUp", "context": "C1"}), &mut verse);
        let want = PALETTE[step % PALETTE.len()];
        assert!(shown(&plugin).is_some_and(|got| got.eq_ignore_ascii_case(want)), "press {step}: {want}");
    }
    plugin.on_event(&appear("A1", Action::AutoPage, json!({})), &mut verse);
    verse.commands.clear();
    plugin.on_event(&json!({"event": "keyDown", "context": "A1"}), &mut verse);
    assert!(verse.commands.contains(&Command::AutoPage), "the press goes to VerseKit");
}

/// The dial of the weapon on foot shows the weapon in the hand between ‹ and ›, and how many are carried; a dash
/// while the log has told nothing.
#[test]
fn the_weapon_dial_shows_the_weapon_in_the_hand_and_how_many_are_carried() {
    use crate::draft::dials::Adjust;
    use crate::plugin::new_dials::DialFace;
    let (mut plugin, mut verse) = ready();
    let settings = json!({"aktion_druck": "reload", "name": "Waffe", "reiter": [
        {"name": "Waffe", "druck": "reload", "links": "prevweapon", "rechts": "nextweapon"},
        {"name": "Visier", "druck": "weapon_change_firemode"}]});
    plugin.on_event(&dial("D1", settings), &mut verse);
    let shown = |plugin: &Plugin| match plugin.dial_picture("D1").expect("picture").face {
        DialFace::Adjust(Adjust::Choice { name, position }) => (name, position),
        _ => panic!("a choice"),
    };
    assert_eq!(shown(&plugin), ("–".to_string(), None), "nothing told: a dash");
    verse.set(
        streamdeck::FIELD_WEAPONS,
        streamdeck::weapons_value(&["FS-9 LMG".into(), "S38 Pistole".into(), "Scharfschütze".into()]),
    );
    plugin.poll(&mut verse);
    assert_eq!(shown(&plugin), ("FS-9 LMG".to_string(), Some((0, 3))));
}

/// A switch of a dangerous action shows that it wants to be held: red with its ring while held, red for a moment
/// after a tap, and no reaction would look like a mute key.
#[test]
fn the_switch_of_a_dangerous_action_answers_a_press_with_the_red_hold_key() {
    use crate::plugin::new_keys::KeyFace;
    let start = Instant::now();
    let (mut plugin, mut verse) = ready();
    plugin.fixed_now = Some(start);
    plugin.on_event(
        &appear("K1", Action::GameAction, json!({"aktion": "v_eject", "zustand": "strom_kraftwerke", "stil": "neu"})),
        &mut verse,
    );
    assert!(matches!(plugin.face_of("K1"), Some(KeyFace::Switch(_))), "at rest a switch");
    plugin.on_event(&json!({"event": "keyDown", "context": "K1"}), &mut verse);
    assert!(matches!(plugin.face_of("K1"), Some(KeyFace::Action(look)) if look.danger), "held: the red hold key");
    plugin.on_event(&json!({"event": "keyUp", "context": "K1"}), &mut verse);
    assert!(matches!(plugin.face_of("K1"), Some(KeyFace::Action(look)) if look.danger), "a tap: still red a moment");
    assert!(game_presses(&verse).is_empty(), "a tap sends nothing");
}

/// Every page of every shipped profile is reached from its first page with the page switch keys alone, and leads
/// back to it.
#[test]
fn every_page_of_every_profile_is_reached_and_leads_back() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let mut profiles = 0;
    for entry in std::fs::read_dir(&folder).expect("profiles") {
        let path = entry.expect("entry").path();
        if path.extension().is_none_or(|e| e != "streamDeckProfile") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let mut links = std::collections::BTreeMap::<usize, Vec<usize>>::new();
        let keys = keys_of_profile(&std::fs::read(&path).expect("profile"));
        let pages = keys.iter().map(|(page, ..)| page + 1).max().expect("pages");
        for (page, _, uuid, settings) in &keys {
            if uuid.ends_with(".seitenwechsel")
                && let Some(to) = super::page_of_switch_key(settings)
            {
                links.entry(*page).or_default().push(usize::try_from(to).expect("page number"));
                // Held, the key of the area shown leads where the key of an area not shown does.
                if settings["bereich"] == true
                    && settings["aktiv"] == true
                    && let Some(held) = settings["seite_nr"].as_u64()
                {
                    links.entry(*page).or_default().push(usize::try_from(held).expect("page number"));
                }
            }
        }
        let reached = |from: usize| {
            let mut seen = std::collections::BTreeSet::from([from]);
            let mut open = vec![from];
            while let Some(at) = open.pop() {
                for to in links.get(&at).into_iter().flatten() {
                    assert!(*to < pages, "{name}: page {at} leads to page {to} of {pages}");
                    if seen.insert(*to) {
                        open.push(*to);
                    }
                }
            }
            seen
        };
        let missing: Vec<usize> = (0..pages).filter(|p| !reached(0).contains(p)).collect();
        assert!(missing.is_empty(), "{name}: not reached from the first page: {missing:?}");
        let stuck: Vec<usize> = (0..pages).filter(|p| !reached(*p).contains(&0)).collect();
        assert!(stuck.is_empty(), "{name}: no way back to the first page: {stuck:?}");
        profiles += 1;
    }
    assert!(profiles >= 14, "{profiles} profiles");
}

#[test]
fn the_inspector_takes_the_address_of_another_game_computer() {
    let game = FakeGame::default();
    let mut plugin = Plugin::new("PLUGIN", Vec::new());
    plugin.own = Some(Box::new(game.clone()));
    let mut verse = FakeVerse::new();
    plugin.on_event(&appear("L", Action::GameAction, json!({})), &mut verse);
    let asked = json!({"event": "sendToPlugin", "context": "L",
                       "payload": {"frage": "fern", "adresse": "game-pc:2942", "kennwort": "word"}});
    let out = plugin.on_event(&asked, &mut verse);
    assert_eq!(*game.remote.lock().unwrap(), ("game-pc:2942".to_string(), "word".to_string()));
    let shown = out.iter().find(|m| m["event"] == "sendToPropertyInspector").expect("answer");
    assert_eq!(shown["payload"]["fern"], json!({"adresse": "game-pc:2942", "kennwort": true}));
    // The passphrase itself never goes back to the inspector.
    assert!(!shown.to_string().contains("\"word\""));
}

/// The telemetry state VerseKit sends for `readings`, written in `lang`.
fn written_state(lang: Lang, readings: &[(&str, versekit_core::telemetry::catalog::Reading)]) -> (&'static str, Value) {
    let limits = versekit_core::telemetry::warnings::Limits::default();
    let fields: serde_json::Map<String, Value> = readings
        .iter()
        .map(|(key, reading)| {
            let entry = versekit_core::telemetry::catalog::entry(key).expect("key of the catalog");
            (key.to_string(), streamdeck::telemetry_field(entry, reading, lang, &limits))
        })
        .collect();
    (if lang == Lang::En { "en" } else { "de" }, Value::Object(fields))
}

/// The writing of a drawing, one text after the other.
fn written(svg: &str) -> Vec<String> {
    svg.split("</text>")
        .filter_map(|part| part.rsplit_once('>').map(|(_, text)| text.to_string()))
        .filter(|text| !text.is_empty())
        .collect()
}

/// A number goes from the telemetry to the key and the dial field written once in the language of the deck: the
/// drawing does not write it a second time.
#[test]
fn numbers_are_drawn_the_way_the_language_of_the_deck_writes_them() {
    use versekit_core::telemetry::catalog::Reading;
    let readings = [
        ("druck", Reading::Number(1.0)),
        ("g_kraft", Reading::Number(1.0)),
        ("aussentemperatur", Reading::Number(21.5)),
        ("konto", Reading::Number(1_234_567.0)),
    ];
    let cases =
        [(Lang::De, ["1.013", "1,0", "21,5°", "1,2 M"], "1,0"), (Lang::En, ["1,013", "1.0", "21.5°", "1.2 M"], "1.0")];
    for (lang, keys, g_on_dial) in cases {
        let (mut plugin, mut verse) = ready();
        let (word, fields) = written_state(lang, &readings);
        verse.set("sprache", json!(word));
        verse.set(streamdeck::FIELD_TELEMETRY, fields);
        plugin.poll(&mut verse);
        for ((id, _), expected) in readings.iter().zip(keys) {
            let context = format!("K-{id}");
            plugin
                .on_event(&appear(&context, Action::Telemetry, json!({"wert": id, "darstellung": "zahl"})), &mut verse);
            plugin.face_png(&context, &crate::paint::KeyColours::default()).expect("a key of the new deck");
            let Some(new_keys::KeyFace::Value(look)) = plugin.face_of(&context) else {
                panic!("{id}: a key of a value")
            };
            let svg = crate::paint::value_key::value_svg(&look, &crate::draft::Ctx::default());
            assert!(written(&svg).iter().any(|t| t == expected), "{lang:?} {id}: {expected} in {:?}", written(&svg));
        }
        plugin.on_event(&json!({"event": "willAppear", "action": Action::Instruments.uuid(), "context": "E", "device": "D1", "payload": {"settings": {}, "controller": "Encoder"}}), &mut verse);
        let picture = plugin.dial_picture("E").expect("a picture");
        let colours = crate::paint::KeyColours::default();
        plugin.dial_png(&picture, &colours);
        let svg = picture.svg(&crate::draft::Ctx::default());
        assert!(written(&svg).iter().any(|t| t == g_on_dial), "{lang:?} dial: {g_on_dial} in {:?}", written(&svg));
    }
    crate::draft::set_english(false);
}

// The game start switches the deck to the profile of the plugin, and the way back.

const AUTO_DE: &str = "VerseKit-StreamDeck-Mobile-DE";

fn launch() -> Value {
    json!({"event": "applicationDidLaunch", "payload": {"application": "StarCitizen.exe"}})
}

fn ended() -> Value {
    json!({"event": "applicationDidTerminate", "payload": {"application": "StarCitizen.exe"}})
}

fn ipad(id: &str) -> Value {
    json!({"event": "deviceDidConnect", "device": id, "deviceInfo": {"type": 3, "name": "iPad"}})
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("clock").as_secs()
}

/// A plugin with the iPads `D1` (which has the profile) and `D2` (which has none), and the global settings `more`
/// beside that.
fn auto_plugin(more: Value) -> (Plugin, FakeVerse, Instant) {
    let mut plugin = Plugin::new("PLUGIN", vec![ed(AUTO_DE), ed("VerseKit-StreamDeck-Mobile-EN")]);
    let start = Instant::now();
    plugin.fixed_now = Some(start);
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    ipad_pages(&mut plugin);
    let mut settings = json!({
        "profil_angeboten": [offer_mark("D1", PROFILE_EDITION), offer_mark("D2", PROFILE_EDITION)],
        "profil_da": {"D1": ed(AUTO_DE)},
    });
    for (key, value) in more.as_object().into_iter().flatten() {
        settings[key] = value.clone();
    }
    plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": settings}}), &mut verse);
    plugin.on_event(&ipad("D1"), &mut verse);
    plugin.on_event(&ipad("D2"), &mut verse);
    (plugin, verse, start)
}

#[test]
fn the_shader_run_of_the_launcher_is_no_start_of_the_game() {
    use versekit_core::game_start::Seen;
    let (mut plugin, mut verse, start) = auto_plugin(json!({}));
    plugin.game_seen = || Some(Some(Seen::ShaderRun));
    plugin.on_event(&launch(), &mut verse);
    assert!(events(&after_launch(&mut plugin, &mut verse, start), "switchToProfile").is_empty(), "the shader run");
    plugin.on_event(&ended(), &mut verse);
}

fn after_launch(plugin: &mut Plugin, verse: &mut FakeVerse, start: Instant) -> Vec<Value> {
    plugin.fixed_now = Some(start + LAUNCH_WAIT);
    plugin.tick(verse)
}

fn column_of(context: &str) -> Value {
    appear(
        context,
        Action::PageSwitch,
        json!({"seite_nr": 4, "profil": AUTO_DE, "zurueck_lang": true, "ausgabe": PROFILE_EDITION}),
    )
}

fn gone_of(context: &str) -> Value {
    json!({"event": "willDisappear", "context": context, "payload": {}})
}

#[test]
fn the_start_of_the_game_switches_a_device_with_the_profile_once() {
    let (mut plugin, mut verse, start) = auto_plugin(json!({}));
    assert!(events(&plugin.on_event(&launch(), &mut verse), "switchToProfile").is_empty());
    assert!(plugin.busy(), "the switch waits for a moment");
    let out = after_launch(&mut plugin, &mut verse, start);
    let switch = events(&out, "switchToProfile");
    assert_eq!(switch.len(), 1, "only the device with the profile: {out:?}");
    assert_eq!(switch[0]["device"], "D1");
    assert_eq!(switch[0]["payload"]["profile"], profile_name(&ed(AUTO_DE)));
    assert_eq!(switch[0]["payload"]["page"], 5, "on foot");
    // The keys come: no second switch, neither for the entry nor for another report of the same start.
    assert!(events(&plugin.on_event(&column_of("S0"), &mut verse), "switchToProfile").is_empty(), "one switch");
    plugin.on_event(&launch(), &mut verse);
    plugin.fixed_now = Some(start + LAUNCH_WAIT * 3);
    assert!(events(&plugin.tick(&mut verse), "switchToProfile").is_empty(), "once a game run");
}

/// The calls for the previous profile among the events.
fn ways_back(out: &[Value]) -> Vec<Value> {
    events(out, "switchToProfile").into_iter().filter(|e| e["payload"] == json!({})).cloned().collect()
}

fn switched_by_the_plugin() -> (Plugin, FakeVerse, Instant) {
    let (mut plugin, mut verse, start) = auto_plugin(json!({}));
    plugin.on_event(&launch(), &mut verse);
    after_launch(&mut plugin, &mut verse, start);
    plugin.on_event(&column_of("S0"), &mut verse);
    (plugin, verse, start)
}

#[test]
fn the_end_of_the_game_asks_once_for_the_previous_profile_and_a_refusal_is_only_logged() {
    let (mut plugin, mut verse, start) = switched_by_the_plugin();
    let out = plugin.on_event(&ended(), &mut verse);
    let back = ways_back(&out);
    assert_eq!(back.len(), 1, "{out:?}");
    assert_eq!(back[0]["device"], "D1");
    assert!(ways_back(&plugin.on_event(&ended(), &mut verse)).is_empty(), "once");
    // The key is still there: the program had no profile to go back to.
    plugin.fixed_now = Some(start + LAUNCH_WAIT + BACK_WAIT);
    let out = plugin.tick(&mut verse);
    assert!(events(&out, "showAlert").is_empty(), "nothing on the key: {out:?}");
    assert!(ways_back(&out).is_empty(), "no second try: {out:?}");
    let refused = |out: &[Value]| {
        events(out, "logMessage")
            .iter()
            .filter(|e| e["payload"]["message"].as_str().is_some_and(|m| m.contains("kein voriges Profil")))
            .count()
    };
    assert_eq!(refused(&out), 1, "one line in the log: {out:?}");
    plugin.fixed_now = Some(start + LAUNCH_WAIT + BACK_WAIT * 3);
    assert_eq!(refused(&plugin.tick(&mut verse)), 0, "once");
    // The next start of the game switches anew.
    plugin.on_event(&gone_of("S0"), &mut verse);
    plugin.on_event(&launch(), &mut verse);
    plugin.fixed_now = Some(start + BACK_WAIT * 4);
    assert_eq!(events(&plugin.tick(&mut verse), "switchToProfile").len(), 1);
}

#[test]
fn a_player_on_another_profile_is_left_there_at_the_end_of_the_game() {
    let (mut plugin, mut verse, _) = switched_by_the_plugin();
    plugin.on_event(&gone_of("S0"), &mut verse);
    // A key of the plugin on a profile of the player is no profile of the plugin.
    plugin.on_event(&appear("K9", Action::Overlay, json!({})), &mut verse);
    assert!(ways_back(&plugin.on_event(&ended(), &mut verse)).is_empty());
}

#[test]
fn a_player_who_left_and_came_back_goes_back_at_the_end_of_the_game_too() {
    let (mut plugin, mut verse, start) = switched_by_the_plugin();
    plugin.on_event(&gone_of("S0"), &mut verse);
    plugin.fixed_now = Some(start + LAUNCH_WAIT + ENTRY_GAP * 3);
    plugin.on_event(&column_of("S0"), &mut verse);
    assert_eq!(ways_back(&plugin.on_event(&ended(), &mut verse)).len(), 1);
}

/// The program may take seconds to leave the profile while the game closes: that is no profile to go back to
/// missing.
#[test]
fn a_program_slow_to_go_back_is_not_logged_as_having_no_previous_profile() {
    let (mut plugin, mut verse, start) = switched_by_the_plugin();
    assert_eq!(ways_back(&plugin.on_event(&ended(), &mut verse)).len(), 1);
    plugin.fixed_now = Some(start + LAUNCH_WAIT + Duration::from_secs(3));
    let mut out = plugin.tick(&mut verse);
    plugin.on_event(&gone_of("S0"), &mut verse);
    plugin.fixed_now = Some(start + LAUNCH_WAIT + BACK_WAIT * 2);
    out.extend(plugin.tick(&mut verse));
    assert!(
        !events(&out, "logMessage")
            .iter()
            .any(|e| e["payload"]["message"].as_str().is_some_and(|m| m.contains("kein voriges Profil"))),
        "{out:?}"
    );
}

#[test]
fn a_change_of_page_within_the_profile_keeps_the_way_back() {
    let (mut plugin, mut verse, _) = switched_by_the_plugin();
    plugin.on_event(&gone_of("S0"), &mut verse);
    plugin.on_event(&column_of("S1"), &mut verse);
    assert_eq!(ways_back(&plugin.on_event(&ended(), &mut verse)).len(), 1);
}

#[test]
fn a_device_that_showed_the_profile_before_the_game_goes_back_at_its_end_unless_switched_off() {
    for auto in [true, false] {
        let (mut plugin, mut verse, start) = auto_plugin(json!({}));
        verse.set(streamdeck::FIELD_AUTO_PROFILE, json!(auto));
        plugin.poll(&mut verse);
        plugin.on_event(&column_of("S0"), &mut verse);
        plugin.on_event(&launch(), &mut verse);
        after_launch(&mut plugin, &mut verse, start);
        assert_eq!(ways_back(&plugin.on_event(&ended(), &mut verse)).len(), usize::from(auto), "{auto}");
    }
}

/// The plugin started anew in a running game and only the state told of it: the end in the state leads back once.
#[test]
fn a_plugin_started_anew_goes_back_when_only_the_state_tells_the_end() {
    let mark = json!({"auto_spiel": {"D1": {"geschaltet": true, "seit": now_secs()}}});
    let (mut plugin, mut verse, start) = auto_plugin(mark);
    plugin.on_event(&column_of("S0"), &mut verse);
    verse.set(streamdeck::FIELD_STATUS, json!({"spiel_laeuft": true, "log_ok": true}));
    plugin.poll(&mut verse);
    plugin.fixed_now = Some(start + MISSED_WAIT * 2);
    assert!(ways_back(&plugin.poll(&mut verse)).is_empty(), "the game still runs");
    verse.set(streamdeck::FIELD_STATUS, json!({"spiel_laeuft": false, "log_ok": true}));
    assert_eq!(ways_back(&plugin.poll(&mut verse)).len(), 1);
    assert!(ways_back(&plugin.on_event(&ended(), &mut verse)).is_empty(), "once");
}

#[test]
fn the_end_of_the_shader_run_asks_for_no_profile() {
    use versekit_core::game_start::Seen;
    let mark = json!({"auto_spiel": {"D1": {"geschaltet": true, "seit": now_secs()}}});
    let (mut plugin, mut verse, _) = auto_plugin(mark);
    plugin.on_event(&column_of("S0"), &mut verse);
    plugin.game_seen = || Some(Some(Seen::ShaderRun));
    plugin.on_event(&launch(), &mut verse);
    assert!(ways_back(&plugin.on_event(&ended(), &mut verse)).is_empty());
}

#[test]
fn a_profile_already_shown_is_not_switched_to() {
    let (mut plugin, mut verse, start) = auto_plugin(json!({}));
    plugin.on_event(&column_of("S0"), &mut verse);
    plugin.on_event(&launch(), &mut verse);
    let out = after_launch(&mut plugin, &mut verse, start);
    assert!(events(&out, "switchToProfile").is_empty(), "the program bound to the game was first: {out:?}");
}

#[test]
fn the_switch_at_the_game_start_can_be_switched_off_and_is_kept() {
    let (mut plugin, mut verse, start) = auto_plugin(json!({}));
    let file = std::env::temp_dir().join(format!("versekit-auto-{}.json", versekit_core::testdir::run_tag()));
    plugin.table_file = Some(file.clone());
    verse.set(streamdeck::FIELD_AUTO_PROFILE, json!(false));
    plugin.poll(&mut verse);
    plugin.on_event(&launch(), &mut verse);
    assert!(events(&after_launch(&mut plugin, &mut verse, start), "switchToProfile").is_empty());
    assert!(!crate::table::Table::load(Some(&file), None).auto_profile, "off is kept without VerseKit");
}

#[test]
fn a_plugin_started_anew_in_a_running_game_does_not_switch_again_and_still_goes_back() {
    let mark = json!({"auto_spiel": {"D1": {"geschaltet": true, "seit": now_secs()}}});
    let (mut plugin, mut verse, start) = auto_plugin(mark);
    plugin.on_event(&column_of("S0"), &mut verse);
    plugin.on_event(&launch(), &mut verse);
    assert!(events(&after_launch(&mut plugin, &mut verse, start), "switchToProfile").is_empty());
    assert_eq!(ways_back(&plugin.on_event(&ended(), &mut verse)).len(), 1);
}

#[test]
fn a_game_already_running_is_caught_up_on_from_the_state_and_an_old_mark_does_not_count() {
    let mark = json!({"auto_spiel": {"D1": {"geschaltet": true, "seit": now_secs() - 100_000}}});
    let (mut plugin, mut verse, start) = auto_plugin(mark);
    verse.set(streamdeck::FIELD_STATUS, json!({"spiel_laeuft": true, "log_ok": true}));
    plugin.poll(&mut verse);
    let out = after_launch(&mut plugin, &mut verse, start);
    assert_eq!(events(&out, "switchToProfile").len(), 1, "{out:?}");
}

#[test]
fn a_device_plugged_in_again_is_not_switched_again() {
    let (mut plugin, mut verse, start) = auto_plugin(json!({}));
    plugin.on_event(&launch(), &mut verse);
    after_launch(&mut plugin, &mut verse, start);
    plugin.on_event(&json!({"event": "deviceDidDisconnect", "device": "D1"}), &mut verse);
    plugin.on_event(&ipad("D1"), &mut verse);
    plugin.on_event(&launch(), &mut verse);
    plugin.fixed_now = Some(start + LAUNCH_WAIT * 3);
    assert!(events(&plugin.tick(&mut verse), "switchToProfile").is_empty());
}

#[test]
fn a_switch_that_shows_no_key_forgets_the_profile_and_keeps_the_mark() {
    let (mut plugin, mut verse, start) = auto_plugin(json!({}));
    plugin.on_event(&launch(), &mut verse);
    after_launch(&mut plugin, &mut verse, start);
    plugin.fixed_now = Some(start + LAUNCH_WAIT + Duration::from_secs(60));
    let out = plugin.tick(&mut verse);
    let saved = events(&out, "setGlobalSettings");
    assert_eq!(saved[0]["payload"]["profil_da"], json!({}), "{out:?}");
    assert!(saved[0]["payload"]["auto_spiel"]["D1"]["seit"].is_u64(), "no second switch this run");
}

#[test]
fn a_profile_offered_and_shown_is_remembered_as_being_on_the_device() {
    let mut plugin = Plugin::new("PLUGIN", vec![ed(AUTO_DE)]);
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    ipad_pages(&mut plugin);
    plugin.on_event(&ipad("D1"), &mut verse);
    let out = plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {}}}), &mut verse);
    assert_eq!(events(&out, "switchToProfile").len(), 1, "the offer");
    let out = plugin.on_event(&column_of("S0"), &mut verse);
    let saved = events(&out, "setGlobalSettings");
    assert_eq!(saved.last().expect("kept")["payload"]["profil_da"]["D1"], json!(ed(AUTO_DE)), "{out:?}");
}

#[test]
fn a_state_still_saying_the_game_runs_after_its_end_does_not_switch_again() {
    let (mut plugin, mut verse, start) = auto_plugin(json!({}));
    plugin.on_event(&launch(), &mut verse);
    after_launch(&mut plugin, &mut verse, start);
    plugin.on_event(&column_of("S0"), &mut verse);
    plugin.on_event(&ended(), &mut verse);
    plugin.on_event(&gone_of("S0"), &mut verse);
    verse.set(streamdeck::FIELD_STATUS, json!({"spiel_laeuft": true, "log_ok": true}));
    plugin.poll(&mut verse);
    plugin.fixed_now = Some(start + LAUNCH_WAIT * 10);
    assert!(events(&plugin.tick(&mut verse), "switchToProfile").is_empty(), "the log is still fresh");
}

#[test]
fn a_key_of_another_edition_or_of_no_profile_is_no_proof_of_the_profile() {
    let mut plugin = Plugin::new("PLUGIN", vec![ed(AUTO_DE)]);
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    ipad_pages(&mut plugin);
    plugin.on_event(&ipad("D1"), &mut verse);
    plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {}}}), &mut verse);
    let old = appear("S0", Action::PageSwitch, json!({"seite_nr": 4, "profil": AUTO_DE}));
    let out = plugin.on_event(&old, &mut verse);
    let kept = events(&out, "setGlobalSettings");
    assert!(kept.iter().all(|e| e["payload"]["profil_da"].is_null()), "a refused offer, the old profile: {out:?}");
}

/// An end of the game the plugin did not see leaves marks that would stop the next start: they are dropped once
/// VerseKit says the game does not run.
#[test]
fn the_marks_of_an_end_the_plugin_did_not_see_are_dropped_without_a_switch() {
    let mark = json!({"auto_spiel": {"D1": {"geschaltet": true, "seit": now_secs()}}});
    let (mut plugin, mut verse, start) = auto_plugin(mark);
    plugin.on_event(&column_of("S0"), &mut verse);
    verse.set(streamdeck::FIELD_STATUS, json!({"spiel_laeuft": false, "log_ok": true}));
    assert!(events(&plugin.poll(&mut verse), "setGlobalSettings").is_empty(), "too soon");
    plugin.fixed_now = Some(start + MISSED_WAIT * 2);
    let out = plugin.poll(&mut verse);
    assert!(events(&out, "switchToProfile").is_empty(), "{out:?}");
    assert_eq!(events(&out, "setGlobalSettings")[0]["payload"]["auto_spiel"], json!({}), "{out:?}");
    assert!(events(&plugin.tick(&mut verse), "setGlobalSettings").is_empty(), "once");
}

#[test]
fn a_key_of_the_profile_of_another_kind_of_device_is_no_proof() {
    let mut plugin = Plugin::new("PLUGIN", vec![ed(AUTO_DE), ed("VerseKit-StreamDeck-MK2-DE")]);
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    ipad_pages(&mut plugin);
    plugin.on_event(&ipad("D1"), &mut verse);
    plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": {}}}), &mut verse);
    let copied = json!({"seite_nr": 4, "profil": "VerseKit-StreamDeck-MK2-DE", "ausgabe": PROFILE_EDITION});
    let out = plugin.on_event(&appear("S0", Action::PageSwitch, copied), &mut verse);
    let kept = events(&out, "setGlobalSettings");
    assert!(kept.iter().all(|e| e["payload"]["profil_da"].is_null()), "a copied key: {out:?}");
}

/// The keys of the shipped profiles of one language that press a game action, each set of settings once.
fn game_keys_of_all_profiles(lang: &str) -> Vec<(String, Value)> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let mut keys = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(&folder).expect("profiles").flatten() {
        if !entry.file_name().to_string_lossy().ends_with(&format!("-{lang}.streamDeckProfile")) {
            continue;
        }
        let bytes = std::fs::read(entry.path()).expect("profile");
        for inside in versekit_core::zip::entries(&bytes).expect("zip") {
            if !inside.name.to_ascii_lowercase().ends_with("/manifest.json") {
                continue;
            }
            let page: Value =
                serde_json::from_slice(&versekit_core::zip::read(&bytes, &inside).expect("read")).unwrap_or_default();
            for controller in page["Controllers"].as_array().into_iter().flatten() {
                if controller["Type"] != "Keypad" {
                    continue;
                }
                for action in controller["Actions"].as_object().into_iter().flat_map(|m| m.values()) {
                    let settings = &action["Settings"];
                    if settings["aktion"].as_str().is_some_and(|a| !a.is_empty()) {
                        let uuid = action["UUID"].as_str().expect("uuid").to_string();
                        keys.insert(format!("{uuid} {settings}"), (uuid, settings.clone()));
                    }
                }
            }
        }
    }
    keys.into_values().collect()
}

/// The deck of every game key of `keys` under VerseKit in `lang`, with every action bound to F9 or to nothing.
fn deck_of(keys: &[(String, Value)], lang: &str, bound: bool) -> (Plugin, FakeVerse) {
    let mut plugin = Plugin::new("PLUGIN", Vec::new());
    let mut verse = FakeVerse::new();
    verse.set("sprache", json!(lang));
    verse.set(streamdeck::FIELD_KEYS_SHOWN, json!(false));
    let ids: std::collections::BTreeSet<&str> = keys
        .iter()
        .flat_map(|(_, s)| ["aktion", "aktion_zweite"].iter().filter_map(|n| s[*n].as_str()))
        .filter(|a| !a.is_empty())
        .collect();
    let (art, key, input) = if bound { ("tastatur", "F9", "f9") } else { ("nicht_belegt", "", "") };
    let bindings: Vec<Value> = ids
        .iter()
        .map(|id| json!({"id": id, "art": art, "taste": key, "eingabe": input, "name": "Aktion", "karte": "x"}))
        .collect();
    verse.bindings = json!({"aktionen": bindings});
    plugin.poll(&mut verse);
    for (at, (uuid, settings)) in keys.iter().enumerate() {
        plugin.on_event(
            &json!({"event": "willAppear", "action": uuid, "context": format!("K{at}"), "device": "D1",
                    "payload": {"settings": settings, "controller": "Keypad"}}),
            &mut verse,
        );
    }
    plugin.poll(&mut verse);
    (plugin, verse)
}

/// The pictures the keys of a deck show.
fn pictures(plugin: &Plugin, count: usize) -> Vec<String> {
    (0..count).map(|at| plugin.shown.get(&format!("K{at}")).cloned().expect("a picture")).collect()
}

/// Whatever a game key is drawn like: the switch for the keys of the game changes its picture at once, and a key the
/// game has nothing bound to says so, also with the switch off.
#[test]
fn every_game_key_of_the_shipped_profiles_shows_its_key_and_its_warning() {
    for (profile, lang) in [("DE", "de"), ("EN", "en")] {
        let keys = game_keys_of_all_profiles(profile);
        assert!(keys.len() > 100, "{profile}: {}", keys.len());
        let (mut plugin, mut verse) = deck_of(&keys, lang, true);
        let off = pictures(&plugin, keys.len());
        verse.set(streamdeck::FIELD_KEYS_SHOWN, json!(true));
        plugin.poll(&mut verse);
        let on = pictures(&plugin, keys.len());
        let (unbound, _) = deck_of(&keys, lang, false);
        let none = pictures(&unbound, keys.len());
        let (mut without_key, mut without_warning) = (Vec::new(), Vec::new());
        for (at, (_, settings)) in keys.iter().enumerate() {
            let own = settings["taste_anzeigen"].as_bool();
            if own.is_none() && on[at] == off[at] {
                without_key.push(settings.to_string());
            }
            if none[at] == off[at] {
                without_warning.push(settings.to_string());
            }
        }
        assert!(
            without_key.is_empty() && without_warning.is_empty(),
            "{profile}: {} of {} keys show no key ({:?}), {} no warning ({:?})",
            without_key.len(),
            keys.len(),
            without_key.first(),
            without_warning.len(),
            without_warning.first()
        );
    }
}

/// The bound actions of the single warnings: the field `art` says how, `unsicher` a key held with Alt Gr.
fn warning_bindings() -> Value {
    let one = |id: &str, art: &str, key: &str, unsafe_key: bool| json!({"id": id, "art": art, "taste": key, "eingabe": "f9", "name": id, "karte": "x", "unsicher": unsafe_key});
    json!({"aktionen": [
        one("v_lights", "tastatur", "F9", false), one("v_eject", "tastatur", "Strg rechts + ß", false),
        one("v_mouse", "nur_maus", "", false), one("v_altgr", "tastatur", "7", true),
        one("v_door", "tastatur", "F9", false),
        one("v_master_mode_set_nav", "tastatur", "N", false), one("v_master_mode_set_scm", "tastatur", "S", false),
    ]})
}

/// What each key says below its face, with the switch for the keys off and on.
#[test]
fn a_key_says_its_warning_always_and_its_key_where_it_is_wanted() {
    let (mut plugin, mut verse) = ready();
    verse.bindings = warning_bindings();
    verse.set("belegung_stand", json!("b"));
    verse.set("spielaktion", json!({"ueber_spiel": ["v_door"]}));
    plugin.poll(&mut verse);
    let neu = |action: &str| json!({"aktion": action, "stil": "neu"});
    for (context, settings) in [
        ("plain", neu("v_lights")),
        ("danger", json!({"aktion": "v_eject", "stil": "neu", "gefaehrlich": true})),
        ("mouse", neu("v_mouse")),
        ("altgr", neu("v_altgr")),
        ("game", neu("v_door")),
        ("own_on", json!({"aktion": "v_lights", "stil": "neu", "taste_anzeigen": true})),
        ("own_off", json!({"aktion": "v_lights", "stil": "neu", "taste_anzeigen": false})),
    ] {
        plugin.on_event(&appear(context, Action::GameAction, settings), &mut verse);
    }
    let said = |plugin: &Plugin, context: &str| plugin.face_note(context).map(|b| (b.word, b.tone));
    let muted = |word: &str| Some((word.to_string(), Tone::Muted));
    let warning = |plugin: &Plugin, key: &str| Some((plugin.t(key), Tone::Warning));
    for (context, off, on) in [
        ("plain", None, muted("F9")),
        // The quiet hints of a dangerous action and of one the game takes itself give way to the key asked for.
        ("danger", None, muted("Strg rechts + ß")),
        ("game", None, muted("F9")),
        ("own_on", muted("F9"), muted("F9")),
        ("own_off", None, None),
    ] {
        verse.set(streamdeck::FIELD_KEYS_SHOWN, json!(false));
        plugin.poll(&mut verse);
        assert_eq!(said(&plugin, context), off, "{context}, switch off");
        verse.set(streamdeck::FIELD_KEYS_SHOWN, json!(true));
        plugin.poll(&mut verse);
        assert_eq!(said(&plugin, context), on, "{context}, switch on");
    }
    assert_eq!(said(&plugin, "altgr"), warning(&plugin, "sd_ga_unsicher"));
    assert_eq!(said(&plugin, "mouse").map(|(_, tone)| tone), Some(Tone::Warning), "only the mouse");
    // Let go too early: the key of a dangerous action says that it must be held.
    plugin.on_event(&json!({"event": "keyDown", "context": "danger"}), &mut verse);
    plugin.on_event(&json!({"event": "keyUp", "context": "danger"}), &mut verse);
    assert_eq!(said(&plugin, "danger"), warning(&plugin, "sd_z_halten"));
    // A page key on a device whose profile is not linked to the plugin.
    plugin.on_event(&appear("page", Action::PageSwitch, json!({"punkte": 2})), &mut verse);
    assert_eq!(said(&plugin, "page"), None);
    plugin.unlinked.push("D1".into());
    assert_eq!(said(&plugin, "page"), warning(&plugin, "sd_z_nicht_verbunden"));
}

/// The mode key shows the key of the action its next press sends.
#[test]
fn the_mode_key_shows_the_key_it_presses_next() {
    let (mut plugin, mut verse) = ready();
    verse.bindings = warning_bindings();
    verse.set("belegung_stand", json!("b"));
    verse.set(streamdeck::FIELD_KEYS_SHOWN, json!(true));
    plugin.poll(&mut verse);
    let settings = json!({"wert": "modus", "darstellung": "modus", "aktion": "v_master_mode_set_nav",
                          "aktion_zweite": "v_master_mode_set_scm", "aktion_bei": "tm_c_nav"});
    plugin.on_event(&appear("M1", Action::Telemetry, settings), &mut verse);
    for (mode, key) in [("tm_c_scm", "N"), ("tm_c_nav", "S")] {
        verse.set(streamdeck::FIELD_TELEMETRY, json!({"modus": {"wert": "x", "kurz": "x", "auswahl": mode}}));
        plugin.poll(&mut verse);
        assert_eq!(plugin.face_note("M1").map(|b| b.word).as_deref(), Some(key), "{mode}");
    }
}

// The key that opens the profile of the plugin from a profile of the player.

fn opener(context: &str, device: &str) -> Value {
    json!({"event": "willAppear", "action": Action::OpenProfile.uuid(), "context": context, "device": device,
           "payload": {"settings": {}, "controller": "Keypad"}})
}

fn opened(context: &str, device: &str) -> Value {
    json!({"event": "keyDown", "action": Action::OpenProfile.uuid(), "context": context, "device": device,
           "payload": {"settings": {}}})
}

fn switches(out: &[Value]) -> Vec<Value> {
    events(out, "switchToProfile").into_iter().cloned().collect()
}

/// The press is a switch of the plugin, so the end of the game asks exactly once for the previous profile: opened
/// before the start of the game, or in the running game after the player went back to their own profile.
#[test]
fn a_profile_opened_by_the_key_goes_back_exactly_once_at_the_end_of_the_game() {
    let (mut plugin, mut verse, start) = auto_plugin(json!({}));
    plugin.on_event(&opener("O", "D1"), &mut verse);
    let out = plugin.on_event(&opened("O", "D1"), &mut verse);
    let switch = switches(&out);
    assert_eq!(switch.len(), 1, "{out:?}");
    assert_eq!(switch[0]["device"], "D1");
    assert_eq!(switch[0]["payload"], json!({"profile": profile_name(&ed(AUTO_DE)), "page": 5}), "on foot");
    plugin.on_event(&gone_of("O"), &mut verse);
    assert!(switches(&plugin.on_event(&column_of("S0"), &mut verse)).is_empty(), "no second switch");
    plugin.on_event(&launch(), &mut verse);
    assert!(switches(&after_launch(&mut plugin, &mut verse, start)).is_empty(), "the profile is shown already");
    assert_eq!(ways_back(&plugin.on_event(&ended(), &mut verse)).len(), 1);
    assert!(ways_back(&plugin.on_event(&ended(), &mut verse)).is_empty(), "once");

    // In the running game, after „Zurück“: the switch of the start of the game, back by hand, the key, the end.
    let (mut plugin, mut verse, start) = switched_by_the_plugin();
    plugin.on_event(&gone_of("S0"), &mut verse);
    plugin.on_event(&opener("O", "D1"), &mut verse);
    plugin.fixed_now = Some(start + LAUNCH_WAIT + ENTRY_GAP * 3);
    assert_eq!(switches(&plugin.on_event(&opened("O", "D1"), &mut verse)).len(), 1);
    plugin.on_event(&gone_of("O"), &mut verse);
    assert!(switches(&plugin.on_event(&column_of("S0"), &mut verse)).is_empty(), "no second switch");
    assert_eq!(ways_back(&plugin.on_event(&ended(), &mut verse)).len(), 1);
}

/// A device the start of the game did not switch: opened in the running game, it goes back at the end too.
#[test]
fn a_profile_opened_in_the_running_game_goes_back_also_without_a_switch_at_its_start() {
    let (mut plugin, mut verse, start) = auto_plugin(json!({}));
    plugin.on_event(&launch(), &mut verse);
    after_launch(&mut plugin, &mut verse, start);
    // `D2` has no profile known: the shipped one of its kind is opened.
    let out = plugin.on_event(&opened("O", "D2"), &mut verse);
    assert_eq!(switches(&out).len(), 1, "{out:?}");
    plugin.on_event(&appear_on_profile("S2", "D2"), &mut verse);
    let back = ways_back(&plugin.on_event(&ended(), &mut verse));
    assert_eq!(back.iter().filter(|b| b["device"] == "D2").count(), 1, "{back:?}");
}

fn appear_on_profile(context: &str, device: &str) -> Value {
    let mut appears = column_of(context);
    appears["device"] = json!(device);
    appears
}

/// The key on a profile of the player is no profile of the plugin: the start of the game still switches there.
#[test]
fn the_key_on_a_profile_of_the_player_does_not_keep_the_start_of_the_game_from_switching() {
    let (mut plugin, mut verse, start) = auto_plugin(json!({}));
    plugin.on_event(&opener("O", "D1"), &mut verse);
    plugin.on_event(&launch(), &mut verse);
    let switch = switches(&after_launch(&mut plugin, &mut verse, start));
    assert_eq!(switch.len(), 1);
    assert_eq!(switch[0]["device"], "D1");
}

/// The key brings no start page, and no switch of the plugin's own accord takes the player away from its profile:
/// neither a wish of VerseKit for a page, also with another key of the plugin beside it.
#[test]
fn the_key_brings_no_start_page_and_its_profile_is_not_left_by_itself() {
    let (mut plugin, mut verse, _) = auto_plugin(json!({}));
    assert!(switches(&plugin.on_event(&opener("O", "D1"), &mut verse)).is_empty(), "no start page");
    assert!(switches(&plugin.on_event(&appear("K9", Action::Overlay, json!({})), &mut verse)).is_empty());
    let wish = |nr: u64| streamdeck::device_page_value(Some((nr, streamdeck::DevicePage::Flight)));
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(1));
    plugin.poll(&mut verse);
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(2));
    let out = plugin.poll(&mut verse);
    assert!(switches(&out).iter().all(|s| s["device"] != "D1"), "{out:?}");
    // Without the key, the same wish goes to a device with keys of the plugin.
    plugin.on_event(&gone_of("O"), &mut verse);
    verse.set(streamdeck::FIELD_DEVICE_PAGE, wish(3));
    let out = plugin.poll(&mut verse);
    assert_eq!(switches(&out).iter().filter(|s| s["device"] == "D1").count(), 1, "{out:?}");
}

/// A change to the profile of the plugin by hand right after the key was left is an entry: the start page comes.
#[test]
fn a_change_by_hand_from_the_profile_with_the_key_starts_on_the_first_page() {
    // The program may report the keys of the new profile before or after the key of the old one is gone.
    for gone_first in [true, false] {
        let (mut plugin, mut verse, _) = auto_plugin(json!({}));
        plugin.on_event(&opener("O", "D1"), &mut verse);
        if gone_first {
            plugin.on_event(&gone_of("O"), &mut verse);
        }
        let out = plugin.on_event(&column_of("S0"), &mut verse);
        let switch = switches(&out);
        assert_eq!(switch.len(), 1, "the start page, gone first {gone_first}: {out:?}");
        assert_eq!(switch[0]["payload"]["page"], 5, "on foot");
    }
}

/// In the running game the key opens the page of the seat.
#[test]
fn the_key_opens_the_page_of_the_seat_while_the_game_runs() {
    let (mut plugin, mut verse, _) = auto_plugin(json!({}));
    verse.set(streamdeck::FIELD_DEVICE_PAGE, streamdeck::device_page_value(Some((1, streamdeck::DevicePage::Flight))));
    verse.set(streamdeck::FIELD_STATUS, json!({"spiel_laeuft": true, "log_ok": true}));
    plugin.poll(&mut verse);
    let flight = plugin.pages[&ed(AUTO_DE)].clone();
    let flight = streamdeck::DevicePage::Flight.number_in(&flight).expect("a page of flight");
    let switch = switches(&plugin.on_event(&opened("O", "D1"), &mut verse));
    assert_eq!(switch[0]["payload"]["page"], flight);
}

/// A step of a multi action has no place on a key: it works with and without having appeared, and without VerseKit.
#[test]
fn the_key_works_as_a_step_of_a_multi_action_and_without_verse_kit() {
    for appeared in [false, true] {
        let (mut plugin, mut verse, _) = auto_plugin(json!({}));
        verse.away = true;
        plugin.poll(&mut verse);
        if appeared {
            let mut step = opener("M", "D1");
            step["payload"]["isInMultiAction"] = json!(true);
            plugin.on_event(&step, &mut verse);
        }
        let mut press = opened("M", "D1");
        press["payload"]["isInMultiAction"] = json!(true);
        let out = plugin.on_event(&press, &mut verse);
        assert_eq!(switches(&out).len(), 1, "appeared {appeared}: {out:?}");
        assert!(events(&out, "showAlert").is_empty());
        assert!(
            events(&out, "logMessage")
                .iter()
                .any(|e| e["payload"]["message"].as_str().is_some_and(|m| m.starts_with("Profil geöffnet: "))),
            "{out:?}"
        );
    }
}

/// A device without a profile of the plugin: the key warns and switches nothing.
#[test]
fn the_key_warns_on_a_device_without_a_profile() {
    let (mut plugin, mut verse) = ready();
    plugin.on_event(&opener("O", "D1"), &mut verse);
    let out = plugin.on_event(&opened("O", "D1"), &mut verse);
    assert!(switches(&out).is_empty(), "{out:?}");
    assert_eq!(events(&out, "showAlert").len(), 1);
}
