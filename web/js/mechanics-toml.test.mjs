// node --test web/js/mechanics-toml.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { parseMechanics, setMechanic } from './mechanics-toml.js';

const TEXT = '# mine\n[prices]\n# a third\noffered = { num = 1, den = 3 } # low\n\n[prayer]\ntimeout_at_start = 600\n';

test('numbers, switches and tables are read', () => {
  const { values, lossy } = parseMechanics(`${TEXT}\n[comfort]\nexplore = true\n`);
  assert.equal(lossy, false);
  assert.deepEqual(values, { prices: { offered: { num: 1, den: 3 } }, prayer: { timeout_at_start: 600 }, comfort: { explore: true } });
});

test('a change rewrites its line alone', () => {
  assert.equal(setMechanic(TEXT, 'prices', 'offered', { num: 2, den: 5 }), TEXT.replace('num = 1, den = 3', 'num = 2, den = 5'));
});

test("the original's value takes its line out, and a commented line stays", () => {
  assert.equal(setMechanic(TEXT, 'prayer', 'timeout_at_start', 300, true), TEXT.replace('timeout_at_start = 600\n', ''));
  assert.equal(setMechanic(TEXT, 'prayer', 'never_there', 1, true), TEXT);
  assert.equal(setMechanic(TEXT, 'prices', 'offered', { num: 1, den: 2 }, true), TEXT.replace('den = 3', 'den = 2'));
  const above = '[prayer]\n# kinder\ntimeout_at_start = 299\nother = 1\n';
  assert.equal(setMechanic(above, 'prayer', 'timeout_at_start', 300, true), above.replace('299', '300'));
});

test('a new value joins its group, and a new group the end', () => {
  const more = setMechanic(TEXT, 'prices', 'price_per_enchantment', 20);
  assert.equal(more, TEXT.replace('# low\n', '# low\nprice_per_enchantment = 20\n'));
  assert.equal(setMechanic(TEXT, 'comfort', 'explore', true), `${TEXT}\n[comfort]\nexplore = true\n`);
  assert.equal(setMechanic('', 'comfort', 'explore', true), '[comfort]\nexplore = true\n');
});

test('the same name in another group is another value', () => {
  const two = '[a]\nx = 1\n[b]\nx = 2\n';
  assert.equal(setMechanic(two, 'b', 'x', 3), '[a]\nx = 1\n[b]\nx = 3\n');
});

for (const [label, text] of [
  ['a value before any group', 'explore = true'],
  ['a dotted key', '[prices]\noffered.num = 1'],
  ['an array', '[prices]\noffered = [1, 2]'],
  ['a table over two lines', '[prices]\noffered = { num = 1,\nden = 3 }'],
  ['a nested header', '[prices.offered]\nnum = 1'],
  ['an underscore number', '[prayer]\ntimeout_at_start = 1_000'],
  ['a group twice', '[prayer]\n[prayer]'],
  ['a name twice', '[prayer]\na = 1\na = 2'],
  ['a string', '[prayer]\na = "1"'],
]) test(`left to the raw mode: ${label}`, () => assert.equal(parseMechanics(text).lossy, true));

test('the form can keep every pack of the repository', () => {
  const root = new URL('../../packs/examples/', import.meta.url);
  for (const dir of fs.readdirSync(root)) {
    const file = new URL(`${dir}/mechanics.toml`, root);
    if (fs.existsSync(file)) assert.equal(parseMechanics(fs.readFileSync(file, 'utf8')).lossy, false, dir);
  }
});
