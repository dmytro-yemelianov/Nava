// The hero's name, asked as C's `askname` asks it and kept in the browser for the next games, as
// C keeps `OPTIONS=name:`. What a name may hold and the words of the question are the engine's.
import { wasm, LANG } from './env.js';

const KEY = 'nethacked.name';
const [ASK, AGAIN] = JSON.parse(wasm.asknameTextsJson(LANG));
// Without storage the name lasts as long as the page.
let memory = '';
// The line being typed: `rename` when a name stood already, `again` after an empty answer.
let line = null;

// The name kept, '' while there is none.
export function keptName() {
  let name = memory;
  try {
    name = localStorage.getItem(KEY) ?? memory;
  } catch { /* storage unavailable */ }
  name = wasm.asknameLine(name);
  return wasm.asknameTakes(name) ? name : '';
}

function keep(name) {
  memory = name;
  try {
    localStorage.setItem(KEY, name);
  } catch { /* storage full or unavailable */ }
}

// The question is open while a player has no name, or changes hers.
const open = () => (line ??= keptName() ? null : { text: '', rename: false, again: false });

export const nameAsked = () => open() !== null;
export const nameText = () => open()?.text ?? '';
export function askName() {
  if (!open()) line = { text: '', rename: true, again: false };
}
// A change that was not finished is forgotten.
export function nameDrop() {
  line = null;
}

export function setNameLine(text) {
  if (open()) line.text = wasm.asknameLine(text);
}

// The question's lines.
export function nameLines() {
  const { text, again } = open();
  return [...(again ? [`  ${AGAIN}`] : []), `  ${ASK}${text}`];
}

// A key of the question. C tty_askname: Escape, and an empty answer, ask again; a name that is
// being changed is left as it was by Escape on an empty line. True when a new name was taken.
export function nameKey(key) {
  const { text, rename } = open();
  if (key === 'Backspace') setNameLine([...text].slice(0, -1).join(''));
  else if (key === 'Escape' && rename && !text) line = null;
  else if (key === 'Enter' && wasm.asknameTakes(text)) {
    keep(text);
    line = null;
    return true;
  } else if (key === 'Enter' || key === 'Escape') line = { text: '', rename, again: true };
  else if ([...key].length === 1 && key >= ' ' && key !== '\x7f') setNameLine(text + key);
  return false;
}
