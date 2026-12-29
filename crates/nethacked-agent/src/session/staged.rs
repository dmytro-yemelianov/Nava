//! The ways to the world: public only with the feature `staging`, which tests turn on to set up
//! a scene. A frontend reads [`AgentSession::view`] and acts by the session's commands.

use super::AgentSession;
use nethacked_sim::SimulationWorld;

/// Each function twice: `pub` with `staging`, `pub(crate)` without it.
macro_rules! staged {
    ($($(#[$doc:meta])* fn $name:ident($($args:tt)*) -> $ret:ty $body:block)*) => {$(
        #[cfg(feature = "staging")]
        $(#[$doc])*
        pub fn $name($($args)*) -> $ret $body

        // `reset` has no caller in the crate itself.
        #[cfg(not(feature = "staging"))]
        #[allow(dead_code)]
        $(#[$doc])*
        pub(crate) fn $name($($args)*) -> $ret $body
    )*};
}

impl AgentSession {
    staged! {
        /// Wrap an existing world (e.g. a fixture mutated before construction).
        fn new_with_world(world: SimulationWorld) -> Result<Self, String> {
            Self::from_world(world)
        }

        /// The world as of the last step.
        fn world(&self) -> &SimulationWorld {
            &self.world
        }

        /// Mutable world; the next observation sees the change.
        fn world_mut(&mut self) -> &mut SimulationWorld {
            &mut self.world
        }

        /// Reset to a fresh world (new game).
        fn reset(&mut self, world: SimulationWorld) -> Result<(), String> {
            self.world = world;
            self.world.update_memory();
            self.last_events.clear();
            self.ring.clear();
            self.count = 0;
            Ok(())
        }
    }
}
