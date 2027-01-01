// SPDX-License-Identifier: GPL-3.0-only
//
// Die Seite selbst: Das echte Skript aus dashboard.js läuft gegen ein
// Minimal-DOM mit erfundenen Zahlen. Geprüft wird, dass jede Seite der Leiste
// ihre Karten zeigt und dass jeder der 84 Punkte der Bestandsaufnahme
// (PRUEFLISTE.md) seinen Platz hat.

import test from 'node:test';
import assert from 'node:assert/strict';
import vm from 'node:vm';
import { readFileSync } from 'node:fs';
import { dashboardHtml } from './dashboard.js';
import { sortRows, dayBefore, comebackFirstWeek } from './erfolg.js';
import { PAGES, TILES } from './pages.js';

const HTML = dashboardHtml('abc');
const SKRIPT = HTML.split('<script nonce="abc">')[1].split('</script>')[0];

// ---------------------------------------------------------------- Minimal-DOM

function minimalDom() {
  const doc = { activeElement: null };
  class Node {
    constructor(tag) { this.tag = tag; this.attrs = {}; this.kids = []; this.events = {}; this.style = {}; this.dataset = {};
      this.hidden = false; this.value = ''; this.text = ''; this.clientWidth = 800; }
    appendChild(c) { this.kids.push(c); return c; }
    get firstChild() { return this.kids[0]; }
    set textContent(v) { this.text = String(v); this.kids = []; }
    get textContent() { return this.text + this.kids.map((k) => k.textContent).join(''); }
    setAttribute(k, v) { this.attrs[k] = String(v); }
    getAttribute(k) { return k in this.attrs ? this.attrs[k] : null; }
    removeAttribute(k) { delete this.attrs[k]; }
    set title(v) { this.attrs.title = v; }
    get title() { return this.attrs.title || ''; }
    addEventListener(type, fn) { (this.events[type] = this.events[type] || []).push(fn); }
    fire(type, ev = {}) { for (const f of this.events[type] || []) f({ target: this, preventDefault() {}, ...ev }); }
    click() { this.fire('click'); }
    focus() { doc.activeElement = this; }
    getBoundingClientRect() { return { left: 0, width: 800 }; }
    *all() { yield this; for (const k of this.kids) yield* k.all(); }
  }
  const byId = {};
  for (const id of ['daten', 'leiste', 'zeitraum-text', 'stand', 'f-system', 'f-version', 'neu', 'neu-text', 'eigen', 'von', 'bis', 'eigen-los']) {
    assert.ok(HTML.includes('id="' + id + '"'), 'Element fehlt in der Hülle: ' + id);
    byId[id] = new Node('div');
  }
  byId.eigen.hidden = true;
  const ranges = ['7', '30', '90', 'eigen'].map((t) => { const n = new Node('button'); n.dataset.tage = t; return n; });
  Object.assign(doc, {
    createElement: (t) => new Node(t),
    createElementNS: (_, t) => new Node(t),
    createTextNode: (t) => { const n = new Node('#text'); n.text = String(t); return n; },
    getElementById: (id) => byId[id] || [...byId.daten.all()].find((n) => n.attrs.id === id) || null,
    querySelectorAll: (q) => (q === '#zeitraum button' ? ranges : []),
    addEventListener() {},
  });
  return { doc, byId, ranges };
}

// ---------------------------------------------------------------- Zahlen

const HEUTE = new Date().toISOString().slice(0, 10);
const vor = (n) => dayBefore(HEUTE, n);
const tage = (n) => Array.from({ length: n }, (_, i) => vor(n - 1 - i));

// 70 Tage Meldungen, genug Funktionen, Seiten und Versionen, dass jede Liste
// mehr als fünf Zeilen hat.
function zahlen() {
  const d = { tage: [], tage_summe: [], merkmale: [], alter: [], kurzlinks: [], kanaele: [], besuche: [], funktionen_nutzer: [],
    meldungen_gruppe: [], meldungen_pause: [], rueckkehr: [], seiten: [], seiten_wege: [], seiten_klicks: [], seiten_fehlgriffe: [],
    seiten_handlungen: [], ereignisse: [], fenster: [], einrichtung: [], verlauf: [], bestand: [], downloads: [], aktive: [],
    github: { schluessel: true, tage: [], herkunft: [], zuletzt: HEUTE, fehler: null } };
  const versionen = [['v5.10.0', 3], ['v5.9.0', 8], ['v5.8.1', 15], ['v5.8.0', 18], ['v5.7.0', 25], ['v5.6.0', 33], ['v4.9.0', 90]];
  for (const [tag, alt] of versionen) d.downloads.push({ tag, am: vor(alt), windows: 100 + alt, linux: 10, vorab: false });
  d.bestand.push({ version: 'v5.5.0', windows: 40, linux: 4, gesamt: 44, veroeffentlicht: vor(40), zuletzt: vor(30), vorab: 0 });
  d.rueckkehr_ab = vor(50);
  d.downloads_stand = Date.now();
  d.downloads_alt = false;
  let je = 1000;
  tage(70).forEach((tag, i) => {
    const alt = 69 - i;
    const version = (versionen.find(([, a]) => alt < a) || versionen[6])[0].slice(1);
    d.tage.push({ tag, system: 'windows', version, land: 'DE', n: 40 + i }, { tag, system: 'linux', version: '5.8.0', land: 'AT', n: 20 });
    for (const land of ['CH', 'US', 'GB', 'FR', 'XX', 'T1']) d.tage.push({ tag, system: 'windows', version, land, n: 1 });
    d.tage_summe.push({ tag, n: 51 + i });
    for (const [merkmal, wert, n] of [['ui', 'de', 30], ['ui', 'en', 20], ['game', 'en', 35], ['game', 'de', 10], ['tr', 'dymerz_de', 12], ['tr', 'original', 8],
      ['mod', 'basetool', 9], ['mod', 'handel', 7], ['rc', 'ja', 2], ['autostart', 'ja', 11], ['update', 'ja', 30], ['overlay', 'immer', 6],
      ['ansicht', 'karten', 25], ['kachel_aus', 'spiel', 3],
      ['sd_verbunden', 'ja', 12], ['sd_verbunden', 'nein', 18], ['tp_verbunden', 'ja', 3], ['tp_verbunden', 'nein', 27],
      ['sd_version', '5.11.0.100', 8], ['sd_version', '5.10.0.90', 4]]) d.merkmale.push({ tag, merkmal, wert, n });
    d.alter.push({ tag, tage: 0, n: 6 }, { tag, tage: 1, n: 3 }, { tag, tage: 7, n: 2 }, { tag, tage: 30, n: 1 });
    d.rueckkehr.push({ start: tag, fenster: 'w1', n: 3 }, { start: tag, fenster: 'w1a', n: 4 }, { start: tag, fenster: 'w2', n: 2 }, { start: tag, fenster: 'w2a', n: 3 });
    d.kurzlinks.push({ tag, system: 'windows', land: 'DE', n: 5 }, { tag, system: 'linux', land: 'AT', n: 1 });
    for (const kanal of ['discord', 'kartell', 'signatur', 'uex', 'reddit', 'youtube']) d.kanaele.push({ tag, kanal, n: 1 });
    d.besuche.push({ tag, kanal: 'discord', n: 2 });
    for (const [funktion, n] of [['overlay', 25], ['bauplaene', 20], ['bergbau', 9], ['handel', 6], ['lager', 5], ['herstellung', 4]]) {
      d.funktionen_nutzer.push({ tag, funktion, gruppe: 'neu', n }, { tag, funktion, gruppe: 'treu', n: Math.ceil(n / 2) });
    }
    d.meldungen_gruppe.push({ tag, gruppe: 'neu', n: 40 }, { tag, gruppe: 'treu', n: 20 });
    d.meldungen_pause.push({ tag, pause: 1, n: 45 + i }, { tag, pause: -2, n: 2 });
    Object.keys(PAGES).slice(0, 9).forEach((seite, k) => {
      d.seiten.push({ tag, seite, n: 9 - k + 1 });
      d.seiten_wege.push({ tag, seite, weg: 'seitenleiste', n: 5 }, { tag, seite, weg: 'suche', n: 1 });
      d.seiten_klicks.push({ tag, seite, klicks: k % 3, n: 4 }, { tag, seite, klicks: 5, n: 1 });
    });
    ['liste', 'fortschritt', 'hangar', 'meinlager', 'bergbau', 'laeden'].forEach((von, k) => d.seiten_fehlgriffe.push({ tag, von, nach: 'uebersicht', n: 6 - k }));
    for (const handlung of ['lager_hand', 'lager_scan', 'lager_sync', 'suche_benutzt', 'suche_ohne_treffer']) d.seiten_handlungen.push({ tag, handlung, n: 2 });
    d.ereignisse.push({ tag, ereignis: 'overlay_gezeigt', n: 30 }, { tag, ereignis: 'signatur_gelesen', n: 7 });
    d.fenster.push({ tag, stufe: 'unter_1', n: 4 }, { tag, stufe: 'ueber_60', n: 5 });
    d.einrichtung.push({ tag, schritt: '_basis', n: 9 }, { tag, schritt: 'spielordner', n: 8 });
    je += 20;
    d.verlauf.push({ tag, je_gesehen: je });
    d.github.tage.push({ tag, aufrufe: 10 + (i % 7), personen: 4 });
  });
  for (const [art, name] of [['quelle', 'versekit.example'], ['quelle', 'reddit.com'], ['seite', '/Xharig/VerseKit']]) {
    d.github.herkunft.push({ tag: HEUTE, art, name, aufrufe: 30, personen: 12 });
  }
  return d;
}
const LEER = () => ({ ...Object.fromEntries(Object.keys(zahlen()).map((k) => [k, ['rueckkehr_ab', 'downloads_stand'].includes(k) ? null : k === 'downloads_alt' ? true : []])),
  github: { schluessel: false, tage: [], herkunft: [], zuletzt: null, fehler: null } });

