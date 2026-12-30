// C's `xlogfile`, a line a game, in localStorage beside the record: one for each ruleset.
const keyOf = (rules) => (rules ? `nethacked.xlog.${rules}` : 'nethacked.xlog');
// decided: C's xlogfile grows without end: the browser's store has a limit, the oldest lines go
export const XLOG_LIMIT = 200_000;

export function readXlog(rules = '') {
  try {
    return localStorage.getItem(keyOf(rules)) || '';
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

export function appendXlog(line, rules = '') {
  localStorage.setItem(keyOf(rules), lastLines(readXlog(rules) + line, XLOG_LIMIT));
}
