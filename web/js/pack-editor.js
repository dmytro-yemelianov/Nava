// Rule pack editor: form view over patch entries + raw TOML, live rebuild.
import { loadWasm } from './wasm.js';
import { packsState as state, render, downloadBytes, packQuery } from './packs.js';
import { savePack } from './pack-store.js';
import { parseEntries, serializeEntries } from './toml-lite.js';
import { drawMechanics, markMechanics } from './mechanics-form.js';
import { T } from './pack-strings.js';
import { said } from './pack-messages.js';
import { nameInPage } from './pack-names.js';

const FILES = { monsters: 'monsters.toml', items: 'items.toml', roles: 'roles.toml' };
const ARRAY_KEY = { monsters: 'monster', items: 'item', roles: 'role' };
const COMPLEX = new Set(['attacks', 'intrinsics', 'abilities', 'starting_items', 'skills', 'pantheon', 'quest', 'armor']);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

let schemas = null;
let schemasPromise = null;
function loadSchemas() {
  // Cache the promise: drawEditor can be called again while the first fetch is in flight.
  if (!schemasPromise) {
    schemasPromise = (async () => {
      const out = {};
      for (const k of Object.keys(FILES)) {
        try {
          const s = await (await fetch(`packs/schema/${k}.schema.json`)).json();
          const defs = s.definitions || s.$defs || {};
          const defName = Object.keys(defs).find((n) => /Patch$/.test(n));
          out[k] = { ...defs[defName], __defs: defs };
        } catch {
          out[k] = { properties: {}, __defs: {} };
        }
      }
      out.mechanics = await fetch('packs/schema/mechanics.schema.json').then((r) => r.json()).catch(() => null);
      schemas = out;
      return out;
    })();
  }
  return schemasPromise;
}

function propType(schema, prop) {
  let p = schema.properties?.[prop] || {};
  if (p.$ref) p = schema.__defs[p.$ref.split('/').pop()] || {};
  if (p.anyOf) p = p.anyOf.find((x) => x.type !== 'null') || p.anyOf[0];
  if (p.$ref) p = schema.__defs[p.$ref.split('/').pop()] || {};
  if (p.enum) return { kind: 'enum', values: p.enum };
  if (p.oneOf && p.oneOf.every((x) => x.enum || x.const)) return { kind: 'enum', values: p.oneOf.flatMap((x) => x.enum || [x.const]) };
  const t = Array.isArray(p.type) ? p.type.find((x) => x !== 'null') : p.type;
  return { kind: t || 'string' };
}

let mode = 'form';
let activeTable = 'monsters';
let timer = null;
let refused = []; // what the validator says of the sources as they are
let rebuilding = false; // the editor's own change: its fields and the cursor in them stay

function scheduleRebuild() {
  clearTimeout(timer);
  timer = setTimeout(rebuild, 300);
}

function showRefused() {
  markMechanics(document.getElementById('editor-body'), refused);
  // no entry: the reader's own words, which name the file
  const line = (d) => (d.entry ? `${d.file}: ${d.entry}${d.field ? '.' + d.field : ''} — ${said(d.message)}` : said(d.message));
  document.getElementById('editor-errors').innerHTML = refused.map((d) => `<li>${esc(line(d))}</li>`).join('');
}

/// Builds the sources as they are now; false when the validator refuses them.
function rebuild() {
  clearTimeout(timer);
  const json = JSON.stringify(state.sources);
  try {
    state.pack = state.wasm.WasmPack.fromFiles(json);
    refused = [];
    rebuilding = true;
    render();
  } catch (e) {
    const { errors } = JSON.parse(state.wasm.reportForFilesJson(json));
    refused = errors.length ? errors : [{ message: String(e.message || e) }];
  } finally {
    rebuilding = false;
  }
  showRefused();
  return !refused.length;
}

