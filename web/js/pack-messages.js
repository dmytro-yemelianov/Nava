// What the validator and the readers of a pack say, in the language of the page. The engine says
// it in English (crates/nava-pack); a sentence without a rule here stays as it is.
// pack-messages.test.mjs holds the rules to the sources.
// The rules are data, so that the terminal says the same (scripts/pack-words.mjs exports them):
// a pattern, and what is said with its groups. `{1}` is a group as it is, `{kind:1}` its word in
// the table `kind`, and `{say:1}` what one of `OPS` makes of it.
import { LANG } from './pack-strings.js';

export const TABLES = {
  ranged: { 'damage dice sides': 'кількість граней кубика шкоди' },
  kind: { monster: 'чудовисько', item: 'річ', role: 'роль' },
  of: { monster: 'чудовиська', item: 'речі', role: 'ролі' },
  newOf: { monster: 'нового чудовиська', item: 'нової речі' },
  already: { monster: 'чудовисько з такою назвою вже є', item: 'річ із такою назвою вже є' },
  without: { monster: 'без цього чудовиська', item: 'без цієї речі' },
  quest: { leader: 'проводиря місії', nemesis: 'заклятого ворога місії', guardian: 'охоронця місії', artifact: 'артефакту місії' },
  noSuch: { 'resistance (MR_*, MR2_*)': 'опору (MR_*, MR2_*)', 'colour (CLR_*)': 'кольору (CLR_*)' },
  has: { has: 'є', lacks: 'немає' },
  hasIt: { has: 'є', lacks: 'відсутнє' },
};
export const TYPES = [
  [/\ba character\b/, 'один символ'], [/\b(?:a )?string\b/, 'рядок'], [/\bfloating point\b/, 'дробове число'], [/\b(?:an )?integer\b/, 'ціле число'],
  [/\ba boolean\b/, 'true або false'], [/\bboolean\b/, 'логічне значення'], [/\bstruct \w+/, 'таблиця з полями'], [/\b(?:a )?sequence\b/, 'список'], [/\b(?:a )?map\b/, 'таблиця'],
  [/\bu(8|16|32|64)\b/, 'ціле число, не менше нуля (u$1)'], [/\bi(8|16|32|64)\b/, 'ціле число (i$1)'],
];
const OPS = {
  say: (m) => say(m),
  each: (m) => m.split('; ').map(sayAt).join('; '),
  fields: (s) => s.replace(' and ', ' і '),
  // what stands in quotes is the author's own value
  typed: (s) => s.split(/("(?:[^"\\]|\\.)*"|`[^`]*`)/).map((p, i) => (i % 2 ? p : TYPES.reduce((said, [from, to]) => said.replace(from, to), p))).join(''),
  oneOf: (s) => s.replace(/^one of /, 'одне з: ').replaceAll(' or ', ' або '),
  ends: (s) => s.replace('newline', 'новий рядок').replaceAll(' or ', ' або '),
  range: (from, to) => (from === to ? from : `від ${from} до ${to}`),
};

