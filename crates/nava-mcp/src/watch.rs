//! Watching a game: its recording is played again while it is written, on an engine of the
//! watcher's own. The server knows nothing of it, and the recording is only read.

use std::borrow::Cow;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use nava_agent::AgentSession;

use crate::player::Performed;
use crate::replay::Playing;
use crate::tape::{self, Line, Op};
use crate::{Packs, Turn};

/// A call of the one who plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// The command's name, `answer` or `set_option`.
    pub name: String,
    pub count: Option<u32>,
    /// `None` is Escape.
    pub answers: Vec<Option<String>>,
    /// What the player said of it.
    pub why: Option<String>,
}

impl Call {
    /// The call of a line; none for what a player does not do, such as an opening.
    fn of(line: &Line) -> Option<Self> {
        let Line::Call { op, why, .. } = line else {
            return None;
        };
        let (name, count, answers) = match op {
            Op::Command {
                name,
                count,
                answers,
                ..
            } => (name.clone(), *count, answers.clone()),
            Op::Answer { answers } => ("answer".into(), None, answers.clone()),
            Op::Option { option } => ("set_option".into(), None, vec![Some(option.clone())]),
            Op::Discoveries => ("discoveries".into(), None, Vec::new()),
            Op::Stage { .. } | Op::Reopen | Op::Bones => return None,
        };
        Some(Self {
            name,
            count,
            answers,
            why: why.clone(),
        })
    }
}

/// A recording that is read as it grows.
struct Source {
    path: PathBuf,
    /// The bytes of the whole lines read.
    read: u64,
}

impl Source {
    /// The whole lines written since the last look.
    fn more(&mut self) -> Result<String, String> {
        let shown = self.path.display();
        let cannot = |e: std::io::Error| format!("cannot read {shown}: {e}");
        let mut file = File::open(&self.path).map_err(cannot)?;
        file.seek(SeekFrom::Start(self.read)).map_err(cannot)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(cannot)?;
        let whole = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |n| n + 1);
        bytes.truncate(whole);
        self.read += whole as u64;
        String::from_utf8(bytes).map_err(|e| format!("{shown} is not a recording: {e}"))
    }
}

/// A game that is watched.
pub struct Watched<'a> {
    packs: &'a Packs,
    source: Source,
    playing: Playing<'a>,
    /// The lines played.
    at: usize,
}

impl<'a> Watched<'a> {
    /// Opens the recording at `path` at the beginning of its game: the first state.
    pub fn open(path: &Path, packs: &'a Packs) -> Result<(Self, Turn), String> {
        let mut source = Source {
            path: path.to_path_buf(),
            read: 0,
        };
        let (header, lines) = tape::parse(&source.more()?)?;
        let mut playing = Playing::begin(packs, Cow::Owned(header), Cow::Owned(lines))?;
        playing.extend(Vec::new());
        let first = playing.seat.observe();
        let watched = Self {
            packs,
            source,
            playing,
            at: 0,
        };
        Ok((watched, first))
    }

    /// Plays the next call of the player: the call and what it came to, when that is a turn.
    /// None when no more is written yet. After an error the game can be watched no further.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Result<Option<(Call, Option<Turn>)>, String> {
        loop {
            if self.at == self.playing.lines().len() {
                let more = tape::parse_lines(&self.source.more()?, self.at + 2)?;
                if more.is_empty() {
                    return Ok(None);
                }
                self.playing.extend(more);
            }
            let done = match self.playing.step(self.at) {
                Err(_) if matches!(self.playing.lines()[self.at], Line::Load { .. }) => {
                    self.again()?;
                    None
                }
                done => done?,
            };
            let call = Call::of(&self.playing.lines()[self.at]);
            self.at += 1;
            if let (Some(call), Some(done)) = (call, done) {
                let turn = match done {
                    Performed::Turn(turn) => Some(*turn),
                    Performed::Other(_) => None,
                };
                return Ok(Some((call, turn)));
            }
        }
    }

    /// Plays the game from its beginning up to the opening it stands at, which goes on from a
    /// save that was not kept: now it is known to be wanted.
    fn again(&mut self) -> Result<(), String> {
        let (header, lines) = self.playing.parts();
        let mut playing = Playing::begin(self.packs, Cow::Owned(header), Cow::Owned(lines))?;
        playing.extend(Vec::new());
        for at in 0..=self.at {
            playing.step(at)?;
        }
        self.playing = playing;
        Ok(())
    }

    /// The game, to look at.
    pub fn session(&mut self) -> &mut AgentSession {
        self.playing.seat.session_mut()
    }
}
