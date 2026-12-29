//! "Die?" over a save: C end.c `done` returns to what killed her, and a game saved at the
//! question and loaded goes on as the one that was not (GR38-1 to GR38-3).

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[allow(dead_code)]
#[path = "support/pack_hero.rs"]
mod pack_hero;
#[path = "support/walk.rs"]
mod walk;

use nethacked_core::Reply;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, Prop, WornMask};
use nethacked_sim::end::Killer;
use nethacked_sim::options::PlayMode;
use nethacked_sim::{ActionAst, Buc, EndHow, SimulationWorld};
use nethacked_types::Coord;

use pack_hero::{act, carry_spe, hero, index, lines};
use walk::{at, room, spawn, HERO};

/// 2026-11-13 23:50, a Friday.
const FRIDAY: i64 = 1_794_528_000 + 23 * 3600 + 50 * 60;

fn answer(w: &mut SimulationWorld, reply: Reply) -> Vec<String> {
    act(w, ActionAst::Answer(reply))
}

/// C `ms`: a rest beside a monster, or with a breath left.
fn rests(w: &mut SimulationWorld) -> Vec<String> {
    lines(&w.step_menu_requested(ActionAst::Wait))
}

fn asks(w: &SimulationWorld) -> bool {
    w.pending_question().is_some_and(|q| q.text == "Die?")
}

fn loaded(w: &SimulationWorld) -> SimulationWorld {
    let saved = w.to_save_json().expect("save");
    SimulationWorld::from_save_json(&saved, w.ruleset.clone(), &w.ruleset_ref).expect("load")
}

/// What a game is after a step: the hero, the monsters, the clock and the next draw.
fn state(w: &SimulationWorld) -> String {
    let monsters: Vec<_> = (w.fmon().into_iter())
        .map(|m| &w.arena.actors[m])
        .map(|m| (&m.name, m.coord, m.hp))
        .collect();
    let time = (w.scheduler.turn, w.scheduler.hero_energy);
    let me = &w.arena.actors[w.player_id];
    let pack = w.invent().len();
    let dice = serde_json::to_string(&w.rng).unwrap(); // its place, not its buffer
    format!(
        "{monsters:?} {time:?} {:?} {} {pack} {} {dice}",
        me.coord, me.hp, w.depth
    )
}

/// The game that waits at "Die?", answered no at once and after a save: the same.
fn refuses_death(w: &SimulationWorld) -> (SimulationWorld, Vec<String>) {
    assert!(asks(w));
    let (mut live, mut again) = (w.clone(), loaded(&loaded(w)));
    let (told, told_again) = (answer(&mut live, Reply::No), answer(&mut again, Reply::No));
    assert_eq!(told, told_again);
    assert_eq!(state(&live), state(&again));
    assert_eq!(told[0], "OK, so you don't die.");
    (again, told)
}

fn explorer(mut w: SimulationWorld) -> SimulationWorld {
    w.play_mode = PlayMode::Explore;
    w.arena.actors[w.player_id].hp = 1;
    w
}

// GR38-1. C: end.c done, which returns to mhitu.c mdamageu
#[test]
fn the_other_monsters_move_after_a_loaded_no() {
    let (mut asked, mut bitten, mut twice) = (0, 0, 0);
    for seed in 0..20 {
        let mut w = explorer(room());
        for x in [HERO.0 - 1, HERO.0 + 1] {
            spawn(&mut w, M::SOLDIER_ANT, at(x, HERO.1));
        }
        one_hero::dice(&mut w, seed);
        if !(0..5).any(|_| {
            rests(&mut w);
            asks(&w)
        }) {
            continue;
        }
        asked += 1;
        w.arena.actors[w.player_id].max_hp = 1;
        let (mut after, told) = refuses_death(&w);
        bitten += usize::from(
            told.iter()
                .any(|l| l.contains("bites") || l.contains("stings")),
        );
        for _ in 0..30 {
            if asks(&after) {
                twice += 1;
                refuses_death(&after);
                break;
            }
            rests(&mut after);
        }
    }
    assert!(
        asked > 0 && bitten > 0 && twice > 0,
        "{asked} {bitten} {twice}"
    );
}

