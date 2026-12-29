//! A2: the repeat count. Digits build C's count (cmd.c parse, get_count,
//! number_pad off); the next command runs that many times in one `Done`
//! (allmain.c moveloop_core's `multi` part) and stops where C stops it.

use nethacked_agent::{command_for_key, AgentSession, Answer, Command, Reply};
use nethacked_arena::ItemLocation;
use nethacked_data::ItemKindId as K;
use nethacked_i18n::Messages;
use nethacked_sim::{Coord, MonsterSpeciesId, SimulationWorld, Tile};
use nethacked_types::{Buc, Direction, Locale};

const HERE: Coord = Coord::new_unchecked(10, 10);

/// The hero alone in a room, with C's quiet debug flags (no random
/// monsters, no hunger).
fn world() -> SimulationWorld {
    let mut w = SimulationWorld::new_with_seed(414);
    w.set_locale(Locale::En);
    w.arena.actors.retain(|id, _| id == w.player_id);
    w.arena.items.clear();
    w.level.traps.clear();
    w.level.engravings.clear();
    for (x, y) in (6..=14).flat_map(|x| (6..=14).map(move |y| (x, y))) {
        w.level.set_tile(Coord::new_unchecked(x, y), Tile::Room);
    }
    w.arena.actors.get_mut(w.player_id).unwrap().coord = HERE;
    w.player_nutrition = 900;
    w.moveloop.debug_mongen = true;
    w.moveloop.debug_hunger = true;
    w.moveloop.seer_turn = u64::MAX;
    w
}

/// A hostile `species` at `at`, ready to move.
fn monster(w: &mut SimulationWorld, species: MonsterSpeciesId, at: Coord) {
    let id = w.spawn_monster_near(species, at).unwrap();
    let m = w.arena.actors.get_mut(id).unwrap();
    (m.coord, m.is_peaceful, m.is_tame, m.movement) = (at, false, false, 12);
}

/// Types `digits`; each key's refusal text.
fn count(s: &mut AgentSession, digits: &str) -> Vec<String> {
    let key = |c| command_for_key(c).unwrap();
    let text = |reply| match reply {
        Reply::Refused { message } => message,
        other => panic!("expected Refused, got {other:?}"),
    };
    digits
        .chars()
        .map(|c| text(s.command(key(c), &[])))
        .collect()
}

/// A `Done` reply's lines and whether the game is over.
fn done(reply: Reply) -> (Vec<String>, bool) {
    match reply {
        Reply::Done {
            messages,
            observation,
            ..
        } => (messages, observation.is_game_over),
        other => panic!("expected Done, got {other:?}"),
    }
}

fn turn(s: &AgentSession) -> u64 {
    s.get_observation().turn
}

#[test]
fn count_shows_count_text() {
    let mut s = AgentSession::new_with_world(world()).unwrap();
    // C get_count echoes "Count: %ld" from the second digit on, outside
    // the message history, and caps the count at LARGEST_INT.
    assert_eq!(count(&mut s, "20"), ["", "Count: 20"]);
    assert_eq!(
        count(&mut s, "199"),
        ["Count: 201", "Count: 2019", "Count: 20199"]
    );
    assert_eq!(count(&mut s, "9"), ["Count: 32767"]);
    assert!(s.messages().is_empty());
    let mut uk = AgentSession::new_with_world(world()).unwrap();
    uk.set_locale(Locale::Uk).unwrap();
    assert_eq!(count(&mut uk, "12"), ["", "Кількість: 12"]);
}

#[test]
fn count_20_search_runs_20_turns() {
    let mut w = world();
    w.level.set_tile(Coord::new_unchecked(13, 10), Tile::VWALL);
    let mut s = AgentSession::new_with_world(w).unwrap();
    let start = turn(&s);
    count(&mut s, "20");
    let (lines, over) = done(s.command(Command::Search, &[]));
    assert_eq!((lines, over), (Vec::<String>::new(), false));
    assert_eq!(turn(&s), start + 20);
    // The count is used up: one search, one turn.
    done(s.command(Command::Search, &[]));
    assert_eq!(turn(&s), start + 21);
    // "20l" walks until the wall: a move that takes no time ends it (C
    // rhack's reset_cmd_vars).
    count(&mut s, "20");
    done(s.command(Command::Move(Direction::East), &[]));
    assert_eq!(s.player_coord(), Some(Coord::new_unchecked(12, 10)));
    assert_eq!((turn(&s), s.world().moveloop.multi), (start + 23, 0));
}

