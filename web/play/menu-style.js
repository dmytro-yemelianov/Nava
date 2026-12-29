// What `menucolors` and `menu_objsyms` do to a window's line, as tty draws it (C wintty.c
// process_menu_window): the object's symbol where the `-` is, and the line's colour and
// attribute from the words on. Pure: a line's markup and pixel colours.
import { esc } from './esc.js';

const NO_COLOR = 8;
// C ATR_BOLD 1, DIM 2, ITALIC 3, ULINE 4, BLINK 5, INVERSE 7
const ATTRS = { 1: 'mb', 2: 'md', 3: 'mi', 4: 'mu', 5: 'c-blink', 7: 'c-pet' };

// The dress of a window line whose symbol column is `at` and whose words begin at `from`;
// null when the item has neither.
export function dressOf(line, { symbol, style }, at, from) {
  const marked = symbol && '-+'.includes(line[at] ?? ' ');
  if (!marked && !style) return null;
  return { at, from, symbol: marked ? symbol : null, style: style ?? null };
}

// The same, moved `by` columns to the right.
export const shifted = (d, by) => d && { ...d, at: d.at + by, from: d.from + by };

const span = (classes, text) => (classes ? `<span class="${classes}">${esc(text)}</span>` : esc(text));

const styleClass = ([color, attr]) => [color === NO_COLOR ? '' : `k${color}`, ATTRS[attr] ?? ''].filter(Boolean).join(' ');

export function dressedLine(line, { at, from, symbol, style }) {
  const head = symbol ? esc(line.slice(0, at)) + span(`k${symbol[1]}`, symbol[0]) + esc(line.slice(at + 1, from)) : esc(line.slice(0, from));
  return head + span(style ? styleClass(style) : '', line.slice(from));
}

// The line with the symbol in it, and the pixel role of each dressed column; `text` is the
// role of the other columns, `color` the first of the sixteen colours' roles.
export function dressedRoles(line, { at, from, symbol, style }, { text, color }) {
  const shown = symbol ? line.slice(0, at) + symbol[0] + line.slice(at + 1) : line;
  const words = style && style[0] !== NO_COLOR ? color + style[0] : text;
  const roleAt = (col) => {
    if (symbol && col === at) return color + symbol[1];
    return col >= from ? words : text;
  };
  return { shown, roleAt };
}
