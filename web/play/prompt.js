// Commands and prompts on the engine's command API: one generic loop for
// every prompt kind. The page holds no key table and no game text.
import { wasm, LANG } from './env.js';
import { state } from './state.js';
import { keepOptions } from './options.js';
import { COLS, ROWS, STR } from './strings.js';
import { cursorOpened, cursorKey, cursorMenu } from './cursor.js';
import { dirOf } from './dirs.js';
import { asMenu, ynAnswer } from './yn-menu.js';
import { dressOf } from './menu-style.js';
import { moved, pickRows, windowed } from './pick-list.js';
import { writeSave } from './saves.js';
import { freshenBones, keepBones } from './bones.js';
import { hostNow } from './clock.js';
import { addRecord, setEndContext } from './records.js';
import { openPages, pagesOf, queueWindows, nextPage } from './windows.js';

export { openPages, pagesOf, nextPage };

// A key's command from the engine's table (C `parse`: count digits too).
export const commandOf = (key) => JSON.parse(wasm.commandForKey(key));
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

// C getlin adds a character only if ' ' <= c and c != DEL.
const lineChar = (key) => key.length === 1 && key >= ' ' && key !== '\x7f';

// A key as C shows it: ^P for a control key, M-p for a meta key.
export function keyLabel(k) {
  const c = k.charCodeAt(0);
  if (c < 0x20) return `^${String.fromCharCode(c + 64)}`;
  if (c >= 0x80 && c <= 0xff) return `M-${String.fromCharCode(c & 0x7f)}`;
  return k;
}

// A command from a key or the # line. ^P is shown by the page: the engine's
// reply for it is the whole ring.
export function runCommand(cmd) {
  if (cmd === 'prevmsg') {
    state.prev = null;
    prevMessage();
  } else run(cmd);
}

// C global.h LARGEST_INT: get_count clamps the typed count to it.
const LARGEST_INT = 32767;

const kindName = (kind) => (typeof kind === 'string' ? kind : Object.keys(kind)[0]);

// Run a command with the answers so far, then show the reply.
export function run(command, answers = []) {
  state.session.setTime(hostNow()); // C reads the clock as it plays
  freshenBones(state.session); // and opens a bones file when the level is made
  const out = state.session.command_json(JSON.stringify(command), JSON.stringify(answers), COLS);
  replied(out, command, answers);
}

// Space: the engine says whether it waits or is no command (C rest_on_space).
export function spaceKey(wait) {
  state.session.setTime(hostNow());
  freshenBones(state.session);
  replied(state.session.spaceKey(COLS), wait, []);
}

function replied(json, command, answers) {
  const out = JSON.parse(json);
  if (out.error) {
    state.message = out.error;
    return;
  }
  const { reply, pages, before = [] } = out;
  state.mode = 'play';
  state.pending = null;
  state.cursor = null;
  keepOptions();
  keepBones(state.session);
  if (reply.Ask) return ask(command, answers, reply.Ask);
  if (reply.Saved) return saved(reply.Saved.bytes);
  if (reply.Ended) return ended(reply.Ended);
  if (reply.Refused) {
    // a command refused for a pending question only says the question again
    state.message = command !== 'answer' && JSON.parse(state.session.pendingQuestionJson()) ? '' : pages[0] || '';
    // an answer the engine refuses is not asked again at once
    if (command === 'answer') return;
  } else {
    const { is_game_over: over, pages: windows = [] } = reply.Done.observation;
    showPages(pages, over, windows, before);
  }
  askPending();
}

// C is blocked inside a question (yn_function, getlin, a menu): the engine
// gives its words and kind, and the page asks it with the prompt of that kind.
export function askPending() {
  const q = state.mode === 'play' && JSON.parse(state.session.pendingQuestionJson());
  if (!q) return;
  // C tty_yn_function, hooked_tty_getlin, tty_display_nhwindow (a menu): a line
  // still unread is shown behind --More-- before the question. Every kind the
  // engine leaves pending takes the top line or covers it.
  if (state.message) {
    state.messages = [...state.messages, `${state.message} ${state.session.moreLabel()}`];
    state.message = '';
  }
  run('answer');
}

