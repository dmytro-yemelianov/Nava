// node smoke.mjs <web dir> [screenshot.png] : a pack made in the form (see scripts/packs-smoke.sh).
import fs from 'node:fs';
import { open, serve } from '../handbook-smoke/browser.mjs';

const [dir, shot] = process.argv.slice(2);
const { server, base } = await serve(dir);
const page = await open(process.env.CHROME);
const { js, until } = page;
let failed = 0;
const check = (ok, what) => { console.log(ok ? 'ok  ' : 'FAIL', what); if (!ok) failed += 1; };
const $ = (s) => `document.querySelector(${JSON.stringify(s)})`;
const click = (s) => js(`${$(s)}.click()`);
const row = (key) => `[data-row="${key}"]`;
const put = (s, value) => js(`(() => { const e = ${$(s)}; e.focus(); e.value = ${JSON.stringify(String(value))}; e.dispatchEvent(new Event('change', { bubbles: true })); })()`);
const diff = () => js(`[...document.querySelectorAll('#tab-diff tbody tr')].map((r) => r.textContent).join('\\n')`);
const errorAt = (key) => `${$(`${row(key)} [data-error]`)}.textContent`;

async function form() {
  await page.send('Page.navigate', { url: `${base}/packs.html` });
  await until(`document.querySelectorAll('#pack-list li').length >= 7`, 'the list of packs');
  await click('#new-from-vanilla');
  await until(`!!${$('[data-table="mechanics"]')}`, 'the editor');
  await click('[data-table="mechanics"]');
  await until(`!!${$('[data-row]')}`, 'the form');
  check(await js(`document.querySelectorAll('[data-row]').length`) === 38, 'every number and switch has a row');
  check(await js(`document.querySelectorAll('tr.changed[data-row]').length`) === 0, 'a new pack has the original numbers');
}

async function changes() {
  await put('[data-mech="generation.new_monster_one_in"]', 35);
  await put('[data-mech="prices.offered"][data-part="den"]', 4);
  await click('[data-mech="comfort.explore"]');
  await until(`${$('#tab-diff')}.textContent.includes('explore')`, 'the pack is built again');
  const text = await diff();
  check(/new_monster_one_in.*70.*35/s.test(text) && /offered/.test(text), 'the difference names the changes');
  check(await js(`document.activeElement.dataset.mech`) === 'prices.offered', 'the cursor stays in its field');
  await put('[data-mech="generation.room_another_object_one_in"]', 1);
  await until(`${errorAt('generation.room_another_object_one_in')} !== ''`, 'the refusal');
  check(/from 2/.test(await js(errorAt('generation.room_another_object_one_in'))), 'what is refused is said at its row');
  await click('[data-reset="generation.room_another_object_one_in"]');
  await until(`${errorAt('generation.room_another_object_one_in')} === ''`, 'the reset');
  check(await js(`document.querySelectorAll('tr.changed[data-row]').length`) === 3, 'a reset row is the original again');
  await put('[data-mech="prayer.timeout_at_start"]', '');
  check(await js(`document.querySelectorAll('tr.changed[data-row]').length`) === 3, 'an empty number is not taken');
  await click('[data-reset="prayer.timeout_at_start"]');
}

// What does not hold is said until it is mended, and is never saved.
async function refusals() {
  const bad = 'generation.room_another_object_one_in';
  await put(`[data-mech="${bad}"]`, 1);
  await click('#ed-save');
  check(!(await js('location.search')).includes('stored'), 'a refused pack is not saved');
  await click('[data-table="monsters"]');
  await click('[data-table="mechanics"]');
  check(await js(errorAt(bad)) !== '', 'the error is at its row after another table');
  await click('[data-mode="raw"]');
  await until(`!!${$('#raw-text')}`, 'the raw mode');
  await click('[data-mode="form"]');
  await until(`!!${$('[data-row]')}`, 'the form again');
  check(await js(errorAt(bad)) !== '' && await js(`${$('#editor-errors')}.textContent`) !== '', 'and after the raw mode');
  await click(`[data-reset="${bad}"]`);
  await put('[data-mech="prayer.timeout_at_start"]', -5);
  check(await js(`${$(row('prayer.timeout_at_start'))}.className`) === '', 'a number the engine cannot read is not taken');
  await click('[data-reset="prayer.timeout_at_start"]');
}

