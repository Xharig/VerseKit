// SPDX-License-Identifier: GPL-3.0-only
//
// Everything that turns text of a sender into text that may stand on GitHub:
// cleaning, a second redaction, and a form in which GitHub interprets nothing.

/// Control characters but newline and tab, and the characters that change the reading direction, hide text or are
/// not seen: every format character (the list is the one of `unseen` in report_public.rs) and the empty fillers.
const UNSEEN = /[\u0000-\u0008\u000B-\u001F\u007F-\u009F\u00AD\u0600-\u0605\u061C\u06DD\u070F\u0890\u0891\u08E2\u115F\u1160\u180E\u200B-\u200F\u2028\u2029\u202A-\u202E\u2060-\u2064\u2066-\u206F\u3164\uFEFF\uFFA0\uFFF9-\uFFFB\u{110BD}\u{110CD}\u{13430}-\u{1343F}\u{1BCA0}-\u{1BCA3}\u{1D173}-\u{1D17A}\u{E0000}-\u{E007F}]/gu;

/** The text without control, direction and invisible characters. */
export function clean(value) {
  const plain = String(value ?? '').replace(/\r\n?/g, '\n').replace(/\t/g, '  ').replace(UNSEEN, '');
  // Nobody but the relay writes its marks: one typed by a sender is cut apart.
  return plain.replace(/<!--(?=[ \n]{0,20}vk)/gi, '<! --');
}

/** Cleaned, in one line, cut to `max` characters. */
export function oneLine(value, max) {
  return Array.from(clean(value).replace(/\s+/g, ' ').trim()).slice(0, max).join('');
}

/** Cleaned, several lines, cut to `max` characters. */
export function block(value, max) {
  return Array.from(clean(value).trim()).slice(0, max).join('').trimEnd();
}

