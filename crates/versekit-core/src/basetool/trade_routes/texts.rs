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

//! The codes of the trade routes in words. A code VerseKit does not know is called unknown, never left out.

use crate::basetool::trade_routes::desk::Refusal;
use crate::language::{t, tf};

/// The text key of a refusal of this area; `None` is the general text of the connection.
pub fn error_key(code: &str) -> Option<&'static str> {
    Some(match code {
        "TRADE_ROUTES_DISABLED" => "s_hr_c_aus",
        "TRADE_ROUTE_DAILY_CAP" => "s_hr_c_tag",
        "TRADE_ROUTE_BUDGET_EXCEEDED" | "RATE_LIMITED" => "s_hr_c_zu_schnell",
        "TRADE_ROUTE_SEARCH_BUSY" | "TRADE_ROUTE_FAST_LANE_BUSY" | "TRADE_ROUTE_EDIT_LIMIT_REACHED" => {
            "s_hr_c_ausgelastet"
        }
        "TRADE_ROUTE_LONG_SLOT_FULL" => "s_hr_c_lange_suche",
        "TRADE_ROUTE_SAVED_LIMIT_REACHED" => "s_hr_c_voll",
        "TRADE_ROUTE_JOB_EXPIRED" => "s_hr_c_abgelaufen",
        "TRADE_ROUTE_BASE_NOT_USABLE" => "s_hr_c_nicht_nutzbar",
        "TRADE_ROUTE_UNKNOWN_REFERENCE" => "s_hr_c_unbekannt",
        "TRADE_ROUTE_SHIP_NOT_OFFERED" | "TRADE_ROUTE_SHIP_NO_SPACESHIP" => "s_hr_c_schiff_weg",
        "TRADE_ROUTE_SHIP_NO_QUANTUM_DRIVE" | "TRADE_ROUTE_DRIVE_UNKNOWN" => "s_hr_c_kein_antrieb",
        "TRADE_ROUTE_SHIP_DRIVE_NOT_OFFERED" => "s_hr_c_antrieb_weg",
        "TRADE_ROUTE_SHIP_DRIVE_NOT_FITTING" => "s_hr_c_antrieb_passt_nicht",
        "TRADE_ROUTE_SHIP_CARGO_UNKNOWN" => "s_hr_c_frachtraum_unbekannt",
        "TRADE_ROUTE_SHIP_NO_CARGO" => "s_hr_c_kein_frachtraum",
        "TRADE_ROUTE_SHIP_RESERVE_ABOVE_CAPACITY" => "s_hr_c_frei_zu_gross",
        "TRADE_ROUTE_END_EXCLUDED" => "s_hr_c_ziel_ausgeschlossen",
        "TRADE_ROUTE_TOO_MANY_TERMINALS" => "s_hr_c_zu_viele_pflicht",
        "TRADE_ROUTE_STOPS_INVALID" => "s_hr_c_stopps",
        "TRADE_ROUTE_N_ABOVE_SEARCH_LIMIT" => "s_hr_c_zu_viele_stopps",
        "TRADE_ROUTE_SYSTEM_UNREACHABLE" => "s_hr_c_unerreichbar",
        "TRADE_ROUTE_POSITION_INVALID" => "s_hr_c_position",
        "TRADE_ROUTE_MARK_INVALID" => "s_hr_c_marke",
        "TRADE_ROUTE_PATH_NOT_FITTING" => "s_hr_c_weg",
        "TRADE_ROUTE_BUILD_START_INVALID" => "s_hr_c_ohne_start",
        "TRADE_ROUTE_HOLD_NOT_ALLOWED" => "s_hr_c_halten",
        "TRADE_ROUTE_NOT_FOUND" => "s_hr_c_route_weg",
        "TRADE_ROUTE_SHARE_NOT_FOUND" => "s_hr_c_code",
        "TRADE_ROUTE_NO_FLIGHT" => "s_hr_c_kein_flug",
        "TRADE_ROUTE_FLIGHT_RUNNING" => "s_hr_c_fliegt_schon",
        "TRADE_ROUTE_FLIGHT_START_USED" => "s_hr_c_flug_beendet",
        "TRADE_ROUTE_TICK_OUT_OF_BOUNDS" => "s_hr_c_menge",
        "VERSION_CONFLICT" => "s_hr_c_veraltet",
        "SCHEMA_INVALID" => "s_hr_c_eingaben",
        "NOT_FOUND" => "s_hr_c_nicht_da",
        "SCOPE_MISSING" => "s_hr_c_recht",
        _ => return None,
    })
}

