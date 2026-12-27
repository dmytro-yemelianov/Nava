//! What `;` and `/` say where the look of gate 1 of M8b differed from C (GR36-14 to 21).

use nethacked_arena::MApType;
use nethacked_core::Reply;
use nethacked_data::{create_monster_record, ItemKindId as K, MonsterSpeciesId as Pm};
use nethacked_dungeon::region::{NhRect, NhRegion};
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::{Coord, Tile};

#[path = "support/bill.rs"]
#[allow(dead_code)]
mod bill;
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack.rs"]
mod pack;

use pack::act;

/// The square `dx` east of the hero.
fn east(dx: usize) -> Coord {
    Coord::new_unchecked(pack::HERE.x + dx, pack::HERE.y)
}

fn glance(w: &mut SimulationWorld, at: Coord) -> String {
    w.update_memory();
    act(w, ActionAst::Glance(Some(at))).join("\n")
}

/// The lines that `/` shows after the row `letter`.
fn listed(w: &mut SimulationWorld, letter: char) -> String {
    w.update_memory();
    act(w, ActionAst::WhatIs);
    let rows = w.pending_question().unwrap().rows;
    let row = rows.iter().position(|r| r.letter == letter).unwrap();
    let answer = ActionAst::Answer(Reply::Picks(vec![(row, 0)]));
    format!("{:?}", w.step_player_action(answer))
}

fn cloud(w: &mut SimulationWorld, at: Coord) {
    let (x, y) = (at.x as i16, at.y as i16);
    let rect = NhRect {
        lx: x,
        hx: x,
        ly: y,
        hy: y,
    };
    w.level.regions.push(NhRegion {
        bounding_box: rect,
        rects: vec![rect],
        attach_2_u: false,
        attach_2_m: 0,
        enter_msg: None,
        leave_msg: None,
        ttl: 9,
        expire_f: -1,
        can_enter_f: -1,
        enter_f: -1,
        can_leave_f: -1,
        leave_f: -1,
        inside_f: -1,
        player_flags: 0,
        monsters: vec![],
        visible: true,
        glyph: 0, // no poison's
        arg: 0,
    });
}

/// A mimic at `at` that plays a `kind`.
fn mimic(w: &mut SimulationWorld, kind: K, at: Coord) {
    let rec = create_monster_record(Pm::SMALL_MIMIC, at, &mut w.rng.clone());
    let id = w.arena.spawn_actor(rec);
    let m = &mut w.arena.actors[id].mon;
    (m.m_ap_type, m.mappearance) = (MApType::Object, kind.obj_index().c_otyp().into());
}

// C: display.h glyph_at; pager.c look_all, object_from_map
#[test]
fn what_a_cloud_hides_is_in_no_list() {
    let mut w = pack::hero();
    pack::floor(&mut w, K::APPLE, 1, east(3));
    pack::floor(&mut w, K::ORANGE, 1, Coord::new_unchecked(10, 7));
    w.update_memory(); // she saw both before the cloud came
    cloud(&mut w, east(3));
    let list = listed(&mut w, 'O');
    assert!(list.contains("orange") && !list.contains("apple"), "{list}");
}

// C: pager.c lookat, look_all
#[test]
fn in_a_cloud_she_sees_herself_and_the_list_of_monsters_the_cloud() {
    let mut w = pack::hero();
    cloud(&mut w, pack::HERE);
    let here = glance(&mut w, pack::HERE);
    assert!(here.contains("valkyrie"), "{here}");
    let list = listed(&mut w, 'M');
    assert!(!list.contains("valkyrie"), "{list}");
}

// C: pager.c look_at_monster (`visible_region_at(x, y)` of the square looked at)
#[test]
fn the_tail_outside_the_cloud_of_the_head_is_not_in_it() {
    let mut w = pack::hero();
    let rec = create_monster_record(Pm::LONG_WORM, east(2), &mut w.rng.clone());
    let id = w.arena.spawn_actor(rec);
    let n = w.get_wormno();
    w.arena.actors[id].mon.wormno = n;
    w.worms.segments[usize::from(n)] = vec![
        east(2),
        Coord::new_unchecked(12, 6),
        Coord::new_unchecked(12, 7),
    ];
    cloud(&mut w, east(2));
    let tail = glance(&mut w, Coord::new_unchecked(12, 7));
    assert!(
        tail.contains("long worm") && !tail.contains("cloud"),
        "{tail}"
    );
}

// C: pager.c look_at_object, object_from_map (the made-up object lies there)
#[test]
fn a_mimic_in_a_shop_is_priced_as_the_object_it_plays() {
    let mut w = pack::hero();
    let shk = bill::shopkeeper(&mut w, Coord::new_unchecked(9, 4));
    bill::in_shop(&mut w, shk);
    let uz = w.u_uz();
    w.arena.actors[shk].mon.eshk.as_mut().unwrap().shoplevel = uz;
    let shelf = Coord::new_unchecked(10, 4);
    mimic(&mut w, K::APPLE, shelf);
    let near = glance(&mut w, shelf);
    assert!(near.contains("apple (for sale, "), "{near}");
}

// C: objnam.c distant_name; pager.c object_from_map
#[test]
fn an_object_that_a_mimic_plays_is_seen_from_two_squares() {
    let mut w = pack::hero();
    pack::set_look(&mut w, K::POT_WATER, "clear");
    mimic(&mut w, K::POT_OIL, east(2));
    let real = pack::floor(&mut w, K::POT_OIL, 1, Coord::new_unchecked(8, 5));
    let there = glance(&mut w, east(2));
    let truly = glance(&mut w, Coord::new_unchecked(8, 5));
    assert!(w.arena.items[real].obj.dknown, "{truly}");
    assert_eq!(there, truly);
}

// C: pager.c look_at_object; mkobj.c is_treefruit
#[test]
fn a_fruit_dangles_in_a_tree_and_a_dagger_is_stuck_there() {
    let tree = Tile::Tree {
        looted: false,
        swarm: false,
    };
    let there = |tile: Tile, kind: K| {
        let mut w = pack::hero();
        w.level.set_tile(east(1), tile);
        w.level.flags.arboreal = true;
        pack::floor(&mut w, kind, 1, east(1));
        glance(&mut w, east(1))
    };
    for tile in [tree, Tile::Stone] {
        let fruit = there(tile.clone(), K::APPLE);
        assert!(fruit.contains("apple dangling in a tree"), "{fruit}");
        let dagger = there(tile, K::DAGGER);
        assert!(dagger.contains("dagger stuck in a tree"), "{dagger}");
    }
}

// C: pager.c ice_descr
#[test]
fn only_ice_beside_her_tells_how_solid_it_is() {
    let mut w = pack::hero();
    for dx in [1, 5] {
        w.level.set_tile(east(dx), Tile::Ice { was_moat: false });
    }
    let (near, far) = (glance(&mut w, east(1)), glance(&mut w, east(5)));
    assert!(near.contains("(solid ice)"), "{near}");
    assert!(far.contains("(ice)"), "{far}");
}

// C: pager.c checkfile (`if (!*dbase_str) return`)
#[test]
fn a_typed_number_has_no_entry_and_no_line() {
    for typed in ["12", "+1"] {
        let mut w = pack::hero();
        act(&mut w, ActionAst::WhatIs);
        act(&mut w, ActionAst::Answer(Reply::Picks(vec![(2, 0)])));
        let told = act(&mut w, ActionAst::Answer(Reply::Text(typed.into())));
        assert!(told.is_empty(), "{typed}: {told:?}");
    }
}
