//! The open games: each a seat, written to its file as it is played, and closed when there
//! are too many.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use nethacked_agent::batch::fnv_hex;
use nethacked_agent::datadir::{keep_bones, keep_end};
use nethacked_agent::AgentSession;

use super::packs::Packs;
use super::store::{is_id, Meta, Store};
use crate::player::Shared;
use crate::present::Sent;
use crate::tape::{Line, Op, Tape};
use crate::{Outcome, Seat, Turn};

/// The games open at once; one more closes the one used longest ago.
pub(crate) const MAX_OPEN: usize = 16;
/// The turns between two writes of such a game.
const TURNS_BETWEEN: u64 = 10;

/// How the server is set up.
pub struct Config {
    /// The games directory.
    pub dir: PathBuf,
    pub packs: Packs,
    /// Dev mode: `stage` and `inspect_tile`.
    pub dev: bool,
    /// Games run on the host's clock.
    pub live: bool,
    /// A recorded game whose write takes this long is not written after each command.
    pub costly: Duration,
}

impl Config {
    /// The `costly` of the binary.
    pub const COSTLY: Duration = Duration::from_millis(20);
}

/// A game in memory.
pub(crate) struct Game {
    pub(crate) seat: Seat,
    pub(crate) meta: Meta,
    /// What was said as the game was opened, for the next reply.
    pub(crate) greeting: Vec<String>,
    /// What the end of the game is judged against.
    pub(crate) given: Shared,
    /// The recording, while it is whole and goes on.
    pub(crate) tape: Option<Tape>,
    /// A recording that stopped and does not say so yet: its `lost` line is tried again.
    unsaid: Option<(Tape, Line)>,
    used: u64,
    /// What the last write took, and the turn it was made in.
    cost: Duration,
    written: u64,
    /// The file is behind the game.
    behind: bool,
}

impl Game {
    pub(crate) fn new(seat: Seat, meta: Meta, given: Shared, tape: Option<Tape>) -> Self {
        Self {
            seat,
            meta,
            greeting: Vec::new(),
            given,
            tape,
            unsaid: None,
            used: 0,
            cost: Duration::ZERO,
            written: 0,
            behind: true,
        }
    }

    pub(crate) fn session(&mut self) -> &mut AgentSession {
        self.seat.session_mut()
    }

    /// The game was read from its file: whether the file has all of it.
    pub(crate) fn written(&mut self, all: bool) {
        self.note();
        self.written = self.meta.turn;
        self.behind = !all;
    }

    /// What the file is to say of the game now.
    fn note(&mut self) {
        let held = self.seat.held();
        let session = self.seat.session_mut();
        self.meta.turn = session.view().turn();
        self.meta.place = session.status().dlvl;
        self.meta.name = session.view().hero_name().to_string();
        self.meta.drawn = session.drawn().to_vec();
        self.meta.held = held;
    }
}

impl Game {
    /// Appends `line` to the recording. One that cannot be written ends the recording: what
    /// to tell.
    pub(crate) fn record(&mut self, line: &Line) -> Option<String> {
        let tape = self.tape.as_mut()?;
        let e = tape.append(line).err()?;
        let why = format!("a line could not be written: {e}");
        self.unsaid = self.tape.take().map(|tape| (tape, Line::Lost { why }));
        self.say_lost();
        Some(format!("The game is no longer recorded: {e}."))
    }

    /// Ends a stopped recording with its `lost` line, so that `replay` cannot take what it
    /// has for the whole game.
    fn say_lost(&mut self) {
        if let Some((tape, lost)) = &mut self.unsaid {
            if tape.append(lost).is_ok() {
                self.unsaid = None;
            }
        }
    }

    /// Marks the save `save`, which is about to be written.
    fn mark(&mut self, save: &[u8]) {
        self.say_lost();
        let turn = self.meta.turn;
        let hash = fnv_hex(save);
        // told with the next reply
        let warning = self.record(&Line::Mark { turn, hash });
        self.greeting.extend(warning);
        self.meta.lines = self.tape.as_ref().map_or(0, |tape| tape.lines);
        // the last save of a game that is over ends its recording
        if self.meta.over {
            self.tape = None;
        }
    }
}

/// The games of one directory.
pub struct Games {
    pub(crate) store: Store,
    pub(crate) packs: Packs,
    pub(crate) dev: bool,
    pub(crate) live: bool,
    costly: Duration,
    open: HashMap<String, Game>,
    uses: u64,
    /// What the client of each game has: a server that begins has sent nothing.
    pub(crate) sent: HashMap<String, Sent>,
}

impl Games {
    pub fn new(config: Config) -> Result<Self, String> {
        Ok(Self {
            store: Store::open(config.dir)?,
            packs: config.packs,
            dev: config.dev,
            live: config.live,
            costly: config.costly,
            open: HashMap::new(),
            uses: 0,
            sent: HashMap::new(),
        })
    }

    pub fn dev(&self) -> bool {
        self.dev
    }

    /// What the game `id` says of itself now, if it is in memory.
    pub(crate) fn current(&mut self, id: &str) -> Option<Meta> {
        self.open.get_mut(id).map(|game| {
            game.note();
            game.meta.clone()
        })
    }

