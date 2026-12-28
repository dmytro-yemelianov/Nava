//! Save and restore (C `save.c dosave`, `restore.c dorecover`).
//!
//! A save is one JSON envelope: the world as [`SimulationWorld::to_save_json`]
//! writes it, and the session's `^P` ring.

use std::sync::Arc;

use nethacked_data::ruleset::{Ruleset, RulesetRef};
use nethacked_i18n::{DebugLine, Messages};
use nethacked_sim::options::PlayMode;
use nethacked_sim::{GameEvent, LoadError, SimulationWorld};
use nethacked_types::{Locale, Tile, COLNO, ROWNO};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::command::{refuse, Answer, Plan, Prompt, PromptKind, Reply};
use crate::getobj::Answers;
use crate::session::AgentSession;

/// The envelope format [`AgentSession::save_bytes`] writes and
/// [`AgentSession::restore`] reads. Another is refused, as C refuses the save of another version
/// (version.c `uptodate`): 2 since the port follows NetHack 5.0.1.
pub const SAVE_FORMAT_VERSION: u32 = 2;

const MAGIC: &str = "NetHackED-save";

#[derive(Serialize, Deserialize)]
struct Envelope {
    magic: String,
    format: u32,
    /// The crate version that wrote the save; informational.
    #[serde(default)]
    version: String,
    world: Value,
    #[serde(default)]
    session: SessionState,
}

/// What the session keeps beside the world.
#[derive(Default, Serialize, Deserialize)]
struct SessionState {
    #[serde(default)]
    ring: Vec<String>,
}

impl AgentSession {
    /// The save of this session: the world and the `^P` ring (C `dosave0`).
    pub fn save_bytes(&self) -> Vec<u8> {
        let world = self.world_value();
        let envelope = Envelope {
            magic: MAGIC.into(),
            format: SAVE_FORMAT_VERSION,
            version: env!("CARGO_PKG_VERSION").into(),
            world,
            session: SessionState {
                ring: self.messages(),
            },
        };
        serde_json::to_vec(&envelope).expect("the envelope serializes")
    }

    /// The world as a save holds it, the time played added up to now (C
    /// `dosave0`).
    // C: save.c dosave0
    fn world_value(&self) -> Value {
        let world = self.world();
        let mut value: Value = world
            .to_save_json()
            .and_then(|json| serde_json::from_str(&json))
            .expect("the world serializes");
        let now = self.host_now().or(world.clock.now);
        let time = world.progress.history.urealtime.settled(now);
        value["progress"]["history"]["urealtime"] = serde_json::json!(time);
        value
    }

    /// Restore a save made under the vanilla rules; return the session and
    /// C's greeting lines.
    pub fn restore(bytes: &[u8]) -> Result<(AgentSession, Vec<String>), String> {
        Self::restore_with_ruleset(bytes, Ruleset::vanilla(), &RulesetRef::vanilla())
    }

    /// Restore a save made under the rule pack `rref` (C `dorecover`).
    pub fn restore_with_ruleset(
        bytes: &[u8],
        rs: Arc<Ruleset>,
        rref: &RulesetRef,
    ) -> Result<(AgentSession, Vec<String>), String> {
        let unreadable = |locale| Messages::save_unreadable(locale).to_string();
        let value: Value = serde_json::from_slice(bytes).map_err(|_| unreadable(Locale::En))?;
        let locale = locale_of(&value);
        let envelope = open_envelope(value).ok_or_else(|| unreadable(locale))?;
        let json = envelope.world.to_string();
        let world = SimulationWorld::from_save_json(&json, rs, rref).map_err(|e| match e {
            LoadError::RulesetMismatch { found, .. } => {
                Messages::save_needs_pack(&found.id, locale)
            }
            LoadError::Json(_) => unreadable(locale),
        })?;
        if !maps_whole(&world) {
            return Err(unreadable(locale));
        }
        let mut session = Self::from_world(world)?;
        for line in envelope.session.ring {
            session.ring.push(line);
        }
        let mut greeting = session.greeted(false);
        // C restore.c:948-949: welcome(FALSE), then check_special_room(FALSE)
        let here = session.world().hero_coord();
        let mut events = session.world_mut().check_special_room(false, here, here);
        session.world().wd_message(&mut events);
        greeting.extend(events.into_iter().filter_map(|e| match e {
            GameEvent::LogMessage { text } => Some(text),
            _ => None,
        }));
        Ok((session, greeting))
    }

    /// The restored game goes on under a host whose options have `playmode` as `mode`: before
    /// the session's clock starts, which asks about the explore mode where C does.
    // C: restore.c restgamestate
    pub fn restored_under(&mut self, mode: PlayMode) {
        self.world_mut().restored_under(mode);
    }

    /// The question about the file of a restored game, which the host deletes unless the
    /// answer is yes; `None` for a normal game, whose file goes at once.
    // C: restore.c dorecover; unixmain.c main
    pub fn keep_save_question(&self) -> Option<String> {
        let w = self.world();
        (w.wizard() || w.discover()).then(|| DebugLine::KeepSaveFile.text(w.locale).into())
    }

    /// What C shows once the save is written (C `dosave`): "Saving..." on
    /// the message line, then "Be seeing you..." as the windows close. A
    /// frontend shows them, in this order, after [`Reply::Saved`].
    pub fn save_lines(&self) -> Vec<String> {
        let loc = self.world().locale;
        let lines = [Messages::saving(loc), Messages::be_seeing_you(loc)];
        lines.map(str::to_string).to_vec()
    }

    // C: save.c dosave (a live game's command: done() ends the program, so a
    // finished game is never saved). `y_n` answers 'n' to anything but 'y'.
    #[allow(clippy::result_large_err)]
    pub(crate) fn ask_save(&self, answers: &mut Answers) -> Result<Plan, Reply> {
        if self.world().game_end().is_some() {
            return Err(refuse(""));
        }
        match answers.take() {
            None => Err(Reply::Ask(Prompt {
                id: "yn_function:save".into(),
                text: Messages::really_save(self.world().locale).into(),
                kind: PromptKind::YesNo {
                    choices: "yn".into(),
                },
            })),
            Some(Answer::YesNo('y')) => Ok(Plan::Save),
            Some(_) => Err(refuse("")),
        }
    }
}

/// Every level's map is C's `COLNO` x `ROWNO` grid. Serde takes any shape,
/// and a smaller one would be indexed out of bounds.
fn maps_whole(w: &SimulationWorld) -> bool {
    let whole =
        |tiles: &[Vec<Tile>]| tiles.len() == COLNO && tiles.iter().all(|c| c.len() == ROWNO);
    whole(&w.level.tiles) && w.stored_levels.iter().all(|(_, s)| whole(&s.level.tiles))
}

fn open_envelope(value: Value) -> Option<Envelope> {
    let envelope: Envelope = serde_json::from_value(value).ok()?;
    (envelope.magic == MAGIC && envelope.format == SAVE_FORMAT_VERSION).then_some(envelope)
}

/// The locale the save was made in, for its refusals; English if unknown.
fn locale_of(value: &Value) -> Locale {
    serde_json::from_value(value["world"]["locale"].clone()).unwrap_or_default()
}
