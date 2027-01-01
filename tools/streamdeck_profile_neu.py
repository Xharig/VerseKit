#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Builds the profile of the new Stream Deck layout for the Stream Deck + XL (German and English).

The layout (17 subpages in four groups, the column of side keys, the column "always", six dials per page) lives in
`streamdeck-plugin/layout-neu.json`. Actions that the shipped profile already has (Elgato hotkeys, website keys, the
plugin's own keys) are taken over from it, the rest are made as plugin actions. Same input, same output, byte for byte.

Usage: py -I tools/streamdeck_profile_neu.py [--check] [--anfrage]
  --anfrage:      writes streamdeck-plugin/tasten-anfrage.json (the keys of the Stream Deck program itself that
                  need a picture); `cargo test -p versekit-streamdeck static_key_pictures -- --ignored` draws them
                  into streamdeck-plugin/tasten-bilder/, the next run embeds them
  without a flag: writes streamdeck-plugin/profiles/VerseKit-StreamDeck-PlusXL-{DE,EN}.streamDeckProfile
  --check:        builds in memory and reports what is missing and which profile is outdated (nothing is written;
                  exit code 1 with an outdated one)
"""
import copy
import io
import json
import re
import subprocess
import sys
import uuid
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROFILES = ROOT / "streamdeck-plugin" / "profiles"
LAYOUT = ROOT / "streamdeck-plugin" / "layout-neu.json"
# The names of the keys: the draft name -> the German name (game terms stay as the game writes them), and the German
# name -> the English one.
NAMES_DE = json.loads((ROOT / "streamdeck-plugin" / "namen.json").read_text(encoding="utf-8"))
NAMES_EN = json.loads((ROOT / "streamdeck-plugin" / "namen-en.json").read_text(encoding="utf-8"))
# The values of the telemetry (the keys of the catalogue): a key of one is always drawn with the new face of the
# plugin, never taken over from the shipped profile.
import re as _re
CATALOG_KEYS = set(_re.findall(r'\n    e\("([a-z_0-9]+)"', (ROOT / "crates" / "versekit-core" / "src" / "telemetry" / "catalog.rs").read_text(encoding="utf-8")))


def shown_name(name, lang):
    """The name a key shows in a language, from the draft name of the layout."""
    german = NAMES_DE.get(name, name)
    return NAMES_EN.get(german, german) if lang == "EN" else german
PICTURES = ROOT / "streamdeck-plugin" / "tasten-bilder"
# The version at the end of the name of every profile, kept beside the edition in the plugin.
_PLUGIN_SOURCE = (ROOT / "crates" / "versekit-streamdeck" / "src" / "plugin.rs").read_text(encoding="utf-8")
PROFILE_VERSION, CHOOSING_VERSION = (
    re.search(rf'{name}: &str = "([^"]+)"', _PLUGIN_SOURCE).group(1)
    for name in ("PROFILE_VERSION", "CHOOSING_VERSION")
)
REQUESTS = {}


def request_stem(lang, name, symbol):
    """The file name of the picture of a key of the Stream Deck program itself."""
    clean = "".join(c if c.isalnum() else "_" for c in f"{lang}-{symbol}-{name}")
    return clean.lower()


STEM = "VerseKit-StreamDeck-PlusXL"
# The key back to the profile the player came from (`name|kind|key|symbol`), and the place of the layout it takes on
# the devices with room for the whole layout: page, row, column.
BACK = "Zurück|z|back|undo-2"
BACK_PAGE, BACK_ROW, BACK_COL, BACK_TAKES = "Übersicht", 0, 6, "Auftrag|v|auftrag_fortschritt"
NAMES_EN["Zurück"] = "Back"


def under_name(page, lang):
    """The page of an area as written small under the name of the area."""
    short = {"Körper": "Vitals", "Zielhilfe": "Pips", "Flughilfe": "IFCS"}.get(page, page)
    return EN_PAGES.get(short, short) if lang == "EN" else short


def rows_with_back(page):
    """The rows of a page of the layout, the back key on its place."""
    rows = [list(row) for row in page["rows"][:4]]
    if page["name"] == BACK_PAGE:
        assert rows[BACK_ROW][BACK_COL] == BACK_TAKES, rows[BACK_ROW][BACK_COL]
        rows[BACK_ROW][BACK_COL] = BACK
    return rows
# The commit that still holds the Plus XL profile of the old edition (the base of the new layout).
OLD_REF = "63dad5ab7"
PLUGIN = "com.xharig.versekit"
NAMESPACE = uuid.UUID("5d6b1c0e-7a0b-4c43-9d55-0f2d6b7a9e11")
STAMP = (2026, 12, 20, 0, 0, 0)

# Pages of the English profile; the layout file carries the German names.
EN_PAGES = {
    "Flug": "Flight", "Kampf": "Combat", "Zielhilfe": "Targeting", "Flughilfe": "Flight aids", "Schiff": "Ship",
    "Geschütz": "Turret", "Bergbau": "Mining", "Bergung": "Salvage", "Scannen": "Scanning", "Fahrzeug": "Vehicle",
    "Körper": "Body", "Waffen": "Weapons", "Funk & VR": "Comms & VR", "Emotes": "Emotes", "Emotes 2": "Emotes 2",
    "Übersicht": "Overview", "Mehr": "More",
}
EN_GROUPS = {"Flug": "Flight", "Arbeit": "Work", "Zu Fuß": "On foot", "VerseKit": "VerseKit"}
GROUP_ICON = {"Flug": "plane", "Arbeit": "pickaxe", "Zu Fuß": "person-standing", "VerseKit": "layers"}

# Telemetry key that reports the state of a switch, and whether the reading is the other way round.
STATE = {
    "v_toggle_landing_system": ("fahrwerk", False), "v_vtol_toggle": ("vtol", False), "v_transform_cycle": ("umbau", False),
    "v_lights": ("licht", False), "v_light_amplification_toggle": ("lichtverstaerkung", False),
    "v_ifcs_vector_decoupling_toggle": ("ifcs_gekoppelt", True), "v_ifcs_speed_limiter_toggle": ("ifcs_tempolimit", False),
    "v_toggle_all_doors": ("tueren", False), "v_toggle_all_doorlocks": ("tuerschloss", False),
    "v_power_toggle": ("strom_alle", False),"v_power_toggle_thrusters": ("strom_triebwerke", False),
    "v_power_toggle_weapons": ("strom_waffen", False), "v_power_toggle_shields": ("strom_schildgeneratoren", False),
    "v_weapon_gimbals_state_toggle": ("gimbal_sperre", True), "v_weapon_staggered_fire_toggle": ("versetztes_feuer", False),
    "v_ifcs_toggle_gforce_safety": ("ifcs_gsafe", False), "v_ifcs_toggle_esp": ("ifcs_esp", False),
    "v_ifcs_proximity_assist_toggle": ("ifcs_naehe", False), "v_ifcs_gravity_compensation_toggle": ("ifcs_schwerkraft", False),
    "v_ifcs_stability_toggle": ("ifcs_stabilitaet", False), "v_ifcs_wind_compensation_toggle": ("ifcs_wind", False),
    "v_ifcs_core_toggle": ("ifcs_kern", False), "v_ifcs_throttle_swap_mode": ("ifcs_tempomat", False),
    "v_ifcs_command_toggle": ("ifcs_befehl", False),
    "v_weapon_ui_scale_toggle": ("grosse_anzeige", False), "v_weapon_pip_prec_line_toggle": ("praezisionslinien", False),
    "v_weapon_pip_toggle_lead_lag": ("vorhalte_pips", False), "v_weapon_pip_fade_toggle": ("verblassende_pips", False),
    "v_weapon_pip_combination_type_toggle": ("einzel_pips", False),
    # The plugin takes the NAV field of the advanced HUD while the ship is in NAV mode.
    "v_flight_advanced_hud_toggle": ("hud_scm", False),
}
# The actions of VerseKit itself (the last part of their UUID) that the plugin draws after the design page.
OWN_LOOK = {
    "seite", "overlay", "haupt", "toene", "durchklick", "haftzettel", "mining-scanner", "zahlen", "raffinerie",
    "contested", "auftrag", "schiff", "version", "seite-auto", "farbe",
}
# Keys of the layout that are no telemetry value of their own: how they are drawn.
NUMBERS = {"umsatz": "umsatz_heute", "umsatz_monat": "umsatz_woche", "bauplaene": "bauplaene_gesamt", "neu": "bauplaene_neu"}
OWN_ACTION = {"raffinerie": "raffinerie", "auftrag": "auftrag", "belegungsordner": "belegungsordner", "schiff": "schiff"}
FACE = {
    "schilde": "schild", "zustand": "balken", "wasserstoff": "balken", "quantum": "balken", "gesundheit": "balken",
    "sauerstoff": "ring", "strahlung": "ring", "kompass": "kompass", "hunger": "balken", "durst": "balken", "boost_vorrat": "boost", "tempo": "spur",
    "puls": "herz", "modus": "modus", "koerpertemperatur": "skala",
    "aussentemperatur": "skala", "schild_schwaechste": "balken",
}
# The dials that show something: the plugin action that draws them.
DISPLAY_DIAL = {
    "pilot": "pilot", "ort": "navigation", "auftrag": "auftragskarte", "instr": "instrumente", "schiff": "schiffskarte",
    "fps": "leistung", "vk": "versekit_karte", "vitals": "vitals",
}
# The dials that act: left, right and press of the first tab (the game actions of the dials of today's profile).
TURN = {
    "v_power_toggle_weapons": ("v_engineering_assignment_weapons_decrease", "v_engineering_assignment_weapons_increase"),
    "v_power_toggle_thrusters": ("v_engineering_assignment_engine_decrease", "v_engineering_assignment_engine_increase"),
    "v_power_toggle_shields": ("v_engineering_assignment_shields_decrease", "v_engineering_assignment_shields_increase"),
    "v_engineering_assignment_reset": ("v_cooler_throttle_down", "v_cooler_throttle_up"),
    "v_target_cycle_hostile_reset": ("v_target_cycle_hostile_back", "v_target_cycle_hostile_fwd"),
    "v_target_cycle_in_view_reset": ("v_target_cycle_in_view_back", "v_target_cycle_in_view_fwd"),
    "v_target_lock_selected": ("v_target_cycle_subitem_back", "v_target_cycle_subitem_fwd"),
    "v_weapon_reset_max_missiles": ("v_weapon_decrease_max_missiles", "v_weapon_increase_max_missiles"),
    "v_ifcs_speed_limiter_toggle": ("v_ifcs_speed_limiter_down", "v_ifcs_speed_limiter_up"),
    "v_toggle_mining_laser_type": ("v_decrease_mining_throttle", "v_increase_mining_throttle"),
    "v_mining_use_permanent_modifier": ("spaceship_view.v_view_zoom_out", "spaceship_view.v_view_zoom_in"),
    "v_salvage_reset_gimbal": ("spaceship_view.v_view_zoom_out", "spaceship_view.v_view_zoom_in"),
    "v_salvage_cycle_modifiers_focused": ("v_salvage_decrease_beam_spacing", "v_salvage_increase_beam_spacing"),
    "v_salvage_cycle_modifiers_structural": ("v_salvage_cycle_modifiers_left", "v_salvage_cycle_modifiers_right"),
    "v_set_scan_mode": ("v_dec_scan_focus_level", "v_inc_scan_focus_level"),
    "v_shield_reset_level": ("v_shield_raise_level_back", "v_shield_raise_level_forward"),
    "turret_recenter": ("turret_remote_cycle_prev", "turret_remote_cycle_next"),
    "v_mgv_switch_brake_on_idle": ("vehicle_general.v_view_zoom_out", "vehicle_general.v_view_zoom_in"),
    "weapon_change_firemode": ("player.zoom_out", "player.zoom_in"),
    "reload": ("prevweapon", "nextweapon"),
}
# Symbol and colour of the tab of a dial, as the dials of the old profile had them.
LOOK = {
    "v_toggle_mining_laser_type": ("pickaxe", "pink"), "v_set_scan_mode": ("scan-search", "tuerkis"),
    "v_power_toggle_thrusters": ("mfd-triebwerke", "violett"), "v_engineering_assignment_reset": ("mfd-kuehler", "tuerkis"),
    "v_ifcs_speed_limiter_toggle": ("gauge", "violett"), "v_mining_use_permanent_modifier": ("camera", "violett"),
    "v_salvage_cycle_modifiers_focused": ("move", "pink"), "v_salvage_cycle_modifiers_structural": ("arrow-left-right", "pink"),
    "v_salvage_reset_gimbal": ("camera", "violett"), "v_power_toggle_weapons": ("mfd-waffen", "rot"),
    "v_power_toggle_shields": ("mfd-schilde", "blau"), "v_target_cycle_hostile_reset": ("crosshair", "orange"),
    "v_target_cycle_in_view_reset": ("locate-fixed", "orange"), "v_target_lock_selected": ("target", "orange"),
    "v_weapon_reset_max_missiles": ("rocket", "rot"), "v_shield_reset_level": ("mfd-schilde", "blau"),
    "turret_recenter": ("crosshair", "orange"), "v_mgv_switch_brake_on_idle": ("camera", "violett"),
    "reload": ("crosshair", "rot"), "weapon_change_firemode": ("crosshair", "rot"),
}


# The tabs of the power dial that only show: symbol, colour and value of the telemetry.
POWER_ONLY = {
    "Strom Radar": ("mfd-radar", "tuerkis", "strom_sensoren"),
    "Strom Leben": ("mfd-lebenserhaltung", "blau", "strom_lebenserhaltung"),
}


def ident(action):
    """The key by which the layout names an action of the shipped profile."""
    uuid_tail = action.get("UUID", "").split(".")[-1]
    settings = action.get("Settings") or {}
    title = next((s.get("Title", "").replace("\n", " ") for s in action.get("States") or [] if s.get("Title")), "") or action.get("Name", "")
    return settings.get("aktion") or settings.get("seite") or settings.get("wert") or settings.get("emote") or f"{uuid_tail}:{title}"


def action_id(*parts):
    return str(uuid.uuid5(NAMESPACE, "/".join(parts)))


def read_old(lang):
    """(actions of the keypad by identity key, their images) of the shipped profile of the old edition."""
    # The profile of the old edition, from the commit before the new one was made: the file in the tree is the output.
    old = subprocess.run(["git", "show", f"{OLD_REF}:streamdeck-plugin/profiles/{STEM}-{lang}.streamDeckProfile"],
                         cwd=ROOT, capture_output=True, check=True).stdout
    z = zipfile.ZipFile(io.BytesIO(old))
    root = next(n for n in z.namelist() if n.endswith("/manifest.json") and n.count("/") == 1)
    wurzel = root.split("/")[0]
    head = json.loads(z.read(root))
    found, images = {}, {}
    at = {}
    for page_number, page in enumerate(head["Pages"]["Pages"]):
        base = f"{wurzel}/Profiles/{page.upper()}/"
        manifest = json.loads(z.read(base + "manifest.json"))
        for controller in manifest["Controllers"]:
            if controller["Type"] != "Keypad":
                continue
            for pos, action in (controller.get("Actions") or {}).items():
                if action["UUID"].endswith((".seitenwechsel", ".rotate", ".routine")):
                    continue
                found.setdefault(ident(action), (f"{page_number}:{pos}", action))
                at[f"{page_number}:{pos}"] = action
                for state in action.get("States") or []:
                    image = state.get("Image")
                    if image:
                        images[image] = z.read(base + image)
    return head, found, images, at


def base_action(uuid_tail, settings, title, context):
    return {
        "ActionID": action_id(context, uuid_tail, json.dumps(settings, sort_keys=True)),
        "LinkedTitle": True, "Name": title, "Plugin": {"Name": "VerseKit", "UUID": PLUGIN, "Version": "5.7.0.0"},
        "Resources": None, "Settings": settings, "State": 0,
        "States": [{"FontFamily": "", "FontSize": 12, "FontStyle": "", "FontUnderline": False, "OutlineThickness": 0,
                    "ShowTitle": False, "Title": title, "TitleAlignment": "bottom", "TitleColor": "#ffffff"}],
        "UUID": f"{PLUGIN}.{uuid_tail.replace('_', '-')}",
    }


class Builder:
    def __init__(self, lang):
        self.lang = lang
        self.layout = json.loads(LAYOUT.read_text(encoding="utf-8"))
        self.head_de, self.old_de, images_de, _ = read_old("DE")
        self.head, self.old, self.images, self.at = read_old(lang)
        self.images = {**images_de, **self.images}
        self.missing = []
        self.used_images = {}
        self.old_settings = {k: (v[1].get("Settings") or {}) for k, v in self.old_de.items()}

    def old_action(self, key):
        """The old action of the shipped profile for the layout key, in this language; None if there is none."""
        found = self.old_de.get(key)
        if found is None:
            return None
        if self.lang == "DE":
            return found[1]
        pos, de_action = found
        other = self.at.get(pos)
        return other if other is not None and other["UUID"] == de_action["UUID"] else de_action

    def take(self, key, context, settings_patch=None, name=None, look=None):
        """A copy of the old action under a new id, with its images remembered for the page; `name` is the draft
        name the key shows from now on (the old action kept its own). `look` is (shown name, symbol) of a key of the
        Stream Deck program itself (hotkey, website): it gets the picture the plugin draws for an action key, from
        `streamdeck-plugin/tasten-bilder/` (written by the test `static_key_pictures` after `--anfrage`)."""
        action = copy.deepcopy(self.old_action(key))
        if look is not None:
            shown, symbol = look
            stem = request_stem(self.lang, shown, symbol)
            REQUESTS[stem] = {"datei": stem, "name": shown, "symbol": symbol}
            picture = PICTURES / f"{stem}.png"
            if picture.exists():
                path = f"Images/vk-{stem}.png"
                self.images[path] = picture.read_bytes()
                for state in action.get("States") or []:
                    state["Image"] = path
                    state["ShowTitle"] = False
        action["ActionID"] = action_id(context, key)
        if name:
            shown = shown_name(name, self.lang)
            settings_patch = {**(settings_patch or {}), "name": shown}
            action["Name"] = shown
            for state in action.get("States") or []:
                if state.get("Title"):
                    state["Title"] = shown
        if settings_patch:
            action["Settings"] = {**(action.get("Settings") or {}), **settings_patch}
        for state in action.get("States") or []:
            image = state.get("Image")
            if image:
                self.used_images[image] = self.images[image]
        return action

    def back_key(self, where):
        """The key "Switch Profile" of the Stream Deck program with no device and no profile named: the player sets
        nothing up."""
        shown = shown_name("Zurück", self.lang)
        stem = request_stem(self.lang, shown, "undo-2")
        REQUESTS[stem] = {"datei": stem, "name": shown, "symbol": "undo-2"}
        state = {"FontFamily": "", "FontSize": 9, "FontStyle": "", "FontUnderline": False, "OutlineThickness": 1,
                 "ShowTitle": False, "Title": shown, "TitleAlignment": "bottom", "TitleColor": "#9ce430"}
        picture = PICTURES / f"{stem}.png"
        if picture.exists():
            path = f"Images/vk-{stem}.png"
            self.images[path] = self.used_images[path] = picture.read_bytes()
            state["Image"] = path
        program = "com.elgato.streamdeck.profile.rotate"
        return {
            "ActionID": action_id(where, "back"), "LinkedTitle": True, "Name": "Switch Profile",
            "Plugin": {"Name": "Switch Profile", "UUID": program, "Version": "1.0"}, "Resources": None,
            "Settings": {"DeviceUUID": "", "PageIndex": 1, "ProfileUUID": ""}, "State": 0, "States": [state],
            "UUID": program,
        }

    def key(self, token, context, col, row):
        """The action of a token; the keys of VerseKit itself are drawn after the design page too."""
        if token == BACK:
            return self.back_key(f"{context}/{col},{row}")
        action = self.key_plain(token, context, col, row)
        if action is not None and action["UUID"].rsplit(".", 1)[-1] in OWN_LOOK:
            settings = action.setdefault("Settings", {}) or {}
            action["Settings"] = settings
            settings.setdefault("stil", "neu")
            settings.setdefault("name", action["Name"])
            # The symbol the design draws on a page key.
            tail = token.split("|")[3:]
            if tail and tail[0] and action["UUID"].endswith(".seite"):
                settings["symbol"] = tail[0]
        return action

    def key_plain(self, token, context, col, row):
        if token == "-":
            return None
        name, kind, keys, *tail = token.split("|")
        parts = [k.lstrip("!") for k in (keys.split("+") if ":" not in keys else [keys])]
        first = parts[0]
        symbol = tail[0] if tail else ""
        where = f"{context}/{col},{row}"
        # A token with a colon names an action of the shipped profile by its kind and title.
        if ":" in first:
            if self.old_action(first) is None:
                # An action of the plugin without settings that the shipped profile did not carry yet.
                if first.split(":")[0] == "haftzettel":
                    return base_action("haftzettel", {}, name, where)
                self.missing.append(f"{where}: {first}")
                return None
            return self.take(first, where, name=name, look=(shown_name(name, self.lang), symbol) if kind == "a" else None)
        old = self.old_action(first)
        old_settings = self.old_settings.get(first, {})
        symbol = old_settings.get("symbol") or symbol
        colour = old_settings.get("farbe")
        name = shown_name(name, self.lang)
        # Two keys of the plugin that have no game action: the colour of all keys and the switch of the page of the task.
        if kind == "f":
            return base_action("farbe", {}, name, where)
        if first == "seite_auto":
            return base_action("seite_auto", {}, name, where)
        if kind == "v":
            # A second key of the token is the game action a press on the value sends (the first of them).
            return self.value(name, first, where, old, parts[1] if len(parts) > 1 else None,
                              parts[2] if len(parts) > 2 else None)
        if kind in ("w", "l"):
            return base_action("telemetriewert",
                               {"wert": first, "darstellung": "lampe" if kind == "w" else "punkt",
                                "name": shown_name(name, self.lang)},
                               name, where)
        # Everything else presses a game action of the table of the game.
        if old is not None and old["UUID"].endswith((".seite", ".telemetriewert")) and kind == "a":
            return self.take(first, where, name=name)
        name = shown_name(name, self.lang)
        settings = {"aktion": first, "name": name}
        if symbol:
            settings["symbol"] = symbol
        if colour:
            settings["farbe"] = colour
        if kind == "g":
            settings["gefaehrlich"] = True
        if kind == "r":
            # Red like a dangerous key, but no hold: the page draws decline in red and sends it at once.
            settings["rot"] = True
            settings["gefaehrlich"] = False
        # An action of the new deck is drawn after the design page: the plain action, in red where it is dangerous,
        # and the quantum key with its phases.
        if kind in ("a", "g", "s", "r"):
            settings["stil"] = "neu"
        if kind == "q":
            settings["stil"] = "quantum"
        if kind == "s":
            state = parts[1] if len(parts) > 1 else None
            invert = False
            if state is None and first in STATE:
                state, invert = STATE[first]
            elif state is not None and first in STATE:
                invert = STATE[first][1]
            if state:
                settings["zustand"] = state
                if invert:
                    settings["umkehren"] = True
            else:
                # The game does not report it: the plugin counts the presses.
                settings["umschalter"] = True
        return base_action("spielaktion", settings, name, where)

    def value(self, name, first, where, old, press=None, second=None):
        if first in NUMBERS:
            return base_action("zahlen", {"wert": NUMBERS[first]}, name, where)
        if first in OWN_ACTION and (old is None or not old["UUID"].endswith(".telemetriewert")):
            if old is not None:
                return self.take(first, where)
            return base_action(OWN_ACTION[first], {}, name, where)
        if old is not None and not old["UUID"].endswith(".telemetriewert") and first not in CATALOG_KEYS:
            return self.take(first, where)
        settings = {"wert": first, "name": shown_name(name, self.lang)}
        settings["darstellung"] = FACE.get(first, "zahl")
        if press:
            settings["aktion"] = press
        if second:
            # The mode key: while the ship is in NAV the press sends the second action (SCM), otherwise the first.
            settings["aktion_zweite"] = second
            settings["aktion_bei"] = "tm_c_nav"
        return base_action("telemetriewert", settings, name, where)

    def dial(self, group, index, context):
        spec = self.layout["regler_gruppen"][group]
        where = f"{context}/dial{index}"
        if group in DISPLAY_DIAL:
            return {**base_action(DISPLAY_DIAL[group], {}, group, where), "Encoder": {"IconVisible": False}, "States": [{"Title": " "}]}
        tabs = []
        press_tabs = spec.get("druck_reiter", False)
        for name, press in spec["reiter"]:
            left, right = TURN.get(press, ("", ""))
            tab = {"name": shown_name(name, self.lang), "druck": press}
            look = LOOK.get(press)
            if name in POWER_ONLY:
                # A consumer without an action of the game: the tab only shows.
                del tab["druck"]
                look = POWER_ONLY[name][:2]
                tab["wert"] = POWER_ONLY[name][2]
            if left:
                tab["links"], tab["rechts"] = left, right
            if look:
                tab["symbol"], tab["farbe"] = look
            tabs.append(tab)
        first = tabs[0]
        settings = {"aktion_druck": first["druck"], "name": first["name"], "reiter": tabs}
        if press_tabs:
            settings["druck_reiter"] = True
        for field, setting in (("links", "aktion_links"), ("rechts", "aktion_rechts"), ("symbol", "symbol"), ("farbe", "farbe")):
            if field in first:
                settings[setting] = first[field]
        return {**base_action("spielaktion", settings, first["name"], where), "Encoder": {"IconVisible": False}, "States": [{"Title": " "}]}

    def build(self):
        lang = self.lang
        pages = [(g["name"], p) for g in self.layout["gruppen"] for p in g["pages"]]
        first_of, count_of = {}, {}
        for number, (group, _) in enumerate(pages):
            first_of.setdefault(group, number)
            count_of[group] = count_of.get(group, 0) + 1
        groups = [g["name"] for g in self.layout["gruppen"]]
        stem = f"{STEM}-{lang}"
        page_ids = [str(uuid.uuid5(NAMESPACE, f"{stem}/page{n}")) for n in range(len(pages))]
        entries = {}
        root_id = str(uuid.uuid5(NAMESPACE, f"{stem}/root")).upper()
        wurzel = f"{root_id}.sdProfile"
        for number, (group, page) in enumerate(pages):
            self.used_images = {}
            keypad, encoder = {}, {}
            context = page["name"]
            for g_row, name in enumerate(groups):
                shown = EN_GROUPS[name] if lang == "EN" else name
                inside = name == group
                settings = {
                    "seite_nr": first_of[name], "profil": stem, "name": shown, "symbol": GROUP_ICON[name], "farbe": "gruen",
                    "punkte": count_of[name], "punkt": number - first_of[name] if inside else 0,
                }
                if inside:
                    settings["aktiv"] = True
                # The page of the area written small under its name: the page shown, or the first of the area.
                under = page["name"] if inside else pages[first_of[name]][1]["name"]
                settings["unter"] = under_name(under, lang)
                action = base_action("seitenwechsel", settings, shown, f"{context}/side{g_row}")
                action["States"][0]["TitleColor"] = "#9ce430"
                keypad[f"0,{g_row}"] = action
            for row, tokens in enumerate(rows_with_back(page)):
                for col, token in enumerate(tokens):
                    made = self.key(token, context, col + 1, row)
                    if made is not None:
                        keypad[f"{col + 1},{row}"] = made
            for row, token in enumerate(self.layout["immer"]):
                made = self.key(token, context, 8, row)
                if made is not None:
                    keypad[f"8,{row}"] = made
            for index, dial in enumerate(self.layout["regler"][page["name"]]):
                encoder[f"{index},0"] = self.dial(dial, index, context)
            shown_page = EN_PAGES[page["name"]] if lang == "EN" else page["name"]
            manifest = {"Controllers": [{"Actions": keypad, "Type": "Keypad"}, {"Actions": encoder, "Type": "Encoder"}], "Icon": "", "Name": shown_page}
            base = f"{wurzel}/Profiles/{page_ids[number].upper()}/"
            entries[base + "manifest.json"] = json.dumps(manifest, ensure_ascii=False, indent=1, sort_keys=True).encode("utf-8")
            for image, data in sorted(self.used_images.items()):
                entries[base + image] = data
        head = {
            "Device": self.head["Device"], "Name": f"VerseKit Plus XL {PROFILE_VERSION}",
            "Pages": {"Current": page_ids[0], "Default": page_ids[0], "Pages": page_ids},
            "Version": "3.0", "AppIdentifier": self.head.get("AppIdentifier", ""),
        }
        entries[f"{wurzel}/manifest.json"] = json.dumps(head, ensure_ascii=False, indent=1, sort_keys=True).encode("utf-8")
        out = io.BytesIO()
        with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
            for name in sorted(entries):
                info = zipfile.ZipInfo(name, STAMP)
                info.compress_type = zipfile.ZIP_DEFLATED
                z.writestr(info, entries[name])
        return out.getvalue()


def main():
    check = "--check" in sys.argv
    built = {}
    for lang in ("DE", "EN"):
        builder = Builder(lang)
        built[lang] = builder.build()
        print(lang, len(built[lang]), "bytes;", "missing:", len(builder.missing))
        for line in builder.missing:
            print("   missing:", line)
    if "--anfrage" in sys.argv:
        # The keys of the Stream Deck program itself need a picture; the test `static_key_pictures` draws them.
        (ROOT / "streamdeck-plugin" / "tasten-anfrage.json").write_text(
            json.dumps(sorted(REQUESTS.values(), key=lambda r: r["datei"]), ensure_ascii=False, indent=1) + "\n",
            encoding="utf-8")
        print(len(REQUESTS), "pictures requested")
        return
    # Written only after both were read: the English one reads the German profile of the old edition too.
    finish({PROFILES / f"{STEM}-{lang}.streamDeckProfile": data for lang, data in built.items()}, check)


def finish(built, check):
    """Writes the built profiles; with `check` nothing is written, and the program ends with 1 where a file on disk
    is not what the layout and the names build now."""
    if not check:
        for path, data in built.items():
            path.write_bytes(data)
        return
    outdated = [path.name for path, data in built.items() if not path.is_file() or path.read_bytes() != data]
    for name in outdated:
        print("outdated:", name)
    if outdated:
        sys.exit(1)


if __name__ == "__main__":
    main()
