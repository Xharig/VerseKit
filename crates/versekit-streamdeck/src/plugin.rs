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

//! What the plugin does with the events of the Stream Deck program and the state of VerseKit. Every function
//! returns the messages for the Stream Deck program instead of sending them, so the whole plugin can be checked
//! without a device.

use std::collections::{BTreeMap, HashMap};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use versekit_core::language::{self, Lang};
use versekit_core::streamdeck::{self, Action, Command, Phase, State};
pub use versekit_core::streamdeck::{PROFILE_DEVICES, PROFILE_EDITION, edition_for, profile_base, shipped_profile};
use versekit_core::telemetry::action::{HELD_DOWN, HOLDABLE, USUALLY_LISTED};
use versekit_core::telemetry::catalog;

use crate::game_actions::AREAS;
use crate::render::{Badge, Look, Tone};
use crate::verse::{Missing, Verse};

/// The word of the picker for an action the game takes through its telemetry: it needs no key.
const GOES_OVER_THE_GAME: &str = "spiel";

/// Where a key sits: a key, or a dial of a Stream Deck + XL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Controller {
    Keypad,
    Encoder,
}

/// One key or dial on a device.
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub action: Action,
    pub settings: Value,
    pub device: String,
    pub controller: Controller,
    /// The name of the page of the shipped profile the key appeared on, where the plugin knows the page its device
    /// shows (after a switch of the plugin).
    pub page: Option<String>,
}

/// How a game action can be pressed, as VerseKit says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub kind: String,
    pub key: String,
    /// The key is held with Alt Gr, which the game does not see as it is bound.
    pub unsafe_key: bool,
    pub name: String,
    pub group: String,
    /// The `actionmap` of the game the action belongs to.
    pub map: String,
}

/// A device and the profiles shipped for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub kind: u64,
    pub name: String,
    /// Columns and rows of its keys, where the Stream Deck program says them.
    pub size: Option<(u64, u64)>,
}

/// The kind of the „MCP Deck“ (`deviceInfo.type` 14, model „AI Stream Deck“): the deck the Stream Deck program keeps
/// for tools that connect to it. Nobody looks at it, so it gets neither a profile nor the hint that one is missing.
pub const TOOL_DECK: u64 = 14;

/// The symbol of a page key: that of the page where the profiles have one, otherwise the one of the action.
pub fn page_icon(page: &str) -> &'static str {
    match page {
        "hf_hangar" => "plane",
        "hf_meinlager" => "package",
        "hf_staffellager" => "boxes",
        "hf_bergbau" => "compass",
        "hf_bergung" => "wrench",
        "hf_liste" => "clipboard-list",
        "hf_herstellung" => "zap",
        "hf_verkauf" => "coins",
        "hf_routen" => "route",
        "hf_finanzen" => "hand-coins",
        "hf_st_uebersicht" => "chart-no-axes-combined",
        "hf_allgemein" => "settings",
        "hf_contested" => "timer",
        "s_af_seite" => "target",
        "hf_wikelo" => "handshake",
        _ => "panel-left",
    }
}

/// The tab a dial with tabs starts at: the one its setting `startreiter` names (the id of the tab), the first when
/// the setting is missing or names no tab of the dial.
pub fn start_tab(kind: versekit_core::streamdeck_panel::Kind, settings: &Value) -> usize {
    let wanted = settings["startreiter"].as_str().unwrap_or("");
    kind.tabs().iter().position(|t| t.id == wanted).unwrap_or(0)
}

/// The version of VerseKit that brought this edition; the name of every shipped profile ends with it, so the player
/// tells the new one from an old one. The generators of the profiles read it from here.
#[cfg(test)]
pub const PROFILE_VERSION: &str = "5.14";

/// The same for the profiles whose pages changed since: those with 8 x 4 keys that choose their pages.
#[cfg(test)]
pub const CHOOSING_VERSION: &str = "5.15";

/// How long the next device waits at most for its offer after the one before: the Stream Deck program installs one
/// profile at a time, and its question may stay open. A key of the plugin that appears on the device offered at least
/// [`OFFER_SETTLED`] after the offer ends the wait sooner (the installed profile shows).
pub const OFFER_PAUSE: Duration = Duration::from_secs(60);
/// The time after an offer from which a key appearing on that device counts as its installed profile, not as one
/// of the profile shown before.
pub const OFFER_SETTLED: Duration = Duration::from_secs(1);

/// What the global settings keep for a device whose profile of an edition was offered: the device alone for the
/// first edition (as before editions), with the edition for a later one, so each new edition is offered once more.
pub fn offer_mark(device: &str, edition: u32) -> String {
    if edition <= 1 { device.to_string() } else { format!("{device}#{edition}") }
}

/// The setting of the key of an area whose pages are chosen: the number of the first of them.
pub const SETTING_FIRST: &str = "erste";
/// The key of the area shown, held this long, goes back to its selection page.
pub const AREA_HOLD: Duration = EMOTE_TAP;
/// The first edition with the pages chosen on selection pages: a key of an earlier one counts other pages.
const PAGES_CHOSEN_SINCE: u64 = 12;

/// The key of the area shown, on a device that chooses its pages: it acts when it comes up, as held long it
/// does something else.
fn is_shown_area(key: &Key) -> bool {
    key.action == Action::PageSwitch && key.settings["aktiv"] == true && key.settings[SETTING_FIRST].is_u64()
}

/// The page a page switch key leads to. A key of a group of subpages, pressed on a page of its own group, goes to the
/// next subpage of the group (after the last, to the first); pressed from another group it goes to the first one.
fn page_of_switch_key(settings: &Value) -> Option<u64> {
    let first = settings["seite_nr"].as_u64()?;
    let dots = settings[new_keys::SETTING_DOTS].as_u64().unwrap_or(0);
    if settings["aktiv"] != true || (dots < 2 && !settings[SETTING_FIRST].is_u64()) {
        return Some(first);
    }
    let at = settings[new_keys::SETTING_DOT].as_u64().unwrap_or(0);
    // The key of an area with selection pages names the first page of the area beside the selection page. No dot
    // is filled on the selection page: from there the first page follows.
    if let Some(start) = settings[SETTING_FIRST].as_u64() {
        return Some(if at >= dots { start } else { start + (at + 1) % dots });
    }
    Some(first + (at.min(dots - 1) + 1) % dots)
}

/// The name a shipped profile has in the manifest and in `switchToProfile`: its path without the extension.
pub fn profile_name(file: &str) -> String {
    format!("profiles/{file}")
}

/// An emote key let go before this is a tap and goes back to its page; held longer it stays.
pub const EMOTE_TAP: Duration = Duration::from_millis(500);
/// The `actionmap` of the emotes of the game.
pub const EMOTE_MAP: &str = "player_emotes";
/// A counted switch held this long is set back to off instead of switched.
pub const SWITCH_RESET: Duration = Duration::from_secs(2);

/// A switch of the game that does not say its state: the plugin counts the presses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    pub on: bool,
    /// Set back by the player: the state is known. Every counted press makes it unsure again.
    pub sure: bool,
}

/// Seconds since 1970, as the marks of the switches keep them.
fn unix_time() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The plugin.
pub struct Plugin {
    /// The UUID the Stream Deck program gave this run of the plugin.
    pub uuid: String,
    pub keys: BTreeMap<String, Key>,
    pub state: Option<State>,
    /// Why VerseKit gave no state; `None` while it answers.
    pub missing: Option<Missing>,
    pub bindings: HashMap<String, Binding>,
    /// The game actions the game has switched off, as VerseKit reads them from the game data: the choice says so, a
    /// key with one stays as it is.
    switched_off: std::collections::HashSet<String>,
    bindings_mark: Option<String>,
    /// The pictures last sent, so the same one is not sent again.
    shown: HashMap<String, String>,
    /// Game actions held down by a key, by its context.
    held: HashMap<String, String>,
    /// The devices asked for their previous profile at the end of the game, not yet looked at.
    end_sent: HashMap<String, Instant>,
    /// Devices whose last key of the plugin is gone, by id: since when.
    empty_since: HashMap<String, Instant>,
    /// Devices a profile was just entered on, waiting for its column of pages to set the first page.
    entering: Vec<String>,
    /// The game actions reported to VerseKit last.
    reported: Vec<String>,
    /// The profiles that lie in the folder of the plugin (`VerseKit-Mobile-DE`, …).
    pub profiles: Vec<String>,
    /// Devices whose profile was offered already, by [`offer_mark`] (kept in the global settings).
    offered: Vec<String>,
    /// The edition of the shipped profiles ([`PROFILE_EDITION`]; a test sets another).
    pub edition: u32,
    global_read: bool,
    /// The global settings as the Stream Deck program keeps them, written back whole so no part is lost.
    global: Value,
    /// How the keys take their colours (kept in the global settings).
    pub scheme: crate::paint::Scheme,
    devices: Vec<Device>,
    /// The hint about a device without a profile last told VerseKit.
    told_hint: Option<Option<String>>,
    /// The devices with a profile last told to VerseKit, and the number of the last wish to offer profiles.
    told_devices: Option<Vec<streamdeck::DeckDevice>>,
    offer_wish: Option<u64>,
    /// Whether VerseKit was told that a key "Zahlen" is on a deck (`None` while it was told nothing).
    told_numbers: Option<bool>,
    /// When a key that tells a tap from a hold went down, by its context.
    pressed: HashMap<String, Instant>,
    /// The counted switches, by context; lost when the plugin starts anew, then they are unsure.
    pub counted: HashMap<String, Counted>,
    /// The time the plugin goes by; a test sets it, otherwise the clock.
    pub fixed_now: Option<Instant>,
    /// The game actions on the keys of each shipped profile, all pages (`VerseKit-…-DE` → names).
    pub profile_actions: HashMap<String, Vec<String>>,
    /// The game actions of every key shown in this run.
    seen_actions: Vec<String>,
    /// The short series of pictures a dial runs through after a turn or a press: the pictures, the next one, when.
    motion: HashMap<String, (Vec<crate::render::Motion>, usize, Instant)>,
    /// When each dial was last sent a picture, for the limit per second.
    dial_sent: HashMap<String, std::collections::VecDeque<Instant>>,
    /// Dials whose new picture waits for the limit.
    dial_waiting: std::collections::HashSet<String>,
    /// What the log last said of the telemetry VerseKit gives (none, the balance there or missing), to say it again
    /// only when it changes.
    telemetry_noted: Option<&'static str>,
    /// The running contract each objective dial stands at, by its place in the list.
    contract_at: HashMap<String, usize>,
    /// The tab and the view of each dial with tabs (kept while the page is away), and the quantum travel it follows.
    panel_tab: HashMap<String, usize>,
    panel_view: HashMap<(String, usize), usize>,
    panel_travel: HashMap<String, versekit_core::streamdeck_panel::Travel>,
    /// The dials of the body with a critical value, by context: the phase of the blinking frame drawn last.
    vitals_alarm: HashMap<String, bool>,
    /// Dangerous game actions held down, by context: the action, since when, sent already, the last picture.
    guarded: HashMap<String, Guarded>,
    /// Dials whose press changes the tab, held down now: since when.
    tab_press: HashMap<String, Instant>,
    /// Keys let go too early, by context: until when they say „HALTEN“ in the colour of warnings.
    hold_hint: HashMap<String, Instant>,
    /// Keys whose game action the game refused through its telemetry, by context: the text key of the short word and
    /// until when the key says it.
    reply_hint: HashMap<String, (String, Instant)>,
    /// The code VerseKit gave for the last refusal of a game action (a text key of the answer of the game).
    last_refusal: Option<String>,
    /// When the switch to the profile of the plugin is due after a start of the game.
    launch_due: Option<Instant>,
    /// Whether the state said last that the game runs.
    game_running: bool,
    /// Devices sent to an installed profile (at the start of the game, after a change of their size) and not seen
    /// there yet, with that profile.
    launch_sent: HashMap<String, String>,
    /// The last size of each deck whose size the player sets, also after it was disconnected.
    sizes: HashMap<String, (u64, u64)>,
    /// Decks whose new size asks for another profile, and since when it is the same.
    resized: HashMap<String, Instant>,
    /// The profile offered after a change of the size, the page it is to show and since when, by device.
    page_goal: HashMap<String, (String, u64, Instant)>,
    /// Whether a start of the game was told in this run of the plugin.
    launch_seen: bool,
    /// The program last told as started was the shader run of the launcher: its end is no end of the game.
    shader_run: bool,
    /// What the process list holds of the game's program; a check puts its own answer here.
    pub game_seen: fn() -> Option<Option<versekit_core::game_start::Seen>>,
    /// Whether the marks were already looked at for an end of the game the plugin did not see.
    missed_decided: bool,
    /// From a start of the game told to the plugin until its end.
    game_on: bool,
    /// The names of the pages of each shipped profile (`VerseKit-…-DE` → names in their order).
    pub pages: HashMap<String, Vec<String>>,
    /// The number of the last wish of VerseKit for a page of the device, switched or passed over.
    page_wish: Option<u64>,
    /// A wish for a page that waits until no key is held down, and since when.
    page_pending: Option<(streamdeck::DevicePage, Instant)>,
    /// The page each device showed before the plugin switched it to the page of a seat, for the way back.
    page_before: HashMap<String, u64>,
    /// The keys of the game actions the plugin presses itself while VerseKit does not run ([`crate::table`]).
    pub table: crate::table::Table,
    /// Where the table is kept; `None` keeps nothing (a test).
    pub table_file: Option<std::path::PathBuf>,
    /// What presses the keys while VerseKit does not run; `None` presses nothing (a test that does not ask for it).
    pub local: Option<std::sync::Arc<dyn versekit_core::streamdeck_keys::KeySink>>,
    /// The plugin's own way to the game while VerseKit does not answer, and what it read last.
    pub own: Option<Box<dyn crate::own::Game>>,
    own_state: Option<State>,
    /// Held actions that are down, and since when; actions whose last press went through the game.
    own_held: std::collections::HashMap<String, Instant>,
    own_via: std::collections::HashSet<String>,
    /// The keys the plugin holds down itself.
    local_keys: versekit_core::streamdeck_keys::GameKeys,
    /// Switches to a page sent and not seen yet, by device: the page and when; a switch is seen when a key of the
    /// plugin appears on that device.
    switch_waiting: HashMap<String, (u64, Instant)>,
    /// The device whose profile was offered last and when, while the Stream Deck program may still install it: it
    /// installs one profile at a time and drops a second offer meanwhile, so the next device waits (see
    /// [`OFFER_PAUSE`]).
    offer_waiting: Option<(String, Instant)>,
    /// The page of the shipped profile each device last showed after a switch of the plugin.
    device_page: HashMap<String, u64>,
    /// When the plugin began: the clock of the blinking and of the running frames of the keys ([`new_keys`]).
    epoch: Instant,
    /// The last readings of the values a trace key shows, by the key of the telemetry.
    series: HashMap<String, std::collections::VecDeque<f32>>,
    /// The counted heartbeats of the values a heart curve shows, by the key of the telemetry.
    beats: HashMap<String, crate::draft::Beats>,
    /// The longest time left seen of the quantum jump under way, in seconds; `None` outside a jump.
    quantum_total: Option<f64>,
    /// The time left of the quantum jump as it was last seen; `None` while none is under way.
    quantum_left: Option<f64>,
    /// When the last quantum jump ended at its destination.
    quantum_arrived: Option<Instant>,
    /// The place last seen and since when, for the field that says a place was just entered.
    place_seen: Option<(String, Instant)>,
    /// By dial of the contract: the objective shown and the moment it appeared, for its typing.
    typing: HashMap<String, (String, f64)>,
    /// The contract last seen (title, objective, goals done), for the banners of the contract field.
    contract_seen: Option<(String, String, u32)>,
    /// The banner on show over the contract field.
    contract_banner: Option<new_dials::ContractBanner>,
    /// The balance of the account last seen, for the reward a finished contract shows.
    balance_seen: Option<f64>,
    /// Switches whose press the game has not yet answered, by context: the state they had and since when.
    awaiting: HashMap<String, (crate::paint::value_key::SwitchState, Instant)>,
    /// The step of the clock the moving keys were drawn at last, and when the latest of those pictures went out.
    motion_step: Option<u64>,
    motion_sent: std::collections::VecDeque<Instant>,
    /// Devices whose profile the Stream Deck program does not take for the one of the plugin: a switch there brought
    /// no key, only its question whether to install the profile. No further switch goes there in this run.
    pub unlinked: Vec<String>,
}

/// How long a switch to a page may take before the device counts as showing a profile not linked to the plugin.
pub const SWITCH_WAIT: Duration = Duration::from_secs(2);
/// How long a wish of VerseKit for a page waits for the keys held down to come up before it is dropped.
pub const PAGE_WAIT_MOST: Duration = Duration::from_secs(10);

/// A name a key may carry that is no action of the game: a page or function of VerseKit, or a value of the telemetry.
/// Only actions of the game are reported to VerseKit, so only they can lack a key.
fn own_name(name: &str) -> bool {
    matches!(name, "belegungsordner" | "farbe" | "seite_auto" | "overlay")
        || name.starts_with("hf_")
        || versekit_core::telemetry::catalog::CATALOG.iter().any(|entry| entry.key == name)
}

/// Keys of older shipped profiles the plugin brings up to date where they appear (the Stream Deck program never
/// updates an installed profile): the game action and the short name it had, the game action and the short names
/// (German, English) it has now. The helmet goes to the action the plugin of the game maker triggers
/// (`toggleEquipHelmet`, which the game takes over its telemetry); the countermeasure keys are both called Flares.
/// Mining and salvage press M (`v_cycle_industrial_mode`, as the iConCity profile does): the game drops a keyboard
/// line of the toggles (`keyboard=""` in its factory setting).
pub const KEY_UPDATES: [(&str, &str, &str, [&str; 2]); 9] = [
    ("v_toggle_mining_mode", "Bergbau", "v_cycle_industrial_mode", ["Bergbau", "Mining"]),
    ("v_toggle_mining_mode", "Mining", "v_cycle_industrial_mode", ["Bergbau", "Mining"]),
    ("v_toggle_salvage_mode", "Bergung", "v_cycle_industrial_mode", ["Bergung", "Salvage"]),
    ("v_toggle_salvage_mode", "Salvage", "v_cycle_industrial_mode", ["Bergung", "Salvage"]),
    ("toggleAttachHelmet", "Helm", "toggleEquipHelmet", ["Helm", "Helmet"]),
    ("toggleAttachHelmet", "Helmet", "toggleEquipHelmet", ["Helm", "Helmet"]),
    ("emote_greet", "Grüssen", "emote_greet", ["Grüßen", "Greet"]),
    (
        "v_weapon_countermeasure_decoy_burst_increase",
        "Salve +",
        "v_weapon_countermeasure_decoy_burst_increase",
        ["Flares +", "Flares +"],
    ),
    (
        "v_weapon_countermeasure_decoy_burst_increase",
        "Burst +",
        "v_weapon_countermeasure_decoy_burst_increase",
        ["Flares +", "Flares +"],
    ),
];

/// The settings of a key brought up to date by [`KEY_UPDATES`]; `None` where nothing changes. Only a key that still
/// has the old game action and the old short name: what the player set himself stays.
pub fn updated_settings(settings: &Value, lang: Lang) -> Option<Value> {
    if let Some(updated) = updated_state(settings, lang) {
        return Some(updated);
    }
    let (_, _, action, names) = KEY_UPDATES.iter().find(|(old, name, _, _)| {
        settings["aktion"].as_str() == Some(*old) && settings["name"].as_str() == Some(*name)
    })?;
    let mut updated = settings.clone();
    updated["aktion"] = json!(action);
    updated["name"] = json!(if lang == Lang::En { names[1] } else { names[0] });
    Some(updated)
}

