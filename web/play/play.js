// NetHackED clean terminal: an 80x24 NetHack-style screen driven only by the
// keyboard. Line 0 is the message line, lines 1-21 the map, 22-23 status.
// URL options: ?pack=<bundled pack id>  ?lang=uk  ?seed=<n>

import { wasm, term, pixel, params, BASE, LANG } from './env.js';
import { state } from './state.js';
import { COLS, STR, ROLES, PETS } from './strings.js';
import { moreKey, overKey, commandOf, itemList, showPages, openPages, nextPage, runCommand, askPending, promptKey, runNamed, spaceKey, extKey, startExt, prevMessage, unknownKey, eraseCount } from './prompt.js';
import { arrowKey, byteOf, padded } from './keys.js';
import { draw } from './draw.js';
import { keepOptions, storedOptions, toggleDrawn, toggleTutorial } from './options.js';
import { pagesOf, queueWindows } from './windows.js';
import { saves, readSave, forgetSave } from './saves.js';
import { setEndContext, downloadDumplog, scoreLines } from './records.js';
import { giveBones } from './bones.js';
import { savedPack } from './saved-pack.js';
import { latinKey } from './layout.js';
import { forgetSeed, startClock, packBytes, listRules, nextRules, rulesChosen, rulesId } from './start.js';
import { askFruit, toggleExplore, choiceBegun, choiceDrop, choiceKey, choicePet, choiceRole, choiceSession, exploreOn, lineTyping, savesOpen } from './choice.js';
import { hallReady } from './hall.js';
import { fpCommand, fpDying, fpHallKey, fpHallShown, fpHurry, fpKey, fpSmall, fpStart, fpToggle } from './fp.js';
import { soundKey } from './sound.js';
import { splashKey, splashStart } from './splash.js';
import { mapFrame } from './minimap.js';
import { panelToggle } from './panel.js';
import { helpKey, helpOpen, helpStart, helpToggle } from './help.js';

// The hall has taken a hero.
function takeHero(i) {
  choiceRole(ROLES[i][0]);
  draw();
}

let starting = false; // a choice or a saved game is taken and its ruleset is on its way

async function startGame() {
  starting = true;
  try {
    try {
      state.session = choiceSession(await packBytes());
      state.message = '';
      state.packLabel = rulesId();
    } catch (e) {
      state.session = choiceSession(null);
      state.message = STR.packFail(e.message || e);
      state.packLabel = '';
    }
  } finally {
    starting = false;
  }
  forgetSeed();
  giveBones(state.session);
  // Dev mode (`?dev=1`) allows the `stage` action: session.step('stage', json).
  if (params.get('dev') === '1') state.session.setDev(true);
  setEndContext(state.session);
  state.over = null;
  state.messages = [];
  state.prev = null;
  state.pickMessage = '';
  const clock = startClock(state.session);
  const { legend, greeting } = JSON.parse(state.session.openingJson());
  keepOptions();
  const failed = state.message;
  const lines = failed ? clock : [...greeting, ...clock];
  state.mode = 'play';
  // C com_pager("legacy"): the legend has a window of its own, before the greeting
  if (legend.length && !failed) queueWindows([pagesOf(legend).flat()], [[]], packed(lines));
  else if (lines.length) greet(lines);
  // C reroll_menu: she may be made again before the game greets her
  askPending();
  draw();
}

// F2 / F3 / F4: display system, palette, visual effects (pixel renderer only).
function onDisplayKey(key) {
  if (key === 'F8' || key === 'F9') {
    toggleDrawn(key === 'F8' ? 'time' : 'showexp');
    draw();
    return true;
  }
  if (!pixel) return false;
  const label = key === 'F2' ? pixel.cycleSystem() : key === 'F3' ? pixel.cyclePalette() : key === 'F4' ? pixel.cycleEffects() : null;
  if (label === null) return false;
  try { localStorage.setItem('nethacked.pixel', JSON.stringify(Array.from(pixel.state()))); } catch { /* storage unavailable */ }
  if (state.mode !== 'pick') state.message = label;
  draw();
  return true;
}

// Whether the keys are the letters of a line (a name, a search text), not commands.
function typing() {
  if (state.mode === 'pick' && lineTyping()) return true;
  const p = state.mode === 'prompt' && state.pending;
  return Boolean(p) && (p.kind === 'Text' || typeof p.search === 'string');
}

// The key of a keydown, as C sees it: Ctrl+letter is a control character,
// Alt+letter is the letter | 0x80 (e.key is unreliable under Alt).
function keyOf(e) {
  if (e.metaKey) return null;
  if (e.altKey) {
    if (/^Digit\d$/.test(e.code)) return String.fromCharCode(e.code.charCodeAt(5) | 0x80);
    if (!/^Key[A-Z]$/.test(e.code)) return null;
    const c = e.shiftKey ? e.code[3] : e.code[3].toLowerCase();
    return String.fromCharCode(c.charCodeAt(0) | 0x80);
  }
  if (e.ctrlKey) {
    const c = latinKey(e);
    if (c === '_') return '\x1f'; // C('_'): retravel
    return /^[a-z]$/i.test(c) ? String.fromCharCode(c.toUpperCase().charCodeAt(0) & 0x1f) : null;
  }
  return arrowKey(typing() ? e.key : latinKey(e));
}

