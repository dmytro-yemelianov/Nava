// node --test web/play/standing.test.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import { register } from 'node:module';

const stub = (body) => `data:text/javascript,${encodeURIComponent(body)}`;
register(stub(`export async function resolve(s, c, next) {
  const stubs = { './env.js': 'export const canvas={},term={},pixel=null;', './state.js': 'export const state={};', './cells.js': 'export const cellBox=()=>({});', './strings.js': 'export const COLS=80;' };
  return s in stubs ? { url: 'data:text/javascript,' + encodeURIComponent(stubs[s]), shortCircuit: true } : next(s, c);
}`));
const { standingLines, refusal } = await import('./standing.js');

test('the list scrolls by its own pages', () => {
  const slots = ['a - one', '', 'c - two', 'd - three'];
  assert.deepEqual(standingLines({ slots, page: 0 }, 2), ['a - one', 'c - two']);
  assert.deepEqual(standingLines({ slots, page: 1 }, 2), ['d - three']);
  assert.deepEqual(standingLines({ slots, page: 2 }, 2), ['a - one', 'c - two']);
});

test('a window with no room beside the picture is refused', () => {
  const rect = { width: 800, height: 480 };
  assert.equal(refusal(240, rect, { w: 10, h: 20 }), null);
  assert.deepEqual(refusal(0, rect, { w: 10, h: 20 }), ['24x104', '24x80']);
});
