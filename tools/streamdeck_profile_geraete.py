#!/usr/bin/env python3
"""The profiles of the other devices from the same layout table as the Stream Deck + XL.

The layout (`streamdeck-plugin/layout-neu.json`) has per page four rows of seven places and four keys that stay
(`immer`). The Stream Deck + XL shows them as they are (`streamdeck_profile_neu.py`). The other devices get the same
places in pages of the size they have:

* XL and Mobile (8 x 4): the column on the left keeps the four groups; each page of the layout becomes two pages:
  the rows with the four permanent keys in the last row, and a second page with the places that did not fit, the
  keys the dials of the + XL carry (values and the turn actions of the tabs) and the permanent keys again.
* MK.2 (5 x 3): three keys on the left (Flug, Arbeit, Zu Fuß; the pages of VerseKit follow those of Zu Fuß), four
  places per row; each page of the layout becomes three pages (first four places of the rows, last three places,
  the fourth row with the permanent keys).
* Neo, Plus, Mini (two rows of keys): the first key pages on, the others are the places of one row; each page of
  the layout becomes six pages (the four rows, the permanent keys, and the menu of the groups). The Mini has five
  places: the last two of each row are not on it (listed in the report). The Plus has four dials: Pilot, Ort,
  Schiff and the dial of the page.

Run: `py -I tools/streamdeck_profile_geraete.py [--check] [--report]`.
"""
import io
import json
import sys
import uuid
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import streamdeck_profile_neu as neu  # noqa: E402
from streamdeck_profile_neu import ROOT, PROFILES, NAMESPACE, STAMP, base_action, shown_name  # noqa: E402

FROZEN = ROOT / "streamdeck-plugin" / "profiles-ausgabe5"

# stem, file name part, mode, columns, rows, dials, the name the Stream Deck program shows
DEVICES = {
    "XL": dict(mode="wide", cols=8, rows=4, dials=0, label="VerseKit XL"),
    "Mobile": dict(mode="wide", cols=8, rows=4, dials=0, label="VerseKit Mobile"),
    "MK2": dict(mode="mk2", cols=5, rows=3, dials=0, label="VerseKit MK.2"),
    "Neo": dict(mode="strip", cols=4, rows=2, dials=0, label="VerseKit Neo", places=7),
    "Plus": dict(mode="strip", cols=4, rows=2, dials=4, label="VerseKit Plus", places=7),
    "Mini": dict(mode="strip", cols=3, rows=2, dials=0, label="VerseKit Mini", places=5),
}

# What a dial of the + XL becomes on a device without dials: a key with the value of the card, or nothing.
DIAL_KEY = {
    "pilot": "Pilot|v|straftat", "ort": "Ort|v|ort", "auftrag": "Auftrag|v|auftrag", "fps": "FPS|v|fps",
    "vk": "Konto|v|konto",
}
CATALOG = (ROOT / "crates/versekit-core/src/telemetry/catalog.rs").read_text(encoding="utf-8")


