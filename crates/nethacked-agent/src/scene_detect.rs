//! What a detection shows (C `browse_map`), over the scene of the first-person view while she
//! looks about. The ground she knows stays: C's cleared screen would leave her in a void.

use nethacked_scene::{Cell, Creature, Objects, Terrain, Trap};
use nethacked_sim::question::BrowseView;
use nethacked_sim::{Coord, SimulationWorld, COLNO};

use crate::scene_look::seen_look;
use crate::screen::shown_under_water;

/// The detection she looks about after, if any; `#terrain` detects nothing.
// C: flag.h TER_DETECT
pub(crate) fn detection(world: &SimulationWorld) -> Option<BrowseView> {
    world.pending_question()?.browse.filter(BrowseView::detects)
}

/// A hero under water has no map but the water next to her.
// C: display.c under_water
pub(crate) fn veil_under_water(
    world: &SimulationWorld,
    cells: &mut [Cell],
    creatures: &mut Vec<Creature>,
) {
    for (i, cell) in cells.iter_mut().enumerate() {
        if !shown_under_water(world, Coord::new_unchecked(i % COLNO, i / COLNO)) {
            *cell = Cell::default();
        }
    }
    let at = |c: &Creature| Coord::new_unchecked(c.at.x.into(), c.at.y.into());
    creatures.retain(|c| shown_under_water(world, at(c)));
}

/// The detected objects on their squares, and the marks of trapped doors and boxes that a trap
/// detection leaves on the map. The monsters come with the other creatures.
// C: detect.c object_detect, display_trap_map
pub(crate) fn detected_cells(world: &SimulationWorld, view: &BrowseView, cells: &mut [Cell]) {
    for &(at, id) in &view.objects {
        if world.arena.items.get(id).is_none() {
            continue;
        }
        cells[at.y * COLNO + at.x].objects = Some(Objects {
            top: seen_look(world, &world.seen_object(id, false)),
            pile: false,
        });
    }
    if !view.keeps_traps() {
        return;
    }
    for (i, cell) in cells.iter_mut().enumerate() {
        let at = Coord::new_unchecked(i % COLNO, i / COLNO);
        if world.marks_a_trapped_place(at) {
            cell.trap = Some(match cell.terrain {
                Some(Terrain::Door { .. }) => Trap::TrappedDoor,
                _ => Trap::TrappedChest,
            });
        }
    }
}
