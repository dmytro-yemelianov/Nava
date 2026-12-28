// node --test web/play/restore-flows.test.mjs  (needs web/pkg: scripts/build-web.sh)
// Continuing a saved game from the start screen, through play.js's own keys.
import assert from 'node:assert/strict';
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
// the keys of the stored entries are what `Object.keys(localStorage)` lists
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
const seen = () => [...state.messages, state.message].join(' | ');
const read = () => { while (state.messages.length) press(' '); };

// A save of a game in `mode` under 'Tester', and the start screen again.
function saved(explore) {
  const s = wasm.WasmGameSession.new_with_pet(12n, 'valkyrie', 'human', 'Tester', 'cat');
  s.startClockJson(0);
  if (explore) {
    s.keepOptions('playmode:explore\n', false);
    s.startClockJson(0);
    s.command_json('"answer"', JSON.stringify([{ YesNo: 'y' }]), 80);
  }
  const out = JSON.parse(s.command_json('"save"', JSON.stringify([{ YesNo: 'y' }]), 80));
  assert.equal(writeSave('Tester', Uint8Array.from(out.reply.Saved.bytes)), null);
  state.mode = 'pick';
  state.session = null;
  state.messages = [];
  choiceDrop();
}

// GR39-12. C: allmain.c moveloop_preamble (`iflags.deferred_X`)
test("the start screen's explore mode is asked of a saved normal game", () => {
  saved(false);
  press('!');
  press('1');
  read();
  assert.match(seen(), /Do you want to enter explore mode\?/);
  assert.deepEqual(saves(), [], "a normal game's file is gone");
  press('!');
});

// GR39-13, GR39-14. C: unixmain.c wd_message, main
test('a restored explore game says so and asks about its file', () => {
  for (const [key, kept] of [['y', ['Tester']], ['n', []]]) {
    saved(true);
    assert.deepEqual(saves(), ['Tester']);
    press('1');
    assert.match(seen(), /non-scoring explore\/discovery mode\./);
    read();
    assert.equal(state.mode, 'keep', seen());
    assert.match(state.message, /Do you want to keep the save file\? \[yn\] \(n\)/);
    press('x');
    assert.equal(state.mode, 'keep', 'another key asks on');
    press(key);
    assert.deepEqual(saves(), kept, key);
    read();
    assert.equal(state.mode, 'play', seen());
  }
});

// GR39-21. C: options.c ask_do_tutorial (`OPTIONS=!tutorial`); the page's key is `^`
test('the start screen turns the question of the tutorial off and on', async () => {
  const { storedOptions, tutorialAsked } = await import('./options.js');
  localStorage.setItem('nethacked.options', 'autopickup\n');
  state.mode = 'pick';
  state.session = null;
  choiceDrop();
  press('^');
  assert.equal(storedOptions(), 'autopickup\n!tutorial\n');
  const asked = () => {
    const c = new wasm.WasmChoice(12n, 'Tester', 'cat', 'en', 'valkyrie');
    c.key('a');
    c.setOptions(storedOptions());
    const s = c.intoSession();
    s.startClockJson(0);
    return s.pendingQuestionJson();
  };
  assert.doesNotMatch(asked(), /tutorial/);
  press('^');
  assert.ok(tutorialAsked());
  assert.match(asked(), /Press \^ on the start screen to skip this query\./);
});
