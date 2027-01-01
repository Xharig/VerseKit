# -*- coding: utf-8 -*-
#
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
"""
Builds the website page `streamdeck/index.html` from the guide of the Stream
Deck profiles.

The guide has one source per language, the same texts that go into the
profile ZIP: `streamdeck-plugin/zip/LIESMICH.md` (German) and `README.md`
(English). Both must have the same structure: the same sections in the same
order, and in every section the same blocks (paragraphs, lists, tables,
questions) with the same number of entries. The script pairs them block by
block into one German page whose elements carry `data-de` and `data-en`;
`tools/seite_en_bauen.py` then builds `en/streamdeck/`.

Each `###` section is known by its English heading (ABSCHNITTE gives its id);
a heading not listed there stops the script. The device table becomes the
device choice, the questions (`####` per question) become folding entries,
the version history (`####` per version) folding versions.

    python3 tools/streamdeck_seite_bauen.py            # write streamdeck/index.html
    python3 tools/streamdeck_seite_bauen.py --pruefen  # exit 1 if it is outdated

Fails if the two sources differ in structure, so no German text is missing an
English twin and the other way round.
"""

import html
import os
import re
import struct
import sys

WURZEL = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
QUELLE = os.path.join(WURZEL, "streamdeck-plugin", "zip")
ZIEL = os.path.join(WURZEL, "streamdeck", "index.html")
ADRESSE = "https://versekit.xharig.com/"
REPO = "https://github.com/Xharig/VerseKit"

# Section id per English `###` heading. "geraet", "faq", "updates" and
# "rueckmeldung" must be there; the profile keys "Open guide" and "FAQ" point
# to this page and to #faq.
ABSCHNITTE = {
    "What you need to know": "ueberblick",
    "No Stream Deck?": "kein-stream-deck",
    "Your own layout": "eigene-aufteilung",
    "Which profile for which device?": "geraet",
    "Set up": "einrichten",
    "Change keys and dials yourself": "selbst-aendern",
    "Push-to-talk keys": "im-spiel",
    "Stream Deck + XL": "plus-xl",
    "Where am I?": "wo-bin-ich",
    "The new layout (since profile edition 8)":"neues-layout",
    "Frequently asked questions": "faq",
    "Version history": "updates",
    "Feedback": "rueckmeldung",
}
PFLICHT = ("geraet", "faq", "updates", "rueckmeldung")
# In the list of contents below the page heading.
INHALT = ("kein-stream-deck", "eigene-aufteilung", "geraet", "einrichten", "selbst-aendern", "im-spiel", "faq", "updates")

# The page's own heading and introduction (the guide's title names the files).
H1 = ("VerseKit für Stream Deck", "VerseKit for Stream Deck")
EINLEITUNG = (
    "Das neue Stream Deck: Das Plugin bringt für jedes Gerät, vom Mini bis zum Stream Deck + XL, ein fertiges Profil mit. "
    "Die Spieltasten gehen direkt über das Spiel und laufen auch ohne VerseKit, die VerseKit-Tasten öffnen Seiten.",
    "The new Stream Deck: the plugin brings a ready-made profile for every device, from the Mini to the Stream Deck + XL. "
    "The game keys go straight through the game and also work without VerseKit, the VerseKit keys open pages.")

