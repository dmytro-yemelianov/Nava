//! Automatic pickup and what the hero is told of the ground (M8b P1).

use nethacked_arena::{HowLost, ItemId};
use nethacked_core::Reply;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, PetType, WornMask};
use nethacked_sim::question::PendingQuestion;
use nethacked_sim::world::Stream;
use nethacked_sim::{ActionAst, GameEvent, Ruleset, RulesetRef, SimulationWorld};
use nethacked_types::{Coord, Direction, MountState, Tile, TrapType};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

use crate::p1_pay_tests::store;
use crate::y1_form_tests::in_form;
use walk::{at, drop_at, give, room, set_trap, spawn, HERO};

fn east() -> Coord {
    at(HERO.0 + 1, HERO.1)
}

fn lines(events: &[GameEvent]) -> Vec<String> {
    let text = |e: &GameEvent| match e {
        GameEvent::LogMessage { text } => Some(text.clone()),
        _ => None,
    };
    events.iter().filter_map(text).collect()
}

fn step(w: &mut SimulationWorld, dir: Direction) -> Vec<String> {
    lines(&w.step_player_action(ActionAst::Move(dir)))
}

/// The options of `set`, with commas between them.
fn options(w: &mut SimulationWorld, set: &str) {
    for text in set.split(',') {
        let out = w.set_option(text);
        assert!(out.accepted, "{text}: {:?}", out.messages);
    }
}

fn mine(w: &SimulationWorld, obj: ItemId) -> bool {
    w.invent().contains(&obj)
}

/// She steps onto an apple lost as `how`, with the options of `set`: whether she has it now.
fn takes(set: &str, how: HowLost) -> bool {
    let mut w = room();
    options(&mut w, set);
    let apple = drop_at(&mut w, east(), K::APPLE);
    w.arena.items[apple].obj.how_lost = how;
    step(&mut w, Direction::East);
    mine(&w, apple)
}

// C: pickup.c pickup, autopick_testobj
#[test]
fn autopickup_takes_what_the_options_say_of_how_it_was_lost() {
    use HowLost::*;
    for (set, how, taken) in [
        ("!autopickup", None, false),
        ("autopickup", None, true),
        ("autopickup", Dropped, false),
        ("autopickup,!dropped_nopick", Dropped, true),
        ("autopickup,!dropped_nopick", Exploding, false),
        ("autopickup,pickup_types:$", Stolen, true),
        ("autopickup,pickup_types:$,!pickup_stolen", Stolen, false),
        ("autopickup,pickup_types:$", Thrown, true),
        ("autopickup,pickup_types:$,!pickup_thrown", Thrown, false),
    ] {
        assert_eq!(takes(set, how), taken, "{set} {how:?}");
    }
}

// C: pickup.c pickup, notake
#[test]
fn a_form_that_cannot_take_only_looks() {
    let mut w = in_form(M::LICHEN, (20, 20));
    w.options.autopickup = true;
    let from = w.hero_coord();
    let to = at(from.x + 1, from.y);
    let apple = drop_at(&mut w, to, K::APPLE);
    let said = step(&mut w, Direction::East);
    assert!(!mine(&w, apple) && w.hero_coord() == to);
    let unable = |l: &String| l.contains("incapable of picking");
    assert!(said.iter().any(unable), "{said:?}");
}

// C: pickup.c autopick_testobj
#[test]
fn a_shops_goods_stay_and_her_own_things_do_not() {
    for (own, taken) in [(false, false), (true, true)] {
        let (mut w, _) = store(0);
        w.options.autopickup = true;
        let from = w.hero_coord();
        use Direction::{East, North, South, West};
        let free = |c: &Coord| w.clone().costly_spot(*c) && w.arena.items_at_floor(*c).is_empty();
        let next = [East, North, South, West].map(|dir| (dir, from.step(dir).unwrap()));
        let (dir, to) = *next.iter().find(|n| free(&n.1)).expect("a free square");
        let apple = drop_at(&mut w, to, K::APPLE);
        w.arena.items[apple].obj.no_charge = own;
        step(&mut w, dir);
        assert_eq!(w.hero_coord(), to);
        assert_eq!(mine(&w, apple), taken);
    }
}

