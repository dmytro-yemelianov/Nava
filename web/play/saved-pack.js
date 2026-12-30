// The rule pack that a saved game names, among the listed and the stored ones, whatever the
// URL's `?pack=` says.
import { BASE } from './env.js';
import { listPacks, openPack, setPackBase } from '../js/pack-store.js';

setPackBase(BASE);

/// The pack of `needs` (`{id, version, hash}`), opened. When none is that very one, one of the
/// same id, so that the engine's refusal names what is here; null when there is none either.
export async function savedPack(wasm, needs) {
  const same = (await listPacks()).filter((e) => e.id === needs.id);
  const exact = (e) => e.version === needs.version && e.hash === needs.hash;
  for (const { key } of [...same.filter(exact), ...same.filter((e) => !exact(e))]) {
    try {
      return await openPack(wasm, key);
    } catch { /* a bundle of an older format, or not downloaded: the next one */ }
  }
  return null;
}
