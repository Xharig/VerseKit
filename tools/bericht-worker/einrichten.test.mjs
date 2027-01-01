// SPDX-License-Identifier: GPL-3.0-only
//
// The setup script against a made-up GitHub, browser and Cloudflare. Nothing leaves this computer.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import worker from './worker.js';
import { APPS, TEST, LIVE, setUpTest, switchOver, goBack, writeValue, readValue, manifest, secretNames, askGitHub, fingerprint, realWorld } from './einrichten.mjs';
import { createPublicKey, createVerify, generateKeyPairSync } from 'node:crypto';
import { EventEmitter } from 'node:events';

const PEM = generateKeyPairSync('rsa', { modulusLength: 2048 }).privateKey.export({ type: 'pkcs1', format: 'pem' });
const FOREIGN = generateKeyPairSync('rsa', { modulusLength: 2048 }).privateKey.export({ type: 'pkcs8', format: 'pem' });
const file = (name) => readFileSync(new URL(`./${name}`, import.meta.url), 'utf8');
const real = globalThis.fetch;

/**
 * GitHub knows which app is installed where; Cloudflare keeps configurations and secrets and runs the real worker
 * for `/v2/check`.
 */
function world() {
  const seen = { said: [], opened: [], secrets: [], deployed: [], removed: [], back: null };
  const configs = { [TEST]: file(TEST), [LIVE]: file(LIVE) };
  const secrets = { [TEST]: {}, [LIVE]: {} };
  const installed = {}; // app id -> { repos, selection }
  const slugs = {}; // slug -> app id
  let current;
  let answers = [];
  globalThis.fetch = async (url, init = {}) => {
    const address = String(url);
    if (address.startsWith('http://127.0.0.1:')) return real(url, init);
    const path = address.replace('https://api.github.com', '');
    const json = (value) => new Response(JSON.stringify(value), { status: 200 });
    const who = () => {
      const token = init.headers.authorization.replace('Bearer ', '');
      if (token.startsWith('token-')) return token.slice(6);
      return String(JSON.parse(Buffer.from(token.split('.')[1], 'base64url')).iss);
    };
    const install = () => installed[who()];
    const app = () => ({ owner: { login: seen.owner ?? 'Xharig' }, permissions: seen.rights ?? { metadata: 'read', ...(who().endsWith('1') ? { issues: 'write', contents: 'write' } : { issues: 'write' }) } });
    if (path === '/app') {
      const [head, payload, signature] = init.headers.authorization.replace('Bearer ', '').split('.');
      const good = createVerify('RSA-SHA256').update(`${head}.${payload}`).verify(createPublicKey(PEM), Buffer.from(signature, 'base64url'));
      return good ? json(app()) : new Response('{}', { status: 401 });
    }
    if (path === '/app/installations') return json(install() ? [{ id: 1, repository_selection: install().selection, account: { login: seen.account ?? 'Xharig' } }] : []);
    if (path.endsWith('/access_tokens')) return json({ token: `token-${who()}` });
    if (path === '/installation/repositories') return json({ repositories: install().repos.map((full_name) => ({ full_name })) });
    throw new Error(`unexpected ${path}`);
  };
  const io = {
    answer: '',
    say: (line) => seen.said.push(line),
    // The browser: the form on this computer comes back as GitHub would, an installation page installs.
    open: async (address) => {
      seen.opened.push(address);
      if (address.startsWith('http://127.0.0.1:')) {
        const form = await (await real(address)).text();
        current = APPS.find((app) => form.includes(`<h1>${app.name}</h1>`));
        const state = /state=([0-9a-f]+)/.exec(form)[1];
        await real(`${address}done?state=wrong&code=code123`);
        await real(`${address}done?state=${state}&code=code123`);
        return;
      }
      const at = /apps\/([\w-]+)\/installations\/new$/.exec(address);
      if (at) current = APPS.find((app) => `app-${app.prefix.toLowerCase()}` === at[1]);
      if (at && io.install) io.install(current, installed, slugs[at[1]]);
    },
    install: (app, list, id) => { list[id] = { repos: [seen.live ? app.repo : app.testRepo], selection: 'selected' }; },
    wait: async (question) => {
      if (question.includes('UMSCHALTEN')) seen.live = true;
      const word = ['UMSCHALTEN', 'ABSCHALTEN'].find((w) => question.includes(w));
      io.answer = answers.length && question.includes('Datei') ? answers.shift() : word ?? '';
      return io.answer;
    },
    read: (config) => configs[config],
    write: (config, text) => { configs[config] = text; },
    secretNames: async (config) => Object.keys(secrets[config]),
    secret: async (config, name, value) => { secrets[config][name] = value; seen.secrets.push([config, name, value]); },
    deploy: async (config) => { seen.deployed.push(config); return 'https://versekit-bericht-test.made-up.workers.dev'; },
    check: async () => {
      const env = { CHECK: 'ein', LIMIT_STATUS: { limit: async () => ({ success: true }) }, ...secrets[TEST] };
      for (const name of ['OPEN_REPO', 'INTERN_REPO', 'OWNER', 'OPEN_APP_ID', 'INTERN_APP_ID']) env[name] = readValue(configs[TEST], name);
      return (await worker.fetch(new Request('https://made-up.invalid/v2/check'), env)).json();
    },
    convert: async () => {
      const id = String(current.prefix === 'OPEN' ? 4700 : 4701);
      const slug = `app-${current.prefix.toLowerCase()}`;
      slugs[slug] = id;
      return { id: Number(id), slug, pem: PEM, client_secret: 'CLIENTSECRET' }; // privacy-ok: made-up value
    },
    readKey: (path) => { if (!path.endsWith('.pem')) throw new Error('no key'); return path.includes('foreign') ? FOREIGN : PEM; },
    downloads: () => [],
    removeKey: (path) => seen.removed.push(path),
    oldWorker: (ref) => `// old receiver at ${ref}\nexport default {};`,
    saveBack: (files) => { seen.back = files; return '.zurueck'; },
  };
  return { io, seen, configs, secrets, installed, files: (list) => { answers = list; } };
}

