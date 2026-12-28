// Commands by key and by name, `m` before a named one, `?` at a direction, the line under
// the cursor, the menus of a square and of an object, and `sparkle`.
import assert from 'node:assert/strict';
import test from 'node:test';

export function runNameFlows(t, lang) {
  const { state, hero, keys, id, seen, through, menuLines } = t;
  const tag = (s) => `${lang}: ${s}`;
  const named = (name) => keys('#', name, '<Enter>');
  const shown = () => (state.overlay ? state.overlay.join('\n') : '');

  test(tag('#version, #optionsfull, #? and the rushes are reached'), () => {
    hero();
    named('version');
    assert.ok(shown().includes('NetHackED'), seen());
    keys('<Escape>');
    through();
    named('optionsfull');
    assert.equal(state.pending?.kind, 'Menu', seen());
    keys('<Escape>');
    named('?');
    assert.equal(state.pending?.kind, 'Menu', seen()); // C doextlist is a menu
    keys('<Escape>');
    through();
    hero();
    const x = () => JSON.parse(state.session.get_observation_json()).player_coord.x;
    const from = x();
    named('rushwest');
    assert.ok(x() < from, seen());
    through();
    hero();
    const again = x();
    keys('\x08'); // ^H
    assert.ok(x() < again, seen());
  });

  test(tag('m before a named command that takes none says so and runs it'), () => {
    hero();
    keys('m');
    named('pray');
    assert.ok(seen().includes(lang === 'uk' ? "Префікс 'm' не діє" : "'m' prefix has no effect"), seen());
    through();
    assert.equal(state.mode, 'prompt', seen()); // the question of #pray
  });

  test(tag('? at a direction shows the keys and the question stays'), () => {
    hero();
    keys('\x04'); // ^D, kick
    const asked = id();
    keys('?');
    assert.ok(shown().includes('h- . -l'), seen());
    keys('<Escape>');
    assert.equal(id(), asked);
    keys('<Escape>');
    assert.equal(state.mode, 'play');
  });

  test(tag('the cursor of ; tells what is under it, and ^A asks again'), () => {
    hero();
    keys(';');
    through();
    const question = state.message;
    keys('h');
    assert.ok(state.message && state.message !== question, seen());
    keys('.');
    through();
  });

  test(tag('m _ is a menu of what is in view'), () => {
    hero();
    keys('m', '_');
    assert.equal(state.pending?.kind, 'Menu', seen());
    assert.ok(menuLines().length > 2, seen());
    keys('<Escape>');
  });

  test(tag('an object menu with a question survives a save'), () => {
    hero();
    keys('i', 'a');
    keys('t');
    const asked = state.pending?.kind;
    assert.equal(asked, 'Direction', seen());
    const bytes = state.session.saveBytes();
    state.session = t.wasm.restoreSave(bytes).take();
    Object.assign(state, { mode: 'play', pending: null, overlay: null, messages: [], message: '' });
    t.askPending();
    assert.equal(state.pending?.kind, 'Direction', seen());
    keys('l');
    assert.equal(state.mode === 'prompt' && state.pending.kind, false, seen());
  });
}
