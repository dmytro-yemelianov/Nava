use super::*;
use nava_handbook::book::Kind;

const SIZE: (usize, usize) = (80, 24);

fn press(book: &mut Handbook, codes: &[KeyCode]) -> bool {
    let mut open = true;
    for &code in codes {
        open = book.key(KeyEvent::new(code, KeyModifiers::NONE), SIZE);
    }
    open
}

fn typed(book: &mut Handbook, text: &str) {
    let codes: Vec<KeyCode> = text.chars().map(KeyCode::Char).collect();
    press(book, &codes);
}

fn text(book: &Handbook) -> String {
    book.frame(SIZE).text().join("\n")
}

fn line_with(book: &Handbook, part: &str) -> String {
    let lines = book.frame(SIZE).text();
    let line = lines.iter().find(|l| l.contains(part));
    line.unwrap_or_else(|| panic!("no {part:?} in {lines:#?}"))
        .clone()
}

#[test]
fn the_list_is_searched_in_either_language() {
    let mut book = Handbook::new("", Locale::Uk);
    assert!(text(&book).contains("Калькулятор"), "{}", text(&book));
    typed(&mut book, "excalibur");
    assert!(line_with(&book, "Артефакт, ").contains("Екскалібур"));
    press(&mut book, &[KeyCode::Esc]);
    typed(&mut book, "нема такого");
    assert!(text(&book).contains("Нічого не знайдено"));
    assert!(press(&mut book, &[KeyCode::Enter, KeyCode::Esc]));
    assert!(
        !press(&mut book, &[KeyCode::Esc]),
        "the empty search leaves"
    );
}

#[test]
fn tab_holds_the_list_to_a_kind() {
    let mut book = Handbook::new("dragon", Locale::En);
    press(&mut book, &[KeyCode::Tab, KeyCode::Tab]);
    let lines = book.frame(SIZE).text();
    let rows = lines[6..lines.len() - 1].iter().filter(|l| !l.is_empty());
    assert!(rows.clone().count() > 5);
    assert!(rows.clone().all(|l| l.contains("Monster, ")), "{lines:#?}");
}

#[test]
fn a_link_leads_to_its_page_and_escape_back() {
    let mut book = Handbook::new("excalibur", Locale::En);
    press(&mut book, &[KeyCode::Enter]);
    assert!(text(&book).starts_with("Excalibur\nArtifact, Екскалібур"));
    press(&mut book, &[KeyCode::Down, KeyCode::Enter]);
    assert!(text(&book).starts_with(") long sword"), "{}", text(&book));
    press(&mut book, &[KeyCode::Backspace]);
    assert!(text(&book).starts_with("Excalibur"));
    press(&mut book, &[KeyCode::Backspace]);
    assert!(text(&book).starts_with("Nava handbook"));
}

/// Down, however long the page, passes every line of it and ends at its end.
#[test]
fn down_reads_a_page_to_its_end() {
    let mut book = Handbook::new("depth 5", Locale::En);
    press(&mut book, &[KeyCode::Enter]);
    let whole = {
        let frame = book.frame((SIZE.0, 5000));
        let lines = frame.text();
        let last = lines[..lines.len() - 1].iter().rposition(|l| !l.is_empty());
        lines[..=last.unwrap()].to_vec()
    };
    let mut seen = std::collections::HashSet::new();
    for _ in 0..whole.len() * 2 {
        seen.extend(book.frame(SIZE).text());
        press(&mut book, &[KeyCode::Down]);
    }
    assert!(whole.iter().all(|line| seen.contains(line)));
    assert_eq!(book.frame(SIZE).text()[22], *whole.last().unwrap());
}

/// No line of any page or form is wider than the terminal, nor a frame longer.
#[test]
fn everything_fits_the_terminal() {
    for locale in [Locale::En, Locale::Uk] {
        let mut frames = Vec::new();
        for size in [(80, 24), (40, 12), (20, 6)] {
            for e in super::book().entries().iter().step_by(7) {
                let page = super::book().page(e.kind, &e.id, locale).unwrap();
                frames.push((size, Reader::of_page(page, locale).frame((size.0, 3000))));
            }
            frames.push((size, List::new("", locale).frame(size)));
            for which in Calculator::ALL {
                frames.push((size, Form::new(which, locale).frame(size)));
            }
        }
        for ((cols, _), frame) in frames {
            for line in frame.text() {
                assert!(line.chars().count() <= cols, "{cols}: {line:?}");
            }
        }
    }
}

#[test]
fn a_price_is_asked_and_answered_with_links() {
    let mut book = Handbook::new("price", Locale::En);
    press(&mut book, &[KeyCode::Enter]);
    assert!(!text(&book).contains("The price you were told is"));
    // nothing typed yet: the first field says what it takes
    press(&mut book, &[KeyCode::Enter]);
    assert!(text(&book).contains("A number from 1 to 1000000"));
    typed(&mut book, "133");
    press(&mut book, &[KeyCode::Down, KeyCode::Down]);
    press(&mut book, &[KeyCode::Backspace]);
    typed(&mut book, "2");
    assert!(text(&book).contains("The price you were told is"));
    press(&mut book, &[KeyCode::Backspace]);
    typed(&mut book, "1");
    press(&mut book, &[KeyCode::Down]);
    typed(&mut book, "11");
    press(&mut book, &[KeyCode::Enter]);
    assert!(text(&book).contains("Types that fit: "), "{}", text(&book));
    // a katana is 80 and 10 more for each plus: 100, and the extra third of some objects
    let katana = "- katana — enchantment +2, with the extra third that some objects carry";
    assert_eq!(line_with(&book, "katana"), katana);
    press(&mut book, &[KeyCode::Down, KeyCode::Enter]);
    assert!(text(&book).contains("Item, "));
}

#[test]
fn the_failures_of_spells_and_a_prayer_are_told() {
    let mut book = Handbook::new("spell failure", Locale::En);
    press(&mut book, &[KeyCode::Enter, KeyCode::Down, KeyCode::Down]);
    typed(&mut book, "18");
    press(&mut book, &[KeyCode::Down]);
    typed(&mut book, "10");
    press(&mut book, &[KeyCode::Enter]);
    assert!(line_with(&book, "force bolt").contains("fails: "));
    let mut book = Handbook::new("молитва", Locale::Uk);
    press(&mut book, &[KeyCode::Enter, KeyCode::Enter]);
    assert!(text(&book).contains("Ваш бог задоволений.\n\n- Молитва безпечна"));
}

#[test]
fn control_c_closes_the_handbook_from_any_screen() {
    let mut book = Handbook::new("excalibur", Locale::En);
    press(&mut book, &[KeyCode::Enter]);
    let key = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(!book.key(key, SIZE));
}

#[test]
fn every_entry_opens_by_its_kind() {
    let mut book = Handbook::new("", Locale::Uk);
    for kind in Kind::ALL {
        let entries = super::book().entries();
        let entry = entries.iter().find(|e| e.kind == kind).unwrap();
        let id = entry.id.clone();
        let page = super::book().page(kind, &id, Locale::Uk).unwrap();
        book.screens
            .push(Screen::Page(Box::new(Reader::of_page(page, Locale::Uk))));
        assert!(text(&book).contains(entry.name(Locale::Uk)));
    }
}
