#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Checks that every action and every dial of the old Plus XL profile is in the new one.

Usage: py -I tools/streamdeck_profile_compare.py OLD_PROFILE NEW_PROFILE
Exit code 1 with the list of what is missing; 0 when all are there.
"""
import json
import sys
import zipfile


def read(path):
    z = zipfile.ZipFile(path)
    root = next(n for n in z.namelist() if n.endswith("/manifest.json") and n.count("/") == 1)
    wurzel = root.split("/")[0]
    keys, dials, pages = set(), set(), []
    for page in json.loads(z.read(root))["Pages"]["Pages"]:
        manifest = json.loads(z.read(f"{wurzel}/Profiles/{page.upper()}/manifest.json"))
        pages.append(manifest.get("Name", ""))
        for controller in manifest["Controllers"]:
            for action in (controller.get("Actions") or {}).values():
                settings = action.get("Settings") or {}
                tail = action["UUID"].split(".")[-1]
                if tail in ("seitenwechsel", "rotate"):
                    continue
                title = next((s.get("Title", "").replace("\n", " ") for s in action.get("States") or [] if s.get("Title")), "") or action.get("Name", "")
                if controller["Type"] == "Encoder":
                    # A dial is its press action, or the plugin dial that draws a card.
                    for tab in settings.get("reiter") or []:
                        dials.add(tab["druck"])
                    dials.add(settings.get("aktion_druck") or tail)
                    dials.discard(None)
                    continue
                named = [settings[f] for f in ("aktion", "seite", "wert", "emote") if settings.get(f)]
                keys.update(named or [f"{tail}:{title}"])
    return keys, dials


# Display dials of the old profile that are a tab of a card dial of the new one.
CARD_OF = {
    "konto": "versekit_karte", "contested": "versekit_karte", "status": "versekit_karte", "schiff": "schiffskarte",
    "auftrag": "auftragskarte", "telemetriewert": "leistung",
}
# Keys of the old profile that were no function: the colour legend, its hint and an empty multi action.
LEGEND = ("hotkey:Farbe:", "hotkey:Hinweis:", "hotkey:Colour:", "hotkey:Hint:", "routine:")
# Keys that stand in the new profile as the state of a switch, not as a key of their own.
AS_STATE = {"fahrwerk"}


def main():
    old_keys, old_dials = read(sys.argv[1])
    new_keys, new_dials = read(sys.argv[2])
    old_keys = {k for k in old_keys if not k.startswith(LEGEND) and k not in AS_STATE}
    old_dials = {CARD_OF.get(d, d) for d in old_dials}
    lost_keys = sorted(old_keys - new_keys)
    lost_dials = sorted(old_dials - new_dials)
    print(f"keys: {len(old_keys)} before, {len(old_keys & new_keys)} again, {len(lost_keys)} missing")
    print(f"dials: {len(old_dials)} before, {len(old_dials & new_dials)} again, {len(lost_dials)} missing")
    for name in lost_keys:
        print("   key missing:", name)
    for name in lost_dials:
        print("   dial missing:", name)
    return 1 if lost_keys or lost_dials else 0


if __name__ == "__main__":
    sys.exit(main())
