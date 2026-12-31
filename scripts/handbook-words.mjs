// The page's words as plain data, for the handbook of the terminal (crates/nava-handbook):
// a word that takes values becomes a template, `{0}` for its first and so on.
//   node scripts/handbook-words.mjs --write
// web/handbook/words.test.mjs keeps the file and strings.js together.
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { UI } from '../web/handbook/strings.js';

export const FILE = fileURLToPath(new URL('../crates/nava-handbook/data/page-words.json', import.meta.url));

// The words whose text depends on more than the place of a value.
const BASIS = ['levels', 'role', 'branch', 'first', 'last', 'rare'];
const SPECIAL = {
  basis: (f) => ({ basis: f(Object.fromEntries(BASIS.map((k, i) => [k, `{${i}}`]))) }),
  enchant: (f) => ({ enchant: f('{0}'), enchantNone: f(0) }),
  assumptions: (f) => (f.length ? { assumptions: f('{0}'), assumptionsAtFirst: f() } : { assumptions: f() }),
};

function plain(words) {
  const out = {};
  for (const [key, value] of Object.entries(words)) {
    if (typeof value === 'function') {
      const made = SPECIAL[key]?.(value) ?? { [key]: value(...Array.from({ length: value.length }, (_, i) => `{${i}}`)) };
      Object.assign(out, made);
    } else out[key] = typeof value === 'object' && !Array.isArray(value) ? plain(value) : value;
  }
  return out;
}

export const wordsFile = () => `${JSON.stringify({ en: plain(UI.en), uk: plain(UI.uk) }, null, 1)}\n`;

if (process.argv[1] === fileURLToPath(import.meta.url) && process.argv.includes('--write')) writeFileSync(FILE, wordsFile());
