//! The questions of `paranoid_confirmation`, of the gloves and of the debug mode (M8b W2).

use nethacked_arena::CorpseSpecies;
use nethacked_core::{HungerState, Reply};
use nethacked_data::{ItemKindId as K, MonsterSpeciesId, WornMask};
use nethacked_sim::end::{EndHow, Killer};
use nethacked_sim::options::PlayMode;
use nethacked_sim::question::QuestionKind;
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::{Direction, Skill, Tile, TrapType};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack.rs"]
mod pack;
#[path = "support/walk.rs"]
mod walk;

use pack::{act, carry, lines};
use walk::{at, room, HERO};

const EAST: ActionAst = ActionAst::Move(Direction::East);

fn hero(paranoia: &str) -> SimulationWorld {
    let mut w = room();
    let set = w.set_option(&format!("paranoid_confirmation:{paranoia}"));
    assert!(set.accepted, "{paranoia}");
    w
}

fn debug_hero() -> SimulationWorld {
    let mut w = room();
    w.play_mode = PlayMode::Debug;
    w
}

fn asked(w: &SimulationWorld) -> (String, Option<QuestionKind>) {
    let q = w.pending_question();
    q.map_or(Default::default(), |q| (q.text, Some(q.kind)))
}

fn answer(w: &mut SimulationWorld, reply: Reply) -> Vec<String> {
    lines(&w.step_player_action(ActionAst::Answer(reply)))
}

fn word(w: &mut SimulationWorld, text: &str) -> Vec<String> {
    answer(w, Reply::Text(text.into()))
}

fn wear(w: &mut SimulationWorld, kind: K, mask: WornMask) -> nethacked_arena::ItemId {
    let id = carry(w, kind, 1);
    w.setworn(Some(id), mask);
    id
}

// C: hack.c avoid_moving_on_trap; cmd.c paranoid_ynq
#[test]
fn a_seen_trap_is_asked_about_in_words_only_under_confirm() {
    let next = at(HERO.0 + 1, HERO.1);
    for (paranoia, kind) in [
        ("Confirm trap", Some(QuestionKind::Text)),
        ("trap", Some(QuestionKind::YesNo)),
        ("pray", None),
    ] {
        let mut w = hero(paranoia);
        walk::set_trap(&mut w, next, TrapType::SleepingGas);
        w.level.traps.get_mut(&next).unwrap().tseen = true;
        w.step_player_action(EAST);
        let (text, how) = asked(&w);
        assert_eq!(how, kind, "{paranoia}: {text}");
        if kind == Some(QuestionKind::Text) {
            assert_eq!(text, "Really step onto that sleeping gas trap? [yes|no]");
            word(&mut w, "no");
        }
        assert_eq!(w.hero_coord() == next, kind.is_none(), "{paranoia}");
    }
}

// C: hack.c swim_move_danger
#[test]
fn without_swim_nothing_stops_her_at_the_water() {
    let next = at(HERO.0 + 1, HERO.1);
    for (paranoia, stops) in [("swim", true), ("pray", false)] {
        let mut w = hero(paranoia);
        w.level.set_tile(next, Tile::Pool);
        w.vision_recalc();
        w.update_memory();
        let told = act(&mut w, EAST).join("  ");
        assert_eq!(told.contains("avoid"), stops, "{paranoia}: {told}");
        assert_eq!(told.contains("You fall into the pool"), !stops, "{told}");
    }
}

// C: eat.c lesshungry
#[test]
fn a_full_hero_is_asked_to_go_on_in_words_only_under_eating() {
    for (paranoia, kind) in [("eat", QuestionKind::Text), ("pray", QuestionKind::YesNo)] {
        let mut w = hero(paranoia);
        (w.player_nutrition, w.uhs) = (1450, HungerState::Satiated);
        let food = carry(&mut w, K::FOOD_RATION, 1);
        w.step_player_action(ActionAst::Eat(0));
        for _ in 0..10 {
            if w.pending_question().is_none() {
                w.step_player_action(ActionAst::Wait);
            }
        }
        let (text, how) = asked(&w);
        assert!(text.starts_with("Continue eating?"), "{paranoia}: {text}");
        assert_eq!(how, Some(kind), "{paranoia}");
        word(&mut w, "n");
        if kind == QuestionKind::Text {
            assert!(w.arena.items.contains_key(food), "she stopped");
        }
    }
}

