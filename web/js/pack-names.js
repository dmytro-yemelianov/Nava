// The Ukrainian names of monsters, items and roles, from the handbook's data. A pack's files keep
// the English name: the page shows the other beside it.
import { LANG } from './pack-strings.js';

const names = { monsters: new Map(), items: new Map(), roles: new Map() };

// Roles with another English name in the handbook.
const ROLE_IDS = { Archaeologist: 'ARCHEOLOGIST', Caveman: 'CAVE_DWELLER', Priest: 'CLERIC' };

/// English name -> Ukrainian. The handbook lists the monsters in the order of the original, some
/// under a newer English name; an item has the id of the original, an artifact its name.
export function pairNames(vanilla, { monsters, items, artifacts, roles }) {
  const byId = new Map(items.map((i) => [i.id, i.name?.uk]));
  const inOrder = monsters.length === vanilla.monsters.length;
  const byName = new Map(artifacts.map((a) => [a.name.en, a.name.uk]));
  const pairs = (rows, uk) => new Map(rows.map((r, i) => [r.name, uk(r, i)]).filter(([, n]) => n));
  return {
    monsters: pairs(vanilla.monsters, (r, i) => inOrder && monsters[i].name?.uk),
    items: pairs(vanilla.items, (r) => byName.get(r.name) ?? byId.get(r.id)),
    roles: pairs(vanilla.roles, (r) => roles[ROLE_IDS[r.name] ?? r.name.toUpperCase()]?.uk),
  };
}

/// Reads them once for the Ukrainian page; without them it has the English names alone.
export async function loadNames(vanilla) {
  if (LANG !== 'uk') return;
  try {
    const get = async (f) => (await fetch(`handbook/data/${f}.json`)).json();
    const [m, i, a, w] = await Promise.all(['monsters', 'items', 'artifacts', 'words'].map(get));
    Object.assign(names, pairNames(vanilla, { ...m, ...i, ...a, roles: w.words.role }));
  } catch (e) {
    console.warn('The Ukrainian names did not load:', e?.message || e);
  }
}

export const nameInPage = (table, name) => names[table]?.get(name) ?? '';
export const nameOf = (table, row) => nameInPage(table, row.name);
