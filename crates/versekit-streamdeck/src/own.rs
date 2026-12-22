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

//! The plugin's own way to the game while VerseKit does not answer: it reads the telemetry and triggers the actions
//! of the game itself, with the same settings and the same passphrase as VerseKit.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use versekit_core::basetool::secrets::SystemSecrets;
use versekit_core::jsonio;
use versekit_core::language::Lang;
use versekit_core::paths::{Host, Paths};
use versekit_core::streamdeck::{self, State};
use versekit_core::telemetry::action::{Fired, Press, Probe};
use versekit_core::telemetry::passphrase::{self, Passphrase};
use versekit_core::telemetry::{self, Reader, remote, warnings::Limits};

/// What the plugin does with the game by itself; a test puts a fake in its place.
pub trait Game {
    /// The game is read only while VerseKit does not answer.
    fn set_active(&mut self, on: bool);
    /// The fields of a state as VerseKit would send them, as far as they come from the game.
    fn state(&mut self, lang: Lang) -> State;
    /// Does this action, by its plain name, go to the game through its telemetry and never as a key?
    fn takes(&self, name: &str) -> bool;
    /// The address of the game computer (empty: this one) and whether a passphrase is pasted.
    fn remote(&self) -> (String, bool);
    /// Takes the address as typed, and a passphrase where one was typed.
    ///
    /// # Errors
    ///
    /// The text key of what is wrong.
    fn set_remote(&mut self, address: &str, pasted: &str) -> Result<(), &'static str>;
    /// Triggers it, held for `held` where it works by holding.
    ///
    /// # Errors
    ///
    /// The text key of why the game did not take it.
    fn send(&mut self, name: &str, held: Option<Duration>) -> Result<(), &'static str>;
}

/// The game on this computer.
pub struct Telemetry {
    paths: Paths,
    active: Arc<AtomicBool>,
    probe: Probe,
    /// Started with the first time VerseKit does not answer.
    reader: Option<Reader>,
}

fn own_paths() -> Paths {
    Paths::new(Host::current())
}

impl Telemetry {
    pub fn new(paths: Paths) -> Telemetry {
        let active = Arc::new(AtomicBool::new(false));
        let settings = own_paths();
        let probe = Probe::new(telemetry::passphrase_of(own_paths()), move || telemetry::enabled(&settings));
        Telemetry { paths, active, probe, reader: None }
    }

    fn log(&self, line: &str) {
        versekit_core::update_run::log_line(std::path::Path::new(&self.paths.app_file("tasten.log")), line);
    }
}

impl Game for Telemetry {
    fn set_active(&mut self, on: bool) {
        self.active.store(on, Ordering::Relaxed);
        if on && self.reader.is_none() {
            let (active, settings) = (Arc::clone(&self.active), own_paths());
            self.reader = Some(Reader::start(
                telemetry::passphrase_of(own_paths()),
                move || active.load(Ordering::Relaxed) && telemetry::enabled(&settings),
                || {},
            ));
        }
    }

    fn state(&mut self, lang: Lang) -> State {
        let now = Instant::now();
        let game = self.reader.as_ref().map(|r| r.snapshot().0).unwrap_or_default();
        let values = streamdeck::telemetry_value(&game, now, lang, &Limits::default());
        let health = game.read_key("gesundheit", now).and_then(|r| r.number()).map(|share| (share * 100.0, 100.0));
        let class = values.get("schiff_klasse").and_then(|v| v["wert"].as_str()).map(str::to_ascii_lowercase);
        let shield = class.and_then(|class| {
            let file = self.paths.app_file(versekit_core::erkul_slots::GAME_SHIPS_FILE);
            streamdeck::shield_kinds_in(&file).get(&class).copied()
        });
        let mut fields = Map::new();
        fields.insert("sprache".into(), json!(lang.code()));
        fields.insert(streamdeck::FIELD_HEALTH.into(), streamdeck::health_value(health));
        fields.insert(streamdeck::FIELD_SHIELD.into(), streamdeck::shield_value(shield));
        fields.insert(streamdeck::FIELD_TELEMETRY.into(), values);
        let direct: Value = json!(self.probe.direct_names());
        fields.insert("spielaktion".into(), json!({"gesperrt": Value::Null, "ueber_spiel": direct}));
        State { rev: 0, fields }
    }

    fn takes(&self, name: &str) -> bool {
        self.probe.direct_names().iter().any(|direct| direct == name)
    }

    fn remote(&self) -> (String, bool) {
        let paths = own_paths();
        let secrets = SystemSecrets::from_host(&paths.host);
        (paths.setting(remote::SETTING).unwrap_or_default(), passphrase::load(&paths, &secrets).is_some())
    }

    fn set_remote(&mut self, address: &str, pasted: &str) -> Result<(), &'static str> {
        let paths = own_paths();
        let address = address.trim();
        if !address.is_empty() && remote::split(address).is_none() {
            return Err("tm_adresse_ungueltig");
        }
        paths.set_setting(remote::SETTING, jsonio::Value::str(address));
        if !pasted.trim().is_empty() {
            let found = Passphrase::pasted(pasted).ok_or("tm_kennwort_ungueltig")?;
            let secrets = SystemSecrets::from_host(&paths.host);
            passphrase::save(&paths, &secrets, &found).map_err(|_| "tm_adresse_ungueltig")?;
        }
        remote::changed();
        Ok(())
    }

    fn send(&mut self, name: &str, held: Option<Duration>) -> Result<(), &'static str> {
        if !self.probe.allowed() {
            return Err("tm_akt_aus");
        }
        let fired = match held {
            Some(held) => self.probe.fire_held(name, held, Press::by_player()),
            None => self.probe.fire_named(name, Press::by_player()),
        };
        self.log(&format!("{name} (plugin): {}", fired.log_word()));
        match fired {
            Fired::Done => Ok(()),
            fired => Err(fired.text_key()),
        }
    }
}
