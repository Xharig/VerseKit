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

//! Game actions triggered through the telemetry of Star Citizen 5.0 (`TriggerGameAction`), and the list the game lets
//! trigger (`ListTriggerableActions`).
//!
//! Rules of this module:
//!
//! - **Only the player triggers.** An action goes out only when the player pressed a key for it: [`Probe::fire`]
//!   needs a [`Press`], and only the code that handles such a press makes one. The telemetry, a timer or the
//!   anti-AFK never trigger an action (the Developer Terms of Star Citizen, section 4). A test reads the source and
//!   fails where a [`Press`] is made anywhere else.
//! - **Only a fixed list.** Only the actions of [`GameAction`] can be sent, a small part of what the game lists, with
//!   the names exactly as the game writes them. A name of [`NEVER`] or with a part of [`NEVER_PARTS`] is refused again
//!   right before the request is written.
//! - **Every call carries the passphrase** of the game, as the stream does, and the connection goes only to
//!   `127.0.0.1` or to the computer of the home network the player names ([`super::remote`]).
//! - **Every answer is told apart.** What the game answers (a status of its own, or an error of gRPC) and what is
//!   only no answer have different words, so "not turned on in the game" is never guessed from silence.

use std::net::{SocketAddr, TcpStream};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::http2::{self, Reply};
use super::passphrase::Offer as Key;
use super::remote::Host;
use super::wire::{self, Raw, Writer};

/// The game actions VerseKit triggers, by their names in the list of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameAction {
    Lights,
    LightsOn,
    LightsOff,
    OpenAllDoors,
    CloseAllDoors,
    ToggleAllDoors,
    LockAllDoors,
    UnlockAllDoors,
    ToggleAllDoorLocks,
    AtcRequest,
    ToggleLandingGear,
    DeployLandingGear,
    RetractLandingGear,
}

impl GameAction {
    /// Every action VerseKit triggers.
    pub const ALL: [GameAction; 13] = [
        GameAction::Lights,
        GameAction::LightsOn,
        GameAction::LightsOff,
        GameAction::OpenAllDoors,
        GameAction::CloseAllDoors,
        GameAction::ToggleAllDoors,
        GameAction::LockAllDoors,
        GameAction::UnlockAllDoors,
        GameAction::ToggleAllDoorLocks,
        GameAction::AtcRequest,
        GameAction::ToggleLandingGear,
        GameAction::DeployLandingGear,
        GameAction::RetractLandingGear,
    ];

    /// The name of the action in the game, exactly as the game writes it.
    pub fn name(self) -> &'static str {
        match self {
            GameAction::Lights => "v_lights",
            GameAction::LightsOn => "v_lights_on",
            GameAction::LightsOff => "v_lights_off",
            GameAction::OpenAllDoors => "v_open_all_doors",
            GameAction::CloseAllDoors => "v_close_all_doors",
            GameAction::ToggleAllDoors => "v_toggle_all_doors",
            GameAction::LockAllDoors => "v_lock_all_doors",
            GameAction::UnlockAllDoors => "v_unlock_all_doors",
            GameAction::ToggleAllDoorLocks => "v_toggle_all_doorlocks",
            GameAction::AtcRequest => "v_atc_request",
            GameAction::ToggleLandingGear => "v_toggle_landing_system",
            GameAction::DeployLandingGear => "v_deploy_landing_system",
            GameAction::RetractLandingGear => "v_retract_landing_system",
        }
    }

    /// The action with this name of the game; `None` for every other name, also for another spelling of one.
    pub fn of_name(name: &str) -> Option<GameAction> {
        GameAction::ALL.into_iter().find(|action| action.name() == name)
    }
}

/// Names that are dangerous by themselves (self-destruction, ejecting, the emergency exit, jettisoning): the Stream
/// Deck plugin sends them only after the key was held, as the plugin of the game maker does.
pub const HELD: [&str; 4] = ["v_self_destruct", "v_eject", "v_emergency_exit", "v_jettison_volatile_cargo"];

