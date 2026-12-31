// Opening a pack of the list. A bundle that the engine refuses (one of an older
// format) leaves its record to delete and its stored sources to edit.

import { T, packTitle } from './pack-strings.js';

/// Fills `state` with the pack of `key`. The key and the pack are set only when
/// the bundle opens; otherwise the answer has the reason, and `state` the
/// sources alone.
export async function openSelection(state, key, { openPack, getSources }) {
  const entry = state.entries.find((e) => e.key === key);
  const sourcesOf = async () => (entry?.hasSources ? await getSources(key) : null);
  let pack;
  try {
    pack = await openPack(state.wasm, key);
  } catch (e) {
    if (!entry) throw e;
    Object.assign(state, { key: null, pack: null, sources: await sourcesOf() });
    return { entry, error: String(e.message || e) };
  }
  Object.assign(state, { key, pack, sources: await sourcesOf() });
  return { entry };
}

/// The overview of a refused pack.
export function refusedHtml(entry, hasSources, esc) {
  return `
    <h2>${esc(packTitle(entry))} <small>${esc(entry.version)}</small></h2>
    <p>${T.refused}${hasSources ? ` ${T.refusedSources}` : ''}</p>
    <div class="actions">
      ${entry.origin === 'stored' ? '<button id="act-delete" class="danger">${T.delete}</button>' : ''}
    </div>`;
}
