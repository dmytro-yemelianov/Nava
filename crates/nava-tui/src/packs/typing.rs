//! A line being typed, with a cursor that moves in it.

use super::fields::{Kind, Table};
use super::source::Place;
use crate::frame::{piece, Line, Look};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use nava_pack::PackFiles;

/// What the line is for.
#[derive(Clone, PartialEq)]
pub(super) enum Into {
    Value(Place, Kind),
    /// The name of a new pack, with the files of another.
    Pack(Option<PackFiles>),
    /// The name of a new entry, and the one it is made like.
    Entry(Table, String),
}

pub(super) struct Typed {
    pub into: Into,
    text: Vec<char>,
    at: usize,
}

pub(super) enum Said {
    More,
    Kept(String),
    Left,
}

impl Typed {
    pub fn new(into: Into, text: &str) -> Typed {
        let text: Vec<char> = text.chars().collect();
        let at = text.len();
        Typed { into, text, at }
    }

    fn takes(&self, c: char) -> bool {
        match &self.into {
            Into::Value(_, Kind::Number(..)) => {
                c.is_ascii_digit() || (c == '-' && self.at == 0 && !self.text.contains(&'-'))
            }
            Into::Value(Place::Manifest("version"), _) => {
                c.is_ascii_alphanumeric() || matches!(c, '.' | '-')
            }
            _ => !c.is_control(),
        }
    }

    pub fn key(&mut self, key: KeyEvent) -> Said {
        let plain = !key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Enter => return Said::Kept(self.text.iter().collect()),
            KeyCode::Esc => return Said::Left,
            KeyCode::Left => self.at = self.at.saturating_sub(1),
            KeyCode::Right => self.at = (self.at + 1).min(self.text.len()),
            KeyCode::Home => self.at = 0,
            KeyCode::End => self.at = self.text.len(),
            KeyCode::Backspace if self.at > 0 => {
                self.at -= 1;
                self.text.remove(self.at);
            }
            KeyCode::Delete if self.at < self.text.len() => {
                self.text.remove(self.at);
            }
            KeyCode::Char(c) if plain && self.takes(c) => {
                self.text.insert(self.at, c);
                self.at += 1;
            }
            _ => {}
        }
        Said::More
    }

    /// The part of the line around the cursor that fits `cols`, the cursor reversed.
    pub fn line(&self, cols: usize) -> Line {
        let cols = cols.max(4);
        let from = (self.at + 1).saturating_sub(cols);
        let part = |from: usize, to: usize| -> String {
            let text = self.text.iter().skip(from);
            let text = text.take(to.saturating_sub(from));
            // a text of several lines is typed on one
            text.map(|c| if c.is_control() { ' ' } else { *c })
                .collect()
        };
        let under = self.text.get(self.at).copied();
        let under = under.filter(|c| !c.is_control()).unwrap_or(' ');
        vec![
            piece(part(from, self.at), Look::Link),
            piece(under, Look::Chosen),
            piece(part(self.at + 1, from + cols), Look::Link),
        ]
    }
}