# Deck views (assets/streamdeck/deck-<id>-<page>.png, English twin with "-en"):
# id, name, keys (German, English) in the order of the device table.
ANSICHT_GERAETE = [
    ("plusxl", ("Stream Deck + XL", "Stream Deck + XL"), ("36 Tasten, 6 Regler", "36 keys, 6 dials")),
    ("xl", ("Stream Deck XL", "Stream Deck XL"), ("32 Tasten", "32 keys")),
    ("mobile", ("Stream Deck Mobile (App, iPad)", "Stream Deck Mobile (app, iPad)"), ("32 Tasten", "32 keys")),
    ("mk2", ("Stream Deck MK.2 / Standard", "Stream Deck MK.2 / Standard"), ("15 Tasten", "15 keys")),
    ("plus", ("Stream Deck +", "Stream Deck +"), ("8 Tasten, 4 Regler", "8 keys, 4 dials")),
    ("neo", ("Stream Deck Neo", "Stream Deck Neo"), ("8 Tasten", "8 keys")),
    ("mini", ("Stream Deck Mini", "Stream Deck Mini"), ("6 Tasten", "6 keys")),
]
ANSICHT_SEITEN = [
    ("flug", ("Flug", "Flight")),
    ("bergbau", ("Bergbau", "Mining")),
    ("koerper", ("Körper", "Body")),
]
# Small decks have several parts per page; the views name the part they show.
ANSICHT_TEILE = ("mk2", "plus", "neo", "mini")
# Devices whose mining view shows part 2, the part with the mining keys.
ANSICHT_BERGBAU_TEIL_2 = ("plus", "neo", "mini")
BILD_ORDNER = os.path.join(WURZEL, "assets", "streamdeck")

# Device ids in the order of the rows of the device table in the guide.
GERAET_IDS = ("xl", "mobile", "mk2", "neo", "mini", "plus", "plusxl")

KOPF = ("<!-- Generated from streamdeck-plugin/zip/LIESMICH.md and README.md by"
        " tools/streamdeck_seite_bauen.py. Do not edit; change the guide and run the script. -->\n")


class Fehler(Exception):
    pass


# Subheadings other pages link to: the English heading without its number -> the id.
ANKER = {"Change the colours": "farben"}


# ---------- Reading the guide ----------

def _zeilen(datei):
    with open(os.path.join(QUELLE, datei), encoding="utf-8") as f:
        return f.read().splitlines()


def _bloecke(zeilen):
    """Blocks of one piece of Markdown: ('p', text), ('ol'|'ul', [items]),
    ('table', [rows of cells]), ('h4', text)."""
    bloecke = []
    i = 0
    while i < len(zeilen):
        z = zeilen[i].rstrip()
        if not z.strip():
            i += 1
        elif z.startswith("#### "):
            bloecke.append(("h4", z[5:].strip()))
            i += 1
        elif z.lstrip().startswith("|"):
            zeilen_tab = []
            while i < len(zeilen) and zeilen[i].lstrip().startswith("|"):
                zellen = [c.strip() for c in zeilen[i].strip().strip("|").split("|")]
                if not all(re.fullmatch(r":?-+:?", c) for c in zellen):
                    zeilen_tab.append(zellen)
                i += 1
            bloecke.append(("table", zeilen_tab))
        elif re.match(r"(\d+\.|-) ", z):
            art = "ol" if z[0].isdigit() else "ul"
            # A numbered list may go on after a table: keep its first number.
            start = int(z.split(".")[0]) if art == "ol" else 1
            punkte = []
            while i < len(zeilen) and zeilen[i].strip() and not zeilen[i].lstrip().startswith("|"):
                m = re.match(r"(\d+\.|-) (.*)", zeilen[i])
                if m:
                    punkte.append(m.group(2).strip())
                else:
                    punkte[-1] += " " + zeilen[i].strip()
                i += 1
            bloecke.append((art, punkte, start))
        else:
            text = []
            while (i < len(zeilen) and zeilen[i].strip() and not zeilen[i].startswith("#")
                   and not zeilen[i].lstrip().startswith("|") and not re.match(r"(\d+\.|-) ", zeilen[i])):
                text.append(zeilen[i].strip())
                i += 1
            bloecke.append(("p", " ".join(text)))
    return bloecke


def lesen(datei):
    """Title, introduction and the sections (heading, blocks) of one source."""
    zeilen = _zeilen(datei)
    titel = None
    vorne = []
    abschnitte = []
    for z in zeilen:
        if z.startswith("# ") and titel is None:
            titel = z[2:].strip()
        elif z.startswith("### "):
            abschnitte.append([z[4:].strip(), []])
        elif abschnitte:
            abschnitte[-1][1].append(z)
        else:
            vorne.append(z)
    if titel is None:
        raise Fehler("%s: no title (# …)" % datei)
    # Before the first section stands only the line naming the other language.
    return {"titel": titel, "abschnitte": [(k, _bloecke(z)) for k, z in abschnitte]}