// The lines and the text windows of a turn, in C's order; those of the turn
// that ends the game are read before its questions, as the terminal shows them.
export function showPages(pages, over, windows = [], before = []) {
  state.overlayNext = [];
  if (over) state.mode = 'over';
  if (windows.length) queueWindows(windows, before, pages);
  else if (over) {
    state.messages = [...pages];
    if (state.messages.length) state.messages[state.messages.length - 1] += ` ${state.session.moreLabel()}`;
    else beginEnd();
  } else {
    // C: the last page stays on the top line and the next key is a command.
    state.messages = pages.slice(0, -1);
    state.message = pages.at(-1) ?? '';
  }
}

// Any key passes a --More--; after the last line of a finished game, and after
// its windows, the questions begin.
export function moreKey() {
  state.messages.shift();
  if (!state.messages.length && state.mode === 'over' && !state.overlay) beginEnd();
}

// A key when the lines of a finished game are read: the next window, or the end.
export function overKey(key) {
  if (!state.overlay || !nextPage(key)) beginEnd();
}

const heroName = () => JSON.parse(state.session.statusJson(true, false)).name;

// The game is over (C `end.c done`): the engine asks the disclosure
// questions, shows the tombstone and the score list, and ends with the summary.
export function beginEnd() {
  state.messages = [];
  state.message = '';
  setEndContext(state.session); // C `really_done`: the end time is taken now
  run('disclose');
}

// C `topten`: the record is updated and the dumplog offered; a key starts over.
function ended(summary) {
  const failed = addRecord(summary.record_line); // C: topten.c "Cannot write record file"
  if (failed) state.messages = [...state.messages, `${STR.recordFail(failed)} ${state.session.moreLabel()}`];
  state.over = { dumplog: summary.dumplog, name: heroName() };
  state.overlay = null;
  state.message = STR.ended;
  state.mode = 'ended';
}

// C `dosave`: the game is saved and the session has ended.
// A save the browser cannot store keeps the game running and says why.
function saved(bytes) {
  const failed = writeSave(heroName(), bytes);
  if (failed) {
    state.message = STR.saveFail(failed);
    return;
  }
  // C `dosave`: "Saving..." now; "Be seeing you..." when the screen closes.
  const [saving, bye] = JSON.parse(state.session.saveLinesJson());
  state.message = saving;
  state.bye = bye;
  state.mode = 'saved';
}

function ask(command, answers, question) {
  const asked = asMenu(state.session, question);
  const kind = kindName(asked.kind);
  const prompt = kind === 'Position' ? cursorOpened(asked) : asked;
  if (kind === 'Page') openPages(pagesOf(prompt.kind.Page.lines, prompt.text ? [prompt.text, ''] : []));
  state.mode = 'prompt';
  state.pending = { command, answers, prompt, kind, text: '', count: '' };
  // the list opens with what fits, or with the whole pack when nothing does
  if (kind === 'Item') state.pending.pick = { whole: !prompt.kind.Item.candidates.length, at: 0 };
  if (kind === 'Menu') openMenu(state.pending);
  state.message = kind === 'Menu' ? '' : promptLine();
  fitPrompt();
}

// The prompt as the top line shows it.
function promptLine() {
  const p = state.pending;
  const { prompt, kind, text } = p;
  if (kind === 'Item' && Number(p.count) > 9) return STR.count(Number(p.count)); // C get_count echo
  // no choices (the letter of #adjust): any key answers and no [] is drawn
  const choices = kind === 'YesNo' ? prompt.kind.YesNo.choices : '';
  const base = p.question ?? (kind === 'YesNo' ? `${prompt.text} ${choices ? `[${choices}] ` : ''}` : prompt.text);
  return kind === 'Text' ? `${base} ${text}` : base; // C tty_getlin: the query, a space, the line
}

