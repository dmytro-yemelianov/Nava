//! `new_game`: the character, the options and the pack of a call, to a game under a new id.

use nethacked_agent::datadir::sync_bones;
use nethacked_agent::{host_zone, local_now};
use rand::RngCore;
use serde_json::{json, Map, Value};

use super::games::{Game, Games};
use super::store::{new_id, Meta};
use crate::player::{self, Performed, Shared};
use crate::tape::{Header, Tape, FORMAT};
use crate::{Turn, Window};

/// The server's games begin with C's `mention_walls`, so that a blocked move says what
/// blocks it. It is one of the options of `new_game`, which the recording keeps; the client's
/// own come after it and may turn it off.
fn with_wall_lines(new_game: &mut Map<String, Value>) {
    let given = new_game.get("options").and_then(Value::as_array);
    let mut options = vec![json!("mention_walls")];
    options.extend(given.into_iter().flatten().cloned());
    new_game.insert("options".into(), options.into());
}

impl Games {
    /// Begins a game, its recording and its file.
    pub(crate) fn begin(&mut self, args: &Map<String, Value>) -> Result<Turn, String> {
        let pack = args.get("pack").and_then(Value::as_str);
        let rules = self.packs.named(pack)?;
        let ruleset = rules.1.clone();
        let mut new_game = args.clone();
        let seed = args.get("seed").and_then(Value::as_u64);
        let seed = seed.unwrap_or_else(|| rand::rngs::OsRng.next_u64());
        new_game.insert("seed".into(), seed.into());
        with_wall_lines(&mut new_game);
        let mut session = player::character(&new_game, rules)?;
        let (legend, mut greeting) = session.opening();
        let (at, zone) = (local_now(), host_zone());
        greeting.extend(player::set_up(&mut session, self.live, at, zone, self.dev));
        let bones = sync_bones(&mut session, self.store.dir());
        let id = new_id();
        let meta = Meta {
            role: session.view().role_name().to_string(),
            pack: pack.map(String::from),
            ..Meta::default()
        };
        let given = Shared::default();
        given.borrow_mut().dir = Some(self.store.dir().to_path_buf());
        let seat = player::seat_of(&id, session, &given);
        let mut turn = seat.observe();
        let header = Header {
            format: FORMAT,
            engine: nethacked_agent::batch::ENGINE.into(),
            ruleset,
            game: id.clone(),
            new_game,
            live: self.live,
            at,
            zone,
            dev: self.dev,
            bones,
            branch: None,
            turn: turn.state.turn,
            reply: Performed::Turn(Box::new(turn.clone())).hash(),
        };
        let tape = Tape::create(self.store.recording(&id), &header, &[])
            .map_err(|e| format!("The recording could not be written: {e}"))?;
        let legend = (!legend.is_empty()).then(|| Window {
            after: 0,
            title: String::new(),
            lines: legend,
        });
        turn.put_first(legend.into_iter().collect(), greeting);
        self.insert(&id, Game::new(seat, meta, given, Some(tape)));
        // a game that cannot be written is not begun: a stop would lose it
        if let Err(e) = self.write(&id) {
            self.forget(&id);
            self.store.drop_recording(&id);
            return Err(e);
        }
        Ok(turn)
    }
}
