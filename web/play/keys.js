// What a pressed key is before it is a command or an answer: an arrow as the move it stands for,
// a key as C shows it, and a typed key under number_pad.
import { state } from './state.js';

const ARROWS = { ArrowLeft: 'h', ArrowDown: 'j', ArrowUp: 'k', ArrowRight: 'l' };
// An arrow is a move on the map, in a direction and in a position prompt only.
// A menu, a text line, an any-key or a letter prompt ignores it (the tty reads
// an arrow there as ESC first, never as a letter): it stays 'Arrow...' and the
// page drops it.
export function arrowKey(k) {
  if (!ARROWS[k]) return k;
  const p = state.mode === 'prompt' && state.pending;
  return !p || p.kind === 'Direction' || p.kind === 'Position' ? ARROWS[k] : k;
}

// A key as C shows it: ^P for a control key, M-p for a meta key.
export function keyLabel(k) {
  const c = k.charCodeAt(0);
  if (c < 0x20) return `^${String.fromCharCode(c + 64)}`;
  if (c === 0x7f) return '^?';
  if (c >= 0x80 && c <= 0xff) return `M-${String.fromCharCode(c & 0x7f)}`;
  return k;
}

// The keys C's tty reads as characters: Enter as `^J` (ICRNL stays on), Backspace as DEL. The
// Delete key's DEL only erases a count.
const BYTES = { Enter: '\n', Backspace: '\x7f', Delete: '\x7f' };
export const byteOf = (k) => BYTES[k] ?? k;

// The key as the default map has it under number_pad: '' when there is nothing to do yet (the
// count's prefix), null when it is bound to nothing. `state.plain`: no typed character (an arrow,
// a button of the page), which is taken as it is.
export function padded(key, command) {
  if (state.plain || key.length !== 1 || !state.session.padKey) return key;
  return JSON.parse(state.session.padKey(key, command));
}