// A prompt too long for the top line: the lines said before it come first,
// behind --More--, then the whole question (C update_topl, tty_yn_function).
function fitPrompt() {
  const p = state.pending;
  const full = state.message;
  if (full.length < COLS || p.kind === 'Page') return;
  const cut = full.lastIndexOf('  ');
  const lines = cut > 0 ? [full.slice(0, cut), full.slice(cut + 2)] : [full];
  const pages = JSON.parse(state.session.packJson(JSON.stringify(lines), COLS));
  state.messages = [...state.messages, ...pages.slice(0, -1)];
  p.question = pages.at(-1) ?? '';
  state.message = p.question;
}

const answer = (a) => run(state.pending.command, [...state.pending.answers, ynAnswer(state.pending.prompt, a)]);

// The rows of an item question and the one the player is on; null for any other state.
export function itemList() {
  const p = state.mode === 'prompt' && state.pending;
  if (!p || p.kind !== 'Item' || !p.pick) return null;
  const rows = pickRows(p.prompt.kind.Item, p.prompt.text, p.pick.whole, STR.pickList);
  return rows.length ? { rows, at: Math.min(p.pick.at, rows.length - 1) } : null;
}

// The list as a window of the 80 by 24 screen, the picked row marked.
const LIST_ROOM = 20;
function itemWindow() {
  const list = itemList();
  if (!list) return null;
  const from = windowed(list.at, list.rows.length, LIST_ROOM);
  const rows = list.rows.slice(from, from + LIST_ROOM);
  const lines = rows.map((r, i) => `${from + i === list.at ? '>' : ' '} ${r.text}`);
  return {
    lines,
    dress: rows.map((r, i) => dressOf(lines[i], r, 4, 6)),
    kinds: rows.map((_, i) => (from + i === list.at ? 'heading' : 'row')),
    keys: rows.map((r) => r.key),
  };
}

// Any key turns the page; after the last the engine is answered Cancel.
function pageKey(send, key) {
  if (nextPage(key)) return undefined;
  return send('Cancel');
}

// One key in a prompt. Esc is Cancel for every kind.
export function promptKey(key) {
  const { kind, prompt } = state.pending;
  if (kind === 'Page') return pageKey(answer, key);
  if (kind === 'Menu') return menuKey(key); // Esc is the window's: it stops a count first
  if (kind === 'Position') return cursorKey(key, { answer, openMenu }); // Esc after a prefix is not the end
  if (key === 'Escape') return kind === 'Text' && state.pending.text ? clearLine() : answer('Cancel');
  if (kind === 'Item') return itemKey(key, prompt.kind.Item);
  if (kind === 'Direction') return dirKey(key);
  if (kind === 'YesNo') return yesNoKey(key, prompt.kind.YesNo.choices);
  return textKey(key, (text) => answer({ Text: text }), false);
}

// As the tty: the key is lower-cased unless the choices carry a capital.
function yesNoKey(key, choices) {
  if (key.length !== 1) return undefined;
  if (!choices) return answer({ YesNo: key }); // any key answers, its case kept
  const c = /[A-Z]/.test(choices) ? key : key.toLowerCase();
  return choices.includes(c) ? answer({ YesNo: c }) : undefined;
}

// A menu window (C wintty.c process_menu_window). The keys, the pages, the
// letters and the counts are the engine's `WasmMenu`; the page draws it.
// A menu window is 22 lines: the title and a blank line, the rows and, when
// the menu has more than one page, "(n of m)".
const WINDOW_LINES = 22;

function openMenu(p) {
  const { items, mode } = p.prompt.kind.Menu;
  const room = WINDOW_LINES - (p.prompt.text ? 2 : 0);
  const perPage = items.length <= room ? 0 : room - 1;
  p.menu = new wasm.WasmMenu(JSON.stringify(items), mode, perPage);
  p.search = null; // the text of `:` while it is typed
  p.view = JSON.parse(p.menu.view());
}

// The top line of a menu: the typed count, or the search text.
function menuLine() {
  const p = state.pending;
  if (p.search !== null) return `${STR.search}${p.search}`;
  return p.view.count ? STR.count(p.view.count) : '';
}

