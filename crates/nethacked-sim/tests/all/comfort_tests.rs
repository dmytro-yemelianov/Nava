//! The comfort rules (`mechanics.toml`, `[comfort]`), and that a game without them has none.

use std::collections::BTreeSet;
use std::sync::Arc;

use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M};
use nethacked_dungeon::DungeonLevel;
use nethacked_sim::ecmd::Typed;
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::{Coord, Direction, DoorState, Tile, COLNO, ROWNO};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack.rs"]
mod pack;
#[path = "support/walk.rs"]
mod walk;

use walk::{at, drop_at, room, spawn};

const NOTHING_LEFT: &str = "There is nothing left here that you can walk to and explore.";

fn comfort(w: &mut SimulationWorld) {
    let mut rules = (*w.ruleset).clone();
    let c = &mut rules.mechanics.comfort;
    (c.explore, c.free_journey_to_nowhere) = (true, true);
    (c.push_boulders_by_count, c.gold_at_journeys_end) = (true, true);
    w.ruleset = Arc::new(rules);
    w.moveloop.debug_mongen = true; // C iflags.debug_mongen: no monster comes
}

/// Two dark rooms, the hero in the first, and a corridor with a bend between them.
fn two_rooms() -> SimulationWorld {
    let mut w = room();
    comfort(&mut w);
    w.level = DungeonLevel::new_solid(Tile::Stone);
    for (xs, ys) in [(5..=10, 5..=8), (30..=36, 10..=14)] {
        for x in xs {
            for y in ys.clone() {
                w.level.set_tile(at(x, y), Tile::Room);
            }
        }
    }
    for x in 11..=20 {
        w.level.set_tile(at(x, 6), Tile::Corr);
    }
    for y in 7..=12 {
        w.level.set_tile(at(20, y), Tile::Corr);
    }
    for x in 21..=29 {
        w.level.set_tile(at(x, 12), Tile::Corr);
    }
    walk::put_hero(&mut w, at(6, 6));
    w.vision_recalc();
    w
}

fn explore(w: &mut SimulationWorld) -> Vec<String> {
    pack::act(w, ActionAst::Explore)
}

fn counted_east(w: &mut SimulationWorld, count: u32) {
    let east = ActionAst::Move(Direction::East);
    w.count_command(Typed::Action(east.clone()), count);
    w.step_player_action(east);
    while let Some(Typed::Action(again)) = w.counted_again() {
        w.step_player_action(again);
    }
}

#[test]
fn the_original_rules_have_no_command_to_explore() {
    let mut w = room();
    let turn = w.scheduler.turn;
    let said = explore(&mut w);
    assert_eq!(said, ["These rules have no command to explore."]);
    assert_eq!((w.hero_coord(), w.scheduler.turn), (at(20, 10), turn));
}

#[test]
fn she_explores_until_nothing_is_left() {
    let mut w = two_rooms();
    assert_eq!(explore(&mut w), [NOTHING_LEFT]);
    let floor = |c: &Coord| matches!(w.level.get_tile(*c), Tile::Room | Tile::Corr);
    let all = (1..COLNO).flat_map(|x| (0..ROWNO).map(move |y| at(x, y)));
    let unseen: Vec<_> = all
        .filter(floor)
        .filter(|&c| w.level.seenv(c) == 0)
        .collect();
    assert_eq!(unseen, []);
    let turn = w.scheduler.turn;
    assert!(turn >= 25, "each step takes its time: {turn}");
    assert_eq!(explore(&mut w), [NOTHING_LEFT]);
    assert_eq!(w.scheduler.turn, turn, "to find nothing takes none");
}

#[test]
fn a_thing_that_comes_in_sight_stops_her_and_is_named_once() {
    let mut w = two_rooms();
    drop_at(&mut w, at(20, 12), K::APPLE);
    let said = explore(&mut w);
    assert_eq!(said, ["Found: an uncursed apple."]);
    assert_ne!(w.hero_coord(), at(20, 12));
    assert_eq!(explore(&mut w), [NOTHING_LEFT]);
}

#[test]
fn a_hostile_monster_stops_her_and_a_peaceful_one_does_not() {
    let mut w = two_rooms();
    let foe = spawn(&mut w, M::NEWT, at(8, 7));
    w.vision_recalc();
    let turn = w.scheduler.turn;
    assert_eq!(explore(&mut w), ["In sight: a newt."]);
    assert_eq!((w.hero_coord(), w.scheduler.turn), (at(6, 6), turn));
    w.arena.actors[foe].is_peaceful = true;
    assert_ne!(explore(&mut w), ["In sight: a newt."]);
    assert_ne!(w.scheduler.turn, turn);
}

#[test]
fn a_blind_hero_does_not_explore() {
    let mut w = two_rooms();
    walk::grant(&mut w, nethacked_data::Prop::Blinded);
    let turn = w.scheduler.turn;
    let said = explore(&mut w);
    assert_eq!(said, ["You are in no state to explore."]);
    assert_eq!(w.scheduler.turn, turn);
}