async function drawEditor() {
  const panel = document.getElementById('tab-edit');
  if (!state.sources) { panel.innerHTML = `<p>${T.noSources}</p>`; return; }
  await loadSchemas();
  panel.innerHTML = `
    <div class="editor-bar">
      <button data-mode="form" class="${mode === 'form' ? 'active' : ''}">${T.form}</button>
      <button data-mode="raw" class="${mode === 'raw' ? 'active' : ''}">${T.raw}</button>
      <span class="spacer"></span>
      <button id="ed-save">${T.save}</button>
      <button id="ed-dl-pack">${T.download}</button>
      <button id="ed-dl-src">${T.downloadSources}</button>
    </div>
    <ul id="editor-errors" class="pack-error"></ul>
    <div id="editor-body"></div>`;
  panel.querySelectorAll('[data-mode]').forEach((b) => (b.onclick = () => { mode = b.dataset.mode; drawEditor(); }));
  panel.querySelector('#ed-save').onclick = async () => {
    if (!rebuild()) return;
    const entry = await savePack(state.wasm, { bytes: state.pack.nhpackBytes(), sources: state.sources });
    location.search = packQuery(entry.key);
  };
  panel.querySelector('#ed-dl-pack').onclick = () => {
    if (!rebuild()) return;
    const m = JSON.parse(state.pack.manifestJson());
    downloadBytes(`${m.id}-${m.version}.nhpack`, state.pack.nhpackBytes());
  };
  panel.querySelector('#ed-dl-src').onclick = () => {
    for (const [name, text] of Object.entries(state.sources)) downloadBytes(name.replaceAll('/', '_'), text, 'text/plain');
  };
  const body = panel.querySelector('#editor-body');
  if (mode === 'raw') drawRaw(body); else drawForm(body);
  showRefused();
}

function drawRaw(body) {
  const names = Object.keys(state.sources).sort();
  let current = names.includes('pack.toml') ? 'pack.toml' : names[0];
  body.innerHTML = `<div class="tabs">${names.map((n) => `<button data-file="${esc(n)}">${esc(n)}</button>`).join('')}</div><textarea id="raw-text" spellcheck="false" rows="28"></textarea>`;
  const ta = body.querySelector('#raw-text');
  const show = (n) => { current = n; ta.value = state.sources[n]; body.querySelectorAll('[data-file]').forEach((b) => b.classList.toggle('active', b.dataset.file === n)); };
  body.querySelectorAll('[data-file]').forEach((b) => (b.onclick = () => show(b.dataset.file)));
  ta.oninput = () => { state.sources[current] = ta.value; scheduleRebuild(); };
  show(current);
}

const TABLES = [...Object.keys(FILES), 'mechanics'];
const tableTabs = () => `<div class="tabs">${TABLES.map((t) => `<button data-table="${t}" class="${t === activeTable ? 'active' : ''}">${T.table[t]}</button>`).join('')}</div>`;
const tabsWork = (body) => body.querySelectorAll('[data-table]').forEach((b) => (b.onclick = () => { activeTable = b.dataset.table; drawForm(body); }));

function drawMechanicsForm(body) {
  body.innerHTML = `${tableTabs()}<div id="mechanics-form"></div>`;
  tabsWork(body);
  const form = body.querySelector('#mechanics-form');
  if (!schemas.mechanics) { form.textContent = T.noSchema; return; }
  drawMechanics(form, schemas.mechanics, state.sources['mechanics.toml'] || '', (text) => { state.sources['mechanics.toml'] = text; scheduleRebuild(); });
  markMechanics(form, refused);
}