#[test]
fn count_stops_when_monster_appears() {
    let mut w = world();
    monster(
        &mut w,
        MonsterSpeciesId::JACKAL,
        Coord::new_unchecked(13, 10),
    );
    let mut s = AgentSession::new_with_world(w).unwrap();
    let start = turn(&s);
    count(&mut s, "20");
    let (lines, over) = done(s.command(Command::Search, &[]));
    let stop = Messages::stop_searching(false, Locale::En);
    assert_eq!(lines.iter().filter(|l| *l == stop).count(), 1, "{lines:?}");
    assert!(!over && turn(&s) < start + 20);
    assert_eq!(s.world().moveloop.multi, 0);
}

#[test]
fn death_during_count_ends_once() {
    let mut w = world();
    w.arena.actors[w.player_id].hp = 1;
    // a jackal next to her whose bite lands: in C's turn a monster two
    // squares away steps up first, and the count stops (monster_nearby)
    // before it bites (T2)
    w.arena.actors[w.player_id].ac = 30;
    // not on the first move, which has "Do not pass Go." (end.c:1186)
    w.scheduler.turn = 10;
    monster(
        &mut w,
        MonsterSpeciesId::JACKAL,
        Coord::new_unchecked(11, 10),
    );
    let mut s = AgentSession::new_with_world(w).unwrap();
    count(&mut s, "20");
    let (lines, over) = done(s.command(Command::Search, &[]));
    let die = Messages::you_die(Locale::En);
    assert!(over);
    assert_eq!(lines.iter().filter(|l| *l == die).count(), 1, "{lines:?}");
    assert_eq!(lines.last().map(String::as_str), Some(die));
    // No further turn runs.
    let end = turn(&s);
    count(&mut s, "20");
    let (after, _) = done(s.command(Command::Search, &[]));
    assert!(after.is_empty() && turn(&s) == end, "{after:?}");
}

// F239. C: cmd.c parse, do_repeat: the count is not recorded, and one before `^A` repeats it
#[test]
fn a_count_before_the_repeat_key_repeats_the_command_so_often() {
    let mut s = AgentSession::new_with_world(world()).unwrap();
    count(&mut s, "20");
    done(s.command(Command::Search, &[]));
    let start = turn(&s);
    done(s.command(Command::Repeat, &[]));
    assert_eq!(turn(&s), start + 1);
    count(&mut s, "5");
    done(s.command(Command::Repeat, &[]));
    assert_eq!(turn(&s), start + 6);
    done(s.command(Command::Move(Direction::East), &[]));
    count(&mut s, "3");
    done(s.command(Command::Repeat, &[]));
    assert_eq!(s.player_coord().unwrap().x, HERE.x + 4);
}

/// `n` daggers in her pack, and their letter.
fn daggers(w: &mut SimulationWorld, n: u32) -> char {
    let mut dagger =
        nethacked_data::create_item_record(K::DAGGER, ItemLocation::Limbo, Buc::Uncursed);
    dagger.quantity = n;
    let id = w.arena.items.insert(dagger);
    let id = w.addinv_nomerge(id, &mut Vec::new());
    w.inv_letter(id)
}

// C: invent.c getobj, whose count is recorded with the letter
#[test]
fn a_count_at_the_prompt_is_repeated() {
    let mut w = world();
    let letter = daggers(&mut w, 9);
    let mut s = AgentSession::new_with_world(w).unwrap();
    let held = |s: &AgentSession| {
        let ids = s.world().arena.items_carried_by(s.world().player_id);
        ids.iter()
            .map(|i| s.world().arena.items[*i].quantity)
            .sum::<u32>()
    };
    let before = held(&s);
    done(s.command(Command::Drop, &[Answer::ItemCount(letter, 3)]));
    done(s.command(Command::Repeat, &[]));
    assert_eq!(held(&s), before - 6);
}

// F237. C: cmd.c rhack after `ECMD_CANCEL`: a prompt of the agent's that is escaped
#[test]
fn an_escaped_prompt_is_forgotten_but_not_that_of_eating() {
    let mut w = world();
    daggers(&mut w, 1);
    let mut s = AgentSession::new_with_world(w).unwrap();
    for (command, forgotten) in [
        (Command::Wield, true),
        (Command::Kick, true),
        (Command::Open, false),
        (Command::Travel, true),
        (Command::Fight, true),
        (Command::Cast, true),
    ] {
        done(s.command(Command::Search, &[]));
        let asks = matches!(s.command(command.clone(), &[]), Reply::Ask(_));
        if asks {
            s.command(command.clone(), &[Answer::Cancel]);
        }
        let start = turn(&s);
        // C: rhack puts the new command in the queue before it runs: the search is gone, and
        // one that was not forgotten runs again with its Escape, which takes no time
        let again = s.command(Command::Repeat, &[]);
        // (C's Norep says the line of an empty queue once)
        let nothing = matches!(&again, Reply::Done { messages, .. }
            if messages.iter().all(|m| m == "There is no command available to repeat."));
        assert_eq!(turn(&s), start, "{command:?}");
        assert_eq!(nothing, forgotten, "{command:?}");
    }
}
