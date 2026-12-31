// node --test web/js/pack-strings.test.mjs   (after scripts/build-web.sh, for the schema and pkg/)
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { WORDS, otherLanguage, packTitle } from './pack-strings.js';
import { GROUPS, ROWS, PARTS } from './pack-words-mechanics.js';
import { mechanicsGroups } from './mechanics-form.js';
import { pairNames } from './pack-names.js';
import { FILE, wordsFile } from '../../scripts/pack-words.mjs';

const read = (path) => fs.readFileSync(new URL(path, import.meta.url), 'utf8');
const json = (path) => JSON.parse(read(path));

test('both languages have the same words', () => {
  const shape = (w, at = '') => Object.entries(w).flatMap(([k, v]) => (v && typeof v === 'object' ? shape(v, `${at}${k}.`) : [`${at}${k}:${typeof v}`]));
  // the English column names and pack names are those of the files themselves
  const common = ({ column, value, packs, ...rest }) => shape(rest).sort();
  assert.deepEqual(common(WORDS.uk), common(WORDS.en));
});

test('every word that the markup asks for is there', () => {
  const asked = [...read('../packs.html').matchAll(/data-t="(\w+)"[^>]*>([^<\n]*)/g)];
  assert.ok(asked.length > 15);
  for (const [, key, text] of asked) assert.equal(text, WORDS.en.page[key], key);
});

test('the packs have the names of the start screen', () => {
  const start = read('../play/strings.js');
  const ids = Object.entries(WORDS.uk.packs);
  assert.equal(ids.length, 6);
  for (const [id, { name }] of ids) assert.match(start, new RegExp(`'?${id}'?: \\{ name: '«${name}»'`), id);
  assert.equal(packTitle({ origin: 'bundled', id: 'gentle', title: 'Gentle' }, WORDS.uk), 'Лагідна гра');
  assert.equal(packTitle({ origin: 'stored', id: 'gentle', title: 'Gentle, mine' }, WORDS.uk), 'Gentle, mine');
});

test('every group, number and part of the schema has its Ukrainian', () => {
  const schema = json('../packs/schema/mechanics.schema.json');
  const groups = mechanicsGroups(schema, 'uk');
  const rows = groups.flatMap((g) => g.rows.map((r) => `${g.name}.${r.name}`));
  assert.ok(rows.length >= 38);
  assert.deepEqual(rows.sort(), Object.keys(ROWS).sort());
  assert.deepEqual(groups.map((g) => g.name).sort(), Object.keys(GROUPS).sort());
  const parts = groups.flatMap((g) => g.rows.flatMap((r) => Object.keys(r.limits))).filter(Boolean);
  assert.deepEqual([...new Set(parts)].sort(), Object.keys(PARTS).sort());
  for (const g of groups) for (const r of g.rows) assert.match(r.about, /[а-яіїєґ]/, r.name);
  assert.equal(mechanicsGroups(schema, 'en')[0].title, mechanicsGroups(schema, 'en')[0].name);
});

test('the editor of the terminal has these words', () => {
  assert.equal(fs.readFileSync(FILE, 'utf8'), wordsFile(), 'run node scripts/pack-words.mjs --write');
});

test('every field that a form shows has its Ukrainian', () => {
  for (const table of ['monsters', 'items', 'roles']) {
    const defs = json(`../packs/schema/${table}.schema.json`).definitions;
    const fields = Object.keys(defs[Object.keys(defs).find((n) => /Patch$/.test(n))].properties);
    assert.deepEqual(fields.filter((f) => f !== 'new' && !WORDS.uk.column[f]), [], table);
  }
});

test('the other language keeps the pack', () => {
  assert.equal(otherLanguage('?pack=bundled%3Agentle', 'en'), '?pack=bundled%3Agentle&lang=uk');
  assert.equal(otherLanguage('?pack=bundled%3Agentle&lang=uk', 'uk'), '?pack=bundled%3Agentle');
});

test('every monster, item and role of the original has a Ukrainian name', async () => {
  const wasm = await import('../pkg/nava_wasm.js');
  wasm.initSync({ module: fs.readFileSync(new URL('../pkg/nava_wasm_bg.wasm', import.meta.url)) });
  const vanilla = JSON.parse(wasm.WasmPack.vanilla().rulesetJson());
  const data = (f) => json(`../handbook/data/${f}.json`);
  const names = pairNames(vanilla, { ...data('monsters'), ...data('items'), ...data('artifacts'), roles: data('words').words.role });
  for (const table of ['monsters', 'items', 'roles']) {
    assert.ok(vanilla[table].length > 10);
    assert.deepEqual(vanilla[table].filter((r) => !names[table].has(r.name)).map((r) => r.name), [], table);
  }
  const said = (rows, key) => rows.filter((r) => !WORDS.uk.value[r[key]]).map((r) => r[key]);
  assert.deepEqual([...said(vanilla.monsters, 'alignment'), ...said(vanilla.monsters, 'size'), ...said(vanilla.items, 'class'), ...said(vanilla.roles, 'default_alignment')], []);
  assert.equal(names.monsters.get('jackal'), 'шакал');
  assert.equal(names.monsters.get('elf-lord'), 'ельф-шляхтич');
});