test.after(() => { globalThis.fetch = real; });

test('test receiver: two apps, keys straight to Cloudflare, never shown, only the test repositories', async () => {
  const { io, seen, configs, installed } = world();
  await setUpTest(io);
  assert.deepEqual(seen.secrets.map(([config, name]) => `${config} ${name}`), [`${TEST} OPEN_APP_KEY`, `${TEST} INTERN_APP_KEY`]);
  assert.ok(seen.secrets.every(([, , value]) => value.startsWith('-----BEGIN PRIVATE KEY-----')), 'as PKCS#8'); // privacy-ok: only the head of a key made here
  assert.equal(readValue(configs[TEST], 'OPEN_APP_ID'), '4700');
  assert.equal(configs[LIVE], file(LIVE), 'the real receiver is not touched');
  assert.ok(seen.deployed.every((config) => config === TEST));
  assert.deepEqual(installed['4700'].repos, ['Xharig/VerseKit-Testbau']);
  const shown = seen.said.join('\n') + seen.opened.join('\n');
  assert.ok(!shown.includes('PRIVATE KEY') && !shown.includes('CLIENTSECRET'));
  assert.ok(shown.includes("$env:VERSEKIT_BERICHT_ZIEL = 'https://versekit-bericht-test.made-up.workers.dev/bericht'"));
});

test('a second run creates nothing again, a broken off installation is taken up', async () => {
  const { io, seen, installed } = world();
  const install = io.install;
  io.install = null;
  await assert.rejects(() => setUpTest(io), /noch einmal/);
  assert.equal(seen.secrets.length, 1, 'the first app is created, its installation is missing');
  io.install = install;
  await setUpTest(io);
  assert.deepEqual(seen.secrets.map(([, name]) => name), ['OPEN_APP_KEY', 'INTERN_APP_KEY']);
  const opened = seen.opened.length;
  await setUpTest(io);
  assert.equal(seen.secrets.length, 2);
  assert.equal(seen.opened.length, opened, 'all is there: no page opens');
  assert.ok(installed['4701']);
});