/// Parts of names that are never sent: every kind of firing.
pub const NEVER_PARTS: [&str; 5] = ["fire", "shoot", "attack", "torpedo", "launch_missile"];

/// Names that hold one of [`NEVER_PARTS`] and fire nothing: they set how the weapons fire once the player pulls the
/// trigger himself.
pub const NOT_FIRING: [&str; 3] =
    ["v_weapon_staggered_fire_off", "v_weapon_staggered_fire_on", "v_weapon_staggered_fire_toggle"];

/// Whether the name may never be sent.
pub fn forbidden(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    !NOT_FIRING.contains(&name.as_str()) && NEVER_PARTS.iter().any(|part| name.contains(part))
}

/// Actions the plugin of the game maker sends with the time the key was held (`hold_ms`), once, when it comes up.
pub const HOLDABLE: [&str; 4] =
    ["foip_viewownplayer", "v_ifcs_speed_limiter_down", "v_ifcs_speed_limiter_up", "v_scanning_trigger_scan"];

/// The shortest and the longest `hold_ms` that go to the game.
pub const HOLD_MS: (u32, u32) = (50, 10_000);

/// The names the plugin of the game maker triggers over the game. They go that way whether or not the list of the game
/// holds them. What is held down to work (push to talk) is not among them and keeps its key ([`HELD_DOWN`]).
#[rustfmt::skip]
pub const USUALLY_LISTED: &[&str] = &[
    "emote_agree", "emote_angry", "emote_atease", "emote_attention", "emote_blah", "emote_bored", "emote_bow",
    "emote_burp", "emote_cheer", "emote_chicken", "emote_clap", "emote_come", "emote_cry", "emote_dance",
    "emote_disagree", "emote_failure", "emote_flex", "emote_flirt", "emote_gasp", "emote_gloat", "emote_greet",
    "emote_laugh", "emote_launch", "emote_point", "emote_rude", "emote_salute", "emote_sit", "emote_sleep",
    "emote_smell", "emote_taunt", "emote_threaten", "emote_wait", "emote_wave", "emote_whistle", "foip_cyclechannel",
    "foip_viewownplayer", "headtrack_enabled", "headtrack_recenter_device", "hmd_recenter", "hmd_theater_mode_toggle",
    "hmd_toggle", "mobiglas", "pc_pit_inventory", "toggleEquipHelmet", "toggle_flashlight",
    "tractor_beam_vehicle_decrease_distance", "tractor_beam_vehicle_increase_distance", "v_atc_loading_area_request",
    "v_atc_request", "v_close_all_doors", "v_dec_scan_focus_level", "v_deploy_landing_system", "v_eject",
    "v_emergency_exit", "v_enter_remote_turret_1", "v_enter_remote_turret_2", "v_enter_remote_turret_3",
    "v_flight_advanced_hud_off", "v_flight_advanced_hud_on", "v_flight_advanced_hud_toggle", "v_flightready",
    "v_ifcs_command_off", "v_ifcs_command_on", "v_ifcs_command_toggle", "v_ifcs_core_off", "v_ifcs_core_on",
    "v_ifcs_core_toggle", "v_ifcs_gravity_compensation_off", "v_ifcs_gravity_compensation_on",
    "v_ifcs_gravity_compensation_toggle", "v_ifcs_gsafe_off", "v_ifcs_gsafe_on", "v_ifcs_proximity_assist_off",
    "v_ifcs_proximity_assist_on", "v_ifcs_proximity_assist_toggle", "v_ifcs_reset_gmeter_max",
    "v_ifcs_speed_limiter_down", "v_ifcs_speed_limiter_off", "v_ifcs_speed_limiter_on", "v_ifcs_speed_limiter_toggle",
    "v_ifcs_speed_limiter_up", "v_ifcs_stability_off", "v_ifcs_stability_on", "v_ifcs_stability_toggle",
    "v_ifcs_throttle_set_normal", "v_ifcs_throttle_set_sticky", "v_ifcs_throttle_swap_mode", "v_ifcs_toggle_esp",
    "v_ifcs_toggle_gforce_safety", "v_ifcs_vector_decoupling_off", "v_ifcs_vector_decoupling_on",
    "v_ifcs_vector_decoupling_toggle", "v_ifcs_wind_compensation_off", "v_ifcs_wind_compensation_on",
    "v_ifcs_wind_compensation_toggle", "v_inc_scan_focus_level", "v_invoke_ping", "v_jettison_volatile_cargo",
    "v_light_amplification_off", "v_light_amplification_on", "v_light_amplification_toggle", "v_lights",
    "v_lights_off", "v_lights_on", "v_lock_all_doors", "v_lock_all_ports", "v_master_mode_cycle",
    "v_master_mode_set_nav", "v_master_mode_set_scm", "v_mining_use_consumable1", "v_mining_use_consumable2",
    "v_mining_use_consumable3", "v_mining_use_permanent_modifier", "v_open_all_doors", "v_operator_mode_cycle_back",
    "v_operator_mode_cycle_forward", "v_power_set_off", "v_power_set_on", "v_power_set_shields_off",
    "v_power_set_shields_on", "v_power_set_thrusters_off", "v_power_set_thrusters_on", "v_power_set_weapons_off",
    "v_power_set_weapons_on", "v_power_toggle", "v_power_toggle_shields", "v_power_toggle_thrusters",
    "v_power_toggle_weapons", "v_retract_landing_system", "v_salvage_cycle_modifiers_focused",
    "v_salvage_cycle_modifiers_left", "v_salvage_cycle_modifiers_right", "v_salvage_cycle_modifiers_structural",
    "v_salvage_decrease_beam_spacing", "v_salvage_focus_all_heads", "v_salvage_focus_disintegrate",
    "v_salvage_focus_fracture", "v_salvage_focus_left", "v_salvage_focus_right", "v_salvage_increase_beam_spacing",
    "v_salvage_reset_gimbal", "v_salvage_toggle_beam_spacing_axis", "v_salvage_toggle_gimbal_mode",
    "v_scanning_trigger_scan", "v_self_destruct", "v_set_flight_mode", "v_set_guns_mode", "v_set_mining_mode",
    "v_set_quantum_mode", "v_set_refuel_mode", "v_set_salvage_mode", "v_set_scan_mode", "v_starmap", "v_target_hail",
    "v_toggle_all_doorlocks", "v_toggle_all_doors", "v_toggle_all_portlocks", "v_toggle_docking_request",
    "v_toggle_landing_system", "v_toggle_mining_laser_type", "v_toggle_qdrive_engagement", "v_transform_cycle",
    "v_transform_deploy", "v_transform_retract", "v_unlock_all_doors", "v_unlock_all_ports", "v_vtol_off",
    "v_vtol_on", "v_vtol_toggle", "v_weapon_gimbals_state_set_locked", "v_weapon_gimbals_state_set_unlocked",
    "v_weapon_gimbals_state_toggle", "v_weapon_pip_combination_type_set_combined_weapon_group",
    "v_weapon_pip_combination_type_set_single", "v_weapon_pip_combination_type_toggle", "v_weapon_pip_fade_off",
    "v_weapon_pip_fade_on", "v_weapon_pip_fade_toggle", "v_weapon_pip_prec_line_off", "v_weapon_pip_prec_line_on",
    "v_weapon_pip_prec_line_toggle", "v_weapon_pip_set_lag", "v_weapon_pip_set_lead", "v_weapon_pip_toggle_lead_lag",
    "v_weapon_staggered_fire_off", "v_weapon_staggered_fire_on", "v_weapon_staggered_fire_toggle",
    "v_weapon_ui_scale_off", "v_weapon_ui_scale_on", "v_weapon_ui_scale_toggle", "visor_wipe",
];

