//! The lava takes her once: what the burning of her pack brings about does not
//! begin it anew (C trap.c `lava_effects`, `iflags.in_lava_effects`).

#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

use nethacked_core::Reply;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, WornMask};
use nethacked_sim::options::PlayMode;
use nethacked_sim::{ActionAst, EndHow, GameEvent, SimulationWorld};
use nethacked_types::Tile;
use walk::{at, give, room, HERO};

/// A clay golem in a pool of lava, whose gloves burn off the hand that holds a
/// cockatrice's corpse.
fn golem_in_lava() -> SimulationWorld {
    let mut w = room();
    let clay = w
        .ruleset
        .monsters
        .iter()
        .position(|d| d.id == Some(M::CLAY_GOLEM));
    let clay = clay.expect("a clay golem");
    (w.hero.umonnum, w.hero.mh, w.hero.mhmax) = (clay, 50, 50);
    w.set_ulycn(None); // C: polyself.c set_uasmon
    gloved_in_lava(&mut w);
    let pid = w.player_id;
    let amulet = give(&mut w, pid, K::AMULET_OF_LIFE_SAVING);
    w.setworn(Some(amulet), WornMask::W_AMUL);
    w
}

/// Her gloves, the corpse she wields and the lava under her.
fn gloved_in_lava(w: &mut SimulationWorld) {
    let pid = w.player_id;
    let you = &mut w.arena.actors[pid];
    (you.hp, you.max_hp) = (50, 50);
    let corpse = give(w, pid, K::CORPSE);
    let of = nethacked_arena::CorpseSpecies::Vanilla(M::COCKATRICE.c_name().into());
    w.arena.items[corpse].corpse_species = Some(of);
    let gloves = give(w, pid, K::LEATHER_GLOVES); // before the corpse in her pack
    w.setworn(Some(gloves), WornMask::W_ARMG);
    w.setworn(Some(corpse), WornMask::W_WEP);
    w.level.set_tile(at(HERO.0, HERO.1), Tile::Lava);
}

fn count(events: &[GameEvent], text: &str) -> usize {
    let line = |e: &&GameEvent| matches!(e, GameEvent::LogMessage { text: t } if t == text);
    events.iter().filter(line).count()
}

// C: trap.c lava_effects (`iflags.in_lava_effects++` before the loop over invent),
// instapetrify -> polymon -> spoteffects
#[test]
fn a_golem_whose_gloves_burn_off_a_cockatrice_burns_once() {
    let mut w = golem_in_lava();
    let events = w.step_player_action(ActionAst::Search);
    let form = w.ruleset.monsters[w.hero.umonnum].id;
    assert_eq!(count(&events, "You burn to a crisp..."), 1, "{events:?}");
    assert_ne!(form, Some(M::CLAY_GOLEM), "the corpse was touched");
    assert!(
        w.ending.game.is_none(),
        "the amulet saved her once and for all"
    );
    assert!(!w.move_ctx.in_lava_effects);
}

const STONE: &str = "You turn to stone...";
const CRISP: &str = "You burn to a crisp...";

// GR41-1. C: trap.c lava_effects, whose remove_worn_item does not return from done(STONING)
#[test]
fn a_hero_whose_gloves_burn_off_a_cockatrice_is_stone_and_burns_no_more() {
    let mut w = room();
    gloved_in_lava(&mut w);
    let events = w.step_player_action(ActionAst::Search);
    assert_eq!(count(&events, STONE), 1, "{events:?}");
    assert_eq!(count(&events, CRISP), 0, "{events:?}");
    let how = w.ending.game.as_ref().map(|g| g.how);
    assert_eq!(how, Some(EndHow::Stoning));
    assert!(!w.move_ctx.in_lava_effects);
}

// GR41-1. C: end.c done, which asks "Die?" before the pack goes on burning
#[test]
fn an_explorer_is_asked_before_the_rest_of_her_burns() {
    let mut w = room();
    w.play_mode = PlayMode::Explore;
    gloved_in_lava(&mut w);
    let events = w.step_player_action(ActionAst::Search);
    let asks = |w: &SimulationWorld| w.pending_question().is_some_and(|q| q.text == "Die?");
    assert!(asks(&w), "{events:?}");
    assert_eq!((count(&events, STONE), count(&events, CRISP)), (1, 0));

    let mut dies = w.clone();
    let events = dies.step_player_action(ActionAst::Answer(Reply::Yes));
    assert_eq!(count(&events, CRISP), 0, "{events:?}");
    let how = dies.ending.game.as_ref().map(|g| g.how);
    assert_eq!(how, Some(EndHow::Stoning));

    let events = w.step_player_action(ActionAst::Answer(Reply::No));
    assert_eq!((count(&events, STONE), count(&events, CRISP)), (0, 1));
    assert!(asks(&w), "the lava kills her next: {events:?}");
}