test('an app installed too widely stops the setup', async () => {
  for (const [repos, selection] of [[['Xharig/VerseKit-Testbau', 'Xharig/anderes'], 'selected'], [['Xharig/VerseKit'], 'selected'], [['Xharig/VerseKit-Testbau'], 'all']]) {
    const { io, seen } = world();
    io.install = (app, list, id) => { list[id] = { repos, selection }; };
    await assert.rejects(() => setUpTest(io, [APPS[0]]), /Abgebrochen/);
    assert.ok(seen.said.some((line) => line.includes('Noch nicht')));
  }
});

test('switching over: only after the test, new keys to the real receiver, the files go', async () => {
  const fresh = world();
  await assert.rejects(() => switchOver(fresh.io), /Test-Empfänger stimmen/);
  assert.equal(fresh.seen.secrets.length, 0);

  const { io, seen, configs, files } = world();
  await setUpTest(io);
  seen.said.length = 0;
  files(['C:/Downloads/falsch.txt', '"C:/Downloads/open.pem"', 'C:/Downloads/intern.pem']);
  await switchOver(io);
  assert.deepEqual(seen.secrets.filter(([config]) => config === LIVE).map(([, name]) => name), ['OPEN_APP_KEY', 'INTERN_APP_KEY']);
  assert.deepEqual(seen.removed, ['C:/Downloads/open.pem', 'C:/Downloads/intern.pem']);
  assert.equal(readValue(configs[LIVE], 'INTERN_APP_ID'), '4701');
  assert.deepEqual(seen.deployed.slice(-2), [LIVE, TEST]); // published, then the test receiver off
  assert.ok(seen.said.some((line) => line.includes('keine lesbare')));
  assert.ok(!seen.said.join('\n').includes('PRIVATE KEY'));
  // Once more: nothing is asked for a second time.
  const before = seen.secrets.length;
  await switchOver(io);
  assert.equal(seen.secrets.length, before);
});

