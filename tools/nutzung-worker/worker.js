// SPDX-License-Identifier: GPL-3.0-only
//
// Zähler für täglich aktive VerseKit-Installationen — und die private
// Übersicht dazu. Läuft als Cloudflare Worker, NICHT im Programm und NICHT
// auf einem Heimserver.
//
// Zwei Adressen, streng getrennt:
//
//   nutzung-versekit.xharig.com/ping   öffentlich. Das Programm meldet sich höchstens
//                             einmal am Tag. Angenommen wird nur, was
//                             `check()` durchlässt — feste Felder, feste
//                             Formen, keine Kennung.
//   xharig.com/windows, /linux   die Download-Kurzlinks der Webseite. Zählen
//                             Tag, System und Land und leiten IMMER auf die
//                             neueste Datei bei GitHub weiter — auch wenn das
//                             Zählen scheitert. Vorschau-Roboter zählen nicht.
//                             `?ref=<kanal>` zählt dazu den Kanal (`channel`).
//   nutzung-versekit.xharig.com/besuch?ref=<kanal>   öffentlich. Die Webseite
//                             meldet damit einen Besuch über einen
//                             gekennzeichneten Link; gezählt wird je Tag und
//                             Kanal (`visit`), sonst nichts.
//   statistik-versekit.xharig.com      privat. Davor sitzt Cloudflare Access (Anmeldung
//                             über GitHub); der Worker prüft dessen Zeichen
//                             ZUSÄTZLICH selbst (`verifyAccess`). Fehlt die
//                             Einrichtung, bleibt die Tür zu.
//
// Gespeichert werden nur Zähler je Tag. Die Absender-Adresse wird nirgends
// abgelegt (die Mengenbremse sieht sie nur im Vorbeigehen, wie jeder
// Webserver). Das Land schickt das Programm NICHT mit — es ist das Kürzel,
// das Cloudflare selbst ermittelt (`request.cf.country`); keine Stadt, keine
// Region. Eine Installation lässt sich damit über Tage nicht verfolgen:
// gezählt wird die Menge, nicht die Person.

import { dashboardHtml } from './dashboard.js';
import { PAGES, ROUTES, ROUTES_V5, ACTIONS, SEARCH, TILES, MAX_CLICKS, MAX_COUNT, MAX_MISS_PAIRS,
  MAX_PAUSE, EVENTS, SETUP_STEPS, MAX_SETUP_AGE, WINDOW_STEPS, AGE_GROUPS, FEATURES, returnKeys, AGE60_SINCE } from './pages.js';

// Reicht für die größte Meldung, die das Programm bauen kann: jede Seite mit
// jedem Weg und jeder Klickstufe, dazu alle Fehlgriff-Paare und die Felder ab
// 5.9 (etwa 21,5 KB, Prüfung im Test).
export const MAX_BYTES = 24576;
const VERSION_RE = /^\d{1,3}\.\d{1,3}\.\d{1,3}(?:-rc\d{1,4})?$/;
const SYSTEMS = ['windows', 'linux'];
const LANG_RE = /^[a-z]{2}$/;
const MODULE_RE = /^[a-z]{1,20}$/;
const MAX_MODULES = 12;
const OVERLAY = ['immer', 'popup'];
const VIEWS = ['karten', 'reiter'];
const FIELDS = ['actions', 'alter', 'autostart', 'clicks', 'einrichtung', 'entry', 'fenster', 'funktionen',
                'game', 'misses', 'mods', 'os', 'overlay', 'pages', 'pause', 'rc', 'sd_verbunden', 'sd_version',
                'tiles_off', 'tp_verbunden', 'tr', 'ui', 'update', 'v', 'view'];
// Version des Stream-Deck-Plugins (drei oder vier Zahlen), nie mehr als das.
const PLUGIN_VERSION_RE = /^\d{1,3}\.\d{1,3}\.\d{1,3}(?:\.\d{1,5})?$/;
// Die gewählte Übersetzung als Kennung ihrer Quelle (`dymerz_de`, `luftwerft_nl`,
// `original`, `eigene`, `ungewaehlt`, `nicht_anfassen`; vor 5.6 `keine`), nie eine Adresse.
const SOURCE_RE = /^[a-z0-9_]{1,40}$/;
// Alter der Installation in ganzen Tagen; alles ab 60 meldet das Programm als 60
// (Fassungen vor 5.10.0: alles ab 31 als 31, das nimmt der Worker weiter an).
export const MAX_AGE = 60;
// Kanal-Kennzeichen an den Kurzlinks (`?ref=discord`). Alles andere wird verworfen.
export const REF_RE = /^[a-z]{1,20}$/;
const COUNTRY_RE = /^[A-Z][A-Z0-9]$/;   // ISO-Kürzel; Cloudflare nutzt auch T1 (Tor), XX (unbekannt)
const STATS_HOST = 'statistik-versekit.xharig.com';
const MAX_DAYS = 400;
const REPO = 'Xharig/VerseKit';

function answer(status, text) {
  return new Response(text, {
    status,
    headers: { 'content-type': 'text/plain; charset=utf-8', 'cache-control': 'no-store' },
  });
}

export function country(request) {
  const c = String((request.cf && request.cf.country) || '').toUpperCase();
  return COUNTRY_RE.test(c) ? c : 'XX';
}

