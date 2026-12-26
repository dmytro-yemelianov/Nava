//! C `enlightenment` of the end of a game: the engine's page.

use nethacked_sim::insight::Final;
use nethacked_sim::{GameEnd, GameEvent};

use crate::session::AgentSession;

impl AgentSession {
    /// The page of her attributes. The engine draws to build it, and every
    /// answer to a question of the end asks for it again, so it is built once
    /// for each language and kept.
    // C: end.c disclose, dump_everything
    pub(crate) fn attributes_page(&mut self, end: &GameEnd) -> Vec<String> {
        let locale = self.world().locale;
        if let Some((_, page)) = self.end_attributes.as_ref().filter(|(l, _)| *l == locale) {
            return page.clone();
        }
        let fin = Final::of(end.how);
        let page = self.world_mut();
        let page = page.enlightenment(true, true, fin, &mut Vec::new());
        let page = match page {
            GameEvent::Page { title, mut lines } => {
                lines.insert(0, title);
                lines
            }
            _ => Vec::new(),
        };
        self.end_attributes = Some((locale, page.clone()));
        page
    }
}
