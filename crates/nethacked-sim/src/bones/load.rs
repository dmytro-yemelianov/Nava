//! A bones level read into a game: card B2 ports bones.c's and restore.c's part.

use crate::events::GameEvent;
use crate::world::SimulationWorld;
use nethacked_arena::ItemId;

impl SimulationWorld {
    /// C `bones_include_name`: card B2; `goto_level` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card B2
    pub(crate) fn bones_include_name(&mut self, _name: &str) -> bool {
        if self.level.bonesinfo.is_empty() {
            return false; // no dead hero's record to look through
        }
        self.entered_stub("bones_include_name");
        false
    }

    /// C `familiar_level_msg`: card B2; `goto_level` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card B2
    pub(crate) fn familiar_level_msg(&mut self, _events: &mut Vec<GameEvent>) {
        self.entered_stub("familiar_level_msg");
    }

    /// C `fix_ghostly_obj`: card B2; `pickup_object` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card B2
    pub(crate) fn fix_ghostly_obj(&mut self, _obj: ItemId) {
        self.entered_stub("fix_ghostly_obj");
    }

    /// C `getbones`: card B2; `mklev` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card B2
    pub(crate) fn getbones(&mut self, _events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("getbones");
        false
    }

    /// C `ghostfruit`: card B2; `restobjchn` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card B2
    pub(crate) fn ghostfruit(&mut self, _obj: ItemId) {
        self.entered_stub("ghostfruit");
    }

    /// C `reset_oattached_mids`: card B2; `getlev` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card B2
    pub(crate) fn reset_oattached_mids(&mut self, _ghostly: bool) {
        self.entered_stub("reset_oattached_mids");
    }

    /// C `reset_region_mids`: card B2; `rest_regions` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card B2
    pub(crate) fn reset_region_mids(&mut self, _region: usize) {
        self.entered_stub("reset_region_mids");
    }
}
