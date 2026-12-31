//! What she wrote is not lost, and what is built is what she wrote.

use super::fields::{fields, original, Kind, Table};
use super::source::Place;
use super::tests::Desk;
use super::*;
use crossterm::event::KeyCode;
use toml::Value;

fn of_monster(name: &str, key: &str) -> Place {
    Place::Entry(Table::Monsters, name.into(), key.into())
}

impl Desk {
    fn source(&mut self) -> &mut Source {
        self.editor.source.as_mut().unwrap()
    }

    fn set(&mut self, place: &Place, value: Value) {
        self.source().set(place, Some(value)).unwrap();
    }

    fn built(&mut self) -> (std::sync::Arc<Ruleset>, PathBuf) {
        let shelf = Shelf::at(self.dir.clone());
        let path = shelf.build(self.source()).unwrap();
        (nava_pack::load_path(&path).unwrap().0, path)
    }
}

#[test]
fn a_deleted_pack_is_not_written_back_in_part() {
    let mut desk = Desk::with_pack("gone", Locale::En);
    desk.set(&of_monster("newt", "level"), Value::Integer(3));
    desk.press(&[KeyCode::Esc]);
    desk.to("My rules", "");
    desk.press(&[KeyCode::Delete, KeyCode::Char('y')]);
    desk.control('z');
    assert!(!desk.dir.join("src/my-rules").exists());
    assert!(!desk.text().contains("undone"));
}

#[test]
fn what_another_program_wrote_stays() {
    let mut desk = Desk::with_pack("other", Locale::En);
    let jackal = of_monster("jackal", "level");
    desk.set(&jackal, Value::Integer(3));
    let hers = desk.file("monsters.toml") + "\n[[monster]]\nname = \"kitten\"\nlevel = 2\n";
    desk.write("monsters.toml", &hers);
    desk.set(&jackal, Value::Integer(4));
    let both = desk.file("monsters.toml");
    assert_eq!(both, hers.replace("level = 3", "level = 4"));
    // what was undone would be her text too
    let more = both + "# more\n";
    desk.write("monsters.toml", &more);
    assert_eq!(desk.source().undo(), Ok(false));
    assert_eq!(desk.file("monsters.toml"), more);
}

/// The hash names the rules, and a name in Ukrainian is not one.
#[test]
fn a_changed_ukrainian_name_is_built() {
    let mut desk = Desk::with_pack("named", Locale::Uk);
    desk.source()
        .add(Table::Monsters, "moon jackal", "jackal")
        .unwrap();
    let name = Place::Name("moon jackal".into());
    desk.set(&name, Value::String("перший".into()));
    let (_, first) = desk.built();
    desk.set(&name, Value::String("другий".into()));
    let (rules, second) = desk.built();
    assert_eq!(first, second);
    let said = format!("{:?}", rules.i18n);
    assert!(
        said.contains("другий") && !said.contains("перший"),
        "{said}"
    );
}

/// The flags, the races and the resistances of a monster are in two fields each.
#[test]
fn a_monster_is_whole_after_every_change_of_its_twins() {
    let mut desk = Desk::with_pack("twins", Locale::En);
    let all = fields(Table::Monsters);
    let words = |words: &str| format!("v = {words}").parse::<toml::Table>().unwrap()["v"].clone();
    for like in [
        "jackal",
        "ghost",
        "Woodland-elf",
        "shopkeeper",
        "red dragon",
    ] {
        let name = format!("odd {like}");
        desk.source().add(Table::Monsters, &name, like).unwrap();
        let mut check = |key: &str, value: Value| {
            desk.set(&of_monster(&name, key), value);
            let source = desk.source();
            assert_eq!(source.report.errors, [], "{name} {key}");
        };
        for field in all.iter().filter(|f| f.name != "remove" && f.name != "new") {
            let now = original(Table::Monsters).1[like].get(&field.name);
            match &field.kind {
                Kind::Flag => {
                    let on = now == Some(&Value::Boolean(true));
                    check(&field.name, Value::Boolean(!on));
                    check(&field.name, Value::Boolean(on));
                    check(&field.name, Value::Boolean(!on));
                }
                Kind::Choice(all) if field.name == "m2_race" => {
                    for race in all {
                        check("m2_race", Value::String(race.clone()));
                    }
                }
                _ => {}
            }
        }
        check("flags", words("[\"mindless\", \"dwarf\", \"see_invis\"]"));
        check("resists", words("[\"fire\", \"acid\"]"));
        check("intrinsics", words("{ cold_resistance = true }"));
        check("gen_flags", words("[\"uniq\"]"));
    }
}

