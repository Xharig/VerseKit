// SPDX-License-Identifier: GPL-3.0-only
//
// Checks of the receiver with `node --test`. GitHub is made up (`fake-github.mjs`), there is no network.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import worker, { ReportDesk } from './worker.js';
import { numberOfSecret } from './lib/desk.js';
import { publicTitle, publicLines, labels } from './lib/public.js';
import { setup, report, status, reply, request, meta, reportFile, png, encoded, SECRET, OTHER, OPEN_PEM, INTERN_PEM } from './fake-github.mjs';
import { redact, wrap, clean } from './lib/text.js';
import { claimsOwner } from './lib/names.js';
import { wideNetwork } from './lib/sender.js';

const ok = async (response) => {
  const text = await response.text();
  assert.equal(response.status, 200, text);
  return JSON.parse(text);
};
const everything = (repo) => JSON.stringify([repo.issues, [...repo.files].map(([name, bytes]) => [name, bytes.toString('utf8')])]);

// ------------------------------------------------------------------ the normal way

test('a published report: files and issue in private, a short issue in public', async () => {
  const { github, send } = setup();
  const answer = await ok(await send(report({}, [reportFile('VerseKit 5.15.0 · Bericht\n\nGEHEIMTECHNIK'), png()])));
  assert.equal(answer.number, await numberOfSecret(SECRET));
  assert.match(answer.number, /^VK-[0-9A-HJKMNP-TV-Z]{10}$/);
  assert.equal(answer.published, true);
  assert.equal(answer.url, 'https://github.com/Xharig/VerseKit/issues/1');
  const [open] = github.open.issues;
  assert.equal(open.title, 'Overlay: Karte bleibt schwarz (5.15.0)');
  assert.deepEqual(open.labels, ['fehler', 'bereich: overlay', 'aus dem Programm']);
  assert.ok(open.body.includes('zweiten Monitor') && open.body.includes(answer.number));
  assert.ok(!open.body.includes('Sternenfahrer') && !everything(github.open).includes('GEHEIMTECHNIK'), 'name and report stay private');
  assert.equal(github.open.files.size, 0);
  assert.deepEqual([...github.intern.files.keys()].map((n) => n.split('/').at(-1)), ['bericht.txt', 'bild-1.png']);
  const [intern] = github.intern.issues;
  assert.ok(intern.body.includes('Sternenfahrer') && intern.body.includes(answer.url) && intern.body.includes('blob/main/berichte/'));
});

test('each app gets access to its own repository with just the rights it needs', async () => {
  const { github, send } = setup();
  await ok(await send(report()));
  assert.deepEqual(github.grants.map((g) => [g.app, g.permissions]).sort(), [
    ['111', { issues: 'write' }],
    ['222', { contents: 'write', issues: 'write' }],
  ]);
});

test('only private on request: nothing is published', async () => {
  const { github, env, send } = setup();
  delete env.OPEN_APP_KEY;
  const answer = await ok(await send(report({ publish: false })));
  assert.equal(answer.published, false);
  assert.equal(github.open.issues.length, 0);
  assert.equal(github.intern.issues.length, 1);
});

test('the name is public only with its own consent', async () => {
  const { github, send } = setup();
  await ok(await send(report({ name_public: true })));
  assert.match(github.open.issues[0].body, /Name {6}Sternenfahrer/);
});

// ------------------------------------------------------------------ the text of the player

