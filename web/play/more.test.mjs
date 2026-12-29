// node --test web/play/more.test.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import { escapeMore } from './more.js';

const session = (kept) => ({ afterEscapeJson: (rest) => JSON.stringify(JSON.parse(rest).filter((l) => kept.includes(l))) });

test('an Escape at --More-- drops the rest, the top line with it', () => {
  const state = { mode: 'play', messages: ['b --More--'], message: 'c', session: session([]) };
  escapeMore(state);
  assert.deepEqual([state.messages, state.message], [[], '']);
});

test('an urgent line is still shown, and a question keeps the top line', () => {
  const urgent = { mode: 'play', messages: ['b --More--'], message: 'You die...', session: session(['You die...']) };
  escapeMore(urgent);
  assert.deepEqual([urgent.messages, urgent.message], [[], 'You die...']);
  const asked = { mode: 'prompt', messages: ['b --More--'], message: 'Die? [yn] (n) ', session: session([]) };
  escapeMore(asked);
  assert.equal(asked.message, 'Die? [yn] (n) ');
});
