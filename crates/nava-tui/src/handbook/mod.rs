//! The handbook in the terminal: a list to search, the pages of its entries and the three
//! calculators. The pages are `nava_handbook::book`'s; here are keys and drawing. Every
//! screen is made as a [`Frame`] apart from the terminal, so the tests read it as text.

mod answers;
mod calc;
mod form;

mod list;
mod reader;

use crate::frame::{self, Frame};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use form::Form;
use list::List;
use nava_handbook::book::{Book, Target};
use nava_i18n::Locale;
use reader::Reader;
use std::io::{self, Stdout, Write};
use std::sync::OnceLock;

pub(crate) use calc::Calculator;

/// The book, read when it is first opened.
fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(Book::new)
}

/// What a key asks for beside a change of its own screen.
enum Go {
    Stay,
    Back,
    Page(Target),
    Calculator(Calculator),
    Answer(Box<Reader>),
}

enum Screen {
    List(List),
    Page(Box<Reader>),
    Form(Form),
}

impl Screen {
    fn key(&mut self, key: KeyEvent, size: (usize, usize)) -> Go {
        match self {
            Screen::List(list) => list.key(key, size),
            Screen::Page(page) => page.key(key, size),
            Screen::Form(form) => form.key(key),
        }
    }

    fn frame(&self, size: (usize, usize)) -> Frame {
        match self {
            Screen::List(list) => list.frame(size),
            Screen::Page(page) => page.frame(size),
            Screen::Form(form) => form.frame(size),
        }
    }
}

/// The screens opened one from another; the last one is shown.
struct Handbook {
    locale: Locale,
    screens: Vec<Screen>,
}

impl Handbook {
    fn new(query: &str, locale: Locale) -> Handbook {
        Handbook {
            locale,
            screens: vec![Screen::List(List::new(query, locale))],
        }
    }

    fn frame(&self, size: (usize, usize)) -> Frame {
        let shown = self.screens.last().expect("a screen");
        shown.frame(size)
    }

    /// False once the handbook is closed.
    fn key(&mut self, key: KeyEvent, size: (usize, usize)) -> bool {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        if control && matches!(key.code, KeyCode::Char('c' | 'd')) {
            return false;
        }
        let shown = self.screens.last_mut().expect("a screen");
        match shown.key(key, size) {
            Go::Stay => {}
            Go::Back => {
                self.screens.pop();
            }
            Go::Page(to) => {
                let page = book().page(to.kind, &to.id, self.locale);
                let page = page.map(|p| Screen::Page(Box::new(Reader::of_page(p, self.locale))));
                self.screens.extend(page);
            }
            Go::Calculator(which) => self
                .screens
                .push(Screen::Form(Form::new(which, self.locale))),
            Go::Answer(answer) => self.screens.push(Screen::Page(answer)),
        }
        !self.screens.is_empty()
    }
}

/// Shows the handbook, `query` typed in its search, until it is closed.
pub(crate) fn open(stdout: &mut Stdout, query: &str, locale: Locale) -> io::Result<()> {
    let mut handbook = Handbook::new(query, locale);
    loop {
        let (cols, rows) = crate::render::terminal_size();
        let size = frame::room((cols, rows));
        handbook.frame(size).draw(stdout, cols)?;
        stdout.flush()?;
        let Event::Key(key) = crate::input::read_event()? else {
            continue;
        };
        if key.kind == KeyEventKind::Press && !handbook.key(key, size) {
            return frame::clear(stdout);
        }
    }
}

#[cfg(test)]
mod tests;
