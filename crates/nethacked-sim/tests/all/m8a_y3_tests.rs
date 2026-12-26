//! M8a Y3: what the final review found: a shopkeeper's exact name in the
//! chronicle and in the line of a vampire, and a blast within a blast.

use nethacked_arena::{ActorId, ActorSpecies};
use nethacked_data::MonsterSpeciesId as M;
use nethacked_sim::mdeath::XKILL_GIVEMSG;
use nethacked_sim::oracle::Draw;
use nethacked_sim::Killer;

use crate::shk_keeper_tests::{empty_spot, keeper_at_post, said};
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

use walk::{at, room, spawn, HERO};

/// `shkname`'s two draws: the first of the 11 common shops, the general store,
/// and the first of its 30 names, "Hebiwerie" (shknam.c shkgeneral).
fn name_draws() -> Vec<Draw> {
    let draw = |arg| Draw {
        func: "rn2".into(),
        args: vec![arg],
        result: 0,
        site: String::new(),
    };
    vec![draw(11), draw(30)]
}

/// The keeper of the general store dies, by the hero or while the monsters
/// move: the line of the chronicle. The strict tape has all that C draws.
fn obituary(hallu: bool, mon_moving: bool) -> String {
    let (mut w, shk) = keeper_at_post();
    w.hero.afflictions.transient.hallucinating = if hallu { 1000 } else { 0 };
    w.attack.mon_moving = mon_moving;
    let draws = if hallu { name_draws() } else { Vec::new() };
    let drawn = draws.len();
    w.attach_tape(draws);
    w.arena.actors[shk].hp = 0;
    w.mondead(shk, &mut Vec::new());
    assert_eq!(w.tape_taken(), drawn);
    let line = w.progress.history.chronicle.last().expect("a line");
    line.text.clone()
}

// C: mon.c logdeadmon, livelog_mon_nam; shknam.c shkname
#[test]
fn the_chronicle_imagines_the_name_of_a_slain_keeper() {
    for (hallu, name) in [(false, "Holmavik"), (true, "Hebiwerie")] {
        let who = format!("{name}, the general store proprietrix");
        assert_eq!(obituary(hallu, false), format!("killed {who}"));
        assert_eq!(obituary(hallu, true), format!("{who}, has been killed"));
    }
}

// C: mon.c vamp_stone: x_monnam with SUPPRESS_HALLUCINATION; shknam.c shkname
#[test]
fn a_keeper_who_is_a_vampire_is_imagined_as_he_lapidifies() {
    for (hallu, name) in [(0, "Holmavik"), (1000, "Hebiwerie")] {
        let (mut w, shk) = keeper_at_post();
        let spot = empty_spot(&w);
        let fog = spawn(&mut w, M::FOG_CLOUD, spot);
        let eshk = w.arena.actors[shk].mon.eshk.clone();
        let m = &mut w.arena.actors[fog].mon;
        (m.isshk, m.eshk) = (true, eshk);
        m.cham = Some(ActorSpecies::Vanilla(M::VAMPIRE.c_name().into()));
        w.hero.afflictions.transient.hallucinating = hallu;
        // newcham draws after the name
        w.attach_open_tape(if hallu > 0 { name_draws() } else { Vec::new() });
        let mut events = Vec::new();
        assert!(!w.vamp_stone(fog, &mut events));
        let line = format!("The lapidifying {name} the fog cloud coalesces on the floor!");
        let told = said(&events);
        assert!(told.contains(&line), "{told:?}");
    }
}

/// The killer of a hero with one hit point left beside a gas spore that she
/// kills, with a weak spore on each of `others`, out of her reach.
fn killed_by_spore(hallu: bool, others: &[usize]) -> Killer {
    let mut w = room();
    w.vision_recalc();
    w.hero.afflictions.transient.hallucinating = if hallu { 1000 } else { 0 };
    let first = spawn(&mut w, M::GAS_SPORE, at(HERO.0 + 1, HERO.1));
    let others: Vec<ActorId> = (others.iter())
        .map(|x| spawn(&mut w, M::GAS_SPORE, at(HERO.0 + x, HERO.1)))
        .collect();
    for &m in &others {
        w.arena.actors[m].hp = 1;
    }
    let pid = w.player_id;
    (w.arena.actors[pid].hp, w.hero.base_hp) = (1, 1);
    w.xkilled(first, XKILL_GIVEMSG, &mut Vec::new());
    let near = others
        .first()
        .filter(|&&m| w.arena.actors[m].coord.x == HERO.0 + 2);
    assert!(near.is_none_or(|&m| w.arena.actors[m].is_dead));
    w.ending.game.as_ref().expect("she died").killer.clone()
}

// C: explode.c mon_explodes empties svk.killer.name, and explode does not
// write an imagined name back; end.c done
#[test]
fn a_blast_within_a_blast_leaves_a_hallucinating_hero_no_killer() {
    let spore = Killer::an("gas spore's explosion");
    // one blast alone, or a spore that the blast does not reach
    assert_eq!(killed_by_spore(true, &[]), spore);
    assert_eq!(killed_by_spore(true, &[4]), spore);
    // one blast in the other, and one more in that
    for others in [&[2][..], &[2, 3]] {
        assert_eq!(killed_by_spore(true, others), Killer::an("died"));
        assert_eq!(killed_by_spore(false, others), spore);
    }
}
