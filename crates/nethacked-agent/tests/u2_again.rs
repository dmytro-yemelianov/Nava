//! `^A` and a count for the commands whose prompts the session asks.

use nethacked_agent::{AgentSession, Answer, Command, PromptKind, Reply};
use nethacked_arena::ItemLocation;
use nethacked_data::{ItemKindId, WornMask};
use nethacked_types::Buc;

fn said(reply: Reply) -> Vec<String> {
    match reply {
        Reply::Done { messages, .. } => messages,
        other => panic!("{other:?}"),
    }
}

// C: cmd.c rhack, do_repeat
#[test]
fn a_command_without_a_step_is_repeated_by_the_session() {
    let mut s = AgentSession::new(1).unwrap();
    s.start_clock(0);
    let first = s.command(Command::Showgold, &[]);
    let again = s.command(Command::Repeat, &[]);
    assert_eq!(said(first), said(again));
}

// C: cmd.c rhack: ECMD_CANCEL of getobj leaves nothing to repeat
#[test]
fn an_escaped_prompt_of_the_session_is_not_repeated() {
    let mut s = AgentSession::new(1).unwrap();
    s.start_clock(0);
    said(s.command(Command::Showgold, &[]));
    let Reply::Ask(_) = s.command(Command::Drop, &[]) else {
        panic!("drop asks")
    };
    s.command(Command::Drop, &[Answer::Cancel]);
    let reply = s.command(Command::Repeat, &[]);
    assert_eq!(said(reply), ["There is no command available to repeat."]);
}

// C: allmain.c moveloop_core: a counted command runs again and asks again
#[test]
fn a_counted_command_that_asks_runs_again() {
    let mut s = AgentSession::new(1).unwrap();
    s.start_clock(0);
    s.command(Command::Count(2), &[]);
    let Reply::Ask(prompt) = s.command(Command::Drop, &[]) else {
        panic!("drop asks")
    };
    let PromptKind::Item { all, .. } = &prompt.kind else {
        panic!("{prompt:?}")
    };
    let letter = all.last().unwrap().letter;
    said(s.command(Command::Drop, &[Answer::Item(letter)]));
    let next = s.take_client_again().expect("once more");
    assert_eq!(next, Command::Drop);
    let Reply::Ask(prompt) = s.command(next, &[]) else {
        panic!("asks again")
    };
    let PromptKind::Item { all, .. } = &prompt.kind else {
        panic!("{prompt:?}")
    };
    let letter = all.last().unwrap().letter;
    said(s.command(Command::Drop, &[Answer::Item(letter)]));
    assert_eq!(s.take_client_again(), None, "the count is used up");
}

// C: cmd.c getdir keeps the key typed in the queue of `^A`
#[test]
fn a_repeated_command_has_the_answers_it_had() {
    let mut s = AgentSession::new(1).unwrap();
    s.start_clock(0);
    let Reply::Ask(_) = s.command(Command::Open, &[]) else {
        panic!("open asks the way")
    };
    let first = s.command(Command::Open, &[Answer::Cancel]);
    let again = s.command(Command::Repeat, &[]);
    assert_eq!(format!("{first:?}"), format!("{again:?}"));
}

// C: do_wear.c dotakeoff gives ECMD_OK with nothing worn: rhack forgets only a cancel
#[test]
fn a_refusal_that_cancels_nothing_is_repeated() {
    let mut s = AgentSession::new(1).unwrap();
    s.start_clock(0);
    let w = s.world_mut();
    w.setworn(None, WornMask::W_ARMOR);
    said(s.command(Command::Showgold, &[]));
    let refused = format!("{:?}", s.command(Command::TakeOff, &[]));
    assert!(refused.contains("Not wearing any armor"), "{refused}");
    let again = format!("{:?}", s.command(Command::Repeat, &[]));
    assert_eq!(again, refused);
}

const NOTHING: &str = "There is no command available to repeat.";

/// A session whose hero wields the only weapons she has, daggers, the letter of which is second.
fn daggers() -> (AgentSession, char) {
    let mut s = AgentSession::new(1).unwrap();
    s.start_clock(0);
    let w = s.world_mut();
    w.player_gold = 10;
    let hero = w.player_id;
    w.arena
        .items
        .retain(|_, i| i.location != ItemLocation::CarriedBy(hero));
    let loc = ItemLocation::CarriedBy(hero);
    let item = w
        .ruleset
        .create_item_record_by_id(ItemKindId::DAGGER, loc, Buc::Uncursed);
    let mut item = item.unwrap();
    item.quantity = 5;
    let id = w.arena.spawn_item(item);
    w.set_uwep(Some(id));
    let letter = s.inventory()[0].letter;
    (s, letter)
}

// C: dothrow.c dofire: `res` of the refill outlives an escaped way, `altres` cancels
#[test]
fn an_escaped_f_is_repeated_when_its_refill_took_the_turn() {
    let (mut s, letter) = daggers();
    let (item, yes, no) = (Answer::Item(letter), Answer::YesNo('y'), Answer::YesNo('n'));
    let turn = s.world().scheduler.turn;
    let escaped = [item.clone(), no, yes, Answer::Cancel];
    let messages = said(s.command(Command::Fire, &escaped));
    assert_eq!(s.world().scheduler.turn, turn + 1, "{messages:?}");
    assert!(s.world().uquiver().is_some());
    // the quiver is filled now, and `getdir` reads the letter
    let again = format!("{:?}", s.command(Command::Repeat, &[]));
    assert!(!again.contains(NOTHING), "{again}");
    assert!(again.contains("direction"), "{again}");

    // no time for daggers that she does not wield
    let (mut s, _) = daggers();
    s.world_mut().set_uwep(None);
    said(s.command(Command::Fire, &[item, Answer::Cancel]));
    assert!(s.world().uquiver().is_some());
    assert_eq!(said(s.command(Command::Repeat, &[])), [NOTHING]);
}

// C: dothrow.c dofire, wield.c doquiver_core: nothing readied cancels `f` but not `Q`
#[test]
fn an_f_that_readies_nothing_is_not_repeated() {
    for (command, item, kept) in [
        (Command::Fire, '-', false),
        (Command::Fire, '$', false),
        (Command::Quiver, '$', true),
    ] {
        let (mut s, _) = daggers();
        said(s.command(Command::Showgold, &[]));
        s.command(command.clone(), &[Answer::Item(item)]);
        assert!(s.world().uquiver().is_none());
        let again = format!("{:?}", s.command(Command::Repeat, &[]));
        assert_eq!(
            !again.contains(NOTHING),
            kept,
            "{command:?} {item}: {again}"
        );
    }
}
