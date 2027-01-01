//! The recording of a game: a header, then a line for each call that may change the game,
//! each reopening of its save and each save. JSON, a line each, written as the game runs.
//!
//! It is not the recording of `nava-batch`, whose inputs are a bot's: the two share the
//! check of the engine and the hash.

use std::io::{self, Write};
use std::path::PathBuf;

use nava_agent::batch::check_engine;
use nava_agent::datadir::{write_whole, BonesGiven};
use nava_data::ruleset::RulesetRef;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The format of a recording.
pub(crate) const FORMAT: u32 = 1;

/// The game a branch was made from, and the turn it was taken at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchOf {
    pub game: String,
    pub turn: u64,
}

/// The first line: all that begins the game.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Header {
    pub format: u32,
    pub engine: String,
    pub ruleset: RulesetRef,
    pub game: String,
    /// The arguments of `new_game`, the seed among them: the character, the options, the
    /// language and the pack.
    pub new_game: Map<String, Value>,
    /// The game runs on the host's clock, `at` local seconds since 1970 in the zone `zone`.
    pub live: bool,
    pub at: i64,
    pub zone: i64,
    pub dev: bool,
    pub bones: BonesGiven,
    pub branch: Option<BranchOf>,
    /// The turn and the hash of the first reply.
    pub turn: u64,
    pub reply: String,
}

/// What a call asks of the game.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Op {
    Command {
        name: String,
        count: Option<u32>,
        menu: bool,
        answers: Vec<Option<String>>,
    },
    Answer {
        answers: Vec<Option<String>>,
    },
    Option {
        option: String,
    },
    /// To see the list is to have seen what is in it.
    Discoveries,
    /// Dev mode's scene.
    Stage {
        scene: String,
    },
    /// The save could not be written: the game stays open.
    Reopen,
    /// Nothing but the line's bones.
    Bones,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Line {
    Call {
        at: i64,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        bones: BonesGiven,
        /// The record of scores the end was judged against, where the call ended the game.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        record: Option<String>,
        op: Op,
        /// What the client said of the call: why it makes it. The game never sees it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        why: Option<String>,
        /// The turn reached and the hash of the reply.
        turn: u64,
        reply: String,
        /// The call closed the play: the hero is gone.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        over: bool,
    },
    /// The game opened again from the save that covered the first `from` lines of the file;
    /// the calls after them are played on it.
    Load {
        from: usize,
        at: i64,
        zone: i64,
        dev: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        bones: BonesGiven,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        record: Option<String>,
    },
    /// The game was saved: the hash of the save.
    Mark { turn: u64, hash: String },
    /// Lines are missing from here on: the game cannot be repeated.
    Lost { why: String },
}

fn json_line(value: &impl Serialize) -> io::Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// The file a game's recording is written to.
#[derive(Debug)]
pub(crate) struct Tape {
    path: PathBuf,
    /// The lines of the file, the header among them.
    pub lines: usize,
}

impl Tape {
    /// Writes a new recording, whole.
    pub(crate) fn create(path: PathBuf, header: &Header, lines: &[Line]) -> io::Result<Self> {
        let mut bytes = json_line(header)?;
        for line in lines {
            bytes.extend(json_line(line)?);
        }
        write_whole(&path, &bytes)?;
        Ok(Self {
            path,
            lines: 1 + lines.len(),
        })
    }

    /// Opens the recording at `path` to go on with it. A line that a stop cut off is
    /// dropped.
    pub(crate) fn open(path: PathBuf) -> Result<(Self, Header, Vec<Line>), String> {
        let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let whole = text.rfind('\n').map_or(0, |at| at + 1);
        let (header, lines) = parse(&text[..whole])?;
        if whole < text.len() {
            let file = std::fs::OpenOptions::new().write(true).open(&path);
            let cut = file.and_then(|f| f.set_len(whole as u64));
            cut.map_err(|e| e.to_string())?;
        }
        let tape = Self {
            path,
            lines: 1 + lines.len(),
        };
        Ok((tape, header, lines))
    }

    pub(crate) fn append(&mut self, line: &Line) -> io::Result<()> {
        let bytes = json_line(line)?;
        let mut file = std::fs::OpenOptions::new().append(true).open(&self.path)?;
        let whole = file.metadata()?.len();
        if let Err(e) = file.write_all(&bytes) {
            // a part of a line would spoil the one written after it
            let _ = file.set_len(whole);
            return Err(e);
        }
        self.lines += 1;
        Ok(())
    }
}

/// The header and the lines of the recording `text`.
pub(crate) fn parse(text: &str) -> Result<(Header, Vec<Line>), String> {
    #[derive(Deserialize)]
    struct Made {
        format: u32,
        engine: String,
    }
    let mut each = text.lines();
    let first = each.next().ok_or("not a recording: it is empty")?;
    // Before the rest: another engine's may not even parse.
    let made: Made = serde_json::from_str(first).map_err(|e| format!("bad header: {e}"))?;
    check_engine(made.format, FORMAT, &made.engine)?;
    let header = serde_json::from_str(first).map_err(|e| format!("bad header: {e}"))?;
    Ok((header, lines_of(each, 2)?))
}

fn lines_of<'a>(each: impl Iterator<Item = &'a str>, first: usize) -> Result<Vec<Line>, String> {
    let lines = each.enumerate().map(|(at, line)| {
        serde_json::from_str(line).map_err(|e| format!("line {} is bad: {e}", at + first))
    });
    lines.collect()
}

/// The lines of `text`, a later part of a recording that begins with its line `first`.
pub(crate) fn parse_lines(text: &str, first: usize) -> Result<Vec<Line>, String> {
    lines_of(text.lines(), first)
}
