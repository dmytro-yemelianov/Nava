// The text windows over the map: the pages of one window, and the windows of a
// turn that wait for their turn, each after the lines C says before it.
import { state } from './state.js';
import { ROWS, STR } from './strings.js';

// A text window is 22 rows: longer text is paged, each page ends with the hint.
export function pagesOf(lines, head = []) {
  const room = ROWS - 2 - head.length - 2;
  const pages = [];
  for (let i = 0; i < Math.max(lines.length, 1); i += room) {
    pages.push([...head, ...lines.slice(i, i + room), '', STR.anyKey]);
  }
  return pages;
}

export function openPages(pages) {
  [state.overlay, ...state.overlayRest] = pages;
}

// The windows of a turn (`windows`), the top-line pages said before each
// (`before`) and after the last (`after`), in C's order.
export function queueWindows(windows, before, after) {
  state.overlayNext = windows.map((lines, i) => ({ lines: before[i] ?? [], win: pagesOf(lines) }));
  state.overlayNext.push({ lines: after, win: null });
  nextStep();
}

// The next lines and window that wait. True while something of the turn is
// still to be read before a key is a command or a question is asked.
function nextStep() {
  const step = state.overlayNext.shift();
  if (!step) return false;
  const over = state.mode === 'over';
  const lines = [...step.lines];
  // C tty_display_nhwindow: --More-- for the line that waits, then the window
  if (lines.length && (step.win || over)) lines[lines.length - 1] += ` ${state.session.moreLabel()}`;
  state.message = step.win || over ? '' : lines.pop() ?? '';
  state.messages = lines;
  if (step.win) {
    openPages(step.win);
    if (!over) state.mode = 'overlay';
    return true;
  }
  return over && lines.length > 0;
}

// The next page of the open text window, or the next window of the turn;
// false when there is none. Escape closes the open window only (wintty.c
// process_text_window, WIN_CANCELLED).
export function nextPage(key) {
  if (key === 'Escape') state.overlayRest = [];
  state.overlay = state.overlayRest.shift() ?? null;
  return state.overlay !== null || nextStep();
}