/// Keys whose action and state do not fit each other any more: a cruise key that was turned into a limiter key but
/// still reads the cruise state is a cruise key again, and the key of all power reads all power, not the power plants.
fn updated_state(settings: &Value, lang: Lang) -> Option<Value> {
    let action = settings["aktion"].as_str()?;
    let state = settings["zustand"].as_str()?;
    let mut updated = settings.clone();
    match (action, state) {
        ("v_ifcs_speed_limiter_toggle", "ifcs_tempomat")
            if matches!(settings["name"].as_str(), Some("Begrenzer" | "Limiter")) =>
        {
            updated["aktion"] = json!("v_ifcs_throttle_swap_mode");
            updated["name"] = json!(if lang == Lang::En { "Cruise" } else { "Tempomat" });
        }
        ("v_power_toggle", "strom_kraftwerke") => updated["zustand"] = json!("strom_alle"),
        _ => return None,
    }
    Some(updated)
}

/// A key of an older shipped profile whose place got another game action: the kind of device, the place (column,
/// row), the game action, symbol and short names (German, English) it had there, and what stands there now.
#[derive(Clone, Copy, Debug)]
pub struct PlaceUpdate {
    pub kind: u64,
    pub place: (u64, u64),
    pub old: (&'static str, &'static str, [&'static str; 2]),
    pub action: &'static str,
    pub colour: &'static str,
    pub symbol: &'static str,
    pub names: [&'static str; 2],
}

/// A key as a profile ships it: game action, colour, symbol, short names (German, English).
type ShippedKey = (&'static str, &'static str, &'static str, [&'static str; 2]);

const LOCK_TARGET: ShippedKey = ("v_target_lock_selected", "orange", "lock", ["Ziel sperren", "Lock Target"]);
const MISSILES_UP: ShippedKey = ("v_weapon_increase_max_missiles", "rot", "package-plus", ["Raketen +", "Missiles +"]);

const fn place(kind: u64, place: (u64, u64), old: ShippedKey, new: ShippedKey) -> PlaceUpdate {
    PlaceUpdate { kind, place, old: (old.0, old.2, old.3), action: new.0, colour: new.1, symbol: new.2, names: new.3 }
}

/// Keys of older shipped profiles that moved (the Stream Deck program never updates an installed profile; a key can
/// only get other settings, not another place): on MK.2, Neo and Mini the lock of the target went to the first page
/// of Dogfight in 5.7.0-beta.6, Missiles + took its old place (the Mini has no room for it).
pub const PLACE_UPDATES: [PlaceUpdate; 5] = [
    place(0, (3, 0), MISSILES_UP, LOCK_TARGET),
    place(0, (4, 0), LOCK_TARGET, MISSILES_UP),
    place(9, (2, 0), MISSILES_UP, LOCK_TARGET),
    place(9, (3, 0), LOCK_TARGET, MISSILES_UP),
    place(1, (2, 0), MISSILES_UP, LOCK_TARGET),
];

/// The settings of a key brought up to date by [`PLACE_UPDATES`] on a device of `kind` at `coordinates` (as
/// `willAppear` gives them); `None` where nothing changes. Only a key that still has the game action, the symbol and
/// a short name it had in the shipped profile: what the player set himself stays.
pub fn place_updated_settings(settings: &Value, kind: u64, coordinates: &Value, lang: Lang) -> Option<Value> {
    let at = (coordinates["column"].as_u64()?, coordinates["row"].as_u64()?);
    let rule = PLACE_UPDATES.iter().find(|r| {
        r.kind == kind
            && r.place == at
            && settings["aktion"].as_str() == Some(r.old.0)
            && settings["symbol"].as_str() == Some(r.old.1)
            && r.old.2.iter().any(|n| settings["name"].as_str() == Some(*n))
    })?;
    let mut updated = settings.clone();
    updated["aktion"] = json!(rule.action);
    updated["farbe"] = json!(rule.colour);
    updated["symbol"] = json!(rule.symbol);
    updated["name"] = json!(if lang == Lang::En { rule.names[1] } else { rule.names[0] });
    Some(updated)
}

/// The reasons of [`Plugin::game_block`] that are a missing binding on the keyboard: a press on such a key opens the
/// page where the missing keys are put in.
pub const MISSING_BINDING: [&str; 5] =
    ["sd_ga_nicht_belegt", "sd_ga_nur_maus", "sd_ga_nur_joystick", "sd_ga_nur_gamepad", "sd_ga_nicht_sendbar"];

/// How long a dangerous game action (`gefaehrlich: true` in the profile) must be held before it is sent.
pub const HOLD: Duration = Duration::from_millis(1500);
/// How long a key let go too early says „HALTEN“ in the colour of warnings.
pub const HOLD_HINT: Duration = Duration::from_secs(1);
/// How long a key says what the game answered to its game action (a refusal of the telemetry), in its own words.
pub const REPLY_HINT: Duration = Duration::from_secs(3);

/// A device still showing a profile of the plugin this long after it was asked for the previous one got none:
/// the Stream Deck program knows a previous profile only after the plugin switched there. The wait is long: while
/// the game closes, the program can take seconds to carry out the switch.
pub const BACK_WAIT: Duration = Duration::from_secs(10);
/// A device without a key of the plugin for this long was on another profile: the next key is an entry, not a change
/// of page, which brings the keys of the new page at once.
pub const ENTRY_GAP: Duration = Duration::from_secs(1);
/// The time from a start of the game to the switch to the profile of the plugin: the keys a device shows are
/// known by then.
pub const LAUNCH_WAIT: Duration = Duration::from_secs(1);
/// A mark of a switch older than this belongs to an earlier run of the game whose end the plugin did not see.
const MARK_MAX_AGE: u64 = 12 * 3600;
/// The time after a start of the plugin without a start of the game, before a mark of a switch counts as one
/// whose end of the game the plugin did not see.
pub const MISSED_WAIT: Duration = Duration::from_secs(10);
/// The program of the game, as the Stream Deck program names it when it ends.
pub const GAME_PROGRAM: &str = "StarCitizen.exe";

/// A dangerous game action held down.
#[derive(Clone, Debug)]
struct Guarded {
    action: String,
    since: Instant,
    sent: bool,
    drawn: Instant,
}

/// The page of the main window a press on the objective dial opens.
pub const PAGE_CONTRACT_LOG: &str = "hf_auftragslog";

/// The time between two pictures of a dial's series.
pub const DIAL_FRAME: Duration = Duration::from_millis(75);
/// The most pictures a dial gets per second: one drawing round of 75 ms, a little over 13 a second.
pub const DIAL_RATE: usize = 13;

/// The settings of a key that name a game action: a key, or the two sides and the press of a dial.
pub const ACTION_FIELDS: [&str; 4] = ["aktion", "aktion_links", "aktion_rechts", "aktion_druck"];

/// The game actions on the keys and dials of every page of a profile file (game action and emote keys), each once,
/// in the order they are found; empty for a file that is none.
pub fn profile_game_actions(file: &[u8]) -> Vec<String> {
    let Ok(entries) = versekit_core::zip::entries(file) else { return Vec::new() };
    let wanted = [Action::GameAction.uuid(), Action::Emote.uuid()];
    let mut names: Vec<String> = Vec::new();
    for entry in &entries {
        let lower = entry.name.to_ascii_lowercase();
        if !lower.contains("/profiles/") || !lower.ends_with("/manifest.json") {
            continue;
        }
        let Some(page) =
            versekit_core::zip::read(file, entry).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        else {
            continue;
        };
        for controller in page["Controllers"].as_array().into_iter().flatten() {
            for action in controller["Actions"].as_object().into_iter().flat_map(|m| m.values()) {
                if !action["UUID"].as_str().is_some_and(|u| wanted.iter().any(|w| w == u)) {
                    continue;
                }
                for field in ACTION_FIELDS {
                    if let Some(name) = action["Settings"][field].as_str().filter(|n| !n.is_empty())
                        && !names.iter().any(|n| n == name)
                    {
                        names.push(name.to_string());
                    }
                }
            }
        }
    }
    names
}

/// The names of the pages of a profile file, in the order of the profile (the number `switchToProfile` takes); empty
/// for a file that is none.
pub fn profile_pages(file: &[u8]) -> Vec<String> {
    let Ok(entries) = versekit_core::zip::entries(file) else { return Vec::new() };
    let json_of = |name: &str| -> Option<Value> {
        let entry = entries.iter().find(|e| e.name.eq_ignore_ascii_case(name))?;
        serde_json::from_slice(&versekit_core::zip::read(file, entry).ok()?).ok()
    };
    let Some(top) = entries.iter().find(|e| {
        let mut parts = e.name.split('/');
        matches!((parts.next(), parts.next(), parts.next()), (Some(folder), Some("manifest.json"), None) if folder.ends_with(".sdProfile"))
    }) else {
        return Vec::new();
    };
    let folder = top.name.trim_end_matches("manifest.json");
    let Some(manifest) = json_of(&top.name) else { return Vec::new() };
    manifest["Pages"]["Pages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|page| {
            json_of(&format!("{folder}Profiles/{page}/manifest.json"))
                .and_then(|m| m["Name"].as_str().map(String::from))
                .unwrap_or_default()
        })
        .collect()
}

/// A line for the log of the plugin (`com.xharig.versekit0.log` of the Stream Deck program). Never with the key of
/// the interface or a path of the player.
pub fn note(text: &str) -> Value {
    json!({"event": "logMessage", "payload": {"message": text}})
}

/// What the log says of the telemetry a state carries: none at all, or whether the balance is among the values
/// (never the amount); with the line, which tells how many values came too. Only the first changes the log.
fn telemetry_note(state: &streamdeck::State) -> (&'static str, String) {
    match state.get(streamdeck::FIELD_TELEMETRY).and_then(Value::as_object) {
        None => ("keine", "Telemetrie: keine von VerseKit (Spiel ohne Telemetrie, oder in VerseKit aus)".into()),
        Some(values) => {
            let wallet = match values.get("konto") {
                Some(field) if field["kurz"].is_string() => "da",
                Some(_) => "ohne Text",
                None => "fehlt",
            };
            (wallet, format!("Telemetrie: {} Werte, Kontostand {wallet}", values.len()))
        }
    }
}

fn event(name: &str, context: &str, payload: Value) -> Value {
    if payload.is_null() {
        json!({"event": name, "context": context})
    } else {
        json!({"event": name, "context": context, "payload": payload})
    }
}

/// What a key of the game has to say beside its name.
enum GameNote {
    /// No action chosen yet.
    Choose,
    /// It cannot be sent: the text key and the symbol of the warning.
    Blocked(&'static str, &'static str),
    /// The action needs the radar, which has no power.
    RadarOff,
    /// A dangerous action: it must be held.
    Hold,
    /// Triggered through the telemetry of the game, without a key.
    ViaGame,
    /// Held with Alt Gr: the game may press the key alone.
    Unsafe,
    /// A bubble shield has no faces to move.
    Bubble,
    /// The key of the game.
    Key(String),
    /// A hand signal that plays only with a weapon drawn.
    NeedsWeapon,
}

impl Plugin {
    pub fn new(uuid: &str, profiles: Vec<String>) -> Plugin {
        Plugin {
            uuid: uuid.to_string(),
            keys: BTreeMap::new(),
            state: None,
            missing: None,
            bindings: HashMap::new(),
            switched_off: std::collections::HashSet::new(),
            bindings_mark: None,
            shown: HashMap::new(),
            held: HashMap::new(),
            end_sent: HashMap::new(),
            launch_due: None,
            game_running: false,
            launch_sent: HashMap::new(),
            sizes: HashMap::new(),
            resized: HashMap::new(),
            page_goal: HashMap::new(),
            launch_seen: false,
            shader_run: false,
            game_seen: if cfg!(test) { || None } else { versekit_core::game_start::game_process_seen },
            missed_decided: false,
            game_on: false,
            empty_since: HashMap::new(),
            entering: Vec::new(),
            reported: Vec::new(),
            profiles,
            offered: Vec::new(),
            edition: PROFILE_EDITION,
            global_read: false,
            global: json!({}),
            scheme: crate::paint::Scheme::Main,
            devices: Vec::new(),
            told_hint: None,
            told_devices: None,
            offer_wish: None,
            told_numbers: None,
            pressed: HashMap::new(),
            counted: HashMap::new(),
            fixed_now: None,
            profile_actions: HashMap::new(),
            seen_actions: Vec::new(),
            motion: HashMap::new(),
            dial_sent: HashMap::new(),
            dial_waiting: std::collections::HashSet::new(),
            telemetry_noted: None,
            contract_at: HashMap::new(),
            panel_tab: HashMap::new(),
            panel_view: HashMap::new(),
            panel_travel: HashMap::new(),
            vitals_alarm: HashMap::new(),
            guarded: HashMap::new(),
            tab_press: HashMap::new(),
            hold_hint: HashMap::new(),
            reply_hint: HashMap::new(),
            last_refusal: None,
            pages: HashMap::new(),
            page_wish: None,
            page_pending: None,
            page_before: HashMap::new(),
            table: crate::table::Table::factory(),
            table_file: None,
            local: None,
            own: None,
            own_state: None,
            own_held: std::collections::HashMap::new(),
            own_via: std::collections::HashSet::new(),
            local_keys: versekit_core::streamdeck_keys::GameKeys::default(),
            switch_waiting: HashMap::new(),
            offer_waiting: None,
            device_page: HashMap::new(),
            unlinked: Vec::new(),
            epoch: Instant::now(),
            series: HashMap::new(),
            beats: HashMap::new(),
            quantum_total: None,
            quantum_left: None,
            quantum_arrived: None,
            place_seen: None,
            typing: HashMap::new(),
            contract_seen: None,
            contract_banner: None,
            balance_seen: None,
            awaiting: HashMap::new(),
            motion_step: None,
            motion_sent: std::collections::VecDeque::new(),
        }
    }

    /// A switch of `device` to `page` of the shipped profile `profile`, only where keys of the plugin show on that
    /// device, it shows no profile of the player and its profile was not found unlinked. `watch`: the page differs for sure from the one shown, so a
    /// switch that brings no key tells an unlinked profile.
    fn switch_page(&mut self, device: &str, profile: &str, page: u64, watch: bool) -> Vec<Value> {
        self.switch_page_by(device, profile, page, watch, false)
    }

    /// [`switch_page`](Self::switch_page); `by_hand` (a key the player pressed to switch) goes always, also from a
    /// profile of the player and to a device found unlinked before: one slow switch must not stop every further one, and a switch that is seen links it again.
    fn switch_page_by(&mut self, device: &str, profile: &str, page: u64, watch: bool, by_hand: bool) -> Vec<Value> {
        if !by_hand
            && (self.unlinked.iter().any(|d| d == device) || !self.has_keys(device) || self.on_player_profile(device))
        {
            return Vec::new();
        }
        if watch {
            self.switch_waiting.insert(device.to_string(), (page, self.now()));
        }
        self.page_goal.remove(device);
        vec![
            json!({"event": "switchToProfile", "context": self.uuid, "device": device, "payload": {"profile": profile_name(profile), "page": page}}),
        ]
    }

    /// A page switch key pressed: its device goes to the page `seite_nr` (from 0) of the profile the key names
    /// (`profil`, as the first edition calls it), in the edition the plugin brings. A key that names no page or no
    /// profile, or stands on a device whose profile is not linked to the plugin, gives a warning.
    fn switch_by_key(&mut self, context: &str, key: &Key) -> Vec<Value> {
        let page = page_of_switch_key(&key.settings);
        let profile = key.settings["profil"].as_str().and_then(|p| crate::pack::packed_profile(p, self.edition));
        let (Some(mut page), Some(profile)) = (page, profile) else { return vec![Self::alert(context)] };
        if let Some(start) = self.start_for_outdated_key(&key.settings, &profile) {
            page = start;
        }
        // The page the player chose stays: a wish that waited for the keys to come up is dropped.
        self.page_pending = None;
        let out = self.switch_page_by(&key.device, &profile, page, true, true);
        if out.is_empty() {
            return vec![Self::alert(context)];
        }
        let mut out = out;
        out.push(note(&format!("Seitenwechsel {context}: Seite {page} von {profile}")));
        out
    }

    /// The page a key of an earlier edition leads to where the pages of `profile` are chosen: that edition counted
    /// other pages, so its number would hit any page. The start page instead.
    fn start_for_outdated_key(&self, settings: &Value, profile: &str) -> Option<u64> {
        let outdated = settings["ausgabe"].as_u64()? < PAGES_CHOSEN_SINCE;
        let names = self.pages.get(profile).filter(|names| outdated && sizes::chooses(names))?;
        Some(self.start_page(names, self.game_reported()).unwrap_or(0) as u64)
    }

    /// The name of the page of the shipped profile `device` shows, where the plugin switched it there.
    fn page_shown(&self, device: &str) -> Option<String> {
        let number = usize::try_from(*self.device_page.get(device)?).ok()?;
        let profile = self.profile_here(self.devices.iter().find(|d| d.id == device)?)?;
        self.pages.get(&profile)?.get(number).cloned()
    }

    /// A key of the plugin appeared on `device`: a switch sent there was seen.
    fn switch_seen(&mut self, device: &str) {
        if let Some((page, _)) = self.switch_waiting.remove(device) {
            self.device_page.insert(device.to_string(), page);
            // The profile there is linked after all: the automatic switches go there again.
            self.unlinked.retain(|d| d != device);
            self.launch_sent.remove(device);
        }
    }

    /// The game started: the switch is due in a moment, once.
    fn game_starts(&mut self) {
        self.game_on = true;
        let due = self.now() + LAUNCH_WAIT;
        self.launch_due.get_or_insert(due);
    }

    /// The switch after a start of the game, once a run and device: a device that has the profile of the plugin
    /// and does not show it goes there, also from the profile of another size. The mark says until the end of the game whether the device goes back then,
    /// also over a new start of the plugin; a device that showed the profile already goes back too.
    fn follow_launch(&mut self) -> Vec<Value> {
        let now = self.now();
        if !self.global_read || self.launch_due.is_none_or(|at| now < at) {
            return Vec::new();
        }
        self.launch_due = None;
        let time = unix_time();
        let mut out = Vec::new();
        let mut marked = false;
        for device in self.devices.clone() {
            let id = device.id.as_str();
            let fresh = self.global["auto_spiel"][id]["seit"]
                .as_u64()
                .is_some_and(|since| time.saturating_sub(since) < MARK_MAX_AGE);
            if fresh || device.kind == TOOL_DECK {
                continue;
            }
            let Some(profile) = self.installed_here(&device) else { continue };
            let back = self.table.auto_profile && !self.unlinked.iter().any(|d| d == id);
            let switch = back && (!self.shows_profile(id) || self.shows_other_size(&device, &profile));
            // A switch of an earlier start of this run stays noted.
            let owed = self.global["auto_spiel"][id]["geschaltet"] == true;
            self.global["auto_spiel"][id] = json!({"geschaltet": back || owed, "seit": time});
            marked = true;
            if !switch {
                continue;
            }
            // The game has just started: the seat counts although the state may not say yet that it runs.
            let page = self.pages.get(&profile).and_then(|names| self.start_page(names, true));
            let mut payload = json!({"profile": profile_name(&profile)});
            if let Some(page) = page {
                payload["page"] = json!(page);
            }
            // The keys that come with it are no entry: no second switch to the first page.
            self.empty_since.insert(id.to_string(), now);
            self.entering.retain(|d| d != id);
            self.switch_waiting.insert(id.to_string(), (page.map_or(0, |p| p as u64), now));
            self.launch_sent.insert(id.to_string(), profile.clone());
            self.page_goal.remove(id);
            out.push(json!({"event": "switchToProfile", "context": self.uuid, "device": id, "payload": payload}));
            out.push(note(&format!("Spiel gestartet: {profile} auf Gerät {id}")));
        }
        if marked {
            out.push(self.save_global());
        }
        out
    }