// Continue a saved game, under the rule pack it names, which is looked for first.
function continueGame(name) {
  const bytes = readSave(name);
  const needs = JSON.parse(wasm.saveRulesetJson(bytes));
  if (!needs || needs.id === 'vanilla') return resume(name, () => wasm.restoreSave(bytes), '');
  starting = true;
  savedPack(wasm, needs).catch(() => null).then((pack) => {
    starting = false;
    // without the pack the engine says which one the save needs, and the save stays
    resume(name, () => (pack ? wasm.restoreSaveWithPack(bytes, pack) : wasm.restoreSave(bytes)), needs.id);
    draw();
  });
}

// The save is deleted once restored (C `dorecover` removes the file); a refused restore shows
// the engine's message.
function resume(name, restore, packLabel) {
  try {
    const r = restore();
    choiceDrop();
    state.packLabel = packLabel;
    state.session = r.take();
    state.session.keepOptions(storedOptions(), exploreOn());
    // C: the file of an explore or debug game goes only if she does not keep it
    const asks = state.session.keepSaveQuestion();
    if (!asks) forgetSave(name);
    giveBones(state.session);
    keepOptions();
    if (params.get('dev') === '1') state.session.setDev(true);
    setEndContext(state.session);
    state.over = null;
    state.messages = [];
    state.prev = null;
    const greeting = JSON.parse(r.greetingJson());
    state.pickMessage = '';
    state.mode = 'play';
    if (asks) askKeepSave(name, greeting, asks);
    else goOn(greeting);
  } catch (e) {
    state.pickMessage = String(e.message || e);
  }
}

// The restored game's clock starts, after its greeting and the question of the save file.
function goOn(greeting) {
  greet([...greeting, ...startClock(state.session)]);
  askPending();
}

// C unixmain.c: `y_n` after the greeting, each of whose pages is read first.
let keptName = null;
function askKeepSave(name, greeting, question) {
  keptName = name;
  state.messages = packed(greeting).map((page) => `${page} ${state.session.moreLabel()}`);
  state.message = `${question} [yn] (n)`;
  state.mode = 'keep';
}

// Only `y` keeps the file; `n`, Escape, Space and Enter are the default, no.
function keepSaveKey(key) {
  if (!['y', 'n', 'Escape', ' ', 'Enter'].includes(key)) return;
  if (key !== 'y') forgetSave(keptName);
  state.message = '';
  state.mode = 'play';
  goOn([]);
}

// The list of scores over the start screen; a key turns its pages, then goes back.
function openScores() {
  const show = (rules) => {
    state.overlayNext = [];
    openPages(pagesOf(scoreLines(rules)));
    state.mode = 'scores';
  };
  if (!rulesChosen()) return show('');
  // the chosen rules' name is their pack's to tell; keys wait for it
  starting = true;
  packBytes()
    .then((bytes) => show(wasm.WasmPack.fromNhpack(bytes).scoresRuleset()))
    .catch((e) => { state.pickMessage = STR.packFail(e.message || e); })
    .finally(() => { starting = false; draw(); });
}

// `+`: the next ruleset for the game to come; the hall's portraits are of its heroes.
function chooseRules() {
  nextRules();
  hallReady().then(draw);
}

// A key of the start screen: a saved game, the pet, else the choice of a character. `p` changes
// the pet before the questions, as the hall's line says. A question the hall hides takes no key.
function pickKey(key) {
  if (starting) return;
  const at = key.charCodeAt(0) - 49;
  const game = savesOpen() && key.length === 1 && at >= 0 && at < saves().length;
  if (lineTyping()) return game ? continueGame(saves()[at]) : void choiceKey(key);
  if (key === '&') return void choiceKey(key);
  if (key === '%') return askFruit();
  if (key === '!') return toggleExplore();
  if (key === '^') return toggleTutorial();
  if (key === '+') return chooseRules();
  if (key === '#') return openScores();
  if (key === '=' || (key === 'p' && !choiceBegun())) {
    state.pet = (state.pet + 1) % PETS.length;
    choicePet();
    return;
  }
  if (game) return continueGame(saves()[at]);
  if (fpHallShown()) return;
  if (choiceKey(key)) startGame();
}

// Engine lines as top-line pages, --More-- between them (C `update_topl`).
function greet(lines) {
  showPages(packed(lines), false);
}

const packed = (lines) => JSON.parse(state.session.packJson(JSON.stringify(lines), COLS));