export async function check(request) {
  // Gibt die geprüften Angaben zurück oder wirft { status, text }.
  const length = Number(request.headers.get('content-length') || '0');
  if (length > MAX_BYTES) throw { status: 413, text: 'zu gross' };
  let text;
  try {
    text = await request.text();
  } catch (e) {
    throw { status: 400, text: 'unlesbar' };
  }
  if (text.length > MAX_BYTES) throw { status: 413, text: 'zu gross' };
  let d;
  try {
    d = JSON.parse(text);
  } catch (e) {
    throw { status: 400, text: 'kein JSON' };
  }
  if (!d || typeof d !== 'object' || Array.isArray(d)) throw { status: 400, text: 'Form' };
  // ⚠ Nur bekannte Felder — was mehr schickt (etwa eine Kennung oder ein
  // Land), wird abgelehnt, statt still gespeichert zu werden.
  for (const k of Object.keys(d)) {
    if (!FIELDS.includes(k)) throw { status: 400, text: 'Felder' };
  }
  if (!VERSION_RE.test(String(d.v))) throw { status: 400, text: 'Version' };
  if (!SYSTEMS.includes(d.os)) throw { status: 400, text: 'System' };
  const out = { version: d.v, system: d.os, traits: [] };
  const lang = (key) => {
    if (d[key] === undefined) return;
    if (!LANG_RE.test(String(d[key]))) throw { status: 400, text: key };
    out.traits.push([key, d[key]]);
  };
  const yesNo = (key) => {
    if (d[key] === undefined) return;
    if (typeof d[key] !== 'boolean') throw { status: 400, text: key };
    out.traits.push([key, d[key] ? 'ja' : 'nein']);
  };
  lang('ui');
  lang('game');
  yesNo('rc');
  yesNo('autostart');
  yesNo('update');
  // Ab VerseKit 5.12: war das Stream-Deck- bzw. Touch-Portal-Plugin verbunden, und welche Fassung hat das
  // Stream-Deck-Plugin. Je Merkmal für sich gezählt, nicht mit Version, System oder Land verknüpft. Fehlt das
  // Feld, bleibt es „unbekannt“ (keine Zeile), nicht „nein“.
  yesNo('sd_verbunden');
  yesNo('tp_verbunden');
  if (d.sd_version !== undefined) {
    if (typeof d.sd_version !== 'string' || !PLUGIN_VERSION_RE.test(d.sd_version)) throw { status: 400, text: 'sd_version' };
    out.traits.push(['sd_version', d.sd_version]);
  }
  if (d.overlay !== undefined) {
    if (!OVERLAY.includes(d.overlay)) throw { status: 400, text: 'overlay' };
    out.traits.push(['overlay', d.overlay]);
  }
  if (d.tr !== undefined) {
    if (typeof d.tr !== 'string' || !SOURCE_RE.test(d.tr)) throw { status: 400, text: 'tr' };
    out.traits.push(['tr', d.tr]);
  }
  if (d.mods !== undefined) {
    if (!Array.isArray(d.mods) || d.mods.length > MAX_MODULES) throw { status: 400, text: 'mods' };
    const seen = new Set();
    for (const m of d.mods) {
      if (typeof m !== 'string' || !MODULE_RE.test(m) || seen.has(m)) throw { status: 400, text: 'mods' };
      seen.add(m);
      out.traits.push(['mod', m]);
    }
  }
  if (d.view !== undefined) {
    if (!VIEWS.includes(d.view)) throw { status: 400, text: 'view' };
    out.traits.push(['ansicht', d.view]);
  }
  if (d.tiles_off !== undefined) {
    const keys = Object.keys(TILES);
    if (!Array.isArray(d.tiles_off) || d.tiles_off.length > keys.length) throw { status: 400, text: 'tiles_off' };
    const seen = new Set();
    for (const k of d.tiles_off) {
      if (typeof k !== 'string' || !own(TILES, k) || seen.has(k)) throw { status: 400, text: 'tiles_off' };
      seen.add(k);
      out.traits.push(['kachel_aus', k]);
    }
  }
  // Ab VerseKit 5.2: wie viele Tage die Installation alt ist. Fehlt das Feld
  // (ältere Fassungen), bleibt `alter` null und die Meldung gilt trotzdem.
  out.alter = null;
  if (d.alter !== undefined) {
    if (!Number.isInteger(d.alter) || d.alter < 0 || d.alter > MAX_AGE) throw { status: 400, text: 'alter' };
    out.alter = d.alter;
  }
  out.nav = navigation(d);
  out.neu = fields59(d, out.version);
  out.funktionen = usedFeatures(d);
  return out;
}

// Ab VerseKit 5.8.2 sendet das Programm `pause` bei jeder Meldung außer der
// allerersten. Fehlt das Feld bei einer Fassung ab 5.8.2, ist es also die erste
// Meldung dieser Installation (PAUSE_FIRST); bei älteren Fassungen heißt es nur
// „weiß nicht“ (PAUSE_NONE). So zählt die Übersicht neue Installationen mit.
export const PAUSE_SINCE = [5, 8, 2];
export const PAUSE_NONE = -1;
export const PAUSE_FIRST = -2;

function versionAtLeast(version, min) {
  const p = String(version).split('-')[0].split('.').map(Number);
  for (let i = 0; i < min.length; i++) if (p[i] !== min[i]) return p[i] > min[i];
  return true;
}

// Die Felder ab 5.9 (`pause`, `funktionen`, `einrichtung`, `fenster`), streng
// wie die übrigen: Schlüssel nur aus den festen Listen in pages.js, Zahlen nur
// ganze 1 bis MAX_COUNT, sonst wird die ganze Meldung abgelehnt.
export function fields59(d, version) {
  const bad = (key) => { throw { status: 400, text: key }; };
  const out = { pause: PAUSE_NONE, ereignisse: [], einrichtung: null, fenster: [] };
  if (d.pause !== undefined) {
    if (!Number.isInteger(d.pause) || d.pause < 0 || d.pause > MAX_PAUSE) bad('pause');
    out.pause = d.pause;
  } else if (versionAtLeast(version, PAUSE_SINCE)) {
    out.pause = PAUSE_FIRST;
  }
  for (const [field, list, target] of [['funktionen', EVENTS, 'ereignisse'], ['fenster', WINDOW_STEPS, 'fenster']]) {
    if (d[field] === undefined) continue;
    if (!isMap(d[field])) bad(field);
    for (const [key, n] of Object.entries(d[field])) {
      if (!own(list, key) || !isCount(n)) bad(field);
      out[target].push([key, n]);
    }
  }
  if (d.einrichtung !== undefined) {
    const steps = Object.keys(SETUP_STEPS);
    if (!Array.isArray(d.einrichtung) || d.einrichtung.length > steps.length) bad('einrichtung');
    const seen = new Set();
    for (const k of d.einrichtung) {
      if (typeof k !== 'string' || !own(SETUP_STEPS, k) || seen.has(k)) bad('einrichtung');
      seen.add(k);
    }
    out.einrichtung = [...seen];
  }
  return out;
}

// Altersgruppe aus `alter` (AGE_GROUPS), ohne Alter `unbekannt`.
export function ageGroup(alter) {
  if (alter === null || alter === undefined) return 'unbekannt';
  for (const [g, [lo, hi]] of Object.entries(AGE_GROUPS)) if (alter >= lo && alter <= hi) return g;
  return 'unbekannt';
}

// Welche Funktionen (FEATURES) diese Meldung genutzt hat: eine ihrer Seiten auf
// einem anderen Weg als `start` geöffnet, oder eine ihrer Handlungen oder
// Ereignisse kommt vor. Läuft nach der Prüfung, die Felder sind also gültig.
// Gilt auch für ältere Fassungen (pages, entry, actions gibt es seit 5.0).
export function usedFeatures(d) {
  const pages = isMap(d.pages) ? d.pages : {};
  const entry = isMap(d.entry) ? d.entry : {};
  const actions = isMap(d.actions) ? d.actions : {};
  const events = isMap(d.funktionen) ? d.funktionen : {};
  const opened = (p) => own(pages, p)
    && pages[p] - (isMap(entry[p]) && own(entry[p], 'start') ? entry[p].start : 0) > 0;
  return Object.keys(FEATURES).filter((f) => {
    const x = FEATURES[f];
    return x.seiten.some(opened) || x.handlungen.some((k) => own(actions, k)) || x.ereignisse.some((k) => own(events, k));
  });
}

const own = (o, k) => Object.prototype.hasOwnProperty.call(o, k);
const isMap = (o) => !!o && typeof o === 'object' && !Array.isArray(o);
const isCount = (n) => Number.isInteger(n) && n >= 1 && n <= MAX_COUNT;
const isStep = (k) => /^\d{1,2}$/.test(k) && String(Number(k)) === k && Number(k) <= MAX_CLICKS;

