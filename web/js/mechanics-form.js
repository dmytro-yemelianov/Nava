// The form over `mechanics.toml`: each number and switch of the schema with the original's value
// beside it. A value that is the original's is not written.
import { parseMechanics, setMechanic } from './mechanics-toml.js';
import { LANG, T } from './pack-strings.js';
import { said } from './pack-messages.js';
import { GROUPS, ROWS, PARTS } from './pack-words-mechanics.js';

const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const words = (s) => s.replaceAll('_', ' ');
const part = (s) => (LANG === 'uk' && PARTS[s]) || words(s);
const isTable = (v) => typeof v === 'object';
// A part left out is zero: `per_blessing` where there is no step.
const same = (a, b) => (isTable(a) ? Object.keys({ ...a, ...b }).every((k) => (a[k] ?? 0) === (b[k] ?? 0)) : a === b);
const shown = (v) => (isTable(v) ? Object.entries(v).map(([k, n]) => `${part(k)} ${n}`).join(', ') : v === true ? T.on : v === false ? T.off : v);

const MOST = { uint32: 2 ** 32 - 1, int32: 2 ** 31 - 1 };
const range = (q) => `min="${q.minimum ?? -MOST.int32}" max="${MOST[q.format] ?? MOST.int32}"`;
// What the engine can read at all, for each part of a value ('' for a single number).
function limits(schema, q) {
  const of = q.allOf && schema.definitions[q.allOf[0].$ref.split('/').pop()];
  return of ? Object.fromEntries(Object.entries(of.properties).map(([part, p]) => [part, range(p)])) : { '': range(q) };
}

/// The schema's groups: `[{ name, title, about, rows: [{ name, about, original }] }]`.
export function mechanicsGroups(schema, lang = LANG) {
  const uk = lang === 'uk';
  return Object.entries(schema.properties).map(([name, p]) => {
    const def = schema.definitions[(p.$ref ?? p.allOf[0].$ref).split('/').pop()];
    const rows = Object.entries(def.properties).map(([row, q]) => ({ name: row, about: (uk && ROWS[`${name}.${row}`]) || (q.description ?? words(row)), original: q.default, limits: limits(schema, q) }));
    const [title, about] = (uk && GROUPS[name]) || [name, def.description ?? ''];
    return { name, title, about, rows };
  });
}

function inputs(key, value, limits) {
  if (typeof value === 'boolean') return `<input type="checkbox" data-mech="${key}" aria-label="${key}" ${value ? 'checked' : ''}>`;
  const one = (p, n) => `<input type="number" step="1" ${limits[p] ?? ''} required data-mech="${key}" data-part="${p}" aria-label="${key} ${p}" value="${n}">`;
  if (!isTable(value)) return one('', value);
  return Object.entries(value).map(([p, n]) => `<label>${part(p)} ${one(p, n)}</label>`).join(' ');
}

const rowHtml = (group, row, value) => {
  const key = `${group}.${row.name}`;
  return `<tr data-row="${key}" class="${same(value, row.original) ? '' : 'changed'}">
      <td>${esc(row.about)}<br><code>${key}</code><span class="pack-error" data-error></span></td>
      <td>${inputs(key, value, row.limits)}</td>
      <td class="original">${esc(shown(row.original))}</td>
      <td><button data-reset="${key}" title="${T.reset}" aria-label="${T.resetOf(key)}">↺</button></td></tr>`;
};

/// Draws the form in `body`. `text` is the file; `changed` takes its new text.
export function drawMechanics(body, schema, text, changed) {
  const { values, lossy } = parseMechanics(text);
  if (lossy) {
    body.innerHTML = `<p class="notice">${T.lossyMechanics}</p>`;
    return;
  }
  const groups = mechanicsGroups(schema);
  const rows = new Map(groups.flatMap((g) => g.rows.map((r) => [`${g.name}.${r.name}`, r])));
  // a part the pack leaves out is shown too: the original's names, then the pack's
  const valueOf = (g, r) => {
    const v = values[g]?.[r.name];
    if (v === undefined || !isTable(r.original)) return v ?? r.original;
    return { ...Object.fromEntries(Object.keys(r.original).map((k) => [k, 0])), ...v };
  };
  body.innerHTML = groups.map((g) => `<fieldset class="mechanics"><legend>${esc(g.title)}</legend><p>${esc(g.about)}</p>
      <table class="grid"><thead><tr><th>${T.head.what}</th><th>${T.head.value}</th><th>${T.head.original}</th><th></th></tr></thead>
      <tbody>${g.rows.map((r) => rowHtml(g.name, r, valueOf(g.name, r))).join('')}</tbody></table></fieldset>`).join('');

  const set = (key, value) => {
    const [group, name] = key.split('.');
    const original = same(value, rows.get(key).original);
    text = setMechanic(text, group, name, value, original);
    body.querySelector(`[data-row="${key}"]`).classList.toggle('changed', !original);
    changed(text);
  };
  body.onchange = (e) => {
    const key = e.target.dataset.mech;
    if (!key) return;
    if (e.target.type === 'checkbox') return set(key, e.target.checked);
    const all = [...body.querySelectorAll(`[data-mech="${key}"]`)];
    if (!all.every((i) => i.reportValidity())) return; // empty, no whole number, or one the engine cannot read
    set(key, all[0].dataset.part ? Object.fromEntries(all.map((i) => [i.dataset.part, Number(i.value)])) : Number(all[0].value));
  };
  body.onclick = (e) => {
    const key = e.target.dataset.reset;
    if (!key) return;
    const { original } = rows.get(key);
    for (const i of body.querySelectorAll(`[data-mech="${key}"]`)) {
      if (i.type === 'checkbox') i.checked = original;
      else i.value = i.dataset.part ? original[i.dataset.part] ?? 0 : original;
    }
    set(key, original);
  };
}

/// What the validator says of `mechanics.toml`, each at its row.
export function markMechanics(body, errors) {
  for (const row of body.querySelectorAll('[data-row]')) {
    const mine = errors.filter((d) => d.file === 'mechanics.toml' && `${d.entry}.`.startsWith(`${row.dataset.row}.`));
    row.querySelector('[data-error]').textContent = mine.length ? ` ${mine.map((d) => said(d.message)).join('; ')}` : '';
  }
}
