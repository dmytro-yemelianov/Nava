//! What a dead hero leaves: card B1 ports bones.c's making.

use crate::end::EndHow;
use crate::world::SimulationWorld;
use nethacked_arena::{ActorId, ItemId};
use nethacked_types::Coord;

impl SimulationWorld {
    /// C `can_make_bones`: card B1; `savebones`'s caller `really_done` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card B1
    pub(crate) fn can_make_bones(&mut self) -> bool {
        self.entered_stub("can_make_bones");
        false
    }

    /// C `drop_upon_death`: card B1; `savebones` and `finish_paybill` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card B1
    pub(crate) fn drop_upon_death(
        &mut self,
        _mon: Option<ActorId>,
        _cont: Option<ItemId>,
        _at: Coord,
    ) {
        self.entered_stub("drop_upon_death");
    }

    /// C `newebones`: card B1; `savebones` and `restmon` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card B1
    pub(crate) fn newebones(&mut self, _mon: ActorId) {
        self.entered_stub("newebones");
    }

    /// C `savebones`: card B1; `really_done` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card B1
    pub(crate) fn savebones(&mut self, _how: EndHow, _when: Option<i64>, _corpse: Option<ItemId>) {
        self.entered_stub("savebones");
    }
}