/// Actions that only work while the key is held: a trigger is one short press, so they stay keys.
pub const HELD_DOWN: &[&str] = &["foip_pushtotalk", "foip_pushtotalk_proximity"];

/// Whether the name is written the way the game writes the names it lists: lower case letters, digits and `_`.
fn plain_name(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// The proof that the player pressed a key for an action just now. [`Probe::fire`] wants one, so no code path that
/// has none can trigger an action. Only the handling of a press of a key makes one (a test reads the source).
#[derive(Clone, Copy, Debug)]
pub struct Press(());

impl Press {
    /// The player pressed a key for an action. Call it only where that press is handled, never from a timer, a
    /// reading of the telemetry or the anti-AFK.
    pub fn by_player() -> Press {
        Press(())
    }
}

/// The request `TriggerGameActionRequest` for the action with this name; `None` for a name that is
/// not written the way the game writes its names or is [`forbidden`]. A hold of `hold_ms` milliseconds goes along only
/// where asked.
pub fn trigger_request(name: &str, hold_ms: Option<u32>) -> Option<Vec<u8>> {
    // A few names of the game carry capitals (`toggleEquipHelmet`): those go exactly as the list writes them.
    if forbidden(name) || !(plain_name(name) || USUALLY_LISTED.contains(&name)) {
        return None;
    }
    let mut writer = Writer::new().text(1, name);
    if let Some(hold) = hold_ms {
        writer = writer.int(2, i64::from(hold));
    }
    Some(writer.finish())
}

/// The status of `TriggerGameActionResponse`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ok,
    UnknownAction,
    /// The map of the action is not active right now (not in a seat, for example).
    MapInactive,
    /// The same action again within 200 milliseconds, or a hold of it still active.
    RateLimited,
    Failed,
    HoldNotAllowed,
    /// The game blocks the action now (a cutscene, an open menu).
    Filtered,
    /// A number the game did not have when this was written (also 0, unspecified).
    Other(u64),
}

