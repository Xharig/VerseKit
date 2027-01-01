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

//! The overlay's side of the Stream Deck interface: what the state holds, what a command does. A command takes the
//! way of the hotkey it stands for (the same channel), a page and the main window go to the overlay as orders, and
//! a game action is pressed here ([`GameKeys`]).
//!
//! The bindings of the game actions are worked out in a thread of their own (reading the names of the game takes
//! a moment) whenever the `actionmaps.xml` or the language changed; until then the state says the old mark.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use versekit_core::contract_rewards::Rewards;
use versekit_core::game_binding::{self, How, Resolved};
use versekit_core::language;
use versekit_core::paths::{Host as SystemHost, Paths};
use versekit_core::stats_report;
use versekit_core::streamdeck::{self, Command, KeyFile, Phase};
use versekit_core::streamdeck_keys::{GameKeys, KeySink, NotSent, SystemKeys};
use versekit_core::streamdeck_server::{self, Host, Refused, Server};
#[cfg(test)]
use versekit_core::telemetry::action::GameAction;
use versekit_core::telemetry::action::{Fired, HOLDABLE, Press, Probe};
use versekit_core::theme;
use versekit_core::window_signal::{self, Role};

/// What the overlay shows, written by the overlay in every frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub overlay_open: bool,
    pub mining_scanner: bool,
    pub click_through: bool,
    pub sounds: bool,
    /// The deck switches to the page of the task (setting `streamdeck_seite_auto`, on unless switched off).
    pub auto_page: bool,
    /// The memos over the game are shown over the game.
    pub sticky_notes: bool,
    /// The game runs.
    pub game_runs: bool,
    /// The watch of the log found the running log; `None` while it has not looked yet.
    pub log_found: Option<bool>,
}

/// What only the overlay itself can do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// The main window: started, brought to the front, or closed when it is in front.
    Main,
    /// A page of the main window.
    Page(String),
    /// A folder shown in the file manager; the host names it, never the plugin.
    Folder(String),
    /// Clicking through the overlay switched over, as the lock of the bar does.
    ClickThrough,
    /// The sounds of the overlay switched over.
    Sounds,
    /// The switching of the deck to the page of the task switched over.
    AutoPage,
    /// The memos over the game shown or hidden, as their hotkey does.
    StickyNotes,
    /// The plugin file beside VerseKit opened in the Stream Deck program, which installs it over the older plugin
    /// (asking or not). The overlay waits with it while the game runs.
    PluginFile(String),
}

/// The channels of the hotkeys a command takes.
pub struct Senders {
    pub overlay: Sender<()>,
    pub refinery: Sender<()>,
    pub picture: Sender<()>,
    pub search: Sender<()>,
    pub blueprint: Sender<()>,
    pub stock: Sender<()>,
    pub unit_stock: Sender<()>,
    /// The channel of the hotkey of the mining scanner (the eye of the bar does the same).
    pub mining_scanner: Sender<()>,
}

/// What the overlay hands over to start the interface later: the channels and how to wake it.
pub struct DeckParts {
    pub senders: Senders,
    pub wake: Arc<dyn Fn() + Send + Sync>,
}

/// The bindings of the game actions as last worked out.
#[derive(Default)]
struct Bindings {
    mark: String,
    list: Vec<Resolved>,
    names: HashMap<String, String>,
    groups: HashMap<String, String>,
    /// The actions that keep a mouse button the deck cannot press, because nothing can move without a loss: they work
    /// with the mouse, the deck says „Nur Maus“, and they count as no missing key.
    mouse_only: std::collections::HashSet<String>,
    /// The game actions on the deck that are missing a key ([`versekit_core::streamdeck_fill::missing`]).
    missing: std::collections::HashSet<String>,
    /// How the game takes the key of each action of the list that does not simply follow it.
    timings: HashMap<String, versekit_core::controls::Timing>,
    /// The emotes the game has switched off ([`versekit_core::emotes`]).
    switched_off: std::collections::BTreeSet<String>,
}

/// Values read from files, kept for a while.
#[derive(Default)]
struct Cache {
    /// The jobs of the refinery, not the time left of them: that is worked out at every asking.
    refinery: Option<(Instant, Vec<versekit_core::jsonio::Map>)>,
    contested: Option<(Instant, Option<i64>)>,
}

/// The `contested` field of the state for a start at `now`: whether it is open (for a plugin that knows no
/// more), the phase, the time left and how far the phase has come.
fn hangar_value(start: i64, now: f64) -> Value {
    let hangar = versekit_core::contested::hangar_at(start, now);
    let mut value = json!({
        "offen": hangar.phase == versekit_core::contested::Phase::Open,
        "sekunden": hangar.to_change.max(0),
    });
    value[streamdeck::HANGAR_PHASE] = json!(streamdeck::phase_id(hangar.phase));
    value[streamdeck::PROGRESS] = json!(hangar.progress());
    value
}

/// The `raffinerie` field of the state at `now`: how many jobs there are, how many are done, the time left of the
/// next one (cut off, never rounded up) and how far it has come, where the job tells when it began.
fn refinery_value(jobs: &[versekit_core::jsonio::Map], now: f64) -> Value {
    // The jobs the overview and the overlay show: the running ones by their end, then the done ones.
    let (running, done) = versekit_core::overview::refinery_current(jobs, now);
    let next = running
        .iter()
        .map(|job| (versekit_core::refinery_jobs::ends(job) - now, job))
        .find(|(left, _)| left.is_finite());
    let mut value = json!({
        "anzahl": running.len() + done.len(),
        "fertig": done.len(),
        "naechste": next.map(|(left, _)| left.floor() as u64),
    });
    if let Some(share) = next.and_then(|(_, job)| versekit_core::refinery_jobs::progress(job, now)) {
        value[streamdeck::PROGRESS] = json!(share);
    }
    value
}

const REFINERY_EVERY: Duration = Duration::from_secs(5);
/// How long names that were not there yet are left before they are looked up again.
const NAMES_RETRY: Duration = Duration::from_secs(30);
const CONTESTED_EVERY: Duration = Duration::from_secs(60);

pub struct DeckHost {
    paths: Paths,
    snapshot: Arc<Mutex<Snapshot>>,
    senders: Mutex<Senders>,
    orders: Mutex<Sender<Order>>,
    wake: Arc<dyn Fn() + Send + Sync>,
    cache: Mutex<Cache>,
    bindings: Arc<Mutex<Bindings>>,
    working: Arc<AtomicBool>,
    /// The device the plugin found no profile for.
    pub hint: Mutex<Option<String>>,
    /// The game actions on the keys of the plugin.
    pub in_use: Mutex<Vec<String>>,
    /// The version the installed plugin told.
    pub plugin_version: Mutex<Option<String>>,
    /// The running contracts of the bar, as the state carries them.
    contracts: Mutex<Value>,
    /// How many of them run, as the head of the bar counts them.
    contract_count: Mutex<usize>,
    /// The title of the contract in view and the field [`streamdeck::FIELD_CONTRACT_REWARD`] found for it.
    reward: Arc<Mutex<(Option<String>, Value)>>,
    /// The field [`streamdeck::FIELD_SHIP`].
    ship: Mutex<Value>,
    weapons: Mutex<Value>,
    /// The classes of the weapons of the ship as last told, and the field [`streamdeck::FIELD_SHIP_WEAPONS`] of them.
    ship_weapons: Mutex<(Vec<String>, Value, Option<Instant>)>,
    /// The field [`streamdeck::FIELD_NUMBERS`], as last worked out.
    numbers: Mutex<Value>,
    /// A key or dial "Zahlen" is on a deck (as the plugin told): only then the figures are worked out.
    numbers_used: AtomicBool,
    /// The fields [`streamdeck::FIELD_TELEMETRY`] and [`streamdeck::FIELD_HEALTH`].
    telemetry: Mutex<(Value, Value)>,
    /// The newest wish for a page of the device and its number.
    device_page: Mutex<Option<(u64, streamdeck::DevicePage)>>,
    /// The connected devices the plugin told (id and name) and the newest wish to offer their profiles.
    devices: Mutex<Vec<streamdeck::DeckDevice>>,
    profile_wish: Mutex<Option<(u64, Option<String>)>>,
    /// The running Stream Deck program ([`streamdeck::app_run`]; a test sets its own).
    app_run: fn() -> streamdeck::AppRun,
    /// The kinds of shield of the ships file of the game data, with the time of the file they were read from.
    shields: Mutex<Option<ShieldsRead>>,
    pub keys: GameKeys,
    sink: Box<dyn KeySink>,
    /// What the game lets trigger through its telemetry; the actions of VerseKit it takes go that way, not as keys.
    actions: Probe,
    /// The game actions whose last press went through the telemetry: their release presses no key.
    via_game: Mutex<std::collections::HashSet<String>>,
    /// Keys of held actions ([`HOLDABLE`]) that are down, and since when.
    held: Mutex<std::collections::HashMap<String, Instant>>,
    /// The list of the actions of the game as last written to the log of the keys.
    listed: Mutex<Vec<String>>,
}

