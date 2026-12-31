//! What a calculator asks, a line for each field.

use super::frame::{cut, piece, scrolled, wrapped, Frame, Line, Look};
use super::{Calculator, Go};
use crossterm::event::{KeyCode, KeyEvent};
use nava_i18n::{t, Locale, Messages};
use serde_json::Value as Json;

#[derive(Debug, Clone)]
pub(super) enum Value {
    /// As it is typed.
    Number(String),
    /// The options, their codes and words, and the one chosen.
    Choice(Vec<(String, String)>, usize),
    Flag(bool),
}

impl Value {
    pub fn json(&self) -> Json {
        match self {
            Value::Number(typed) => typed.parse::<i64>().map_or(Json::Null, Json::from),
            Value::Choice(options, at) => options[*at].0.clone().into(),
            Value::Flag(on) => (*on).into(),
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct Field {
    pub name: &'static str,
    pub label: String,
    pub hint: Option<String>,
    pub value: Value,
}

impl Field {
    pub fn hinted(self, hint: &str) -> Field {
        Field {
            hint: Some(hint.to_string()),
            ..self
        }
    }
}

pub(super) struct Form {
    which: Calculator,
    locale: Locale,
    fields: Vec<Field>,
    limits: Json,
    at: usize,
    /// Why there is no answer.
    wrong: Option<String>,
}

/// The longest number any field takes, with its sign.
const DIGITS: usize = 8;

impl Form {
    pub fn new(which: Calculator, locale: Locale) -> Form {
        Form {
            which,
            locale,
            fields: which.fields(locale),
            limits: which.limits(),
            at: 0,
            wrong: None,
        }
    }

    fn range(&self, name: &str) -> (i64, i64) {
        let of = |end: &str| self.limits[name][end].as_i64().expect("a limit");
        (of("min"), of("max"))
    }

    fn shown(&self, i: usize) -> bool {
        self.which.shows(self.fields[i].name, &self.fields)
    }

    fn step(&mut self, down: bool) {
        let shown = |i: &usize| self.shown(*i);
        let to = match down {
            true => (self.at + 1..self.fields.len()).find(shown),
            false => (0..self.at).rev().find(shown),
        };
        self.at = to.unwrap_or(self.at);
    }

    /// Left and right: the next option, or the other side of a flag.
    fn turn(&mut self, on: bool) {
        match &mut self.fields[self.at].value {
            Value::Choice(options, at) => {
                let by = if on { 1 } else { options.len() - 1 };
                *at = (*at + by) % options.len();
            }
            Value::Flag(set) => *set = !*set,
            Value::Number(_) => {}
        }
    }

    fn type_char(&mut self, c: char) {
        match &mut self.fields[self.at].value {
            Value::Number(typed) => {
                let sign = c == '-' && typed.is_empty();
                if (sign || c.is_ascii_digit()) && typed.len() < DIGITS {
                    typed.push(c);
                }
            }
            _ if c == ' ' => self.turn(true),
            _ => {}
        }
    }

    /// The first number that is missing or out of its range, and that range.
    fn unfit(&self) -> Option<(usize, (i64, i64))> {
        let numbers = self.fields.iter().enumerate();
        let mut numbers = numbers.filter(|(_, f)| matches!(f.value, Value::Number(_)));
        numbers.find_map(|(i, f)| {
            let (min, max) = self.range(f.name);
            let n = f.value.json().as_i64();
            let fits = n.is_some_and(|n| (min..=max).contains(&n));
            (!fits).then_some((i, (min, max)))
        })
    }

    fn answer(&mut self) -> Go {
        if let Some((i, (min, max))) = self.unfit() {
            self.at = i;
            self.wrong = Some(Messages::number_from_to(min, max, self.locale));
            return Go::Stay;
        }
        match self.which.answer(&self.fields, self.locale) {
            Ok(answer) => Go::Answer(Box::new(answer)),
            Err(_) => {
                self.wrong = Some(self.which.words(self.locale).get("error").to_string());
                Go::Stay
            }
        }
    }

    pub fn key(&mut self, key: KeyEvent) -> Go {
        self.wrong = None;
        match key.code {
            KeyCode::Up | KeyCode::BackTab => self.step(false),
            KeyCode::Down | KeyCode::Tab => self.step(true),
            KeyCode::Left => self.turn(false),
            KeyCode::Right => self.turn(true),
            KeyCode::Backspace => {
                if let Value::Number(typed) = &mut self.fields[self.at].value {
                    typed.pop();
                }
            }
            KeyCode::Char(c) => self.type_char(c),
            KeyCode::Enter => return self.answer(),
            KeyCode::Esc => return Go::Back,
            _ => {}
        }
        Go::Stay
    }

    fn value(&self, field: &Field) -> String {
        match &field.value {
            Value::Number(typed) => format!("[{typed:<DIGITS$}]"),
            Value::Choice(options, at) => format!("< {} >", options[*at].1),
            Value::Flag(true) => "[x]".into(),
            Value::Flag(false) => "[ ]".into(),
        }
    }

    /// The field's lines: the label in the left half, the value in the right one.
    fn field(&self, i: usize, cols: usize) -> Vec<Line> {
        let field = &self.fields[i];
        let half = cols / 2;
        let value = cut(&self.value(field), cols - half);
        let look = match i == self.at {
            true => Look::Chosen,
            false => Look::Link,
        };
        let mut lines = Vec::new();
        for (n, label) in wrapped(&field.label, half - 2).into_iter().enumerate() {
            let mut line = vec![piece(format!("{label:<half$}"), Look::Plain)];
            if n == 0 {
                line.push(piece(value.clone(), look));
            }
            lines.push(line);
        }
        if i == self.at {
            let wrong = self.wrong.iter().map(|w| (w, Look::Wrong));
            for (text, look) in wrong.chain(field.hint.iter().map(|h| (h, Look::Dim))) {
                let said = wrapped(text, cols - 4).into_iter();
                lines.extend(said.map(|l| vec![piece(format!("    {l}"), look)]));
            }
        }
        lines
    }

    pub fn frame(&self, (cols, rows): (usize, usize)) -> Frame {
        let words = self.which.words(self.locale);
        let mut head: Vec<Line> = vec![vec![piece(cut(words.get("title"), cols), Look::Title)]];
        let intro = wrapped(words.get("intro"), cols).into_iter();
        head.extend(intro.map(|l| vec![piece(l, Look::Dim)]));
        head.push(Line::new());
        let mut body = Vec::new();
        let mut last = 0;
        for i in (0..self.fields.len()).filter(|i| self.shown(*i)) {
            body.extend(self.field(i, cols));
            if i == self.at {
                last = body.len() - 1;
            }
        }
        let room = rows.saturating_sub(head.len() + 1).max(1);
        let top = scrolled(0, last, room, body.len());
        let body = body.into_iter().skip(top).take(room).collect();
        let keys = t("tui.book_form_keys", self.locale).to_string();
        Frame::new(head, body, keys, (cols, rows))
    }
}
