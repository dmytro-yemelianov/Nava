//! One command of [`super::replay_turns`]: the engine's steps for it, and
//! what of the world and its lines differs from C's after them.

use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};

use nethacked_core::energy::NORMAL_SPEED;
use nethacked_core::ActionAst;
use nethacked_data::ItemKindId;

use super::super::calls::{DiffKind, Touched};
use super::super::compare::compare_state;
use super::super::ending::is_end_question;
use super::super::loader::Loader;
use super::super::words::words_left;
use super::super::{Draw, TraceEvent};
use super::keys::Command;
use super::pages::{compared, lines_of};
use super::replies::{self, without_debug};
use super::{list_keys, magic_keys, questions, setup, Ending};
use crate::cmdq::Cq;
use crate::end::{EndHow, Killer};
use crate::events::GameEvent;
use crate::polyself::POLY_CONTROLLED;
use crate::world::{say, SimulationWorld};
use nethacked_i18n::{Locale, Messages};
use nethacked_types::{Direction, MAXULEV};

pub(super) type Found = Option<(Option<u32>, DiffKind, String, Option<&'static str>)>;

/// The events of a command that is over at once: no action of the engine and
/// no question follows it.
fn answered_here(
    actual: &mut SimulationWorld,
    command: &Command,
    replies: &[String],
) -> Option<Vec<GameEvent>> {
    let mut events = Vec::new();
    match command {
        Command::Look => {
            // C: invent.c dolook
            let start = actual.begin_hero_action(&mut events);
            actual.look_here(0, Default::default(), &mut events);
            if actual.blind() {
                actual.scheduler.hero_act(NORMAL_SPEED); // she feels about her
                actual.end_hero_action(start, false, &mut events);
            }
        }
        Command::Inventory => {}
        Command::Escape => actual.cmdq_clear(Cq::Repeat), // C: cmd.c rhack
        // its window is the frontend's, but for the line of an empty pack
        // C: invent.c ddoinv
        Command::Pack => {
            let _ = actual.display_pickinv_observe(None, None);
            if actual.invent().is_empty() && actual.ending.gold_oid.is_none() {
                let text = Messages::not_carrying_anything(actual.locale);
                events.push(GameEvent::LogMessage { text: text.into() });
            }
        }
        Command::NameMonster => {
            if let Some((at, name)) = magic_keys::square_and_name(replies) {
                actual.do_mgivenname(at, name, &mut events);
            }
        }
        Command::Discoveries => events.push(list_keys::discoveries(actual)),
        Command::ClassDiscoveries => events.extend(list_keys::class_discoveries(actual, replies)),
        Command::Refused(name) => {
            let line = actual.refuses_m(name).unwrap_or_default();
            say(&mut events, &line);
        }
        _ => return answered_by_rules(actual, command),
    }
    Some(events)
}

/// The events of a command that the engine's rules answer at once: of the debug mode, or refused
/// before it takes a turn.
fn answered_by_rules(actual: &mut SimulationWorld, command: &Command) -> Option<Vec<GameEvent>> {
    let mut events = Vec::new();
    match command {
        Command::WizKill(squares) => list_keys::slay(actual, squares, &mut events),
        Command::FireNothing => {
            events = actual.step_player_action(ActionAst::Fire(Direction::None));
            say(&mut events, Messages::never_mind(actual.locale)); // C: invent.c getobj
        }
        // the agent says the line before it asks what to fire
        // C: dothrow.c dofire
        Command::Act(refill @ ActionAst::FireRefill { .. }) => {
            say(&mut events, Messages::have_no_ammunition(actual.locale));
            events.extend(actual.step_player_action(refill.clone()));
        }
        Command::WizDetect => {
            actual.findit(&mut events);
        }
        Command::ToQuest => return Some(magic_keys::to_quest(actual)),
        // C: wizcmds.c wiz_kill
        Command::WizKillSelf => {
            let own = Killer::by("his own player");
            events.extend(actual.end_game(EndHow::Died, own));
        }
        // C: end.c done2, as the frontends end a game today
        Command::Quit => events.extend(actual.end_game(EndHow::Quit, Killer::default())),
        Command::Unknown(text) => events.push(GameEvent::LogMessage { text: text.clone() }),
        Command::NoDirection { keys, trap, then } => {
            for key in keys {
                actual.no_direction(key, *trap, &mut events);
            }
            if let Some(action) = then {
                events.extend(actual.step_player_action(action.clone()));
            }
        }
        Command::ToAstral => return Some(magic_keys::to_astral(actual)),
        // C: wizcmds.c wiz_level_change
        Command::LevelChange(level) => {
            while actual.hero_level() < (*level).min(MAXULEV) {
                actual.pluslvl(false, &mut events);
            }
            actual.progress.level_max = actual.hero_level();
        }
        _ => return None,
    }
    Some(events)
}

/// The hero's command, after C's `m` prefix when `forced`. C reads no
/// command while the hero is helpless (allmain.c:379-387, 532-536): the turns
/// she cannot act are the command's she lost them in.
/// The questions of a shop, a priest and a guard take `replies`, as C was answered; the one
/// at the `end` of the log takes none.
fn step(
    actual: &mut SimulationWorld,
    command: Command,
    (replies, end): (&[String], Option<&str>),
    forced: bool,
) -> (Vec<GameEvent>, Vec<String>) {
    let mut events = Vec::new();
    setup::energy_without_speed(actual);
    if let Some(events) = answered_here(actual, &command, replies) {
        return (events, Vec::new());
    }
    if let Command::AfterTwoPrefixes(command) = command {
        actual.do_reqmenu(&mut events);
        let (more, asked) = step(actual, *command, (replies, end), false);
        return ([events, more].concat(), asked);
    }
    let debug_polyself = matches!(command, Command::Polyself);
    let action = match command {
        Command::Act(action) => Some(action),
        Command::Answers => None,
        // C: wizcmds.c wiz_polyself
        Command::Polyself => {
            let mut speed = actual.scheduler.hero_speed;
            actual.polyself(POLY_CONTROLLED, &mut events);
            actual.prorate_movement(&mut speed);
            None
        }
        Command::WizWish => {
            actual.wiz_wish(forced);
            None
        }
        Command::WizCast(otyp) => {
            wiz_cast(actual, otyp, &mut events);
            None
        }
        _ => unreachable!("answered above, or the replay stops before it"),
    };
    events.extend(match action {
        Some(action) if forced => actual.step_menu_requested(action),
        Some(action) => {
            if matches!(action, ActionAst::ItemMenu(_)) {
                actual.display_pickinv_observe(None, None); // its window came first
            }
            actual.step_player_action(action)
        }
        None => Vec::new(),
    });
    let asked = answer_all(actual, (replies, end), &mut events);
    if debug_polyself {
        // it took no time, and the loop comes round to the next key
        actual.m_everyturn_effect(actual.player_id, &mut events); // C: allmain.c:481
    }
    while actual.hero_helpless() && actual.hero_in_play() && actual.pending.is_none() {
        events.extend(actual.step_player_action(ActionAst::Wait));
    }
    (events, asked)
}

/// `#wizcast` of the spell.
// C: spell.c dowizcast
fn wiz_cast(actual: &mut SimulationWorld, otyp: ItemKindId, events: &mut Vec<GameEvent>) {
    let start = actual.begin_hero_action(events);
    if actual.dowizcast(otyp, events) {
        actual.scheduler.hero_act(NORMAL_SPEED);
    }
    actual.end_hero_action(start, false, events);
}

/// Answers what the engine asks, as C was answered, and returns the questions it asked. The
/// question `end`, at which the log ends, waits: C had no answer for it.
fn answer_all(
    actual: &mut SimulationWorld,
    (replies, end): (&[String], Option<&str>),
    events: &mut Vec<GameEvent>,
) -> Vec<String> {
    let mut replies = replies.iter();
    let mut asked = Vec::new();
    let ends = |w: &SimulationWorld, left: &[String]| {
        let pending = w.pending_question().filter(|_| left.is_empty());
        end.is_some_and(|end| pending.is_some_and(|q| q.text.trim_end() == end.trim_end()))
    };
    while !ends(actual, replies.as_slice()) {
        let Some(reply) = replies::shop_reply(actual, &mut replies) else {
            break;
        };
        asked.extend(actual.pending_question().map(|q| q.text));
        events.extend(actual.step_player_action(ActionAst::Answer(reply)));
    }
    asked
}

fn entered(w: &mut SimulationWorld) -> Option<&'static str> {
    w.take_entered_stubs().first().copied()
}

