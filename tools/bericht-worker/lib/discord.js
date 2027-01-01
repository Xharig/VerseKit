// SPDX-License-Identifier: GPL-3.0-only
//
// `/bericht`, the way of VerseKit 5.14 and older: forwarded to the Discord channel as before, with the same answers.
// Those senders agreed to the private way only, so nothing of this ever reaches GitHub. It stays until everybody is
// on 5.15 or newer. The webhook address is a secret of the worker (`DISCORD_WEBHOOK`) and is never in an answer.
//
// Only what looks like a VerseKit report is taken, mentions are switched off, and the message is built here: from the
// sender come only the checked version number and the files, no free text.

import { limited } from './files.js';

const MAX_BYTES = 8 * 1024 * 1024;
const MAX_FILES = 10; // Discord: at most ten files per message
const HEAD_RE = /^\*\*Fehlerbericht\*\* · (\d{1,3}\.\d{1,3}\.\d{1,3}(?:-rc\d{1,4})?)$/;
const REPORT_NAME_RE = /^bericht-\d{4}-\d{2}-\d{2}-\d{4}\.txt$/;
// Old programs write "Verse-Kit", from v5 on "VerseKit".
const REPORT_START_RE = /^(?:Verse-Kit|VerseKit) /;
const ERROR_CARD = { title: 'Fehlerbericht', color: 0x9ce430 }; // neon of the corporate design
const WISH_CARD = { title: 'Wunsch oder Verbesserung', color: 0x3b9eff };
// The line of the report head that names a wish, in the words of the program (`b_art`, `b_art_wunsch`).
const WISH_RE = /^(?:Art|Type) {2,}(?:Wunsch oder Verbesserung|Wish or improvement)\r?$/m;
const REPORT_HEAD_BYTES = 2048;
const ALLOWED_TYPES = ['text/plain', 'image/png', 'image/jpeg', 'application/zip'];
const WEBHOOK_RE = /^https:\/\/(?:ptb\.|canary\.)?discord(?:app)?\.com\/api\/webhooks\/\d+\/[\w-]+$/;
const MAX_IMAGES = 4;
const MAGIC = {
  'image/png': [[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]],
  'image/jpeg': [[0xff, 0xd8, 0xff]],
  'application/zip': [[0x50, 0x4b, 0x03, 0x04], [0x50, 0x4b, 0x05, 0x06]],
};
const IMAGE_ENDING = { 'image/png': 'png', 'image/jpeg': 'jpg' };
// The scan archive carries the name of the sender: letters, digits, `-_. `, at most 40 characters.
const ZIP_NAME_RE = /^scan-bilder(?:-[\p{L}\p{N}_. -]{1,40})?\.zip$/u;

const answer = (status, text) => new Response(text, { status, headers: { 'content-type': 'text/plain; charset=utf-8' } });

const baseType = (type) => (type || '').split(';')[0].trim().toLowerCase();

async function startsWithAny(file, signatures) {
  const head = new Uint8Array(await file.slice(0, 8).arrayBuffer());
  return signatures.some((sig) => sig.every((byte, i) => head[i] === byte));
}

/** Gives back `{ version, wish, files }` or throws `{ status, text }`. */
async function check(request) {
  if (!baseType(request.headers.get('content-type')).startsWith('multipart/form-data')) {
    throw { status: 415, text: 'multipart erwartet' };
  }
  const { body, over } = limited(request, MAX_BYTES);
  let form;
  try {
    form = await body.formData();
  } catch (e) {
    throw over() ? { status: 413, text: 'zu gross' } : { status: 400, text: 'unlesbar' };
  }
  const m = HEAD_RE.exec(String(form.get('content') || ''));
  if (!m) throw { status: 400, text: 'kein VerseKit-Bericht' };

  const files = [];
  let total = 0;
  let images = 0;
  for (let i = 0; i < MAX_FILES + 1; i++) {
    const f = form.get(`files[${i}]`);
    if (f === null) break;
    if (i >= MAX_FILES || typeof f === 'string') throw { status: 400, text: 'Dateien' };
    const type = baseType(f.type);
    if (!ALLOWED_TYPES.includes(type)) throw { status: 415, text: 'Dateityp' };
    total += f.size;
    if (total > MAX_BYTES) throw { status: 413, text: 'zu gross' };
    if (MAGIC[type] && !(await startsWithAny(f, MAGIC[type]))) throw { status: 415, text: 'Dateiinhalt' };
    // Names show in Discord, so they are chosen here: only the report and a fitting scan archive keep theirs.
    if (IMAGE_ENDING[type]) {
      images += 1;
      if (images > MAX_IMAGES) throw { status: 400, text: 'zu viele Bilder' };
      files.push(new File([f], `bild-${images}.${IMAGE_ENDING[type]}`, { type }));
    } else if (i > 0 && type === 'application/zip' && !ZIP_NAME_RE.test(f.name)) {
      files.push(new File([f], 'scan-bilder.zip', { type }));
    } else if (i > 0 && type === 'text/plain') {
      files.push(new File([f], `anhang-${i}.txt`, { type }));
    } else {
      files.push(f);
    }
  }
  // The first file is the report itself: name and start must fit.
  const report = files[0];
  if (!report || !REPORT_NAME_RE.test(report.name)) throw { status: 400, text: 'Berichtsdatei' };
  const start = await report.slice(0, REPORT_HEAD_BYTES).text();
  if (!REPORT_START_RE.test(start)) throw { status: 400, text: 'Berichtsinhalt' };
  // Only the head counts: below the first section the player writes freely.
  const wish = WISH_RE.test(start.split(/^## /m)[0]);
  return { version: m[1], wish, files };
}

export async function forwardToDiscord(request, env) {
  if (request.method !== 'POST') return answer(405, 'nur POST');
  // Not only "set" but "looks like a webhook": a stray control character must not crash the worker.
  if (!WEBHOOK_RE.test(env.DISCORD_WEBHOOK || '')) {
    // The test receiver has no channel on purpose and says so, instead of swallowing the report.
    if (env.CHECK === 'ein') return answer(503, 'Test-Empfänger: Berichte alter Fassungen nimmt er nicht an.');
    return answer(503, 'nicht eingerichtet');
  }
  // Without the brake nothing is taken. The address is only its key, it is stored nowhere.
  if (!env.LIMIT) return answer(503, 'nicht eingerichtet');
  const { success } = await env.LIMIT.limit({ key: request.headers.get('cf-connecting-ip') || 'unbekannt' });
  if (!success) return answer(429, 'zu viele Berichte, bitte später');

  let checked;
  try {
    checked = await check(request);
  } catch (e) {
    if (e && e.status) return answer(e.status, e.text);
    return answer(400, 'unlesbar');
  }

  const out = new FormData();
  out.append('payload_json', JSON.stringify({
    embeds: [{
      ...(checked.wish ? WISH_CARD : ERROR_CARD),
      fields: [{ name: 'Version', value: checked.version, inline: true }],
      footer: { text: 'VerseKit' },
    }],
    // No mention may ping anybody, not even one smuggled into a file name.
    allowed_mentions: { parse: [] },
  }));
  checked.files.forEach((f, i) => out.append(`files[${i}]`, f, f.name));

  const sent = await fetch(env.DISCORD_WEBHOOK, { method: 'POST', body: out });
  // 204 means no content: a body, even an empty text, would make the worker fail itself.
  if (sent.ok) return new Response(null, { status: 204 });
  return answer(502, 'Discord nahm nicht an');
}