def paaren(de, en):
    """Checks that both sources have the same structure; the section ids in order."""
    if len(de["abschnitte"]) != len(en["abschnitte"]):
        raise Fehler("%d German and %d English sections (###)" % (len(de["abschnitte"]), len(en["abschnitte"])))
    ids = []
    for _, (ke, _) in zip(de["abschnitte"], en["abschnitte"]):
        if ke not in ABSCHNITTE:
            raise Fehler("unknown section %r: give it an id in ABSCHNITTE" % ke)
        ids.append(ABSCHNITTE[ke])
    fehlt = [p for p in PFLICHT if p not in ids]
    if fehlt:
        raise Fehler("sections missing: %s" % ", ".join(fehlt))
    for nr, ((kd, bd), (ke, be)) in enumerate(zip(de["abschnitte"], en["abschnitte"])):
        if [b[0] for b in bd] != [b[0] for b in be]:
            raise Fehler("section %d (%s / %s): blocks differ: %s / %s"
                         % (nr + 1, kd, ke, [b[0] for b in bd], [b[0] for b in be]))
        for x, y in zip(bd, be):
            if x[0] in ("ol", "ul") and len(x[1]) != len(y[1]):
                raise Fehler("section %s: list with %d / %d items" % (kd, len(x[1]), len(y[1])))
            if x[0] == "table" and [len(r) for r in x[1]] != [len(r) for r in y[1]]:
                raise Fehler("section %s: tables differ in rows or columns" % kd)
            if x[0] == "ol" and x[2] != y[2]:
                raise Fehler("section %s: numbered list starts at %d / %d" % (kd, x[2], y[2]))
    return ids


# ---------- Inline text ----------

def _rein(text, streifen=True):
    """Plain text: links keep their text, emphasis and code marks go, straight
    double quotes (the English guide) become typographic ones."""
    text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text)
    text = re.sub(r'"([^"]+)"', "“\\1”", text)
    text = text.replace("**", "").replace("`", "")
    return text.strip() if streifen else text.rstrip()


def _attr(de, en):
    return 'data-de="%s" data-en="%s"' % (html.escape(de, quote=True), html.escape(en, quote=True))


def element(tag, de, en, klasse="", streifen=True):
    """One element with German text and its English twin."""
    de, en = _rein(de, streifen), _rein(en, streifen)
    k = ' class="%s"' % klasse if klasse else ""
    return "<%s%s %s>%s</%s>" % (tag, k, _attr(de, en), html.escape(de, quote=False), tag)


_FETT_VORN = re.compile(r"^\*\*(.+?)\*\*\s*(.*)$")


def inhalt(tag, de, en, klasse=""):
    """Like `element`, but a bold start ("**Step:** text") becomes its own <strong>."""
    md, me = _FETT_VORN.match(de), _FETT_VORN.match(en)
    if not (md and me):
        return element(tag, de, en, klasse)
    teile = element("strong", md.group(1), me.group(1))
    if md.group(2) or me.group(2):
        # The space after the bold start belongs to the text, so a comma right
        # after it ("**Step**, text") gets none, in each language on its own.
        def weiter(t):
            return t if re.match(r"[,.;:]", t) else " " + t
        teile += element("span", weiter(md.group(2)), weiter(me.group(2)), streifen=False)
    k = ' class="%s"' % klasse if klasse else ""
    return "<%s%s>%s</%s>" % (tag, k, teile, tag)


# ---------- Blocks ----------

def tabelle(de, en):
    kopf = "".join(element("th", a, b) for a, b in zip(de[0], en[0]))
    zeilen = []
    for zd, ze in zip(de[1:], en[1:]):
        zellen = []
        for nr, (a, b) in enumerate(zip(zd, ze)):
            if nr == len(zd) - 1 and len(zd) == 2:
                zellen.append("<td>%s</td>" % element("kbd", a, b))
            else:
                zellen.append(element("td", a, b))
        zeilen.append("<tr>%s</tr>" % "".join(zellen))
    return ('<div class="tabelle"><table class="tasten sd-tasten"><thead><tr>%s</tr></thead>\n<tbody>\n%s\n</tbody></table></div>'
            % (kopf, "\n".join(zeilen)))