// ---------------------------------------------------------------- Aufbau der Seite

const warte = () => new Promise((r) => setImmediate(r));

async function seite({ daten = zahlen(), hash = '', speicher = {}, antwort } = {}) {
  const { doc, byId, ranges } = minimalDom();
  const history = [hash];
  const win = { events: {}, scrollY: 0, scrollTo() {}, addEventListener(t, f) { (this.events[t] = this.events[t] || []).push(f); } };
  const location = {
    get hash() { return history.at(-1); },
    set hash(v) { history.push(v.startsWith('#') ? v : '#' + v); for (const f of win.events.hashchange || []) f(); },
    reloaded: 0,
    reload() { this.reloaded++; },
  };
  const intervals = [];
  const anfragen = [];
  const sandbox = {
    window: win, document: doc, location,
    history: { replaceState: (a, b, v) => { history[history.length - 1] = v; } },
    localStorage: { getItem: (k) => (k in speicher ? speicher[k] : null), setItem: (k, v) => { speicher[k] = String(v); } },
    fetch: async (url) => { anfragen.push(url); return antwort ? antwort() : { ok: true, status: 200, json: async () => daten }; },
    setInterval: (f, ms) => intervals.push(ms), setTimeout, clearTimeout,
  };
  vm.runInNewContext(SKRIPT, sandbox);
  await warte();
  await warte();
  const main = byId.daten;
  const finde = (pred) => [...main.all()].filter(pred);
  const knopf = (key) => finde((n) => n.attrs['data-key'] === key)[0];
  const nav = () => [...byId.leiste.all()].filter((n) => n.tag === 'button');
  const s = {
    doc, byId, ranges, win, location, history, intervals, anfragen, speicher, main, finde, knopf, nav,
    klick(key) { const b = knopf(key); assert.ok(b, 'Knopf fehlt: ' + key); b.click(); },
    zu(id) { const b = nav().find((n) => n.attrs['data-page'] === id); assert.ok(b, 'Seite fehlt in der Leiste: ' + id); b.click(); },
    zurueck() { history.pop(); for (const f of win.events.hashchange || []) f(); },
    karten: () => finde((n) => /^k-/.test(n.attrs.id || '')).map((n) => n.attrs.id.slice(2)),
    // Sichtbarer Text samt der Texte beim Überfahren.
    text: () => main.textContent + ' ' + finde((n) => n.attrs.title).map((n) => n.attrs.title).join(' | '),
    zeilen: (cls) => finde((n) => (n.attrs.class || '').split(' ').includes(cls || 'bar')),
  };
  return s;
}

// ---------------------------------------------------------------- Karten je Bereich

// Bewusst hier von Hand: Fällt in client.js eine Karte weg, wird der Test rot.
const AUFBAU = [
  ['start', ['start', 'start-active', 'start-downloads']],
  ['wachstum-nutzer', ['running']],
  ['wachstum-aktiv', ['active', 'counted']],
  ['wachstum-bleiben', ['staying']],
  ['wachstum-herkunft', ['origin', 'countries']],
  ['wachstum-github', ['github']],
  ['updates-annahme', ['updates']],
  ['updates-meldungen', ['reports']],
  ['updates-downloads', ['downloads']],
  ['nutzung-funktionen', ['features']],
  ['nutzung-sprache', ['who', 'languages']],
  ['nutzung-module', ['modules']],
  ['nutzung-plugins', ['plugins']],
  ['nutzung-seiten', ['pages']],
  ['nutzung-handlungen', ['actions']],
  ['probleme-huerden', ['stumbling']],
  ['probleme-klicks', ['clicks']],
  ['probleme-fehlgriffe', ['misses']],
  ['probleme-suche', ['search']],
  ['rohdaten', ['raw']],
];

test('die Leiste hat alle Seiten in der Reihenfolge, gruppiert, und markiert die gewählte', async () => {
  const s = await seite();
  assert.deepEqual(s.nav().map((n) => n.attrs['data-page']), AUFBAU.map((x) => x[0]));
  const gruppen = [...s.byId.leiste.all()].filter((n) => n.attrs.class === 'gruppen-name').map((n) => n.textContent);
  assert.deepEqual(gruppen, ['Wachstum', 'Updates', 'Nutzung', 'Probleme', 'Rohdaten']);
  s.zu('updates-annahme');
  assert.deepEqual(s.nav().filter((n) => n.attrs['aria-current'] === 'page').map((n) => n.attrs['data-page']), ['updates-annahme']);
});