test('mentions, references, links, HTML and images of the player work nowhere', async () => {
  const { github, send } = setup();
  const text = '@Xharig closes #12\n![x](https://evil.example/p.png)\n<img src=x onerror=1>\n</code> ``` @everyone\n[hier](https://evil.example)';
  await ok(await send(report({ text, title: '@Xharig see #3 www.evil.example https://evil.example/x', system: '#7 @team' })));
  const [open] = github.open.issues;
  // Everything of the player is inside one code block whose fence nothing inside closes.
  const block = /^(`{3,})text\n([\s\S]*?)\n\1$/m.exec(open.body);
  assert.ok(block, open.body);
  assert.ok(block[1].length > 3, 'longer than the fence in the text');
  assert.ok(block[2].includes('@everyone') && block[2].includes('<img') && block[2].includes('#7'));
  const outside = open.body.replace(block[0], '');
  assert.ok(!/[@]|#\d|https?:|<img|!\[/.test(outside), outside);
  assert.ok(!/@\w|#\d|https?:\/\/|www\./.test(open.title), open.title);
});

test('control and direction characters are removed', async () => {
  const { github, send } = setup();
  await ok(await send(report({ text: 'a\u202Eb\u0007c\u200Bd', title: 'x\u202Ey' })));
  assert.ok(github.open.issues[0].body.includes('abcd'));
  assert.ok(github.open.issues[0].title.includes('xy'));
});

test('secrets and paths are redacted a second time, in public and in private', async () => {
  const { github, send } = setup();
  const dirty = `ghp_${'A1'.repeat(18)} github_pat_${'b2'.repeat(20)} C:\\Users\\Jemand\\x /home/jemand/y jemand@example.org 203.0.113.9 ${OPEN_PEM.split('\n').slice(0, 4).join('\n')}`; // privacy-ok: made-up values
  await ok(await send(report({ text: dirty, title: 'Token ghp_' + 'A1'.repeat(18) }, [reportFile(`VerseKit 5.15.0\n${dirty}`)])));
  for (const repo of [github.open, github.intern]) {
    const all = everything(repo);
    for (const bad of ['ghp_A1', 'github_pat_b2', 'Jemand', 'jemand', '203.0.113.9', 'MII']) assert.ok(!all.includes(bad), bad);
  }
});

test('too long fields are refused, nothing is sent', async () => {
  const { github, send } = setup();
  for (const change of [{ title: 'x'.repeat(101) }, { text: 'x'.repeat(4001) }, { name: 'x'.repeat(41) }, { system: 'x'.repeat(121) }]) {
    assert.equal((await send(report(change))).status, 413, Object.keys(change)[0]);
  }
  assert.equal((await send(report({}, [reportFile('VerseKit ' + 'x'.repeat(9 * 1024 * 1024))]))).status, 413);
  assert.equal(github.calls.length, 0);
});

test('kind, area, frequency, version and secret only in their fixed forms', async () => {
  const { github, send } = setup();
  const bad = [{ kind: 'spam' }, { kind: 'constructor' }, { area: '@everyone' }, { area: '__proto__' }, { often: 'x' }, { version: '5.15.0 @x' }, { secret: 'kurz' }, { title: ' ' }, { kind: 'absturz' }];
  for (const change of bad) assert.equal((await send(report(change))).status, 400, JSON.stringify(change));
  assert.equal(github.calls.length, 0);
});

test('a developer build is taken by the test receiver only', async () => {
  const version = '5.16.0-dev';
  const files = () => [reportFile(`VerseKit ${version} · Bericht`)];
  const real = setup();
  const refused = await real.send(report({ version }, files()));
  assert.equal(refused.status, 400);
  assert.equal(await refused.text(), 'version');
  assert.equal(real.github.calls.length, 0);

  const { github, send } = setup({ CHECK: 'ein' });
  await ok(await send(report({ version }, files())));
  assert.ok(github.open.issues[0].title.endsWith(`(${version})`));
  assert.ok(github.open.issues[0].labels.includes('Testversion'));
  assert.ok(github.intern.issues[0].labels.includes('Testversion'));
  // Only this mark, not any word after the numbers.
  for (const other of ['5.16.0-DEV', '5.16.0-dev1', '5.16.0-nightly']) {
    assert.equal((await send(report({ version: other }, files()))).status, 400, other);
  }
});

test('wrong file types and disguised files are refused', async () => {
  const { github, send } = setup();
  const exe = new File(['MZ'], 'x.exe', { type: 'application/x-msdownload' });
  const fake = new File(['MZ kein Bild'], 'x.png', { type: 'image/png' });
  assert.equal((await send(report({}, [reportFile(), exe]))).status, 415);
  assert.equal((await send(report({}, [reportFile(), fake]))).status, 415);
  assert.equal((await send(report({}, [reportFile(), png(), png(), png(), png(), png()]))).status, 400);
  assert.equal((await send(report({}, [new File(['x'], 'spam.txt', { type: 'text/plain' })]))).status, 400);
  assert.equal((await send(report({}, [reportFile('Kauft Credits')]))).status, 400);
  assert.equal((await send(report({}, []))).status, 400);
  assert.equal(github.calls.length, 0);
});

test('the names of the files are chosen by the relay', async () => {
  const { github, send } = setup();
  const zip = (name) => new File([new Uint8Array([0x50, 0x4b, 0x03, 0x04, 20, 0])], name, { type: 'application/zip' });
  const image = new File([await png().arrayBuffer()], '../../.github/workflows/x.png', { type: 'image/png' });
  await ok(await send(report({}, [reportFile(), image, zip('../x.zip')])));
  const names = [...github.intern.files.keys()];
  assert.ok(names.every((n) => /^berichte\/\d{4}-\d{2}\/VK-[0-9A-Z]{10}\/[\w.-]+$/.test(n)), names.join());
  assert.deepEqual(names.map((n) => n.split('/').at(-1)), ['bericht.txt', 'bild-1.png', 'scan-bilder.zip']);
});

// ------------------------------------------------------------------ limits and the switch

test('the brake per sender comes before everything, and without it the gate stays shut', async () => {
  const { github, env, send } = setup({ LIMIT: { limit: async () => ({ success: false }) } });
  assert.equal((await send(report())).status, 429);
  delete env.LIMIT;
  assert.equal((await send(report())).status, 503);
  assert.equal(github.calls.length, 0);
});

test('over the cap for all senders together the report still arrives, only in private', async () => {
  const { github, send } = setup({ OPEN_PER_HOUR: '1' });
  assert.equal((await ok(await send(report()))).published, true);
  const second = await ok(await send(report({ secret: OTHER })));
  assert.deepEqual([second.published, second.reason], [false, 'limit']);
  assert.equal(github.open.issues.length, 1);
  assert.equal(github.intern.issues.length, 2);
});

test('the cap per day holds as well', async () => {
  const { send } = setup({ OPEN_PER_DAY: '0' });
  assert.equal((await ok(await send(report()))).reason, 'limit');
});

test('the switch stops publishing at once, the report arrives in private', async () => {
  const { github, env, send } = setup({ PUBLISH: 'aus' });
  const answer = await ok(await send(report()));
  assert.deepEqual([answer.published, answer.reason], [false, 'aus']);
  assert.equal(github.open.issues.length, 0);
  assert.equal(github.intern.issues.length, 1);
  // Switched on again, the same report can be published.
  delete env.PUBLISH;
  assert.equal((await ok(await send(report()))).published, true);
  assert.equal(github.intern.issues.length, 1);
});

test('even the private repository has a cap, the sender is told', async () => {
  const { github, send } = setup({ INTERN_PER_DAY: '1' });
  await ok(await send(report()));
  assert.equal((await send(report({ secret: OTHER }))).status, 429);
  assert.equal(github.intern.issues.length, 1);
});

// ------------------------------------------------------------------ nothing twice

test('the same report sent again creates nothing twice', async () => {
  const { github, send } = setup({ OPEN_PER_HOUR: '1' });
  const first = await ok(await send(report({}, [reportFile(), png()])));
  const requests = github.calls.length;
  const again = await ok(await send(report({}, [reportFile(), png()])));
  assert.deepEqual(again, first);
  // What is stored is not uploaded again: GitHub allows only so many requests per call.
  assert.deepEqual(github.calls.slice(requests).filter((c) => /contents/.test(JSON.stringify(c))), []);
  assert.equal(github.open.issues.length, 1);
  assert.equal(github.intern.issues.length, 1);
  assert.equal(github.intern.files.size, 2);
});

test('a second click while the first is under way is turned away', async () => {
  const { github, send } = setup();
  const [a, b] = await Promise.all([send(report()), send(report())]);
  assert.deepEqual([a.status, b.status].sort(), [200, 409]);
  assert.equal(github.open.issues.length, 1);
});

test('GitHub fails at every single step, before or after its work: the retry finishes, nothing is doubled', async () => {
  const files = () => [reportFile(), png()];
  const whole = setup();
  await ok(await whole.send(report({}, files())));
  const steps = whole.github.calls.length;
  assert.ok(steps >= 8, `${steps} steps`);
  for (const mode of ['before', 'after']) {
    for (let at = 0; at < steps; at++) {
      const { github, send } = setup();
      github.fault = (index) => (index === at ? mode : null);
      const first = await send(report({}, files()));
      const text = await first.text();
      // The last step only adds the link to the private issue: it may fail without harm.
      if (first.status !== 200) {
        assert.equal(first.status, 502, `${mode} ${at}: ${text}`);
        const said = JSON.parse(text);
        // "The private part arrived" is only said when it did.
        if (said.private) assert.equal(github.intern.issues.length, 1, `${mode} ${at}`);
        github.fault = null;
        const answer = await ok(await send(report({}, files())));
        assert.equal(answer.published, true, `${mode} ${at}`);
      }
      assert.equal(github.open.issues.length, 1, `${mode} ${at}`);
      assert.equal(github.intern.issues.length, 1, `${mode} ${at}`);
      assert.equal(github.intern.files.size, 2, `${mode} ${at}`);
    }
  }
});

test('a failure on the public side says that the private part arrived', async () => {
  const { github, send } = setup();
  github.fault = (_, call) => (call.method === 'POST' && call.path === '/repos/Xharig/VerseKit/issues' ? 'before' : null);
  const response = await send(report());
  assert.equal(response.status, 502);
  assert.equal((await response.json()).private, true);
  assert.equal(github.intern.issues.length, 1);
  assert.equal(github.open.issues.length, 0);
});

// ------------------------------------------------------------------ the same crash again

const crash = (change = {}) => ({ kind: 'absturz', title: '', crash: { message: 'Ungültiges Handle 0x1f3 für den Monitor', place: 'overlay.rs:120' }, ...change });

test('the same crash counts up at the first issue', async () => {
  const { github, send } = setup();
  const first = await ok(await send(report(crash())));
  assert.equal(github.open.issues[0].title, 'Absturz: Ungültiges Handle 0x1f3 für den Monitor (5.15.0)');
  assert.match(github.open.issues[0].body, /^Gemeldet: 1×$/m);
  github.open.issues[0].state = 'closed';
  const secondChange = crash({ secret: OTHER, crash: { message: 'Ungültiges Handle 0x9aa für den Monitor', place: 'overlay.rs:120' }, text: 'Auch bei mir' });
  const second = await ok(await send(report(secondChange)));
  assert.deepEqual([second.duplicate, second.url], [true, first.url]);
  assert.equal(github.open.issues.length, 1);
  assert.match(github.open.issues[0].body, /^Gemeldet: 2×$/m);
  assert.equal(github.open.issues[0].state, 'open', 'a closed crash is opened again');
  assert.equal(github.open.issues[0].comments.length, 1);
  assert.ok(github.open.issues[0].comments[0].body.includes('Auch bei mir'));
  // Sending the second one again changes nothing.
  await ok(await send(report(secondChange)));
  assert.equal(github.open.issues[0].comments.length, 1);
  assert.match(github.open.issues[0].body, /^Gemeldet: 2×$/m);
});

test('two equal crashes at the same moment give one issue', async () => {
  const { github, send } = setup();
  await Promise.all([send(report(crash())), send(report(crash({ secret: OTHER })))]);
  assert.equal(github.open.issues.length, 1);
  assert.match(github.open.issues[0].body, /^Gemeldet: 2×$/m);
});

test('another place is another crash', async () => {
  const { github, send } = setup();
  await ok(await send(report(crash())));
  await ok(await send(report(crash({ secret: OTHER, crash: { message: 'Anderes', place: 'map.rs:5' } }))));
  assert.equal(github.open.issues.length, 2);
});

// ------------------------------------------------------------------ the new format stays away from Discord

test('a new report and answer reach only GitHub, even with a webhook there', async () => {
  const { github, send } = setup({ DISCORD_WEBHOOK: 'https://discord.com/api/webhooks/1/made-up' }); // privacy-ok: made-up address
  // The made-up GitHub refuses every other address.
  const { number } = await ok(await send(report()));
  await ok(await send(reply(number)));
  assert.equal(github.open.issues.length, 1);
});

// ------------------------------------------------------------------ setup and secrets

test('a missing secret is named, and nothing happens', async () => {
  for (const name of ['OPEN_APP_ID', 'OPEN_APP_KEY', 'INTERN_APP_ID', 'INTERN_APP_KEY']) {
    const { github, env, send } = setup();
    env[name] = name.endsWith('KEY') ? '\u0016' : '';
    const response = await send(report());
    assert.equal(response.status, 503, name);
    assert.equal(await response.text(), `nicht eingerichtet: ${name}`);
    assert.equal(github.calls.length, 0);
  }
});

test('no answer carries a key, a token, an address or a text of the report', async () => {
  const logged = [];
  const log = console.log;
  console.log = (...parts) => logged.push(parts.join(' '));
  try {
    for (let at = 0; at < 12; at++) {
      const { github, send } = setup();
      github.fault = (index) => (index === at ? 'before' : null);
      const response = await send(report({}, [reportFile(), png()]));
      const text = await response.text() + logged.join('\n');
      for (const bad of ['PRIVATE KEY', 'ghs_', 'eyJ', '203.0.113', 'zweiten Monitor', 'Sternenfahrer', INTERN_PEM.slice(40, 80)]) {
        assert.ok(!text.includes(bad), `${bad}: ${text}`);
      }
    }
  } finally {
    console.log = log;
  }
  assert.ok(logged.length >= 8, 'the failures were logged, with their step only');
});

test('other paths and methods: nothing', async () => {
  const { github, env } = setup();
  assert.equal((await worker.fetch(new Request('https://w.example/'), env)).status, 404);
  assert.equal((await worker.fetch(new Request('https://w.example/bericht'), env)).status, 405);
  assert.equal((await worker.fetch(new Request('https://w.example/constructor', { method: 'POST' }), env)).status, 404);
  assert.equal(github.calls.length, 0);
});

// ------------------------------------------------------------------ the conversation

test('the sender sees the developer and themselves, others only as a count', async () => {
  const { github, send } = setup();
  const { number } = await ok(await send(report()));
  github.say('Xharig/VerseKit', 1, 'Xharig', 'Passiert es auch beim Start?');
  github.say('Xharig/VerseKit', 1, 'fremder', 'Bei mir auch, klick hier');
  await ok(await send(reply(number)));
  const [found] = (await ok(await send(status([{ number, secret: SECRET }])))).reports;
  assert.deepEqual(found.messages.map((m) => [m.from, m.text]), [['dev', 'Passiert es auch beim Start?'], ['you', 'Nur wenn ich ihn später einschalte.']]);
  assert.deepEqual([found.others, found.state, found.public, found.url], [1, 'open', true, 'https://github.com/Xharig/VerseKit/issues/1']);
  assert.ok(!JSON.stringify(found).includes('klick hier'));
});

test('a foreign secret sees nothing and can say nothing', async () => {
  const { github, send } = setup();
  const { number } = await ok(await send(report()));
  github.say('Xharig/VerseKit', 1, 'Xharig', 'nur für den Melder');
  for (const secret of [OTHER, '', 'x']) {
    const [found] = (await ok(await send(status([{ number, secret }])))).reports;
    assert.deepEqual(found, { number, known: false });
  }
  const before = github.open.issues[0].comments.length;
  assert.equal((await send(reply(number, { secret: OTHER }))).status, 404);
  assert.equal(github.open.issues[0].comments.length, before);
});

test('a report only in private has its conversation in the private issue', async () => {
  const { github, send } = setup();
  const { number } = await ok(await send(report({ publish: false })));
  assert.match(github.intern.issues[0].body, /^Nicht veröffentlicht\. .*„An den Melder:“/);
  github.say('Xharig/VerseKit-Berichte', 1, 'Xharig', 'An den Melder: Danke');
  await ok(await send(reply(number, {}, [png()])));
  const [found] = (await ok(await send(status([{ number, secret: SECRET }])))).reports;
  assert.deepEqual(found.messages.map((m) => m.from), ['dev', 'you']);
  assert.equal(found.messages[0].text, 'Danke');
  assert.deepEqual([found.public, found.url, found.others], [false, null, 0]);
  assert.equal(github.open.issues.length, 0);
});

test('internal notes on the private issue never reach the sender, not even as a count', async () => {
  const { github, send } = setup();
  const { number } = await ok(await send(report({ publish: false })));
  github.say('Xharig/VerseKit-Berichte', 1, 'Xharig', 'GEHEIM: wohl derselbe Fehler wie 12');
  github.say('Xharig/VerseKit-Berichte', 1, 'Xharig', 'Notiz\nAn den Melder: erst in Zeile zwei');
  github.say('Xharig/VerseKit-Berichte', 1, 'helfer', 'An den Melder: ich bin nicht der Entwickler');
  const [found] = (await ok(await send(status([{ number, secret: SECRET }])))).reports;
  assert.deepEqual([found.messages, found.others], [[], 0]);
});

test('for a public report nothing comes from the private issue', async () => {
  const { github, send } = setup();
  const { number } = await ok(await send(report()));
  github.say('Xharig/VerseKit-Berichte', 1, 'Xharig', 'An den Melder: steht im falschen Issue');
  github.say('Xharig/VerseKit', 1, 'Xharig', 'Danke, ich schaue mir das an.');
  const [found] = (await ok(await send(status([{ number, secret: SECRET }])))).reports;
  assert.deepEqual(found.messages.map((m) => m.text), ['Danke, ich schaue mir das an.']);
  assert.match(github.intern.issues[0].body, /Von hier sieht der Melder nichts/);
});

test('the label "in Arbeit" is passed on as the state', async () => {
  const { github, send } = setup({ STATUS_CACHE_SECONDS: '0' });
  const { number } = await ok(await send(report()));
  const ask = async () => (await ok(await send(status([{ number, secret: SECRET }])))).reports[0].working;
  assert.equal(await ask(), false);
  github.open.issues[0].labels = [{ name: 'in Arbeit' }];
  assert.equal(await ask(), true);
});

test('files sent in Base64 arrive as they are, and only real pictures', async () => {
  const { github, send } = setup();
  const picture = png();
  await ok(await send(report({ encoding: 'base64' }, [reportFile(), await encoded(picture)])));
  const stored = [...github.intern.files].find(([name]) => name.endsWith('bild-1.png'))[1];
  assert.deepEqual(new Uint8Array(stored), new Uint8Array(await picture.arrayBuffer()));
  const fake = await encoded(new File(['kein Bild'], 'x.png', { type: 'image/png' }));
  const refused = await send(report({ encoding: 'base64', secret: OTHER }, [reportFile(), fake]));
  assert.equal(refused.status, 415);
});

test('a picture that does not get through is named on the issue, the report is there', async () => {
  const { github, send } = setup();
  github.fault = (_, call) => (call.method === 'PUT' && call.path.endsWith('bild-1.png') ? 'before' : null);
  const first = await send(report({}, [reportFile(), png()]));
  assert.equal(first.status, 502);
  assert.equal(github.intern.issues.length, 1);
  assert.match(github.intern.issues[0].body, /- bild-1\.png \(nicht angekommen\)/);
  github.fault = null;
  await ok(await send(report({}, [reportFile(), png()])));
  assert.ok(!github.intern.issues[0].body.includes('nicht angekommen'));
  assert.equal(github.intern.issues.length, 1);
});

test('an answer is public, inert and redacted, its images stay private', async () => {
  const { github, send } = setup();
  const { number } = await ok(await send(report()));
  await ok(await send(reply(number, { text: '@Xharig #2 jemand@example.org' }, [png()])));
  const [comment] = github.open.issues[0].comments;
  assert.match(comment.body, /^\*\*Antwort aus VerseKit\*\*\n\n```text\n@Xharig #2 <MAIL>\n```/);
  assert.equal(github.open.files.size, 0);
  assert.ok([...github.intern.files.keys()].some((n) => n.includes('/antwort-cccccccc-bild-1.png')));
});

test('the same answer again adds nothing, also after a lost connection', async () => {
  const { github, send } = setup();
  const { number } = await ok(await send(report()));
  github.fault = (_, call) => (call.method === 'POST' && call.path.endsWith('/comments') ? 'after' : null);
  assert.equal((await send(reply(number))).status, 502);
  github.fault = null;
  await ok(await send(reply(number)));
  await ok(await send(reply(number)));
  assert.equal(github.open.issues[0].comments.length, 1);
});

test('locked: no answer. Closed: an answer opens the issue again', async () => {
  const { github, send } = setup();
  const { number } = await ok(await send(report()));
  github.open.issues[0].locked = true;
  assert.equal((await send(reply(number))).status, 423);
  github.open.issues[0].locked = false;
  github.open.issues[0].state = 'closed';
  await ok(await send(reply(number)));
  assert.equal(github.open.issues[0].state, 'open');
});

test('a closed report that is only private is opened again by an answer too', async () => {
  const { github, send } = setup();
  const { number } = await ok(await send(report({ publish: false })));
  github.intern.issues[0].state = 'closed';
  await ok(await send(reply(number)));
  assert.equal(github.intern.issues[0].state, 'open');
});

test('answers are capped per report and day, and the switch stops public ones', async () => {
  const { github, env, send } = setup({ REPLY_PER_REPORT: '2' });
  const { number } = await ok(await send(report()));
  for (const id of ['1', '2']) await ok(await send(reply(number, { id: id.repeat(32) })));
  assert.equal((await send(reply(number, { id: '3'.repeat(32) }))).status, 429);
  env.PUBLISH = 'aus';
  assert.equal((await send(reply(number, { id: '1'.repeat(32) }))).status, 503);
  assert.equal(github.open.issues[0].comments.length, 2);
});

test('a picture without words is an answer and says so in one fixed line', async () => {
  for (const [lang, line] of [['de', 'Bild privat mitgeschickt.'], ['en', 'Picture sent privately.']]) {
    const { send } = setup();
    const { number } = await ok(await send(report()));
    await ok(await send(reply(number, { text: '', lang }, [png()])));
    const [found] = (await ok(await send(status([{ number, secret: SECRET }])))).reports;
    assert.deepEqual(found.messages.map((m) => m.text), [line]);
  }
});

test('the scan archive gets a name of the relay, without the name of the sender', async () => {
  const { github, send } = setup();
  const zip = new File([new Uint8Array([0x50, 0x4b, 0x03, 0x04, 20, 0])], 'scan-bilder-Sternenfahrer.zip', { type: 'application/zip' });
  await ok(await send(report({}, [reportFile(), zip])));
  const names = [...github.intern.files.keys()].map((n) => n.split('/').at(-1));
  assert.deepEqual(names, ['bericht.txt', 'scan-bilder.zip']);
});

test('too long or empty answers and other files than images are refused', async () => {
  const { send } = setup();
  const { number } = await ok(await send(report()));
  assert.equal((await send(reply(number, { text: 'x'.repeat(4001) }))).status, 413);
  assert.equal((await send(reply(number, { text: '  ' }))).status, 400);
  assert.equal((await send(reply(number, {}, [reportFile()]))).status, 415);
});

test('status takes a short list of reports only', async () => {
  const { github, send } = setup();
  assert.equal((await send(status(Array.from({ length: 16 }, () => ({ number: 'x' }))))).status, 400);
  assert.equal((await send(request('/v2/status', 'x', { 'content-type': 'text/plain' }))).status, 415);
  assert.equal(github.calls.length, 0);
});

// ------------------------------------------------------------------ the same text on both sides

test('the relay replaces what the program replaces, and changes nothing the program already replaced', () => {
  const cases = JSON.parse(readFileSync(new URL('./redaction-cases.json', import.meta.url)));
  assert.ok(cases.length >= 15);
  for (const [plain, expected] of cases) {
    assert.equal(redact(plain), expected, plain);
    assert.equal(redact(expected), expected, `again: ${plain}`);
  }
});

test('the public title, lines and labels are the ones the program shows (cases.json)', async () => {
  const cases = JSON.parse(readFileSync(new URL('./cases.json', import.meta.url)));
  assert.ok(cases.length >= 3);
  for (const c of cases) {
    const full = meta(c.meta);
    assert.equal(publicTitle(full), c.title);
    assert.equal(publicLines(full, c.number), c.lines.join('\n'));
    assert.deepEqual(labels(full), c.labels);
  }
});

// ------------------------------------------------------------------ test versions and the test receiver

test('release candidates and betas are marked in public and in private, releases are not', async () => {
  for (const version of ['5.15.0-rc1', '5.15.0-beta.2', '5.15.0']) {
    const { github, send } = setup();
    await ok(await send(report({ version })));
    const marked = version !== '5.15.0';
    assert.equal(github.open.issues[0].labels.includes('Testversion'), marked, version);
    assert.equal(github.intern.issues[0].labels.includes('Testversion'), marked, version);
    assert.ok(github.open.issues[0].title.endsWith(`(${version})`));
  }
});

test('the test receiver puts its own label on every issue', async () => {
  const { github, send } = setup({ EXTRA_LABEL: 'Testempfänger' });
  await ok(await send(report()));
  for (const repo of [github.open, github.intern]) assert.ok(repo.issues[0].labels.includes('Testempfänger'));
  assert.match(readFileSync(new URL('./wrangler.test.toml', import.meta.url), 'utf8'), /^EXTRA_LABEL = "Testempfänger"/m);
  assert.ok(!readFileSync(new URL('./wrangler.toml', import.meta.url), 'utf8').includes('EXTRA_LABEL'));
});

// ---------------------------------------------------------------- abuse

const secretOf = (n) => n.toString(16).padStart(64, '0');
const from = (ip, request) => {
  request.headers.set('cf-connecting-ip', ip);
  return request;
};
const zipFile = (name = 'scan-bilder.zip') => new File([new Uint8Array([0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0])], name, { type: 'application/zip' });
const textFile = (name, text = 'VerseKit 5.15.0\n') => new File([text], name, { type: 'text/plain' });

test('one number holds a fixed set of files, however often and under whatever names they are sent', async () => {
  const { github, send } = setup();
  await ok(await send(report({}, [textFile('bericht-2026-12-31-1400.txt'), png()])));
  const writes = () => github.calls.filter((c) => c.method === 'PUT').length;
  const first = writes();
  // A real second try carries a new time stamp: it is answered, nothing new is stored.
  await ok(await send(report({}, [textFile('bericht-2026-12-31-1401.txt'), png()])));
  for (let i = 0; i < 30; i++) await send(report({}, [textFile(`bericht-2026-12-31-15${String(i).padStart(2, '0')}.txt`), png(), png(), png(), png()]));
  assert.equal(writes(), first);
  assert.equal(github.intern.files.size, 2);
  assert.equal((await send(report({ secret: OTHER }, [reportFile(), textFile('a.txt')]))).status, 400);
  assert.equal((await send(report({ secret: OTHER }, [reportFile(), zipFile('a.zip'), zipFile('b.zip')]))).status, 400);
});

test('a number takes only so many tries while it does not get through', async () => {
  const { github, send } = setup();
  github.fault = () => 'before';
  const codes = [];
  for (let i = 0; i < 12; i++) codes.push((await send(report())).status);
  assert.deepEqual(codes.slice(9), [502, 429, 429]);
});

test('a text of a megabyte is turned away, and the longest one taken is redacted in time', async () => {
  const { send } = setup();
  assert.equal((await send(report({}, [reportFile('VerseKit ' + 'x'.repeat(1024 * 1024))]))).status, 413);
  for (const piece of ['a', 'a.', 'a@', 'eyJaaaa.', '-----BEGIN PRIVATE KEY-----', 'telemetry passphrase ', '1:', '?key', 'C:\\Users\\', 'ghp_']) { // privacy-ok: only the heads of patterns
    const long = piece.repeat(Math.ceil((1024 * 1024) / piece.length));
    const started = performance.now();
    redact(long);
    assert.ok(performance.now() - started < 2000, `${JSON.stringify(piece)} took ${Math.round(performance.now() - started)} ms`);
  }
  const started = performance.now();
  wrap('a'.repeat(1024 * 1024));
  assert.ok(performance.now() - started < 2000, 'wrap');
});

test('asking does not drain the quota of GitHub: each report once, kept for a while, so much in an hour', async () => {
  const { github, send, desk } = setup({ STATUS_PER_HOUR: '4' });
  // The middle of the hour: the steps in time below must not reach the next one, whose budget is fresh.
  const start = Math.floor(Date.now() / 3_600_000) * 3_600_000 + 1_800_000;
  desk.now = () => start;
  const { number } = await ok(await send(report()));
  const asked = github.calls.length;
  const one = { number, secret: SECRET };
  const answer = await ok(await send(status([one, one, one, one])));
  assert.equal(answer.reports.length, 1);
  assert.equal(github.calls.length, asked + 2);
  await ok(await send(status([one])));
  assert.equal(github.calls.length, asked + 2, 'kept');
  const later = start + 61_000;
  desk.now = () => later;
  await ok(await send(status([one])));
  assert.equal(github.calls.length, asked + 4);
  desk.now = () => later + 61_000;
  assert.equal((await send(status([one]))).status, 429);
  assert.equal(github.calls.length, asked + 4);
  // A report still goes through: the budget is for asking only.
  await ok(await send(report({ secret: OTHER })));
});

test('a size is counted while it is read, also without an announced length', async () => {
  const { send } = setup({ DISCORD_WEBHOOK: 'https://discord.com/api/webhooks/1/abc' }); // privacy-ok: made-up address
  const endless = (path, type) => {
    let sent = 0;
    const body = new ReadableStream({
      pull(controller) {
        sent += 1;
        if (sent > 2000) return controller.close();
        controller.enqueue(new Uint8Array(64 * 1024).fill(32));
      },
    });
    return new Request(`https://w.example${path}`, { method: 'POST', body, duplex: 'half', headers: { 'content-type': type, 'cf-connecting-ip': '203.0.113.7' } });
  };
  assert.equal((await send(endless('/v2/report', 'multipart/form-data; boundary=x'))).status, 413);
  assert.equal((await send(endless('/v2/status', 'application/json'))).status, 413);
  assert.equal((await send(endless('/bericht', 'multipart/form-data; boundary=x'))).status, 413);
});

test('one sender cannot use up the day of all others', async () => {
  const { send, desk, store } = setup();
  const sendFrom = (ip, n) => send(from(ip, report({ secret: secretOf(n) })));
  for (let n = 1; n <= 10; n++) await ok(await sendFrom(`2001:db8:1:2::${n}`, n));
  assert.equal((await sendFrom('2001:db8:1:2:ffff::1', 11)).status, 429);
  await ok(await sendFrom('2001:db8:1:3::1', 12));
  await ok(await sendFrom('203.0.113.9', 13));
  // A second try of a report that is there does not count.
  await ok(await sendFrom('2001:db8:1:2::1', 1));
  // Nothing of the address is kept.
  assert.ok(![...store.map.keys(), JSON.stringify([...store.map.values()])].join(' ').includes('2001'), 'stored');
  const tomorrow = Date.now() + 24 * 3600 * 1000;
  desk.now = () => tomorrow;
  await ok(await sendFrom('2001:db8:1:2::1', 14));
  // One count for the /64 and one for the /56 of the connection.
  assert.equal([...store.map.keys()].filter((key) => key.startsWith('s:report:')).length, 2);
});

test('the counts per sender outlive the sleep of the object and go with the day, without any new report', async () => {
  const { send, env, store, desk } = setup({ SENDER_REPLY_PER_DAY: '1' });
  const first = await ok(await send(report({ secret: secretOf(1) })));
  for (let n = 2; n <= 10; n++) await ok(await send(report({ secret: secretOf(n) })));
  await ok(await send(reply(first.number, { secret: secretOf(1) })));
  // The object slept and was made anew: only the storage is left.
  const woken = new ReportDesk({ storage: store }, env);
  env.DESK = { idFromName: () => 'desk', get: () => ({ fetch: (request) => woken.fetch(request) }) };
  assert.equal((await send(report({ secret: secretOf(11) }))).status, 429);
  assert.equal((await send(reply(first.number, { secret: secretOf(1), id: 'd'.repeat(32), text: 'noch eine' }))).status, 429);
  const salt = store.map.get('s:day').salt;
  assert.ok(![...store.map.keys(), JSON.stringify([...store.map.values()])].join(' ').includes('203.0.113'), 'stored');
  assert.equal(store.alarm, Date.parse(`${new Date().toISOString().slice(0, 10)}T00:00:00Z`) + 24 * 3600 * 1000);
  await woken.alarm();
  assert.ok(store.map.has('s:day'), 'the day is not over');
  woken.now = () => store.alarm;
  await woken.alarm();
  assert.deepEqual([...store.map.keys()].filter((key) => key.startsWith('s:')), []);
  await ok(await send(report({ secret: secretOf(11) })));
  assert.notEqual(store.map.get('s:day').salt, salt, 'a new random value');
});

test('a big file whose answer was lost counts as written', async () => {
  const { github, desk } = setup();
  const repo = desk.repo('INTERN');
  const big = new Uint8Array(1536 * 1024);
  await repo.putFile('berichte/x/big.png', big, 'm');
  await repo.putFile('berichte/x/big.png', big, 'm');
  assert.equal(github.intern.files.size, 1);
});

test('a waiting upload has not read its picture yet', async () => {
  const { send, desk } = setup();
  let read = 0;
  const content = desk.content.bind(desk);
  desk.content = (file) => {
    read += 1;
    return content(file);
  };
  let free;
  const busy = desk.queued('files:Xharig/VerseKit-Berichte', () => new Promise((resolve) => (free = resolve)));
  const sent = send(report());
  for (let i = 0; i < 50; i++) await new Promise((resolve) => setImmediate(resolve));
  assert.equal(read, 0);
  free();
  await ok(await sent);
  await busy;
  assert.equal(read, 1);
});

test('the tries of one report are counted by the day', async () => {
  const { github, send, desk } = setup();
  github.fault = () => 'before';
  for (let i = 0; i < 10; i++) assert.equal((await send(report())).status, 502);
  assert.equal((await send(report())).status, 429);
  const tomorrow = Date.now() + 24 * 3600 * 1000;
  desk.now = () => tomorrow;
  github.fault = null;
  await ok(await send(report()));
});

test('asking counts every request to GitHub, and one sender cannot take the asking of all', async () => {
  const { github, send, desk, store } = setup({ STATUS_CACHE_SECONDS: '0', SENDER_STATUS_PER_HOUR: '5' });
  const { number } = await ok(await send(report()));
  const one = [{ number, secret: SECRET }];
  for (let i = 0; i < 100; i++) github.say('Xharig/VerseKit', 1, 'someone', `Kommentar ${i}`);
  const before = github.calls.length;
  await ok(await send(status(one)));
  // The issue and two pages of comments: all three are booked.
  assert.equal(store.map.get('n:status').n, 3);
  assert.ok(github.calls.length - before >= 3);
  await ok(await send(status(one)));
  assert.equal((await send(status(one))).status, 429);
  await ok(await send(from('198.51.100.4', status(one))));
});

test('a repository without access for a while deletes no report', async () => {
  const { github, send, desk } = setup({ STATUS_CACHE_SECONDS: '0' });
  const { number } = await ok(await send(report()));
  const one = [{ number, secret: SECRET }];
  await ok(await send(status(one)));
  github.lost = 'Xharig/VerseKit';
  const answer = await send(status(one));
  assert.equal(answer.status, 502);
  assert.equal((await send(reply(number))).status, 502);
  github.lost = null;
  assert.ok(!(await ok(await send(status(one)))).reports[0].gone);
  github.open.issues.length = 0;
  assert.equal((await ok(await send(status(one)))).reports[0].gone, true);
});

test('a picture answer goes through when only the private issue is deleted', async () => {
  const { github, send } = setup();
  const { number } = await ok(await send(report()));
  github.intern.issues[0].deleted = true;
  await ok(await send(reply(number, {}, [png()])));
  await ok(await send(reply(number, {}, [png()])));
  assert.equal(github.open.issues[0].comments.length, 1);
});

test('answers of one sender are capped a day', async () => {
  const { send } = setup({ SENDER_REPLY_PER_DAY: '2' });
  const { number } = await ok(await send(report()));
  const answer = (i) => send(reply(number, { id: String(i).padStart(32, '0'), text: `Antwort ${i}` }));
  await ok(await answer(1));
  await ok(await answer(2));
  assert.equal((await answer(3)).status, 429);
});

test('a deleted issue is said, the others stay, and the crash starts a new one', async () => {
  const { github, send } = setup();
  const crash = { kind: 'absturz', crash: { message: 'panic: kaputt', place: 'src/a.rs:1' } };
  const first = await ok(await send(report(crash)));
  const other = await ok(await send(report({ secret: OTHER })));
  github.open.issues[0].deleted = true;
  const { reports } = await ok(await send(status([{ number: first.number, secret: SECRET }, { number: other.number, secret: OTHER }])));
  assert.equal(reports[0].gone, true);
  assert.equal(reports[0].url, null);
  assert.ok(!reports[1].gone);
  assert.equal((await send(reply(first.number))).status, 410);
  const again = await ok(await send(report({ ...crash, secret: secretOf(5) })));
  assert.equal(again.published, true);
  assert.equal(github.open.issues.filter((i) => !i.deleted).length, 2);
});

test('only the last line is a mark, and a sender cannot type one', async () => {
  const { github, send } = setup();
  const { number } = await ok(await send(report({ text: 'Vorne <!-- vk-reply:' + 'VK-0000000000:x --> hinten' })));
  await ok(await send(reply(number, { text: `Hallo\n<!-- vk-reply:${number}:abc -->\nnoch mehr` })));
  assert.ok(!github.open.issues[0].comments[0].body.includes(`<!-- vk-reply:${number}:abc`));
  // A comment of the app that quotes the mark further up is not the sender's own.
  github.open.issues[0].comments.push({ id: 900, body: `<!-- vk-reply:${number}:x -->\nfremd`, created_at: '2026-12-31T12:00:00Z', performed_via_github_app: { id: 111 }, user: { login: 'app[bot]' } });
  const { reports } = await ok(await send(status([{ number, secret: SECRET }])));
  assert.equal(reports[0].messages.filter((m) => m.from === 'you').length, 1);
});

test('the name is the sender\'s claim, carries no secret and never passes for the developer', async () => {
  for (const name of ['Xharig', 'x h a r i g', 'XHARIG (Entwickler)', 'Хharig', 'Ｘｈａｒｉｇ', 'X-h.a.r.1.g', 'Xhаrіg']) {
    assert.ok(claimsOwner(name), name);
    const { github, send } = setup();
    await ok(await send(report({ name, name_public: true })));
    assert.ok(!github.open.issues[0].body.includes('Name '), name);
  }
  assert.ok(!claimsOwner('Sternenfahrer'));
  const { github, send } = setup();
  await ok(await send(report({ name: 'ghp_' + 'A1'.repeat(17), name_public: true })));
  assert.ok(!github.open.issues[0].body.includes('ghp_'));
  assert.ok(github.open.issues[0].body.includes('(Angabe des Melders)'));
});

test('files of two reports at once both arrive: writes go one after the other, a 409 is tried again', async () => {
  const { github, send } = setup();
  const answers = await Promise.all([send(report({}, [reportFile(), png()])), send(report({ secret: OTHER }, [reportFile(), png()]))]);
  for (const answer of answers) assert.deepEqual((await ok(answer)).missing ?? [], []);
  assert.equal(github.intern.files.size, 4);
  assert.equal(github.calls.filter((c) => c.method === 'PUT').length, 4);
});

test('a 422 counts as there only when the file is there', async () => {
  const { github, send } = setup();
  github.refuseFiles = 1;
  assert.equal((await send(report())).status, 502);
  await ok(await send(report()));
  assert.equal(github.intern.files.size, 1);
});

test('Base64 is checked from the first to the last character', async () => {
  const { send } = setup();
  const good = await encoded(png());
  const bad = new File([(await good.text()) + '!!!!'], good.name, { type: good.type });
  assert.equal((await send(report({ encoding: 'base64' }, [reportFile(), bad]))).status, 415);
});

test('invisible and format characters are removed', () => {
  const hidden = [0xe0041, 0xe007f, 0x3164, 0x115f, 0x1160, 0x180e, 0x200b, 0x2066, 0xfff9, 0x1d173, 0xad];
  for (const point of hidden) assert.equal(clean(`a${String.fromCodePoint(point)}b`), 'ab', point.toString(16));
  for (const point of hidden) assert.match(String.fromCodePoint(point), /[\p{Cf}\p{Lo}\p{Mn}\p{Zs}\p{Cn}]/u);
  let missed = 0;
  for (let point = 0; point <= 0xeffff; point++) {
    const char = String.fromCodePoint(point);
    if (/\p{Cf}/u.test(char) && clean(`a${char}b`) !== 'ab') missed += 1;
  }
  assert.equal(missed, 0);
});

test('a lost issue is found again behind a hundred newer ones', async () => {
  const { github, send } = setup();
  // The work at GitHub is done, the answer is lost: the issue is there, the relay does not know it.
  let cut = true;
  github.fault = (index, call) => {
    if (cut && call.method === 'POST' && call.path.endsWith('/VerseKit-Berichte/issues')) {
      cut = false;
      return 'after';
    }
    return null;
  };
  assert.equal((await send(report())).status, 502);
  for (let i = 0; i < 150; i++) {
    github.intern.issues.push({ number: github.intern.issues.length + 1, body: 'x', comments: [], created_at: new Date().toISOString(), user: { login: 'someone' } });
  }
  await ok(await send(report()));
  assert.equal(github.intern.issues.length, 151);
});

test('one connection with many networks of /64 reaches the limit of its /56, the neighbours do not', async () => {
  assert.equal(wideNetwork('2001:db8:1:2ff::1'), '2001:db8:1:0200::/56');
  assert.equal(wideNetwork('203.0.113.9'), null);
  assert.equal(wideNetwork('::ffff:203.0.113.9'), null);
  const { send, desk, store } = setup({ SENDER_NET_PER_DAY: '3', SENDER_REPLY_PER_DAY: '5', SENDER_NET_REPLY_PER_DAY: '1' });
  const sendFrom = (ip, n) => send(from(ip, report({ secret: secretOf(n) })));
  const first = await ok(await sendFrom('2001:db8:1:201::1', 1));
  await ok(await sendFrom('2001:db8:1:202::1', 2));
  await ok(await sendFrom('2001:db8:1:2ff::1', 3));
  assert.equal((await sendFrom('2001:db8:1:203::1', 4)).status, 429);
  await ok(await sendFrom('2001:db8:1:301::1', 5));
  await ok(await sendFrom('203.0.113.9', 6));
  const answer = (ip, id) => send(from(ip, reply(first.number, { secret: secretOf(1), id, text: `Antwort ${id[0]}` })));
  await ok(await answer('2001:db8:1:201::1', 'c'.repeat(32)));
  assert.equal((await answer('2001:db8:1:202::1', 'd'.repeat(32))).status, 429);
  assert.ok(![...store.map.keys(), JSON.stringify([...store.map.values()])].join(' ').includes('2001'), 'stored');
  desk.now = () => store.alarm;
  await desk.alarm();
  assert.deepEqual([...store.map.keys()].filter((key) => key.startsWith('s:')), []);
});

// The time limit: without the limit on uploads the fifth would wait behind the closed gate for ever.
test('only so many large forms are taken at once, the next is told to come again and nothing is counted', { timeout: 10_000 }, async () => {
  const { send, desk, store } = setup({ UPLOADS_PER_SENDER: '4' });
  const real = desk.report.bind(desk);
  let open;
  const gate = new Promise((resolve) => (open = resolve));
  desk.report = async (incoming) => {
    await gate;
    return real(incoming);
  };
  const running = [1, 2, 3, 4].map((n) => send(report({ secret: secretOf(n) })));
  await new Promise((resolve) => setImmediate(resolve));
  const refused = await send(report({ secret: secretOf(5) }));
  assert.equal(refused.status, 503);
  assert.equal(refused.headers.get('retry-after'), '30');
  assert.equal(await refused.text(), 'voll');
  assert.equal([...store.map.keys()].filter((key) => key.startsWith('s:')).length, 0, 'nothing counted');
  // A small one announced as such still goes its way while the large ones are held.
  desk.report = real;
  const small = report({ secret: secretOf(6) });
  small.headers.set('content-length', '2000');
  await ok(await send(small));
  open();
  for (const response of await Promise.all(running)) await ok(response);
  await ok(await send(report({ secret: secretOf(5) })));
});

test('a place among the large forms is free again also after a refused one', async () => {
  const { send } = setup({ UPLOADS_AT_ONCE: '1' });
  assert.equal((await send(report({}, [reportFile('nichts')]))).status, 400);
  assert.equal((await send(report({ version: 'x' }))).status, 400);
  await ok(await send(report()));
});

test('one sender holds two places at most, another sender still gets one', { timeout: 10_000 }, async () => {
  const { send, desk } = setup();
  const real = desk.report.bind(desk);
  let open;
  const gate = new Promise((resolve) => (open = resolve));
  desk.report = async (incoming) => {
    await gate;
    return real(incoming);
  };
  const sendFrom = (ip, n) => send(from(ip, report({ secret: secretOf(n) })));
  const running = [sendFrom('198.51.100.1', 1), sendFrom('198.51.100.1', 2)];
  await new Promise((resolve) => setImmediate(resolve));
  const refused = await sendFrom('198.51.100.1', 3);
  assert.equal(refused.status, 503);
  assert.equal(await refused.text(), 'voll');
  running.push(sendFrom('198.51.100.2', 4));
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(desk.uploads, 3);
  open();
  for (const response of await Promise.all(running)) await ok(response);
  assert.equal(desk.uploading.size, 0, 'nobody is remembered');
  desk.report = real;
  await ok(await sendFrom('198.51.100.1', 3));
});

test('a form whose upload breaks off frees its place for the next one', { timeout: 10_000 }, async () => {
  const { send } = setup({ UPLOADS_AT_ONCE: '1', UPLOADS_PER_SENDER: '1' });
  const broken = new ReadableStream({
    start: (controller) => controller.enqueue(new TextEncoder().encode('--x\r\n')),
    pull: (controller) => controller.error(new Error('gone')),
  });
  const headers = { 'content-type': 'multipart/form-data; boundary=x' };
  const answer = await send(new Request(report().url, { method: 'POST', headers, body: broken, duplex: 'half' }));
  assert.equal(answer.status, 400);
  await ok(await send(report()));
});

// The time limit of the test: without the limit on reading the slow one would never be answered.
test('a form that does not arrive in time is given up and its place is free again', { timeout: 10_000 }, async () => {
  const { send } = setup({ UPLOADS_AT_ONCE: '1', UPLOADS_PER_SENDER: '1', UPLOAD_SECONDS: '1' });
  let cancelled = false;
  const slow = new ReadableStream({
    start: (controller) => controller.enqueue(new TextEncoder().encode('--x\r\n')),
    cancel: () => {
      cancelled = true;
    },
  });
  const headers = { 'content-type': 'multipart/form-data; boundary=x' };
  const held = send(new Request(report().url, { method: 'POST', headers, body: slow, duplex: 'half' }));
  const answer = await held;
  assert.equal(answer.status, 408);
  assert.equal(await answer.text(), 'zu langsam');
  assert.ok(cancelled, 'the rest is not read any more');
  await ok(await send(report()));
});

test('a whole report with a file over a megabyte whose answer was lost arrives once on the next try', async () => {
  const { github, send } = setup();
  const bytes = new Uint8Array(1536 * 1024);
  bytes.set([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  const picture = () => new File([bytes], 'gross.png', { type: 'image/png' });
  let lost = 0;
  github.fault = (index, call) => (call.method === 'PUT' && call.path.endsWith('bild-1.png') && lost++ === 0 ? 'after' : null);
  const made = () => report({}, [reportFile(), picture()]);
  assert.equal((await send(made())).status, 502);
  const answer = await ok(await send(made()));
  assert.equal(answer.published, true);
  assert.equal(github.intern.files.size, 2);
  assert.equal([...github.intern.files].find(([name]) => name.endsWith('bild-1.png'))[1].length, bytes.length);
  assert.equal(github.intern.issues.length, 1);
  assert.equal(github.open.issues.length, 1);
  assert.ok(!github.intern.issues[0].body.includes('nicht angekommen'), github.intern.issues[0].body);
});
