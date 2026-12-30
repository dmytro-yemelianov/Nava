//! The open games: each a seat, written to its file as it is played, and closed when there
//! are too many.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use nethacked_agent::datadir::{keep_bones, keep_end, set_end_context, sync_bones};
use nethacked_agent::AgentSession;

use super::packs::Packs;
use super::store::{is_id, Meta, Store};
use crate::{Outcome, Seat, Turn};

/// The games open at once; one more closes the one used longest ago.
pub(crate) const MAX_OPEN: usize = 16;
/// A game whose write takes longer is not written after each command.
const COSTLY: Duration = Duration::from_millis(20);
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
}

/// A game in memory.
pub(crate) struct Game {
    pub(crate) seat: Seat,
    pub(crate) meta: Meta,
    /// What was said as the game was opened, for the next reply.
    pub(crate) greeting: Vec<String>,
    used: u64,
    /// What the last write took, and the turn it was made in.
    cost: Duration,
    written: u64,
    /// The file is behind the game.
    behind: bool,
}

impl Game {
    pub(crate) fn new(seat: Seat, meta: Meta) -> Self {
        Self {
            seat,
            meta,
            greeting: Vec::new(),
            used: 0,
            cost: Duration::ZERO,
            written: 0,
            behind: true,
        }
    }

    pub(crate) fn session(&mut self) -> &mut AgentSession {
        self.seat.session_mut()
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

/// The games of one directory.
pub struct Games {
    pub(crate) store: Store,
    pub(crate) packs: Packs,
    pub(crate) dev: bool,
    live: bool,
    open: HashMap<String, Game>,
    uses: u64,
}

/// Gives the session the date and the record that its end is judged against, as it ends.
fn watch_the_end(seat: &mut Seat, dir: PathBuf) {
    seat.before_the_end(move |session| set_end_context(session, &dir));
}

impl Games {
    pub fn new(config: Config) -> Result<Self, String> {
        Ok(Self {
            store: Store::open(config.dir)?,
            packs: config.packs,
            dev: config.dev,
            live: config.live,
            open: HashMap::new(),
            uses: 0,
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

    /// Sets up a session for play: dev mode, the clock and the bones. The clock's lines.
    pub(crate) fn settle(&self, session: &mut AgentSession) -> Vec<String> {
        session.set_dev(self.dev);
        let said = match self.live {
            true => session.start_host_clock(),
            false => Vec::new(),
        };
        sync_bones(session, self.store.dir());
        said
    }

    /// The seat of a session, watched for its end.
    pub(crate) fn seat(&self, id: &str, session: AgentSession) -> Seat {
        let mut seat = Seat::new(id, session);
        watch_the_end(&mut seat, self.store.dir().to_path_buf());
        seat
    }

    /// The game `id`, opened from its file if it is not in memory.
    pub(crate) fn get(&mut self, id: &str) -> Result<&mut Game, String> {
        if !is_id(id) {
            return Err(format!(
                "`{id}` is not the id of a game: 32 hex digits, as new_game and list_games give them."
            ));
        }
        if !self.open.contains_key(id) {
            let game = self.load(id)?;
            self.insert(id, game);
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

    fn load(&self, id: &str) -> Result<Game, String> {
        let (meta, save) = self.store.read(id)?;
        let (rules, of) = self.packs.of_save(&save)?;
        let restored = AgentSession::restore_with_ruleset(&save, rules, &of);
        let (mut session, mut greeting) =
            restored.map_err(|e| format!("The save of game {id} cannot be opened: {e}"))?;
        session.set_drawn(meta.drawn.clone());
        greeting.extend(self.settle(&mut session));
        if meta.over {
            greeting.clear();
        }
        if session.view().game_over() {
            set_end_context(&mut session, self.store.dir());
        }
        let mut seat = self.seat(id, session);
        if let Some(held) = meta.held.clone() {
            seat.resume(held);
        }
        let mut game = Game::new(seat, meta);
        game.greeting = greeting;
        game.written = game.meta.turn;
        game.behind = false;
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

    /// Reads the bones other games made and took, before a command of `id`.
    pub(crate) fn before_play(&mut self, id: &str) {
        let dir = self.store.dir().to_path_buf();
        if let Some(game) = self.open.get_mut(id) {
            sync_bones(game.session(), &dir);
        }
    }

    /// Keeps what a call changed: the bones, the record of an end and the game's file.
    pub(crate) fn after_play(&mut self, id: &str, turn: &mut Turn) -> Result<(), String> {
        let dir = self.store.dir().to_path_buf();
        let Some(game) = self.open.get_mut(id) else {
            return Ok(());
        };
        keep_bones(game.session(), &dir);
        turn.put_first(Vec::new(), std::mem::take(&mut game.greeting));
        game.behind = true;
        if turn.outcome == Outcome::Ended {
            let name = game.session().view().hero_name().to_string();
            if let Some(summary) = game.seat.summary() {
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
                let due = game.cost < COSTLY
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
                if let Some(game) = self.open.get_mut(id) {
                    game.seat.reopen();
                }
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
