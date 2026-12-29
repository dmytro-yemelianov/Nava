// M6c F1: the endgame on the page: the questions of an instrument, the candles
// and the climb out, the bridge, and the ascension with its record. Run by
// flows.*.test.mjs.
import assert from 'node:assert/strict';
import test from 'node:test';

const WORDS = {
  en: {
    improvise: 'Improvise?', tune: 'What tune', attach: 'Attach', climb: 'Still climb?',
    recordFail: 'Cannot write record file: forbidden',
    reward: 'You went to your reward with',
    asks: ['Do you want your possessions identified?', 'Do you want to see your attributes?',
      'Do you want to see your conduct?', 'Do you want to see the dungeon overview?'],
  },
  uk: {
    improvise: 'Імпровізувати?', tune: 'Яку мелодію', attach: 'Приєднати', climb: 'Все одно піднятися?',
    reward: 'Ви отримали свою нагороду з',
    recordFail: 'Не вдалося записати файл рекордів: forbidden',
    asks: ['Бажаєте розпізнати свої речі?', 'Бажаєте переглянути свої характеристики?',
      'Бажаєте переглянути свої обітниці?', 'Бажаєте переглянути огляд підземелля?'],
  },
};

export function runEndFlows(t, lang) {
  const { state, hero, keys, seen, through } = t;
  const words = WORDS[lang];
  const tag = (s) => `${lang}: ${s}`;
  // the letter of the carried thing the glyph and the class name; the list is
  // in the pack's order, not the order of the stage
  const carried = () => JSON.parse(state.session.get_inventory_json());
  const letterOf = (cls) => carried().filter((r) => r.class === cls).at(-1).letter;
  // `a` then the letter of the last staged tool, and the question it asks.
  const apply = (items) => {
    hero({ items });
    keys('a', letterOf('Tool'));
    through();
  };
  const asked = (text) => {
    assert.equal(state.mode, 'prompt', `asks ${text}, saw: ${seen()}`);
    assert.ok(seen().includes(text), `${text}, saw: ${seen()}`);
  };
  const done = () => {
    through();
    assert.equal(state.mode, 'play', `still asking, saw: ${seen()}`);
    assert.equal(state.session.pendingQuestionJson(), 'null');
  };

  test(tag('an instrument asks to improvise, then its tune (C music.c)'), () => {
    apply([{ name: 'wooden flute' }]);
    asked(words.improvise);
    keys('n');
    through();
    asked(words.tune);
    keys('AAAAA', '<Enter>');
    done();
    apply([{ name: 'wooden flute' }]);
    keys('y');
    done();
  });

  test(tag('the candles are asked about, and go on (C apply.c use_candle)'), () => {
    apply([{ name: 'Candelabrum of Invocation', spe: 0 }, { name: 'wax candle', qty: 3 }]);
    asked(words.attach);
    keys('y');
    done();
  });

  for (const [how, items] of [['without', []], ['with', [{ name: 'Amulet of Yendor' }]]]) {
    test(tag(`the climb out ${how} the Amulet is asked about (C do.c doup)`), () => {
      hero({ items });
      t.press('<');
      through();
      asked(words.climb);
      keys('n');
      done();
    });
  }

  // C defsym.h S_hcdbridge '#' CLR_BROWN, S_hodbridge '.' CLR_BROWN
  test(tag('a drawbridge is drawn with C\'s symbol and colour'), async () => {
    const { draw } = await import('./draw.js');
    for (const [kind, ch] of [['raised_bridge', '#'], ['lowered_bridge', '\\.']]) {
      hero({ terrain: [{ kind, dx: 1 }] });
      state.messages = [];
      draw();
      const rows = globalThis.fakeTerm.innerHTML.split('\n').slice(1, 22);
      const run = new RegExp(`<span class="k3">[^<]*${ch}`);
      assert.ok(rows.some((r) => run.test(r)), `the page draws the ${kind}`);
    }
  });

  test(tag('the offering ascends: her words, her score and her line (C end.c)'), () => {
    const stored = new Map();
    const before = globalThis.localStorage;
    globalThis.localStorage = { getItem: (k) => stored.get(k) ?? null, setItem: (k, v) => stored.set(k, v) };
    try {
      // a game of no points is not recorded (C topten): she has gold
      const s = hero({ goto: 'astral', items: [{ name: 'gold piece', qty: 500 }, { name: 'Amulet of Yendor' }] });
      const out = JSON.parse(s.step('stage', JSON.stringify({ terrain: [{ kind: 'high_altar' }] })));
      assert.ok(!out.error, JSON.stringify(out));
      state.messages = [];
      keys('#offer', '<Enter>', letterOf('Amulet'));
      // the last lines, the questions of the disclosure and the windows
      for (let i = 0; i < 100 && state.mode !== 'ended'; i++) {
        if (state.messages.length) {
          keys(' ');
        }
        else if (state.mode === 'prompt' && state.pending.kind === 'YesNo') keys('n');
        else keys('<Escape>');
      }
      assert.equal(state.mode, 'ended', `the game ended, saw: ${seen()}`);
      assert.ok(state.over.dumplog.includes(words.reward), state.over.dumplog);
      const record = [...stored.values()].join('\n');
      assert.match(record, /,ascended/);
      // C topten.c writexlentry: the extended log beside the record, the end's line
      assert.match(stored.get('nethacked.xlog'), /^version=[^\n]*\tdeath=ascended[^\n]*\n$/);
    } finally {
      globalThis.localStorage = before;
    }
  });

  // GR39-20. C: topten.c topten ("Cannot write record file")
  test(tag('an end whose record cannot be stored says why'), () => {
    const before = globalThis.localStorage;
    globalThis.localStorage = { getItem: () => null, setItem: () => { throw new Error('forbidden'); } };
    try {
      hero({ items: [{ name: 'gold piece', qty: 500 }] });
      state.messages = [];
      keys('#quit', '<Enter>', 'y');
      for (let i = 0; i < 100 && state.mode !== 'ended'; i++) {
        if (state.messages.length) keys(' ');
        else if (state.mode === 'prompt' && state.pending.kind === 'YesNo') keys('n');
        else keys('<Escape>');
      }
      assert.equal(state.mode, 'ended', `the game ended, saw: ${seen()}`);
      assert.ok(seen().includes(words.recordFail), seen());
    } finally {
      globalThis.localStorage = before;
    }
  });

  // Each question and page of an end, to its last window; `answer` presses the key of a
  // question.
  const endOf = (answer) => {
    const shown = [];
    for (let i = 0; i < 200 && state.mode !== 'ended'; i++) {
      if (state.messages.length) keys(' ');
      else if (state.mode === 'prompt' && state.pending.kind === 'YesNo') {
        shown.push(state.pending.prompt.text);
        keys(answer);
      } else {
        if (state.mode === 'prompt' && state.pending.kind === 'Page') shown.push('page');
        keys(' ');
        while (state.mode === 'prompt' && state.pending.kind === 'Page' && state.overlay) keys(' ');
      }
    }
    assert.equal(state.mode, 'ended', `the game ended, saw: ${seen()}`);
    return shown;
  };
  const ENDS = {
    death: () => {
      apply_zap();
    },
    quit: () => {
      hero();
      keys('#quit', '<Enter>', 'y');
    },
    escape: () => {
      hero();
      t.press('<');
      through();
      keys('y');
    },
  };
  // her own wand of death, zapped at herself
  function apply_zap() {
    hero({ items: [{ name: 'wand of death', spe: 3 }] });
    keys('z', letterOf('Wand'), '.');
  }

  for (const [how, end] of Object.entries(ENDS)) {
    test(tag(`the end after a ${how} asks and shows in C's order (C end.c disclose)`), () => {
      end();
      const shown = endOf('y');
      assert.deepEqual(shown.filter((s) => s !== 'page'), words.asks);
      for (const q of words.asks) assert.equal(shown[shown.indexOf(q) + 1], 'page', `a page follows ${q}`);
    });

    test(tag(`Escape stops the rest of the end after a ${how} (C done_stopprint)`), () => {
      end();
      const shown = endOf('<Escape>');
      assert.deepEqual(shown.filter((s) => s !== 'page'), words.asks.slice(0, 1));
    });
  }

  test(tag('the cursor shows its help, asks its menu and keeps its settings (C getpos.c)'), () => {
    const s = hero({ monsters: [{ name: 'newt', dx: 3, dy: 0, sleeping: true }] });
    keys('_');
    through();
    const question = state.message;
    keys('?');
    assert.ok(state.overlay.some((l) => l.includes("'<'")), seen());
    while (state.overlay) keys(' ');
    assert.equal(state.pending.kind, 'Position');
    assert.notEqual(state.message, '');
    keys('!');
    through();
    keys('m');
    assert.equal(state.pending.kind, 'Menu', seen());
    keys('<Escape>');
    assert.equal(state.pending.kind, 'Position', question);
    keys('m');
    const at = JSON.parse(s.get_observation_json()).player_coord;
    keys(state.pending.view.rows.find((r) => r.letter).letter);
    if (state.pending.kind === 'Menu') keys('<Enter>');
    assert.notDeepEqual([state.cursor.x, state.cursor.y], [at.x, at.y]);
    keys('!', '<Escape>');
    through();
    assert.equal(state.mode, 'play', seen());
  });

  test(tag('the cursor steps to a monster, and a jump marks its squares (C getpos.c)'), () => {
    const s = hero({ monsters: [{ name: 'newt', dx: 3, dy: 0, sleeping: true }], intrinsics: [{ prop: 'Jumping', timeout: 0 }] });
    keys('#jump', '<Enter>');
    through();
    assert.equal(state.pending.kind, 'Position', seen());
    const at = JSON.parse(s.get_observation_json()).player_coord;
    const visited = [];
    for (let i = 0; i < 3; i++) {
      keys('m');
      visited.push(`${state.cursor.x},${state.cursor.y}`);
    }
    assert.ok(visited.includes(`${at.x + 3},${at.y}`), visited.join(' '));
    assert.ok(state.marks.squares.length > 0 && !state.marks.symbol);
    keys('$');
    assert.equal(state.marks.squares.length, 0, 'hidden');
    keys('$');
    assert.equal(state.marks.symbol.ch, '$');
    keys('<Escape>');
    through();
    assert.equal(state.mode, 'play', seen());
  });

}
