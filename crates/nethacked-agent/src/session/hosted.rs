//! What a host that keeps no screen asks of a session, beside its commands.

use nethacked_sim::Coord;

use super::AgentSession;
use crate::messages::MessageRing;

/// What `^P` recalled at [`AgentSession::recall_mark`].
pub struct RecallMark(MessageRing);

impl AgentSession {
    /// The lines of the last command's prompt that are not the question itself: its text
    /// begins with them.
    pub fn asked_said(&self) -> &[String] {
        &self.asked_said
    }

    /// The lines placed on a square since this was last called, with their squares.
    pub fn take_placed(&mut self) -> Vec<(Coord, String)> {
        std::mem::take(&mut self.placed)
    }

    /// The `^P` ring as it is, to be put back by [`Self::forget_since`].
    pub fn recall_mark(&self) -> RecallMark {
        RecallMark(self.ring.clone())
    }

    /// Takes the lines heard since `mark` out of the `^P` ring.
    pub fn forget_since(&mut self, mark: RecallMark) {
        self.ring = mark.0;
    }
}