/// The kinds of shield by class name, and the time of the ships file they were read from.
type ShieldsRead = (Option<std::time::SystemTime>, std::collections::HashMap<String, streamdeck::ShieldKind>);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl DeckHost {
    pub fn new(
        paths: Paths,
        snapshot: Arc<Mutex<Snapshot>>,
        senders: Senders,
        orders: Sender<Order>,
        wake: Arc<dyn Fn() + Send + Sync>,
        sink: Box<dyn KeySink>,
    ) -> DeckHost {
        let own = Paths::new(paths.host.clone());
        let key = versekit_core::telemetry::passphrase_of(Paths::new(paths.host.clone()));
        // The checks of this crate never reach a game that may run on this computer.
        let actions = Probe::new(key, move || !cfg!(test) && versekit_core::telemetry::enabled(&own));
        DeckHost {
            actions,
            via_game: Mutex::default(),
            held: Mutex::default(),
            listed: Mutex::default(),
            paths,
            snapshot,
            senders: Mutex::new(senders),
            orders: Mutex::new(orders),
            wake,
            cache: Mutex::default(),
            bindings: Arc::default(),
            working: Arc::default(),
            hint: Mutex::default(),
            in_use: Mutex::default(),
            plugin_version: Mutex::default(),
            contracts: Mutex::new(Value::Array(Vec::new())),
            contract_count: Mutex::new(0),
            reward: Arc::new(Mutex::new((None, Value::Null))),
            ship: Mutex::new(Value::Null),
            weapons: Mutex::new(streamdeck::weapons_value(&[])),
            ship_weapons: Mutex::new((Vec::new(), streamdeck::weapons_value(&[]), None)),
            numbers: Mutex::new(Value::Null),
            numbers_used: AtomicBool::new(false),
            telemetry: Mutex::new((Value::Null, Value::Null)),
            device_page: Mutex::default(),
            devices: Mutex::default(),
            profile_wish: Mutex::default(),
            app_run: streamdeck::app_run,
            shields: Mutex::default(),
            keys: GameKeys::default(),
            sink,
        }
    }

    /// Whether all is ready: the game, the log, and how many game actions on the deck have no key on the keyboard
    /// (none counted while the bindings are not worked out yet).
    fn readiness(&self, snapshot: &Snapshot) -> streamdeck::Readiness {
        let bindings = lock(&self.bindings);
        // The same rule as the bar of the main window ([`streamdeck_fill::missing`]), worked out with the bindings.
        let direct = self.actions.direct_names();
        let keys_missing = lock(&self.in_use)
            .iter()
            .filter(|name| !direct.iter().any(|d| d == name.rsplit('.').next().unwrap_or(name)))
            .filter(|name| bindings.missing.contains(*name))
            .count();
        streamdeck::Readiness { game_runs: snapshot.game_runs, log_found: snapshot.log_found, keys_missing }
    }

    /// The running contracts of the bar for the objective dial; the plugin is woken only when they changed.
    pub fn set_contracts(&self, lines: &[versekit_core::live_contracts::Line]) {
        let value = streamdeck::contracts_value(lines);
        let count = versekit_core::live_contracts::running(lines);
        let count_changed = std::mem::replace(&mut *lock(&self.contract_count), count) != count;
        let mut contracts = lock(&self.contracts);
        if *contracts != value || count_changed {
            *contracts = value;
            drop(contracts);
            (self.wake)();
        }
    }

    /// The readable name of the last ship of the running session, or none.
    pub fn set_ship(&self, name: Option<&str>) {
        let value = streamdeck::ship_value(name);
        let mut ship = lock(&self.ship);
        if *ship != value {
            *ship = value;
            drop(ship);
            (self.wake)();
        }
    }

    /// The readable names of the weapons carried on foot, the one in the hand first; the plugin is woken only when
    /// they changed.
    pub fn set_weapons(&self, names: &[String]) {
        let value = streamdeck::weapons_value(names);
        let mut weapons = lock(&self.weapons);
        if *weapons != value {
            *weapons = value;
            drop(weapons);
            (self.wake)();
        }
    }

    /// The figures of the key "Zahlen" (revenue, blueprints); the plugin is woken only when they changed.
    /// Whether a key or dial "Zahlen" is on a deck.
    pub fn numbers_wanted(&self) -> bool {
        self.numbers_used.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// The amounts of money are covered while streamer mode is on.
    pub fn set_numbers(&self, value: &Value) {
        let value = streamdeck::numbers_covered(value, versekit_core::streamer::active());
        let mut numbers = lock(&self.numbers);
        if *numbers != value {
            *numbers = value;
            drop(numbers);
            (self.wake)();
        }
    }

    /// The weapons of the ship by their classes; only those the texts of the game name are told, by that name.
    pub fn set_ship_weapons(&self, classes: &[String]) {
        let mut weapons = lock(&self.ship_weapons);
        // The third part is set while no class had a name: then the names are read again after [`NAMES_RETRY`].
        if weapons.0 == classes && weapons.2.is_none_or(|at| at.elapsed() < NAMES_RETRY) {
            return;
        }
        let names = if classes.is_empty() {
            Default::default()
        } else {
            stats_report::saved_names(&self.paths, stats_report::NAME_FILE)
        };
        let readable: Vec<String> = classes
            .iter()
            .filter_map(|class| names.get(&format!("item_name{}", class.to_lowercase())))
            .filter(|name| !name.is_empty())
            .cloned()
            .collect();
        let unnamed = (readable.is_empty() && !classes.is_empty()).then(Instant::now);
        let value = streamdeck::weapons_value(&readable);
        let changed = weapons.1 != value;
        *weapons = (classes.to_vec(), value, unnamed);
        drop(weapons);
        if changed {
            (self.wake)();
        }
    }

    /// The values of the game telemetry and the health among them; the plugin is woken only when they changed.
    pub fn set_telemetry(&self, values: Value, health: Value) {
        self.look_up_reward(values["auftrag"]["wert"].as_str());
        let mut telemetry = lock(&self.telemetry);
        if telemetry.0 != values || telemetry.1 != health {
            *telemetry = (values, health);
            drop(telemetry);
            (self.wake)();
        }
    }

    /// The reward of the contract with this title, as the game data state it. Another title drops the old reward at
    /// once; the new one is looked up beside the caller, as the first look can take seconds.
    fn look_up_reward(&self, title: Option<&str>) {
        let mut reward = lock(&self.reward);
        if reward.0.as_deref() == title {
            return;
        }
        *reward = (title.map(String::from), Value::Null);
        drop(reward);
        let Some(title) = title.map(String::from) else { return };
        let paths = Paths::new(self.paths.host.clone());
        let (slot, wake) = (self.reward.clone(), self.wake.clone());
        std::thread::spawn(move || {
            let found = Rewards::load_kept(&paths).reward_of_title(&title);
            let mut reward = lock(&slot);
            if reward.0.as_ref() == Some(&title) {
                reward.1 = streamdeck::contract_reward_value(found);
                drop(reward);
                wake();
            }
        });
    }

    /// The kind of shield of the ship of this class (the class name the telemetry gives), from the ships file of the
    /// game data; the file is read again when it changed.
    fn shield_of(&self, class: &str) -> Option<streamdeck::ShieldKind> {
        let file = self.paths.app_file(versekit_core::erkul_slots::GAME_SHIPS_FILE);
        let stamp = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
        let mut shields = lock(&self.shields);
        if shields.as_ref().is_none_or(|(read, _)| *read != stamp) {
            *shields = Some((stamp, streamdeck::shield_kinds_in(&file)));
        }
        shields.as_ref().and_then(|(_, kinds)| kinds.get(&class.to_ascii_lowercase()).copied())
    }

    /// Asks the plugin for a page of the device: a wish with the next number, so it is switched once.
    pub fn ask_page(&self, page: streamdeck::DevicePage) {
        let mut wish = lock(&self.device_page);
        let nr = wish.map_or(1, |(nr, _)| nr + 1);
        *wish = Some((nr, page));
        drop(wish);
        (self.wake)();
    }

    /// The mark the bindings would have now: the state of the `actionmaps.xml`, the language and the game actions on
    /// the deck.
    fn wanted_mark(&self) -> String {
        let switched_off: Vec<String> = versekit_core::emotes::switched_off(&self.paths).into_iter().collect();
        format!(
            "{}|{}|{}|{}",
            versekit_core::game_keys::stamp(&self.paths),
            language::current().code(),
            lock(&self.in_use).join(","),
            switched_off.join(",")
        )
    }

    /// Works the bindings out anew in a thread, when the mark changed and no thread is at it.
    fn refresh_bindings(&self) {
        let wanted = self.wanted_mark();
        if lock(&self.bindings).mark == wanted || self.working.swap(true, Ordering::SeqCst) {
            return;
        }
        let (paths, store, working, wake) =
            (Paths::new(self.paths.host.clone()), self.bindings.clone(), self.working.clone(), self.wake.clone());
        let lang = language::current();
        let in_use = lock(&self.in_use).clone();
        let spawned = std::thread::Builder::new().name("streamdeck-belegung".into()).spawn(move || {
            let fresh = language::with_language(lang, || work_out(&paths, wanted, &in_use));
            *lock(&store) = fresh;
            working.store(false, Ordering::SeqCst);
            wake();
        });
        if spawned.is_err() {
            self.working.store(false, Ordering::SeqCst);
        }
    }

    fn refinery(&self) -> Value {
        let mut cache = lock(&self.cache);
        let now = versekit_core::contested::now();
        let jobs = match &cache.refinery {
            Some((at, jobs)) if at.elapsed() < REFINERY_EVERY => jobs.clone(),
            _ => {
                let jobs = versekit_core::refinery_jobs::load(&self.paths);
                cache.refinery = Some((Instant::now(), jobs.clone()));
                jobs
            }
        };
        refinery_value(&jobs, now)
    }

    fn contested(&self) -> Value {
        let start = {
            let mut cache = lock(&self.cache);
            match &cache.contested {
                Some((at, start)) if at.elapsed() < CONTESTED_EVERY => *start,
                _ => {
                    let start = versekit_core::contested::load(&self.paths).start();
                    cache.contested = Some((Instant::now(), start));
                    start
                }
            }
        };
        let Some(start) = start else { return Value::Null };
        hangar_value(start, versekit_core::contested::now())
    }

    /// Why game actions cannot be pressed now: on Linux no right to send keys ([`versekit_core::key_send::key_block`]),
    /// else VerseKit or only the game with administrator rights ([`streamdeck::rights_block`]); the game counts
    /// whichever window is in front.
    fn blocked(&self) -> Option<&'static str> {
        versekit_core::key_send::key_block().or_else(|| {
            streamdeck::rights_block(
                versekit_core::key_send::self_elevated(),
                versekit_core::key_send::game_process_elevated(),
            )
        })
    }

    fn send(&self, pick: impl Fn(&Senders) -> &Sender<()>) -> Result<(), Refused> {
        let senders = lock(&self.senders);
        pick(&senders).send(()).map_err(|_| Refused { status: 503, code: "nicht_bereit" })?;
        (self.wake)();
        Ok(())
    }

    /// The plugin file beside VerseKit and the version it names; `None` without one.
    fn shipped_plugin() -> Option<(String, String)> {
        let file = streamdeck::plugin_file()?;
        let version = streamdeck::plugin_file_version(&std::fs::read(&file).ok()?)?;
        Some((file, version))
    }

    /// The installed plugin told its version: when it is older than the plugin VerseKit brings, the file is opened
    /// once per version VerseKit brings (after an update of VerseKit). Not again when the player declined it in the
    /// Stream Deck program; the page of keys says the plugin is old and offers „Set up“ from then on. Not while an
    /// earlier question may still be open either: it installs the file as it lies there when it is confirmed.
    fn offer_newer_plugin(&self, installed: &str, shipped: Option<(String, String)>) -> Result<(), Refused> {
        let Some((file, version)) = shipped else { return Ok(()) };
        // A run on a copy of the data never installs anything into the Stream Deck program.
        if self.paths.host.copy.is_some()
            || !streamdeck::version_older(installed, &version)
            || self.paths.setting(streamdeck::SETTING_PLUGIN_OFFERED).as_deref() == Some(version.as_str())
        {
            return Ok(());
        }
        let now = versekit_core::contested::now() as u64;
        if streamdeck::plugin_ask_open(&self.paths, Some(installed), (self.app_run)(), now) {
            return Ok(());
        }
        streamdeck::note_plugin_ask(&self.paths, &version, now);
        self.paths.set_setting(streamdeck::SETTING_PLUGIN_OFFERED, versekit_core::jsonio::Value::Str(version));
        self.order(Order::PluginFile(file))
    }

    /// The kinds of device whose profile file VerseKit opened and whose question may still be open.
    fn profiles_asked(&self) -> Vec<&'static str> {
        let now = versekit_core::contested::now() as u64;
        streamdeck::open_profile_asks(&self.paths, (self.app_run)(), now)
            .into_iter()
            .filter(|ask| ask.by == streamdeck::BY_VERSEKIT)
            .map(|ask| ask.base)
            .collect()
    }

    /// The folder of the `actionmaps.xml` the game works with; `None` without one.
    fn bindings_folder(&self) -> Option<String> {
        let file = versekit_core::joysticks::actionmaps_path(&self.paths, None)?;
        let folder = std::path::Path::new(&file).parent()?;
        folder.is_dir().then(|| folder.to_string_lossy().into_owned())
    }

    fn order(&self, order: Order) -> Result<(), Refused> {
        lock(&self.orders).send(order).map_err(|_| Refused { status: 503, code: "nicht_bereit" })?;
        (self.wake)();
        Ok(())
    }

    /// The actions of VerseKit the game takes through its telemetry now, by their names.
    fn via_game_names(&self) -> Vec<String> {
        // What the running game lists, once per change into the log: it is what goes without a key beyond the usual.
        let mut names = self.actions.listing().names();
        names.sort();
        let mut listed = lock(&self.listed);
        if !names.is_empty() && *listed != names {
            self.log_press(&format!("the game lists {} actions: {}", names.len(), names.join(" ")));
            *listed = names;
        }
        drop(listed);
        self.actions.direct_names()
    }

    /// The player pressed a key for a game action the game takes through its telemetry: it is triggered there and no
    /// key is pressed, whatever comes of it. `None` where the key is the way (the game does not list the action). This
    /// is the one place that makes a [`Press`]: a press of a key of the player, never a reading or a timer.
    fn through_game(&self, action: &str) -> Option<Result<(), Refused>> {
        // The name of the game without the map in front (`seat_general.v_eject`).
        let plain = action.rsplit('.').next().unwrap_or(action);
        if !self.actions.direct_names().iter().any(|name| name == plain) {
            return None;
        }
        if !self.actions.allowed() {
            return Some(Err(Refused { status: 409, code: "tm_akt_aus" }));
        }
        // Sent when the key comes up, with the time it was held.
        if HOLDABLE.contains(&plain) {
            lock(&self.held).insert(action.to_string(), Instant::now());
            return Some(Ok(()));
        }
        let fired = self.actions.fire_named(plain, Press::by_player());
        self.log_press(&format!("{plain}: {}", fired.log_word()));
        if fired == Fired::Done {
            lock(&self.via_game).insert(action.to_string());
        }
        Some(outcome(fired))
    }

    /// A line in the log of the keys: what came of a press.
    fn log_press(&self, line: &str) {
        versekit_core::update_run::log_line(std::path::Path::new(&self.paths.app_file("tasten.log")), line);
    }

    /// The key of a held action came up: it goes to the game with the time it was held.
    fn held_up(&self, action: &str, since: Instant) -> Result<(), Refused> {
        let plain = action.rsplit('.').next().unwrap_or(action);
        let held = since.elapsed();
        let fired = self.actions.fire_held(plain, held, Press::by_player());
        self.log_press(&format!("{plain} (held {} ms): {}", held.as_millis(), fired.log_word()));
        outcome(fired)
    }

    fn game_action(&self, action: &str, phase: Phase) -> Result<(), Refused> {
        if phase == Phase::Up {
            let since = lock(&self.held).remove(action);
            if let Some(since) = since {
                return self.held_up(action, since);
            }
            // A press that went through the game has no key to let go.
            if !lock(&self.via_game).remove(action) {
                self.keys.up(action, self.sink.as_ref(), self.sink.now());
            }
            return Ok(());
        }
        lock(&self.via_game).remove(action);
        if let Some(done) = self.through_game(action) {
            return done;
        }
        if let Some(why) = self.blocked() {
            let code = match why {
                "admin" | versekit_core::linux_keys::BLOCK => why,
                _ => "spiel_admin",
            };
            return Err(Refused { status: 409, code });
        }
        let (how, timing) = {
            let bindings = lock(&self.bindings);
            let how = bindings.list.iter().find(|r| r.action == action).map(|r| r.how.clone());
            (how, bindings.timings.get(action).copied().unwrap_or_default())
        };
        match how {
            None => Err(Refused { status: 400, code: "aktion" }),
            Some(How::Keyboard { keys, .. }) => {
                match self.keys.down(action, &keys, timing, self.sink.as_ref(), self.sink.now()) {
                    Ok(()) => Ok(()),
                    Err(NotSent::NotInFront) => {
                        let front = versekit_core::key_send::front_report();
                        self.log_press(&format!("{action}: game not in front. {front}"));
                        Err(Refused { status: 409, code: "nicht_vorne" })
                    }
                    Err(NotSent::Failed) => Err(Refused { status: 503, code: "nicht_gesendet" }),
                }
            }
            Some(_) => Err(Refused { status: 409, code: "nicht_sendbar" }),
        }
    }
}

