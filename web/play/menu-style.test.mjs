// node --test web/play/menu-style.test.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import { dressOf, dressedLine, dressedRoles, shifted } from './menu-style.js';
const ROLE = { text: 0, color: 16 }; // strings.js

const item = { symbol: [')', 6], style: [1, 7] };

test('the symbol takes the dash, the colour starts at the words', () => {
  const d = dressOf('a - a dagger', item, 2, 4);
  assert.equal(dressedLine('a - a dagger', d), 'a <span class="k6">)</span> <span class="k1 c-pet">a dagger</span>');
});

test('a ticked row keeps its mark, a plain line has no dress', () => {
  const d = dressOf('a * a dagger', item, 2, 4);
  assert.equal(d.symbol, null);
  assert.equal(dressOf('a - a dagger', {}, 2, 4), null);
});

test('the pixel view gives the words and the symbol C\'s colours', () => {
  const line = '  а - ніж';
  const d = shifted(dressOf('а - ніж', { symbol: [')', 6], style: [12, 0] }, 2, 4), 2);
  const { shown, roleAt } = dressedRoles(line, d, ROLE);
  assert.equal(shown, '  а ) ніж');
  assert.deepEqual([0, 4, 6].map(roleAt), [ROLE.text, ROLE.color + 6, ROLE.color + 12]);
});