    /// Whether `device` shows a profile of the plugin: a key that names its profile is there.
    fn shows_profile(&self, device: &str) -> bool {
        self.keys.values().any(|k| k.device == device && k.settings["profil"].is_string())
    }

    /// Whether a key of the plugin shows on `device` that tells the plugin's own profile may be there: any but the key
    /// that opens that profile, which lies on a profile of the player.
    fn has_keys(&self, device: &str) -> bool {
        self.keys.values().any(|k| k.device == device && k.action != Action::OpenProfile)
    }

    /// Whether `device` shows a profile of the player with the key that opens the one of the plugin: no switch of the
    /// plugin's own accord takes the player away from there.
    fn on_player_profile(&self, device: &str) -> bool {
        !self.shows_profile(device) && self.keys.values().any(|k| k.device == device && k.action == Action::OpenProfile)
    }

    /// Does VerseKit say that the game runs?
    fn game_reported(&self) -> bool {
        self.missing.is_none() && self.state.as_ref().and_then(streamdeck::Readiness::of).is_some_and(|r| r.game_runs)
    }

    /// The page a profile of the plugin starts on, among the pages `names`: that of the seat the state reports while
    /// the game runs (`running`), else the page on foot.
    fn start_page(&self, names: &[String], running: bool) -> Option<usize> {
        let seat = self
            .state
            .as_ref()
            .filter(|_| running)
            .and_then(streamdeck::device_page_of)
            .and_then(|(_, page)| page.number_in(names));
        seat.or_else(|| streamdeck::DevicePage::OnFoot.number_in(names))
    }

    /// The profile of the plugin for `device`: the one known to be installed there, else the shipped one of its kind.
    fn profile_of_device(&self, device: &str) -> Option<String> {
        let shipped = |profile: &String| self.profiles.contains(profile);
        match self.devices.iter().find(|d| d.id == device) {
            Some(device) => self.installed_here(device).or_else(|| self.fitting(device).filter(shipped)),
            None => self.global["profil_da"][device].as_str().map(String::from).filter(shipped),
        }
    }

    /// The key that opens the profile of the plugin, pressed on a profile of the player: the device goes there by a
    /// switch of the plugin, so the Stream Deck program knows the way back. In a running game its end leads back.
    fn open_profile(&mut self, context: &str, device: &str) -> Vec<Value> {
        let Some(profile) = self.profile_of_device(device) else { return vec![Self::alert(context)] };
        let running = self.game_reported();
        let page = self.pages.get(&profile).and_then(|names| self.start_page(names, running)).unwrap_or(0) as u64;
        // The player chose: a wish that waited for the keys to come up is dropped.
        self.page_pending = None;
        // Pressed while the profile is shown already, no key may come: that is no unlinked profile.
        let watch = !self.shows_profile(device);
        let mut out = self.switch_page_by(device, &profile, page, watch, true);
        if !watch {
            self.device_page.insert(device.to_string(), page);
        }
        // The keys that come with it are no entry: no second switch to the first page.
        self.empty_since.insert(device.to_string(), self.now());
        self.entering.retain(|d| d != device);
        self.end_sent.remove(device);
        if self.game_on && self.global_read {
            let back = self.table.auto_profile || self.global["auto_spiel"][device]["geschaltet"] == true;
            self.global["auto_spiel"][device] = json!({"geschaltet": back, "seit": unix_time()});
            out.push(self.save_global());
        }
        out.push(note(&format!("Profil geöffnet: {profile} auf Gerät {device}")));
        out
    }

    /// The switches not seen within [`SWITCH_WAIT`]: their device shows a profile the Stream Deck program does not
    /// link to the plugin (it asks to install the profile instead); no further switch goes there.
    fn follow_switches(&mut self) -> Vec<Value> {
        let now = self.now();
        let late: Vec<String> = self
            .switch_waiting
            .iter()
            .filter(|(_, (_, at))| now.saturating_duration_since(*at) >= SWITCH_WAIT)
            .map(|(d, _)| d.clone())
            .collect();
        let mut out = Vec::new();
        for device in late {
            self.switch_waiting.remove(&device);
            // No key came although the profile was seen there: it may be gone. No later switch asks for it.
            if let Some(profile) = self.launch_sent.remove(&device)
                && let Some(known) = self.devices.iter().find(|d| d.id == device).cloned()
            {
                out.extend(self.forget_profile(&device, &profile));
                // The profile of the size before still shows and stays linked.
                if self.shown_profile(&known).is_some_and(|shown| shown != profile) {
                    out.push(note(&format!("Gerät {device}: {profile} fehlt, das gezeigte Profil bleibt")));
                    continue;
                }
            }
            if !self.unlinked.contains(&device) {
                self.unlinked.push(device.clone());
            }
            out.push(note(&format!("Seitenwechsel ohne Tasten auf Gerät {device}: Profil nicht mit dem Plugin verbunden, keine weiteren Wechsel")));
            // The page switch keys of that device say so.
            let keys: Vec<String> = self
                .keys
                .iter()
                .filter(|(_, k)| k.device == device && k.action == Action::PageSwitch)
                .map(|(c, _)| c.clone())
                .collect();
            for context in keys {
                out.extend(self.draw(&context));
            }
        }
        out
    }

    fn now(&self) -> Instant {
        self.fixed_now.unwrap_or_else(Instant::now)
    }

    /// The state with the values of the game: the one of VerseKit while it answers, else the plugin's own.
    fn values(&self) -> Option<&State> {
        if self.missing.is_none() { self.state.as_ref() } else { self.own_state.as_ref() }
    }

    /// Reads the game while VerseKit does not answer; says whether something changed.
    fn read_own(&mut self) -> bool {
        let away = self.missing.is_some();
        let lang = self.lang();
        let fresh = self.own.as_mut().and_then(|own| {
            own.set_active(away);
            away.then(|| own.state(lang))
        });
        if fresh == self.own_state {
            return false;
        }
        self.own_state = fresh;
        true
    }

    /// One game action through the plugin's own way to the telemetry; `None` for what goes as a key.
    fn send_own(&mut self, action: &str, phase: Phase) -> Option<Result<(), ()>> {
        let plain = action.rsplit('.').next().unwrap_or(action);
        let now = self.now();
        if phase == Phase::Up {
            if let Some(since) = self.own_held.remove(action) {
                let held = now.saturating_duration_since(since);
                return Some(self.own_sent(plain, Some(held)));
            }
            // A press that went through the game has no key to let go.
            return self.own_via.remove(action).then_some(Ok(()));
        }
        self.own_via.remove(action);
        if !self.offline() || !self.own.as_ref().is_some_and(|own| own.takes(plain)) {
            return None;
        }
        self.last_refusal = None;
        // Sent when the key comes up, with the time it was held.
        if HOLDABLE.contains(&plain) {
            self.own_held.insert(action.to_string(), now);
            return Some(Ok(()));
        }
        let done = self.own_sent(plain, None);
        if done.is_ok() {
            self.own_via.insert(action.to_string());
        }
        Some(done)
    }

    fn own_sent(&mut self, name: &str, held: Option<Duration>) -> Result<(), ()> {
        let Some(own) = self.own.as_mut() else { return Err(()) };
        own.send(name, held).map_err(|why| self.last_refusal = Some(why.to_string()))
    }

    /// Does VerseKit not answer (not started, closed, interface off)? Then the plugin presses the game actions itself.
    fn offline(&self) -> bool {
        self.missing.is_some() || self.state.is_none()
    }

    /// One game action down or up: through VerseKit while it answers, else by the plugin itself with its table.
    fn send_game(&mut self, action: &str, phase: Phase, verse: &mut dyn Verse) -> Result<(), ()> {
        if let Some(done) = self.send_own(action, phase) {
            return done;
        }
        if !self.offline() {
            self.last_refusal = None;
            return verse.command(&Command::GameAction { action: action.to_string(), phase }).map_err(|missing| {
                if let Missing::Command(_, code) = missing {
                    self.last_refusal = Some(code);
                }
            });
        }
        let Some(sink) = self.local.clone() else { return Err(()) };
        let now = self.now();
        if phase == Phase::Up {
            self.local_keys.up(action, sink.as_ref(), now);
            return Ok(());
        }
        let entry = self.table.get(action).ok_or(())?;
        let keys = versekit_core::game_keys::parse_with_mouse(&entry.input).ok_or(())?;
        self.local_keys.down(action, &keys, entry.timing, sink.as_ref(), now).map_err(|_| ())
    }

    /// A game action key that counts its switch (only a key, not a dial).
    fn counts(key: &Key) -> bool {
        key.action == Action::GameAction && key.controller == Controller::Keypad && key.settings["umschalter"] == true
    }

    /// The first messages after the registration.
    pub fn start(&self) -> Vec<Value> {
        vec![json!({"event": "getGlobalSettings", "context": self.uuid})]
    }

    /// The language of VerseKit; while it does not answer, the one of the table it gave last.
    fn lang(&self) -> Lang {
        self.state.as_ref().map_or(self.table.lang, State::language)
    }

    fn t(&self, key: &str) -> String {
        language::t_in(self.lang(), key)
    }

