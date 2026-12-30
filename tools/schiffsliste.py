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

Sources: the ship matrix of robertsspaceindustries.com (number, name, manufacturer, status; no pictures, no
descriptions) and api.star-citizen.wiki (the class name of the ship in the game).

Rules:
- a ship is never deleted: one that RSI no longer lists stays with `"removed": true` and comes back when it
  reappears; `addedAt` never changes;
- a known `gameClass` is never replaced by null, and an unknown one is never guessed;
- if the wiki cannot be read completely, the rest still runs and the class names stay as they are;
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
FORMAT_VERSION = 1
STATUSES = ('flight-ready', 'in-concept')
KEYS = ('id', 'name', 'manufacturer', 'manufacturerCode', 'gameClass', 'status', 'addedAt', 'removed')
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
        }
    return ships


def fetch_wiki(get, sleep):
    """Class names by ship number. Raises Invalid unless every page arrived: half a list could pick a variant."""
    classes, url, seen = {}, WIKI_URL, set()
    while url:
        if url in seen or len(seen) >= MAX_WIKI_PAGES or not url.startswith(WIKI_HOST):
            raise Invalid('wiki: unexpected next page %s' % url)
        seen.add(url)
        page = fetch_json(url, get, sleep)
        try:
            for vehicle in page['data']:
                number, name = vehicle.get('id'), vehicle.get('class_name')
                if type(number) is int and isinstance(name, str) and CLASS_NAME.match(name):
                    classes.setdefault(number, set()).add(name)
            url = page['links']['next']
        except (KeyError, TypeError, AttributeError):
            raise Invalid('wiki: unexpected answer') from None
    if not classes:
        raise Invalid('wiki: no class names')
    return classes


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

def merge(old, listed, classes, today):
    """The new list from the old one, the ships RSI lists now and the wiki's class names."""
    before = {ship['id']: ship for ship in old}
    vanishing = [s for s in old if not s['removed'] and s['id'] not in listed]
    if len(vanishing) > MAX_VANISHING:
        raise Invalid('%d ships would disappear at once (at most %d): %s'
                      % (len(vanishing), MAX_VANISHING, ', '.join(s['name'] for s in vanishing)))
    ships = []
    for number in sorted(set(before) | set(listed)):
        known = before.get(number, {})
        if number not in listed:
            ship = {**known, 'removed': True}
        else:
            ship = {**listed[number], 'addedAt': known.get('addedAt', today), 'removed': False,
                    'gameClass': choose_class(number, sorted(classes.get(number, ())), known.get('gameClass'))}
        ships.append({key: ship[key] for key in KEYS})
    return ships


def render(updated_at, ships):
    """The file as text: one ship per line."""
    lines = ',\n'.join('  ' + json.dumps(ship, ensure_ascii=False) for ship in ships)
    return '{"formatVersion": %d,\n "updatedAt": %s,\n "ships": [\n%s\n ]}\n' % (
        FORMAT_VERSION, json.dumps(updated_at), lines)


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
        if ship['status'] not in STATUSES or type(ship['removed']) is not bool:
            raise Invalid('ship %d: bad status or removed' % number)
        try:
            datetime.date.fromisoformat(ship['addedAt'])
        except (TypeError, ValueError):
            raise Invalid('ship %d: bad addedAt' % number) from None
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
        classes = fetch_wiki(get, sleep)
    except Invalid as error:
        print('::warning::The wiki could not be read, class names stay as they are: %s' % error)
        classes = {}
    ships = merge(old, listed, classes, now.strftime('%Y-%m-%d'))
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

    def wiki(pairs, following=None):
        return {'data': [{'id': i, 'class_name': c} for i, c in pairs], 'links': {'next': following}}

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
