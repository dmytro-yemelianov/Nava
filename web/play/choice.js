// The choice of a character before a new game: one engine object (C `genl_player_setup`) asks in
// the page's language, takes the keys and at last becomes the game. The page holds no rule of who
// fits whom.
import { storedOptions } from './options.js';
import { wasm, LANG, pixel } from './env.js';
import { state } from './state.js';
import { STR, PETS } from './strings.js';
import { saves } from './saves.js';
import { seedNow } from './start.js';
import { choiceKeyOf, choiceScreen, turn } from './choice-text.js';

let made = null, page = 0, begun = false, shown = null;
// The explore mode, which `!` turns: C's `-X`.
let explore = false;
export const toggleExplore = () => { explore = !explore; };
export const exploreLabel = () => STR.explore(explore);
// The fruit's name as typed (empty leaves C's default), and the line being typed, `from` what the
// screen showed before.
let fruit = '', line = null;

function make(role) {
  const choice = new wasm.WasmChoice(seedNow(), STR.hero, PETS[state.pet], LANG, role);
  choice.setFruit(fruit);
  return choice;
}
const now = () => made ??= make('');

// Past the first screen: the hall gives way to the questions.
export const choiceBegun = () => begun;

export const fruitTyping = () => line !== null;
export const fruitName = () => now().fruit();
export function setFruitLine(text) {
  if (line) line.text = text.slice(0, 255); // C BUFSZ
}

export function choiceDrop() {
  line = null;
  made?.free();
  made = null;
  page = 0;
  begun = false;
}

function said() {
  const lines = JSON.parse(made.messagesJson());
  if (lines.length) state.pickMessage = lines.join(' ');
}

// The hall has taken a hero: the role is chosen, the rest is asked.
export function choiceRole(role) {
  choiceDrop();
  made = make(role);
  begun = true;
  said();
}

export const choicePet = () => made?.setPet(PETS[state.pet]);

function frame() {
  const games = saves().map((name, i) => `${i + 1} - ${STR.cont}: ${name}`).join('   ');
  const foot = [
    '',
    `  = - ${STR.pet}: ${STR.pets[PETS[state.pet]]}`,
    `  % - ${STR.fruit}: ${now().fruit()}`,
    `  ! - ${exploreLabel()}`,
    `  # - ${STR.scores}`,
    games && `  ${games}`,
    state.packLabel && `  ${STR.pack}: ${state.packLabel}`,
  ].filter((l, i) => i === 0 || l);
  if (!begun) foot.push('', `  ${STR.pickHint}`, ...(pixel ? [`  ${STR.displayKeys}`] : []));
  const title = ['', `  ${STR.tagline}`, '  from Yemelianov (Emelyanov Dmytro)', ''];
  return { title, foot, message: state.pickMessage, of: STR.pageOf };
}

// `%`: the fruit's name, asked as C's option menu asks it (tty getlin). The hall gives way.
export function askFruit() {
  if (line) return;
  line = { text: '', from: begun };
  begun = true;
}

// C hooked_tty_getlin: Escape empties a line with text, else it cancels; an empty line leaves
// the name as it was, and so does a line of blanks.
function fruitKey(key) {
  if (key === 'Backspace') line.text = [...line.text].slice(0, -1).join('');
  else if (key === 'Escape' && line.text) line.text = '';
  else if (key === 'Enter' || key === 'Escape') {
    if (key === 'Enter' && line.text.trim()) {
      fruit = line.text;
      now().setFruit(fruit);
    }
    begun = line.from;
    line = null;
  } else if ([...key].length === 1 && key >= ' ' && key !== '\x7f') line.text += key;
}

// The screen's lines. A choice already made waits for its ruleset on the screen it left.
export function choiceLines() {
  if (line) return [`${STR.fruitAsk} ${line.text}`];
  const view = JSON.parse(now().viewJson());
  if (view) shown = choiceScreen(view, page, frame());
  return shown.lines;
}

// A key of the choice. True when the character is chosen; a choice that was left starts over.
export function choiceKey(key) {
  if (line) {
    fruitKey(key);
    return false;
  }
  if (key === '%') {
    askFruit();
    return false;
  }
  if (!shown) choiceLines();
  const to = turn(key, page, shown.pages);
  if (to !== null) {
    page = to;
    return false;
  }
  const given = choiceKeyOf(key);
  if (given === null) return false;
  const before = now().viewJson();
  state.pickMessage = '';
  const step = made.key(given);
  said();
  if (step === 'quit') choiceDrop();
  else if (step === 'asking' && made.viewJson() !== before) {
    // a tick keeps the page; another question starts at its first
    if (JSON.parse(before).prompt !== JSON.parse(made.viewJson()).prompt) page = 0;
    begun = true;
  }
  return step === 'done';
}

// The key of the row a tap fell on, if any.
export const choiceTapKey = (row) => shown?.keys.get(row) ?? null;

// What the touch bar offers while the choice waits.
export function choiceBarData() {
  if (line) return { typing: line.text };
  const view = JSON.parse(now().viewJson());
  if (!view) return null;
  return {
    yesno: !view.lines.length,
    paged: (shown?.pages ?? 1) > 1,
    rows: view.lines.filter((l) => l.key).map((l) => l.key),
    pet: `${STR.pet}: ${STR.pets[PETS[state.pet]]}`,
    fruit: `${STR.fruit}: ${now().fruit()}`,
    explore: exploreLabel(),
    scores: STR.scores,
    saved: saves(),
  };
}

// The chosen character's game, on the pack's ruleset when its `bytes` are given.
export function choiceSession(bytes) {
  const pack = bytes && wasm.WasmPack.fromNhpack(bytes); // a bad pack leaves the choice
  const chosen = made;
  made = null;
  choiceDrop();
  chosen.setOptions(storedOptions());
  chosen.setExplore(explore);
  return pack ? chosen.intoPackSession(pack) : chosen.intoSession();
}

// The hero the game to come would give for `role`, the rest left to chance, for the hall's portrait.
export function heroSession(role, bytes) {
  const c = make(role);
  c.key('a');
  return bytes ? c.intoPackSession(wasm.WasmPack.fromNhpack(bytes)) : c.intoSession();
}
