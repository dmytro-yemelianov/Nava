//! `;` and `/` where no trace of the C game looks (C pager.c `do_look`).

use nethacked_core::Reply;
use nethacked_data::{create_monster_record, MonsterSpeciesId as Pm};
use nethacked_sim::{ActionAst, GameEvent, SimulationWorld};
use nethacked_types::{Coord, Locale, Tile};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack.rs"]
mod pack;

fn beside(w: &SimulationWorld, dx: usize) -> Coord {
    let hero = w.hero_coord();
    Coord::new_unchecked(hero.x + dx, hero.y)
}

fn act(w: &mut SimulationWorld, action: ActionAst) -> Vec<GameEvent> {
    w.step_player_action(action)
}

fn glance(w: &mut SimulationWorld, at: Coord) -> Vec<String> {
    pack::lines(&act(w, ActionAst::Glance(Some(at))))
}

// C: pager.c do_screen_description, lookat (Underwater)
#[test]
fn from_under_water_only_what_is_beside_her_is_known() {
    let mut w = pack::hero();
    w.level.set_tile(w.hero_coord(), Tile::Pool);
    w.plight.uinwater = true;
    w.update_memory();
    let (near, far) = (beside(&w, 1), beside(&w, 4));
    assert!(glance(&mut w, near)[0].ends_with("(land)"));
    assert_eq!(glance(&mut w, far), ["         unreconnoitered"]);
}

// C: pager.c do_screen_description (`qstart_level`)
#[test]
fn the_stairs_that_the_leader_bars_are_blocked() {
    let mut w = pack::hero();
    let at = beside(&w, 1);
    w.level.set_tile(at, Tile::Stairs { up: false });
    w.update_memory();
    assert!(glance(&mut w, at)[0].ends_with("(staircase down)"));
    w.dungeon.topology.qstart_level = w.u_uz();
    assert!(glance(&mut w, at)[0].ends_with("(blocked staircase down)"));
}

/// The encyclopedia is looked up by C's English name, whatever the language.
// C: pager.c do_look, checkfile
#[test]
fn a_ukrainian_look_finds_the_entry_of_the_monster() {
    let mut w = pack::hero();
    w.set_locale(Locale::Uk);
    let at = beside(&w, 1);
    let jackal = create_monster_record(Pm::JACKAL, at, &mut w.rng.clone());
    w.arena.spawn_actor(jackal);
    w.update_memory();
    act(&mut w, ActionAst::WhatIs);
    act(&mut w, ActionAst::Answer(Reply::Picks(vec![(0, 0)])));
    let look = act(&mut w, ActionAst::Answer(Reply::Position(at)));
    assert!(pack::lines(&look)[0].contains("шакал"), "{look:?}");
    let page = act(&mut w, ActionAst::Answer(Reply::Yes));
    let text = page.iter().find_map(|e| match e {
        GameEvent::Page { lines, .. } => Some(lines.join(" ")),
        _ => None,
    });
    assert!(text.unwrap().contains("jackal"));
}

// C: pager.c do_look (`flags.lootabc`, `gl.lookat` rows)
#[test]
fn the_menu_has_its_letters_and_no_lists_for_her_who_hallucinates() {
    let letters = |w: &mut SimulationWorld| -> String {
        act(w, ActionAst::WhatIs);
        let rows = w.pending_question().unwrap().rows;
        act(w, ActionAst::Answer(Reply::Quit));
        rows.iter().map(|row| row.letter).collect()
    };
    let mut w = pack::hero();
    assert_eq!(letters(&mut w), "/i?mMoOtTeE");
    assert!(w.set_option("lootabc").accepted);
    assert_eq!(letters(&mut w), "abcdefghijk");
    w.hero.afflictions.transient.hallucinating = 100;
    assert_eq!(letters(&mut w), "abc");
}
