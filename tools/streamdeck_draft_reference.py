"""Builds the reference pictures of the design page: runs the drawing code of the page (node), rasterises every case in
Firefox (headless, no window on the screen) and cuts one PNG per case.

Usage: py -I streamdeck_draft_reference.py <deck-gesamt.html> <out-folder>
The folder gets <case>.svg and <case>.png for every case, as the Rust test of the plugin reads them.
"""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
FIREFOX = r"C:\Program Files\Mozilla Firefox\firefox.exe"
FONT = ROOT / "crates" / "versekit-ui" / "fonts" / "Lato-Bold.ttf"
CELL = 232
COLUMNS = 6


def main() -> None:
    html_path, out = Path(sys.argv[1]), Path(sys.argv[2])
    # With `seiten` every key of every page is drawn, as pictures only.
    pages = len(sys.argv) > 3 and sys.argv[3] == "seiten"
    global CELL, COLUMNS
    if pages:
        CELL, COLUMNS = 212, 12
    out.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="deck-ref-"))
    cases_json = work / "cases.json"
    script = "streamdeck_page_reference.js" if pages else "streamdeck_draft_reference.js"
    subprocess.run(["node", str(HERE / script), str(html_path), str(cases_json)], check=True)
    cases = json.loads(cases_json.read_text(encoding="utf-8"))
    names = list(cases)
    rows = (len(names) + COLUMNS - 1) // COLUMNS
    cells = []
    for i, name in enumerate(names):
        case = cases[name]
        if not pages:
            (out / f"{name}.svg").write_text(case["svg"], encoding="utf-8")
        x, y = (i % COLUMNS) * CELL + 8, (i // COLUMNS) * CELL + 8
        svg = case["svg"].replace("<svg ", f'<svg width="{case["w"]}" height="{case["h"]}" ', 1)
        cells.append(f'<div style="position:absolute;left:{x}px;top:{y}px;width:{case["w"]}px;height:{case["h"]}px">{svg}</div>')
    page = work / "page.html"
    page.write_text(
        "<!doctype html><meta charset=utf-8><style>"
        f"@font-face{{font-family:LatoB;src:url('{FONT.as_uri()}')}}"
        "html,body{margin:0;background:#000}</style><body>" + "".join(cells) + "</body>",
        encoding="utf-8",
    )
    shot = work / "shot.png"
    width, height = COLUMNS * CELL + 16, rows * CELL + 16
    profile = work / "profile"
    profile.mkdir()
    subprocess.run(
        [FIREFOX, "--headless", "--profile", str(profile), "--window-size", f"{width},{height}", "--screenshot", str(shot), page.as_uri()],
        capture_output=True,
        timeout=180,
        check=True,
    )
    sheet = Image.open(shot).convert("RGB")
    for i, name in enumerate(names):
        case = cases[name]
        x, y = (i % COLUMNS) * CELL + 8, (i // COLUMNS) * CELL + 8
        sheet.crop((x, y, x + case["w"], y + case["h"])).save(out / f"{name}.png")
    if pages:
        # Which switches the page shows as on: the test gives the plugin the matching state.
        states = {n: c["on"] for n, c in cases.items() if c.get("on") is not None}
        (out / "zustand.json").write_text(json.dumps(states, indent=0), encoding="utf-8")
    print(len(names), "cases in", out)


if __name__ == "__main__":
    main()
