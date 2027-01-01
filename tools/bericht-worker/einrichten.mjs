// SPDX-License-Identifier: GPL-3.0-only
//
// Sets up the receiver, started by the owner of the repositories:
//
//   node einrichten.mjs              test receiver: the two GitHub apps, their keys, a check
//   node einrichten.mjs umschalten   the real receiver (later, on purpose)
//   node einrichten.mjs zurueck      the real receiver back to the state before
//
// GitHub is opened with a filled in form (app manifest flow), the owner clicks "Create" and "Install". The key of
// each app goes straight to Cloudflare as a secret. It is never shown. Every step looks first what is already there,
// so the script can be stopped and started again.

import { createServer } from 'node:http';
import { createHash, createPrivateKey, createPublicKey, randomBytes } from 'node:crypto';
import { spawn, execFileSync } from 'node:child_process';
import { mkdirSync, readdirSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { basename, join } from 'node:path';
import { createInterface } from 'node:readline/promises';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { installationProblem, PERMISSIONS } from './lib/install.js';
import { appJwt, call } from './lib/github.js';

export const TEST = 'wrangler.test.toml';
export const LIVE = 'wrangler.toml';
/** The last commit with the receiver as it runs today, for `zurueck`. */
export const BEFORE = '14e0b8606';
export const OWNER = 'Xharig';
/** The wrangler this was tried with. */
export const WRANGLER = 'wrangler@4.177.0';

export const APPS = [
  {
    prefix: 'OPEN',
    name: 'VerseKit Meldungen',
    repo: 'Xharig/VerseKit',
    testRepo: 'Xharig/VerseKit-Testbau',
    permissions: PERMISSIONS.OPEN,
    description: 'Legt die öffentlichen Meldungen aus VerseKit an.',
  },
  {
    prefix: 'INTERN',
    name: 'VerseKit Berichte intern',
    repo: 'Xharig/VerseKit-Berichte',
    testRepo: 'Xharig/VerseKit-Berichte',
    permissions: PERMISSIONS.INTERN,
    description: 'Legt die technischen Berichte aus VerseKit ab.',
  },
];

export const manifest = (app, redirect) => ({
  name: app.name,
  url: 'https://versekit.xharig.com',
  description: app.description,
  redirect_url: redirect,
  public: false,
  default_permissions: app.permissions,
  default_events: [],
});

const escape = (text) => String(text).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const page = (body) => `<!doctype html><meta charset="utf-8"><title>VerseKit Einrichtung</title><body style="font:16px system-ui;margin:3em">${body}`;

/** Serves the form on this computer and waits for the code GitHub sends back. */
export async function askGitHub(app, io, limit = 10 * 60 * 1000) {
  const state = randomBytes(16).toString('hex');
  let done;
  const code = new Promise((resolve) => { done = resolve; });
  const server = createServer((request, response) => {
    const url = new URL(request.url, 'http://127.0.0.1');
    const send = (status, body) => {
      response.writeHead(status, { 'content-type': 'text/html; charset=utf-8' });
      response.end(page(body));
    };
    if (url.pathname === '/') {
      const value = escape(JSON.stringify(manifest(app, `http://127.0.0.1:${server.address().port}/done`)));
      send(200, `<h1>${escape(app.name)}</h1><p>Die App bekommt nur, was sie braucht, und wird gleich nur in einem Repository installiert.</p><form method="post" action="https://github.com/settings/apps/new?state=${state}"><input type="hidden" name="manifest" value="${value}"><button>Weiter zu GitHub</button></form>`);
    } else if (url.pathname === '/done' && url.searchParams.get('state') === state && /^[\w-]+$/.test(url.searchParams.get('code') ?? '')) {
      send(200, '<p>Angekommen. Zurück zum Terminal.</p>');
      done(url.searchParams.get('code'));
    } else {
      send(404, '<p>Nichts hier.</p>');
    }
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const address = `http://127.0.0.1:${server.address().port}/`;
  io.say(`  Im Browser: auf „Weiter zu GitHub“ klicken, dann dort auf „Create GitHub App for Xharig“.`);
  io.say(`  Falls der Browser nicht selbst aufgeht, diese Adresse öffnen: ${address}`);
  io.open(address);
  let timer;
  const late = new Promise((resolve, reject) => {
    timer = setTimeout(() => reject(new Error('Von GitHub kam nichts zurück. Starte das Skript noch einmal.')), limit);
  });
  try {
    return await Promise.race([code, late]);
  } finally {
    clearTimeout(timer);
    server.close();
    server.closeAllConnections?.();
  }
}

export function readValue(toml, name) {
  const found = new RegExp(`^${name} = "(.*)"\\r?$`, 'm').exec(toml);
  if (!found) throw new Error(`In der Konfiguration fehlt die Zeile ${name}.`);
  return found[1];
}

export function writeValue(toml, name, value) {
  readValue(toml, name);
  if (!/^[\w.-]*$/.test(String(value))) throw new Error(`Unerwarteter Wert für ${name}.`);
  return toml.replace(new RegExp(`^${name} = ".*?"`, 'm'), `${name} = "${value}"`);
}

/** The line `workers_dev`: with `false` the address of the receiver answers nobody. */
export function setWorkersDev(toml, on) {
  if (!/^workers_dev = (?:true|false)\r?$/m.test(toml)) throw new Error('In der Konfiguration fehlt die Zeile workers_dev.');
  return toml.replace(/^workers_dev = (?:true|false)/m, `workers_dev = ${on}`);
}

/** How GitHub names a key in the settings of an app. */
export const fingerprint = (pem) => `SHA256:${createHash('sha256').update(createPublicKey(pem).export({ type: 'spki', format: 'der' })).digest('base64')}`;

/** The name GitHub gives a downloaded key of the app `slug`. */
export const isKeyFile = (path, slug) => {
  const name = basename(path.replace(/\\/g, '/'));
  return name.startsWith(`${slug}.`) && name.endsWith('.private-key.pem');
};

async function takenByGitHub(id, key) {
  try {
    await call(await appJwt(id, key), 'GET', '/app', 'app');
    return true;
  } catch (e) {
    return false;
  }
}

/** GitHub hands out PKCS#1, WebCrypto at Cloudflare takes PKCS#8. */
export const asPkcs8 = (pem) => createPrivateKey(pem).export({ type: 'pkcs8', format: 'pem' });

/** Waits for the owner and asks `problem` until it says null; five tries. */
async function until(io, question, problem) {
  for (let tries = 1; ; tries++) {
    await io.wait(question);
    const wrong = await problem();
    if (!wrong) return;
    io.say(`  Noch nicht: ${wrong}`);
    if (tries >= 5) throw new Error('Abgebrochen. Starte das Skript einfach noch einmal, es macht dort weiter.');
  }
}

/** True when the app of `config` has its id there and its key at Cloudflare. */
async function created(app, config, io) {
  return Boolean(readValue(io.read(config), `${app.prefix}_APP_ID`)) && (await io.secretNames(config)).includes(`${app.prefix}_APP_KEY`);
}

/**
 * The test receiver. `io` brings everything that reaches outside: `open` a page, `say` a line, `wait` for the owner,
 * `read`/`write` a configuration, `secretNames(config)` and `secret(config, name, value)` at Cloudflare,
 * `deploy(config)` (returns the address) and `check(address)`.
 */
export async function setUpTest(io, apps = APPS) {
  io.say('\n== Schritt 1: Test-Empfänger zu Cloudflare bringen ==');
  io.say('  Der echte Empfänger bleibt dabei unberührt.');
  io.write(TEST, setWorkersDev(io.read(TEST), true));
  const address = await io.deploy(TEST);
  let number = 2;
  for (const app of apps) {
    io.say(`\n== Schritt ${number++}: App „${app.name}“ ==`);
    if (await created(app, TEST, io)) {
      io.say('  Schon angelegt, der Schlüssel liegt bei Cloudflare. Weiter mit der Installation.');
    } else {
      io.say('  Gibt es diese App schon auf GitHub (aus einem abgebrochenen Lauf), lösche sie zuerst:');
      io.say('  GitHub, Settings, Developer settings, GitHub Apps, dort „Edit“, „Advanced“, „Delete GitHub App“.');
      await io.wait('  Weiter mit der Eingabetaste. ');
      const code = await askGitHub(app, io, io.patience);
      const made = await io.convert(code);
      await io.secret(TEST, `${app.prefix}_APP_KEY`, asPkcs8(made.pem));
      let toml = writeValue(io.read(TEST), `${app.prefix}_APP_SLUG`, made.slug);
      // The id last: with it and the secret the app counts as done.
      toml = writeValue(toml, `${app.prefix}_APP_ID`, Number(made.id));
      io.write(TEST, toml);
      await io.deploy(TEST);
      io.say('  Der Schlüssel liegt bei Cloudflare. Er wurde nirgends angezeigt oder gespeichert.');
    }
    const problem = async () => (await io.check(address))[app.prefix].problem;
    if (await problem()) {
      io.open(`https://github.com/apps/${readValue(io.read(TEST), `${app.prefix}_APP_SLUG`)}/installations/new`);
      io.say(`  Im Browser: „Only select repositories“ wählen, NUR ${app.testRepo} ankreuzen, „Install“ klicken.`);
      await until(io, '  Danach hier die Eingabetaste drücken. ', problem);
    }
    io.say(`  Geprüft: ${app.name} sieht nur ${app.testRepo}.`);
  }
  io.say('\nDer Test-Empfänger ist fertig. VerseKit zum Testen so starten (PowerShell):');
  io.say(`\n  $env:VERSEKIT_BERICHT_ZIEL = '${address}/bericht'`);
  io.say('  & "<Pfad zur VerseKit-Testfassung>"');
  io.say('\nTestmeldungen stehen in VerseKit getrennt von deinen echten. Wenn alles geprüft ist:');
  io.say('  node einrichten.mjs umschalten');
}

/** The real receiver: the public app moves to VerseKit, a new key per app, then the new code. */
export async function switchOver(io, apps = APPS) {
  // A run after a finished one has nothing to move: the test receiver is not asked again.
  let finished = true;
  for (const app of apps) finished = (await created(app, LIVE, io)) && finished;
  if (!finished) await confirmSwitch(io, apps);
  const keep = [];
  for (const app of apps) await moveApp(io, app, keep);
  io.say('\n== Neuen Empfänger veröffentlichen ==');
  await io.deploy(LIVE);
  await shutTestReceiver(io, keep);
  io.say('\nUmgeschaltet. Schick jetzt aus VerseKit eine Meldung und sieh nach, ob sie ankommt.');
  io.say('Klappt etwas nicht: node einrichten.mjs zurueck');
  io.say('DISCORD_WEBHOOK bleibt: Darüber kommen die Berichte von 5.14.0 und älter an, bis alle auf 5.15 sind.');
}

async function confirmSwitch(io, apps) {
  io.write(TEST, setWorkersDev(io.read(TEST), true));
  const address = await io.deploy(TEST);
  const state = await io.check(address);
  const open = apps.filter((app) => state[app.prefix].problem);
  // After the public app has moved, the test receiver rightly reports it. Its id stands in the real configuration
  // from just before the move on, so a broken off run goes on from there.
  const moved = open.every((app) => app.repo !== app.testRepo && readValue(io.read(LIVE), `${app.prefix}_APP_ID`));
  if (open.length && !moved) throw new Error(`Erst muss der Test-Empfänger stimmen: ${state[open[0].prefix].problem}`);
  io.say('Ab jetzt wird der echte Empfänger geändert. Zurück geht es jederzeit mit: node einrichten.mjs zurueck');
  if ((await io.wait('Zum Weitermachen UMSCHALTEN eintippen: ')).trim() !== 'UMSCHALTEN') throw new Error('Nichts geändert.');
}

/** One app to the real receiver with a key of its own; `keep` collects which key on GitHub is the one to keep. */
async function moveApp(io, app, keep) {
    io.say(`\n== ${app.name} ==`);
    if (await created(app, LIVE, io)) {
      io.say('  Der echte Empfänger hat diesen Schlüssel schon.');
      return;
    }
    const id = readValue(io.read(TEST), `${app.prefix}_APP_ID`);
    const slug = readValue(io.read(TEST), `${app.prefix}_APP_SLUG`);
    const noted = writeValue(io.read(LIVE), `${app.prefix}_APP_SLUG`, slug);
    io.write(LIVE, writeValue(noted, `${app.prefix}_APP_ID`, id));
    if (app.repo !== app.testRepo) {
      io.open(`https://github.com/apps/${slug}/installations/new`);
      io.say(`  Im Browser: die App „Configure“, dann nur ${app.repo} ankreuzen, ${app.testRepo} abwählen, „Save“.`);
      await io.wait('  Danach hier die Eingabetaste drücken. ');
    }
    io.open(`https://github.com/settings/apps/${slug}`);
    io.say('  Im Browser: links auf „Credentials“, Reiter „Key pairs“, dann der grüne Knopf „New key“. Eine Datei wird geladen.');
    let key;
    let file;
    let stored = false;
    const handed = new Map(); // every readable key file that was handed over, with its key
    try {
      await until(io, '  Zieh die geladene Datei in dieses Fenster und drücke die Eingabetaste. ', async () => {
        file = io.answer.trim().replace(/^["']|["']$/g, '');
        try {
          key = asPkcs8(io.readKey(file));
        } catch (e) {
          return 'Das ist keine lesbare Schlüssel-Datei.';
        }
        handed.set(file, key);
        return installationProblem(app.name, id, key, { repo: app.repo, owner: OWNER, permissions: app.permissions });
      });
      await io.secret(LIVE, `${app.prefix}_APP_KEY`, key);
      stored = true;
    } finally {
      for (const [path, its] of handed) {
        // Only what is a key of this app goes: a file named like one, or one GitHub takes for it.
        if (!isKeyFile(path, slug) && !(await takenByGitHub(id, its))) {
          io.say(`  ⚠ ${path} gehört nicht zu dieser App und bleibt liegen.`);
          continue;
        }
        try {
          io.removeKey(path);
          io.say(stored ? '  Die geladene Datei ist gelöscht.' : `  Abgebrochen. Die Schlüssel-Datei ${path} ist gelöscht, beim nächsten Lauf erzeugst du eine neue.`);
        } catch (e) {
          io.say(`  ⚠ Lösche die Schlüssel-Datei selbst: ${path}`);
        }
      }
      // Downloaded but never dragged in, for example after Ctrl+C.
      for (const path of io.downloads(slug)) io.say(`  ⚠ Im Download-Ordner liegt noch eine Schlüssel-Datei dieser App, lösche sie: ${path}`);
    }
    io.say('  Der Schlüssel liegt bei Cloudflare.');
    keep.push({ app, slug, print: fingerprint(key) });
}

/** The test receiver still holds keys of both apps, and the apps now reach the real repositories. */
async function shutTestReceiver(io, keep) {
  io.say('\n== Test-Empfänger abschalten ==');
  io.say('  Er hat noch Schlüssel der beiden Apps, und die erreichen jetzt die echten Repositories.');
  if ((await io.wait('Zum Abschalten ABSCHALTEN eintippen: ')).trim() === 'ABSCHALTEN') {
    io.write(TEST, setWorkersDev(io.read(TEST), false));
    await io.deploy(TEST);
    io.say('  Der Test-Empfänger antwortet niemandem mehr.');
  } else {
    io.say('  Er läuft weiter. Starte „node einrichten.mjs umschalten“ später noch einmal und schalte ihn dann ab.');
  }
  for (const { app, slug, print } of keep) {
    io.say(`\n  GitHub, ${app.name}: https://github.com/settings/apps/${slug}, links auf „Credentials“, Reiter „Key pairs“.`);
    io.say(`  Behalte nur den Schlüssel mit dem Fingerabdruck ${print} und lösche alle anderen über „Delete“, das sind die Test-Schlüssel.`);
  }
  if (!keep.length) io.say('\n  Auf GitHub bei beiden Apps links unter „Credentials“, Reiter „Key pairs“, die Schlüssel aus der Test-Einrichtung über „Delete“ löschen, also die älteren.');
}

const REMAINS = `export class ReportDesk {
  constructor(ctx) {
    this.storage = ctx.storage;
  }

  async alarm() {
    const keys = [...(await this.storage.list({ prefix: 's:' })).keys()];
    for (let i = 0; i < keys.length; i += 128) await this.storage.delete(keys.slice(i, i + 128));
  }
}
`;

/**
 * The old receiver again. Cloudflare cannot roll back across the new storage object, so the old code is published
 * anew, with a class of that name so the storage stays. Its only work is the alarm the new code has set: the
 * checksums of the senders of that day are deleted as promised.
 */
export async function goBack(io) {
  const old = io.oldWorker(BEFORE);
  const folder = io.saveBack({ 'worker.js': `${old}\n${REMAINS}`, 'wrangler.toml': io.read(LIVE) });
  await io.deploy(`${folder}/wrangler.toml`);
  io.say('Der alte Empfänger läuft wieder. Er braucht DISCORD_WEBHOOK bei Cloudflare, also nicht vorher löschen.');
}

const here = fileURLToPath(new URL('.', import.meta.url));

function openPage(address) {
  const [command, args] = process.platform === 'win32' ? ['rundll32', ['url.dll,FileProtocolHandler', address]]
    : process.platform === 'darwin' ? ['open', [address]] : ['xdg-open', [address]];
  spawn(command, args, { stdio: 'ignore', detached: true }).on('error', () => {}).unref();
}

const NO_WORKER = /\[code: 10007\]|This Worker does not exist|Worker "[^"]*" not found/;

/**
 * The names of the secrets `list` prints. Only a receiver that is not there yet has none. Everything else stops the
 * script: guessing "no key" would advise to delete a working app.
 */
export async function secretNames(list) {
  let out;
  try {
    out = await list();
  } catch (e) {
    if (NO_WORKER.test(e.message)) return [];
    throw new Error(`Cloudflare hat die Liste der Geheimnisse nicht geliefert, nichts geändert. Später noch einmal starten.\n${e.message}`);
  }
  return JSON.parse(out.slice(out.indexOf('['))).map((s) => s.name);
}

/** Runs wrangler in this folder; `input` goes to its standard input and nowhere else. Gives back what it printed. */
function wrangler(args, input, quiet = false) {
  return new Promise((resolve, reject) => {
    // Fixed words and own file names only: the shell is needed to find `npx` on Windows.
    const child = spawn(`npx ${WRANGLER} ${args.join(' ')}`, { cwd: here, shell: true, stdio: ['pipe', 'pipe', 'pipe'] });
    let out = '';
    let errors = '';
    child.stderr.on('data', (data) => {
      errors += data;
      process.stderr.write(data);
    });
    child.stdout.on('data', (data) => {
      out += data;
      if (!quiet) process.stdout.write(data);
    });
    child.on('error', reject);
    child.on('close', (code) => (code === 0 ? resolve(out) : reject(new Error(`wrangler ${args.join(' ')} ist fehlgeschlagen (${code}).\n${errors || out}`))));
    child.stdin.end(input ?? '');
  });
}

export function realWorld(lines) {
  // Ctrl+C ends the waiting instead of the program, so that downloaded keys are still cleared away.
  const stop = new AbortController();
  const halt = () => stop.abort(new Error('Abgebrochen mit Strg+C.'));
  lines.on('SIGINT', halt);
  process.on('SIGINT', halt);
  const io = {
    answer: '',
    say: (line) => console.log(line),
    open: openPage,
    wait: async (question) => {
      try {
        return (io.answer = await lines.question(question, { signal: stop.signal }));
      } catch (e) {
        throw stop.signal.aborted ? stop.signal.reason : e;
      }
    },
    downloads: (slug) => {
      const folder = join(homedir(), 'Downloads');
      try {
        return readdirSync(folder).filter((name) => isKeyFile(name, slug)).map((name) => join(folder, name));
      } catch (e) {
        return [];
      }
    },
    read: (config) => readFileSync(`${here}${config}`, 'utf8'),
    write: (config, text) => writeFileSync(`${here}${config}`, text),
    secretNames: (config) => secretNames(() => wrangler(['secret', 'list', '-c', config, '--format', 'json'], '', true)),
    secret: (config, name, value) => wrangler(['secret', 'put', name, '-c', config], value),
    deploy: async (config) => {
      const out = await wrangler(['deploy', '-c', config]);
      return /https:\/\/[\w.-]+\.workers\.dev/.exec(out)?.[0] ?? '';
    },
    check: async (address) => {
      // A new secret or a new receiver needs a few seconds.
      for (let tries = 0; ; tries++) {
        const response = await fetch(`${address}/v2/check`).catch(() => null);
        if (response?.ok) return response.json();
        if (tries >= 10) throw new Error('Der Test-Empfänger antwortet nicht. Starte das Skript in einer Minute noch einmal.');
        await new Promise((resolve) => setTimeout(resolve, 3000));
      }
    },
    convert: async (code) => {
      const response = await fetch(`https://api.github.com/app-manifests/${code}/conversions`, {
        method: 'POST',
        headers: { accept: 'application/vnd.github+json', 'user-agent': 'VerseKit-Einrichtung' },
      });
      if (!response.ok) throw new Error(`GitHub antwortet ${response.status} beim Anlegen der App.`);
      return response.json();
    },
    readKey: (file) => readFileSync(file, 'utf8'),
    removeKey: (file) => unlinkSync(file),
    oldWorker: (ref) => execFileSync('git', ['show', `${ref}:tools/bericht-worker/worker.js`], { cwd: here, encoding: 'utf8' }),
    saveBack: (files) => {
      mkdirSync(`${here}.zurueck`, { recursive: true });
      for (const [name, text] of Object.entries(files)) writeFileSync(`${here}.zurueck/${name}`, text);
      return '.zurueck';
    },
  };
  return io;
}

async function main() {
  const mode = process.argv[2] ?? 'test';
  if (!['test', 'umschalten', 'zurueck'].includes(mode)) throw new Error('Aufruf: node einrichten.mjs [test|umschalten|zurueck]');
  // Before any key exists: Cloudflare must be reachable, or the key would be lost.
  const who = await wrangler(['whoami'], '', true);
  if (/not authenticated/i.test(who)) throw new Error(`Erst bei Cloudflare anmelden: npx ${WRANGLER} login`);
  const lines = createInterface({ input: process.stdin, output: process.stdout });
  const io = realWorld(lines);
  try {
    await (mode === 'umschalten' ? switchOver(io) : mode === 'zurueck' ? goBack(io) : setUpTest(io));
  } finally {
    lines.close();
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  main().catch((e) => {
    console.error(e.message);
    process.exitCode = 1;
  });
}