    /// Drops a game that was never written.
    pub(crate) fn forget(&mut self, id: &str) {
        self.open.remove(id);
    }

    /// The game `id`, opened from its file if it is not in memory.
    pub(crate) fn get(&mut self, id: &str) -> Result<&mut Game, String> {
        if !is_id(id) {
            return Err(format!(
                "`{id}` is not the id of a game: 32 hex digits, as new_game and list_games give them."
            ));
        }
        if !self.open.contains_key(id) {
            let (game, pending) = self.load(id)?;
            self.insert(id, game);
            // the calls of a server that died are in the file now
            if pending {
                let _ = self.write(id);
            }
        }
        self.uses += 1;
        let uses = self.uses;
        let game = self
            .open
            .get_mut(id)
            .ok_or("the game could not be opened")?;
        game.used = uses;
        Ok(game)
    }

    /// Keeps `game` in memory, closing others over the limit. One that cannot be written
    /// is not closed.
    pub(crate) fn insert(&mut self, id: &str, mut game: Game) {
        self.uses += 1;
        game.used = self.uses;
        self.open.insert(id.to_string(), game);
        let mut others: Vec<(u64, String)> = (self.open.iter())
            .filter(|(other, _)| other.as_str() != id)
            .map(|(id, game)| (game.used, id.clone()))
            .collect();
        others.sort();
        for (_, other) in others {
            if self.open.len() <= MAX_OPEN {
                break;
            }
            let behind = self.open.get(&other).is_some_and(|g| g.behind);
            if !behind || self.write(&other).is_ok() {
                self.open.remove(&other);
            }
        }
    }

    /// Writes the game in memory to its file.
    pub(crate) fn write(&mut self, id: &str) -> Result<(), String> {
        let Some(game) = self.open.get_mut(id) else {
            return Ok(());
        };
        game.note();
        let from = Instant::now();
        let save = match game.seat.saved() {
            Some(bytes) => bytes.to_vec(),
            None => game.session().save_bytes(),
        };
        game.mark(&save);
        let written = self.store.write(id, &game.meta, &save);
        written.map_err(|e| format!("The game could not be written: {e}"))?;
        game.cost = from.elapsed();
        game.written = game.meta.turn;
        game.behind = false;
        Ok(())
    }

    /// Writes every game whose file is behind it: at the end of the input and at the stop
    /// of the server. The errors, one a game.
    pub fn close_all(&mut self) -> Vec<String> {
        let behind: Vec<String> = (self.open.iter())
            .filter(|(_, game)| game.behind)
            .map(|(id, _)| id.clone())
            .collect();
        let failed = behind.iter().filter_map(|id| self.write(id).err());
        let failed = failed.collect();
        self.open.retain(|_, game| game.behind);
        failed
    }

    /// Keeps what a call changed: the bones, the record of an end and the game's file.
    pub(crate) fn after_play(&mut self, id: &str, turn: &mut Turn) -> Result<(), String> {
        let dir = self.store.dir().to_path_buf();
        let Some(game) = self.open.get_mut(id) else {
            return Ok(());
        };
        match game.meta.branch {
            // as C's explore mode, a branch leaves no bones
            Some(_) => drop(game.session().bones_changes()),
            None => keep_bones(game.session(), &dir),
        }
        turn.put_first(Vec::new(), std::mem::take(&mut game.greeting));
        game.behind = true;
        if turn.outcome == Outcome::Ended {
            let name = game.session().view().hero_name().to_string();
            let recorded = game.seat.summary().filter(|_| game.meta.branch.is_none());
            if let Some(summary) = recorded {
                if let Err(e) = keep_end(&dir, &name, turn.state.turn, summary) {
                    turn.messages
                        .push(format!("The record was not written: {e}"));
                }
            }
            game.meta.over = true;
            game.meta.last = serde_json::to_value(&*turn).ok();
        }
        match turn.outcome {
            Outcome::Saved => self.shut(id),
            outcome => {
                // without a recording only the file has the calls
                let due = game.cost < self.costly
                    || game.tape.is_none()
                    || outcome != Outcome::Done
                    || turn.state.turn >= game.written + TURNS_BETWEEN;
                if let Some(Err(e)) = due.then(|| self.write(id)) {
                    turn.messages.push(format!("{e}. It is kept in memory."));
                }
                Ok(())
            }
        }
    }

    /// Writes the save of the `save` command and lets the game go. If it cannot be
    /// written, the game stays open.
    fn shut(&mut self, id: &str) -> Result<(), String> {
        match self.write(id) {
            Ok(()) => {
                self.open.remove(id);
                Ok(())
            }
            Err(e) => {
                // the recording has the call that closed it, and now that it is open
                let _ = self.act(id, Op::Reopen);
                Err(format!("{e}. The game is not saved and stays open."))
            }
        }
    }
}

impl Drop for Games {
    fn drop(&mut self) {
        for error in self.close_all() {
            eprintln!("nethacked-mcp: {error}");
        }
    }
}
