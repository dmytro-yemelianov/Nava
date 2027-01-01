//! Playing a recording again, and finding where it differs.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use nava_agent::batch::fnv_hex;

use crate::player::{self, Performed, Saved, Setting, Shared};
use crate::server::Packs;
use crate::tape::{Header, Line, Op};
use crate::{Held, Seat};

/// What a recording came to, played again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replayed {
    pub turn: u64,
    /// The points and the end, once the game is over.
    pub points: Option<i64>,
    pub end: Option<String>,
    /// The hash of the save.
    pub save: String,
    /// The calls played after the last mark: nothing says what their save was.
    pub unmarked: usize,
}

/// The save of a mark, kept for a later `load` line.
struct Kept {
    save: Vec<u8>,
    held: Option<Held>,
    drawn: Vec<(String, bool)>,
}

/// A game being played again.
pub(crate) struct Playing<'a> {
    packs: &'a Packs,
    header: Cow<'a, Header>,
    lines: Cow<'a, [Line]>,
    pub seat: Seat,
    pub given: Shared,
    /// The line counts that a `load` line opens from.
    wanted: HashSet<usize>,
    saves: HashMap<usize, Kept>,
    /// More lines may come, and a `load` among them: the last save is kept for it.
    growing: bool,
    pub turn: u64,
}

fn differs(line: usize, what: impl std::fmt::Display) -> String {
    format!("line {line} differs: {what}")
}

fn name_of(op: &Op) -> String {
    match op {
        Op::Command { name, .. } => format!("command `{name}`"),
        Op::Answer { .. } => "answer".into(),
        Op::Option { option } => format!("set_option `{option}`"),
        Op::Discoveries => "discoveries".into(),
        Op::Stage { .. } => "stage".into(),
        Op::Reopen => "reopen".into(),
        Op::Bones => "bones".into(),
    }
}

fn save_of(seat: &mut Seat) -> Vec<u8> {
    match seat.saved() {
        Some(bytes) => bytes.to_vec(),
        None => seat.session_mut().save_bytes(),
    }
}

impl<'a> Playing<'a> {
    /// Begins the game of the header.
    pub(crate) fn begin(
        packs: &'a Packs,
        header: Cow<'a, Header>,
        lines: Cow<'a, [Line]>,
    ) -> Result<Self, String> {
        let rules = packs.of_ref(&header.ruleset)?;
        let mut session = player::character(&header.new_game, rules)?;
        let Header {
            live,
            at,
            zone,
            dev,
            ..
        } = *header.as_ref();
        player::set_up(&mut session, live, at, zone, dev);
        player::give_bones(&mut session, &header.bones);
        session.bones_changes();
        let given = Shared::default();
        given.borrow_mut().at = at;
        let seat = player::seat_of(&header.game, session, &given);
        let first = Performed::Turn(Box::new(seat.observe()));
        if first.hash() != header.reply {
            return Err(differs(1, "the new game is not the recorded one"));
        }
        let wanted = lines.iter().filter_map(|line| match line {
            Line::Load { from, .. } => Some(*from),
            _ => None,
        });
        Ok(Self {
            packs,
            seat,
            given,
            wanted: wanted.collect(),
            saves: HashMap::new(),
            growing: false,
            turn: header.turn,
            header,
            lines,
        })
    }

    /// Takes the lines written since.
    pub(crate) fn extend(&mut self, lines: Vec<Line>) {
        self.growing = true;
        self.lines.to_mut().extend(lines);
    }

    /// The header and the lines, to play again.
    pub(crate) fn parts(&self) -> (Header, Vec<Line>) {
        (self.header.as_ref().clone(), self.lines.to_vec())
    }

    pub(crate) fn lines(&self) -> &[Line] {
        &self.lines
    }

    /// Plays the line at `at` of the lines after the header: what a call came to.
    pub(crate) fn step(&mut self, at: usize) -> Result<Option<Performed>, String> {
        // the number of the line in the file
        let number = at + 2;
        match &self.lines[at] {
            line @ Line::Call {
                op, turn, reply, ..
            } => {
                let done = player::play(&mut self.seat, &self.given, line);
                let now = self.seat.session_mut().view().turn();
                self.turn = now;
                if done.as_ref().is_some_and(|done| done.hash() != *reply) || now != *turn {
                    let what = format!(
                        "{} at turn {turn}: the reply is not the recorded one (turn {now} now)",
                        name_of(op)
                    );
                    return Err(differs(number, what));
                }
                Ok(done)
            }
            Line::Mark { turn, hash } => {
                let save = save_of(&mut self.seat);
                if fnv_hex(&save) != *hash {
                    return Err(differs(number, format!("the save of turn {turn}")));
                }
                if self.growing {
                    self.saves.retain(|at, _| self.wanted.contains(at));
                }
                if self.growing || self.wanted.contains(&number) {
                    let session = self.seat.session_mut();
                    let kept = Kept {
                        drawn: session.drawn().to_vec(),
                        held: self.seat.held(),
                        save,
                    };
                    self.saves.insert(number, kept);
                }
                Ok(None)
            }
            Line::Load { .. } => self.reload(at).map(|()| None),
            Line::Lost { why } => Err(format!("the game cannot be repeated: {why}")),
        }
    }

    /// Opens the save of a `load` line and plays on it the calls made after that save.
    fn reload(&mut self, at: usize) -> Result<(), String> {
        let Line::Load {
            from,
            at: time,
            zone,
            dev,
            bones,
            record,
        } = &self.lines[at]
        else {
            return Ok(());
        };
        let none = || differs(at + 2, "no save stands where it opens one");
        let kept = self.saves.get(from).ok_or_else(none)?;
        let since = self.lines.get(from - 1..at).ok_or_else(none)?;
        let saved = Saved {
            save: &kept.save,
            held: kept.held.clone(),
            drawn: &kept.drawn,
        };
        let setting = Setting {
            live: self.header.live,
            at: *time,
            zone: *zone,
            dev: *dev,
        };
        let held = player::bones_after(&self.header.bones, &self.lines[..from - 1]);
        let rules = self.packs.of_ref(&self.header.ruleset)?;
        self.given.borrow_mut().record.clone_from(record);
        let (mut seat, _) =
            player::open(&self.header.game, saved, rules, setting, &held, &self.given)?;
        for line in since {
            player::play(&mut seat, &self.given, line);
        }
        player::give_bones(seat.session_mut(), bones);
        self.seat = seat;
        Ok(())
    }

    fn result(mut self) -> Replayed {
        let marked = self
            .lines
            .iter()
            .rposition(|line| matches!(line, Line::Mark { .. }));
        let after = &self.lines[marked.map_or(0, |at| at + 1)..];
        let unmarked = after
            .iter()
            .filter(|l| matches!(l, Line::Call { .. }))
            .count();
        let ended = self.seat.observe().end;
        Replayed {
            turn: self.turn,
            points: ended.as_ref().map(|end| end.points),
            end: ended.map(|end| end.how),
            save: fnv_hex(&save_of(&mut self.seat)),
            unmarked,
        }
    }
}

/// Plays the recording `text` again. `Err` names the first line that differs, or says why the
/// game cannot be repeated.
pub fn replay(text: &str, packs: &Packs) -> Result<Replayed, String> {
    let (header, lines) = crate::tape::parse(text)?;
    let mut playing = Playing::begin(packs, Cow::Borrowed(&header), Cow::Borrowed(&lines))?;
    for at in 0..lines.len() {
        playing.step(at)?;
    }
    Ok(playing.result())
}
