// node --test web/play/pack-restore.test.mjs  (needs web/pkg: scripts/build-web.sh)
// Continuing a saved game of a rule pack from the start screen, through play.js's own keys.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { registerHooks } from 'node:module';
import test from 'node:test';
import { setup } from './flows.mjs';

const fp = `
  export const fpHallShown = () => false;
  export const fpHallKey = () => false, fpDying = () => false;
  export const fpKey = () => null;
  export const fpShows = () => null;
  export const fpLetters = () => null;
  export const fpCommand = (cmd, run) => run();
  export const fpHurry = () => {}, fpSmall = () => {}, fpStart = () => {}, fpSync = () => {}, fpToggle = () => {};
`;
registerHooks({
  resolve: (specifier, context, next) => (specifier === './fp.js'
    ? { url: `data:text/javascript,${encodeURIComponent(fp)}`, shortCircuit: true }
    : next(specifier, context)),
});

const { state, wasm } = await setup('en');
globalThis.localStorage = Object.create(Object.defineProperties({}, {
  getItem: { value(k) { return this[k] ?? null; } },
  setItem: { value(k, v) { this[k] = String(v); } },
  removeItem: { value(k) { delete this[k]; } },
}));
localStorage.setItem('nethacked.name', 'Tester');
const keydown = [];
globalThis.window.addEventListener = (type, run) => type === 'keydown' && keydown.push(run);
globalThis.fakeTerm.focus = () => {};
await import('./play.js');
const { saves, writeSave } = await import('./saves.js');
const { choiceDrop } = await import('./choice.js');

const press = (key) => keydown.forEach((run) => run({ key, code: '', target: { id: '', closest: () => null }, preventDefault() {} }));
// the pack is read before the game goes on
const taken = async () => {
  for (let i = 0; i < 1000 && state.mode === 'pick' && !state.pickMessage; i++) await new Promise(setImmediate);
};

const packFile = (name) => new URL(`../packs/${name}`, import.meta.url);

// A save of a game on `pack` under 'Tester', and the start screen again.
function saved(pack) {
  const s = wasm.WasmGameSession.newWithPack(12n, 'valkyrie', 'human', 'Tester', pack);
  s.startClockJson(0);
  const out = JSON.parse(s.command_json('"save"', JSON.stringify([{ YesNo: 'y' }]), 80));
  assert.equal(writeSave('Tester', Uint8Array.from(out.reply.Saved.bytes)), null);
  Object.assign(state, { mode: 'pick', session: null, messages: [], pickMessage: '' });
  choiceDrop();
}

test('a saved game of a bundled pack goes on under that pack', async () => {
  const pack = wasm.WasmPack.fromNhpack(fs.readFileSync(packFile('hard-mode.nhpack')));
  saved(pack);
  press('1');
  await taken();
  assert.equal(state.pickMessage, '');
  assert.equal(state.session.rulesetHash(), pack.hash());
  assert.equal(state.packLabel, 'hard-mode');
  assert.deepEqual(saves(), []);
});

test('without its pack the line names the pack and the version, and the save stays', async () => {
  const sources = packFile('hard-mode/');
  const files = Object.fromEntries(fs.readFileSync(new URL('files.txt', sources), 'utf8').split('\n')
    .map((f) => f.trim()).filter(Boolean).map((f) => [f, fs.readFileSync(new URL(f, sources), 'utf8')]));
  files['pack.toml'] = files['pack.toml'].replace('"hard-mode"', '"my-own"');
  saved(wasm.WasmPack.fromFiles(JSON.stringify(files)));
  press('1');
  await taken();
  assert.match(state.pickMessage, /needs the rule pack "my-own", version 0\.1\.0; here: the original rules/);
  assert.equal(state.mode, 'pick');
  assert.deepEqual(saves(), ['Tester']);
});
