//! The state of the window: what came from the game, which moment is shown, and the keys.

use std::collections::VecDeque;

use nava_agent::Screen;
use nava_types::Locale;
use nava_view::{Assets, View};

use crate::board::{draw, moment_at, Layout, Shown};
use crate::feed::Told;
use crate::paint::Paint;
use crate::playback::Playback;
use crate::words::{words, Words};

/// What a key or the mouse asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wish {
    Toggle,
    Step(isize),
    First,
    Live,
    Reason { back: bool },
    Speed { up: bool },
    Turn(i32),
}

pub struct Show {
    pub playback: Playback,
    view: View,
    /// The moment that the view and the map stand at.
    shown: Option<usize>,
    map: Option<Screen>,
    /// The language asked for, else the game's.
    asked: Option<Locale>,
    locale: Locale,
    fault: Option<String>,
    /// What came of the next games while this one is not seen to its end.
    waiting: VecDeque<Told>,
}

impl Show {
    pub fn new(assets: Assets, asked: Option<Locale>) -> Self {
        Self {
            playback: Playback::new(true),
            view: View::new(assets),
            shown: None,
            map: None,
            asked,
            locale: asked.unwrap_or_default(),
            fault: None,
            waiting: VecDeque::new(),
        }
    }

    pub fn words(&self) -> &'static Words {
        words(self.locale)
    }

    pub fn hear(&mut self, told: Told) {
        let next = matches!(told, Told::Begin { .. }) && !self.playback.frames.is_empty();
        if next || !self.waiting.is_empty() {
            self.waiting.push_back(told);
        } else {
            self.take(told);
        }
    }

    /// Goes over to the next game that waits.
    fn next_game(&mut self) {
        if let Some(begin) = self.waiting.pop_front() {
            self.take(begin);
        }
        while let Some(told) = self.waiting.pop_front() {
            if matches!(told, Told::Begin { .. }) {
                self.waiting.push_front(told);
                return;
            }
            self.take(told);
        }
    }

    fn take(&mut self, told: Told) {
        match told {
            Told::Begin { locale, live } => {
                self.playback = Playback::new(live);
                self.view.reset();
                self.shown = None;
                self.fault = None;
                self.locale = self.asked.unwrap_or(locale);
            }
            Told::Frame(frame) => self.playback.push(*frame),
            Told::Caught => self.playback.caught_up(),
            Told::Failed(why) => self.fault = Some(why),
        }
    }

    pub fn wish(&mut self, wish: Wish) {
        match wish {
            Wish::Toggle => self.playback.toggle(),
            Wish::Step(by) => self.playback.step(by),
            Wish::First => self.playback.seek(0),
            Wish::Live => {
                while !self.waiting.is_empty() {
                    self.next_game();
                }
                self.playback.go_live();
            }
            Wish::Reason { back } => self.playback.seek_reason(back),
            Wish::Speed { up } => self.playback.faster(up),
            Wish::Turn(eighths) => self.view.turn(eighths),
        }
    }

    /// A click at a pixel of `paint`.
    pub fn click(&mut self, paint: &Paint, x: f64, y: f64) {
        let line = Layout::of(paint.size()).line;
        let (x, y) = paint.unit_at(x, y);
        if line.has(x, y) {
            let to = moment_at(line, x, self.playback.last());
            self.playback.seek(to);
        }
    }

    /// Time goes on by `ms`.
    pub fn tick(&mut self, ms: u32) {
        self.playback.tick(ms);
        // the time went by before the moment that is taken now
        self.view.tick(ms);
        if !self.waiting.is_empty() && self.playback.done_in() == Some(0) {
            self.next_game();
        }
        self.stand();
    }

    /// The ms until another moment or the next game is to be shown.
    pub fn next_in(&self) -> Option<u32> {
        let game = || self.playback.done_in().filter(|_| !self.waiting.is_empty());
        self.playback.next_in().or_else(game)
    }

    /// Whether the picture moves.
    pub fn moving(&self) -> bool {
        self.view.busy()
    }

    /// Takes the view and the map to the moment that is to be shown.
    fn stand(&mut self) {
        let at = self.playback.at();
        if self.shown == Some(at) {
            return;
        }
        let Some((map, scene)) = self.playback.now().and_then(|f| f.open()) else {
            return;
        };
        let next = self.shown.is_some_and(|before| before + 1 == at);
        if !next {
            let facing = self.view.facing();
            self.view.reset();
            self.view.set_facing(facing);
        }
        if let Err(why) = self.view.take(scene) {
            self.fault = Some(why.join("; "));
        }
        if !next {
            self.view.skip_effects();
        }
        self.map = Some(map);
        self.shown = Some(at);
    }

    pub fn draw(&self, paint: &mut Paint) {
        let shown = Shown {
            playback: &self.playback,
            view: &self.view,
            map: self.map.as_ref(),
            words: self.words(),
            fault: self.fault.as_deref(),
        };
        draw(paint, &shown);
    }
}
