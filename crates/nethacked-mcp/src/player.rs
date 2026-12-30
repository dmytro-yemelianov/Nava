//! What a recording and the server share: how a game is begun, asked and opened again. The
//! server and the replay take the same way, so that a game is played again as it was.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use nethacked_agent::batch::fnv_hex;
use nethacked_agent::datadir::{read_record, scores_dir, set_end_context_at, BonesGiven};
use nethacked_agent::{choose_new_game, record_text, AgentSession, KeptOptions};
use nethacked_data::ruleset::{Ruleset, RulesetRef};
use nethacked_types::Locale;
use serde_json::{json, Map, Value};
use std::sync::Arc;

use crate::tape::{Line, Op};
use crate::{Held, Seat, Turn};

/// What the end of a game is judged against: the time of the call and the record of scores,
/// read from `dir` by the server and taken from the line by the replay.
#[derive(Default)]
pub(crate) struct Given {
    pub at: i64,
    pub record: Option<String>,
    pub dir: Option<PathBuf>,
    /// The record the end took, if the game ended.
    pub used: Option<String>,
}

pub(crate) type Shared = Rc<RefCell<Given>>;

fn end_context(session: &mut AgentSession, given: &Shared) {
    let mut given = given.borrow_mut();
    let record = match &given.dir {
        Some(dir) => record_text(&read_record(&scores_dir(dir, &session.world().ruleset_ref))),
        None => given.record.clone().unwrap_or_default(),
    };
    set_end_context_at(session, given.at, &record);
    given.used = Some(record);
}

/// The seat of a session, watched for its end.
pub(crate) fn seat_of(id: &str, session: AgentSession, given: &Shared) -> Seat {
    let mut seat = Seat::new(id, session);
    let given = given.clone();
    seat.before_the_end(move |session| end_context(session, &given));
    seat
}

fn locale_of(language: Option<&str>) -> Result<Locale, String> {
    match language {
        None | Some("en") => Ok(Locale::En),
        Some("uk") => Ok(Locale::Uk),
        Some(other) => Err(format!("`language` is `en` or `uk`, not `{other}`.")),
    }
}

/// The session of the arguments of `new_game`, which have its seed.
pub(crate) fn character(
    args: &Map<String, Value>,
    (rules, of): (Arc<Ruleset>, RulesetRef),
) -> Result<AgentSession, String> {
    let text = |name: &str| args.get(name).and_then(Value::as_str);
    let seed = args.get("seed").and_then(Value::as_u64);
    let seed = seed.ok_or("the game has no seed")?;
    let locale = locale_of(text("language"))?;
    let field = |name: &str| text(if name == "pettype" { "pet" } else { name });
    let name = text("name").unwrap_or("Hero");
    let choice = choose_new_game(seed, Some(name), field)?;
    let given = args.get("options").and_then(Value::as_array);
    let strings = given.into_iter().flatten().filter_map(Value::as_str);
    let statements: Vec<String> = strings.map(String::from).collect();
    let (mut start, mut named) = KeptOptions::default().and(&statements, locale)?;
    // decided: C lets the users that WIZARDS of `sysconf` names into the debug mode: a client
    // is none of them, with or without the dev mode, for the debug mode tells what she does
    // not know
    let refused = named.without_debug(&mut start);
    let mut session = AgentSession::new_with_choice_and_options(choice, rules, of, start)?;
    session.set_locale(locale)?;
    session.take_named(named);
    if refused {
        session.debug_was_refused();
    }
    Ok(session)
}

/// Sets up a session for play: dev mode and the clock. The clock's lines.
pub(crate) fn set_up(
    session: &mut AgentSession,
    live: bool,
    at: i64,
    zone: i64,
    dev: bool,
) -> Vec<String> {
    session.set_dev(dev);
    if !live {
        return Vec::new();
    }
    session.set_utc_offset(zone);
    session.start_clock(at)
}

/// What a call came to.
pub(crate) enum Performed {
    Turn(Box<Turn>),
    Other(Result<Value, String>),
}

impl Performed {
    /// The hash a recording keeps: of the reply without the game's id, which a branch
    /// changes.
    pub(crate) fn hash(&self) -> String {
        let value = match self {
            Self::Turn(turn) => {
                let mut turn = turn.clone();
                turn.game.clear();
                serde_json::to_vec(&turn)
            }
            Self::Other(reply) => serde_json::to_vec(&match reply {
                Ok(value) => value.clone(),
                Err(why) => json!({ "error": why }),
            }),
        };
        fnv_hex(&value.unwrap_or_default())
    }
}

