//! M8: what the parity audit of 2026-12-26 found (F216 to F221), by C's own
//! lines, where no trace goes. The flags of `teleds` (F222) are in
//! `props/effects/tele_tests.rs`.

use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, Prop, WornMask};
use nethacked_sim::oracle::TapeMiss;
use nethacked_sim::progress::A_DEX;
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::Coord;

use crate::elements_tests::draw;
#[path = "support/made.rs"]
mod made;
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[allow(dead_code)]
#[path = "support/pack_hero.rs"]
mod pack_hero;
#[path = "support/walk.rs"]
mod walk;

use pack_hero::act;
use walk::{at, give, grant, room, spawn, HERO};

const EAST: Coord = Coord::new_unchecked(HERO.0 + 1, HERO.1);

/// The first draws of `action`, each answered with its highest.
fn draws(w: &SimulationWorld, action: &ActionAst) -> Vec<String> {
    let (mut tape, mut seen) = (Vec::new(), Vec::new());
    for _ in 0..8 {
        let mut w = w.clone();
        w.attach_soft_tape(tape.clone());
        let acts = || act(&mut w, action.clone());
        let Err(miss) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(acts)) else {
            break;
        };
        let miss = miss.downcast::<TapeMiss>().expect("a draw").rust;
        let call = miss.split(" at ").next().unwrap().to_string();
        let (name, sides) = call.trim_end_matches(')').split_once('(').unwrap();
        let sides: i64 = sides.parse().expect("one argument");
        tape.push(draw(name, &[sides], sides - i64::from(name == "rn2")));
        seen.push(call);
    }
    seen
}

// C: dokick.c kick_monster: a bulky suit makes a kick clumsy, by a draw that
// only a bulky suit and a hero who does not fumble cost
#[test]
fn a_bulky_suit_makes_a_kick_clumsy() {
    let kicks = |suit: K, fumbles: bool| {
        let mut w = room();
        w.progress.attr_base[A_DEX] = 18;
        spawn(&mut w, M::WOODLAND_ELF, EAST);
        let me = w.player_id;
        let suit = give(&mut w, me, suit);
        w.setworn(Some(suit), WornMask::W_ARM);
        if fumbles {
            grant(&mut w, Prop::Fumbling);
        }
        draws(&w, &ActionAst::Kick(EAST))
    };
    let follows = |seen: &[String], a: &str, b: &str| seen.windows(2).any(|s| s == [a, b]);
    let has = |seen: &[String], call: &str| seen.iter().any(|s| s == call);
    // 25 is above her dexterity: the kick is clumsy, one in three is avoided
    let plate = kicks(K::PLATE_MAIL, false);
    assert!(follows(&plate, "rnd(25)", "rn2(3)"), "{plate:?}");
    let leather = kicks(K::LEATHER_ARMOR, false);
    assert!(!has(&leather, "rnd(25)"), "{leather:?}");
    assert!(has(&leather, "rn2(4)"), "{leather:?}");
    let fumbling = kicks(K::PLATE_MAIL, true);
    assert!(!has(&fumbling, "rnd(25)"), "{fumbling:?}");
    assert!(!has(&fumbling, "rn2(4)"), "{fumbling:?}");
}
