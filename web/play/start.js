// What a new game starts with: the seed, the ruleset and the clock. The choice (choice.js) and the
// hall (hall.js) read the same seed, so one serves them all.
import { BASE, params } from './env.js';
import { hostNow, readZone, zoneOffset } from './clock.js';
import { bytesOfPack, listPacks, setPackBase } from '../js/pack-store.js';

setPackBase(BASE);

// The rules of the game to come: a bundled pack's id or the key of one saved by the editor
// (packs.html); '' for the original's.
let chosen = keyFrom(params.get('pack'));
let seed = null, pack = null, listed = [];

// The editor names a bundled pack by its key.
function keyFrom(asked) {
  return !asked || asked === 'vanilla' ? '' : asked.replace(/^bundled:/, '');
}
const saved = (key) => key.startsWith('stored:');
const storeKey = (key) => (saved(key) ? key : `bundled:${key}`);

// The seed of the game to come; `forgetSeed` when it began.
export function seedNow() {
  seed ??= BigInt(params.get('seed') || Math.floor(Math.random() * 2 ** 31));
  return seed;
}
export function forgetSeed() { seed = null; }

// The packs for the start screen: those the page is built with, then the player's own. Every save
// in the editor is a pack of its own, so of one id the last saved is listed, and the one asked for.
export async function listRules() {
  const all = await listPacks().catch(() => []);
  const own = all.filter((p) => p.origin === 'stored').sort((a, b) => b.saved - a.saved);
  const last = own.filter((p, i) => p.key === chosen || own.findIndex((q) => q.id === p.id) === i);
  listed = [...all.filter((p) => p.origin === 'bundled'), ...last].map((p) => ({ ...p, key: keyFrom(p.key) }));
}

export const rulesChosen = () => chosen;

const entry = () => listed.find((p) => p.key === chosen);

// What the status line calls the rules: the pack's id.
export const rulesId = () => entry()?.id ?? chosen;

const LONGEST = 32; // of a player's own name, for the line it stands on
const cut = (name) => ([...name].length > LONGEST ? `${[...name].slice(0, LONGEST - 1).join('')}…` : name);

// The chosen rules in the page's words, `{ name, note }`; null while there is nothing to choose.
export function rulesWords(str) {
  if (!listed.length && !chosen) return null;
  if (!chosen) return { name: str.original, note: '' };
  if (saved(chosen)) return { name: cut(entry()?.title ?? str.ownPack), note: str.ownPack };
  return str.packs[chosen] ?? { name: cut(entry()?.title ?? chosen), note: '' };
}

// The original's rules, then each pack in turn.
export function nextRules() {
  const keys = ['', ...listed.map((p) => p.key)];
  chosen = keys[(keys.indexOf(chosen) + 1) % keys.length];
}

// The bytes of the chosen ruleset, fetched once; null for the game's own.
export function packBytes() {
  const key = chosen;
  if (!key) return Promise.resolve(null);
  if (pack?.key !== key) {
    const bytes = bytesOfPack(storeKey(key));
    bytes.catch(() => { if (pack?.bytes === bytes) pack = null; }); // the next try fetches again
    pack = { key, bytes };
  }
  return pack.bytes;
}

// The session starts at the host's local time (C `getlt`): the engine's lines
// of the moon and of Friday the 13th.
export function startClock(session) {
  readZone();
  session.setUtcOffset(zoneOffset());
  return JSON.parse(session.startClockJson(hostNow()));
}