_NUR_LINK = re.compile(r"^\[([^\]]+)\]\(([^)]+)\)$")


def link_knopf(de, en):
    """A paragraph made only of a link ("[Text](address)") becomes a button. An address on
    this page ("<site>streamdeck/#anchor") becomes the anchor alone; both languages must name the same."""
    md, me = _NUR_LINK.match(de), _NUR_LINK.match(en)
    if not (md and me):
        return None

    def ziel(adresse):
        eigene = ADRESSE + "streamdeck/"
        if adresse.startswith(eigene + "#"):
            return adresse[len(eigene):]
        # Another page of this website, relative so that each language stays on its own side.
        return "../" + adresse[len(ADRESSE):] if adresse.startswith(ADRESSE) and "#" not in adresse else adresse
    if ziel(md.group(2)) != ziel(me.group(2)):
        raise Fehler("link button: %s / %s go to different places" % (md.group(2), me.group(2)))
    return ('<p class="knopfreihe"><a class="knopf" href="%s">%s</a></p>'
            % (html.escape(ziel(md.group(2)), quote=True), element("span", md.group(1), me.group(1))))


def bloecke_html(bd, be, ebene=3):
    teile = []
    for x, y in zip(bd, be):
        if x[0] == "p" and x[1].startswith("!["):
            # A picture of the guide: the file of the website, its English twin beside it ("-en").
            de, en = (re.fullmatch(r"!\[(.*)\]\((\S+)\)", t) for t in (x[1], y[1]))
            if not de or not en:
                raise Fehler("not a picture line: %s" % x[1])
            # A paragraph of its own: two pictures in a row keep the distance of two blocks.
            teile.append("<p>%s</p>" % bild(de.group(2).rsplit("/", 1)[1], de.group(1), en.group(1)))
        elif x[0] == "p":
            teile.append(link_knopf(x[1], y[1]) or inhalt("p", x[1], y[1]))
        elif x[0] in ("ol", "ul"):
            punkte = "\n".join("  " + inhalt("li", a, b) for a, b in zip(x[1], y[1]))
            start = ' start="%d"' % x[2] if x[0] == "ol" and x[2] != 1 else ""
            teile.append("<%s%s>\n%s\n</%s>" % (x[0], start, punkte, x[0]))
        elif x[0] == "table":
            teile.append(tabelle(x[1], y[1]))
        elif x[0] == "h4":
            ueberschrift = element("h%d" % ebene, x[1], y[1])
            anker = ANKER.get(re.sub(r"^\d+\.\s*", "", y[1]))
            if anker:
                ueberschrift = ueberschrift.replace("<h%d" % ebene, '<h%d id="%s"' % (ebene, anker), 1)
            teile.append(ueberschrift)
    return "\n".join(teile)


def geraete(bd, be):
    """The device table as a choice: one radio button per device, one panel
    with the two profile files per device. Without :has() every panel shows."""
    tab_d = next(b for b in bd if b[0] == "table")[1]
    tab_e = next(b for b in be if b[0] == "table")[1]
    knoepfe, felder = [], []
    if len(tab_d) - 1 != len(GERAET_IDS) or len(tab_e) - 1 != len(GERAET_IDS):
        raise Fehler("device table: %d rows expected (GERAET_IDS), got %d German and %d English"
                     % (len(GERAET_IDS), len(tab_d) - 1, len(tab_e) - 1))
    for nr, (zd, ze) in enumerate(zip(tab_d[1:], tab_e[1:])):
        gid = GERAET_IDS[nr]
        an = " checked" if nr == 0 else ""
        knoepfe.append('<label class="geraet-knopf"><input type="radio" name="geraet" value="%s"%s>%s</label>'
                       % (gid, an, element("span", zd[0], ze[0])))
        felder.append(
            '<div class="geraet-feld" data-geraet="%s">\n'
            '  %s\n'
            '  %s\n'
            '</div>'
            % (gid, element("h3", zd[0], ze[0]), element("p", zd[1], ze[1])))
    legende = element("legend", "Dein Gerät", "Your device")
    return ('<fieldset class="geraete-wahl">\n%s\n<div class="geraet-knoepfe">\n%s\n</div>\n</fieldset>\n'
            '<div class="geraet-felder">\n%s\n</div>'
            % (legende, "\n".join(knoepfe), "\n".join(felder)))


