// The page's own key handler (play.js onKey) over the real engine: the keys as the terminal
// takes them, number_pad among them (the repairs of gate 1's review).
import assert from 'node:assert/strict';
import test from 'node:test';

export function runKeyFlows(t, lang) {
  const { state, hero, seen, listeners } = t;
  const tag = (s) => `${lang}: ${s}`;
  // A key as the browser gives it: typed by the user unless a button of the page made it.
  const type = async (...keys) => {
    await import('./play.js');
    for (const k of keys) {
      const { key = k, isTrusted = true, ...more } = typeof k === 'string' ? {} : k;
      const event = { key, code: '', isTrusted, target: {}, preventDefault() {}, ...more };
      listeners.keydown.forEach((heard) => heard(event));
    }
  };
  const view = () => JSON.parse(state.session.get_observation_json());
  const at = () => view().player_coord;
  const turn = () => view().turn;
  const took = async (...keys) => {
    const before = turn();
    await type(...keys);
    return turn() - before;
  };
  const padHero = () => {
    const s = hero();
    s.setOption('number_pad:1');
    return s;
  };
  const unknown = lang === 'uk' ? /Невідома команда 'y'/ : /Unknown command 'y'/;

  test(tag('number_pad: digits walk, n counts, a letter left unbound is told'), async () => {
    padHero();
    await type(); // the module and its first draw, before the game is looked at
    const from = at();
    await type('4');
    assert.deepEqual(at(), { x: from.x - 1, y: from.y });
    await type('6');
    assert.deepEqual(at(), from);
    await type('y');
    assert.match(seen(), unknown);
    assert.equal(await took('n', '3', 's'), 3, 'the count after n');
    // an arrow and a button of the page are no typed characters
    await type('ArrowLeft');
    assert.deepEqual(at(), { x: from.x - 1, y: from.y });
    await type({ key: 'l', isTrusted: false });
    assert.deepEqual(at(), from);
  });

  test(tag('number_pad: a button, # or an arrow ends the count that n began'), async () => {
    const { runCommand } = await import('./prompt.js');
    padHero();
    await type();
    const from = at();
    await type('n', '5');
    runCommand('wait');
    await type('4');
    assert.deepEqual(at(), { x: from.x - 1, y: from.y });
    await type('n', { key: '#', isTrusted: false }, 'Escape', '6');
    assert.deepEqual(at(), from);
    await type('n', '2', 'ArrowLeft');
    assert.equal(await took('6', 's'), 2); // a step and one search
  });

  test(tag('number_pad: a direction is a digit, a letter is told as typed'), async () => {
    padHero();
    state.session.setOption('!cmdassist');
    await type('\x04', '4'); // ^D kicks
    assert.equal(state.mode, 'play', seen());
    await type('\x04', 'h');
    assert.equal(state.mode, 'play');
    assert.match(seen(), lang === 'uk' ? /дивн|напрям/i : /strange direction/);
  });

  test(tag('a run key, Enter and Alt+digit name a way at a direction'), async () => {
    const strange = lang === 'uk' ? /дивн|напрям/i : /strange direction/;
    const alt4 = { key: '4', code: 'Digit4', altKey: true };
    for (const [pad, way] of [[false, 'H'], [false, 'Enter'], [true, alt4]]) {
      const s = pad ? padHero() : hero();
      s.setOption('!cmdassist');
      await type('\x04', way);
      assert.equal(state.mode, 'play', seen());
      assert.doesNotMatch(seen(), strange);
    }
  });

  test(tag('Escape drops a count, m and what ^A repeats'), async () => {
    hero();
    assert.equal(await took('2', '0', 'Escape', 's'), 1);
    assert.equal(await took('Escape', '\x01'), 0);
    state.session.setOption('number_pad:1');
    const from = at();
    await type('n', 'Escape', '4');
    assert.equal(at().x, from.x - 1);
  });

  test(tag('an unbound key drops the count, and ^A after ^P shows a message'), async () => {
    padHero();
    assert.equal(await took('n', '2', 'y', 's'), 1);
    await type('\x10');
    assert.equal(state.mode, 'prev');
    assert.equal(await took('\x01'), 0, '^A repeats ^P, not the search');
    assert.equal(state.mode, 'prev');
  });

  // C wintty.c ttyinv_create_window: the refusal is two plines
  test(tag('a refused inventory window keeps the question and the line unread'), async () => {
    const { standingDraw } = await import('./standing.js');
    globalThis.CustomEvent ??= class {};
    hero().setOption('perm_invent');
    Object.assign(state, { mode: 'prompt', message: 'Really attack?', messages: [] });
    standingDraw();
    assert.deepEqual([state.message, state.messages], ['Really attack?', []]);
    Object.assign(state, { mode: 'play', message: 'A line not yet read.' });
    standingDraw();
    assert.ok(state.messages[0].startsWith('A line not yet read. '), seen());
    assert.equal(state.session.standingJson(), 'null', 'the option goes off');
  });

  // F251. C cmd.c get_count, reset_commands
  test(tag('Backspace and Delete shorten a count'), async () => {
    for (const key of ['Backspace', 'Delete']) {
      hero();
      assert.equal(await took('3', '2', key, 's'), 3, key);
      assert.equal(await took('3', key, 's'), 1);
      state.session.setOption('number_pad:1');
      assert.equal(await took('n', '3', '2', key, 's'), 3);
    }
    hero();
    await type('2', 'Backspace');
    assert.equal(state.message.trim(), lang === 'uk' ? 'Кількість:' : 'Count:');
  });

  test(tag('Enter is ^J and Backspace is DEL, as C binds them'), async () => {
    hero();
    await type('Backspace');
    assert.equal(state.mode, 'prompt', `#terrain asks: ${seen()}`);
    await type('Escape');
    hero().setOption('number_pad:1');
    await type('Enter');
    assert.match(seen(), lang === 'uk' ? /Невідома команда '\^J'/ : /Unknown command '\^J'/);
    // a focused button keeps its Enter
    const before = state.message;
    listeners.keydown.forEach((heard) => heard({ key: 'Enter', code: '', isTrusted: true, target: { closest: (q) => q.startsWith('button') }, preventDefault: () => assert.fail('taken') }));
    assert.equal(state.message, before);
  });
}