// The engine's step: go on, ask for a search text, or answer.
function menuStep(step) {
  const p = state.pending;
  if (step.step === 'done') return p.over ? cursorMenu(step.answer, { answer, openMenu }) : answer(step.answer);
  if (step.step === 'search') p.search = '';
  p.view = JSON.parse(p.menu.view());
  state.message = menuLine();
  return undefined;
}

function menuKey(key) {
  const p = state.pending;
  if (p.search === null) return menuStep(JSON.parse(p.menu.key(key)));
  // the "Search for:" line of `:` (C tty_getlin); Enter ticks the matches
  // C getlin: the first Escape empties a line with text; on an empty line it cancels
  if (key === 'Escape' && p.search) {
    p.search = '';
    state.message = menuLine();
    return undefined;
  }
  if (key === 'Escape' || key === 'Enter') {
    const text = key === 'Enter' ? p.search : '';
    p.search = null;
    return menuStep(JSON.parse(p.menu.search(text)));
  }
  if (key === 'Backspace') p.search = p.search.slice(0, -1);
  else if (lineChar(key)) p.search += key;
  state.message = menuLine();
  return undefined;
}

// The lines of a pending menu's current page, drawn like an overlay window;
// `kinds` says what each is (heading, plain, row) and `rowAt` which menu row
// a window line shows.
export function menuWindow() {
  const list = itemWindow();
  if (list) return list;
  const p = state.mode === 'prompt' && state.pending;
  if (!p || p.kind !== 'Menu' || !p.view) return null;
  const { items } = p.prompt.kind.Menu;
  const title = p.prompt.text;
  const lines = title ? [title, ''] : [];
  const kinds = title ? ['heading', 'plain'] : [];
  const rowAt = new Map();
  const dress = [];
  for (const r of p.view.rows) {
    const it = items[r.row];
    rowAt.set(lines.length, r.row);
    if (r.letter === null) {
      dress[lines.length] = dressOf(it.text, it, 0, 0);
      lines.push(it.text);
      kinds.push(it.heading ? 'heading' : 'plain');
    } else {
      const unticked = it.preselected ? '+' : '-';
      const mark = r.ticked === null ? unticked : r.ticked === 0 ? '*' : '#';
      const line = `${r.letter} ${mark} ${it.text}`;
      dress[lines.length] = dressOf(line, it, 2, 4);
      lines.push(line);
      kinds.push('row');
    }
  }
  if (p.view.label) lines.push(STR.pageOf(...p.view.label));
  return { lines, kinds, rowAt, dress };
}

export const menuLines = () => menuWindow()?.lines ?? null;
export const menuDress = () => menuWindow()?.dress ?? [];

// The window lines drawn as headings.
export const menuHeadings = () => {
  const w = menuWindow();
  return w ? w.kinds.flatMap((k, i) => (k === 'heading' ? [i] : [])) : [];
};

// The key that picks the menu row drawn on a window line (a tap), if any.
export function menuTapKey(line) {
  const win = menuWindow();
  if (win?.keys) return win.keys[line] ?? null;
  const row = win?.rowAt.get(line);
  if (row === undefined) return null;
  return state.pending.view.rows.find((r) => r.row === row)?.letter ?? null;
}

