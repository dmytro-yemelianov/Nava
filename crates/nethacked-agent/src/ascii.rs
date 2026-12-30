//! The 80x21 map as text: the characters of the one screen.

use crate::session::AgentSession;

/// The map as `ROWNO` lines of `COLNO` characters: [`crate::Screen::to_text`]
/// of what the hero perceives and remembers.
pub fn render_ascii_map(session: &AgentSession) -> String {
    session.screen().to_text()
}
