// node --test web/play/rules.test.mjs
// The rules of the game to come, chosen on the start screen, over a stubbed wasm module.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'nh-rules-'));
fs.mkdirSync(path.join(dir, 'pkg'));
fs.writeFileSync(
  path.join(dir, 'pkg', 'nethacked_wasm.js'),
  "export default async () => {}; export const uiStringsJson = () => JSON.stringify({ role: {}, race: {} });" +
    "export const recordUpdate = (old, line) => old + line;",
);
const base = pathToFileURL(dir).href + '/';
globalThis.document = {
  querySelector: (sel) => (sel.includes('base') ? { content: base } : null),
  getElementById: () => null,
  documentElement: {},
};
globalThis.window = { addEventListener() {}, innerWidth: 800, innerHeight: 600 };
globalThis.location = { search: '' };
const stored = new Map();
globalThis.localStorage = { getItem: (k) => stored.get(k) ?? null, setItem: (k, v) => stored.set(k, v) };
// The part of IndexedDB that the store uses, over `kept`.
const kept = [];
const asked = (result) => { const r = { result }; queueMicrotask(() => r.onsuccess?.()); return r; };
globalThis.indexedDB = {
  open: () => asked({
    transaction: () => {
      const t = { objectStore: () => ({ getAll: () => ({ result: kept }), get: (k) => ({ result: kept.find((r) => r.key === k) }) }) };
      queueMicrotask(() => t.oncomplete());
      return t;
    },
  }),
};
const index = [{ id: 'comfort', title: 'Comfort', file: 'comfort.nhpack' }, { id: 'other', title: 'Other', file: 'other.nhpack' }];
let down = false;
globalThis.fetch = async (url) => ({
  ok: !down,
  status: down ? 503 : 200,
  json: async () => index,
  arrayBuffer: async () => new TextEncoder().encode(url.split('/').pop()).buffer,
});

const { listRules, nextRules, packBytes, rulesChosen, rulesId, rulesWords } = await import('./start.js');
const { STR } = await import('./strings.js');
const { keepScore, readRecord } = await import('./records.js');

test('the original is chosen first, and the packs follow in turn with their names', async () => {
  assert.equal(rulesWords(STR), null); // nothing to choose before the list is there
  await listRules();
  assert.equal(rulesChosen(), '');
  assert.equal(rulesWords(STR).name, 'the original');
  assert.equal(await packBytes(), null);
  nextRules();
  assert.equal(rulesChosen(), 'comfort');
  assert.equal(rulesWords(STR).name, 'Comfort');
  assert.match(rulesWords(STR).note, /explore/);
  assert.equal(new TextDecoder().decode(await packBytes()), 'comfort.nhpack');
  nextRules();
  assert.deepEqual(rulesWords(STR), { name: 'Other', note: '' });
  assert.equal(new TextDecoder().decode(await packBytes()), 'other.nhpack');
  nextRules();
  assert.equal(rulesChosen(), '');
});

test("a player's own packs follow, of each id the last saved, by the title it has", async () => {
  const own = (n, id, title, saved) => ({ key: `stored:sha256:${n}`, id, version: '0.1.0', title, hash: `sha256:${n}`, bytes: new Uint8Array([n]), saved });
  kept.push(own(1, 'mine', 'Mine, old', 10), own(2, 'mine', 'Mine', 20), own(3, 'long', 'L'.repeat(60), 5));
  await listRules();
  for (let i = 0; i < 3; i += 1) nextRules();
  assert.equal(rulesChosen(), 'stored:sha256:2');
  assert.equal(rulesId(), 'mine');
  assert.deepEqual(rulesWords(STR), { name: 'Mine', note: 'your own pack' });
  assert.deepEqual([...await packBytes()], [2]);
  nextRules();
  assert.equal([...rulesWords(STR).name].length, 32);
  nextRules();
  assert.equal(rulesChosen(), '');
  kept.length = 0;
  await listRules();
});

test('an error of the server is not kept as the pack', async () => {
  nextRules();
  down = true;
  await assert.rejects(packBytes(), /503/);
  down = false;
  assert.equal(new TextDecoder().decode(await packBytes()), 'comfort.nhpack');
  nextRules();
  nextRules();
});

test("each ruleset has its record and xlogfile, and the original's keys are as they were", () => {
  assert.equal(keepScore({ record_line: 'a\n', xlog_line: 'x\n' }), null);
  assert.equal(keepScore({ record_line: 'b\n', xlog_line: 'y\n' }, 'comfort-0123'), null);
  assert.deepEqual([...stored.keys()].sort(), ['nethacked.record', 'nethacked.record.comfort-0123', 'nethacked.xlog', 'nethacked.xlog.comfort-0123']);
  assert.equal(readRecord(), 'a\n');
  assert.equal(readRecord('comfort-0123'), 'b\n');
});
