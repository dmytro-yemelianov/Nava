//! The keys of the cursor that change how it works.

use super::{switch, CursorStep, GetposCursor};
use crate::session::AgentSession;
use nethacked_i18n::GetposLine;
use nethacked_sim::Gfilter;

impl GetposCursor {
    // C: getpos.c getpos, NHKF_GETPOS_AUTODESC
    pub(super) fn toggle_description(&mut self, session: &mut AgentSession) -> CursorStep {
        let on = !self.describes(session);
        match &mut self.browse {
            Some(browse) => *browse = on,
            None => switch(session, "autodescribe", on),
        }
        let world = session.world();
        let verbose = world.options.verbose;
        let line = GetposLine::Autodescribe { verbose, on }.text(world.locale);
        match on {
            true => self.says(session, vec![line]),
            false => self.aims(session, vec![line]),
        }
    }

    /// `"`, `!` and `*`: settings that last, the options of `O`.
    // C: getpos.c getpos, NHKF_GETPOS_LIMITVIEW, NHKF_GETPOS_MENU, NHKF_GETPOS_MOVESKIP
    pub(super) fn setting(&mut self, session: &mut AgentSession, key: char) -> CursorStep {
        let options = &session.world().options;
        let (menu, moveskip) = (!options.getpos.menu, !options.getpos.moveskip);
        let line = match key {
            '!' => {
                switch(session, "whatis_menu", menu);
                GetposLine::Menu(menu)
            }
            '*' => {
                switch(session, "whatis_moveskip", moveskip);
                GetposLine::Moveskip(moveskip)
            }
            _ => {
                let (next, value) = match session.world().getloc_filter() {
                    Gfilter::None => (Gfilter::View, "view"),
                    Gfilter::View => (Gfilter::Area, "area"),
                    Gfilter::Area => (Gfilter::None, "none"),
                };
                session.set_quietly(&format!("whatis_filter:{value}"));
                self.lists = Default::default();
                GetposLine::Filter(next)
            }
        };
        let line = line.text(session.world().locale);
        self.says(session, vec![line])
    }
}
