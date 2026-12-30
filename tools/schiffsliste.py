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
Keeps `daten/schiffe.json`, the public list of all Star Citizen ships, up to date.

    python tools/schiffsliste.py                   fetch and write daten/schiffe.json
    python tools/schiffsliste.py --nachricht FILE  also write a commit message to FILE if the list changed
    python tools/schiffsliste.py --pruefen         only check the file
    python tools/schiffsliste.py --selbsttest      check the rules below, without network

Sources: the ship matrix of robertsspaceindustries.com (number, name, manufacturer, status, role, size, crew,
cargo, speed and components; no pictures, no descriptions) and api.star-citizen.wiki (the class name of the ship
in the game and the loaner ships).

A component's `count` is the number of RSI's mounts; for `weaponMount` it is the number of guns (mounts times
the guns on each). On a `missileRack` RSI's quantity is the missiles in it, so it does not count.

Rules:
- a ship is never deleted: one that RSI no longer lists stays with `"removed": true` and comes back when it
  reappears; `addedAt` never changes;
- a known `gameClass` is never replaced by null, and an unknown one is never guessed;
- if the wiki cannot be read completely, the rest still runs and class names and loaners stay as they are;
- nothing is written if more than MAX_LOSING ships would lose a technical value at once;
- nothing is written (exit 1) if the RSI answer is invalid, lacks a field, repeats a number or if more than
  MAX_VANISHING listed ships would disappear at once;
