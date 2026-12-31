//! What the keys do in the editor.

use super::fields::{original, Kind, Table};
use super::ready::ready;
use super::rows::{written, Act, View};
use super::source::{Place, Source};
use super::typing::{Into, Said, Typed};
use super::{Chosen, Editor, Shelf};
use crate::keys::map_ukrainian_key;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use nava_i18n::{Messages, PackLine};
use nava_pack::PackFiles;
use std::path::Path;
use toml::Value;

impl Editor {
    /// False once the editor is closed.
    pub(super) fn key(&mut self, key: KeyEvent, size: (usize, usize)) -> bool {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        self.said = None;
        if control && matches!(key.code, KeyCode::Char('c' | 'd')) {
            return false;
        }
        if let Some((dir, _)) = self.asked.take() {
            if matches!(key.code, KeyCode::Char(c) if map_ukrainian_key(c) == 'y') {
                self.delete(&dir);
            }
            return true;
        }
        if let Some(typed) = &mut self.typed {
            match typed.key(key) {
                Said::More => {}
                Said::Left => self.typed = None,
                Said::Kept(text) => self.keep(text),
            }
            return true;
        }
        match key.code {
            KeyCode::Char(c) if control => self.control(map_ukrainian_key(c)),
            KeyCode::Esc => self.escape(),
            KeyCode::Enter => self.enter(),
            _ if self.moves(key.code, size) => {}
            KeyCode::Left => self.turn(false),
            KeyCode::Right => self.turn(true),
            KeyCode::Delete => self.reset(),
            KeyCode::Backspace => self.erase(),
            KeyCode::Char(c) => self.typed_char(c),
            _ => {}
        }
        !self.screens.is_empty() && self.chosen.is_none()
    }

    fn view(&self) -> View {
        self.screens.last().expect("a screen").view.clone()
    }

    fn act(&self) -> Act {
        let at = self.screens.last().expect("a screen").at;
        self.rows.get(at).map_or(Act::None, |r| r.act.clone())
    }

    /// Up, down and the pages; false for another key.
    fn moves(&mut self, code: KeyCode, size: (usize, usize)) -> bool {
        let page = Self::room(size).saturating_sub(1).max(1);
        let (down, by) = match code {
            KeyCode::Up | KeyCode::BackTab => (false, 1),
            KeyCode::Down | KeyCode::Tab => (true, 1),
            KeyCode::PageUp => (false, page),
            KeyCode::PageDown => (true, page),
            KeyCode::Home => (false, usize::MAX),
            KeyCode::End => (true, usize::MAX),
            _ => return false,
        };
        if self.view().is_text() {
            let most = self.body(size.0).0.len().saturating_sub(Self::room(size));
            let shown = self.screens.last_mut().expect("a screen");
            shown.at = match down {
                true => shown.at.saturating_add(by).min(most),
                false => shown.at.saturating_sub(by),
            };
        } else {
            (0..by.min(self.rows.len())).for_each(|_| self.step(down));
        }
        true
    }

    fn control(&mut self, c: char) {
        match (c, self.view(), self.act()) {
            ('z', ..) => self.undo(),
            ('n', View::Table(table), Act::Open(View::Entry(_, like)))
                if table != Table::Roles && self.can_change() =>
            {
                self.typed = Some(Typed::new(Into::Entry(table, like), ""));
            }
            _ => {}
        }
    }

    fn undo(&mut self) {
        match self.source.as_mut().map(Source::undo) {
            None => return,
            Some(Ok(true)) => self.say(PackLine::Undone),
            Some(Ok(false)) => self.say(PackLine::NothingToUndo),
            Some(Err(why)) => self.refuse(why),
        }
        // the entry shown may be gone with it
        if let (View::Entry(table, name), Some(source)) = (self.view(), &self.source) {
            let there = original(table).1.contains_key(&name);
            if !there && !source.names(table).contains(&name) {
                self.back();
                return;
            }
        }
        self.refresh();
    }

    /// Whether the open pack is hers; says why not.
    fn can_change(&mut self) -> bool {
        let hers = self.source.as_ref().is_some_and(|s| s.dir.is_some());
        if !hers {
            self.say(PackLine::IsReady);
        }
        hers
    }

    fn escape(&mut self) {
        let shown = self.screens.last_mut().expect("a screen");
        if shown.query.is_empty() {
            self.back();
        } else {
            shown.query.clear();
            shown.at = 0;
            self.refresh();
        }
    }

