// M8a F1: the pages of the engine on the page, by their keys, in both
// languages: ^X, #conduct, #chronicle, #vanquished, #genocided, the Oracle's
// offer and consultation, a novel's passage. Run by flows.*.test.mjs.
import assert from 'node:assert/strict';
import test from 'node:test';

const WORDS = {
  en: { attributes: 'Basics:', conduct: 'Voluntary challenges', chronicle: 'Logged events', vanquished: 'No creatures have been vanquished.', genocided: 'No creatures have been genocided.', offer: 'Wilt thou settle for a minor consultation?', intones: 'The Oracle' },
  uk: { attributes: 'Основне', conduct: 'Добровільні', chronicle: 'Записані події', vanquished: 'Жодної істоти не переможено.', genocided: 'Жодної істоти не винищено.', offer: 'малою порадою?', intones: 'Пророчиця' },
};

export function runPageFlows(t, lang) {
  const { state, hero, keys, seen, through } = t;
  const words = WORDS[lang];
  const tag = (s) => `${lang}: ${s}`;
  const window = () => (state.overlay ?? []).join('\n');
  const close = () => {
    keys('<Escape>');
    assert.equal(state.overlay, null);
  };

  for (const name of ['attributes', 'conduct', 'chronicle']) {
    test(tag(`#${name} opens the engine's window`), () => {
      hero();
      keys('#', name, '<Enter>');
      through();
      assert.ok(window().includes(words[name]), `${name}: ${window()} / ${seen()}`);
      close();
    });
  }

  for (const name of ['vanquished', 'genocided']) {
    test(tag(`#${name} of a new hero says there is none`), () => {
      hero();
      keys('#', name, '<Enter>');
      assert.ok(seen().includes(words[name]), seen());
    });
  }

  test(tag('the Oracle offers and a consultation opens her window'), () => {
    hero({ items: [{ name: 'gold piece', qty: 2000 }], monsters: [{ name: 'Oracle', dx: 1, peaceful: true }] });
    keys('#', 'chat', '<Enter>', 'l');
    assert.ok(seen().includes(words.offer), seen());
    keys('n'); // the minor one only says a rumor; the major one has a window
    through();
    keys('y');
    through();
    assert.ok(window().includes(words.intones), seen());
    close();
  });

  test(tag('reading a novel opens its passage'), () => {
    hero({ items: [{ name: 'novel' }] });
    keys('r', 'e');
    through();
    assert.ok(window().includes('Terry Pratchett'), seen());
    close();
  });

  // the quest's texts are untitled pages with blank lines, as the passage is
  test(tag('an untitled page keeps its blank lines'), async () => {
    const { pagesOf } = await import('./prompt.js');
    assert.deepEqual(pagesOf(['a', '', 'b'])[0].slice(0, 3), ['a', '', 'b']);
  });

  // no death of the engine tells a page on demand, so its reply is put in
  test(tag("the quest leader's first words open a window"), () => {
    hero({ monsters: [{ name: 'Norn', dx: 1, peaceful: true }] });
    keys('#', 'chat', '<Enter>', 'l');
    through();
    const [home, fate] =
      lang === 'uk'
        ? ['Святилища Долі. Нам', 'Дай-но прочитаю твою долю...']
        : ['Shrine of Destiny\nat last.', '"Let me read your fate...'];
    assert.ok(window().includes(home), seen());
    assert.ok(window().includes(fate), seen());
    close();
  });

  test(tag('a page of the turn that ends the game is read before the questions'), () => {
    const session = hero();
    const replies = [
      { reply: { Done: { observation: { is_game_over: true, pages: [['last words']] } } }, before: [['one', 'two']], pages: [] },
      { reply: { Ask: { id: 'q', text: 'Identify?', kind: { YesNo: { choices: 'ynq' } } } }, pages: [] },
    ];
    session.command_json = () => JSON.stringify(replies.shift());
    keys('.');
    assert.equal(state.mode, 'over');
    assert.ok(window().includes('last words'), window());
    keys(' ', ' '); // the two lines
    assert.equal(replies.length, 1, 'the questions wait for the window');
    assert.ok(window().includes('last words'), window());
    keys(' '); // closes it
    assert.equal(state.overlay, null);
    assert.equal(state.mode, 'prompt');
    assert.ok(seen().includes('Identify?'), seen());
  });

  // one reply of the engine with two windows (the quest leader's greeting and assignment)
  const twoWindows = (over, before = [[], []], pages = []) => {
    const session = hero();
    const observation = { is_game_over: over, pages: [['first window'], ['second window']] };
    const replies = [
      { reply: { Done: { observation } }, before, pages },
      { reply: { Ask: { id: 'q', text: 'Identify?', kind: { YesNo: { choices: 'ynq' } } } }, pages: [] },
    ];
    session.command_json = () => JSON.stringify(replies.shift());
    keys('.');
    return replies;
  };
  // the key of the touch bar's Escape while a window is open
  const barEscape = async () => {
    const { barFor } = await import('./bar.js');
    const { STR } = await import('./strings.js');
    const found = barFor(state, STR.bar).keys.find((k) => k.key === 'Escape');
    assert.ok(found, 'the bar offers Escape');
    return `<${found.key}>`;
  };

  for (const by of ['key', 'touch']) {
    test(tag(`Escape by ${by} closes one window of a turn, not the next`), async () => {
      twoWindows(false);
      const escape = async () => keys(by === 'key' ? '<Escape>' : await barEscape());
      assert.ok(window().includes('first window'), seen());
      await escape();
      assert.ok(window().includes('second window'), seen());
      assert.equal(state.mode, 'overlay');
      await escape();
      assert.equal(state.overlay, null);
      assert.equal(state.mode, 'play');
    });
  }

  test(tag('Escape closes one window of the turn that ends the game'), () => {
    const replies = twoWindows(true, [['one'], ['two']], ['three']);
    assert.ok(seen().startsWith('\none'), seen());
    keys(' ', '<Escape>');
    assert.ok(state.messages[0].startsWith('two'), seen());
    keys(' ');
    assert.ok(window().includes('second window'), seen());
    keys('<Escape>');
    assert.ok(state.messages[0].startsWith('three'), seen());
    assert.equal(replies.length, 1, 'the questions wait for the last line');
    keys(' ');
    assert.equal(state.mode, 'prompt');
    assert.ok(seen().includes('Identify?'), seen());
  });

  // C zap.c, potion.c: a line, the window, a line
  test(tag('a window opens after the line said before it, and before the next'), () => {
    hero({ items: [{ name: 'potion of enlightenment' }] });
    keys('q');
    keys(state.pending.prompt.kind.Item.candidates[0].letter);
    const [known, subsides] = lang === 'uk' ? ['себе', 'минає'] : ['self-knowledgeable', 'feeling subsides'];
    assert.equal(state.messages.length, 1, seen());
    assert.ok(state.messages[0].includes(known), seen());
    assert.ok(!seen().includes(subsides), 'the later line waits');
    keys(' ');
    assert.ok(state.overlay && !state.messages.length, seen());
    assert.equal(state.message, '');
    keys('<Escape>');
    assert.equal(state.overlay, null);
    assert.ok(state.message.includes(subsides), seen());
  });

  test(tag('a zone that changes during a game does not move the time'), async () => {
    const { startClock } = await import('./start.js');
    const { hostNow } = await import('./clock.js');
    const real = Date.prototype.getTimezoneOffset;
    const zone = () => Math.round((hostNow() - Date.now() / 1000) / 60) * 60;
    try {
      Date.prototype.getTimezoneOffset = () => -180;
      startClock(hero());
      Date.prototype.getTimezoneOffset = () => -120; // the clocks go back
      assert.equal(zone(), 3 * 3600);
      startClock(hero()); // a new or restored game reads it again
      assert.equal(zone(), 2 * 3600);
    } finally {
      Date.prototype.getTimezoneOffset = real;
    }
  });

  test(tag("the fruit's name is asked on the choice's screen, C's default until then"), async () => {
    const choice = await import('./choice.js');
    choice.choiceDrop();
    const line = () => choice.choiceLines().find((l) => l.includes('% - '));
    assert.ok(line().includes('slime mold'), choice.choiceLines().join('\n'));
    choice.choiceKey('%');
    assert.equal(choice.fruitTyping(), true);
    for (const k of ['x', 'Escape', ...'хурмаx', 'Backspace']) choice.choiceKey(k);
    assert.ok(choice.choiceLines()[0].endsWith(' хурма'), choice.choiceLines()[0]);
    choice.choiceKey('Enter');
    assert.equal(choice.fruitTyping(), false);
    assert.equal(choice.fruitName(), 'хурма');
    choice.choiceDrop();
    assert.equal(choice.fruitName(), 'хурма', 'the next new game keeps it');
    for (const k of ['%', ...'   ', 'Enter']) choice.choiceKey(k);
    assert.equal(choice.fruitName(), 'хурма', 'blanks leave the name');
    for (const k of ['%', ...'apples, pears', 'Enter']) choice.choiceKey(k);
    assert.equal(choice.fruitName(), 'apple', "the game's name of it");
    choice.choiceKey('%');
    for (const k of [...'slime mold', 'Enter']) choice.choiceKey(k);
    choice.choiceDrop();
  });
}
