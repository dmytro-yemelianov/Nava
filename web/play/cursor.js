// The getpos cursor: a map position the player moves with keys (C getpos). What a key
// means is the engine's; the page draws what comes back.
import { state } from './state.js';
import { COLS } from './strings.js';
import { openPages, pagesOf } from './windows.js';
import { padded } from './keys.js';

// C getpos starts at the square its caller passes; the engine says which for
// this prompt (C dotravel: the cached goal, else the hero).
export function cursorStart(prompt) {
  state.cursor = JSON.parse(state.session.cursorStartJson(prompt.id, prompt.text));
  loadMarks();
}

const loadMarks = () => (state.marks = JSON.parse(state.session.cursorMarksJson()));

// The cursor of `prompt` opens. The first of a game shows C's tip in a window,
// and the line over the map is then the one it names (C getpos).
export function cursorOpened(prompt) {
  cursorStart(prompt);
  const tip = JSON.parse(state.session.cursorTipJson(prompt.id, prompt.text));
  if (!tip) return { ...prompt, text: state.session.cursorLine(prompt.text) };
  openPages(pagesOf(tip.window));
  return { ...prompt, text: tip.line };
}

// One key. `to.answer` ends the question, `to.openMenu` shows a menu over it.
export function cursorKey(typed, to) {
  const key = padded(typed, false);
  if (!key) return;
  const { x, y } = state.cursor;
  stepped(state.session.cursorKeyJson(key, x, y), to);
}

// The menu over the cursor is answered: the cursor's question is asked on.
export function cursorMenu(picked, to) {
  const { over, line } = state.pending;
  state.pending = over;
  state.message = line;
  stepped(state.session.cursorMenuJson(JSON.stringify(picked)), to);
}

// Draws the engine's step: the square, a window, the line over the map, a menu, the end.
function stepped(json, to) {
  const step = JSON.parse(json);
  if (!step) return;
  state.cursor = step.at;
  loadMarks();
  if (step.page) openPages(pagesOf(step.page));
  if (step.top) {
    const lines = JSON.parse(state.session.packJson(JSON.stringify(step.top), COLS));
    state.message = lines.pop() ?? '';
    state.messages = lines;
  }
  if (step.menu) {
    state.pending = { kind: 'Menu', prompt: step.menu, over: state.pending, line: state.message };
    state.message = '';
    to.openMenu(state.pending);
  }
  if (step.end) to.answer(step.end);
}