class DeviceBuilder(neu.Builder):
    def __init__(self, lang, device):
        super().__init__(lang)
        self.device = device
        self.spec = DEVICES[device]
        self.stem = f"VerseKit-StreamDeck-{device}"
        frozen = zipfile.ZipFile(FROZEN / f"{self.stem}-{lang}.streamDeckProfile")
        root = next(n for n in frozen.namelist() if n.endswith("/manifest.json") and n.count("/") == 1)
        self.device_head = json.loads(frozen.read(root))
        self.report = []

    # -- the cells of one page of the layout on this device ---------------------------------------------------------

    def extras(self, page):
        """The tokens the dials of the + XL carry for this page, as keys: values of the cards, turn actions of tabs."""
        used = {t.split("|")[2].split("+")[0].lstrip("!") for row in page["rows"] for t in row if t != "-"}
        used |= {t.split("|")[2].split("+")[0].lstrip("!") for t in self.layout["immer"]}
        tokens = []
        for group in self.layout["regler"][page["name"]]:
            spec = self.layout["regler_gruppen"][group]
            if spec["art"] == "i":
                token = DIAL_KEY.get(group)
                if token and token.split("|")[2] not in used:
                    used.add(token.split("|")[2])
                    tokens.append(token)
                continue
            for name, press in spec["reiter"]:
                left, right = neu.TURN.get(press, ("", ""))
                short = name.split()[-1]
                for label, action in ((name, press), (f"{short} −", left), (f"{short} +", right)):
                    if action and action not in used:
                        used.add(action)
                        # What the game reports the state of is a switch here as on a key of the layout.
                        kind = "s" if action in neu.STATE else "a"
                        tokens.append(f"{label}|{kind}|{action}")
        return tokens

    def cells_of(self, page):
        """The pages of this device for a page of the layout: a list of (suffix, {(col, row): token})."""
        rows, immer = page["rows"][:4], self.layout["immer"]
        mode = self.spec["mode"]
        if mode == "wide":
            rows = neu.rows_with_back(page)
        if mode == "wide":
            first = {}
            for r in range(3):
                for c, token in enumerate(rows[r]):
                    first[(c + 1, r)] = token
            for c, token in enumerate(rows[3][:3]):
                first[(c + 1, 3)] = token
            for c, token in enumerate(immer):
                first[(c + 4, 3)] = token
            # The places that did not fit, then the keys of the dials; the permanent keys stay in the last row.
            queue = list(rows[3][3:]) + self.extras(page)
            slots = [(c, r) for r in range(3) for c in range(1, 8)] + [(1, 3), (2, 3), (3, 3)]
            pages = [("", first)]
            number = 2
            while queue:
                cells = {at: token for at, token in zip(slots, queue)}
                queue = queue[len(slots):]
                for c, token in enumerate(immer):
                    cells[(c + 4, 3)] = token
                pages.append((str(number), cells))
                number += 1
            return pages
        if mode == "mk2":
            one, two, three = {}, {}, {}
            for r in range(3):
                for c, token in enumerate(rows[r][:4]):
                    one[(c + 1, r)] = token
                for c, token in enumerate(rows[r][4:]):
                    two[(c + 1, r)] = token
            for c, token in enumerate(rows[3][:4]):
                three[(c + 1, 0)] = token
            for c, token in enumerate(rows[3][4:]):
                three[(c + 1, 1)] = token
            for c, token in enumerate(immer):
                three[(c + 1, 2)] = token
            assert (4, 1) not in three
            three[(4, 1)] = neu.BACK
            return [("", one), ("2", two), ("3", three)]
        # strip: the places in reading order after the first key
        places = self.spec["places"]
        grid = [(c, r) for r in range(self.spec["rows"]) for c in range(self.spec["cols"])][1:]
        # Hotkeys and websites past the places of this device keep a page of their own: the profile before had them.
        lost = [
            token for row in rows for token in row[places:]
            if isinstance(token, str) and ("|hotkey:" in token or "|website:" in token)
        ]
        pages = []
        for index, row in enumerate(rows):
            cells = {grid[i]: token for i, token in enumerate(row[:places])}
            if len(row) > places:
                self.report.append(f"{page['name']} row {index + 1}: not on the {self.device}: " + ", ".join(
                    t.split("|")[0] for t in row[places:]))
            pages.append((str(index + 1) if index else "", cells))
        # The keys that stay, and the back key on the last place of the device.
        assert len(immer) < places
        pages.append(("5", {**{grid[i]: token for i, token in enumerate(immer)}, grid[places - 1]: neu.BACK}))
        pages.append(("6", {}))  # the menu: filled when the numbers of the pages are known
        if lost:
            pages.append(("7", {grid[i]: token for i, token in enumerate(lost)}))
        return pages

    # -- the whole profile ------------------------------------------------------------------------------------------

    def build_device(self):
        lang, spec = self.lang, self.spec
        layout_groups = [(g["name"], p) for g in self.layout["gruppen"] for p in g["pages"]]
        specs = []  # (group, page, suffix, cells)
        for group, page in layout_groups:
            for suffix, cells in self.cells_of(page):
                specs.append((group, page, suffix, cells))
        # The keys on the left stand for groups; MK.2 has three: VerseKit goes with Zu Fuß.
        groups = [g["name"] for g in self.layout["gruppen"]]
        key_groups = groups if spec["rows"] >= 4 else ["Flug", "Arbeit", "Zu Fuß"]
        owner = {g: (g if g in key_groups else "Zu Fuß") for g in groups}
        first_of, count_of = {}, {}
        for number, (group, *_rest) in enumerate(specs):
            first_of.setdefault(owner[group], number)
            count_of[owner[group]] = count_of.get(owner[group], 0) + 1
        # Blocks of the pages of one page of the layout (for the pager of the strips).
        block_first, block_count = {}, {}
        for number, (group, page, *_rest) in enumerate(specs):
            block_first.setdefault((group, page["name"]), number)
            block_count[(group, page["name"])] = block_count.get((group, page["name"]), 0) + 1
        group_pages = {}
        for group, page in layout_groups:
            group_pages.setdefault(group, []).append(page["name"])
        stem = f"{self.stem}-{lang}"
        page_ids = [str(uuid.uuid5(NAMESPACE, f"{stem}/page{n}")) for n in range(len(specs))]
        root_id = str(uuid.uuid5(NAMESPACE, f"{stem}/root")).upper()
        wurzel = f"{root_id}.sdProfile"
        entries = {}
        for number, (group, page, suffix, cells) in enumerate(specs):
            self.used_images = {}
            keypad, encoder = {}, {}
            name = page["name"]
            shown = neu.EN_PAGES[name] if lang == "EN" else name
            shown = f"{shown} {suffix}" if suffix else shown
            context = f"{name}#{suffix or '1'}"
            if spec["mode"] in ("wide", "mk2"):
                for row, g in enumerate(key_groups):
                    shown_group = neu.EN_GROUPS[g] if lang == "EN" else g
                    inside = owner[group] == g
                    settings = {
                        "seite_nr": first_of[g], "profil": stem, "name": shown_group, "symbol": neu.GROUP_ICON[g],
                        "farbe": "gruen", "punkte": count_of[g], "punkt": number - first_of[g] if inside else 0,
                    }
                    if inside:
                        settings["aktiv"] = True
                    action = base_action("seitenwechsel", settings, shown_group, f"{context}/side{row}")
                    action["States"][0]["TitleColor"] = "#9ce430"
                    keypad[f"0,{row}"] = action
            else:
                block = block_first[(group, name)]
                if suffix == "6":
                    cells = self.menu_cells(group, name, group_pages, block_first, owner)
                    shown = f"{shown}"  # the menu keeps the page name with the number
                pager = {
                    "seite_nr": block, "profil": stem, "name": "›", "symbol": "chevron-right", "farbe": "gruen",
                    "punkte": block_count[(group, name)], "punkt": number - block, "aktiv": True,
                }
                keypad["0,0"] = base_action("seitenwechsel", pager, "›", f"{context}/pager")
            for (col, row), token in cells.items():
                if isinstance(token, dict):
                    made = token
                else:
                    made = self.key(token, context, col, row)
                if made is not None:
                    keypad[f"{col},{row}"] = made
            if spec["dials"]:
                for index, dial in enumerate(self.plus_dials(name)):
                    encoder[f"{index},0"] = self.dial(dial, index, context)
            manifest = {"Controllers": [{"Actions": keypad, "Type": "Keypad"}, {"Actions": encoder, "Type": "Encoder"}],
                        "Icon": "", "Name": shown}
            base = f"{wurzel}/Profiles/{page_ids[number].upper()}/"
            entries[base + "manifest.json"] = json.dumps(manifest, ensure_ascii=False, indent=1, sort_keys=True).encode("utf-8")
            for image, data in sorted(self.used_images.items()):
                entries[base + image] = data
        head = {
            "Device": self.device_head["Device"], "Name": f"{spec['label']} {neu.PROFILE_VERSION}",
            "Pages": {"Current": page_ids[0], "Default": page_ids[0], "Pages": page_ids},
            "Version": "3.0", "AppIdentifier": self.device_head.get("AppIdentifier", ""),
        }
        entries[f"{wurzel}/manifest.json"] = json.dumps(head, ensure_ascii=False, indent=1, sort_keys=True).encode("utf-8")
        out = io.BytesIO()
        with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
            for name in sorted(entries):
                info = zipfile.ZipInfo(name, STAMP)
                info.compress_type = zipfile.ZIP_DEFLATED
                z.writestr(info, entries[name])
        return out.getvalue(), len(specs)

    def plus_dials(self, page_name):
        """The four dials of the Plus: Pilot, Ort, Schiff and the dial of the page."""
        listed = self.layout["regler"][page_name]
        own = next((g for g in listed if self.layout["regler_gruppen"][g]["art"] == "r"), "auftrag")
        return ["pilot", "ort", "schiff", own]

    def menu_cells(self, group, name, group_pages, block_first, owner):
        """The menu page of the strips: the four groups and the next page of the layout of this group."""
        spec = self.spec
        grid = [(c, r) for r in range(spec["rows"]) for c in range(spec["cols"])][1:]
        cells = {}
        stem = f"{self.stem}-{self.lang}"
        for at, g in enumerate(self.layout["gruppen"]):
            first_page = g["pages"][0]["name"]
            shown_group = neu.EN_GROUPS[g["name"]] if self.lang == "EN" else g["name"]
            settings = {
                "seite_nr": block_first[(g["name"], first_page)], "profil": stem, "name": shown_group,
                "symbol": neu.GROUP_ICON[g["name"]], "farbe": "gruen",
            }
            if g["name"] == group:
                settings["aktiv"] = True
            cells[grid[at]] = base_action("seitenwechsel", settings, shown_group, f"menu/{name}/{g['name']}")
        names = group_pages[group]
        following = names[(names.index(name) + 1) % len(names)]
        settings = {
            "seite_nr": block_first[(group, following)], "profil": stem, "name": "Seite ›", "symbol": "chevrons-right",
            "farbe": "gruen",
        }
        label = "Page ›" if self.lang == "EN" else "Seite ›"
        settings["name"] = label
        cells[grid[len(self.layout["gruppen"])]] = base_action("seitenwechsel", settings, label, f"menu/{name}/next")
        return cells