def fragen(bd, be):
    """Questions: each `####` with the blocks below it becomes one <details>."""
    gruppen = []
    for x, y in zip(bd, be):
        if x[0] == "h4":
            gruppen.append([x[1], y[1], [], []])
        elif gruppen:
            gruppen[-1][2].append(x)
            gruppen[-1][3].append(y)
        else:
            raise Fehler("questions: text before the first question (####)")
    teile = []
    for fd, fe, ad, ae in gruppen:
        teile.append("<details>\n  %s\n%s\n</details>" % (element("summary", fd, fe), bloecke_html(ad, ae)))
    return '<div class="faq">\n%s\n</div>' % "\n".join(teile)


def verlauf(bd, be):
    """Version history: each `####` version with its list, the newest open."""
    teile = []
    version = None
    for x, y in zip(bd, be):
        if x[0] == "h4":
            # "5.8.0" or "5.8.0 (profile edition 4)": the number is the same in both, a note may be translated.
            de, en = re.match(r"\d+\.\d+\.\d+", x[1]), re.match(r"\d+\.\d+\.\d+", y[1])
            if not de or not en or de.group(0) != en.group(0):
                raise Fehler("version history: %s / %s" % (x[1], y[1]))
            if version is None:
                version = de.group(0)
            teile.append([(x[1], y[1]), [], []])
        elif teile:
            teile[-1][1].append(x)
            teile[-1][2].append(y)
    if version is None or not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise Fehler("version history: the first entry must be a version like 5.7.0")
    html_teile = []
    for nr, (v, ad, ae) in enumerate(teile):
        offen = " open" if nr == 0 else ""
        titel = element("span", v[0], v[1], klasse="nummer")
        html_teile.append('<details class="version"%s>\n  <summary>%s</summary>\n'
                          '  <div class="inhalt">\n%s\n  </div>\n</details>' % (offen, titel, bloecke_html(ad, ae)))
    return '<div class="sd-verlauf">\n%s\n</div>' % "\n".join(html_teile), version


# ---------- Pictures of the decks ----------

def _png_groesse(name):
    """Width and height of assets/streamdeck/<name> from the PNG header."""
    pfad = os.path.join(BILD_ORDNER, name)
    try:
        with open(pfad, "rb") as f:
            kopf = f.read(24)
    except OSError:
        raise Fehler("picture missing: assets/streamdeck/%s" % name)
    if kopf[:8] != b"\x89PNG\r\n\x1a\n":
        raise Fehler("not a PNG: assets/streamdeck/%s" % name)
    return struct.unpack(">II", kopf[16:24])


def bild(datei, alt_de, alt_en):
    """One lazy picture; the English file carries "-en" (seite_en_bauen.py, seite.js)."""
    b, h = _png_groesse(datei)
    en = datei[:-4] + "-en.png"
    _png_groesse(en)
    return ('<img class="zoom" data-bild="streamdeck/%s" src="../assets/streamdeck/%s" width="%d" height="%d" loading="lazy"\n'
            '     alt="%s"\n     data-en-alt="%s">'
            % (datei, datei, b, h, html.escape(alt_de, quote=True), html.escape(alt_en, quote=True)))


