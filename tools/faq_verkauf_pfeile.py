# VerseKit — companion for Star Citizen.
# Copyright (C) 2026 Xharig
#
# SPDX-License-Identifier: GPL-3.0-only
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU General Public License as published by
# the Free Software Foundation, version 3.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
# GNU General Public License for more details.
#
# You should have received a copy of the GNU General Public License
# along with this program.  If not, see <https://www.gnu.org/licenses/>.

"""Cuts the trade page out of its website picture and marks search, amount and view with numbered arrows.

The picture of the questions page (`assets/faq-verkauf-ware.png`) is made from the one the picture tool draws
under the name `faq-verkauf`:

    py tools/faq_verkauf_pfeile.py <screenshot> <target> <bold .ttf>
"""
import sys

from PIL import Image, ImageDraw, ImageFont

GREEN, DARK = (156, 228, 48, 255), (12, 16, 12, 255)
UP = 4
# The part of the window the picture shows, and where the page has its search field, its amount box and its two
# views inside that part.
CUT = (240, 40, 240 + 1152, 40 + 730)
BOXES = [(4, 232, 610, 258), (5, 257, 229, 296), (5, 402, 139, 439)]
HEIGHTS = (245, 277, 421)


def scaled(*values):
    return [value * UP for value in values]


def frame(draw, x0, y0, x1, y1):
    draw.rounded_rectangle(scaled(x0 - 3, y0 - 3, x1 + 3, y1 + 3), radius=5 * UP, outline=DARK, width=11 * UP)
    draw.rounded_rectangle(scaled(x0, y0, x1, y1), radius=3 * UP, outline=GREEN, width=5 * UP)


def arrow(draw, font, number, tip, y):
    """The arrow points left at `tip`; the number stands in the disc at its end."""
    head, centre = tip + 41, tip + 143
    shape = [(tip, y), (head, y - 25), (head, y - 7), (centre, y - 7), (centre, y + 7), (head, y + 7), (head, y + 25)]
    points = [(x * UP, v * UP) for x, v in shape]
    draw.line(points + points[:2], fill=DARK, width=8 * UP, joint="curve")
    draw.ellipse(scaled(centre - 34, y - 34, centre + 34, y + 34), fill=DARK)
    draw.polygon(points, fill=GREEN)
    draw.ellipse(scaled(centre - 31, y - 31, centre + 31, y + 31), fill=GREEN)
    draw.text((centre * UP, y * UP), str(number), font=font, fill=DARK, anchor="mm")


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    source, target, font_file = sys.argv[1:]
    page = Image.open(source).convert("RGBA").crop(CUT)
    layer = Image.new("RGBA", (page.width * UP, page.height * UP), (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)
    font = ImageFont.truetype(font_file, 36 * UP)
    for box in BOXES:
        frame(draw, *box)
    for number, (box, y) in enumerate(zip(BOXES, HEIGHTS), 1):
        arrow(draw, font, number, box[2] + 5, y)
    page.alpha_composite(layer.resize(page.size, Image.Resampling.LANCZOS))
    page.convert("RGB").save(target, optimize=True)
    print(target)


if __name__ == "__main__":
    main()
