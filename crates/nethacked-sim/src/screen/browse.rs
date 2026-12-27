//! The map while the hero looks about after a detection or `#terrain` (C `browse_map`).

use super::*;

/// `#terrain` shows the ground alone; a detection shows what it found, over a clear screen or
/// over the map.
// C: detect.c reveal_terrain, object_detect, monster_detect, trap_detect
pub(super) fn screen(world: &SimulationWorld, view: &BrowseView, seen: Perception) -> Screen {
    let mut screen = if !view.detects() {
        cells(|at| {
            cell(
                world.reveal_terrain_getglyph(at, view.ter_typ),
                CellKind::Terrain,
            )
        })
    } else if view.keeps_map() {
        perceived(world, seen)
    } else {
        cleared(world, view)
    };
    if view.detects() {
        found(world, view, &mut screen);
    }
    screen
}

pub(super) fn cells(mut of: impl FnMut(Coord) -> Cell) -> Screen {
    let rows = (0..ROWNO)
        .map(|y| (0..COLNO).map(|x| of(Coord::new_unchecked(x, y))).collect())
        .collect();
    Screen { rows }
}

pub(super) fn blank() -> Cell {
    Cell {
        ch: ' ',
        kind: CellKind::Blank,
        color: NO_COLOR,
        pet: false,
    }
}

/// A clear screen with the hero on it, and the traps a trap detection found.
fn cleared(world: &SimulationWorld, view: &BrowseView) -> Screen {
    let hero = world.arena.actors.get(world.player_id).map(|h| h.coord);
    cells(|at| {
        let trap = view
            .keeps_traps()
            .then(|| trap_shown(world, at, view.ter_typ))
            .flatten();
        match trap {
            Some(glyph) => cell(glyph, CellKind::Trap),
            None if hero == Some(at) => cell(hero_glyph(world), CellKind::Hero),
            None => blank(),
        }
    })
}

fn trap_shown(world: &SimulationWorld, at: Coord, which: u32) -> Option<Glyph> {
    if world.marks_a_trapped_place(at) {
        return Some(world.reveal_terrain_getglyph(at, which));
    }
    world.trap_glyph(at)
}

/// The tails of the long worms that a monster detection shows, and whether they are tame;
/// clairvoyance (which keeps the map) shows none.
// C: worm.c detect_wsegs; detect.c map_monst
pub fn detected_tails(world: &SimulationWorld, view: &BrowseView) -> Vec<(Coord, bool)> {
    let mut tails = Vec::new();
    for &(_, id) in view.monsters.iter().filter(|_| !view.keeps_map()) {
        let worm = world.arena.actors.get(id).filter(|m| m.mon.wormno != 0);
        for at in worm.map_or(&[][..], |m| {
            &world.worms.segments[usize::from(m.mon.wormno)]
        }) {
            let tame = worm.is_some_and(|m| m.is_tame || m.tameness > 0);
            tails.extend((at.x != 0).then_some((*at, tame)));
        }
    }
    tails
}

/// The detected objects, then the detected monsters, over whatever is there.
fn found(world: &SimulationWorld, view: &BrowseView, screen: &mut Screen) {
    for &(at, id) in &view.objects {
        if world.arena.items.get(id).is_some() {
            screen.rows[at.y][at.x] = cell(world.map_glyph_of(id).0, CellKind::Object);
        }
    }
    let tail = def_glyph(
        world
            .ruleset
            .monster_by_id(MonsterSpeciesId::LONG_WORM_TAIL),
    );
    for (at, pet) in detected_tails(world, view) {
        screen.rows[at.y][at.x] = Cell {
            pet,
            ..cell(tail, CellKind::Monster)
        };
    }
    for &(at, id) in &view.monsters {
        if let Some(m) = world.arena.actors.get(id) {
            let (glyph, pet, kind) = shown_glyph(world, id, m);
            screen.rows[at.y][at.x] = Cell {
                pet,
                ..cell(glyph, kind)
            };
        }
    }
}
