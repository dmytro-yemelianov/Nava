// The menu of options, what is kept of it for the next game, and the keys the page left to
// the engine.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import test from 'node:test';

const TABLE = new URL('../../crates/nethacked-i18n/data/words/option_names.tbl', import.meta.url);
const UK = new Map(fs.readFileSync(TABLE, 'utf8').trim().split('\n').map((l) => l.split('|')));

export function runOptionFlows(t, lang) {
  const { wasm, state, hero, keys, menuLines, menuHeadings, menuTapKey, seen, through } = t;
  const tag = (s) => `${lang}: ${s}`;
  const named = (name) => (lang === 'uk' ? UK.get(name) : name);
  // The window line of an option's row, turning pages to it.
  function row(name) {
    for (let page = 0; page < 4; page++) {
      const at = menuLines().findIndex((l) => l.slice(4).startsWith(`${named(name)} `));
      if (at >= 0) return { at, text: menuLines()[at] };
      keys('>');
    }
    throw new Error(`no ${name} in ${menuLines().join('\n')}`);
  }
  const pick = (name) => keys(menuTapKey(row(name).at));

  test(tag('O lists the options in sections, ? shows what each is, a tap changes one'), () => {
    hero();
    keys('O');
    assert.ok(menuHeadings().length >= 2, menuLines().join('\n'));
    const rows = menuLines().length;
    keys('?');
    assert.ok(menuLines().some((l) => l.startsWith('    ')), 'the descriptions');
    keys('?');
    assert.equal(menuLines().length, rows);
    assert.ok(row('autopickup').text.includes('[ ]'));
    pick('autopickup');
    assert.ok(row('autopickup').text.includes('[X]'), 'the menu comes back');
    keys('<Escape>');
    assert.equal(state.mode, 'play');
    assert.ok(JSON.parse(state.session.statusJson(true, false)).lines[1].endsWith(' @'));
    assert.match(localStorage.getItem('nethacked.options'), /^autopickup$/m);
  });

  test(tag('the next game takes the kept options, the drawn ones too'), () => {
    hero().keepOptions(localStorage.getItem('nethacked.options') ?? '', false);
    keys('O');
    pick('time');
    keys('<Escape>');
    assert.equal(state.showTime, false);
    const c = new wasm.WasmChoice(7n, 'Tester', 'none', lang, '');
    c.setOptions(localStorage.getItem('nethacked.options'));
    c.key('y');
    c.key('a');
    const next = c.intoSession();
    assert.equal(next.draws('time'), false);
    assert.ok(JSON.parse(next.statusJson(false, false)).lines[1].endsWith(' @'));
    localStorage.setItem('nethacked.options', '');
  });

  test(tag('? opens the menu of the help and a stray direction is told'), () => {
    const s = hero();
    keys('?');
    assert.equal(state.pending?.kind, 'Menu', seen());
    keys('<Escape>');
    s.setOption('!cmdassist');
    keys('c', 'x');
    assert.equal(state.mode, 'play');
    assert.match(seen(), lang === 'uk' ? /дивн|напрям/i : /strange direction/);
    through();
  });
}