- the file is replaced atomically and only if a ship changed; only then `updatedAt` is new.
"""
import contextlib
import datetime
import io
import json
import os
import re
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

TARGET = Path(__file__).resolve().parent.parent / 'daten' / 'schiffe.json'
MATRIX_URL = 'https://robertsspaceindustries.com/ship-matrix/index'
WIKI_HOST = 'https://api.star-citizen.wiki/'
# The wiki serves 30 ships per page by default and at most 50; this address makes it answer with 50.
WIKI_URL = WIKI_HOST + 'api/vehicles?page%5Bsize%5D=100'
USER_AGENT = 'VerseKit-Schiffsliste'
TIMEOUT = 60
ATTEMPTS = 3
PAUSE = 5
MAX_BYTES = 50 * 1024 * 1024
MAX_WIKI_PAGES = 60
MAX_VANISHING = 5
MAX_LOSING = 10
FORMAT_VERSION = 1
STATUSES = ('flight-ready', 'in-concept')
TECHNICAL = ('type', 'role', 'size', 'crewMin', 'crewMax', 'cargoScu', 'scmSpeed', 'components')
KEYS = ('id', 'name', 'manufacturer', 'manufacturerCode', 'gameClass', 'status', *TECHNICAL, 'loaners',
        'addedAt', 'removed', 'replacedBy')
# RSI's name of a component group and the name in the file, in the order of the file.
KINDS = {
    'quantum_drives': 'quantumDrive',
    'power_plants': 'powerPlant',
    'coolers': 'cooler',
    'shield_generators': 'shield',
    'weapons': 'weaponMount',
    'missiles': 'missileRack',
}
COMPONENT_KEYS = ('kind', 'size', 'name', 'count')
CLASS_NAME = re.compile(r'^[A-Za-z0-9_]+$')

# Class names the wiki does not settle, each checked against the game data. Only one-to-one cases: an edition
# that is the same game entity as another ship (paints, packages with a snub) stays null.
EXCEPTIONS = {
    99: 'AEGS_Retaliator',  # the wiki has no entry; the game has this one hull class
    171: 'ANVL_Valkyrie_CitizenCon',  # the game text of this class reads "Anvil Valkyrie Liberator"
    177: 'ANVL_Hornet_F7CM_Heartseeker',  # "Mk I": the wiki also links the class ending in _Mk2_Heartseeker
    261: 'ANVL_Lightning_F8C',  # the wiki also links the military F8 and a paint edition
    327: 'ARGO_ATLS_GEO_IKTI_NTLS',  # the game text of this class reads "Argo ATLS IKTI Akuma"
}


class Invalid(Exception):
    """An answer or a file that must not be used."""


# ---------------------------------------------------------------------------------------------- network

def http_get(url):
    request = urllib.request.Request(url, headers={'User-Agent': USER_AGENT, 'Accept': 'application/json'})
    with urllib.request.urlopen(request, timeout=TIMEOUT) as answer:
        data = answer.read(MAX_BYTES + 1)
    if len(data) > MAX_BYTES:
        raise Invalid('answer larger than %d bytes' % MAX_BYTES)
    return data


def fetch_json(url, get, sleep):
    """The parsed answer of `url`, in at most ATTEMPTS tries."""
    attempt = 1
    while True:
        try:
            return json.loads(get(url).decode('utf-8'))
        except Exception as error:  # network, HTTP status, encoding and JSON errors alike
            if attempt >= ATTEMPTS:
                raise Invalid('%s: %s' % (url, error)) from None
        sleep(PAUSE * attempt)
        attempt += 1


# ---------------------------------------------------------------------------------------------- sources

def clean(value, field, ship_id):
    if not isinstance(value, str):
        raise Invalid('ship %s: %s is missing' % (ship_id, field))
    text = ' '.join(value.split())
    if not text or len(text) > 200 or not text.isprintable():
        raise Invalid('ship %s: %s is empty or unreadable' % (ship_id, field))
    return text


def word(value):
    """A short text of RSI, or None for what says nothing."""
    if not isinstance(value, str):
        return None
    text = ' '.join(value.split())
    if not text or len(text) > 200 or not text.isprintable() or text == '-' or text.upper().startswith('TBD'):
        return None
    return text


def capital(value):
    """RSI writes the same word as `Combat` and `combat`."""
    text = word(value)
    return text and text[0].upper() + text[1:]


def amount(value):
    """A number of RSI, which arrives as a number or as text, or None."""
    if isinstance(value, str) and re.match(r'^\d+(\.\d+)?$', value.strip()):
        number = float(value)
    elif isinstance(value, (int, float)) and not isinstance(value, bool):
        number = value
    else:
        return None
    if not 0 <= number < 10 ** 9:
        return None
    return int(number) if number == int(number) else number


def positive(value):
    number = amount(value)
    return number if number else None


def whole(value):
    number = positive(value)
    return number if type(number) is int else None


def order(part):
    """Sorts components by kind, then size (numbers before letters), then name."""
    size = part['size'] or ''
    return (list(KINDS.values()).index(part['kind']), not size.isdigit(), int(size) if size.isdigit() else 0,
            size, part['name'] or '')


def parse_components(compiled):
    """The listed kinds of components, entries of the same size and name added up."""
    counts = {}
    for parts in compiled.values() if isinstance(compiled, dict) else ():
        for group, entries in parts.items() if isinstance(parts, dict) else ():
            kind = KINDS.get(group)
            for entry in entries if kind and isinstance(entries, list) else ():
                if not isinstance(entry, dict):
                    continue
                mounts, size, name = whole(entry.get('mounts')), word(entry.get('size')), word(entry.get('name'))
                if mounts is None or (size is None and name is None):
                    continue
                if kind == 'weaponMount':
                    mounts *= whole(entry.get('quantity')) or 1
                counts[(kind, size, name)] = counts.get((kind, size, name), 0) + mounts
    return sorted(({'kind': kind, 'size': size, 'name': name, 'count': count}
                   for (kind, size, name), count in counts.items()), key=order)


def parse_matrix(answer):
    """The ships of the RSI ship matrix, by number."""
    if not isinstance(answer, dict) or answer.get('success') != 1:
        raise Invalid('ship matrix: no success')
    rows = answer.get('data')
    if not isinstance(rows, list) or not rows:
        raise Invalid('ship matrix: no ships')
    ships = {}
    for row in rows:
        if not isinstance(row, dict) or type(row.get('id')) is not int or row['id'] <= 0:
            raise Invalid('ship matrix: a ship without a number')
        number = row['id']
        if number in ships:
            raise Invalid('ship matrix: number %d twice' % number)
        maker = row.get('manufacturer')
        if not isinstance(maker, dict):
            raise Invalid('ship %d: manufacturer is missing' % number)
        status = row.get('production_status')
        if status not in STATUSES:
            raise Invalid('ship %d: unknown status %r' % (number, status))
        ships[number] = {
            'id': number,
            'name': clean(row.get('name'), 'name', number),
            'manufacturer': clean(maker.get('name'), 'manufacturer name', number),
            'manufacturerCode': clean(maker.get('code'), 'manufacturer code', number),
            'status': status,
            'type': capital(row.get('type')),
            'role': word(row.get('focus')),
            'size': capital(row.get('size')),
            'crewMin': whole(row.get('min_crew')),
            'crewMax': whole(row.get('max_crew')),
            'cargoScu': amount(row.get('cargocapacity')),
            'scmSpeed': positive(row.get('scm_speed')),
            'components': parse_components(row.get('compiled')),
        }
    return ships


def fetch_wiki(get, sleep):
    """By ship number: the class names and, per class, the loaners (None where they cannot be read).

    Raises Invalid unless every page arrived: half a list could pick a variant."""
    vehicles, url, seen = [], WIKI_URL, set()
    while url:
        if url in seen or len(seen) >= MAX_WIKI_PAGES or not url.startswith(WIKI_HOST):
            raise Invalid('wiki: unexpected next page %s' % url)
        seen.add(url)
        page = fetch_json(url, get, sleep)
        try:
            vehicles += [v for v in page['data'] if isinstance(v, dict)]
            url = page['links']['next']
        except (KeyError, TypeError):
            raise Invalid('wiki: unexpected answer') from None
    # A loaner is named by the wiki's own identifier; the number is the one of that entry.
    numbers = {v['uuid']: v.get('id') for v in vehicles if isinstance(v.get('uuid'), str)}
    classes, loaners = {}, {}
    for vehicle in vehicles:
        number, name = vehicle.get('id'), vehicle.get('class_name')
        if type(number) is not int or not isinstance(name, str) or not CLASS_NAME.match(name):
            continue
        classes.setdefault(number, set()).add(name)
        lent = vehicle.get('loaner')
        if isinstance(lent, list):
            lent = [numbers.get(e.get('uuid')) if isinstance(e, dict) else None for e in lent]
            known = [n for n in lent if type(n) is int and n > 0]
            lent = sorted(set(known)) if len(known) == len(lent) else None
        else:
            lent = None
        loaners.setdefault(number, {})[name] = lent
    if not classes:
        raise Invalid('wiki: no class names')
    return classes, loaners


def choose_loaners(by_class, game_class, old):
    """The loaners of the ship's own class, else of all its classes if they agree, else what was known."""
    if game_class in by_class:
        found = by_class[game_class]
    else:
        found = None
        values = list(by_class.values())
        if values and all(v == values[0] for v in values):
            found = values[0]
    return old if found is None else found


