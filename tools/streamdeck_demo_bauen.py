# -*- coding: utf-8 -*-
# SPDX-License-Identifier: GPL-3.0-only
"""
Builds `assets/deck/daten.js`, the data of the clickable Stream Deck on the website, from the profile VerseKit ships:
the layout (`streamdeck-plugin/layout-neu.json`), the names in both languages, the symbol every key has in the built
Stream Deck + XL profile and the drawings of these symbols.

    python3 tools/streamdeck_demo_bauen.py                    # write assets/deck/daten.js
    python3 tools/streamdeck_demo_bauen.py --pruefen          # exit 1 if it is outdated
    python3 tools/streamdeck_demo_bauen.py --quelle <folder>  # take the profile from another checkout
"""
import json
import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = ROOT / "assets" / "deck" / "daten.js"
PROFILE = "streamdeck-plugin/profiles/VerseKit-StreamDeck-PlusXL-DE.streamDeckProfile"
HOTKEY = "hotkey:"
# Game symbols of the dials: short name -> file in tools/symbol-vorlagen-cig (their notice goes with them).
GAME = {
    "ruhe": "armistice__icon_common_minimap_armistice_zone",
    "uee": "crimestat__icon_common_status_widget_crime_uee",
    "stern0": "crimestat__PU_Status_Widget_crime_shield_outline",
    **{f"stern{i}": f"crimestat__PU_Status_Widget_crime_shield_{i}_star" for i in range(1, 6)},
}
# Keys the profile has no symbol for.
EXTRA = {"notification_accept": "check", "notification_decline": "x", "v_starmap": "map"}


# The colour names of the demo's switches (the profile has one colour key, without these words).
COLOURS = {"Grün": "Green", "Blau": "Blue", "Türkis": "Teal", "Violett": "Purple", "Weiß": "White", "Bernstein": "Amber",
           "Spiel lädt": "Game loading"}


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def inner_svg(path):
    text = path.read_text(encoding="utf-8")
    return re.sub(r"\s+", " ", re.search(r"<svg[^>]*>(.*)</svg>", text, re.S).group(1)).strip()


def profile_symbols(path):
    """The symbol of every key of the built profile, by what the key does."""
    found = {}
    with zipfile.ZipFile(path) as archive:
        for name in archive.namelist():
            if not name.endswith("manifest.json"):
                continue
            for controller in json.loads(archive.read(name)).get("Controllers", []):
                for action in (controller.get("Actions") or {}).values():
                    settings = action.get("Settings") or {}
                    key = settings.get("aktion") or settings.get("seite") or settings.get("wert") or settings.get("emote")
                    if key and settings.get("symbol"):
                        found.setdefault(key, settings["symbol"])
    return found


def lamp_symbols(source):
    """The symbol of every warning lamp, as the catalog of VerseKit names it."""
    catalog = (source / "crates/versekit-core/src/telemetry/catalog.rs").read_text(encoding="utf-8")
    return dict(re.findall(r'"(warn_\w+)" => "([a-z0-9-]+)"', catalog))


def game_symbol(source, file):
    text = (source / "tools" / "symbol-vorlagen-cig" / f"{file}.svg").read_text(encoding="utf-8")
    head = re.search(r"<svg([^>]*)>", text).group(1)
    box = re.search(r'viewBox="([^"]+)"', head)
    box = box.group(1) if box else "0 0 " + " ".join(
        re.search(rf'{side}="([0-9.]+)', head).group(1) for side in ("width", "height"))
    inside = inner_svg(source / "tools" / "symbol-vorlagen-cig" / f"{file}.svg")
    # One colour, given by the page; no style attributes (the content security policy of the site forbids them).
    inside = re.sub(r"(fill|stroke):(?!none)[^;\"]+", r"\1:currentColor", inside)
    inside = re.sub(r'style="([^"]*)"', lambda m: " ".join(
        f'{k.strip()}="{v.strip()}"' for k, v in (p.split(":", 1) for p in m.group(1).split(";") if ":" in p)), inside)
    inside = re.sub(r'(fill|stroke)="(?!none)[^"]*"', r'\1="currentColor"', inside)
    return [box, inside.replace('id="opacity:20"', 'opacity=".2"')]


def build(source):
    plugin = source / "streamdeck-plugin"
    layout = read_json(plugin / "layout-neu.json")
    german = read_json(plugin / "namen.json")
    english = read_json(plugin / "namen-en.json")
    symbols = profile_symbols(source / PROFILE)
    drawings = source / "tools" / "symbol-vorlagen"
    icons = {}
    lamps = lamp_symbols(source)

    def lamp(value):
        """The symbol of a warning lamp; its own drawings come before the Lucide ones."""
        symbol = lamps[value]
        for folder in (source / "tools" / "symbol-eigene", drawings):
            if (folder / f"{symbol}.svg").is_file():
                icons[symbol] = inner_svg(folder / f"{symbol}.svg")
                return symbol
        sys.exit(f"no drawing for the symbol {symbol} of {value}")

    def key(entry):
        if entry == "-":
            return None
        name, kind, keys, *symbol = entry.split("|")
        first = keys if keys.startswith(HOTKEY) or ":" in keys else keys.split("+")[0]
        first = first.lstrip("!")
        if kind == "w":
            return [name, kind, first, lamp(first)]
        wanted = [symbols.get(first), *symbol, EXTRA.get(first)]
        chosen = next((s for s in wanted if s and (drawings / f"{s}.svg").is_file()), "")
        if chosen and kind in "agr":
            icons[chosen] = inner_svg(drawings / f"{chosen}.svg")
        return [name, kind, first, chosen]

    pages = {}
    for group in layout["gruppen"]:
        pages[group["name"]] = {}
        for page in group["pages"]:
            rows = [[key(entry) for entry in row] for row in page["rows"]]
            assert all(len(row) == 7 for row in rows) and len(rows) == 4, page["name"]
            pages[group["name"]][page["name"]] = {"z": rows, "r": layout["regler"][page["name"]]}
    data = {
        "P": pages,
        "FEST": [key(entry) for entry in layout["immer"]],
        "GR": {name: [dial["art"], dial["reiter"]] for name, dial in layout["regler_gruppen"].items()},
        "I": dict(sorted(icons.items())),
        "CIG": {short: game_symbol(source, file) for short, file in GAME.items()},
        "NAMEN": german,
        "ENGLISCH": {**COLOURS, **english},
    }
    head = ("// Generated by tools/streamdeck_demo_bauen.py from the shipped Stream Deck profile. Do not edit.\n"
            "// Line symbols: Lucide (assets/symbole/LICENSE-lucide.txt). Game symbols (CIG): assets/deck/LICENSE.md.\n")
    return head + "window.DECK=" + json.dumps(data, ensure_ascii=False, separators=(",", ":")) + ";\n"


def main(args):
    source = Path(args[args.index("--quelle") + 1]).resolve() if "--quelle" in args else ROOT
    text = build(source)
    if "--pruefen" in args:
        if not TARGET.is_file() or TARGET.read_text(encoding="utf-8") != text:
            print("outdated: assets/deck/daten.js")
            return 1
        print("up to date: assets/deck/daten.js")
        return 0
    TARGET.parent.mkdir(parents=True, exist_ok=True)
    TARGET.write_text(text, encoding="utf-8", newline="\n")
    notice = (source / "tools" / "symbol-vorlagen-cig" / "LICENSE.md").read_bytes()
    (TARGET.parent / "LICENSE.md").write_bytes(notice)
    print("written: assets/deck/daten.js", len(text))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