impl Status {
    pub fn of_code(code: u64) -> Status {
        match code {
            1 => Status::Ok,
            2 => Status::UnknownAction,
            3 => Status::MapInactive,
            4 => Status::RateLimited,
            5 => Status::Failed,
            6 => Status::HoldNotAllowed,
            7 => Status::Filtered,
            other => Status::Other(other),
        }
    }

    /// The text key of the status in words.
    pub fn text_key(self) -> &'static str {
        match self {
            Status::Ok => "tm_akt_ok",
            Status::UnknownAction => "tm_akt_unbekannt",
            Status::MapInactive => "tm_akt_karte",
            Status::RateLimited => "tm_akt_zu_schnell",
            Status::Failed => "tm_akt_fehlgeschlagen",
            Status::HoldNotAllowed => "tm_akt_halten",
            Status::Filtered => "tm_akt_gefiltert",
            Status::Other(_) => "tm_akt_anders",
        }
    }
}

/// How a call of the game ended without a message of its own: what the game said in gRPC, or that it said nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// `UNAUTHENTICATED`: the passphrase is missing or wrong (`had_key`: whether one was sent).
    Unauthenticated { had_key: bool },
    /// `RESOURCE_EXHAUSTED`: after a burst of wrong passphrases the game refuses every call for up to a second.
    Busy,
    /// `UNAVAILABLE`: the game has no passphrase yet.
    NoGameKey,
    /// `PERMISSION_DENIED`, `FAILED_PRECONDITION` or `UNIMPLEMENTED`: the actions are not turned on in the game.
    NotEnabled,
    /// Any other status of gRPC, with its number.
    Error(u32),
    /// The call ended without a message and without a status (or the connection broke): nothing is known.
    NoAnswer,
}

