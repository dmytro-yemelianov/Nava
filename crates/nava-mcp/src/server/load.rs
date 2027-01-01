//! A game in play: opened from its file, with the calls its recording has after the save,
//! and each call run and recorded.

use nava_agent::datadir::{sync_bones, BonesGiven};
use nava_agent::{host_zone, local_now};

use super::games::{Game, Games};
use super::packs::Rules;
use super::store::Meta;
use crate::player::{self, Performed, Saved, Setting, Shared};
use crate::tape::{Header, Line, Op, Tape};
use crate::{Outcome, Seat, Turn};

/// A recording to go on with, cut where the save stands.
struct Found {
    tape: Tape,
    header: Header,
    covered: Vec<Line>,
    /// The calls made after the save: a server that died made them.
    since: Vec<Line>,
}

impl Games {
    /// The recording of the game `id`, if it is whole and reaches the save.
    fn found(&self, id: &str, meta: &Meta) -> Option<Found> {
        let path = self.store.recording(id);
        if meta.over || !path.is_file() {
            return None;
        }
        let (mut tape, header, mut lines) = Tape::open(path).ok()?;
        if lines.iter().any(|line| matches!(line, Line::Lost { .. })) {
            return None;
        }
        if meta.lines == 0 || meta.lines > tape.lines {
            let why = "it is shorter than the game".to_string();
            let _ = tape.append(&Line::Lost { why });
            return None;
        }
        let since = lines.split_off(meta.lines - 1);
        Some(Found {
            tape,
            header,
            covered: lines,
            since,
        })
    }

    /// The game `id` from its file, and whether calls were played on the save.
    pub(crate) fn load(&self, id: &str) -> Result<(Game, bool), String> {
        let (meta, save) = self.store.read(id)?;
        let rules: Rules = self.packs.of_save(&save)?;
        let found = self.found(id, &meta);
        let given = Shared::default();
        // the record for a game that is over already
        given.borrow_mut().dir = Some(self.store.dir().to_path_buf());
        let setting = Setting {
            live: self.live,
            at: local_now(),
            zone: host_zone(),
            dev: self.dev,
        };
        let (at, zone) = (setting.at, setting.zone);
        let saved = Saved {
            save: &save,
            held: meta.held.clone(),
            drawn: &meta.drawn,
        };
        let held = found.as_ref().map_or_else(Vec::new, |f| {
            player::bones_after(&f.header.bones, &f.covered)
        });
        let (mut seat, mut greeting) = player::open(id, saved, rules, setting, &held, &given)?;
        let record = given.borrow_mut().used.take();
        let (pending, ended) = go_on(&mut seat, &given, found.as_ref());
        let bones = match meta.branch {
            Some(_) => Vec::new(),
            None => sync_bones(seat.session_mut(), self.store.dir()),
        };
        if meta.over {
            greeting.clear();
        }
        let from = meta.lines;
        let saved_since = seat.saved().is_some() && pending;
        let mut game = Game::new(seat, meta, given, found.map(|f| f.tape));
        game.greeting = greeting;
        let warning = game.record(&Line::Load {
            from,
            at,
            zone,
            dev: self.dev,
            bones,
            record,
        });
        game.greeting.extend(warning);
        // the server died between its `save` command and the file of it
        if saved_since {
            game.run(at, Vec::new(), Op::Reopen, None);
        }
        if let Some(turn) = ended {
            game.meta.over = true;
            game.meta.last = serde_json::to_value(&*turn).ok();
        }
        game.written(!pending);
        Ok((game, pending))
    }

    /// Runs `op` on the game `id` and records it, with the client's reason `why`: what it came
    /// to, and what to tell of the recording.
    pub(crate) fn act(
        &mut self,
        id: &str,
        op: Op,
        why: Option<String>,
    ) -> Result<(Performed, Option<String>), String> {
        let dir = self.store.dir().to_path_buf();
        let game = self.get(id)?;
        let was_over = game.meta.over;
        let at = local_now();
        // bones are read before every call: C opens a file when the level is made
        let bones = match (&game.meta.branch, was_over) {
            (None, false) => sync_bones(game.session(), &dir),
            _ => Vec::new(),
        };
        if was_over {
            return Ok((player::run(&mut game.seat, &game.given, at, &op), None));
        }
        Ok(game.run(at, bones, op, why))
    }
}

impl Game {
    /// Runs `op` at the time `at`, after `bones` were given, and records the call.
    pub(crate) fn run(
        &mut self,
        at: i64,
        bones: BonesGiven,
        op: Op,
        why: Option<String>,
    ) -> (Performed, Option<String>) {
        let done = player::run(&mut self.seat, &self.given, at, &op);
        let line = Line::Call {
            at,
            bones,
            record: self.given.borrow().used.clone(),
            op,
            why,
            turn: self.seat.session_mut().view().turn(),
            reply: done.hash(),
            over: self.seat.over(),
        };
        let warning = self.record(&line);
        (done, warning)
    }
}

/// Plays the calls after the save, as they were: an end among them is judged by its own
/// record. Whether there were any, and the reply that ended the game.
fn go_on(seat: &mut Seat, given: &Shared, found: Option<&Found>) -> (bool, Option<Box<Turn>>) {
    let since = found.map_or(&[][..], |f| &f.since);
    let dir = given.borrow_mut().dir.take();
    let (mut played, mut ended) = (false, None);
    for line in since {
        match player::play(seat, given, line) {
            Some(Performed::Turn(turn)) if turn.outcome == Outcome::Ended => ended = Some(turn),
            Some(_) => {}
            None => continue,
        }
        played = true;
    }
    given.borrow_mut().dir = dir;
    (played, ended)
}