// Die Seitenzähler (`pages`, `entry`, `clicks`, `misses`) und die
// Handlungszähler (`actions`). Jede Seite muss in PAGES stehen, jeder Weg in
// ROUTES, jede Handlung in ACTIONS, jede Zahl zwischen 1 und MAX_COUNT —
// sonst wird die ganze Meldung abgelehnt. Ältere Fassungen schicken die
// Felder nicht; dann bleiben die Listen leer.
export function navigation(d) {
  const nav = { pages: [], entry: [], clicks: [], misses: [], actions: [] };
  const bad = (key) => { throw { status: 400, text: key }; };
  if (d.pages !== undefined) {
    if (!isMap(d.pages)) bad('pages');
    for (const [page, n] of Object.entries(d.pages)) {
      if (!own(PAGES, page) || !isCount(n)) bad('pages');
      nav.pages.push([page, n]);
    }
  }
  for (const [field, keyOk] of [['entry', (k) => own(ROUTES, k) || own(ROUTES_V5, k)], ['clicks', isStep]]) {
    if (d[field] === undefined) continue;
    if (!isMap(d[field])) bad(field);
    for (const [page, inner] of Object.entries(d[field])) {
      if (!own(PAGES, page) || !isMap(inner)) bad(field);
      for (const [key, n] of Object.entries(inner)) {
        if (!keyOk(key) || !isCount(n)) bad(field);
        nav[field].push(field === 'clicks' ? [page, Number(key), n] : [page, key, n]);
      }
    }
  }
  if (d.misses !== undefined) {
    if (!isMap(d.misses) || Object.keys(d.misses).length > MAX_MISS_PAIRS) bad('misses');
    for (const [pair, n] of Object.entries(d.misses)) {
      const parts = pair.split('>');
      if (parts.length !== 2 || !own(PAGES, parts[0]) || !own(PAGES, parts[1])
          || parts[0] === parts[1] || !isCount(n)) bad('misses');
      nav.misses.push([parts[0], parts[1], n]);
    }
  }
  if (d.actions !== undefined) {
    if (!isMap(d.actions)) bad('actions');
    for (const [key, n] of Object.entries(d.actions)) {
      if (!(own(ACTIONS, key) || own(SEARCH, key)) || !isCount(n)) bad('actions');
      nav.actions.push([key, n]);
    }
  }
  return nav;
}

// Je Tabelle EINE Anweisung, die Zeilen als JSON-Liste (`json_each`) — so
// bleibt es bei fünf Abfragen, egal wie viele Seiten in der Meldung stehen.
const NAV_SQL = {
  pages: 'INSERT INTO seiten (tag, seite, n) SELECT ?1, json_extract(value, \'$[0]\'), ' +
    'json_extract(value, \'$[1]\') FROM json_each(?2) WHERE true ' +
    'ON CONFLICT (tag, seite) DO UPDATE SET n = n + excluded.n',
  entry: 'INSERT INTO seiten_wege (tag, seite, weg, n) SELECT ?1, json_extract(value, \'$[0]\'), ' +
    'json_extract(value, \'$[1]\'), json_extract(value, \'$[2]\') FROM json_each(?2) WHERE true ' +
    'ON CONFLICT (tag, seite, weg) DO UPDATE SET n = n + excluded.n',
  clicks: 'INSERT INTO seiten_klicks (tag, seite, klicks, n) SELECT ?1, json_extract(value, \'$[0]\'), ' +
    'json_extract(value, \'$[1]\'), json_extract(value, \'$[2]\') FROM json_each(?2) WHERE true ' +
    'ON CONFLICT (tag, seite, klicks) DO UPDATE SET n = n + excluded.n',
  misses: 'INSERT INTO seiten_fehlgriffe (tag, von, nach, n) SELECT ?1, json_extract(value, \'$[0]\'), ' +
    'json_extract(value, \'$[1]\'), json_extract(value, \'$[2]\') FROM json_each(?2) WHERE true ' +
    'ON CONFLICT (tag, von, nach) DO UPDATE SET n = n + excluded.n',
  actions: 'INSERT INTO seiten_handlungen (tag, handlung, n) SELECT ?1, json_extract(value, \'$[0]\'), ' +
    'json_extract(value, \'$[1]\') FROM json_each(?2) WHERE true ' +
    'ON CONFLICT (tag, handlung) DO UPDATE SET n = n + excluded.n',
};

export function navStatements(db, day, nav) {
  return Object.keys(NAV_SQL).filter((k) => nav[k].length)
    .map((k) => db.prepare(NAV_SQL[k]).bind(day, JSON.stringify(nav[k])));
}

// Die Tabellen ab 5.9. Jede Meldung zählt einmal in `meldungen_pause` und
// `meldungen_gruppe` (die Grundmenge für alle Anteile), dazu je genutzter
// Funktion einmal in `funktionen_nutzer`. Die Einrichtung nur bei Installationen
// bis MAX_SETUP_AGE Tage, mit der Zeile `_basis` als Grundmenge.
export const SETUP_BASE = '_basis';
const ADD = ' WHERE true ON CONFLICT DO UPDATE SET n = n + excluded.n';
const json2 = (i) => 'json_extract(value, \'$[' + i + ']\')';
export const NEW_TABLES = ['meldungen_pause', 'meldungen_gruppe', 'funktionen_nutzer', 'ereignisse', 'einrichtung', 'fenster'];

export function statements59(db, day, c) {
  const group = ageGroup(c.alter);
  const out = [
    db.prepare('INSERT INTO meldungen_pause (tag, pause, n) VALUES (?1, ?2, 1) ON CONFLICT DO UPDATE SET n = n + 1')
      .bind(day, c.neu.pause),
    db.prepare('INSERT INTO meldungen_gruppe (tag, gruppe, n) VALUES (?1, ?2, 1) ON CONFLICT DO UPDATE SET n = n + 1')
      .bind(day, group),
  ];
  if (c.funktionen.length) {
    out.push(db.prepare('INSERT INTO funktionen_nutzer (tag, funktion, gruppe, n) SELECT ?1, value, ?2, 1 FROM json_each(?3)' + ADD)
      .bind(day, group, JSON.stringify(c.funktionen)));
  }
  if (c.neu.ereignisse.length) {
    out.push(db.prepare('INSERT INTO ereignisse (tag, ereignis, n) SELECT ?1, ' + json2(0) + ', ' + json2(1) + ' FROM json_each(?2)' + ADD)
      .bind(day, JSON.stringify(c.neu.ereignisse)));
  }
  if (c.neu.fenster.length) {
    out.push(db.prepare('INSERT INTO fenster (tag, stufe, n) SELECT ?1, ' + json2(0) + ', ' + json2(1) + ' FROM json_each(?2)' + ADD)
      .bind(day, JSON.stringify(c.neu.fenster)));
  }
  if (c.neu.einrichtung !== null && c.alter !== null && c.alter <= MAX_SETUP_AGE) {
    out.push(db.prepare('INSERT INTO einrichtung (tag, schritt, n) SELECT ?1, value, 1 FROM json_each(?2)' + ADD)
      .bind(day, JSON.stringify([SETUP_BASE, ...c.neu.einrichtung])));
  }
  return out;
}