FIELDS = ("aktion", "aktion_links", "aktion_rechts", "aktion_druck", "aktion_zweite")


def read_actions(data):
    """(game actions in a profile, {action: (name, symbol)} of its keys and dials) from the bytes of a profile."""
    z = zipfile.ZipFile(io.BytesIO(data))
    found, named = set(), {}
    for name in z.namelist():
        if not name.lower().endswith("/manifest.json") or "/profiles/" not in name.lower():
            continue
        for controller in json.loads(z.read(name)).get("Controllers", []):
            for action in (controller.get("Actions") or {}).values():
                s = action.get("Settings") or {}
                if not action["UUID"].endswith((".spielaktion", ".telemetriewert")):
                    continue
                label = s.get("name") or next((st.get("Title") for st in action.get("States") or [] if st.get("Title")), "")
                for field in FIELDS:
                    if s.get(field):
                        found.add(s[field])
                        named.setdefault(s[field], (label.replace("\n", " "), s.get("symbol", "")))
                for tab in s.get("reiter", []):
                    for field in ("links", "rechts", "druck"):
                        if tab.get(field):
                            found.add(tab[field])
                            named.setdefault(tab[field], (tab.get("name", ""), tab.get("symbol", "")))
    return found, named


def uuid_tails(data):
    """The kinds of action (the end of the UUID) a profile carries."""
    z = zipfile.ZipFile(io.BytesIO(data))
    tails = set()
    for name in z.namelist():
        if name.lower().endswith("/manifest.json") and "/profiles/" in name.lower():
            for controller in json.loads(z.read(name)).get("Controllers", []):
                for action in (controller.get("Actions") or {}).values():
                    tails.add(action["UUID"].split(".")[-1])
    return tails