// GR38-1. C: read.c do_genocide, then doread's useup
#[test]
fn a_scroll_that_killed_her_is_used_up_after_a_loaded_no() {
    let mut w = explorer(hero());
    w.make_confused(50, false, &mut Vec::new());
    let scroll = carry_spe(&mut w, K::SCR_GENOCIDE, Buc::Uncursed, 0);
    let item = index(&w, scroll);
    act(&mut w, ActionAst::Read(item));
    let (after, _) = refuses_death(&w);
    assert!(!after.invent().contains(&scroll));
    assert!(after
        .invent()
        .iter()
        .all(|id| after.otyp(*id) != Some(K::SCR_GENOCIDE)));
}

// GR38-1. C: do.c goto_level, whose losedogs comes after the fall down the stairs
#[test]
fn her_pet_arrives_after_a_loaded_no() {
    let mut w = explorer(one_hero::new(23));
    let stairs = w.level.stairs.iter().find(|s| !s.up).expect("a way down");
    let stairs = at(stairs.sx as usize, stairs.sy as usize);
    walk::put_hero(&mut w, stairs);
    let free = |c: &Coord| w.level.is_passable(*c) && w.actor_at(*c).is_none();
    let beside = stairs.neighbor_iter().find(free);
    let dog = spawn(&mut w, M::LITTLE_DOG, beside.expect("room for a dog"));
    w.tamedog(dog, None, false, &mut Vec::new());
    w.set_itimeout(Prop::Fumbling, 50);
    act(&mut w, ActionAst::Descend);
    let (after, _) = refuses_death(&w);
    assert_eq!(after.depth, 2);
    let pets = after
        .fmon()
        .into_iter()
        .filter(|m| after.arena.actors[*m].is_tame);
    assert_eq!(pets.count(), 1);
}

// GR38-2. C: teleport.c level_tele: back on the surface, `u.uz` is hers again
#[test]
fn she_comes_to_the_surface_after_a_loaded_no() {
    let mut w = explorer(hero());
    let ring = carry_spe(&mut w, K::RIN_TELEPORT_CONTROL, Buc::Uncursed, 0);
    w.setworn(Some(ring), WornMask::W_RINGL);
    let scroll = carry_spe(&mut w, K::SCR_TELEPORTATION, Buc::Cursed, 0);
    let item = index(&w, scroll);
    act(&mut w, ActionAst::Read(item));
    answer(&mut w, Reply::Text("-3".into()));
    let (after, told) = refuses_death(&w);
    assert!(
        told.iter().any(|l| l.contains("back on the surface")),
        "{told:?}"
    );
    assert_eq!(after.ending.outside, None);
    assert_eq!(after.game_end().map(|end| end.how), Some(EndHow::Escaped));
}

/// She is strangled at 23:50 on Friday the 13th.
fn strangled() -> SimulationWorld {
    let mut w = explorer(room());
    w.start_session(FRIDAY - 60);
    w.set_time(FRIDAY);
    w.set_itimeout(Prop::Strangled, 1);
    rests(&mut w);
    assert!(asks(&w));
    w
}

// GR38-3. C: end.c really_done, `endtime = getnow()` after the answer
#[test]
fn the_end_is_at_the_time_of_the_answer() {
    let mut w = strangled();
    w.set_time(FRIDAY + 1200);
    answer(&mut w, Reply::Yes);
    assert_eq!(w.game_end().expect("ended").endtime, Some(FRIDAY + 1200));
    assert_eq!(w.progress.history.urealtime.realtime, 1260);
}

// GR38-3. C: allmain.c moveloop_preamble: the day of the session that goes on
#[test]
fn a_loaded_answer_has_the_day_and_the_luck_of_its_session() {
    let mut w = loaded(&strangled());
    assert_eq!(w.player_luck, -1);
    let later = FRIDAY + 86_400;
    w.start_session(later);
    answer(&mut w, Reply::No);
    assert_eq!((w.clock.now, w.clock.friday13), (Some(later), false));
    assert_eq!(w.player_luck, 0);
    assert_eq!(w.progress.history.urealtime.start_timing, Some(later));
}

// C: end.c done, called where no command of hers is run
#[test]
fn a_die_asked_outside_a_step_is_answered_after_a_load() {
    for dies in [false, true] {
        let mut w = explorer(room());
        w.end_game(EndHow::Died, Killer::by("a test"));
        assert!(asks(&w));
        let mut w = loaded(&loaded(&w));
        assert!(asks(&w));
        answer(&mut w, if dies { Reply::Yes } else { Reply::No });
        assert_eq!(w.game_end().is_some(), dies);
        if !dies {
            let turn = w.scheduler.turn;
            rests(&mut w);
            assert_eq!(w.scheduler.turn, turn + 1);
        }
    }
}
