// node --test web/play/records.test.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import { appendXlog, lastLines, readXlog } from './xlog.js';

test('the extended log keeps the newest whole lines that fit', () => {
  assert.equal(lastLines('a=1\nb=2\n', 20), 'a=1\nb=2\n');
  assert.equal(lastLines('a=1\nb=2\nc=3\n', 8), 'b=2\nc=3\n');
  assert.equal(lastLines('a=1\nb=2\nc=3\n', 6), 'c=3\n');
});

test("a game's line is added to what the browser keeps", () => {
  const stored = new Map();
  globalThis.localStorage = { getItem: (k) => stored.get(k) ?? null, setItem: (k, v) => stored.set(k, v) };
  appendXlog('version=5.0.1\tdeath=quit\n');
  appendXlog('version=5.0.1\tdeath=escaped\n');
  assert.equal(readXlog().split('\n').length, 3);
});
