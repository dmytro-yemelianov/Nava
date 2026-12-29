//! `^A` and a count for the commands whose prompts the session asks.

use nethacked_agent::{AgentSession, Answer, Command, PromptKind, Reply};
use nethacked_arena::{ItemId, ItemLocation};
use nethacked_data::{ItemKindId, WornMask};
use nethacked_types::{Buc, Direction};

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

/// `count` of `kind` in her pack, at `letter`.
fn carry(s: &mut AgentSession, kind: ItemKindId, letter: char, count: u32) -> ItemId {
    let w = s.world_mut();
    let loc = ItemLocation::CarriedBy(w.player_id);
    let item = w.ruleset.create_item_record_by_id(kind, loc, Buc::Uncursed);
    let mut item = item.unwrap();
    (item.obj.invlet, item.quantity) = (letter, count);
    w.arena.spawn_item(item)
}

/// A hero with empty hands and nothing but `count` daggers, at `letter`.
fn thrower(letter: char, count: u32) -> AgentSession {
    let (mut s, _) = daggers();
    let w = s.world_mut();
    w.set_uwep(None);
    let old = w.invent()[0];
    w.arena.items.retain(|id, _| id != old);
    carry(&mut s, ItemKindId::DAGGER, letter, count);
    s
}

/// The daggers in her pack, and the turn.
fn left(s: &AgentSession) -> (u32, u64) {
    let w = s.world();
    let left = w.arena.items_carried_by(w.player_id).into_iter();
    let left = left.map(|id| w.arena.items[id].quantity);
    (left.sum(), w.scheduler.turn)
}

const EAST: Answer = Answer::Direction(Direction::East);

// C: dothrow.c dofire, throw_obj; cmd.c getdir takes the letter of the ammunition, the first
// key kept, and do_repeat keeps them all for the next `^A`
#[test]
fn an_f_that_asked_and_threw_is_repeated_with_the_letter_as_its_way() {
    let mut s = thrower('d', 5);
    // a letter that nothing has is asked again, and not kept
    let typed = [Answer::Item('q'), Answer::Item('d'), EAST];
    said(s.command(Command::Fire, &typed));
    let thrown = left(&s);
    assert!(thrown.0 < 5 && thrown.1 > 1, "{thrown:?}");
    for _ in 0..2 {
        let again = format!("{:?}", s.command(Command::Repeat, &[]));
        assert!(again.contains("Invalid direction key!"), "{again}");
        assert_eq!(left(&s), thrown);
    }

    let mut s = thrower('h', 20);
    said(s.command(Command::Fire, &[Answer::Item('h'), EAST]));
    for _ in 0..2 {
        let (before, west) = (left(&s).0, west_of_her(&s));
        said(s.command(Command::Repeat, &[]));
        assert!(left(&s).0 < before);
        assert!(west_of_her(&s) > west, "thrown to the west");
    }
}

/// The daggers that lie to the west of her.
fn west_of_her(s: &AgentSession) -> u32 {
    let w = s.world();
    let x = w.hero_coord().x;
    let west = |at: &ItemLocation| matches!(at, ItemLocation::Floor(at) if at.x < x);
    let items = w.arena.items.iter();
    let daggers =
        items.filter(|(id, i)| west(&i.location) && w.otyp(*id) == Some(ItemKindId::DAGGER));
    daggers.map(|(_, i)| i.quantity).sum()
}

// C: invent.c getobj keeps the count before the letter; cmd.c getdir ends at it with '\0'
#[test]
fn an_f_with_a_count_of_its_ammunition_is_repeated_without_a_way() {
    let mut s = thrower('h', 5);
    said(s.command(Command::Fire, &[Answer::ItemCount('h', 3), EAST]));
    let thrown = left(&s);
    assert!(thrown.0 < 5, "{thrown:?}");
    for _ in 0..2 {
        let reply = s.command(Command::Repeat, &[]);
        let silent = matches!(&reply, Reply::Refused { message } if message.is_empty());
        assert!(silent, "{reply:?}");
        assert_eq!(left(&s), thrown);
    }
}

// C: dothrow.c dofire clears in_doagain before doquiver_core: getobj asks the player
#[test]
fn an_f_repeated_with_nothing_quivered_asks_anew() {
    let mut s = thrower('d', 1);
    carry(&mut s, ItemKindId::DAGGER, 'e', 5);
    said(s.command(Command::Fire, &[Answer::Item('d'), EAST]));
    assert!(s.world().uquiver().is_none());
    assert_eq!(left(&s).0, 5);
    for typed in [vec![], vec![Answer::Item('e')]] {
        let reply = s.command(Command::Repeat, &typed);
        let Reply::Ask(prompt) = reply else {
            panic!("{typed:?}: {reply:?}")
        };
        let item = matches!(prompt.kind, PromptKind::Item { .. });
        assert_eq!(item, typed.is_empty(), "{prompt:?}");
    }
    said(s.command(Command::Repeat, &[Answer::Item('e'), EAST]));
    assert!(left(&s).0 < 5);
}