function playKey(key) {
  state.message = '';
  if (key === 'Escape') return state.session.escapeKey();
  const byte = byteOf(key);
  if ((byte === '\x7f' || byte === '\x08') && eraseCount(byte)) return;
  if (key === 'Delete') return;
  const typed = padded(byte, true);
  if (typed === '') return;
  const cmd = typed && commandOf(typed);
  // C binds Space to nothing unless rest_on_space makes it wait
  if (typed === ' ') spaceKey(commandOf('.'));
  else if (!cmd && typed === '#') startExt();
  else if (cmd) fpCommand(cmd, () => runCommand(cmd), draw);
  else unknownKey(byte);
}

function modalKey(key) {
  if (state.messages.length) {
    // --More--: any key advances; Escape drops the rest of the turn's lines.
    moreKey(key);
  } else if (state.mode === 'keep') keepSaveKey(key);
  else if (state.mode === 'saved') {
    endGame();
    state.pickMessage = state.bye;
  } else if (state.mode === 'over') overKey(key);
  else if (state.mode === 'ended') {
    if (key === 'd') downloadDumplog(state.over.dumplog, state.over.name);
    else endGame();
  } else if (state.mode === 'overlay') {
    if (nextPage(key)) return true;
    state.mode = 'play';
    askPending();
  } else if (state.mode === 'prompt' && state.overlay && state.pending.kind !== 'Page') nextPage(key);
  else if (state.mode === 'prompt') (state.pending.ext ? extKey : promptKey)(key);
  else return false;
  return true;
}

function endGame() {
  state.mode = 'pick';
  state.session = null;
}

// Enter on a button or a link that has the focus presses it
const pressing = (e) => e.key === 'Enter' && e.target.closest?.('button, a[href]');

function onKey(e) {
  // the touch bar's line types for itself; the sound's controls have keys of their own
  if (soundKey(e) || e.target.closest?.('.project-links a') || e.target.id === 'touch-line' || pressing(e)) return;
  if (splashKey(e, draw)) return;
  if (!e.metaKey && fpDying()) {
    e.preventDefault();
    return;
  }
  if (!['Shift', 'Control', 'Alt', 'Meta'].includes(e.key)) fpHurry();
  if (e.key === 'F1') {
    e.preventDefault();
    if (!e.repeat) helpToggle(draw);
    return;
  }
  if (helpOpen() && !/^F\d+$/.test(e.key)) {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    e.preventDefault();
    helpKey(latinKey(e), draw);
    return;
  }
  if (onDisplayKey(e.key)) {
    e.preventDefault();
    return;
  }
  const window_ = { F6: fpToggle, F7: fpSmall, F10: panelToggle }[e.key];
  if (window_) {
    e.preventDefault();
    if (!e.repeat) window_(draw);
    return;
  }
  if (state.mode === 'pick' && !lineTyping() && !e.ctrlKey && !e.metaKey && !e.altKey && fpHallKey(latinKey(e), takeHero, draw)) {
    e.preventDefault();
    return;
  }
  const byFacing = fpKey(e);
  if (byFacing === '') {
    e.preventDefault();
    return;
  }
  const key = byFacing ?? keyOf(e);
  const typedAt = state.mode === 'play' || state.mode === 'prev' ? ['Delete'] : [];
  const named = ['Escape', 'Enter', 'Backspace', ...typedAt, ...(itemList() ? ['ArrowUp', 'ArrowDown', 'PageUp', 'PageDown', 'Home', 'End'] : [])];
  if (key === null || (key.length > 1 && !named.includes(key))) return;
  e.preventDefault();
  // no typed character for number_pad: an arrow, a facing, a button's synthetic event
  state.plain = byFacing != null || e.key.startsWith('Arrow') || e.isTrusted === false;
  if (state.mode === 'pick') pickKey(key);
  else if (state.mode === 'scores') {
    if (!nextPage(key)) state.mode = 'pick';
  }
  else if (state.mode === 'prev' && key === '\x10') prevMessage();
  else if (modalKey(key)) {
    /* handled */
  } else {
    state.mode = 'play';
    state.prev = null;
    playKey(key);
  }
  draw();
}

window.addEventListener('keydown', onKey);
window.addEventListener('nh-command', (e) => {
  fpHurry();
  if (state.mode !== 'play' && state.mode !== 'prev') return;
  state.mode = 'play';
  state.prev = null;
  state.message = '';
  fpCommand(e.detail, () => runNamed(e.detail), draw);
  draw();
});
window.addEventListener('nh-redraw', draw);

if (pixel) {
  const t0 = performance.now();
  const loop = (now) => {
    if (pixel.frame((now - t0) / 1000)) mapFrame();
    requestAnimationFrame(loop);
  };
  requestAnimationFrame(loop);
}

listRules().then(draw);
// The editor is in a tab of its own: what was saved there is here on the way back.
window.addEventListener('focus', () => { if (state.mode === 'pick') listRules().then(draw); });
splashStart(draw);
draw();
fpStart(draw, takeHero);
helpStart(draw);
const handbook = document.getElementById('handbook-link');
handbook.textContent = STR.handbook;
const editor = document.getElementById('packs-link');
editor.href = `${BASE}packs.html`;
editor.textContent = STR.packEditor;
if (LANG === 'uk') handbook.search = editor.search = '?lang=uk';
term.focus();