async function ping(request, env) {
  if (request.method !== 'POST') return answer(405, 'nur POST');
  if (!env.DB || !env.LIMIT) return answer(503, 'nicht eingerichtet');
  const ip = request.headers.get('cf-connecting-ip') || 'unbekannt';
  const { success } = await env.LIMIT.limit({ key: ip });
  if (!success) return answer(429, 'zu viele');
  let c;
  try {
    c = await check(request);
  } catch (e) {
    if (e && e.status) return answer(e.status, e.text);
    return answer(400, 'unlesbar');
  }
  // Der Tag kommt vom Worker (UTC), nicht vom Absender — eine falsch
  // gestellte Uhr soll nicht in der Vergangenheit zählen.
  const day = new Date().toISOString().slice(0, 10);
  const statements = [
    env.DB.prepare(
      'INSERT INTO tage (tag, version, system, land, n) VALUES (?1, ?2, ?3, ?4, 1) ' +
      'ON CONFLICT (tag, version, system, land) DO UPDATE SET n = n + 1'
    ).bind(day, c.version, c.system, country(request)),
  ];
  for (const [trait, value] of c.traits) {
    statements.push(env.DB.prepare(
      'INSERT INTO merkmale (tag, merkmal, wert, n) VALUES (?1, ?2, ?3, 1) ' +
      'ON CONFLICT (tag, merkmal, wert) DO UPDATE SET n = n + 1'
    ).bind(day, trait, value));
  }
  await env.DB.batch(statements);
  // ⚠ Getrennt und abgefangen: Fehlen die Seiten-Tabellen noch (schema.sql
  // nicht eingespielt), zählt die Installation trotzdem.
  if (c.alter !== null) {
    try {
      await env.DB.prepare(
        'INSERT INTO installationen_alter (tag, tage, n) VALUES (?1, ?2, 1) ' +
        'ON CONFLICT (tag, tage) DO UPDATE SET n = n + 1'
      ).bind(day, c.alter).run();
    } catch (e) {
      await store(env, 'fehler_alter', { ausnahme: String(e && e.message).slice(0, 200) }).catch(() => {});
    }
  }
  // Wiederkehr: wenn diese Meldung die erste ihrer Installation in einem Fenster
  // nach dem Start ist, +1 beim Starttag. Nur der Zähler, nie Alter oder Pause.
  // Der erste Tag, ab dem es Zähler gibt, wird einmal festgehalten.
  if (c.alter !== null) {
    try {
      const start = new Date(Date.parse(day + 'T00:00:00Z') - c.alter * 86400000).toISOString().slice(0, 10);
      const list = returnKeys(c.alter, c.neu.pause, versionAtLeast(c.version, AGE60_SINCE)).map((key) =>
        env.DB.prepare('INSERT INTO rueckkehr (start, fenster, n) VALUES (?1, ?2, 1) ON CONFLICT DO UPDATE SET n = n + 1')
          .bind(start, key));
      list.push(env.DB.prepare('INSERT INTO ablage (schluessel, inhalt, zeit) VALUES (?1, ?2, ?3) ON CONFLICT DO NOTHING')
        .bind('rueckkehr_ab', JSON.stringify(day), Date.now()));
      await env.DB.batch(list);
    } catch (e) {
      await store(env, 'fehler_rueckkehr', { ausnahme: String(e && e.message).slice(0, 200) }).catch(() => {});
    }
  }
  const nav = navStatements(env.DB, day, c.nav);
  if (nav.length) {
    try {
      await env.DB.batch(nav);
    } catch (e) {
      await store(env, 'fehler_seiten', { ausnahme: String(e && e.message).slice(0, 200) }).catch(() => {});
    }
  }
  // Ebenso die Tabellen ab 5.9: fehlen sie noch, zählt die Meldung oben trotzdem.
  try {
    await env.DB.batch(statements59(env.DB, day, c));
  } catch (e) {
    await store(env, 'fehler_59', { ausnahme: String(e && e.message).slice(0, 200) }).catch(() => {});
  }
  return new Response(null, { status: 204 });
}

// ------------------------------------------------------------ Access prüfen

function b64urlBytes(s) {
  const b = atob(s.replace(/-/g, '+').replace(/_/g, '/') + '==='.slice((s.length + 3) % 4));
  return Uint8Array.from(b, (ch) => ch.charCodeAt(0));
}

function b64urlJson(s) {
  return JSON.parse(new TextDecoder().decode(b64urlBytes(s)));
}

// Gibt die geprüften Angaben des Zeichens zurück oder null. Jede Prüfung
// muss bestehen; fehlt eine Einstellung, ist die Antwort null (Tür zu).
export async function verifyAccess(request, env, fetchCerts = fetch) {
  const team = env.TEAM_DOMAIN || '';
  const aud = env.POLICY_AUD || '';
  if (!/^[a-z0-9-]+\.cloudflareaccess\.com$/.test(team) || !aud) return null;
  const token = request.headers.get('cf-access-jwt-assertion') || '';
  const parts = token.split('.');
  if (parts.length !== 3) return null;
  let head, claims;
  try {
    head = b64urlJson(parts[0]);
    claims = b64urlJson(parts[1]);
  } catch (e) {
    return null;
  }
  if (head.alg !== 'RS256' || !head.kid) return null;
  let keys;
  try {
    const r = await fetchCerts(`https://${team}/cdn-cgi/access/certs`);
    keys = (await r.json()).keys || [];
  } catch (e) {
    return null;
  }
  const jwk = keys.find((k) => k.kid === head.kid);
  if (!jwk) return null;
  let ok = false;
  try {
    const key = await crypto.subtle.importKey(
      'jwk', jwk, { name: 'RSASSA-PKCS1-v1_5', hash: 'SHA-256' }, false, ['verify']);
    ok = await crypto.subtle.verify(
      'RSASSA-PKCS1-v1_5', key, b64urlBytes(parts[2]),
      new TextEncoder().encode(`${parts[0]}.${parts[1]}`));
  } catch (e) {
    return null;
  }
  if (!ok) return null;
  const now = Math.floor(Date.now() / 1000);
  const auds = Array.isArray(claims.aud) ? claims.aud : [claims.aud];
  if (!auds.includes(aud)) return null;
  if (claims.iss !== `https://${team}`) return null;
  if (typeof claims.exp !== 'number' || claims.exp < now) return null;
  if (typeof claims.nbf === 'number' && claims.nbf > now + 60) return null;
  return claims;
}

// Übersicht und Daten: nur die Mail aus ERLAUBTE_MAIL. `/export` zusätzlich
// das Access-Dienst-Zeichen mit der Client-ID aus SERVICE_ID.
export function allowed(claims, env, path) {
  const mail = (env.ERLAUBTE_MAIL || '').trim().toLowerCase();
  if (mail && String(claims.email || '').toLowerCase() === mail) return true;
  const service = (env.SERVICE_ID || '').trim();
  return path === '/export' && !!service && claims.common_name === service;
}

// ------------------------------------------------------------ Übersicht

// GitHub-Downloads je Version. ⚠⚠ Ohne Anmeldung erlaubt GitHub 60 Abrufe je
// Stunde und Absender-Adresse — und Cloudflare-Worker teilen sich ihre
// Adressen mit vielen anderen. Ohne Vorsorge steht dann plötzlich 0 Downloads
// da, die Seite ist leer. Deshalb:
//   1. Höchstens einmal je Minute wird GitHub überhaupt gefragt.
//   2. Mit ETag (Abfrage auf Änderung) — eine 304-Antwort zählt bei
//      GitHub NICHT gegen die Grenze.
//   3. Scheitert der Abruf, gelten die zuletzt gespeicherten Zahlen weiter —
//      mit ihrer Uhrzeit, damit die Seite nicht lügt.
// Abgelegt in der Tabelle `ablage` (schluessel, inhalt, zeit).
const DL_MAX_AGE = 60 * 1000;

async function stored(env, key) {
  try {
    const { results } = await env.DB.prepare('SELECT inhalt, zeit FROM ablage WHERE schluessel = ?1').bind(key).all();
    const row = results && results[0];
    return row && row.inhalt ? { data: JSON.parse(row.inhalt), zeit: row.zeit } : null;
  } catch (e) {
    return null;
  }
}

async function store(env, key, data, zeit = Date.now()) {
  await env.DB.prepare(
    'INSERT INTO ablage (schluessel, inhalt, zeit) VALUES (?1, ?2, ?3) ' +
    'ON CONFLICT (schluessel) DO UPDATE SET inhalt = ?2, zeit = ?3'
  ).bind(key, JSON.stringify(data), zeit).run();
}