fn stage(seat: &mut Seat, scene: &str) -> Performed {
    match seat.session_mut().stage(scene) {
        Ok(_) => {
            seat.ask_again();
            Performed::Turn(Box::new(seat.observe()))
        }
        Err(why) => Performed::Other(Err(why)),
    }
}

/// Asks `op` of the seat.
fn perform(seat: &mut Seat, op: &Op) -> Performed {
    match op {
        Op::Command {
            name,
            count,
            menu,
            answers,
        } => Performed::Turn(Box::new(seat.command(name, *count, *menu, answers))),
        Op::Answer { answers } => Performed::Turn(Box::new(seat.answer(answers))),
        Op::Option { option } => {
            let set = seat.session_mut().set_named_option(option);
            let reply = json!({ "accepted": set.accepted, "messages": set.messages });
            Performed::Other(Ok(reply))
        }
        Op::Discoveries => Performed::Other(Ok(json!(seat.discoveries()))),
        Op::Stage { scene } => stage(seat, scene),
        Op::Reopen => {
            seat.reopen();
            Performed::Other(Ok(Value::Null))
        }
        Op::Bones => Performed::Other(Ok(Value::Null)),
    }
}

/// [`perform`] at the time `at`.
pub(crate) fn run(seat: &mut Seat, given: &Shared, at: i64, op: &Op) -> Performed {
    {
        let mut given = given.borrow_mut();
        (given.at, given.used) = (at, None);
    }
    seat.session_mut().set_time(at);
    perform(seat, op)
}

/// Gives the session the bones of a line.
pub(crate) fn give_bones(session: &mut AgentSession, bones: &BonesGiven) {
    for (id, file) in bones {
        session.sync_bones(id, file.as_deref());
    }
}

/// Plays a `Call` line of a recording on the seat: what it came to, and the line's `over`.
pub(crate) fn play(seat: &mut Seat, given: &Shared, line: &Line) -> Option<Performed> {
    let (at, bones, record, op) = match line {
        Line::Call {
            at,
            bones,
            record,
            op,
            ..
        } => (at, bones, record, op),
        // an opening among the calls after a save: its bones alone are new
        Line::Load { bones, .. } => {
            give_bones(seat.session_mut(), bones);
            return None;
        }
        _ => return None,
    };
    give_bones(seat.session_mut(), bones);
    given.borrow_mut().record = record.clone();
    let performed = run(seat, given, *at, op);
    // as the server does, which keeps what the game made and took
    seat.session_mut().bones_changes();
    Some(performed)
}

/// The bones a game has after the lines `before`: those of its header and those given since.
pub(crate) fn bones_after(header: &BonesGiven, before: &[Line]) -> BonesGiven {
    let mut held = BTreeMap::new();
    let each = before.iter().filter_map(|line| match line {
        Line::Call { bones, .. } | Line::Load { bones, .. } => Some(bones),
        _ => None,
    });
    for (id, file) in std::iter::once(header).chain(each).flatten() {
        held.insert(id.clone(), file.clone());
    }
    let there = held.into_iter().filter(|(_, file)| file.is_some());
    there.collect()
}

/// A save to open again, with what its file keeps beside it.
pub(crate) struct Saved<'a> {
    pub save: &'a [u8],
    pub held: Option<Held>,
    pub drawn: &'a [(String, bool)],
}

/// How a reopened game is set up.
pub(crate) struct Setting {
    pub live: bool,
    pub at: i64,
    pub zone: i64,
    pub dev: bool,
}

/// Opens a save: the seat, and the lines of the restore. `bones` are those the game had when
/// the save was written.
pub(crate) fn open(
    id: &str,
    saved: Saved,
    (rules, of): (Arc<Ruleset>, RulesetRef),
    setting: Setting,
    bones: &BonesGiven,
    given: &Shared,
) -> Result<(Seat, Vec<String>), String> {
    let restored = AgentSession::restore_with_ruleset(saved.save, rules, &of);
    let (mut session, mut greeting) =
        restored.map_err(|e| format!("The save of game {id} cannot be opened: {e}"))?;
    session.set_drawn(saved.drawn.to_vec());
    let Setting {
        live,
        at,
        zone,
        dev,
    } = setting;
    greeting.extend(set_up(&mut session, live, at, zone, dev));
    give_bones(&mut session, bones);
    session.bones_changes();
    (given.borrow_mut().at, given.borrow_mut().used) = (at, None);
    if session.view().game_over() {
        end_context(&mut session, given);
    }
    let mut seat = seat_of(id, session, given);
    if let Some(held) = saved.held {
        seat.resume(held);
    }
    Ok((seat, greeting))
}
