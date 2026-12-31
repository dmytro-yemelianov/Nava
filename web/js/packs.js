// Pack manager: list, upload, inspect, diff, delete, play.
import { loadWasm } from './wasm.js';
import { listPacks, openPack, getSources, savePack, deletePack, ACTIVE_KEY } from './pack-store.js';
import { openSelection, refusedHtml } from './pack-open.js';
import { LANG, T, packTitle, translatePage, otherLanguage } from './pack-strings.js';
import { said } from './pack-messages.js';
import { loadNames, nameOf } from './pack-names.js';

const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

export function downloadBytes(name, bytes, mime = 'application/json') {
  const url = URL.createObjectURL(new Blob([bytes], { type: mime }));
  const a = Object.assign(document.createElement('a'), { href: url, download: name });
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

// The names are the engine's (`pack.toml`, `i18n/uk.toml`): a folder's own name is left out.
export async function filesFromInput(fileList) {
  const out = {};
  for (const f of fileList) {
    const path = f.webkitRelativePath || f.name;
    if (path.endsWith('.toml')) out[path] = (await f.text()).replaceAll('\r\n', '\n');
  }
  const names = Object.keys(out);
  const root = names.find((n) => /^[^/]+\/pack\.toml$/.test(n))?.replace('pack.toml', '');
  if (!root || !names.every((n) => n.startsWith(root))) return out;
  return Object.fromEntries(names.map((n) => [n.slice(root.length), out[n]]));
}

const state = { wasm: null, entries: [], key: null, pack: null, vanilla: null, sources: null };
export const packsState = state;

/// The query of a page that is opened with a pack, in the language of this one.
export function packQuery(key) {
  const q = new URLSearchParams({ pack: key });
  const lang = new URLSearchParams(location.search).get('lang');
  if (lang) q.set('lang', lang);
  return `?${q}`;
}

function showError(msg) {
  $('pack-error').textContent = msg ? said(msg) : '';
}

async function refreshList(selectKey) {
  state.entries = await listPacks();
  $('pack-list').innerHTML = state.entries
    .map((e) => `<li><button data-key="${esc(e.key)}" class="${e.key === selectKey ? 'active' : ''}">
        ${esc(packTitle(e))} <small>${esc(e.version)}</small>
        <span class="badge">${esc(T.origin[e.origin])}</span></button></li>`)
    .join('');
  if (selectKey) await select(selectKey);
}

async function select(key) {
  showError('');
  try {
    const { entry, error } = await openSelection(state, key, { openPack, getSources });
    for (const b of document.querySelectorAll('#pack-list button')) b.classList.toggle('active', b.dataset.key === key);
    if (error) renderRefused(entry, error);
    else render();
  } catch (e) {
    showError(String(e.message || e));
  }
}

// A bundle the engine refuses: why, Delete for the record, Edit for its sources.
function renderRefused(entry, error) {
  showError(error);
  for (const panel of document.querySelectorAll('.tab-panel')) panel.innerHTML = '';
  $('tab-overview').innerHTML = refusedHtml(entry, !!state.sources, esc);
  const del = $('act-delete');
  if (del) del.onclick = async () => { await deletePack(entry.key); await refreshList('vanilla'); };
  $('edit-tab-btn').hidden = !state.sources;
  document.querySelector('.tabs button[data-tab="overview"]').click();
}

export function render() {
  const p = state.pack;
  if (!p) return;
  const m = JSON.parse(p.manifestJson());
  const rs = JSON.parse(p.rulesetJson());
  const diff = JSON.parse(p.diffVsVanillaJson());
  const report = JSON.parse(p.reportJson());
  const entry = state.entries.find((e) => e.key === state.key);
  const changed = new Set(diff.map((d) => `${d.table}/${d.entry}`));

  $('tab-overview').innerHTML = `
    <h2>${esc(entry && entry.origin !== 'stored' ? packTitle(entry) : m.name || m.id)} <small>${esc(m.version)}</small></h2>
    <p>${esc((entry?.origin === 'bundled' && T.packs[entry.id]?.about) || (LANG === 'uk' && entry?.origin === 'vanilla' ? '' : m.description || ''))}</p>
    <dl class="kv">
      <dt>${T.about.id}</dt><dd>${esc(m.id)}</dd>
      <dt>${T.about.hash}</dt><dd><code>${esc(p.hash())}</code></dd>
      <dt>${T.about.entries}</dt><dd>${T.entries(rs.monsters.length, rs.items.length, rs.roles.length)}</dd>
      <dt>${T.about.diff}</dt><dd>${T.changedFields(diff.length)}</dd>
      <dt>${T.about.validation}</dt><dd>${T.found(report.errors.length, report.warnings.length)}</dd>
    </dl>
    <div class="actions">
      ${state.key && state.key !== 'new' ? `<button id="act-play">${T.playWith}</button>` : `<em>${T.unsaved}</em>`}
      <button id="act-download">${T.download}</button>
      ${entry?.origin === 'stored' ? `<button id="act-delete" class="danger">${T.delete}</button>` : ''}
    </div>`;
  if ($('act-play')) $('act-play').onclick = () => { localStorage.setItem(ACTIVE_KEY, state.key); location.href = `index.html${packQuery(state.key)}`; };
  $('act-download').onclick = () => downloadBytes(`${m.id}-${m.version}.nhpack`, p.nhpackBytes());
  const del = $('act-delete');
  if (del) del.onclick = async () => { await deletePack(state.key); await refreshList('vanilla'); };

  renderTable('tab-monsters', 'monsters', rs.monsters, ['name', 'glyph', 'level', 'speed', 'ac', 'base_hp', 'alignment', 'size'], changed);
  renderTable('tab-items', 'items', rs.items, ['name', 'class', 'cost', 'weight', 'damage_small', 'damage_large', 'ac_bonus', 'nutrition'], changed);
  renderTable('tab-roles', 'roles', rs.roles, ['name', 'base_hp', 'ac', 'speed', 'default_alignment', 'initial_alignment_record'], changed);

  $('tab-diff').innerHTML = diff.length
    ? `<table class="grid"><thead><tr>${Object.values(T.diffHead).map((h) => `<th>${h}</th>`).join('')}</tr></thead><tbody>${
        diff.map((d) => `<tr><td>${esc(T.table[d.table] ?? d.table)}</td><td>${esc(d.entry)}</td><td>${esc(d.field)}</td><td><code>${esc(d.before)}</code></td><td><code>${esc(d.after)}</code></td></tr>`).join('')
      }</tbody></table>`
    : `<p>${T.identical}</p>`;

  const diagRow = (sev) => (d) => `<tr class="${sev}"><td>${T.severity[sev]}</td><td>${esc(d.file)}</td><td>${esc(d.entry)}${d.field ? '.' + esc(d.field) : ''}</td><td>${esc(said(d.message))}</td></tr>`;
  $('tab-diagnostics').innerHTML = report.errors.length + report.warnings.length
    ? `<table class="grid"><tbody>${report.errors.map(diagRow('error')).join('')}${report.warnings.map(diagRow('warning')).join('')}</tbody></table>`
    : `<p>${T.clean}</p>`;

  $('edit-tab-btn').hidden = !(state.sources || state.key === 'new');
  document.dispatchEvent(new CustomEvent('pack-selected'));
}

function renderTable(panelId, table, rows, cols, changed) {
  const panel = $(panelId);
  panel.innerHTML = `<input type="search" placeholder="${T.filter}" class="filter">
    <table class="grid"><thead><tr>${cols.map((c) => `<th data-col="${c}" title="${c}">${T.column[c] ?? c}</th>`).join('')}</tr></thead><tbody></tbody></table>`;
  const tbody = panel.querySelector('tbody');
  let sortCol = 'name', dir = 1, filter = '';
  const fmt = (v) => (v && typeof v === 'object' ? JSON.stringify(v) : v);
  const draw = () => {
    const f = filter.toLowerCase();
    tbody.innerHTML = rows
      .filter((r) => !f || `${r.name} ${nameOf(table, r)}`.toLowerCase().includes(f))
      .sort((a, b) => (a[sortCol] > b[sortCol] ? dir : a[sortCol] < b[sortCol] ? -dir : 0))
      .map((r) => `<tr class="${changed.has(`${table}/${r.name}`) ? 'changed' : ''}">${cols.map((c) => `<td>${esc(c === 'name' ? r.name : T.value[r[c]] ?? fmt(r[c]))}${c === 'name' && nameOf(table, r) ? ` <small>${esc(nameOf(table, r))}</small>` : ''}</td>`).join('')}</tr>`)
      .join('');
  };
  panel.querySelector('.filter').oninput = (e) => { filter = e.target.value; draw(); };
  for (const th of panel.querySelectorAll('th')) th.onclick = () => { dir = sortCol === th.dataset.col ? -dir : 1; sortCol = th.dataset.col; draw(); };
  draw();
}

async function importFiles(files) {
  showError('');
  if (!Object.keys(files).length) return showError(T.noToml);
  try {
    const pack = state.wasm.WasmPack.fromFiles(JSON.stringify(files));
    const entry = await savePack(state.wasm, { bytes: pack.nhpackBytes(), sources: files });
    await refreshList(entry.key);
  } catch (e) {
    showError(String(e.message || e));
  }
}

async function importNhpack(file) {
  showError('');
  try {
    const entry = await savePack(state.wasm, { bytes: new Uint8Array(await file.arrayBuffer()) });
    await refreshList(entry.key);
  } catch (e) {
    showError(`${file.name}: ${said(e.message || e)}`);
  }
}

async function main() {
  translatePage();
  if (LANG === 'uk') $('play-link').search = '?lang=uk';
  $('other-language').search = otherLanguage(location.search);
  state.wasm = await loadWasm();
  state.vanilla = state.wasm.WasmPack.vanilla();
  await loadNames(JSON.parse(state.vanilla.rulesetJson()));

  for (const btn of document.querySelectorAll('.tabs button')) {
    btn.onclick = () => {
      for (const b of document.querySelectorAll('.tabs button')) b.classList.toggle('active', b === btn);
      for (const panel of document.querySelectorAll('.tab-panel')) panel.hidden = panel.id !== `tab-${btn.dataset.tab}`;
    };
  }
  $('pack-list').onclick = (e) => { const b = e.target.closest('button[data-key]'); if (b) select(b.dataset.key); };
  $('upload-nhpack').onchange = (e) => e.target.files[0] && importNhpack(e.target.files[0]);
  $('upload-files').onchange = async (e) => importFiles(await filesFromInput(e.target.files));
  $('upload-folder').onchange = async (e) => importFiles(await filesFromInput(e.target.files));
  const dz = $('drop-zone');
  dz.ondragover = (e) => { e.preventDefault(); dz.classList.add('over'); };
  dz.ondragleave = () => dz.classList.remove('over');
  dz.ondrop = async (e) => {
    e.preventDefault();
    dz.classList.remove('over');
    const list = [...e.dataTransfer.files];
    const nr = list.find((f) => f.name.endsWith('.nhpack') || f.name.endsWith('.nrpack')); // .nrpack: pre-rename name
    if (nr) return importNhpack(nr);
    importFiles(await filesFromInput(list));
  };

  $('new-from-vanilla').onclick = async () => {
    const files = JSON.parse(state.wasm.vanillaPackFilesJson());
    // Start from an empty patch set on top of vanilla, not a full dump.
    files['pack.toml'] = `id = "my-pack"\nname = "${T.newPack.name}"\nversion = "0.1.0"\nbase = "vanilla"\ndescription = "${T.newPack.description}"\n`;
    files['monsters.toml'] = '# [[monster]]\n# name = "jackal"\n# level = 3\n';
    files['items.toml'] = '# [[item]]\n# name = "leather armor"\n# cost = 10\n';
    files['roles.toml'] = '# [[role]]\n# name = "Valkyrie"\n# base_hp = 20\n';
    files['mechanics.toml'] = '# [prices]\n# offered = { num = 1, den = 3 }\n\n# [prayer]\n# timeout_at_start = 600\n';
    state.key = 'new';
    state.sources = files;
    state.pack = state.wasm.WasmPack.fromFiles(JSON.stringify(files));
    render();
    document.querySelector('.tabs button[data-tab="edit"]').click();
  };

  const params = new URLSearchParams(location.search);
  await refreshList(params.get('pack') || localStorage.getItem(ACTIVE_KEY) || 'vanilla');
}

main().catch((e) => showError(String(e.message || e)));