/// The text of a code.
pub fn error_text(code: &str) -> String {
    match error_key(code) {
        Some(key) => t(key),
        // A code of this family that is newer than VerseKit.
        None if code.starts_with("TRADE_ROUTE") => tf("s_hr_c_neu", &[("code", code.into())]),
        None => crate::basetool::error::error_text(code),
    }
}

/// A refusal with the star systems it names.
pub fn refusal_text(refusal: &Refusal) -> String {
    let text = error_text(&refusal.code);
    if refusal.systems.is_empty() { text } else { format!("{text} {}", refusal.systems.join(", ")) }
}

/// How a computation stands.
pub fn status(code: &str) -> String {
    t(match code {
        "QUEUED" => "s_hr_z_wartet",
        "RUNNING" => "s_hr_z_laeuft",
        "COMPLETED" => "s_hr_z_fertig",
        "DEADLINE" => "s_hr_z_zeit_um",
        "STOPPED" => "s_hr_z_angehalten",
        "DISCARDED" => "s_hr_z_ersetzt",
        "FLIGHT_CHANGED" => "s_hr_z_flug_geaendert",
        "ABORTED" => "s_hr_z_abgebrochen",
        _ => "s_hr_unbekannt",
    })
}

/// The kind of a place.
pub fn kind(code: &str) -> String {
    t(match code {
        "SPACE_STATION" => "s_hr_o_station",
        "CITY" => "s_hr_o_stadt",
        "OUTPOST" => "s_hr_o_posten",
        "OTHER" => "s_hr_o_andere",
        _ => "s_hr_unbekannt",
    })
}

/// A way to load cargo.
pub fn loading(code: &str) -> String {
    t(match code {
        "AUTO_LOAD" => "s_hr_l_auto",
        "LOADING_DOCK" => "s_hr_l_dock",
        "FREIGHT_ELEVATOR" => "s_hr_l_aufzug",
        _ => "s_hr_unbekannt",
    })
}

/// How old a price is.
pub fn price_age(code: &str) -> String {
    t(match code {
        "FRESH" => "s_hr_p_frisch",
        "STALE" => "s_hr_p_alt",
        "EXPIRED" => "s_hr_p_abgelaufen",
        _ => "s_hr_p_unbekannt",
    })
}

/// What a flight was started from.
pub fn source(code: &str) -> String {
    t(match code {
        "COMPUTED" => "s_hr_q_gesucht",
        "SAVED" => "s_hr_q_gespeichert",
        "UNIT" => "s_hr_q_einheit",
        "SHARED" => "s_hr_q_geteilt",
        "MISSION" => "s_hr_q_auftrag",
        _ => "s_hr_unbekannt",
    })
}

/// How a flight ended.
pub fn outcome(code: &str) -> String {
    t(match code {
        "FINISHED" => "s_hr_e_beendet",
        "ABANDONED" => "s_hr_e_abgebrochen",
        _ => "s_hr_unbekannt",
    })
}

fn reason_key(code: &str) -> &'static str {
    match code {
        "ORBIT_DISTANCE" | "SURROUNDING_POSITION" | "BODY_CENTRE" | "SURFACE_ARC" => "s_hr_g_position",
        "NO_DISTANCE" => "s_hr_g_keine_strecke",
        "NO_PATH" | "NO_TUNNEL" => "s_hr_g_kein_weg",
        "DEFAULT_LOADING_VALUES" | "MISSING_BOX_SIZES" => "s_hr_g_laden",
        "SUBSTITUTE_VALUES" | "STALE_LOADOUT_ENTRY" | "EMPTY_LOADOUT_SLOT" | "FACTORY_DRIVE_ASSUMED" => {
            "s_hr_g_antrieb"
        }
        "CARGO_GRID_CAPACITY" => "s_hr_g_frachtraum",
        _ => "s_hr_g_anderer",
    }
}

/// Why a time is an estimate or unknown, each reason once, a line each.
pub fn reasons(codes: &[String]) -> String {
    let mut keys: Vec<&str> = Vec::new();
    for key in codes.iter().map(|c| reason_key(c)) {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys.into_iter().map(t).collect::<Vec<_>>().join("\n")
}