    fn enter(&mut self) {
        match self.act() {
            Act::None => {}
            Act::PlayOriginal => self.chosen = Some(Chosen::Original),
            Act::PlayBuilt(path) => self.chosen = Some(Chosen::Pack(path)),
            Act::Play => self.play(),
            Act::New => self.typed = Some(Typed::new(Into::Pack(None), "")),
            Act::Copy => {
                let files = self.copied();
                let name = self.pack_name();
                self.typed = Some(Typed::new(Into::Pack(files), &name));
            }
            Act::Own(dir) => {
                let read = self.shelf.as_ref().map(|s| s.read(dir));
                match read {
                    Some(Ok(source)) => self.open_pack(source),
                    Some(Err(why)) => self.refuse(why),
                    None => {}
                }
            }
            Act::Ready(id) => {
                if let Some((_, files)) = ready().find(|(known, _)| *known == id) {
                    self.open_pack(Source::new(None, files));
                }
            }
            Act::Open(view) => self.show(view),
            Act::Value(place, kind) => self.change(place, kind),
            Act::TakeBack(table, name) => self.take_back(table, &name),
        }
    }

    /// The files of the open pack for one of her own, a ready pack's said in her language.
    fn copied(&self) -> Option<PackFiles> {
        let open = self.source.as_ref()?;
        let mut copy = Source::new(None, open.files.clone());
        if let Some((_, about)) = open.ready_words(self.locale) {
            let about = Value::String(about.into());
            copy.set(&Place::Manifest("description"), Some(about))
                .ok()?;
        }
        Some(copy.files)
    }

    fn open_pack(&mut self, source: Source) {
        self.source = Some(source);
        self.show(View::Pack);
    }

    /// Builds the pack for a game; one with errors shows them instead.
    fn play(&mut self) {
        let Some(source) = &mut self.source else {
            return;
        };
        if let Err(why) = source.reload() {
            return self.refuse(why);
        }
        if !source.report.errors.is_empty() {
            return self.show(View::Check);
        }
        let Some(shelf) = &self.shelf else {
            return self.say(PackLine::NoFolder);
        };
        match shelf.build(source) {
            Ok(path) => self.chosen = Some(Chosen::Pack(path)),
            Err(why) => self.refuse(why),
        }
    }

    fn effective(&self, place: &Place) -> Option<Value> {
        let own = self.source.as_ref().and_then(|s| s.own(place));
        own.or_else(|| Source::original(place))
    }

    /// Enter on a value: a flag turns, a choice goes on, anything else is typed.
    fn change(&mut self, place: Place, kind: Kind) {
        if matches!(kind, Kind::Flag | Kind::Choice(_)) {
            return self.turn(true);
        }
        if self.can_change() {
            let text = self.effective(&place).as_ref().map(written);
            let into = Into::Value(place, kind);
            self.typed = Some(Typed::new(into, &text.unwrap_or_default()));
        }
    }

    fn set(&mut self, place: &Place, value: Option<Value>) {
        if let Some(source) = &mut self.source {
            let done = source.set(place, value);
            self.done(done);
        }
    }

    /// The next choice, or the one before; the other side of a flag.
    fn turn(&mut self, on: bool) {
        let Act::Value(place, kind) = self.act() else {
            return;
        };
        let now = self.effective(&place);
        let next = match kind {
            Kind::Flag => Value::Boolean(now != Some(Value::Boolean(true))),
            Kind::Choice(all) if !all.is_empty() => {
                let is = |c: &String| now.as_ref().and_then(Value::as_str) == Some(c);
                let next = match (all.iter().position(is), on) {
                    (Some(at), true) => (at + 1) % all.len(),
                    (Some(at), false) => (at + all.len() - 1) % all.len(),
                    (None, _) => 0,
                };
                Value::String(all[next].clone())
            }
            _ => return,
        };
        if self.can_change() {
            self.set(&place, Some(next));
        }
    }

    /// Delete: a value or an entry as in the original, or a pack of hers away.
    fn reset(&mut self) {
        match self.act() {
            Act::Own(dir) => {
                let question = Messages::pack_delete(&Shelf::name(&dir), self.locale);
                self.asked = Some((dir, question));
            }
            Act::Value(Place::Manifest("name" | "version"), _) => {}
            Act::Value(place, _) if self.can_change() => self.set(&place, None),
            Act::Open(View::Entry(table, name)) if self.can_change() => {
                self.take_back(table, &name);
            }
            _ => {}
        }
    }

