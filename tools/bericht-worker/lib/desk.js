// SPDX-License-Identifier: GPL-3.0-only
//
// The one place that talks to GitHub: a Durable Object, so every step happens in one instance. It remembers per
// report number which steps are done, so a repeated request finishes what is missing and creates nothing twice.
// No IP address and no text of a report is stored here. The brakes per sender count a hash of the address with a
// random value of the day. Both are stored until the day ends (UTC), because the object sleeps and forgets what it
// only holds in memory: an alarm then deletes them. The address itself is never stored and never logged.

import { fail, readForm, readFiles, checkReportFile, baseType, limited, MAX_BODY_BASE64 } from './files.js';
import { Repo, GitHubError, endsWithMark } from './github.js';
import { network, wideNetwork } from './sender.js';
import { PERMISSIONS } from './install.js';
import { AREAS, KINDS, OFTEN } from './catalog.js';
import { publicBody, publicLines, publicTitle, issueTitle, labels, versionLabels, marker, replyMarker, COUNT_LINE } from './public.js';
import { clean, redact, fenced, inertTitle, oneLine, block, wrap } from './text.js';

const VERSION_RE = /^\d{1,3}\.\d{1,3}\.\d{1,3}(?:-rc\d{1,4}|-beta\.\d{1,4})?$/;
// A developer build calls itself `X.Y.0-dev` (`crates/versekit-core/build.rs`). Only the test receiver takes it, so
// a build of the developer's own never becomes public.
const DEV_VERSION_RE = /^\d{1,3}\.\d{1,3}\.\d{1,3}-dev$/;
const HEX64 = /^[0-9a-f]{64}$/;
const HEX32 = /^[0-9a-f]{32}$/;
const NUMBER_RE = /^VK-[0-9A-HJKMNP-TV-Z]{10}$/;
const STATUS_MAX = 15; // two requests to GitHub per report, 50 are allowed in all
const FILES_PER_REPORT = 6; // the text, the scan archive and four images
const TRIES_PER_REPORT = 10;
const MAX_META = 16 * 1024;
// A form is held in memory as a whole until it is answered, so only a few large ones are taken at once, and fewer
// from one sender. Reading one ends before the program gives up (180 s). Behind Cloudflare a form is complete
// before the worker sees it, so a place is held only while it is processed. The limits stay as a safeguard.
const SMALL_UPLOAD = 1024 * 1024;
const UPLOADS_AT_ONCE = 4;
const UPLOADS_PER_SENDER = 2;
const UPLOAD_SECONDS = 150;
const RETRY_AFTER_SECONDS = 30;
// On the private issue the sender sees only comments of the developer that begin like this, all else are notes.
const TO_SENDER = /^An den Melder:\s*/;
const WORKING = 'in arbeit';

const json = (status, value) => new Response(JSON.stringify(value), { status, headers: { 'content-type': 'application/json; charset=utf-8' } });
const plain = (status, text) => new Response(text, { status, headers: { 'content-type': 'text/plain; charset=utf-8' } });

export async function sha256(bytes) {
  const data = typeof bytes === 'string' ? new TextEncoder().encode(bytes) : bytes;
  return new Uint8Array(await crypto.subtle.digest('SHA-256', data));
}

const hex = (bytes) => Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');

/** `VK-` and ten characters of Crockford base32 of the hash. */
export function numberFrom(hash) {
  const alphabet = '0123456789ABCDEFGHJKMNPQRSTVWXYZ';
  let value = 0n;
  for (const byte of hash.slice(0, 7)) value = (value << 8n) | BigInt(byte);
  let out = '';
  for (let i = 0; i < 10; i++) out += alphabet[Number((value >> BigInt(51 - 5 * i)) & 31n)];
  return `VK-${out}`;
}

export const numberOfSecret = async (secret) => numberFrom(await sha256(`versekit-report:${secret}`));
const secretHash = async (secret) => hex(await sha256(`versekit-secret:${secret}`));

