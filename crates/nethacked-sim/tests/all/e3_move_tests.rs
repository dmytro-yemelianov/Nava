//! M9 E3: what the monster's move did otherwise than C (F242), and what comes after a question
//! asked inside it (F234).

use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, Prop};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

use walk::{at, give, grant, room, spawn, HERO};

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

// C: monmove.c dochug
#[test]
fn conflict_asks_nothing_of_a_peaceful_one_that_has_done_its_move() {
    let draws = |conflict: bool| {
        let mut w = room();
        one_hero::dice(&mut w, 1);
        if conflict {
            grant(&mut w, Prop::Conflict);
        }
        let dwarf = spawn(&mut w, M::DWARF, at(HERO.0 + 1, HERO.1));
        w.arena.actors[dwarf].is_peaceful = true;
        w.arena.actors[dwarf].mon.meating = 5; // `m_move`: MMOVE_DONE
        let before = w.rng.get_word_pos();
        w.dochugw(dwarf, true, &mut Vec::new());
        assert_eq!(w.arena.actors[dwarf].mon.meating, 4);
        w.rng.get_word_pos() - before
    };
    assert_eq!(draws(true), draws(false));
}

// C: monmove.c dochug
#[test]
fn a_leprechaun_beside_a_purse_steals_and_does_not_step_aside() {
    for (purse, steps) in [(100, false), (0, true)] {
        let mut left = 0;
        for seed in 0..40 {
            let mut w = room();
            one_hero::dice(&mut w, seed);
            w.player_gold = purse;
            let beside = at(HERO.0 + 1, HERO.1);
            let thief = spawn(&mut w, M::LEPRECHAUN, beside);
            // richer than she is, it would step away
            let gold = give(&mut w, thief, K::GOLD_PIECE);
            w.arena.items[gold].quantity = 1000;
            w.dochugw(thief, true, &mut Vec::new());
            let robbed = w.player_gold < purse; // then it teleports away
            left += u32::from(!robbed && w.arena.actors[thief].coord != beside);
        }
        assert_eq!(left > 0, steps, "{purse}: {left}");
    }
}
