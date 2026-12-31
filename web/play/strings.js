import { LANG, UI } from './env.js';

export const COLS = 80;
export const ROWS = 24;

export const ROLE = { text: 0, hero: 1, monster: 2, gold: 3, item: 4, stairs: 5, door: 6, wall: 7, water: 8, message: 9, accent: 10, dim: 11, color: 16 }; // color + C's colour index

// Text the page draws itself (engine messages are localized by the engine).
export const STR = {
  en: {
    title: 'Nava',
    tagline: 'Nava — classic NetHack in Rust and WebAssembly',
    pet: 'Pet',
    fruit: 'Fruit',
    explore: (on) => `Explore mode: ${on ? 'on' : 'off'}`,
    tutorial: (on) => `Tutorial question: ${on ? 'on' : 'off'}`,
    scores: 'High scores',
    fruitAsk: 'Set fruit to what?',
    pets: { '': 'by the role', dog: 'little dog', cat: 'kitten', horse: 'pony', none: 'none' },
    pickHint: '(end with a letter; ? for help after the game starts)',
    displayKeys: 'F1 keys  F2 system  F3 palette  F4 effects  F6 first person  F7 small window',
    fp: 'First person',
    hallKeys: (pet) => `←→ hero   Enter begin   p pet: ${pet}   % fruit   * any`,
    fpMap: 'Map',
    sound: { name: 'Sound', on: 'Sound: on', off: 'Sound: off', volume: 'Volume' },
    fpFail: 'The first-person view could not be loaded.',
    handbook: 'Handbook (spoilers)',
    rules: 'Rules',
    original: 'the original',
    ownPack: 'your own pack',
    packEditor: 'Rule packs',
    packs: {
      comfort: { name: 'Comfort', note: "less walking by hand: explore ('), boulders by count, journey gold" },
      gentle: { name: 'Gentle', note: 'a first game: patient gods, fewer monsters, short bad effects' },
      treasure: { name: 'Treasure Hunt', note: 'gold in every room, more things, dear shops' },
      crowded: { name: 'Crowded Dungeon', note: 'monsters come more than twice as often' },
      austere: { name: 'Lean Times', note: 'few things, little gold, strict gods' },
      'hard-mode': { name: 'Hard Mode', note: 'stronger jackals, more monsters, mean shops, strict gods' },
    },
    name: 'Name',
    ended: '(d: save the dumplog; any other key: start a new game)',
    cont: 'Continue',
    inventory: 'Inventory',
    anyKey: '(press any key)',
    count: (n) => `Count: ${n}`,
    search: 'Search for: ',
    pickList: { hands: 'your bare hands', whole: 'show everything you carry', fit: 'show only what fits' },
    pageOf: (n, m) => `(${n} of ${m})`,
    bar: {
      page: 'Page', dumplog: 'Save dumplog', newGame: 'New game', ok: 'OK', esc: 'Esc', more: 'More', here: 'Here', yes: 'Yes', no: 'No', quit: 'Quit', all: 'All',
      chat: 'Talk', run: 'Run', travel: 'Travel', retravel: 'Resume', inventorybill: 'Bill',
      inventory: 'Items', pickup: 'Take', drop: 'Drop', pay: 'Pay',
      open: 'Open', close: 'Close', kick: 'Kick', untrap: 'Untrap', loot: 'Loot', tip: 'Tip out', up: 'Up', down: 'Down', offer: 'Offer',
      fire: 'Fire', throw: 'Throw', zap: 'Zap', cast: 'Cast', eat: 'Eat', quaff: 'Drink', read: 'Read',
      wear: 'Wear', puton: 'Put on', apply: 'Use', search: 'Search', explore: 'Explore', begin: 'Begin', any: 'Any',
      look: 'Look down', glance: 'What is it', options: 'Options',
    },
    help: {
      title: 'Keys', close: 'Close (Esc)', windows: 'Windows and display', fp: 'First-person view', map: 'Map', ask: 'Which thing?', commands: 'Commands',
      windowKeys: [['F1', 'this window'], ['F6', 'first person or map'], ['F7', 'small window: on the map, the first-person picture; in first person, the map near or whole'], ['F2', 'display system'], ['F3', 'palette'], ['F4', 'visual effects'], ['F8', 'turn counter'], ['F9', 'experience points'], ['F10', 'buttons of the actions that fit now'], ['Esc', 'cancel a question'], ['?', "the game's own list"]],
      fpKeys: [['↑ ↓', 'walk forward, back'], ['← →', 'turn; takes no game time'], ['Numpad', 'walk eight ways by the facing'], ['h j k l', 'walk by the compass, as on the map'], [':', 'look down at your feet'], [';', 'what is there: the arrows and Enter, or a click']],
      askKeys: [['↑ ↓ Enter', 'pick from the list of things; a letter or a click picks at once'], ['0-9', 'before a thing: how many'], ['* ?', 'everything you carry, only what fits']],
      mapKeys: [['h j k l', 'west, south, north, east'], ['y u b n', 'north-west, north-east, south-west, south-east'], ['arrows', 'west, south, north, east']],
    },
    packFail: (e) => `Could not load pack: ${e}`,
    saveFail: (e) => `Could not store the save: ${e}`,
    recordFail: (e) => `Cannot write record file: ${e}`,
  },
  uk: {
    title: 'Нава',
    tagline: 'Нава — класичний NetHack на Rust і WebAssembly',
    pet: 'Улюбленець',
    fruit: 'Плід',
    explore: (on) => `Режим дослідження: ${on ? 'увімкнено' : 'вимкнено'}`,
    tutorial: (on) => `Запитання про навчання: ${on ? 'увімкнено' : 'вимкнено'}`,
    scores: 'Таблиця рекордів',
    fruitAsk: 'Який плід вам до вподоби?',
    pets: { '': 'за роллю', dog: 'цуценя', cat: 'кошеня', horse: 'поні', none: 'жодного' },
    pickHint: '(натисніть літеру; ? — довідка після початку гри)',
    displayKeys: 'F1 клавіші  F2 система  F3 палітра  F4 ефекти  F6 від 1-ї особи  F7 мале вікно',
    fp: 'Від першої особи',
    hallKeys: (pet) => `←→ герой   Enter почати   p улюбленець: ${pet}   % плід   * навмання`,
    fpMap: 'Карта',
    sound: { name: 'Звук', on: 'Звук: увімк.', off: 'Звук: вимк.', volume: 'Гучність' },
    fpFail: 'Не вдалося завантажити вид від першої особи.',
    handbook: 'Довідник (спойлери)',
    rules: 'Правила',
    original: 'оригінальні',
    ownPack: 'ваш власний набір',
    packEditor: 'Набори правил',
    packs: {
      comfort: { name: '«Зручна гра»', note: "менше ходьби: досліджувати ('), камені з лічбою, золото в дорозі" },
      gentle: { name: '«Лагідна гра»', note: 'для першої гри: терплячі боги, менше чудовиськ, коротші біди' },
      treasure: { name: '«Полювання на скарби»', note: 'золото в кожній кімнаті, більше речей, дорогі крамниці' },
      crowded: { name: '«Людне підземелля»', note: "чудовиська з'являються більш ніж удвічі частіше" },
      austere: { name: '«Скрутні часи»', note: 'мало речей і золота, суворі боги' },
      'hard-mode': { name: '«Важка гра»', note: 'сильніші шакали, більше чудовиськ, скупі крамарі, суворі боги' },
    },
    name: "Ім'я",
    ended: '(d: зберегти дамплог; будь-яка інша клавіша: нова гра)',
    cont: 'Продовжити',
    inventory: 'Інвентар',
    anyKey: '(натисніть будь-яку клавішу)',
    count: (n) => `Кількість: ${n}`,
    search: 'Шукати: ',
    pickList: { hands: 'голі руки', whole: 'показати все, що несете', fit: 'показати лише те, що підходить' },
    pageOf: (n, m) => `(${n} з ${m})`,
    bar: {
      page: 'Сторінка', dumplog: 'Зберегти дамплог', newGame: 'Нова гра', ok: 'OK', esc: 'Esc', more: 'Далі', here: 'Тут', yes: 'Так', no: 'Ні', quit: 'Вийти', all: 'Усе',
      chat: 'Говорити', run: 'Бігти', travel: 'Іти', retravel: 'Далі йти', inventorybill: 'Рахунок',
      inventory: 'Речі', pickup: 'Підняти', drop: 'Покласти', pay: 'Платити',
      open: 'Відчинити', close: 'Зачинити', kick: 'Копнути', untrap: 'Знешкодити', loot: 'Заглянути', tip: 'Висипати', up: 'Нагору', down: 'Униз', offer: 'Пожертвувати',
      fire: 'Стріляти', throw: 'Кинути', zap: 'Жезл', cast: 'Закляття', eat: 'Їсти', quaff: 'Випити', read: 'Читати',
      wear: 'Вдягнути', puton: 'Надіти', apply: 'Ужити', search: 'Шукати', explore: 'Досліджувати', begin: 'Почати', any: 'Навмання',
      look: 'Під ноги', glance: 'Що це', options: 'Опції',
    },
    help: {
      title: 'Клавіші', close: 'Закрити (Esc)', windows: 'Вікна й зображення', fp: 'Від першої особи', map: 'Карта', ask: 'Яка річ?', commands: 'Команди',
      windowKeys: [['F1', 'це вікно'], ['F6', 'від першої особи або карта'], ['F7', 'мале вікно: на карті — вид від першої особи; у виді від першої особи — карта поблизу або вся'], ['F2', 'система дисплея'], ['F3', 'палітра'], ['F4', 'візуальні ефекти'], ['F8', 'лічильник ходів'], ['F9', 'очки досвіду'], ['F10', 'кнопки доступних дій'], ['Esc', 'скасувати запит'], ['?', 'список самої гри']],
      fpKeys: [['↑ ↓', 'іти вперед, назад'], ['← →', 'повернутися; ходу не забирає'], ['Цифри', 'на цифровій клавіатурі: іти у 8 боків від погляду'], ['h j k l', 'іти за компасом, як на карті'], [':', 'подивитися під ноги'], [';', 'що там: стрілки й Enter або клацання']],
      askKeys: [['↑ ↓ Enter', 'вибрати зі списку речей; літера чи клацання вибирає одразу'], ['0-9', 'перед річчю: скільки'], ['* ?', 'усе, що несете; лише те, що підходить']],
      mapKeys: [['h j k l', 'захід, південь, північ, схід'], ['y u b n', 'північний захід, північний схід, південний захід, південний схід'], ['стрілки', 'захід, південь, північ, схід']],
    },
    packFail: (e) => `Не вдалося завантажити набір правил: ${e}`,
    saveFail: (e) => `Не вдалося зберегти гру: ${e}`,
    recordFail: (e) => `Не вдалося записати файл рекордів: ${e}`,
  },
}[LANG];

// The starting pet the form offers (C `pettype`); '' is C's default.
export const PETS = ['', 'dog', 'cat', 'horse', 'none'];

// The hall's portraits: a role and what the page calls it. Race, gender and alignment are the
// choice's to ask (choice.js).
export const ROLES = [
  'valkyrie', 'wizard', 'barbarian', 'rogue', 'knight', 'monk', 'healer', 'tourist',
  'archaeologist', 'caveman', 'priest', 'ranger', 'samurai',
].map((role) => [role, UI.role[role] || role]);

