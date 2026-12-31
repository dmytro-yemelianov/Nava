//! One command of [`super::replay_turns`]: the engine's steps for it, and
//! what of the world and its lines differs from C's after them.

use nethacked_sim::replay_access::{MoveAccess, WorldAccess};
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
use nethacked_i18n::{Locale, Messages};
use nethacked_sim::cmdq::Cq;
use nethacked_sim::end::{EndHow, Killer, Quitting};
use nethacked_sim::events::GameEvent;
use nethacked_sim::replay_access::say;
use nethacked_sim::replay_access::POLY_CONTROLLED;
use nethacked_sim::world::SimulationWorld;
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
            actual.dolook(&mut events);
            if actual.blind() {
                actual.end_hero_action(start, false, &mut events);
            }
            actual.record_events(&events); // C: pline.c gp.prevmsg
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
                let name = name.to_string();
                events = actual.step_player_action(ActionAst::NameMonster { at, name });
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
        // C: wizcmds.c wiz_kill
        Command::WizKillSelf => {
            let own = Killer::by("his own player");
            events.extend(actual.end_game(EndHow::Died, own));
        }
        Command::Unknown(text) => events.push(GameEvent::LogMessage { text: text.clone() }),
        Command::NoDirection { keys, trap, then } => {
            for key in keys {
                actual.no_direction(key, *trap, &mut events);
            }
            if let Some(action) = then {
                events.extend(actual.step_player_action(action.clone()));
            }
        }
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

/// `#quit` with the answers to its questions, those that the frontends ask; the one of the
/// tutorial is returned, as the engine has its text.
// C: end.c done2
fn quit(actual: &mut SimulationWorld, replies: &[String]) -> (Vec<GameEvent>, Vec<String>) {
    let mut replies = replies.iter();
    let mut asked = Vec::new();
    if actual.quit_leaves_tutorial() {
        asked.push(Messages::leave_tutorial(actual.locale).to_string());
        if replies.next().is_some_and(|key| key == "yn y") {
            return (actual.done2(Quitting::BackToPlay), asked);
        }
    }
    asked.push(Messages::really_quit(actual.locale).to_string());
    let said = match replies.next().is_some_and(|key| key == "yn n") {
        true => Quitting::No,
        false => Quitting::Yes,
    };
    (actual.done2(said), asked)
}

/// The answers after her own "Commit suicide?", with that question, which is the debug
/// command's and which this harness plays.
// C: wizcmds.c wiz_kill
fn own_death(
    actual: &mut SimulationWorld,
    (replies, end): (&[String], Option<&str>),
    events: &mut Vec<GameEvent>,
) -> Vec<String> {
    let mut asked = vec!["Commit suicide? [yes|n] (n)".to_string()];
    asked.extend(answer_all(actual, (&mut replies[1..].iter(), end), events));
    // C: cmd.c reset_cmd_vars, for a command that took no time
    actual.hero.afflictions.transient.helpless = 0;
    asked
}

/// The action of `command`; none for one of the debug mode, which is played here.
fn action_of(
    actual: &mut SimulationWorld,
    command: Command,
    forced: bool,
    events: &mut Vec<GameEvent>,
) -> Option<ActionAst> {
    match command {
        Command::Act(action) => Some(action),
        Command::Answers => None,
        // C: wizcmds.c wiz_polyself
        Command::Polyself => {
            let mut speed = actual.scheduler.hero_speed;
            actual.polyself(POLY_CONTROLLED, events);
            actual.prorate_movement(&mut speed);
            None
        }
        Command::WizWish => {
            actual.wiz_wish(forced);
            None
        }
        Command::LevelTele => {
            actual.wiz_level_tele(events);
            None
        }
        Command::Genesis => {
            actual.wiz_genesis();
            None
        }
        Command::WizCast(otyp) => {
            wiz_cast(actual, otyp, events);
            None
        }
        _ => unreachable!("answered above, or the replay stops before it"),
    }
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
    if matches!(command, Command::Quit) {
        return quit(actual, replies);
    }
    if let Some(mut events) = answered_here(actual, &command, replies) {
        let asked = match command {
            Command::WizKillSelf => own_death(actual, (replies, end), &mut events),
            _ => Vec::new(),
        };
        return (events, asked);
    }
    if let Command::AfterTwoPrefixes(command) = command {
        actual.do_reqmenu(&mut events);
        let (more, asked) = step(actual, *command, (replies, end), false);
        return ([events, more].concat(), asked);
    }
    let debug_polyself = matches!(command, Command::Polyself);
    let level_tele = matches!(command, Command::LevelTele);
    let action = action_of(actual, command, forced, &mut events);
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
    let mut replies = replies.iter();
    let mut asked = answer_all(actual, (&mut replies, end), &mut events);
    if level_tele {
        actual.amulet_wish(&mut events); // it took no time. C: allmain.c moveloop_core
        asked.extend(answer_all(actual, (&mut replies, end), &mut events));
    }
    if debug_polyself {
        // C: cmd.c reset_cmd_vars, for a command that took no time
        actual.hero.afflictions.transient.helpless = 0;
        // it took no time, and the loop comes round to the next key
        actual.m_everyturn_effect(actual.player_id, &mut events); // C: allmain.c:481
    }
    while actual.hero_helpless() && actual.hero_in_play() && actual.pending.is_none() {
        events.extend(actual.step_player_action(ActionAst::Wait));
        asked.extend(answer_all(actual, (&mut replies, end), &mut events));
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
    (replies, end): (&mut std::slice::Iter<'_, String>, Option<&str>),
    events: &mut Vec<GameEvent>,
) -> Vec<String> {
    let mut asked = Vec::new();
    let ends = |w: &SimulationWorld, left: &[String]| {
        let pending = w.pending_question().filter(|_| left.is_empty());
        end.is_some_and(|end| pending.is_some_and(|q| q.text.trim_end() == end.trim_end()))
    };
    while !ends(actual, replies.as_slice()) {
        let Some(reply) = replies::shop_reply(actual, replies) else {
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
fn panicked(w: &mut SimulationWorld, p: Box<dyn Any + Send>) -> Found {
    let d = super::super::compare::unwound(p);
    Some((None, d.kind, d.text, entered(w)))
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
        Err(p) => return panicked(actual, p),
    };
    let stub = entered(actual);
    if let Some((end, log)) = end.filter(|_| actual.game_end().is_some()) {
        let told = told_lines(&events, help, msgs, actual.locale);
        return ended(actual, (end, &told, log), (&touched.asks, ours), stub);
    }
    if let Some((kind, text)) = left_over(actual) {
        return Some((None, kind, text, stub));
    }
    let dead = actual.ending.game.is_some();
    let cut = touched.unfinished.is_some(); // the rest did not run
    let told = told_lines(&events, help, msgs, actual.locale);
    if let Some(text) = lines_differ(&told, msgs, cut) {
        return Some((None, DiffKind::Message, text, stub));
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
    if dead && !touched.hero {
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
    let unasked = questions::before_the_end(actual, before, &ours);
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