/// The numbers of gRPC statuses that mean the actions are not turned on in the game.
const NOT_ENABLED: [u32; 3] = [7, 9, 12];
const BUSY: u32 = 8;
const UNAVAILABLE: u32 = 14;

impl Failure {
    /// Reads the answer of a call that gave no message.
    fn of(status: Option<u32>, had_key: bool) -> Failure {
        match status {
            Some(http2::GRPC_UNAUTHENTICATED) => Failure::Unauthenticated { had_key },
            Some(BUSY) => Failure::Busy,
            Some(UNAVAILABLE) => Failure::NoGameKey,
            Some(code) if NOT_ENABLED.contains(&code) => Failure::NotEnabled,
            Some(0) | None => Failure::NoAnswer,
            Some(code) => Failure::Error(code),
        }
    }

    /// The text key of what happened, in words.
    pub fn text_key(self) -> &'static str {
        match self {
            Failure::Unauthenticated { had_key: false } => "tm_akt_kennwort_fehlt",
            Failure::Unauthenticated { had_key: true } => "tm_akt_kennwort_falsch",
            Failure::Busy => "tm_akt_ansturm",
            Failure::NoGameKey => "tm_akt_spiel_kennwort",
            Failure::NotEnabled => "tm_akt_aus",
            Failure::Error(_) => "tm_akt_fehler",
            Failure::NoAnswer => "tm_akt_keine_antwort",
        }
    }
}

/// What came of triggering an action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fired {
    /// The game carried it out.
    Done,
    /// The game answered with another status, and its message.
    Refused(Status, String),
    /// The game did not take the call.
    Failed(Failure),
    /// No server answers: the game does not run or serves no telemetry.
    NoServer,
}

impl Fired {
    /// The name of what came of it for the log, as the service of the game names its states.
    pub fn log_word(&self) -> String {
        match self {
            Fired::Done => "OK".into(),
            Fired::Refused(status, message) => {
                let name = match status {
                    Status::Ok => "OK",
                    Status::UnknownAction => "UNKNOWN_ACTION",
                    Status::MapInactive => "MAP_INACTIVE",
                    Status::RateLimited => "RATE_LIMITED",
                    Status::Failed => "FAILED",
                    Status::HoldNotAllowed => "HOLD_NOT_ALLOWED",
                    Status::Filtered => "FILTERED",
                    Status::Other(_) => "OTHER",
                };
                match status {
                    Status::Other(code) => format!("{name} {code} {message}").trim_end().to_string(),
                    _ => format!("{name} {message}").trim_end().to_string(),
                }
            }
            Fired::Failed(failure) => format!("CALL_FAILED {}", failure.text_key()),
            Fired::NoServer => "NO_SERVER".into(),
        }
    }

    /// The text key of what came of it, in words.
    pub fn text_key(&self) -> &'static str {
        match self {
            Fired::Done => Status::Ok.text_key(),
            Fired::Refused(status, _) => status.text_key(),
            Fired::Failed(failure) => failure.text_key(),
            Fired::NoServer => "tm_akt_kein_server",
        }
    }
}

/// The short word of a text key of [`Fired::text_key`] or [`Listing::text_key`] for a key of the Stream Deck: the same
/// key with `tm_akt_k_` in place of `tm_akt_`.
pub fn short_key(text_key: &str) -> String {
    text_key.replacen("tm_akt_", "tm_akt_k_", 1)
}

/// Reads `TriggerGameActionResponse`.
pub fn read_response(message: &[u8]) -> Fired {
    let Some(fields) = wire::fields(message) else { return Fired::Refused(Status::Other(0), String::new()) };
    let code = match wire::last(&fields, 1) {
        Some(Raw::Varint(code)) => code,
        _ => 0,
    };
    let text = match wire::last(&fields, 2) {
        Some(Raw::Bytes(bytes)) => String::from_utf8_lossy(bytes).into_owned(),
        _ => String::new(),
    };
    match Status::of_code(code) {
        Status::Ok => Fired::Done,
        status => Fired::Refused(status, text),
    }
}

