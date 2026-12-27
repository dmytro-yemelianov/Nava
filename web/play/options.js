// The options kept for the next game, stored as the lines the engine reads, and those the
// page draws itself. The session holds their values; the page holds the text.
import { state } from './state.js';

const KEY = 'nethacked.options';

export function storedOptions() {
  try { return localStorage.getItem(KEY) || ''; } catch { return ''; }
}

// After anything that may set an option: take the drawn values and store what changed.
export function keepOptions() {
  if (!state.session) return;
  state.showTime = state.session.draws('time');
  state.showExp = state.session.draws('showexp');
  const text = state.session.changedOptions();
  if (text === undefined) return;
  try { localStorage.setItem(KEY, text); } catch { /* storage unavailable */ }
}

export function toggleDrawn(name) {
  if (!state.session) return;
  state.session.setOption(`${state.session.draws(name) ? '!' : ''}${name}`);
  keepOptions();
}
