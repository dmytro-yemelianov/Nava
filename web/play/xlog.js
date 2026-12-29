// C's `xlogfile`, a line a game, in localStorage beside the record.
const KEY = 'nethacked.xlog';
// decided: C's xlogfile grows without end: the browser's store has a limit, the oldest lines go
export const XLOG_LIMIT = 200_000;

export function readXlog() {
  try {
    return localStorage.getItem(KEY) || '';
  } catch {
    return '';
  }
}

// The newest whole lines of `text` that fit in `limit` characters.
export function lastLines(text, limit) {
  if (text.length <= limit) return text;
  const from = text.indexOf('\n', text.length - limit - 1);
  return from < 0 ? '' : text.slice(from + 1);
}

export function appendXlog(line) {
  localStorage.setItem(KEY, lastLines(readXlog() + line, XLOG_LIMIT));
}
