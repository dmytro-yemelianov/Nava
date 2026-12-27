//! Quitting and the ways about the disclosure: card E1 ports end.c's part.

use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// C `done2`: card E1; `#quit` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card E1
    pub(crate) fn done2(&mut self, _events: &mut Vec<GameEvent>) {
        self.entered_stub("done2");
    }

    /// C `done_object_cleanup`: card E1; `really_done` and `dosave0` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card E1
    pub(crate) fn done_object_cleanup(&mut self, _events: &mut Vec<GameEvent>) {
        self.entered_stub("done_object_cleanup");
    }

    /// C `should_query_disclose_option`: card E1; `disclose`; it returns whether to ask and the default answer calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card E1
    pub(crate) fn should_query_disclose_option(&mut self, _category: char) -> (bool, char) {
        self.entered_stub("should_query_disclose_option");
        (false, 'n')
    }
}