    /// Handles one event of the Stream Deck program.
    pub fn on_event(&mut self, message: &Value, verse: &mut dyn Verse) -> Vec<Value> {
        let name = message["event"].as_str().unwrap_or("");
        let context = message["context"].as_str().unwrap_or("").to_string();
        let payload = &message["payload"];
        match name {
            "willAppear" => {
                let uuid = message["action"].as_str().unwrap_or("");
                let Some(action) = Action::from_uuid(uuid) else {
                    return vec![note(&format!("willAppear einer unbekannten Aktion: {uuid}"))];
                };
                let controller = if payload["controller"].as_str() == Some("Encoder") {
                    Controller::Encoder
                } else {
                    Controller::Keypad
                };
                // A key of an older shipped profile gets its new game action, kept by the Stream Deck program; a key
                // in a multi action has no place of its own.
                let device = message["device"].as_str().unwrap_or("");
                let kind = self.devices.iter().find(|d| d.id == device).map(|d| d.kind);
                let updated = updated_settings(&payload["settings"], self.lang()).or_else(|| {
                    let kind = kind.filter(|_| payload["isInMultiAction"] != true)?;
                    place_updated_settings(&payload["settings"], kind, &payload["coordinates"], self.lang())
                });
                let opener = action == Action::OpenProfile;
                if !opener {
                    self.switch_seen(device);
                }
                // A key that carries the edition of the plugin proves that profile is on this device.
                let proof = payload["settings"]["profil"]
                    .as_str()
                    .and_then(|p| crate::pack::packed_profile(p, self.edition))
                    .filter(|profile| {
                        crate::pack::profile_of(profile, self.edition).is_some_and(|(made_for, base, _)| {
                            // A key copied to another kind of device proves nothing there.
                            kind == Some(made_for) && payload["settings"]["ausgabe"] == edition_for(base, self.edition)
                        })
                    });
                let installed = proof.and_then(|profile| self.remember_profile(device, &profile));
                let now = self.now();
                let offer_done = !opener
                    && self
                        .offer_waiting
                        .as_ref()
                        .is_some_and(|(waiting, at)| waiting == device && now.duration_since(*at) >= OFFER_SETTLED);
                if offer_done {
                    self.offer_waiting = None;
                }
                let key = Key {
                    action,
                    settings: updated.clone().unwrap_or_else(|| payload["settings"].clone()),
                    device: device.to_string(),
                    controller,
                    page: self.page_shown(device),
                };
                let line = format!("willAppear {} {context} Gerät {} {:?}", action.id(), key.device, controller);
                if !opener && !self.has_keys(device) {
                    let away = self.empty_since.remove(device).map(|at| now.saturating_duration_since(at));
                    if away.is_none_or(|gap| gap >= ENTRY_GAP) {
                        self.entering.push(device.to_string());
                    }
                }
                let column = key.settings.clone();
                self.keys.insert(context.clone(), key);
                self.shown.remove(&context);
                let mut out = vec![note(&line), event("setTitle", &context, json!({"title": ""}))];
                out.extend(installed);
                out.extend(self.reach_goal(device, &column));
                out.extend(self.first_page(device, &column));
                if let Some(settings) = updated {
                    out.push(note(&format!("Taste {context} auf den neuen Stand gebracht")));
                    out.push(event("setSettings", &context, settings));
                }
                out.extend(self.draw(&context));
                out.extend(self.report_game_actions(verse));
                if offer_done {
                    out.extend(self.offer_profiles(verse));
                }
                out
            }
            "willDisappear" => {
                let mut out = self.release(&context, verse);
                if let Some(gone) = self.keys.remove(&context)
                    && gone.action != Action::OpenProfile
                    && !self.has_keys(&gone.device)
                {
                    self.entering.retain(|d| *d != gone.device);
                    self.end_sent.remove(&gone.device);
                    self.empty_since.insert(gone.device, self.now());
                }
                self.shown.remove(&context);
                self.motion.remove(&context);
                self.dial_waiting.remove(&context);
                self.guarded.remove(&context);
                self.tab_press.remove(&context);
                self.hold_hint.remove(&context);
                self.vitals_alarm.remove(&context);
                out.extend(self.report_game_actions(verse));
                out
            }
            "didReceiveSettings" => {
                if let Some(key) = self.keys.get_mut(&context) {
                    // A new start tab shows at once, also on a dial that was turned to another tab before.
                    if key.settings["startreiter"] != payload["settings"]["startreiter"] {
                        self.panel_tab.remove(&context);
                    }
                    key.settings = payload["settings"].clone();
                }
                self.shown.remove(&context);
                let mut out = self.draw(&context);
                out.extend(self.report_game_actions(verse));
                out
            }
            "keyDown" => {
                // A step of a multi action may be pressed without having appeared: the message itself says what it is.
                let known = self.keys.get(&context);
                let action = message["action"].as_str().and_then(Action::from_uuid).or_else(|| known.map(|k| k.action));
                if action == Some(Action::OpenProfile) {
                    let device =
                        message["device"].as_str().map(String::from).or_else(|| known.map(|k| k.device.clone()));
                    return self.open_profile(&context, &device.unwrap_or_default());
                }
                self.press(&context, verse)
            }
            "keyUp" => self.release(&context, verse),
            "dialDown" => self.dial_press(&context, Phase::Down, verse),
            "dialUp" => self.dial_press(&context, Phase::Up, verse),
            "touchTap" => {
                // A tap on the field of a dial "Zahlen" goes on to the next figure.
                if let Some(key) = self.keys.get(&context).filter(|k| k.action == Action::Numbers).cloned() {
                    return self.turn_values(&context, key, 1);
                }
                // The left third acts like turning down (−), the right third like turning up (+), the middle goes
                // on to the next tab.
                let x = payload["tapPos"][0].as_f64().unwrap_or(0.0);
                let third = f64::from(crate::paint::DIAL_WIDTH) / 3.0;
                if x < third {
                    return self.dial_turn(&context, -1, verse);
                }
                if x > 2.0 * third {
                    return self.dial_turn(&context, 1, verse);
                }
                if let Some(out) = self.game_tab_tap(&context) {
                    return out;
                }
                self.panel_tap(&context)
            }
            "dialRotate" => {
                let ticks = payload["ticks"].as_i64().unwrap_or(0);
                self.dial_turn(&context, ticks, verse)
            }
            "propertyInspectorDidAppear" => self.inspector(&context),
            "sendToPlugin" => self.inspector_asked(&context, payload, verse),
            "deviceDidConnect" | "deviceDidChange" => {
                let info = &message["deviceInfo"];
                let device = Device {
                    id: message["device"].as_str().unwrap_or("").to_string(),
                    kind: info["type"].as_u64().unwrap_or(u64::MAX),
                    name: info["name"].as_str().unwrap_or("").to_string(),
                    size: info["size"]["columns"].as_u64().zip(info["size"]["rows"].as_u64()),
                };
                let size = device.size.map_or(String::new(), |(columns, rows)| format!(" {columns}×{rows}"));
                let line = format!("Gerät {} Typ {} „{}“{size}", device.id, device.kind, device.name);
                self.take_size(&device);
                self.devices.retain(|d| d.id != device.id);
                self.devices.push(device);
                let mut out = vec![note(&line)];
                out.extend(self.offer_profiles(verse));
                out.extend(self.report_game_actions(verse));
                out
            }
            "deviceDidDisconnect" => {
                let id = message["device"].as_str().unwrap_or("");
                self.devices.retain(|d| d.id != id);
                Vec::new()
            }
            "didReceiveGlobalSettings" => {
                let settings = &payload["settings"];
                self.offered = settings["profil_angeboten"]
                    .as_array()
                    .map(|list| list.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                    .unwrap_or_default();
                self.global = if settings.is_object() { settings.clone() } else { json!({}) };
                self.global_read = true;
                let mut out = self.take_scheme(crate::paint::Scheme::from_settings(settings));
                out.extend(self.offer_profiles(verse));
                out
            }
            "applicationDidLaunch" => {
                // The launcher computes shaders with the program of the game; that run is not the game.
                if payload["application"].as_str().is_some_and(|a| a.eq_ignore_ascii_case(GAME_PROGRAM)) {
                    self.shader_run = (self.game_seen)() == Some(Some(versekit_core::game_start::Seen::ShaderRun));
                    if !self.shader_run {
                        self.launch_seen = true;
                        self.game_starts();
                    }
                }
                Vec::new()
            }
            "applicationDidTerminate" => {
                let ended = payload["application"].as_str().unwrap_or("");
                let shaders_only = std::mem::take(&mut self.shader_run) && !self.game_on;
                if ended.eq_ignore_ascii_case(GAME_PROGRAM) && !shaders_only {
                    self.leave_after_game()
                } else {
                    Vec::new()
                }
            }
            "systemDidWakeUp" => {
                self.shown.clear();
                self.redraw_all()
            }
            _ => Vec::new(),
        }
    }

    /// Asks VerseKit for the state; redraws what changed.
    pub fn poll(&mut self, verse: &mut dyn Verse) -> Vec<Value> {
        let mut out = self.poll_state(verse);
        out.extend(self.follow_missed_end());
        out
    }

    fn poll_state(&mut self, verse: &mut dyn Verse) -> Vec<Value> {
        let since = if self.missing.is_none() { self.state.as_ref().map(|s| s.rev) } else { None };
        let before_lang = self.lang();
        let was_away = self.missing.is_some() || self.state.is_none();
        match verse.state(since) {
            // A device whose offer waited for the one before gets it once the wait is over.
            Ok(None) if self.offer_waiting.is_some() => return self.offer_profiles(verse),
            Ok(None) => return Vec::new(),
            Ok(Some(state)) => {
                // The switch that shows the keys is kept with the table: the deck looks the same without VerseKit.
                let shown = state.get(streamdeck::FIELD_KEYS_SHOWN).and_then(Value::as_bool);
                if let Some(shown) = shown
                    && shown != self.table.keys_shown
                {
                    self.table.keys_shown = shown;
                    if let Some(file) = &self.table_file {
                        self.table.save(file);
                    }
                }
                let auto = state.get(streamdeck::FIELD_AUTO_PROFILE).and_then(Value::as_bool);
                if let Some(auto) = auto
                    && auto != self.table.auto_profile
                {
                    self.table.auto_profile = auto;
                    if let Some(file) = &self.table_file {
                        self.table.save(file);
                    }
                }
                let running = streamdeck::Readiness::of(&state).is_some_and(|r| r.game_runs);
                if running && !self.game_running {
                    self.game_starts();
                }
                self.game_running = running;
                self.state = Some(state);
                self.missing = None;
                if was_away {
                    // VerseKit may have started anew and knows nothing of the keys, nor of this plugin.
                    self.reported.clear();
                    self.told_hint = None;
                    self.told_devices = None;
                    self.told_numbers = None;
                    self.bindings_mark = None;
                    let _ = verse.command(&Command::PluginVersion(crate::pack::version()));
                }
            }
            Err(missing) => {
                let mut out = Vec::new();
                if self.missing.as_ref() != Some(&missing) {
                    out.push(note(&format!("VerseKit antwortet nicht: {missing:?}")));
                    self.missing = Some(missing);
                }
                if self.read_own() || !out.is_empty() {
                    self.record_series();
                    out.extend(self.redraw_all());
                }
                return out;
            }
        }
        self.read_own();
        let mut out = Vec::new();
        if was_away {
            out.push(note("VerseKit antwortet"));
        }
        // Whether the telemetry and the balance in it reach the plugin, once per change: the log tells where the
        // balance stopped when a key shows none.
        if let Some((kind, text)) = self.state.as_ref().map(telemetry_note)
            && self.telemetry_noted != Some(kind)
        {
            out.push(note(&text));
            self.telemetry_noted = Some(kind);
        }
        out.extend(self.follow_page_wish(was_away));
        let mark = self.state.as_ref().and_then(|s| s.get("belegung_stand")).and_then(Value::as_str).map(String::from);
        if self.missing.is_none() && mark != self.bindings_mark {
            self.load_bindings(verse);
            self.bindings_mark = mark;
        }
        if before_lang != self.lang() {
            self.shown.clear();
        }
        self.record_series();
        out.extend(self.redraw_all());
        if self.missing.is_none() {
            out.extend(self.report_game_actions(verse));
            out.extend(self.offer_profiles(verse));
        }
        out
    }

    fn load_bindings(&mut self, verse: &mut dyn Verse) {
        let Ok(value) = verse.bindings() else { return };
        // The plugin keeps the keys of the player and the names of the game, to press them while VerseKit is closed.
        let mut table = crate::table::Table::from_bindings(&value, self.lang());
        table.keys_shown = self.table.keys_shown;
        if !table.entries.is_empty() && table != self.table {
            if let Some(file) = &self.table_file {
                table.save(file);
            }
            self.table = table;
        }
        self.switched_off = value[streamdeck::FIELD_SWITCHED_OFF]
            .as_array()
            .map(|names| names.iter().filter_map(|n| n.as_str().map(String::from)).collect())
            .unwrap_or_default();
        self.bindings = value["aktionen"]
            .as_array()
            .map(|list| {
                list.iter()
                    .filter_map(|item| {
                        let id = item["id"].as_str()?.to_string();
                        let binding = Binding {
                            kind: item["art"].as_str().unwrap_or("unbekannt").to_string(),
                            key: item["taste"].as_str().unwrap_or("").to_string(),
                            unsafe_key: item["unsicher"].as_bool().unwrap_or(false),
                            name: item["name"].as_str().unwrap_or(&id).to_string(),
                            group: item["gruppe"].as_str().unwrap_or("").to_string(),
                            map: item["karte"].as_str().unwrap_or("").to_string(),
                        };
                        Some((id, binding))
                    })
                    .collect()
            })
            .unwrap_or_default();
    }

    fn redraw_all(&mut self) -> Vec<Value> {
        let contexts: Vec<String> = self.keys.keys().cloned().collect();
        contexts.iter().flat_map(|c| self.draw(c)).collect()
    }

    /// What the field of a dial shows now: its look as a key, in the picture of its series it stands at.
    fn dial_look(&self, context: &str, look: &Look) -> crate::render::DialLook {
        let warning =
            look.badge.as_ref().filter(|b| matches!(b.tone, Tone::Warning | Tone::Error)).map(|b| b.word.clone());
        let motion = self.motion.get(context).and_then(|(frames, at, _)| frames.get(*at).copied()).unwrap_or_default();
        let game = self.keys.get(context).filter(|k| matches!(k.action, Action::GameAction | Action::Emote));
        let actions = game.map(Self::game_actions).unwrap_or_default();
        // A dial of the faces of the shield in a ship with a bubble shield: the word in place of the symbol.
        let bubble = game.is_some() && self.moves_bubble_faces(&actions);
        // The value of the telemetry the dial shows: a switch as the ring full or dimmed, anything else as its short
        // text in place of the symbol. Without telemetry nothing, and the dial looks as it does without.
        let state = self.values();
        let shown = game.and_then(|k| streamdeck::shown_value(&k.settings, &actions));
        let on = shown.as_deref().and_then(|v| state.and_then(|s| streamdeck::telemetry_on(s, v)));
        let value = match (bubble, on, shown.as_deref()) {
            (true, _, _) => Some(self.t("sd_z_rundum")),
            (false, None, Some(v)) => state.and_then(|s| streamdeck::telemetry_of(s, v)).map(|(text, _)| match v {
                "ort" => crate::paint::place_on_dial(&text),
                _ => text,
            }),
            _ => None,
        };
        // A dial with tabs says which tab it stands at.
        let tabs = self.keys.get(context).map_or(0, |k| Self::game_tabs(k).len());
        let label = if tabs >= 2 {
            let at = self.panel_tab.get(context).copied().unwrap_or(0).min(tabs - 1);
            format!("{} {}/{}", look.label, at + 1, tabs)
        } else {
            look.label.clone()
        };
        crate::render::DialLook {
            label,
            icon: look.icon,
            // One main colour for every dial; red and orange stand for warnings only.
            colour: "gruen",
            value,
            on,
            warning,
            energy: self.keys.get(context).is_some_and(|k| k.settings["energie"] == true),
            motion,
            hold: look.hold,
        }
    }

    /// What an info dial shows, from the state VerseKit gives: the contested zones (the time to the next change of
    /// the hangar as a clock, and whether it is open) or whether all is ready (the game, the log, the keys). A dash
    /// where VerseKit gives nothing.
    fn info_look(&self, action: Action) -> crate::render::InfoLook {
        let none = || "—".to_string();
        let state = self.values();
        match action {
            Action::Contested => {
                let cycle = state.and_then(|s| s.get("contested"));
                let phase = cycle.and_then(streamdeck::hangar_phase);
                let value = cycle.and_then(|c| c["sekunden"].as_u64()).map_or_else(none, streamdeck::clock);
                let (line, tone) = match phase {
                    Some(phase) => {
                        let open = phase == versekit_core::contested::Phase::Open;
                        (self.t(streamdeck::phase_word(phase)), if open { Tone::Accent } else { Tone::Muted })
                    }
                    None => (self.t("sd_z_keine"), Tone::Muted),
                };
                crate::render::InfoLook {
                    label: self.t("sd_info_contested"),
                    colour: "seite",
                    value,
                    line,
                    tone,
                    share: None,
                }
            }
            // The game tells the money only with its telemetry: nothing is made up before.
            Action::Wallet => match state.and_then(|s| streamdeck::telemetry_of(s, "konto")) {
                Some((value, _)) => crate::render::InfoLook {
                    label: self.t("sd_info_konto"),
                    colour: "gruen",
                    value,
                    line: self.t("sd_a_konto"),
                    tone: if state.is_some_and(|s| streamdeck::telemetry_old(s, "konto")) {
                        Tone::Muted
                    } else {
                        Tone::Accent
                    },
                    share: None,
                },
                None => crate::render::InfoLook {
                    label: self.t("sd_info_konto"),
                    colour: "gruen",
                    value: none(),
                    line: self.t("sd_info_ab_telemetrie"),
                    tone: Tone::Muted,
                    share: None,
                },
            },
            Action::Ship => {
                let (value, line, tone) = match state.and_then(streamdeck::ship_of) {
                    Some(name) => (name, self.t("sd_info_zuletzt"), Tone::Accent),
                    None => (none(), self.t("sd_info_kein_schiff"), Tone::Muted),
                };
                crate::render::InfoLook {
                    label: self.t("sd_info_schiff"),
                    colour: "gruen",
                    value,
                    line,
                    tone,
                    share: None,
                }
            }
            // The health comes only with the telemetry of the game: before it, nothing is made up.
            Action::Health => {
                let (value, line, tone) = match state.and_then(streamdeck::health_of) {
                    Some(percent) => {
                        let (word, tone) = health_level(percent);
                        (format!("{percent} %"), self.t(word), tone)
                    }
                    None => (none(), self.t("sd_info_ab_telemetrie"), Tone::Muted),
                };
                crate::render::InfoLook {
                    label: self.t("sd_info_gesundheit"),
                    colour: "gruen",
                    value,
                    line,
                    tone,
                    share: None,
                }
            }
            _ => {
                let label = self.t("sd_info_status");
                let Some(ready) = state.and_then(streamdeck::Readiness::of) else {
                    return crate::render::InfoLook {
                        label,
                        colour: "gruen",
                        value: none(),
                        line: self.t("sd_z_getrennt"),
                        tone: Tone::Warning,
                        share: None,
                    };
                };
                let value = self.t(if ready.game_runs { "sd_info_spiel" } else { "sd_info_kein_spiel" });
                let mut problems = Vec::new();
                if ready.log_found == Some(false) {
                    problems.push(self.t("sd_info_log_fehlt"));
                }
                match ready.keys_missing {
                    0 => {}
                    1 => problems.push(self.t("sd_info_tasten_1")),
                    n => problems.push(language::tf_in(self.lang(), "sd_info_tasten", &[("0", n.to_string().into())])),
                }
                let (line, tone) = if problems.is_empty() {
                    (self.t("sd_info_bereit"), Tone::Accent)
                } else {
                    (problems.join(" · "), Tone::Warning)
                };
                crate::render::InfoLook { label, colour: "gruen", value, line, tone, share: None }
            }
        }
    }

    /// The values a dial "Telemetriewert" turns through now ([`streamdeck::dial_values_shown`]).
    fn dial_values(&self, key: &Key) -> Vec<String> {
        if key.action == Action::Numbers {
            return streamdeck::number_values(&key.settings);
        }
        let state = self.values();
        streamdeck::dial_values_shown(&key.settings, key.page.as_deref(), state)
    }

    /// What a dial "Telemetriewert" shows: the name of the value it stands at, the value large, a bar for a share
    /// and otherwise its place in the list of the dial. A dash while the game sends nothing.
    /// The bar of a key "Telemetriewert" as the dial draws it for the same value: the share in the colour of its level,
    /// or the colour scale with its mark; `None` for any other key, a value without either, or without telemetry.
    fn telemetry_key_bar(&self, key: &Key) -> Option<crate::render::Bar> {
        if key.action != Action::Telemetry || key.controller != Controller::Keypad {
            return None;
        }
        let state = self.values()?;
        let chosen = key.settings[streamdeck::SETTING_VALUE].as_str().unwrap_or(streamdeck::SUGGESTED_KEYS[0]);
        let (_, share) = streamdeck::telemetry_of(state, chosen)?;
        telemetry_bar(share, streamdeck::telemetry_gauge(state, chosen))
    }

    /// The figure a key "Zahlen" shows, or a dial "Zahlen" stands at.
    fn number_chosen(&self, key: &Key) -> String {
        if key.controller != Controller::Encoder {
            return streamdeck::number_chosen(&key.settings);
        }
        let values = self.dial_values(key);
        let at = key.settings[streamdeck::SETTING_AT].as_u64().unwrap_or(0) as usize % values.len().max(1);
        values.get(at).cloned().unwrap_or_else(|| streamdeck::SUGGESTED_NUMBER.to_string())
    }

    /// The text of a figure and whether it is an estimate, from the state; `None` while VerseKit has none.
    fn number_text(&self, id: &str) -> Option<(String, bool)> {
        let state = self.values()?;
        streamdeck::number_of(state, id, self.lang())
    }

    /// What a dial "Zahlen" shows: the name of the figure it stands at, the figure large ("ca." in front of an
    /// estimate) and its place in the list of the dial; a dash while VerseKit sends none.
    fn numbers_dial_look(&self, key: &Key) -> crate::render::InfoLook {
        let values = self.dial_values(key);
        let at = key.settings[streamdeck::SETTING_AT].as_u64().unwrap_or(0) as usize % values.len().max(1);
        let chosen = self.number_chosen(key);
        let label = self.t(streamdeck::number_name_key(&chosen));
        match self.number_text(&chosen) {
            Some((text, _)) => crate::render::InfoLook {
                label,
                colour: "gruen",
                tone: if text.starts_with('-') { Tone::Error } else { Tone::Accent },
                value: text.replacen('-', "−", 1),
                line: format!("{}/{}", at + 1, values.len()),
                share: None,
            },
            None => crate::render::InfoLook {
                label,
                colour: "gruen",
                value: "—".to_string(),
                line: self.t("sd_info_ab_telemetrie"),
                tone: Tone::Muted,
                share: None,
            },
        }
    }

    fn telemetry_dial_look(&self, key: &Key) -> crate::render::InfoLook {
        let values = self.dial_values(key);
        let at = key.settings[streamdeck::SETTING_AT].as_u64().unwrap_or(0) as usize % values.len().max(1);
        let chosen = values.get(at).map_or("", String::as_str);
        let label = catalog::entry(chosen).map(|e| e.short_name_in(self.lang())).unwrap_or_default();
        let state = self.values();
        let place = format!("{}/{}", at + 1, values.len());
        match state.and_then(|s| streamdeck::telemetry_of(s, chosen)) {
            Some((value, share)) => {
                let gauge = state.and_then(|s| streamdeck::telemetry_gauge(s, chosen));
                let share = telemetry_bar(share, gauge);
                // A heading: the degrees large, the direction below them in place of the place in the list.
                match state.and_then(|s| streamdeck::telemetry_direction(s, chosen)) {
                    Some(direction) => {
                        let degrees = value.split_whitespace().next().unwrap_or(&value).to_string();
                        crate::render::InfoLook {
                            label,
                            colour: "gruen",
                            value: degrees,
                            line: direction,
                            tone: Tone::Accent,
                            share,
                        }
                    }
                    None => {
                        let warning = Self::warning_tone(state, chosen).map(signal_look);
                        let (tone, colour) = warning.unwrap_or((Tone::Accent, "gruen"));
                        crate::render::InfoLook {
                            label,
                            colour,
                            value: if chosen == "ort" { crate::paint::place_on_info(&value) } else { value },
                            line: place,
                            tone,
                            share,
                        }
                    }
                }
            }
            None => crate::render::InfoLook {
                label,
                colour: "gruen",
                value: "—".to_string(),
                line: self.t("sd_info_ab_telemetrie"),
                tone: Tone::Muted,
                share: None,
            },
        }
    }

    /// What the objective dial shows: the running contract it stands at (the last one where the list got shorter).
    fn objective_look(&self, context: &str) -> crate::render::ObjectiveLook {
        let head = self.t("sd_auftrag_kopf");
        let cards = self.state.as_ref().map(streamdeck::contracts_of).unwrap_or_default();
        let Some(last) = cards.len().checked_sub(1) else {
            return crate::render::ObjectiveLook { head, text: self.t("sd_auftrag_keiner"), stand: None };
        };
        let card = &cards[self.contract_at.get(context).copied().unwrap_or(0).min(last)];
        let stand = card.step_now().map(|(now, all)| {
            language::tf_in(
                self.lang(),
                "sd_auftrag_stand",
                &[("0", now.to_string().into()), ("1", all.to_string().into())],
            )
        });
        crate::render::ObjectiveLook { head, text: card.objective.clone().unwrap_or_else(|| card.title.clone()), stand }
    }

    /// May a dial get another picture now? At most [`DIAL_RATE`] within one second.
    fn dial_may_send(&mut self, context: &str, now: Instant) -> bool {
        let sent = self.dial_sent.entry(context.to_string()).or_default();
        while sent.front().is_some_and(|at| now.duration_since(*at) >= Duration::from_secs(1)) {
            sent.pop_front();
        }
        if sent.len() >= DIAL_RATE {
            return false;
        }
        sent.push_back(now);
        true
    }

    /// The picture of one key, sent only when it changed.
    fn draw(&mut self, context: &str) -> Vec<Value> {
        let Some(mut look) = self.look_of(context) else { return Vec::new() };
        // A dangerous game action: the ring of its hold, and „HALTEN“ in the colour of warnings when let go too early.
        look.hold = self.hold_progress(context);
        if self.hold_hint.contains_key(context) {
            look.badge = self.badge("sd_z_halten", true, Tone::Warning);
        }
        let panel = self.panel_picture(context);
        let Some(key) = self.keys.get(context) else { return Vec::new() };
        let colours = crate::paint::KeyColours::of(&self.scheme, &key.settings);
        if key.controller == Controller::Encoder {
            let picture = match key.action {
                action if action.is_panel() => panel.unwrap_or_default(),
                Action::Objective => crate::paint::objective_png_in(&self.objective_look(context), &colours),
                Action::Contested | Action::Status | Action::Wallet | Action::Ship | Action::Health => {
                    crate::paint::info_png_in(&self.info_look(key.action), &colours)
                }
                Action::Telemetry => crate::paint::info_png_in(&self.telemetry_dial_look(key), &colours),
                Action::Numbers => crate::paint::info_png_in(&self.numbers_dial_look(key), &colours),
                _ => match self.dial_picture(context) {
                    Some(picture) => self.dial_png(&picture, &colours),
                    None => crate::paint::dial_png_in(&self.dial_look(context, &look), &colours),
                },
            };
            let url = crate::paint::data_url(&picture);
            if self.shown.get(context) == Some(&url) {
                self.dial_waiting.remove(context);
                return Vec::new();
            }
            let now = self.now();
            if !self.dial_may_send(context, now) {
                self.dial_waiting.insert(context.to_string());
                return Vec::new();
            }
            self.dial_waiting.remove(context);
            self.shown.insert(context.to_string(), url.clone());
            return vec![event("setFeedback", context, json!({crate::pack::DIAL_PICTURE: url}))];
        }
        // A key with the picture of the player (`eigenes_bild`) is never painted: one setImage without a picture gives
        // the key back its own picture, after that it stays untouched.
        if key.settings["eigenes_bild"].as_bool() == Some(true) {
            if self.shown.get(context).is_some_and(String::is_empty) {
                return Vec::new();
            }
            self.shown.insert(context.to_string(), String::new());
            return vec![event("setImage", context, json!({"target": 0}))];
        }
        // A page switch key of the page it stands on (`aktiv`, set by the profile) shows the bar of the page shown.
        let here = key.action == Action::PageSwitch && key.settings["aktiv"] == true;
        let gauge = self.telemetry_key_bar(key);
        // A key of the new deck (a value, a lamp, a switch with a reported state, a page with dots) has its own face.
        let picture = self
            .face_png(context, &colours)
            .unwrap_or_else(|| crate::paint::png_gauged(&look, key.action, &colours, here, gauge.as_ref()));
        let url = crate::paint::data_url(&picture);
        if self.shown.get(context) == Some(&url) {
            return Vec::new();
        }
        let first = self.shown.insert(context.to_string(), url.clone()).is_none();
        let mut out = vec![event("setImage", context, json!({"image": url, "target": 0}))];
        if first {
            out.push(note(&format!(
                "setImage {} {context}: {} Zeichen, Symbol {}",
                key.action.id(),
                url.len(),
                look.icon
            )));
        }
        out
    }

    fn badge(&self, key: &str, filled: bool, tone: Tone) -> Option<Badge> {
        Some(Badge { word: self.t(key), filled, tone })
    }

    /// The name on a key: the short one (`sd_k_<id>`) where a key shows a state below it, so the name keeps its
    /// letters of 18 pixels; otherwise the name of the action.
    fn key_label(&self, action: Action) -> String {
        language::text_in(self.lang(), &format!("sd_k_{}", action.id()))
            .map(String::from)
            .unwrap_or_else(|| self.t(&action.label_key()))
    }

    /// What a key shows now.
    pub fn look(&self, key: &Key) -> Look {
        let action = key.action;
        let mut look = Look {
            icon: action.icon(),
            icon_tone: Tone::Accent,
            label: self.key_label(action),
            badge: None,
            colour: None,
            hold: None,
        };
        if matches!(action, Action::GameAction | Action::Emote) {
            self.game_style(key, &mut look);
            Self::profile_look(key, &mut look);
        }
        // A page switch works without VerseKit; on a device whose profile is not linked to the plugin it says so.
        if action == Action::PageSwitch {
            Self::profile_look(key, &mut look);
            if self.unlinked.contains(&key.device) {
                look.icon_tone = Tone::Warning;
                look.badge = self.badge("sd_z_nicht_verbunden", false, Tone::Warning);
            }
            return look;
        }
        // It opens the profile also without VerseKit.
        if action == Action::OpenProfile {
            return look;
        }
        // The version the plugin came with, also without VerseKit.
        if action == Action::Version {
            look.badge = Some(Badge {
                word: streamdeck::version_word(env!("CARGO_PKG_VERSION")),
                filled: false,
                tone: Tone::Muted,
            });
            return look;
        }
        if self.offline() {
            // A game action needs no VerseKit: its name and key come from the table the plugin keeps.
            if matches!(action, Action::GameAction | Action::Emote) {
                self.game_look(key, &mut look);
                return look;
            }
            // Nor does a value of the game, while the plugin reads it itself.
            if !(Self::shows_the_game(action) && self.values().is_some()) {
                look.icon = "unplug";
                look.icon_tone = Tone::Warning;
                look.badge = self.badge("sd_z_getrennt", false, Tone::Warning);
                return look;
            }
        }
        let Some(state) = self.values() else { return look };
        match action {
            Action::Overlay => {
                let on = state.flag("overlay").unwrap_or(false);
                look.badge = self.on_off(on, "sd_z_an", "sd_z_aus");
            }
            Action::Main => {
                // ZU (white): a press opens; HINTEN (yellow): a press brings it to the front; OFFEN (green): a
                // press closes. The word says what the press does.
                let window =
                    state.get("hauptfenster").and_then(Value::as_str).and_then(streamdeck::MainWindow::from_id);
                look.badge = match window.unwrap_or(streamdeck::MainWindow::Closed) {
                    streamdeck::MainWindow::Closed => self.badge("sd_z_zu", false, Tone::Muted),
                    streamdeck::MainWindow::Behind => self.badge("sd_z_hinten", true, Tone::Warning),
                    streamdeck::MainWindow::Front => self.badge("sd_z_offen", true, Tone::Accent),
                };
            }
            Action::MiningScanner | Action::ClickThrough | Action::Sounds | Action::AutoPage | Action::StickyNotes => {
                let on = state.get(action.id()).and_then(|v| v["an"].as_bool()).unwrap_or(false);
                look.badge = self.on_off(on, "sd_z_an", "sd_z_aus");
            }
            Action::Refinery => {
                let jobs = state.get("raffinerie");
                let count = jobs.and_then(|j| j["anzahl"].as_u64()).unwrap_or(0);
                let done = jobs.and_then(|j| j["fertig"].as_u64()).unwrap_or(0);
                let next = jobs.and_then(|j| j["naechste"].as_u64());
                if count == 0 {
                    look.badge = self.badge("sd_z_keine", false, Tone::Muted);
                } else if done > 0 {
                    look.badge = self.badge("sd_z_fertig", true, Tone::Accent);
                } else if let Some(seconds) = next {
                    look.label = language::tf_in(self.lang(), "sd_z_bis", &[("0", duration(seconds).into())]);
                    look.badge = Some(Badge {
                        word: language::tf_in(self.lang(), "sd_z_auftraege", &[("0", count.to_string().into())]),
                        filled: false,
                        tone: Tone::Muted,
                    });
                }
            }
            Action::Page => {
                let page = key.settings["seite"].as_str().unwrap_or("");
                if page.is_empty() {
                    look.badge = self.badge("sd_ga_waehlen", false, Tone::Muted);
                } else if streamdeck::page_allowed(page) {
                    look.label = self.t(page);
                    look.icon = page_icon(page);
                } else {
                    look.icon = "triangle-alert";
                    look.icon_tone = Tone::Error;
                    look.label = self.t("sd_z_unbekannt");
                }
            }
            Action::Contested => match state.get("contested") {
                Some(cycle) => {
                    // The name stays; below it the time left and the state: „55 min · OFFEN“.
                    let seconds = cycle["sekunden"].as_u64().unwrap_or(0);
                    let badge = match streamdeck::hangar_phase(cycle) {
                        Some(versekit_core::contested::Phase::Open) => self.badge("sd_z_offen", true, Tone::Accent),
                        Some(phase) => self.badge(streamdeck::phase_word(phase), false, Tone::Muted),
                        None => self.badge("sd_z_keine", false, Tone::Muted),
                    };
                    look.badge = badge.map(|b| Badge { word: format!("{} · {}", duration(seconds), b.word), ..b });
                }
                None => look.badge = self.badge("sd_z_keine", false, Tone::Muted),
            },
            Action::Wallet => {
                look.badge = match streamdeck::telemetry_of(state, "konto") {
                    // An older value (the game does not tell it for a moment) is shown muted.
                    Some((word, _)) if streamdeck::telemetry_old(state, "konto") => {
                        Some(Badge { word, filled: false, tone: Tone::Muted })
                    }
                    Some((word, _)) => Some(Badge { word, filled: true, tone: Tone::Accent }),
                    None => self.badge("sd_z_ab", false, Tone::Muted),
                };
            }
            // The figure the player chose: its name and the figure; a loss in red.
            Action::Numbers => {
                let chosen = self.number_chosen(key);
                look.label = self.t(streamdeck::number_name_key(&chosen));
                look.badge = match self.number_text(&chosen) {
                    Some((text, _)) => Some(Badge {
                        tone: if text.starts_with('-') { Tone::Error } else { Tone::Accent },
                        word: text.replacen('-', "−", 1),
                        filled: true,
                    }),
                    None => self.badge("sd_z_ab", false, Tone::Muted),
                };
            }
            Action::Health => match streamdeck::health_of(state) {
                Some(percent) => {
                    let (_, tone) = health_level(percent);
                    look.badge = Some(Badge { word: format!("{percent} %"), filled: tone == Tone::Accent, tone });
                }
                None => look.badge = self.badge("sd_z_ab", false, Tone::Muted),
            },
            Action::GameAction | Action::Emote => self.game_look(key, &mut look),
            // The value the player chose for the key: its symbol, its name and the value; „ab 5.0“ without it.
            Action::Telemetry => {
                let chosen = key.settings[streamdeck::SETTING_VALUE].as_str().unwrap_or(streamdeck::SUGGESTED_KEYS[0]);
                if let Some(entry) = catalog::entry(chosen) {
                    look.label = entry.short_name_in(self.lang());
                    // The symbol as the reading calls for it (the stars of the CrimeStat), else the one of the value.
                    let symbol = streamdeck::telemetry_symbol(state, chosen);
                    look.icon = symbol.as_deref().and_then(crate::render::known_icon).unwrap_or(catalog::icon(entry));
                }
                look.badge = match streamdeck::telemetry_of(state, chosen) {
                    Some((word, _)) => {
                        let word = if chosen == "ort" { crate::paint::place_on_key(&word) } else { word };
                        let tone = Self::warning_tone(Some(state), chosen).map_or(Tone::Accent, |t| signal_look(t).0);
                        Some(Badge { word, filled: true, tone })
                    }
                    None => self.badge("sd_z_ab", false, Tone::Muted),
                };
            }
            // The shield of the game with the stars of the level; "CS" and the level below it from 1, nothing at 0.
            Action::CrimeStat => {
                let symbol = streamdeck::telemetry_symbol(state, "straftat");
                let level = symbol.as_deref().and_then(versekit_core::cig_icons::crimestat_level);
                look.icon = symbol.as_deref().and_then(crate::render::known_icon).unwrap_or(Action::CrimeStat.icon());
                look.badge = match level {
                    Some(0) => None,
                    Some(level) => {
                        let word = format!("{} {level}", self.t("sd_rg_cs"));
                        Some(Badge { word, filled: true, tone: Tone::Accent })
                    }
                    None => self.badge("sd_z_ab", false, Tone::Muted),
                };
            }
            _ => {}
        }
        look
    }

    /// The look of a counted switch: on or off, with a question mark while it is only counted.
    fn counted_look(&self, context: &str, look: &mut Look) {
        let counted = self.counted.get(context).copied().unwrap_or_default();
        let word = match (counted.on, counted.sure) {
            (true, true) => "sd_z_an",
            (false, true) => "sd_z_aus",
            (true, false) => "sd_z_an_unsicher",
            (false, false) => "sd_z_aus_unsicher",
        };
        let tone = if counted.sure { Tone::Accent } else { Tone::Warning };
        look.badge =
            Some(Badge { word: self.t(word), filled: counted.on, tone: if counted.on { tone } else { Tone::Muted } });
    }

    /// The keys that show nothing but the game.
    fn shows_the_game(action: Action) -> bool {
        matches!(action, Action::Health | Action::Telemetry | Action::Vitals)
    }

    /// What a key shows now, by its context (a counted switch shows its count).
    pub fn look_of(&self, context: &str) -> Option<Look> {
        let key = self.keys.get(context)?;
        let mut look = self.look(key);
        let usable = self.missing.is_none() && self.state.is_some() && look.icon_tone != Tone::Warning;
        if Self::counts(key) && usable {
            self.counted_look(context, &mut look);
        }
        // What the game answered to a game action it refused, in a short word, for a moment.
        if let Some((word, _)) = self.reply_hint.get(context) {
            look.badge = self.badge(word, true, Tone::Warning);
        }
        Some(look)
    }

    fn on_off(&self, on: bool, on_key: &str, off_key: &str) -> Option<Badge> {
        if on { self.badge(on_key, true, Tone::Accent) } else { self.badge(off_key, false, Tone::Muted) }
    }

    /// The game actions a key presses: one on a key, up to three on a dial (left, right, push).
    fn game_actions(key: &Key) -> Vec<String> {
        let names: &[&str] = match key.controller {
            Controller::Keypad => &["aktion", "aktion_zweite"],
            Controller::Encoder => &["aktion_links", "aktion_rechts", "aktion_druck"],
        };
        names.iter().filter_map(|n| key.settings[*n].as_str()).filter(|s| !s.is_empty()).map(String::from).collect()
    }

    /// Does VerseKit trigger this game action through the telemetry of the game now, without a key?
    fn via_game(&self, action: &str) -> bool {
        // The game lists the plain names, a key may name the map in front (`seat_general.v_eject`).
        let action = action.rsplit('.').next().unwrap_or(action);
        self.values().is_some_and(|state| {
            state
                .get("spielaktion")
                .and_then(|v| v["ueber_spiel"].as_array())
                .is_some_and(|names| names.iter().any(|n| n.as_str() == Some(action)))
        })
    }

    /// Why a game action cannot be sent right now: the text key and the symbol; `None` when it can.
    fn game_block(&self, action: &str) -> Option<(&'static str, &'static str)> {
        // Through the telemetry of the game neither rights nor a key are needed.
        if self.via_game(action) {
            return None;
        }
        let Some(state) = self.state.as_ref().filter(|_| !self.offline()) else {
            // Without VerseKit: the table the plugin keeps; an action it has no key for needs VerseKit.
            let sendable =
                self.table.get(action).is_some_and(|e| versekit_core::game_keys::parse_with_mouse(&e.input).is_some());
            return (!sendable || self.local.is_none()).then_some(("sd_z_getrennt", "unplug"));
        };
        match state.get("spielaktion").and_then(|v| v["gesperrt"].as_str()) {
            Some("admin") => return Some(("sd_ga_admin", "shield-alert")),
            Some("spiel_admin") => return Some(("sd_ga_spiel_admin", "shield-alert")),
            Some(versekit_core::linux_keys::BLOCK) => return Some(("sd_ga_linux_rechte", "shield-alert")),
            _ => {}
        }
        let Some(binding) = self.bindings.get(action) else { return Some(("sd_ga_unbekannt", "circle-question-mark")) };
        match binding.kind.as_str() {
            "tastatur" => None,
            "nur_maus" => Some(("sd_ga_nur_maus", "mouse")),
            "nur_joystick" => Some(("sd_ga_nur_joystick", "joystick")),
            "nur_gamepad" => Some(("sd_ga_nur_gamepad", "gamepad-2")),
            "nicht_belegt" => Some(("sd_ga_nicht_belegt", "keyboard-off")),
            "nicht_sendbar" => Some(("sd_ga_nicht_sendbar", "triangle-alert")),
            _ => Some(("sd_ga_unbekannt", "circle-question-mark")),
        }
    }

    /// A game action that cannot be sent was pressed: the key says so; where its binding on the keyboard is missing,
    /// VerseKit opens its page of the keys, where the missing keys are put in, so a key is never silently dead.
    fn refused_game(&mut self, context: &str, reason: &str, verse: &mut dyn Verse) -> Vec<Value> {
        if MISSING_BINDING.contains(&reason) {
            let _ = verse.command(&Command::Page(streamdeck::PAGE_KEYS.into()));
        }
        vec![Self::alert(context)]
    }

    /// What a key of the profiles names itself: the short name (`name`), the symbol (`symbol`, one of the set) and
    /// the colour of its category (`farbe`). What it does not name, or names wrongly, stays as the action draws it.
    fn profile_look(key: &Key, look: &mut Look) {
        let setting = |name: &str| key.settings[name].as_str().map(str::trim).filter(|v| !v.is_empty());
        if let Some(name) = setting("name") {
            look.label = name.to_string();
        }
        if let Some(icon) = setting("symbol").and_then(crate::render::known_icon) {
            look.icon = icon;
        }
        if let Some(colour) = setting("farbe").and_then(|c| crate::paint::style().key_colour(c)) {
            look.colour = Some(colour);
        }
    }

    /// The symbol and the colour of the first game action of a key, as the profiles show that action or by its
    /// `actionmap`; the key keeps its own where it names one ([`Plugin::profile_look`] comes after).
    fn game_style(&self, key: &Key, look: &mut Look) {
        let Some(first) = Self::game_actions(key).into_iter().next() else { return };
        let map = match self.bindings.get(&first) {
            Some(binding) => binding.map.as_str(),
            None => self.table.get(&first).map_or("", |e| e.map.as_str()),
        };
        if let Some(style) = crate::game_style::of(&first, map) {
            look.icon = style.icon;
            look.colour = Some(style.colour);
        }
    }

    /// Whether the key pings or scans and the game says that the radar has no power.
    pub(super) fn radar_off(&self, key: &Key) -> bool {
        const NEEDS_RADAR: [&str; 3] = ["v_invoke_ping", "v_set_scan_mode", "v_scanning_trigger_scan"];
        Self::game_actions(key).iter().any(|a| NEEDS_RADAR.contains(&a.as_str()))
            && self.values().and_then(|s| streamdeck::telemetry_on(s, "strom_sensoren")) == Some(false)
    }

    /// The action a press of this key sends now, where it switches between two: the second while its value reads
    /// `aktion_bei`, else the first (the mode key: SCM from NAV, otherwise NAV; no known mode: the first).
    fn pressed_action<'a>(&self, key: &'a Key) -> Option<&'a str> {
        let first = key.settings["aktion"].as_str().filter(|a| !a.is_empty())?;
        let second = key.settings["aktion_zweite"].as_str().filter(|a| !a.is_empty());
        let on_second = second.is_some() && {
            let id = key.settings[streamdeck::SETTING_VALUE].as_str().unwrap_or("");
            let reading = self.values().and_then(|s| streamdeck::telemetry_choice(s, id));
            reading.is_some() && reading.as_deref() == key.settings["aktion_bei"].as_str()
        };
        Some(if on_second { second.unwrap_or(first) } else { first })
    }