# Actions of the old profile that stand on the new layout under the name the game takes over its telemetry.
RENAMED = {
    "toggleAttachHelmet": "toggleEquipHelmet",
    # The limiter dial sends the actions the game takes over its telemetry.
    "v_ifcs_speed_limiter_decrement": "v_ifcs_speed_limiter_down",
    "v_ifcs_speed_limiter_increment": "v_ifcs_speed_limiter_up",
}


# What a device without dials gets as keys on top: (German name, action). The other plugin of the game has them there.
_SALVAGE_AND_SCAN = [
    ("Modul links", "v_salvage_cycle_modifiers_left"), ("Modul rechts", "v_salvage_cycle_modifiers_right"),
    ("Modul Rumpf", "v_salvage_cycle_modifiers_structural"), ("Scan-Fokus +", "v_inc_scan_focus_level"),
    ("Scan-Fokus −", "v_dec_scan_focus_level"),
]
_SPACING = [("Abstand −", "v_salvage_decrease_beam_spacing"), ("Abstand +", "v_salvage_increase_beam_spacing")]
EXTRA = {
    "MK2": _SALVAGE_AND_SCAN + _SPACING,
    "Neo": _SALVAGE_AND_SCAN + _SPACING,
    "Mini": _SALVAGE_AND_SCAN + [
        ("Gimbal mittig", "v_salvage_reset_gimbal"), ("Rührt euch", "emote_atease"), ("Wütend", "emote_angry"),
    ],
    "XL": [
        ("Traktor näher", "tractor_beam_vehicle_decrease_distance"),
        ("Traktor weiter", "tractor_beam_vehicle_increase_distance"),
    ],
}
EXTRA["Mobile"] = EXTRA["XL"]

