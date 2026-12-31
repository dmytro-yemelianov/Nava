// node --test web/js/pack-open.test.mjs (after scripts/build-web.sh)
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import init, * as wasm from '../pkg/nethacked_wasm.js';
import { openSelection, refusedHtml } from './pack-open.js';

await init({ module_or_path: readFileSync(new URL('../pkg/nethacked_wasm_bg.wasm', import.meta.url)) });

const sources = { 'pack.toml': 'id = "old"\nname = "Old"\nversion = "0.1.0"\nbase = "vanilla"\ndescription = ""\n' };
const build = (files) => wasm.WasmPack.fromFiles(JSON.stringify(files));

// a stored bundle of an older format, as v1.1 saved it
function oldBundle() {
  const text = new TextDecoder().decode(build(sources).nhpackBytes());
  const old = text.replace(/"format": \d+/, '"format": 2');
  assert.notEqual(old, text);
  return new TextEncoder().encode(old);
}

const store = {
  openPack: async (w) => w.WasmPack.fromNhpack(oldBundle()),
  getSources: async () => ({ ...sources }),
};
const entry = { key: 'stored:old', title: 'Old', version: '0.1.0', origin: 'stored', hasSources: true };
const stateOf = () => ({ wasm, entries: [entry], key: 'vanilla', pack: wasm.WasmPack.vanilla(), sources: null });

test('a refused bundle says why, keeps no key and leaves its sources', async () => {
  const state = stateOf();
  const answer = await openSelection(state, entry.key, store);
  assert.match(answer.error, /format version 2/);
  assert.equal(state.key, null);
  assert.equal(state.pack, null);
  assert.deepEqual(state.sources, sources);
  assert.match(refusedHtml(answer.entry, !!state.sources, String), /id="act-delete"[^>]*>Delete</);
  // Save from Edit builds it again, into a bundle that opens
  const again = wasm.WasmPack.fromNhpack(build(state.sources).nhpackBytes());
  assert.equal(JSON.parse(again.manifestJson()).id, 'old');
});

test('a bundle that opens sets the key', async () => {
  const state = stateOf();
  const opens = { ...store, openPack: async () => build(sources) };
  const answer = await openSelection(state, entry.key, opens);
  assert.equal(answer.error, undefined);
  assert.equal(state.key, entry.key);
  assert.deepEqual(state.sources, sources);
});