// ⚠ Every repetition has an upper end: a pattern that may run to the end of the text from every place takes a time
// that grows with the square of its length, and a sender chooses the length.
const PATTERNS = [
  [/-----BEGIN [A-Z ]{0,40}PRIVATE KEY-----[\s\S]{0,8000}?(?:-----END [A-Z ]{0,40}PRIVATE KEY-----|$)/g, '<geheim>'],
  [/https:\/\/[\w.-]{0,60}discord(?:app)?\.com\/api\/webhooks\/\S{1,300}/gi, '<meldeadresse>'],
  [/\bgh[pousr]_[A-Za-z0-9]{16,255}/g, '<geheim>'],
  [/\bgithub_pat_[A-Za-z0-9_]{20,255}/g, '<geheim>'],
  [/\beyJ[A-Za-z0-9_-]{4,2000}\.[A-Za-z0-9_-]{4,4000}\.[A-Za-z0-9_-]{0,2000}/g, '<geheim>'],
  [/\bkv_[A-Za-z0-9_-]{16,255}/g, '<geheim>'],
  [/((?:Authorization|X-VerseKit-Token|DPoP|DPoP-Nonce|Idempotency-Key)["']?\s{0,20}[:=]\s{0,20}["']?)(?:(?:DPoP|Bearer|Basic|token)\s{1,20})?[^\s,;]{1,4000}/gi, '$1<geheim>'],
  // A sign-in value without its header: only a long one with a digit is one.
  [/\b((?:Bearer|Basic|token)[ \t]{1,20})([A-Za-z0-9+/_.~=-]{16,4000})/gi, (all, word, value) => (/\d/.test(value) ? `${word}<geheim>` : all)],
  [/(telemetry\.?passphrase)[^\n]{0,300}?\S(?=[ \t]{0,100}(?:\n|$))/gi, '$1 <geheim>'],
  [/([?&](?:token|key|api[_-]?key|secret|auth|password|passwd|pw|access[_-]?token|refresh[_-]?token|client[_-]?secret|signature|sig|device[_-]?code|handoff)=)[^&\s]{1,4000}/gi, '$1<geheim>'],
  [/(\b(?:refresh_token|access_token|device_code|client_secret)=)[^&\s]{1,4000}/g, '$1<geheim>'],
  // A home folder: the user name goes with the path before it.
  [/\b[A-Za-z]:(?:\\{1,2}|\/)(?:Users|Benutzer)(?:\\{1,2}|\/)[^\\/\n"'<>|:*?]{1,100}/gi, '<heim>'],
  [/(?<![\w<])\/(?:home|Users)\/[^/\s"'<>:]{1,100}/g, '<heim>'],
  // The address of a network card.
  [/(?<![\w-])(?:[0-9A-Fa-f]{2}[:-]){5}[0-9A-Fa-f]{2}(?![\w-]|:[0-9A-Fa-f])/g, '<MAC>'],
  [/(?<![A-Za-z0-9._%+-])[A-Za-z0-9._%+-]{1,64}@[A-Za-z0-9-]{1,63}(?:\.[A-Za-z0-9-]{1,63}){0,8}\.[A-Za-z]{2,24}/g, '<MAIL>'],
];

const IPV4 = /(?<![\w.])(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)(?![\w]|\.\d)/g;
// A run of hex digits and colons; whether it is an address is decided as in the program (`ipv6_at` in redact.rs).
const IPV6 = /[0-9A-Fa-f:]{3,}/g;

/** The groups of an IPv6 address, or null. */
function groupsOf(candidate) {
  const halves = candidate.split('::');
  if (halves.length > 2) return null;
  const groups = halves.flatMap((half) => (half ? half.split(':') : []));
  if (!groups.every((g) => /^[0-9A-Fa-f]{1,4}$/.test(g))) return null;
  return (halves.length === 2 ? groups.length <= 7 : groups.length === 8) ? groups : null;
}

/**
 * Whether the run from `start` to `end` is an address: standing alone, with a digit, and three groups or `::` after a
 * group of four, so that neither a time `12:30:00` nor `Face::add` of a code path counts. `::1` and `::` stay.
 */
function isAddress(text, start, end) {
  const candidate = text.slice(start, end);
  const before = start ? text[start - 1] : '';
  const after = text[end] ?? '';
  if (/[\p{L}\p{N}_.]/u.test(before) || /[\p{L}\p{N}_]/u.test(after)) return false;
  if (after === '.' && /\d/.test(text[end + 1] ?? '')) return false;
  const groups = groupsOf(candidate);
  if (!groups || !/\d/.test(candidate)) return false;
  if (!(groups.length >= 3 || (candidate.includes('::') && groups[0]?.length === 4))) return false;
  const values = groups.map((g) => parseInt(g, 16));
  return !(values.slice(0, -1).every((v) => v === 0) && (values.at(-1) ?? 0) <= 1);
}

/** A colon glued before the address (`ip:2001:db8::1`) and one after it (`…:1: error`) belong to the text. */
function replaceIpv6(text) {
  let out = '';
  let last = 0;
  for (const found of text.matchAll(IPV6)) {
    const start = found.index;
    const end = start + found[0].length;
    const tries = [[start, end]];
    const colon = found[0].indexOf(':');
    if (colon >= 0 && !found[0].startsWith('::', colon)) tries.push([start + colon + 1, end]);
    for (const [from, to] of [...tries]) {
      const part = text.slice(from, to);
      if (part.endsWith(':') && !part.endsWith('::')) tries.push([from, to - 1]);
    }
    const hit = tries.find(([from, to]) => isAddress(text, from, to));
    if (!hit) continue;
    out += `${text.slice(last, hit[0])}<IP>`;
    last = hit[1];
  }
  return out + text.slice(last);
}

/** The second redaction: the program redacted already, the relay does not rely on it. */
export function redact(text) {
  let out = String(text);
  for (const [pattern, mark] of PATTERNS) out = out.replace(pattern, mark);
  out = out.replace(IPV4, (found) => (found === '127.0.0.1' ? found : '<IP>'));
  return replaceIpv6(out);
}

/**
 * A code block GitHub shows as it is: no mention, no reference, no link, no HTML and no image inside it works.
 * The fence is longer than any run of backticks in the text, so nothing closes it early.
 */
export function fenced(text) {
  const longest = (String(text).match(/`+/g) ?? []).reduce((max, run) => Math.max(max, run.length), 0);
  const fence = '`'.repeat(Math.max(3, longest + 1));
  return `${fence}text\n${text}\n${fence}`;
}

/** A title: GitHub renders no Markdown there, but `@`, `#` and addresses are still cut apart. */
export function inertTitle(value, max = 200) {
  return oneLine(value, max)
    .replace(/([@#])/g, '$1\u200B')
    .replace(/:\/\//g, ':\u200B//')
    .replace(/\bwww\./gi, 'www\u200B.')
    .replace(/\b(GH)-(\d)/gi, '$1\u200B-$2');
}

/** Lines of at most `width` characters; words stay whole unless they are longer than the line. */
export function wrap(text, width = 90) {
  const out = [];
  for (const paragraph of String(text).split('\n')) {
    let line = '';
    for (let word of paragraph.split(' ').filter(Boolean)) {
      // A word longer than the line is cut in one go: cutting piece by piece would read it over and over.
      const points = Array.from(word);
      if (points.length > width) {
        if (line) { out.push(line); line = ''; }
        let at = 0;
        for (; points.length - at > width; at += width) out.push(points.slice(at, at + width).join(''));
        word = points.slice(at).join('');
      }
      if (line && Array.from(line).length + 1 + Array.from(word).length > width) { out.push(line); line = word; }
      else line = line ? `${line} ${word}` : word;
    }
    out.push(line);
  }
  return out.join('\n').replace(/\n{3,}/g, '\n\n').trim();
}