# Values that stand in a tab of a dial: the devices without dials show them on keys, (German name, value).
EXTRA_VALUES = {
    "XL": [("Rolle", "rolle"), ("Haltung", "fortbewegung")],
    "Mobile": [("Haltung", "fortbewegung")],
    "MK2": [("Haltung", "fortbewegung")],
    "Neo": [("Haltung", "fortbewegung")],
}


def with_rest(device, lang):
    """The builder of a device with the pages "Weitere": what the profile of edition 5 of this device has and the new
    layout has not, so no action of today's profile is lost."""
    first = DeviceBuilder(lang, device)
    data, _ = first.build_device()
    have, _named = read_actions(data)
    old_have, old_named = read_actions((FROZEN / f"VerseKit-StreamDeck-{device}-{lang}.streamDeckProfile").read_bytes())
    # An action that stands on the new layout under another name is not missing.
    missing = sorted(a for a in old_have if RENAMED.get(a, a) not in have)
    builder = DeviceBuilder(lang, device)
    builder.rest = missing
    old_data = (FROZEN / f"VerseKit-StreamDeck-{device}-{lang}.streamDeckProfile").read_bytes()
    tails_old, tails_new = uuid_tails(old_data), uuid_tails(data)
    plugin_tokens = []
    if "konto" in tails_old and not tails_new & {"konto", "versekit-karte"}:
        plugin_tokens.append("Konto|v|konto")
    if "version" in tails_old and "version" not in tails_new:
        plugin_tokens.append("Version|v|version")
    extra = [(name, action) for name, action in EXTRA.get(device, []) if action not in have and action not in missing]
    values = [f"{name}|v|{key}" for name, key in EXTRA_VALUES.get(device, [])]
    builder.rest = missing + [action for _name, action in extra] + plugin_tokens + values
    if builder.rest:
        tokens = list(plugin_tokens) + [f"{name}|a|{action}" for name, action in extra] + values
        for action in missing:
            label, symbol = old_named.get(action, (action, ""))
            label = (label or action).replace("|", " ")
            tokens.append(f"{label}|a|{action}" + (f"|{symbol}" if symbol else ""))
        pages = []
        width = builder.spec.get("places", 7)  # the places of a row on this device (the Mini has five)
        size = 4 * width
        for at in range(0, len(tokens), size):
            chunk = tokens[at:at + size] + ["-"] * (size - len(tokens[at:at + size]))
            name = "Weitere" if not pages else f"Weitere {len(pages) + 1}"
            pages.append({"name": name, "rows": [chunk[i:i + width] for i in range(0, size, width)]})
            builder.layout["regler"][name] = builder.layout["regler"]["Mehr"]
            neu.EN_PAGES[name] = "More actions" if not pages[:-1] else f"More actions {len(pages)}"
        builder.layout["gruppen"][-1]["pages"].extend(pages)
    return builder


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    check = "--check" in sys.argv
    only = [a for a in sys.argv[1:] if not a.startswith("--")]
    built = {}
    for device in DEVICES:
        if only and device not in only:
            continue
        for lang in ("DE", "EN"):
            builder = with_rest(device, lang)
            data, pages = builder.build_device()
            built[(device, lang)] = data
            if lang == "DE":
                builder.report.append(f"{len(builder.rest)} actions of the old profile on the pages Weitere: " + ", ".join(builder.rest))
            print(device, lang, len(data), "bytes;", pages, "pages; missing:", len(builder.missing))
            for line in builder.missing:
                print("   missing:", line)
            if lang == "DE" and "--report" in sys.argv:
                for line in builder.report:
                    print("   ", line)
    neu.finish(
        {PROFILES / f"VerseKit-StreamDeck-{device}-{lang}.streamDeckProfile": data
         for (device, lang), data in built.items()},
        check)


if __name__ == "__main__":
    main()