    fn take_back(&mut self, table: Table, name: &str) {
        if !self.can_change() {
            return;
        }
        let Some(source) = &mut self.source else {
            return;
        };
        let gone = source.is_new(table, name);
        let done = source.drop_entry(table, name);
        if gone && done.is_ok() && matches!(self.view(), View::Entry(..)) {
            self.back();
        } else {
            self.done(done);
        }
    }

    fn delete(&mut self, dir: &Path) {
        let done = self.shelf.as_ref().map_or(Ok(()), |s| s.delete(dir));
        self.done(done.map_err(|e| e.to_string()));
    }

    /// Backspace: a letter of the search, else as Delete.
    fn erase(&mut self) {
        let shown = self.screens.last_mut().expect("a screen");
        match shown.view {
            View::Table(_) => {
                if shown.query.pop().is_some() {
                    shown.at = 0;
                    self.refresh();
                }
            }
            _ => self.reset(),
        }
    }

    /// A letter searches among the entries, and starts a new value on a row that is typed.
    fn typed_char(&mut self, c: char) {
        if let View::Table(_) = self.view() {
            let shown = self.screens.last_mut().expect("a screen");
            shown.query.push(c);
            shown.at = 0;
            return self.refresh();
        }
        match self.act() {
            Act::Value(_, Kind::Flag | Kind::Choice(_)) if c == ' ' => self.turn(true),
            Act::Value(place, kind @ Kind::Number(..)) if c == '-' || c.is_ascii_digit() => {
                if self.can_change() {
                    let into = Into::Value(place, kind);
                    self.typed = Some(Typed::new(into, &c.to_string()));
                }
            }
            _ => {}
        }
    }

    /// Enter after a line was typed. A line that will not do stays, with what is wrong.
    fn keep(&mut self, text: String) {
        let into = self.typed.as_ref().expect("a line").into.clone();
        // the glyph of a ghost is a space
        let glyph = matches!(&into, Into::Value(Place::Entry(_, _, key), _) if key == "glyph");
        let text = match glyph {
            true => text,
            false => text.trim().to_string(),
        };
        let kept = match into {
            Into::Pack(files) => self.create(&text, files.as_ref()),
            Into::Entry(table, like) => self.add(table, &text, &like),
            Into::Value(place, kind) => self.value(&place, &kind, &text),
        };
        match kept {
            Ok(()) => self.typed = None,
            Err(why) => self.refuse(why),
        }
    }

    fn create(&mut self, name: &str, files: Option<&PackFiles>) -> Result<(), String> {
        let line = |l: PackLine| l.text(self.locale).to_string();
        if name.is_empty() {
            return Err(line(PackLine::NameNeeded));
        }
        let shelf = self.shelf.as_ref().ok_or(line(PackLine::NoFolder))?;
        let source = shelf.create(name, files)?;
        // a ready pack she copied is left behind
        self.screens.truncate(1);
        self.open_pack(source);
        Ok(())
    }

    fn add(&mut self, table: Table, name: &str, like: &str) -> Result<(), String> {
        let line = |l: PackLine| Err(l.text(self.locale).to_string());
        let Some(source) = &mut self.source else {
            return Ok(());
        };
        let taken =
            original(table).1.contains_key(name) || source.names(table).contains(&name.into());
        match () {
            () if name.is_empty() => return line(PackLine::NameNeeded),
            () if !name.is_ascii() => return line(PackLine::NameEnglish),
            () if taken => return line(PackLine::NameTaken),
            () => source.add(table, name, like)?,
        }
        self.show(View::Entry(table, name.into()));
        Ok(())
    }

    fn value(&mut self, place: &Place, kind: &Kind, text: &str) -> Result<(), String> {
        let value = match (kind, text) {
            (_, "") => match place {
                Place::Manifest("name") => {
                    return Err(PackLine::NameNeeded.text(self.locale).into());
                }
                Place::Manifest("version") => return Ok(()),
                _ => None,
            },
            (Kind::Number(min, max), _) => {
                let n = text
                    .parse::<i64>()
                    .ok()
                    .filter(|n| (min..=max).contains(&n));
                let wrong = || Messages::number_from_to(*min, *max, self.locale);
                Some(Value::Integer(n.ok_or_else(wrong)?))
            }
            (Kind::Toml, _) => {
                let read = format!("v = {text}").parse::<toml::Table>();
                let read = read.map_err(|e| super::messages::said(e.message(), self.locale))?;
                read.get("v").cloned()
            }
            _ => Some(Value::String(text.into())),
        };
        let Some(source) = &mut self.source else {
            return Ok(());
        };
        let done = source.set(place, value);
        self.typed = None;
        self.done(done);
        Ok(())
    }
}
