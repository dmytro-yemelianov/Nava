// What the validator and the readers of a pack say, in the language of the page. The engine says
// it in English (crates/nethacked-pack); a sentence without a rule here stays as it is.
// pack-messages.test.mjs holds the rules to the sources.
import { LANG } from './pack-strings.js';

const RANGED = { 'damage dice sides': 'кількість граней кубика шкоди' };
const KIND = { monster: 'чудовисько', item: 'річ', role: 'роль' };
const OF = { monster: 'чудовиська', item: 'речі', role: 'ролі' };
const NEW_OF = { monster: 'нового чудовиська', item: 'нової речі' };
const ALREADY = { monster: 'чудовисько з такою назвою вже є', item: 'річ із такою назвою вже є' };
const WITHOUT = { monster: 'без цього чудовиська', item: 'без цієї речі' };
const QUEST = { leader: 'проводиря місії', nemesis: 'заклятого ворога місії', guardian: 'охоронця місії', artifact: 'артефакту місії' };
const NO_SUCH = { 'resistance (MR_*, MR2_*)': 'опору (MR_*, MR2_*)', 'colour (CLR_*)': 'кольору (CLR_*)' };
const TYPES = [
  [/\ba character\b/, 'один символ'], [/\b(?:a )?string\b/, 'рядок'], [/\bfloating point\b/, 'дробове число'], [/\b(?:an )?integer\b/, 'ціле число'],
  [/\ba boolean\b/, 'true або false'], [/\bboolean\b/, 'логічне значення'], [/\bstruct \w+/, 'таблиця з полями'], [/\b(?:a )?sequence\b/, 'список'], [/\b(?:a )?map\b/, 'таблиця'],
  [/\b[ui]8\b|\b[ui]16\b|\b[ui]32\b|\b[ui]64\b/, (t) => (t[0] === 'u' ? `ціле число, не менше нуля (${t})` : `ціле число (${t})`)],
];
// what stands in quotes is the author's own value
const typed = (s) => s.split(/("(?:[^"\\]|\\.)*"|`[^`]*`)/).map((p, i) => (i % 2 ? p : TYPES.reduce((said, [from, to]) => said.replace(from, to), p))).join('');
const oneOf = (s) => s.replace(/^one of /, 'одне з: ').replaceAll(' or ', ' або ');

