//! M9 E3: what the monster's move did otherwise than C (F242), and what comes after a question
//! asked inside it (F234).

use nethacked_data::MonsterSpeciesId as M;

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

use walk::{at, room, spawn};

// C: monmove.c m_move_aggress
#[test]
fn a_defender_that_strikes_back_never_owes_movement() {
    for (before, after) in [(6, 0), (12, 0), (24, 12)] {
        let mut paid = 0;
        for seed in 0..60 {
            let mut w = room();
            one_hero::dice(&mut w, seed);
            let wolf = spawn(&mut w, M::WOLF, at(10, 10));
            let ogre = spawn(&mut w, M::OGRE, at(11, 10));
            w.arena.actors[ogre].movement = before;
            let _ = w.m_move_aggress(wolf, at(11, 10), &mut Vec::new());
            let left = w.arena.actors[ogre].movement;
            assert!(left == before || left == after, "{before} {left}");
            paid += u32::from(left == after);
        }
        assert!(paid > 0, "{before}");
    }
}