/// What the game lets trigger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Listing {
    /// No server answers.
    NoServer,
    /// The game did not answer the question.
    Failed(Failure),
    /// The game answers, but lists no action: the actions are off in the game.
    Off,
    /// The names the game lists, exactly as it writes them.
    On(Vec<String>),
}

impl Listing {
    /// Whether the game takes this action of VerseKit from outside now.
    pub fn takes(&self, action: GameAction) -> bool {
        matches!(self, Listing::On(names) if names.iter().any(|n| n == action.name()))
    }

    /// Whether the game lists an action with exactly this name and it may be sent.
    pub fn takes_name(&self, name: &str) -> bool {
        !forbidden(name) && matches!(self, Listing::On(names) if names.iter().any(|n| n == name))
    }

    /// Every action the game lists that may be sent, by name.
    pub fn names(&self) -> Vec<String> {
        match self {
            Listing::On(names) => names.iter().filter(|n| !forbidden(n)).cloned().collect(),
            _ => Vec::new(),
        }
    }

    /// The actions of VerseKit the game takes from outside now.
    pub fn taken(&self) -> Vec<GameAction> {
        GameAction::ALL.into_iter().filter(|action| self.takes(*action)).collect()
    }

    /// The text key of the state, in words.
    pub fn text_key(&self) -> &'static str {
        match self {
            Listing::NoServer => "s_sp_aktionen_kein_spiel",
            Listing::Failed(failure) => failure.text_key(),
            Listing::Off => Failure::NotEnabled.text_key(),
            Listing::On(_) => "s_sp_aktionen_an",
        }
    }
}

/// Reads `ListTriggerableActionsResponse`: the names of its actions, exactly as written.
pub fn read_list(message: &[u8]) -> Vec<String> {
    let Some(fields) = wire::fields(message) else { return Vec::new() };
    wire::all(&fields, 1)
        .into_iter()
        .filter_map(|raw| match raw {
            Raw::Bytes(inner) => wire::fields(inner),
            _ => None,
        })
        .filter_map(|action| match wire::last(&action, 1) {
            Some(Raw::Bytes(name)) if !name.is_empty() => Some(String::from_utf8_lossy(name).into_owned()),
            _ => None,
        })
        .collect()
}

/// How long a connection attempt may take; on this computer a refusal comes at once.
const CONNECT: Duration = Duration::from_millis(500);
/// How long one call may take as a whole.
const CALL: Duration = if cfg!(test) { Duration::from_secs(30) } else { Duration::from_secs(2) };
/// The longest wait of one read.
const READ_WAIT: Duration = Duration::from_millis(250);

/// How a question to the game ended.
enum Asked {
    NoServer,
    Failed(Failure),
}

/// Calls a method at `address` (the port of `key` where it names one) with the passphrase of `key`: the first message
/// of the answer, or how it ended without one.
fn ask(address: SocketAddr, key: &Key, path: &str, request: &[u8]) -> Result<Vec<u8>, Asked> {
    let ip = match key.host {
        Host::Here if address.ip().is_loopback() => address.ip(),
        Host::Other(ip) if super::remote::home_network(ip) => ip,
        _ => return Err(Asked::NoServer),
    };
    let address = SocketAddr::new(ip, key.port.unwrap_or(address.port()));
    let mut link = TcpStream::connect_timeout(&address, CONNECT).map_err(|_| Asked::NoServer)?;
    let _ = link.set_nodelay(true);
    let _ = link.set_read_timeout(Some(READ_WAIT));
    let until = Instant::now() + CALL;
    let authority = address.to_string();
    let had_key = key.passphrase.is_some();
    let go_on = || Instant::now() < until;
    let reply = http2::call_method(&mut link, &authority, path, request, key.passphrase.as_ref(), &go_on)
        .unwrap_or(Reply { message: None, grpc_status: None });
    match reply {
        Reply { grpc_status: Some(http2::GRPC_UNAUTHENTICATED), .. } => {
            Err(Asked::Failed(Failure::Unauthenticated { had_key }))
        }
        Reply { message: Some(message), .. } => Ok(message),
        Reply { grpc_status, .. } => Err(Asked::Failed(Failure::of(grpc_status, had_key))),
    }
}