test('without the word nothing changes; back publishes the old receiver with the storage class', async () => {
  const { io, seen } = world();
  await setUpTest(io);
  io.wait = async () => 'nein';
  await assert.rejects(() => switchOver(io), /Nichts geändert/);
  assert.equal(seen.secrets.length, 2);
  await goBack(io);
  assert.match(seen.back['worker.js'], /old receiver at 14e0b8606[\s\S]*export class ReportDesk \{/);
  // The class that stays deletes what is stored about senders when its alarm comes, and nothing else.
  const left = seen.back['worker.js'].slice(seen.back['worker.js'].indexOf('export class ReportDesk'));
  const Remains = new Function(`${left.replace('export class', 'return class')}`)();
  const kept = new Map([['s:day', 1], ['s:report:abc', 2], ['r:VK-1', 3], ['n:intern', 4]]);
  const storage = {
    list: async ({ prefix }) => new Map([...kept].filter(([key]) => key.startsWith(prefix))),
    delete: async (keys) => keys.forEach((key) => kept.delete(key)),
  };
  await new Remains({ storage }).alarm();
  assert.deepEqual([...kept.keys()], ['r:VK-1', 'n:intern']);
  assert.equal(seen.back['wrangler.toml'], file(LIVE));
  assert.equal(seen.deployed.at(-1), '.zurueck/wrangler.toml');
});

test('the check answers only where it is switched on', async () => {
  const request = () => new Request('https://made-up.invalid/v2/check');
  assert.equal((await worker.fetch(request(), {})).status, 404);
  assert.ok(!file(LIVE).includes('CHECK ='), 'never on the real receiver');
});

test('the manifest asks for exactly the rights of each app and no webhook', () => {
  assert.deepEqual(manifest(APPS[0], 'http://127.0.0.1:1/done').default_permissions, { issues: 'write' });
  assert.deepEqual(manifest(APPS[1], 'http://127.0.0.1:1/done').default_permissions, { issues: 'write', contents: 'write' });
  for (const app of APPS) {
    const made = manifest(app, 'x');
    assert.equal(made.public, false);
    assert.deepEqual(made.default_events, []);
    assert.equal(made.hook_attributes, undefined);
  }
});

test('values land in their lines, nothing else gets in', () => {
  const toml = file(LIVE);
  assert.equal(readValue(writeValue(toml, 'OPEN_APP_ID', 4700), 'OPEN_APP_ID'), '4700');
  assert.throws(() => writeValue('nothing', 'OPEN_APP_ID', 1));
  assert.throws(() => writeValue(toml, 'OPEN_APP_SLUG', 'a"\nCHECK = "ein'));
});

test('broken off after the public app has moved: the next run goes on from there', async () => {
  const { io, seen, configs } = world();
  await setUpTest(io);
  const wait = io.wait;
  io.wait = async (question) => {
    if (seen.live && question.includes('Danach hier')) throw new Error('window closed');
    return wait(question);
  };
  await assert.rejects(() => switchOver(io), /window closed/);
  assert.equal(seen.secrets.filter(([config]) => config === LIVE).length, 0);
  assert.equal(readValue(configs[LIVE], 'OPEN_APP_ID'), '4700', 'noted before the move');
  let asked = 0;
  io.wait = async (question) => {
    if (question.includes('UMSCHALTEN')) return (io.answer = 'UMSCHALTEN');
    io.answer = question.includes('Datei') ? `C:/Downloads/${asked++}.pem` : '';
    return io.answer;
  };
  await switchOver(io);
  assert.deepEqual(seen.secrets.filter(([config]) => config === LIVE).map(([, name]) => name), ['OPEN_APP_KEY', 'INTERN_APP_KEY']);
});

test('only a receiver that is not there has no keys, every other failure stops', async () => {
  const fails = (message) => secretNames(async () => { throw new Error(message); });
  assert.deepEqual(await fails('wrangler secret list failed.\nThis Worker does not exist on your account. [code: 10007]'), []);
  assert.deepEqual(await fails('Worker "versekit-bericht" not found.'), []);
  for (const message of ['fetch failed: getaddrinfo ENOTFOUND api.cloudflare.com', 'Authentication error [code: 10000]', 'Page not found']) {
    await assert.rejects(() => fails(message), /nichts geändert/, message);
  }
  assert.deepEqual(await secretNames(async () => 'wrangler 4\n[{"name":"OPEN_APP_KEY","type":"secret_text"}]'), ['OPEN_APP_KEY']);
  // And a failing list stops the setup before anything is advised.
  const { io, seen } = world();
  await setUpTest(io, [APPS[0]]);
  seen.said.length = 0;
  io.secretNames = async () => secretNames(async () => { throw new Error('network'); });
  await assert.rejects(() => setUpTest(io), /nichts geändert/);
  assert.ok(!seen.said.join('\n').includes('Delete GitHub App'));
});

test('a downloaded key file never stays behind, not after a failure either', async () => {
  for (const broken of ['upload', 'installation']) {
    const { io, seen, files } = world();
    await setUpTest(io);
    seen.said.length = 0;
    files(Array.from({ length: 5 }, (_, i) => `C:/Downloads/key${i}.pem`));
    if (broken === 'upload') io.secret = async () => { throw new Error('Cloudflare'); };
    else seen.rights = { issues: 'write', administration: 'write' };
    if (broken === 'installation') io.check = async () => ({ OPEN: { problem: null }, INTERN: { problem: null } });
    await assert.rejects(() => switchOver(io), broken === 'upload' ? /Cloudflare/ : /Abgebrochen/);
    assert.equal(seen.removed.length, broken === 'upload' ? 1 : 5, broken);
    assert.ok(seen.said.some((line) => line.includes('Die Schlüssel-Datei') && line.includes('gelöscht')), broken);
  }
});

test('the check counts and never names a repository', async () => {
  const wrong = [
    { repos: ['Xharig/VerseKit-Berichte', 'Xharig/geheim'], selection: 'selected' },
    { repos: ['Xharig/geheim'], selection: 'selected' },
    { repos: ['Xharig/geheim'], selection: 'all' },
  ];
  for (const found of wrong) {
    const { io, installed } = world();
    await setUpTest(io);
    installed['4701'] = found;
    const answer = JSON.stringify(await io.check('x'));
    assert.ok(answer.includes('INTERN'), answer);
    assert.ok(!/Xharig\/|geheim|VerseKit-Berichte"|VerseKit-Testbau/.test(answer), answer);
    assert.ok((await io.check('x')).INTERN.problem, answer);
  }
});

test('owner and rights of an app are checked too', async () => {
  for (const [key, value, words] of [['owner', 'fremd', /anderen Konto/], ['account', 'fremd', /anderen Konto/], ['rights', { issues: 'write', administration: 'write' }, /andere Rechte/]]) {
    const { io, seen } = world();
    await setUpTest(io);
    seen[key] = value;
    assert.match((await io.check('x')).OPEN.problem, words, key);
  }
});

test('the way back from GitHub is not waited for without end', async () => {
  const lines = [];
  await assert.rejects(() => askGitHub(APPS[0], { say: (line) => lines.push(line), open: () => {} }, 20), /kam nichts zurück/);
});

test('after switching the test receiver is off, and the keys to delete are named', async () => {
  const { io, seen, configs, files } = world();
  await setUpTest(io);
  assert.match(configs[TEST], /^workers_dev = true\r?$/m);
  files(['C:/Downloads/open.pem', 'C:/Downloads/intern.pem']);
  seen.said.length = 0;
  await switchOver(io);
  assert.match(configs[TEST], /^workers_dev = false\r?$/m);
  assert.equal(seen.deployed.at(-1), TEST);
  assert.equal(seen.said.filter((line) => line.includes(fingerprint(PEM))).length, 2);
  // A second run does not wake the test receiver with a check, and switches it off again.
  await switchOver(io);
  assert.match(configs[TEST], /^workers_dev = false\r?$/m);
});

test('the test receiver stays on without the word, and the script says so', async () => {
  const { io, seen, configs, files } = world();
  await setUpTest(io);
  files(['C:/Downloads/open.pem', 'C:/Downloads/intern.pem']);
  const wait = io.wait;
  io.wait = async (question) => (question.includes('ABSCHALTEN') ? 'nein' : wait(question));
  await switchOver(io);
  assert.match(configs[TEST], /^workers_dev = true\r?$/m);
  assert.ok(seen.said.some((line) => line.includes('Er läuft weiter')));
});

test('only a key file of the app is deleted', async () => {
  const { io, seen, files } = world();
  await setUpTest(io);
  files(['C:/Downloads/foreign.pem', 'C:/Downloads/open.pem', 'C:/Downloads/foreign.pem', 'C:/Downloads/app-intern.foreign.private-key.pem', 'C:/Downloads/intern.pem']);
  await switchOver(io);
  assert.deepEqual(seen.removed, ['C:/Downloads/open.pem', 'C:/Downloads/app-intern.foreign.private-key.pem', 'C:/Downloads/intern.pem']);
  assert.ok(seen.said.some((line) => line.includes('foreign.pem gehört nicht zu dieser App')));
});

test('broken off before the file is dragged in: the script names it', async () => {
  const { io, seen } = world();
  await setUpTest(io);
  const wait = io.wait;
  io.wait = async (question) => {
    if (question.includes('Datei')) throw new Error('Abgebrochen mit Strg+C.');
    return wait(question);
  };
  io.downloads = (slug) => [`C:/Downloads/${slug}.2026-12-31.private-key.pem`];
  await assert.rejects(() => switchOver(io), /Strg\+C/);
  assert.ok(seen.said.some((line) => line.includes('app-open.2026-12-31.private-key.pem')));
});

test('Ctrl+C ends the waiting with an error, so the cleaning up still runs', async () => {
  const lines = new EventEmitter();
  lines.question = (question, { signal }) => new Promise((resolve, reject) => signal.addEventListener('abort', () => reject(new Error('aborted'))));
  const waiting = realWorld(lines).wait('? ');
  lines.emit('SIGINT');
  await assert.rejects(waiting, /Strg\+C/);
});