function compact(rel) {
  return {
    tag: rel.tag_name,
    am: String(rel.published_at || '').slice(0, 10),
    vorab: !!rel.prerelease,
    windows: (rel.assets || []).filter((a) => a.name.endsWith('.exe')).reduce((s, a) => s + a.download_count, 0),
    linux: (rel.assets || []).filter((a) => a.name.endsWith('.AppImage')).reduce((s, a) => s + a.download_count, 0),
    // The fetches of `aktiv.json`: one per installation and day. null = the release does not have the file.
    aktiv: (rel.assets || []).filter((a) => a.name === 'aktiv.json').map((a) => a.download_count)[0] ?? null,
  };
}

// The day a count belongs to. The run shortly after midnight (UTC) still closes the day before: a day then
// reaches from about 00:17 to 00:17, and its last count holds the fetches just before midnight too.
const countDay = (now) => new Date(now - 3600000).toISOString().slice(0, 10);

// Active per day and version from the counts: the difference to the count before. Incomplete are the first count
// of a version (everything since it came out), a day after a gap (it holds several days) and a count below the one
// before (the file was replaced, GitHub counts anew). `laeuft`: the day is still open.
export function activePerDay(rows, now = Date.now()) {
  const before = {};
  const out = [];
  for (const r of [...rows].sort((a, b) => a.tag.localeCompare(b.tag))) {
    const prev = before[r.version];
    before[r.version] = r;
    let n = r.stand, hinweis = 'erster Stand, unvollständig';
    if (prev && r.stand < prev.stand) hinweis = 'Zähler neu begonnen, unvollständig';
    else if (prev) {
      n = r.stand - prev.stand;
      const gap = Date.parse(r.tag) - Date.parse(prev.tag) > 86400000;
      hinweis = gap ? 'mehrere Tage zusammen, unvollständig' : '';
    }
    out.push({ tag: r.tag, version: r.version, n, hinweis, laeuft: r.tag === countDay(now) });
  }
  return out;
}

