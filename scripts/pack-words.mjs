// The words of the pack editor as plain data, for the editor of the terminal (crates/nava-tui):
// the page's own, the Ukrainian of the numbers, and the rules for what the validator says.
//   node scripts/pack-words.mjs --write
// web/js/pack-strings.test.mjs keeps the file and the page's words together.
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { WORDS } from '../web/js/pack-strings.js';
import { GROUPS, ROWS, PARTS } from '../web/js/pack-words-mechanics.js';
import { RULES, TABLES, TYPES } from '../web/js/pack-messages.js';

export const FILE = fileURLToPath(new URL('../crates/nava-tui/data/pack-words.json', import.meta.url));

const SHARED = ['table', 'column', 'value', 'packs', 'identical', 'clean', 'on', 'off'];
const shared = (words) => Object.fromEntries(SHARED.map((key) => [key, words[key]]));
// `[^]` is any character in JavaScript alone
const pattern = (re) => re.source.replaceAll('[^]', '[\\s\\S]');
const rules = (list) => list.map(([re, said]) => [pattern(re), said]);

export const wordsFile = () => `${JSON.stringify({
  en: shared(WORDS.en),
  uk: { ...shared(WORDS.uk), groups: GROUPS, rows: ROWS, parts: PARTS },
  messages: { rules: rules(RULES), types: rules(TYPES), tables: TABLES },
}, null, 1)}\n`;

if (process.argv[1] === fileURLToPath(import.meta.url) && process.argv.includes('--write')) writeFileSync(FILE, wordsFile());