/// What the game answered to a press. A refusal says why: a key would toggle a second time or do nothing.
fn outcome(fired: Fired) -> Result<(), Refused> {
    match fired {
        Fired::Done => Ok(()),
        fired => Err(Refused { status: 409, code: fired.text_key() }),
    }
}

/// Works out the bindings with the names of the game in the language of the program; `qualified` are names of keys
/// with an `actionmap` before a dot, each worked out besides the plain ones where the game knows it.
fn work_out(paths: &Paths, mark: String, in_use: &[String]) -> Bindings {
    let qualified: Vec<String> = in_use.iter().filter(|n| n.contains('.')).cloned().collect();
    let qualified = qualified.as_slice();
    let profile = versekit_gamedata::control_profile::profile(paths);
    let own = match versekit_core::joysticks::actionmaps_path(paths, None) {
        Some(file) => versekit_core::joysticks::bindings(paths, Some(&file), None),
        None => Vec::new(),
    };
    let list = with_qualified(game_binding::resolve_all(&own, &profile), qualified, &own, &profile);
    let lang = language::current();
    let folder = paths.game_folder();
    let (labels, groups) = match &folder {
        Some(folder) => versekit_core::controls::names_from_folder(&profile, folder, lang),
        None => Default::default(),
    };
    // Where the game has no text in the language of the program, the short name of the profiles comes first.
    let without_text = versekit_core::controls::without_own_text(&profile, folder.as_deref(), lang);
    let names = list
        .iter()
        .map(|r| {
            let plain = game_binding::qualified(&r.action, &profile).1;
            let game = labels
                .get(plain)
                .map_or_else(|| versekit_core::controls::technical_readable(plain), |label| label.name.clone());
            let own_text = !without_text.contains(plain) && labels.get(plain).is_some_and(|l| l.real);
            (r.action.clone(), streamdeck::game_action_name(plain, &game, own_text, lang))
        })
        .collect();
    let groups = list
        .iter()
        .map(|r| {
            let name = groups
                .get(&r.group)
                .map_or_else(|| versekit_core::controls::technical_readable(&r.group), |label| label.name.clone());
            (r.group.clone(), name)
        })
        .collect();
    // Only the actions on the deck: the rules look at the whole binding for each.
    use versekit_core::streamdeck_fill;
    let mouse_only =
        in_use.iter().filter(|name| streamdeck_fill::stays_on_mouse(name, &own, &profile)).cloned().collect();
    let chosen = streamdeck_fill::chosen(paths);
    let missing =
        in_use.iter().filter(|name| streamdeck_fill::missing_except(name, &own, &profile, &chosen)).cloned().collect();
    let timings = list
        .iter()
        .map(|r| (r.action.clone(), profile.timing_of(&r.action)))
        .filter(|(_, t)| *t != versekit_core::controls::Timing::Follow)
        .collect();
    let switched_off = versekit_core::emotes::switched_off(paths);
    Bindings { mark, list, names, groups, mouse_only, missing, timings, switched_off }
}

/// The list with the qualified names added that name a known `actionmap` and a known action (the others stay
/// unknown and are refused like any unknown name).
fn with_qualified(
    mut list: Vec<Resolved>,
    qualified: &[String],
    own: &[(String, Vec<versekit_core::joysticks::Binding>)],
    profile: &versekit_core::controls::Profile,
) -> Vec<Resolved> {
    for name in qualified {
        if game_binding::qualified(name, profile).0.is_some()
            && game_binding::known(name, own, profile)
            && !list.iter().any(|r| &r.action == name)
        {
            list.push(game_binding::resolve(name, own, profile));
        }
    }
    list
}

