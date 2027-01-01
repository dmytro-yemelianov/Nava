//! Which moment of the game is shown, and when the next one comes.

use crate::frame::Frame;

/// The speeds, in hundredths.
const SPEEDS: [u32; 6] = [25, 50, 100, 200, 400, 800];
const PLAIN: usize = 2;
/// How long a moment stays, in ms: one without a reason, and the least and the most of one
/// with it.
const STEP: u32 = 450;
const TOLD: (u32, u32) = (1500, 9000);
/// ms to read a letter.
const LETTER: u32 = 45;
/// How long the end of a game stays at least before the next game.
const END: u32 = 4000;
/// The moments a live game may run ahead before the window leaps to it.
const LAG: usize = 25;

pub struct Playback {
    pub frames: Vec<Frame>,
    at: usize,
    playing: bool,
    /// The window goes with the game as it is played.
    live: bool,
    /// All that was written at first has come.
    caught: bool,
    speed: usize,
    /// ms this moment has been shown.
    shown: u32,
}

impl Playback {
    /// `live` begins at the newest moment, else at the first.
    pub fn new(live: bool) -> Self {
        Self {
            frames: Vec::new(),
            at: 0,
            playing: true,
            live,
            caught: false,
            speed: PLAIN,
            shown: 0,
        }
    }

    pub fn push(&mut self, frame: Frame) {
        self.frames.push(frame);
        if self.live && !self.caught {
            self.at = self.last();
        }
    }

    /// All that is written by now has come.
    pub fn caught_up(&mut self) {
        if !self.caught && self.frames.last().is_some_and(|f| f.over) {
            self.at = 0;
            self.live = false;
        }
        self.caught = true;
    }

    pub fn at(&self) -> usize {
        self.at
    }

    pub fn last(&self) -> usize {
        self.frames.len().saturating_sub(1)
    }

    pub fn now(&self) -> Option<&Frame> {
        self.frames.get(self.at)
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    pub fn is_live(&self) -> bool {
        self.live && self.playing
    }

    /// The speed in hundredths.
    pub fn speed(&self) -> u32 {
        SPEEDS[self.speed]
    }

    /// How long this moment stays, in ms.
    fn stay(&self) -> u32 {
        let why = self.now().and_then(|f| f.why.as_deref());
        let letters = why.map_or(0, |w| w.chars().count() as u32);
        let plain = match letters {
            0 => STEP,
            n => (TOLD.0 + n * LETTER).min(TOLD.1),
        };
        plain * 100 / self.speed()
    }

    /// The ms until the next moment; none when nothing is to come.
    pub fn next_in(&self) -> Option<u32> {
        let more = self.playing && self.at < self.last();
        more.then(|| self.stay().saturating_sub(self.shown))
    }

    /// The ms until the next game may begin, the last moment having been seen; none while
    /// there is more to see or the viewer has stopped.
    pub fn done_in(&self) -> Option<u32> {
        let end = self.playing && self.at == self.last();
        end.then(|| self.stay().max(END).saturating_sub(self.shown))
    }

    /// Time goes on by `ms`.
    pub fn tick(&mut self, ms: u32) {
        self.shown = self.shown.saturating_add(ms);
        if self.next_in() != Some(0) {
            return;
        }
        let behind = self.last() - self.at;
        self.at = match self.live && behind > LAG {
            true => self.last(),
            false => self.at + 1,
        };
        self.shown = 0;
    }

    pub fn toggle(&mut self) {
        self.playing = !self.playing;
        self.shown = 0;
        // a game played on from its past is not live
        self.live = self.playing && self.at == self.last();
    }

    /// Goes to the moment `to`.
    pub fn seek(&mut self, to: usize) {
        self.at = to.min(self.last());
        self.shown = 0;
        self.live = self.playing && self.at == self.last();
    }

    /// Goes `by` moments and stops there.
    pub fn step(&mut self, by: isize) {
        self.playing = false;
        self.seek(self.at.saturating_add_signed(by));
    }

    /// Goes to the newest moment and on with the game.
    pub fn go_live(&mut self) {
        self.playing = true;
        self.seek(self.last());
    }

    /// Goes to the next moment with a reason, or with `back` to the one before.
    pub fn seek_reason(&mut self, back: bool) {
        let told = |n: &usize| self.frames[*n].why.is_some();
        let found = match back {
            true => (0..self.at).rev().find(told),
            false => (self.at + 1..self.frames.len()).find(told),
        };
        if let Some(to) = found {
            self.playing = false;
            self.seek(to);
        }
    }

    pub fn faster(&mut self, up: bool) {
        self.speed = match up {
            true => (self.speed + 1).min(SPEEDS.len() - 1),
            false => self.speed.saturating_sub(1),
        };
    }
}
