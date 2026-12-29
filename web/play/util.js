import { COLS } from './strings.js';

export { esc } from './esc.js';
export const pad = (s) => (s.length > COLS ? s.slice(0, COLS) : s.padEnd(COLS));
