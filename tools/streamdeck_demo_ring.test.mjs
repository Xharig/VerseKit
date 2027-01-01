// VerseKit — companion for Star Citizen.
// Copyright (C) 2026 Xharig
//
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

// The ring of the quantum key in the demo of the website, read from assets/deck/demo.js.
// Run: node --test tools/streamdeck_demo_ring.test.mjs

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const root = new URL('../', import.meta.url);
const read = (name) => readFileSync(new URL(name, root), 'utf8');

const found = read('assets/deck/demo.js').match(/const teil=(.+?);return/);
assert.ok(found, 'the part of the ring that is drawn stands in the function quant');
const part = new Function('n', 'v', `return ${found[1]};`);
const near = (a, b, what) => assert.ok(Math.abs(a - b) < 1e-9, `${what}: ${a} is not ${b}`);

test('the ring empties on the way from full to nothing without a jump', () => {
  near(part('unterwegs', 0), 1, 'full at the start of the jump');
  near(part('unterwegs', 1), part('gleich da', 0), 'no jump from one step to the next');
  near(part('gleich da', 1), 0, 'empty on arrival');
  for (const step of ['unterwegs', 'gleich da']) {
    for (let n = 1; n <= 100; n++) assert.ok(part(step, n / 100) < part(step, (n - 1) / 100), `${step} at ${n} %`);
  }
});

test('the ring shows the share of the time the key names', () => {
  for (const v of [0, 0.25, 0.5, 0.9]) near(part('unterwegs', v), (154 - 134 * v) / 154, `at ${v}`);
});

test('the other steps fill and cool down as before', () => {
  assert.equal(part('aus', 0.5), 0);
  assert.equal(part('lädt', 0.3), 0.3);
  assert.equal(part('kühlt ab', 0.3), 0.7);
});

test('both pages load the same version of the script', () => {
  const version = (page) => read(page).match(/demo\.js\?v=(\d+)/)[1];
  assert.equal(version('streamdeck/demo/index.html'), version('en/streamdeck/demo/index.html'));
});
