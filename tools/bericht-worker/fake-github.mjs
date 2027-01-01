// SPDX-License-Identifier: GPL-3.0-only
//
// A made-up GitHub and a made-up Durable Object for the checks. No network: `fetch` is replaced.

import { generateKeyPairSync, createVerify } from 'node:crypto';
import assert from 'node:assert/strict';
import worker, { ReportDesk } from './worker.js';

const pair = () => generateKeyPairSync('rsa', { modulusLength: 2048 });
export const KEYS = { open: pair(), intern: pair() };
// GitHub hands out PKCS#1, the setup script may turn it into PKCS#8: both must work.
export const OPEN_PEM = KEYS.open.privateKey.export({ type: 'pkcs1', format: 'pem' });
export const INTERN_PEM = KEYS.intern.privateKey.export({ type: 'pkcs8', format: 'pem' });

const APPS = {
  111: { key: KEYS.open.publicKey, repo: 'Xharig/VerseKit', installation: 9001 },
  222: { key: KEYS.intern.publicKey, repo: 'Xharig/VerseKit-Berichte', installation: 9002 },
};

export class FakeGitHub {
  constructor() {
    this.repos = { 'Xharig/VerseKit': { issues: [], files: new Map() }, 'Xharig/VerseKit-Berichte': { issues: [], files: new Map() } };
    this.tokens = new Map();
    this.calls = [];
    this.grants = [];
    this.fault = null; // (index, call) => 'before' | 'after' | null
    this.nextId = 1;
    this.quota = Infinity; // requests GitHub still answers, then 403
    this.refuseFiles = 0; // the next writes of a file get 422 although nothing is there
    this.lost = null; // a repository the app has no access to for now: 404 for everything in it
  }

  install() {
    globalThis.fetch = (url, init = {}) => this.handle(String(url), init);
    return this;
  }

  get open() {
    return this.repos['Xharig/VerseKit'];
  }

  get intern() {
    return this.repos['Xharig/VerseKit-Berichte'];
  }

  async handle(url, init) {
    assert.ok(url.startsWith('https://api.github.com/'), `only GitHub: ${url}`);
    const method = init.method ?? 'GET';
    const { pathname, searchParams } = new URL(url);
    const index = this.calls.length;
    const call = { method, path: pathname };
    this.calls.push(call);
    const fault = this.fault?.(index, call) ?? null;
    if (fault === 'before') return new Response('kaputt', { status: 500 });
    const auth = init.headers.authorization.replace('Bearer ', '');
    const body = init.body ? JSON.parse(init.body) : undefined;
    if (this.quota <= 0) return new Response('{}', { status: 403 });
    this.quota -= 1;
    // As GitHub does: two writes of a file at once move the branch under each other.
    const writing = method === 'PUT' ? this.repos[pathname.split('/').slice(2, 4).join('/')] : null;
    if (writing) {
      if (writing.writing) return new Response('{}', { status: 409 });
      writing.writing = true;
      await new Promise((resolve) => setImmediate(resolve));
      writing.writing = false;
    }
    const [status, value] = this.route(method, pathname, searchParams, auth, body, init.headers.accept);
    if (fault === 'after') throw new Error('connection lost after the work was done');
    return new Response(status === 204 ? null : JSON.stringify(value), { status });
  }

  app(jwt) {
    const [head, payload, signature] = jwt.split('.');
    const claims = JSON.parse(Buffer.from(payload, 'base64url'));
    const app = APPS[claims.iss];
    assert.ok(app, 'known app');
    assert.ok(createVerify('RSA-SHA256').update(`${head}.${payload}`).verify(app.key, Buffer.from(signature, 'base64url')), 'signature');
    assert.ok(claims.exp - claims.iat <= 600, 'short lived');
    return { id: claims.iss, ...app };
  }

