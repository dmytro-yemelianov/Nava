// The words of the pack editor, English and Ukrainian. The descriptions of the numbers are in
// pack-words-mechanics.js, and what the validator says in pack-messages.js. The terminal's editor has
// them from here too (scripts/pack-words.mjs).
// Names that stand in the pack's files (`name`, `prayer.timeout_at_start`) stay as they are.

const query = globalThis.location?.search ?? '';
export const LANG = new URLSearchParams(query).get('lang') === 'uk' ? 'uk' : 'en';

export const WORDS = {
  en: {
    page: {
      title: 'Nava Packs — from Yemelianov (Emelyanov Dmytro)',
      play: '← Play', heading: 'Rule packs', portfolio: 'Portfolio', source: 'Source', other: 'Українською',
      new: '+ New from vanilla', uploadPack: 'Upload .nhpack', uploadFiles: 'Upload pack files', uploadFolder: 'Upload pack folder',
      drop: 'Drop .nhpack or .toml files here',
      overview: 'Overview', monsters: 'Monsters', items: 'Items', roles: 'Roles', diff: 'Diff vs vanilla', diagnostics: 'Diagnostics', edit: 'Edit',
    },
    links: 'Project links',
    vanilla: 'Vanilla',
    origin: { vanilla: 'vanilla', bundled: 'bundled', stored: 'stored' },
    about: { id: 'id', hash: 'hash', entries: 'entries', diff: 'vs vanilla', validation: 'validation' },
    entries: (m, i, r) => `${m} monsters · ${i} items · ${r} roles`,
    changedFields: (n) => `${n} changed field(s)`,
    found: (e, w) => `${e} error(s), ${w} warning(s)`,
    playWith: 'Play with this pack',
    unsaved: 'Unsaved: use Edit → Save to store it, then play.',
    download: 'Download .nhpack',
    delete: 'Delete',
    diffHead: { table: 'table', entry: 'entry', field: 'field', before: 'before', after: 'after' },
    table: { monsters: 'monsters', items: 'items', roles: 'roles', mechanics: 'mechanics', manifest: 'manifest' },
    identical: 'Identical to vanilla.',
    severity: { error: 'error', warning: 'warning' },
    clean: 'No errors or warnings.',
    filter: 'Filter…',
    column: {},
    value: {},
    noToml: 'No .toml files found.',
    refused: "This pack's bundle does not open.",
    refusedSources: 'Its sources are stored: use Edit → Save to build it again.',
    newPack: { name: 'My Pack', description: 'Created in the Nava web pack editor' },
    form: 'Form', raw: 'Raw TOML', save: 'Save', downloadSources: 'Download sources',
    noSources: 'This pack has no source files to edit. Download it or create a new pack from vanilla.',
    noSchema: 'The list of the numbers did not load. Edit mechanics.toml in Raw TOML mode.',
    lossy: (file) => `${file} has entries the form cannot round-trip (nested tables, arrays or comments inside entries). Edit it in Raw TOML mode.`,
    lossyMechanics: 'mechanics.toml has lines the form cannot keep (arrays, dotted keys, tables over several lines). Edit it in Raw TOML mode.',
    badgeNew: 'new', removeEntry: 'Remove entry', removeField: 'Remove field', addField: '+ field', addEntry: '+ Patch entry',
    entryName: 'name (vanilla to patch, or new)',
    inRaw: '(edit in raw mode)',
    rolesOnlyPatched: 'Roles can only be patched, not added.',
    head: { what: 'what', value: 'value', original: 'original' },
    on: 'on', off: 'off',
    reset: "Back to the original's value", resetOf: (key) => `Reset ${key}`,
    packs: {},
  },
  uk: {
    page: {
      title: 'Нава: набори правил — Yemelianov (Ємельянов Дмитро)',
      play: '← До гри', heading: 'Набори правил', portfolio: 'Портфоліо', source: 'Код', other: 'English',
      new: '+ Новий набір', uploadPack: 'Завантажити .nhpack', uploadFiles: 'Завантажити файли набору', uploadFolder: 'Завантажити теку набору',
      drop: 'Перетягніть сюди файли .nhpack або .toml',
      overview: 'Огляд', monsters: 'Чудовиська', items: 'Речі', roles: 'Ролі', diff: 'Відмінності від оригіналу', diagnostics: 'Перевірка', edit: 'Редагувати',
    },
    links: 'Посилання проєкту',
    vanilla: 'Оригінал',
    origin: { vanilla: 'оригінал', bundled: 'готовий', stored: 'ваш' },
    about: { id: 'ідентифікатор', hash: 'контрольна сума', entries: 'вміст', diff: 'відмінності', validation: 'перевірка' },
    entries: (m, i, r) => `чудовиськ: ${m} · речей: ${i} · ролей: ${r}`,
    changedFields: (n) => `змінених полів: ${n}`,
    found: (e, w) => `помилок: ${e}, попереджень: ${w}`,
    playWith: 'Грати з цим набором',
    unsaved: 'Набір не збережено. Щоб грати з ним, відкрийте «Редагувати» й натисніть «Зберегти».',
    download: 'Звантажити .nhpack',
    delete: 'Видалити',
    diffHead: { table: 'таблиця', entry: 'запис', field: 'поле', before: 'було', after: 'стало' },
    table: { monsters: 'чудовиська', items: 'речі', roles: 'ролі', mechanics: 'механіка', manifest: 'опис набору' },
    identical: 'Відмінностей від оригіналу немає.',
    severity: { error: 'помилка', warning: 'попередження' },
    clean: 'Помилок і попереджень немає.',
    filter: 'Фільтр…',
    column: {
      name: 'назва', glyph: 'символ', level: 'рівень', speed: 'швидкість', ac: 'клас броні (AC)', base_hp: "здоров'я", alignment: 'світогляд', size: 'розмір',
      class: 'вид', cost: 'ціна', weight: 'вага', damage_small: 'шкода малим', damage_large: 'шкода великим', ac_bonus: 'бонус класу броні', nutrition: 'поживність',
      default_alignment: 'світогляд', initial_alignment_record: 'початкова праведність',
      remove: 'прибрати з гри', abilities: 'здібності', ai_behavior: 'поведінка', always_hostile: 'завжди вороже', attacks: 'атаки', body_weight: 'вага тіла',
      color: 'колір', conveys: 'що дає труп', corpse_nutrition: 'поживність трупа', corpse_thaw_policy: 'розмерзання трупа', corpse_timeout_policy: 'псування трупа',
      difficulty: 'складність', flags: 'ознаки', frequency: 'частота появи', gen_flags: 'умови появи', intrinsics: 'властивості', is_human: 'людина', is_unique: 'єдине у світі',
      m2_race: 'раса', maligntyp: 'світогляд числом', max_hp: "найбільше здоров'я", mindless: 'без розуму', mr: 'опір магії, %', msound: 'голос', peaceful_by_default: 'зазвичай мирне',
      resists: 'опір', sample_hp: "здоров'я навмання", armor: 'обладунок', clear_worn_property: 'без властивості', generation_weight: 'частота появи', is_bag_of_holding: 'чарівна торба',
      is_container: 'вмістище', material: 'матеріал', oc_delay: 'скільки ходів вдягати', oc_magic: 'має магію', unique: 'лише одна у світі', wand_dir: 'як діє жезл', worn_property: 'властивість вдягненого',
      pantheon: 'боги', quest: 'місія', spells: 'закляття', starting_items: 'початкові речі',
    },
    value: {
      Lawful: 'праведний', Neutral: 'нейтральний', Chaotic: 'хаотичний', Unaligned: 'без світогляду',
      Tiny: 'крихітний', Small: 'малий', Medium: 'середній', Large: 'великий', Huge: 'величезний', Gigantic: 'велетенський',
      Weapon: 'зброя', Armor: 'обладунок', Ring: 'каблучка', Amulet: 'амулет', Tool: 'знаряддя', Food: 'їжа', Potion: 'зілля', Scroll: 'сувій', Spellbook: 'книга заклять',
      Wand: 'жезл', Coin: 'монети', Gem: 'самоцвіт', Rock: 'валун або статуя', Ball: 'залізна куля', Chain: 'залізний ланцюг', Venom: 'бризки отрути',
    },
    noToml: 'Файлів .toml не знайдено.',
    refused: 'Цей набір не відкривається.',
    refusedSources: 'Його вихідні файли збережено: відкрийте «Редагувати» й натисніть «Зберегти», щоб зібрати набір знову.',
    newPack: { name: 'Мій набір', description: 'Створено в редакторі наборів правил Нави' },
    form: 'Форма', raw: 'Текст TOML', save: 'Зберегти', downloadSources: 'Звантажити вихідні файли',
    noSources: 'Цей набір не має вихідних файлів, тож редагувати його не можна. Звантажте його або створіть новий.',
    noSchema: 'Список чисел не завантажився. Редагуйте mechanics.toml у режимі «Текст TOML».',
    lossy: (file) => `У файлі ${file} є записи, які форма не може зберегти без втрат (вкладені таблиці, списки або коментарі всередині записів). Редагуйте його в режимі «Текст TOML».`,
    lossyMechanics: 'У файлі mechanics.toml є рядки, які форма не може зберегти без втрат (списки, ключі з крапкою, таблиці на кілька рядків). Редагуйте його в режимі «Текст TOML».',
    badgeNew: 'нове', removeEntry: 'Прибрати запис', removeField: 'Прибрати поле', addField: '+ поле', addEntry: '+ Додати запис',
    entryName: 'англійська назва: наявна або нова',
    inRaw: '(редагуйте в тексті TOML)',
    rolesOnlyPatched: 'Ролі можна лише змінювати, додавати не можна.',
    head: { what: 'що', value: 'значення', original: 'в оригіналі' },
    on: 'увімкнено', off: 'вимкнено',
    reset: 'Повернути значення оригіналу', resetOf: (key) => `Повернути значення оригіналу: ${key}`,
    // The packs that come with the game: the names are those of the start screen (web/play/strings.js).
    packs: {
      comfort: { name: 'Зручна гра', about: 'Оригінальне підземелля, у якому менше ходити вручну: команда «досліджувати», подорож без шляху не забирає ходу, валуни штовхаються з лічбою, золото підбирається в кінці подорожі' },
      gentle: { name: 'Лагідна гра', about: 'Для першої гри: терплячі боги, менше чудовиськ у дорозі, дія поганих зіль минає швидше, і всі зручності «Зручної гри»' },
      treasure: { name: 'Полювання на скарби', about: 'Багате підземелля з дорогими крамницями: золото в кожній кімнаті, більше речей і скринь, а крамарі правлять подвійну ціну там, де в оригіналі додають третину' },
      crowded: { name: 'Людне підземелля', about: "Більше товариства: чудовиська з'являються більш ніж удвічі частіше, і в кожній другій кімнаті хтось спить" },
      austere: { name: 'Скрутні часи', about: 'Бідне підземелля й суворі боги: у кімнатах мало речей і золота, крамарі дають чверть ціни, а молитися можна рідше' },
      'hard-mode': { name: 'Важка гра', about: 'Важчі правила: сильніші шакали, новий лютий шакал, більше чудовиськ, скупі крамарі й суворі боги' },
    },
  },
};

export const T = WORDS[LANG];

/// The title of a pack in the list and in the overview. The player's own keep the name they have.
export const packTitle = (entry, words = T) => (entry.origin === 'vanilla' ? words.vanilla : (entry.origin === 'bundled' && words.packs[entry.id]?.name) || entry.title);

/// `query` in the other language.
export function otherLanguage(search, lang = LANG) {
  const q = new URLSearchParams(search);
  if (lang === 'uk') q.delete('lang'); else q.set('lang', 'uk');
  return `?${q}`;
}

/// Puts the words into the page's own markup: `data-t` names one of `page`.
export function translatePage(doc = document) {
  doc.documentElement.lang = LANG;
  doc.title = T.page.title;
  for (const e of doc.querySelectorAll('[data-t]')) e.textContent = T.page[e.dataset.t];
  doc.querySelector('.project-links').setAttribute('aria-label', T.links);
}
