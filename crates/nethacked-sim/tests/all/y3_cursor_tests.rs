//! The cursor's search for a symbol, its fast move, its filters, its menu and its help.
// C: getpos.c

use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M};
use nethacked_sim::{truncate_to_map, Coord, GetposAsk, Gfilter, Gloc, SimulationWorld, Within};
use nethacked_types::{DoorState, Tile, TrapType};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;
use walk::at;

const FOUNTAIN: Tile = Tile::Fountain {
    looted: false,
    warned: false,
    blessed: false,
};

fn seen(w: &mut SimulationWorld, c: Coord, tile: Tile) {
    w.level.set_tile(c, tile);
    w.level.set_seenv(c, 0xff);
}

// C: getpos.c getpos, `matching`
#[test]
fn a_symbol_is_searched_below_then_above_and_only_where_she_knows() {
    let mut w = walk::room();
    let hero = w.hero_coord();
    let (above, below) = (at(8, 6), at(25, 13));
    for c in [above, below] {
        seen(&mut w, c, FOUNTAIN);
    }
    w.update_memory();
    assert_eq!(w.getpos_symbol('{', hero), Some(Some(below)));
    assert_eq!(
        w.getpos_symbol('{', below),
        Some(Some(above)),
        "round again"
    );
    assert_eq!(w.getpos_symbol('_', hero), Some(None), "no altar");
    assert_eq!(w.getpos_symbol('q', hero), None, "no symbol of the map");
    // the way down is there, and she has not seen it
    w.level.set_tile(at(60, 18), Tile::Stairs { up: false });
    assert_eq!(w.getpos_symbol('>', hero), Some(None));
    // a trap she has not found
    walk::set_trap(&mut w, at(12, 8), TrapType::Pit);
    assert_eq!(w.getpos_symbol('^', hero), Some(None));
    w.level.traps.get_mut(&at(12, 8)).unwrap().tseen = true;
    w.update_memory();
    assert_eq!(w.getpos_symbol('^', hero), Some(Some(at(12, 8))));
}

// C: getpos.c getpos, `do_rushrun`; truncate_to_map
#[test]
fn a_fast_move_is_eight_squares_or_to_the_end_of_what_looks_the_same() {
    let mut w = walk::room();
    for x in 5..=30 {
        for y in 5..=15 {
            w.level.set_seenv(at(x, y), 0xff);
        }
    }
    w.update_memory();
    let from = at(10, 10);
    assert_eq!(w.getpos_fast(from, (1, 0)), at(18, 10));
    assert_eq!(w.getpos_fast(at(75, 5), (1, 0)), at(79, 5));
    w.options.getpos.moveskip = true;
    assert_eq!(w.getpos_fast(from, (1, 0)), at(19, 10), "the hero ends it");
    assert_eq!(
        w.getpos_fast(at(19, 10), (1, 0)),
        at(20, 10),
        "one at least"
    );
    assert_eq!(w.getpos_fast(at(30, 12), (-1, 0)), at(5, 12));
    // dark stone up to the edge of the map
    assert_eq!(w.getpos_fast(at(40, 2), (1, 0)), at(79, 2));
    assert_eq!(w.getpos_fast(at(40, 2), (0, -1)), at(40, 0));
    // the first column is not of the map; a slant is cut on both ways
    assert_eq!(truncate_to_map(at(1, 5), (-1, 0)), at(1, 5));
    assert_eq!(truncate_to_map(at(40, 3), (-8, -8)), at(37, 0));
}

// C: getpos.c gather_locs_filter
#[test]
fn the_filters_keep_what_is_in_sight_or_in_her_area() {
    let mut w = walk::room();
    let hero = w.hero_coord();
    let (near, far) = (at(22, 10), at(50, 10));
    walk::drop_at(&mut w, near, K::DAGGER);
    w.update_memory();
    // a dagger in another room, remembered from an earlier visit
    seen(&mut w, far, Tile::Room);
    seen(&mut w, at(51, 10), Tile::Room);
    walk::drop_at(&mut w, far, K::DAGGER);
    walk::put_hero(&mut w, at(51, 10));
    w.update_memory();
    walk::put_hero(&mut w, hero);
    w.update_memory();
    let towards = (0, 0);
    assert_eq!(w.gather_locs(Gloc::Objs, Within::All), [hero, near, far]);
    assert_eq!(w.gather_locs(Gloc::Objs, Within::View), [hero, near]);
    let area = Within::Area { towards };
    assert_eq!(w.gather_locs(Gloc::Objs, area), [hero, near]);
}