/// Triggers `action` in the game at `address` (on this computer only), for a press of the player.
pub fn fire_at(address: SocketAddr, key: &Key, action: GameAction, press: Press) -> Fired {
    fire_named_at(address, key, action.name(), press)
}

/// Triggers the action with this name of the game at `address` (on this computer only), for a press of the player.
pub fn fire_named_at(address: SocketAddr, key: &Key, name: &str, _press: Press) -> Fired {
    send_trigger(address, key, name, None)
}

fn send_trigger(address: SocketAddr, key: &Key, name: &str, hold_ms: Option<u32>) -> Fired {
    let Some(request) = trigger_request(name, hold_ms) else {
        return Fired::Refused(Status::Filtered, String::new());
    };
    match ask(address, key, http2::TRIGGER_PATH, &request) {
        Err(Asked::NoServer) => Fired::NoServer,
        Err(Asked::Failed(failure)) => Fired::Failed(failure),
        Ok(message) => read_response(&message),
    }
}

/// Asks the game at `address` what it lets trigger. This triggers nothing.
pub fn list_at(address: SocketAddr, key: &Key) -> Listing {
    match ask(address, key, http2::LIST_PATH, &[]) {
        Err(Asked::NoServer) => Listing::NoServer,
        Err(Asked::Failed(failure)) => Listing::Failed(failure),
        Ok(message) => {
            let names = read_list(&message);
            if names.is_empty() { Listing::Off } else { Listing::On(names) }
        }
    }
}

/// How long a look at the list holds.
pub const LOOK_EVERY: Duration = Duration::from_secs(10);
/// How long the actions count as off after the game said so, though it listed them before.
const HELD_OFF: Duration = Duration::from_secs(60);

#[derive(Default)]
struct Looked {
    listing: Option<Listing>,
    /// The names of the last list that had any.
    last: Option<Vec<String>>,
    at: Option<Instant>,
    busy: bool,
    held_off_until: Option<Instant>,
}

/// Gives the passphrase and the port of the game, asked anew before each call.
type Source = dyn Fn() -> Key + Send;

/// What the game lets trigger, asked in a thread of its own at most every [`LOOK_EVERY`], so whoever asks never
/// waits for the game, and the triggering itself.
#[derive(Clone)]
pub struct Probe {
    address: SocketAddr,
    key: Arc<Mutex<Box<Source>>>,
    looked: Arc<Mutex<Looked>>,
    allowed: Arc<dyn Fn() -> bool + Send + Sync>,
}

impl Probe {
    /// Against the game on this computer; `key` gives the passphrase before each call
    /// ([`super::passphrase_of`]), `allowed` is asked before each look and each call (the setting of the telemetry).
    pub fn new(key: impl Fn() -> Key + Send + 'static, allowed: impl Fn() -> bool + Send + Sync + 'static) -> Probe {
        Probe::at(super::ADDRESS, key, allowed)
    }