    /// The one place that says what a key of the game tells beside its name: a warning, the key of the game or a
    /// quiet hint. Every drawing of a key reads it.
    fn game_note(&self, key: &Key) -> Option<GameNote> {
        let actions = Self::game_actions(key);
        let Some(first) = actions.first() else { return Some(GameNote::Choose) };
        if let Some((text, icon)) = actions.iter().find_map(|a| self.game_block(a)) {
            return Some(GameNote::Blocked(text, icon));
        }
        if self.radar_off(key) {
            return Some(GameNote::RadarOff);
        }
        // The own choice of the key (`taste_anzeigen`) goes before the choice of VerseKit for all keys, which is
        // kept while VerseKit is away.
        let wanted = key.settings["taste_anzeigen"].as_bool().unwrap_or(self.table.keys_shown);
        let pressed = self.pressed_action(key).filter(|_| key.controller == Controller::Keypad).unwrap_or(first);
        let bound = match self.bindings.get(pressed) {
            Some(binding) if !self.offline() => binding.key.clone(),
            _ => self.table.get(pressed).map_or_else(String::new, |e| {
                versekit_core::controls::input_readable(&e.input, Some(versekit_core::joysticks::Kind::Keyboard))
            }),
        };
        // The key the player asked for goes before the quiet hints.
        let shown = (wanted && !bound.is_empty()).then_some(bound);
        if shown.is_none() && Self::dangerous(key) {
            return Some(GameNote::Hold);
        }
        if shown.is_none() && actions.iter().all(|a| self.via_game(a)) {
            return Some(GameNote::ViaGame);
        }
        if actions.iter().any(|a| self.bindings.get(a).is_some_and(|b| b.unsafe_key)) {
            return Some(GameNote::Unsafe);
        }
        if self.moves_bubble_faces(&actions) {
            return Some(GameNote::Bubble);
        }
        match shown {
            Some(bound) => Some(GameNote::Key(bound)),
            None => actions.iter().all(|a| versekit_core::streamdeck::needs_weapon(a)).then_some(GameNote::NeedsWeapon),
        }
    }

    fn note_badge(&self, note: GameNote) -> Option<Badge> {
        match note {
            GameNote::Choose => self.badge("sd_ga_waehlen", false, Tone::Muted),
            GameNote::Blocked(text, _) => Some(Badge { word: self.t(text), filled: false, tone: Tone::Warning }),
            GameNote::RadarOff => self.badge("sd_z_radar_aus", false, Tone::Warning),
            GameNote::Hold => self.badge("sd_z_halten", false, Tone::Muted),
            GameNote::ViaGame => self.badge("sd_ga_ueber_spiel", false, Tone::Accent),
            GameNote::Unsafe => self.badge("sd_ga_unsicher", false, Tone::Warning),
            GameNote::Bubble => self.badge("sd_z_rundum", false, Tone::Muted),
            GameNote::Key(word) => Some(Badge { word, filled: false, tone: Tone::Muted }),
            GameNote::NeedsWeapon => self.badge("sd_z_mit_waffe", false, Tone::Muted),
        }
    }

