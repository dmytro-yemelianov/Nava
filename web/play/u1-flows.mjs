// The status under the options of `O`, and the dress of a menu's lines.
import assert from 'node:assert/strict';
import test from 'node:test';

export function runU1Flows(t, lang) {
  const { wasm, state, hero, keys, menuLines, menuDress } = t;
  const tag = (s) => `${lang}: ${s}`;

  test(tag('statuslines:3 and hitpointbar give three lines and a bar'), async () => {
    const { statusLines, draw, barLine } = await import('./draw.js');
    const s = hero();
    s.setOption('statuslines:3');
    s.setOption('hitpointbar');
    s.setOption('weaponstatus');
    const lines = statusLines();
    assert.equal(lines.length, 3);
    assert.match(lines[0], /^\[.{30}\] /);
    draw();
    assert.equal(state.rows, 25);
    const html = globalThis.fakeTerm.innerHTML.split('\n');
    assert.equal(html.length, 25);
    assert.match(html[22], /^\[<span class="c-pet">/);
    assert.equal(barLine('[abcdefghij                    ] x', { filled: 3, critical: true }),
      '[<span class="c-blink"><span class="c-pet">abc</span>defghij                    </span>] x');
  });

  test(tag('a menu colour dresses its line, and without heads the entries show symbols'), async () => {
    const { draw } = await import('./draw.js');
    // a new game takes the kept statement, which turns `menucolors` on
    const c = new wasm.WasmChoice(7n, 'Tester', 'none', lang, '');
    c.setOptions('MENUCOLOR="battle-axe|бойова сокира"=red&inverse\n');
    c.key('y');
    c.key('a');
    const s = c.intoSession();
    s.setOption('!sortpack');
    Object.assign(state, { session: s, mode: 'play', pending: null, overlay: null, overlayRest: [], messages: [], message: '' });
    keys('i');
    const at = menuLines().findIndex((l) => /battle-axe|бойова сокира/.test(l));
    assert.ok(at >= 0, menuLines().join('\n'));
    assert.deepEqual(menuDress()[at].style, [1, 7]); // CLR_RED, ATR_INVERSE
    assert.equal(menuDress()[at].symbol[0].length, 1);
    const plain = menuDress().filter((d) => d?.symbol && !d.style);
    assert.ok(plain.length > 0, 'the other lines have no style');
    draw();
    const row = globalThis.fakeTerm.innerHTML.split('\n')[at + 1];
    assert.ok(row.includes('class="k1 c-pet"'), row);
    keys('<Escape>');
  });

  test(tag('under number_pad the cursor reads a typed letter as itself'), () => {
    const s = hero();
    s.setOption('number_pad:1');
    keys(';');
    const { x, y } = state.cursor;
    for (const key of ['h', 'y']) {
      keys(key);
      assert.deepEqual([state.cursor.x, state.cursor.y, state.overlay], [x, y, null]);
      assert.match(state.message, new RegExp(`'${key}' \\(.*'4', '2', '8', '6'`));
    }
    keys('4');
    assert.equal(state.cursor.x, x - 1);
    keys('?');
    assert.ok(state.overlay, 'the help');
  });
}

// The two options that turn a question into a menu.
export function runU1MenuFlows(t, lang) {
  const { state, hero, keys, menuLines } = t;
  const tag = (s) => `${lang}: ${s}`;

  test(tag('force_invmenu opens the list of what to drop at once'), () => {
    const s = hero();
    s.setOption('force_invmenu');
    keys('d');
    assert.equal(state.pending?.kind, 'Menu', state.message);
    assert.ok(menuLines().some((l) => l.includes('a - ')), menuLines().join('\n'));
    keys('<Escape>');
  });

  test(tag('query_menu asks a yes-or-no question in a menu'), () => {
    const s = hero();
    s.setOption('query_menu');
    keys('#quit', '<Enter>');
    assert.equal(state.pending?.kind, 'Menu', state.message);
    assert.equal(menuLines().filter((l) => /[yn] [-+] /.test(l)).length, 2, menuLines().join('\n'));
    keys('<Escape>');
    assert.notEqual(state.mode, 'prompt');
  });
}

// F186: C zapdir_to_glyph gives each ray its type's colour
export function runU1RayFlows(t, lang) {
  test(`${lang}: the pixel view draws a ray in its own colour`, async () => {
    const { cellRole } = await import('./draw.js');
    const roles = [9, 12].map((color) => cellRole(['|', 'Zap', color]));
    assert.deepEqual(roles, [16 + 9, 16 + 12]); // strings.js ROLE.color
  });
}