/// A short mark for the state: the plugin only compares it.
fn short(mark: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    mark.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

impl Host for DeckHost {
    fn state(&self) -> Map<String, Value> {
        self.refresh_bindings();
        let snapshot = *lock(&self.snapshot);
        let scheme = theme::current();
        let main = crate::app::main_window_of(window_signal::find(Role::Main));
        let mark = lock(&self.bindings).mark.clone();
        let mut map = Map::new();
        map.insert("sprache".into(), json!(language::current().code()));
        map.insert(
            "farben".into(),
            json!({
                "hintergrund": scheme.bg.to_hex(),
                "flaeche": scheme.surface.to_hex(),
                "schrift": scheme.fg.to_hex(),
                "gedaempft": scheme.sub.to_hex(),
                "akzent": scheme.accent.to_hex(),
                "warnung": scheme.yellow.to_hex(),
                "fehler": scheme.red.to_hex(),
                "rahmen": scheme.line.to_hex(),
            }),
        );
        map.insert("overlay".into(), json!(snapshot.overlay_open));
        map.insert("hauptfenster".into(), json!(main.id()));
        map.insert("mining_scanner".into(), json!({"an": snapshot.mining_scanner}));
        map.insert("durchklick".into(), json!({"an": snapshot.click_through}));
        map.insert("toene".into(), json!({"an": snapshot.sounds}));
        map.insert("seite_auto".into(), json!({"an": snapshot.auto_page}));
        map.insert("haftzettel".into(), json!({"an": snapshot.sticky_notes}));
        map.insert("raffinerie".into(), self.refinery());
        map.insert("contested".into(), self.contested());
        map.insert("konto".into(), Value::Null);
        // The health and the other values come with the telemetry of Star Citizen 5.0; without it there are none.
        let (telemetry, health) = lock(&self.telemetry).clone();
        map.insert(streamdeck::FIELD_HEALTH.into(), health);
        map.insert("belegung_stand".into(), json!(if mark.is_empty() { String::new() } else { short(&mark) }));
        map.insert("spielaktion".into(), json!({"gesperrt": self.blocked(), "ueber_spiel": self.via_game_names()}));
        map.insert(streamdeck::FIELD_DEVICE_PAGE.into(), streamdeck::device_page_value(*lock(&self.device_page)));
        map.insert(
            streamdeck::FIELD_PROFILE_WISH.into(),
            streamdeck::profile_wish_value(lock(&self.profile_wish).as_ref()),
        );
        map.insert(streamdeck::FIELD_PROFILE_ASKED.into(), json!(self.profiles_asked()));
        map.insert(
            streamdeck::FIELD_AUTO_PROFILE.into(),
            json!(self.paths.setting_bool(streamdeck::SETTING_AUTO_PROFILE, true)),
        );
        map.insert(
            streamdeck::FIELD_KEYS_SHOWN.into(),
            json!(self.paths.setting_bool(streamdeck::SETTING_KEYS_SHOWN, false)),
        );
        map.insert(streamdeck::FIELD_CONTRACTS.into(), lock(&self.contracts).clone());
        map.insert(streamdeck::FIELD_CONTRACT_COUNT.into(), (*lock(&self.contract_count)).into());
        map.insert(streamdeck::FIELD_STATUS.into(), self.readiness(&snapshot).value());
        map.insert(streamdeck::FIELD_SHIP.into(), lock(&self.ship).clone());
        map.insert(streamdeck::FIELD_CONTRACT_REWARD.into(), lock(&self.reward).1.clone());
        map.insert(streamdeck::FIELD_WEAPONS.into(), lock(&self.weapons).clone());
        map.insert(streamdeck::FIELD_SHIP_WEAPONS.into(), lock(&self.ship_weapons).1.clone());
        map.insert(streamdeck::FIELD_NUMBERS.into(), lock(&self.numbers).clone());
        let class = telemetry.get("schiff_klasse").and_then(|v| v["wert"].as_str()).map(String::from);
        map.insert(streamdeck::FIELD_TELEMETRY.into(), telemetry);
        map.insert(streamdeck::FIELD_SHIELD.into(), streamdeck::shield_value(class.and_then(|c| self.shield_of(&c))));
        map
    }

    fn command(&self, command: &Command) -> Result<(), Refused> {
        // A key of the deck pressed: an order or a game action going down. What the plugin tells about itself (the
        // actions in use, a hint, its version), the release of a game action and a refused order are no press.
        let press = match command {
            Command::GameAction { phase, .. } => *phase == Phase::Down,
            Command::GameActionsInUse(_)
            | Command::DeviceHint(_)
            | Command::PluginVersion(_)
            | Command::NumbersInUse(_)
            | Command::Devices(_)
            | Command::OfferProfile(_)
            | Command::ProfileAsked(_) => false,
            _ => true,
        };
        let done = match command {
            Command::Overlay => self.send(|s| &s.overlay),
            Command::RefineryScan => self.send(|s| &s.refinery),
            Command::Picture => self.send(|s| &s.picture),
            Command::Search => self.send(|s| &s.search),
            Command::MiningScanner => self.send(|s| &s.mining_scanner),
            Command::ClickThrough => self.order(Order::ClickThrough),
            Command::Sounds => self.order(Order::Sounds),
            Command::AutoPage => self.order(Order::AutoPage),
            Command::StickyNotes => self.order(Order::StickyNotes),
            Command::Blueprint => self.send(|s| &s.blueprint),
            Command::Stock => self.send(|s| &s.stock),
            Command::UnitStock => self.send(|s| &s.unit_stock),
            Command::Main => self.order(Order::Main),
            Command::Page(page) => self.order(Order::Page(page.clone())),
            Command::GameAction { action, phase } => self.game_action(action, *phase),
            Command::GameActionsInUse(names) => {
                *lock(&self.in_use) = names.clone();
                (self.wake)();
                Ok(())
            }
            Command::NumbersInUse(used) => {
                self.numbers_used.store(*used, std::sync::atomic::Ordering::Relaxed);
                (self.wake)();
                Ok(())
            }
            Command::Devices(devices) => {
                *lock(&self.devices) = devices.clone();
                (self.wake)();
                Ok(())
            }
            Command::OfferProfile(device) => {
                let mut wish = lock(&self.profile_wish);
                let nr = wish.as_ref().map_or(1, |(nr, _)| nr + 1);
                *wish = Some((nr, device.clone()));
                drop(wish);
                (self.wake)();
                Ok(())
            }
            Command::ProfileAsked(device) => {
                let base = lock(&self.devices).iter().find(|d| d.id == *device).and_then(streamdeck::DeckDevice::base);
                if let Some(base) = base
                    && self.paths.host.copy.is_none()
                {
                    let now = versekit_core::contested::now() as u64;
                    streamdeck::note_profile_ask(&self.paths, base, streamdeck::BY_PLUGIN, now);
                    (self.wake)();
                }
                Ok(())
            }
            Command::DeviceHint(hint) => {
                *lock(&self.hint) = hint.clone();
                (self.wake)();
                Ok(())
            }
            Command::PluginVersion(version) => {
                *lock(&self.plugin_version) = Some(version.clone());
                versekit_core::usage::note_plugin_version(version);
                (self.wake)();
                self.offer_newer_plugin(version, Self::shipped_plugin())
            }
            Command::BindingsFolder => match self.bindings_folder() {
                Some(folder) => self.order(Order::Folder(folder)),
                None => Err(Refused { status: 404, code: "kein_ordner" }),
            },
        };
        if press && done.is_ok() {
            versekit_core::usage::count_event("streamdeck_taste");
        }
        done
    }

    fn report(&self) -> Map<String, Value> {
        let mut map = Map::new();
        map.insert("geraet_ohne_profil".into(), json!(*lock(&self.hint)));
        // What the game triggers itself needs no key: the page of missing keys does not list it.
        let direct = self.actions.direct_names();
        let need_keys: Vec<String> = lock(&self.in_use)
            .iter()
            .filter(|name| !direct.iter().any(|d| d == name.rsplit('.').next().unwrap_or(name)))
            .cloned()
            .collect();
        map.insert("spielaktionen".into(), json!(need_keys));
        let devices: Vec<Value> = lock(&self.devices).iter().map(streamdeck::DeckDevice::to_json).collect();
        map.insert("geraete".into(), json!(devices));
        map.insert("plugin_version".into(), json!(*lock(&self.plugin_version)));
        map
    }

    fn stock(&self) -> Value {
        streamdeck::stock_value(&self.paths)
    }

    fn bindings(&self) -> Value {
        self.refresh_bindings();
        let store = lock(&self.bindings);
        let actions: Vec<Value> = store
            .list
            .iter()
            .map(|r| {
                let key = match &r.how {
                    How::Keyboard { input, .. } | How::NotSendable { input } => {
                        versekit_core::controls::input_readable(input, Some(versekit_core::joysticks::Kind::Keyboard))
                    }
                    _ => String::new(),
                };
                json!({
                    "id": r.action,
                    "name": store.names.get(&r.action).cloned().unwrap_or_else(|| r.action.clone()),
                    "gruppe": store.groups.get(&r.group).cloned().unwrap_or_default(),
                    "karte": r.group,
                    // A mouse button that stays: the deck says „Nur Maus“ instead of „Nicht sendbar“.
                    "art": if store.mouse_only.contains(&r.action) { "nur_maus" } else { r.how.word() },
                    "taste": key,
                    "unsicher": matches!(&r.how, How::Keyboard { input, .. } if versekit_core::streamdeck_fill::alt_gr(input)),
                    "quelle": if r.own { "eigene" } else { "standard" },
                    // What the plugin keeps to press the key itself while VerseKit does not run.
                    "eingabe": match &r.how { How::Keyboard { input, .. } => input.clone(), _ => String::new() },
                    "halten": store.timings.get(&r.action).copied().unwrap_or_default().word(),
                })
            })
            .collect();
        json!({"stand": short(&store.mark), "aktionen": actions, streamdeck::FIELD_SWITCHED_OFF: store.switched_off})
    }
}

/// The running interface.
pub struct Deck {
    pub server: Arc<Server>,
    pub host: Arc<DeckHost>,
    paths: Paths,
    pid: u32,
    /// Where a run on a copy of the data leaves its key file apart for the plugin ([`streamdeck::test_key_file`]);
    /// none on the real data.
    apart: Option<String>,
}

impl Deck {
    /// Starts the interface on a port the system hands out and writes the key file; a run on a copy of the data
    /// writes it into the copy and a second one where the plugin looks for a run on a copy.
    pub fn start(paths: &Paths, host: DeckHost) -> Option<Deck> {
        Deck::start_apart(paths, host, streamdeck::test_key_file())
    }

    /// [`Deck::start`] with the place for a copy's second key file given (none on the real data).
    pub fn start_apart(paths: &Paths, host: DeckHost, apart: Option<String>) -> Option<Deck> {
        let listener = streamdeck_server::bind().ok()?;
        let port = listener.local_addr().ok()?.port();
        let key = streamdeck::new_key()?;
        let server = Server::new(key.clone());
        let host = Arc::new(host);
        let pid = std::process::id();
        let own = Paths::new(paths.host.clone());
        let apart = apart.filter(|_| paths.host.copy.is_some());
        // A run on a copy writes inside the copy only; the folder of the second key file is the one place besides.
        if let Some(folder) = apart.as_deref().and_then(|file| std::path::Path::new(file).parent()) {
            versekit_core::writeguard::allow_also(&folder.to_string_lossy());
        }
        let file = KeyFile { port, key, pid };
        streamdeck::write_key_file(&own, &file).ok()?;
        if let Some(apart) = &apart {
            let _ = streamdeck::write_key_file_at(apart, &file);
        }
        let (s, h): (Arc<Server>, Arc<dyn Host>) = (server.clone(), host.clone());
        std::thread::Builder::new()
            .name("streamdeck".into())
            .spawn(move || streamdeck_server::serve(listener, s, h))
            .ok()?;
        let (s, h) = (server.clone(), host.clone());
        std::thread::Builder::new()
            .name("streamdeck-tasten".into())
            .spawn(move || {
                loop {
                    std::thread::sleep(versekit_core::streamdeck_keys::WATCH_EVERY);
                    h.keys.watch(h.sink.as_ref(), s.last_contact(), h.sink.now());
                }
            })
            .ok()?;
        Some(Deck { server, host, paths: own, pid, apart })
    }

    /// Switches the interface on (with a new key) or off (key file gone, held keys let go).
    pub fn set_on(&self, on: bool) {
        if on && !self.server.enabled() {
            if let Some(key) = streamdeck::new_key() {
                self.server.set_secret(key.clone());
                let file = KeyFile { port: self.server.port(), key, pid: self.pid };
                let _ = streamdeck::write_key_file(&self.paths, &file);
                if let Some(apart) = &self.apart {
                    let _ = streamdeck::write_key_file_at(apart, &file);
                }
            }
        } else if !on {
            streamdeck::remove_key_file(&self.paths, self.pid);
            if let Some(apart) = &self.apart {
                streamdeck::remove_key_file_at(apart, self.pid);
            }
            self.host.keys.release_all(self.host.sink.as_ref());
        }
        self.server.set_enabled(on);
    }

    /// The end of the program: keys let go, key file gone.
    pub fn stop(&self) {
        self.set_on(false);
    }
}

/// The host with the system's keys, for the real program.
pub fn system_host(
    host: SystemHost,
    snapshot: Arc<Mutex<Snapshot>>,
    senders: Senders,
    orders: Sender<Order>,
    wake: Arc<dyn Fn() + Send + Sync>,
) -> DeckHost {
    DeckHost::new(Paths::new(host), snapshot, senders, orders, wake, Box::new(SystemKeys))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use versekit_core::key_send::{KeyEvent, SendError};

    struct Fake {
        sent: Mutex<Vec<KeyEvent>>,
        /// The moment the keys are timed by, where a test sets it.
        clock: Mutex<Option<Instant>>,
    }

    struct Shared(Arc<Fake>);

    impl KeySink for Shared {
        fn game_in_front(&self) -> bool {
            true
        }
        fn send(&self, events: &[KeyEvent]) -> Result<(), SendError> {
            self.0.sent.lock().unwrap().extend_from_slice(events);
            Ok(())
        }
        fn now(&self) -> Instant {
            self.0.clock.lock().unwrap().unwrap_or_else(Instant::now)
        }
    }

    fn host() -> (DeckHost, mpsc::Receiver<()>, mpsc::Receiver<Order>, Arc<Fake>) {
        // A throwaway data folder for each host: the state reads the refinery jobs, the hangar and the emotes
        // switched off from there, and the tests run side by side.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let nr = NEXT.fetch_add(1, Ordering::SeqCst);
        let folder = std::env::temp_dir().join(format!("versekit-deckhost{nr}-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::create_dir_all(&folder);
        let home = folder.to_string_lossy().into_owned();
        let paths = Paths::new(
            SystemHost::new(
                versekit_core::pypath::Flavor::native(),
                &[(versekit_core::envvars::ENV_HOME, home.as_str())],
                &home,
            )
            .with_drives(&[]),
        );
        host_on(paths)
    }

    fn host_on(paths: Paths) -> (DeckHost, mpsc::Receiver<()>, mpsc::Receiver<Order>, Arc<Fake>) {
        let (tx, rx) = mpsc::channel();
        let senders = Senders {
            overlay: tx.clone(),
            refinery: tx.clone(),
            picture: tx.clone(),
            search: tx.clone(),
            blueprint: tx.clone(),
            stock: tx.clone(),
            unit_stock: tx.clone(),
            mining_scanner: tx,
        };
        let (orders_tx, orders_rx) = mpsc::channel();
        let fake = Arc::new(Fake { sent: Mutex::new(Vec::new()), clock: Mutex::new(None) });
        let host =
            DeckHost::new(paths, Arc::default(), senders, orders_tx, Arc::new(|| {}), Box::new(Shared(fake.clone())));
        (host, rx, orders_rx, fake)
    }

    /// The paths of a copy of the data in a throwaway folder, as `--daten` makes them, with the write lock of the
    /// thread as the overlay sets it (inside the copy only).
    fn copy_paths(name: &str) -> (Paths, std::path::PathBuf) {
        let root = versekit_core::testdir::fresh(name);
        std::fs::create_dir_all(root.join(versekit_core::paths::COPY_DATA_FOLDER)).expect("folder");
        let text = root.to_string_lossy().into_owned();
        let base = SystemHost::new(versekit_core::pypath::Flavor::native(), &[], &text).with_drives(&[]);
        versekit_core::writeguard::deny(true);
        versekit_core::writeguard::allow_under(Some(&text));
        (Paths::for_copy(base, &text).expect("a copy"), root)
    }

    #[test]
    fn a_run_on_a_copy_of_the_data_leaves_a_second_key_file_apart_that_goes_with_it_and_the_real_data_are_not_touched()
    {
        let (paths, root) = copy_paths("deck-kopie");
        let apart = versekit_core::streamdeck::test_key_file_in(&versekit_core::testdir::fresh("deck-apart"));
        let (host, ..) = host_on(Paths::new(paths.host.clone()));
        let deck = Deck::start_apart(&paths, host, Some(apart.clone())).expect("started");
        let own = streamdeck::read_key_file(&paths).expect("the file inside the copy");
        let second = streamdeck::read_key_file_at(&apart).expect("the file apart, where the plugin looks");
        assert_eq!((own.port, own.pid), (second.port, second.pid));
        assert_eq!(own.key, second.key);
        // Switched off it takes both away, switched on again both come back with a new key.
        deck.set_on(false);
        assert!(streamdeck::read_key_file(&paths).is_none() && streamdeck::read_key_file_at(&apart).is_none());
        // The server tells its port once its thread runs; a key file written before says port 0 and reads as none.
        let until = Instant::now() + Duration::from_secs(5);
        while deck.server.port() == 0 && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        deck.set_on(true);
        let again = streamdeck::read_key_file_at(&apart).expect("back");
        assert_ne!(again.key, own.key);
        assert_eq!(streamdeck::read_key_file(&paths).map(|k| k.key), Some(again.key));
        deck.stop();
        assert!(streamdeck::read_key_file_at(&apart).is_none());
        versekit_core::writeguard::deny(false);
        let _ = std::fs::remove_dir_all(root);
        let _ = std::fs::remove_dir_all(std::path::Path::new(&apart).ancestors().nth(2).expect("folder"));
    }

    #[test]
    fn a_run_on_the_real_data_leaves_no_second_key_file() {
        let (host, ..) = host();
        let place = versekit_core::testdir::fresh("deck-echt-apart");
        let apart = versekit_core::streamdeck::test_key_file_in(&place);
        let paths = Paths::new(host.paths.host.clone());
        let deck = Deck::start_apart(&paths, host, Some(apart.clone())).expect("started");
        assert!(streamdeck::read_key_file(&paths).is_some(), "the file of the real data");
        assert!(streamdeck::read_key_file_at(&apart).is_none(), "no second one: the real data need none");
        deck.stop();
        let _ = std::fs::remove_dir_all(place);
    }

    #[test]
    fn a_run_on_a_copy_of_the_data_installs_no_plugin() {
        let (paths, root) = copy_paths("deck-kopie-plugin");
        let (host, _, orders, _) = host_on(paths);
        let shipped = || Some(("C:/VerseKit/VerseKit.streamDeckPlugin".to_string(), "5.7.1.200".to_string()));
        host.offer_newer_plugin("5.7.0.100", shipped()).expect("quiet");
        assert!(orders.try_recv().is_err(), "an older plugin: the file is not opened from a copy");
        versekit_core::writeguard::deny(false);
        let _ = std::fs::remove_dir_all(root);
    }

    /// The key of the Stream Deck counts the refinery jobs as the lines of the overlay do: a job whose yield
    /// is booked already waits for nothing.
    #[test]
    fn the_refinery_key_counts_the_jobs_the_overlay_lists() {
        let root = versekit_core::testdir::fresh("deck-raffinerie");
        let home = root.to_string_lossy().into_owned();
        let paths = Paths::new(
            SystemHost::new(
                versekit_core::pypath::Flavor::native(),
                &[(versekit_core::envvars::ENV_HOME, home.as_str())],
                &home,
            )
            .with_drives(&[]),
        );
        let now = versekit_core::contested::now();
        let job = |name: &str, ends: f64, more: &str| {
            let text = format!(r#"{{"materials": ["{name}"], "total": "1", "ends": {ends}{more}}}"#);
            match versekit_core::jsonio::loads(&text).expect("json") {
                versekit_core::jsonio::Value::Object(map) => map,
                _ => panic!("object"),
            }
        };
        let jobs = vec![
            job("Gold", now + 3600.0, ""),
            job("Iron", now - 60.0, ""),
            job("Quartz", now - 120.0, r#", "abgeholt": 5.0"#),
        ];
        assert!(versekit_core::refinery_jobs::update(&paths, |kept| {
            *kept = jobs;
            true
        }));
        let lines = versekit_core::overview::refinery_lines(&versekit_core::refinery_jobs::load(&paths), now);
        let done = lines.iter().filter(|(_, done)| *done).count();
        let (host, ..) = host_on(paths);
        let key = host.refinery();
        assert_eq!((key["anzahl"].as_u64(), key["fertig"].as_u64()), (Some(lines.len() as u64), Some(done as u64)));
        assert_eq!((lines.len(), done), (2, 1));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_hotkey_command_takes_the_channel_of_its_hotkey_and_a_page_becomes_an_order() {
        let (host, presses, orders, _) = host();
        host.command(&Command::Overlay).expect("sent");
        assert!(presses.try_recv().is_ok());
        host.command(&Command::MiningScanner).expect("sent");
        assert!(presses.try_recv().is_ok(), "the mining scanner takes the channel of its hotkey");
        let state = host.state();
        assert_eq!(state["mining_scanner"]["an"], false, "its state goes to the plugin");
        host.command(&Command::Page("hf_bank".into())).expect("sent");
        host.command(&Command::Main).expect("sent");
        assert_eq!(orders.try_iter().collect::<Vec<_>>(), vec![Order::Page("hf_bank".into()), Order::Main]);
    }

    #[test]
    fn click_through_and_sounds_go_to_the_overlay_and_their_state_to_the_plugin() {
        let (host, presses, orders, _) = host();
        host.command(&Command::ClickThrough).expect("sent");
        host.command(&Command::Sounds).expect("sent");
        host.command(&Command::AutoPage).expect("sent");
        assert_eq!(orders.try_iter().collect::<Vec<_>>(), vec![Order::ClickThrough, Order::Sounds, Order::AutoPage]);
        assert!(presses.try_recv().is_err(), "no hotkey channel");
        *lock(&host.snapshot) = Snapshot { click_through: true, sounds: false, auto_page: true, ..Snapshot::default() };
        let state = host.state();
        assert_eq!((state["durchklick"]["an"].as_bool(), state["toene"]["an"].as_bool()), (Some(true), Some(false)));
        assert_eq!(state["seite_auto"]["an"].as_bool(), Some(true));
    }

    /// The memos over the game are an order of the overlay (no hotkey channel: the overlay shows and hides its own windows),
    /// and their state goes to the plugin.
    #[test]
    fn the_sticky_notes_go_to_the_overlay_and_their_state_to_the_plugin() {
        let (host, presses, orders, _) = host();
        assert_eq!(host.state()["haftzettel"]["an"].as_bool(), Some(false), "off until the overlay says otherwise");
        host.command(&Command::StickyNotes).expect("sent");
        assert_eq!(orders.try_iter().collect::<Vec<_>>(), vec![Order::StickyNotes]);
        assert!(presses.try_recv().is_err(), "no hotkey channel");
        *lock(&host.snapshot) = Snapshot { sticky_notes: true, ..Snapshot::default() };
        assert_eq!(host.state()["haftzettel"]["an"].as_bool(), Some(true));
    }

    #[test]
    fn an_older_plugin_gets_the_newer_file_opened_once_per_version() {
        let (mut host, _, orders, _) = host();
        host.app_run = || streamdeck::AppRun::Since(0);
        let shipped = || Some(("C:/VerseKit/VerseKit.streamDeckPlugin".to_string(), "5.7.1.200".to_string()));
        // The same or a newer plugin: nothing.
        host.offer_newer_plugin("5.7.1.200", shipped()).expect("same");
        host.offer_newer_plugin("5.7.2.1", shipped()).expect("newer");
        assert!(orders.try_recv().is_err());
        // An older one: the file once.
        host.offer_newer_plugin("5.7.0.100", shipped()).expect("older");
        assert_eq!(
            orders.try_iter().collect::<Vec<_>>(),
            vec![Order::PluginFile("C:/VerseKit/VerseKit.streamDeckPlugin".into())]
        );
        // Declined in the Stream Deck program, the plugin starts again and tells the old version: not again.
        host.offer_newer_plugin("5.7.0.100", shipped()).expect("again");
        assert!(orders.try_recv().is_err(), "once per version VerseKit brings");
        // The next update of VerseKit brings a newer plugin while that question may be open: no second one.
        let newer = || Some(("C:/VerseKit/VerseKit.streamDeckPlugin".to_string(), "5.7.2.300".to_string()));
        host.offer_newer_plugin("5.7.0.100", newer()).expect("open");
        assert!(orders.try_recv().is_err(), "the open question takes the newer file");
        // The Stream Deck program started anew: the question is gone, once more.
        host.app_run = || streamdeck::AppRun::Since(u64::MAX);
        host.offer_newer_plugin(
            "5.7.0.100",
            Some(("C:/VerseKit/VerseKit.streamDeckPlugin".into(), "5.7.2.300".into())),
        )
        .expect("next");
        assert_eq!(orders.try_iter().count(), 1);
        // Without a plugin file beside VerseKit: nothing.
        host.offer_newer_plugin("5.7.0.100", None).expect("none");
        assert!(orders.try_recv().is_err());
    }

    #[test]
    fn the_choice_to_show_the_keys_on_all_keys_reaches_the_plugin() {
        let (host, _, _, _) = host();
        let shown = || host.state()[streamdeck::FIELD_KEYS_SHOWN].clone();
        assert_eq!(shown(), json!(false), "off unless the player switches it on");
        host.paths.set_setting(streamdeck::SETTING_KEYS_SHOWN, versekit_core::jsonio::Value::Bool(true));
        assert_eq!(shown(), json!(true));
        host.paths.set_setting(streamdeck::SETTING_KEYS_SHOWN, versekit_core::jsonio::Value::Bool(false));
        assert_eq!(shown(), json!(false));
    }

    #[test]
    fn a_profile_opened_by_versekit_reaches_the_plugin_and_one_the_plugin_asked_is_kept() {
        let (mut host, _, _, _) = host();
        host.app_run = || streamdeck::AppRun::Since(0);
        let now = versekit_core::contested::now() as u64;
        streamdeck::note_profile_ask(&host.paths, "VerseKit-StreamDeck-Mobile", streamdeck::BY_VERSEKIT, now);
        let deck = |id: &str, kind: u64, size| streamdeck::DeckDevice {
            id: id.into(),
            name: "Deck".into(),
            kind: Some(kind),
            size,
        };
        host.command(&Command::Devices(vec![deck("A1", 13, None), deck("V", 11, Some((3, 4)))])).expect("told");
        assert_eq!(host.report()["geraete"][1]["spalten"], 3, "the page learns the size");
        // The question on a deck whose size the player sets is kept for the profile of that size.
        host.command(&Command::ProfileAsked("V".into())).expect("kept");
        let kept = streamdeck::open_profile_asks(&host.paths, streamdeck::AppRun::Since(0), now);
        assert!(kept.iter().any(|a| a.base == "VerseKit-StreamDeck-Virtual3x4"), "{kept:?}");
        host.command(&Command::ProfileAsked("A1".into())).expect("kept");
        assert_eq!(host.state()[streamdeck::FIELD_PROFILE_ASKED], json!(["VerseKit-StreamDeck-Mobile"]));
        let kept = streamdeck::open_profile_asks(&host.paths, streamdeck::AppRun::Since(0), now);
        assert!(kept.iter().any(|a| a.base == "VerseKit-StreamDeck-PlusXL" && a.by == streamdeck::BY_PLUGIN));
        host.app_run = || streamdeck::AppRun::Off;
        assert_eq!(host.state()[streamdeck::FIELD_PROFILE_ASKED], json!([]), "the program is closed");
    }

    #[test]
    fn the_version_the_plugin_tells_reaches_the_page() {
        let (host, _, _, _) = host();
        host.command(&Command::PluginVersion("5.7.0.100".into())).expect("told");
        assert_eq!(host.report()["plugin_version"], "5.7.0.100");
    }

    #[test]
    fn the_bindings_folder_is_the_one_of_the_actionmaps_file_or_refused_without_one() {
        let (host, presses, orders, _) = host();
        let wanted = versekit_core::joysticks::actionmaps_path(&host.paths, None)
            .and_then(|file| std::path::Path::new(&file).parent().map(|p| p.to_string_lossy().into_owned()));
        match host.command(&Command::BindingsFolder) {
            Ok(()) => {
                let sent: Vec<Order> = orders.try_iter().collect();
                assert_eq!(sent, vec![Order::Folder(wanted.expect("a game on this machine"))]);
            }
            Err(refused) => {
                assert_eq!((refused.status, refused.code), (404, "kein_ordner"));
                assert!(wanted.is_none(), "a folder is there but was refused");
                assert!(orders.try_recv().is_err(), "nothing opened");
            }
        }
        assert!(presses.try_recv().is_err(), "no hotkey channel");
    }

    #[test]
    fn a_game_action_is_pressed_only_with_its_keyboard_binding() {
        let (host, _, _, fake) = host();
        *lock(&host.bindings) = Bindings {
            mark: "m".into(),
            list: vec![
                Resolved {
                    action: "v_toggle_missile_mode".into(),
                    group: "g".into(),
                    how: How::Keyboard {
                        input: "ralt+y".into(),
                        keys: versekit_core::game_keys::parse("ralt+y").expect("keys"),
                    },
                    own: false,
                    deleted: false,
                },
                Resolved {
                    action: "v_mouse".into(),
                    group: "g".into(),
                    how: How::MouseOnly,
                    own: false,
                    deleted: false,
                },
            ],
            ..Bindings::default()
        };
        if host.blocked().is_some() {
            // A test run with administrator rights cannot check the pressing; the refusal is the right answer then.
            let refused =
                host.command(&Command::GameAction { action: "v_toggle_missile_mode".into(), phase: Phase::Down });
            assert!(refused.is_err());
            return;
        }
        host.command(&Command::GameAction { action: "v_toggle_missile_mode".into(), phase: Phase::Down })
            .expect("down");
        host.command(&Command::GameAction { action: "v_toggle_missile_mode".into(), phase: Phase::Up }).expect("up");
        assert_eq!(fake.sent.lock().unwrap().len(), 4);
        let mouse = host.command(&Command::GameAction { action: "v_mouse".into(), phase: Phase::Down });
        assert_eq!(mouse, Err(Refused { status: 409, code: "nicht_sendbar" }));
        let unknown = host.command(&Command::GameAction { action: "v_nix".into(), phase: Phase::Down });
        assert_eq!(unknown, Err(Refused { status: 400, code: "aktion" }));
        assert_eq!(fake.sent.lock().unwrap().len(), 4, "nothing more sent");
    }

    /// A telemetry server of the game on this computer: it lists `listed` and answers each trigger as `reply` says
    /// (`Ok(status)`: a message with that status of the game; `Err(code)`: an error of gRPC with that number, no
    /// message). It keeps every request it took.
    fn game_server(
        listed: &'static [&'static str],
        reply: Result<i64, u32>,
    ) -> (std::net::SocketAddr, Arc<Mutex<Vec<Vec<u8>>>>) {
        use std::io::{Read, Write};
        use versekit_core::telemetry::{http2, wire::Writer};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address");
        let came = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&came);
        std::thread::spawn(move || {
            for peer in listener.incoming() {
                let Ok(mut peer) = peer else { continue };
                let _ = peer.set_read_timeout(Some(Duration::from_millis(150)));
                let mut request = Vec::new();
                let mut chunk = [0u8; 4096];
                loop {
                    match peer.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(n) => request.extend_from_slice(&chunk[..n]),
                        Err(_) if !request.is_empty() => break,
                        Err(_) => {}
                    }
                }
                let has = |needle: &[u8]| request.windows(needle.len()).any(|w| w == needle);
                let message = if has(http2::LIST_PATH.as_bytes()) {
                    Some(
                        listed.iter().fold(Writer::new(), |w, name| w.message(1, Writer::new().text(1, name))).finish(),
                    )
                } else {
                    reply.ok().map(|status| Writer::new().int(1, status).finish())
                };
                let wrong = !has(b"Bearer open-sesame");
                kept.lock().unwrap().push(request);
                let mut answer = http2::frame(4, 0, 0, &[]);
                match (message, reply) {
                    (_, _) if wrong => {
                        // No passphrase, no answer: the status of a call without credentials.
                        let mut block = vec![0x88, 0x00, 11];
                        block.extend_from_slice(b"grpc-status\x0216");
                        answer.extend(http2::frame(1, 0x5, 1, &block));
                    }
                    (Some(message), _) => {
                        let mut data = vec![0u8];
                        data.extend_from_slice(&(message.len() as u32).to_be_bytes());
                        data.extend_from_slice(&message);
                        answer.extend(http2::frame(1, 0x4, 1, &[0x88]));
                        answer.extend(http2::frame(0, 0, 1, &data));
                        answer.extend(http2::frame(1, 0x5, 1, &[0x88]));
                    }
                    (None, code) => {
                        let digits = code.err().unwrap_or(0).to_string();
                        let mut block = vec![0x88, 0x00, 11];
                        block.extend_from_slice(b"grpc-status");
                        block.push(digits.len() as u8);
                        block.extend_from_slice(digits.as_bytes());
                        answer.extend(http2::frame(1, 0x5, 1, &block));
                    }
                }
                let _ = peer.write_all(&answer);
                let _ = std::io::copy(&mut peer, &mut std::io::sink());
            }
        });
        (address, came)
    }

    /// The passphrase the test server of the game wants.
    fn game_key(with_passphrase: bool) -> versekit_core::telemetry::passphrase::Offer {
        let passphrase =
            with_passphrase.then(|| versekit_core::telemetry::passphrase::Passphrase::new("open-sesame").expect("ok"));
        versekit_core::telemetry::passphrase::Offer { passphrase, ..Default::default() }
    }

    /// The host with the actions of a game server at `address`, once its list came (or, for a game that lists
    /// nothing, once the look was made).
    fn host_with_game(address: std::net::SocketAddr, with_passphrase: bool) -> (DeckHost, Arc<Fake>) {
        let (mut host, _, _, fake) = host();
        host.actions = Probe::at(address, move || game_key(with_passphrase), || true);
        let until = Instant::now() + Duration::from_secs(10);
        while host.actions.listing() == versekit_core::telemetry::action::Listing::NoServer && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        (host, fake)
    }

    fn triggers(came: &Arc<Mutex<Vec<Vec<u8>>>>) -> usize {
        came.lock().unwrap().iter().filter(|r| r.windows(17).any(|w| w == b"TriggerGameAction")).count()
    }

    #[test]
    fn an_action_the_game_takes_goes_through_the_telemetry_with_the_passphrase_and_presses_no_key() {
        let (address, came) = game_server(&["v_lights", "v_eject", "v_fire_weapon_group_1", "visor_wipe"], Ok(1));
        let (host, fake) = host_with_game(address, true);
        // What the plugin learns: the actions of the plugin of the game maker and those the game lists, never a kind
        // of firing.
        let state = host.state();
        let via: Vec<&str> =
            state["spielaktion"]["ueber_spiel"].as_array().expect("list").iter().filter_map(|v| v.as_str()).collect();
        for name in ["v_lights", "v_eject", "visor_wipe", "v_weapon_staggered_fire_toggle", "toggleEquipHelmet"] {
            assert!(via.contains(&name), "{name}");
        }
        assert!(!via.contains(&"v_fire_weapon_group_1"));
        host.command(&Command::GameAction { action: "v_lights".into(), phase: Phase::Down }).expect("down");
        host.command(&Command::GameAction { action: "v_lights".into(), phase: Phase::Up }).expect("up");
        assert!(fake.sent.lock().unwrap().is_empty(), "no key pressed");
        assert_eq!(triggers(&came), 1);
        let all = came.lock().unwrap();
        let mut sent = all.iter().filter(|r| r.windows(17).any(|w| w == b"TriggerGameAction")).peekable();
        assert!(sent.peek().is_some());
        assert!(sent.all(|r| r.windows(18).any(|w| w == b"Bearer open-sesame")), "the trigger carries the passphrase");
        drop(all);
        // Ejecting goes the same way (the plugin sends it only after the hold), also with the map in front.
        host.command(&Command::GameAction { action: "seat_general.v_eject".into(), phase: Phase::Down }).expect("down");
        host.command(&Command::GameAction { action: "seat_general.v_eject".into(), phase: Phase::Up }).expect("up");
        assert_eq!(triggers(&came), 2, "one trigger for v_eject");
        assert!(came.lock().unwrap().iter().any(|r| r.windows(7).any(|w| w == b"v_eject")));
        assert!(fake.sent.lock().unwrap().is_empty(), "still no key pressed");
        // Firing is never triggered, whatever the game lists; the key path answers (no binding: refused).
        let _ = host.command(&Command::GameAction { action: "v_fire_weapon_group_1".into(), phase: Phase::Down });
        let _ = host.command(&Command::GameAction { action: "v_fire_weapon_group_1".into(), phase: Phase::Up });
        assert_eq!(triggers(&came), 2, "no trigger for firing");
    }

    #[test]
    fn nothing_is_triggered_without_a_press_not_by_looking_not_by_the_state_not_by_letting_go() {
        let (address, came) = game_server(&["v_lights", "v_atc_request"], Ok(1));
        let (host, _) = host_with_game(address, true);
        for _ in 0..20 {
            let _ = host.state();
            let _ = host.actions.listing();
            let _ = host.actions.takes(GameAction::Lights);
            std::thread::sleep(Duration::from_millis(10));
        }
        // Letting go of a key that was never pressed, and the other commands, trigger nothing either.
        let _ = host.command(&Command::GameAction { action: "v_lights".into(), phase: Phase::Up });
        assert_eq!(triggers(&came), 0, "no trigger without a press");
        host.command(&Command::GameAction { action: "v_lights".into(), phase: Phase::Down }).expect("down");
        host.command(&Command::GameAction { action: "v_lights".into(), phase: Phase::Up }).expect("up");
        assert_eq!(triggers(&came), 1, "one press, one trigger");
    }

    #[test]
    fn every_answer_of_the_game_to_a_press_is_told_and_no_key_follows() {
        let binding = || Bindings {
            mark: "m".into(),
            list: vec![Resolved {
                action: "v_lights".into(),
                group: "g".into(),
                how: How::Keyboard { input: "l".into(), keys: versekit_core::game_keys::parse("l").expect("keys") },
                own: false,
                deleted: false,
            }],
            ..Bindings::default()
        };
        // The game took the call and said why not: refused with its words, no key.
        for (status, code) in [
            (3, "tm_akt_karte"),
            (4, "tm_akt_zu_schnell"),
            (5, "tm_akt_fehlgeschlagen"),
            (6, "tm_akt_halten"),
            (7, "tm_akt_gefiltert"),
        ] {
            let (address, _) = game_server(&["v_lights"], Ok(status));
            let (host, fake) = host_with_game(address, true);
            *lock(&host.bindings) = binding();
            let refused = host.command(&Command::GameAction { action: "v_lights".into(), phase: Phase::Down });
            assert_eq!(refused, Err(Refused { status: 409, code }), "{status}");
            assert!(fake.sent.lock().unwrap().is_empty(), "{status}: no key");
        }
        // A listed action never presses its key, also when the call fails: a key could switch a second time.
        for (reply, with_passphrase) in [(Err(12), true), (Err(7), true), (Err(0), true)] {
            let (address, _) = game_server(&["v_lights"], reply);
            let (host, fake) = host_with_game(address, with_passphrase);
            *lock(&host.bindings) = binding();
            let refused = host.command(&Command::GameAction { action: "v_lights".into(), phase: Phase::Down });
            assert!(
                matches!(refused, Err(Refused { code, .. }) if code.starts_with("tm_akt_")),
                "{reply:?} {refused:?}"
            );
            assert!(fake.sent.lock().unwrap().is_empty(), "{reply:?}: no key");
        }
    }

    fn bound(actions: &[&str]) -> Bindings {
        let list = actions
            .iter()
            .map(|action| Resolved {
                action: (*action).into(),
                group: "g".into(),
                how: How::Keyboard { input: "l".into(), keys: versekit_core::game_keys::parse("l").expect("keys") },
                own: false,
                deleted: false,
            })
            .collect();
        Bindings { mark: "m".into(), list, ..Bindings::default() }
    }

    #[test]
    fn a_listed_action_never_reaches_the_keys_also_without_the_game() {
        // No telemetry at all: the usual list decides, and the key of a listed action stays untouched.
        let (host, _, _, fake) = host();
        *lock(&host.bindings) = bound(&["v_lights", "v_toggle_missile_mode", "foip_pushtotalk"]);
        let refused = host.command(&Command::GameAction { action: "v_lights".into(), phase: Phase::Down });
        assert_eq!(refused, Err(Refused { status: 409, code: "tm_akt_aus" }));
        host.command(&Command::GameAction { action: "v_lights".into(), phase: Phase::Up }).expect("up");
        assert!(fake.sent.lock().unwrap().is_empty(), "listed: no key");
        if host.blocked().is_some() {
            return;
        }
        // Not listed, and what has to be held: the key, down and up.
        for action in ["v_toggle_missile_mode", "foip_pushtotalk"] {
            fake.sent.lock().unwrap().clear();
            host.command(&Command::GameAction { action: action.into(), phase: Phase::Down }).expect("down");
            host.command(&Command::GameAction { action: action.into(), phase: Phase::Up }).expect("up");
            assert_eq!(fake.sent.lock().unwrap().len(), 2, "{action}");
        }
    }

    #[test]
    fn what_the_running_game_does_not_list_keeps_its_key() {
        let (address, came) = game_server(&["v_eject"], Ok(1));
        let (host, fake) = host_with_game(address, true);
        *lock(&host.bindings) = bound(&["v_lights", "v_toggle_missile_mode"]);
        // An action of the plugin of the game maker goes over the game also where the list leaves it out.
        host.command(&Command::GameAction { action: "v_lights".into(), phase: Phase::Down }).expect("down");
        host.command(&Command::GameAction { action: "v_lights".into(), phase: Phase::Up }).expect("up");
        assert_eq!((fake.sent.lock().unwrap().len(), triggers(&came)), (0, 1));
        if host.blocked().is_some() {
            return;
        }
        host.command(&Command::GameAction { action: "v_toggle_missile_mode".into(), phase: Phase::Down })
            .expect("down");
        host.command(&Command::GameAction { action: "v_toggle_missile_mode".into(), phase: Phase::Up }).expect("up");
        assert_eq!((fake.sent.lock().unwrap().len(), triggers(&came)), (2, 1));
    }

    #[test]
    fn a_held_action_goes_to_the_game_once_when_the_key_comes_up_with_the_time_it_was_held() {
        let (address, came) = game_server(&["v_scanning_trigger_scan"], Ok(1));
        let (host, fake) = host_with_game(address, true);
        let scan = "v_scanning_trigger_scan";
        host.command(&Command::GameAction { action: scan.into(), phase: Phase::Down }).expect("down");
        assert_eq!(triggers(&came), 0, "nothing while the key is down");
        std::thread::sleep(Duration::from_millis(120));
        host.command(&Command::GameAction { action: scan.into(), phase: Phase::Up }).expect("up");
        assert_eq!(triggers(&came), 1);
        host.command(&Command::GameAction { action: scan.into(), phase: Phase::Up }).expect("up");
        assert_eq!(triggers(&came), 1, "one press, one trigger");
        // `hold_ms` is field 2 (a varint) behind the name.
        let mut name = vec![0x0a, scan.len() as u8];
        name.extend_from_slice(scan.as_bytes());
        name.push(0x10);
        assert!(came.lock().unwrap().iter().any(|r| r.windows(name.len()).any(|w| w == name)), "with a hold");
        assert!(fake.sent.lock().unwrap().is_empty(), "no key pressed");
    }

    #[test]
    fn a_game_asked_without_its_passphrase_refuses_and_presses_no_key() {
        let (address, _) = game_server(&["v_lights"], Ok(1));
        let (host, fake) = host_with_game(address, false);
        *lock(&host.bindings) = bound(&["v_lights"]);
        assert!(!host.actions.takes(GameAction::Lights), "refused without the passphrase");
        assert!(host.command(&Command::GameAction { action: "v_lights".into(), phase: Phase::Down }).is_err());
        assert!(fake.sent.lock().unwrap().is_empty());
    }

    #[test]
    fn the_weapons_of_the_ship_reach_the_plugin_by_the_names_of_the_game() {
        let (host, _, _, _) = host();
        let file = host.paths.app_file(stats_report::NAME_FILE);
        std::fs::create_dir_all(std::path::Path::new(&file).parent().expect("folder")).expect("folder");
        std::fs::write(&file, r#"{"item_NameKLWE_LaserRepeater_S3": "CF-337 Panther"}"#).expect("names");
        let classes = ["KLWE_LaserRepeater_S3", "KLWE_LaserRepeater_S3", "Nobody_Knows"].map(String::from);
        host.set_ship_weapons(&classes);
        let state = streamdeck::State { rev: 0, fields: host.state() };
        assert_eq!(streamdeck::ship_weapons_of(&state), ["CF-337 Panther", "CF-337 Panther"], "no name, no weapon");
        // Names that are not there yet (first start, the game texts are read again) are looked up again later.
        let late = [String::from("Late_Gun")];
        std::fs::write(&file, "{}").expect("no names");
        host.set_ship_weapons(&late);
        std::fs::write(&file, r#"{"item_NameLate_Gun": "Late Gun"}"#).expect("names");
        lock(&host.ship_weapons).2 = Instant::now().checked_sub(NAMES_RETRY);
        host.set_ship_weapons(&late);
        let state = streamdeck::State { rev: 0, fields: host.state() };
        assert_eq!(streamdeck::ship_weapons_of(&state), ["Late Gun"]);
        host.set_ship_weapons(&[]);
        let state = streamdeck::State { rev: 0, fields: host.state() };
        assert!(streamdeck::ship_weapons_of(&state).is_empty());
    }

    #[test]
    fn the_switch_at_the_game_start_is_on_unless_the_player_switched_it_off() {
        let (host, ..) = host();
        let told = || host.state()[streamdeck::FIELD_AUTO_PROFILE].clone();
        assert_eq!(told(), json!(true), "on before the player touched it");
        host.paths.set_setting(streamdeck::SETTING_AUTO_PROFILE, versekit_core::jsonio::Value::Bool(false));
        assert_eq!(told(), json!(false));
        host.paths.set_setting(streamdeck::SETTING_AUTO_PROFILE, versekit_core::jsonio::Value::Bool(true));
        assert_eq!(told(), json!(true));
    }

    #[test]
    fn the_reward_of_the_contract_in_view_reaches_the_plugin() {
        let (mut host, woken, _, _) = host();
        // A data folder of its own and a game folder that is not there: the game installed on this computer is not read.
        let folder = std::env::temp_dir().join(format!("versekit-deckreward-{}", versekit_core::testdir::run_tag()));
        let (home, game) =
            (folder.to_string_lossy().into_owned(), folder.join("no-game").to_string_lossy().into_owned());
        host.paths = Paths::new(
            SystemHost::new(
                versekit_core::pypath::Flavor::native(),
                &[
                    (versekit_core::envvars::ENV_HOME, home.as_str()),
                    (versekit_core::paths::ENV_INSTALL_DIR, game.as_str()),
                ],
                &home,
            )
            .with_drives(&[]),
        );
        let catalog = std::path::PathBuf::from(versekit_core::catalog_cache::current_file(&host.paths));
        std::fs::create_dir_all(catalog.parent().expect("folder")).expect("folder");
        std::fs::write(
            &catalog,
            r#"{"bauplaene": {
                "a": {"n": "A", "q": [{"auftrag": "Deck Test One", "uec": 12000}, {"auftrag": "Deck Test Two", "uec": 12000}]},
                "b": {"n": "B", "q": [{"auftrag": "Deck Test Two", "uec": 15000}]}}}"#,
        )
        .expect("catalog");
        let shown = |title: &str, wanted: Option<&str>| {
            host.set_telemetry(json!({"auftrag": {"text": title, "wert": title}}), Value::Null);
            let deadline = Instant::now() + Duration::from_secs(20);
            loop {
                let state = streamdeck::State { rev: 0, fields: host.state() };
                let found = streamdeck::contract_reward_text(&state, versekit_core::language::Lang::De);
                if found.as_deref() == wanted {
                    break;
                }
                assert!(Instant::now() < deadline, "{title}: {found:?} instead of {wanted:?}");
                let _ = woken.recv_timeout(Duration::from_millis(50));
            }
        };
        shown("Deck Test One", Some("12.000 aUEC"));
        shown("Deck Test Two", Some("ca. 12.000 aUEC"));
        shown("Deck Test Unknown", None);
    }

    #[test]
    fn the_balance_of_the_game_reaches_the_plugin_whenever_the_telemetry_comes() {
        let (host, _, _, _) = host();
        let balance = |host: &DeckHost| {
            let state = streamdeck::State { rev: 0, fields: host.state() };
            streamdeck::telemetry_of(&state, "konto").map(|(short, _)| short)
        };
        assert_eq!(balance(&host), None, "no telemetry yet: no balance, nothing made up");
        // The telemetry comes later than the plugin (the game started after the deck): the plugin sees it on the next
        // look.
        let now = Instant::now();
        let mut game = versekit_core::telemetry::State::default();
        for message in versekit_core::telemetry::sample::flying() {
            assert!(game.take(&message, now));
        }
        let limits = versekit_core::telemetry::warnings::Limits::default();
        let values = streamdeck::telemetry_value(&game, now, versekit_core::language::Lang::De, &limits);
        host.set_telemetry(values.clone(), Value::Null);
        assert_eq!(balance(&host).as_deref(), Some("1,2M"));
        // The same values again change nothing and wake nobody; a stream without the balance takes it away.
        host.set_telemetry(values, Value::Null);
        assert_eq!(balance(&host).as_deref(), Some("1,2M"));
        host.set_telemetry(Value::Null, Value::Null);
        assert_eq!(balance(&host), None, "the game left: the balance is gone, not kept as an old amount");
    }

    #[test]
    fn a_tap_on_the_deck_holds_the_key_as_long_as_the_game_wants_it_held() {
        let (host, _, _, fake) = host();
        let keys = versekit_core::game_keys::parse("lalt+lshift+b").expect("keys");
        let profile = versekit_core::controls::Profile::from_xml(
            r#"<ActionMaps><ActivationMode name="delayed_press" onPress="1" multiTap="1" pressTriggerThreshold="0.25" releaseTriggerThreshold="-1"/>
               <actionmap name="spaceship_movement"><action name="v_master_mode_cycle_long" activationMode="delayed_press"/></actionmap></ActionMaps>"#,
        )
        .expect("profile");
        *lock(&host.bindings) = Bindings {
            mark: "m".into(),
            list: vec![Resolved {
                action: "v_master_mode_cycle_long".into(),
                group: "spaceship_movement".into(),
                how: How::Keyboard { input: "lalt+lshift+b".into(), keys },
                own: true,
                deleted: false,
            }],
            timings: [("v_master_mode_cycle_long".to_string(), profile.timing_of("v_master_mode_cycle_long"))].into(),
            ..Bindings::default()
        };
        if host.blocked().is_some() {
            return;
        }
        let pressed = Instant::now();
        let at = |ms: u64| pressed + Duration::from_millis(ms);
        *fake.clock.lock().unwrap() = Some(pressed);
        host.command(&Command::GameAction { action: "v_master_mode_cycle_long".into(), phase: Phase::Down })
            .expect("down");
        *fake.clock.lock().unwrap() = Some(at(60));
        host.command(&Command::GameAction { action: "v_master_mode_cycle_long".into(), phase: Phase::Up }).expect("up");
        let ups = || fake.sent.lock().unwrap().iter().filter(|e| e.up).count();
        assert_eq!((host.keys.count(), ups()), (1, 0), "a tap of the deck does not let go at once");
        // The threshold of 250 ms and the margin of 50 ms, from the press.
        host.keys.watch(host.sink.as_ref(), Some(Duration::ZERO), at(299));
        assert_eq!(ups(), 0, "not before the game took it");
        host.keys.watch(host.sink.as_ref(), Some(Duration::ZERO), at(300));
        assert_eq!((host.keys.count(), ups()), (0, 3), "let go after the threshold");
    }

    /// From the line of the player to the keys that go to the game: both plugins (Stream Deck, Touch Portal) send
    /// `Command::GameAction` to this host, so this is the whole way for both. Recorded events, no key is sent.
    #[test]
    fn a_line_of_the_player_with_a_modifier_is_pressed_in_the_order_the_game_needs() {
        let profile = versekit_core::controls::Profile::from_xml(
            r#"<ActionMaps><ActivationMode name="delayed_press" onPress="1" multiTap="1" pressTriggerThreshold="0.25" releaseTriggerThreshold="-1"/>
               <actionmap name="spaceship_weapons">
                 <action name="v_ammo" UILabel="@a" activationMode="delayed_press"/>
                 <action name="v_ctrl" UILabel="@b"/>
                 <action name="v_alt" UILabel="@c"/>
               </actionmap></ActionMaps>"#,
        )
        .expect("profile");
        let own = versekit_core::joysticks::bindings_from_text(
            r#"<ActionMaps version="1"><ActionProfiles version="1" profileName="default">
              <actionmap name="spaceship_weapons">
                <action name="v_ammo"><rebind input="kb1_lshift+r"/></action>
                <action name="v_ctrl"><rebind input="kb1_lctrl+f2"/></action>
                <action name="v_alt"><rebind input="kb1_lalt+1"/></action>
              </actionmap></ActionProfiles></ActionMaps>"#,
        );
        let list = game_binding::resolve_all(&own, &profile);
        let (host, _, _, fake) = host();
        let timings = ["v_ammo", "v_ctrl", "v_alt"].map(|a| (a.to_string(), profile.timing_of(a))).into();
        *lock(&host.bindings) = Bindings { mark: "m".into(), list, timings, ..Bindings::default() };
        if host.blocked().is_some() {
            return;
        }
        // (scan, down) of the events a press of the action gives, after the tap is over.
        let events = |action: &str| {
            fake.sent.lock().unwrap().clear();
            let pressed = Instant::now();
            *fake.clock.lock().unwrap() = Some(pressed);
            host.command(&Command::GameAction { action: action.into(), phase: Phase::Down }).expect("down");
            *fake.clock.lock().unwrap() = Some(pressed + Duration::from_millis(60));
            host.command(&Command::GameAction { action: action.into(), phase: Phase::Up }).expect("up");
            host.keys.watch(host.sink.as_ref(), Some(Duration::ZERO), pressed + Duration::from_millis(400));
            let sent: Vec<(u16, bool)> = fake.sent.lock().unwrap().iter().map(|e| (e.key.scan, !e.up)).collect();
            sent
        };
        // Shift left down, R down, then up the other way round; held until the game's threshold of 250 ms.
        assert_eq!(events("v_ammo"), [(0x2A, true), (0x13, true), (0x13, false), (0x2A, false)]);
        assert_eq!(events("v_ctrl"), [(0x1D, true), (0x3C, true), (0x3C, false), (0x1D, false)]);
        assert_eq!(events("v_alt"), [(0x38, true), (0x02, true), (0x02, false), (0x38, false)]);
        // The line of the Stream Deck program without the host reads the same keys.
        let local = |input: &str| {
            versekit_core::game_keys::parse_with_mouse(input)
                .expect("keys")
                .iter()
                .map(|key| key.scan)
                .collect::<Vec<u16>>()
        };
        assert_eq!(local("kb1_lshift+r"), [0x2A, 0x13]);
        assert_eq!(local("lctrl+f2"), [0x1D, 0x3C]);
        assert_eq!(local("lalt+1"), [0x38, 0x02]);
    }

    #[test]
    fn a_qualified_name_on_a_key_is_allowed_only_for_a_known_actionmap_and_action() {
        let profile = versekit_core::controls::Profile::from_xml(
            r#"<ActionMaps>
              <actionmap name="spaceship_view" UILabel="@v"><action name="v_view_zoom_in" UILabel="@z"/></actionmap>
              <actionmap name="vehicle_general" UILabel="@g"><action name="v_view_zoom_in" UILabel="@z"/></actionmap>
            </ActionMaps>"#,
        )
        .expect("profile");
        let own = versekit_core::joysticks::bindings_from_text(
            r#"<ActionMaps version="1"><ActionProfiles version="1" profileName="default">
              <actionmap name="vehicle_general"><action name="v_view_zoom_in"><rebind input="kb1_ralt+8"/></action></actionmap>
            </ActionProfiles></ActionMaps>"#,
        );
        let names: Vec<String> =
            ["vehicle_general.v_view_zoom_in", "gibt_es_nicht.v_view_zoom_in", "vehicle_general.v_nix"]
                .iter()
                .map(|s| s.to_string())
                .collect();
        let list = with_qualified(game_binding::resolve_all(&own, &profile), &names, &own, &profile);
        let added: Vec<&Resolved> = list.iter().filter(|r| r.action.contains('.')).collect();
        assert_eq!(added.len(), 1, "{added:?}");
        assert!(matches!(&added[0].how, How::Keyboard { input, .. } if input == "ralt+8"));
        // The host presses it like any other action of the list; an unknown qualified name is refused.
        let (host, _, _, _) = host();
        *lock(&host.bindings) = Bindings { mark: "m".into(), list, ..Bindings::default() };
        if host.blocked().is_none() {
            let unknown = host
                .command(&Command::GameAction { action: "gibt_es_nicht.v_view_zoom_in".into(), phase: Phase::Down });
            assert_eq!(unknown, Err(Refused { status: 400, code: "aktion" }));
            host.command(&Command::GameAction { action: "vehicle_general.v_view_zoom_in".into(), phase: Phase::Down })
                .expect("down");
            host.command(&Command::GameAction { action: "vehicle_general.v_view_zoom_in".into(), phase: Phase::Up })
                .expect("up");
        }
    }

    #[test]
    fn every_wish_for_a_page_of_the_device_gets_a_number_of_its_own() {
        let (host, _, _, _) = host();
        assert!(host.state()[streamdeck::FIELD_DEVICE_PAGE].is_null(), "no wish before the first");
        host.ask_page(streamdeck::DevicePage::OnFoot);
        assert_eq!(host.state()[streamdeck::FIELD_DEVICE_PAGE], json!({"nr": 1, "seite": "zu_fuss"}));
        assert_eq!(host.state()[streamdeck::FIELD_DEVICE_PAGE]["nr"], 1, "asking the state again asks for nothing new");
        host.ask_page(streamdeck::DevicePage::OnFoot);
        assert_eq!(host.state()[streamdeck::FIELD_DEVICE_PAGE]["nr"], 2, "the same page once more is a new wish");
    }

    #[test]
    fn the_readiness_says_the_game_the_log_and_how_many_keys_of_the_deck_have_no_key() {
        let (host, _, _, _) = host();
        assert_eq!(
            host.readiness(&Snapshot::default()).keys_missing,
            0,
            "the bindings not worked out yet: none counted"
        );
        // The bindings are known: of three actions on the deck one has a key, one only the mouse (missing, as the rule
        // of the bar says), one is unknown (no missing key: the bar does not count it either).
        // The mark of now: the state does not work the bindings out anew over the ones of the test.
        *lock(&host.in_use) = vec!["v_eject".into(), "v_mouse".into(), "v_nix".into()];
        *lock(&host.bindings) = Bindings {
            mark: host.wanted_mark(),
            list: vec![
                Resolved {
                    action: "v_eject".into(),
                    group: "g".into(),
                    how: How::Keyboard {
                        input: "ralt+y".into(),
                        keys: versekit_core::game_keys::parse("ralt+y").expect("keys"),
                    },
                    own: false,
                    deleted: false,
                },
                Resolved {
                    action: "v_mouse".into(),
                    group: "g".into(),
                    how: How::MouseOnly,
                    own: false,
                    deleted: false,
                },
            ],
            missing: ["v_mouse".to_string()].into_iter().collect(),
            ..Bindings::default()
        };
        *lock(&host.snapshot) = Snapshot { game_runs: true, log_found: Some(true), ..Snapshot::default() };
        assert_eq!(
            host.state()[streamdeck::FIELD_STATUS],
            json!({"spiel_laeuft": true, "log_ok": true, "tasten_fehlen": 1})
        );
        *lock(&host.snapshot) = Snapshot { game_runs: false, log_found: None, ..Snapshot::default() };
        assert_eq!(
            host.state()[streamdeck::FIELD_STATUS],
            json!({"spiel_laeuft": false, "log_ok": null, "tasten_fehlen": 1})
        );
        assert_eq!(host.state()[streamdeck::FIELD_SHIP], Value::Null, "no ship before the log named one");
        host.set_ship(Some("Aegis Sabre"));
        assert_eq!(host.state()[streamdeck::FIELD_SHIP], json!({"name": "Aegis Sabre"}));
        host.set_ship(None);
        assert_eq!(host.state()[streamdeck::FIELD_SHIP], Value::Null, "the game ended: the ship goes");
    }

    #[test]
    fn the_list_of_the_bindings_names_the_actionmap_of_each_action() {
        let (host, _, _, _) = host();
        *lock(&host.bindings) = Bindings {
            mark: host.wanted_mark(),
            list: vec![Resolved {
                action: "v_power_toggle_shields".into(),
                group: "spaceship_power".into(),
                how: How::MouseOnly,
                own: false,
                deleted: false,
            }],
            ..Bindings::default()
        };
        let list = host.bindings();
        let entry = &list["aktionen"][0];
        assert_eq!(entry["id"], "v_power_toggle_shields");
        assert_eq!(entry["karte"], "spaceship_power", "the plugin chooses symbol and colour by it");
        assert_eq!(entry["art"], "nur_maus");
        assert_eq!(entry["unsicher"], false);
    }

    /// The game data are read again after a patch: the plugin gets the new list by itself.
    #[test]
    fn the_emotes_switched_off_in_the_game_go_to_the_plugin_and_a_change_of_them_asks_anew() {
        let (host, _, _, _) = host();
        let file = host.paths.app_file(versekit_core::emotes::FILE);
        let before = host.wanted_mark();
        std::fs::write(&file, r#"{"format": 1, "stand": "a", "aus": ["emote_bow", "emote_sleep"]}"#).expect("file");
        let mark = host.wanted_mark();
        assert_ne!(mark, before, "the bindings are worked out anew");
        *lock(&host.bindings) = work_out(&host.paths, mark.clone(), &[]);
        assert_eq!(host.bindings()[streamdeck::FIELD_SWITCHED_OFF], json!(["emote_bow", "emote_sleep"]));
        std::fs::write(&file, r#"{"format": 1, "stand": "b", "aus": []}"#).expect("file");
        assert_ne!(host.wanted_mark(), mark);
        *lock(&host.bindings) = work_out(&host.paths, host.wanted_mark(), &[]);
        assert_eq!(host.bindings()[streamdeck::FIELD_SWITCHED_OFF], json!([]));
    }

    #[test]
    fn a_keyboard_binding_with_alt_gr_is_named_unsafe_and_one_without_is_not() {
        let (host, _, _, _) = host();
        let keyboard = |input: &str| How::Keyboard { input: input.into(), keys: Vec::new() };
        *lock(&host.bindings) = Bindings {
            mark: host.wanted_mark(),
            list: vec![
                Resolved {
                    action: "v_a".into(),
                    group: "g".into(),
                    how: keyboard("ralt+b"),
                    own: false,
                    deleted: false,
                },
                Resolved {
                    action: "v_b".into(),
                    group: "g".into(),
                    how: keyboard("lalt+lshift+b"),
                    own: true,
                    deleted: false,
                },
            ],
            ..Bindings::default()
        };
        let list = host.bindings();
        assert_eq!(
            (list["aktionen"][0]["unsicher"].clone(), list["aktionen"][1]["unsicher"].clone()),
            (json!(true), json!(false))
        );
    }

    #[test]
    fn a_mouse_button_that_stays_says_mouse_only_and_counts_as_no_missing_key() {
        let (host, _, _, _) = host();
        *lock(&host.in_use) = vec!["v_master".into(), "v_moveable".into()];
        let not_sendable = || How::NotSendable { input: "mouse4".into() };
        *lock(&host.bindings) = Bindings {
            mark: host.wanted_mark(),
            list: vec![
                Resolved {
                    action: "v_master".into(),
                    group: "g".into(),
                    how: not_sendable(),
                    own: true,
                    deleted: false,
                },
                Resolved {
                    action: "v_moveable".into(),
                    group: "g".into(),
                    how: not_sendable(),
                    own: true,
                    deleted: false,
                },
            ],
            mouse_only: ["v_master".to_string()].into_iter().collect(),
            missing: ["v_moveable".to_string()].into_iter().collect(),
            ..Bindings::default()
        };
        assert_eq!(host.readiness(&Snapshot::default()).keys_missing, 1, "only the one that can still move is missing");
        let list = host.bindings();
        assert_eq!(list["aktionen"][0]["art"], "nur_maus", "stays on the mouse");
        assert_eq!(list["aktionen"][1]["art"], "nicht_sendbar", "moves on the next putting in");
    }

    /// The state for the deck says of the hangar what the page and the overlay say, the old field still for an
    /// older plugin, and the time left of the refinery as the overlay counts it: from the end, cut off.
    #[test]
    fn the_state_counts_the_hangar_and_the_refinery_as_the_overlay_does() {
        use versekit_core::contested::{CLOSED, OPEN, overlay_line};
        let start = 1_700_000_000_i64;
        let now = (start + CLOSED + OPEN + 50) as f64;
        let value = hangar_value(start, now);
        assert_eq!((value["phase"].as_str(), value["offen"].as_bool()), (Some("reset"), Some(false)));
        let line = overlay_line(Some(start), now).text;
        let clock = streamdeck::clock(value["sekunden"].as_u64().unwrap());
        assert!(line.contains(&clock) && line.starts_with(&language::tf("ov_hangar_reset", &[("0", "".into())])[..5]));
        assert_eq!(value["fortschritt"].as_f64(), Some(f64::from(50.0_f32 / 300.0)));

        let job = |ends: f64| {
            vec![
                ("seit".to_string(), versekit_core::jsonio::Value::Float(1_000.0)),
                ("ends".to_string(), versekit_core::jsonio::Value::Float(ends)),
            ]
        };
        let jobs = [job(900.0), job(4_730.7), job(9_000.0)];
        let value = refinery_value(&jobs, 1_005.0);
        assert_eq!((value["anzahl"].as_u64(), value["fertig"].as_u64()), (Some(3), Some(1)));
        assert_eq!(value["naechste"].as_u64(), Some(3_725), "cut off, never rounded up");
        let left = versekit_core::overview::countdown_text(4_730.7 - 1_005.0);
        assert_eq!(left, streamdeck::clock(3_725));
        assert!(value["fortschritt"].as_f64().unwrap() > 0.0);
        // The same jobs a second later: one second less, without reading them again.
        assert_eq!(refinery_value(&jobs, 1_006.0)["naechste"].as_u64(), Some(3_724));
    }

    /// The state carries the number the head of the bar says: a title running twice counts twice, a standing bounty
    /// contract not at all.
    #[test]
    fn the_state_counts_the_running_contracts_as_the_bar_does() {
        let (host, ..) = host();
        let line = |title: &str, count, bounty| versekit_core::live_contracts::Line {
            title: title.into(),
            text: versekit_core::overlay::Message::Plain(String::new()),
            goals: Vec::new(),
            steps: None,
            grey: false,
            count,
            complete: false,
            bounty,
            contract: None,
        };
        let lines = [line("Haul", 2, None), line("Bounty", 1, Some(versekit_core::bounty::Tally::default()))];
        host.set_contracts(&lines);
        let state = host.state();
        assert_eq!(state[streamdeck::FIELD_CONTRACT_COUNT], json!(2));
        assert_eq!(versekit_core::live_contracts::running(&lines), 2);
        // A second run of a title changes the number, not the cards.
        host.set_contracts(&[line("Haul", 3, None), lines[1].clone()]);
        assert_eq!(host.state()[streamdeck::FIELD_CONTRACT_COUNT], json!(3));
    }

    #[test]
    fn the_state_has_every_field_of_the_contract() {
        let (host, _, _, _) = host();
        let state = host.state();
        for field in streamdeck::STATE_FIELDS {
            if matches!(*field, "version" | "rev") {
                continue;
            }
            assert!(state.contains_key(*field), "{field}");
        }
    }
}