for (const [name, daten] of [['mit Zahlen', zahlen], ['ohne jede Zahl', LEER]]) {
  test('jede Seite zeigt ihre Karten, ' + name, async () => {
    const s = await seite({ daten: daten() });
    for (const [id, karten] of AUFBAU) {
      s.zu(id);
      assert.deepEqual(s.karten(), karten, id);
      assert.ok(!/undefined|NaN|\[object/.test(s.text()), id + ': kaputter Wert in ' + s.text().match(/.{0,60}(undefined|NaN|\[object).{0,60}/)?.[0]);
      assert.ok(!s.byId.stand.textContent.startsWith('Laden fehlgeschlagen'), id);
    }
  });
}

test('gewählte Seite steht in der Adresse und wird gemerkt, die Zurück-Taste geht zurück', async () => {
  const speicher = {};
  const s = await seite({ speicher });
  assert.equal(s.location.hash, '#start');
  s.zu('wachstum-bleiben');
  s.zu('probleme-klicks');
  assert.deepEqual([s.location.hash, speicher.seite], ['#probleme-klicks', 'probleme-klicks']);
  s.zurueck();
  assert.deepEqual([s.karten(), speicher.seite], [['staying'], 'wachstum-bleiben']);
  assert.deepEqual((await seite({ speicher: { seite: 'updates-downloads' } })).karten(), ['downloads'], 'gemerkte Seite');
  assert.deepEqual((await seite({ hash: '#rohdaten', speicher: { seite: 'updates-downloads' } })).karten(), ['raw'], 'Adresse geht vor');
  assert.deepEqual((await seite({ hash: '#gibtsnicht' })).karten(), ['start', 'start-active', 'start-downloads']);
});

test('die Startkacheln springen in ihren Bereich', async () => {
  for (const [key, ziel] of [['wachsen', 'running'], ['updates', 'updates']]) {
    const s = await seite();
    s.klick('start:' + key);
    assert.deepEqual(s.karten(), [ziel], key);
    assert.equal(s.doc.activeElement.attrs.id, 'seiten-titel', 'Fokus auf der Überschrift');
  }
});

test('Startkacheln: so viele Spalten wie Kacheln, die Zahl kommt aus der Seite und nicht aus dem Stil', async () => {
  const s = await auf('start');
  const box = s.finde((n) => n.attrs.id === 'k-start')[0];
  const kacheln = box.kids.length;
  assert.ok(kacheln >= 2);
  assert.equal(box.style.cssText, '--k:' + kacheln, 'Spaltenzahl = Kachelzahl');
  assert.ok(/\.startkacheln\{[^}]*grid-template-columns:repeat\(var\(--k,/.test(HTML), 'der Stil liest die Zahl aus --k');
  assert.ok(!/\.startkacheln\{[^}]*repeat\(\d/.test(HTML), 'keine feste Spaltenzahl im Stil');
});

test('Auf einen Blick: zwei Fragen, dann die Kurve je Woche mit Zahlen, dann die neuesten Downloads mit Vergleich', async () => {
  const s = await auf('start');
  assert.deepEqual(s.finde((n) => n.attrs['data-key'] && n.attrs['data-key'].startsWith('start:')).map((n) => n.attrs['data-key']), ['start:wachsen', 'start:updates', 'start:plugins']);
  const text = s.text();
  assert.ok(!text.includes('Was wird genutzt?') && !text.includes('Wo hakt es?'), 'die beiden anderen Fragen entfallen');
  // Kurve: dieselbe Karte wie im Bereich, nur zuerst „je Woche“.
  assert.equal(s.knopf('tab:start-active:woche').attrs['aria-pressed'], 'true');
  assert.ok(s.finde((n) => n.attrs['aria-label'] === 'Aktive Nutzer je Woche, mit Markierungen der Versionen').length);
  hat(s, 'aktiv heute bisher', 'aktiv gestern', 'aktiv diese Woche', /bester Tag vom \d\d\.\d\d\. bis \d\d\.\d\d\./);
  s.klick('tab:start-active:tag');
  assert.ok(s.finde((n) => (n.attrs['aria-label'] || '').startsWith('Aktive Installationen je Tag')).length);
  // Im Bereich selbst bleibt „je Tag“ vorn.
  assert.equal((await auf('wachstum-aktiv')).knopf('tab:active:tag').attrs['aria-pressed'], 'true');
  // Downloads: die letzten 2 Versionen, darunter die stärkste ältere.
  const zeilen = (await auf('start')).finde((n) => n.attrs.class === 'liste versionen')[0].kids.map((z) => z.textContent);
  assert.equal(zeilen.length, 3, zeilen.join(' | '));
  assert.ok(zeilen[0].startsWith('v5.10.0') && zeilen[1].startsWith('v5.9.0'), zeilen.join(' | '));
  assert.ok(zeilen[2].startsWith('Vergleich, stärkste bisher: v4.9.0'), zeilen[2]);
  // Ist eine der beiden neuesten die stärkste, steht sie als Vergleich ein zweites Mal da.
  const daten = zahlen();
  daten.downloads.find((r) => r.tag === 'v5.9.0').windows = 999;
  const doppelt = (await auf('start', { daten })).finde((n) => n.attrs.class === 'liste versionen')[0].kids.map((z) => z.textContent);
  assert.ok(doppelt[2].startsWith('Vergleich, stärkste bisher: v5.9.0'), doppelt[2]);
  // Darunter die stärkste, die vor ihr erschienen ist.
  assert.equal(doppelt.length, 4, doppelt.join(' | '));
  assert.ok(doppelt[3].startsWith('Vergleich, stärkste davor: v4.9.0'), doppelt[3]);
});

test('Plugins: Kachel und Karte zeigen Anteil und Fassungen, ohne die Angabe steht „unbekannt“ statt „nein“', async () => {
  const s = await auf('start');
  const kachel = s.finde((n) => n.attrs['data-key'] === 'start:plugins')[0].textContent;
  // 12 von 30 Meldungen mit Angabe (Stream Deck), 3 von 30 (Touch Portal).
  assert.ok(kachel.includes('SD 40 %') && kachel.includes('TP 10 %'), kachel);
  const p = await auf('nutzung-plugins');
  const text = p.text();
  assert.ok(text.includes('Stream Deck verbunden') && text.includes('40 %'), text);
  assert.ok(text.includes('5.11.0') && text.includes('67 %') && text.includes('5.10.0') && text.includes('33 %'), text);
  assert.ok(!text.includes('5.11.0.100'), 'ohne die vierte Zahl: ' + text);
  // Zwei Baustände derselben Fassung zählen zusammen, die Anzahl der Meldungen steht daneben.
  const zwei = zahlen();
  for (const r of zwei.merkmale.filter((r) => r.wert === '5.11.0.100')) zwei.merkmale.push({ ...r, wert: '5.11.0.200', n: 4 });
  const summe = (w) => zwei.merkmale.filter((r) => r.merkmal === 'sd_version' && r.wert.startsWith(w)).reduce((x, r) => x + r.n, 0);
  const z = (await auf('nutzung-plugins', { daten: zwei })).text();
  assert.ok(z.includes('75 %') && z.includes('25 %') && !z.includes('5.11.0.200'), z);
  assert.ok(new RegExp('\\d · 75 %').test(z), 'Anzahl neben dem Anteil (höchstens ' + summe('5.11.0') + '): ' + z);
  assert.ok(text.includes('Ohne Angabe'), 'die Meldungen ohne das Feld stehen als unbekannt da');
  // Ohne jede Zahl: keine erfundene Null, ein ruhiger Hinweis.
  const leer = (await auf('nutzung-plugins', { daten: LEER() })).text();
  assert.ok(leer.includes('Noch keine Meldung mit der Angabe') && !/NaN|undefined/.test(leer), leer);
  // Alte Meldungen ohne das Feld zählen nicht als „nein“: der Anteil bleibt, wo nur die neuen mitzählen.
  const gemischt = zahlen();
  const letzter = vor(3);
  gemischt.merkmale = gemischt.merkmale.filter((r) => !/^(sd|tp)_/.test(r.merkmal) || r.tag === letzter);
  const g = (await auf('nutzung-plugins', { daten: gemischt })).text();
  assert.ok(g.includes('40 %'), 'weniger Tage mit Angabe ändern den Anteil nicht: ' + g);
});

test('die Sätze der Startkacheln sind sauber, auch bei „seit TT.MM.“ und wenigen Tagen', async () => {
  const jung = zahlen();
  jung.alter = jung.alter.filter((r) => r.tag >= vor(10));
  for (const daten of [zahlen(), jung, LEER()]) {
    const t = (await seite({ daten })).text();
    assert.ok(!/[.]{2}|nach 0 |nach \d+ Tage[^n]/.test(t), t.match(/.{0,40}([.]{2}|nach 0 |nach \d+ Tage[^n]).{0,20}/)?.[0]);
  }
  assert.match((await seite({ daten: jung })).text(), /Neue seit \d\d\.\d\d\./);
});

test('Listen zeigen zuerst fünf Zeilen, „Alle zeigen (N)“ und zurück, der Fokus bleibt auf dem Knopf', async () => {
  const s = await seite({ hash: '#probleme-fehlgriffe' });
  assert.equal(s.zeilen().length, 5);
  assert.equal(s.knopf('more:fehlgriffe').textContent, 'Alle zeigen (6)');
  s.knopf('more:fehlgriffe').focus();
  s.klick('more:fehlgriffe');
  assert.equal(s.zeilen().length, 6);
  assert.equal(s.doc.activeElement, s.knopf('more:fehlgriffe'));
  s.klick('more:fehlgriffe');
  assert.equal(s.zeilen().length, 5);
});

test('Neuladen der Zahlen behält Seite, Aufklapper und Suchtext', async () => {
  const s = await seite({ hash: '#rohdaten' });
  const q = () => s.knopf('roh:q');
  q().value = 'bauplan';
  q().fire('input');
  s.ranges[0].click();
  await warte();
  await warte();
  assert.equal(q().value, 'bauplan');
  assert.deepEqual(s.karten(), ['raw']);
  assert.match(s.anfragen.at(-1), /^\/daten\?tage=7$/);
});

test('Rohdaten: Suche filtert sofort, Spaltenkopf sortiert in beide Richtungen', async () => {
  const s = await seite({ hash: '#rohdaten' });
  const namen = () => s.finde((n) => n.tag === 'tr').slice(1).map((tr) => tr.kids[1].textContent);
  assert.equal(namen().length, 15);
  const q = s.knopf('roh:q');
  q.value = 'Fehlgriff';
  q.fire('input');
  assert.equal(namen().length, 6, 'mit Suche alle Treffer');
  q.value = 'gibt es nicht';
  q.fire('input');
  assert.ok(s.text().includes('Nichts gefunden.'));
  q.value = '';
  q.fire('input');
  s.klick('sort:roh:name');
  const auf = namen();
  assert.deepEqual(auf, auf.slice().sort((a, b) => a.localeCompare(b, 'de')));
  assert.equal(s.finde((n) => n.attrs['aria-sort'] === 'ascending').length, 1);
  s.klick('sort:roh:name');
  assert.equal(s.finde((n) => n.attrs['aria-sort'] === 'descending').length, 1);
});

test('Meldungen je Version: vorsortiert nach den letzten 7 Tagen, umschaltbar auf den Zeitraum', async () => {
  const s = await seite({ hash: '#updates-meldungen' });
  const werte = (re) => s.zeilen().map((z) => Number(z.textContent.match(re)[1]));
  const sieben = werte(/letzte 7 Tage (\d+)/);
  assert.deepEqual(sieben, sieben.slice().sort((a, b) => b - a));
  s.klick('tab:reports:anteil');
  const zeitraum = werte(/(\d+) % · letzte/);
  assert.deepEqual(zeitraum, zeitraum.slice().sort((a, b) => b - a));
  assert.equal(s.knopf('tab:reports:anteil').attrs['aria-pressed'], 'true');
});

test('Klicks bis zum Ziel: sortierbar nach Median', async () => {
  const s = await seite({ hash: '#probleme-klicks' });
  const median = () => s.finde((n) => n.tag === 'tr').slice(1).map((tr) => Number(tr.kids[2].textContent));
  s.klick('sort:klicks:median');
  assert.deepEqual(median(), median().slice().sort((a, b) => b - a));
});

test('sortRows: Zahlen, Text auf Deutsch, fehlende Werte unten, Gleichstand behält die Reihenfolge', () => {
  const r = [{ k: 2, n: 'Öl' }, { k: null, n: 'Ab' }, { k: 5, n: 'Zu' }, { k: 2, n: 'Or' }];
  assert.deepEqual(sortRows(r, 'k', 'ab').map((x) => x.n), ['Zu', 'Öl', 'Or', 'Ab']);
  assert.deepEqual(sortRows(r, 'k', 'auf').map((x) => x.n), ['Öl', 'Or', 'Zu', 'Ab']);
  assert.deepEqual(sortRows(r, 'n', 'auf').map((x) => x.n), ['Ab', 'Öl', 'Or', 'Zu']);
});

// ---------------------------------------------------------------- Die 84 Punkte

const js = () => readFileSync(new URL('./client.js', import.meta.url), 'utf8');
const hat = (s, ...teile) => { const t = s.text(); for (const x of teile) assert.ok(x instanceof RegExp ? x.test(t) : t.includes(x), 'fehlt: ' + x); };
const html = (...teile) => { for (const x of teile) assert.ok(HTML.includes(x), 'fehlt in der Hülle: ' + x); };
const auf = async (id, optionen = {}) => seite({ hash: '#' + id, ...optionen });
const info = (s, karte) => { s.klick('info:' + karte); return s; };
const mitFilter = async (id, feld, wert, optionen) => { const s = await auf(id, optionen); s.byId['f-' + feld].fire('change', { target: { value: wert } }); return s; };
const spalten = (s, key) => { s.klick(key); return s; };
const alle = (s, liste) => { if (s.knopf('more:' + liste)) s.klick('more:' + liste); return s; };

// Nummer wie in der Bestandsaufnahme.
const PUNKTE = {
  1: async () => html('href="#inhalt">Zum Inhalt springen'),
  2: async () => html('<strong>VerseKit</strong> <em>Statistik</em>'),
  3: async () => html('data-tage="7"', 'data-tage="30"', 'data-tage="90"'),
  4: async () => { const s = await auf('start'); s.ranges[3].click(); assert.equal(s.byId.eigen.hidden, false);
    s.byId.von.value = '2020-01-01'; s.byId['eigen-los'].click(); await warte(); assert.equal(s.byId.von.value, vor(400)); assert.equal(s.byId.bis.value, vor(1)); },
  5: async () => { const s = await auf('start'); s.byId.neu.click(); assert.equal(s.location.reloaded, 1); },
  6: async () => { const s = await mitFilter('wachstum-aktiv', 'system', 'linux'); hat(s, 'Gefiltert: Linux.'); },
  7: async () => { const s = await mitFilter('wachstum-aktiv', 'version', '5.9.0'); hat(s, 'Gefiltert: Version 5.9.0.'); },
  8: async () => { html('Sprache lässt sich nicht filtern'); hat(await auf('nutzung-sprache'), 'Sprache und Übersetzung lassen sich nicht filtern'); },
  9: async () => { const s = await auf('start'); assert.match(s.byId['zeitraum-text'].textContent, /^Zeitraum .* \(30 Tage\), verglichen mit .* \(30 Tage\)$/); },
  10: async () => { const s = await auf('start'); assert.match(s.byId.stand.textContent, /^Stand .* lädt alle 10 Minuten neu$/);
    assert.equal((await auf('start', { antwort: () => ({ status: 403, ok: false }) })).byId.stand.textContent, 'Anmeldung abgelaufen. Lade die Seite neu (F5).');
    assert.equal((await auf('start', { antwort: () => ({ status: 500, ok: false }) })).byId.stand.textContent, 'Laden fehlgeschlagen (HTTP 500)'); },
  11: async () => assert.deepEqual((await auf('start')).intervals, [600000]),
  12: async () => { const s = await auf('wachstum-aktiv'); assert.equal(s.win.events.resize.length, 1); assert.ok(js().includes('c.holder.dataset.breite !== String(c.holder.clientWidth)')); },
  13: async () => html('Gezählt wird ohne Kennung. Es wird keine IP-Adresse gespeichert.'),
  14: async () => assert.ok(readFileSync(new URL('./worker.js', import.meta.url), 'utf8').includes('verifyAccess')),
  15: async () => { const s = await auf('wachstum-nutzer'); hat(s, 'Was heißt das?', /[▲▼=]/); },
  16: async () => { const s = await auf('wachstum-nutzer'); hat(s, 'So wird gezählt'); assert.ok(!s.text().includes('Aktiv = hat sich'));
    info(s, 'running'); hat(s, 'Aktiv = hat sich an dem Tag gemeldet'); assert.equal(s.knopf('info:running').attrs['aria-expanded'], 'true'); },
  17: async () => { for (const [id] of AUFBAU.filter(([id]) => !['wachstum-nutzer', 'wachstum-aktiv', 'updates-annahme'].includes(id))) {
      hat(await mitFilter(id, 'system', 'linux'), 'Der Filter Plattform/Version greift'); } },
  18: async () => { const s = await auf('wachstum-aktiv'); const svg = s.finde((n) => n.tag === 'svg')[0];
    const tipp = () => s.finde((n) => n.attrs.class === 'tipp')[0].textContent; const vorher = tipp();
    svg.fire('pointermove', { clientX: 40 }); assert.notEqual(tipp(), vorher); assert.match(tipp(), /Vorzeitraum \d+ \(\d\d\.\d\d\.\)/);
    assert.ok(s.finde((n) => n.tag === 'line' && 'visibility' in n.attrs).length); svg.fire('pointerleave'); assert.equal(tipp(), vorher); },
  19: async () => { const s = await auf('wachstum-aktiv'); assert.ok(s.finde((n) => n.attrs.class === 'marke-linie').length >= 3); hat(s, 'fertige Version (Name beim Überfahren)'); },
  20: async () => { const s = await auf('probleme-fehlgriffe'); hat(s, 'Alle zeigen (6)'); },
  21: async () => hat(await auf('wachstum-nutzer'), 'Nutzen es Leute?', 'gerechnet über den ganzen Zeitraum'),
  22: async () => hat(await auf('wachstum-nutzer'), 'Kommen neue dazu?'),
  23: async () => { const s = await auf('wachstum-nutzer'); hat(s, 'Bleiben sie?', 'kamen in Woche 2'); assert.ok(!/genau (am )?tag/i.test(s.text()), 'keine Tageszahl'); },
  24: async () => hat(await auf('wachstum-nutzer'), 'Reichweite', 'Auto-Updates zählen hier nicht'),
  25: async () => { hat(await auf('wachstum-nutzer'), 'Verschiedene Nutzer: '); hat(await auf('wachstum-nutzer', { daten: LEER() }), 'noch nicht berechenbar. Es gibt sie ab VerseKit 5.8.2'); },
  26: async () => hat(await auf('wachstum-aktiv'), 'aktiv je Tag', 'Vorzeitraum'),
  27: async () => hat(await mitFilter('wachstum-aktiv', 'system', 'windows'), 'Neue, Bleiben und verschiedene Nutzer gelten für alle'),
  28: async () => { const s = await auf('wachstum-aktiv'); hat(s, 'aktiv gestern', 'Downloads gesamt'); assert.equal(s.finde((n) => n.tag === 'details').length, 0); },
  29: async () => { const s = spalten(await auf('wachstum-aktiv'), 'tab:active:woche'); hat(s, 'Schnitt je Tag', 'Woche ab '); },
  30: async () => hat(await auf('wachstum-aktiv'), 'aktiv heute bisher'),
  31: async () => hat(await auf('wachstum-aktiv'), 'aktiv gestern'),
  32: async () => hat(await auf('wachstum-aktiv'), /bester Tag vom \d\d\.\d\d\. bis \d\d\.\d\d\. \(\d\d\.\d\d\.\)/),
  33: async () => hat(await auf('wachstum-aktiv'), 'Downloads gesamt (mit gelöschten, mit Updates)'),
  34: async () => hat(info(await auf('wachstum-nutzer'), 'running'), 'Reichweite zählt nur Downloads über xharig.com/windows und /linux.'),
  35: async () => hat(await auf('nutzung-funktionen', { daten: LEER() }), 'Die Anteile je Funktion zählt der Worker ab der Fassung'),
  36: async () => { hat(await auf('nutzung-funktionen'), 'der Tagesmeldungen kam „Overlay im Spiel“ vor'); assert.ok(!(await auf('start')).text().includes('Overlay im Spiel'), 'nicht mehr auf der Startseite'); },
  37: async () => { const d = zahlen(); d.meldungen_gruppe = d.meldungen_gruppe.filter((r) => r.tag >= vor(9));
    hat(await auf('nutzung-funktionen', { daten: d }), /Gezählt wird erst seit \d\d\.\d\d\. \(9 von 30 Tagen/); },
  38: async () => { const d = zahlen(); d.meldungen_gruppe = d.meldungen_gruppe.filter((r) => r.tag >= vor(40));
    hat(await auf('nutzung-funktionen', { daten: d }), 'Der Vorzeitraum ist noch nicht ganz gezählt'); },
  39: async () => { const s = await auf('nutzung-funktionen'); assert.equal(s.zeilen('zeile').length, 14); hat(s, /von \d[\d.]* Meldungen/, /[▲▼=]/); },
  40: async () => { const s = spalten(await auf('nutzung-funktionen'), 'row:funktionen:overlay'); assert.ok(s.finde((n) => n.attrs['aria-label'] === 'Wochenverlauf Overlay im Spiel').length);
    assert.equal(s.knopf('row:funktionen:overlay').attrs['aria-expanded'], 'true'); },
  41: async () => { const s = spalten(await auf('nutzung-funktionen'), 'row:funktionen:overlay'); hat(s, /Neue \(bis 6 Tage, [\d.]+\)\d+ %/, /Treue \(ab 30 Tagen, [\d.]+\)\d+ %/);
    const d = zahlen(); d.meldungen_gruppe = d.meldungen_gruppe.filter((r) => r.gruppe === 'neu');
    hat(spalten(await auf('nutzung-funktionen', { daten: d }), 'row:funktionen:overlay'), 'weniger als 5 Meldungen'); },
  42: async () => hat(await auf('nutzung-funktionen'), 'Was nutzen die, die bleiben?', 'hält die Leute'),
  43: async () => hat(info(await auf('nutzung-funktionen'), 'features'), 'Pfeil = Unterschied zum Vorzeitraum in Prozentpunkten'),
  44: async () => hat(await auf('wachstum-bleiben', { daten: LEER() }), 'Noch keine Daten (ab VerseKit 5.2).'),
  45: async () => hat(await auf('wachstum-bleiben'), /Von den [\d.]+ Neuen der Woche ab \d\d\.\d\d\. kamen \d+ % in Woche 2/),
  46: async () => { const s = alle(await auf('wachstum-bleiben'), 'bleiben'); const k = s.finde((n) => (n.attrs['data-key'] || '').startsWith('row:bleiben:'));
    assert.ok(k.length >= 5); k.at(-1).click();
    const namen = s.finde((n) => n.tag === 'dt').map((n) => n.textContent);
    assert.deepEqual(namen, ['Startwoche', 'Neue', 'Woche 1 (Tag 1 bis 6)', 'Woche 2 (Tag 7 bis 13)', 'Monat 2 (Tag 30 bis 59)']);
    hat(s, 'ab 5.10.0', 'Neuen kamen im Fenster wieder');
    s.finde((n) => (n.attrs['data-key'] || '').startsWith('row:bleiben:'))[0].click();
    hat(s, 'offen', 'Dieses Fenster ist noch nicht ganz vorbei'); },
  // Das Sternchen steht nur bei einer angebrochenen Woche. Die Grenze der Zähler liegt deshalb mitten in einer Woche,
  // die schon ganz vorbei ist; so hängt der Punkt nicht am Wochentag von heute (sonntags sind alle Wochen ganz).
  47: async () => { const d = zahlen(); const tag = vor(28); const montag = dayBefore(tag, (new Date(tag + 'T00:00:00Z').getUTCDay() + 6) % 7);
    d.rueckkehr_ab = dayBefore(montag, -9);
    hat(await auf('wachstum-bleiben', { daten: d }), 'offen = das Fenster ist noch nicht ganz vorbei', 'unklar = bei zu vielen Meldungen', '* = erst ein Teil der Woche'); },
  48: async () => hat(info(await auf('wachstum-bleiben'), 'staying'), 'Gespeichert wird nur dieser Zähler je Starttag, keine Kennung.'),
  49: async () => hat(await auf('probleme-huerden', { daten: LEER() }), /Nichts Auffälliges vom \d\d\.\d\d\. bis \d\d\.\d\d\./),
  50: async () => hat(await auf('probleme-huerden'), /Die fünf größten Hürden vom \d\d\.\d\d\. bis \d\d\.\d\d\./),
  51: async () => assert.equal((await auf('probleme-huerden')).finde((n) => n.tag === 'li').length, 5),
  52: async () => hat(info(await auf('probleme-huerden'), 'stumbling'), 'Schwer zu finden = Seite erst nach 4 oder mehr Klicks'),
  53: async () => hat(await auf('updates-annahme'), 'Wie schnell?'),
  54: async () => { hat(await auf('updates-annahme'), 'Neueste Fassung', 'v5.10.0'); const d = zahlen(); d.downloads[0].am = HEUTE;
    hat(await auf('updates-annahme', { daten: d }), 'v5.10.0 · seit heute'); hat(await auf('start', { daten: d }), 'v5.10.0 seit heute.'); },
  55: async () => { const s = await auf('updates-annahme'); assert.ok(s.finde((n) => /^Update-Annahme:/.test(n.attrs['aria-label'] || '')).length); hat(s, 'auf der neuesten Fassung'); },
  56: async () => { const s = spalten(await auf('updates-annahme'), 'tab:updates:downloads'); assert.ok(s.finde((n) => n.attrs['aria-label'] === 'Downloads je Tag, mit Markierungen der Versionen').length);
    hat(spalten(await auf('updates-annahme', { daten: LEER() }), 'tab:updates:downloads'), 'Der Worker schreibt stündlich mit.'); },
  57: async () => hat(await mitFilter('updates-annahme', 'version', '5.9.0'), 'Der Filter Version greift hier nicht sinnvoll'),
  58: async () => hat(info(await auf('updates-annahme'), 'updates'), 'davon der Median der letzten fünf'),
  59: async () => hat(await auf('nutzung-sprache'), 'Wie viele auf Linux?'),
  60: async () => hat(await auf('nutzung-sprache'), 'Wie viele auf Deutsch?', 'nutzen VerseKit auf Deutsch'),
  61: async () => hat(await auf('nutzung-sprache'), 'Welche Übersetzung?', 'derer, die eine Übersetzung melden'),
  62: async () => hat(await auf('nutzung-sprache'), 'damit kleine Gruppen nicht erkennbar werden'),
  63: async () => { const s = await auf('nutzung-sprache'); assert.equal(s.finde((n) => n.tag === 'details').length, 0); assert.ok(s.knopf('tab:languages:game')); },
  64: async () => hat(await auf('nutzung-sprache'), 'Sprache der Oberfläche', 'Englisch'),
  65: async () => { const s = spalten(await auf('nutzung-sprache'), 'tab:languages:game'); assert.deepEqual(s.zeilen().map((z) => z.kids[0].textContent), ['Englisch', 'Deutsch']); },
  66: async () => hat(spalten(await auf('nutzung-sprache'), 'tab:languages:tr'), 'Übersetzung (ab 5.5.0)', 'Deutsch · Dymerz', 'Englisch · aus dem Spiel'),
  67: async () => hat(alle(await auf('nutzung-module'), 'module'), 'Basetool', 'Bergbau & Raffinerien', 'Statistik'),
  68: async () => hat(alle(spalten(await auf('nutzung-module'), 'tab:modules:einstellungen'), 'einstellungen'), 'Testversionen an', 'Autostart an', 'Auto-Update an', 'Overlay immer sichtbar', 'Ansicht karten'),
  69: async () => { const s = alle(spalten(await auf('nutzung-module'), 'tab:modules:kacheln'), 'kacheln'); assert.equal(s.zeilen().length, Object.keys(TILES).length); },
  70: async () => hat(alle(await auf('wachstum-herkunft'), 'kanaele'), 'ohne Kennzeichen', 'discord', /\d+ Downloads · \d+ Besuche/),
  71: async () => hat(info(await auf('wachstum-herkunft'), 'origin'), 'Je Tag zählen höchstens 30 verschiedene Kanäle einzeln'),
  72: async () => { const s = alle(await auf('wachstum-herkunft'), 'laender'); hat(s, 'Länder (8)', 'Nutzer je Tag', 'Anteil', 'Deutschland', 'unbekannt', 'Tor');
    const land = () => s.finde((n) => n.tag === 'tr')[1].kids[0].textContent; assert.equal(land(), 'Deutschland'); s.klick('sort:laender:land'); assert.equal(land(), 'Deutschland'); s.klick('sort:laender:dl'); },
  73: async () => hat(await auf('wachstum-herkunft'), 'verrät GitHub kein Land'),
  74: async () => { const speicher = {}; const s = await auf('start', { speicher }); s.zu('rohdaten'); assert.equal(speicher.seite, 'rohdaten'); },
  75: async () => { const s = await auf('updates-downloads'); hat(s, '▸ 5.8 · 2 Versionen', 'vor 5.0 · 1 Version', 'Windows · ', 'Linux)');
    spalten(s, 'row:dl:5.5'); hat(s, '▾ 5.5', 'gelöscht'); assert.equal(s.knopf('row:dl:5.5').attrs['aria-expanded'], 'true'); },
  76: async () => { hat(await auf('updates-downloads'), /Zahlen von GitHub, Stand \d\d:\d\d Uhr/);
    hat(await auf('updates-downloads', { daten: LEER() }), 'Es gibt noch keine gespeicherten Zahlen.');
    const d = zahlen(); d.downloads_alt = true; hat(await auf('updates-downloads', { daten: d }), 'GitHub antwortet gerade nicht. Das sind die Zahlen von '); },
  77: async () => { const s = alle(await auf('updates-meldungen'), 'versionen'); hat(s, /5\.10\.0 · seit \d\d\.\d\d\./, 'letzte 7 Tage'); assert.ok(s.zeilen().length >= 6); },
  78: async () => hat(await auf('probleme-suche'), 'Suche benutzt', 'Suche ohne Treffer', 'Seiten über die Suche geöffnet'),
  79: async () => { const s = alle(await auf('nutzung-handlungen'), 'handlungen'); assert.equal(s.zeilen().length, 12); },
  80: async () => { const s = await auf('nutzung-seiten'); assert.equal(s.zeilen().length, 5); hat(s, 'Seitenleiste', 'Tray-Menü', 'Programmstart', 'Pfadzeile', /Seitenleiste: \d+/);
    alle(s, 'seiten'); assert.ok(s.zeilen().length > 60); assert.ok(s.zeilen('dim').length > 0); },
  81: async () => { const s = await auf('probleme-klicks'); hat(s, 'erreicht', 'Median', 'Verteilung (Klicks)', '10+', /5 Klicks: \d+/); assert.equal(s.zeilen('hist').length, 6);
    hat(await auf('probleme-klicks', { daten: LEER() }), 'Noch keine Daten.'); },
  82: async () => { const d = zahlen(); const ids = Object.keys(PAGES);
    for (let i = 10; i < 30; i++) d.seiten_fehlgriffe.push({ tag: vor(1), von: ids[i], nach: 'uebersicht', n: 1 });
    const s = alle(await auf('probleme-fehlgriffe', { daten: d }), 'fehlgriffe'); assert.equal(s.zeilen().length, 15); hat(s, ' → '); },
  83: async () => { const s = alle(spalten(await auf('nutzung-handlungen'), 'tab:actions:ereignisse'), 'ereignisse'); assert.equal(s.zeilen().length, 7); },
  84: async () => { const s = spalten(await auf('nutzung-handlungen'), 'tab:actions:fenster'); assert.equal(s.zeilen().length, 5); hat(s, 'über 60 Minuten', ' mal'); },
};

test('die Prüfliste deckt alle 84 Punkte ab', () => {
  assert.deepEqual(Object.keys(PUNKTE).map(Number), Array.from({ length: 84 }, (_, i) => i + 1));
  const liste = readFileSync(new URL('./PRUEFLISTE.md', import.meta.url), 'utf8');
  assert.deepEqual([...liste.matchAll(/^\| (\d+) \|/gm)].map((m) => Number(m[1])), Object.keys(PUNKTE).map(Number));
});

for (const [nr, pruefe] of Object.entries(PUNKTE)) test('Punkt ' + nr, pruefe);

// ---------------------------------------------------------------- Woche 2 noch nicht berechenbar

test('erste ganze Startwoche: Woche 2 ist erst zwei Wochen nach deren Sonntag gezählt', () => {
  assert.equal(comebackFirstWeek('2026-12-02'), '2026-12-20'); // Mittwoch: Starttage ab 25.11., erste ganze Woche ab 30.11.
  assert.equal(comebackFirstWeek('2026-12-07'), '2026-12-20'); // Starttage ab Montag, 30.11.
});

test('Kachel „Bleiben sie?“: ohne ganze gezählte Startwoche kein Anteil, sondern das Datum der Ansicht', async () => {
  // Zähler seit einer Woche, genau ein Starttag ist zählbar, niemand kam wieder.
  const daten = { ...zahlen(), rueckkehr: [], rueckkehr_ab: vor(7) };
  const kurz = (t) => t.slice(8, 10) + '.' + t.slice(5, 7) + '.';
  const erwartet = 'noch nicht berechenbar (ab ' + kurz(comebackFirstWeek(vor(7))) + ')';
  const nutzer = await seite({ daten, hash: '#wachstum-nutzer' });
  const [kachel] = nutzer.finde((n) => n.attrs.class === 'kpi' && n.textContent.startsWith('Bleiben sie?'));
  const wert = kachel.kids[1].textContent;
  assert.ok(!wert.includes('%'), 'Anteil trotz fehlender Startwoche: ' + wert);
  assert.ok(kachel.textContent.includes('Kam in Woche 2 wieder: ' + erwartet), kachel.textContent);
  const bleiben = await seite({ daten, hash: '#wachstum-bleiben' });
  assert.ok(bleiben.main.textContent.includes(erwartet), 'Ansicht zeigt etwas anderes als die Kachel');
});

test('Liste „Bleiben sie?“: Balken und Zahl sind Woche 2, nichts dahinter', async () => {
  // Je Starttag 6 Neue, 2 kamen in Woche 2 wieder (33 %).
  const s = await seite({ hash: '#wachstum-bleiben' });
  if (s.knopf('more:bleiben')) s.klick('more:bleiben');
  const zeilen = s.finde((n) => (n.attrs['data-key'] || '').startsWith('row:bleiben:'));
  const ganz = zeilen.find((z) => z.kids[2].textContent === '33 %');
  assert.ok(ganz, zeilen.map((z) => z.textContent).join(' | '));
  assert.equal(ganz.kids[1].kids[0].style.width, '33.3%');
});

// ---------------------------------------------------------------- Erklärungen nur beim Überfahren

const ERKLAERUNG = 'Was heißt das?';

test('Erklärsätze stehen nur in Hinweisfeldern, auf jeder Seite, mit und ohne Zahlen', async () => {
  for (const daten of [zahlen, LEER]) {
    const s = await seite({ daten: daten() });
    for (const [id] of AUFBAU) {
      s.zu(id);
      let frei = s.main.textContent;
      for (const box of s.finde((n) => n.attrs.class === 'hinweis-box')) frei = frei.replace(box.textContent, '');
      for (const wort of [ERKLAERUNG, 'Was nutzen die, die bleiben?']) {
        assert.ok(!frei.includes(wort + ' '), id + ': „' + wort + '“ steht fest in der Seite: ' + frei.match(new RegExp('.{0,30}' + wort + '.{0,60}'))?.[0]);
      }
      assert.ok(!/Verschiedene Nutzer/.test(frei), id + ': Absatz „Verschiedene Nutzer“ steht fest in der Seite');
    }
  }
});

test('jede Kachel ist per Tastatur erreichbar und verweist auf ihr Hinweisfeld', async () => {
  for (const id of ['wachstum-nutzer', 'updates-annahme', 'nutzung-sprache']) {
    const s = await auf(id);
    const kacheln = s.finde((n) => n.attrs.class === 'kpi' && n.attrs.tabindex === '0');
    assert.ok(kacheln.length >= 2, id);
    for (const k of kacheln) {
      const box = k.kids.find((n) => n.attrs.class === 'hinweis-box');
      assert.ok(box, id + ': Hinweisfeld fehlt in ' + k.textContent);
      assert.equal(k.attrs['aria-describedby'], box.attrs.id);
      assert.equal(box.attrs.role, 'tooltip');
      assert.ok(box.textContent.startsWith(ERKLAERUNG));
    }
  }
});

test('Hinweisfeld: erscheint beim Überfahren und Fokussieren, sitzt fest im Fenster und ist sonst unsichtbar', async () => {
  const s = await auf('wachstum-nutzer');
  const kachel = s.finde((n) => n.attrs.class === 'kpi' && n.attrs.tabindex === '0')[0];
  const box = kachel.kids.find((n) => n.attrs.class === 'hinweis-box');
  assert.equal(box.style.left, undefined, 'vorher nicht platziert');
  kachel.fire('pointerenter');
  assert.match(box.style.left, /^\d+px$/);
  assert.match(box.style.top, /^\d+px$/);
  const css = HTML.split('<style')[1];
  assert.match(css, /\.hinweis-box\{position:fixed[^}]*visibility:hidden/);
  assert.match(css, /\.kpi\[tabindex\]:hover > \.hinweis-box,\.kpi\[tabindex\]:focus > \.hinweis-box/);
  assert.match(css, /\.hinweis-ziel:hover \+ \.hinweis-box,\.hinweis-ziel:focus \+ \.hinweis-box\{visibility:visible/);
});

test('Kachel „Bleiben sie?“ zeigt nur Überschrift, Zahl und Vergleich; „Verschiedene Nutzer“ steht beim Überfahren von „Nutzen es Leute?“', async () => {
  const s = await auf('wachstum-nutzer');
  const kachel = (name) => s.finde((n) => n.attrs.class === 'kpi' && n.textContent.startsWith(name))[0];
  const sichtbar = (k) => k.kids.filter((n) => n.attrs.class !== 'hinweis-box').map((n) => n.textContent);
  const b = sichtbar(kachel('Bleiben sie?'));
  assert.equal(b.length, 3, b.join(' | '));
  assert.match(b[1], /^\d+ %$/);
  assert.match(b[2], /[▲▼=]/);
  assert.ok(kachel('Nutzen es Leute?').kids.find((n) => n.attrs.class === 'hinweis-box').textContent.includes('Verschiedene Nutzer: '));
});

test('Liste „Bleiben sie?“: fehlt die Pause, nennt der Satz darüber diesen Grund', async () => {
  const daten = zahlen();
  daten.rueckkehr.push(...daten.rueckkehr.filter((r) => r.fenster === 'w2a').map((r) => ({ start: r.start, fenster: 'w2x', n: r.n })));
  const s = await seite({ daten, hash: '#wachstum-bleiben' });
  const text = s.main.textContent;
  assert.ok(text.includes('noch nicht berechenbar, weil bei zu vielen Meldungen die Angabe fehlt'), text.slice(0, 600));
});

// ---------------------------------------------------------------- GitHub-Besucher

test('GitHub-Besucher: Aufrufe, Personen je Tag, Quellen und Seiten, ohne Summe über Abrufe', async () => {
  const s = await seite();
  s.zu('wachstum-github');
  const t = s.text();
  for (const x of ['Besucher bei GitHub', 'Personen je Tag', 'versekit.example', 'reddit.com', '/Xharig/VerseKit', '30 Aufrufe · 12 Personen', 'Woher sie kommen', 'Meistbesuchte Seiten']) {
    assert.ok(t.includes(x), 'fehlt: ' + x);
  }
  assert.ok(!t.includes('Kein GitHub-Schlüssel'));
  const daten = zahlen();
  const last30 = daten.github.tage.filter((r) => r.tag < HEUTE).slice(-30).reduce((n, r) => n + r.aufrufe, 0);
  assert.ok(t.includes(String(last30)), 'Summe der Aufrufe im Zeitraum: ' + last30);
});

test('GitHub-Besucher: ohne Schlüssel ein ehrlicher Hinweis, mit Fehler die Antwort von GitHub', async () => {
  const leer = await seite({ daten: LEER() });
  leer.zu('wachstum-github');
  assert.ok(leer.text().includes('Kein GitHub-Schlüssel hinterlegt'));
  assert.ok(leer.text().includes('liegen keine Zahlen von GitHub vor'));
  assert.ok(!/fehlgeschlagen/.test(leer.main.textContent));
  const kaputt = zahlen();
  kaputt.github.fehler = 403;
  const s = await seite({ daten: kaputt });
  s.zu('wachstum-github');
  assert.ok(s.text().includes('fehlgeschlagen (Antwort 403)'));
  // Eine ältere Antwort ganz ohne das Feld bricht die Seite nicht.
  const alt = zahlen();
  delete alt.github;
  const a = await seite({ daten: alt });
  a.zu('wachstum-github');
  assert.ok(a.text().includes('Kein GitHub-Schlüssel hinterlegt'));
});

test('a version with a pre-release part stays on one line in the card of the counted installations', async () => {
  const daten = { ...zahlen(), aktive: [{ tag: HEUTE, version: '5.15.0-rc1', n: 7, hinweis: '', laeuft: true }] };
  const s = await seite({ daten, hash: '#wachstum-aktiv' });
  const cell = [...s.main.all()].find((n) => n.tag === 'td' && n.textContent === '5.15.0-rc1');
  assert.equal(cell.attrs.class, 'ganz');
  assert.match(HTML, /\.tab td\.ganz\{white-space:nowrap\}/);
});