const RULES = [
  // the wrappings: what they hold is said by the other rules
  [/^IO error: ([^]*)$/, (m) => say(m)],
  [/^TOML parse error in ([^:]+): ([^]*)$/, (file, m) => `${file}: ${say(m)}`],
  [/^Resolution error in (.+?\.toml)(?:\.(.+?))?: ([^]*)$/, (file, field, m) => `${file}${field ? `, поле ${field.replace(' and ', ' і ')}` : ''}: ${say(m)}`],
  [/^Validation failed with (\d+) error\(s\)(?:: ([^]*))?$/, (n, m) => `Перевірка знайшла помилок: ${n}${m ? `. ${m.split('; ').map(sayAt).join('; ')}` : ''}`],
  [/^Failed to parse \.nhpack: ([^]*)$/, (m) => `Файл .nhpack не читається: ${say(m)}`],
  // validate.rs
  [/^the material of a C item cannot be changed$/, () => 'матеріал речі з оригіналу змінити не можна'],
  [/^a new item without a material: .*$/, () => 'нова річ без матеріалу: вона не іржавіє, не горить, і ніхто не з\'їсть її як метал'],
  [/^empty translation: (.*)$/, (name) => `порожній переклад: ${name}`],
  [/^invalid artifact identity, duplicate, base or item reference$/, () => 'хибний артефакт: його ідентифікатор, повтор, основа або річ, на яку він посилається'],
  [/^duplicate (monster|item) name: (.*)$/, (what, name) => `назва ${OF[what]} повторюється: ${name}`],
  [/^engine-required (monster|item) cannot be removed: (.*)$/, (what, name) => `${WITHOUT[what]} гра не працює, тож прибрати не можна: ${name}`],
  [/^starting item does not exist: (.*)$/, (name) => `немає такої початкової речі: ${name}`],
  [/^quest (leader|nemesis|guardian|artifact) does not exist: (.*)$/, (who, name) => `немає такого ${QUEST[who]}: ${name}`],
  [/^(.+) out of range \((.+)\.\.=(.+)\): (.*)$/, (what, from, to, n) => `${RANGED[what] ?? what} поза межами: ${n}, а має бути від ${from} до ${to}`],
  [/^base_hp \((.+)\) cannot exceed max_hp \((.+)\)$/, (base, max) => `base_hp (${base}) не може перевищувати max_hp (${max})`],
  [/^glyph must be printable ASCII: (.*)$/, (g) => `glyph має бути друкованим символом ASCII: ${g}`],
  [/^attack (.+) has (.+) dice with 0 sides .*$/, (i, n) => `атака ${i}: кубиків ${n}, а граней 0 (оригінал дозволяє лише 0d0 і 0dN)`],
  [/^a built-in item keeps its container and holding flags$/, () => 'річ з оригіналу лишається тим вмістищем, яким була: ці позначки змінити не можна'],
  [/^generation_weight must be <=(\d+)$/, (n) => `generation_weight має бути не більше ${n}`],
  [/^weapon damage dice sides cannot be 0$/, () => 'кубик шкоди зброї не може мати 0 граней'],
  // validate/mechanics.rs
  [/^(\S+) is (\S+): it must be from (\S+) to (\S+)$/, (key, n, from, to) => (from === to ? `${key}: ${n}, а має бути ${from}` : `${key}: ${n}, а має бути від ${from} до ${to}`)],
  // merge.rs
  [/^cannot remove non-existent (monster|item)$/, (what) => `прибрати не можна: немає такого запису (${KIND[what]})`],
  [/^cannot patch non-existent (monster|item|role)$/, (what) => `змінити не можна: немає такого запису (${KIND[what]})`],
  [/^(monster|item) with this name already exists$/, (what) => ALREADY[what]],
  [/^missing required field for new (monster|item)$/, (what) => `для ${NEW_OF[what]} це поле обов'язкове`],
  [/^cannot set and clear worn_property together$/, () => 'не можна водночас задати й очистити worn_property'],
  // species.rs
  [/^(.+?): the fields `(.+?)` and `(.+?)` contradict each other: (.*)$/, (name, a, b, why) => `${name}: поля \`${a}\` і \`${b}\` суперечать одне одному: ${say(why)}`],
  [/^`(.+?)` (has|lacks) `(.+?)` but `(.+?)`$/, (list, has, flag, field) => `у \`${list}\` ${has === 'has' ? 'є' : 'немає'} \`${flag}\`, але \`${field}\``],
  [/^`(.+?)` but `m2_race` says (.+)$/, (field, race) => `\`${field}\`, але \`m2_race\` каже ${race}`],
  [/^`(.+?)` is not what `m2_race` says \((.+)\)$/, (name, race) => `\`${name}\` не збігається з \`m2_race\` (${race})`],
  [/^`(.+?)` but `resists` (has|lacks) it$/, (field, has) => `\`${field}\`, але в \`resists\` це ${has === 'has' ? 'є' : 'відсутнє'}`],
  [/^(.+?): `(.+?)` is no (.+) of C$/, (name, bad, what) => `${name}: в оригіналі немає ${NO_SUCH[what] ?? what} \`${bad}\``],
  // files.rs, nhpack.rs, lib.rs
  [/^only base = "vanilla" is supported in this version$/, () => 'ця версія підтримує лише base = "vanilla"'],
  [/^roles cannot be added or removed in P1, only patched$/, () => 'ролі можна лише змінювати: ні додати, ні прибрати їх не можна'],
  [/^invalid (\S+) (.*): must match (.*)$/, (field, value, rule) => `хибне поле ${field} (${value}): воно має відповідати ${rule}`],
  [/^Missing manifest file pack\.toml$/, () => 'Немає файлу pack.toml'],
  [/^missing translation for added (monster|item): (.*)$/, (what, name) => `немає перекладу для ${NEW_OF[what]}: ${name}`],
  [/^pack is not UTF-8 JSON: ([^]*)$/, () => 'Файл набору пошкоджений: це не JSON у кодуванні UTF-8'],
  [/^pack manifest does not match the hashed ruleset manifest$/, () => 'Опис набору не збігається з тим, що враховано в контрольній сумі'],
  [/^Ruleset hash mismatch: expected (\S+), found (\S+)$/, (want, got) => `Контрольна сума не збігається: у файлі ${want}, а насправді ${got}`],
  [/^Unsupported rule pack format version (\d+): this build reads version (\d+)\.[^]*$/, (is, reads) => `Набір має формат версії ${is}, а гра читає версію ${reads}. Старі набори не перетворюються: зберіть його знову з вихідних файлів.`],
  [/^files must be a JSON object of path -> text: ([^]*)$/, (m) => `Файли набору не читаються: ${say(m)}`],
  // pack-store.js
  [/^Unknown bundled pack (.*)$/, (key) => `Немає такого готового набору: ${key}`],
  [/^Could not download (.*) \((\d+)\)$/, (file, status) => `Не вдалося завантажити ${file} (${status})`],
  [/^Pack (.*) is no longer stored$/, (key) => `Набір ${key} більше не збережено`],
  [/^Only stored packs can be deleted$/, () => 'Видалити можна лише збережений вами набір'],
  // the TOML reader's
  [/^TOML parse error at line (\d+), column (\d+)$/, (line, column) => `помилка TOML, рядок ${line}, стовпець ${column}`],
  [/^([^\n]*) at line (\d+) column (\d+)$/, (m, line, column) => `${say(m)} (рядок ${line}, стовпець ${column})`],
  [/^unknown (?:field|variant) `(.*?)`, expected (.*)$/, (name, want) => `невідоме слово \`${name}\`; має бути ${oneOf(want)}`],
  [/^missing field `(.*)`$/, (name) => `немає поля \`${name}\``],
  [/^duplicate key `(.*?)`(?: in (?:table `(.*)`|document root))?$/, (key, table) => `ключ \`${key}\` повторюється${table ? ` в таблиці \`${table}\`` : ''}`],
  [/^invalid (?:type|value): (.*), expected (.*)$/, (is, want) => `хибне значення: ${typed(is)}; має бути ${typed(want)}`],
  [/^invalid table header$/, () => 'хибний заголовок таблиці'],
  [/^invalid (?:basic |literal )?string$/, () => 'хибний рядок у лапках'],
  [/^invalid (?:key|inline table|array|number|integer)$/, () => 'хибний запис'],
  [/^EOF while parsing .*$/, () => 'файл обривається'],
  [/^key must be a string$/, () => 'ключ має бути рядком'],
  [/^trailing characters$/, () => 'зайві символи після кінця даних'],
  [/^expected value$/, () => 'тут має бути значення'],
  [/^expected (.*)$/, (want) => `має бути ${want.replace('newline', 'новий рядок').replaceAll(' or ', ' або ')}`],
];

function sayOne(message) {
  for (const [pattern, said] of RULES) {
    const m = pattern.exec(message);
    if (m) return said(...m.slice(1));
  }
  return null;
}

function say(message) {
  const text = message.trimEnd();
  return sayOne(text) ?? (text.includes('\n') ? text.split('\n').map((l) => sayOne(l) ?? l).join('\n') : text);
}

// `file: entry.field: message`, one of the first errors of a refused pack.
function sayAt(line) {
  const at = /^(\S+\.toml): (.*?): ([^]*)$/.exec(line);
  return at ? `${at[1]}: ${at[2]}: ${say(at[3])}` : say(line);
}

/// For the tests: the Ukrainian whatever the page speaks.
export const inUkrainian = say;
/// `message` in the language of the page.
export const said = (message) => (LANG === 'uk' ? say(String(message)) : String(message));
