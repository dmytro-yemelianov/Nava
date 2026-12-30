//! `;` and `/` where no trace of the C game looks (C pager.c `do_look`).

use nethacked_core::Reply;
use nethacked_data::{create_monster_record, ItemKindId as K, MonsterSpeciesId as Pm};
use nethacked_sim::{ActionAst, GameEvent, SimulationWorld};
use nethacked_types::{Alignment, Coord, DoorState, Locale, Tile, TrapRecord, TrapType};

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

/// A square that she saw as `make` leaves it and that `change` changes once she is blind:
/// what `;` says of it before and after.
fn unseen_change(
    make: impl Fn(&mut SimulationWorld, Coord),
    change: impl Fn(&mut SimulationWorld, Coord),
) -> [String; 2] {
    let mut w = pack::hero();
    let at = beside(&w, 4);
    make(&mut w, at);
    w.update_memory();
    w.hero.afflictions.transient.blinded = 100;
    w.vision_recalc();
    w.update_memory();
    let before = glance(&mut w, at).remove(0);
    change(&mut w, at);
    w.update_memory();
    [before, glance(&mut w, at).remove(0)]
}

/// She does not know what became of a square out of her sight.
// C: pager.c lookat (`glyph_at`), object_from_map, trap_description
#[test]
fn a_look_tells_what_she_remembers_and_not_what_is_there_now() {
    let door = |state| Tile::Door {
        state,
        trapped: false,
    };
    let tile = |tile: Tile| move |w: &mut SimulationWorld, at| w.level.set_tile(at, tile.clone());
    let lies = |kind| {
        move |w: &mut SimulationWorld, at| {
            let old = w.arena.items_at_floor(at);
            old.into_iter().for_each(|id| {
                w.arena.destroy_item(id);
            });
            pack::floor(w, kind, 1, at);
        }
    };
    let trap = |w: &mut SimulationWorld, at| {
        let trap = TrapRecord {
            tseen: true,
            ..TrapRecord::new(TrapType::Web, at)
        };
        w.level.traps.insert(at, trap);
    };
    let same = |[before, after]: [String; 2], name: &str| {
        assert!(before.ends_with(name), "{before}");
        assert_eq!(after, before);
    };
    let (shut, open) = (door(DoorState::Closed), door(DoorState::Open));
    same(
        unseen_change(tile(shut.clone()), tile(open)),
        "(closed door)",
    );
    same(
        unseen_change(tile(shut.clone()), |w, at| {
            w.level.set_tile(at, door(DoorState::NoDoor));
            pack::floor(w, K::SPE_DIG, 1, at);
        }),
        "(closed door)",
    );
    let fountain = Tile::Fountain {
        looted: false,
        warned: false,
        blessed: false,
    };
    same(
        unseen_change(tile(fountain), tile(Tile::Room)),
        "(fountain)",
    );
    same(
        unseen_change(trap, |w, at| {
            w.level.traps.remove(&at);
        }),
        "(web)",
    );
    same(
        unseen_change(tile(Tile::DrawbridgeWall), tile(shut)),
        "(raised drawbridge)",
    );
    same(unseen_change(lies(K::DAGGER), lies(K::KNIFE)), "(a dagger)");
}

/// As in C, an altar that is gone has no god: `altarmask_at` reads the square as it is.
// C: pager.c lookat (S_altar); pray.c altarmask_at
#[test]
fn an_altar_that_is_gone_is_remembered_with_no_god() {
    let altar = Tile::Altar {
        align: Alignment::Lawful,
        shrine: false,
        sanctum: false,
    };
    let looks = unseen_change(
        |w, at| w.level.set_tile(at, altar.clone()),
        |w, at| w.level.set_tile(at, Tile::Room),
    );
    assert!(looks[0].ends_with("(lawful altar)"), "{looks:?}");
    assert!(looks[1].ends_with("(unaligned altar)"), "{looks:?}");
}

/// Remembered or in sight, a pool is of any liquid to her who hallucinates.
// C: pager.c lookat, waterbody_name
#[test]
fn a_remembered_pool_is_imagined_too() {
    let mut w = pack::hero();
    let at = beside(&w, 4);
    w.level.set_tile(at, Tile::Pool);
    w.update_memory();
    w.hero.afflictions.transient.blinded = 100;
    w.vision_recalc();
    w.update_memory();
    assert!(glance(&mut w, at)[0].ends_with("(pool of water)"));
    w.hero.afflictions.transient.hallucinating = 100;
    let looks: Vec<_> = (0..8).map(|_| glance(&mut w, at).remove(0)).collect();
    let imagined = |look: &String| look.contains("(pool of ") && !look.ends_with("of water)");
    assert!(looks.iter().any(imagined), "{looks:?}");
}
