//! M8e E3: what the monster's move did otherwise than C (F242), and what comes after a question
//! asked inside it (F234).

use nethacked_arena::{ActorId, ActorSex, ActorSpecies};
use nethacked_core::Reply;
use nethacked_data::mondata::hides_under;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, Prop, WornMask};
use nethacked_sim::mon_types::MMove;
use nethacked_sim::question::PendingQuestion;
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::{AttackType, Buc, DamageType, MountState, TrapType};

use crate::theft_tests::{attacker, carry, heroine, lines};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

use walk::{at, drop_at, give, grant, room, set_trap, spawn, HERO};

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

// C: monmove.c dochug (`noattacks(mdat)`)
#[test]
fn a_shape_with_attacks_does_not_use_them_in_the_turn_it_got_them() {
    let mut bats = 0;
    for seed in 0..60 {
        let mut w = heroine();
        one_hero::dice(&mut w, seed);
        // a vampire bat that spits; the blob has no attack of its own
        let bat = attacker(&mut w, M::VAMPIRE_BAT, AttackType::Spit, DamageType::Blind);
        w.arena.actors.remove(bat);
        let blob = spawn(&mut w, M::ACID_BLOB, at(HERO.0 + 7, HERO.1));
        w.arena.actors[blob].mon.cham = Some(ActorSpecies::Vanilla(M::VAMPIRE.c_name().into()));
        for y in [HERO.1 - 1, HERO.1, HERO.1 + 1] {
            set_trap(&mut w, at(HERO.0 + 6, y), TrapType::Polymorph);
        }
        let mut events = Vec::new();
        w.dochugw(blob, true, &mut events);
        let shape = w.ruleset.monster_for_actor(&w.arena.actors[blob]).unwrap();
        bats += u32::from(shape.id == Some(M::VAMPIRE_BAT));
        assert!(!lines(&events).iter().any(|l| l.contains("spit")), "{seed}");
    }
    assert!(bats > 10, "{bats}");
}

fn tame(w: &mut SimulationWorld, mon: ActorId) {
    w.newedog(mon);
    w.initedog(mon, true);
}

// C: monmove.c postmov (`ptr`)
#[test]
fn a_pet_made_a_snake_by_the_blow_it_provoked_does_not_hide_at_once() {
    let mut snakes = 0;
    for seed in 0..2500 {
        let mut w = heroine();
        one_hero::dice(&mut w, seed);
        let engineer = M::GENETIC_ENGINEER;
        let foe = attacker(&mut w, engineer, AttackType::Claw, DamageType::Polymorph);
        (w.arena.actors[foe].hp, w.arena.actors[foe].level) = (900, 1);
        let lair = at(HERO.0 + 2, HERO.1);
        drop_at(&mut w, lair, K::PLATE_MAIL);
        let dog = spawn(&mut w, M::LARGE_DOG, lair);
        tame(&mut w, dog);
        (w.arena.actors[dog].hp, w.arena.actors[dog].level) = (200, 20);
        if w.m_move(dog, false, &mut Vec::new()) != MMove::Done {
            continue;
        }
        let Some(m) = w.arena.actors.get(dog) else {
            continue;
        };
        if w.ruleset.monster_for_actor(m).is_some_and(hides_under) && m.coord == lair {
            snakes += 1;
            assert!(!m.mon.mundetected, "{seed}");
        }
    }
    assert!(snakes > 3, "{snakes}");
}

/// A pet garter snake beside her, armor on every square around, whose bite `ad` asks her something; she causes
/// conflict and controls her teleports. The world once a
/// question of its move waits.
fn bitten_by_her_snake(seed: u64) -> Option<(SimulationWorld, ActorId)> {
    let mut w = heroine();
    one_hero::dice(&mut w, seed);
    let snake = attacker(
        &mut w,
        M::GARTER_SNAKE,
        AttackType::Bite,
        DamageType::Teleport,
    );
    tame(&mut w, snake);
    w.arena.actors[snake].level = 1; // it does not resist her conflict
    let hero = &mut w.arena.actors[w.player_id];
    (hero.hp, hero.max_hp) = (900, 900);
    for (x, y) in (0..9).map(|i| (HERO.0 + i % 3 - 1, HERO.1 + i / 3 - 1)) {
        if (x, y) != HERO {
            drop_at(&mut w, at(x, y), K::PLATE_MAIL);
        }
    }
    grant(&mut w, Prop::Conflict);
    grant(&mut w, Prop::TeleportControl);
    for _ in 0..30 {
        w.arena.actors[snake].mon.mundetected = false;
        w.step_menu_requested(ActionAst::Wait);
        if w.pending_question().is_none() {
            continue;
        }
        if serde_json::to_value(&w.attack.asker).unwrap()["moving"] == "Done" {
            return Some((w, snake));
        }
        // it asked in phase four: she stays where she is
        let here = w.hero_coord();
        w.step_player_action(ActionAst::Answer(Reply::Position(here)));
    }
    None
}

