// Prüfung des Nutzungs-Workers mit Node (node --test). Keine echte Datenbank,
// kein echtes Access: `DB` wird untergeschoben, und für Access erzeugt die
// Prüfung einen eigenen RSA-Schlüssel und unterschreibt echte Zeichen. Jede
// Gruppe beginnt mit einer Vorbedingung, die durchgehen MUSS — sonst wäre
// jedes „abgelehnt" geschenkt.
import test from 'node:test';
import assert from 'node:assert/strict';
import worker, { verifyAccess } from './worker.js';

const TEAM = 'probe.cloudflareaccess.com';
const AUD = 'aud-probe-123';
const MAIL = 'probe@example.org';  // privacy-ok: erfundene Adresse, nur fuer den Test

function fakeDb(rows = { tage: [], merkmale: [] }) {
  const calls = [];
  const stmt = (sql) => ({
    all: async () => ({ results: [] }),
    bind(...args) {
      return {
        sql, args,
        run: async () => { calls.push({ sql, args }); return {}; },
        all: async () => ({ results: /FROM merkmale/.test(sql) ? rows.merkmale : rows.tage }),
      };
    },
  });
  return { calls, prepare: stmt, batch: async (list) => { for (const s of list) calls.push({ sql: s.sql, args: s.args }); return []; } };
}

function env0() { return { LIMIT: { limit: async () => ({ success: true }) }, TEAM_DOMAIN: TEAM, POLICY_AUD: AUD, ERLAUBTE_MAIL: MAIL }; }
function env(extra = {}) {
  return { DB: fakeDb(), LIMIT: { limit: async () => ({ success: true }) },
           TEAM_DOMAIN: TEAM, POLICY_AUD: AUD, ERLAUBTE_MAIL: MAIL, ...extra };
}

const FULL = { v: '3.65.0', os: 'windows', ui: 'de', game: 'en', rc: false,
               mods: ['handel', 'schiffe'], overlay: 'popup', autostart: true,
               update: false };

function ping(body, { cf = { country: 'DE', city: 'Berlin', latitude: '52.5' }, host = 'nutzung-versekit.xharig.com', method = 'POST' } = {}) {
  const req = new Request(`https://${host}/ping`, {
    method,
    body: method === 'POST' ? (typeof body === 'string' ? body : JSON.stringify(body)) : undefined,
    headers: { 'cf-connecting-ip': '203.0.113.7' },
  });
  Object.defineProperty(req, 'cf', { value: cf });
  return req;
}

// ---------------------------------------------------------------- Meldung

test('Vorbedingung: eine vollständige Meldung wird gezählt', async () => {
  const e = env();
  const r = await worker.fetch(ping(FULL), e);
  assert.equal(r.status, 204);
  const tage = e.DB.calls.filter((c) => /INTO tage/.test(c.sql));
  const merk = e.DB.calls.filter((c) => /INTO merkmale/.test(c.sql)).map((c) => c.args.slice(1).join('='));
  assert.equal(tage.length, 1);
  assert.deepEqual(tage[0].args.slice(1), ['3.65.0', 'windows', 'DE']);
  assert.deepEqual(merk.sort(), ['autostart=ja', 'game=en', 'mod=handel', 'mod=schiffe',
                                 'overlay=popup', 'rc=nein', 'ui=de', 'update=nein']);
});

test('Plugins: verbunden ja/nein und die Fassung des Stream-Deck-Plugins werden je für sich gezählt, ohne Kennung', async () => {
  const merkmale = async (extra) => {
    const e = env();
    const r = await worker.fetch(ping({ ...FULL, ...extra }), e);
    assert.equal(r.status, 204, JSON.stringify(extra));
    return e.DB.calls.filter((c) => /INTO merkmale/.test(c.sql)).map((c) => c.args.slice(1).join('=')).sort();
  };
  const plugins = (list) => list.filter((m) => /^(sd|tp)_/.test(m));
  assert.deepEqual(plugins(await merkmale({ sd_verbunden: true, sd_version: '5.11.0.123', tp_verbunden: false })),
    ['sd_verbunden=ja', 'sd_version=5.11.0.123', 'tp_verbunden=nein']);
  assert.deepEqual(plugins(await merkmale({ sd_verbunden: false, tp_verbunden: true })), ['sd_verbunden=nein', 'tp_verbunden=ja']);
  // Alte Meldung ohne die Felder: keine Zeile, also „unbekannt“, nicht „nein“.
  assert.deepEqual(plugins(await merkmale({})), []);
  // Nicht mit Version, System oder Land verknüpft: eigene Zeilen in `merkmale`, die `tage` kennt sie nicht.
  const e = env();
  await worker.fetch(ping({ ...FULL, sd_verbunden: true }), e);
  const tage = e.DB.calls.filter((c) => /INTO tage/.test(c.sql));
  assert.equal(tage.length, 1);
  assert.ok(!tage[0].args.some((a) => /sd_|verbunden/.test(String(a))));
  // Falsche Werte werden abgelehnt, nichts wird gespeichert.
  for (const bad of [{ sd_verbunden: 'ja' }, { tp_verbunden: 1 }, { sd_version: '5.11' }, { sd_version: '5.11.0.123456' },
                     { sd_version: 'Stream Deck XL' }, { sd_version: 5 }, { sd_geraet: 'XL' }]) {
    const f = env();
    const r = await worker.fetch(ping({ ...FULL, ...bad }), f);
    assert.equal(r.status, 400, JSON.stringify(bad));
    assert.equal(f.DB.calls.length, 0);
  }
});

test('Ansicht und ausgeblendete Kacheln werden als Merkmale gezählt', async () => {
  const e = env();
  const r = await worker.fetch(ping({ ...FULL, view: 'karten', tiles_off: ['spielzeit', 'rechner'] }), e);
  assert.equal(r.status, 204);
  const merk = e.DB.calls.filter((c) => /INTO merkmale/.test(c.sql)).map((c) => c.args.slice(1).join('='));
  for (const m of ['ansicht=karten', 'kachel_aus=spielzeit', 'kachel_aus=rechner']) assert.ok(merk.includes(m), m);
});

test('falsche Ansicht oder unbekannte Kachel wird abgelehnt', async () => {
  for (const b of [{ view: 'liste' }, { view: true }, { tiles_off: 'spielzeit' },
                   { tiles_off: ['C:/x'] }, { tiles_off: ['spielzeit', 'spielzeit'] },
                   { tiles_off: ['gibtsnicht'] }]) {
    const e = env();
    const r = await worker.fetch(ping({ ...FULL, ...b }), e);
    assert.equal(r.status, 400, JSON.stringify(b));
    assert.equal(e.DB.calls.length, 0);
  }
});

test('die gewählte Übersetzung wird als Merkmal gezählt', async () => {
  for (const tr of ['dymerz_de', 'luftwerft_ptbr', 'original', 'eigene', 'keine', 'ungewaehlt', 'nicht_anfassen']) {
    const e = env();
    assert.equal((await worker.fetch(ping({ ...FULL, tr }), e)).status, 204, tr);
    const merk = e.DB.calls.filter((c) => /INTO merkmale/.test(c.sql)).map((c) => c.args.slice(1).join('='));
    assert.ok(merk.includes('tr=' + tr), tr);
  }
});

test('eine Übersetzung, die keine Kennung ist (etwa eine Adresse), wird abgelehnt', async () => {
  for (const tr of ['https://example.org/global.ini', 'Dymerz_DE', '', 'a'.repeat(41), 7, ['dymerz_de']]) {
    const e = env();
    const r = await worker.fetch(ping({ ...FULL, tr }), e);
    assert.equal(r.status, 400, JSON.stringify(tr));
    assert.equal(e.DB.calls.length, 0);
  }
});

test('ältere Fassungen ohne Feld update werden weiter gezählt', async () => {
  const e = env();
  const { update, ...old } = FULL;
  assert.equal(update, false);
  assert.equal((await worker.fetch(ping(old), e)).status, 204);
});

test('nur Version und System genügen auch', async () => {
  const e = env();
  assert.equal((await worker.fetch(ping({ v: '3.65.0', os: 'linux' }), e)).status, 204);
});

test('weder IP noch Stadt landen in der Datenbank', async () => {
  const e = env();
  await worker.fetch(ping(FULL), e);
  const stored = JSON.stringify(e.DB.calls);
  for (const secret of ['203.0.113.7', 'Berlin', '52.5']) assert.ok(!stored.includes(secret), secret);
});

test('unbekanntes oder seltsames Land wird XX', async () => {
  for (const cf of [{}, { country: '' }, { country: 'DROP' }, { country: 'd' }]) {
    const e = env();
    await worker.fetch(ping(FULL, { cf }), e);
    assert.equal(e.DB.calls[0].args[3], 'XX', JSON.stringify(cf));
  }
});

test('zusätzliche Felder (Kennung, Land) werden abgelehnt', async () => {
  for (const extra of [{ id: 'abc' }, { land: 'US' }, { name: 'x' }]) {
    const e = env();
    const r = await worker.fetch(ping({ ...FULL, ...extra }), e);
    assert.equal(r.status, 400, JSON.stringify(extra));
    assert.equal(e.DB.calls.length, 0);
  }
});

test('falsche Werte werden abgelehnt', async () => {
  const bad = [{ v: 'DROP TABLE' }, { os: 'mac' }, { ui: 'deutsch' }, { game: 'EN' },
               { rc: 'ja' }, { autostart: 1 }, { update: 'an' }, { overlay: 'aus' },
               { mods: 'handel' }, { mods: ['C:/Users/x'] }, { mods: ['a', 'a'] },  // privacy-ok: erfundener Pfad, muss abgewiesen werden
               { mods: Array.from({ length: 13 }, (_, i) => 'm' + 'x'.repeat(i)) }];
  for (const b of bad) {
    const e = env();
    const r = await worker.fetch(ping({ ...FULL, ...b }), e);
    assert.equal(r.status, 400, JSON.stringify(b));
    assert.equal(e.DB.calls.length, 0);
  }
});

test('kein JSON und zu groß werden abgelehnt', async () => {
  const e = env();
  assert.equal((await worker.fetch(ping('hallo'), e)).status, 400);
  assert.equal((await worker.fetch(ping('x'.repeat(MAX_BYTES + 1)), e)).status, 413);
  assert.equal(e.DB.calls.length, 0);
});

test('Mengenbremse und fehlende Einrichtung', async () => {
  const e = env({ LIMIT: { limit: async () => ({ success: false }) } });
  assert.equal((await worker.fetch(ping(FULL), e)).status, 429);
  assert.equal((await worker.fetch(ping(FULL), { ...env(), DB: undefined })).status, 503);
});

test('im Browser aufgerufen zeigt /ping nichts', async () => {
  const r = await worker.fetch(ping(null, { method: 'GET' }), env());
  assert.equal(r.status, 405);
});

// ---------------------------------------------------------------- Access

const keys = await crypto.subtle.generateKey(
  { name: 'RSASSA-PKCS1-v1_5', modulusLength: 2048, publicExponent: new Uint8Array([1, 0, 1]), hash: 'SHA-256' },
  true, ['sign', 'verify']);
const otherKeys = await crypto.subtle.generateKey(
  { name: 'RSASSA-PKCS1-v1_5', modulusLength: 2048, publicExponent: new Uint8Array([1, 0, 1]), hash: 'SHA-256' },
  true, ['sign', 'verify']);
const jwk = { ...(await crypto.subtle.exportKey('jwk', keys.publicKey)), kid: 'k1', alg: 'RS256' };
const b64 = (obj) => Buffer.from(typeof obj === 'string' ? obj : JSON.stringify(obj)).toString('base64url');

async function token(claims = {}, { key = keys.privateKey, kid = 'k1' } = {}) {
  const now = Math.floor(Date.now() / 1000);
  const body = { aud: [AUD], iss: `https://${TEAM}`, email: MAIL, exp: now + 600, iat: now, ...claims };
  const head = b64({ alg: 'RS256', kid, typ: 'JWT' });
  const data = `${head}.${b64(body)}`;
  const sig = await crypto.subtle.sign('RSASSA-PKCS1-v1_5', key, new TextEncoder().encode(data));
  return `${data}.${Buffer.from(sig).toString('base64url')}`;
}

const certs = async () => new Response(JSON.stringify({ keys: [jwk] }));

function statsReq(path, jwt, host = 'statistik-versekit.xharig.com') {
  return new Request(`https://${host}${path}`, { headers: jwt ? { 'cf-access-jwt-assertion': jwt } : {} });
}

const verify = (req, e) => verifyAccess(req, e, certs);

test('Vorbedingung: ein echtes Access-Zeichen öffnet die Übersicht', async () => {
  globalThis.fetch = async () => new Response('[]');
  const r = await worker.fetch(statsReq('/', await token()), env(), undefined, verify);
  assert.equal(r.status, 200);
  const csp = r.headers.get('content-security-policy');
  assert.match(csp, /script-src 'nonce-[0-9a-f]{32}'/);
  assert.equal(r.headers.get('x-frame-options'), 'DENY');
  const html = await r.text();
  const nonce = /nonce-([0-9a-f]{32})/.exec(csp)[1];
  assert.ok(html.includes(`<script nonce="${nonce}">`));
});

test('Vorbedingung: die Daten kommen mit Zeichen als JSON', async () => {
  globalThis.fetch = async () => new Response('[]');
  const r = await worker.fetch(statsReq('/daten?tage=30', await token()), env(), undefined, verify);
  assert.equal(r.status, 200);
  const j = await r.json();
  assert.ok(Array.isArray(j.tage) && Array.isArray(j.merkmale) && Array.isArray(j.downloads));
});

test('ohne, mit gefälschtem oder falschem Zeichen bleibt die Tür zu', async () => {
  const now = Math.floor(Date.now() / 1000);
  const cases = {
    'kein Zeichen': null,
    'Unsinn': 'a.b.c',
    'fremder Schlüssel': await token({}, { key: otherKeys.privateKey }),
    'unbekannte kid': await token({}, { kid: 'k2' }),
    'falsche Zielgruppe': await token({ aud: ['fremd'] }),
    'falscher Aussteller': await token({ iss: 'https://boese.cloudflareaccess.com' }),
    'abgelaufen': await token({ exp: now - 10 }),
    'andere Mail': await token({ email: 'jemand@example.org' }),
  };
  for (const [name, jwt] of Object.entries(cases)) {
    for (const path of ['/', '/daten']) {
      const r = await worker.fetch(statsReq(path, jwt), env(), undefined, verify);
      assert.equal(r.status, 403, `${name} ${path}`);
    }
  }
});

test('veränderte Angaben im Zeichen brechen die Unterschrift', async () => {
  const [h, , sig] = (await token()).split('.');
  const forged = `${h}.${b64({ aud: [AUD], iss: `https://${TEAM}`, email: MAIL, exp: 9999999999 })}.${sig}`;
  const r = await worker.fetch(statsReq('/', forged), env(), undefined, verify);
  assert.equal(r.status, 403);
});

test('fehlt eine Einstellung, bleibt die Übersicht zu', async () => {
  for (const missing of ['TEAM_DOMAIN', 'POLICY_AUD', 'ERLAUBTE_MAIL']) {
    const r = await worker.fetch(statsReq('/', await token()), env({ [missing]: '' }), undefined, verify);
    assert.equal(r.status, 403, missing);
  }
});

test('die Übersicht gibt es NUR unter statistik-versekit.xharig.com', async () => {
  const jwt = await token();
  for (const host of ['nutzung-versekit.xharig.com', 'versekit-nutzung.xharig.workers.dev']) {
    for (const path of ['/', '/daten']) {
      const r = await worker.fetch(statsReq(path, jwt, host), env(), undefined, verify);
      assert.equal(r.status, 404, `${host}${path}`);
    }
  }
});