def choose_class(number, candidates, old):
    """The class name of a ship from the wiki's candidates and the one already known."""
    if number in EXCEPTIONS:
        return EXCEPTIONS[number]
    # A class next to its own `_GS` twin (Taurus, Phoenix): the game has moved on to the twin, the plain record
    # is what is left over (the computer and salvage copies of the game data all come from the twin).
    twins = [c for c in candidates if c.endswith('_GS') and c[:-3] in candidates]
    if len(twins) == 1:
        return twins[0]
    if old in candidates:
        return old
    # One candidate, or one that all others extend (RSI_Galaxy next to RSI_Galaxy_TEMP_Cargo).
    base = [c for c in candidates if all(o == c or o.startswith(c + '_') for o in candidates)]
    return base[0] if base else old


# ---------------------------------------------------------------------------------------------- list

def merge(old, listed, classes, loaners, today):
    """The new list from the old one, the ships RSI lists now and what the wiki says."""
    before = {ship['id']: ship for ship in old}
    vanishing = [s for s in old if not s['removed'] and s['id'] not in listed]
    if len(vanishing) > MAX_VANISHING:
        raise Invalid('%d ships would disappear at once (at most %d): %s'
                      % (len(vanishing), MAX_VANISHING, ', '.join(s['name'] for s in vanishing)))
    losing = [s for number, s in listed.items() if number in before and any(
        before[number][key] not in (None, []) and s[key] in (None, []) for key in TECHNICAL)]
    if len(losing) > MAX_LOSING:
        raise Invalid('%d ships would lose a technical value at once (at most %d): %s'
                      % (len(losing), MAX_LOSING, ', '.join(s['name'] for s in losing[:20])))
    ships = []
    for number in sorted(set(before) | set(listed)):
        known = before.get(number, {})
        if number not in listed:
            ship = {**known, 'removed': True}
        else:
            name = choose_class(number, sorted(classes.get(number, ())), known.get('gameClass'))
            ship = {**listed[number], 'addedAt': known.get('addedAt', today), 'removed': False, 'replacedBy': None,
                    'gameClass': name,
                    'loaners': choose_loaners(loaners.get(number, {}), name, known.get('loaners', []))}
        ships.append({key: ship[key] for key in KEYS})
    return ships


def render(updated_at, ships):
    """The file as text: one ship per line."""
    lines = ',\n'.join('  ' + json.dumps(ship, ensure_ascii=False) for ship in ships)
    return '{"formatVersion": %d,\n "updatedAt": %s,\n "ships": [\n%s\n ]}\n' % (
        FORMAT_VERSION, json.dumps(updated_at), lines)


def check_technical(ship):
    """The technical fields and loaners of one ship of the file."""
    def text_or_none(value):
        return value is None or value == word(value)

    number = ship['id']
    good = all(text_or_none(ship[key]) for key in ('type', 'role', 'size'))
    good = good and all(ship[key] is None or (type(ship[key]) is int and ship[key] > 0)
                        for key in ('crewMin', 'crewMax'))
    good = good and all(ship[key] is None or (type(ship[key]) in (int, float) and ship[key] == amount(ship[key]))
                        for key in ('cargoScu', 'scmSpeed'))
    good = good and ship['scmSpeed'] != 0 and isinstance(ship['components'], list)
    for part in ship['components'] if good else ():
        good = good and isinstance(part, dict) and tuple(part) == COMPONENT_KEYS \
            and part['kind'] in KINDS.values() and text_or_none(part['size']) and text_or_none(part['name']) \
            and type(part['count']) is int and part['count'] > 0
    lent = ship['loaners']
    good = good and isinstance(lent, list) and all(type(n) is int and n > 0 for n in lent) \
        and lent == sorted(set(lent))
    if not good:
        raise Invalid('ship %d: bad technical value or loaner' % number)