// C: hack.c cannot_push
#[test]
fn an_unskilled_giant_on_a_steed_would_pick_the_boulder_up() {
    for (on, word) in [(true, "pick up"), (false, "push aside")] {
        let mut w = in_form(M::HILL_GIANT, (40, 40));
        w.options.autopickup = on;
        let here = w.hero_coord();
        let pony = spawn(&mut w, M::PONY, here);
        w.tamedog(pony, None, false, &mut Vec::new());
        let saddle = give(&mut w, pony, K::SADDLE);
        w.arena.items[saddle].obj.owornmask = WornMask::W_SADDLE.bits();
        w.arena.actors[pony].mon.misc_worn_check |= WornMask::W_SADDLE.bits();
        w.hero.mount = Some(MountState { steed_id: pony });
        drop_at(&mut w, at(here.x + 1, here.y), K::BOULDER);
        w.level.set_tile(at(here.x + 2, here.y), Tile::Stone);
        let said = step(&mut w, Direction::East);
        let want = format!("You aren't skilled enough to {word} the boulder from");
        assert!(said.iter().any(|l| l.starts_with(&want)), "{said:?}");
    }
}

/// She steps with 90 rocks onto a plate mail that lies on `trap`, and answers the question of
/// the load with `reply`: what was said before it, and after it, and the turns it took.
fn heavy_on(trap: TrapType, reply: Reply) -> (Vec<String>, Vec<String>, u64, bool) {
    let mut w = room();
    let hero = w.player_id;
    let rocks = give(&mut w, hero, K::ROCK);
    w.arena.items[rocks].quantity = 90;
    w.arena.items[rocks].weight = 900;
    options(&mut w, "autopickup,pickup_burden:u");
    let mail = drop_at(&mut w, east(), K::PLATE_MAIL);
    set_trap(&mut w, east(), trap);
    let turn = w.scheduler.turn;
    let before = step(&mut w, Direction::East);
    assert!(
        matches!(w.pending, Some(PendingQuestion::Lift(_))),
        "{before:?}"
    );
    assert_eq!(w.scheduler.turn, turn, "the step waits for the answer");
    let after = lines(&w.step_player_action(ActionAst::Answer(reply)));
    (before, after, w.scheduler.turn - turn, mine(&w, mail))
}

// C: hack.c spoteffects
#[test]
fn the_question_of_the_load_stands_before_a_trap_and_after_a_pit() {
    let has = |said: &[String], text: &str| said.iter().any(|l| l.contains(text));
    for (reply, taken) in [(Reply::Yes, true), (Reply::No, false)] {
        let (before, after, turns, has_it) = heavy_on(TrapType::Arrow, reply.clone());
        assert!(
            !has(&before, "arrow") && has(&after, "An arrow shoots"),
            "{after:?}"
        );
        assert!(turns > 0 && has_it == taken);
        let (before, after, turns, has_it) = heavy_on(TrapType::Pit, reply);
        assert!(has(&before, "into a pit") && !has(&after, "into a pit"));
        assert!(turns > 0 && has_it == taken);
    }
}

// C: allmain.c maybe_do_tutorial, moveloop: `mention_decor` holds once the tutorial is refused
#[test]
fn a_new_game_tells_of_the_ground_only_when_she_comes_back_to_it() {
    for (set, told) in [("mention_decor,autopickup", true), ("autopickup", false)] {
        let mut stream = Stream::from(7);
        assert!(stream.start.set(set).accepted);
        let config = nethacked_data::CharacterConfig {
            pettype: PetType::None,
            ..Default::default()
        };
        let (ruleset, of) = (Ruleset::vanilla(), RulesetRef::vanilla());
        let mut w = SimulationWorld::new_with_character_and_ruleset(stream, config, ruleset, of);
        let stairs = "There is a staircase up out of the dungeon here.";
        let mut said = lines(&w.start_session(0));
        while w.pending_question().is_some() {
            said.extend(lines(&w.step_player_action(ActionAst::Answer(Reply::No))));
        }
        assert!(said.iter().all(|l| l != stairs), "{said:?}");

        let here = w.hero_coord();
        let ways = [
            (Direction::East, Direction::West),
            (Direction::West, Direction::East),
            (Direction::North, Direction::South),
            (Direction::South, Direction::North),
        ];
        let open = |(dir, _): &(Direction, Direction)| {
            here.step(*dir).is_some_and(|to| w.level.is_passable(to))
        };
        let (away, back) = ways.into_iter().find(open).expect("a way from the stairs");
        w.step_player_action(ActionAst::Move(away));
        let said = lines(&w.step_player_action(ActionAst::Move(back)));
        assert_eq!(w.hero_coord(), here);
        assert_eq!(said.iter().any(|l| l == stairs), told, "{said:?}");
    }
}