#[test]
fn a_monster_is_made_like_one_the_pack_changed() {
    let mut desk = Desk::with_pack("like", Locale::En);
    desk.set(&of_monster("jackal", "mindless"), Value::Boolean(true));
    let table = Table::Monsters;
    desk.source().add(table, "moon jackal", "jackal").unwrap();
    assert_eq!(desk.source().report.errors, []);
    let (rules, _) = desk.built();
    let made = rules.monsters.iter().find(|m| m.name == "moon jackal");
    assert!(made.unwrap().mindless);
}

#[test]
fn a_ghost_keeps_its_glyph() {
    let mut desk = Desk::with_pack("glyph", Locale::En);
    let table = Table::Monsters;
    desk.source().add(table, "pale ghost", "ghost").unwrap();
    desk.editor.show(View::Entry(table, "pale ghost".into()));
    desk.to("glyph", "");
    desk.press(&[KeyCode::Enter, KeyCode::Enter]);
    let glyph = desk.source().own(&of_monster("pale ghost", "glyph"));
    assert_eq!(glyph, Some(Value::String(" ".into())));
}

#[test]
fn comments_stay_whatever_is_changed() {
    let mut desk = Desk::with_pack("comments", Locale::En);
    let numbers = "# my rules\n\n# for comfort\n[comfort]\n# I like it\nexplore = true\n\n\
                   [durations.blindness]\n# mine\nbase = 100\n";
    desk.write("mechanics.toml", numbers);
    let explore = Place::Number("comfort".into(), "explore".into(), None);
    desk.set(&explore, Value::Boolean(false));
    assert_eq!(
        desk.file("mechanics.toml"),
        numbers.replace("true", "false")
    );
    desk.set(&explore, Value::Boolean(true));
    assert_eq!(desk.file("mechanics.toml"), numbers);
    let base = Some("base".to_string());
    let base = Place::Number("durations".into(), "blindness".into(), base);
    desk.set(&base, Value::Integer(90));
    let written = desk.file("mechanics.toml");
    assert!(written.contains("[durations.blindness]\n# mine\nbase = 90\n"));

    let list = "monster = [ # first\n  { name = \"newt\", level = 1 }, # small\n  \
                { name = \"jackal\", level = 2 },\n]\n";
    desk.write("monsters.toml", list);
    desk.set(&of_monster("jackal", "level"), Value::Integer(5));
    let written = desk.file("monsters.toml");
    assert_eq!(written, list.replace("level = 2", "level = 5"));
}

/// The title's line is one, and a mistake of TOML is told in several.
#[test]
fn no_line_feed_is_drawn() {
    let mut desk = Desk::with_pack("lines", Locale::Uk);
    let place = Place::Manifest("description");
    desk.set(&place, Value::String("one\ntwo".into()));
    desk.editor.refresh();
    desk.to("", "опис");
    desk.press(&[KeyCode::Enter]);
    let frame = desk.editor.frame((80, 24));
    assert!(frame.text().iter().all(|l| !l.contains('\n')));
    desk.press(&[KeyCode::Esc]);
    desk.write("monsters.toml", "[[monster]\nname = \"newt\"\n");
    desk.pick("", "Чудовиська");
    desk.press(&[KeyCode::Enter]);
    desk.to("", "рівень");
    desk.typed("5");
    desk.press(&[KeyCode::Enter]);
    let lines = desk.editor.frame((80, 24)).text();
    assert!(lines[1].starts_with("помилка TOML, рядок 1"), "{lines:#?}");
    assert!(lines.iter().all(|l| !l.contains('\n')));
}

#[test]
fn every_version_has_a_next() {
    let mut desk = Desk::with_pack("version", Locale::En);
    let last = Value::String("4294967295".into());
    desk.set(&Place::Manifest("version"), last);
    desk.built();
    desk.set(&of_monster("newt", "level"), Value::Integer(3));
    assert!(desk.built().1.ends_with("my-rules-4294967295.1.nhpack"));
}