def ansichten():
    """The section with the overview of all devices and the views per device."""
    uebersicht = (
        '<figure class="sd-uebersicht">\n  %s\n  %s\n</figure>'
        % (bild("geraete-uebersicht.png",
                "Alle sieben Stream Decks mit VerseKit-Profil nebeneinander, Tasten in gleicher Größe: "
                "Mini, Neo, MK.2, XL, Mobile, + XL und +, jeweils mit Tastenzahl",
                "All seven Stream Decks with a VerseKit profile side by side, keys at one size: "
                "Mini, Neo, MK.2, XL, Mobile, + XL and +, each with its number of keys"),
           element("figcaption", "Alle Stream Decks mit VerseKit-Profil, Tasten in gleicher Größe.",
                   "Every Stream Deck VerseKit ships a profile for, keys at one size.")))
    geraete_html = []
    for nr, (gid, (name_de, name_en), (tasten_de, tasten_en)) in enumerate(ANSICHT_GERAETE):
        figuren = []
        for sid, (sn_de, sn_en) in ANSICHT_SEITEN:
            teil = 2 if sid == "bergbau" and gid in ANSICHT_BERGBAU_TEIL_2 else 1
            teil_de = ", Teil %d" % teil if gid in ANSICHT_TEILE else ""
            teil_en = ", part %d" % teil if gid in ANSICHT_TEILE else ""
            figuren.append(
                "<figure>\n    %s\n    %s\n  </figure>"
                % (bild("deck-%s-%s.png" % (gid, sid),
                        "%s mit %s, Seite %s%s, mit Beispielwerten" % (name_de, tasten_de, sn_de, teil_de),
                        "%s with %s, page %s%s, with example values" % (name_en, tasten_en, sn_en, teil_en)),
                   element("figcaption", "%s, %s · Seite %s%s" % (name_de, tasten_de, sn_de, teil_de),
                           "%s, %s · page %s%s" % (name_en, tasten_en, sn_en, teil_en))))
        offen = " open" if nr == 0 else ""
        geraete_html.append(
            '<details%s>\n  %s\n  <div class="sd-galerie">\n  %s\n  </div>\n</details>'
            % (offen, element("summary", "%s · %s" % (name_de, tasten_de), "%s · %s" % (name_en, tasten_en)),
               "\n  ".join(figuren)))
    return (
        element("h2", "So sieht es auf deinem Deck aus", "What it looks like on your deck"),
        element("p", "Alle Bilder zeigen Beispielwerte, keine echten Spieldaten. Wähle dein Gerät und sieh dir die "
                     "Seiten Flug, Bergbau und Körper (zu Fuß) an. Kleinere Decks haben mehrere Teile je Seite, "
                     "unter jedem Bild steht, welcher gezeigt wird.",
                "All pictures show example values, not real game data. Pick your device and look at the pages "
                "Flight, Mining and Body (on foot). Smaller decks have several parts per page. Each picture says "
                "which one it shows."),
        uebersicht,
        '<div class="faq sd-geraete">\n%s\n</div>' % "\n".join(geraete_html))