    /// What a key of the new deck says below its face: what the game answered to a press, a warning, the key of the
    /// game where it is wanted. The quiet hints (hold, through the game) are not written there.
    pub(super) fn face_note(&self, context: &str) -> Option<Badge> {
        let key = self.keys.get(context)?;
        if key.action == Action::PageSwitch {
            let unlinked = self.unlinked.contains(&key.device);
            return unlinked.then(|| self.badge("sd_z_nicht_verbunden", false, Tone::Warning)).flatten();
        }
        if let Some((word, _)) = self.reply_hint.get(context) {
            return self.badge(word, true, Tone::Warning);
        }
        if self.hold_hint.contains_key(context) {
            return self.badge("sd_z_halten", true, Tone::Warning);
        }
        let game_key = matches!(key.action, Action::GameAction | Action::Emote);
        match self.game_note(key)? {
            GameNote::Hold | GameNote::ViaGame => None,
            // Only a key of the game waits for an action to be chosen.
            GameNote::Choose if !game_key => None,
            note => self.note_badge(note),
        }
    }

    fn game_look(&self, key: &Key, look: &mut Look) {
        let actions = Self::game_actions(key);
        if let Some(first) = actions.first() {
            // The long name of the game only where the key brings no short name of its own; without VerseKit the
            // name the table keeps, else the short name the plugin brings in the language of the table.
            let short = key.settings["name"].as_str().is_some_and(|n| !n.trim().is_empty());
            if !short {
                let kept = self.table.get(first).map(|e| e.name.clone()).filter(|n| !n.is_empty());
                let name = match self.bindings.get(first) {
                    Some(binding) if !self.offline() => Some(binding.name.clone()),
                    _ => kept.or_else(|| {
                        versekit_core::streamdeck::short_name(first, self.lang())
                            .map(|s| versekit_core::streamdeck::written(s, self.lang()))
                    }),
                };
                if let Some(name) = name {
                    look.label = self.fitted_name(first, name);
                }
            }
        }
        let Some(note) = self.game_note(key) else { return };
        match &note {
            GameNote::Blocked(_, icon) => {
                look.icon = icon;
                look.icon_tone = Tone::Warning;
            }
            GameNote::Unsafe => look.icon_tone = Tone::Warning,
            _ => {}
        }
        look.badge = self.note_badge(note);
    }

    /// The name a game action key shows: the long name of the game where it stands whole on the key
    /// ([`crate::paint::stands_whole`]), else the short name of the profiles where that stands whole; a long name
    /// without a short one stays and is shrunk or cut by the key picture.
    fn fitted_name(&self, action: &str, long: String) -> String {
        if crate::paint::stands_whole(&long) {
            return long;
        }
        let lang = self.lang();
        versekit_core::streamdeck::short_name(action, lang)
            .map(|short| versekit_core::streamdeck::written(short, lang))
            .filter(|short| crate::paint::stands_whole(short))
            .unwrap_or(long)
    }

    /// Do these game actions all move the faces of the shield, while the ship the player sits in has a bubble shield?
    fn moves_bubble_faces(&self, actions: &[String]) -> bool {
        let bubble = self.values().and_then(streamdeck::shield_of) == Some(streamdeck::ShieldKind::Bubble);
        bubble && !actions.is_empty() && actions.iter().all(|a| streamdeck::moves_shield_faces(a))
    }

    /// Writes `line` to the log of the program and lets the dial say for a moment that nothing is bound.
    fn say_not_bound(&mut self, context: &str, line: &str) -> Vec<Value> {
        let until = self.now() + REPLY_HINT;
        self.reply_hint.insert(context.to_string(), ("sd_z_nicht_belegt".to_string(), until));
        let mut out = vec![note(line)];
        self.shown.remove(context);
        out.extend(self.draw(context));
        out
    }

    fn alert(context: &str) -> Value {
        event("showAlert", context, Value::Null)
    }

    /// A key pressed.
    fn press(&mut self, context: &str, verse: &mut dyn Verse) -> Vec<Value> {
        let Some(key) = self.keys.get(context).cloned() else { return Vec::new() };
        // Without VerseKit only the game actions work: the plugin presses them itself.
        if key.action == Action::Version {
            return Vec::new();
        }
        if is_shown_area(&key) {
            let now = self.now();
            self.pressed.insert(context.to_string(), now);
            return Vec::new();
        }
        if key.action == Action::PageSwitch {
            return self.switch_by_key(context, &key);
        }
        // A value key may carry a game action (`aktion`): a press on the key sends it, the value stays on show.
        if key.action == Action::Telemetry
            && key.controller == Controller::Keypad
            && let Some(action) = self.pressed_action(&key)
        {
            return self.game_down(context, action, verse);
        }
        // The colour is the plugin's own: the next one of the palette, kept in the global settings, also offline.
        if key.action == Action::Colour {
            let next = (self.colour_chosen() + 1) % crate::draft::PALETTE.len();
            return self.colours_chosen(&json!({"farbschema": "eine", "farbe_alle": crate::draft::PALETTE[next]}));
        }
        if self.offline() && !matches!(key.action, Action::GameAction | Action::Emote) {
            // A display of the game has nothing to press, with VerseKit or without.
            return if Self::shows_the_game(key.action) { Vec::new() } else { vec![Self::alert(context)] };
        }
        let command = match key.action {
            Action::Overlay => Command::Overlay,
            Action::Main => Command::Main,
            Action::RefineryScan => Command::RefineryScan,
            Action::Blueprint => Command::Blueprint,
            Action::Stock => Command::Stock,
            Action::UnitStock => Command::UnitStock,
            Action::Search => Command::Search,
            Action::Picture => Command::Picture,
            Action::MiningScanner => Command::MiningScanner,
            Action::ClickThrough => Command::ClickThrough,
            Action::Sounds => Command::Sounds,
            Action::AutoPage => Command::AutoPage,
            Action::StickyNotes => Command::StickyNotes,
            Action::Refinery => Command::Page("hf_bergbau".into()),
            Action::Contested => Command::Page(streamdeck::PAGE_CONTESTED.into()),
            Action::Wallet => Command::Page(streamdeck::PAGE_FINANCES.into()),
            // Money opens the finances, blueprints the catalog of the blueprints.
            Action::Numbers => Command::Page(streamdeck::number_page(&self.number_chosen(&key)).into()),
            Action::Objective => Command::Page(PAGE_CONTRACT_LOG.into()),
            Action::Status => Command::Page(streamdeck::PAGE_KEYS.into()),
            Action::Ship => Command::Page(streamdeck::PAGE_SHIPS.into()),
            // Only a display: a press sends nothing to VerseKit and nothing to the game.
            Action::Health
            | Action::Version
            | Action::Colour
            | Action::Telemetry
            | Action::PageSwitch
            | Action::OpenProfile
            | Action::CrimeStat
            | Action::Pilot
            | Action::ContractCard
            | Action::Navigation
            | Action::Instruments
            | Action::ShipCard
            | Action::Performance
            | Action::VerseCard
            | Action::Vitals => {
                return Vec::new();
            }
            Action::Page => {
                let page = key.settings["seite"].as_str().unwrap_or("");
                if !streamdeck::page_allowed(page) {
                    return vec![Self::alert(context)];
                }
                Command::Page(page.to_string())
            }
            Action::BindingsFolder => Command::BindingsFolder,
            Action::GameAction | Action::Emote => {
                let Some(action) = Self::game_actions(&key).into_iter().next() else {
                    return vec![Self::alert(context)];
                };
                let now = self.now();
                if Self::dangerous(&key) {
                    return self.start_guard(context, &action, verse);
                }
                if Self::counts(&key) {
                    // A counted switch is sent when the key comes up: held long, it is set back instead.
                    if let Some((reason, _)) = self.game_block(&action) {
                        return self.refused_game(context, reason, verse);
                    }
                    self.pressed.insert(context.to_string(), now);
                    return Vec::new();
                }
                if key.action == Action::Emote {
                    self.pressed.insert(context.to_string(), now);
                }
                let Some(action) = self.transform_action(&key, action) else {
                    return Vec::new();
                };
                return self.game_down(context, &action, verse);
            }
        };
        match verse.command(&command) {
            Ok(())
                if matches!(
                    key.action,
                    Action::Overlay
                        | Action::Main
                        | Action::MiningScanner
                        | Action::ClickThrough
                        | Action::Sounds
                        | Action::AutoPage
                        | Action::StickyNotes
                ) =>
            {
                let mut out = Vec::new();
                out.extend(self.poll(verse));
                out
            }
            Ok(()) => vec![event("showOk", context, Value::Null)],
            Err(_) => vec![Self::alert(context)],
        }
    }

    /// The action a transform switch sends, as the plugin of the game maker does: deploy while retracted, retract
    /// while deployed, nothing while it moves. Without a state of the game the action of the key.
    fn transform_action(&self, key: &Key, action: String) -> Option<String> {
        if action != "v_transform_cycle" || key.settings["zustand"] != "umbau" {
            return Some(action);
        }
        let state = self.values();
        match state.and_then(|s| streamdeck::telemetry_choice(s, "umbau")).as_deref() {
            Some("tm_c_eingefahren") => Some("v_transform_deploy".into()),
            Some("tm_c_ausgefahren") => Some("v_transform_retract".into()),
            Some("tm_c_faehrt_aus" | "tm_c_faehrt_ein") => None,
            _ => Some(action),
        }
    }

    fn game_down(&mut self, context: &str, action: &str, verse: &mut dyn Verse) -> Vec<Value> {
        if let Some((reason, _)) = self.game_block(action) {
            let mut out = vec![note(&format!("Spielaktion {action} nicht gesendet: {reason}"))];
            out.extend(self.refused_game(context, reason, verse));
            return out;
        }
        let mut line = self.press_line(action);
        if self.keys.get(context).is_some_and(|key| self.reports_missing(key)) {
            line.push_str("; das Spiel meldet den Zustand als nicht eingebaut");
        }
        match self.send_game(action, Phase::Down, verse) {
            Ok(()) => {
                self.held.insert(context.to_string(), action.to_string());
                self.note_press(context);
                vec![note(&line)]
            }
            Err(_) => {
                let mut out = vec![note(&format!("{line}: Senden fehlgeschlagen")), Self::alert(context)];
                // Why it did not happen: the log says it, the key in a short word where there is one.
                if let Some(code) = self.last_refusal.take() {
                    let word = match code.as_str() {
                        "nicht_vorne" => Some("sd_z_nicht_vorn".to_string()),
                        game if game.starts_with("tm_akt_") => Some(versekit_core::telemetry::action::short_key(game)),
                        _ => None,
                    };
                    let said = if code.starts_with("tm_akt_") { self.t(&code) } else { code.clone() };
                    out.push(note(&format!("Spielaktion {action}: {said}")));
                    if let Some(word) = word {
                        let until = self.now() + REPLY_HINT;
                        self.reply_hint.insert(context.to_string(), (word, until));
                        out.extend(self.draw(context));
                    }
                }
                out
            }
        }
    }

    /// The line of the log for a game action pressed: which way it goes and the keys the table gives it, so a report
    /// of a key without effect tells the plugin from the game.
    fn press_line(&self, action: &str) -> String {
        if !self.offline() && self.via_game(action) {
            return format!("Spielaktion {action} ausgelöst (über das Spiel, keine Taste)");
        }
        let way = if self.offline() { "selbst" } else { "über VerseKit" };
        let input = self.table.get(action).map_or("keine Taste in der Tabelle", |e| e.input.as_str());
        format!("Spielaktion {action} gedrückt ({way}, {input})")
    }

    /// A dangerous game action: sent only after it was held for [`HOLD`]. The profile says so (`gefaehrlich`); where
    /// it says nothing, the action pressed decides ([`streamdeck::dangerous_by_itself`]: on a key its action, on a
    /// dial the one of the push).
    fn dangerous(key: &Key) -> bool {
        if key.action != Action::GameAction {
            return false;
        }
        if let Some(said) = key.settings["gefaehrlich"].as_bool() {
            return said;
        }
        let pressed = match key.controller {
            Controller::Keypad => "aktion",
            Controller::Encoder => "aktion_druck",
        };
        key.settings[pressed].as_str().is_some_and(streamdeck::dangerous_by_itself)
    }

    /// A dangerous game action pressed: nothing is sent yet, the ring on the key begins to fill.
    fn start_guard(&mut self, context: &str, action: &str, verse: &mut dyn Verse) -> Vec<Value> {
        if let Some((reason, _)) = self.game_block(action) {
            return self.refused_game(context, reason, verse);
        }
        let now = self.now();
        self.hold_hint.remove(context);
        self.guarded
            .insert(context.to_string(), Guarded { action: action.to_string(), since: now, sent: false, drawn: now });
        self.draw(context)
    }

    /// How far a dangerous game action held down is filled (0 to 1): its ring; `None` where none is held.
    fn hold_progress(&self, context: &str) -> Option<f32> {
        let since = self.guarded.get(context)?.since;
        let held = self.now().saturating_duration_since(since);
        Some((held.as_secs_f32() / HOLD.as_secs_f32()).min(1.0))
    }

    /// The dangerous game actions held down: once held for [`HOLD`] the action goes to the game (and is let go with
    /// the key); until then the ring is drawn anew, not more often than every [`DIAL_FRAME`].
    fn follow_guards(&mut self, verse: &mut dyn Verse) -> Vec<Value> {
        let now = self.now();
        let mut out = Vec::new();
        let contexts: Vec<String> = self.guarded.keys().cloned().collect();
        for context in contexts {
            let Some(guard) = self.guarded.get(&context).cloned() else { continue };
            if guard.sent {
                continue;
            }
            if now.saturating_duration_since(guard.since) >= HOLD {
                if let Some(g) = self.guarded.get_mut(&context) {
                    g.sent = true;
                    g.drawn = now;
                }
                out.extend(self.game_down(&context, &guard.action, verse));
                out.extend(self.draw(&context));
            } else if now.saturating_duration_since(guard.drawn) >= DIAL_FRAME {
                if let Some(g) = self.guarded.get_mut(&context) {
                    g.drawn = now;
                }
                out.extend(self.draw(&context));
            }
        }
        let ended: Vec<String> =
            self.hold_hint.iter().filter(|(_, until)| **until <= now).map(|(c, _)| c.clone()).collect();
        for context in ended {
            self.hold_hint.remove(&context);
            out.extend(self.draw(&context));
        }
        let told: Vec<String> =
            self.reply_hint.iter().filter(|(_, (_, until))| *until <= now).map(|(c, _)| c.clone()).collect();
        for context in told {
            self.reply_hint.remove(&context);
            out.extend(self.draw(&context));
        }
        out
    }

    /// A key let go: a game action held by it is released; a counted switch is switched or set back; an emote
    /// tapped goes back to its page; a dangerous game action let go too early sends nothing and says „HALTEN“.
    fn release(&mut self, context: &str, verse: &mut dyn Verse) -> Vec<Value> {
        if let Some(guard) = self.guarded.remove(context)
            && !guard.sent
        {
            let now = self.now();
            self.hold_hint.insert(context.to_string(), now + HOLD_HINT);
            let mut out = vec![Self::alert(context)];
            out.extend(self.draw(context));
            return out;
        }
        let held_for = self.pressed.remove(context).map(|at| self.now().saturating_duration_since(at));
        let key = self.keys.get(context).cloned();
        if let (Some(key), Some(held_for)) = (&key, held_for)
            && is_shown_area(key)
        {
            let mut key = key.clone();
            if held_for >= AREA_HOLD {
                // Held long it is the key of an area not shown: it leads to the selection page.
                key.settings["aktiv"] = Value::Null;
            }
            return self.switch_by_key(context, &key);
        }
        if let (Some(key), Some(held_for)) = (&key, held_for)
            && Self::counts(key)
        {
            return self.switch_counted(context, key, held_for, verse);
        }
        let mut out = Vec::new();
        if let Some(action) = self.held.remove(context) {
            if self.send_game(&action, Phase::Up, verse).is_err() {
                return vec![
                    note(&format!("Spielaktion {action} losgelassen: Senden fehlgeschlagen")),
                    Self::alert(context),
                ];
            }
            let held = held_for.map_or_else(|| "Dauer unbekannt".to_string(), |d| format!("nach {} ms", d.as_millis()));
            out.push(note(&format!("Spielaktion {action} losgelassen ({held})")));
        }
        if let (Some(key), Some(held_for)) = (&key, held_for)
            && key.action == Action::Emote
            && held_for < EMOTE_TAP
        {
            out.extend(self.back_to_page(key));
        }
        out
    }

    fn switch_counted(&mut self, context: &str, key: &Key, held_for: Duration, verse: &mut dyn Verse) -> Vec<Value> {
        if held_for >= SWITCH_RESET {
            self.counted.insert(context.to_string(), Counted { on: false, sure: true });
            let mut out = vec![event("showOk", context, Value::Null)];
            out.extend(self.draw(context));
            return out;
        }
        let Some(action) = Self::game_actions(key).into_iter().next() else { return vec![Self::alert(context)] };
        let down = self.send_game(&action, Phase::Down, verse);
        let up = self.send_game(&action, Phase::Up, verse);
        if down.is_err() || up.is_err() {
            return vec![Self::alert(context)];
        }
        let before = self.counted.get(context).copied().unwrap_or_default();
        self.counted.insert(context.to_string(), Counted { on: !before.on, sure: false });
        self.draw(context)
    }

    /// The switch to the page an emote key goes back to, in the shipped profile of its device; nothing when the
    /// key names no page or the device has no shipped profile.
    fn back_to_page(&mut self, key: &Key) -> Vec<Value> {
        let Some(page) = key.settings["zurueck_seite"].as_u64() else { return Vec::new() };
        let Some(device) = self.devices.iter().find(|d| d.id == key.device).cloned() else { return Vec::new() };
        let Some(profile) = self.profile_here(&device).filter(|p| self.profiles.contains(p)) else {
            return Vec::new();
        };
        // The emote page is another one than the page it goes back to: a switch that brings no key is unlinked.
        self.switch_page(&device.id, &profile, page, true)
    }

    /// A shipped profile just entered on `device` starts on the page of the seat the running game reports, and on the
    /// page on foot where nothing says so. `column` are the settings of the key that appeared; only a key of the
    /// column of pages names the profile.
    fn first_page(&mut self, device: &str, column: &Value) -> Vec<Value> {
        if !self.entering.iter().any(|d| d == device) {
            return Vec::new();
        }
        let Some(profile) = column["profil"].as_str().and_then(|p| crate::pack::packed_profile(p, self.edition)) else {
            return Vec::new();
        };
        let Some(names) = self.profiles.contains(&profile).then(|| self.pages.get(&profile)).flatten() else {
            return Vec::new();
        };
        let Some(number) = self.start_page(names, self.game_reported()) else {
            return Vec::new();
        };
        let number = number as u64;
        self.entering.retain(|d| d != device);
        let mut out = self.switch_page(device, &profile, number, false);
        if !out.is_empty() {
            self.device_page.insert(device.to_string(), number);
            out.push(note(&format!("Startseite {number} für Gerät {device}")));
        }
        out
    }

    /// The game ended: the next start switches anew. A device the plugin switched and that still shows a profile of
    /// the plugin is asked once for the previous one; a switch of the plugin stands above the profiles bound to
    /// programs until then.
    fn leave_after_game(&mut self) -> Vec<Value> {
        let back: Vec<String> = self.marked().into_iter().filter(|d| self.shows_profile(d)).collect();
        self.page_pending = None;
        self.launch_due = None;
        self.game_on = false;
        // The log of the game stays fresh for a while: a state still saying it runs is no new start.
        self.game_running = true;
        let mut out = Vec::new();
        for device in &back {
            self.entering.retain(|d| d != device);
            self.end_sent.insert(device.clone(), self.now());
            self.page_goal.remove(device);
            out.push(json!({"event": "switchToProfile", "context": self.uuid, "device": device, "payload": {}}));
            out.push(note(&format!("Spiel beendet: Bitte um das vorige Profil auf Gerät {device}")));
        }
        let marked: Vec<String> =
            self.global["auto_spiel"].as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
        for device in &marked {
            self.device_page.remove(device);
            self.switch_waiting.remove(device);
        }
        out.extend(self.forget_marks());
        out
    }