export const RULES = [
  // the wrappings: what they hold is said by the other rules
  [/^IO error: ([^]*)$/, '{say:1}'],
  [/^TOML parse error in ([^:]+): ([^]*)$/, '{1}: {say:2}'],
  [/^Resolution error in (.+?\.toml): ([^]*)$/, '{1}: {say:2}'],
  [/^Resolution error in (.+?\.toml)\.(.+?): ([^]*)$/, '{1}, поле {fields:2}: {say:3}'],
  [/^Validation failed with (\d+) error\(s\)$/, 'Перевірка знайшла помилок: {1}'],
  [/^Validation failed with (\d+) error\(s\): ([^]*)$/, 'Перевірка знайшла помилок: {1}. {each:2}'],
  [/^Failed to parse \.nhpack: ([^]*)$/, 'Файл .nhpack не читається: {say:1}'],
  // validate.rs
  [/^the material of a C item cannot be changed$/, 'матеріал речі з оригіналу змінити не можна'],
  [/^a new item without a material: .*$/, "нова річ без матеріалу: вона не іржавіє, не горить, і ніхто не з'їсть її як метал"],
  [/^empty translation: (.*)$/, 'порожній переклад: {1}'],
  [/^invalid artifact identity, duplicate, base or item reference$/, 'хибний артефакт: його ідентифікатор, повтор, основа або річ, на яку він посилається'],
  [/^duplicate (monster|item) name: (.*)$/, 'назва {of:1} повторюється: {2}'],
  [/^engine-required (monster|item) cannot be removed: (.*)$/, '{without:1} гра не працює, тож прибрати не можна: {2}'],
  [/^starting item does not exist: (.*)$/, 'немає такої початкової речі: {1}'],
  [/^quest (leader|nemesis|guardian|artifact) does not exist: (.*)$/, 'немає такого {quest:1}: {2}'],
  [/^(.+) out of range \((.+)\.\.=(.+)\): (.*)$/, '{ranged:1} поза межами: {4}, а має бути від {2} до {3}'],
  [/^base_hp \((.+)\) cannot exceed max_hp \((.+)\)$/, 'base_hp ({1}) не може перевищувати max_hp ({2})'],
  [/^glyph must be printable ASCII: (.*)$/, 'glyph має бути друкованим символом ASCII: {1}'],
  [/^attack (.+) has (.+) dice with 0 sides .*$/, 'атака {1}: кубиків {2}, а граней 0 (оригінал дозволяє лише 0d0 і 0dN)'],
  [/^a built-in item keeps its container and holding flags$/, 'річ з оригіналу лишається тим вмістищем, яким була: ці позначки змінити не можна'],
  [/^generation_weight must be <=(\d+)$/, 'generation_weight має бути не більше {1}'],
  [/^weapon damage dice sides cannot be 0$/, 'кубик шкоди зброї не може мати 0 граней'],
  // validate/mechanics.rs
  [/^(\S+) is (\S+): it must be from (\S+) to (\S+)$/, '{1}: {2}, а має бути {range:3,4}'],
  // merge.rs
  [/^cannot remove non-existent (monster|item)$/, 'прибрати не можна: немає такого запису ({kind:1})'],
  [/^cannot patch non-existent (monster|item|role)$/, 'змінити не можна: немає такого запису ({kind:1})'],
  [/^(monster|item) with this name already exists$/, '{already:1}'],
  [/^missing required field for new (monster|item)$/, "для {newOf:1} це поле обов'язкове"],
  [/^cannot set and clear worn_property together$/, 'не можна водночас задати й очистити worn_property'],
  // species.rs
  [/^(.+?): the fields `(.+?)` and `(.+?)` contradict each other: (.*)$/, '{1}: поля `{2}` і `{3}` суперечать одне одному: {say:4}'],
  [/^`(.+?)` (has|lacks) `(.+?)` but `(.+?)`$/, 'у `{1}` {has:2} `{3}`, але `{4}`'],
  [/^`(.+?)` but `m2_race` says (.+)$/, '`{1}`, але `m2_race` каже {2}'],
  [/^`(.+?)` is not what `m2_race` says \((.+)\)$/, '`{1}` не збігається з `m2_race` ({2})'],
  [/^`(.+?)` but `resists` (has|lacks) it$/, '`{1}`, але в `resists` це {hasIt:2}'],
  [/^(.+?): `(.+?)` is no (.+) of C$/, '{1}: в оригіналі немає {noSuch:3} `{2}`'],
  // files.rs, nhpack.rs, lib.rs
  [/^only base = "vanilla" is supported in this version$/, 'ця версія підтримує лише base = "vanilla"'],
  [/^roles cannot be added or removed in P1, only patched$/, 'ролі можна лише змінювати: ні додати, ні прибрати їх не можна'],
  [/^invalid (\S+) (.*): must match (.*)$/, 'хибне поле {1} ({2}): воно має відповідати {3}'],
  [/^Missing manifest file pack\.toml$/, 'Немає файлу pack.toml'],
  [/^missing translation for added (monster|item): (.*)$/, 'немає перекладу для {newOf:1}: {2}'],
  [/^pack is not UTF-8 JSON: ([^]*)$/, 'Файл набору пошкоджений: це не JSON у кодуванні UTF-8'],
  [/^pack manifest does not match the hashed ruleset manifest$/, 'Опис набору не збігається з тим, що враховано в контрольній сумі'],
  [/^Ruleset hash mismatch: expected (\S+), found (\S+)$/, 'Контрольна сума не збігається: у файлі {1}, а насправді {2}'],
  [/^Unsupported rule pack format version (\d+): this build reads version (\d+)\.[^]*$/, 'Набір має формат версії {1}, а гра читає версію {2}. Старі набори не перетворюються: зберіть його знову з вихідних файлів.'],
  [/^files must be a JSON object of path -> text: ([^]*)$/, 'Файли набору не читаються: {say:1}'],
  // pack-store.js
  [/^Unknown bundled pack (.*)$/, 'Немає такого готового набору: {1}'],
  [/^Could not download (.*) \((\d+)\)$/, 'Не вдалося завантажити {1} ({2})'],
  [/^Pack (.*) is no longer stored$/, 'Набір {1} більше не збережено'],
  [/^Only stored packs can be deleted$/, 'Видалити можна лише збережений вами набір'],
  // the TOML reader's
  [/^TOML parse error at line (\d+), column (\d+)$/, 'помилка TOML, рядок {1}, стовпець {2}'],
  [/^([^\n]*) at line (\d+) column (\d+)$/, '{say:1} (рядок {2}, стовпець {3})'],
  [/^unknown (?:field|variant) `(.*?)`, expected (.*)$/, 'невідоме слово `{1}`; має бути {oneOf:2}'],
  [/^missing field `(.*)`$/, 'немає поля `{1}`'],
  [/^duplicate key `(.*?)` in table `(.*)`$/, 'ключ `{1}` повторюється в таблиці `{2}`'],
  [/^duplicate key `(.*?)`(?: in document root)?$/, 'ключ `{1}` повторюється'],
  [/^invalid (?:type|value): (.*), expected (.*)$/, 'хибне значення: {typed:1}; має бути {typed:2}'],
  [/^invalid table header$/, 'хибний заголовок таблиці'],
  [/^invalid (?:basic |literal )?string$/, 'хибний рядок у лапках'],
  [/^invalid (?:key|inline table|array|number|integer)$/, 'хибний запис'],
  [/^EOF while parsing .*$/, 'файл обривається'],
  [/^key must be a string$/, 'ключ має бути рядком'],
  [/^trailing characters$/, 'зайві символи після кінця даних'],
  [/^expected value$/, 'тут має бути значення'],
  [/^expected (.*)$/, 'має бути {ends:1}'],
];

const word = (table, key) => TABLES[table][key] ?? key;
function filled(template, groups) {
  return template.replace(/\{(?:(\w+):)?([\d,]+)\}/g, (_, how, at) => {
    const of = at.split(',').map((i) => groups[i]);
    if (!how) return of[0];
    return OPS[how] ? OPS[how](...of) : word(how, of[0]);
  });
}

function sayOne(message) {
  for (const [pattern, said] of RULES) {
    const m = pattern.exec(message);
    if (m) return filled(said, m);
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
