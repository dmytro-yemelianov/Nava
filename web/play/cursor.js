// The getpos cursor: a map position the player moves with keys (C getpos).
import { state } from './state.js';
import { dirOf } from './dirs.js';
import { openPages, pagesOf } from './windows.js';

const COLNO = 80;
const ROWNO = 21;

// C getpos starts at the square its caller passes; the engine says which for
// this prompt (C dotravel: the cached goal, else the hero).
export function cursorStart(promptId) {
  state.cursor = JSON.parse(state.session.cursorStartJson(promptId));
  loadMarks();
}

const loadMarks = () => (state.marks = JSON.parse(state.session.cursorMarksJson()));

// The cursor of `prompt` opens. The first of a game shows C's tip in a window,
// and the line over the map is then the one it names (C getpos).
export function cursorOpened(prompt) {
  cursorStart(prompt.id);
  const tip = JSON.parse(state.session.cursorTipJson(prompt.id, prompt.text));
  if (!tip) return prompt;
  openPages(pagesOf(tip.window));
  return { ...prompt, text: tip.line };
}

// One key: move (8 for a capital) and return null, or return the picked
// position on . , ; : . The engine takes the keys of the map's things and marks.
export function cursorKey(key) {
  const c = state.cursor;
  const stepped = JSON.parse(state.session.cursorKeyJson(key, c.x, c.y));
  if (stepped) {
    state.cursor = stepped;
    loadMarks();
    return null;
  }
  const d = key.length === 1 ? dirOf(key.toLowerCase()) : null;
  if (d && (d[1] || d[2])) {
    const n = key === key.toLowerCase() ? 1 : 8;
    c.x = Math.min(COLNO - 1, Math.max(0, c.x + d[1] * n));
    c.y = Math.min(ROWNO - 1, Math.max(0, c.y + d[2] * n));
  } else if (['.', ',', ';', ':'].includes(key)) {
    return { x: c.x, y: c.y };
  }
  return null;
}
