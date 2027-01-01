//! `branch_game`: a new game that is another up to a turn, made from its recording.

use std::borrow::Cow;

use nava_agent::local_now;

use super::games::{Game, Games};
use super::store::{is_id, new_id, Meta};
use crate::player::{self, Shared};
use crate::replay::Playing;
use crate::tape::{self, BranchOf, Header, Line, Op, Tape};
use crate::{Seat, Turn};

/// The calls up to `turn`: not the one that passed it, nor the one that ended the play.
fn up_to(lines: &mut Vec<Line>, turn: u64) {
    let past = lines.iter().position(|line| match line {
        Line::Call { turn: at, over, .. } => *at > turn || *over,
        Line::Lost { .. } => true,
        _ => false,
    });
    lines.truncate(past.unwrap_or(lines.len()));
}

/// The turn a recording of the lines reaches: that of its last call, if nothing is lost
/// before it.
fn reach(header: u64, lines: &[Line]) -> u64 {
    let whole = lines
        .iter()
        .take_while(|line| !matches!(line, Line::Lost { .. }));
    let turns = whole.filter_map(|line| match line {
        Line::Call { turn, .. } => Some(*turn),
        _ => None,
    });
    turns.last().unwrap_or(header)
}

impl Games {
    /// The recording of the game `id`, to branch from.
    fn recording_of(&self, id: &str) -> Result<(Header, Vec<Line>), String> {
        let text = std::fs::read_to_string(self.store.recording(id))
            .map_err(|e| format!("Game {id} has no recording and cannot be repeated: {e}"))?;
        let whole = &text[..text.rfind('\n').map_or(0, |at| at + 1)];
        tape::parse(whole).map_err(|e| format!("Game {id} cannot be repeated: {e}"))
    }

    /// Plays the lines again: the seat they come to.
    fn replayed(&self, header: &Header, lines: &[Line]) -> Result<(Seat, Shared), String> {
        let mut playing = Playing::begin(&self.packs, Cow::Borrowed(header), Cow::Borrowed(lines))?;
        for at in 0..lines.len() {
            playing.step(at)?;
        }
        Ok((playing.seat, playing.given))
    }

    /// Begins the branch of `parent` at `turn`. The parent stays as it is.
    pub(crate) fn branch(&mut self, parent: &str, turn: u64) -> Result<Turn, String> {
        if !is_id(parent) {
            return Err(format!("`{parent}` is not the id of a game."));
        }
        let of = match self.current(parent) {
            Some(meta) => meta,
            None => self.store.read(parent)?.0,
        };
        let (mut header, mut lines) = self.recording_of(parent)?;
        if turn < header.turn || turn > of.turn {
            return Err(format!(
                "Game {parent} has the turns {} to {}.",
                header.turn, of.turn
            ));
        }
        // a recording that stopped would give an earlier turn than asked, and not say so
        let reached = reach(header.turn, &lines);
        if turn > reached {
            return Err(format!(
                "The recording of game {parent} stops at turn {reached}: it has the turns {} to \
                 {reached}.",
                header.turn
            ));
        }
        up_to(&mut lines, turn);
        let id = new_id();
        header.game.clone_from(&id);
        let (mut seat, given) = self
            .replayed(&header, &lines)
            .map_err(|e| format!("Game {parent} cannot be repeated: {e}"))?;
        given.borrow_mut().dir = Some(self.store.dir().to_path_buf());
        let reached = seat.session_mut().view().turn();
        let branch = BranchOf {
            game: parent.to_string(),
            turn: reached,
        };
        header.branch = Some(branch.clone());
        let tape = Tape::create(self.store.recording(&id), &header, &lines)
            .map_err(|e| format!("The recording could not be written: {e}"))?;
        let meta = Meta {
            role: of.role,
            pack: of.pack,
            branch: Some(branch.clone()),
            ..Meta::default()
        };
        self.keep_branch(&id, seat, meta, given, tape)?;
        let game = self.get(&id)?;
        let mut turn = game.seat.observe();
        turn.put_first(Vec::new(), std::mem::take(&mut game.greeting));
        turn.branch = Some(branch);
        Ok(turn)
    }

    /// Takes the other games' bones from the branch, writes it and lets it go: it is opened
    /// as any game is.
    fn keep_branch(
        &mut self,
        id: &str,
        seat: Seat,
        meta: Meta,
        given: Shared,
        tape: Tape,
    ) -> Result<(), String> {
        let mut game = Game::new(seat, meta, given, Some(tape));
        let session = game.session();
        // as C's explore mode, a branch loads no bones
        let taken: Vec<_> = session
            .held_bones()
            .into_iter()
            .map(|b| (b, None))
            .collect();
        player::give_bones(session, &taken);
        session.bones_changes();
        game.run(local_now(), taken, Op::Bones, None);
        self.insert(id, game);
        let written = self.write(id);
        self.forget(id);
        if written.is_err() {
            self.store.drop_recording(id);
        }
        written
    }
}
