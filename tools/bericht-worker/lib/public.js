// SPDX-License-Identifier: GPL-3.0-only
//
// The public text of a report. The program shows the same title and the same lines before it sends
// (`crates/versekit-core/src/report_public.rs`); `cases.json` holds both sides to the same result.

import { AREAS, KINDS, OFTEN, FROM_PROGRAM } from './catalog.js';
import { redact, wrap, fenced, inertTitle, oneLine, block } from './text.js';
import { claimsOwner } from './names.js';

const WORDS = {
  de: { version: 'Version', system: 'System', often: 'Wie oft', name: 'Name', own: 'Angabe des Melders', number: 'Nummer', crash: 'Absturz', place: 'Stelle', none: '(keine Beschreibung)' },
  en: { version: 'Version', system: 'System', often: 'How often', name: 'Name', own: 'as given by the sender', number: 'Number', crash: 'Crash', place: 'Place', none: '(no description)' },
};

const column = (label, value) => `${label.padEnd(10)}${value}`;

/** The title as the program shows it: `Area: title (version)`, for a crash without a title its message. */
export function publicTitle(meta) {
  const at = meta.lang === 'en' ? 1 : 0;
  const version = ` (${meta.version})`;
  const own = redact(oneLine(meta.title, 100));
  if (!own && meta.kind === 'absturz') return `${WORDS[meta.lang].crash}: ${redact(oneLine(meta.crash.message, 100))}${version}`;
  return `${AREAS[meta.area][at]}: ${own}${version}`;
}

/** The lines inside the code block of the issue. */
export function publicLines(meta, number) {
  const words = WORDS[meta.lang];
  const at = meta.lang === 'en' ? 1 : 0;
  const out = [wrap(redact(block(meta.text, 4000))) || words.none, ''];
  if (meta.crash) {
    out.push(column(words.crash, redact(oneLine(meta.crash.message, 300))));
    if (meta.crash.place) out.push(column(words.place, redact(oneLine(meta.crash.place, 200))));
  }
  out.push(column(words.version, meta.version));
  out.push(column(words.system, redact(oneLine(meta.system, 120))));
  if (meta.often) out.push(column(words.often, OFTEN[meta.often][at]));
  // Only what the sender says about themselves, said as that; nobody passes for the developer.
  const name = redact(oneLine(meta.name, 40));
  if (meta.name_public && name && !claimsOwner(name)) out.push(column(words.name, `${name} (${words.own})`));
  out.push(column(words.number, number));
  return out.join('\n');
}

/** The labels of an issue, all from the fixed lists. */
export function labels(meta) {
  return [KINDS[meta.kind][0], `bereich: ${AREAS[meta.area][0].toLowerCase()}`, FROM_PROGRAM, ...versionLabels(meta.version)];
}

/** Release candidates and betas are marked. */
export function versionLabels(version) {
  return version.includes('-') ? ['Testversion'] : [];
}

export const marker = (number) => `<!-- vk:${number} -->`;
export const replyMarker = (number, id) => `<!-- vk-reply:${number}:${id} -->`;
export const COUNT_LINE = /^(?:Gemeldet|Reported): (\d+)×$/m;

/** The body of a public issue. */
export function publicBody(meta, number) {
  const from = meta.lang === 'en' ? 'Reported from VerseKit.' : 'Aus VerseKit gemeldet.';
  const count = meta.kind === 'absturz' ? `\n\n${meta.lang === 'en' ? 'Reported' : 'Gemeldet'}: 1×` : '';
  return `${fenced(publicLines(meta, number))}\n\n${from}${count}\n\n${marker(number)}`;
}

export const issueTitle = (meta) => inertTitle(publicTitle(meta));
