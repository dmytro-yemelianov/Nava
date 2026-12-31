// node --test web/js/pack-messages.test.mjs   (after scripts/build-web.sh, for pkg/)
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { inUkrainian, said } from './pack-messages.js';

const read = (path) => fs.readFileSync(new URL(path, import.meta.url), 'utf8');
const wasm = await import('../pkg/nethacked_wasm.js');
wasm.initSync({ module: fs.readFileSync(new URL('../pkg/nethacked_wasm_bg.wasm', import.meta.url)) });

const PACK = 'id = "a"\nname = "A"\nversion = "1"\nbase = "vanilla"\n';
function refusal(files) {
  const all = JSON.stringify({ 'pack.toml': PACK, ...files });
  const { errors } = JSON.parse(wasm.reportForFilesJson(all));
  assert.ok(errors.length, 'the pack is refused');
  return inUkrainian(errors[0].message);
}
const thrown = (f) => { try { f(); } catch (e) { return inUkrainian(e.message); } return assert.fail('not refused'); };

// Every sentence that the crate writes as a diagnostic, with 7 for what it fills in.
test('every message of the sources has a Ukrainian rule', () => {
  const src = '../../crates/nethacked-pack/src';
  let seen = 0;
  for (const f of ['validate.rs', 'validate/mechanics.rs', 'merge.rs', 'species.rs', 'files.rs', 'nhpack.rs']) {
    const code = read(`${src}/${f}`).split('#[cfg(test)]')[0];
    for (const [, text] of code.matchAll(/message:\s*(?:format!\(\s*)?"((?:[^"\\]|\\.)*)"/g)) {
      const message = text.replaceAll('\\"', '"').replace(/\{[^}]*\}/g, '7');
      const uk = inUkrainian(message);
      seen += 1;
      assert.match(uk, /[а-яіїєґ]/, `${f}: ${message}`);
    }
  }
  assert.ok(seen >= 25, `${seen} messages were found`);
});

test('what the engine refuses is said in Ukrainian', () => {
  const one = (text) => ({ 'monsters.toml': `[[monster]]\n${text}` });
  assert.equal(refusal({ 'mechanics.toml': '[generation]\nroom_another_object_one_in = 1\n' }), 'generation.room_another_object_one_in: 1, а має бути від 2 до 1000000');
  assert.equal(refusal(one('name = "jackal"\nlevel = 200\n')), 'level поза межами: 200, а має бути від 0 до 127');
  assert.equal(refusal(one('name = "zork"\nlevel = 2\n')), 'змінити не можна: немає такого запису (чудовисько)');
  assert.equal(refusal(one('name = "zork"\nnew = true\n')), "для нового чудовиська це поле обов'язкове");
  assert.match(refusal(one('name = "jackal"\nflags = ["animal"]\nmindless = true\n')), /^jackal: поля `flags` і `mindless` суперечать одне одному: у `flags` немає `mindless`, але `mindless = true`$/);
  assert.match(refusal(one('name = "jackal"\ncolor = "pink"\n')), /^jackal: в оригіналі немає кольору/);
});

test('a broken file is shown as it is, with the reason in Ukrainian', () => {
  const text = refusal({ 'mechanics.toml': '[prices]\nfoo = 1\n' });
  assert.match(text, /^mechanics\.toml: помилка TOML, рядок 2, стовпець 1\n {2}\|\n2 \| foo = 1\n/);
  assert.match(text, /невідоме слово `foo`; має бути одне з: `asked_from_dunce_or_tourist`/);
  assert.match(refusal({ 'mechanics.toml': '[prayer]\ntimeout_at_start = -5\n' }), /хибне значення: ціле число `-5`; має бути ціле число, не менше нуля \(u32\)$/);
  assert.match(refusal({ 'mechanics.toml': '[prices\n' }), /хибний заголовок таблиці\nмає бути `\.`, `\]`$/);
  assert.equal(refusal({ 'pack.toml': PACK.replace('"vanilla"', '"mine"') }), 'pack.toml: ця версія підтримує лише base = "vanilla"');
});

test('the values of the author stay, and those of the reader are said', () => {
  const level = (v) => refusal({ 'monsters.toml': `[[monster]]\nname = "jackal"\nlevel = ${v}\n` });
  assert.match(level('"map"'), /хибне значення: рядок "map"; має бути/);
  assert.match(level('true'), /хибне значення: логічне значення `true`; має бути/);
  assert.match(refusal({ 'mechanics.toml': '[prices]\noffered = 3\n' }), /має бути таблиця з полями/);
});

test('a bundle that does not open says why', () => {
  const open = (text) => thrown(() => wasm.WasmPack.fromNhpack(new TextEncoder().encode(text)));
  assert.equal(open('x'), 'Файл .nhpack не читається: тут має бути значення (рядок 1, стовпець 1)');
  assert.equal(open('{}'), 'Файл .nhpack не читається: немає поля `format` (рядок 1, стовпець 2)');
  assert.match(open('{"format": 1'), /^Файл \.nhpack не читається: файл обривається \(рядок 1, /);
  assert.match(open('{1: 2}'), /ключ має бути рядком/);
  assert.match(open('3'), /має бути таблиця з полями/);
  const both = thrown(() => wasm.WasmPack.fromFiles(JSON.stringify({ 'pack.toml': PACK, 'monsters.toml': '[[monster]]\nname = "jackal"\nflags = ["animal"]\nmindless = true\n' })));
  assert.match(both, /^monsters\.toml, поле flags і mindless: jackal: поля `flags` і `mindless` суперечать/);
  const build = (level) => thrown(() => wasm.WasmPack.fromFiles(JSON.stringify({ 'pack.toml': PACK, 'monsters.toml': `[[monster]]\nname = "jackal"\nlevel = ${level}\nspeed = 90\n` })));
  assert.equal(build(200), 'Перевірка знайшла помилок: 2. monsters.toml: jackal.level: level поза межами: 200, а має бути від 0 до 127; monsters.toml: jackal.speed: speed поза межами: 90, а має бути від 0 до 60');
});

test('a sentence without a rule stays, and the English page keeps the English', () => {
  assert.equal(inUkrainian('something new'), 'something new');
  assert.equal(said('missing field `name`'), 'missing field `name`');
});
