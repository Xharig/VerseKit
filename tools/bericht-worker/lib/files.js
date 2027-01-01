// SPDX-License-Identifier: GPL-3.0-only
//
// The files of a request: types checked by content, names given by the relay.

export const MAX_BYTES = 8 * 1024 * 1024;
// From 5.15 on the program sends pictures and archives already in Base64, so nothing is encoded here: the request
// may then be a third longer, the files themselves not.
export const MAX_BODY_BASE64 = Math.ceil(MAX_BYTES / 3) * 4 + 64 * 1024;
export const MAX_FILES = 10;
/** The longest report text; the program cuts its report below this (`REPORT_MAX` in report_send.rs). */
export const MAX_TEXT = 256 * 1024;
export const MAX_IMAGES = 4; // as IMAGE_LIMIT in crates/versekit-core/src/report_send.rs

const REPORT_NAME_RE = /^bericht-\d{4}-\d{2}-\d{2}-\d{4}\.txt$/;
// Old programs write "Verse-Kit", from v5 on "VerseKit".
const REPORT_START_RE = /^(?:Verse-Kit|VerseKit) /;
const ALLOWED_TYPES = ['text/plain', 'image/png', 'image/jpeg', 'application/zip'];
const MAGIC = {
  'image/png': [[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]],
  'image/jpeg': [[0xff, 0xd8, 0xff]],
  'application/zip': [[0x50, 0x4b, 0x03, 0x04], [0x50, 0x4b, 0x05, 0x06]],
};
const IMAGE_ENDING = { 'image/png': 'png', 'image/jpeg': 'jpg' };

export const fail = (status, text) => { throw { status, text }; };

export const baseType = (type) => (type || '').split(';')[0].trim().toLowerCase();

async function startsWithAny(file, signatures, base64) {
  let head;
  if (base64) {
    try {
      head = Uint8Array.from(atob(await file.slice(0, 16).text()), (c) => c.charCodeAt(0));
    } catch (e) {
      return false;
    }
  } else {
    head = new Uint8Array(await file.slice(0, 8).arrayBuffer());
  }
  return signatures.some((sig) => sig.every((byte, i) => head[i] === byte));
}

/**
 * `stream` for at most `ms`: then it ends with an error and the source is cancelled. `onLate` is told.
 */
function inTime(stream, ms, onLate) {
  const reader = stream.getReader();
  let timer;
  // Set when the time is up or nobody reads any more: what a waiting read still brings is dropped.
  let ended = false;
  const end = () => {
    ended = true;
    clearTimeout(timer);
  };
  // The timer ends the stream by itself. A promise raced against every read would keep all pieces in memory.
  return new ReadableStream({
    start(controller) {
      timer = setTimeout(() => {
        end();
        onLate();
        const error = new Error('zu langsam');
        controller.error(error);
        reader.cancel(error).catch(() => {});
      }, ms);
    },
    async pull(controller) {
      try {
        const { done, value } = await reader.read();
        if (ended) return;
        if (!done) return controller.enqueue(value);
        end();
        controller.close();
      } catch (e) {
        if (ended) return;
        end();
        controller.error(e);
      }
    },
    cancel(reason) {
      end();
      return reader.cancel(reason);
    },
  });
}

/**
 * The body of `request` as a response to read from, which stops after `max` bytes: the announced length may be
 * missing or wrong, so the bytes are counted as they come. With `ms` it stops after that time too. `over()` and
 * `late()` say whether that happened.
 */
export function limited(request, max, ms = 0) {
  if (Number(request.headers.get('content-length') || '0') > max) fail(413, 'zu gross');
  let read = 0;
  let over = false;
  const counter = new TransformStream({
    transform(chunk, controller) {
      read += chunk.byteLength;
      if (read > max) {
        over = true;
        controller.error(new Error('zu gross'));
      } else {
        controller.enqueue(chunk);
      }
    },
  });
  let late = false;
  const source = request.body && ms ? inTime(request.body, ms, () => (late = true)) : request.body;
  const body = source ? source.pipeThrough(counter) : null;
  const headers = { 'content-type': request.headers.get('content-type') || '' };
  return { body: new Response(body, { headers }), over: () => over, late: () => late };
}

/** The form of a multipart request within the size limit and, with `ms`, within that time. */
export async function readForm(request, max = MAX_BYTES, ms = 0) {
  if (!baseType(request.headers.get('content-type')).startsWith('multipart/form-data')) fail(415, 'multipart erwartet');
  const { body, over, late } = limited(request, max, ms);
  try {
    return await body.formData();
  } catch (e) {
    if (late()) return fail(408, 'zu langsam');
    return fail(over() ? 413 : 400, over() ? 'zu gross' : 'unlesbar');
  }
}

/** Whether all of it is Base64, not only its start. */
const isBase64 = (text) => text.length % 4 === 0 && /^[A-Za-z0-9+/]*={0,2}$/.test(text);

/**
 * `files[0…]` of the form, each with a name the relay chose. Images only with `onlyImages`. With `base64` everything
 * but text is Base64 already (`encoded`); a size then counts what it stands for.
 */
export async function readFiles(form, { onlyImages = false, base64 = false } = {}) {
  const files = [];
  let total = 0;
  let images = 0;
  for (let i = 0; i < MAX_FILES + 1; i++) {
    const f = form.get(`files[${i}]`);
    if (f === null) break;
    if (i >= MAX_FILES || typeof f === 'string') fail(400, 'Dateien');
    const type = baseType(f.type);
    if (!ALLOWED_TYPES.includes(type) || (onlyImages && !IMAGE_ENDING[type])) fail(415, 'Dateityp');
    const encoded = base64 && type !== 'text/plain';
    total += encoded ? Math.floor((f.size * 3) / 4) - 2 : f.size;
    if (total > MAX_BYTES) fail(413, 'zu gross');
    if (MAGIC[type] && !(await startsWithAny(f, MAGIC[type], encoded))) fail(415, 'Dateiinhalt');
    if (encoded && !isBase64(await f.text())) fail(415, 'Dateiinhalt');
    if (IMAGE_ENDING[type]) {
      images += 1;
      if (images > MAX_IMAGES) fail(400, 'zu viele Bilder');
      files.push({ name: `bild-${images}.${IMAGE_ENDING[type]}`, type, blob: f, encoded });
    } else if (type === 'application/zip') {
      // A name of the relay's own: the sender's name must not stand in what the relay keeps.
      if (files.some((other) => other.type === type)) fail(400, 'Dateien');
      files.push({ name: 'scan-bilder.zip', type, blob: f, encoded });
    } else {
      // One text only, the report itself, and short enough to be redacted in no time.
      if (i !== 0) fail(400, 'Dateien');
      if (f.size > MAX_TEXT) fail(413, 'zu gross');
      files.push({ name: 'bericht.txt', sent: f.name, type, blob: f });
    }
  }
  return files;
}

/** The first file is the report itself: name and start must fit. */
export async function checkReportFile(files) {
  const report = files[0];
  if (!report || report.type !== 'text/plain' || !REPORT_NAME_RE.test(report.sent)) fail(400, 'Berichtsdatei');
  const start = await report.blob.slice(0, 2048).text();
  if (!REPORT_START_RE.test(start)) fail(400, 'Berichtsinhalt');
  return start;
}
