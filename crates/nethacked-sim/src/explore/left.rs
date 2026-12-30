//! What `explore` tells when it finds no more squares to walk to.

use std::collections::BTreeSet;

use nethacked_data::symbols::cmap::{S_brdnstair, S_dnladder, S_dnstair};
use nethacked_i18n::Messages;
use nethacked_types::Coord;

use super::{beside, squares};
use crate::events::GameEvent;
use crate::world::{say, SimulationWorld};

/// So many things in her way are named, the nearest first.
const NAMED: usize = 3;

impl SimulationWorld {
    /// Where `at` is from where she stands.
    pub(super) fn place_from_her(&self, at: Coord) -> String {
        let me = self.hero_coord();
        let (dx, dy) = (at.x as i32 - me.x as i32, at.y as i32 - me.y as i32);
        Messages::explore_place(dx, dy, self.locale)
    }

    /// Nothing is left: what bars the way to more, of `barred` and the traps she knows, next to
    /// a square she can `reach`; and whether she knows of a way down.
    pub(super) fn tells_what_is_left(
        &mut self,
        barred: &BTreeSet<Coord>,
        reach: impl Fn(Coord) -> bool,
        events: &mut Vec<GameEvent>,
    ) {
        let me = self.hero_coord();
        let leads_on = |w: &Self, at: Coord| {
            let more =
                |n: Coord| !w.known(n) || (w.shown_open(n) && !reach(n) && !barred.contains(&n));
            beside(at).any(more)
        };
        let mut bars: Vec<Coord> = squares()
            .filter(|&at| barred.contains(&at) || self.known_trap(at).is_some())
            .filter(|&at| at != me && self.known(at) && !reach(at) && beside(at).any(&reach))
            .filter(|&at| leads_on(self, at))
            .collect();
        bars.sort_by_key(|at| at.x.abs_diff(me.x).max(at.y.abs_diff(me.y)));
        bars.truncate(NAMED);
        let named: Vec<String> = bars
            .into_iter()
            .map(|at| format!("{} ({})", self.first_match(at), self.place_from_her(at)))
            .collect();
        say(events, Messages::nothing_to_explore(self.locale));
        if !named.is_empty() {
            let line = Messages::explore_barred(&named.join(", "), self.locale);
            say(events, &line);
        }
        if !self.knows_a_way_down() {
            say(events, Messages::explore_no_way_down(self.locale));
        }
    }

    fn knows_a_way_down(&self) -> bool {
        let down = [S_dnstair, S_dnladder, S_brdnstair];
        squares().any(|at| self.shown_ground(at).is_some_and(|sym| down.contains(&sym)))
    }
}
