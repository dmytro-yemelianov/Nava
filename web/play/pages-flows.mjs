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
    assert.ok(window().includes('Shrine of Destiny\nat last.'), seen());
    assert.ok(window().includes('"Let me read your fate...'), seen());
    close();
  });

  test(tag('a page of the turn that ends the game is read before the questions'), () => {
    const session = hero();
    const replies = [
      { reply: { Done: { observation: { is_game_over: true, pages: [['last words']] } } }, pages: ['one', 'two'] },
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
    choice.choiceKey('%');
    for (const k of [...'slime mold', 'Enter']) choice.choiceKey(k);
    choice.choiceDrop();
  });
}
