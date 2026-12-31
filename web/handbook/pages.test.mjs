// node --test web/handbook/pages.test.mjs
// The terminal's handbook (crates/nava-handbook/src/book) shows these pages too:
// tests/book.rs holds its text to the same digests. PAGES_WRITE=1 writes them anew;
// PAGES_DUMP=<folder> puts the text itself there, for a diff of the two.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { buildDb } from './data.js';
import { entryModel } from './model.js';
import { parseHash } from './route.js';
import { search } from './search.js';
import { FILE, wordsFile } from '../../scripts/handbook-words.mjs';

const DIGESTS = new URL('../../crates/nava-handbook/tests/pages.sha256', import.meta.url);
const db = buildDb((name) => JSON.parse(readFileSync(new URL(name, import.meta.url))));

function part(p) {
  if (typeof p === 'string') return p;
  const { kind, id } = parseHash(p.href);
  return `[${p.text}](${kind}/${id})`;
}
const line = (parts) => parts.map(part).join('');

function section(s, depth) {
  return [
    `${'='.repeat(depth)} ${s.title}`,
    ...(s.note ? [`! ${s.note}`] : []),
    ...(s.rows ?? []).map((r) => `${r.label}: ${line(r.parts)}`),
    ...(s.list ?? []).map((l) => `- ${line(l)}`),
    ...(s.sections ?? []).flatMap((inner) => section(inner, depth + 1)),
  ];
}

function page(kind, id, lang) {
  const m = entryModel(db, kind, id, lang);
  const head = [`# ${kind}/${id}`, m.title, m.other.text, m.glyph ?? '', m.color ?? ''].join('|');
  return [head, ...m.sections.flatMap((s) => section(s, 1))];
}

const QUERIES = ['', 'long', 'sword', 'dragon scale', 'меч', "м'яс", 'М’ЯС', 'of', 'глибина 1', 'xyzzy'];

function found(lang) {
  return QUERIES.flatMap((q) => ['', 'item', 'monster', 'artifact', 'level'].map((kind) => {
    const ids = search(db.entries, q, kind, lang).map((e) => `${e.kind}/${e.id}`);
    return `${q}|${kind}: ${ids.join(' ')}`;
  }));
}

function texts() {
  const all = {};
  for (const lang of ['en', 'uk']) {
    for (const kind of ['item', 'monster', 'artifact', 'level', 'depth']) {
      const ids = db.entries.filter((e) => e.kind === kind).map((e) => e.id);
      all[`${kind}.${lang}`] = ids.flatMap((id) => page(kind, id, lang));
    }
    all[`search.${lang}`] = found(lang);
  }
  return Object.entries(all).map(([name, lines]) => [name, `${lines.join('\n')}\n`]);
}

test('the words the terminal shows are the ones of strings.js', () => {
  assert.equal(readFileSync(FILE, 'utf8'), wordsFile(), 'run node scripts/handbook-words.mjs --write');
});

test('the pages have the text that the terminal is held to', () => {
  const digests = texts().map(([name, text]) => {
    if (process.env.PAGES_DUMP) writeFileSync(`${process.env.PAGES_DUMP}/${name}.js.txt`, text);
    return `${createHash('sha256').update(text).digest('hex')}  ${name}\n`;
  }).join('');
  if (process.env.PAGES_WRITE) writeFileSync(DIGESTS, digests);
  assert.equal(digests, readFileSync(DIGESTS, 'utf8'), 'PAGES_WRITE=1, then cargo test -p nava-handbook --test book');
});
