import { test } from 'node:test';
import assert from 'node:assert/strict';
import { withEffects, withMarks } from './effects.js';

const blank = () => Array.from({ length: 21 }, () => Array.from({ length: 80 }, () => [' ', 'Blank', 8, false]));
const ray = (ch) => ({ ch, kind: 'Zap', color: 9, pet: false });
const at = (x, y) => ({ x, y });

test('a ray square replaces the map cell, in order, and the map is left alone', () => {
  const rows = blank();
  const session = { effects_json: () => JSON.stringify([{ Ray: { squares: [[at(3, 2), ray('-')], [at(4, 2), ray('-')]] } }]) };
  const out = withEffects(rows, session);
  assert.deepEqual(out[2][3], ['-', 'Zap', 9, false]);
  assert.deepEqual(out[2][4], ['-', 'Zap', 9, false]);
  assert.equal(rows[2][3][1], 'Blank');
});

test('an effect of another variant with squares is drawn the same', () => {
  const session = { effects_json: () => JSON.stringify([{ Explosion: { squares: [[at(1, 1), ray('*')]] } }]) };
  assert.equal(withEffects(blank(), session)[1][1][0], '*');
});

test('no effects, or a session without them, leaves the screen as it is', () => {
  const rows = blank();
  assert.equal(withEffects(rows, { effects_json: () => '[]' }), rows);
  assert.equal(withEffects(rows, {}), rows);
});

test('a page that asks for less motion tells the session, and gets no effect', () => {
  const before = globalThis.window;
  for (const less of [true, false]) {
    let told = null;
    globalThis.window = { matchMedia: (q) => ({ matches: less && q === '(prefers-reduced-motion: reduce)' }) };
    withEffects(blank(), { setLessMotion: (v) => (told = v), effects_json: () => '[]' });
    assert.equal(told, less);
  }
  globalThis.window = before;
});

test('a marked square has the mark behind it, or the symbol over it', () => {
  const squares = [at(2, 1)];
  const rows = blank();
  assert.deepEqual(withMarks(rows, { symbol: null, squares })[1][2], [' ', 'Blank', 8, false, true]);
  const goodpos = { ch: '$', kind: 'Zap', color: 12, pet: false };
  assert.deepEqual(withMarks(rows, { symbol: goodpos, squares })[1][2], ['$', 'Zap', 12, false]);
  assert.equal(withMarks(rows, { symbol: null, squares: [] }), rows);
  assert.equal(rows[1][2].length, 4, 'the map is left alone');
});
