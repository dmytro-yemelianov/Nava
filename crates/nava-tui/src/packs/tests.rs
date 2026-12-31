use super::fields::{fields, groups, original, Kind, Table};
use super::ready::ready;
use super::source::Place;
use super::*;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use nava_pack::PackFiles;

const SIZE: (usize, usize) = (80, 24);

/// An editor of the packs in a folder of the test's own.
pub(super) struct Desk {
    pub(super) editor: Editor,
    pub(super) dir: PathBuf,
}

impl Desk {
    fn new(test: &str, locale: Locale) -> Desk {
        let dir = std::env::temp_dir().join(format!("nava-packs-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let editor = Editor::new(Some(Shelf::at(dir.clone())), locale);
        Desk { editor, dir }
    }

    /// One with a pack of her own open.
    pub(super) fn with_pack(test: &str, locale: Locale) -> Desk {
        let mut desk = Desk::new(test, locale);
        desk.pick("new pack…", "Новий набір…");
        desk.typed("My rules");
        desk.press(&[KeyCode::Enter]);
        desk
    }

    pub(super) fn press(&mut self, codes: &[KeyCode]) -> bool {
        let mut open = true;
        for &code in codes {
            open = self
                .editor
                .key(KeyEvent::new(code, KeyModifiers::NONE), SIZE);
        }
        open
    }

    pub(super) fn control(&mut self, c: char) {
        let key = KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL);
        self.editor.key(key, SIZE);
    }

    pub(super) fn typed(&mut self, text: &str) {
        let codes: Vec<KeyCode> = text.chars().map(KeyCode::Char).collect();
        self.press(&codes);
    }

    /// Goes to the first row with either label, without opening it.
    pub(super) fn to(&mut self, en: &str, uk: &str) {
        let has = |r: &Row, l: &str| !l.is_empty() && r.label.contains(l);
        let is = |r: &Row| has(r, en) || has(r, uk);
        let at = self.editor.rows.iter().position(|r| !r.heading && is(r));
        let at = at.unwrap_or_else(|| panic!("no {en:?} in {:#?}", self.editor.rows));
        self.editor.screens.last_mut().unwrap().at = at;
    }

    pub(super) fn pick(&mut self, en: &str, uk: &str) {
        self.to(en, uk);
        self.press(&[KeyCode::Enter]);
    }

    pub(super) fn text(&self) -> String {
        self.editor.frame(SIZE).text().join("\n")
    }

    pub(super) fn file(&self, name: &str) -> String {
        let path = self.dir.join("src/my-rules").join(name);
        std::fs::read_to_string(path).unwrap_or_default()
    }

    pub(super) fn write(&self, name: &str, text: &str) {
        std::fs::write(self.dir.join("src/my-rules").join(name), text).unwrap();
    }

    /// Reads the files again, as another start of the program does.
    fn reopen(&mut self) {
        let locale = self.editor.locale;
        self.editor = Editor::new(Some(Shelf::at(self.dir.clone())), locale);
        self.pick("My rules", "My rules");
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn a_new_pack_is_made_changed_and_played() {
    let mut desk = Desk::with_pack("new", Locale::En);
    assert!(desk.text().starts_with("Rule packs › My rules"));
    desk.pick("Monsters", "Чудовиська");
    desk.typed("jackal");
    desk.press(&[KeyCode::Enter]);
    desk.to("level", "рівень");
    desk.typed("3");
    assert!(desk.press(&[KeyCode::Enter]));
    assert_eq!(
        desk.file("monsters.toml"),
        "[[monster]]\nname = \"jackal\"\nlevel = 3\n"
    );
    assert!(desk.text().contains("original: 0"), "{}", desk.text());
    // back past the search to the pack, and into a game
    desk.press(&[KeyCode::Esc]);
    assert!(desk.text().contains("jackal"));
    assert!(desk.text().contains("changed"));
    desk.press(&[KeyCode::Esc, KeyCode::Esc]);
    desk.to("Play with", "Грати з");
    assert!(!desk.press(&[KeyCode::Enter]));
    let built = desk.dir.join("my-rules-0.1.0.nhpack");
    assert_eq!(desk.editor.chosen, Some(Chosen::Pack(built.clone())));
    let (rules, of) = nava_pack::load_path(&built).unwrap();
    let jackal = rules.monsters.iter().find(|m| m.name == "jackal");
    assert_eq!(jackal.unwrap().level, 3);
    assert_eq!(name(&rules, Locale::Uk), Some("My rules".into()));
    assert_eq!(Shelf::at(desk.dir.clone()).find(&of), Some(built));
}

/// A saved game needs the pack it was played by: a changed one is another version.
#[test]
fn a_built_pack_is_not_written_over() {
    let desk = Desk::with_pack("built", Locale::En);
    let shelf = Shelf::at(desk.dir.clone());
    let mut source = shelf.read(desk.dir.join("src/my-rules")).unwrap();
    let first = shelf.build(&mut source).unwrap();
    assert_eq!(shelf.build(&mut source).unwrap(), first);
    let before = std::fs::read(&first).unwrap();
    let level = Place::Entry(Table::Monsters, "newt".into(), "level".into());
    source.set(&level, Some(toml::Value::Integer(2))).unwrap();
    let second = shelf.build(&mut source).unwrap();
    assert!(second.ends_with("my-rules-0.1.1.nhpack"));
    assert!(desk.file("pack.toml").contains("version = \"0.1.1\""));
    assert_eq!(std::fs::read(&first).unwrap(), before);
}

#[test]
fn what_she_wrote_by_hand_stays() {
    let mut desk = Desk::with_pack("hand", Locale::En);
    let by_hand = "# mine\nmonster = [{ name = \"newt\", level = 1 }] # small\n";
    desk.write("monsters.toml", by_hand);
    let numbers = "# numbers\n[prayer] # gods\ntimeout_at_start = 200 # soon\n";
    desk.write("mechanics.toml", numbers);
    desk.reopen();
    desk.pick("Monsters", "");
    desk.typed("newt");
    desk.press(&[KeyCode::Enter]);
    desk.to("speed", "");
    desk.press(&[KeyCode::Enter, KeyCode::Backspace]);
    desk.typed("9");
    desk.press(&[KeyCode::Enter]);
    let written = desk.file("monsters.toml");
    assert!(written.contains("level = 1"), "{written}");
    assert!(written.contains("speed = 9"), "{written}");
    let place = Place::Number("prayer".into(), "timeout_at_start".into(), None);
    let source = desk.editor.source.as_mut().unwrap();
    source.set(&place, Some(toml::Value::Integer(150))).unwrap();
    let written = desk.file("mechanics.toml");
    assert_eq!(written, numbers.replace("200", "150"));
}

#[test]
fn the_originals_value_is_not_written_and_a_change_is_undone() {
    let mut desk = Desk::with_pack("undo", Locale::En);
    desk.pick("Items", "");
    desk.typed("long sword");
    desk.press(&[KeyCode::Enter]);
    desk.to("cost", "");
    desk.typed("99");
    desk.press(&[KeyCode::Enter]);
    assert!(desk.file("items.toml").contains("cost = 99"));
    desk.press(&[KeyCode::Delete]);
    assert_eq!(desk.file("items.toml"), "", "nothing is left of the entry");
    desk.control('z');
    assert!(desk.file("items.toml").contains("cost = 99"));
    desk.control('z');
    assert_eq!(desk.file("items.toml"), "");
    assert!(!desk.text().contains("original:"));
    // a flag turns, and turned back is the original again
    desk.to("remove", "");
    desk.press(&[KeyCode::Enter]);
    assert!(desk.file("items.toml").contains("remove = true"));
    desk.press(&[KeyCode::Right]);
    assert_eq!(desk.file("items.toml"), "");
}

#[test]
fn a_new_monster_is_made_like_another() {
    let mut desk = Desk::with_pack("monster", Locale::Uk);
    desk.pick("", "Чудовиська");
    desk.typed("шакал");
    desk.control('n');
    desk.typed("jackal");
    desk.press(&[KeyCode::Enter]);
    assert!(desk.text().contains("Запис із такою назвою вже є."));
    desk.press(&[KeyCode::Backspace; 6]);
    desk.typed("marsh jackal");
    desk.press(&[KeyCode::Enter]);
    desk.pick("", "українська назва");
    desk.typed("болотяний шакал");
    desk.press(&[KeyCode::Enter]);
    assert!(desk.text().contains("› болотяний шакал"), "{}", desk.text());
    let report = &desk.editor.source.as_ref().unwrap().report;
    assert_eq!(report.errors, [], "{}", desk.file("monsters.toml"));
    assert_eq!(
        desk.file("i18n/uk.toml"),
        "\"marsh jackal\" = \"болотяний шакал\"\n"
    );
    desk.pick("", "Прибрати цей запис");
    assert!(desk.text().contains("шакал"));
    assert_eq!(desk.file("monsters.toml"), "");
    assert_eq!(desk.file("i18n/uk.toml"), "");
    desk.control('z');
    assert!(desk.file("monsters.toml").contains("marsh jackal"));
    assert!(desk.file("i18n/uk.toml").contains("болотяний"));
}

#[test]
fn an_error_is_told_at_its_row_and_the_pack_is_not_played() {
    let mut desk = Desk::with_pack("error", Locale::Uk);
    let rare = |g: &fields::Group| g.name == "generation";
    let at = groups().iter().position(rare).unwrap();
    desk.editor.show(View::Group(at));
    let place = "room_another_object_one_in";
    let is = |r: &Row| matches!(&r.act, Act::Value(Place::Number(_, n, _), _) if n == place);
    let at = desk.editor.rows.iter().position(is).unwrap();
    desk.editor.screens.last_mut().unwrap().at = at;
    desk.typed("1");
    desk.press(&[KeyCode::Enter]);
    assert!(desk.text().contains("має бути від 2 до"), "{}", desk.text());
    assert!(desk.text().contains("помилок: 1, попереджень: 0"));
    desk.press(&[KeyCode::Esc]);
    desk.pick("", "Грати з цим");
    assert_eq!(desk.editor.chosen, None);
    assert!(desk.text().contains("› Перевірка"), "{}", desk.text());
}

/// A file that cannot be read as TOML is not written over.
#[test]
fn a_torn_file_stays_as_it_is() {
    let mut desk = Desk::with_pack("torn", Locale::Uk);
    desk.write("monsters.toml", "[[monster]\nname = \"newt\"\n");
    desk.reopen();
    desk.pick("", "Чудовиська");
    desk.typed("newt");
    desk.press(&[KeyCode::Enter]);
    desk.to("", "рівень");
    desk.typed("5");
    desk.press(&[KeyCode::Enter]);
    assert!(desk.text().contains("помилка TOML"), "{}", desk.text());
    assert!(desk.file("monsters.toml").starts_with("[[monster]\n"));
}

#[test]
fn a_ready_pack_is_copied_and_not_changed() {
    let mut desk = Desk::new("ready", Locale::Uk);
    desk.pick("", "Важка гра");
    desk.pick("", "Чудовиська");
    desk.press(&[KeyCode::Enter]);
    desk.to("", "рівень");
    desk.typed("7");
    assert!(desk.text().contains("Готовий набір не змінюється"));
    desk.press(&[KeyCode::Esc, KeyCode::Esc]);
    desk.pick("", "Зробити з нього свій");
    desk.press(&[KeyCode::Enter]);
    assert!(desk.text().starts_with("Набори правил › Важка гра"));
    let made = desk.dir.join("src/vazhka-hra");
    let mut files = nava_pack::read_pack_files_from_dir(&made).unwrap();
    let (_, mut of) = ready().find(|(id, _)| *id == "hard-mode").unwrap();
    for files in [&mut files, &mut of] {
        files.0.remove("pack.toml");
    }
    assert_eq!(files, of);
}

#[test]
fn only_her_pack_is_deleted_and_only_when_she_agrees() {
    let mut desk = Desk::with_pack("delete", Locale::Uk);
    desk.write("notes.txt", "mine");
    desk.press(&[KeyCode::Esc]);
    desk.to("", "Важка гра");
    desk.press(&[KeyCode::Delete]);
    assert!(desk.editor.asked.is_none());
    desk.to("My rules", "");
    desk.press(&[KeyCode::Delete, KeyCode::Char('n')]);
    assert!(desk.file("pack.toml").contains("My rules"));
    desk.press(&[KeyCode::Delete]);
    assert!(desk.text().contains("Видалити файли набору «My rules»?"));
    desk.press(&[KeyCode::Char('y')]);
    assert!(!desk.text().contains("My rules"), "{}", desk.text());
    assert_eq!(
        desk.file("notes.txt"),
        "mine",
        "what is not the pack's stays"
    );
}

/// Every value of the original is of the kind its field takes, so that it can be typed again.
#[test]
fn every_field_takes_what_the_original_has() {
    for table in Table::ALL {
        for field in fields(table) {
            let values = original(table)
                .1
                .values()
                .filter_map(|e| e.get(&field.name));
            for value in values {
                let fits = match &field.kind {
                    Kind::Flag => value.is_bool(),
                    Kind::Number(min, max) => value
                        .as_integer()
                        .is_some_and(|n| (min..=max).contains(&&n)),
                    Kind::Choice(all) => value.as_str().is_some_and(|v| all.contains(&v.into())),
                    Kind::Text => value.is_str(),
                    Kind::Toml => value.is_array() || value.is_table(),
                };
                assert!(fits, "{field:?} {value}");
            }
        }
    }
    let kinds = groups().iter().flat_map(|g| &g.numbers);
    for number in kinds {
        let fits = match (&number.kind, number.parts.is_empty()) {
            (Kind::Flag, true) => number.original.is_bool(),
            (Kind::Number(..), true) => number.original.is_integer(),
            (_, false) => number.original.is_table(),
            _ => false,
        };
        assert!(fits, "{number:?}");
    }
}

/// No line is wider than the terminal nor a frame longer, on every kind of screen.
#[test]
fn everything_fits_the_terminal() {
    for (locale, test) in [(Locale::En, "fit-en"), (Locale::Uk, "fit-uk")] {
        let mut desk = Desk::new(test, locale);
        let files: PackFiles = ready().find(|(id, _)| *id == "hard-mode").unwrap().1;
        desk.editor.source = Some(Source::new(None, files));
        let mut views = vec![View::Shelf, View::Pack, View::Check, View::Differences];
        views.extend((0..groups().len()).map(View::Group));
        views.extend(Table::ALL.map(View::Table));
        for table in Table::ALL {
            let names = original(table).0.iter().step_by(60);
            views.extend(names.map(|n| View::Entry(table, n.clone())));
        }
        for view in views {
            desk.editor.show(view.clone());
            for size in [(80, 24), (40, 12), (20, 6)] {
                for _ in 0..3 {
                    let lines = desk.editor.frame(size).text();
                    assert_eq!(lines.len(), size.1);
                    for line in lines {
                        assert!(line.chars().count() <= size.0, "{view:?} {line:?}");
                    }
                    desk.press(&[KeyCode::PageDown]);
                }
            }
        }
    }
}

/// The chosen row is always among those shown.
#[test]
fn the_chosen_row_is_seen() {
    let mut desk = Desk::with_pack("seen", Locale::Uk);
    desk.editor.show(View::Table(Table::Items));
    for code in [KeyCode::Down; 40].iter().chain(&[KeyCode::End]) {
        desk.press(&[*code]);
        let at = desk.editor.screens.last().unwrap().at;
        let label = desk.editor.rows[at].label.clone();
        assert!(desk.text().contains(&label), "{label}");
    }
}
