// The choice of a character before a new game: one engine object (C `genl_player_setup`) asks in
// the page's language, takes the keys and at last becomes the game. The page holds no rule of who
// fits whom.
import { storedOptions, tutorialAsked } from './options.js';
import { wasm, LANG, pixel } from './env.js';
import { state } from './state.js';
import { STR, PETS } from './strings.js';
import { askName, keptName, nameAsked, nameDrop, nameKey, nameLines, nameText, setNameLine } from './name.js';
import { saves } from './saves.js';
import { rulesWords, seedNow } from './start.js';
import { choiceKeyOf, choiceScreen, turn } from './choice-text.js';

let made = null, page = 0, begun = false, shown = null;
// The explore mode, which `!` turns: C's `-X`.
let explore = false;
export const toggleExplore = () => { explore = !explore; };
export const exploreOn = () => explore;
export const exploreLabel = () => STR.explore(explore);
export const tutorialLabel = () => STR.tutorial(tutorialAsked());
export const rulesLabel = () => {
  const rules = rulesWords(STR);
  return rules && `${STR.rules}: ${rules.name}`;
};
// The fruit's name as typed (empty leaves C's default), and the line being typed, `from` what the
// screen showed before.
let fruit = '', line = null;

function make(role) {
  const choice = new wasm.WasmChoice(seedNow(), keptName(), PETS[state.pet], LANG, role);
  choice.setFruit(fruit);
  return choice;
}
const now = () => made ??= make('');

// Past the first screen: the hall gives way to the questions.
export const choiceBegun = () => begun || nameAsked();

export const fruitTyping = () => line !== null;
// Whether the keys are the letters of a line: the hero's name or the fruit's.
export const lineTyping = () => nameAsked() || fruitTyping();
export const fruitName = () => now().fruit();
// The line as the touch bar's input has it.
export function setTypedLine(text) {
  if (nameAsked()) setNameLine(text);
  else if (line) line.text = text.slice(0, 255); // C BUFSZ
}
// Whether a key may be the number of a saved game: not while a line has letters, and C takes no
// digit at the start of a name.
export const savesOpen = () => !fruitTyping() && !(nameAsked() && nameText());

export function choiceDrop() {
  line = null;
  nameDrop();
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

const nameRow = () => `  & - ${STR.name}: ${keptName()}`;
export const nameLabel = () => `${STR.name}: ${keptName()}`;

const gameRows = () => saves().map((name, i) => `${i + 1} - ${STR.cont}: ${name}`);
const titleRows = () => ['', `  ${STR.tagline}`, '  from Yemelianov (Emelyanov Dmytro)', ''];

function frame() {
  const games = gameRows().join('   ');
  const foot = [
    '',
    nameRow(),
    `  = - ${STR.pet}: ${STR.pets[PETS[state.pet]]}`,
    `  % - ${STR.fruit}: ${now().fruit()}`,
    `  ! - ${exploreLabel()}`,
    `  ^ - ${tutorialLabel()}`,
    `  # - ${STR.scores}`,
    games && `  ${games}`,
    rulesLabel() && `  + - ${rulesLabel()}`,
    // on the first screen only: a long menu leaves no room
    !begun && rulesWords(STR)?.note && `      ${rulesWords(STR).note}`,
  ].filter((l, i) => i === 0 || l);
  if (!begun) foot.push('', `  ${STR.pickHint}`, ...(pixel ? [`  ${STR.displayKeys}`] : []));
  return { title: titleRows(), foot, message: state.pickMessage, of: STR.pageOf };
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

// The screen that asks for the name; the saved games wait under it (C's menu of saved games
// stands before `askname`).
function nameScreen() {
  const lines = [...titleRows(), ...nameLines(), ''];
  if (state.pickMessage) lines.push(`  ${state.pickMessage}`, '');
  const keys = new Map();
  gameRows().forEach((row, i) => {
    keys.set(lines.length, String(i + 1));
    lines.push(`  ${row}`);
  });
  return { lines, keys, pages: 1 };
}

// The screen's lines. A choice already made waits for its ruleset on the screen it left.
export function choiceLines() {
  if (nameAsked()) return (shown = nameScreen()).lines;
  if (line) return [`${STR.fruitAsk} ${line.text}`];
  const view = JSON.parse(now().viewJson());
  if (view) {
    shown = choiceScreen(view, page, frame());
    const at = shown.lines.indexOf(nameRow());
    if (at >= 0) shown.keys.set(at, '&');
  }
  return shown.lines;
}

// A key of the choice. True when the character is chosen; a choice that was left starts over.
export function choiceKey(key) {
  if (nameAsked()) {
    // a new name starts the choice over, as her `-Rog` may pick
    if (nameKey(key)) choiceDrop();
    return false;
  }
  if (line) {
    fruitKey(key);
    return false;
  }
  if (key === '&') {
    askName();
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
  if (nameAsked()) return { typing: nameText() };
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
    tutorial: tutorialLabel(),
    scores: STR.scores,
    rules: rulesLabel(),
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
