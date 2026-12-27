//! M8c R2: what the monsters, the levels and the shops still owed to C.

#[path = "support/asked.rs"]
mod asked;
#[path = "support/one_hero.rs"]
mod one_hero;

use nethacked_core::Reply;
use nethacked_data::{props::intrinsic::FROMOUTSIDE, MonsterSpeciesId as M, Prop};
use nethacked_sim::end::EndHow;
use nethacked_sim::question::{PendingQuestion, PositionPurpose};
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::{AttackType, BranchId, Coord, DamageType, Direction, Tile};

use crate::p1_pay_tests::{eshk, store};
use crate::shk_keeper_tests::said;
use crate::theft_tests::{attacker, heroine, lines, wait};

fn hp(w: &SimulationWorld) -> u32 {
    w.arena.actors[w.player_id].hp
}

// C: mhitu.c hitmu, uhitm.c mhitm_ad_tlpt: the touch's damage comes after `tele`
#[test]
fn a_touch_that_asks_where_to_hurts_after_the_answer() {
    let mut w = heroine();
    w.set_intrinsic(Prop::TeleportControl, FROMOUTSIDE);
    let imp = attacker(
        &mut w,
        M::QUANTUM_MECHANIC,
        AttackType::Claw,
        DamageType::Teleport,
    );
    let before = hp(&w);
    for _ in 0..40 {
        wait(&mut w);
        if w.pending_question().is_some() {
            break;
        }
    }
    assert!(w.pending_question().is_some(), "magic never negates it all");
    let asker = w.attack.asker.clone().expect("the rest of its turn waits");
    assert_eq!((asker.clone(), hp(&w)), (asker, before));
    let at = w.hero_coord();
    // her answer is taken after a save and a load of the state alone
    let saved = serde_json::to_string(&w.attack).expect("the state is written");
    w.attack = serde_json::from_str(&saved).expect("and read");
    w.step_player_action(ActionAst::Answer(Reply::Position(at)));
    assert!(w.pending_question().is_none() && w.attack.asker.is_none());
    assert!((1..=2).contains(&(before - hp(&w))), "{} {before}", hp(&w));
    assert!(w.arena.actors.contains_key(imp));
}

// C: allmain.c moveloop_core
#[test]
fn the_game_ends_at_a_billion_turns() {
    let mut w = one_hero::new(3);
    w.scheduler.turn = 999_999_999;
    let mut told = Vec::new();
    for _ in 0..3 {
        told.extend(lines(&w.step_player_action(ActionAst::Wait)));
        if w.ending.game.is_some() {
            break;
        }
    }
    assert!(
        told.iter().any(|l| l == "The dungeon capitulates."),
        "{told:?}"
    );
    let end = w.ending.game.as_ref().expect("the end");
    assert_eq!((end.how, end.turn), (EndHow::Escaped, 1_000_000_000));
}

// C: shk.c dopay
#[test]
fn two_keepers_in_sight_are_told_apart_by_the_square_she_picks() {
    let (mut w, shk) = store(100);
    let floor = Coord::new_unchecked(w.hero_coord().x + 1, w.hero_coord().y);
    let taken: Vec<Coord> = w.arena.actors.values().map(|m| m.coord).collect();
    let squares = (3..70).flat_map(|x| (2..19).map(move |y| Coord::new_unchecked(x, y)));
    let away = |c: &Coord| c.chebyshev_distance(w.hero_coord()) > 1;
    let mut far = squares.filter(|c| away(c) && w.cansee(*c) && !taken.contains(c));
    let (one, two) = (far.next().unwrap(), far.next().expect("squares in sight"));
    let mut other = w.arena.actors[shk].clone();
    other.coord = two;
    other.mon.m_id += 9_000;
    w.arena.actors[shk].coord = one; // C pays the one next to her
    w.arena.spawn_actor(other);
    eshk(&mut w, shk).robbed = 0;
    w.step_player_action(ActionAst::Pay);
    let Some(PendingQuestion::Position(q)) = &w.pending else {
        panic!("{:?}", w.pending);
    };
    assert_eq!(q.prompt, "Pay whom?");
    assert_eq!(
        (q.purpose, q.from),
        (
            PositionPurpose::PayWhom { one_by_one: false },
            w.hero_coord()
        )
    );
    let told = said(&w.step_player_action(ActionAst::Answer(Reply::Position(floor))));
    assert_eq!(told, ["There is no one there to receive your payment."]);
}

// C: sounds.c domonnoise: a guardian of another role has the sound of that role
#[test]
fn a_guardian_of_another_role_makes_the_noise_of_that_role() {
    let mut w = one_hero::new(11); // a hero who is no Samurai
    let hero = w.hero_coord();
    let at = Coord::new_unchecked(hero.x + 1, hero.y);
    w.level.set_tile(at, Tile::Room);
    let mut rec = nethacked_data::create_monster_record(M::ROSHI, at, &mut w.rng);
    rec.is_peaceful = true;
    w.arena.spawn_actor(rec);
    let told = lines(&w.step_player_action(ActionAst::Chat(Direction::East)));
    assert!(!told.is_empty());
    assert!(!told.iter().any(|l| l.contains("Nemesis")), "{told:?}");
}

// C: mon.c newcham, "mplayers are always given a title in the endgame"
#[test]
fn a_player_monster_of_the_endgame_loses_its_title_with_its_shape() {
    for (branch, want) in [
        (BranchId::ElementalPlanes, "Merlin"),
        (BranchId::DungeonsOfDoom, "Merlin the Wizard"),
    ] {
        let mut w = one_hero::new(11);
        let hero = w.hero_coord();
        let at = Coord::new_unchecked(hero.x + 1, hero.y);
        w.level.set_tile(at, Tile::Room);
        let mut rec = nethacked_data::create_monster_record(M::WIZARD, at, &mut w.rng);
        rec.mon.mgivenname = Some("Merlin the Wizard".into());
        let mon = w.arena.spawn_actor(rec);
        w.current_branch = branch;
        let newt = w
            .ruleset
            .monsters
            .iter()
            .position(|m| m.id == Some(M::NEWT));
        assert!(w.newcham(mon, newt, 0, false, &mut Vec::new()));
        let name = w.arena.actors[mon].mon.mgivenname.as_deref();
        assert_eq!(name, Some(want));
    }
}