export async function downloads(env, now = Date.now()) {
  const last = await stored(env, 'downloads');
  if (last && now - last.zeit < DL_MAX_AGE) return { liste: last.data, stand: last.zeit, alt: false };
  try {
    const all = [];
    for (let page = 1; page <= 10; page++) {
      const before = await stored(env, 'seite:' + page);
      const headers = { 'user-agent': 'versekit-statistik', accept: 'application/vnd.github+json' };
      // Ohne Zeichen gilt die Grenze von 60 Abrufen je Stunde und Absender-IP,
      // und Worker teilen sich ihre IPs — mit Zeichen sind es 5000 je Stunde.
      if (env.GITHUB_TOKEN) headers.authorization = 'Bearer ' + env.GITHUB_TOKEN;
      if (before && before.data.etag) headers['if-none-match'] = before.data.etag;
      const r = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=100&page=${page}`, { headers });
      let rows, count;
      if (r.status === 304 && before) {
        rows = before.data.rows; count = before.data.count;
      } else if (r.ok) {
        const batch = await r.json();
        rows = batch.map(compact); count = batch.length;
        await store(env, 'seite:' + page, { etag: r.headers.get('etag') || '', rows, count });
      } else {
        // Den Grund festhalten — sonst bleibt eine fehlende GitHub-Antwort ein Rätsel.
        await store(env, 'fehler', { status: r.status,
          rest: r.headers.get('x-ratelimit-remaining'), grenze: r.headers.get('x-ratelimit-limit'),
          text: (await r.text()).slice(0, 200) }).catch(() => {});
        throw new Error('GitHub ' + r.status);
      }
      all.push(...rows);
      if (count < 100) break;
    }
    // ⚠ Mit `now`, nicht der Uhr: Die Minutensperre oben vergleicht gegen
    // genau diesen Wert.
    await store(env, 'downloads', all, now);
    return { liste: all, stand: now, alt: false };
  } catch (e) {
    if (!String(e && e.message).startsWith('GitHub ')) {
      await store(env, 'fehler', { ausnahme: String(e && e.message).slice(0, 200) }).catch(() => {});
    }
    return last ? { liste: last.data, stand: last.zeit, alt: true } : { liste: [], stand: null, alt: true };
  }
}

async function data(env, ctx, days) {
  const since = new Date(Date.now() - days * 86400000).toISOString().slice(0, 10);
  // Für den Vergleich mit dem Vorzeitraum: Tage, Merkmale, Kurzlinks und die
  // Tabellen ab 5.9 reichen doppelt so weit zurück wie der Zeitraum.
  const since2 = new Date(Date.now() - 2 * days * 86400000).toISOString().slice(0, 10);
  const [t, m, dl, links] = await Promise.all([
    env.DB.prepare('SELECT tag, version, system, land, n FROM tage WHERE tag >= ?1').bind(since2).all(),
    env.DB.prepare('SELECT tag, merkmal, wert, n FROM merkmale WHERE tag >= ?1').bind(since2).all(),
    downloads(env),
    env.DB.prepare('SELECT tag, system, land, n FROM downloads WHERE tag >= ?1').bind(since2).all(),
  ]);
  // Fehlen die Tabellen ab 5.9 noch, bleiben ihre Blöcke leer statt der Seite.
  // Die Pausen mindestens 31 Tage zurück: „verschiedene Nutzer in 30 Tagen“
  // steht auch beim Zeitraum 7 Tage da. Funktionen und ihre Grundmenge
  // mindestens 12 Wochen: der Wochenverlauf einer Funktion hängt nicht am Zeitraum.
  const back = (n) => new Date(Date.now() - n * 86400000).toISOString().slice(0, 10);
  const reach = { meldungen_pause: back(31), meldungen_gruppe: back(84), funktionen_nutzer: back(84) };
  const fresh = await Promise.all(NEW_TABLES.map((table) =>
    env.DB.prepare(`SELECT * FROM ${table} WHERE tag >= ?1`)
      .bind(reach[table] && reach[table] < since2 ? reach[table] : since2).all()
      .then((r) => r.results || []).catch(() => [])));
  const [bestand, verlauf] = await Promise.all([
    env.DB.prepare('SELECT version, windows, linux, gesamt, veroeffentlicht, vorab, zuletzt FROM download_bestand').all(),
    env.DB.prepare('SELECT * FROM download_verlauf ORDER BY tag').all(),
  ]);
  // Fehlen die Seiten-Tabellen noch, bleiben die Blöcke leer statt der Seite.
  const nav = await Promise.all(NAV_TABLES.map((table) =>
    env.DB.prepare(`SELECT * FROM ${table} WHERE tag >= ?1`).bind(since).all()
      .then((r) => r.results || []).catch(() => [])));
  // Für den Block „Wie läuft VerseKit?" und die Wochenkurve: unabhängig vom
  // gewählten Zeitraum. Je Tag nur die Summe (eine Zeile je Tag, auch über
  // Jahre klein); Alter und Kanäle nur die letzten Wochen, mehr braucht der
  // Vergleich mit der Vorwoche nicht.
  // Das Alter zusätzlich so weit zurück, dass jede Startwoche im Zeitraum ihren
  // Tag 30 findet (Tabelle „Bleiben sie?“).
  const recent = new Date(Date.now() - SUCCESS_DAYS * 86400000).toISOString().slice(0, 10);
  // Und mindestens den ganzen Vorzeitraum, für Neue und Bleiben im Vergleich.
  const agesSince = new Date(Date.now() - Math.max(SUCCESS_DAYS, 2 * days, days + COHORT_DAYS) * 86400000).toISOString().slice(0, 10);
  // Die Download-Kanäle reichen mindestens so weit zurück wie der gewählte
  // Zeitraum: die Liste „Herkunft" zeigt den ganzen Zeitraum, die Wochenzahl
  // oben braucht nur die letzten Tage. Die Besuche reichen genauso weit, damit
  // beide Spalten der Herkunft denselben Zeitraum zeigen. Beide Abfragen holen
  // höchstens MAX_ROWS Zeilen, die größten zuerst (je Tag gibt es dank
  // countChannel ohnehin höchstens 31).
  const channelsSince = since < recent ? since : recent;
  const [sums, ages, refs, visits, comeback, comebackFrom] = await Promise.all([
    env.DB.prepare('SELECT tag, SUM(n) AS n FROM tage GROUP BY tag ORDER BY tag').all()
      .then((r) => r.results || []).catch(() => []),
    env.DB.prepare('SELECT tag, tage, n FROM installationen_alter WHERE tag >= ?1').bind(agesSince).all()
      .then((r) => r.results || []).catch(() => []),
    env.DB.prepare('SELECT tag, kanal, n FROM downloads_kanal WHERE tag >= ?1 ORDER BY n DESC LIMIT ?2')
      .bind(channelsSince, MAX_ROWS).all().then((r) => r.results || []).catch(() => []),
    env.DB.prepare('SELECT tag, kanal, n FROM besuche WHERE tag >= ?1 ORDER BY n DESC LIMIT ?2')
      .bind(channelsSince, MAX_ROWS).all().then((r) => r.results || []).catch(() => []),
    env.DB.prepare('SELECT start, fenster, n FROM rueckkehr WHERE start >= ?1').bind(agesSince).all()
      .then((r) => r.results || []).catch(() => []),
    stored(env, 'rueckkehr_ab').then((r) => (r && typeof r.data === 'string' ? r.data : null)),
  ]);
  const github = await trafficData(env, since2);
  const staende = await env.DB.prepare('SELECT tag, version, stand FROM aktiv_stand').all()
    .then((r) => r.results || []).catch(() => []);
  // Over all counts, so that nothing at the start of the period passes for a first one.
  const aktive = activePerDay(staende.filter((r) => Number.isInteger(r.stand))).filter((r) => r.tag >= since2);
  return { github, aktive, tage: t.results || [], merkmale: m.results || [], downloads: dl.liste,
           downloads_stand: dl.stand, downloads_alt: dl.alt, kurzlinks: links.results || [],
           bestand: bestand.results || [], verlauf: verlauf.results || [],
           seiten: nav[0], seiten_wege: nav[1], seiten_klicks: nav[2], seiten_fehlgriffe: nav[3],
           seiten_handlungen: nav[4], tage_summe: sums, alter: ages, kanaele: refs, besuche: visits,
           zeitraum: days, meldungen_pause: fresh[0], meldungen_gruppe: fresh[1], funktionen_nutzer: fresh[2],
           ereignisse: fresh[3], einrichtung: fresh[4], fenster: fresh[5],
           rueckkehr: comeback, rueckkehr_ab: comebackFrom };
}

// Wie weit „Alter" und „Kanäle" zurückreichen: drei Wochen für das Bleiben
// (Neue der Vorwoche plus 7 Tage) und etwas Luft. Für die Startwochen zusätzlich
// 31 Tage vor dem Zeitraum (Tag 30 plus der laufende Tag).
const SUCCESS_DAYS = 35;
const COHORT_DAYS = 60;

const NAV_TABLES = ['seiten', 'seiten_wege', 'seiten_klicks', 'seiten_fehlgriffe', 'seiten_handlungen'];

// ------------------------------------------------------------ Kurzlinks

const SHORT_HOSTS = ['xharig.com', 'www.xharig.com'];
const SHORT_LINKS = {
  '/windows': { system: 'windows',
    target: `https://github.com/${REPO}/releases/latest/download/VerseKit-Setup.exe` },
  '/linux': { system: 'linux',
    target: `https://github.com/${REPO}/releases/latest/download/VerseKit-x86_64.AppImage` },
};
// Wer einen Link nur ansieht, lädt nichts herunter: Vorschau-Roboter (Discord
// ruft jeden geposteten Link selbst ab), Suchmaschinen, Kommandozeilen-Werkzeuge.
const NOT_A_PERSON = /bot|crawl|spider|slurp|preview|facebookexternalhit|embed|discord|telegram|whatsapp|skype|slack|curl|wget|python|go-http|java|okhttp|headless/i;

export function countsAsDownload(request) {
  if (request.method !== 'GET') return false;
  const agent = request.headers.get('user-agent') || '';
  return agent.length > 0 && !NOT_A_PERSON.test(agent);
}

// Das Kanal-Kennzeichen am Kurzlink (`xharig.com/windows?ref=discord`) oder
// null. Nur Kleinbuchstaben a–z, höchstens 20 Zeichen; alles andere wird
// verworfen (der Download zählt dann ohne Kanal).
export function channel(request) {
  const ref = new URL(request.url).searchParams.get('ref');
  return ref !== null && REF_RE.test(ref) ? ref : null;
}

// Je Tag höchstens MAX_CHANNELS verschiedene Kanäle: jeder gültige Name wäre
// sonst eine neue Zeile, und die Mengenbremse greift nur je Adresse. Gibt es an
// dem Tag schon so viele, zählt ein NEUER Name unter `sonstige`; ein Kanal, der
// an dem Tag schon steht, zählt weiter unter seinem Namen. Eine einzige
// Anweisung, damit zwei gleichzeitige Meldungen die Grenze nicht umgehen.
// `table` kommt nur aus dem Code (downloads_kanal, besuche), nie aus der Anfrage.
export const MAX_CHANNELS = 30;
export const OTHER_CHANNEL = 'sonstige';
export const MAX_ROWS = 500;

export function countChannel(db, table, day, kanal) {
  return db.prepare(
    `INSERT INTO ${table} (tag, kanal, n) SELECT ?1, CASE ` +
    `WHEN ?2 = ?3 OR EXISTS (SELECT 1 FROM ${table} WHERE tag = ?1 AND kanal = ?2) ` +
    `OR (SELECT COUNT(*) FROM ${table} WHERE tag = ?1 AND kanal <> ?3) < ?4 ` +
    `THEN ?2 ELSE ?3 END, 1 WHERE true ` +
    'ON CONFLICT (tag, kanal) DO UPDATE SET n = n + 1'
  ).bind(day, kanal, OTHER_CHANNEL, MAX_CHANNELS).run();
}

async function countDownload(request, env, link) {
  if (!env.DB || !env.LIMIT || !countsAsDownload(request)) return;
  // Dieselbe Adresse mehrfach in kurzer Zeit (Doppelklick, Abbruch und neu)
  // zählt einmal — die Bremse ist dieselbe wie bei der Meldung.
  const ip = request.headers.get('cf-connecting-ip') || 'unbekannt';
  const { success } = await env.LIMIT.limit({ key: 'dl:' + ip });
  if (!success) return;
  const day = new Date().toISOString().slice(0, 10);
  await env.DB.prepare(
    'INSERT INTO downloads (tag, system, land, n) VALUES (?1, ?2, ?3, 1) ' +
    'ON CONFLICT (tag, system, land) DO UPDATE SET n = n + 1'
  ).bind(day, link.system, country(request)).run();
  const kanal = channel(request);
  if (kanal) {
    // Abgefangen: fehlt die Tabelle noch, zählt der Download oben trotzdem.
    await countChannel(env.DB, 'downloads_kanal', day, kanal).catch(() => {});
  }
}

// ------------------------------------------------------------ Besuche

// `GET /besuch?ref=<kanal>`: die Webseite meldet einmal beim Laden, dass
// jemand über einen gekennzeichneten Link kam (`versekit.xharig.com/?ref=pipeline`).
// Gezählt wird je Tag und Kanal, sonst nichts: keine Adresse, keine Kennung,
// kein Land. Roboter zählen nicht (wie bei den Downloads), dieselbe Adresse
// mehrfach in kurzer Zeit zählt einmal. Die Antwort ist immer leer; ein
// kaputter Zähler fällt dem Besucher nicht auf.
async function visit(request, env) {
  if (request.method !== 'GET') return answer(405, 'nur GET');
  if (!env.DB || !env.LIMIT) return answer(503, 'nicht eingerichtet');
  const kanal = channel(request);
  if (!kanal) return answer(400, 'ref');
  if (!countsAsDownload(request)) return new Response(null, { status: 204, headers: { 'cache-control': 'no-store' } });
  try {
    const ip = request.headers.get('cf-connecting-ip') || 'unbekannt';
    const { success } = await env.LIMIT.limit({ key: 'besuch:' + ip });
    if (success) {
      const day = new Date().toISOString().slice(0, 10);
      await countChannel(env.DB, 'besuche', day, kanal);
    }
  } catch (e) {
    // fehlt die Tabelle noch oder klemmt die Datenbank: nichts zählen, nichts melden
  }
  return new Response(null, { status: 204, headers: { 'cache-control': 'no-store' } });
}

function shortLink(request, env, ctx, link) {
  // ⚠ Die Weiterleitung kommt IMMER und sofort — gezählt wird nebenher. Ein
  // klemmender Zähler darf keinen Download verhindern.
  const counting = countDownload(request, env, link).catch(() => {});
  if (ctx && ctx.waitUntil) ctx.waitUntil(counting);
  return new Response(null, {
    status: 302,
    headers: { location: link.target, 'cache-control': 'no-store', 'referrer-policy': 'no-referrer' },
  });
}

// ------------------------------------------------------------ Mitschreiben

// Stündlich (Zeitplan in wrangler.toml): je Version den höchsten je
// gesehenen Stand festhalten und die Tageszeile schreiben bzw. überschreiben.
// Scheitert ein Lauf, holt der nächste ihn nach. Gelöschte Releases
// bleiben so erhalten. ⚠ Kommen keine FRISCHEN Zahlen (GitHub sperrt), wird
// nichts geschrieben und laut abgebrochen — ein alter Stand als Tageszeile
// sähe aus, als sei heute nichts heruntergeladen worden.
export async function snapshot(env, now = Date.now()) {
  const dl = await downloads(env, now);
  if (dl.alt || !dl.liste.length) throw new Error('keine frischen GitHub-Zahlen');
  const day = new Date(now).toISOString().slice(0, 10);
  await env.DB.batch(dl.liste.map((r) => env.DB.prepare(
    'INSERT INTO download_bestand (version, windows, linux, gesamt, veroeffentlicht, vorab, erstmals, zuletzt) ' +
    'VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7) ON CONFLICT (version) DO UPDATE SET ' +
    'windows = MAX(windows, ?2), linux = MAX(linux, ?3), gesamt = MAX(gesamt, ?4), ' +
    'veroeffentlicht = COALESCE(veroeffentlicht, ?5), vorab = ?6, zuletzt = ?7'
  ).bind(r.tag, r.windows, r.linux, r.windows + r.linux, r.am, r.vorab ? 1 : 0, day)));
  const { results } = await env.DB.prepare(
    'SELECT COUNT(*) AS n, SUM(gesamt) AS je FROM download_bestand').all();
  const row = (results && results[0]) || { n: 0, je: 0 };
  // On its own: while the table is missing, the downloads are still recorded.
  const counted = dl.liste.filter((r) => Number.isInteger(r.aktiv));
  if (counted.length) {
    await env.DB.batch(counted.map((r) => env.DB.prepare(
      'INSERT INTO aktiv_stand (tag, version, stand) VALUES (?1, ?2, ?3) ' +
      'ON CONFLICT (tag, version) DO UPDATE SET stand = ?3'
    ).bind(countDay(now), r.tag, r.aktiv))).catch(() => {});
  }
  const win = dl.liste.reduce((a, r) => a + r.windows, 0);
  const lin = dl.liste.reduce((a, r) => a + r.linux, 0);
  await env.DB.prepare(
    'INSERT INTO download_verlauf (tag, aktiv, je_gesehen, windows, linux, releases_aktiv, releases_je) ' +
    'VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) ON CONFLICT (tag) DO UPDATE SET aktiv = ?2, ' +
    'je_gesehen = ?3, windows = ?4, linux = ?5, releases_aktiv = ?6, releases_je = ?7'
  ).bind(day, win + lin, row.je || 0, win, lin, dl.liste.length, row.n || 0).run();
  return { tag: day, aktiv: win + lin, je_gesehen: row.je || 0 };
}

// ------------------------------------------------------------ GitHub-Besucher

// Einmal am Tag (UTC): Aufrufe je Tag, Quellen und meistbesuchte Seiten des
// Repos. GitHub hält nur 14 Tage vor. Braucht das Geheimnis
// GITHUB_TRAFFIC_TOKEN (Recht „Administration: Read-only“, nur dieses Repo);
// ohne es geschieht nichts. Scheitert einer der drei Abrufe, wird nichts
// geschrieben und der nächste stündliche Lauf versucht es wieder.
const TRAFFIC = {
  tage: 'views',
  quelle: 'popular/referrers',
  seite: 'popular/paths',
};

const isTotal = (n) => Number.isInteger(n) && n >= 0;

// Die Antworten von GitHub als Zeilen; wirft, wenn die Form nicht passt.
export function trafficRows(views, referrers, paths) {
  const fail = () => { throw new Error('unbekannte Antwort'); };
  const row = (name, r) => {
    if (!r || typeof name !== 'string' || !name || !isTotal(r.count) || !isTotal(r.uniques)) fail();
    return [name.slice(0, 200), r.count, r.uniques];
  };
  if (!views || !Array.isArray(views.views) || !Array.isArray(referrers) || !Array.isArray(paths)) fail();
  return {
    tage: views.views.map((v) => {
      const day = String(v && v.timestamp).slice(0, 10);
      if (!/^\d{4}-\d{2}-\d{2}$/.test(day)) fail();
      return row(day, v);
    }),
    quelle: referrers.map((r) => row(r && r.referrer, r)),
    seite: paths.map((r) => row(r && r.path, r)),
  };
}

async function trafficAnswer(env, path) {
  const r = await fetch(`https://api.github.com/repos/${REPO}/traffic/${path}`, { headers: {
    'user-agent': 'versekit-statistik', accept: 'application/vnd.github+json',
    'x-github-api-version': '2022-11-28', authorization: 'Bearer ' + env.GITHUB_TRAFFIC_TOKEN,
  } });
  if (!r.ok) {
    // GitHub names the reason in the text and the permission it asks for in a header.
    throw Object.assign(new Error('GitHub ' + r.status), { status: r.status, pfad: path,
      recht: r.headers.get('x-accepted-github-permissions'), rest: r.headers.get('x-ratelimit-remaining'),
      text: (await r.text().catch(() => '')).slice(0, 200) });
  }
  return r.json();
}

export async function traffic(env, now = Date.now()) {
  if (!env.GITHUB_TRAFFIC_TOKEN) return 'kein Schlüssel';
  const day = new Date(now).toISOString().slice(0, 10);
  const last = await stored(env, 'github_zuletzt');
  if (last && last.data === day) return 'schon geholt';
  try {
    const rows = trafficRows(await trafficAnswer(env, TRAFFIC.tage), await trafficAnswer(env, TRAFFIC.quelle),
      await trafficAnswer(env, TRAFFIC.seite));
    const list = rows.tage.map(([tag, aufrufe, personen]) => env.DB.prepare(
      'INSERT INTO github_tage (tag, aufrufe, personen) VALUES (?1, ?2, ?3) ' +
      'ON CONFLICT (tag) DO UPDATE SET aufrufe = ?2, personen = ?3').bind(tag, aufrufe, personen));
    list.push(env.DB.prepare('DELETE FROM github_herkunft WHERE tag = ?1').bind(day));
    for (const art of ['quelle', 'seite']) {
      for (const [name, aufrufe, personen] of rows[art]) {
        list.push(env.DB.prepare(
          'INSERT INTO github_herkunft (tag, art, name, aufrufe, personen) VALUES (?1, ?2, ?3, ?4, ?5) ' +
          'ON CONFLICT (tag, art, name) DO UPDATE SET aufrufe = ?4, personen = ?5'
        ).bind(day, art, name, aufrufe, personen));
      }
    }
    list.push(env.DB.prepare(
      'INSERT INTO ablage (schluessel, inhalt, zeit) VALUES (?1, ?2, ?3) ' +
      'ON CONFLICT (schluessel) DO UPDATE SET inhalt = ?2, zeit = ?3'
    ).bind('github_zuletzt', JSON.stringify(day), now));
    list.push(env.DB.prepare('DELETE FROM ablage WHERE schluessel = ?1').bind('fehler_github'));
    await env.DB.batch(list);
    return 'geholt';
  } catch (e) {
    await store(env, 'fehler_github', e && e.status
      ? { status: e.status, pfad: e.pfad, recht: e.recht, rest: e.rest, text: e.text } : { ausnahme: String(e && e.message).slice(0, 200) }, now).catch(() => {});
    throw e;
  }
}

// Für die Übersicht: die Tage ab `since`, die Quellen und Seiten des jüngsten
// Abrufs und der Stand des Abrufs. Fehlen die Tabellen noch, bleibt es leer.
async function trafficData(env, since) {
  const all = (statement) => statement.all().then((r) => r.results || []).catch(() => []);
  const [tage, herkunft, zuletzt, fehler] = await Promise.all([
    all(env.DB.prepare('SELECT tag, aufrufe, personen FROM github_tage WHERE tag >= ?1 ORDER BY tag').bind(since)),
    all(env.DB.prepare('SELECT tag, art, name, aufrufe, personen FROM github_herkunft ' +
      'WHERE tag = (SELECT MAX(tag) FROM github_herkunft) ORDER BY aufrufe DESC, name')),
    stored(env, 'github_zuletzt'),
    stored(env, 'fehler_github'),
  ]);
  return { schluessel: !!env.GITHUB_TRAFFIC_TOKEN, tage, herkunft,
           zuletzt: zuletzt && typeof zuletzt.data === 'string' ? zuletzt.data : null,
           fehler: fehler ? Number(fehler.data.status) || 0 : null };
}

// Alles, was die Datenbank weiß — für die Sicherung beim Feierabend.
async function exportAll(env) {
  const tables = ['tage', 'merkmale', 'downloads', 'download_bestand', 'download_verlauf'];
  const out = { erstellt: new Date().toISOString() };
  for (const t of tables) {
    out[t] = (await env.DB.prepare('SELECT * FROM ' + t).all()).results || [];
  }
  for (const t of ['aktiv_stand', ...NAV_TABLES, 'installationen_alter', 'rueckkehr', ...NEW_TABLES, 'github_tage', 'github_herkunft']) {
    out[t] = await env.DB.prepare('SELECT * FROM ' + t).all()
      .then((r) => r.results || []).catch(() => []);
  }
  // Die Kanal-Tabellen wachsen mit Namen aus dem Netz: nur die größten Zeilen.
  for (const t of ['downloads_kanal', 'besuche']) {
    out[t] = await env.DB.prepare('SELECT * FROM ' + t + ' ORDER BY n DESC LIMIT ?1').bind(MAX_ROWS).all()
      .then((r) => r.results || []).catch(() => []);
  }
  return out;
}

const SECURITY = {
  'cache-control': 'no-store',
  'x-frame-options': 'DENY',
  'x-content-type-options': 'nosniff',
  'referrer-policy': 'no-referrer',
  'cross-origin-opener-policy': 'same-origin',
  'permissions-policy': 'camera=(), microphone=(), geolocation=()',
};

async function stats(request, env, ctx, verify) {
  if (request.method !== 'GET') return answer(405, 'nur GET');
  if (!env.DB) return answer(503, 'nicht eingerichtet');
  const who = await verify(request, env);
  const url = new URL(request.url);
  if (!who || !allowed(who, env, url.pathname)) return answer(403, 'kein Zugang');
  if (url.pathname === '/export') {
    return new Response(JSON.stringify(await exportAll(env)), {
      headers: { 'content-type': 'application/json; charset=utf-8', ...SECURITY },
    });
  }
  if (url.pathname === '/daten') {
    const days = Math.min(MAX_DAYS, Math.max(1, Number(url.searchParams.get('tage')) || 120));
    return new Response(JSON.stringify(await data(env, ctx, days)), {
      headers: { 'content-type': 'application/json; charset=utf-8', ...SECURITY },
    });
  }
  if (url.pathname !== '/') return answer(404, 'nicht hier');
  const nonce = crypto.randomUUID().replace(/-/g, '');
  return new Response(dashboardHtml(nonce), {
    headers: {
      'content-type': 'text/html; charset=utf-8',
      'content-security-policy':
        `default-src 'none'; script-src 'nonce-${nonce}'; style-src 'nonce-${nonce}'; ` +
        "connect-src 'self'; img-src 'self' data:; font-src data:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
      ...SECURITY,
    },
  });
}

export default {
  async scheduled(event, env, ctx) {
    // Getrennt: Scheitert das eine, läuft das andere trotzdem.
    ctx.waitUntil(snapshot(env));
    ctx.waitUntil(traffic(env));
  },
  async fetch(request, env, ctx, verify = verifyAccess) {
    const url = new URL(request.url);
    // ⚠ Die Übersicht NUR unter ihrer eigenen Adresse — dort sitzt Access
    // davor. Über workers.dev oder nutzung-versekit.xharig.com gibt es sie nicht.
    if (url.hostname === STATS_HOST) return stats(request, env, ctx, verify);
    // ⚠ Wie die frühere Weiterleitungsregel: mit und ohne `www.`, mit und ohne
    // Schrägstrich am Ende. Sonst liefe `www.xharig.com/windows/` ins Leere.
    const shortPath = url.pathname.replace(/\/+$/, '');
    if (SHORT_HOSTS.includes(url.hostname) && SHORT_LINKS[shortPath]) {
      return shortLink(request, env, ctx, SHORT_LINKS[shortPath]);
    }
    // The routes end in `*` so that `?ref=` reaches the worker; any other path
    // they catch on the website (`/windowsxyz`) goes on to the website itself.
    if (SHORT_HOSTS.includes(url.hostname)) return fetch(request);
    if (url.pathname === '/ping') return ping(request, env);
    if (url.pathname === '/besuch') return visit(request, env);
    return answer(404, 'nicht hier');
  },
};
