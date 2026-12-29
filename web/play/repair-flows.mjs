// The repairs of the final review of v0.18.0, by the page's keys: a stray direction, Space,
// the tip of the cursor.
import assert from 'node:assert/strict';
import test from 'node:test';

const WORDS = {
  en: {
    tip: 'Tip: Farlooking or selecting a map location',
    line: '(For instructions type a \'?\')  Move cursor to a monster, object or location:',
    fades: /glows and fades/,
    unknown: "Unknown command ' '.",
  },
  uk: {
    tip: 'Порада: огляд здалеку або вибір місця на карті',
    line: '(Вказівки: \'?\')  Наведіть курсор на монстра, предмет чи місце:',
    fades: /світ|згаса|тьмян/i,
    unknown: "Невідома команда ' '.",
  },
};

export function runRepairFlows(t, lang) {
  const { state, hero, keys, seen, through } = t;
  const words = WORDS[lang];
  const tag = (s) => `${lang}: ${s}`;

  test(tag('the first cursor shows C\'s tip once, and then names its goal'), () => {
    const s = hero({}, 'valkyrie', { tips: true });
    keys(';');
    assert.equal(state.overlay?.[0], words.tip, seen());
    keys(' ');
    assert.equal(state.overlay, null);
    assert.equal(state.message, words.line);
    keys('<Escape>', ';');
    assert.equal(state.overlay, null, 'once a game');
    keys('<Escape>');
    hero();
    keys(';');
    assert.equal(state.overlay, null);
    keys('<Escape>');
  });

  test(tag('a stray key at a zap costs the charge'), () => {
    const s = hero({ items: [{ name: 'wand of striking', spe: 5 }] });
    const turn = () => JSON.parse(s.statusJson(false, true)).status.turn;
    const before = turn();
    const wand = JSON.parse(s.get_inventory_json()).find((r) => r.class === 'Wand');
    keys('z', wand.letter, 'x');
    assert.ok(state.overlay, 'the help of cmdassist');
    keys(' ');
    assert.match(seen(), words.fades);
    through();
    assert.equal(turn(), before + 1);
  });

  test(tag('Space ends a count and is no command'), () => {
    const s = hero();
    const turns = () => JSON.parse(s.statusJson(false, true)).status.turn;
    const before = turns();
    keys('20 ');
    assert.equal(state.message, words.unknown);
    keys('s');
    assert.equal(turns(), before + 1);
  });

  test(tag('a counted drop asks again for each repeat'), () => {
    const s = hero({ items: [{ name: 'apple' }, { name: 'banana' }] });
    const pack = () => JSON.parse(s.get_inventory_json());
    const [first, second] = pack().slice(-2);
    const before = pack().length;
    keys('2', 'd', first.letter);
    through();
    assert.equal(state.pending?.kind, 'Item', seen());
    keys(second.letter);
    through();
    assert.equal(state.pending, null, seen());
    assert.equal(pack().length, before - 2);
  });

  test(tag('a tap on the hero takes the stairs she starts on'), () => {
    const s = hero();
    const here = JSON.parse(s.get_observation_json()).player_coord;
    assert.ok(t.tapMap(here.x, here.y), 'the tap is taken');
    // C do.c doup on the first level
    assert.match(seen(), lang === 'uk' ? /\?/ : /Still climb\?/);
    keys('n');
    through();
  });
}