/// What a command that unwound shows.
fn panicked(w: &mut SimulationWorld, p: Box<dyn Any + Send>, outlived: bool) -> Found {
    let d = super::super::compare::unwound(p);
    // C's draws after its `Die?` were dropped, the engine's stay
    let over = d.text.ends_with("C: no draw left") && w.ending.game.is_some();
    (!over || !outlived).then(|| (None, d.kind, d.text, entered(w)))
}

/// Plays one action on `actual` (after C's `m` prefix when `forced`) and
/// compares it with the expected world.
pub(super) fn play(
    actual: &mut SimulationWorld,
    (action, replies): (Command, &[String]),
    (count, forced): (u32, bool),
    draws: Vec<Draw>,
    (msgs, end): (&[String], Option<(&Ending<'_>, &[TraceEvent])>),
    exp: &Loader,
    touched: &Touched,
) -> Found {
    actual.attach_soft_tape(draws);
    actual.take_entered_stubs();
    actual.moveloop.multi = count;
    let help = matches!(
        &action,
        Command::Act(ActionAst::Help | ActionAst::VersionShort | ActionAst::HereMenu)
    );
    let answers = (replies, touched.unfinished.as_deref());
    let run = catch_unwind(AssertUnwindSafe(|| step(actual, action, answers, forced)));
    let (events, ours) = match run {
        Ok(e) => e,
        Err(p) => return panicked(actual, p, touched.outlived),
    };
    let stub = entered(actual);
    if let Some((end, log)) = end.filter(|_| actual.ending.game.is_some() && !touched.outlived) {
        let told = told_lines(&events, help, msgs, actual.locale);
        return ended(actual, (end, &told, log), (&touched.asks, ours), stub);
    }
    if let Some((kind, text)) = left_over(actual) {
        return Some((None, kind, text, stub));
    }
    let dead = actual.ending.game.is_some();
    // C's `really_done`, or the rest, did not run
    let cut = dead && touched.outlived || touched.unfinished.is_some();
    let told = told_lines(&events, help, msgs, actual.locale);
    if let Some(text) = lines_differ(&told, msgs, cut) {
        return Some((None, DiffKind::Message, text, stub));
    }
    if touched.outlived && !dead {
        let text = "C's hero dies in this command (Die?), Rust's lives on";
        return Some((None, DiffKind::Hero, text.into(), stub));
    }
    let asked = !ours.is_empty();
    if let Some(text) = questions::not_asked(actual, &touched.asks, ours) {
        return Some((None, DiffKind::Message, text, stub));
    }
    if let Some(q) = &touched.unfinished {
        // the question alone tells that the engine stopped there too
        let pending = actual.pending_question().map(|q| q.text);
        let text = questions::stops_elsewhere(q, pending.as_deref(), asked);
        return text.map(|text| (None, DiffKind::Message, text, stub));
    }
    if dead && (touched.outlived || !touched.hero) {
        return None; // C's `done` writes no state of a game that is over
    }
    let first = compare_state(actual, exp, touched).into_iter().next();
    first.map(|d| (monster_of(&d.text), d.kind, d.text, stub))
}

/// A command that ended the game: `end` asks the disclosure's questions and compares
/// all the command said; the questions before them are checked here.
fn ended(
    actual: &mut SimulationWorld,
    (end, told, log): (&Ending<'_>, &[String], &[TraceEvent]),
    (asks, ours): (&[String], Vec<String>),
    stub: Option<&'static str>,
) -> Found {
    let before = asks.iter().position(|q| is_end_question(q));
    let before = &asks[..before.unwrap_or(asks.len())];
    let unasked = questions::not_asked(actual, before, ours);
    let found = match catch_unwind(AssertUnwindSafe(|| end(actual, told, log))) {
        Ok(found) => found,
        Err(p) => {
            let d = super::super::compare::unwound(p);
            Some((d.kind, d.text))
        }
    };
    let stub = stub.or_else(|| actual.take_entered_stubs().first().copied());
    let found = left_over(actual)
        .or(found)
        .or_else(|| unasked.map(|text| (DiffKind::Message, text)));
    found.map(|(kind, text)| (None, kind, text, stub))
}

/// The difference of Rust's lines from C's `msgs`; where C's command is `cut`, of as many.
fn lines_differ(told: &[String], msgs: &[String], cut: bool) -> Option<String> {
    let mut rust: Vec<&str> = told.iter().map(|l| l.trim_end()).collect();
    rust.retain(|l| compared(l));
    if cut {
        rust.truncate(msgs.len());
    }
    let c = msgs
        .iter()
        .map(|m| without_debug(m))
        .filter(|m| compared(m));
    (rust != c.collect::<Vec<_>>()).then(|| format!("C {msgs:?}, Rust {rust:?}"))
}

/// The lines of `events` that the trace has too.
fn told_lines(events: &[GameEvent], help: bool, msgs: &[String], loc: Locale) -> Vec<String> {
    // the pages of the help tell of this game, and C's inventory is its window's
    let pages = |e: &&GameEvent| !(help && matches!(e, GameEvent::Page { .. }));
    // a log older than the driver's `history` lines has none
    let recorded = msgs.iter().any(|m| m.starts_with("history ["));
    let told = |e: &&GameEvent| recorded || !matches!(e, GameEvent::MsgHistory { .. });
    let shown = events.iter().filter(pages).filter(told);
    shown
        .flat_map(|e| lines_of(e, loc))
        .map(|l| l.into_owned())
        .collect()
}

/// What C's side of the command still holds: an imagined word or a draw
/// that Rust did not ask for.
fn left_over(actual: &mut SimulationWorld) -> Option<(DiffKind, String)> {
    if let Some(text) = words_left(actual) {
        return Some((DiffKind::Word, text));
    }
    let draws = actual.tape_left();
    (draws > 0).then(|| (DiffKind::Draw, format!("C made {draws} draws Rust did not")))
}

/// The id of the monster a difference is about.
fn monster_of(text: &str) -> Option<u32> {
    text.strip_prefix("mon ")?.split(' ').next()?.parse().ok()
}