    /// [`Probe::new`] against another address on this computer, for the tests.
    pub fn at(
        address: SocketAddr,
        key: impl Fn() -> Key + Send + 'static,
        allowed: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Probe {
        Probe { address, key: Arc::new(Mutex::new(Box::new(key))), looked: Arc::default(), allowed: Arc::new(allowed) }
    }

    fn looked(&self) -> std::sync::MutexGuard<'_, Looked> {
        self.looked.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn key(&self) -> Key {
        (self.key.lock().unwrap_or_else(PoisonError::into_inner))()
    }

    /// The last answer; a new look starts in the background when it is older than [`LOOK_EVERY`]. `NoServer` until
    /// the first look came back and while the telemetry is off in VerseKit.
    pub fn listing(&self) -> Listing {
        if !(self.allowed)() {
            return Listing::NoServer;
        }
        let now = Instant::now();
        let mut looked = self.looked();
        let stale = looked.at.is_none_or(|at| now.duration_since(at) >= LOOK_EVERY);
        if stale && !looked.busy {
            looked.busy = true;
            let (probe, store) = (self.clone(), Arc::clone(&self.looked));
            let spawned = std::thread::Builder::new().name("telemetrie-aktionen".into()).spawn(move || {
                let listing = list_at(probe.address, &probe.key());
                let mut looked = store.lock().unwrap_or_else(PoisonError::into_inner);
                if let Listing::On(_) = &listing {
                    looked.last = Some(listing.names());
                }
                looked.listing = Some(listing);
                looked.at = Some(Instant::now());
                looked.busy = false;
            });
            if spawned.is_err() {
                looked.busy = false;
            }
        }
        if looked.held_off_until.is_some_and(|until| now < until) {
            return Listing::Off;
        }
        looked.listing.clone().unwrap_or(Listing::NoServer)
    }

    /// Whether the actions of the game may be asked and triggered at all (the telemetry in VerseKit).
    pub fn allowed(&self) -> bool {
        (self.allowed)()
    }

    /// The actions that go to the game only through the telemetry and never press a key: [`USUALLY_LISTED`] and what
    /// the game lists besides them (now, or else the last time).
    pub fn direct_names(&self) -> Vec<String> {
        let more = match self.listing() {
            listing @ Listing::On(_) => listing.names(),
            _ => self.looked().last.clone().unwrap_or_default(),
        };
        let mut names: Vec<String> = USUALLY_LISTED.iter().map(|n| (*n).to_string()).collect();
        names.extend(more.into_iter().filter(|n| !USUALLY_LISTED.contains(&n.as_str())));
        names.retain(|name| !forbidden(name) && !HELD_DOWN.contains(&name.as_str()));
        names
    }

    /// Whether the game takes this action from outside now ([`Probe::listing`]).
    pub fn takes(&self, action: GameAction) -> bool {
        self.listing().takes(action)
    }

    /// Triggers `action` for a press of the player and notes what came of it: where the game did not take the call,
    /// the next look comes at once, and "not turned on" holds the actions off for a while.
    pub fn fire(&self, action: GameAction, press: Press) -> Fired {
        self.fire_named(action.name(), press)
    }

    /// Like [`Probe::fire`] for any action the game lists, by its name.
    pub fn fire_named(&self, name: &str, press: Press) -> Fired {
        self.send(name, None, press)
    }

    /// Like [`Probe::fire_named`] for one of [`HOLDABLE`], held for `held` in the game.
    pub fn fire_held(&self, name: &str, held: Duration, press: Press) -> Fired {
        let ms = u32::try_from(held.as_millis()).unwrap_or(HOLD_MS.1).clamp(HOLD_MS.0, HOLD_MS.1);
        self.send(name, Some(ms), press)
    }

    fn send(&self, name: &str, hold_ms: Option<u32>, _press: Press) -> Fired {
        if !(self.allowed)() {
            return Fired::NoServer;
        }
        let fired = send_trigger(self.address, &self.key(), name, hold_ms);
        let mut looked = self.looked();
        match &fired {
            Fired::Done | Fired::Refused(..) => looked.held_off_until = None,
            Fired::Failed(Failure::NotEnabled) => {
                looked.held_off_until = Some(Instant::now() + HELD_OFF);
                looked.at = None;
            }
            Fired::Failed(_) | Fired::NoServer => looked.at = None,
        }
        fired
    }
}

#[cfg(test)]
mod tests;