// F234. C: monmove.c m_move, postmov
#[test]
fn a_pet_that_asks_hides_after_the_answer_only() {
    let (mut asked, mut hid) = (0, 0);
    for seed in 0..120 {
        let Some((mut w, snake)) = bitten_by_her_snake(seed) else {
            continue;
        };
        let rest = serde_json::to_value(&w.attack.asker).unwrap();
        asked += 1;
        assert!(rest["pet"].is_object(), "{rest}");
        assert!(!w.arena.actors[snake].mon.mundetected, "{seed}");
        // the answer comes after a save and a load of the state alone
        w.attack = serde_json::from_str(&serde_json::to_string(&w.attack).unwrap()).unwrap();
        w.step_player_action(ActionAst::Answer(Reply::Position(at(8, 6))));
        assert!(w.pending_question().is_none() && w.attack.asker.is_none());
        hid += u32::from(w.arena.actors[snake].mon.mundetected);
    }
    assert!(asked > 5 && hid > 0, "{asked} {hid}");
}

// F234. C: uhitm.c mhitm_knockback. The trap makes the pony a thing nobody rides, and she lands
// on a teleporter.
#[test]
fn a_steed_that_loses_her_in_its_flight_is_stunned_after_the_answer_only() {
    let (mut asked, mut again, mut landed) = (0, 0, 0);
    for seed in 0..400 {
        let mut w = heroine();
        one_hero::dice(&mut w, seed);
        grant(&mut w, Prop::TeleportControl);
        let hero = &mut w.arena.actors[w.player_id];
        (hero.hp, hero.max_hp) = (900, 900);
        let giant = attacker(&mut w, M::HILL_GIANT, AttackType::Claw, DamageType::Phys);
        let pony = spawn(&mut w, M::PONY, at(HERO.0, HERO.1));
        tame(&mut w, pony);
        let saddle = give(&mut w, pony, K::SADDLE);
        w.arena.items[saddle].obj.owornmask = WornMask::W_SADDLE.bits();
        w.arena.items[saddle].buc = Buc::Cursed;
        w.arena.actors[pony].mon.misc_worn_check |= WornMask::W_SADDLE.bits();
        w.hero.mount = Some(MountState { steed_id: pony });
        for (x, y) in (0..9).map(|i| (HERO.0 + i % 3 - 2, HERO.1 + i / 3 - 1)) {
            set_trap(&mut w, at(x, y), TrapType::Teleport);
        }
        set_trap(&mut w, at(HERO.0 - 1, HERO.1), TrapType::Polymorph);
        w.step_menu_requested(ActionAst::Wait);
        let rest = serde_json::to_value(&w.attack.asker).unwrap();
        if rest["steed"].is_null() {
            continue;
        }
        asked += 1;
        w.arena.actors[pony].mon.mstun = false; // `mhurtle` stunned it already
        let in_flight = w.arena.actors[pony].species.clone();
        w.attack = serde_json::from_str(&serde_json::to_string(&w.attack).unwrap()).unwrap();
        let to = at(HERO.0 + 6, HERO.1 + 3);
        w.step_player_action(ActionAst::Answer(Reply::Position(to)));
        assert_eq!(w.hero_coord(), to);
        again += u32::from(w.arena.actors[pony].mon.mstun);
        assert!(w.arena.actors[giant].hp > 0);
        // C: dothrow.c mhurtle. The flight ends after the answer: the trap has it once more
        landed += u32::from(w.arena.actors[pony].species != in_flight);
    }
    assert!(asked > 4 && (1..asked).contains(&again), "{asked} {again}");
    assert!(landed > 0, "{asked} {landed}");
}

// C: mhitu.c doseduce, monmove.c dochugw
#[test]
fn a_demon_that_asks_for_a_second_piece_keeps_the_rest_of_its_turn() {
    let mut twice = 0;
    for seed in 0..60 {
        let mut w = heroine();
        one_hero::dice(&mut w, seed);
        let (species, at) = (M::AMOROUS_DEMON, AttackType::Claw);
        let demon = attacker(&mut w, species, at, DamageType::SeduceSex);
        w.arena.actors[demon].sex = Some(ActorSex::Male);
        let worn = [
            (K::CLOAK_OF_PROTECTION, WornMask::W_ARMC),
            (K::HIGH_BOOTS, WornMask::W_ARMF),
        ];
        for (kind, mask) in worn {
            let piece = carry(&mut w, kind, false);
            w.setworn(Some(piece), mask);
        }
        w.step_menu_requested(ActionAst::Wait);
        let Some(PendingQuestion::Monster(first)) = w.pending.clone() else {
            continue;
        };
        assert!(first.resume.chugw.is_some());
        w.step_player_action(ActionAst::Answer(Reply::No));
        if let Some(PendingQuestion::Monster(next)) = &w.pending {
            twice += 1;
            assert_eq!(next.resume, first.resume, "{seed}");
        }
    }
    assert!(twice > 3, "{twice}");
}
