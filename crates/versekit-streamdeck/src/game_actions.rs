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

//! Every action of the game a key of the deck can be given, by the area the game files it under. The action picker
//! offers all of them, also those the control profile of the game has no key for.

#[rustfmt::skip]
pub const AREAS: &[(&str, &[&str])] = &[
    ("lights_controller", &[
        "v_lights", "v_lights_off", "v_lights_on",
    ]),
    ("player", &[
        "mobiglas", "toggleEquipHelmet", "toggle_flashlight", "v_starmap", "visor_wipe",
    ]),
    ("player_choice", &[
        "pc_pit_inventory",
    ]),
    ("player_emotes", &[
        "emote_agree", "emote_angry", "emote_atease", "emote_attention", "emote_blah", "emote_bored", "emote_bow",
        "emote_burp", "emote_cheer", "emote_chicken", "emote_clap", "emote_come", "emote_cry", "emote_dance",
        "emote_disagree", "emote_failure", "emote_flex", "emote_flirt", "emote_gasp", "emote_gloat", "emote_greet",
        "emote_laugh", "emote_launch", "emote_point", "emote_rude", "emote_salute", "emote_sit", "emote_sleep",
        "emote_smell", "emote_taunt", "emote_threaten", "emote_wait", "emote_wave", "emote_whistle",
    ]),
    ("player_input_optical_tracking", &[
        "foip_cyclechannel", "foip_pushtotalk", "foip_pushtotalk_proximity", "foip_viewownplayer", "headtrack_enabled",
        "headtrack_recenter_device", "hmd_recenter", "hmd_theater_mode_toggle", "hmd_toggle",
    ]),
    ("seat_general", &[
        "v_close_all_doors", "v_lock_all_doors", "v_lock_all_ports", "v_open_all_doors", "v_toggle_all_doorlocks",
        "v_toggle_all_doors", "v_toggle_all_portlocks", "v_unlock_all_doors", "v_unlock_all_ports", "v_eject",
        "v_emergency_exit", "v_enter_remote_turret_1", "v_enter_remote_turret_2", "v_enter_remote_turret_3",
        "v_light_amplification_off", "v_light_amplification_on", "v_light_amplification_toggle",
        "v_operator_mode_cycle_back", "v_operator_mode_cycle_forward", "v_set_flight_mode", "v_set_guns_mode",
        "v_set_mining_mode", "v_set_quantum_mode", "v_set_refuel_mode", "v_set_salvage_mode", "v_set_scan_mode",
    ]),
    ("spaceship_docking", &[
        "v_toggle_docking_request",
    ]),
    ("spaceship_general", &[
        "v_flightready", "v_self_destruct",
    ]),
    ("spaceship_mining", &[
        "v_toggle_mining_laser_type", "v_mining_use_consumable1", "v_mining_use_consumable2",
        "v_mining_use_consumable3", "v_mining_use_permanent_modifier", "v_jettison_volatile_cargo",
    ]),
    ("spaceship_movement", &[
        "v_atc_request", "v_atc_loading_area_request", "v_toggle_landing_system", "v_deploy_landing_system",
        "v_retract_landing_system", "v_flight_advanced_hud_off", "v_flight_advanced_hud_on",
        "v_flight_advanced_hud_toggle", "v_ifcs_toggle_gforce_safety", "v_ifcs_gsafe_on", "v_ifcs_gsafe_off",
        "v_ifcs_command_off", "v_ifcs_command_on", "v_ifcs_command_toggle", "v_ifcs_core_off", "v_ifcs_core_on",
        "v_ifcs_core_toggle", "v_ifcs_gravity_compensation_off", "v_ifcs_gravity_compensation_on",
        "v_ifcs_gravity_compensation_toggle", "v_ifcs_proximity_assist_off", "v_ifcs_proximity_assist_on",
        "v_ifcs_proximity_assist_toggle", "v_ifcs_reset_gmeter_max", "v_ifcs_speed_limiter_off",
        "v_ifcs_speed_limiter_on", "v_ifcs_speed_limiter_toggle", "v_ifcs_speed_limiter_down",
        "v_ifcs_speed_limiter_up", "v_ifcs_stability_off", "v_ifcs_stability_on", "v_ifcs_stability_toggle",
        "v_ifcs_toggle_esp", "v_ifcs_vector_decoupling_off", "v_ifcs_vector_decoupling_on",
        "v_ifcs_vector_decoupling_toggle", "v_ifcs_wind_compensation_off", "v_ifcs_wind_compensation_on",
        "v_ifcs_wind_compensation_toggle", "v_ifcs_throttle_swap_mode", "v_ifcs_throttle_set_sticky",
        "v_ifcs_throttle_set_normal", "v_master_mode_cycle", "v_master_mode_set_nav", "v_master_mode_set_scm",
        "v_transform_cycle", "v_transform_deploy", "v_transform_retract", "v_vtol_off", "v_vtol_on", "v_vtol_toggle",
    ]),
    ("spaceship_power", &[
        "v_power_set_off", "v_power_set_on", "v_power_set_shields_off", "v_power_set_shields_on",
        "v_power_set_thrusters_off", "v_power_set_thrusters_on", "v_power_set_weapons_off", "v_power_set_weapons_on",
        "v_power_toggle", "v_power_toggle_shields", "v_power_toggle_thrusters", "v_power_toggle_weapons",
    ]),
    ("spaceship_quantum", &[
        "v_toggle_qdrive_engagement",
    ]),
    ("spaceship_radar", &[
        "v_invoke_ping",
    ]),
    ("spaceship_salvage", &[
        "v_salvage_toggle_gimbal_mode", "v_salvage_reset_gimbal", "v_salvage_increase_beam_spacing",
        "v_salvage_decrease_beam_spacing", "v_salvage_toggle_beam_spacing_axis", "v_salvage_focus_all_heads",
        "v_salvage_focus_left", "v_salvage_focus_right", "v_salvage_focus_fracture", "v_salvage_focus_disintegrate",
        "v_salvage_cycle_modifiers_focused", "v_salvage_cycle_modifiers_left", "v_salvage_cycle_modifiers_right",
        "v_salvage_cycle_modifiers_structural", "tractor_beam_vehicle_increase_distance",
        "tractor_beam_vehicle_decrease_distance",
    ]),
    ("spaceship_scanning", &[
        "v_scanning_trigger_scan", "v_inc_scan_focus_level", "v_dec_scan_focus_level",
    ]),
    ("spaceship_target_hailing", &[
        "v_target_hail",
    ]),
    ("spaceship_weapons", &[
        "v_weapon_gimbals_state_set_locked", "v_weapon_gimbals_state_set_unlocked", "v_weapon_gimbals_state_toggle",
        "v_weapon_pip_combination_type_set_combined_weapon_group", "v_weapon_pip_combination_type_set_single",
        "v_weapon_pip_combination_type_toggle", "v_weapon_pip_fade_off", "v_weapon_pip_fade_on",
        "v_weapon_pip_fade_toggle", "v_weapon_pip_prec_line_off", "v_weapon_pip_prec_line_on",
        "v_weapon_pip_prec_line_toggle", "v_weapon_pip_set_lag", "v_weapon_pip_set_lead",
        "v_weapon_pip_toggle_lead_lag", "v_weapon_staggered_fire_off", "v_weapon_staggered_fire_on",
        "v_weapon_staggered_fire_toggle", "v_weapon_ui_scale_off", "v_weapon_ui_scale_on", "v_weapon_ui_scale_toggle",
    ]),
];