// C: getpos.c gloc_filter_init: in a doorway the side she turns to
#[test]
fn in_a_doorway_the_area_is_the_one_she_turns_to() {
    let mut w = walk::room();
    let door = at(31, 10);
    let state = DoorState::Open;
    let tile = Tile::Door {
        state,
        trapped: false,
    };
    seen(&mut w, door, tile);
    for x in 5..=30 {
        for y in 5..=15 {
            w.level.set_seenv(at(x, y), 0xff);
        }
    }
    let dagger = at(29, 12);
    walk::drop_at(&mut w, dagger, K::DAGGER);
    walk::put_hero(&mut w, at(29, 10));
    w.update_memory();
    walk::put_hero(&mut w, door);
    let mut found = |towards| w.gather_locs(Gloc::Objs, Within::Area { towards });
    assert_eq!(found((-1, 0)), [door, dagger]);
    assert_eq!(found((1, 0)), [door]);
    assert_eq!(found((0, 0)), [door]);
}

// C: getpos.c getpos_menu
#[test]
fn the_menu_lists_the_things_or_says_there_are_none() {
    let mut w = walk::room();
    let none = w.getpos_targets(Gloc::Mons, Within::All, false);
    assert_eq!(none.unwrap_err(), "You cannot detect any monsters.");
    w.options.getpos.filter = 'v';
    let none = w.getpos_targets(Gloc::Door, Within::View, false);
    assert_eq!(none.unwrap_err(), "You cannot see any doors.");
    walk::spawn(&mut w, M::JACKAL, at(18, 9));
    w.update_memory();
    let (title, rows) = w.getpos_targets(Gloc::Mons, Within::View, true).unwrap();
    assert_eq!(title, "Pick a monster in view for travel destination");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, at(18, 9));
    assert!(rows[0].1.contains("jackal"), "{rows:?}");
}

// C: getpos.c getpos_help
#[test]
fn the_help_fits_the_question_and_the_settings() {
    let mut w = walk::room();
    let ask = GetposAsk {
        goal: "a monster".into(),
        monster: true,
        force: true,
        ..GetposAsk::default()
    };
    let help = w.getpos_help(&ask, false);
    let want = [
        "Use 'h', 'j', 'k', 'l' to move the cursor to a monster.",
        "Use 'H', 'J', 'K', 'L' to fast-move the cursor, 8 units at a time.",
        "(or prefix normal move with 'G' or 'g' to fast-move)",
        "Or enter a background symbol (ex. '<').",
        "Use '@' to move the cursor on yourself.",
        "Use 'm'/'M' to move the cursor to next/previous monster.",
        "Type a '.' when you are at the right place.",
        "",
    ];
    assert_eq!(help, want);
    // a square for travel, with the settings changed
    let ask = GetposAsk {
        goal: "the desired destination".into(),
        force: true,
        travel: true,
        ..GetposAsk::default()
    };
    w.options.getpos.moveskip = true;
    w.options.getpos.menu = true;
    w.options.getpos.filter = 'a';
    assert_eq!(w.getloc_filter(), Gfilter::Area);
    let help = w.getpos_help(&ask, false).join("\n");
    for line in [
        "fast-move the cursor, skipping same glyphs.",
        "Use 'm'/'M' to get a menu of monsters in this area.",
        "unexplored locations in area.",
        "Use '*' to change fast-move mode to 8 units at a time.",
        "Use '#' to toggle automatic description.",
    ] {
        assert!(help.contains(line), "{line}\n{help}");
    }
    assert!(!help.contains("'$'") && !help.contains("Space or Escape"));
    assert!(w.getpos_help(&ask, true).join("\n").contains("Use '$' to"));
    // `/` looks on until she is done
    let ask = GetposAsk {
        look: true,
        ..GetposAsk::default()
    };
    let help = w.getpos_help(&ask, false);
    let end = &help[help.len() - 7..];
    assert_eq!(
        end[0],
        "Type a '.' or ',' or ';' or ':' when you are at the right place."
    );
    assert!(end[2].contains("prompt if 'more info'"), "{end:?}");
    assert_eq!(end[5], "Type Space or Escape when you're done.");
}
