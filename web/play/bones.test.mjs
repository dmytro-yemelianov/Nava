// node --test web/play/bones.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import { bonesStored, freshenBones, giveBones, keepBones, writeWithRoom } from './bones.js';

// A localStorage that holds `room` characters; its keys are its own properties, as the
// browser's are.
function storage(room) {
  const items = {};
  const used = () => Object.entries(items).reduce((n, [k, v]) => n + k.length + v.length, 0);
  Object.defineProperties(items, {
    getItem: { value: (k) => (Object.hasOwn(items, k) ? items[k] : null) },
    removeItem: { value: (k) => { delete items[k]; } },
    setItem: {
      value: (k, v) => {
        if (used() - (items[k]?.length ?? 0) + String(v).length > room) throw new Error('full');
        items[k] = String(v);
      },
    },
  });
  globalThis.localStorage = items;
  return items;
}

// A game as the page sees it: its copy of the bones, and the changes it is to report once.
const session = (changes, bonesRuleset = 'vanilla') => {
  const held = new Map();
  const file = (c) => ({ header: c.file?.split('\n')[0] ?? held.get(c.bonesid)?.split('\n')[0], ...c });
  return {
    held,
    bonesRuleset,
    syncBones: (id, f) => (f === undefined ? held.delete(id) : held.set(id, f)),
    bonesChangesJson: () => JSON.stringify(changes.splice(0).map(file)),
    changes,
  };
};
const make = (id, file) => ({ bonesid: id, file });
const take = (id) => ({ bonesid: id, file: null });

test('bones are stored, given to the next game and deleted', () => {
  const items = storage(1000);
  keepBones(session([make('D0.3', 'head\nbody')]));
  const next = session([]);
  giveBones(next);
  assert.deepEqual([...next.held], [['D0.3', 'head\nbody']]);
  next.changes.push(take('D0.3'));
  keepBones(next);
  assert.deepEqual(Object.keys(items), []);
});

test('bones one tab took are gone from the other, which deletes no newer ones', () => {
  const items = storage(1000);
  keepBones(session([make('D0.3', 'head\nbody')]));
  const [first, second, third] = [session([]), session([]), session([])];
  for (const s of [first, second, third]) giveBones(s);
  first.changes.push(take('D0.3'));
  keepBones(first);
  freshenBones(second);
  assert.deepEqual([...second.held], []);
  keepBones(session([make('D0.3', 'newer\nbody')]));
  // the third takes the copy it was given, and dies on the same level
  third.changes.push(take('D0.3'));
  keepBones(third);
  keepBones(session([make('D0.3', 'fourth\nbody')]));
  assert.equal(items['nethacked.bones.vanilla/D0.3'], 'newer\nbody');
  bonesStored({ key: 'nethacked.bones.vanilla/D0.3' });
  freshenBones(second);
  assert.equal(second.held.get('D0.3'), 'newer\nbody');
});

test('a file that did not change is not given again, nor read without a storage event', () => {
  const items = storage(1000);
  keepBones(session([make('D0.3', 'head\nbody')]));
  const game = session([]);
  const given = [];
  const sync = game.syncBones;
  game.syncBones = (id, f) => { given.push(id); sync(id, f); };
  giveBones(game);
  freshenBones(game);
  bonesStored({ key: 'nethacked.bones.vanilla/D0.3' });
  freshenBones(game);
  assert.deepEqual(given, ['D0.3']);
  // another tab's file under the same key is read after the event only
  items.setItem('nethacked.bones.vanilla/D0.3', 'newer\nbody');
  bonesStored({ key: 'nethacked.name' });
  freshenBones(game);
  assert.equal(game.held.get('D0.3'), 'head\nbody');
  bonesStored({ key: null });
  freshenBones(game);
  assert.equal(game.held.get('D0.3'), 'newer\nbody');
  // the list of keys is compared before every command
  items.removeItem('nethacked.bones.vanilla/D0.3');
  freshenBones(game);
  assert.deepEqual([...game.held], []);
});

test('two rulesets share no bones', () => {
  const items = storage(1000);
  keepBones(session([make('D0.4', 'vanilla\nbody')]));
  const pack = session([], 'pack-abc');
  giveBones(pack);
  assert.deepEqual([...pack.held], []);
  pack.changes.push(make('D0.4', 'pack\nbody'));
  keepBones(pack);
  assert.deepEqual(Object.values(items).sort(), ['pack\nbody', 'vanilla\nbody']);
});

test('a full storage drops bones for a save, the largest first, never a save for bones', () => {
  const items = storage(220);
  keepBones(session([make('D0.3', 'a'.repeat(50)), make('D0.4', 'b'.repeat(90))]));
  keepBones(session([make('D0.5', 'c'.repeat(500))])); // does not fit: not kept
  assert.equal(Object.keys(items).length, 2);
  assert.equal(writeWithRoom(() => localStorage.setItem('nethacked.save.Ann', 's'.repeat(80))), null);
  assert.deepEqual(Object.keys(items).sort(), ['nethacked.bones.vanilla/D0.3', 'nethacked.save.Ann']);
  assert.equal(writeWithRoom(() => localStorage.setItem('nethacked.save.Bob', 's'.repeat(400))), 'full');
  assert.deepEqual(Object.keys(items), ['nethacked.save.Ann']);
});