    /// Drops the marks of the run of the game and keeps that; nothing where there is none.
    fn forget_marks(&mut self) -> Vec<Value> {
        if self.global["auto_spiel"].as_object().is_none_or(|m| m.is_empty()) {
            return Vec::new();
        }
        self.global["auto_spiel"] = json!({});
        vec![self.save_global()]
    }

    /// A device still showing the profile [`BACK_WAIT`] after it was asked for the previous one: the program had
    /// none. Only the log says so.
    fn follow_end(&mut self) -> Vec<Value> {
        let now = self.now();
        let late: Vec<String> = self
            .end_sent
            .iter()
            .filter(|(_, at)| now.saturating_duration_since(**at) >= BACK_WAIT)
            .map(|(d, _)| d.clone())
            .collect();
        let mut out = Vec::new();
        for device in late {
            self.end_sent.remove(&device);
            if self.shows_profile(&device) {
                out.push(note(&format!("Gerät {device}: kein voriges Profil, das VerseKit-Profil bleibt")));
            }
        }
        out
    }

    /// The devices whose mark says the plugin brought them to its profile.
    fn marked(&self) -> Vec<String> {
        self.global["auto_spiel"]
            .as_object()
            .map(|m| m.iter().filter(|(_, v)| v["geschaltet"] == true).map(|(d, _)| d.clone()).collect())
            .unwrap_or_default()
    }

    /// An end of the game the plugin did not see, looked at once: no start of the game was told for a while and
    /// VerseKit, seeing the log, says the game does not run. Its marks would keep the next start from switching.
    fn follow_missed_end(&mut self) -> Vec<Value> {
        let stopped = self.global_read
            && !self.missed_decided
            && !self.launch_seen
            && self.now() >= self.epoch + MISSED_WAIT
            && self.missing.is_none()
            && self
                .state
                .as_ref()
                .and_then(streamdeck::Readiness::of)
                .is_some_and(|r| !r.game_runs && r.log_found == Some(true));
        if !stopped {
            return Vec::new();
        }
        self.missed_decided = true;
        // The state said before that the game runs: this is its end, seen before the program tells it.
        if self.game_on { self.leave_after_game() } else { self.forget_marks() }
    }

    /// A new wish of VerseKit for a page of the device: it is carried out once no key is held down. The wish VerseKit
    /// holds when it is reached anew (or first) is an old one and passed over.
    fn follow_page_wish(&mut self, was_away: bool) -> Vec<Value> {
        let Some((nr, page)) = self.state.as_ref().and_then(streamdeck::device_page_of) else { return Vec::new() };
        if self.page_wish == Some(nr) {
            return Vec::new();
        }
        self.page_wish = Some(nr);
        if was_away {
            return Vec::new();
        }
        self.page_pending = Some((page, self.now()));
        self.carry_out_page_wish()
    }

    /// Is a key held down: a game action, a dangerous one filling its ring, a key that tells a tap from a hold, or a
    /// key the plugin presses itself?
    fn pressing(&self) -> bool {
        !self.held.is_empty() || !self.guarded.is_empty() || !self.pressed.is_empty() || self.local_keys.count() > 0
    }

    /// The waiting wish for a page, when no key is held down: every device with a shipped profile switches to that
    /// page of it. A wish that waited longer than [`PAGE_WAIT_MOST`] for the keys to come up is dropped.
    fn carry_out_page_wish(&mut self) -> Vec<Value> {
        let Some((page, since)) = self.page_pending else { return Vec::new() };
        if self.pressing() {
            if self.now().saturating_duration_since(since) < PAGE_WAIT_MOST {
                return Vec::new();
            }
            self.page_pending = None;
            return vec![note(&format!("Seite {} verworfen: Tasten zu lange gedrückt", page.id()))];
        }
        self.page_pending = None;
        let mut out = Vec::new();
        for device in self.devices.clone() {
            let Some(profile) = self.profile_here(&device) else { continue };
            let Some(names) = self.profiles.contains(&profile).then(|| self.pages.get(&profile)).flatten() else {
                continue;
            };
            let shown = self.device_page.get(&device.id).copied();
            let number = if page == streamdeck::DevicePage::Back {
                let before = self.page_before.remove(&device.id);
                before.or_else(|| streamdeck::DevicePage::OnFoot.number_in(names).map(|n| n as u64))
            } else {
                page.number_in(names).map(|n| n as u64)
            };
            let Some(number) = number else { continue };
            // Watched only where the page shown is known to be another one; otherwise taken as shown at once.
            let watch = shown.is_some_and(|shown| shown != number);
            // The way back leads to the page before the first seat, also after a change of seats.
            if page != streamdeck::DevicePage::Back
                && watch
                && let Some(shown) = shown
            {
                self.page_before.entry(device.id.clone()).or_insert(shown);
            }
            let switch = self.switch_page(&device.id, &profile, number, watch);
            if !switch.is_empty() {
                if !watch {
                    self.device_page.insert(device.id.clone(), number);
                }
                out.extend(switch);
                out.push(note(&format!("Seite {} ({number}) für Gerät {}", page.id(), device.id)));
            }
        }
        out
    }

    fn dial_press(&mut self, context: &str, phase: Phase, verse: &mut dyn Verse) -> Vec<Value> {
        let Some(key) = self.keys.get(context).cloned() else { return Vec::new() };
        // A dial with tabs: a press changes the view and nothing else, never a game action.
        if key.action.is_panel() {
            return if phase == Phase::Down { self.panel_press(context) } else { Vec::new() };
        }
        // A dial whose press goes on to the next tab: a short press changes the tab, a held one is the action of
        // the tab, sent when it is let go.
        if key.action == Action::GameAction && key.settings[new_keys::SETTING_PRESS_TABS] == true {
            if phase == Phase::Down {
                let now = self.now();
                self.tab_press.insert(context.to_string(), now);
                return Vec::new();
            }
            let Some(since) = self.tab_press.remove(context) else { return Vec::new() };
            if self.now().saturating_duration_since(since) < HOLD {
                return self.game_tab_tap(context).unwrap_or_default();
            }
            let push = key.settings["aktion_druck"].as_str().unwrap_or("").to_string();
            if push.is_empty() {
                let tab = key.settings["name"].as_str().unwrap_or_default();
                let mut out = vec![Self::alert(context)];
                out.extend(self.say_not_bound(context, &format!("Halten im Reiter {tab}: nicht belegt")));
                return out;
            }
            if let Some((reason, _)) = self.game_block(&push) {
                let mut out = self.refused_game(context, reason, verse);
                if MISSING_BINDING.contains(&reason) {
                    out.extend(self.say_not_bound(context, &format!("Spielaktion {push}: nicht belegt")));
                }
                return out;
            }
            let mut out = self.game_down(context, &push, verse);
            out.extend(self.release(context, verse));
            return out;
        }
        if phase == Phase::Up {
            return self.release(context, verse);
        }
        let push = key.settings["aktion_druck"].as_str().unwrap_or("").to_string();
        if Self::dangerous(&key) && !push.is_empty() {
            return self.start_guard(context, &push, verse);
        }
        let mut out = if !matches!(key.action, Action::GameAction | Action::Emote) || push.is_empty() {
            self.press(context, verse)
        } else {
            self.game_down(context, &push, verse)
        };
        out.extend(self.start_motion(context, crate::render::press_frames()));
        out
    }

    /// The objective dial turned: one running contract further per step, round at the ends.
    fn turn_contracts(&mut self, context: &str, ticks: i64) -> Vec<Value> {
        let count = self.state.as_ref().map(|s| streamdeck::contracts_of(s).len()).unwrap_or(0);
        if count < 2 {
            return Vec::new();
        }
        let now = self.contract_at.get(context).copied().unwrap_or(0).min(count - 1) as i64;
        let next = (now + ticks).rem_euclid(count as i64) as usize;
        self.contract_at.insert(context.to_string(), next);
        self.draw(context)
    }

    /// The dial with tabs of a context: its kind and the tab it stands at.
    fn panel_of(&self, context: &str) -> Option<(versekit_core::streamdeck_panel::Kind, usize)> {
        let kind = versekit_core::streamdeck_panel::Kind::of(self.keys.get(context)?.action)?;
        let key = self.keys.get(context)?;
        let tab = self
            .panel_tab
            .get(context)
            .copied()
            .unwrap_or_else(|| start_tab(kind, &key.settings))
            .min(kind.tabs().len() - 1);
        Some((kind, tab))
    }

    /// The picture of the field of a dial with tabs; `None` for any other dial.
    fn panel_picture(&mut self, context: &str) -> Option<Vec<u8>> {
        let (kind, _) = self.panel_of(context)?;
        // The dial of the body: a need that turns critical sends it to its tab once, and a red frame blinks while it
        // stays critical.
        if kind == versekit_core::streamdeck_panel::Kind::Vitals {
            let critical = self.values().and_then(versekit_core::streamdeck_panel::vitals_critical_tab);
            let was_critical = match critical {
                Some(_) => self.vitals_alarm.insert(context.to_string(), true).is_some(),
                None => self.vitals_alarm.remove(context).is_some(),
            };
            if let Some(critical_tab) = critical.filter(|_| !was_critical) {
                self.panel_tab.insert(context.to_string(), critical_tab);
            }
        }
        // The way of a quantum travel is the longest distance seen to its destination: followed at every picture.
        if kind == versekit_core::streamdeck_panel::Kind::Navigation {
            let state = self.values();
            let destination = state.and_then(|s| streamdeck::telemetry_of(s, "quantum_ziel")).map(|(text, _)| text);
            let distance = state.and_then(|s| streamdeck::telemetry_number(s, "quantum_strecke"));
            self.panel_travel.entry(context.to_string()).or_default().follow(destination.as_deref(), distance);
        }
        let picture = self.dial_picture(context)?;
        let key = self.keys.get(context)?;
        let colours = crate::paint::KeyColours::of(&self.scheme, &key.settings);
        Some(self.dial_png(&picture, &colours))
    }

    /// The picture of a field of a dial, as the design page draws it.
    pub(super) fn dial_png(&self, picture: &new_dials::DialPicture, colours: &crate::paint::KeyColours) -> Vec<u8> {
        crate::draft::set_english(self.lang() == Lang::En);
        let ctx = self.draft_ctx(colours);
        crate::draft::png(&picture.svg(&ctx), &ctx.g, crate::paint::DIAL_WIDTH, crate::paint::DIAL_HEIGHT)
    }

    /// A dial with tabs turned: the next or the previous tab, round at the ends. Sends nothing to the game.
    fn panel_turn(&mut self, context: &str, ticks: i64) -> Vec<Value> {
        let Some((kind, tab)) = self.panel_of(context) else { return Vec::new() };
        if ticks == 0 {
            return Vec::new();
        }
        let count = kind.tabs().len() as i64;
        let next = (tab as i64 + ticks).rem_euclid(count) as usize;
        self.panel_tab.insert(context.to_string(), next);
        self.draw(context)
    }

    /// A tap in the middle of the touch strip: the next tab, round at the end. Sends nothing to the game.
    fn panel_tap(&mut self, context: &str) -> Vec<Value> {
        self.panel_turn(context, 1)
    }

    /// A press of a dial with tabs: the next view of the tab, round at the end. Sends nothing to the game.
    fn panel_press(&mut self, context: &str) -> Vec<Value> {
        let Some((kind, tab)) = self.panel_of(context) else { return Vec::new() };
        let views = kind.views(tab);
        let entry = self.panel_view.entry((context.to_string(), tab)).or_insert(0);
        *entry = (*entry + 1) % views;
        self.draw(context)
    }

    /// Starts the short series of pictures of a dial (a new turn or press starts it anew) and draws its first.
    fn start_motion(&mut self, context: &str, frames: Vec<crate::render::Motion>) -> Vec<Value> {
        let now = self.now();
        self.motion.insert(context.to_string(), (frames, 0, now + DIAL_FRAME));
        self.draw(context)
    }

    /// Is a dial in the middle of its series, or waiting for the limit? Then [`Plugin::tick`] wants to be called
    /// every [`DIAL_FRAME`].
    pub fn busy(&self) -> bool {
        !self.motion.is_empty()
            || !self.dial_waiting.is_empty()
            || !self.guarded.is_empty()
            || !self.hold_hint.is_empty()
            || !self.end_sent.is_empty()
            || !self.reply_hint.is_empty()
            || self.local_keys.count() > 0
            || !self.switch_waiting.is_empty()
            || self.launch_due.is_some()
            || self.page_pending.is_some()
            || self.sizes_due()
            || !self.vitals_alarm.is_empty()
            || self.moves()
    }

    /// The next pictures of the dials whose time has come, the pictures that waited for the limit, the dangerous
    /// game actions held down, and the keys the plugin holds itself (let go as their timing says).
    pub fn tick(&mut self, verse: &mut dyn Verse) -> Vec<Value> {
        let now = self.now();
        if let Some(sink) = self.local.clone() {
            self.local_keys.watch(sink.as_ref(), Some(Duration::ZERO), now);
        }
        let switches = self.follow_switches();
        let mut out = switches;
        out.extend(self.follow_guards(verse));
        out.extend(self.follow_end());
        out.extend(self.follow_launch());
        out.extend(self.follow_missed_end());
        out.extend(self.follow_sizes(verse));
        out.extend(self.carry_out_page_wish());
        let due: Vec<String> =
            self.motion.iter().filter(|(_, (_, _, at))| *at <= now).map(|(c, _)| c.clone()).collect();
        for context in due {
            let ended = match self.motion.get_mut(&context) {
                Some((frames, at, next)) => {
                    *at += 1;
                    *next = now + DIAL_FRAME;
                    *at >= frames.len()
                }
                None => continue,
            };
            if ended {
                self.motion.remove(&context);
            }
            out.extend(self.draw(&context));
        }
        let waiting: Vec<String> = self.dial_waiting.iter().cloned().collect();
        for context in waiting {
            out.extend(self.draw(&context));
        }
        // The frame of a critical value of the body blinks: drawn again when its phase turns.
        let phase = self.blink_on();
        let turned: Vec<String> =
            self.vitals_alarm.iter().filter(|(_, drawn)| **drawn != phase).map(|(c, _)| c.clone()).collect();
        for context in turned {
            out.extend(self.draw(&context));
        }
        out.extend(self.move_keys());
        out
    }

    /// A dial turned: the action of its side pressed once per step (at most ten).
    fn dial_turn(&mut self, context: &str, ticks: i64, verse: &mut dyn Verse) -> Vec<Value> {
        let Some(key) = self.keys.get(context).cloned() else { return Vec::new() };
        if key.action == Action::Objective {
            return self.turn_contracts(context, ticks);
        }
        if key.action.is_panel() {
            return self.panel_turn(context, ticks);
        }
        if matches!(key.action, Action::Telemetry | Action::Numbers) {
            return self.turn_values(context, key, ticks);
        }
        if !matches!(key.action, Action::GameAction | Action::Emote) || ticks == 0 {
            return Vec::new();
        }
        let side = if ticks < 0 { "aktion_links" } else { "aktion_rechts" };
        let tabbed = key.settings[new_keys::SETTING_PRESS_TABS] == true;
        let Some(action) = key.settings[side].as_str().filter(|s| !s.is_empty()).map(String::from) else {
            let mut out = vec![Self::alert(context)];
            if tabbed {
                let tab = key.settings["name"].as_str().unwrap_or_default();
                out.extend(self.say_not_bound(context, &format!("Drehen im Reiter {tab}: nicht belegt")));
            }
            return out;
        };
        if let Some((reason, _)) = self.game_block(&action) {
            let mut out = self.refused_game(context, reason, verse);
            if tabbed && MISSING_BINDING.contains(&reason) {
                out.extend(self.say_not_bound(context, &format!("Spielaktion {action}: nicht belegt")));
            }
            return out;
        }
        for _ in 0..ticks.unsigned_abs().min(10) {
            let down = self.send_game(&action, Phase::Down, verse);
            let up = self.send_game(&action, Phase::Up, verse);
            if down.is_err() || up.is_err() {
                return vec![Self::alert(context)];
            }
        }
        self.start_motion(context, crate::render::turn_frames(if ticks < 0 { -1 } else { 1 }))
    }

    /// A dial "Telemetriewert" turned: on to the next or the previous value of its list (around at the ends), kept
    /// in its settings.
    fn turn_values(&mut self, context: &str, key: Key, ticks: i64) -> Vec<Value> {
        let values = self.dial_values(&key);
        if ticks == 0 || values.is_empty() {
            return Vec::new();
        }
        let at = key.settings[streamdeck::SETTING_AT].as_u64().unwrap_or(0) as usize;
        let mut settings = match key.settings {
            Value::Object(map) => map,
            _ => serde_json::Map::new(),
        };
        settings.insert(streamdeck::SETTING_AT.into(), json!(streamdeck::turned(at, ticks, values.len())));
        let settings = Value::Object(settings);
        if let Some(key) = self.keys.get_mut(context) {
            key.settings = settings.clone();
        }
        self.shown.remove(context);
        let mut out = vec![event("setSettings", context, settings)];
        out.extend(self.draw(context));
        out
    }

    /// Tells VerseKit which game actions lie on the keys, when that changed.
    fn report_game_actions(&mut self, verse: &mut dyn Verse) -> Vec<Value> {
        if self.missing.is_some() || self.state.is_none() {
            return Vec::new();
        }
        // Whether a key or dial "Zahlen" is on a deck now: VerseKit works the figures out only then.
        let numbers = self.keys.values().any(|k| k.action == Action::Numbers);
        // Nothing is told while there is no such key and none was told before.
        if self.told_numbers.unwrap_or(false) != numbers && verse.command(&Command::NumbersInUse(numbers)).is_ok() {
            self.told_numbers = Some(numbers);
        }
        // The keys shown now, the keys shown before in this run (other pages of the player's own profile), and every
        // page of the shipped profile of each device: a page not shown yet counts too.
        for key in self.keys.values().filter(|k| matches!(k.action, Action::GameAction | Action::Emote)) {
            for name in Self::game_actions(key) {
                if !self.seen_actions.contains(&name) {
                    self.seen_actions.push(name);
                }
            }
        }
        let shipped = self
            .devices
            .iter()
            .filter_map(|d| self.profile_here(d).or_else(|| self.fitting(d)))
            .filter_map(|profile| self.profile_actions.get(&profile))
            .flatten();
        let mut names: Vec<String> = Vec::new();
        for name in self.seen_actions.iter().chain(shipped) {
            if !names.contains(name) && streamdeck::plausible_action_name(name) && !own_name(name) {
                names.push(name.clone());
            }
        }
        names.sort();
        names.truncate(streamdeck::MAX_REPORTED_ACTIONS);
        // The body of a command has a limit of its own: the last names go until it fits.
        while !names.is_empty()
            && streamdeck::command_body(&Command::GameActionsInUse(names.clone())).len() > streamdeck::MAX_BODY
        {
            names.pop();
        }
        if names != self.reported && verse.command(&Command::GameActionsInUse(names.clone())).is_ok() {
            self.reported = names;
        }
        Vec::new()
    }