// C: do_wear.c better_not_take_that_off
#[test]
fn gloves_stay_on_over_a_petrifying_corpse_without_the_whole_word() {
    for (typed, off) in [("y", false), ("yes", true)] {
        let mut w = hero("pray");
        let gloves = wear(&mut w, K::LEATHER_GLOVES, WornMask::W_ARMG);
        let index = |w: &SimulationWorld| w.invent().iter().position(|i| *i == gloves).unwrap();
        // no corpse, no question
        let i = index(&w);
        w.step_player_action(ActionAst::TakeOff(i));
        assert!(w.pending_question().is_none() && w.owornmask(gloves) == WornMask(0));
        w.setworn(Some(gloves), WornMask::W_ARMG);
        let corpse = carry(&mut w, K::CORPSE, 1);
        w.arena.items[corpse].corpse_species = Some(CorpseSpecies::Vanilla(
            nethacked_data::MonsterSpeciesId::COCKATRICE,
        ));
        let i = index(&w);
        w.step_player_action(ActionAst::TakeOff(i));
        let (text, how) = asked(&w);
        assert_eq!(how, Some(QuestionKind::Text), "{text}");
        assert!(text.contains("dead cockatrice"), "{text}");
        word(&mut w, typed);
        assert_eq!(w.owornmask(gloves) == WornMask(0), off, "{typed}");
    }
}

// C: end.c done
#[test]
fn a_debug_hero_may_refuse_to_die() {
    for (yes, dead) in [(Reply::No, false), (Reply::Yes, true)] {
        let mut w = debug_hero();
        w.end_game(EndHow::Died, Killer::by("a test"));
        assert_eq!(asked(&w).0, "Die?");
        assert!(w.game_end().is_none());
        let told = answer(&mut w, yes);
        assert_eq!(w.game_end().is_some(), dead);
        assert_eq!(
            told.contains(&"OK, so you don't die.".to_string()),
            !dead,
            "{told:?}"
        );
        assert!(dead || w.arena.actors[w.player_id].hp > 0);
    }
}

// C: cmd.c enter_explore_mode
#[test]
fn explore_mode_begins_with_a_yes() {
    for (reply, mode) in [
        (Reply::No, PlayMode::Normal),
        (Reply::Yes, PlayMode::Explore),
    ] {
        let mut w = room();
        w.step_player_action(ActionAst::ExploreMode);
        assert!(w.pending_question().is_some());
        answer(&mut w, reply);
        assert_eq!(w.play_mode, mode);
    }
}

// C: weapon.c enhance_weapon_skill
#[test]
fn a_debug_hero_enhances_without_practice() {
    let mut w = debug_hero();
    let before = w.hero.skills.level(Skill::Dagger);
    w.step_player_action(ActionAst::EnhanceFreely(vec![Skill::Dagger]));
    assert!(w.hero.skills.level(Skill::Dagger) > before);
    let mut w = room();
    w.step_player_action(ActionAst::EnhanceFreely(vec![Skill::Dagger]));
    assert_eq!(
        w.hero.skills.level(Skill::Dagger),
        before,
        "the debug mode's alone"
    );
}

// C: pray.c dopray; fountain.c dryup
#[test]
fn only_a_debug_hero_is_asked_to_force_the_gods() {
    for debug in [true, false] {
        let mut w = if debug { debug_hero() } else { room() };
        w.gods.ublesscnt = 5000;
        w.step_player_action(ActionAst::Pray);
        assert_eq!(asked(&w).0 == "Force the gods to be pleased?", debug);
        if debug {
            answer(&mut w, Reply::Yes);
            assert_eq!(w.gods.ublesscnt, 0);
        }
    }
}

// C: steed.c doride, mount_steed
#[test]
fn a_debug_hero_may_force_the_mount() {
    let mut w = debug_hero();
    w.player_luck = 0;
    let next = at(HERO.0 + 1, HERO.1);
    let pony = walk::spawn(&mut w, MonsterSpeciesId::PONY, next);
    w.arena.actors[pony].is_tame = true;
    let saddle = walk::give(&mut w, pony, K::SADDLE);
    w.arena.items[saddle].obj.owornmask = WornMask::W_SADDLE.bits();
    w.arena.actors[pony].mon.misc_worn_check |= WornMask::W_SADDLE.bits();
    w.step_player_action(ActionAst::Ride(Some(Direction::East)));
    assert_eq!(asked(&w).0, "Force the mount to succeed?");
    let told = answer(&mut w, Reply::Yes);
    assert!(w.hero.mount.is_some(), "{told:?}");
    assert_eq!(w.hero_coord(), next);
    assert!(!told.iter().any(|l| l.starts_with("You mount")), "{told:?}");
}
