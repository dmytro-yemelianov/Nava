// node --test web/play/yn-menu.test.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import { ynKey, ynLine } from './yn-menu.js';

// C win/tty/topl.c tty_yn_function
test('the line shows the choices and the default', () => {
  assert.equal(ynLine('Really?', { choices: 'yn', default: 'n' }), 'Really? [yn] (n) ');
  assert.equal(ynLine('Which ring?', { choices: 'rl' }), 'Which ring? [rl] ');
  assert.equal(ynLine('Adjust letter to what?', { choices: '' }), 'Adjust letter to what? ');
});

test('space, Enter and Escape answer as C does', () => {
  const ynq = { choices: 'ynq', default: 'n' };
  const yn = { choices: 'yn', default: 'y' };
  const rl = { choices: 'rl' };
  assert.deepEqual([' ', 'Enter', 'Escape'].map((k) => ynKey(k, ynq)), [{ YesNo: 'n' }, { YesNo: 'n' }, { YesNo: 'q' }]);
  assert.deepEqual([ynKey('Enter', yn), ynKey('Escape', yn)], [{ YesNo: 'y' }, { YesNo: 'n' }]);
  assert.deepEqual([ynKey(' ', rl), ynKey('Escape', rl), ynKey('x', rl), ynKey('R', rl)], ['Cancel', 'Cancel', null, { YesNo: 'r' }]);
});