    /// What the inspector of a game action key says where the rights of VerseKit or of the game keep the keys of the
    /// deck from the game, with the way out; empty otherwise.
    fn rights_hint(&self, key: &Key) -> String {
        if !matches!(key.action, Action::GameAction | Action::Emote) {
            return String::new();
        }
        let state = self.values();
        match state.and_then(|s| s.get("spielaktion")).and_then(|v| v["gesperrt"].as_str()) {
            Some("admin") => self.t("sd_pi_rechte_admin"),
            Some("spiel_admin") => self.t("sd_pi_rechte_spiel"),
            Some(versekit_core::linux_keys::BLOCK) => self.t("sd_pi_rechte_linux"),
            _ => String::new(),
        }
    }

    /// What the property inspector of a key needs: the texts, the pages, the game actions.
    /// What the action picker offers: the bindings of VerseKit and every action of the game ([`AREAS`]) besides,
    /// those the game takes through its telemetry marked so.
    fn offered_actions(&self) -> Vec<(String, Binding)> {
        let lang = self.lang();
        let mut offered: Vec<(String, Binding)> = self.bindings.iter().map(|(id, b)| (id.clone(), b.clone())).collect();
        for (area, names) in AREAS {
            // The area as the game names it, taken from an action of it that has a binding.
            let group = self
                .bindings
                .values()
                .find(|b| b.map == *area && !b.group.is_empty())
                .map_or_else(|| versekit_core::controls::technical_readable(area), |b| b.group.clone());
            for name in *names {
                if self.bindings.contains_key(*name) {
                    continue;
                }
                let kept = self.table.get(name).map(|e| e.name.as_str()).filter(|n| !n.is_empty());
                let shown = kept.map_or_else(
                    || {
                        let technical = versekit_core::controls::technical_readable(name);
                        streamdeck::game_action_name(name, &technical, false, lang)
                    },
                    String::from,
                );
                let binding = Binding {
                    kind: "nicht_belegt".into(),
                    key: String::new(),
                    unsafe_key: false,
                    name: shown,
                    group: group.clone(),
                    map: (*area).to_string(),
                };
                offered.push(((*name).to_string(), binding));
            }
        }
        for (id, binding) in &mut offered {
            let listed = USUALLY_LISTED.contains(&id.as_str()) && !HELD_DOWN.contains(&id.as_str());
            if listed || self.via_game(id) {
                binding.kind = GOES_OVER_THE_GAME.into();
                binding.key.clear();
                binding.unsafe_key = false;
            }
        }
        offered
    }

    fn inspector(&self, context: &str) -> Vec<Value> {
        let Some(key) = self.keys.get(context) else { return Vec::new() };
        let lang = self.lang();
        let pages: Vec<Value> =
            streamdeck::PAGES.iter().map(|p| json!({"id": p, "name": language::t_in(lang, p)})).collect();
        let offered = self.offered_actions();
        let mut actions: Vec<(&String, &Binding)> = offered.iter().map(|(id, b)| (id, b)).collect();
        actions.sort_by(|a, b| (a.1.group.as_str(), a.1.name.as_str()).cmp(&(b.1.group.as_str(), b.1.name.as_str())));
        // An emote key chooses among the emotes; without the actionmaps (an older VerseKit) among all.
        let emotes = key.action == Action::Emote && actions.iter().any(|(_, b)| b.map == EMOTE_MAP);
        let chosen: Vec<String> = Self::game_actions(key);
        let actions: Vec<Value> = actions
            .into_iter()
            .filter(|(id, b)| !emotes || b.map == EMOTE_MAP || chosen.contains(id))
            .map(|(id, b)| {
                let sendable = b.kind == "tastatur" || b.kind == GOES_OVER_THE_GAME;
                // Why it cannot be pressed, in the words the key would say.
                let hint = if sendable { String::new() } else { self.t(&format!("sd_ga_{}", b.kind)) };
                json!({"id": id, "name": b.name, "gruppe": b.group, "art": b.kind, "taste": b.key,
                       "sendbar": sendable, "hinweis": hint, "abgeschaltet": self.switched_off.contains(id)})
            })
            .collect();
        let texts: serde_json::Map<String, Value> = [
            "sd_pi_seite",
            "sd_pi_aktion",
            "sd_pi_suchen",
            "sd_pi_taste",
            "sd_pi_spiel",
            "sd_pi_belegen",
            "sd_pi_steuerung",
            "sd_pi_getrennt",
            "sd_pi_keine_aktionen",
            "sd_pi_links",
            "sd_pi_rechts",
            "sd_pi_druck",
            "sd_ga_nur_maus",
            "sd_ga_nur_joystick",
            "sd_ga_nur_gamepad",
            "sd_ga_nicht_belegt",
            "sd_ga_nicht_sendbar",
            "sd_ga_unbekannt",
            "sd_ga_waehlen",
            "sd_pi_umschalter",
            "sd_pi_umschalter_h",
            "sd_pi_taste_zeigen",
            "sd_pi_taste_zeigen_h",
            "sd_pi_eigenes_bild",
            "sd_pi_eigenes_bild_h",
            "sd_pi_zurueck",
            "sd_pi_zurueck_h",
            "sd_pi_zurueck_bsp",
            "sd_pi_seite_waehlen",
            "sd_pi_abgeschaltet",
            "sd_pi_nur_sendbar",
            "sd_pi_nur_sendbar_h",
            "sd_pi_wert",
            "sd_pi_werte",
            "sd_pi_werte_h",
            "sd_pi_hinzu",
            "sd_pi_weg",
            "sd_pi_hoch",
            "sd_pi_runter",
            "sd_pi_anzeige",
            "sd_pi_anzeige_h",
            "sd_pi_anzeige_auto",
            "sd_pi_anzeige_keine",
            "sd_pi_farben",
            "sd_pi_farben_h",
            "sd_pi_schema_bunt",
            "sd_pi_schema_eine",
            "sd_pi_schema_je_art",
            "sd_pi_farbe_taste",
            "sd_pi_farbe_wie_alle",
            "sd_pi_farbe_eigene",
            "sd_pi_farbe_frei",
            "sd_pi_farbe_zurueck",
            "sd_pi_startreiter",
            "sd_pi_startreiter_h",
            "tm_adresse_titel",
            "tm_adresse_feld",
            "tm_adresse_h",
            "tm_kennwort_titel",
            "tm_kennwort_feld",
            "tm_kennwort_feld_gespeichert",
        ]
        .iter()
        .map(|k| (k.to_string(), Value::from(language::t_in(lang, k))))
        .collect();
        // The tabs a dial with tabs can start at: the id and the label of each, empty for any other action.
        let panel_tabs: Vec<Value> = versekit_core::streamdeck_panel::Kind::of(key.action)
            .map(|kind| {
                kind.tabs().iter().map(|t| json!({"id": t.id, "name": language::t_in(lang, t.label)})).collect()
            })
            .unwrap_or_default();
        let payload = json!({
            "sprache": lang.code(),
            "verbunden": self.missing.is_none() && self.state.is_some(),
            "aktion": key.action.id(),
            "regler": key.controller == Controller::Encoder,
            "reiter": panel_tabs,
            "texte": texts,
            "seiten": pages,
            "aktionen": actions,
            "einstellungen": key.settings,
            "taste_alle": self.table.keys_shown,
            "werte": if key.action == Action::Numbers { number_choices(lang) } else { catalogue_choices(lang) },
            "vorschlag_taste": if key.action == Action::Numbers { streamdeck::SUGGESTED_NUMBER } else { streamdeck::SUGGESTED_KEYS[0] },
            "vorschlag_regler": if key.action == Action::Numbers {
                streamdeck::SUGGESTED_NUMBERS_DIAL
            } else {
                key.page.as_deref().and_then(streamdeck::page_dial_values).unwrap_or(streamdeck::SUGGESTED_DIAL)
            },
            "anzeige_auto": chosen.iter().find_map(|a| streamdeck::auto_value(a))
                .and_then(catalog::entry).map(|e| e.name_in(lang)),
            "farben": self.colour_choices(),
            "rechte": self.rights_hint(key),
            "fern": self.own.as_ref().map(|own| {
                let (address, stored) = own.remote();
                json!({"adresse": address, "kennwort": stored})
            }),
        });
        vec![
            json!({"event": "sendToPropertyInspector", "context": context, "action": key.action.uuid(), "payload": payload}),
        ]
    }

    fn inspector_asked(&mut self, context: &str, payload: &Value, verse: &mut dyn Verse) -> Vec<Value> {
        match payload["frage"].as_str() {
            Some("daten") => self.inspector(context),
            Some("steuerung") => match verse.command(&Command::Page(streamdeck::PAGE_CONTROLS.into())) {
                Ok(()) => Vec::new(),
                Err(_) => vec![Self::alert(context)],
            },
            Some("farben") => self.colours_chosen(payload),
            Some("fern") => {
                let typed = |field: &str| payload[field].as_str().unwrap_or("").to_string();
                let taken = self.own.as_mut().map(|own| own.set_remote(&typed("adresse"), &typed("kennwort")));
                match taken {
                    Some(Ok(())) => self.inspector(context),
                    _ => vec![Self::alert(context)],
                }
            }
            _ => Vec::new(),
        }
    }

    /// The colours of all keys as the property inspector sends them: kept in the global settings, every key redrawn.
    /// What is no known scheme or no colour `#rrggbb` is left out.
    fn colours_chosen(&mut self, payload: &Value) -> Vec<Value> {
        let schema = match payload["farbschema"].as_str() {
            Some(s @ ("bunt" | "eine" | "je_art")) => s,
            _ => return Vec::new(),
        };
        self.global["farbschema"] = json!(schema);
        if let Some(one) = payload["farbe_alle"].as_str().and_then(versekit_core::theme::Color::parse) {
            self.global["farbe_alle"] = json!(one.to_hex());
        }
        if let Some(chosen) = payload["farben_je_art"].as_object() {
            let kept: serde_json::Map<String, Value> = chosen
                .iter()
                .filter(|(name, _)| crate::paint::KEY_COLOURS.contains(&name.as_str()))
                .filter_map(|(name, v)| {
                    Some((name.clone(), json!(v.as_str().and_then(versekit_core::theme::Color::parse)?.to_hex())))
                })
                .collect();
            self.global["farben_je_art"] = Value::Object(kept);
        }
        let mut out = vec![self.save_global()];
        out.extend(self.take_scheme(crate::paint::Scheme::from_settings(&self.global)));
        out
    }

    /// The global settings as a whole, to the Stream Deck program.
    fn save_global(&self) -> Value {
        json!({"event": "setGlobalSettings", "context": self.uuid, "payload": self.global})
    }

    /// Takes the colours of all keys; where they changed, every key is drawn anew.
    fn take_scheme(&mut self, scheme: crate::paint::Scheme) -> Vec<Value> {
        if scheme == self.scheme {
            return Vec::new();
        }
        self.scheme = scheme;
        self.shown.clear();
        self.redraw_all()
    }

    /// What the property inspector needs for the colours: the scheme kept, the palette, the categories with their
    /// colours of the profiles.
    fn colour_choices(&self) -> Value {
        let lang = self.lang();
        let style = crate::paint::style();
        let palette: Vec<Value> = crate::paint::PALETTE
            .iter()
            .map(|(name, hex)| json!({"farbe": hex, "name": language::t_in(lang, name)}))
            .collect();
        let kinds: Vec<Value> = crate::paint::KEY_COLOURS
            .iter()
            .map(|c| json!({"id": c, "name": language::t_in(lang, &format!("sd_art_{c}")), "farbe": style.colour(c).to_hex()}))
            .collect();
        json!({
            "farbschema": self.global["farbschema"].as_str().unwrap_or("bunt"),
            "farbe_alle": self.global["farbe_alle"].as_str().unwrap_or("#9ce430"),
            "farben_je_art": self.global["farben_je_art"].clone(),
            "palette": palette,
            "arten": kinds,
        })
    }

    /// Offers the shipped profile in the language of VerseKit once per device (and size, where the player sets it);
    /// says when a device has none.
    fn offer_profiles(&mut self, verse: &mut dyn Verse) -> Vec<Value> {
        if !self.global_read || self.state.is_none() || self.missing.is_some() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut hint: Option<String> = None;
        let mut changed = false;
        let now = self.now();
        if let Some((device, at)) = &self.offer_waiting
            && (now.duration_since(*at) >= OFFER_PAUSE || !self.devices.iter().any(|d| &d.id == device))
        {
            self.offer_waiting = None;
        }
        // Asked for by the player: every device meant gets its offer again, also one that had it.
        let mut wished: Vec<String> = Vec::new();
        if let Some((nr, wanted)) = self.state.as_ref().and_then(streamdeck::profile_wish_of)
            && self.offer_wish != Some(nr)
        {
            self.offer_wish = Some(nr);
            let marks: Vec<String> = self
                .devices
                .iter()
                .filter(|d| wanted.as_ref().is_none_or(|id| *id == d.id))
                .filter_map(|d| Some(sizes::size_mark(&d.id, d.kind, d.base()?, self.edition)))
                .collect();
            wished.clone_from(&marks);
            self.offered.retain(|mark| !marks.contains(mark));
            self.offer_waiting = None;
        }
        let shown: Vec<streamdeck::DeckDevice> = self
            .devices
            .iter()
            .filter(|d| d.base().is_some())
            .take(streamdeck::MAX_DEVICES)
            .map(|d| {
                let name: String = d.name.chars().filter(|c| !c.is_control()).take(64).collect();
                let name = if name.trim().is_empty() { "Stream Deck".to_string() } else { name };
                streamdeck::DeckDevice { id: d.id.clone(), name, kind: Some(d.kind), size: d.size }
            })
            .collect();
        if self.told_devices.as_ref() != Some(&shown) && verse.command(&Command::Devices(shown.clone())).is_ok() {
            self.told_devices = Some(shown);
        }
        for device in self.devices.clone() {
            if device.kind == TOOL_DECK {
                continue;
            }
            let Some(base) = device.base() else {
                hint = Some(device.name.clone());
                continue;
            };
            let profile = shipped_profile(base, self.lang(), self.edition);
            if !self.profiles.contains(&profile) {
                hint = Some(device.name.clone());
                continue;
            }
            let mark = sizes::size_mark(&device.id, device.kind, base, self.edition);
            if self.offered.contains(&mark) || self.offer_waiting.is_some() {
                continue;
            }
            if !wished.contains(&mark) && !self.size_lets_offer(&device) {
                continue;
            }
            // VerseKit opened this profile already, and there is only one device it can be for: not a second question.
            let alone = self.devices.iter().filter(|d| d.base() == Some(base)).count() == 1;
            let by_versekit = self.state.as_ref().map(streamdeck::profile_asked_of).unwrap_or_default();
            if alone && !wished.contains(&mark) && by_versekit.iter().any(|b| b == base) {
                self.offered.push(mark);
                changed = true;
                continue;
            }
            self.offered.push(mark);
            self.offer_waiting = Some((device.id.clone(), now));
            changed = true;
            let mut payload = json!({"profile": profile_name(&profile)});
            if let Some(page) = self.offer_for_size(&device, &profile) {
                payload["page"] = json!(page);
            }
            out.push(
                json!({"event": "switchToProfile", "context": self.uuid, "device": device.id, "payload": payload}),
            );
            out.push(note(&format!("switchToProfile {} für Gerät {}", profile_name(&profile), device.id)));
            // VerseKit keeps it, so it does not open the same profile beside this question.
            let _ = verse.command(&Command::ProfileAsked(device.id.clone()));
        }
        if changed {
            self.global["profil_angeboten"] = json!(self.offered);
            out.push(self.save_global());
        }
        if self.told_hint.as_ref() != Some(&hint) && verse.command(&Command::DeviceHint(hint.clone())).is_ok() {
            self.told_hint = Some(hint);
        }
        out
    }

    /// Lets go of every held game action (the plugin ends).
    pub fn release_all(&mut self, verse: &mut dyn Verse) {
        let contexts: Vec<String> = self.held.keys().cloned().collect();
        for context in contexts {
            let _ = self.release(&context, verse);
        }
        if let Some(sink) = self.local.clone() {
            self.local_keys.release_all(sink.as_ref());
        }
    }
}

/// The bar of a dial "Telemetriewert": a share filled in the colour of its level, or the colour scale of a value with
/// a good middle with its mark; `None` for a value without either.
pub fn telemetry_bar(share: Option<f64>, gauge: Option<streamdeck::TelemetryGauge>) -> Option<crate::render::Bar> {
    use versekit_core::telemetry::look::Tone as Level;
    let name = |tone: Level| match tone {
        Level::Accent => None,
        Level::Yellow => Some("gelb"),
        Level::Orange => Some("orange"),
        Level::Red => Some("rot"),
        Level::Blue => Some("blau"),
        Level::Green => Some("gruen"),
        Level::Muted => None,
    };
    let percent = |part: f32| (part * 100.0).round().clamp(0.0, 100.0) as u8;
    match gauge {
        Some(streamdeck::TelemetryGauge::Scale { at, stops }) => Some(crate::render::Bar::Scale {
            at: percent(at),
            stops: stops.into_iter().map(|(p, t)| (percent(p), name(t).unwrap_or("gruen"))).collect(),
        }),
        level => share.map(|s| crate::render::Bar::Fill {
            percent: percent(s as f32),
            colour: match level {
                Some(streamdeck::TelemetryGauge::Level(tone)) => name(tone),
                _ => None,
            },
        }),
    }
}

/// The tone of a key and the name of the colour of a dial for the state of a warning lamp.
fn signal_look(tone: versekit_core::telemetry::look::Tone) -> (Tone, &'static str) {
    use versekit_core::telemetry::look::Tone as Signal;
    match tone {
        Signal::Green => (Tone::Accent, "gruen"),
        Signal::Yellow => (Tone::Warning, "gelb"),
        Signal::Red => (Tone::Error, "rot"),
        _ => (Tone::Muted, "gruen"),
    }
}

/// The word and the tone of a health in per cent: good (green) from 60, hurt (yellow) from 30, critical (red) below.
pub fn health_level(percent: u8) -> (&'static str, Tone) {
    match percent {
        60.. => ("sd_info_gesund", Tone::Accent),
        30..=59 => ("sd_info_angeschlagen", Tone::Warning),
        _ => ("sd_info_kritisch", Tone::Error),
    }
}

/// Seconds as `1:05 h`, `12 min` or `45 s`: the short form of [`streamdeck::clock`], cut off, never rounded up, so
/// it names the same minute.
pub fn duration(seconds: u64) -> String {
    if seconds >= 3600 {
        format!("{}:{:02} h", seconds / 3600, (seconds % 3600) / 60)
    } else if seconds >= 60 {
        format!("{} min", seconds / 60)
    } else {
        format!("{seconds} s")
    }
}

/// Every value of the telemetry for the settings page: key, name and group, in the language of VerseKit.
/// The figures of the key "Zahlen" the inspector offers: the id, the name and the group (money or blueprints).
fn number_choices(lang: language::Lang) -> Vec<Value> {
    streamdeck::NUMBERS
        .iter()
        .map(|id| {
            let group = if streamdeck::number_is_blueprints(id) { "sd_zahlen_gruppe_bauplaene" } else { "sd_zahlen_gruppe_geld" };
            json!({"id": id, "name": language::t_in(lang, streamdeck::number_name_key(id)), "gruppe": language::t_in(lang, group)})
        })
        .collect()
}

fn catalogue_choices(lang: language::Lang) -> Vec<Value> {
    catalog::CATALOG
        .iter()
        .map(|e| json!({"id": e.key, "name": e.name_in(lang), "gruppe": language::t_in(lang, e.group.text_key())}))
        .collect()
}

mod new_dials;
mod new_keys;
mod sizes;

#[cfg(test)]
mod edition5;

#[cfg(test)]
mod new_layout;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod telemetry_sheet;

#[cfg(test)]
mod deck_views;