def telemetrie_abschnitt():
    """The section about the telemetry on the Stream Deck."""
    punkte = [
        ("**Rolle:** Das Deck folgt deiner Rolle. Als Pilot zeigt es die Seite Flug, am Geschütz oder Torpedo die "
         "Seite Geschütz. Beim Einsteigen und Aussteigen wechselt die Seite von selbst.",
         "**Role:** The deck follows your role. As pilot it shows the page Flight, at a turret or torpedo the page "
         "Turret. The page changes by itself when you board or exit."),
        ("**Seiten mit Werten:** Die Seite Flug zeigt Werte wie Tempo, Schilde, Hülle und Treibstoff, die Seite "
         "Körper (zu Fuß) Werte wie Gesundheit, Puls, Sauerstoff, Hunger und Durst.",
         "**Pages with values:** The Flight page shows values such as speed, shields, hull and fuel, the Body page "
         "(on foot) values such as health, pulse, oxygen, hunger and thirst."),
        ("**Regler zeigen Werte:** Auf dem Stream Deck + und + XL steht der Wert auf dem Streifen über jedem Regler.",
         "**Dials show values:** On the Stream Deck + and + XL the value is on the strip above each dial."),
        ("**Taste Telemetriewert:** Damit legst du einen Wert deiner Wahl auf eine eigene Taste.",
         "**Telemetry value key:** It puts a value of your choice on a key of its own."),
        ("**Taste und Regler Zahlen:** Zeigt dein Ergebnis (Sitzung, heute, 7 Tage) und deine Baupläne. Auf einem "
         "Regler blätterst du durch deine Liste.",
         "**Figures key and dial:** It shows your result (session, today, 7 days) and your blueprints. On a dial "
         "you turn through your own list."),
        ("**Farben und Schrift:** Eigene Tastenfarben (bunt, eine Farbe, je Art oder je Taste) und größere Schrift, "
         "lange Namen laufen in zwei Zeilen.",
         "**Colours and text:** Your own key colours (colourful, one colour, per kind or per key) and larger text. "
         "Long names run on two lines."),
    ]
    liste = "<ul>\n%s\n</ul>" % "\n".join("  " + inhalt("li", a, b) for a, b in punkte)
    knoepfe = (
        '<p class="knopfreihe"><a class="knopf" href="../rundgang/">%s</a>'
        '<a class="knopf" href="../deine-daten/#telemetrie">%s</a></p>'
        % (element("span", "Telemetrie im Rundgang", "Telemetry in the tour"),
           element("span", "Was dabei gelesen wird", "What is read for this")))
    return (
        element("h2", "Telemetrie auf dem Stream Deck", "Telemetry on the Stream Deck"),
        "\n".join([
            element("p", "Das Stream Deck kennt deine Spielwerte. Dafür muss die Spieltelemetrie im Spiel an sein. "
                         "„Einrichten“ in VerseKit fragt das ab und schreibt die Freigabe nach deinem Ja selbst. "
                         "Alles bleibt auf deinem PC.",
                    "The Stream Deck knows your game values. For this the game telemetry must be on in the game. "
                    "“Set up” in VerseKit asks for it and writes the consent itself after you said yes. "
                    "Everything stays on your PC."),
            liste, knoepfe]))


# ---------- Page ----------

