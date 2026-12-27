// The bones beside the options: one localStorage entry for a level, named by C's `bonesid`. The
// engine makes and reads them and says which to delete; the page only stores the text. A full
// storage costs bones, never a saved game or the record.
const PREFIX = 'nethacked.bones.';

function ids() {
  try {
    return Object.keys(localStorage).filter((k) => k.startsWith(PREFIX));
  } catch {
    return []; // storage unavailable
  }
}

// Gives a new or restored game every bones file kept.
export function giveBones(session) {
  for (const k of ids()) {
    const file = localStorage.getItem(k);
    if (file) session.giveBones(k.slice(PREFIX.length), file);
  }
}

// Deletes the bones the game took and stores those it made. One that does not fit is no bones,
// as in C.
export function keepBones(session) {
  for (const { bonesid, file } of JSON.parse(session.bonesChangesJson?.() ?? '[]')) {
    try {
      if (file === null) localStorage.removeItem(PREFIX + bonesid);
      else localStorage.setItem(PREFIX + bonesid, file);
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
