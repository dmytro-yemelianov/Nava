// The permanent inventory window (C's perm_invent): a list at the right of the picture, or the
// refusal C's terminal gives where there is no room. `|` scrolls it.
import { canvas, term, pixel } from './env.js';
import { state } from './state.js';
import { cellBox } from './cells.js';
import { COLS } from './strings.js';
import { keepLine } from './more.js';

export const ROOM = 240; // the least width of the list, in CSS pixels
const ROWS = 26;
let root = null;

// The lines of the list from its places: a page of each side in turn.
export function standingLines({ slots, page }, rows) {
  const lines = slots.filter((slot) => slot !== '');
  const pages = Math.max(1, Math.ceil(lines.length / rows));
  return lines.slice((page % pages) * rows, (page % pages) * rows + rows);
}

// `room`: the width free beside the picture; the answer is the refusal's [needs, yours].
export function refusal(room, rect, cell) {
  if (room >= ROOM) return null;
  const size = (w, h) => `${Math.floor(h / cell.h)}x${Math.floor(w / cell.w)}`;
  return [`${Math.ceil(rect.height / cell.h)}x${COLS + Math.ceil(ROOM / cell.w)}`, size(rect.width + 2 * room, rect.height)];
}

function element() {
  if (root) return root;
  root = document.createElement('pre');
  root.id = 'standing';
  root.style.cssText = 'position:fixed;top:0;right:0;margin:0;padding:4px;overflow:hidden;font:13px monospace;color:#ccc;background:#000;border:1px solid #555;z-index:5';
  document.body.append(root);
  return root;
}

export function standingDraw() {
  const standing = JSON.parse(state.session?.standingJson?.() ?? 'null');
  if (!standing || !['play', 'prompt', 'prev'].includes(state.mode)) {
    if (root) root.hidden = true;
    return;
  }
  const rect = (pixel ? canvas : term).getBoundingClientRect();
  const room = window.innerWidth - rect.right;
  const no = refusal(room, rect, cellBox(rect));
  if (no) {
    if (root) root.hidden = true;
    if (state.mode === 'prompt') return; // the question stands: the refusal waits for its answer
    // C: two plines, behind --More-- of a line still unread
    const lines = JSON.parse(state.session.refuseStandingJson(...no));
    const pages = JSON.parse(state.session.packJson(JSON.stringify(lines), COLS));
    keepLine(state);
    const said = pages.pop() ?? '';
    state.messages = [...state.messages, ...pages];
    state.message = said;
    requestAnimationFrame(() => window.dispatchEvent(new CustomEvent('nh-redraw')));
    return;
  }
  const list = element();
  list.hidden = false;
  list.style.width = `${Math.floor(Math.min(room, 420)) - 10}px`;
  list.textContent = standingLines(standing, ROWS).join('\n');
}