def seite(de, en):
    ids = paaren(de, en)
    ab_d = dict(zip(ids, de["abschnitte"]))
    ab_e = dict(zip(ids, en["abschnitte"]))
    verlauf_html, version = verlauf(ab_d["updates"][1], ab_e["updates"][1])

    def ueberschrift(sid):
        return element("h2", ab_d[sid][0], ab_e[sid][0])

    def sektion(sid, inhalt_html, klasse="sd-abschnitt"):
        return ('<section id="%s" class="%s">\n  <div class="mitte">\n%s\n%s\n  </div>\n</section>'
                % (sid, klasse, ueberschrift(sid), inhalt_html))

    # Device section: first paragraph, the choice, then everything after the table.
    bd, be = ab_d["geraet"][1], ab_e["geraet"][1]
    t = next(i for i, b in enumerate(bd) if b[0] == "table")
    geraet_html = "\n".join([bloecke_html(bd[:t], be[:t]), geraete(bd, be),
                             '<div class="sd-text">\n%s\n</div>' % bloecke_html(bd[t + 1:], be[t + 1:])])

    neu_inhalt = [("ansichten", "So sieht es aus", "What it looks like"),
                  ("telemetrie", "Telemetrie", "Telemetry")]
    def eintrag(sid):
        return ('      <li><a href="#%s" %s>%s</a></li>'
                % (sid, _attr(_rein(ab_d[sid][0]), _rein(ab_e[sid][0])), html.escape(_rein(ab_d[sid][0]), quote=False)))
    # "Change keys and dials yourself" stands first in the list: it is what people look for after an update.
    inhaltsliste = "\n".join(
        [eintrag(sid) for sid in INHALT if sid == "selbst-aendern" and sid in ab_d] +
        ['      <li><a href="#%s" %s>%s</a></li>' % (sid, _attr(de, en), html.escape(de, quote=False))
         for sid, de, en in neu_inhalt] +
        [eintrag(sid) for sid in INHALT if sid != "selbst-aendern" and sid in ab_d])

    laden = """<section id="laden" class="laden">
  <div class="mitte">
    %s
    <div class="dateien">
      <div class="datei">
        %s
        %s
        %s
        <a class="knopf" href="../herunterladen/">%s</a>
      </div>
    </div>
    <p class="fassung"><span %s>%s</span> <strong>%s</strong>
      <a class="raus" href="%s/releases/tag/v%s" %s>%s</a></p>
  </div>
</section>""" % (
        element("h2", "Herunterladen", "Download"),
        element("h3", "Mit VerseKit", "With VerseKit"),
        element("p", "Plugin und Profil", "Plugin and profile", "art"),
        element("p", "VerseKit 5.7.0 oder neuer installiert das Plugin und bietet das Profil für dein Gerät an: "
                     "Seite „Tasten & Stream Deck“, Knopf „Stream Deck einrichten“.",
                "VerseKit 5.7.0 or newer installs the plugin and offers the profile for your device: "
                "page “Keys & Stream Deck”, button “Set up Stream Deck”."),
        element("span", "VerseKit herunterladen", "Download VerseKit"),
        _attr("Profilstand", "Profile version"), "Profilstand", version,
        REPO, version, _attr("Fassung auf GitHub ansehen", "See the version on GitHub"),
        "Fassung auf GitHub ansehen")

    ruck_d, ruck_e = ab_d["rueckmeldung"][1], ab_e["rueckmeldung"][1]
    rueckmeldung = sektion("rueckmeldung", "%s\n<p class=\"knopfreihe\"><a class=\"knopf\" href=\"https://xharig.com/discord\">%s</a></p>"
                           % (bloecke_html(ruck_d, ruck_e), element("span", "Zum Discord", "Go to Discord")))

    # Sections in the order of the guide, the download first.
    ans_h2, ans_p, ans_bild, ans_geraete = ansichten()
    tel_h2, tel_inhalt = telemetrie_abschnitt()
    teile = [
        '<section id="ansichten" class="sd-abschnitt sd-bilder">\n  <div class="mitte">\n%s\n%s\n%s\n%s\n  </div>\n</section>'
        % (ans_h2, ans_p, ans_bild, ans_geraete),
        '<section id="telemetrie" class="sd-abschnitt">\n  <div class="mitte">\n%s\n%s\n  </div>\n</section>'
        % (tel_h2, tel_inhalt),
        laden]
    for sid in ids:
        if sid == "geraet":
            teile.append(sektion(sid, geraet_html))
        elif sid == "faq":
            teile.append(sektion(sid, fragen(ab_d[sid][1], ab_e[sid][1])))
        elif sid == "updates":
            teile.append(sektion(sid, verlauf_html))
        elif sid == "rueckmeldung":
            teile.append(rueckmeldung)
        else:
            teile.append(sektion(sid, bloecke_html(ab_d[sid][1], ab_e[sid][1])))
    hauptteil = "\n\n".join(teile)

    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "streamdeck_seite_vorlage.html"),
              encoding="utf-8") as f:
        vorlage = f.read()
    ersetzt = {
        "{{KOPF}}": KOPF,
        "{{H1}}": element("h1", *H1),
        "{{EINLEITUNG}}": element("p", *EINLEITUNG, klasse="einleitung"),
        "{{INHALTSLISTE}}": inhaltsliste,
        "{{HAUPTTEIL}}": hauptteil,
    }
    for platz, wert in ersetzt.items():
        if vorlage.count(platz) != 1:
            raise Fehler("template: %s expected once" % platz)
        vorlage = vorlage.replace(platz, wert)
    return vorlage


def main(argv):
    try:
        neu = seite(lesen("LIESMICH.md"), lesen("README.md"))
    except Fehler as e:
        print("streamdeck/index.html: %s" % e)
        return 1
    if "--pruefen" in argv:
        try:
            with open(ZIEL, encoding="utf-8") as f:
                vorhanden = f.read()
        except OSError:
            vorhanden = None
        if vorhanden != neu:
            print("streamdeck/index.html is outdated: run python3 tools/streamdeck_seite_bauen.py")
            return 1
        print("streamdeck/index.html is up to date")
        return 0
    os.makedirs(os.path.dirname(ZIEL), exist_ok=True)
    with open(ZIEL, "w", encoding="utf-8", newline="\n") as f:
        f.write(neu)
    print("written: streamdeck/index.html")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
