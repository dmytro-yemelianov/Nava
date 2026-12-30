//! What stops the command `explore` of the comfort rules and what does not, and what it tells
//! when nothing is left.

use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M};
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::{Coord, Direction, TrapType};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

#[allow(dead_code)]
#[path = "support/bill.rs"]
mod bill;
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack.rs"]
mod pack;
#[path = "support/comfort.rs"]
mod support;
#[path = "support/walk.rs"]
mod walk;

use support::{explore, two_rooms};
use walk::{at, drop_at, put_hero, spawn};

const NOTHING_LEFT: &str = "There is nothing left here that you can walk to and explore.";

fn ends(said: &[String]) -> bool {
    said.iter().any(|l| l == NOTHING_LEFT)
}

fn seeded(seed: u64) -> SimulationWorld {
    let mut w = two_rooms();
    w.rng = ChaCha8Rng::seed_from_u64(seed);
    w
}

fn light_first_room(w: &mut SimulationWorld) {
    for x in 4..=11 {
        for y in 4..=9 {
            w.level.set_lit(at(x, y), true);
        }
    }
}

fn asleep(w: &mut SimulationWorld, species: M, c: Coord) {
    let mon = spawn(w, species, c);
    let m = &mut w.arena.actors[mon].mon;
    (m.mcanmove, m.mfrozen) = (false, 0);
    w.vision_recalc();
}

#[test]
fn a_monster_far_off_that_she_knows_of_does_not_hold_her() {
    let mut w = two_rooms();
    light_first_room(&mut w);
    asleep(&mut w, M::NEWT, at(10, 8));
    let turn = w.scheduler.turn;
    let said = explore(&mut w);
    assert_ne!(w.scheduler.turn, turn, "{said:?}");
    // it is told of as she comes near
    assert!(said[0].starts_with("In sight: a newt ("), "{said:?}");
    let turn = w.scheduler.turn;
    explore(&mut w);
    assert_eq!(
        w.scheduler.turn, turn,
        "beside it the choice is the player's"
    );
}

#[test]
fn she_walks_round_a_monster_that_hardly_moves() {
    let mut w = two_rooms();
    light_first_room(&mut w);
    asleep(&mut w, M::LICHEN, at(8, 8));
    let said = explore(&mut w);
    assert!(ends(&said), "{said:?}");
    assert!(!said.iter().any(|l| l.contains("lichen")), "{said:?}");
}

#[test]
fn a_sound_from_afar_does_not_stop_her() {
    let mut heard = 0;
    for seed in 0..200 {
        let mut w = seeded(seed);
        w.level.flags.nfountains = 1;
        let said = explore(&mut w);
        if said.iter().any(|l| l.starts_with("You hear")) {
            heard += 1;
            assert!(ends(&said), "seed {seed}: {said:?}");
        }
    }
    assert!(heard > 10, "{heard}");
}

#[test]
fn a_pet_that_does_not_give_way_does_not_stop_her() {
    let mut refused = 0;
    for seed in 0..200 {
        let mut w = seeded(seed);
        let pet = spawn(&mut w, M::KITTEN, at(11, 6));
        let cat = &mut w.arena.actors[pet];
        (cat.is_tame, cat.is_peaceful) = (true, true);
        w.vision_recalc();
        let said = explore(&mut w);
        if said.iter().any(|l| l.starts_with("You stop.")) {
            refused += 1;
            assert!(ends(&said), "seed {seed}: {said:?}");
        }
    }
    assert!(refused > 10, "{refused}");
}

#[test]
fn what_bars_the_way_is_named_with_its_place() {
    let mut w = two_rooms();
    pack::floor(&mut w, K::BOULDER, 1, at(20, 8));
    let mut said = Vec::new();
    for _ in 0..3 {
        said = explore(&mut w);
    }
    assert!(ends(&said), "{said:?}");
    let south = 8 - w.hero_coord().y;
    let want = format!("In the way: a boulder ({south} south).");
    assert!(said.contains(&want), "{said:?}");
}

#[test]
fn she_enters_a_shop_once_and_leaves_its_goods_unnamed() {
    let mut w = two_rooms();
    let shk = bill::shopkeeper(&mut w, at(32, 14));
    put_hero(&mut w, at(33, 12));
    bill::in_shop(&mut w, shk);
    put_hero(&mut w, at(6, 6));
    w.move_update(false);
    w.vision_recalc();
    for x in 31..=35 {
        drop_at(&mut w, at(x, 11), K::APPLE);
    }
    let mut all = Vec::new();
    for _ in 0..12 {
        let said = explore(&mut w);
        let done = ends(&said);
        all.extend(said);
        if done {
            break;
        }
    }
    assert!(ends(&all), "{all:?}");
    assert!(!all.iter().any(|l| l.contains("apple")), "{all:?}");
    let goods = all.iter().filter(|l| l.contains("the goods of a shop"));
    assert!(goods.count() <= 1, "{all:?}");
}

/// F262: C draws the trap's square before the trap acts.
#[test]
fn a_trap_that_takes_her_away_stays_on_her_map() {
    let mut far = 0;
    for seed in 0..40 {
        let mut w = seeded(seed);
        walk::set_trap(&mut w, at(7, 6), TrapType::Teleport);
        w.step_player_action(ActionAst::Move(Direction::East));
        assert_eq!(w.known_trap(at(7, 6)), Some(TrapType::Teleport));
        if w.hero_coord().x > 12 {
            far += 1;
            assert_eq!(w.remembered_glyph(at(7, 6)).map(|g| g.0), Some('^'));
        }
    }
    assert!(far > 5, "{far}");
}