def check(text):
    """The parsed file; raises Invalid if it breaks its own format."""
    try:
        document = json.loads(text)
    except ValueError as error:
        raise Invalid('not JSON: %s' % error) from None
    if not isinstance(document, dict) or list(document) != ['formatVersion', 'updatedAt', 'ships']:
        raise Invalid('wrong top-level fields')
    if document['formatVersion'] != FORMAT_VERSION:
        raise Invalid('wrong formatVersion')
    if not isinstance(document['updatedAt'], str) or \
            not re.match(r'^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$', document['updatedAt']):
        raise Invalid('updatedAt is not a UTC time')
    ships = document['ships']
    if not isinstance(ships, list) or not ships:
        raise Invalid('no ships')
    last = 0
    for ship in ships:
        if not isinstance(ship, dict) or tuple(ship) != KEYS:
            raise Invalid('wrong fields after number %d' % last)
        number = ship['id']
        if type(number) is not int or number <= last:
            raise Invalid('numbers not ascending and unique at %r' % (number,))
        last = number
        for field in ('name', 'manufacturer', 'manufacturerCode'):
            if clean(ship[field], field, number) != ship[field]:
                raise Invalid('ship %d: stray spaces in %s' % (number, field))
        name = ship['gameClass']
        if name is not None and not (isinstance(name, str) and CLASS_NAME.match(name)):
            raise Invalid('ship %d: bad gameClass' % number)
        check_technical(ship)
        if ship['status'] not in STATUSES or type(ship['removed']) is not bool:
            raise Invalid('ship %d: bad status or removed' % number)
        try:
            datetime.date.fromisoformat(ship['addedAt'])
        except (TypeError, ValueError):
            raise Invalid('ship %d: bad addedAt' % number) from None
    # `replacedBy` leads from a removed number straight to one that is not replaced itself.
    targets = {ship['id'] for ship in ships if ship['replacedBy'] is None}
    for ship in ships:
        target = ship['replacedBy']
        if target is not None and not (type(target) is int and ship['removed'] and target in targets):
            raise Invalid('ship %d: bad replacedBy' % ship['id'])
    if text.replace('\r\n', '\n') != render(document['updatedAt'], ships):
        raise Invalid('not written one ship per line')
    return document