#[test]
fn closed_doors_are_left_to_the_player() {
    let mut w = two_rooms();
    let door = Tile::Door {
        state: DoorState::Closed,
        trapped: false,
    };
    w.level.set_tile(at(20, 9), door.clone());
    w.vision_recalc();
    let said = explore(&mut w);
    let want = "Only what is behind closed doors is left. One is beside you.";
    assert_eq!(said, [want]);
    assert_eq!(w.hero_coord(), at(20, 8));
    assert_eq!(*w.level.get_tile(at(20, 9)), door);
}

#[test]
fn she_picks_up_gold_on_her_way_and_keeps_the_goal_of_her_journeys() {
    let mut w = two_rooms();
    pack::floor(&mut w, K::GOLD_PIECE, 40, at(33, 12));
    w.move_ctx.travelcc = (7, 7);
    let said = explore(&mut w);
    assert!(said[0].contains("40 gold pieces"), "{said:?}");
    assert_eq!(w.hero_coord(), at(33, 12));
    assert_eq!(w.move_ctx.travelcc, (7, 7));
}

#[test]
fn a_journey_picks_up_gold_at_its_end_and_only_gold() {
    for on in [false, true] {
        let mut w = room();
        if on {
            comfort(&mut w);
        }
        pack::floor(&mut w, K::GOLD_PIECE, 40, at(9, 9));
        drop_at(&mut w, at(9, 9), K::APPLE);
        w.step_player_action(ActionAst::Travel(at(9, 9)));
        let left: BTreeSet<_> = (w.arena.items_at_floor(at(9, 9)).into_iter())
            .filter_map(|id| w.otyp(id))
            .collect();
        assert_eq!(left.contains(&K::GOLD_PIECE), !on);
        assert!(left.contains(&K::APPLE));
    }
}

#[test]
fn a_journey_that_finds_no_way_takes_a_turn_only_in_the_original() {
    for on in [false, true] {
        let mut w = room();
        if on {
            comfort(&mut w);
        }
        w.moveloop.debug_mongen = true;
        // walled in, with the goal behind the wall
        for x in 19..=21 {
            for y in 9..=11 {
                if (x, y) != walk::HERO {
                    w.level.set_tile(at(x, y), Tile::Stone);
                }
            }
        }
        w.vision_recalc();
        let turn = w.scheduler.turn;
        let said = pack::act(&mut w, ActionAst::Travel(at(8, 6)));
        assert_eq!(w.hero_coord(), at(20, 10));
        assert_eq!(w.scheduler.turn == turn, on, "{said:?}");
        let told = said.iter().any(|l| l == "You know of no way there.");
        assert_eq!(told, on, "{said:?}");
    }
}

#[test]
fn a_count_goes_on_after_a_boulder_only_in_the_comfort_rules() {
    for (on, end) in [(false, 21), (true, 25)] {
        let mut w = room();
        if on {
            comfort(&mut w);
        }
        w.moveloop.debug_mongen = true;
        pack::floor(&mut w, K::BOULDER, 1, at(21, 10));
        counted_east(&mut w, 5);
        assert_eq!(w.hero_coord(), at(end, 10));
        let boulder = w.arena.items_at_floor(at(end + 1, 10));
        assert_eq!(boulder.len(), 1);
    }
}

#[test]
fn a_boulder_that_stays_ends_the_count() {
    let mut w = room();
    comfort(&mut w);
    pack::floor(&mut w, K::BOULDER, 1, at(28, 10));
    walk::put_hero(&mut w, at(27, 10));
    counted_east(&mut w, 9);
    // it stops at the rock; she has nothing in her pack and squeezes in beside it
    assert_eq!(w.arena.items_at_floor(at(30, 10)).len(), 1);
    assert_eq!((w.hero_coord(), w.moveloop.multi), (at(30, 10), 0));
}

/// On the first level of many games the command comes to its end, whatever stops it on the way.
#[test]
fn exploring_a_real_level_ends() {
    let (mut finished, mut turns) = (0, 0);
    for seed in 1..=60 {
        let mut w = one_hero::new(seed);
        comfort(&mut w);
        w.vision_recalc();
        let mut calls = 0;
        loop {
            // what stands in her way is not the matter here
            let me = w.player_id;
            w.arena.actors.retain(|id, _| id == me);
            w.arena.actors[me].hp = w.arena.actors[me].max_hp;
            let before = (w.hero_coord(), w.scheduler.turn);
            let said = explore(&mut w);
            calls += 1;
            assert!(calls < 80, "seed {seed}: {said:?} at {before:?}");
            if w.pending_question().is_some() || w.hero_coord() == before.0 {
                let ends = said
                    .iter()
                    .any(|l| l == NOTHING_LEFT || l.starts_with("Only what"));
                finished += usize::from(ends);
                turns += w.scheduler.turn;
                break;
            }
        }
    }
    assert!(finished >= 50, "{finished} of 60 levels explored");
    assert!(turns > 60 * 100, "she walked them: {turns} turns");
}