/// What `^A` asks: `Some(true)` what to fire, `Some(false)` another thing.
fn again_asks(s: &mut AgentSession, typed: &[Answer]) -> Option<bool> {
    match s.command(Command::Repeat, typed) {
        Reply::Ask(prompt) => Some(matches!(prompt.kind, PromptKind::Item { .. })),
        reply => {
            said(reply);
            None
        }
    }
}

// C: dothrow.c dofire clears in_doagain with an empty quiver, so that getobj and getdir ask;
// cmd.c do_repeat puts back the way of the first `f`
#[test]
fn an_f_that_threw_the_last_missile_quivered_asks_anew() {
    // one dagger, one with a count typed before `f`, and one arrow for the bow to be wielded
    for (count, kind) in [
        (0, ItemKindId::DAGGER),
        (3, ItemKindId::DAGGER),
        (0, ItemKindId::ARROW),
    ] {
        let mut s = thrower('e', 20);
        let last = carry(&mut s, kind, 'd', 1);
        let bow = carry(&mut s, ItemKindId::BOW, 'b', 1);
        let w = s.world_mut();
        w.set_uquiver(Some(last));
        w.set_uswapwep(Some(bow));
        if count > 0 {
            s.command(Command::Count(count), &[]);
        }
        said(s.command(Command::Fire, &[EAST]));
        assert_eq!(s.world().uquiver(), None);
        let item = Answer::Item('e');
        assert_eq!(again_asks(&mut s, &[]), Some(true), "{count} {kind:?}");
        assert_eq!(again_asks(&mut s, std::slice::from_ref(&item)), Some(false));
        let (before, west) = (left(&s).0, west_of_her(&s));
        let typed = [item, Answer::Direction(Direction::West)];
        assert_eq!(again_asks(&mut s, &typed), None);
        let (second, west_then) = (left(&s).0, west_of_her(&s));
        assert!(second < before && west_then > west);
        assert_eq!(again_asks(&mut s, &[]), None, "missiles are left");
        assert!(left(&s).0 < second);
        assert_eq!(west_of_her(&s), west_then, "the way of the first `f`");
    }
}

// C: dothrow.c dofire: the wielded aklys, or what autoquiver finds, is thrown with no question
#[test]
fn an_f_with_something_to_throw_is_repeated_without_a_question() {
    let mut s = thrower('e', 5);
    for _ in 0..2 {
        // it does not always come back to her hand
        let aklys = carry(&mut s, ItemKindId::AKLYS, 'a', 1);
        s.world_mut().set_uwep(Some(aklys));
        let first = s.world().scheduler.turn == 1;
        match first {
            true => drop(said(s.command(Command::Fire, &[EAST]))),
            false => assert_eq!(again_asks(&mut s, &[]), None),
        }
    }
    assert!(s.world().scheduler.turn > 2);
    assert_eq!(s.world().uquiver(), None);

    let mut s = thrower('e', 5);
    let last = carry(&mut s, ItemKindId::DAGGER, 'd', 1);
    let w = s.world_mut();
    w.set_uquiver(Some(last));
    w.options.autoquiver = true;
    said(s.command(Command::Fire, &[EAST]));
    assert_eq!((s.world().uquiver(), left(&s).0), (None, 5));
    assert_eq!(again_asks(&mut s, &[]), None);
    assert!(left(&s).0 < 5);
}

// C: dothrow.c dofire: the commands that fire-assist queues come after the refill and are
// kept in its place, the last of them the `f` with the way typed
#[test]
fn an_f_that_took_the_bow_first_is_repeated_as_the_throw() {
    let mut s = thrower('e', 1);
    let arrows = carry(&mut s, ItemKindId::ARROW, 'd', 20);
    let bow = carry(&mut s, ItemKindId::BOW, 'b', 1);
    s.world_mut().set_uswapwep(Some(bow));
    said(s.command(Command::Fire, &[Answer::Item('d'), EAST]));
    assert_eq!(s.world().uwep(), Some(bow));
    let quantity = |s: &AgentSession| s.world().arena.items[arrows].quantity;
    for _ in 0..2 {
        let before = quantity(&s);
        said(s.command(Command::Repeat, &[]));
        assert!(quantity(&s) < before);
    }
}
