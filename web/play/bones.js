// The bones beside the options: one localStorage entry for a level of a ruleset, named by C's
// `bonesid`. The engine makes and reads them and says which to delete; the page only stores the
// text. A full storage costs bones, never a saved game or the record.
const PREFIX = 'nethacked.bones.';

const prefixOf = (session) => `${PREFIX}${session.bonesRuleset}/`;

function ids(prefix = PREFIX) {
  try {
    return Object.keys(localStorage).filter((k) => k.startsWith(prefix));
  } catch {
    return []; // storage unavailable
  }
}

// What each game was last given or gave, by `bonesid`.
const known = new WeakMap();
function knownBy(session) {
  if (!known.has(session)) known.set(session, new Map());
  return known.get(session);
}

// How often another tab has changed bones, and what each game had seen of that.
let changes = 0;
const seenChanges = new WeakMap();
export function bonesStored({ key }) {
  if (key === null || key.startsWith(PREFIX)) changes += 1;
}
globalThis.window?.addEventListener?.('storage', bonesStored);

// The stored files of the game's ruleset: `bonesid` and key.
function stored(session) {
  const prefix = prefixOf(session);
  return new Map(ids(prefix).map((k) => [k.slice(prefix.length), k]));
}

// Takes back what is no longer stored, and reads and gives the files `read` says to.
function bring(session, read) {
  const seen = knownBy(session);
  const now = stored(session);
  for (const id of [...seen.keys()]) {
    if (now.has(id)) continue;
    session.syncBones(id, undefined);
    seen.delete(id);
  }
  for (const [id, key] of now) {
    const file = read(id, seen) ? localStorage.getItem(key) : null;
    if (!file || seen.get(id) === file) continue;
    session.syncBones(id, file);
    seen.set(id, file);
  }
}

// Every file for a new or restored game.
export function giveBones(session) {
  if (!session.syncBones) return;
  seenChanges.set(session, changes);
  bring(session, () => true);
}

// Before a command: what another tab made or took, as C opens the file when the level is made.
// A file is read again only after a `storage` event; else only the list of keys is compared.
export function freshenBones(session) {
  if (seenChanges.get(session) !== changes) return giveBones(session);
  if (session.syncBones) bring(session, (id, seen) => !seen.has(id));
}

// Deletes the bones the game took and stores those it made where none lie. One that does not fit
// is no bones, as in C.
export function keepBones(session) {
  for (const { bonesid, file, header } of JSON.parse(session.bonesChangesJson?.() ?? '[]')) {
    const key = prefixOf(session) + bonesid;
    try {
      const there = localStorage.getItem(key);
      if (file === null) {
        if (there?.split('\n')[0] === header) localStorage.removeItem(key);
        knownBy(session).delete(bonesid);
      } else if (there === null) {
        localStorage.setItem(key, file);
        knownBy(session).set(bonesid, file);
      }
    } catch { /* storage full or unavailable */ }
  }
}

// Deletes the largest bones, to make room; false when there are none.
function dropBones() {
  const size = (k) => localStorage.getItem(k)?.length ?? 0;
  const [largest] = ids().sort((a, b) => size(b) - size(a));
  if (largest === undefined) return false;
  localStorage.removeItem(largest);
  return true;
}

// `write` again and again, with bones deleted for it, until it takes; the last reason otherwise.
export function writeWithRoom(write) {
  for (;;) {
    try {
      write();
      return null;
    } catch (e) {
      try {
        if (dropBones()) continue;
      } catch { /* storage unavailable */ }
      return String(e.message || e);
    }
  }
}