  route(method, path, query, auth, body, accept) {
    let m = /^\/repos\/([^/]+\/[^/]+)\/installation$/.exec(path);
    if (m) {
      const app = this.app(auth);
      return app.repo === m[1] ? [200, { id: app.installation }] : [404, {}];
    }
    m = /^\/app\/installations\/(\d+)\/access_tokens$/.exec(path);
    if (m) {
      const app = this.app(auth);
      this.grants.push({ app: app.id, ...body });
      assert.deepEqual(body.repositories, [app.repo.split('/')[1]]);
      const token = `ghs_${app.id}_${this.grants.length}_abcdefghijklmnop`;
      this.tokens.set(token, app);
      return [201, { token }];
    }
    m = /^\/repos\/([^/]+\/[^/]+)(?:\/(.*))?$/.exec(path);
    const app = this.tokens.get(auth);
    if (!m || !app || app.repo !== m[1]) return [403, {}];
    if (this.lost === m[1]) return [404, {}];
    const repo = this.repos[m[1]];
    const rest = m[2] ?? '';
    if (rest === '') return [200, { full_name: m[1] }];
    if (rest.startsWith('contents/')) {
      const name = rest.slice(9).split('/').map(decodeURIComponent).join('/');
      if (method === 'GET') {
        const size = repo.files.get(name)?.length;
        if (size === undefined) return [404, {}];
        // As GitHub does: above 1 MB only the media types "object" and "raw" are answered.
        if (size > 1024 * 1024 && !/vnd\.github\.(object|raw)\+json/.test(accept)) return [403, {}];
        return [200, { size, content: '', encoding: 'none' }];
      }
      if (this.refuseFiles > 0) {
        this.refuseFiles -= 1;
        return [422, {}];
      }
      if (repo.files.has(name)) return [422, {}];
      repo.files.set(name, Buffer.from(body.content, 'base64'));
      return [201, {}];
    }
    const issue = (n) => repo.issues.find((i) => i.number === Number(n));
    const via = { performed_via_github_app: { id: Number(app.id) }, user: { login: `app-${app.id}[bot]` } };
    if (rest === 'issues' && method === 'POST') {
      const made = { number: repo.issues.length + 1, title: body.title, body: body.body, labels: body.labels, state: 'open', locked: false, comments: [], created: Date.now(), created_at: new Date().toISOString(), ...via };
      repo.issues.push(made);
      return [201, made];
    }
    if (rest === 'issues' && method === 'GET') {
      const page = Number(query.get('page') ?? 1);
      return [200, repo.issues.filter((i) => !i.deleted).reverse().slice((page - 1) * 100, page * 100)];
    }
    if ((m = /^issues\/(\d+)$/.exec(rest))) {
      const found = issue(m[1]);
      if (!found) return [404, {}];
      if (found.deleted) return [410, {}];
      if (method === 'PATCH') Object.assign(found, body);
      return [200, found];
    }
    if ((m = /^issues\/(\d+)\/comments$/.exec(rest))) {
      const found = issue(m[1]);
      if (!found) return [404, {}];
      if (found.deleted) return [410, {}];
      if (method === 'POST') {
        const made = { id: this.nextId++, body: body.body, created_at: '2026-12-31T10:00:00Z', ...via };
        found.comments.push(made);
        return [201, made];
      }
      return [200, Number(query.get('page') ?? 1) === 1 ? found.comments : []];
    }
    return [404, {}];
  }

  /** A comment a person writes in the browser. */
  say(repo, number, login, text) {
    this.repos[repo].issues[number - 1].comments.push({ id: this.nextId++, body: text, created_at: '2026-12-31T11:00:00Z', user: { login } });
  }
}

const storage = () => {
  const map = new Map();
  return {
    map,
    alarm: null,
    get: async (key) => structuredClone(map.get(key)),
    put: async (key, value) => void map.set(key, structuredClone(value)),
    delete: async (keys) => void [keys].flat().forEach((key) => map.delete(key)),
    list: async ({ prefix = '' } = {}) => new Map([...map].filter(([key]) => key.startsWith(prefix))),
    async setAlarm(at) {
      this.alarm = at;
    },
  };
};

export const allow = { limit: async () => ({ success: true }) };

export function setup(extra = {}) {
  const github = new FakeGitHub().install();
  const env = {
    OPEN_REPO: 'Xharig/VerseKit',
    INTERN_REPO: 'Xharig/VerseKit-Berichte',
    OWNER: 'Xharig',
    OPEN_APP_ID: '111',
    OPEN_APP_KEY: OPEN_PEM,
    INTERN_APP_ID: '222',
    INTERN_APP_KEY: INTERN_PEM,
    LIMIT: allow,
    LIMIT_STATUS: allow,
    ...extra,
  };
  const store = storage();
  const desk = new ReportDesk({ storage: store }, env);
  env.DESK = { idFromName: () => 'desk', get: () => ({ fetch: (request) => desk.fetch(request) }) };
  const send = (request) => worker.fetch(request, env);
  return { github, env, store, desk, send };
}

export const SECRET = 'a'.repeat(64);
export const OTHER = 'b'.repeat(64);

export function meta(change = {}) {
  return {
    secret: SECRET,
    version: '5.15.0',
    system: 'Windows 11 · Build 10.0.26200',
    kind: 'fehler',
    area: 'overlay',
    often: 'immer',
    title: 'Karte bleibt schwarz',
    text: 'Nach dem Wechsel auf den zweiten Monitor bleibt die Karte schwarz.',
    name: 'Sternenfahrer',
    name_public: false,
    publish: true,
    lang: 'de',
    ...change,
  };
}

const file = (parts, name, type) => new File(parts, name, { type });
export const reportFile = (text = 'VerseKit 5.15.0 · Bericht vom 31.12.2026\n\n## System\n') => file([text], 'bericht-2026-12-31-1400.txt', 'text/plain; charset=utf-8');
export const png = () => file([new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13])], 'x.png', 'image/png');

export function request(path, form, headers = {}) {
  return new Request(`https://w.example${path}`, { method: 'POST', body: form, headers: { 'cf-connecting-ip': '203.0.113.7', ...headers } });
}

/** The file as programs from 5.15 on send it: its Base64 under its own type. */
export const encoded = async (f) => new File([Buffer.from(await f.arrayBuffer()).toString('base64')], f.name, { type: f.type });

export function report(change = {}, files = [reportFile()]) {
  const form = new FormData();
  form.append('meta', JSON.stringify(meta(change)));
  files.forEach((f, i) => form.append(`files[${i}]`, f, f.name));
  return request('/v2/report', form);
}

export function status(reports) {
  return request('/v2/status', JSON.stringify({ reports }), { 'content-type': 'application/json' });
}

export function reply(number, change = {}, files = []) {
  const form = new FormData();
  form.append('meta', JSON.stringify({ number, secret: SECRET, id: 'c'.repeat(32), text: 'Nur wenn ich ihn später einschalte.', lang: 'de', ...change }));
  files.forEach((f, i) => form.append(`files[${i}]`, f, f.name));
  return request('/v2/reply', form);
}
