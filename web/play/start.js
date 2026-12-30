// What a new game starts with: the seed, the ruleset and the clock. The choice (choice.js) and the
// hall (hall.js) read the same seed, so one serves them all.
import { BASE, params } from './env.js';
import { hostNow, readZone, zoneOffset } from './clock.js';

// The id of the rules of the game to come, a pack the page is built with; '' for the original's.
let chosen = params.get('pack') || '';
let seed = null, pack = null, built = [];

// The seed of the game to come; `forgetSeed` when it began.
export function seedNow() {
  seed ??= BigInt(params.get('seed') || Math.floor(Math.random() * 2 ** 31));
  return seed;
}
export function forgetSeed() { seed = null; }

async function got(file) {
  const answer = await fetch(`${BASE}packs/${file}`);
  if (!answer.ok) throw new Error(`${file}: HTTP ${answer.status}`);
  return answer;
}
const index = async () => (await got('index.json')).json();

// The packs the page is built with, for the start screen; none when the page has no list.
export async function listPacksBuilt() {
  built = await index().catch(() => []);
}

export const rulesChosen = () => chosen;

// The chosen rules in the page's words, `{ name, note }`; null while there is nothing to choose.
export function rulesWords(str) {
  if (!built.length && !chosen) return null;
  if (!chosen) return { name: str.original, note: '' };
  const title = built.find((p) => p.id === chosen)?.title ?? chosen;
  return str.packs[chosen] ?? { name: title, note: '' };
}

// The original's rules, then each pack in turn.
export function nextRules() {
  const ids = ['', ...built.map((p) => p.id)];
  chosen = ids[(ids.indexOf(chosen) + 1) % ids.length];
}

// The bytes of the chosen ruleset, fetched once; null for the game's own.
export function packBytes() {
  const id = chosen;
  if (!id) return Promise.resolve(null);
  if (pack?.id !== id) {
    const bytes = (async () => {
      const entry = (await index()).find((p) => p.id === id);
      if (!entry) throw new Error(`unknown pack "${id}"`);
      return new Uint8Array(await (await got(entry.file)).arrayBuffer());
    })();
    bytes.catch(() => { if (pack?.bytes === bytes) pack = null; }); // the next try fetches again
    pack = { id, bytes };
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
