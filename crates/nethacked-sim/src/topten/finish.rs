//! C `topten`: the ended game's lines in the record and the extended log, and what is said of it.

use nethacked_i18n::Messages;

use super::list::score_page;
use super::rank::rank;
use super::record_line;
use crate::end::{EndHow, Killer};
use crate::world::SimulationWorld;
use crate::GameEvent;

impl SimulationWorld {
    /// Writes the end `how` by `killer` in the record, which a game of the debug or the explore
    /// mode leaves alone, and keeps the lines for the player with the end. An answer that
    /// `stopped` the disclosure leaves out the list, and its window.
    // C: topten.c topten
    pub(crate) fn topten(
        &mut self,
        (how, killer): (EndHow, &Killer),
        stopped: bool,
        ev: &mut Vec<GameEvent>,
    ) {
        if how == EndHow::Panicked {
            return; // C `program_state.panicking`
        }
        let mut t0 = self.new_entry(killer, how);
        let xlog = self.writexlentry(&t0, killer, how);
        ev.push(GameEvent::GameEnded { xlog });
        let (mut line, mut lines) = (String::new(), vec![String::new()]);
        if self.wizard() || self.discover() {
            lines.push(Messages::topten_not_checked(self.wizard(), self.locale).into());
        } else {
            line = record_line(&t0);
            let ranking = rank(&self.host.scores, &t0);
            let shown = (self.progress.urexp, self.locale);
            if t0.points < super::POINTSMIN {
                t0.points = 0;
            }
            lines = score_page(&ranking, &t0, (&self.options.end, stopped), shown);
            if ranking.rewrite {
                self.host.scores = ranking.list;
            }
        }
        if stopped && self.options.end.toptenwin {
            lines.clear(); // its window is not displayed
        }
        if let Some(end) = self.ending.game.as_mut() {
            (end.record_line, end.score_list) = (line, lines);
        }
    }
}