// Digits before the letter are C getobj's count: ItemCount(letter, n).
// not modelled: C getobj takes Enter and a space as Esc (quitchars); here Enter picks the row (ui)
function itemKey(key, item) {
  const p = state.pending, list = itemList();
  const to = list && moved(key, list.at, list.rows.length);
  if (list && to !== null) {
    p.pick.at = to;
  } else if (key === 'Enter') {
    if (list) itemKey(list.rows[list.at].key, item);
  } else if (key === '?' || key === '*') {
    p.pick = { whole: key === '*' || !item.candidates.length, at: 0 };
  } else if (/^[0-9]$/.test(key)) {
    p.count = String(Math.min(Number(p.count + key), LARGEST_INT));
    state.message = promptLine();
  } else if (key === 'Backspace') {
    p.count = p.count.slice(0, -1);
    state.message = promptLine();
  } else if (/^[A-Za-z#$-]$/.test(key)) {
    const n = Number(p.count);
    answer(n > 0 ? { ItemCount: [key, n] } : { Item: key });
  }
}

function dirKey(key) {
  // C getdir: `?` shows its help, and the question stays
  if (key === '?') return openPages(pagesOf(JSON.parse(state.session.directionHelpJson())));
  const d = key.length === 1 ? dirOf(key) : null;
  // C getdir: its quitchars leave; any other key is told it is no direction
  const stray = key.length === 1 && key !== ' ' ? { Text: key } : 'Cancel';
  answer(d ? { Direction: d[0] } : stray);
}

// Line editing for a Text prompt and the # line.
// A prompt's line goes as typed (C getlin: an empty line changes nothing, spaces
// take a name away); the # line is trimmed, it names a command.
export function textKey(key, submit, trim = true) {
  const p = state.pending;
  if (key === 'Enter') return submit(trim ? p.text.trim() : p.text);
  if (key === 'Backspace') p.text = p.text.slice(0, -1);
  else if (lineChar(key) && p.text.length < 255) p.text += key; // C BUFSZ
  showLine();
}

function showLine() {
  const p = state.pending;
  const line = p.ext ? `# ${p.text}` : promptLine();
  state.message = line.length >= COLS ? line.slice(line.length - (COLS - 1)) : line;
}

// C hooked_tty_getlin: Escape on a line with text empties it and asks on.
function clearLine() {
  state.pending.text = '';
  showLine();
}

// A command named after `#`: C first says that a pending `m` has no effect on it, behind --More--.
function runTyped(cmd) {
  const said = state.session.typedByName(JSON.stringify(cmd));
  runCommand(cmd);
  if (said) state.messages.unshift(`${said} ${state.session.moreLabel()}`);
}

// A command by its C name, from a button.
export function runNamed(name) {
  runCommand(JSON.parse(wasm.command_for_name_json(name, LANG)));
}

// A tap on a map square answers a position question; in play it travels
// there through the travel command. False when the tap is not taken.
// not modelled: C's mouse click, cmd.c domouseaction: only a far click travels
// (dotravel_target, no question); the hero's and adjacent squares pick their
// own command, up, down, pickup, rest, kick, open, search or a step (F238)
export function tapMap(x, y) {
  if (!state.session || state.overlay) return false;
  const at = { Position: { x, y } };
  if (state.mode === 'prompt' && state.pending.kind === 'Position') answer(at);
  else if (state.mode === 'play' || state.mode === 'prev') {
    state.message = '';
    run(JSON.parse(wasm.command_for_name_json('travel', LANG)), [at]);
  } else return false;
  return true;
}

// The line of a text question or of `#`, typed into a field.
export function setLine(text) {
  if (state.mode !== 'prompt' || state.pending.kind !== 'Text') return;
  state.pending.text = text.slice(0, 255); // C BUFSZ
  showLine();
}

// `#`: a text line, then the command by its C name.
export function startExt() {
  state.mode = 'prompt';
  state.pending = { ext: true, kind: 'Text', text: '' };
  state.message = '# ';
}

export function extKey(key) {
  if (key === 'Escape' && state.pending.text) return clearLine();
  if (key === 'Escape') {
    state.mode = 'play';
    state.pending = null;
    state.message = '';
    return;
  }
  textKey(key, (name) => {
    state.mode = 'play';
    state.pending = null;
    const cmd = JSON.parse(wasm.command_for_name_json(name, LANG));
    if (cmd.Unknown) state.message = cmd.Unknown;
    else if (name) runTyped(cmd);
    else state.message = '';
  });
}

// ^P, the C tty way: each press shows the next older line.
export function prevMessage() {
  const lines = JSON.parse(state.session.messages_json());
  const at = state.prev === null ? lines.length - 1 : Math.max(state.prev - 1, 0);
  state.prev = lines.length ? at : null;
  state.message = lines[at] || '';
  state.mode = 'prev';
}