function drawForm(body) {
  const table = activeTable;
  if (table === 'mechanics') return drawMechanicsForm(body);
  const file = FILES[table], schema = schemas[table];
  const entries = parseEntries(state.sources[file] || '', ARRAY_KEY[table]);
  const vanilla = JSON.parse(state.wasm.WasmPack.vanilla().rulesetJson())[table].map((r) => r.name);
  const props = Object.keys(schema.properties || {}).filter((p) => !['name', 'new', 'remove'].includes(p));

  const lossy = entries.lossy;
  body.innerHTML = `
    ${lossy ? `<p class="notice">${esc(T.lossy(file))}</p>` : ''}
    ${tableTabs()}
    <datalist id="vanilla-names">${vanilla.map((n) => `<option value="${esc(n)}">${esc(nameInPage(table, n))}</option>`).join('')}</datalist>
    <div class="entries">${entries.map((e, i) => `
      <fieldset data-i="${i}">
        <legend>${esc(e.fields.name)} <small>${esc(nameInPage(table, e.fields.name))}</small> ${e.fields.new ? `<span class="badge">${T.badgeNew}</span>` : ''} <button data-del-entry="${i}" title="${T.removeEntry}">×</button></legend>
        ${Object.entries(e.fields).filter(([k]) => k !== 'name').map(([k, v]) => fieldInput(schema, i, k, v)).join('')}
        <select data-add-field="${i}"><option value="">${T.addField}</option>${props.filter((p) => !(p in e.fields)).map((p) => `<option>${p}</option>`).join('')}</select>
      </fieldset>`).join('')}
    </div>
    <div class="add-entry">
      <input list="vanilla-names" id="new-entry-name" placeholder="${T.entryName}">
      <button id="add-entry">${T.addEntry}</button>
    </div>`;

  tabsWork(body);
  if (lossy) {
    body.querySelectorAll('.entries input, .entries select, .entries button, .add-entry input, .add-entry button').forEach((el) => (el.disabled = true));
    return;
  }
  const commit = () => { state.sources[file] = serializeEntries(entries, ARRAY_KEY[table]); scheduleRebuild(); };
  body.querySelectorAll('[data-field]').forEach((inp) => {
    inp.onchange = () => {
      const [i, k] = inp.dataset.field.split('|');
      const t = propType(schema, k).kind;
      entries[+i].fields[k] = inp.type === 'checkbox' ? inp.checked : (t === 'integer' || t === 'number') ? Number(inp.value) : inp.value;
      commit();
    };
  });
  body.querySelectorAll('[data-del-field]').forEach((b) => (b.onclick = () => { const [i, k] = b.dataset.delField.split('|'); delete entries[+i].fields[k]; commit(); drawForm(body); }));
  body.querySelectorAll('[data-del-entry]').forEach((b) => (b.onclick = () => { entries.splice(+b.dataset.delEntry, 1); commit(); drawForm(body); }));
  body.querySelectorAll('[data-add-field]').forEach((sel) => (sel.onchange = () => {
    if (!sel.value) return;
    const t = propType(schema, sel.value);
    if (COMPLEX.has(sel.value) || t.kind === 'object' || t.kind === 'array') { mode = 'raw'; drawEditor(); return; }
    entries[+sel.dataset.addField].fields[sel.value] = t.kind === 'boolean' ? false : (t.kind === 'integer' || t.kind === 'number') ? 0 : t.kind === 'enum' ? t.values[0] : '';
    commit(); drawForm(body);
  }));
  body.querySelector('#add-entry').onclick = () => {
    const name = body.querySelector('#new-entry-name').value.trim();
    if (!name) return;
    const fields = { name };
    if (!vanilla.includes(name)) {
      if (table === 'roles') return alertInline(T.rolesOnlyPatched);
      fields.new = true;
    }
    entries.push({ fields, complex: false });
    commit(); drawForm(body);
  };
}

function alertInline(msg) {
  document.getElementById('editor-errors').innerHTML = `<li>${esc(msg)}</li>`;
}

function fieldInput(schema, i, k, v) {
  const id = `${i}|${k}`;
  const del = `<button data-del-field="${id}" title="${T.removeField}">×</button>`;
  if (v && typeof v === 'object' && 'raw' in v) return `<label>${k} <code>${esc(v.raw)}</code> <em>${T.inRaw}</em> ${del}</label>`;
  const t = propType(schema, k);
  if (t.kind === 'boolean') return `<label>${k} <input type="checkbox" data-field="${id}" ${v ? 'checked' : ''}> ${del}</label>`;
  if (t.kind === 'integer' || t.kind === 'number') return `<label>${k} <input type="number" data-field="${id}" value="${esc(v)}"> ${del}</label>`;
  if (t.kind === 'enum') return `<label>${k} <select data-field="${id}">${t.values.map((x) => `<option ${x === v ? 'selected' : ''}>${esc(x)}</option>`).join('')}</select> ${del}</label>`;
  return `<label>${k} <input type="text" data-field="${id}" value="${esc(v)}"> ${del}</label>`;
}

document.addEventListener('pack-selected', async () => {
  if (rebuilding) return;
  clearTimeout(timer);
  refused = [];
  state.wasm = state.wasm || (await loadWasm());
  if (!document.getElementById('tab-edit').hidden || state.key === 'new') drawEditor();
});
document.addEventListener('click', (e) => {
  if (e.target.matches('.tabs button[data-tab="edit"]')) drawEditor();
});
