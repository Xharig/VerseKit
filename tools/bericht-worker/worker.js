// SPDX-License-Identifier: GPL-3.0-only
//
// Receiver of the VerseKit error reports. It runs as a Cloudflare Worker, not in the program and not on a home
// server: the keys of the two GitHub apps lie only here, as secrets, never in the program.
//
// The worker itself only checks the path and slows down senders. Everything else happens in one Durable Object
// (`lib/desk.js`), which checks the content, redacts it a second time and writes to GitHub.

import { installationProblem, PERMISSIONS } from './lib/install.js';
import { forwardToDiscord } from './lib/discord.js';
import { network } from './lib/sender.js';

export { ReportDesk } from './lib/desk.js';

/** Only on the test receiver (`CHECK = "ein"`): whether both apps are installed as they should be. */
async function check(request, env) {
  if (!env.LIMIT_STATUS) return answer(503, 'nicht eingerichtet: LIMIT_STATUS');
  const { success } = await env.LIMIT_STATUS.limit({ key: request.headers.get('cf-connecting-ip') || 'unbekannt' });
  if (!success) return answer(429, 'zu viele Anfragen, bitte später');
  const apps = {};
  for (const prefix of ['OPEN', 'INTERN']) {
    const wanted = { repo: env[`${prefix}_REPO`], owner: env.OWNER, permissions: PERMISSIONS[prefix] };
    apps[prefix] = { problem: await installationProblem(prefix, env[`${prefix}_APP_ID`], env[`${prefix}_APP_KEY`], wanted) };
  }
  return new Response(JSON.stringify(apps), { headers: { 'content-type': 'application/json; charset=utf-8' } });
}

/** path -> name of the rate limit binding */
const ROUTES = {
  '/v2/report': 'LIMIT',
  '/v2/reply': 'LIMIT',
  '/v2/status': 'LIMIT_STATUS',
};

const answer = (status, text) => new Response(text, { status, headers: { 'content-type': 'text/plain; charset=utf-8' } });

export default {
  async fetch(request, env) {
    const path = new URL(request.url).pathname;
    if (path === '/v2/check' && env.CHECK === 'ein' && request.method === 'GET') return check(request, env);
    // Programs up to 5.14: to Discord as ever, never to GitHub.
    if (path === '/bericht') return forwardToDiscord(request, env);
    if (!Object.hasOwn(ROUTES, path)) return answer(404, 'nicht hier');
    if (request.method !== 'POST') return answer(405, 'nur POST');
    // Without the brake or the desk nothing is taken: better no report than an open gate.
    const limit = env[ROUTES[path]];
    if (!limit) return answer(503, `nicht eingerichtet: ${ROUTES[path]}`);
    if (!env.DESK) return answer(503, 'nicht eingerichtet: DESK');
    // The address is only the key of the brake, it is stored nowhere.
    const { success } = await limit.limit({ key: network(request.headers.get('cf-connecting-ip')) });
    if (!success) return answer(429, 'zu viele Berichte, bitte später');
    return env.DESK.get(env.DESK.idFromName('desk')).fetch(request);
  },
};