async function phone() {
  await page.send('Emulation.setDeviceMetricsOverride', { width: 360, height: 740, deviceScaleFactor: 1, mobile: true });
  const wide = await js(`[...document.querySelectorAll('.mechanics input, .mechanics button')].map((e) => e.getBoundingClientRect().right).reduce((a, b) => Math.max(a, b))`);
  check(wide <= 360, `the form fits 360 px (${wide})`);
  await page.send('Emulation.clearDeviceMetricsOverride');
}

async function folder() {
  const files = await js(`import('./js/packs.js').then((m) => m.filesFromInput(['pack.toml', 'i18n/uk.toml'].map((n) => ({ webkitRelativePath: 'mine/' + n, text: async () => 'a = 1\\r\\n' }))))`);
  check(JSON.stringify(files) === JSON.stringify({ 'pack.toml': 'a = 1\n', 'i18n/uk.toml': 'a = 1\n' }), 'a folder is read under the names of the engine');
}

async function saved() {
  // saved at once after a change: the pack must have it
  await put('[data-mech="generation.new_monster_one_in"]', 36);
  await click('#ed-save');
  await until(`location.search.includes('stored') && !!${$('#act-play')}`, 'the pack is saved and opened');
  check(/new_monster_one_in.*36/s.test(await diff()), 'the last change is in the saved pack');
  await click('.tabs button[data-tab="edit"]');
  await until(`!!${$('[data-table="mechanics"]')}`, 'the editor again');
  await click('[data-table="mechanics"]');
  await until(`document.querySelectorAll('tr.changed[data-row]').length === 3`, 'the changes are there');
  check(await js(`${$('[data-mech="comfort.explore"]')}.checked`), 'the saved pack opens with its values');
  if (shot) {
    const r = await page.send('Page.captureScreenshot', { format: 'png' });
    fs.writeFileSync(shot, Buffer.from(r.result.data, 'base64'));
  }
  await click('.tabs button[data-tab="overview"]');
  await click('#act-play');
  await until(`location.pathname.endsWith('index.html') && document.readyState === 'complete'`, 'the page of the game');
  if (await js(`!!${$('#packs-link')}`)) return mainSite();
  await until(`/My Pack/.test(document.body.textContent)`, 'a game under the pack');
  check(true, 'the game is played with the pack');
}

const press = (key) => js(`document.getElementById('term').dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(key)}, bubbles: true, cancelable: true }))`);
const screen = () => js(`document.getElementById('term').textContent`);

