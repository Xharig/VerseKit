#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""The pages of the devices that choose instead of paging: what each area holds.

The column on the left keeps the four areas. A press on an area opens its selection page, one key for each page of the
area, and the second press opens the page. No page has a follow-up page: what stood on follow-up pages lies on pages
of its own, each named after what it holds. The four permanent keys stand on every page.

The tables below name keys by what they do (the third part of a token of the layout); the token, with its name, comes
from the layout, so a name is written in one place only.
"""
import streamdeck_profile_neu as neu

# The decks smaller than 8 x 4 keys, by columns and rows: the places of a selection page and of a page (the keys that
# stay and the keys of the areas take the others). `side` says which areas have a key in the column on the left, `fifth`
# where the key of an area without one stands, `stay` which of the permanent keys stand on every page (the others stand
# on the first page of an area that has them), `start` whether a start page holds the four areas.
SMALL = {
    (5, 3): dict(side=["Flug", "Arbeit", "Zu Fuß"], fifth=(2, 2), stay={(3, 2): 2, (4, 2): 3}, start=False),
    (3, 4): dict(side=["Flug", "Arbeit", "Zu Fuß", "VerseKit"], fifth=None, stay={(1, 3): 2, (2, 3): 3}, start=False),
    (3, 2): dict(side=None, fifth=None, stay={}, start=True),
}

# The permanent keys that do not stay on every page stand on these pages, at their end.
ELSEWHERE = ["Flug", "Körper"]

# The places of a page for keys: the rows 1 to 3 and the first three places of row 4; the permanent keys take the rest.
PLACES = [(column, row) for row in range(3) for column in range(1, 8)] + [(1, 3), (2, 3), (3, 3)]

# The pages of each area in the order of the selection page: (name, symbol). Pages the layout has keep its rows.
AREAS = {
    "Flug": [
        ("Flug", "plane"), ("Kampf", "crosshair"), ("Ziele", "target"), ("Energie", "zap"), ("Schiff", "rocket"),
        ("Zielhilfe", "locate-fixed"), ("Flughilfe", "compass"), ("Geschütz", "radar"), ("Modi & Notfall", "siren"),
    ],
    "Arbeit": [
        ("Bergbau", "pickaxe"), ("Bergung", "recycle"), ("Scannen", "scan-search"), ("Fahrzeug", "car"),
        ("Laser & Kamera", "camera"),
    ],
    "Zu Fuß": [
        ("Körper", "heart-pulse"), ("Waffen", "swords"), ("Funk & VR", "megaphone"), ("Emotes", "face-grinning"),
        ("Emotes 2", "party-popper"), ("Mehr zu Fuß", "footprints"),
    ],
    "VerseKit": [("Übersicht", "layout-dashboard"), ("Mehr", "ellipsis"), ("Weitere", "plus")],
}

# The page "Weitere": keys by what they do, then keys with a name of their own here, then what the profile before had
# and no other page holds.
MORE = [
    "straftat", "ort", "auftrag", "hotkey:Staffellager scannen", "hotkey:Handle suchen", "hotkey:Spielbild aufnehmen",
    "hotkey:Signatur anlernen",
]
MORE_NAMED = [
    "Fahrzeug Kamera|a|v_mgv_switch_brake_on_idle", "Fahrzeug −|a|vehicle_general.v_view_zoom_out",
    "Fahrzeug +|a|vehicle_general.v_view_zoom_in",
]
neu.NAMES_EN.update({"Fahrzeug Kamera": "Vehicle camera", "Fahrzeug −": "Vehicle −", "Fahrzeug +": "Vehicle +"})
neu.EN_PAGES.update({
    "Ziele": "Targets", "Energie": "Power", "Modi & Notfall": "Modes & emergency", "Laser & Kamera": "Lasers & camera",
    "Mehr zu Fuß": "More on foot", "Weitere": "More actions",
})

# Keys that carry another name here than on the dial they come from, where two of one page would read alike.
RENAMED = {"v_salvage_reset_gimbal": "Gimbal mittig"}

# The pages the layout does not have: rows of places, each entry a key by what it does, `-` for a free place.
SHARED = {
    "Ziele": [
        ["v_target_cycle_hostile_reset", "v_target_cycle_hostile_back", "v_target_cycle_hostile_fwd", "-",
         "v_target_cycle_in_view_reset", "v_target_cycle_in_view_back", "v_target_cycle_in_view_fwd"],
        ["v_target_lock_selected", "v_target_cycle_subitem_back", "v_target_cycle_subitem_fwd", "-",
         "v_weapon_reset_max_missiles", "v_weapon_decrease_max_missiles", "v_weapon_increase_max_missiles"],
    ],
    "Energie": [
        ["v_power_toggle_weapons", "v_engineering_assignment_weapons_decrease",
         "v_engineering_assignment_weapons_increase", "-", "v_power_toggle_thrusters",
         "v_engineering_assignment_engine_decrease", "v_engineering_assignment_engine_increase"],
        ["v_power_toggle_shields", "v_engineering_assignment_shields_decrease",
         "v_engineering_assignment_shields_increase", "-", "v_engineering_assignment_reset", "v_cooler_throttle_down",
         "v_cooler_throttle_up"],
        ["v_shield_reset_level", "v_shield_raise_level_back", "v_shield_raise_level_forward"],
    ],
    # The dangerous keys stand together in the last row, away from the others.
    "Modi & Notfall": [
        ["v_toggle_docking_request", "v_set_scan_mode", "v_toggle_qdrive_engagement", "v_toggle_jump_request",
         "v_space_brake", "v_view_look_behind", "v_target_hail"],
        ["turret_change_position", "v_enter_remote_turret_3", "turret_recenter", "turret_remote_cycle_prev",
         "turret_remote_cycle_next", "turret_mouse_mode_cycle", "pl_exit"],
        ["v_weapon_countermeasure_decoy_burst_increase", "v_weapon_suppress_aim_assists_hold",
         "v_weapon_aim_type_cycle"],
        ["v_eject", "v_self_destruct", "v_emergency_exit"],
    ],
    # The key that throws cargo off stands at the end of the block, away from the keys pressed often.
    "Laser & Kamera": [
        ["v_toggle_mining_laser_type", "v_decrease_mining_throttle", "v_increase_mining_throttle",
         "v_mining_use_permanent_modifier", "spaceship_view.v_view_zoom_out", "spaceship_view.v_view_zoom_in",
         "v_salvage_reset_gimbal"],
        ["v_salvage_cycle_modifiers_focused", "v_salvage_decrease_beam_spacing", "v_salvage_increase_beam_spacing",
         "v_salvage_cycle_modifiers_structural", "v_salvage_cycle_modifiers_left",
         "v_salvage_cycle_modifiers_right"],
        ["v_set_scan_mode", "v_dec_scan_focus_level", "v_inc_scan_focus_level",
         "v_ifcs_speed_limiter_toggle", "v_ifcs_speed_limiter_down", "v_ifcs_speed_limiter_up",
         "v_jettison_volatile_cargo"],
        ["hotkey:Raffinerie lesen", "hotkey:Bauplan erfassen", "hotkey:Mein Lager scannen"],
    ],
    "Mehr zu Fuß": [
        ["reload", "prevweapon", "nextweapon", "-", "weapon_change_firemode", "player.zoom_out", "player.zoom_in"],
        ["fps", "toggle_contact", "hotkey:Freie Sicht (Halten)", "select_gadget_pit", "pl_exit"],
    ],
}