function same(a, b) {
  if (typeof a !== 'string' || typeof b !== 'string' || a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
}

const isGone = (e) => e instanceof GitHubError && (e.status === 404 || e.status === 410);

const day = (now) => new Date(now).toISOString().slice(0, 10);
const hour = (now) => new Date(now).toISOString().slice(0, 13);
const dayEnd = (today) => Date.parse(`${today}T00:00:00Z`) + 24 * 3600 * 1000;

/** The names of the entries of `env` that are missing for one app. */
function missing(env, prefix) {
  const out = [];
  if (!/^\d+$/.test(env[`${prefix}_APP_ID`] || '')) out.push(`${prefix}_APP_ID`);
  if (!(env[`${prefix}_APP_KEY`] || '').includes('PRIVATE KEY')) out.push(`${prefix}_APP_KEY`);
  if (!/^[\w.-]+\/[\w.-]+$/.test(env[`${prefix}_REPO`] || '')) out.push(`${prefix}_REPO`);
  return out;
}

export const publishingStopped = (env) => /^(?:aus|off|0|false|nein|no)$/i.test(String(env.PUBLISH ?? '').trim());

/** The checked fields of `meta`. Kind, area and frequency only from the fixed lists. */
export function readMeta(raw, env = {}) {
  if (typeof raw !== 'string' || raw.length > MAX_META) fail(400, 'meta');
  let m;
  try {
    m = JSON.parse(raw);
  } catch (e) {
    fail(400, 'meta');
  }
  if (!m || typeof m !== 'object') fail(400, 'meta');
  if (!HEX64.test(m.secret ?? '')) fail(400, 'secret');
  if (!VERSION_RE.test(m.version ?? '') && !(env.CHECK === 'ein' && DEV_VERSION_RE.test(m.version ?? ''))) fail(400, 'version');
  if (!Object.hasOwn(KINDS, m.kind)) fail(400, 'kind');
  if (!Object.hasOwn(AREAS, m.area)) fail(400, 'area');
  if (m.often && !Object.hasOwn(OFTEN, m.often)) fail(400, 'often');
  const lang = m.lang === 'en' ? 'en' : 'de';
  const tooLong = (value, max) => typeof value !== 'string' || Array.from(value).length > max;
  for (const [key, max] of [['title', 100], ['text', 4000], ['name', 40], ['system', 120]]) {
    if (tooLong(m[key] ?? '', max)) fail(413, `${key} zu lang`);
  }
  let crash = null;
  if (m.kind === 'absturz') {
    crash = m.crash;
    if (!crash || tooLong(crash.message, 300) || !oneLine(crash.message, 300) || tooLong(crash.place ?? '', 200)) fail(400, 'crash');
  }
  if (!oneLine(m.title ?? '', 100) && !crash) fail(400, 'title');
  return {
    secret: m.secret,
    version: m.version,
    system: m.system ?? '',
    kind: m.kind,
    area: m.area,
    often: m.kind === 'fehler' ? m.often || '' : '',
    title: m.title ?? '',
    text: m.text ?? '',
    name: m.name ?? '',
    name_public: m.name_public === true,
    publish: m.publish === true,
    crash: crash ? { message: crash.message, place: crash.place ?? '' } : null,
    lang,
    base64: m.encoding === 'base64',
  };
}

export class ReportDesk {
  constructor(ctx, env) {
    this.storage = ctx.storage;
    this.env = env;
    this.busy = new Set();
    this.queues = new Map();
    this.repos = {};
    this.seen = new Map();
    this.uploads = 0;
    this.uploading = new Map();
  }

  /**
   * Runs `work` for a request with a form, at most `UPLOADS_AT_ONCE` large ones at a time and `UPLOADS_PER_SENDER`
   * of one sender. Refused before anything of the body is read, so that nothing is counted for the sender. Who holds
   * a place is known in memory only and forgotten with it.
   */
  async upload(request, work) {
    const length = request.headers.get('content-length');
    if (length !== null && Number(length) <= SMALL_UPLOAD) return work();
    const sender = network(request.headers.get('cf-connecting-ip'));
    const mine = this.uploading.get(sender) ?? 0;
    const full = this.uploads >= this.limit('UPLOADS_AT_ONCE', UPLOADS_AT_ONCE);
    if (full || mine >= this.limit('UPLOADS_PER_SENDER', UPLOADS_PER_SENDER)) {
      const headers = { 'content-type': 'text/plain; charset=utf-8', 'retry-after': String(RETRY_AFTER_SECONDS) };
      return new Response('voll', { status: 503, headers });
    }
    this.uploads += 1;
    this.uploading.set(sender, mine + 1);
    try {
      return await work();
    } finally {
      this.uploads -= 1;
      const left = this.uploading.get(sender) - 1;
      if (left) this.uploading.set(sender, left);
      else this.uploading.delete(sender);
    }
  }

  /** The form of a report or an answer, if it arrives in time. */
  form(request) {
    return readForm(request, MAX_BODY_BASE64, this.limit('UPLOAD_SECONDS', UPLOAD_SECONDS) * 1000);
  }

  /**
   * The key of a sender for today, or of what `net` makes of the address; the counts and the random value of an
   * earlier day are deleted.
   */
  senderKey(request, net = network) {
    return this.queued('sender', async () => {
      const today = day(this.now());
      let kept = await this.storage.get('s:day');
      if (kept?.day !== today) {
        await this.forgetSenders();
        kept = { day: today, salt: hex(crypto.getRandomValues(new Uint8Array(32))) };
        await this.storage.put('s:day', kept);
        await this.storage.setAlarm(dayEnd(today));
      }
      return hex(await sha256(`${kept.salt}|${net(request.headers.get('cf-connecting-ip'))}`));
    });
  }

  /** The key of the larger network of the sender, or null where there is none (IPv4). */
  async wideKey(request) {
    return wideNetwork(request.headers.get('cf-connecting-ip')) ? this.senderKey(request, wideNetwork) : null;
  }

  /** Everything about senders stands under `s:`. */
  async forgetSenders() {
    const keys = [...(await this.storage.list({ prefix: 's:' })).keys()];
    for (let i = 0; i < keys.length; i += 128) await this.storage.delete(keys.slice(i, i + 128));
  }

  /** At the end of the day, also when no new report came. */
  alarm() {
    return this.queued('sender', async () => {
      const kept = await this.storage.get('s:day');
      if (kept?.day === day(this.now())) await this.storage.setAlarm(dayEnd(kept.day));
      else await this.forgetSenders();
    });
  }

  /** Counts one for this sender and for their larger network, unless one of the two has reached its limit. */
  allow(sender, kind, max, wide, wideMax) {
    return this.queued('sender', async () => {
      const limits = [[`s:${kind}:${sender}`, max]];
      if (wide) limits.push([`s:${kind}:${wide}`, wideMax]);
      const counts = [];
      for (const [key, most] of limits) {
        const n = (await this.storage.get(key)) ?? 0;
        if (n >= most) return false;
        counts.push([key, n + 1]);
      }
      for (const [key, n] of counts) await this.storage.put(key, n);
      return true;
    });
  }

  /**
   * Books `calls` requests to GitHub for asking, within the hour of all and of this sender. With `sure` they are
   * booked without asking: they were made already.
   */
  spend(sender, calls, sure = false) {
    return this.queued('sender', async () => {
      const now = hour(this.now());
      const booked = async (key) => {
        const found = await this.storage.get(key);
        return found?.bucket === now ? found.n : 0;
      };
      const mine = `s:look:${sender}`;
      const [own, all] = [await booked(mine), await booked('n:status')];
      if (!sure && own + calls > this.limit('SENDER_STATUS_PER_HOUR', 200)) return false;
      if (!sure && all + calls > this.limit('STATUS_PER_HOUR', 2500)) return false;
      await this.storage.put(mine, { bucket: now, n: own + calls });
      await this.storage.put('n:status', { bucket: now, n: all + calls });
      return true;
    });
  }

  /**
   * Writes to a repository go one after the other: two at once move its branch under each other (409). The content
   * is read when it is its turn, so that waiting uploads hold no second copy of their pictures.
   */
  put(repo, path, read, message) {
    return this.queued(`files:${repo.repo}`, async () => repo.putFile(path, await read(), message));
  }

  now() {
    return Date.now();
  }

  repo(prefix) {
    this.repos[prefix] ??= new Repo({
      appId: this.env[`${prefix}_APP_ID`],
      key: this.env[`${prefix}_APP_KEY`],
      repo: this.env[`${prefix}_REPO`],
      permissions: PERMISSIONS[prefix],
    });
    return this.repos[prefix];
  }

  /** Extra labels of this receiver: the test receiver marks its reports, so they never mix with real ones. */
  ownLabels() {
    return this.env.EXTRA_LABEL ? [String(this.env.EXTRA_LABEL)] : [];
  }

  need(...prefixes) {
    const out = prefixes.flatMap((prefix) => missing(this.env, prefix));
    if (out.length) fail(503, `nicht eingerichtet: ${out.join(', ')}`);
  }

  limit(name, fallback) {
    const value = Number(this.env[name]);
    return Number.isInteger(value) && value >= 0 ? value : fallback;
  }

  /** Counts one up in the bucket, unless `max` is reached. */
  async take(name, bucket, max) {
    const key = `n:${name}`;
    const found = await this.storage.get(key);
    const n = found?.bucket === bucket ? found.n : 0;
    if (n >= max) return false;
    await this.storage.put(key, { bucket, n: n + 1 });
    return true;
  }

  /** Runs `work` alone for `key`; a second request meanwhile is told so. */
  async alone(key, work) {
    if (this.busy.has(key)) fail(409, 'läuft schon');
    this.busy.add(key);
    try {
      return await work();
    } finally {
      this.busy.delete(key);
    }
  }

  /** Runs `work` after all earlier work for `key`. */
  async queued(key, work) {
    const before = this.queues.get(key) ?? Promise.resolve();
    const run = before.catch(() => {}).then(work);
    this.queues.set(key, run);
    try {
      return await run;
    } finally {
      if (this.queues.get(key) === run) this.queues.delete(key);
    }
  }

  async fetch(request) {
    const path = new URL(request.url).pathname;
    try {
      if (path === '/v2/report') return await this.upload(request, () => this.report(request));
      if (path === '/v2/status') return await this.status(request);
      if (path === '/v2/reply') return await this.upload(request, () => this.reply(request));
      return plain(404, 'nicht hier');
    } catch (e) {
      if (e instanceof GitHubError) {
        console.log(`github ${e.step} ${e.status}`);
        return json(502, { error: 'github', step: e.step, private: e.private === true });
      }
      if (e && e.status) return plain(e.status, e.text);
      console.log(`error ${e?.name}`);
      return plain(500, 'Fehler beim Empfänger');
    }
  }

  // ------------------------------------------------------------ the private side

  /** The record of a report, new ones counted against the cap of the private repository. */
  async record(number, hash) {
    const found = await this.storage.get(`r:${number}`);
    if (found) {
      if (hash && found.h && !same(found.h, hash)) fail(403, 'Nummer vergeben');
      return found;
    }
    const now = this.now();
    if (!(await this.take('intern', day(now), this.limit('INTERN_PER_DAY', 200)))) fail(429, 'zu viele Berichte, bitte später');
    const rec = { h: hash, at: new Date(now - 60000).toISOString(), month: day(now).slice(0, 7), files: {}, replies: {} };
    await this.save(number, rec);
    return rec;
  }

  save(number, rec) {
    return this.storage.put(`r:${number}`, rec);
  }

  folder(number, rec) {
    return `berichte/${rec.month}/${number}`;
  }

  /** A file as GitHub takes it: Base64 the program sent, or the bytes; text redacted once more. */
  async content(file) {
    if (file.encoded) return file.blob.text();
    const bytes = new Uint8Array(await file.blob.arrayBuffer());
    if (file.type !== 'text/plain') return bytes;
    return new TextEncoder().encode(redact(clean(new TextDecoder().decode(bytes))));
  }

  async storeFiles(number, rec, files) {
    const repo = this.repo('INTERN');
    for (const file of files) {
      if (rec.files[file.name] || Object.keys(rec.files).length >= FILES_PER_REPORT) continue;
      await this.put(repo, `${this.folder(number, rec)}/${file.name}`, () => this.content(file), `Bericht ${number}`);
      rec.files[file.name] = true;
      await this.save(number, rec);
    }
  }

  /** Creates the issue `field` of the record once. An intent without a number means: look for it first. */
  async ensureIssue(repo, number, rec, field, make) {
    if (rec[field]) return rec[field];
    const intent = `${field}Intent`;
    if (rec[intent]) {
      const found = await repo.findIssue(marker(number), rec.at);
      if (found) rec[field] = found.number;
    }
    if (!rec[field]) {
      rec[intent] = true;
      await this.save(number, rec);
      const { title, body, tags } = make();
      rec[field] = (await repo.createIssue(title, body, tags)).number;
    }
    await this.save(number, rec);
    return rec[field];
  }

  internBody(number, rec, lines) {
    const repo = this.env.INTERN_REPO;
    const links = (rec.expected ?? []).map((name) =>
      rec.files[name]
        ? `- [${name}](https://github.com/${repo}/blob/main/${this.folder(number, rec)}/${encodeURIComponent(name)})`
        : `- ${name} (nicht angekommen)`);
    const talk = rec.open
      ? `Öffentlich: https://github.com/${this.env.OPEN_REPO}/issues/${rec.open}\nAntworte dort. **Von hier sieht der Melder nichts.**`
      : 'Nicht veröffentlicht. **Der Melder sieht in VerseKit nur deine Kommentare, deren erste Zeile mit „An den Melder:“ beginnt.** Alles andere sind interne Notizen.';
    return `${talk}\n\n${fenced(lines)}\n\nDateien:\n${links.join('\n')}\n\n${marker(number)}`;
  }

  internLines(meta, number) {
    const name = redact(oneLine(meta.name, 40)) || '(ohne Namen)';
    return `Von       ${name}\nWunsch    ${meta.publish ? 'öffentlich' : 'nur privat'}\n\n${redact(publicTitle(meta))}\n\n${publicLines({ ...meta, name_public: false }, number)}`;
  }

  /**
   * The report first, then its issue, then the rest: if the computing time runs out over large pictures, the report
   * is there and the issue names what did not arrive.
   */
  async storePrivate(number, rec, files, title, lines, tags) {
    try {
      rec.expected = [...new Set([...(rec.expected ?? []), ...files.map((f) => f.name)])].slice(0, FILES_PER_REPORT);
      await this.storeFiles(number, rec, files.slice(0, 1));
      await this.ensureIssue(this.repo('INTERN'), number, rec, 'intern', () => {
        rec.listed = Object.keys(rec.files).length;
        return { title: inertTitle(`${number} · ${title}`), body: this.internBody(number, rec, lines), tags };
      });
      await this.storeFiles(number, rec, files.slice(1));
      if (rec.listed !== Object.keys(rec.files).length) {
        await this.repo('INTERN').editIssue(rec.intern, { body: this.internBody(number, rec, lines) }).catch((e) => {
          if (!isGone(e)) throw e;
        });
        rec.listed = Object.keys(rec.files).length;
        await this.save(number, rec);
      }
    } catch (e) {
      if (e instanceof GitHubError) e.private = false;
      throw e;
    }
  }

  // ------------------------------------------------------------ new reports

  async report(request) {
    const form = await this.form(request);
    const meta = readMeta(form.get('meta'), this.env);
    const files = await readFiles(form, { base64: meta.base64 });
    await checkReportFile(files);
    this.need('INTERN');
    if (meta.publish) this.need('OPEN');
    const number = await numberOfSecret(meta.secret);
    const hash = await secretHash(meta.secret);
    const sender = await this.senderKey(request);
    const wide = await this.wideKey(request);
    return this.alone(number, async () => {
      if (!(await this.storage.get(`r:${number}`))) {
        const [mine, ours] = [this.limit('SENDER_PER_DAY', 10), this.limit('SENDER_NET_PER_DAY', 30)];
        if (!(await this.allow(sender, 'report', mine, wide, ours))) fail(429, 'zu viele Berichte von hier, bitte morgen');
      }
      const rec = await this.record(number, hash);
      // A finished report is answered from memory: nothing is read or written again.
      if (rec.answer && (!meta.publish || rec.open)) return json(200, rec.answer);
      const today = day(this.now());
      rec.tries = rec.triesDay === today ? rec.tries + 1 : 1;
      rec.triesDay = today;
      if (rec.tries > TRIES_PER_REPORT) fail(429, 'zu viele Versuche für diese Meldung, bitte morgen');
      await this.save(number, rec);
      const done = async (answer) => {
        rec.answer = answer;
        await this.save(number, rec);
        return json(200, answer);
      };
      const tags = [KINDS[meta.kind][0], ...versionLabels(meta.version), ...this.ownLabels()];
      await this.storePrivate(number, rec, files, publicTitle(meta), this.internLines(meta, number), tags);
      const answer = { number, published: false, url: null, reason: null, duplicate: rec.duplicate === true };
      if (!meta.publish && !rec.open) return done(answer);
      try {
        if (!rec.open) {
          answer.reason = await this.mayPublish(number, rec);
          if (answer.reason) return done(answer);
          await this.publish(meta, number, rec);
        }
      } catch (e) {
        if (e instanceof GitHubError) e.private = true;
        throw e;
      }
      answer.published = true;
      answer.duplicate = rec.duplicate === true;
      answer.url = `https://github.com/${this.env.OPEN_REPO}/issues/${rec.open}`;
      try {
        await this.repo('INTERN').editIssue(rec.intern, { body: this.internBody(number, rec, this.internLines(meta, number)) });
      } catch (e) {
        if (!(e instanceof GitHubError)) throw e;
      }
      return done(answer);
    });
  }

  /** Why publishing is not possible now, or null. A slot once taken stays with the report. */
  async mayPublish(number, rec) {
    if (publishingStopped(this.env)) return 'aus';
    if (rec.slot) return null;
    const now = this.now();
    if (!(await this.take('open-hour', hour(now), this.limit('OPEN_PER_HOUR', 10)))) return 'limit';
    if (!(await this.take('open-day', day(now), this.limit('OPEN_PER_DAY', 40)))) return 'limit';
    rec.slot = true;
    await this.save(number, rec);
    return null;
  }

  async publish(meta, number, rec) {
    const repo = this.repo('OPEN');
    const create = () => ({ title: issueTitle(meta), body: publicBody(meta, number), tags: [...labels(meta), ...this.ownLabels()] });
    if (meta.kind !== 'absturz') {
      await this.ensureIssue(repo, number, rec, 'open', create);
      return;
    }
    // The same crash at the same place: counted at the first issue. Addresses and counts differ from run to run.
    const sign = hex(await sha256(`${meta.crash.message}\n${meta.crash.place}`.toLowerCase().replace(/0x[0-9a-f]+|\d+/g, '#')));
    await this.queued(sign, async () => {
      const known = await this.storage.get(`c:${sign}`);
      if (!known || known.first === number) {
        await this.ensureIssue(repo, number, rec, 'open', create);
        await this.storage.put(`c:${sign}`, { issue: rec.open, first: number, members: [number] });
        return;
      }
      const issue = await repo.issue(known.issue).catch((e) => {
        if (isGone(e)) return null;
        throw e;
      });
      if (!issue) {
        // The issue of this crash was deleted: this report starts a new one.
        await this.ensureIssue(repo, number, rec, 'open', create);
        await this.storage.put(`c:${sign}`, { issue: rec.open, first: number, members: [number] });
        return;
      }
      const mark = marker(number);
      const found = rec.commentIntent && (await repo.comments(known.issue, rec.at)).find((c) => repo.wrote(c) && endsWithMark(c.body, mark));
      if (!found) {
        rec.commentIntent = true;
        await this.save(number, rec);
        await repo.comment(known.issue, `${fenced(publicLines(meta, number))}\n\n${mark}`);
      }
      if (!known.members.includes(number)) known.members.push(number);
      await this.storage.put(`c:${sign}`, known);
      const word = meta.lang === 'en' ? 'Reported' : 'Gemeldet';
      const change = { body: String(issue.body ?? '').replace(COUNT_LINE, (line) => `${line.split(':')[0] || word}: ${known.members.length}×`) };
      if (issue.state === 'closed') change.state = 'open';
      await repo.editIssue(known.issue, change);
      rec.open = known.issue;
      rec.duplicate = true;
      await this.save(number, rec);
    });
  }

  // ------------------------------------------------------------ the conversation

  async known(number, secret) {
    if (!NUMBER_RE.test(number ?? '') || !HEX64.test(secret ?? '')) return null;
    const rec = await this.storage.get(`r:${number}`);
    return rec?.h && same(rec.h, await secretHash(secret)) ? rec : null;
  }

  /** The side the conversation of a report is on: its public issue, else the private one. */
  side(rec) {
    return rec.open ? { repo: this.repo('OPEN'), issue: rec.open, open: true } : { repo: this.repo('INTERN'), issue: rec.intern, open: false };
  }

  /** The developer's comments and the sender's own. Everything else only as a count. */
  talk(repo, number, comments, open) {
    const messages = [];
    let others = 0;
    const owner = String(this.env.OWNER || '').toLowerCase();
    for (const c of comments) {
      const body = String(c.body ?? '');
      // Only a mark on the last line counts: further up it is text somebody quoted or typed.
      const last = body.trimEnd().split('\n').at(-1).trim();
      const own = repo.wrote(c) && (last === marker(number) || (last.startsWith(`<!-- vk-reply:${number}:`) && last.endsWith(' -->')));
      // A login is one person, also when they wrote through an app of their own.
      const developer = owner && String(c.user?.login ?? '').toLowerCase() === owner;
      if (own) {
        const quoted = /^(`{3,})text\n([\s\S]*?)\n\1$/m.exec(body);
        messages.push({ from: 'you', at: c.created_at, text: quoted ? quoted[2] : '' });
      } else if (developer && (open || TO_SENDER.test(body))) {
        messages.push({ from: 'dev', at: c.created_at, text: block(open ? body : body.replace(TO_SENDER, ''), 8000) });
      } else if (open) {
        // Comments of others are only counted. On the private issue nothing else exists for the sender.
        others += 1;
      }
    }
    return { messages, others };
  }

  async status(request) {
    if (baseType(request.headers.get('content-type')) !== 'application/json') fail(415, 'JSON erwartet');
    const { body, over } = limited(request, MAX_META);
    let asked;
    try {
      asked = (await body.json()).reports;
    } catch (e) {
      fail(over() ? 413 : 400, over() ? 'zu gross' : 'unlesbar');
    }
    if (!Array.isArray(asked) || asked.length > STATUS_MAX) fail(400, 'reports');
    this.need('INTERN');
    const sender = await this.senderKey(request);
    const reports = [];
    const numbers = new Set();
    let held = 0;
    let broken = null;
    for (const { number, secret } of asked.map((a) => a ?? {})) {
      // Each report once, however often it stands in the request.
      if (numbers.has(number)) continue;
      numbers.add(number);
      const rec = await this.known(number, secret);
      if (!rec?.intern) {
        reports.push({ number: String(number ?? '').slice(0, 13), known: false });
        continue;
      }
      if (rec.open) this.need('OPEN');
      const { repo, issue: at, open } = this.side(rec);
      // One report that GitHub does not answer for does not take the others with it.
      const found = await this.look(repo, at, sender).catch((e) => {
        if (!(e instanceof GitHubError)) throw e;
        broken = e;
        return null;
      });
      if (!found) {
        held += 1;
        reports.push({ number, known: false });
        continue;
      }
      if (found.gone) {
        reports.push({ number, known: true, gone: true, public: open, state: 'closed', locked: true, working: false, url: null, messages: [], others: 0 });
        continue;
      }
      const { issue, comments } = found;
      reports.push({
        number,
        known: true,
        public: open,
        state: issue.state === 'closed' ? 'closed' : 'open',
        locked: issue.locked === true,
        working: (issue.labels ?? []).some((label) => String(label.name ?? label).toLowerCase() === WORKING),
        url: open ? `https://github.com/${this.env.OPEN_REPO}/issues/${at}` : null,
        ...this.talk(repo, number, comments, open),
      });
    }
    if (held && !reports.some((r) => r.known)) {
      if (broken) throw broken;
      fail(429, 'zu viele Abfragen, bitte später');
    }
    return json(200, { reports });
  }

  /**
   * Issue and comments, read at most once in `STATUS_CACHE_SECONDS`. The requests to GitHub are counted: all
   * together stay well under its 5000 an hour, so that new reports find room, and one sender cannot use up the
   * asking of all. `null`: not now.
   */
  async look(repo, at, sender) {
    const key = `${repo.repo}#${at}`;
    const now = this.now();
    const kept = this.seen.get(key);
    if (kept && now < kept.until) return kept.found;
    // The issue and the first page of its comments.
    if (!(await this.spend(sender, 2))) return null;
    let found;
    try {
      found = { issue: await repo.issue(at), comments: await repo.comments(at) };
      const more = Math.min(Math.floor(found.comments.length / 100), 2);
      if (more) await this.spend(sender, more, true);
    } catch (e) {
      if (!isGone(e) || !['read issue', 'comments'].includes(e.step)) throw e;
      // 404 also means that the app has no access for the moment: only a repository that answers says "deleted".
      if (e.status === 404) {
        await this.spend(sender, 1, true);
        await repo.reachable();
      }
      found = { gone: true };
    }
    if (this.seen.size >= 500) this.seen.clear();
    this.seen.set(key, { found, until: now + this.limit('STATUS_CACHE_SECONDS', 60) * 1000 });
    return found;
  }

  async reply(request) {
    const form = await this.form(request);
    const raw = form.get('meta');
    if (typeof raw !== 'string' || raw.length > MAX_META) fail(400, 'meta');
    let meta;
    try {
      meta = JSON.parse(raw);
    } catch (e) {
      fail(400, 'meta');
    }
    const id = meta?.id ?? '';
    if (!HEX32.test(id)) fail(400, 'id');
    if (typeof meta.text !== 'string' || Array.from(meta.text).length > 4000) fail(413, 'text zu lang');
    const files = await readFiles(form, { onlyImages: true, base64: meta.encoding === 'base64' });
    // A picture without words says so in one fixed line; the picture itself stays private.
    const only = files.length ? (meta.lang === 'en' ? 'Picture sent privately.' : 'Bild privat mitgeschickt.') : '';
    const text = wrap(redact(block(meta.text, 4000))) || only;
    if (!text) fail(400, 'text');
    this.need('INTERN');
    const number = meta.number;
    const rec = await this.known(number, meta.secret);
    if (!rec?.intern) fail(404, 'unbekannt');
    const sender = await this.senderKey(request);
    const wide = await this.wideKey(request);
    return this.alone(number, async () => {
      const current = await this.known(number, meta.secret);
      if (current.open) {
        this.need('OPEN');
        if (publishingStopped(this.env)) fail(503, 'aus');
      }
      return this.answerIssue(number, current, id, text, files, meta.lang === 'en', { sender, wide });
    });
  }

  async answerIssue(number, rec, id, text, files, english, { sender, wide }) {
    const state = rec.replies[id];
    if (state?.done) return json(200, { ok: true });
    const { repo, issue: at } = this.side(rec);
    const issue = await repo.issue(at).catch(async (e) => {
      if (!isGone(e)) throw e;
      if (e.status === 404) await repo.reachable();
      return fail(410, 'gelöscht');
    });
    if (issue.locked) fail(423, 'gesperrt');
    if (!state) {
      const today = day(this.now());
      const count = rec.replyDay === today ? rec.replyCount : 0;
      if (count >= this.limit('REPLY_PER_REPORT', 10)) fail(429, 'zu viele Antworten, bitte später');
      const [mine, ours] = [this.limit('SENDER_REPLY_PER_DAY', 20), this.limit('SENDER_NET_REPLY_PER_DAY', 40)];
      if (!(await this.allow(sender, 'reply', mine, wide, ours))) fail(429, 'zu viele Antworten von hier, bitte morgen');
      if (!(await this.take('reply', today, this.limit('REPLY_PER_DAY', 60)))) fail(429, 'zu viele Antworten, bitte später');
      rec.replyDay = today;
      rec.replyCount = count + 1;
      rec.replies[id] = {};
      await this.save(number, rec);
    }
    const mine = rec.replies[id];
    const intern = this.repo('INTERN');
    if (files.length && !mine.files) {
      const links = [];
      for (const file of files) {
        const path = `${this.folder(number, rec)}/antwort-${id.slice(0, 8)}-${file.name}`;
        await this.put(intern, path, () => this.content(file), `Antwort ${number}`);
        links.push(`https://github.com/${this.env.INTERN_REPO}/blob/main/${path}`);
      }
      // The private issue may be deleted while the public one lives: the answer goes on, the pictures are stored.
      await intern.comment(rec.intern, `Bilder zur Antwort:\n${links.join('\n')}`).catch((e) => {
        if (!isGone(e)) throw e;
      });
      mine.files = true;
      await this.save(number, rec);
    }
    const mark = replyMarker(number, id);
    const found = mine.intent && (await repo.comments(at, rec.at)).find((c) => repo.wrote(c) && endsWithMark(c.body, mark));
    if (!found) {
      mine.intent = true;
      await this.save(number, rec);
      await repo.comment(at, `${english ? '**Answer from VerseKit**' : '**Antwort aus VerseKit**'}\n\n${fenced(text)}\n\n${mark}`);
    }
    mine.done = true;
    await this.save(number, rec);
    // Public and private alike: the program promises that an answer opens a finished report again.
    if (issue.state === 'closed') await repo.editIssue(at, { state: 'open' });
    // The sender asks right after: the answer must be there.
    this.seen.delete(`${repo.repo}#${at}`);
    return json(200, { ok: true });
  }
}