// The clean game: the pack is chosen on its start screen, and is in turn with the others.
async function mainSite() {
  await until(`document.getElementById('term').textContent.length > 50`, 'the splash');
  await press(' ');
  await until(`/Who are you/.test(document.getElementById('term').textContent)`, 'the question of the name');
  for (const k of ['A', 'd', 'a', 'Enter']) await press(k);
  await until(`/Rules: My Pack/.test(document.getElementById('term').textContent)`, 'the pack on the start screen');
  check(true, 'the start screen has the pack chosen');
  check((await js(`${$('#packs-link')}.href`)).startsWith(`${base}/packs.html`), 'the start screen leads to the editor');
  await press('+');
  await until(`/Rules: the original/.test(document.getElementById('term').textContent)`, 'the original after the last pack');
  for (let i = 0; i < 7; i += 1) await press('+');
  await until(`/Rules: My Pack/.test(document.getElementById('term').textContent)`, 'the pack in its turn');
  await press('*');
  for (let i = 0; i < 12 && !/\[my-pack\]/.test(await screen()); i += 1) {
    await press(/\[yn/.test(await screen()) ? 'y' : 'Enter');
    await new Promise((r) => setTimeout(r, 400));
  }
  check(/\[my-pack\]/.test(await screen()), 'the game is played with the pack');
}

// The same page in Ukrainian: its words, the validator's, the names, and the way back to the game.
async function ukrainian() {
  await page.send('Page.navigate', { url: `${base}/packs.html?lang=uk` });
  await until(`document.querySelectorAll('#pack-list li').length >= 7 && !!${$('#tab-monsters tbody tr')}`, 'the list of packs in Ukrainian');
  check(await js(`document.documentElement.lang`) === 'uk' && /[а-яіїє]/.test(await js('document.title')), 'the page says that it is Ukrainian');
  check(/Зручна гра/.test(await js(`${$('#pack-list')}.textContent`)), 'the packs have their Ukrainian names');
  check(/шакал/.test(await js(`${$('#tab-monsters')}.textContent`)), 'the monsters have their Ukrainian names');
  check(new URL(await js(`${$('#play-link')}.href`)).search === '?lang=uk', 'the way to the game keeps the language');
  check(!(await js(`${$('#other-language')}.href`)).includes('lang=uk'), 'the other language is one step away');
  await click('#new-from-vanilla');
  await until(`!!${$('[data-table="mechanics"]')}`, 'the editor in Ukrainian');
  await click('[data-table="mechanics"]');
  await until(`!!${$('[data-row]')}`, 'the form in Ukrainian');
  const bad = 'generation.room_another_object_one_in';
  await put(`[data-mech="${bad}"]`, 1);
  await until(`${errorAt(bad)} !== ''`, 'the refusal in Ukrainian');
  check(/має бути від 2/.test(await js(errorAt(bad))), 'the validator speaks Ukrainian');
  await phone();
  // identifiers stand in <code>; every other word of the page is Ukrainian
  const left = await js(`(() => { const p = ${$('.packs-page')}.cloneNode(true); p.querySelectorAll('code, small, script, #other-language, #tab-monsters, #tab-items, #tab-roles, #tab-diff tbody, datalist').forEach((e) => e.remove()); return [...new Set(p.textContent.match(/[A-Za-z][A-Za-z_.-]{2,}/g))].join(' '); })()`);
  const kept = new Set(['TOML', 'NetHackED', '.toml', 'nhpack', 'toml', 'my-pack', ...left.split(' ').filter((w) => /^(generation|mechanics)\./.test(w))]);
  check(left.split(' ').every((w) => kept.has(w)), `no English word is left (${left})`);
  await click(`[data-reset="${bad}"]`);
  await put('[data-mech="generation.new_monster_one_in"]', 34);
  if (shot) {
    const r = await page.send('Page.captureScreenshot', { format: 'png' });
    fs.writeFileSync(shot.replace('.png', '-uk.png'), Buffer.from(r.result.data, 'base64'));
  }
  await click('#ed-save');
  await until(`location.search.includes('stored') && location.search.includes('lang=uk') && !!${$('#act-play')}`, 'the saved pack opens in Ukrainian');
  check(/Мій набір/.test(await js(`${$('#tab-overview')}.textContent`)), 'the new pack has a Ukrainian name');
}

try {
  await ukrainian();
  await js(`import('./js/pack-store.js').then((m) => m.deletePack(new URLSearchParams(location.search).get('pack')))`);
  await form();
  await changes();
  await refusals();
  await phone();
  await folder();
  await saved();
  const errors = page.errors.filter((e) => !e.includes('/favicon.ico')); // Chrome asks for it itself
  check(errors.length === 0, `no console error ${errors.join(' | ')}`);
} catch (e) {
  check(false, e.message);
} finally {
  await page.close();
  server.close();
}
console.log(failed ? `packs-smoke: ${failed} step(s) failed` : 'packs-smoke: all steps ok');
process.exit(failed ? 1 : 0);
