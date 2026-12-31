// The numbers of `mechanics.toml` for the editor's form. A change rewrites its own line and
// nothing else, so the author's comments stay. What these lines cannot hold (an array, a dotted
// key, a table over several lines) marks the file `lossy`, and the form leaves it to the raw mode.

const HEADER = /^\s*\[([A-Za-z0-9_]+)\]\s*(#.*)?$/;
const LINE = /^(\s*([A-Za-z0-9_]+)\s*=\s*)(true|false|0|-?[1-9][0-9]*|\{[^{}#"]*\})(\s*(#.*)?)$/;
const PART = /^\s*([A-Za-z0-9_]+)\s*=\s*(0|-?[1-9][0-9]*)\s*$/;

function valueOf(text) {
  if (text === 'true' || text === 'false') return text === 'true';
  if (!text.startsWith('{')) return Number(text);
  const parts = text.slice(1, -1).split(',').map((p) => p.match(PART));
  return parts.every(Boolean) ? Object.fromEntries(parts.map((m) => [m[1], Number(m[2])])) : null;
}

/// `{ values: { group: { name: value } }, lossy }`: a value is a number, a switch or an object of numbers.
export function parseMechanics(text) {
  const values = {};
  let group = null, lossy = false;
  for (const line of text.split('\n')) {
    if (!line.trim() || line.trim().startsWith('#')) continue;
    const head = line.match(HEADER);
    if (head) {
      group = head[1];
      lossy ||= group in values;
      values[group] ??= {};
      continue;
    }
    const m = line.match(LINE);
    const value = m && valueOf(m[3]);
    if (!group || value === null || m[2] in values[group]) lossy = true;
    else values[group][m[2]] = value;
  }
  return { values, lossy };
}

const written = (v) => (typeof v === 'object' ? `{ ${Object.entries(v).map(([k, n]) => `${k} = ${n}`).join(', ')} }` : String(v));

const isComment = (line) => !!line?.trim().startsWith('#');

/// `text` with the value at `group.name`. The original's value takes the line out, unless the
/// author wrote a comment beside it or above it: then the line says the original's value.
export function setMechanic(text, group, name, value, original = false) {
  const lines = text.split('\n');
  let at = null; // the line of the group's header, then of its last value
  let inside = false;
  for (const [i, line] of lines.entries()) {
    const head = line.match(HEADER);
    if (head) inside = head[1] === group;
    if (head && inside) at = i;
    const m = inside && line.match(LINE);
    if (!m) continue;
    at = i;
    if (m[2] !== name) continue;
    if (original && !m[4].trim() && !isComment(lines[i - 1])) lines.splice(i, 1);
    else lines[i] = m[1] + written(value) + m[4];
    return lines.join('\n');
  }
  if (original) return text;
  const line = `${name} = ${written(value)}`;
  if (at !== null) lines.splice(at + 1, 0, line);
  else return `${text.trimEnd()}${text.trim() ? '\n\n' : ''}[${group}]\n${line}\n`;
  return lines.join('\n');
}
