// The hero's name on the start screen (C `askname`), over the real engine (web/pkg, built by
// build-web.sh).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setup } from './flows.mjs';

const { wasm, state } = await setup('en');
const choice = await import('./choice.js');
const name = await import('./name.js');

const screen = () => choice.choiceLines().join('\n');
const keys = (...all) => all.forEach((k) => choice.choiceKey(k));
const forget = () => {
  localStorage.setItem('nethacked.name', '');
  choice.choiceDrop();
};
const statusName = (s) => {
  try {
    return JSON.parse(s.statusJson(false, false)).name;
  } finally {
    s.free();
  }
};

test('a player without a name is asked before the choice', () => {
  forget();
  assert.match(screen(), /Who are you\? /);
  assert.ok(choice.choiceBegun(), 'the hall waits');
  assert.deepEqual(choice.choiceBarData(), { typing: '' });
  keys(...'7 of,Жx', 'Backspace');
  assert.match(screen(), /Who are you\? __of_Ж/);
  keys('Escape');
  assert.match(screen(), /Enter a name for your character\.\.\.\n\s*Who are you\? $/m);
});

test('an empty answer, and a suffix alone, ask again', () => {
  forget();
  keys('Enter');
  assert.match(screen(), /Enter a name for your character/);
  keys(...'-Rog', 'Enter');
  assert.match(screen(), /Who are you\? /);
  assert.equal(name.keptName(), '');
});

test('the name is kept with its suffixes and the hero carries it', () => {
  forget();
  keys(..."Мар'яна-Val", 'Enter');
  assert.equal(localStorage.getItem('nethacked.name'), 'Мар_яна-Val');
  choice.choiceDrop();
  assert.match(screen(), /& - Name: Мар_яна-Val/);
  assert.doesNotMatch(screen(), /Who are you/);
  const row = choice.choiceLines().findIndex((l) => l.includes('& - Name'));
  assert.equal(choice.choiceTapKey(row), '&');
  assert.equal(statusName(choice.heroSession('valkyrie')), 'Мар_яна');
});

test('& changes the name; Escape on an empty line leaves it', () => {
  localStorage.setItem('nethacked.name', 'Ann');
  choice.choiceDrop();
  keys('&', 'x', 'Escape', 'Escape');
  assert.equal(name.keptName(), 'Ann');
  assert.ok(!choice.choiceBegun());
  keys('&', ...'Боб', 'Enter');
  assert.equal(name.keptName(), 'Боб');
});

test("a portrait's role stands over the name's suffix", () => {
  const status = (role) => {
    const s = choice.heroSession(role);
    try {
      return JSON.parse(s.sceneJson(false, false)).hud.status.join(' ');
    } finally {
      s.free();
    }
  };
  localStorage.setItem('nethacked.name', 'Bo-Rog');
  assert.match(status('wizard'), /Evoker/);
});

test('the saved games wait under the question', () => {
  localStorage.setItem('nethacked.save.Old', 'AA==');
  Object.keys = ((keys) => (o) => (o === localStorage ? ['nethacked.save.Old'] : keys(o)))(Object.keys);
  forget();
  const lines = choice.choiceLines();
  const row = lines.findIndex((l) => l.includes('1 - Continue: Old'));
  assert.ok(row > 0, screen());
  assert.equal(choice.choiceTapKey(row), '1');
  assert.ok(choice.savesOpen());
  keys('a');
  assert.ok(!choice.savesOpen(), 'a digit is a letter of the name then');
});

test('the question is in the language of the page', () => {
  assert.deepEqual(JSON.parse(wasm.asknameTextsJson('uk')), ['Хто ви? ', "Введіть ім'я свого персонажа..."]);
  assert.equal(state.session ?? null, null);
});