def write_atomic(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    handle, temporary = tempfile.mkstemp(dir=path.parent, prefix='.' + path.name, suffix='.tmp')
    try:
        with os.fdopen(handle, 'wb') as file:
            file.write(text.encode('utf-8'))
        os.chmod(temporary, 0o644)
        os.replace(temporary, path)
    finally:
        if os.path.exists(temporary):
            os.unlink(temporary)


def message(old, new):
    """The commit message for a change; names the new ships."""
    before = {ship['id']: ship for ship in old}
    added = [s['name'] for s in new if s['id'] not in before]
    gone = [s['name'] for s in new if s['removed'] and s['id'] in before and not before[s['id']]['removed']]
    changed = sum(1 for s in new if s['id'] in before and s != before[s['id']])
    if added:
        title = 'Ship list: add %s' % (', '.join(added) if len(added) <= 3 else '%d ships' % len(added))
    else:
        title = 'Ship list: update %d %s' % (changed, 'ship' if changed == 1 else 'ships')
    body = ['New: ' + ', '.join(added)] if added else []
    if gone:
        body.append('No longer listed: ' + ', '.join(gone))
    if changed > len(gone):
        body.append('Changed: %d' % (changed - len(gone)))
    text = title + '\n\n' + '\n'.join(body) + '\n'
    # Names come from outside: an @ would notify an account of that name.
    return text.replace('@', '')


def update(path, get=http_get, sleep=time.sleep, now=None, message_file=None):
    """Brings the file up to date. True if it was written."""
    now = now or datetime.datetime.now(datetime.timezone.utc)
    old = check(path.read_text(encoding='utf-8'))['ships'] if path.exists() else []
    listed = parse_matrix(fetch_json(MATRIX_URL, get, sleep))
    try:
        classes, loaners = fetch_wiki(get, sleep)
    except Invalid as error:
        print('::warning::The wiki could not be read, class names and loaners stay as they are: %s' % error)
        classes, loaners = {}, {}
    ships = merge(old, listed, classes, loaners, now.strftime('%Y-%m-%d'))
    if ships == old:
        print('Unchanged: %d ships.' % len(ships))
        return False
    text = render(now.strftime('%Y-%m-%dT%H:%M:%SZ'), ships)
    check(text)
    write_atomic(path, text)
    if message_file:
        Path(message_file).write_text(message(old, ships), encoding='utf-8', newline='\n')
    print('Written: %d ships, %d without gameClass.' % (len(ships), sum(1 for s in ships if not s['gameClass'])))
    return True


# ---------------------------------------------------------------------------------------------- self-test

def selftest():
    """Every rule once, each with the counter-case that shows the check can tell the two apart."""
    failures, count = [], [0]

    def expect(condition, what):
        count[0] += 1
        if not condition:
            failures.append(what)

    def row(number, name=None, status='flight-ready'):
        return {'id': number, 'name': name or 'Ship %d' % number, 'production_status': status,
                'manufacturer': {'name': 'Maker', 'code': 'MKR'}}

    def matrix(rows):
        return {'success': 1, 'data': rows}

    def part(mounts, size, name, quantity: 'str | None' = '1'):
        return {'mounts': mounts, 'size': size, 'name': name, 'quantity': quantity}

    def wiki(pairs, following=None):
        return {'data': [{'id': i, 'class_name': c} for i, c in pairs], 'links': {'next': following}}

    def fleet(*vehicles):
        """A wiki page with loaners: (number or None, identifier, class, identifiers of the loaners)."""
        return {'data': [{'id': i, 'uuid': u, 'class_name': c, 'loaner': None if lent is None else
                          [{'uuid': x} for x in lent]} for i, u, c, lent in vehicles], 'links': {'next': None}}

    def server(matrix_answer, wiki_answers, calls=None):
        """A stand-in for http_get; an exception as an answer is raised."""

        def get(url):
            if calls is not None:
                calls.append(url)
            answer = matrix_answer if url == MATRIX_URL else wiki_answers.get(url, OSError('404'))
            if isinstance(answer, BaseException):
                raise answer
            return answer if isinstance(answer, bytes) else json.dumps(answer).encode('utf-8')

        return get

    def day(number):
        return datetime.datetime(2030, 1, number, 3, 0, 0, tzinfo=datetime.timezone.utc)

    with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()) as output:
        path = Path(folder) / 'daten' / 'schiffe.json'
        note = Path(folder) / 'message.txt'

        def run(rows, pairs=((1, 'MKR_One'),), when=1, wiki_answers=None, answer=None):
            get = server(matrix(rows) if answer is None else answer,
                         wiki_answers if wiki_answers is not None else {WIKI_URL: wiki(pairs)})
            return update(path, get=get, sleep=lambda _: None, now=day(when), message_file=note)

        def ship(number):
            return next(s for s in json.loads(path.read_text(encoding='utf-8'))['ships'] if s['id'] == number)

        def rejected(**arguments):
            """True if the run fails and leaves the file as it was."""
            before = path.read_bytes()
            try:
                run(**arguments)
            except Invalid:
                return path.read_bytes() == before
            return False

        ten = [row(n) for n in range(1, 11)]

        # A first list, a second run without and with a change.
        expect(run(ten[::-1]), 'first run writes')
        first = path.read_bytes()
        document = check(first.decode('utf-8'))
        expect([s['id'] for s in document['ships']] == list(range(1, 11)), 'sorted by number')
        expect(sum(1 for line in first.decode('utf-8').splitlines() if '"id"' in line) == 10, 'one ship per line')
        expect(ship(1)['gameClass'] == 'MKR_One' and ship(2)['gameClass'] is None, 'unknown class stays null')
        note.unlink()
        expect(not run(ten, when=2) and path.read_bytes() == first and not note.exists(),
               'a second run changes nothing')
        expect(run(ten[:2] + [row(3, 'Renamed')] + ten[3:], when=2), 'a change is written')
        expect(json.loads(path.read_text(encoding='utf-8'))['updatedAt'] == '2030-01-02T03:00:00Z',
               'updatedAt is new after a change')
        expect(ship(3)['addedAt'] == '2030-01-01', 'addedAt survives a change')

        # A new ship.
        run(ten + [row(11, 'New @one')], when=3)
        expect(ship(11)['addedAt'] == '2030-01-03', 'a new ship gets today')
        expect(note.read_text(encoding='utf-8').startswith('Ship list: add New one\n'),
               'the commit message names the new ship, without @')

        # Vanishing and coming back.
        all_rows = ten + [row(11, 'New @one')]
        run(all_rows[1:], when=4)
        expect(ship(1)['removed'] is True and ship(1)['gameClass'] == 'MKR_One', 'a vanished ship stays, marked')
        expect('No longer listed: Ship 1' in note.read_text(encoding='utf-8'), 'the message names it')
        run(all_rows, when=5)
        expect(ship(1)['removed'] is False and ship(1)['addedAt'] == '2030-01-01', 'it comes back with its date')
        expect(rejected(rows=all_rows[6:]), 'six vanishing ships are refused')
        run(all_rows[5:], when=6)
        expect(sum(s['removed'] for s in json.loads(path.read_text(encoding='utf-8'))['ships']) == 5,
               'five vanishing ships pass')
        run(all_rows, when=7)

        # Invalid answers.
        def broken(**change):
            rows = [dict(r) for r in all_rows]
            rows[1].update(change)
            return rows

        def without(key):
            rows = [dict(r) for r in all_rows]
            del rows[1][key]
            return rows

        for name, arguments in {
            'not JSON': {'rows': [], 'answer': b'<html>'},
            'no success': {'rows': [], 'answer': {'success': 0, 'data': all_rows}},
            'no ships': {'rows': []},
            'network down': {'rows': [], 'answer': OSError('down')},
            'number missing': {'rows': without('id')},
            'number as text': {'rows': broken(id='2')},
            'number twice': {'rows': all_rows + [row(2)]},
            'name missing': {'rows': without('name')},
            'name empty': {'rows': broken(name='  ')},
            'manufacturer missing': {'rows': without('manufacturer')},
            'manufacturer code missing': {'rows': broken(manufacturer={'name': 'Maker'})},
            'status missing': {'rows': without('production_status')},
            'status unknown': {'rows': broken(production_status='maybe')},
        }.items():
            expect(rejected(**arguments), 'refused: ' + name)
        expect(run(broken(name='Fine'), when=8), 'the same rows with one valid change pass')
        try:
            parse_matrix(matrix(broken(production_status='maybe')))
            expect(False, 'the answer itself is refused for an unknown status')
        except Invalid:
            expect(True, 'unknown status')

        # Class names.
        rows = all_rows
        expect(run(rows, pairs=((2, 'MKR_Two'), (2, 'MKR_Two_Gold'), (3, 'MKR_A'), (3, 'MKR_B'),
                                (4, 'MKR_Four_X'), (99, 'AEGS_Wrong'), (177, 'X'), (5, 'bad name')), when=9),
               'class names are written')
        expect(ship(2)['gameClass'] == 'MKR_Two', 'the base class wins over its variants')
        expect(ship(3)['gameClass'] is None, 'two unrelated candidates: nothing is guessed')
        expect(ship(5)['gameClass'] is None, 'a class with spaces is ignored')
        expect(ship(1)['gameClass'] == 'MKR_One', 'a known class is never replaced by null')
        run(rows, pairs=((2, 'MKR_Two_Gold'), (2, 'MKR_Two'), (4, 'MKR_Four')), when=10)
        expect(ship(2)['gameClass'] == 'MKR_Two', 'a known class that is still listed stays')
        expect(ship(4)['gameClass'] == 'MKR_Four', 'a class renamed in the wiki is taken over')
        expect(choose_class(46, ['RSI_Taurus', 'RSI_Taurus_Gold'], 'RSI_Taurus_Gold') == 'RSI_Taurus_Gold',
               'a known class that is still listed wins over the base')
        expect(choose_class(46, ['RSI_Taurus', 'RSI_Taurus_GS'], 'RSI_Taurus')== 'RSI_Taurus_GS',
               'a _GS twin wins over the plain class, a known one too')
        expect(choose_class(46, ['RSI_Taurus', 'RSI_Taurus_Gold'], None) == 'RSI_Taurus',
               'another ending is a variant, not a twin')
        expect(choose_class(261,['ANVL_Lightning_F8', 'ANVL_Lightning_F8C'], None) == 'ANVL_Lightning_F8C',
               'the exception settles the F8C')
        expect(choose_class(262, ['ANVL_Lightning_F8', 'ANVL_Lightning_F8C'], None) is None,
               'without an exception the same candidates stay unsettled')

        # The wiki down, or only partly there.
        for name, answers in {
            'down': {},
            'second page missing': {WIKI_URL: wiki([(4, 'MKR_Wrong')], WIKI_HOST + 'two')},
            'next page elsewhere': {WIKI_URL: wiki([(4, 'MKR_Wrong')], 'https://example.com/'),
                                    'https://example.com/': wiki([(5, 'MKR_Elsewhere')])},
            'not JSON': {WIKI_URL: b'<html>'},
            'other shape': {WIKI_URL: {'data': 5}},
        }.items():
            expect(run(rows + [row(20 + len(name), name)], wiki_answers=answers, when=11),
                   'wiki %s: the rest still runs' % name)
            expect(ship(4)['gameClass'] == 'MKR_Four', 'wiki %s: classes stay' % name)
            run(rows, wiki_answers=answers, when=11)
        run(rows, wiki_answers={WIKI_URL: wiki([(4, 'MKR_Next')], WIKI_HOST + 'two'),
                                WIKI_HOST + 'two': wiki([(5, 'MKR_Five')])}, when=12)
        expect((ship(4)['gameClass'], ship(5)['gameClass']) == ('MKR_Next', 'MKR_Five'), 'all pages are read')
        expect('::warning::' in output.getvalue(), 'an unread wiki is reported')

        # Attempts and request.
        calls = []
        with contextlib.suppress(Invalid):
            update(path, get=server(OSError('down'), {}, calls), sleep=lambda _: None, now=day(13))
        expect(len(calls) == 3, 'three attempts, no more')
        flaky = [OSError('once'), matrix(rows)]

        def twice(_):
            answer = flaky.pop(0)
            if isinstance(answer, BaseException):
                raise answer
            return json.dumps(answer).encode('utf-8')

        expect(fetch_json(MATRIX_URL, twice, lambda _: None)['success'] == 1, 'a second attempt succeeds')
        expect(USER_AGENT == 'VerseKit-Schiffsliste' and '@' not in USER_AGENT and 'http' not in USER_AGENT,
               'the user agent carries no contact data')

        # Technical values: as RSI writes them for a ship with two entries of the same gun mount.
        compiled = {
            'RSIPropulsion': {'quantum_drives': [part(1, '1', 'Expedition')], 'jump_modules': [part(1, '1', 'Jump')]},
            'RSIModular': {'power_plants': [part('1', '1', 'PowerBolt')], 'coolers': [part(2, '1', 'ArcticStorm')],
                           'shield_generators': [part(2, '1', 'WEB')]},
            'RSIWeapon': {'weapons': [part(1, '3', 'Gimbal'), part(2, '3', 'Gimbal')],
                          'missiles': [part(2, '2', 'MSD-212 Missile Rack ')], 'turrets': [part(1, '3', 'Turret')]},
        }
        rich = dict(row(1), type='exploration', focus='Luxury Touring', size='small', min_crew='1', max_crew=1,
                    cargocapacity='8', scm_speed='258', compiled=compiled)
        ship_one = parse_matrix(matrix([rich]))[1]
        expect([ship_one[k] for k in TECHNICAL[:-1]] == ['Exploration', 'Luxury Touring', 'Small', 1, 1, 8, 258],
               'the values of a ship, numbers as numbers')
        expect([(c['kind'], c['count'], c['size'], c['name']) for c in ship_one['components']] == [
            ('quantumDrive', 1, '1', 'Expedition'), ('powerPlant', 1, '1', 'PowerBolt'),
            ('cooler', 2, '1', 'ArcticStorm'), ('shield', 2, '1', 'WEB'), ('weaponMount', 3, '3', 'Gimbal'),
            ('missileRack', 2, '2', 'MSD-212 Missile Rack')],
            'listed kinds only, entries of the same size and name added up')
        guns = parse_components({'a': {'weapons': [part(2, '4', 'S4 Weapon', '2')],
                                       'missiles': [part(4, '3', 'S2 Missiles', '2')]}})
        expect([c['count'] for c in guns] == [4, 4], 'guns count per mount, missiles do not count the rack')
        unknown = parse_components({'a': {'weapons': [part(1, '-', 'TBD'), part(1, '', 'Named', None),
                                                      part('x', '1', 'No count'), part(1, 'TBD', 'TBD Gun')],
                                          'coolers': [part(1, 'S', '')], 'radar': [part(1, '1', 'Radar')]}})
        expect([(c['kind'], c['size'], c['name'], c['count']) for c in unknown]
               == [('cooler', 'S', None, 1), ('weaponMount', None, 'Named', 1)],
               'what says nothing is null or left out')
        bare = parse_matrix(matrix([dict(row(1), size=None, scm_speed='0', cargocapacity='0', min_crew=0,
                                         focus=' ', compiled={'a': 5})]))[1]
        expect([bare[k] for k in TECHNICAL] == [None, None, None, None, None, 0, None, []],
               'unknown values are null or empty, no cargo stays 0')
        expect(amount('3.4') == 3.4 and amount('lots') is None and amount(True) is None, 'numbers')

        # A changed value is a change; losing values on many ships at once is refused.
        full = [dict(rich, id=n, name='Ship %d' % n) for n in range(1, 13)]
        path.unlink()
        run(full, when=1)
        note.unlink()
        run([dict(full[0], cargocapacity='9')] + full[1:], when=2)
        expect(ship(1)['cargoScu'] == 9 and note.read_text(encoding='utf-8').startswith('Ship list: update 1 ship\n'),
               'a changed value is written and counted')
        stripped = [dict(r, compiled={}) for r in full]
        expect(rejected(rows=stripped[:11] + full[11:]), 'eleven ships losing their components are refused')
        expect(run(stripped[:10] + full[10:], when=3), 'ten pass')
        expect(ship(1)['components'] == [] and ship(12)['components'], 'and follow RSI')

        # Loaners.
        lent = fleet((1, 'a', 'MKR_One', ['c', 'b']), (2, 'b', 'MKR_Two', []), (3, 'c', 'MKR_Three', ['b']),
                     (None, 'd', 'MKR_Skin', []), (4, 'e', 'MKR_Four', ['b', 'd']), (5, 'f', 'MKR_Five', ['nobody']),
                     (6, 'g', 'MKR_Six', ['b']), (6, 'h', 'MKR_Six_Gold', ['c']), (7, 'i', 'MKR_A', ['b']),
                     (7, 'j', 'MKR_B', ['c']))
        path.unlink()
        run(full, wiki_answers={WIKI_URL: lent}, when=4)
        expect((ship(1)['loaners'], ship(2)['loaners'], ship(8)['loaners']) == ([2, 3], [], []),
               'loaners as sorted numbers')
        expect(ship(4)['loaners'] == [] and ship(5)['loaners'] == [], 'a loaner without a number: not guessed')
        expect(ship(6)['loaners'] == [2], 'the own class decides between variants')
        expect(ship(7)['loaners'] == [], 'variants that disagree and no class: not guessed')
        before = path.read_bytes()
        expect(not run(full, wiki_answers={}, when=5) and path.read_bytes() == before, 'wiki down: loaners stay')
        run(full, wiki_answers={WIKI_URL: fleet((1, 'a', 'MKR_One', None))}, when=5)
        expect(ship(1)['loaners'] == [2, 3], 'an unreadable loaner field keeps the known value')
        run(full, wiki_answers={WIKI_URL: fleet((1, 'a', 'MKR_One', []))}, when=5)
        expect(ship(1)['loaners'] == [], 'an empty list from the wiki is taken')

        document = check(path.read_text(encoding='utf-8'))
        ships = document['ships']
        for name, change in {
            'crew as text': {'crewMin': '1'}, 'speed zero': {'scmSpeed': 0}, 'loaner as text': {'loaners': ['2']},
            'unknown kind': {'components': [{'kind': 'radar', 'size': '1', 'name': 'x', 'count': 1}]},
            'count zero': {'components': [{'kind': 'cooler', 'size': '1', 'name': 'x', 'count': 0}]},
        }.items():
            try:
                check(render(document['updatedAt'], [dict(ships[0], **change)] + ships[1:]))
                expect(False, 'file check refuses: ' + name)
            except Invalid:
                expect(True, name)
        path.unlink()
        run(rows, when=12)

        # A failing replacement leaves the old file and no temporary one.
        before, replace = path.read_bytes(), os.replace

        def fail(*_):
            raise OSError('disk')

        os.replace = fail
        try:
            with contextlib.suppress(OSError):
                run(rows + [row(40)], when=14)
        finally:
            os.replace = replace
        expect(path.read_bytes() == before and [p.name for p in path.parent.iterdir()] == ['schiffe.json'],
               'a failed write changes nothing and leaves no temporary file')

        # The file check, and a damaged file is never overwritten.
        good = path.read_text(encoding='utf-8')
        document = check(good)
        ships = document['ships']
        expect(check(good.replace('\n', '\r\n'))['ships'] == ships, 'Windows line ends are accepted')
        for name, text in {
            'unsorted': render(document['updatedAt'], ships[::-1]),
            'number twice': render(document['updatedAt'], ships[:1] + ships),
            'two ships on one line': good.replace('},\n  {', '}, {', 1),
            'field missing': render(document['updatedAt'],
                                    [{k: v for k, v in ships[0].items() if k != 'removed'}] + ships[1:]),
            'no ships': render(document['updatedAt'], []),
            'bad date': render(document['updatedAt'], [dict(ships[0], addedAt='yesterday')] + ships[1:]),
            'replacedBy on a listed ship': render(document['updatedAt'], [dict(ships[0], replacedBy=2)] + ships[1:]),
            'replacedBy unknown': render(document['updatedAt'],
                                         [dict(ships[0], removed=True, replacedBy=9999)] + ships[1:]),
            'bad updatedAt': render('2030', ships),
            'cut off': good[:50],
        }.items():
            try:
                check(text)
                expect(False, 'file check refuses: ' + name)
            except Invalid:
                expect(True, name)
        path.write_text(good[:50], encoding='utf-8')
        expect(rejected(rows=rows, when=15), 'a damaged file is not overwritten')

    for failure in failures:
        print('FAILED:', failure)
    print('Self-test: %d checks, %d failed.' % (count[0], len(failures)))
    return 1 if failures else 0


def main(arguments):
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding='utf-8')  # type: ignore[union-attr]
    try:
        if arguments == ['--selbsttest']:
            return selftest()
        if arguments == ['--pruefen']:
            document = check(TARGET.read_text(encoding='utf-8'))
            print('%s: fine, %d ships.' % (TARGET.name, len(document['ships'])))
            return 0
        if not arguments:
            update(TARGET)
            return 0
        if len(arguments) == 2 and arguments[0] == '--nachricht':
            update(TARGET, message_file=arguments[1])
            return 0
        print(__doc__)
        return 2
    except (Invalid, OSError) as error:
        print('::error::%s' % error)
        return 1


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
