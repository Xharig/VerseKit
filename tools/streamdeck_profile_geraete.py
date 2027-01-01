#!/usr/bin/env python3
"""The profiles of the other devices from the same layout table as the Stream Deck + XL.

The layout (`streamdeck-plugin/layout-neu.json`) has per page four rows of seven places and four keys that stay
(`immer`). The Stream Deck + XL shows them as they are (`streamdeck_profile_neu.py`). The other devices get the same
places in pages of the size they have:

* XL and Mobile (8 x 4): the column on the left keeps the four areas, a press opens the selection page of the area,
  and no page has a follow-up page (`streamdeck_profile_wahl.py`).
* 5 x 3 (MK.2), 3 x 4 and 3 x 2 (Mini): the same, with fewer places (`streamdeck_profile_wahl.SMALL`). A page of an
  area that does not fit takes several pages, named after it with a number in brackets; the key of the area pages
  through all pages of the area. A selection page that does not fit has a key to the next one. 5 x 3 has three areas
  on the left, VerseKit has its key among the others; 3 x 2 has one key, that of the area shown, and a start page with
  the four areas.
* Neo and Plus (two rows of four keys): the first key pages on, the others are the places of one row; each page of the
  layout becomes six pages (the four rows, the permanent keys, and the menu of the groups). The Plus has four dials:
  Pilot, Ort, Schiff and the dial of the page.
* The virtual deck and Mobile have the size the player sets: one profile each for 8 x 4 (as the XL), 5 x 3 (as the
  MK.2), 3 x 2 (as the Mini) and 3 x 4. A size of its own name, because the Stream Deck program never replaces a
  profile it has.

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
import streamdeck_profile_wahl as wahl  # noqa: E402
from streamdeck_profile_neu import ROOT, PROFILES, NAMESPACE, STAMP, base_action, shown_name  # noqa: E402

FROZEN = ROOT / "streamdeck-plugin" / "profiles-ausgabe5"

# stem, file name part, mode, columns, rows, dials, the name the Stream Deck program shows
DEVICES = {
    "XL": dict(mode="wide", cols=8, rows=4, dials=0, label="VerseKit XL"),
    "Mobile": dict(mode="wide", cols=8, rows=4, dials=0, label="VerseKit Mobile"),
    "MK2": dict(mode="small", cols=5, rows=3, dials=0, label="VerseKit MK.2"),
    "Neo": dict(mode="strip", cols=4, rows=2, dials=0, label="VerseKit Neo", places=7),
    "Plus": dict(mode="strip", cols=4, rows=2, dials=4, label="VerseKit Plus", places=7),
    "Mini": dict(mode="small", cols=3, rows=2, dials=0, label="VerseKit Mini", places=5),
}

# The decks whose size the player sets: the model the Stream Deck program writes into their profiles, and the device
# whose pages each size shows (the 3 x 4 has the actions of the MK.2 in an order of its own).
MODELS = {"Mobile": "VSD2/WiFi", "Virtual": "UI Stream Deck"}
SIZES = {"8x4": "XL", "5x3": "MK2", "3x4": "MK2", "3x2": "Mini"}
for _kind, _model in MODELS.items():
    for _size, _twin in SIZES.items():
        if f"{_kind}{_size}" == "Mobile8x4":
            continue  # that is "Mobile"
        DEVICES[f"{_kind}{_size}"] = {**DEVICES[_twin], "label": f"VerseKit {_kind} {_size}", "twin": _twin, "model": _model}
        if _size == "3x4":
            DEVICES[f"{_kind}{_size}"].update(cols=3, rows=4)


def twin_of(device):
    """The device whose earlier profile and extra keys count for `device`."""
    return DEVICES[device].get("twin", device)


# What a dial of the + XL becomes on a device without dials: a key with the value of the card, or nothing.
DIAL_KEY = {
    "pilot": "Pilot|v|straftat", "ort": "Ort|v|ort", "auftrag": "Auftrag|v|auftrag", "fps": "FPS|v|fps",
    "vk": "Konto|v|konto",
}
CATALOG = (ROOT / "crates/versekit-core/src/telemetry/catalog.rs").read_text(encoding="utf-8")


def area_key_at(small, area):
    """The place the key of `area` takes among the places of its own pages, where it has none in the column."""
    return small["fifth"] if small["side"] is not None and area not in small["side"] else None


def identity(token):
    """What a key does, as the third part of its token names it."""
    return token.split("|")[2].split("+")[0].lstrip("!")


class DeviceBuilder(neu.Builder):
    def __init__(self, lang, device):
        super().__init__(lang)
        self.device = device
        self.spec = DEVICES[device]
        self.stem = f"VerseKit-StreamDeck-{device}"
        frozen = zipfile.ZipFile(FROZEN / f"VerseKit-StreamDeck-{twin_of(device)}-{lang}.streamDeckProfile")
        root = next(n for n in frozen.namelist() if n.endswith("/manifest.json") and n.count("/") == 1)
        self.device_head = json.loads(frozen.read(root))
        if "model" in self.spec:
            self.device_head["Device"] = {**self.device_head["Device"], "Model": self.spec["model"]}
            self.device_head["AppIdentifier"] = ""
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

    def token_index(self):
        """Every key of the layout and of the dials by what it does, the first one that names it."""
        index = {}
        for group in self.layout["regler_gruppen"].values():
            if group["art"] == "i":
                continue
            for name, press in group["reiter"]:
                left, right = neu.TURN.get(press, ("", ""))
                short = name.split()[-1]
                for label, action in ((name, press), (f"{short} −", left), (f"{short} +", right)):
                    if action:
                        kind = "s" if action in neu.STATE else "a"
                        index.setdefault(action, f"{label}|{kind}|{action}")
        for token in DIAL_KEY.values():
            index.setdefault(identity(token), token)
        for group in self.layout["gruppen"]:
            for page in group["pages"]:
                for row in page["rows"]:
                    for token in row:
                        if token != "-":
                            index.setdefault(identity(token), token)
        return index

    def area_topics(self):
        """The pages of each area as the selection pages name them: (area, name, [token or `-`]), the tokens in the
        order of the rows. The permanent keys are not among them."""
        index = self.token_index()
        for action, name in wahl.RENAMED.items():
            index[action] = "|".join([name, *index[action].split("|")[1:]])
        layout = {p["name"]: p for g in self.layout["gruppen"] for p in g["pages"]}
        rest = [
            token for name, page in layout.items() if name.startswith("Weitere")
            for row in page["rows"] for token in row if token != "-"
        ]
        listed = {name for pages in wahl.AREAS.values() for name, _symbol in pages}
        assert all(name in listed or name.startswith("Weitere") for name in layout), "a page of the layout is on none"
        topics = []
        for area, pages in wahl.AREAS.items():
            for name, _symbol in pages:
                if name == "Weitere":
                    tokens = [index[key] for key in wahl.MORE] + list(wahl.MORE_NAMED) + rest
                elif name in wahl.SHARED:
                    # As wide as the places of 8 x 4 keys, so that a row of the table stays a row there.
                    tokens = [
                        token for keys in wahl.SHARED[name]
                        for token in [*(index[key] if key != "-" else "-" for key in keys), *["-"] * (7 - len(keys))]
                    ]
                else:
                    rows = neu.rows_with_back(layout[name])
                    tokens = [token for row in rows[:3] for token in row] + rows[3][:3]
                topics.append((area, name, tokens))
        return topics

    def chosen_pages(self):
        """The pages of a device with 8 x 4 keys (`streamdeck_profile_wahl.py`): (area, name, {(col, row): token})."""
        specs = []
        for area, name, tokens in self.area_topics():
            if name in wahl.SHARED:
                # The rows of the table are rows of the deck; the last one of a fourth has three places.
                cells = {(at % 7 + 1, at // 7): token for at, token in enumerate(tokens) if token != "-"}
            else:
                assert len(tokens) <= len(wahl.PLACES), f"{name}: {len(tokens)} keys"
                cells = dict(zip(wahl.PLACES, tokens))
                if name == "Emotes 2":
                    # What the fourth row of the first page of the emotes does not take goes on the free places.
                    over = [token for token in self.emotes_over()]
                    free = [at for at in wahl.PLACES if cells.get(at, "-") == "-"]
                    cells.update(zip(free, over))
            for column, token in enumerate(self.layout["immer"]):
                cells[(column + 4, 3)] = token
            specs.append((area, {"name": name}, "", cells))
        return specs

    def emotes_over(self):
        layout = {p["name"]: p for g in self.layout["gruppen"] for p in g["pages"]}
        return [token for token in layout["Emotes"]["rows"][3][3:] if token != "-"]

    def small_pages(self):
        """The pages of a deck smaller than 8 x 4 keys: (area, {"name": ...}, suffix, cells) for each page, then the
        selection pages of each area and, on 3 x 2, the start page. Cells of a selection or start page are None and
        filled when the numbers of the pages are known."""
        size = (self.spec["cols"], self.spec["rows"])
        small = wahl.SMALL[size]
        places = self.places_of(size)
        immer = self.layout["immer"]
        stays = {at: immer[n] for at, n in small["stay"].items()}
        moved = [token for n, token in enumerate(immer) if n not in small["stay"].values()]
        specs = []
        seen = {}
        for area, name, tokens in self.area_topics():
            if name == "Emotes 2":
                tokens = tokens + self.emotes_over()
            if name == neu.BACK_PAGE:
                # The back key has the place of this one on the devices with room for the whole layout.
                tokens = tokens + [neu.BACK_TAKES]
            if name in wahl.ELSEWHERE:
                tokens = tokens + moved
            done = seen.setdefault(area, set())
            done |= {tuple(token.split("|")[1:3]) for token in stays.values()}
            fresh = []
            for token in tokens:
                what = tuple(token.split("|")[1:3])
                if token != "-" and what not in done:
                    done.add(what)
                    fresh.append(token)
            free = [at for at in places if at not in stays and not (area_key_at(small, area) == at)]
            for part in range(0, max(len(fresh), 1), len(free)):
                number = part // len(free) + 1
                cells = dict(zip(free, fresh[part:part + len(free)]))
                cells.update(stays)
                specs.append((area, {"name": name}, f"({number})" if number > 1 else "", cells))
        for area, pages in wahl.AREAS.items():
            room = len(self.selection_places(size, area))
            count = 1 if len(pages) <= room else -(-len(pages) // (room - 1))
            for number in range(count):
                name = f"Auswahl {area}"
                specs.append((area, {"name": name}, f"({number + 1})" if number else "", None))
        if small["start"]:
            specs.append(("Flug", {"name": "Start"}, "", None))
        return specs

    def places_of(self, size):
        """The places of a small deck for keys, row by row: all but the column of the areas, on 3 x 2 the first one."""
        columns, rows = size
        every = [(column, row) for row in range(rows) for column in range(columns)]
        if wahl.SMALL[size]["side"] is None:
            return every[1:]
        return [at for at in every if at[0] > 0]

    def selection_places(self, size, area):
        """The places of a selection page for the pages of an area."""
        small = wahl.SMALL[size]
        taken = set(small["stay"]) | ({small["fifth"]} if small["fifth"] else set())
        return [at for at in self.places_of(size) if at not in taken]

    def selection_cells(self, area, numbers, stem):
        """The selection page of an area: one key with name and symbol for each of its pages, and the permanent keys."""
        cells = {}
        for at, (name, symbol) in zip(wahl.PLACES, wahl.AREAS[area]):
            # The same short name as under the area, so that a page reads alike in both places.
            shown = neu.under_name(name, self.lang)
            settings = {
                "seite_nr": numbers[name], "profil": stem, "name": shown, "symbol": symbol, "farbe": "gruen",
                "stil": "neu",
            }
            cells[at] = base_action("seitenwechsel", settings, shown, f"choose/{area}/{name}")
        for column, token in enumerate(self.layout["immer"]):
            cells[(column + 4, 3)] = token
        return cells

    def small_selection(self, area, part, numbers, stem, screens):
        """One selection page of a small deck: the keys of the pages of an area, and where they do not fit a key to the
        next selection page."""
        size = (self.spec["cols"], self.spec["rows"])
        places = self.selection_places(size, area)
        pages = wahl.AREAS[area]
        per = len(places) if len(screens) == 1 else len(places) - 1
        cells = {}
        for at, (name, symbol) in zip(places, pages[part * per:(part + 1) * per]):
            shown = neu.under_name(name, self.lang)
            settings = {
                "seite_nr": numbers[name], "profil": stem, "name": shown, "symbol": symbol, "farbe": "gruen",
                "stil": "neu",
            }
            cells[at] = base_action("seitenwechsel", settings, shown, f"choose/{area}/{name}")
        if len(screens) > 1:
            shown = "More ›" if self.lang == "EN" else "Weiter ›"
            settings = {
                "seite_nr": screens[(part + 1) % len(screens)], "profil": stem, "name": shown,
                "symbol": "chevrons-right", "farbe": "gruen", "stil": "neu",
            }
            cells[places[-1]] = base_action("seitenwechsel", settings, shown, f"choose/{area}/further{part}")
        stays = wahl.SMALL[size]["stay"]
        cells.update({at: self.layout["immer"][n] for at, n in stays.items()})
        return cells

    def start_cells(self, numbers, stem):
        """The start page of 3 x 2 keys: the four areas, and accept and decline."""
        places = [(column, row) for row in range(2) for column in range(3)]
        cells = {}
        for at, group in zip(places, [g["name"] for g in self.layout["gruppen"]]):
            shown = neu.EN_GROUPS[group] if self.lang == "EN" else group
            settings = {
                "seite_nr": numbers[f"Auswahl {group}"], "profil": stem, "name": shown,
                "symbol": neu.GROUP_ICON[group], "farbe": "gruen", "stil": "neu",
                # The page shown, so the plugin finds it again after a change of the size.
                "seite_jetzt": numbers["Start"],
            }
            cells[at] = base_action("seitenwechsel", settings, shown, f"start/{group}")
        cells.update(zip(places[4:], self.layout["immer"][2:]))
        return cells

    def area_key(self, g, group, name, number, selection, numbers, stem, context, at):
        """The key of the area `g` on a page of the area `group`."""
        lang = self.lang
        shown_group = neu.EN_GROUPS[g] if lang == "EN" else g
        start = numbers.get("Start")
        settings = {
            "seite_nr": numbers[f"Auswahl {g}"], "profil": stem, "name": shown_group,
            "symbol": neu.GROUP_ICON[g], "farbe": "gruen", "stil": "neu", "bereich": True,
        }
        if g == group:
            settings["aktiv"] = True
            of_area = self.pages_of_area[g]
            assert of_area == list(range(of_area[0], of_area[0] + len(of_area))), of_area
            settings["erste"] = of_area[0]
            settings["punkte"] = len(of_area)
            settings["punkt"] = len(of_area) if selection else of_area.index(number)
            # The page shown, so the plugin finds it again after a change of the size.
            settings["seite_jetzt"] = number
            if not selection:
                settings["unter"] = neu.under_name(name, lang)
            elif start is not None:
                # Held on the selection page of 3 x 2 keys, the key leads to the start page.
                settings["seite_nr"] = start
        action = base_action("seitenwechsel", settings, shown_group, f"{context}/side{at}")
        action["States"][0]["TitleColor"] = "#9ce430"
        return action

    def cells_of(self, page):
        """The pages of this device for a page of the layout: a list of (suffix, {(col, row): token})."""
        rows, immer = page["rows"][:4], self.layout["immer"]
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
        wide, small = spec["mode"] == "wide", spec["mode"] == "small"
        choosing = wide or small
        specs = []  # (group, page, suffix, cells)
        if wide:
            specs = self.chosen_pages()
            # The selection pages follow the pages, so the profile opens on the first page; their cells need the numbers.
            specs += [(area, {"name": f"Auswahl {area}"}, "", None) for area in wahl.AREAS]
        elif small:
            specs = self.small_pages()
        else:
            for group, page in layout_groups:
                for suffix, cells in self.cells_of(page):
                    specs.append((group, page, suffix, cells))
        numbers, self.pages_of_area, screens = {}, {}, {}
        for number, (group, page, _suffix, cells) in enumerate(specs):
            # The first page of a page that takes several.
            numbers.setdefault(page["name"], number)
            if choosing and page["name"].startswith("Auswahl "):
                screens.setdefault(group, []).append(number)
            elif choosing and page["name"] != "Start":
                self.pages_of_area.setdefault(group, []).append(number)
        # The keys of the menu of the strips stand for the groups.
        groups = [g["name"] for g in self.layout["gruppen"]]
        owner = {g: g for g in groups}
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
            selection = choosing and name.startswith("Auswahl ")
            if selection:
                area = neu.EN_GROUPS[group] if lang == "EN" else group
                shown = f"{area} menu" if lang == "EN" else name
                if small:
                    part = screens[group].index(number)
                    cells = self.small_selection(group, part, numbers, stem, screens[group])
                else:
                    cells = self.selection_cells(group, numbers, stem)
            elif choosing and name == "Start":
                shown = name
                cells = self.start_cells(numbers, stem)
            else:
                shown = neu.EN_PAGES[name] if lang == "EN" else name
            shown = f"{shown} {suffix}" if suffix else shown
            context = f"{name}#{suffix or '1'}"
            pager = {
                "seite_nr": block_first[(group, name)], "profil": stem, "name": "›", "symbol": "chevron-right",
                "farbe": "gruen", "punkte": block_count[(group, name)], "punkt": number - block_first[(group, name)],
                "aktiv": True,
            }
            if wide:
                for row, g in enumerate(groups):
                    keypad[f"0,{row}"] = self.area_key(
                        g, group, name, number, selection, numbers, stem, context, row)
            # The start page has the four areas among its keys already, each with its symbol.
            elif small and name != "Start":
                size = (spec["cols"], spec["rows"])
                table = wahl.SMALL[size]
                for row, g in enumerate(table["side"] or [group]):
                    keypad[f"0,{row}"] = self.area_key(
                        g, group, name, number, selection, numbers, stem, context, row)
                if table["fifth"] and (selection or group not in table["side"]):
                    column, row = table["fifth"]
                    other = next(g for g in groups if g not in table["side"])
                    keypad[f"{column},{row}"] = self.area_key(
                        other, group, name, number, selection, numbers, stem, context, "fifth")
            elif small:
                pass
            else:
                if suffix == "6":
                    cells = self.menu_cells(group, name, group_pages, block_first, owner)
                    shown = f"{shown}"  # the menu keeps the page name with the number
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
            if choosing:
                # The keys of these profiles keep their writing clear of the brackets.
                for action in keypad.values():
                    if action["UUID"].startswith(neu.PLUGIN):
                        action["Settings"] = {**action["Settings"], "frei": True}
            manifest = {"Controllers": [{"Actions": keypad, "Type": "Keypad"}, {"Actions": encoder, "Type": "Encoder"}],
                        "Icon": "", "Name": shown}
            base = f"{wurzel}/Profiles/{page_ids[number].upper()}/"
            entries[base + "manifest.json"] = json.dumps(manifest, ensure_ascii=False, indent=1, sort_keys=True).encode("utf-8")
            for image, data in sorted(self.used_images.items()):
                entries[base + image] = data
        head = {
            "Device": self.device_head["Device"], "Name": f"{spec['label']} {neu.CHOOSING_VERSION if choosing else neu.PROFILE_VERSION}",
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
    "Mobile": [("Rolle", "rolle"), ("Haltung", "fortbewegung")],
    "MK2": [("Haltung", "fortbewegung")],
    "Neo": [("Haltung", "fortbewegung")],
}


def with_rest(device, lang):
    """The builder of a device with the pages "Weitere": what the profile of edition 5 of this device has and the new
    layout has not, so no action of today's profile is lost."""
    first = DeviceBuilder(lang, device)
    data, _ = first.build_device()
    have, _named = read_actions(data)
    twin = twin_of(device)
    old_data = (FROZEN / f"VerseKit-StreamDeck-{twin}-{lang}.streamDeckProfile").read_bytes()
    old_have, old_named = read_actions(old_data)
    # An action that stands on the new layout under another name is not missing.
    missing = sorted(a for a in old_have if RENAMED.get(a, a) not in have)
    builder = DeviceBuilder(lang, device)
    builder.rest = missing
    tails_old, tails_new = uuid_tails(old_data), uuid_tails(data)
    plugin_tokens = []
    if "konto" in tails_old and not tails_new & {"konto", "versekit-karte"}:
        plugin_tokens.append("Konto|v|konto")
    if "version" in tails_old and "version" not in tails_new:
        plugin_tokens.append("Version|v|version")
    extra = [(name, action) for name, action in EXTRA.get(twin, []) if action not in have and action not in missing]
    values = [f"{name}|v|{key}" for name, key in EXTRA_VALUES.get(twin, [])]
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