test('die Seite lädt nichts von außen', async () => {
  const { dashboardHtml } = await import('./dashboard.js');
  const html = dashboardHtml('abc');
  assert.ok(!/(src|href)=["']https?:/i.test(html), 'fremde Quelle in der Seite');
});

test('die Übersicht hält das Design ein: eigene Schrift, kein Inline-Stil, keine Großbuchstaben-Überschriften, keine Gedankenstriche', async () => {
  const { dashboardHtml } = await import('./dashboard.js');
  const html = dashboardHtml('abc');
  assert.ok(html.includes('Xharig Sans') && html.includes('url(data:font/woff2;base64,'), 'Schrift fehlt');
  assert.ok(!/url\(schrift\//.test(html), 'Schrift-Adresse neben der Seite statt Daten-Adresse');
  assert.ok(!/\sstyle=/i.test(html.replace(/<script[\s\S]*<\/script>/, '')), 'style-Attribut in der Seite');
  assert.ok(!/text-transform\s*:\s*uppercase/.test(html), 'Großbuchstaben-Überschriften');
  assert.ok(!/<(script|style)(?![^>]*nonce="abc")[^>]*>/.test(html.replace(/<script type="application\/ld\+json">/g, '')), 'Skript oder Stil ohne Einmal-Wert');
  const text = html.split('<script nonce="abc">')[1];
  assert.ok(!/[—–](?!['"])/.test(text.replace(/const NONE = '–';/, '')), 'Gedankenstrich im Text der Seite');
});

test('die Übersicht hat eine Seitenleiste und EINEN Zeitraum für alles', async () => {
  const { dashboardHtml } = await import('./dashboard.js');
  const html = dashboardHtml('abc');
  assert.ok(html.includes('<nav class="seitenleiste" id="leiste" aria-label="Bereiche der Statistik">'), 'Seitenleiste');
  // Ein Zeitraum für alles: 7, 30, 90 Tage oder eigener; Filter Plattform und Version.
  assert.deepEqual([...html.matchAll(/data-tage="([^"]+)"/g)].map((m) => m[1]), ['7', '30', '90', 'eigen']);
  assert.ok(html.includes('id="f-system"') && html.includes('id="f-version"') && html.includes('id="von"') && html.includes('id="bis"'));
  const eigenerStil = html.split('/* ---------- Diese Seite')[1].split('</style>')[0];
  assert.ok(!/transition|animation/.test(eigenerStil), 'Animation im Stil dieser Seite');
});

test('die Übersicht erlaubt Schrift nur als Daten-Adresse', async () => {
  globalThis.fetch = async () => new Response('[]');
  const r = await worker.fetch(statsReq('/', await token()), env(), undefined, verify);
  const csp = r.headers.get('content-security-policy');
  assert.match(csp, /font-src data:;/);
  assert.match(csp, /default-src 'none'/);
  assert.ok(!/https?:/.test(csp), 'Fremdquelle in der Richtlinie');
});

// ---------------------------------------------------------------- Kurzlinks

function short(path, { agent = 'Mozilla/5.0 (Windows NT 10.0) Firefox/130.0', method = 'GET', cf = { country: 'RU', city: 'Moskau' } } = {}) {
  const req = new Request(`https://xharig.com${path}`, { method, headers: { 'user-agent': agent, 'cf-connecting-ip': '203.0.113.9' } });
  Object.defineProperty(req, 'cf', { value: cf });
  return req;
}
function ctxCollect() { const p = []; return { p, waitUntil: (x) => p.push(x) }; }

test('Vorbedingung: ein Download über den Kurzlink wird gezählt und weitergeleitet', async () => {
  const e = env(); const c = ctxCollect();
  const r = await worker.fetch(short('/windows'), e, c);
  await Promise.all(c.p);
  assert.equal(r.status, 302);
  assert.equal(r.headers.get('location'), 'https://github.com/Xharig/VerseKit/releases/latest/download/VerseKit-Setup.exe');
  const dl = e.DB.calls.filter((x) => /INTO downloads/.test(x.sql));
  assert.equal(dl.length, 1);
  assert.deepEqual(dl[0].args.slice(1), ['windows', 'RU']);
});

test('Linux führt zum AppImage', async () => {
  const r = await worker.fetch(short('/linux'), env(), ctxCollect());
  assert.equal(r.headers.get('location'), 'https://github.com/Xharig/VerseKit/releases/latest/download/VerseKit-x86_64.AppImage');
});

test('Vorschau-Roboter und Werkzeuge zählen nicht — werden aber weitergeleitet', async () => {
  for (const agent of ['Mozilla/5.0 (compatible; Discordbot/2.0)', 'TelegramBot (like TwitterBot)',
                       'WhatsApp/2.23', 'curl/8.4.0', 'Googlebot/2.1', '']) {
    const e = env(); const c = ctxCollect();
    const r = await worker.fetch(short('/windows', { agent }), e, c);
    await Promise.all(c.p);
    assert.equal(r.status, 302, agent);
    assert.equal(e.DB.calls.length, 0, agent);
  }
});

test('HEAD zählt nicht, schnelle Wiederholung zählt nicht', async () => {
  let e = env(); let c = ctxCollect();
  await worker.fetch(short('/windows', { method: 'HEAD' }), e, c); await Promise.all(c.p);
  assert.equal(e.DB.calls.length, 0);
  e = env({ LIMIT: { limit: async () => ({ success: false }) } }); c = ctxCollect();
  const r = await worker.fetch(short('/windows'), e, c); await Promise.all(c.p);
  assert.equal(r.status, 302);
  assert.equal(e.DB.calls.length, 0);
});

test('klemmt die Datenbank, kommt der Download trotzdem', async () => {
  const e = env({ DB: { prepare: () => ({ bind: () => ({ run: async () => { throw new Error('weg'); } }) }) } });
  const c = ctxCollect();
  const r = await worker.fetch(short('/windows'), e, c);
  await Promise.all(c.p);
  assert.equal(r.status, 302);
});

test('vom Download wird weder IP noch Stadt gespeichert', async () => {
  const e = env(); const c = ctxCollect();
  await worker.fetch(short('/windows'), e, c); await Promise.all(c.p);
  const stored = JSON.stringify(e.DB.calls);
  assert.ok(!stored.includes('203.0.113.9') && !stored.includes('Moskau'), stored);
});

test('andere Pfade auf xharig.com gehen an die Webseite weiter', async () => {
  const before = globalThis.fetch;
  const seen = [];
  globalThis.fetch = async (req) => { seen.push(new URL(req.url).pathname); return new Response('seite', { status: 200 }); };
  try {
    const r = await worker.fetch(short('/windowsxyz'), env(), ctxCollect());
    assert.equal(r.status, 200);
    assert.deepEqual(seen, ['/windowsxyz']);
  } finally {
    globalThis.fetch = before;
  }
});

test('die Routen fangen die Kurzlinks auch mit ?ref=', () => {
  const toml = readFileSync(new URL('./wrangler.toml', import.meta.url), 'utf-8');
  const patterns = [...toml.matchAll(/pattern = "([^"]+)"/g)].map((m) => m[1]);
  const covers = (url) => patterns.some((p) => p.endsWith('*') ? url.startsWith(p.slice(0, -1)) : url === p);
  for (const url of ['xharig.com/windows?ref=discord', 'www.xharig.com/linux?ref=reddit',
                     'xharig.com/windows/', 'xharig.com/linux']) {
    assert.ok(covers(url), url + ' fängt keine Route: ' + patterns.join(', '));
  }
});

test('alle Schreibweisen der Kurzlinks führen zur Datei', async () => {
  for (const url of ['https://xharig.com/windows', 'https://xharig.com/windows/',
                     'https://www.xharig.com/windows', 'https://www.xharig.com/linux/',
                     'https://xharig.com/windows?ref=discord', 'https://xharig.com/linux/?ref=discord']) {
    const req = new Request(url, { headers: { 'user-agent': 'Mozilla/5.0 Firefox/130.0' } });
    Object.defineProperty(req, 'cf', { value: { country: 'DE' } });
    const r = await worker.fetch(req, env(), ctxCollect());
    assert.equal(r.status, 302, url);
    assert.match(r.headers.get('location'), /releases\/latest\/download\//, url);
  }
});

// ---------------------------------------------------------------- GitHub-Zahlen

import { downloads } from './worker.js';

function ablageDb() {
  const map = new Map();
  return {
    map,
    prepare(sql) {
      return { bind(...args) { return {
        all: async () => {
          const row = map.get(args[0]);
          return { results: row ? [row] : [] };
        },
        run: async () => { map.set(args[0], { inhalt: args[1], zeit: args[2] }); return {}; },
      }; } };
    },
  };
}
const rel = (tag, exe, app) => ({ tag_name: tag, published_at: '2026-10-01T00:00:00Z', prerelease: false,
  assets: [{ name: 'VerseKit-Setup.exe', download_count: exe }, { name: 'VerseKit-x86_64.AppImage', download_count: app }] });

test('Vorbedingung: frische Zahlen werden geholt und abgelegt', async () => {
  const env = { DB: ablageDb() };
  globalThis.fetch = async () => new Response(JSON.stringify([rel('v3.65.0', 4, 1)]), { headers: { etag: '"a1"' } });
  const r = await downloads(env, 1_000_000);
  assert.equal(r.alt, false);
  assert.deepEqual(r.liste.map((x) => [x.tag, x.windows, x.linux]), [['v3.65.0', 4, 1]]);
  assert.ok(env.DB.map.has('downloads') && env.DB.map.has('seite:1'));
});

test('innerhalb einer Minute wird GitHub gar nicht gefragt', async () => {
  const env = { DB: ablageDb() };
  globalThis.fetch = async () => new Response(JSON.stringify([rel('v3.65.0', 4, 1)]));
  await downloads(env, 1_000_000);
  let asked = 0;
  globalThis.fetch = async () => { asked++; return new Response('[]'); };
  const r = await downloads(env, 1_000_000 + 30_000);
  assert.equal(asked, 0);
  assert.equal(r.liste.length, 1);
});

test('GitHub sperrt: die gespeicherten Zahlen bleiben, mit Uhrzeit und Vermerk', async () => {
  const env = { DB: ablageDb() };
  globalThis.fetch = async () => new Response(JSON.stringify([rel('v3.65.0', 4, 1)]), { headers: { etag: '"a1"' } });
  await downloads(env);
  const zeit = env.DB.map.get('downloads').zeit;
  globalThis.fetch = async () => new Response('rate limit', { status: 403 });
  const r = await downloads(env, zeit + 11 * 60 * 1000);
  assert.equal(r.alt, true);
  assert.equal(r.stand, zeit);
  assert.equal(r.liste.length, 1, 'die Seite darf nicht leer werden');
});

test('304 („nichts geändert") nutzt die abgelegte Seite und schickt das ETag mit', async () => {
  const env = { DB: ablageDb() };
  globalThis.fetch = async () => new Response(JSON.stringify([rel('v3.65.0', 4, 1)]), { headers: { etag: '"a1"' } });
  await downloads(env);
  const zeit = env.DB.map.get('downloads').zeit;
  let sent = null;
  globalThis.fetch = async (url, init) => { sent = init.headers['if-none-match']; return new Response(null, { status: 304 }); };
  const r = await downloads(env, zeit + 11 * 60 * 1000);
  assert.equal(sent, '"a1"');
  assert.equal(r.alt, false);
  assert.equal(r.liste[0].windows, 4);
});

test('mit GITHUB_TOKEN geht das Zeichen mit, ohne nicht', async () => {
  const seen = [];
  globalThis.fetch = async (url, init) => { seen.push(init.headers.authorization); return new Response(JSON.stringify([rel('v3.65.0', 4, 1)])); };
  await downloads({ DB: ablageDb(), GITHUB_TOKEN: 'ghp_test' }, 1_000_000);
  await downloads({ DB: ablageDb() }, 1_000_000);
  assert.deepEqual(seen, ['Bearer ghp_test', undefined]);
});

test('der Zeitplan läuft stündlich', () => {
  const toml = readFileSync(new URL('./wrangler.toml', import.meta.url), 'utf-8');
  const m = toml.match(/^crons\s*=\s*\["([^"]+)"\]/m);
  assert.ok(m, 'kein crons-Eintrag in wrangler.toml');
  assert.equal(m[1].split(/\s+/)[1], '*', 'Stundenfeld muss * sein, ist: ' + m[1]);
});

// ---------------------------------------------------------------- Mitschreiben (echtes SQLite)

import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import { snapshot, allowed } from './worker.js';

function realD1() {
  const db = new DatabaseSync(':memory:');
  db.exec(readFileSync(new URL('./schema.sql', import.meta.url), 'utf-8'));
  const stmt = (sql, args = []) => ({
    sql, args,
    bind: (...a) => stmt(sql, a),
    run: async () => { db.prepare(sql).run(...args); return {}; },
    all: async () => ({ results: db.prepare(sql).all(...args) }),
  });
  return { db, prepare: (sql) => stmt(sql), batch: async (list) => { for (const s of list) await s.run(); return []; } };
}

test('Vorbedingung: der Schnappschuss schreibt Bestand und Tageszeile', async () => {
  const env = { DB: realD1() };
  globalThis.fetch = async () => new Response(JSON.stringify([rel('v3.65.0', 4, 1), rel('v3.64.2', 7, 3)]));
  const r = await snapshot(env, Date.parse('2026-10-01T12:00:00Z'));
  assert.equal(r.aktiv, 15);
  const b = env.DB.db.prepare('SELECT version, gesamt FROM download_bestand ORDER BY version').all();
  assert.deepEqual(b.map((x) => [x.version, x.gesamt]), [['v3.64.2', 10], ['v3.65.0', 5]]);
  const v = env.DB.db.prepare('SELECT * FROM download_verlauf').all();
  assert.equal(v.length, 1);
  assert.equal(v[0].je_gesehen, 15);
});

test('ein gelöschtes Release bleibt im Bestand und zählt weiter', async () => {
  const env = { DB: realD1() };
  globalThis.fetch = async () => new Response(JSON.stringify([rel('v3.65.0-rc1', 9, 2), rel('v3.64.2', 7, 3)]));
  await snapshot(env, Date.parse('2026-10-01T12:00:00Z'));
  globalThis.fetch = async () => new Response(JSON.stringify([rel('v3.64.2', 8, 3)]));     // rc gelöscht
  const r = await snapshot(env, Date.parse('2026-10-02T12:00:00Z'));
  assert.equal(r.aktiv, 11, 'GitHub kennt nur noch 11');
  assert.equal(r.je_gesehen, 22, 'je gesehen: 11 (rc1) + 11 (v3.64.2)');
  const rc = env.DB.db.prepare("SELECT gesamt, zuletzt FROM download_bestand WHERE version = 'v3.65.0-rc1'").get();
  assert.equal(rc.gesamt, 11);
  assert.equal(rc.zuletzt, '2026-10-01');
});

test('ein Zähler sinkt nie, auch wenn GitHub weniger meldet', async () => {
  const env = { DB: realD1() };
  globalThis.fetch = async () => new Response(JSON.stringify([rel('v3.64.2', 7, 3)]));
  await snapshot(env, Date.parse('2026-10-01T12:00:00Z'));
  globalThis.fetch = async () => new Response(JSON.stringify([rel('v3.64.2', 5, 1)]));
  await snapshot(env, Date.parse('2026-10-02T12:00:00Z'));
  const b = env.DB.db.prepare("SELECT windows, linux, gesamt FROM download_bestand WHERE version = 'v3.64.2'").get();
  assert.deepEqual([b.windows, b.linux, b.gesamt], [7, 3, 10]);
});

test('sperrt GitHub, wird nichts geschrieben — und laut abgebrochen', async () => {
  const env = { DB: realD1() };
  globalThis.fetch = async () => new Response('rate limit', { status: 403 });
  await assert.rejects(() => snapshot(env, Date.parse('2026-10-01T12:00:00Z')));
  assert.equal(env.DB.db.prepare('SELECT COUNT(*) AS n FROM download_verlauf').get().n, 0);
});

test('Rechte: Eigentümer überall, das Dienst-Zeichen NUR beim Export', () => {
  const env = { ERLAUBTE_MAIL: MAIL, SERVICE_ID: 'abc.access' };
  assert.equal(allowed({ email: MAIL }, env, '/'), true);
  assert.equal(allowed({ email: MAIL }, env, '/export'), true);
  assert.equal(allowed({ common_name: 'abc.access' }, env, '/export'), true);
  assert.equal(allowed({ common_name: 'abc.access' }, env, '/'), false);
  assert.equal(allowed({ common_name: 'abc.access' }, env, '/daten'), false);
  assert.equal(allowed({ common_name: 'fremd.access' }, env, '/export'), false);
  assert.equal(allowed({ common_name: '' }, { ERLAUBTE_MAIL: MAIL, SERVICE_ID: '' }, '/export'), false,
    'ohne hinterlegte Kennung gibt es den Weg nicht');
});

// ---------------------------------------------------------------- Seitenzähler

import { PAGES, ROUTES, ACTIONS, MAX_CLICKS, MAX_COUNT, MAX_MISS_PAIRS } from './pages.js';
import { MAX_BYTES } from './worker.js';

const NAV = {
  pages: { liste: 3, verkauf: 1, laeden: 1 },
  entry: { liste: { start: 1, seitenleiste: 2 }, verkauf: { seitenleiste: 1 }, laeden: { seitenleiste: 1 } },
  clicks: { liste: { 0: 1 }, laeden: { 4: 1 } },
  misses: { 'verkauf>laeden': 1 },
  actions: { lager_scan: 2, lager_hand: 1 },
};
const NAV_TABLE_NAMES = ['seiten', 'seiten_wege', 'seiten_klicks', 'seiten_fehlgriffe', 'seiten_handlungen'];

function navPing(extra = {}) { return ping({ ...FULL, ...NAV, ...extra }); }

function rows(db, table) {
  return db.prepare('SELECT * FROM ' + table + ' ORDER BY 1, 2, 3').all().map((r) => ({ ...r }));
}

test('Vorbedingung: Seitenzähler landen in den vier Tabellen (echtes SQLite)', async () => {
  const e = { ...env(), DB: realD1() };
  const r = await worker.fetch(navPing(), e);
  assert.equal(r.status, 204);
  const day = new Date().toISOString().slice(0, 10);
  assert.deepEqual(rows(e.DB.db, 'seiten').map((x) => [x.tag, x.seite, x.n]),
    [[day, 'laeden', 1], [day, 'liste', 3], [day, 'verkauf', 1]]);
  assert.deepEqual(rows(e.DB.db, 'seiten_wege').map((x) => [x.seite, x.weg, x.n]),
    [['laeden', 'seitenleiste', 1], ['liste', 'seitenleiste', 2], ['liste', 'start', 1], ['verkauf', 'seitenleiste', 1]]);
  assert.deepEqual(rows(e.DB.db, 'seiten_klicks').map((x) => [x.seite, x.klicks, x.n]),
    [['laeden', 4, 1], ['liste', 0, 1]]);
  assert.deepEqual(rows(e.DB.db, 'seiten_fehlgriffe').map((x) => [x.von, x.nach, x.n]), [['verkauf', 'laeden', 1]]);
  assert.deepEqual(rows(e.DB.db, 'seiten_handlungen').map((x) => [x.handlung, x.n]),
    [['lager_hand', 1], ['lager_scan', 2]]);
  // Eine zweite Meldung am selben Tag zählt dazu, statt zu überschreiben.
  await worker.fetch(navPing(), e);
  assert.equal(e.DB.db.prepare("SELECT n FROM seiten WHERE seite = 'liste'").get().n, 6);
  assert.equal(e.DB.db.prepare("SELECT n FROM seiten_handlungen WHERE handlung = 'lager_scan'").get().n, 4);
  assert.equal(e.DB.db.prepare("SELECT n FROM seiten_fehlgriffe WHERE von = 'verkauf'").get().n, 2);
  // Die Installation zählt weiterhin genau einmal je Meldung.
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM tage').get().n, 2);
});

test('Seitenzähler sind nicht mit Version, Land oder System verknüpft', async () => {
  const e = { ...env(), DB: realD1() };
  await worker.fetch(navPing(), e);
  for (const t of NAV_TABLE_NAMES) {
    const cols = e.DB.db.prepare(`PRAGMA table_info(${t})`).all().map((c) => c.name);
    for (const c of cols) assert.ok(!['version', 'land', 'system'].includes(c), `${t}.${c}`);
  }
});

test('falsche Seitenzähler werden abgelehnt — die ganze Meldung', async () => {
  const pairs = Object.fromEntries(Array.from({ length: MAX_MISS_PAIRS + 1 }, (_, i) =>
    [Object.keys(PAGES)[i] + '>' + Object.keys(PAGES)[i + 1], 1]));
  const bad = [
    { pages: { unbekannt: 1 } }, { pages: { liste: 0 } }, { pages: { liste: 1.5 } }, { pages: { liste: '3' } },
    { pages: { liste: MAX_COUNT + 1 } }, { pages: [['liste', 1]] }, { pages: JSON.parse('{"__proto__": 1}') },
    { pages: { 'Suche: Gladius': 1 } },
    { entry: { liste: { browser: 1 } } }, { entry: { liste: 1 } }, { entry: { fremd: { start: 1 } } },
    { clicks: { liste: { [MAX_CLICKS + 1]: 1 } } }, { clicks: { liste: { '-1': 1 } } }, { clicks: { liste: { '01': 1 } } },
    { clicks: { liste: { a: 1 } } },
    { misses: { 'liste>liste': 1 } }, { misses: { 'liste>fremd': 1 } }, { misses: { 'a>b>c': 1 } },
    { misses: { liste: 1 } }, { misses: pairs },
    { actions: { unbekannt: 1 } }, { actions: { lager_scan: 0 } }, { actions: { lager_scan: '2' } },
    { actions: { lager_scan: MAX_COUNT + 1 } }, { actions: [['lager_scan', 1]] },
    { actions: { 'Titanium 295': 1 } }, { actions: JSON.parse('{"__proto__": 1}') },
  ];
  for (const b of bad) {
    const e = env();
    const r = await worker.fetch(navPing(b), e);
    assert.equal(r.status, 400, JSON.stringify(b));
    assert.equal(e.DB.calls.length, 0, JSON.stringify(b));
  }
});

// ------------------------------------------------------------------ Suche (VerseKit 5)

import { ROUTES_V5, SEARCH } from './pages.js';

test('Vorbedingung: die Suche wird als Weg und als zwei Zähler angenommen und gezählt (echtes SQLite)', async () => {
  const e = { ...env(), DB: realD1() };
  const r = await worker.fetch(ping({ ...FULL, pages: { liste: 2 },
    entry: { liste: { suche: 2 } }, actions: { suche_benutzt: 5, suche_ohne_treffer: 2 } }), e);
  assert.equal(r.status, 204);
  assert.deepEqual(rows(e.DB.db, 'seiten_wege').map((x) => [x.seite, x.weg, x.n]), [['liste', 'suche', 2]]);
  assert.deepEqual(rows(e.DB.db, 'seiten_handlungen').map((x) => [x.handlung, x.n]),
    [['suche_benutzt', 5], ['suche_ohne_treffer', 2]]);
  // Eine zweite Meldung zählt dazu; die Installation zählt genau einmal je Meldung.
  await worker.fetch(ping({ ...FULL, actions: { suche_benutzt: 1 } }), e);
  assert.equal(e.DB.db.prepare("SELECT n FROM seiten_handlungen WHERE handlung = 'suche_benutzt'").get().n, 6);
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM tage').get().n, 2);
});

test('ältere Fassungen ohne die Suche-Felder werden weiter angenommen', async () => {
  for (const body of [FULL, { ...FULL, ...NAV }, { ...FULL, actions: { lager_scan: 1 }, entry: { liste: { start: 1 } } }]) {
    const e = { ...env(), DB: realD1() };
    assert.equal((await worker.fetch(ping(body), e)).status, 204);
    assert.equal(e.DB.db.prepare("SELECT COUNT(*) AS n FROM seiten_handlungen WHERE handlung LIKE 'suche%'").get().n, 0);
  }
});

test('unbekannte Wege und Zähler und jeder Freitext bleiben abgelehnt, auch neben der Suche', async () => {
  const bad = [
    { entry: { liste: { suchfeld: 1 } } }, { entry: { liste: { Suche: 1 } } }, { entry: { liste: { 'suche ': 1 } } },
    { entry: { liste: { 'suche: Gladius': 1 } } }, { entry: { liste: { suche: '2' } } }, { entry: { liste: { suche: 0 } } },
    { entry: { liste: { suche: MAX_COUNT + 1 } } },
    { actions: { suche: 1 } }, { actions: { suche_benutzt: 0 } }, { actions: { suche_benutzt: '3' } },
    { actions: { suche_benutzt: MAX_COUNT + 1 } }, { actions: { suche_ohne_treffer: 1.5 } },
    { actions: { suche_ergebnis: 1 } }, { actions: { 'suche_benutzt: Gladius': 1 } },
    { actions: { 'Gladius': 1 } }, { actions: { Gladius: 'Gladius' } },
    { pages: { suche: 1 } },                              // Suche ist ein Weg, keine Seite
    { search: 'Gladius' }, { search: { benutzt: 1 } }, { suche: 3 }, { query: 'Titanium' }, { suchwort: 'x' },
    { actions: { suche_benutzt: 'Gladius' } },
  ];
  for (const b of bad) {
    const e = env();
    const r = await worker.fetch(navPing(b), e);
    assert.equal(r.status, 400, JSON.stringify(b));
    assert.equal(e.DB.calls.length, 0, JSON.stringify(b));
  }
  // Gegenprobe: dieselbe Meldung ohne den Fehler geht durch.
  const ok = await worker.fetch(navPing({ actions: { suche_benutzt: 1 } }), env());
  assert.equal(ok.status, 204);
});

test('Suchwörter können nirgends gespeichert werden: Schlüssel nur aus festen Listen, Werte nur ganze Zahlen', async () => {
  const e = { ...env(), DB: realD1() };
  await worker.fetch(ping({ ...FULL, actions: { suche_benutzt: 3, suche_ohne_treffer: 1 }, entry: { liste: { suche: 3 } } }), e);
  const gespeichert = [];
  for (const t of ['seiten', 'seiten_wege', 'seiten_klicks', 'seiten_fehlgriffe', 'seiten_handlungen', 'merkmale', 'tage']) {
    gespeichert.push(...rows(e.DB.db, t).flatMap((x) => Object.values(x).filter((v) => typeof v === 'string')));
  }
  const erlaubt = new Set([...Object.keys(ACTIONS), ...Object.keys(SEARCH), ...Object.keys(ROUTES), ...Object.keys(ROUTES_V5),
    ...Object.keys(PAGES), '3.65.0', 'windows', 'XX', 'DE', 'de', 'en', 'ja', 'nein', 'popup', 'handel', 'schiffe',
    'ui', 'game', 'rc', 'autostart', 'update', 'overlay', 'mod', new Date().toISOString().slice(0, 10)]);
  for (const v of gespeichert) assert.ok(erlaubt.has(v), 'unerwarteter Text in der Datenbank: ' + v);
});

test('ROUTES und ACTIONS bleiben, wie sie die Python-Fassung im Selbsttest erwartet; die Suche steht daneben', () => {
  assert.deepEqual(Object.keys(ROUTES), ['seitenleiste', 'sprung', 'overlay', 'tray', 'start', 'karte', 'pfad']);
  assert.ok(Object.keys(ACTIONS).every((k) => !k.startsWith('suche')));
  assert.deepEqual(Object.keys(ROUTES_V5), ['suche']);
  assert.deepEqual(Object.keys(SEARCH), ['suche_benutzt', 'suche_ohne_treffer']);
});

test('die größte Meldung mit der Suche passt weiter unter MAX_BYTES', async () => {
  const ids = Object.keys(PAGES);
  const wege = { ...ROUTES, ...ROUTES_V5 };
  const big = {
    ...FULL,
    pages: Object.fromEntries(ids.map((p) => [p, MAX_COUNT])),
    entry: Object.fromEntries(ids.map((p) => [p, Object.fromEntries(Object.keys(wege).map((w) => [w, MAX_COUNT]))])),
    clicks: Object.fromEntries(ids.map((p) => [p, Object.fromEntries(
      Array.from({ length: MAX_CLICKS + 1 }, (_, k) => [String(k), MAX_COUNT]))])),
    actions: Object.fromEntries([...Object.keys(ACTIONS), ...Object.keys(SEARCH)].map((k) => [k, MAX_COUNT])),
  };
  const size = new TextEncoder().encode(JSON.stringify(big)).length;
  assert.ok(size <= MAX_BYTES, `${size} Byte > ${MAX_BYTES}`);
  assert.equal((await worker.fetch(ping(big), { ...env(), DB: realD1() })).status, 204);
});

test('die größte mögliche Meldung passt unter MAX_BYTES und wird angenommen', async () => {
  const ids = Object.keys(PAGES);
  const longest = ids.slice().sort((a, b) => b.length - a.length);
  const big = {
    ...FULL,
    mods: ['basetool', 'schiffe', 'werkstatt', 'bergbau', 'bergung', 'handel', 'beschaffung', 'statistiken'],
    pages: Object.fromEntries(ids.map((p) => [p, MAX_COUNT])),
    entry: Object.fromEntries(ids.map((p) => [p, Object.fromEntries(Object.keys(ROUTES).map((w) => [w, MAX_COUNT]))])),
    clicks: Object.fromEntries(ids.map((p) => [p, Object.fromEntries(
      Array.from({ length: MAX_CLICKS + 1 }, (_, k) => [String(k), MAX_COUNT]))])),
    misses: Object.fromEntries(Array.from({ length: MAX_MISS_PAIRS }, (_, i) =>
      [longest[i % 4] + '>' + longest[4 + (i % 16)], MAX_COUNT])),
    actions: Object.fromEntries(Object.keys(ACTIONS).map((k) => [k, MAX_COUNT])),
  };
  const size = new TextEncoder().encode(JSON.stringify(big)).length;
  assert.ok(size <= MAX_BYTES, `${size} Byte > ${MAX_BYTES}`);
  const e = { ...env(), DB: realD1() };
  assert.equal((await worker.fetch(ping(big), e)).status, 204, `${size} Byte`);
  assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM seiten_klicks').get().n, ids.length * (MAX_CLICKS + 1));
});

test('fehlen die Seiten-Tabellen noch, zählt die Installation trotzdem', async () => {
  const e = { ...env(), DB: realD1() };
  for (const t of NAV_TABLE_NAMES) e.DB.db.exec('DROP TABLE ' + t);
  const r = await worker.fetch(navPing(), e);
  assert.equal(r.status, 204);
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM tage').get().n, 1);
  globalThis.fetch = async () => new Response('[]');
  const d = await (await worker.fetch(statsReq('/daten?tage=30', await token()), e, undefined, verify)).json();
  assert.deepEqual([d.seiten, d.seiten_klicks], [[], []], 'die Übersicht bleibt erreichbar');
});

test('schema.sql erneut einspielen lässt vorhandene Daten unberührt', async () => {
  const sql = readFileSync(new URL('./schema.sql', import.meta.url), 'utf-8');
  const code = sql.replace(/--[^\n]*/g, '');
  const statements = code.split(';').map((s) => s.trim()).filter(Boolean);
  for (const s of statements) assert.match(s, /^CREATE TABLE IF NOT EXISTS \w+ \(/, s.slice(0, 60));
  const e = { ...env(), DB: realD1() };
  await worker.fetch(navPing(), e);
  const before = ['tage', 'merkmale', ...NAV_TABLE_NAMES]
    .map((t) => JSON.stringify(rows(e.DB.db, t)));
  e.DB.db.exec(sql);
  const after = ['tage', 'merkmale', ...NAV_TABLE_NAMES]
    .map((t) => JSON.stringify(rows(e.DB.db, t)));
  assert.deepEqual(after, before);
  assert.ok(before.every((x) => x !== '[]'), 'Vorbedingung: in jeder Tabelle stand etwas');
});

test('die Übersicht bekommt die Seitenzähler', async () => {
  const e = { ...env(), DB: realD1() };
  await worker.fetch(navPing(), e);
  globalThis.fetch = async () => new Response('[]');
  const d = await (await worker.fetch(statsReq('/daten?tage=30', await token()), e, undefined, verify)).json();
  assert.equal(d.seiten.length, 3);
  assert.equal(d.seiten_wege.length, 4);
  assert.equal(d.seiten_klicks.length, 2);
  assert.deepEqual(d.seiten_fehlgriffe.map((r) => [r.von, r.nach, r.n]), [['verkauf', 'laeden', 1]]);
  assert.equal(d.seiten_handlungen.length, 2);
});

test('Export über den echten Weg: Dienst-Zeichen bekommt alle Tabellen', async () => {
  const env = { ...env0(), DB: realD1(), SERVICE_ID: 'abc.access' };
  const jwt = await token({ email: undefined, common_name: 'abc.access' });
  const r = await worker.fetch(statsReq('/export', jwt), env, undefined, verify);
  assert.equal(r.status, 200);
  const j = await r.json();
  for (const t of ['tage', 'merkmale', 'downloads', 'download_bestand', 'download_verlauf',
                   ...NAV_TABLE_NAMES]) assert.ok(Array.isArray(j[t]), t);
  const r2 = await worker.fetch(statsReq('/daten', jwt), env, undefined, verify);
  assert.equal(r2.status, 403, 'das Dienst-Zeichen sieht die Übersicht nicht');
});

// ---------------------------------------------------------------- Erfolg: Alter, Kanal, Vorwoche

import { channel, MAX_AGE } from './worker.js';
import { trend, activeSpan, newSpan, newSince, downloadsSpan, topChannel, weeklyActive,
         releaseMarks, weekDays, dayBefore, firstActive, compareFrom, ERFOLG } from './erfolg.js';

test('Vorbedingung: das Alter der Installation wird je Tag und Alter gezählt (echtes SQLite)', async () => {
  const e = { ...env(), DB: realD1() };
  for (const alter of [0, 0, 7, MAX_AGE]) {
    assert.equal((await worker.fetch(ping({ ...FULL, alter }), e)).status, 204, String(alter));
  }
  const day = new Date().toISOString().slice(0, 10);
  assert.deepEqual(rows(e.DB.db, 'installationen_alter'),
    [{ tag: day, tage: 0, n: 2 }, { tag: day, tage: 7, n: 1 }, { tag: day, tage: 60, n: 1 }]);
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM tage').get().n, 4);
});

test('das Alter steht ohne Kennung, Version, Land oder System', async () => {
  const e = { ...env(), DB: realD1() };
  await worker.fetch(ping({ ...FULL, alter: 3 }), e);
  const cols = e.DB.db.prepare('PRAGMA table_info(installationen_alter)').all().map((c) => c.name);
  assert.deepEqual(cols, ['tag', 'tage', 'n']);
  const merk = e.DB.db.prepare('SELECT merkmal FROM merkmale').all().map((r) => r.merkmal);
  assert.ok(!merk.includes('alter'), 'Alter auch unter den Merkmalen');
});

test('Meldungen ohne Alter bleiben gültig und schreiben kein Alter', async () => {
  const e = { ...env(), DB: realD1() };
  assert.equal((await worker.fetch(ping(FULL), e)).status, 204);
  assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM installationen_alter').get().n, 0);
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM tage').get().n, 1);
});

test('falsches Alter wird abgelehnt, die ganze Meldung', async () => {
  for (const alter of [-1, MAX_AGE + 1, 3.5, '7', true, null, [1], 1e9]) {
    const e = { ...env(), DB: realD1() };
    const r = await worker.fetch(ping({ ...FULL, alter }), e);
    assert.equal(r.status, 400, JSON.stringify(alter));
    assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM tage').get().n, 0, JSON.stringify(alter));
  }
});

test('fehlt die Alters-Tabelle noch, zählt die Installation trotzdem', async () => {
  const e = { ...env(), DB: realD1() };
  e.DB.db.exec('DROP TABLE installationen_alter');
  assert.equal((await worker.fetch(ping({ ...FULL, alter: 0 }), e)).status, 204);
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM tage').get().n, 1);
});

test('Vorbedingung: ein Kurzlink mit ?ref= zählt den Kanal mit (echtes SQLite)', async () => {
  const e = { ...env(), DB: realD1() }; const c = ctxCollect();
  const r = await worker.fetch(short('/windows?ref=discord'), e, c); await Promise.all(c.p);
  assert.equal(r.status, 302);
  assert.equal(r.headers.get('location'), 'https://github.com/Xharig/VerseKit/releases/latest/download/VerseKit-Setup.exe');
  const day = new Date().toISOString().slice(0, 10);
  assert.deepEqual(rows(e.DB.db, 'downloads_kanal'), [{ tag: day, kanal: 'discord', n: 1 }]);
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM downloads').get().n, 1);
  const cols = e.DB.db.prepare('PRAGMA table_info(downloads_kanal)').all().map((x) => x.name);
  assert.deepEqual(cols, ['tag', 'kanal', 'n'], 'Kanal ohne System und Land');
});

test('falsches Kanal-Kennzeichen wird verworfen, der Download zählt trotzdem', async () => {
  for (const ref of ['Discord', 'dis-cord', 'a'.repeat(21), '', 'x1', 'ü', '%3Cscript%3E', 'discord&ref=x']) {
    const e = { ...env(), DB: realD1() }; const c = ctxCollect();
    const r = await worker.fetch(short('/linux?ref=' + ref), e, c); await Promise.all(c.p);
    assert.equal(r.status, 302, ref);
    assert.match(r.headers.get('location'), /VerseKit-x86_64\.AppImage$/, ref);
    assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM downloads_kanal').get().n,
      ref === 'discord&ref=x' ? 1 : 0, ref);
    assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM downloads').get().n, 1, ref);
  }
  assert.equal(channel(new Request('https://xharig.com/windows?ref=' + 'a'.repeat(20))), 'a'.repeat(20));
  assert.equal(channel(new Request('https://xharig.com/windows')), null);
});

test('Roboter mit ?ref= zählen auch keinen Kanal; fehlt die Kanal-Tabelle, zählt der Download', async () => {
  let e = { ...env(), DB: realD1() }; let c = ctxCollect();
  await worker.fetch(short('/windows?ref=discord', { agent: 'Discordbot/2.0' }), e, c); await Promise.all(c.p);
  assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM downloads_kanal').get().n, 0);
  e = { ...env(), DB: realD1() }; c = ctxCollect();
  e.DB.db.exec('DROP TABLE downloads_kanal');
  const r = await worker.fetch(short('/windows?ref=discord'), e, c); await Promise.all(c.p);
  assert.equal(r.status, 302);
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM downloads').get().n, 1);
});

test('die Übersicht bekommt Tagessummen über die ganze Zeit, Alter und Kanäle', async () => {
  const e = { ...env(), DB: realD1() };
  e.DB.db.exec("INSERT INTO tage VALUES ('2020-01-01', '1.0.0', 'windows', 'DE', 3), ('2020-01-01', '1.0.0', 'linux', 'DE', 2)");
  await worker.fetch(ping({ ...FULL, alter: 0 }), e);
  const c = ctxCollect(); await worker.fetch(short('/windows?ref=forum'), e, c); await Promise.all(c.p);
  globalThis.fetch = async () => new Response('[]');
  const d = await (await worker.fetch(statsReq('/daten?tage=30', await token()), e, undefined, verify)).json();
  assert.deepEqual(d.tage_summe[0], { tag: '2020-01-01', n: 5 }, 'alte Tage trotz Zeitraum 30');
  assert.equal(d.tage.some((r) => r.tag === '2020-01-01'), false, 'die Tageszeilen bleiben im Zeitraum');
  assert.deepEqual(d.alter.map((r) => [r.tage, r.n]), [[0, 1]]);
  assert.deepEqual(d.kanaele.map((r) => [r.kanal, r.n]), [['forum', 1]]);
  const env2 = { ...env0(), DB: e.DB, SERVICE_ID: 'abc.access' };
  const j = await (await worker.fetch(statsReq('/export', await token({ email: undefined, common_name: 'abc.access' })), env2, undefined, verify)).json();
  assert.equal(j.installationen_alter.length, 1);
  assert.equal(j.downloads_kanal.length, 1);
});

// Rechnungen gegen feste Tage. Heute = Donnerstag 05.11.2026; Zeitraum (7 Tage) =
// 29.10. bis 04.11., Vorzeitraum = 22.10. bis 28.10.
const HEUTE = '2026-11-05';
const W0 = weekDays(HEUTE, 0), W1 = weekDays(HEUTE, 1), W2 = weekDays(HEUTE, 2);

test('Wochen: die letzten 7 vollen Tage, ohne heute, und die 7 davor', () => {
  assert.deepEqual(weekDays(HEUTE, 0), ['2026-10-29', '2026-10-30', '2026-10-31', '2026-11-01', '2026-11-02', '2026-11-03', '2026-11-04']);
  assert.equal(weekDays(HEUTE, 1)[0], '2026-10-22');
  assert.equal(weekDays(HEUTE, 1)[6], '2026-10-28');
  assert.equal(dayBefore('2026-03-01', 1), '2026-02-28');
});

test('Vorzeitraum: aktive Installationen, Schnitt gegen Schnitt, der laufende Tag zählt nicht', () => {
  const sums = [];
  for (const t of W1) sums.push({ tag: t, n: 40 });
  for (const t of W0) sums.push({ tag: t, n: 50 });
  sums.push({ tag: HEUTE, n: 1000 });
  const a = activeSpan(sums, W0, W1);
  assert.deepEqual(a, { jetzt: 50, vorher: 40 });
  assert.deepEqual(trend(a.jetzt, a.vorher, 'prozent'), { art: 'auf', pfeil: '▲', text: '+25 % zum Vorzeitraum' });
  assert.deepEqual(trend(40, 50, 'prozent'), { art: 'ab', pfeil: '▼', text: '−20 % zum Vorzeitraum' });
  assert.equal(trend(50, 50, 'prozent').art, 'gleich');
  assert.equal(trend(50, 50, 'prozent').pfeil, '=');
  assert.equal(trend(3, 0, 'prozent').art, 'neu');
  assert.deepEqual(trend(0.4, 0.3, 'punkte'), { art: 'auf', pfeil: '▲', text: '+10 Punkte zum Vorzeitraum' });
  // Ein fehlender Tag zählt als 0 (niemand aktiv), nicht als Lücke.
  const gap = sums.filter((r) => r.tag !== '2026-11-01');
  assert.equal(activeSpan(gap, W0, W1).jetzt, 300 / 7);
});

test('Vorzeitraum: begann die Zählung erst im Zeitraum, gibt es keinen Vergleich', () => {
  const a = activeSpan([{ tag: '2026-11-01', n: 10 }], W0, W1);
  assert.equal(a.vorher, null);
  assert.equal(trend(a.jetzt, a.vorher, 'prozent').art, 'keiner');
  assert.deepEqual(activeSpan([], W0, W1), { jetzt: null, vorher: null });
});

test('Ohne Vorzeitraum sagt der Pfeil, ab wann verglichen wird, und rechnet es aus dem Zählbeginn', () => {
  // Zählbeginn 1.11., 7 Tage Zeitraum, der Zeitraum endet gestern: am 15.11. ist der Zeitraum 8.–14.11.,
  // der Vorzeitraum 1.–7.11. ganz gezählt.
  assert.equal(firstActive([{ tag: '2026-11-03', n: 2 }, { tag: '2026-11-01', n: 10 }, { tag: '2026-10-30', n: 0 }]), '2026-11-01');
  assert.equal(firstActive([]), null);
  assert.equal(compareFrom('2026-11-01', 7), '2026-11-15');
  assert.equal(compareFrom('2020-11-20', 30), '2021-01-19');
  assert.equal(compareFrom(null, 7), null);
  // Gegen die echte Rechnung der Seite: an dem Tag, den compareFrom nennt, hat die Seite (Zeitraum bis gestern)
  // einen Vorzeitraum, einen Tag davor nicht. Aktive wie Neue, für 7 und 30 Tage.
  const first = '2026-11-01';
  for (const n of [7, 30]) {
    const heute = compareFrom(first, n);
    const sicht = (today) => { const days = lastDays(today, n), prev = prevSpan(days);
      return [activeSpan([{ tag: first, n: 4 }], days, prev).vorher, newSpan([{ tag: first, tage: 0, n: 3 }], days, prev).vorher]; };
    const [a1, n1] = sicht(heute), [a0, n0] = sicht(dayBefore(heute, 1));
    assert.ok(a1 !== null && n1 !== null, n + ' Tage: am genannten Tag gibt es den Vorzeitraum');
    assert.ok(a0 === null && n0 === null, n + ' Tage: einen Tag davor noch nicht');
  }
  // Mit Tag im Text, ohne Tag der ehrliche Satz, nie das alte „noch kein Vorzeitraum“.
  assert.equal(trend(5, null, 'prozent', '14.11.').text, 'Vergleich ab 14.11.');
  assert.equal(trend(5, null, 'prozent').text, 'davor noch nicht gezählt');
  assert.equal(trend(5, null, 'punkte', '').text, 'davor noch nicht gezählt');
  assert.equal(trend(5, 4, 'prozent', '14.11.').art, 'auf', 'mit Vorzeitraum zählt der Tag nicht');
  assert.equal(trend(null, null, 'prozent', '14.11.').text, 'noch kein Vergleich');
});

test('Die Seite nennt in Sätzen das echte Datum statt „im Zeitraum“ und rechnet den Vergleichstag', () => {
  const code = readFileSync(new URL('./client.js', import.meta.url), 'utf8');
  for (const alt of ['Downloads über die Webseite im Zeitraum', 'bester Tag im Zeitraum', 'zum ersten Mal gestartet\'.',
    'Nichts Auffälliges im Zeitraum', 'Hürden im Zeitraum', '\'Anteil an allen Meldungen im Zeitraum. Eine neue',
    'Im Zeitraum hat sich noch keine Installation']) assert.equal(code.includes(alt), false, alt);
  assert.ok(code.includes('spanFrom(days)') && code.includes('compareText(firstAge(ages), days)'));
});

test('Neue bisher: ohne vollen Zeitraum zählen die Neuen ab dem ersten Meldetag bis gestern', () => {
  assert.equal(newSince([], HEUTE), null);
  const ages = [{ tag: dayBefore(HEUTE, 4), tage: 0, n: 3 }, { tag: dayBefore(HEUTE, 2), tage: 0, n: 2 },
                { tag: dayBefore(HEUTE, 2), tage: 1, n: 9 }, { tag: HEUTE, tage: 0, n: 7 }];
  assert.deepEqual(newSince(ages, HEUTE), { n: 5, seit: dayBefore(HEUTE, 4) });
  assert.equal(newSpan(ages, W0, W1).jetzt, null);
});

test('Neue: ohne Alters-Meldungen null, mit Meldungen aus Alter 0 gezählt', () => {
  assert.deepEqual(newSpan([], W0, W1), { jetzt: null, vorher: null });
  const ages = [];
  // Vorvorwoche: 10 Neue am 15.10., davon am 22.10. noch 5 da.
  ages.push({ tag: '2026-10-15', tage: 0, n: 10 }, { tag: '2026-10-22', tage: 7, n: 5 });
  // Vorwoche: 4 Neue am 22.10. und 4 am 28.10.; am 29.10. und 04.11. noch je 3 da.
  ages.push({ tag: '2026-10-22', tage: 0, n: 4 }, { tag: '2026-10-28', tage: 0, n: 4 },
            { tag: '2026-10-29', tage: 7, n: 3 }, { tag: '2026-11-04', tage: 7, n: 3 });
  // Diese Woche: 6 Neue, heute zählt nicht mit; andere Alter zählen nicht als neu.
  ages.push({ tag: '2026-10-30', tage: 0, n: 6 }, { tag: HEUTE, tage: 0, n: 99 }, { tag: '2026-10-30', tage: 1, n: 50 });
  assert.deepEqual(newSpan(ages, W0, W1), { jetzt: 6, vorher: 8 });
});

test('Neue: begann die Alters-Meldung mitten im Zeitraum, gibt es für ihn keine Zahl', () => {
  assert.deepEqual(newSpan([{ tag: '2026-11-02', tage: 0, n: 5 }], W0, W1), { jetzt: null, vorher: null });
  assert.deepEqual(newSpan([{ tag: '2026-10-29', tage: 0, n: 5 }], W0, W1), { jetzt: 5, vorher: null });
});

test('Downloads im Zeitraum: Zuwachs des nie sinkenden Stands, Lücken schieben ihn weiter', () => {
  const downloadsWeek = (v) => downloadsSpan(v, W0, W1);
  const v = [
    { tag: '2026-10-21', je_gesehen: 100 },   // Ende der Vorvorwoche
    { tag: '2026-10-28', je_gesehen: 130 },   // Ende der Vorwoche
    { tag: '2026-11-02', je_gesehen: 170 },
    { tag: '2026-11-04', je_gesehen: 190 },   // Ende dieser Woche
    { tag: HEUTE, je_gesehen: 500 },          // heute zählt nicht
  ];
  assert.deepEqual(downloadsWeek(v), { jetzt: 60, vorher: 30 });
  // Messung fehlt am letzten Tag: der letzte Stand davor gilt.
  assert.deepEqual(downloadsWeek(v.filter((r) => r.tag !== '2026-11-04')), { jetzt: 40, vorher: 30 });
  // Mitschreiben begann erst am Ende des Vorzeitraums: kein Wert für ihn.
  assert.deepEqual(downloadsWeek(v.slice(1)), { jetzt: 60, vorher: null });
  assert.deepEqual(downloadsWeek([]), { jetzt: null, vorher: null });
});

test('stärkster Kanal im Zeitraum, sonst null', () => {
  assert.equal(topChannel([], W0), null);
  const k = [{ tag: '2026-11-01', kanal: 'discord', n: 3 }, { tag: '2026-11-02', kanal: 'forum', n: 2 },
             { tag: '2026-11-03', kanal: 'forum', n: 2 }, { tag: '2026-10-20', kanal: 'reddit', n: 50 },
             { tag: HEUTE, kanal: 'reddit', n: 50 }];
  assert.deepEqual(topChannel(k, W0), { kanal: 'forum', n: 4, gesamt: 7 });
});

test('Wochenkurve: Montag bis Sonntag, Schnitt der vollen Tage ab der ersten Meldung', () => {
  const sums = [{ tag: '2026-10-22', n: 10 }, { tag: '2026-10-25', n: 20 },  // Do und So
                { tag: '2026-10-27', n: 7 }, { tag: HEUTE, n: 999 }];
  const w = weeklyActive(sums, HEUTE);
  assert.deepEqual(w.map((x) => x.ab), ['2026-10-19', '2026-10-26', '2026-11-02']);
  assert.deepEqual(w.map((x) => x.tage), [4, 7, 3]);
  assert.equal(w[0].schnitt, 30 / 4);
  assert.equal(w[1].schnitt, 1);
  assert.equal(w[2].schnitt, 0);
  assert.deepEqual(weeklyActive([], HEUTE), []);
});

test('Markierungen: jede fertige Version einmal, gelöschte dabei, Vorabversionen nicht', () => {
  const m = releaseMarks(
    [{ tag: 'v5.1.0', am: '2026-10-20', vorab: false }, { tag: 'v5.1.1-rc1', am: '2026-10-25', vorab: true }],
    [{ version: 'v5.1.0', veroeffentlicht: '2026-10-20', vorab: 0 }, { version: 'v5.0.0', veroeffentlicht: '2026-10-01', vorab: 0 },
     { version: 'v4.9.0-rc2', veroeffentlicht: '2026-09-01', vorab: 1 }, { version: 'v3.0.0', veroeffentlicht: null, vorab: 0 }]);
  assert.deepEqual(m, [{ tag: 'v5.0.0', am: '2026-10-01' }, { tag: 'v5.1.0', am: '2026-10-20' }]);
});

test('die Rechnungen laufen auch, wenn der Bündler beim Hochladen __name-Aufrufe einsetzt', async () => {
  const { dashboardHtml } = await import('./dashboard.js');
  const code = dashboardHtml('abc').split('<script nonce="abc">')[1].split('</script>')[0];
  // So sieht der Text nach dem Bündeln von wrangler aus (keepNames): ein Aufruf in jeder Funktion.
  const bundled = code.replace(/function dayBefore\(([^)]*)\) \{/, (m) => m + ' __name(dayBefore, "dayBefore");');
  assert.ok(bundled.includes('__name(dayBefore'), 'Nachbildung des Bündlers greift nicht');
  const shim = bundled.indexOf('const __name'), first = bundled.indexOf('__name(');
  assert.ok(shim >= 0 && shim < first, 'der Helfer __name fehlt vor seinem ersten Aufruf');
});

test('das Skript der Seite lässt sich übersetzen und hält die Zeichen-Regel ein', async () => {
  for (const f of ERFOLG) {
    const src = f.toString();
    assert.ok(!src.includes('`') && !src.includes('$' + '{') && !src.includes(String.fromCharCode(92)), f.name);
  }
  const { dashboardHtml } = await import('./dashboard.js');
  const html = dashboardHtml('abc');
  const code = html.split('<script nonce="abc">')[1].split('</script>')[0];
  assert.doesNotThrow(() => new Function(code), 'Syntaxfehler im Skript der Seite');
  // Jede Rechnung aus erfolg.js steht im Skript (sonst bräche die Seite erst im Browser ab).
  for (const f of ERFOLG) assert.ok(code.includes('function ' + f.name + '('), f.name + ' fehlt im Skript');
});

import { sumDays, firstData, lastDays, prevSpan, spanDays } from './erfolg.js';

test('Zeiträume enden gestern, der Vorzeitraum ist gleich lang und schließt direkt an', () => {
  const days = lastDays(HEUTE, 30);
  assert.equal(days.length, 30);
  assert.equal(days[29], '2026-11-04');
  const prev = prevSpan(days);
  assert.equal(prev.length, 30);
  assert.equal(prev[29], dayBefore(days[0], 1));
  assert.deepEqual(lastDays(HEUTE, 7), W0);
  const kurz = [{ tag: '2026-11-04', n: 5 }, { tag: '2026-10-29', n: 2 }, { tag: '2026-10-28', n: 3 },
    { tag: '2026-10-22', n: 4 }, { tag: '2026-10-21', n: 8 }, { tag: '2026-11-05', n: 9 }];
  assert.deepEqual([sumDays(kurz, W0), sumDays(kurz, W1)], [7, 7]);
});

test('die Tageskurve beginnt am ersten Tag mit Meldungen', () => {
  assert.equal(firstData([0, 0, 0, 4, 0, 6]), 3);
  assert.equal(firstData([0, 0]), 0);
  assert.equal(firstData([2, 0]), 0);
});

// ---------------------------------------------------------------- Besuche der Webseite mit ?ref=

import { channelList } from './erfolg.js';

function visitReq(query, { agent = 'Mozilla/5.0 (Windows NT 10.0) Firefox/130.0', method = 'GET', host = 'nutzung-versekit.xharig.com' } = {}) {
  const req = new Request(`https://${host}/besuch${query}`, { method, headers: { 'user-agent': agent, 'cf-connecting-ip': '203.0.113.11' } });
  Object.defineProperty(req, 'cf', { value: { country: 'RU', city: 'Moskau' } });
  return req;
}
const visitRows = (e) => rows(e.DB.db, 'besuche');
const TODAY = () => new Date().toISOString().slice(0, 10);

test('Vorbedingung: ein Besuch mit gültigem ?ref= wird je Tag und Kanal gezählt (echtes SQLite)', async () => {
  const e = { ...env(), DB: realD1() };
  for (const ref of ['pipeline', 'pipeline', 'forum']) {
    const r = await worker.fetch(visitReq('?ref=' + ref), e);
    assert.equal(r.status, 204, ref);
    assert.equal(await r.text(), '', 'leere Antwort');
  }
  assert.deepEqual(visitRows(e), [{ tag: TODAY(), kanal: 'forum', n: 1 }, { tag: TODAY(), kanal: 'pipeline', n: 2 }]);
  const cols = e.DB.db.prepare('PRAGMA table_info(besuche)').all().map((x) => x.name);
  assert.deepEqual(cols, ['tag', 'kanal', 'n'], 'kein Land, keine Kennung');
});

test('Besuch: ein falsches oder fehlendes ?ref= wird abgelehnt und nichts gezählt', async () => {
  const bad = ['', '?ref=', '?x=1', '?ref=Discord', '?ref=dis-cord', '?ref=' + 'a'.repeat(21), '?ref=x1', '?ref=%C3%BC',
               '?ref=%3Cscript%3E', '?ref=a%20b', '?ref=../etc', '?ref=a;DROP'];
  for (const q of bad) {
    const e = { ...env(), DB: realD1() };
    const r = await worker.fetch(visitReq(q), e);
    assert.equal(r.status, 400, q);
    assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM besuche').get().n, 0, q);
  }
  // Grenze: genau 20 Zeichen gelten.
  const e = { ...env(), DB: realD1() };
  assert.equal((await worker.fetch(visitReq('?ref=' + 'a'.repeat(20)), e)).status, 204);
  assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM besuche').get().n, 1);
});

test('Besuch: Roboter zählen nicht, nur GET gilt, ohne Einrichtung kommt 503', async () => {
  let e = { ...env(), DB: realD1() };
  for (const agent of ['Discordbot/2.0', 'Googlebot/2.1', 'curl/8.0', 'HeadlessChrome/120', '']) {
    const r = await worker.fetch(visitReq('?ref=pipeline', { agent }), e);
    assert.equal(r.status, 204, agent);
  }
  assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM besuche').get().n, 0, 'Roboter');
  for (const method of ['POST', 'PUT', 'DELETE']) {
    const req = visitReq('?ref=pipeline', { method });
    assert.equal((await worker.fetch(req, e)).status, 405, method);
  }
  assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM besuche').get().n, 0, 'andere Methoden');
  assert.equal((await worker.fetch(visitReq('?ref=pipeline'), env0())).status, 503, 'ohne Datenbank');
});

test('Besuch: die Mengenbremse hält Wiederholungen zurück, ein klemmender Zähler stört nicht', async () => {
  let e = { ...env(), DB: realD1(), LIMIT: { limit: async () => ({ success: false }) } };
  assert.equal((await worker.fetch(visitReq('?ref=pipeline'), e)).status, 204);
  assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM besuche').get().n, 0, 'gebremst');
  const keys = [];
  e = { ...env(), DB: realD1(), LIMIT: { limit: async ({ key }) => { keys.push(key); return { success: true }; } } };
  await worker.fetch(visitReq('?ref=pipeline'), e);
  assert.deepEqual(keys, ['besuch:203.0.113.11'], 'eigener Schlüssel, getrennt von Downloads und Meldungen');
  e = { ...env(), DB: realD1() };
  e.DB.db.exec('DROP TABLE besuche');
  assert.equal((await worker.fetch(visitReq('?ref=pipeline'), e)).status, 204, 'Tabelle fehlt');
  e = { ...env(), DB: { prepare: () => ({ bind: () => ({ run: async () => { throw new Error('weg'); } }) }) } };
  assert.equal((await worker.fetch(visitReq('?ref=pipeline'), e)).status, 204, 'Datenbank klemmt');
});

test('Besuch: weder IP noch Land noch Stadt landen in der Datenbank', async () => {
  const e = { ...env(), DB: realD1() };
  await worker.fetch(visitReq('?ref=pipeline'), e);
  const stored = JSON.stringify(e.DB.db.prepare('SELECT * FROM besuche').all());
  for (const secret of ['203.0.113.11', 'Moskau', 'RU']) assert.ok(!stored.includes(secret), secret);
});

test('Besuch: nur unter der Zähler-Adresse; auf der Webseite und auf dem Statistik-Host zählt /besuch nicht', async () => {
  // Auf dem Statistik-Host sitzt die Übersicht: ohne Zeichen 403, mit Zeichen 404, gezählt wird nie.
  {
    const e = { ...env(), DB: realD1() };
    const req = () => { const r = new Request('https://statistik-versekit.xharig.com/besuch?ref=pipeline',
      { headers: { 'user-agent': 'Mozilla/5.0 Firefox/130.0', 'cf-connecting-ip': '203.0.113.11' } }); return r; };
    assert.equal((await worker.fetch(req(), e, ctxCollect(), verify)).status, 403);
    const signed = new Request(req(), { headers: { 'user-agent': 'Mozilla/5.0 Firefox/130.0', 'cf-access-jwt-assertion': await token() } });
    assert.equal((await worker.fetch(signed, e, ctxCollect(), verify)).status, 404);
    assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM besuche').get().n, 0);
  }
  // /besuch auf der Webseiten-Adresse geht an die Webseite weiter (nicht an den Zähler).
  const before = globalThis.fetch; const seen = [];
  globalThis.fetch = async (req) => { seen.push(new URL(req.url).pathname); return new Response('seite'); };
  try {
    const e = { ...env(), DB: realD1() };
    const req = new Request('https://xharig.com/besuch?ref=pipeline', { headers: { 'user-agent': 'Mozilla/5.0 Firefox/130.0' } });
    await worker.fetch(req, e, ctxCollect());
    assert.deepEqual(seen, ['/besuch']);
    assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM besuche').get().n, 0);
  } finally {
    globalThis.fetch = before;
  }
});

test('die Übersicht und die Sicherung enthalten die Besuche; Kanäle reichen über den ganzen Zeitraum', async () => {
  const e = { ...env(), DB: realD1() };
  const old = (n) => new Date(Date.now() - n * 86400000).toISOString().slice(0, 10);
  e.DB.db.exec("INSERT INTO downloads_kanal VALUES ('" + old(60) + "', 'forum', 4), ('" + old(2) + "', 'forum', 1)");
  e.DB.db.exec("INSERT INTO besuche VALUES ('" + old(60) + "', 'forum', 9), ('" + old(2) + "', 'pipeline', 7)");
  globalThis.fetch = async () => new Response('[]');
  const get = async (days) => (await worker.fetch(statsReq('/daten?tage=' + days, await token()), e, undefined, verify)).json();
  const d90 = await get(90);
  assert.deepEqual(d90.kanaele.map((r) => [r.kanal, r.n]).sort(), [['forum', 1], ['forum', 4]], '90 Tage: auch der alte Eintrag');
  assert.deepEqual(d90.besuche.map((r) => [r.kanal, r.n]).sort(), [['forum', 9], ['pipeline', 7]], 'Besuche über denselben Zeitraum wie die Kanäle');
  const d30 = await get(30);
  assert.deepEqual(d30.besuche.map((r) => [r.kanal, r.n]), [['pipeline', 7]]);
  assert.deepEqual(d30.kanaele.map((r) => r.n), [1], 'die Wochenzahl braucht nur die letzten Tage');
  e.DB.db.exec('DROP TABLE besuche');
  assert.deepEqual((await get(90)).besuche, [], 'fehlt die Tabelle, bleibt der Block leer statt der Seite');
  const e2 = { ...env0(), DB: realD1(), SERVICE_ID: 'abc.access' };
  e2.DB.db.exec("INSERT INTO besuche VALUES ('2026-11-01', 'pipeline', 3)");
  const j = await (await worker.fetch(statsReq('/export', await token({ email: undefined, common_name: 'abc.access' })), e2, undefined, verify)).json();
  assert.deepEqual(j.besuche, [{ tag: '2026-11-01', kanal: 'pipeline', n: 3 }]);
});

test('Kanalliste: alle Kanäle des Zeitraums, absteigend, dazu „ohne Kennzeichen“', () => {
  const days = ['2026-11-01', '2026-11-02', '2026-11-03'];
  const dl = [{ tag: '2026-11-01', kanal: 'forum', n: 2 }, { tag: '2026-11-02', kanal: 'forum', n: 1 },
              { tag: '2026-11-02', kanal: 'discord', n: 5 }, { tag: '2026-10-01', kanal: 'reddit', n: 99 }];
  const visits = [{ tag: '2026-11-01', kanal: 'forum', n: 10 }, { tag: '2026-11-03', kanal: 'pipeline', n: 20 },
                  { tag: '2026-11-03', kanal: 'forum', n: 5 }, { tag: '2026-10-01', kanal: 'reddit', n: 99 }];
  // Alle Downloads über die Kurzlinks: 8 mit Kennzeichen (2+1+5) und 4 ohne; der alte Tag zählt nicht.
  const short = [{ tag: '2026-11-01', n: 6 }, { tag: '2026-11-02', n: 6 }, { tag: '2026-10-01', n: 500 }];
  assert.deepEqual(channelList(dl, visits, short, days), [
    { kanal: 'discord', downloads: 5, besuche: 0 },
    { kanal: null, downloads: 4, besuche: null },
    { kanal: 'forum', downloads: 3, besuche: 15 },
    { kanal: 'pipeline', downloads: 0, besuche: 20 }]);
  const list = channelList(dl, visits, short, days);
  assert.deepEqual(list.map((r) => r.kanal), ['discord', null, 'forum', 'pipeline']);
  assert.equal(list.filter((r) => r.kanal === null).length, 1, '„ohne Kennzeichen“ genau einmal');
  assert.equal(list.find((r) => r.kanal === null).downloads, 4);
  assert.ok(!list.some((r) => r.kanal === 'reddit'), 'außerhalb des Zeitraums');
});

test('Kanalliste: Gleichstand nach Besuchen, dann Name; leer ohne jede Zahl; Kanalname „constructor“', () => {
  const days = ['2026-11-01'];
  const dl = [{ tag: '2026-11-01', kanal: 'zeta', n: 2 }, { tag: '2026-11-01', kanal: 'alfa', n: 2 },
              { tag: '2026-11-01', kanal: 'mitte', n: 2 }];
  const vs = [{ tag: '2026-11-01', kanal: 'mitte', n: 7 }];
  assert.deepEqual(channelList(dl, vs, [{ tag: '2026-11-01', n: 6 }], days).map((r) => r.kanal),
    ['mitte', 'alfa', 'zeta', null]);
  assert.deepEqual(channelList([], [], [], days), []);
  assert.deepEqual(channelList([], [], [{ tag: '2026-10-01', n: 4 }], days), [], 'nur Zahlen außerhalb');
  // Nur Downloads ohne Kennzeichen: eine Zeile.
  assert.deepEqual(channelList([], [], [{ tag: '2026-11-01', n: 4 }], days), [{ kanal: null, downloads: 4, besuche: null }]);
  const odd = channelList([{ tag: '2026-11-01', kanal: 'constructor', n: 3 }], [{ tag: '2026-11-01', kanal: 'constructor', n: 1 }],
    [{ tag: '2026-11-01', n: 3 }], days);
  assert.deepEqual(odd, [{ kanal: 'constructor', downloads: 3, besuche: 1 }, { kanal: null, downloads: 0, besuche: null }]);
  assert.deepEqual(topChannel([{ tag: '2026-11-01', kanal: 'constructor', n: 3 }], weekDays('2026-11-02', 0)), { kanal: 'constructor', n: 3, gesamt: 3 });
});

// Das Skript der Webseite (assets/besuch.js), in einer leeren Umgebung ausgeführt:
// es sieht nur die Adresse und `fetch`, nichts sonst.
import vm from 'node:vm';
const BESUCH = readFileSync(new URL('../../assets/besuch.js', import.meta.url), 'utf-8');

function runBesuch(search, { fetchFails = false } = {}) {
  const calls = [];
  const sandbox = {
    window: { location: { search } }, URLSearchParams,
    fetch: (url, opts) => { calls.push([url, opts]); return fetchFails ? Promise.reject(new Error('aus')) : Promise.resolve(); },
  };
  vm.runInNewContext(BESUCH, sandbox);
  return calls;
}

test('Webseite: mit gültigem ?ref= geht genau eine Meldung an den Zähler, ohne Cookie und Kennung', () => {
  const calls = runBesuch('?ref=pipeline');
  assert.equal(calls.length, 1);
  assert.equal(calls[0][0], 'https://nutzung-versekit.xharig.com/besuch?ref=pipeline');
  assert.equal(calls[0][1].method, 'GET');
  assert.equal(calls[0][1].credentials, 'omit', 'keine Cookies');
  assert.equal(calls[0][1].mode, 'no-cors');
  assert.equal(calls[0][1].keepalive, true);
  assert.equal(calls[0][1].referrerPolicy, 'no-referrer');
  assert.equal(runBesuch('?x=1&ref=forum&y=2').length, 1, 'ref zwischen anderen Angaben');
});

test('Webseite: ohne oder mit falschem ?ref= wird nichts gesendet', () => {
  for (const q of ['', '?', '?ref=', '?x=1', '?ref=Discord', '?ref=dis-cord', '?ref=' + 'a'.repeat(21), '?ref=x1', '?ref=%3Cscript%3E',
                   '?ref=a%26b=c', '?ref=../x']) {
    assert.equal(runBesuch(q).length, 0, q);
  }
  assert.equal(runBesuch('?ref=' + 'a'.repeat(20)).length, 1, 'genau 20 Zeichen gelten');
});

test('Webseite: ein gescheiterter Abruf bricht die Seite nicht ab; Skript ohne Speicher und ohne Inline-Code', async () => {
  assert.doesNotThrow(() => runBesuch('?ref=pipeline', { fetchFails: true }));
  await new Promise((r) => setImmediate(r));   // die abgelehnte Zusage darf nichts Unbehandeltes hinterlassen
  assert.doesNotThrow(() => vm.runInNewContext(BESUCH, { window: {}, URLSearchParams, fetch: () => { throw new Error('x'); } }));
  const code = BESUCH.replace(/\/\/[^\n]*/g, '');   // Kommentare dürfen das Wort nennen
  for (const word of ['cookie', 'localStorage', 'sessionStorage', 'indexedDB', 'sendBeacon', 'eval(', 'innerHTML']) {
    assert.ok(!code.toLowerCase().includes(word.toLowerCase()), word);
  }
  // Dieselbe Regel wie im Worker: eine Adresse, die der Zähler ablehnt, wird gar nicht erst gesendet.
  const toml = readFileSync(new URL('./wrangler.toml', import.meta.url), 'utf-8');
  assert.ok(toml.includes('pattern = "nutzung-versekit.xharig.com"'), 'Adresse des Zählers');
});

import { REF_RE, MAX_CHANNELS, OTHER_CHANNEL, MAX_ROWS, countChannel } from './worker.js';

test('„Dieselbe Regel“: Skript der Webseite und Worker nehmen genau dieselben Kennzeichen', async () => {
  // Der Quelltext der Regel im Skript ist der des Workers ...
  const inScript = BESUCH.match(/\/\^\[a-z\]\{1,20\}\$\//);
  assert.ok(inScript, 'Regel im Skript nicht gefunden');
  assert.equal(inScript[0], String(REF_RE), 'Skript und REF_RE weichen ab');
  // ... und für jede Eingabe sagen beide dasselbe: das Skript sendet genau dann, wenn REF_RE sie annimmt.
  const inputs = ['pipeline', 'a', 'z', 'a'.repeat(20), 'a'.repeat(21), '', 'A', 'Discord', 'dis-cord', 'dis_cord', 'x1', '1',
                  'ü', 'a b', 'a\nb', 'a\n', ' a', 'a ', '../x', '<script>', 'a%b', 'a.b', 'ab\u0000', 'аbc', 'ǆ', 'ﬁ'];
  let accepted = 0;
  for (const x of inputs) {
    const sent = runBesuch('?ref=' + encodeURIComponent(x)).length === 1;
    const worker_ = channel(new Request('https://nutzung-versekit.xharig.com/besuch?ref=' + encodeURIComponent(x))) !== null;
    assert.equal(REF_RE.test(x), sent, 'Skript und REF_RE: ' + JSON.stringify(x));
    assert.equal(REF_RE.test(x), worker_, 'Worker und REF_RE: ' + JSON.stringify(x));
    if (sent) accepted += 1;
  }
  assert.ok(accepted >= 4 && accepted < inputs.length, 'Vorbedingung: die Liste enthält Angenommenes und Abgelehntes');
});

test('Kanalflut: 1000 verschiedene Namen ergeben je Tag höchstens 30 Kanäle plus „sonstige“ (Besuche und Downloads)', async () => {
  const names = [];
  const letters = 'abcdefghijklmnopqrstuvwxyz';
  for (let i = 0; i < 1000; i++) names.push(letters[i % 26] + letters[Math.floor(i / 26) % 26] + letters[Math.floor(i / 676)]);
  assert.equal(new Set(names).size, 1000);
  const e = { ...env(), DB: realD1() };
  for (const n of names) {
    assert.equal((await worker.fetch(visitReq('?ref=' + n), e)).status, 204);
    const c = ctxCollect(); await worker.fetch(short('/windows?ref=' + n), e, c); await Promise.all(c.p);
  }
  for (const table of ['besuche', 'downloads_kanal']) {
    const all = e.DB.db.prepare('SELECT kanal, n FROM ' + table).all();
    assert.ok(all.length <= MAX_CHANNELS + 1, table + ': ' + all.length + ' Zeilen');
    assert.equal(all.length, MAX_CHANNELS + 1, table + ': die Grenze wird erreicht');
    const rest = all.find((r) => r.kanal === OTHER_CHANNEL);
    assert.equal(rest.n, 1000 - MAX_CHANNELS, table + ': der Rest steht unter sonstige');
    assert.equal(all.reduce((s, r) => s + r.n, 0), 1000, table + ': nichts geht verloren');
  }
});

test('Kanalflut: ein Kanal, der schon steht, zählt weiter; sonstige selbst zählt; die Grenze gilt je Tag', async () => {
  const e = { ...env(), DB: realD1() };
  const db = e.DB.db;
  const put = (day, k) => countChannel(e.DB, 'besuche', day, k);
  const name = (i) => 'kanal' + String.fromCharCode(97 + (i % 26)) + String.fromCharCode(97 + Math.floor(i / 26));
  for (let i = 0; i < MAX_CHANNELS; i++) await put('2026-11-01', name(i));
  await put('2026-11-01', 'neu');             // 31. Name: wandert nach sonstige
  await put('2026-11-01', name(0));           // bekannter Name: zählt weiter
  await put('2026-11-01', OTHER_CHANNEL);     // „sonstige“ direkt gewählt: derselbe Topf
  await put('2026-11-02', 'neu');             // anderer Tag: wieder Platz
  const n = (day, k) => (db.prepare('SELECT n FROM besuche WHERE tag = ? AND kanal = ?').get(day, k) || {}).n;
  assert.equal(n('2026-11-01', 'neu'), undefined);
  assert.equal(n('2026-11-01', OTHER_CHANNEL), 2);
  assert.equal(n('2026-11-01', name(0)), 2);
  assert.equal(n('2026-11-02', 'neu'), 1);
  assert.equal(db.prepare("SELECT COUNT(*) AS n FROM besuche WHERE tag = '2026-11-01'").get().n, MAX_CHANNELS + 1);
});

test('Kanalflut: ein früh gewähltes „sonstige“ nimmt keinen der 30 Plätze weg', async () => {
  const e = { ...env(), DB: realD1() };
  await countChannel(e.DB, 'besuche', '2026-11-01', OTHER_CHANNEL);
  const name = (i) => 'kanal' + String.fromCharCode(97 + (i % 26)) + String.fromCharCode(97 + Math.floor(i / 26));
  for (let i = 0; i < MAX_CHANNELS; i++) await countChannel(e.DB, 'besuche', '2026-11-01', name(i));
  const named = e.DB.db.prepare("SELECT COUNT(*) AS n FROM besuche WHERE tag = '2026-11-01' AND kanal <> ?").get(OTHER_CHANNEL).n;
  assert.equal(named, MAX_CHANNELS, 'alle 30 Namen stehen einzeln da');
  assert.equal(e.DB.db.prepare("SELECT n FROM besuche WHERE kanal = ?").get(OTHER_CHANNEL).n, 1, 'sonstige blieb bei 1');
});

test('Kanalflut: Übersicht und Sicherung holen höchstens MAX_ROWS Zeilen, die größten zuerst', async () => {
  const e = { ...env0(), DB: realD1(), SERVICE_ID: 'abc.access' };
  const db = e.DB.db;
  const day = (n) => new Date(Date.now() - n * 86400000).toISOString().slice(0, 10);
  db.exec('BEGIN');
  const ins = db.prepare('INSERT INTO besuche VALUES (?, ?, ?)'), ins2 = db.prepare('INSERT INTO downloads_kanal VALUES (?, ?, ?)');
  for (let d = 1; d <= 20; d++) for (let k = 0; k < 40; k++) {   // 800 Zeilen, von Hand an der Grenze vorbei geschrieben
    ins.run(day(d), 'k' + String.fromCharCode(97 + (k % 26)) + String.fromCharCode(97 + Math.floor(k / 26)), k + 1);
    ins2.run(day(d), 'k' + String.fromCharCode(97 + (k % 26)) + String.fromCharCode(97 + Math.floor(k / 26)), k + 1);
  }
  db.exec('COMMIT');
  globalThis.fetch = async () => new Response('[]');
  const d = await (await worker.fetch(statsReq('/daten?tage=30', await token({ email: MAIL })), { ...e, ERLAUBTE_MAIL: MAIL, SERVICE_ID: '' }, undefined, verify)).json();
  assert.equal(d.besuche.length, MAX_ROWS);
  assert.equal(d.kanaele.length, MAX_ROWS);
  assert.equal(d.besuche[0].n, 40, 'die größten zuerst');
  assert.ok(d.besuche.every((r, i, a) => i === 0 || a[i - 1].n >= r.n), 'absteigend');
  const j = await (await worker.fetch(statsReq('/export', await token({ email: undefined, common_name: 'abc.access' })), e, undefined, verify)).json();
  assert.equal(j.besuche.length, MAX_ROWS);
  assert.equal(j.downloads_kanal.length, MAX_ROWS);
});

test('Webseite: alle zehn Seiten laden das Skript, kein Inline-Skript dafür, die Adresse stimmt', () => {
  const pages = ['', 'rundgang/', 'herunterladen/', 'fragen/', 'aenderungen/'];
  for (const lang of ['', 'en/']) {
    for (const p of pages) {
      const file = lang + p + 'index.html';
      const html = readFileSync(new URL('../../' + file, import.meta.url), 'utf-8');
      const up = '../'.repeat(file.split('/').length - 1);
      assert.ok(html.includes('<script src="' + up + 'assets/besuch.js?v=1"></script>'), file);
      assert.ok(!/<script>[^<]*besuch/.test(html), file + ' Inline-Skript');
    }
  }
  // Die Datei steht so im Repo, dass die Seite sie ausliefert.
  assert.ok(BESUCH.includes("'https://nutzung-versekit.xharig.com/besuch?ref='"));
});

// ---------------------------------------------------------------- Felder ab VerseKit 5.9

import { EVENTS, SETUP_STEPS, WINDOW_STEPS, MAX_PAUSE, MAX_SETUP_AGE, FEATURES, TILES } from './pages.js';
import { NEW_TABLES, PAUSE_NONE, PAUSE_FIRST } from './worker.js';

const V59 = {
  ...FULL, v: '5.9.0', alter: 2, pause: 1,
  // liste nur beim Start geöffnet (keine Nutzung), laeden über die Seitenleiste (Handel genutzt)
  pages: { liste: 1, laeden: 2 }, entry: { liste: { start: 1 }, laeden: { seitenleiste: 2 } },
  actions: { lager_scan: 1 },
  funktionen: { overlay_gezeigt: 4, streamdeck_taste: 2 },
  einrichtung: ['spielordner', 'spiel_gelesen'],
  fenster: { unter_1: 3, '15_60': 1 },
};
const table = (e, t) => rows(e.DB.db, t).map((x) => Object.values(x).slice(1));

test('Vorbedingung: eine Meldung ab 5.9 landet in den sechs neuen Tabellen (echtes SQLite)', async () => {
  const e = { ...env(), DB: realD1() };
  assert.equal((await worker.fetch(ping(V59), e)).status, 204);
  assert.deepEqual(table(e, 'meldungen_pause'), [[1, 1]]);
  assert.deepEqual(table(e, 'meldungen_gruppe'), [['neu', 1]]);
  // Bauplan-Liste nur beim Start offen: keine Nutzung. Handel über die Seitenleiste,
  // Lager über eine Handlung, Overlay und Stream Deck über Ereignisse.
  assert.deepEqual(table(e, 'funktionen_nutzer'),
    [['handel', 'neu', 1], ['lager', 'neu', 1], ['overlay', 'neu', 1], ['streamdeck', 'neu', 1]]);
  assert.deepEqual(table(e, 'ereignisse'), [['overlay_gezeigt', 4], ['streamdeck_taste', 2]]);
  assert.deepEqual(table(e, 'einrichtung'), [['_basis', 1], ['spiel_gelesen', 1], ['spielordner', 1]]);
  assert.deepEqual(table(e, 'fenster'), [['15_60', 1], ['unter_1', 3]]);
  // Eine zweite Meldung zählt dazu; die Installation zählt weiter genau einmal je Meldung.
  await worker.fetch(ping({ ...V59, alter: 30, pause: 0 }), e);
  assert.deepEqual(table(e, 'meldungen_gruppe'), [['neu', 1], ['treu', 1]]);
  // Die Gruppe „treu“ reicht bis zum höchsten gemeldeten Alter.
  await worker.fetch(ping({ ...V59, alter: 45, pause: 0 }), e);
  await worker.fetch(ping({ ...V59, alter: 60, pause: 0 }), e);
  assert.deepEqual(table(e, 'meldungen_gruppe'), [['neu', 1], ['treu', 3]]);
  assert.equal(e.DB.db.prepare("SELECT SUM(n) AS n FROM ereignisse WHERE ereignis = 'overlay_gezeigt'").get().n, 16);
  assert.equal(e.DB.db.prepare("SELECT n FROM einrichtung WHERE schritt = '_basis'").get().n, 1, 'Alter 30 zählt nicht zur Einrichtung');
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM tage').get().n, 4);
});

test('ältere Meldungen bleiben gültig: Pause fehlt, Funktionen kommen aus Seiten und Handlungen', async () => {
  const e = { ...env(), DB: realD1() };
  assert.equal((await worker.fetch(ping({ ...FULL, ...NAV }), e)).status, 204);
  assert.deepEqual(table(e, 'meldungen_pause'), [[PAUSE_NONE, 1]]);
  assert.deepEqual(table(e, 'meldungen_gruppe'), [['unbekannt', 1]]);
  // NAV: liste 3 Aufrufe davon 1 beim Start, verkauf und laeden über die Seitenleiste, lager_scan.
  assert.deepEqual(table(e, 'funktionen_nutzer').map((r) => r[0]), ['bauplaene', 'handel', 'lager']);
  for (const t of ['ereignisse', 'einrichtung', 'fenster']) assert.deepEqual(table(e, t), [], t);
  // Eine Fassung ab 5.8.2 ohne Pause ist die allererste Meldung, eine ältere weiß es nicht.
  await worker.fetch(ping({ ...FULL, v: '5.8.2' }), e);
  await worker.fetch(ping({ ...FULL, v: '5.9.0-rc1' }), e);
  await worker.fetch(ping({ ...FULL, v: '5.10.2' }), e);
  await worker.fetch(ping({ ...FULL, v: '5.8.1' }), e);
  assert.deepEqual(table(e, 'meldungen_pause'), [[PAUSE_FIRST, 3], [PAUSE_NONE, 2]]);
});

test('falsche Felder ab 5.9 werden abgelehnt, die ganze Meldung', async () => {
  const bad = [
    { pause: -1 }, { pause: MAX_PAUSE + 1 }, { pause: 1.5 }, { pause: '3' }, { pause: null }, { pause: true },
    { funktionen: { unbekannt: 1 } }, { funktionen: { overlay_gezeigt: 0 } }, { funktionen: { overlay_gezeigt: MAX_COUNT + 1 } },
    { funktionen: { overlay_gezeigt: '2' } }, { funktionen: [['overlay_gezeigt', 1]] }, { funktionen: { 'Gladius': 1 } },
    { funktionen: JSON.parse('{"__proto__": 1}') },
    { einrichtung: ['spielordner', 'spielordner'] }, { einrichtung: ['fremd'] }, { einrichtung: 'spielordner' },
    { einrichtung: [1] }, { einrichtung: { spielordner: 1 } }, { einrichtung: [...Object.keys(SETUP_STEPS), 'x'] },
    { fenster: { unter_2: 1 } }, { fenster: { unter_1: 0 } }, { fenster: { unter_1: 2.5 } }, { fenster: ['unter_1'] },
    { fenster: { 'C:/Spiele': 1 } },
  ];
  for (const b of bad) {
    const e = env();
    const r = await worker.fetch(ping({ ...V59, ...b }), e);
    assert.equal(r.status, 400, JSON.stringify(b));
    assert.equal(e.DB.calls.length, 0, JSON.stringify(b));
  }
  assert.equal((await worker.fetch(ping(V59), env())).status, 204, 'Gegenprobe: ohne Fehler geht sie durch');
});

test('Einrichtung zählt nur bei Installationen bis MAX_SETUP_AGE Tage mit dem Feld', async () => {
  const e = { ...env(), DB: realD1() };
  for (const alter of [0, MAX_SETUP_AGE, MAX_SETUP_AGE + 1]) await worker.fetch(ping({ ...V59, alter }), e);
  const { alter: _a, ...ohneAlter } = V59;
  await worker.fetch(ping(ohneAlter), e);
  const { einrichtung: _e, ...ohneFeld } = V59;
  await worker.fetch(ping(ohneFeld), e);
  assert.deepEqual(table(e, 'einrichtung'), [['_basis', 2], ['spiel_gelesen', 2], ['spielordner', 2]]);
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM meldungen_gruppe').get().n, 5);
});

test('die neuen Tabellen kennen weder Version noch Land noch System', () => {
  const db = realD1().db;
  for (const t of NEW_TABLES) {
    const cols = db.prepare(`PRAGMA table_info(${t})`).all().map((c) => c.name);
    assert.ok(cols.length >= 3, t + ' fehlt im Schema');
    for (const c of cols) assert.ok(['tag', 'n', 'pause', 'gruppe', 'funktion', 'ereignis', 'schritt', 'stufe'].includes(c), `${t}.${c}`);
  }
});

test('fehlen die neuen Tabellen noch, zählt die Installation trotzdem und die Übersicht bleibt erreichbar', async () => {
  const e = { ...env(), DB: realD1() };
  for (const t of NEW_TABLES) e.DB.db.exec('DROP TABLE ' + t);
  assert.equal((await worker.fetch(ping(V59), e)).status, 204);
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM tage').get().n, 1);
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM seiten').get().n, 3, 'die Seitenzähler zählen weiter');
  globalThis.fetch = async () => new Response('[]');
  const d = await (await worker.fetch(statsReq('/daten?tage=30', await token()), e, undefined, verify)).json();
  for (const t of NEW_TABLES) assert.deepEqual(d[t], [], t);
});

test('die größte mögliche Meldung ab 5.9 passt unter MAX_BYTES und wird angenommen', async () => {
  const ids = Object.keys(PAGES);
  const longest = ids.slice().sort((a, b) => b.length - a.length);
  const big = {
    v: '999.999.999-rc9999', os: 'windows', ui: 'de', game: 'en', rc: false, autostart: true, update: false,
    sd_verbunden: true, sd_version: '999.999.999.99999', tp_verbunden: true,
    overlay: 'popup', tr: 'x'.repeat(40), view: 'karten', tiles_off: Object.keys(TILES), alter: MAX_SETUP_AGE,
    mods: Array.from({ length: 12 }, (_, i) => String.fromCharCode(97 + i).repeat(20)),
    pages: Object.fromEntries(ids.map((p) => [p, MAX_COUNT])),
    // Der Weg `start` mit 1, sonst wären alle Aufrufe beim Start und keine Seite genutzt.
    entry: Object.fromEntries(ids.map((p) => [p, Object.fromEntries(Object.keys({ ...ROUTES, ...ROUTES_V5 })
      .map((w) => [w, w === 'start' ? 1 : MAX_COUNT]))])),
    clicks: Object.fromEntries(ids.map((p) => [p, Object.fromEntries(
      Array.from({ length: MAX_CLICKS + 1 }, (_, k) => [String(k), MAX_COUNT]))])),
    misses: Object.fromEntries(Array.from({ length: MAX_MISS_PAIRS }, (_, i) =>
      [longest[i % 4] + '>' + longest[4 + (i % 16)], MAX_COUNT])),
    actions: Object.fromEntries([...Object.keys(ACTIONS), ...Object.keys(SEARCH)].map((k) => [k, MAX_COUNT])),
    pause: MAX_PAUSE,
    funktionen: Object.fromEntries(Object.keys(EVENTS).map((k) => [k, MAX_COUNT])),
    einrichtung: Object.keys(SETUP_STEPS),
    fenster: Object.fromEntries(Object.keys(WINDOW_STEPS).map((k) => [k, MAX_COUNT])),
  };
  const size = new TextEncoder().encode(JSON.stringify(big)).length;
  assert.ok(size <= MAX_BYTES, `${size} Byte > ${MAX_BYTES}`);
  const e = { ...env(), DB: realD1() };
  assert.equal((await worker.fetch(ping(big), e)).status, 204, `${size} Byte`);
  assert.equal(e.DB.db.prepare('SELECT COUNT(*) AS n FROM funktionen_nutzer').get().n, Object.keys(FEATURES).length,
    'jede Funktion genutzt');
});

test('die Übersicht bekommt die neuen Tabellen samt Vorzeitraum, das Alter für Tag 30, die Sicherung alles', async () => {
  const e = { ...env0(), DB: realD1(), SERVICE_ID: 'abc.access' };
  const day = (n) => new Date(Date.now() - n * 86400000).toISOString().slice(0, 10);
  for (const t of NEW_TABLES) {
    const [a, b] = { meldungen_pause: ['pause', '3'], meldungen_gruppe: ['gruppe', "'neu'"], ereignisse: ['ereignis', "'overlay_gezeigt'"],
      einrichtung: ['schritt', "'_basis'"], fenster: ['stufe', "'unter_1'"], funktionen_nutzer: ['funktion, gruppe', "'lager', 'neu'"] }[t];
    // Tag 100 liegt vor dem Vorzeitraum und vor den 12 Wochen der Funktionen.
    for (const n of [10, 50, 100]) e.DB.db.exec(`INSERT INTO ${t} (tag, ${a}, n) VALUES ('${day(n)}', ${b}, 1)`);
  }
  for (const n of [55, 80, 100]) e.DB.db.exec(`INSERT INTO installationen_alter VALUES ('${day(n)}', 0, 1)`);
  e.DB.db.exec(`INSERT INTO tage VALUES ('${day(50)}', '5.9.0', 'linux', 'DE', 1), ('${day(70)}', '5.9.0', 'linux', 'DE', 1)`);
  globalThis.fetch = async () => new Response('[]');
  const d = await (await worker.fetch(statsReq('/daten?tage=30', await token({ email: MAIL })), { ...e, ERLAUBTE_MAIL: MAIL }, undefined, verify)).json();
  assert.equal(d.zeitraum, 30);
  for (const t of NEW_TABLES) assert.equal(d[t].length, 2, t + ': Zeitraum und Vorzeitraum, nicht davor');
  assert.equal(d.tage.length, 1, 'Tage auch im Vorzeitraum');
  assert.deepEqual(d.alter.map((r) => r.tag).sort(), [day(80), day(55)].sort(), 'Alter: Zeitraum plus 60 Tage (Tag 59 der ältesten Startwoche), nicht weiter');
  const j = await (await worker.fetch(statsReq('/export', await token({ email: undefined, common_name: 'abc.access' })), e, undefined, verify)).json();
  for (const t of NEW_TABLES) assert.equal((j[t] || []).length, 3, 'Sicherung: ' + t);
});

test('kurze und lange Zeiträume: Pausen mindestens 31 Tage, Alter über den ganzen Vorzeitraum', async () => {
  const e = { ...env(), DB: realD1() };
  const day = (n) => new Date(Date.now() - n * 86400000).toISOString().slice(0, 10);
  e.DB.db.exec(`INSERT INTO meldungen_pause VALUES ('${day(25)}', 3, 1), ('${day(40)}', 3, 1)`);
  e.DB.db.exec(`INSERT INTO funktionen_nutzer VALUES ('${day(60)}', 'lager', 'neu', 1)`);
  e.DB.db.exec(`INSERT INTO installationen_alter VALUES ('${day(170)}', 0, 1), ('${day(190)}', 0, 1)`);
  globalThis.fetch = async () => new Response('[]');
  const get = async (n) => (await worker.fetch(statsReq('/daten?tage=' + n, await token()), e, undefined, verify)).json();
  const d7 = await get(7);
  assert.deepEqual(d7.meldungen_pause.map((r) => r.tag), [day(25)], '7 Tage: Pausen trotzdem 31 Tage zurück');
  assert.equal(d7.funktionen_nutzer.length, 1, '7 Tage: Funktionen 12 Wochen zurück für den Wochenverlauf');
  assert.deepEqual((await get(90)).alter.map((r) => r.tag), [day(170)], '90 Tage: Alter bis an den Anfang des Vorzeitraums');
});

test('die Rechnungen laufen auch als Kopie im Skript der Seite (ohne Konstanten des Moduls)', async () => {
  // So setzt client.js sie ein: nur der Quelltext der Funktionen, ohne das Modul drumherum.
  const names = ERFOLG.map((f) => f.name);
  const page = new Function('const __name = (f) => f;\n' + ERFOLG.map((f) => f.toString()).join('\n') + '\nreturn { ' + names.join(', ') + ' };')();
  const pageNames = { seite: (p) => PAGES[p][1], alias: (p) => p, schritt: (k) => k, schritte: Object.keys(SETUP_STEPS) };
  const x = { fehlgriffe: [{ tag: '2026-11-01', von: 'liste', nach: 'bank', n: 2 }],
    handlungen: [{ tag: '2026-11-01', handlung: 'suche_benutzt', n: 3 }, { tag: '2026-11-01', handlung: 'suche_ohne_treffer', n: 1 }],
    klicks: [{ tag: '2026-11-01', seite: 'bank', klicks: 6, n: 1 }], einrichtung: [{ tag: '2026-11-01', schritt: '_basis', n: 2 }] };
  const ages = [{ tag: '2026-10-26', tage: 0, n: 4 }, { tag: '2026-10-27', tage: 1, n: 2 }];
  const calls = [
    ['stumbles', [x, W0, pageNames, 5]], ['cohortTable', [ages, W0, HEUTE]], ['distinctUsers', [[{ tag: W0[0], pause: 2, n: 1 }], W0]],
    ['adoption', [[{ tag: W0[0], version: '5.9.0', n: 1 }], [{ tag: 'v5.9.0', am: W0[0] }], W0]],
    ['daysToShare', [[{ tag: W0[0], version: '5.9.0', n: 1 }], [{ tag: 'v5.9.0', am: W0[0] }], HEUTE, 0.8]],
    ['featureShares', [[], [{ tag: W0[0], gruppe: 'neu', n: 1 }], W0]],
    ['activeSpan', [[{ tag: W0[0], n: 1 }], W0, W1]], ['weeklyActive', [[{ tag: W0[0], n: 1 }], HEUTE]],
  ];
  for (const [fn, args] of calls) {
    const mod = ERFOLG.find((f) => f.name === fn);
    assert.deepEqual(JSON.parse(JSON.stringify(page[fn](...args))), JSON.parse(JSON.stringify(mod(...args))), fn);
  }
});

// ---------------------------------------------------------------- Rechnungen der neuen Seite

import { MERGED } from './pages.js';
import { distinctUsers, featureShares, cohortTable, adoption, daysToShare, newestCard, adoptionDays, stumbles, cmpVersion, median } from './erfolg.js';

// Ten reports yesterday, nine of them on 5.9.0; 5.9.0 came out three days before HEUTE.
const CARD_TAGE = [
  { tag: dayBefore(HEUTE, 3), version: '5.9.0', n: 10 },
  { tag: dayBefore(HEUTE, 1), version: '5.9.0', n: 9 }, { tag: dayBefore(HEUTE, 1), version: '5.8.0', n: 1 },
  { tag: HEUTE, version: '5.10.0', n: 4 },
];
const OLD = { tag: 'v5.9.0', am: dayBefore(HEUTE, 3) };

test('newest version card: a release of today shows with „seit heute“ and yesterday\'s share', () => {
  const marks = [OLD, { tag: 'v5.10.0', am: HEUTE }];
  assert.deepEqual(newestCard(CARD_TAGE, marks, HEUTE), { wert: 'v5.10.0 · seit heute',
    text: 'Seit heute draußen; wie viele umgestiegen sind, zeigt sich ab morgen. Gestern liefen 90 % auf v5.9.0 oder neuer.' });
  assert.equal(newestCard([], marks, HEUTE).text, 'Seit heute draußen; wie viele umgestiegen sind, zeigt sich ab morgen. Gestern kam keine Meldung.');
  assert.equal(newestCard(CARD_TAGE, [{ tag: 'v5.10.0', am: HEUTE }], HEUTE).text,
    'Seit heute draußen; wie viele umgestiegen sind, zeigt sich ab morgen.', 'first release ever');
});

test('newest version card: a release of yesterday or older reads as before', () => {
  const marks = [OLD, { tag: 'v5.10.0', am: dayBefore(HEUTE, 1) }];
  assert.deepEqual(newestCard(CARD_TAGE, marks, HEUTE),
    { wert: 'v5.10.0', text: 'Gestern liefen 0 % der Aktiven auf v5.10.0 oder neuer, seit 04.11.' });
  assert.deepEqual(newestCard(CARD_TAGE, [OLD], HEUTE),
    { wert: 'v5.9.0', text: 'Gestern liefen 90 % der Aktiven auf v5.9.0 oder neuer, 80 % waren nach 0 Tagen erreicht.' });
  assert.equal(newestCard(CARD_TAGE, [{ tag: 'v5.9.0', am: '2026-01-01' }], HEUTE).wert, 'v5.9.0', 'older than the loaded days');
  assert.equal(newestCard([], [OLD], HEUTE).text, 'Gestern kam keine Meldung.');
  assert.equal(newestCard(CARD_TAGE, [], HEUTE), null);
});

test('adoption chart: a release of today adds today at the right edge', () => {
  const days = lastDays(HEUTE, 7);
  const marks = [OLD, { tag: 'v5.10.0', am: HEUTE }];
  assert.deepEqual(adoptionDays(days, marks, HEUTE), days.concat(HEUTE));
  assert.deepEqual(adoptionDays(days, [OLD], HEUTE), days);
  const old = days.slice(0, -1);
  assert.deepEqual(adoptionDays(old, marks, HEUTE), old, 'a period ending earlier stays as it is');
});

test('verschiedene Nutzer aus der Pause: nur die erste Meldung je Installation im Fenster zählt', () => {
  const days = lastDays(HEUTE, 7);   // 29.10. bis 04.11.
  const p = [
    { tag: '2026-10-29', pause: 3, n: 4 },    // erster Tag: jede Meldung mit Pause ab 1 ist neu im Fenster
    { tag: '2026-10-29', pause: 0, n: 1 },    // am selben Tag schon gemeldet? zählt nicht (Pause 0)
    { tag: '2026-10-31', pause: 2, n: 5 },    // letzte Meldung am 29.10., also im Fenster: zählt nicht
    { tag: '2026-10-31', pause: 3, n: 2 },    // letzte am 28.10., vor dem Fenster: zählt
    { tag: '2026-11-04', pause: -2, n: 3 },   // allererste Meldung (5.9 ohne Pause): zählt
    { tag: '2026-11-04', pause: -1, n: 6 },   // ältere Fassung: zählt nicht, steht nur in „alle“
    { tag: '2026-10-28', pause: 50, n: 9 },   // vor dem Fenster
  ];
  assert.deepEqual(distinctUsers(p, days), { nutzer: 9, mit: 15, alle: 21 });
});

test('Anteil je Funktion: geteilt durch alle Meldungen im Zeitraum, getrennt je Altersgruppe', () => {
  const g = [{ tag: '2026-11-01', gruppe: 'neu', n: 4 }, { tag: '2026-11-01', gruppe: 'treu', n: 6 }, { tag: '2026-10-01', gruppe: 'treu', n: 90 }];
  const f = [{ tag: '2026-11-01', funktion: 'lager', gruppe: 'treu', n: 3 }, { tag: '2026-11-01', funktion: 'lager', gruppe: 'neu', n: 1 },
             { tag: '2026-10-01', funktion: 'lager', gruppe: 'treu', n: 90 }];
  const s = featureShares(f, g, W0);
  assert.equal(s.basis, 10);
  assert.equal(s.je.lager.anteil, 0.4);
  assert.deepEqual([s.gruppen.neu, s.gruppen.treu, s.je.lager.gruppen.treu], [4, 6, 3]);
  assert.equal(featureShares(f, [], W0).je.lager.anteil, null, 'ohne Grundmenge kein Anteil');
});

test('Startwochen: nur die Neuen (Alter 0) je Woche, neueste zuerst, ohne Tageswerte „genau am Tag k“', () => {
  // Woche ab Mo 26.10.: 10 Neue am 26.10., 6 am 02.11. (nächste Woche); heute 05.11.
  const ages = [{ tag: '2026-10-26', tage: 0, n: 10 }, { tag: '2026-10-27', tage: 1, n: 7 }, { tag: '2026-11-02', tage: 7, n: 4 },
                { tag: '2026-11-02', tage: 0, n: 6 }, { tag: '2026-11-03', tage: 1, n: 3 }, { tag: '2026-10-26', tage: 30, n: 99 }];
  const rows = cohortTable(ages, W0, HEUTE);
  assert.deepEqual(rows, [{ ab: '2026-11-02', neu: 6 }, { ab: '2026-10-26', neu: 10 }], 'neueste zuerst, nur ab und neu');
});

test('Update-Annahme bricht nach jedem Release ein und steigt wieder', () => {
  // Drei Releases in neun Tagen; je Tag 10 Meldungen, die neue Fassung wird von Tag zu Tag mehr.
  const days = spanDays('2026-11-01', '2026-11-09');
  const marks = [{ tag: 'v5.8.0', am: '2026-11-01' }, { tag: 'v5.8.1', am: '2026-11-04' }, { tag: 'v5.9.0', am: '2026-11-07' }];
  const newest = { 0: [['5.8.0', 4], ['5.7.0', 6]], 1: [['5.8.0', 7], ['5.7.0', 3]], 2: [['5.8.0', 9], ['5.7.0', 1]],
    3: [['5.8.1', 3], ['5.8.0', 7]], 4: [['5.8.1', 6], ['5.8.0', 4]], 5: [['5.8.1', 9], ['5.8.0', 1]],
    6: [['5.9.0', 2], ['5.8.1', 8]], 7: [['5.9.0', 5], ['5.8.1', 5]], 8: [['5.9.0', 8], ['5.8.1', 2]] };
  const tage = days.flatMap((t, i) => newest[i].map(([version, n]) => ({ tag: t, version, n })));
  const a = adoption(tage, marks, days);
  assert.deepEqual(a.map((x) => x.version), ['v5.8.0', 'v5.8.0', 'v5.8.0', 'v5.8.1', 'v5.8.1', 'v5.8.1', 'v5.9.0', 'v5.9.0', 'v5.9.0']);
  assert.deepEqual(a.map((x) => x.anteil), [0.4, 0.7, 0.9, 0.3, 0.6, 0.9, 0.2, 0.5, 0.8]);
  // Am Erscheinungstag jedes Releases fällt die Kurve, danach steigt sie.
  for (const i of [3, 6]) assert.ok(a[i].anteil < a[i - 1].anteil && a[i + 1].anteil > a[i].anteil, 'Einbruch am ' + days[i]);
  // Wie schnell: v5.8.0 erreicht 80 % nach 2 Tagen, v5.8.1 nach 2, v5.9.0 nach 2 (am 09.11.).
  assert.deepEqual(daysToShare(tage, marks, '2026-11-10', 0.8).map((x) => [x.tag, x.tage]),
    [['v5.9.0', 2], ['v5.8.1', 2], ['v5.8.0', 2]]);
});

test('Update-Annahme: Anteil auf der neuesten fertigen Version oder neuer; Tage bis 80 %', () => {
  assert.ok(cmpVersion('v5.10.0', '5.9.3') > 0 && cmpVersion('5.9.0-rc2', 'v5.9.0') < 0 && cmpVersion('5.9.0', 'v5.9.0') === 0);
  assert.ok(cmpVersion('5.9.0-rc10', '5.9.0-rc9') > 0);
  const marks = [{ tag: 'v5.8.0', am: '2026-10-01' }, { tag: 'v5.9.0', am: '2026-11-01' }];
  const t = [
    { tag: '2026-10-31', version: '5.8.0', n: 10 },
    { tag: '2026-11-01', version: '5.8.0', n: 8 }, { tag: '2026-11-01', version: '5.9.0', n: 2 },
    { tag: '2026-11-03', version: '5.8.0', n: 2 }, { tag: '2026-11-03', version: '5.9.0', n: 6 }, { tag: '2026-11-03', version: '5.10.0-rc1', n: 2 },
    { tag: '2026-11-04', version: '5.9.0', n: 5 },
  ];
  const a = adoption(t, marks, ['2026-10-31', '2026-11-01', '2026-11-02', '2026-11-03']);
  assert.deepEqual(a.map((x) => [x.version, x.anteil]), [['v5.8.0', 1], ['v5.9.0', 0.2], ['v5.9.0', null], ['v5.9.0', 0.8]]);
  const r = daysToShare(t, marks, HEUTE, 0.8);
  assert.deepEqual(r, [{ tag: 'v5.9.0', am: '2026-11-01', tage: 2, jetzt: 1 }], 'v5.8.0 erschien vor den Daten und fehlt');
  assert.deepEqual([median([4, 1, 3]), median([4, 2]), median([])], [3, 3, null]);
});

test('zwei Releases am selben Tag: die höhere Version gilt als neueste', () => {
  // GitHub-Reihenfolge: das neuere Release zuerst.
  const marks = releaseMarks(
    [{ tag: 'v5.9.0', am: '2026-11-01T11:01:00Z', vorab: false }, { tag: 'v5.8.2', am: '2026-11-01T00:30:00Z', vorab: false }], []);
  assert.deepEqual(marks.map((m) => m.tag), ['v5.8.2', 'v5.9.0']);
  const t = [{ tag: '2026-11-01', version: '5.8.2', n: 8 }, { tag: '2026-11-01', version: '5.9.0', n: 2 }];
  assert.deepEqual(adoption(t, marks, ['2026-11-01']), [{ tag: '2026-11-01', version: 'v5.9.0', anteil: 0.2 }]);
  assert.equal(daysToShare(t, marks, HEUTE, 0.8)[0].tag, 'v5.9.0');
});

test('Stolpersteine: Klartext, größte zuerst, höchstens fünf, Einrichtungsschritte ohne Zeile zählen voll', () => {
  const x = {
    fehlgriffe: [{ tag: '2026-11-01', von: 'lager', nach: 'liste', n: 7 }, { tag: '2026-09-01', von: 'lager', nach: 'liste', n: 500 }],
    handlungen: [{ tag: '2026-11-01', handlung: 'suche_benutzt', n: 20 }, { tag: '2026-11-01', handlung: 'suche_ohne_treffer', n: 9 }],
    klicks: [{ tag: '2026-11-01', seite: 'bank', klicks: 5, n: 3 }, { tag: '2026-11-01', seite: 'bank', klicks: 1, n: 8 }],
    einrichtung: [{ tag: '2026-11-01', schritt: '_basis', n: 12 }, { tag: '2026-11-01', schritt: 'spielordner', n: 11 },
                  { tag: '2026-11-01', schritt: 'spiel_gelesen', n: 4 }],
  };
  const names = { seite: (p) => PAGES[p][1], alias: (p) => MERGED[p] || p, schritt: (k) => SETUP_STEPS[k], schritte: Object.keys(SETUP_STEPS) };
  const list = stumbles(x, W0, names, 5);
  assert.deepEqual(list.map((s) => [s.art, s.n]),
    [['einrichtung', 12], ['suche', 9], ['einrichtung', 8], ['fehlgriff', 7], ['klicks', 3]]);
  assert.equal(list[0].titel, 'Neue schaffen „Erstes Ereignis erkannt (Bauplan, Auftrag, Ort …)“ nicht');
  // Die alte Kennung lager zählt unter Mein Lager (MERGED).
  assert.equal(list[3].titel, 'Öffnen „Mein Lager“ und wechseln gleich zu „Bauplan-Katalog“');
  assert.equal(stumbles(x, W0, names, 2).length, 2);
  assert.deepEqual(stumbles({}, W0, names, 5), [], 'ohne Daten nichts');
});



// ---------------------------------------------------------------- Zwei Fehler der Übersicht (07.12.2026)

import { pauseStart, distinctSpan, distinctBoth, versionShares, topVersion } from './erfolg.js';

test('verschiedene Nutzer: gezählt wird ab dem ersten Tag mit Pause-Daten, nicht über ein Fenster davor', () => {
  const T = '2026-12-07';
  const p = [{ tag: '2026-12-01', pause: -1, n: 50 }, { tag: '2026-12-02', pause: -1, n: 40 }, { tag: '2026-12-02', pause: -2, n: 3 },
    { tag: '2026-12-03', pause: 4, n: 30 }, { tag: '2026-12-03', pause: 1, n: 10 }, { tag: '2026-12-05', pause: 0, n: 5 }];
  assert.equal(pauseStart(p), '2026-12-02', 'der erste Tag mit dem Feld, nicht der erste Tag der Tabelle');
  // Vorher: 7 Tage zählten 33, 30 Tage nur 3, weil die erste Meldung der meisten im November ohne Feld lag.
  assert.equal(distinctUsers(p, lastDays(T, 7)).nutzer, 33);
  assert.equal(distinctUsers(p, lastDays(T, 30)).nutzer, 3, 'der alte Fehler: ein Fenster vor dem Feld');
  const { w7, w30 } = distinctBoth(p, T);
  assert.deepEqual([w7.nutzer, w30.nutzer], [43, 43], '33 gezählt, aber am 02.12. meldeten sich 43: nie darunter');
  assert.deepEqual([w30.ab, w30.tage, w30.voll, w30.vollAb], ['2026-12-02', 5, false, '2027-01-01']);
  assert.deepEqual([w7.ab, w7.tage, w7.voll, w7.vollAb], ['2026-12-02', 5, false, '2026-12-09']);
  assert.deepEqual([w30.mit, w30.alle], [48, 88], 'Anteil der Fassungen mit dem Feld nur über die gezählten Tage');
});

test('verschiedene Nutzer: ohne Pause-Daten oder vor dem ersten Tag steht „noch nicht berechenbar“', () => {
  assert.equal(distinctSpan([], '2026-12-07', 7).ab, null);
  assert.equal(distinctSpan([{ tag: '2026-12-01', pause: -1, n: 9 }], '2026-12-07', 7).ab, null, 'nur ältere Fassungen');
  assert.equal(distinctSpan([{ tag: '2026-12-20', pause: 1, n: 1 }], '2026-12-07', 7).ab, null, 'Feld erst nach dem Fenster');
});

test('verschiedene Nutzer: ist ein Fenster abgedeckt, ist 30 Tage nie kleiner als 7 Tage', () => {
  const T = '2027-01-10';
  const p = [{ tag: '2026-12-02', pause: -2, n: 1 },
    { tag: '2026-12-15', pause: -1, n: 5 },     // erst eine ältere Fassung ohne Feld
    { tag: '2027-01-08', pause: 24, n: 5 }];     // dieselben 5, jetzt mit Feld: letzte Meldung am 15.12.
  const w7 = distinctSpan(p, T, 7), w30 = distinctSpan(p, T, 30);
  assert.deepEqual([w7.voll, w30.voll], [true, true]);
  assert.equal(w7.nutzer, 5, 'im kleinen Fenster ist die Meldung vom 08.01. die erste');
  assert.equal(w30.nutzer, 5, 'roh zählt die Meldung davor nicht, aber nie unter dem höchsten Tageswert (5)');
  const both = distinctBoth(p, T);
  assert.ok(both.w30.nutzer >= both.w7.nutzer, 'das größere Fenster enthält das kleinere');
  assert.equal(both.w30.nutzer, 5);
  // Zufällige Reihen: die Bedingung hält immer.
  let seed = 7;
  const rnd = (n) => { seed = (seed * 1103515245 + 12345) % 2147483648; return seed % n; };
  const all = spanDays('2026-12-02', '2027-02-20');
  for (let k = 0; k < 200; k++) {
    const rows = [];
    for (let i = 0; i < 12; i++) rows.push({ tag: all[rnd(all.length)], pause: [-1, -2, 0, 1, 3, 9, 30, 92][rnd(8)], n: 1 + rnd(5) });
    const r = distinctBoth(rows, '2027-02-21');
    assert.ok(r.w30.nutzer >= r.w7.nutzer);
  }
});

test('Anteile je Funktion sagen, ab welchem Tag sie zählen und ob der Zeitraum ganz abgedeckt ist', () => {
  const g = [{ tag: '2026-12-02', gruppe: 'treu', n: 10 }, { tag: '2026-12-05', gruppe: 'treu', n: 10 }];
  const days = lastDays('2026-12-07', 30);
  const s = featureShares([], g, days);
  assert.deepEqual([s.ab, s.tage, s.voll, s.basis], ['2026-12-02', 5, false, 20]);
  const ganz = featureShares([], g, lastDays('2026-12-07', 4));
  assert.equal(ganz.voll, true, 'alle vier Tage liegen nach dem Start');
  const leer = featureShares([], [], days);
  assert.deepEqual([leer.ab, leer.tage, leer.voll], [null, 0, false]);
});

test('Meldungen je Version: größte zuerst, mit Anteil der letzten 7 Tage und Tag der Veröffentlichung', () => {
  const T = '2026-12-07';
  const tage = [];
  for (const t of lastDays(T, 30)) tage.push({ tag: t, version: '5.7.0', system: 'windows', land: 'DE', n: 10 });
  for (const t of lastDays(T, 5)) tage.push({ tag: t, version: '5.9.0', system: 'windows', land: 'DE', n: 40 });
  const v = versionShares(tage, lastDays(T, 30), lastDays(T, 7), [{ tag: 'v5.9.0', am: '2026-12-02' }]);
  assert.deepEqual(v.map((x) => x.version), ['5.7.0', '5.9.0'], 'nach Meldungen, nicht nach Versionsnummer');
  assert.equal(Math.round(v[1].anteil * 100), 40, '5.9.0: 200 von 500 Meldungen, weil nur 5 von 30 Tagen');
  assert.equal(Math.round(v[1].anteil7 * 100), 74, 'in den letzten 7 Tagen: 200 von 270');
  assert.deepEqual([v[1].seit, v[0].seit], ['2026-12-02', null]);
  assert.deepEqual(versionShares([], lastDays(T, 30), lastDays(T, 7), []), []);
  assert.equal(topVersion(tage, '2026-12-06').version, '5.9.0');
  assert.equal(topVersion(tage, '2026-01-01'), null);
});


test('die Seite benutzt die Korrekturen: Nutzerzeile, Überschrift je Version, Vergleich nur bei vollem Vorzeitraum', () => {
  const js = readFileSync(new URL('./client.js', import.meta.url), 'utf8');
  assert.match(js, /function running\([^)]*\) \{[^]*?userLine\(d\)/, 'running zeigt die Nutzerzeile beim Überfahren der Kachel');
  assert.ok(js.includes("card(parent, 'reports', 'Meldungen je Version'"), 'Überschrift je Version');
  assert.ok(!js.includes('Versionen im Zeitraum (Anteil der Meldungen)'), 'alte Überschrift');
  assert.ok(js.includes('before.voll && before.basis'), 'kein Vergleich mit einem halb gezählten Vorzeitraum');
  assert.ok(js.includes('if (now.voll && !before.voll)') && js.includes('Gezählt wird erst seit'), 'Hinweise zur Abdeckung');
});

test('verschiedene Nutzer: Update mitten im Fenster, die Zahl bleibt weg und liegt nie unter dem Tageshöchstwert', () => {
  const T = '2026-12-20';
  const win = spanDays('2026-12-13', '2026-12-19');
  const rows = [];
  // Seit 05.12. kommen Meldungen mit dem Feld, damit das Fenster voll abgedeckt ist.
  rows.push({ tag: '2026-12-05', pause: -2, n: 1 });
  for (const t of win) {
    // 4 Installationen melden täglich mit dem Feld (Pause 1), 6 melden erst ohne Feld
    // und wechseln am 15.12.: ihre erste Meldung mit Feld hat Pause 1 bei Index 2.
    rows.push({ tag: t, pause: 1, n: 4 });
    if (t < '2026-12-15') rows.push({ tag: t, pause: -1, n: 6 });
    else rows.push({ tag: t, pause: 1, n: 6 });
  }
  const w7 = distinctSpan(rows, T, 7);
  assert.equal(w7.voll, true, 'das Fenster ist voll abgedeckt');
  assert.ok(w7.ohne > 0.05, 'zwei Tage ohne Feld bei 6 von 10 Installationen: ' + w7.ohne);
  assert.equal(w7.bereit, false, 'darum keine Zahl');
  assert.ok(w7.nutzer >= 10, 'und wenn man sie doch liest: nie unter dem Tageswert (10), war ' + w7.nutzer);
  assert.equal(Math.round(w7.schnitt), 10, 'Tagesschnitt für den Satz ohne Zahl');
  // Tragen alle das Feld, gibt es die Zahl.
  const ok = [];
  for (const t of win) ok.push({ tag: t, pause: 1, n: 10 });
  ok.push({ tag: '2026-12-13', pause: -2, n: 0 });
  const w = distinctSpan(ok, T, 7);
  assert.deepEqual([w.bereit, w.nutzer], [true, 10]);
});

test('verschiedene Nutzer: die Zahl liegt in zufälligen Reihen nie unter dem Tageshöchstwert im Fenster', () => {
  let seed = 11;
  const rnd = (n) => { seed = (seed * 1103515245 + 12345) % 2147483648; return seed % n; };
  const all = spanDays('2026-12-02', '2027-02-20');
  for (let k = 0; k < 200; k++) {
    const rows = [];
    for (let i = 0; i < 14; i++) rows.push({ tag: all[rnd(all.length)], pause: [-1, -2, 0, 1, 3, 9, 30][rnd(7)], n: 1 + rnd(6) });
    for (const n of [7, 30]) {
      const w = distinctSpan(rows, '2027-02-21', n);
      const days = lastDays('2027-02-21', n).filter((t) => w.ab !== null && t >= w.ab);
      const top = Math.max(0, ...days.map((t) => rows.filter((r) => r.tag === t).reduce((s, r) => s + r.n, 0)));
      assert.ok(w.nutzer >= top, `n=${n}: ${w.nutzer} < ${top}`);
    }
  }
});

test('die Zeile ohne Zahl nennt den Tagesschnitt und frühestens-ab-Datum', () => {
  const js = readFileSync(new URL('./client.js', import.meta.url), 'utf8');
  assert.ok(js.includes("noch nicht berechenbar (frühestens ab ' + short(w7.vollAb)"), 'Satz ohne Zahl');
  assert.ok(js.includes('Pro Tag sind es im Schnitt'), 'Tagesschnitt');
  assert.ok(js.includes('if (!w7.bereit)'), 'ohne volle Abdeckung keine Zahl');
});

test('verschiedene Nutzer: ein noch nicht volles Fenster ist nie bereit, auch wenn alle das Feld tragen', () => {
  const rows = [{ tag: '2026-12-05', pause: 1, n: 10 }, { tag: '2026-12-06', pause: 1, n: 10 }];
  const w = distinctSpan(rows, '2026-12-07', 7);
  assert.deepEqual([w.voll, w.ohne, w.bereit], [false, 0, false], 'nur 2 von 7 Tagen gezählt');
});

import { returnKeys } from './pages.js';
import { comebackCount, comebackSpan, comebackTable } from './erfolg.js';

test('Wiederkehr: Wochenendspieler (Start Sa, wieder Sa+7) zählt in Woche 2', () => {
  // Alter 7, Pause 7: die Meldung davor war am Starttag (Alter 0), also vor dem Fenster.
  assert.deepEqual(returnKeys(7, 7), ['w2a', 'w2']);
});

test('Wiederkehr: zwei Meldungen in Woche 2 zählen einmal', () => {
  // Alter 7 nach Pause 7 ist die erste; Alter 9 nach Pause 2 hat Alter 7 davor, liegt also schon im Fenster.
  assert.ok(returnKeys(7, 7).includes('w2'));
  assert.ok(!returnKeys(9, 2).includes('w2'), 'die zweite zählt nicht');
  assert.ok(returnKeys(9, 2).includes('w2a'), 'sie zählt aber als Meldung im Fenster');
  assert.ok(!returnKeys(13, 1).includes('w2'));
});

test('Wiederkehr: wer nur in Woche 1 meldet, zählt nicht in Woche 2', () => {
  assert.deepEqual(returnKeys(3, 3), ['w1a', 'w1']);
  assert.ok(![1, 2, 3, 4, 5, 6].some((k) => returnKeys(k, k).includes('w2')));
  assert.deepEqual(returnKeys(0, -2), [], 'der Starttag selbst ist kein Fenster');
  assert.deepEqual(returnKeys(14, 1), [], 'Tag 14 ist schon außerhalb');
});

test('Wiederkehr: Tag 6 und Tag 9 gespielt zählt in Woche 2 (die alte Zahl verlor so jemanden)', () => {
  assert.ok(returnKeys(6, 6).includes('w1'));
  assert.ok(returnKeys(9, 3).includes('w2'), 'Alter 9, davor Alter 6 (vor Tag 7)');
  assert.ok(!returnKeys(9, 3).includes('w1'));
});

test('Wiederkehr: ohne Pause (ältere Fassung) wird nur als „nicht zu bestimmen“ gezählt', () => {
  assert.deepEqual(returnKeys(8, -1), ['w2a', 'w2x']);
  assert.deepEqual(returnKeys(8, -2), ['w2a', 'w2'], 'allererste Meldung überhaupt: die erste im Fenster');
});

test('Wiederkehr: der Worker schreibt nur einen Zähler je Starttag und Fenster, ohne Kennung (echtes SQLite)', async () => {
  const e = { ...env(), DB: realD1() };
  const day = new Date().toISOString().slice(0, 10);
  const start = dayBefore(day, 7);
  assert.equal((await worker.fetch(ping({ ...V59, alter: 7, pause: 7 }), e)).status, 204);
  assert.equal((await worker.fetch(ping({ ...V59, alter: 9, pause: 2 }), e)).status, 204);
  const got = rows(e.DB.db, 'rueckkehr');
  assert.deepEqual(got.filter((r) => r.start === start).map((r) => [r.fenster, r.n]), [['w2', 1], ['w2a', 1]],
    'Alter 7 zählt als erste (w2) und als Meldung im Fenster (w2a)');
  assert.deepEqual(got.filter((r) => r.start === dayBefore(day, 9)).map((r) => [r.fenster, r.n]), [['w2a', 1]],
    'Alter 9 nach Pause 2 ist nicht die erste, nur eine Meldung im Fenster; anderer Starttag');
  const cols = e.DB.db.prepare('PRAGMA table_info(rueckkehr)').all().map((c) => c.name);
  assert.deepEqual(cols, ['start', 'fenster', 'n'], 'weder Alter noch Pause noch Kennung');
  const ab = e.DB.db.prepare("SELECT inhalt FROM ablage WHERE schluessel = 'rueckkehr_ab'").get();
  assert.equal(JSON.parse(ab.inhalt), day, 'der erste Schreibtag wird festgehalten');
});

test('Wiederkehr: Grenze des Fensters, die Meldung davor am Tag 6 oder am Tag 7', () => {
  assert.ok(returnKeys(8, 2).includes('w2'), 'davor Alter 6: vor dem Fenster, also die erste');
  assert.ok(!returnKeys(8, 1).includes('w2'), 'davor Alter 7: schon im Fenster, also nicht die erste');
  assert.ok(returnKeys(1, 1).includes('w1') && !returnKeys(2, 1).includes('w1'), 'Fenster 1 genauso');
});

test('Wiederkehr: zwei Installationen mit demselben Starttag zählen zusammen n = 2 (echtes SQLite)', async () => {
  const e = { ...env(), DB: realD1() };
  const day = new Date().toISOString().slice(0, 10);
  for (let i = 0; i < 2; i++) assert.equal((await worker.fetch(ping({ ...V59, alter: 7, pause: 7 }), e)).status, 204);
  const got = rows(e.DB.db, 'rueckkehr').filter((r) => r.start === dayBefore(day, 7));
  assert.deepEqual(got.map((r) => [r.fenster, r.n]), [['w2', 2], ['w2a', 2]]);
});

import { modernSince } from './erfolg.js';

test('Monat 2: nur Meldungen ab 5.10.0 zählen, Alter 30 bis 59, die Grenze k - p < 30', () => {
  assert.deepEqual(returnKeys(35, 35, true), ['m2a', 'm2']);
  assert.deepEqual(returnKeys(35, 35, false), [], 'Fassung vor 5.10.0: gar nicht, ihr Alter 31 hieße „31 oder älter“');
  assert.ok(!returnKeys(40, 10, true).includes('m2'), 'davor Alter 30: schon im Fenster');
  assert.ok(returnKeys(40, 11, true).includes('m2'), 'davor Alter 29: vor dem Fenster');
  assert.deepEqual(returnKeys(29, 29, true).filter((k) => k.startsWith('m2')), [], 'Alter 29 ist nicht mehr Woche 4 des Monats 2');
  assert.deepEqual(returnKeys(60, 60, true).filter((k) => k.startsWith('m2')), [], '60 heißt „60 oder älter“, außerhalb von 30 bis 59');
  assert.ok(returnKeys(59, 59, true).includes('m2'), 'Tag 59 ist das letzte');
});

test('Alter bis 60: der Worker nimmt es von jeder Fassung an, Monat 2 schreibt nur ab 5.10.0 (echtes SQLite)', async () => {
  const e = { ...env(), DB: realD1() };
  const day = new Date().toISOString().slice(0, 10);
  assert.equal((await worker.fetch(ping({ ...V59, v: '5.10.0', alter: 40, pause: 40 }), e)).status, 204);
  assert.equal((await worker.fetch(ping({ ...V59, v: '5.9.0', alter: 40, pause: 40 }), e)).status, 204, 'ältere Fassung, gleiches Alter');
  assert.equal((await worker.fetch(ping({ ...V59, v: '5.9.0', alter: 31, pause: 31 }), e)).status, 204, 'ältere Fassung bis 31 wie bisher');
  assert.equal((await worker.fetch(ping({ ...V59, v: '5.10.0-rc1', alter: 60, pause: 60 }), e)).status, 204, 'Vorabfassung, höchstes Alter');
  assert.equal((await worker.fetch(ping({ ...V59, v: '5.10.0', alter: 61 }), e)).status, 400, 'über 60: abgelehnt');
  assert.deepEqual(rows(e.DB.db, 'rueckkehr').filter((r) => r.start === dayBefore(day, 40)).map((r) => [r.fenster, r.n]),
    [['m2', 1], ['m2a', 1]], 'nur die Meldung von 5.10.0');
  assert.deepEqual(rows(e.DB.db, 'installationen_alter').map((r) => [r.tage, r.n]).sort((a, b) => a[0] - b[0]),
    [[31, 1], [40, 2], [60, 1]], 'das Alter selbst zählt von allen Fassungen');
});

test('Monat 2: ab wann überwiegen Fassungen ab 5.10.0 (95 % je Tag, bis gestern)', () => {
  const t = (tag, version, n) => ({ tag, version, n });
  const rows2 = [t('2026-12-01', '5.9.0', 10), t('2026-12-02', '5.10.0', 96), t('2026-12-02', '5.9.0', 4),
    t('2026-12-03', '5.10.0', 97), t('2026-12-03', '5.9.0', 3), t('2026-12-04', '5.10.0-rc1', 20), t('2026-12-05', '5.10.0', 5)];
  assert.equal(modernSince(rows2, '2026-12-06', '5.10.0-rc0', 0.95), '2026-12-02', 'der 01.12. liegt davor');
  assert.equal(modernSince(rows2, '2026-12-05', '5.10.0-rc0', 0.95), '2026-12-02', 'heute zählt nie mit');
  const dip = [...rows2, t('2026-12-06', '5.9.0', 50), t('2026-12-06', '5.10.0', 50)];
  assert.equal(modernSince(dip, '2026-12-07', '5.10.0-rc0', 0.95), null, 'gestern unter 95 %');
  assert.equal(modernSince([], '2026-12-07', '5.10.0-rc0', 0.95), null);
});

test('Monat 2: die Tabelle zählt nur Starttage, deren Fenster ganz nach 5.10.0 liegt und vorbei ist', () => {
  const ages = [{ tag: '2026-10-05', tage: 0, n: 10 }, { tag: '2026-08-10', tage: 0, n: 10 }, { tag: '2026-10-25', tage: 0, n: 10 }];
  const rows2 = [{ start: '2026-10-05', fenster: 'm2', n: 3 }, { start: '2026-10-05', fenster: 'm2a', n: 3 },
    { start: '2026-08-10', fenster: 'm2', n: 9 }, { start: '2026-10-25', fenster: 'm2', n: 9 }];
  const days = spanDays('2026-10-05', '2026-10-11');
  const t = comebackTable(rows2, ages, '2026-09-01', days, '2026-12-08', '2026-09-20');
  assert.equal(t[0].m2.anteil, 0.3);
  assert.equal(comebackTable(rows2, ages, '2026-09-01', days, '2026-12-08', null)[0].m2, null, 'ohne Anteil der neuen Fassung keine Zahl');
  const early = comebackTable(rows2, ages, '2026-09-01', spanDays('2026-08-10', '2026-08-16'), '2026-12-08', '2026-09-20');
  assert.equal(early[0].m2, null, 'Fenster 09.09. bis 08.10. liegt vor dem 20.09.');
  const late = comebackTable(rows2, ages, '2026-09-01', spanDays('2026-10-25', '2026-10-31'), '2026-12-08', '2026-09-20');
  assert.equal(late[0].m2, null, 'Fenster bis 23.12. ist noch nicht vorbei');
});

test('Wiederkehr: ohne die Tabelle zählt die Meldung trotzdem', async () => {
  const e = { ...env(), DB: realD1() };
  e.DB.db.exec('DROP TABLE rueckkehr');
  assert.equal((await worker.fetch(ping({ ...V59, alter: 7, pause: 7 }), e)).status, 204);
  assert.equal(e.DB.db.prepare('SELECT SUM(n) AS n FROM tage').get().n, 1);
});

test('Wiederkehr: Anteil nur über Starttage, deren Fenster ganz nach dem Beginn der Zähler liegt und vorbei ist', () => {
  const HEUTE2 = '2026-11-20', AB = '2026-11-01';
  const ages = [{ tag: '2026-10-20', tage: 0, n: 50 }, { tag: '2026-11-03', tage: 0, n: 10 }, { tag: '2026-11-10', tage: 0, n: 8 }];
  const rows2 = [{ start: '2026-10-20', fenster: 'w2', n: 40 }, { start: '2026-10-20', fenster: 'w2a', n: 40 },
    { start: '2026-11-03', fenster: 'w2', n: 4 }, { start: '2026-11-03', fenster: 'w2a', n: 6 },
    { start: '2026-11-10', fenster: 'w2', n: 5 }, { start: '2026-11-10', fenster: 'w2a', n: 5 }];
  const starts = ['2026-10-20', '2026-11-03', '2026-11-10'];
  const c = comebackCount(rows2, ages, AB, HEUTE2, starts, 'w2', 7, 13);
  // 20.10. liegt vor dem Beginn (Fenster ab 27.10. < 01.11.), 10.11. ist erst am 23.11. vorbei: nur der 03.11. zählt.
  assert.deepEqual([c.tage, c.neu, c.n, c.anteil, c.teil], [1, 10, 4, 0.4, true]);
});

test('Wiederkehr: ohne Zähler oder ohne zählbaren Starttag gibt es keine Zahl, mit ab-Datum', () => {
  const ages = [{ tag: '2026-11-03', tage: 0, n: 10 }];
  const none = comebackSpan([], ages, null, '2026-11-20', spanDays('2026-11-14', '2026-11-19'), 'w2');
  assert.equal(none.jetzt.anteil, null);
  assert.equal(none.jetzt.grund, 'keine');
  assert.equal(none.ab, null);
  const early = comebackSpan([], ages, '2026-11-18', '2026-11-20', spanDays('2026-11-14', '2026-11-19'), 'w2');
  assert.equal(early.jetzt.anteil, null);
  assert.equal(early.ab, '2026-11-25', 'erster Starttag ist der 18.11. minus 7 = 11.11., seine Woche 2 endet am 24.11., also ab 25.11.');
});

test('Wiederkehr: fehlt bei mehr als 5 % der Meldungen im Fenster die Pause, gibt es keine Zahl', () => {
  const ages = [{ tag: '2026-11-03', tage: 0, n: 10 }];
  const base = [{ start: '2026-11-03', fenster: 'w2', n: 4 }, { start: '2026-11-03', fenster: 'w2a', n: 20 }];
  const ok = comebackCount([...base, { start: '2026-11-03', fenster: 'w2x', n: 1 }], ages, '2026-11-01', '2026-11-20', ['2026-11-03'], 'w2', 7, 13);
  assert.equal(ok.grund, null, '5 %: noch genug');
  const bad = comebackCount([...base, { start: '2026-11-03', fenster: 'w2x', n: 2 }], ages, '2026-11-01', '2026-11-20', ['2026-11-03'], 'w2', 7, 13);
  assert.equal(bad.anteil, null);
  assert.equal(bad.grund, 'ohne');
});

test('Wiederkehr: die Kachel nimmt die letzten Starttage mit vorbeigegangener Woche 2, der Anteil nie über 100 %', () => {
  const ages = [{ tag: '2026-11-06', tage: 0, n: 3 }];
  const rows2 = [{ start: '2026-11-06', fenster: 'w2', n: 9 }, { start: '2026-11-06', fenster: 'w2a', n: 9 }];
  const s = comebackSpan(rows2, ages, '2026-10-01', '2026-11-20', spanDays('2026-11-14', '2026-11-19'), 'w2');
  assert.equal(s.bis, '2026-11-06', 'heute 20.11. minus 14 Tage');
  assert.equal(s.von, '2026-11-01');
  assert.equal(s.jetzt.anteil, 1);
});

test('Wiederkehr: Tabelle je Startwoche, noch nicht zählbare Wochen sind leer', () => {
  const ages = [{ tag: '2026-11-03', tage: 0, n: 10 }, { tag: '2026-11-10', tage: 0, n: 8 }];
  const rows2 = [{ start: '2026-11-03', fenster: 'w2', n: 5 }, { start: '2026-11-03', fenster: 'w2a', n: 5 }];
  const t = comebackTable(rows2, ages, '2026-11-01', spanDays('2026-11-02', '2026-11-16'), '2026-11-20');
  const w = t.find((r) => r.ab === '2026-11-02');
  assert.equal(w.w2.anteil, 0.5);
  assert.equal(t.find((r) => r.ab === '2026-11-09').w2, null, 'Woche 2 des 10.11. ist am 23.11. vorbei');
});

test('Beschriftung: „1 Tag“ statt „1 Tage“, beide Tagesschnitte sagen, worauf sie sich beziehen', () => {
  const js = readFileSync(new URL('./client.js', import.meta.url), 'utf8');
  const line = js.split('\n').find((l) => l.startsWith('const dayWord'));
  assert.ok(line, 'dayWord fehlt');
  const dayWord = new Function(line.replace('const dayWord =', 'return') + '')();
  assert.deepEqual([dayWord(1), dayWord(2), dayWord(0)], ['1 Tag', '2 Tage', '0 Tage']);
  assert.ok(!js.includes("' Tage)'"), 'keine feste Mehrzahl mehr');
  assert.ok(js.includes('gerechnet über den ganzen Zeitraum'), 'Schnitt der Kachel');
  assert.ok(js.includes('nicht über den ganzen Zeitraum'), 'Schnitt der Nutzerzeile');
});

test('Bleiben sie?: Hauptzahl „kam in Woche 2 wieder“, die Zahl „genau am Tag 7“ gibt es nirgends mehr, Monat 2 nicht messbar', () => {
  const js = readFileSync(new URL('./client.js', import.meta.url), 'utf8');
  const erfolg = readFileSync(new URL('./erfolg.js', import.meta.url), 'utf8');
  assert.ok(js.includes('kamen in Woche 2'), 'Hauptzahl');
  assert.ok(!/genau (am )?Tag|Genau am Tag|schritte\[/.test(js), 'keine Tageszahl im Skript der Seite');
  assert.ok(!/staySpan|row\.schritte|schritte: \{\}/.test(erfolg), 'keine Tageswerte in den Rechnungen');
  assert.ok(js.includes('Monat 2 (Tag 30 bis 59)') && js.includes("'ab 5.10.0'"), 'Monat 2 wartet auf 5.10.0');
  assert.ok(js.includes('noch nicht berechenbar'), 'wartet auf Zähler');
});

test('die Übersicht bekommt die Wiederkehr-Zähler und den ersten Schreibtag, die Sicherung auch', async () => {
  const e = { ...env0(), DB: realD1(), SERVICE_ID: 'abc.access' };
  const day = (n) => new Date(Date.now() - n * 86400000).toISOString().slice(0, 10);
  e.DB.db.exec(`INSERT INTO rueckkehr VALUES ('${day(20)}', 'w2', 3)`);
  e.DB.db.exec(`INSERT INTO ablage VALUES ('rueckkehr_ab', '"${day(30)}"', 1)`);
  globalThis.fetch = async () => new Response('[]');
  const d = await (await worker.fetch(statsReq('/daten?tage=30', await token({ email: MAIL })), { ...e, ERLAUBTE_MAIL: MAIL }, undefined, verify)).json();
  assert.deepEqual(d.rueckkehr.map((r) => [r.fenster, r.n]), [['w2', 3]]);
  assert.equal(d.rueckkehr_ab, day(30));
  const j = await (await worker.fetch(statsReq('/export', await token({ email: undefined, common_name: 'abc.access' })), e, undefined, verify)).json();
  assert.equal(j.rueckkehr.length, 1, 'Sicherung');
});

test('die Zeile ohne Zahl sagt den Tagesschnitt an beiden Stellen', () => {
  const js = readFileSync(new URL('./client.js', import.meta.url), 'utf8');
  const fn = js.slice(js.indexOf('function userLine('), js.indexOf('\n}\n', js.indexOf('function userLine(')));
  assert.equal(fn.split('Pro Tag sind es im Schnitt').length - 1, 2, 'ohne Zahl und beim 30-Tage-Rest');
  assert.ok(fn.indexOf('if (!w7.bereit)') > 0 && fn.indexOf('if (!w7.bereit)') < fn.indexOf('mindestens'), 'die Zahl kommt erst nach der Prüfung');
});

// ---------------------------------------------------------------- GitHub-Besucher

import { traffic } from './worker.js';

const DAY = (d) => Date.parse('2026-10-' + d + 'T00:17:00Z');

function github({ views = [['01', 10, 4], ['02', 5, 2]], referrers = [['reddit.com', 7, 5]], paths = [['/Xharig/VerseKit', 9, 6]], status = {} } = {}) {
  const calls = [];
  globalThis.fetch = async (url, init) => {
    calls.push({ url, init });
    const what = url.split('/traffic/')[1];
    if (status[what]) return new Response('no', { status: status[what] });
    const body = what === 'views'
      ? { count: 0, uniques: 0, views: views.map(([d, count, uniques]) => ({ timestamp: '2026-10-' + d + 'T00:00:00Z', count, uniques })) }
      : what === 'popular/referrers' ? referrers.map(([referrer, count, uniques]) => ({ referrer, count, uniques }))
      : paths.map(([path, count, uniques]) => ({ path, title: 'x', count, uniques }));
    return new Response(JSON.stringify(body));
  };
  return calls;
}

const trafficEnv = () => ({ DB: realD1(), GITHUB_TRAFFIC_TOKEN: 'probe-schluessel' });
const all = (e, sql) => e.DB.db.prepare(sql).all().map((r) => Object.values(r));
const DAYS = 'SELECT tag, aufrufe, personen FROM github_tage ORDER BY tag';
const SOURCES = 'SELECT tag, art, name, aufrufe, personen FROM github_herkunft ORDER BY tag, art, name';

test('GitHub-Besucher: Tage, Quellen und Seiten werden gespeichert, der Schlüssel geht nur an GitHub', async () => {
  const e = trafficEnv();
  const calls = github();
  assert.equal(await traffic(e, DAY('03')), 'geholt');
  assert.deepEqual(calls.map((c) => c.url), ['views', 'popular/referrers', 'popular/paths']
    .map((p) => 'https://api.github.com/repos/Xharig/VerseKit/traffic/' + p));
  assert.ok(calls.every((c) => c.init.headers.authorization === 'Bearer probe-schluessel'));
  assert.deepEqual(all(e, DAYS), [['2026-10-01', 10, 4], ['2026-10-02', 5, 2]]);
  assert.deepEqual(all(e, SOURCES), [['2026-10-03', 'quelle', 'reddit.com', 7, 5], ['2026-10-03', 'seite', '/Xharig/VerseKit', 9, 6]]);
  assert.ok(!JSON.stringify(all(e, 'SELECT * FROM ablage')).includes('probe-schluessel'));
});

test('GitHub-Besucher: nur ein Abruf je Tag, und derselbe Tag wird überschrieben statt verdoppelt', async () => {
  const e = trafficEnv();
  github();
  await traffic(e, DAY('03'));
  const second = github({ views: [['02', 99, 9]] });
  assert.equal(await traffic(e, DAY('03') + 3600000), 'schon geholt');
  assert.equal(second.length, 0, 'am selben Tag wird GitHub nicht noch einmal gefragt');
  // Am nächsten Tag berichtigt GitHub den jüngsten Tag.
  github({ views: [['02', 8, 3], ['03', 4, 4]] });
  await traffic(e, DAY('04'));
  assert.deepEqual(all(e, DAYS), [['2026-10-01', 10, 4], ['2026-10-02', 8, 3], ['2026-10-03', 4, 4]]);
  // Die Quellen beider Abrufe stehen nebeneinander, nie addiert.
  assert.deepEqual(all(e, SOURCES).filter((r) => r[1] === 'quelle'), [['2026-10-03', 'quelle', 'reddit.com', 7, 5], ['2026-10-04', 'quelle', 'reddit.com', 7, 5]]);
});

test('GitHub-Besucher: ein zweiter Lauf desselben Tages ersetzt die Liste, auch wenn der Merker fehlt', async () => {
  const e = trafficEnv();
  github({ referrers: [['reddit.com', 7, 5], ['weg.example', 1, 1]] });
  await traffic(e, DAY('03'));
  e.DB.db.exec("DELETE FROM ablage WHERE schluessel = 'github_zuletzt'");
  github();
  await traffic(e, DAY('03') + 3600000);
  assert.deepEqual(all(e, SOURCES).filter((r) => r[1] === 'quelle'), [['2026-10-03', 'quelle', 'reddit.com', 7, 5]]);
  assert.deepEqual(all(e, DAYS), [['2026-10-01', 10, 4], ['2026-10-02', 5, 2]]);
});

test('GitHub-Besucher: ohne Schlüssel wird nichts gefragt und nichts geschrieben', async () => {
  const e = { DB: realD1() };
  const calls = github();
  assert.equal(await traffic(e, DAY('03')), 'kein Schlüssel');
  assert.equal(calls.length, 0);
  assert.deepEqual(all(e, DAYS), []);
});

test('GitHub-Besucher: scheitert ein Abruf oder passt die Antwort nicht, bleibt alles wie es war und der nächste Lauf holt nach', async () => {
  for (const broken of [{ status: { 'popular/paths': 403 } }, { referrers: [['', 1, 1]] }, { views: [['01', -1, 0]] }]) {
    const e = trafficEnv();
    github(broken);
    await assert.rejects(() => traffic(e, DAY('03')), undefined, JSON.stringify(broken));
    assert.deepEqual([all(e, DAYS), all(e, SOURCES)], [[], []]);
    github();
    assert.equal(await traffic(e, DAY('03') + 3600000), 'geholt');
    assert.equal(all(e, "SELECT * FROM ablage WHERE schluessel = 'fehler_github'").length, 0);
  }
});

test('GitHub-Besucher: eine Ablehnung hält Grund und verlangtes Recht fest, den Schlüssel nie', async () => {
  const e = trafficEnv();
  globalThis.fetch = async () => new Response('{"message":"Resource not accessible by personal access token"}',
    { status: 403, headers: { 'x-accepted-github-permissions': 'administration=read', 'x-ratelimit-remaining': '4999' } });
  await assert.rejects(() => traffic(e, DAY('03')));
  const text = all(e, "SELECT inhalt FROM ablage WHERE schluessel = 'fehler_github'")[0][0];
  assert.deepEqual(JSON.parse(text), { status: 403, pfad: 'views', recht: 'administration=read', rest: '4999',
    text: '{"message":"Resource not accessible by personal access token"}' });
  assert.ok(!text.includes(e.GITHUB_TRAFFIC_TOKEN));
});

test('GitHub-Besucher: Übersicht und Export bekommen die Zahlen, den Schlüssel nie', async () => {
  const e = { ...env(), DB: realD1(), GITHUB_TRAFFIC_TOKEN: 'probe-schluessel', SERVICE_ID: 'abc.access' };
  const today = new Date().toISOString().slice(0, 10);
  e.DB.db.exec("INSERT INTO github_tage VALUES ('" + today + "', 3, 2); " +
    "INSERT INTO github_herkunft VALUES ('2026-01-01', 'quelle', 'alt.example', 50, 5); " +
    "INSERT INTO github_herkunft VALUES ('" + today + "', 'quelle', 'neu.example', 2, 1)");
  globalThis.fetch = async () => new Response('[]');
  const text = await (await worker.fetch(statsReq('/daten?tage=30', await token()), e, undefined, verify)).text();
  const d = JSON.parse(text);
  assert.deepEqual(d.github.tage, [{ tag: today, aufrufe: 3, personen: 2 }]);
  assert.deepEqual(d.github.herkunft.map((r) => r.name), ['neu.example'], 'nur der jüngste Abruf');
  assert.equal(d.github.schluessel, true);
  assert.ok(!text.includes('probe-schluessel'));
  const j = await (await worker.fetch(statsReq('/export', await token({ email: undefined, common_name: 'abc.access' })), e, undefined, verify)).json();
  assert.equal(j.github_tage.length, 1);
  assert.equal(j.github_herkunft.length, 2);
});

test('GitHub-Besucher: der stündliche Lauf holt sie neben den Downloads, ein Fehler dort stört nicht', async () => {
  const e = trafficEnv();
  github();
  const answers = globalThis.fetch;
  globalThis.fetch = async (url, init) => (url.includes('/releases') ? new Response('limit', { status: 403 }) : answers(url, init));
  const waiting = [];
  await worker.scheduled({}, e, { waitUntil: (p) => waiting.push(p) });
  const results = await Promise.allSettled(waiting);
  assert.deepEqual(results.map((r) => r.status), ['rejected', 'fulfilled']);
  assert.equal(all(e, DAYS).length, 2);
});

// ---------------------------------------------------------------- Aktive laut Abruf

import { activePerDay } from './worker.js';

const NOW = Date.parse('2027-01-12T12:00:00Z');
const stand = (tag, version, n) => ({ tag, version, stand: n });

test('Aktive sind der Unterschied der Zählerstände, der erste Stand ist unvollständig', () => {
  const rows = activePerDay([stand('2027-01-11', 'v5.15.0', 40), stand('2027-01-10', 'v5.15.0', 25),
    stand('2027-01-12', 'v5.15.0', 47), stand('2027-01-11', 'v5.15.1', 3)], NOW);
  assert.deepEqual(rows.map((r) => [r.tag, r.version, r.n, r.hinweis !== '', r.laeuft]), [
    ['2027-01-10', 'v5.15.0', 25, true, false],
    ['2027-01-11', 'v5.15.0', 15, false, false],
    ['2027-01-11', 'v5.15.1', 3, true, false],
    ['2027-01-12', 'v5.15.0', 7, false, true],
  ]);
});

test('eine Lücke und ein neu begonnener Zähler sind gekennzeichnet', () => {
  const rows = activePerDay([stand('2027-01-01', 'v5.15.0', 25), stand('2027-01-04', 'v5.15.0', 55),
    stand('2027-01-05', 'v5.15.0', 4)], NOW);
  assert.deepEqual(rows.map((r) => r.n), [25, 30, 4]);
  assert.match(rows[1].hinweis, /mehrere Tage/);
  assert.match(rows[2].hinweis, /neu begonnen/);
});

test('der stündliche Lauf legt den Stand von aktiv.json ab, nach Mitternacht noch zum Vortag', async () => {
  const kept = [];
  const e = env({ DB: {
    prepare: (sql) => ({ all: async () => ({ results: [{ n: 1, je: 0 }] }),
      bind: (...args) => ({ sql, args, run: async () => ({}), all: async () => ({ results: [] }) }) }),
    batch: async (list) => { for (const s of list) kept.push(s); return []; },
  } });
  const real = globalThis.fetch;
  globalThis.fetch = async () => new Response(JSON.stringify([
    { tag_name: 'v5.15.0', published_at: '2027-01-10T10:00:00Z', assets: [
      { name: 'VerseKit-Setup.exe', download_count: 9 }, { name: 'aktiv.json', download_count: 31 }] },
    { tag_name: 'v5.14.0', published_at: '2027-01-01T10:00:00Z', assets: [{ name: 'VerseKit-Setup.exe', download_count: 100 }] },
  ]), { status: 200 });
  try {
    await snapshot(e, Date.parse('2027-01-12T00:17:00Z'));
  } finally {
    globalThis.fetch = real;
  }
  const aktiv = kept.filter((s) => /INTO aktiv_stand/.test(s.sql));
  assert.deepEqual(aktiv.map((s) => s.args), [['2027-01-11', 'v5.15.0', 31]]);
  // The file never counts as a download.
  const bestand = kept.filter((s) => /INTO download_bestand/.test(s.sql));
  assert.deepEqual(bestand.map((s) => s.args.slice(0, 4)), [['v5.15.0', 9, 0, 9], ['v5.14.0', 100, 0, 100]]);
});

test('the website leaves aktiv.json out of the download sum', async () => {
  const source = readFileSync(new URL('../../assets/seite.js', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  const start = source.indexOf('function zahlHolen(');
  const body = source.slice(start, source.indexOf('\n}\n', start) + 3);
  const assets = [{ name: 'VerseKit-Setup.exe', download_count: 9 }, { name: 'aktiv.json', download_count: 500 }];
  const box = {
    downloads: null, fassung: 'v5.15.0', zahlZeigen: () => {}, sessionStorage: { setItem: () => {} },
    fetch: async () => ({ ok: true, json: async () => [{ tag_name: 'v5.15.0', assets }] }),
  };
  vm.runInNewContext(body + 'zahlHolen(1, 0);', box);
  await new Promise((r) => setImmediate(r));
  assert.equal(box.downloads, 9);
});
