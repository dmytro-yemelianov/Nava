//! The help of the cursor (C getpos.c `getpos_help`).

use crate::options::named_keys;
use nethacked_i18n::{GetposHelp as Line, Gfilter, Gloc};

use crate::detect::{TER_MAP, TER_MON, TER_OBJ};
use crate::question::BrowseView;
use crate::world::SimulationWorld;

/// What the question that opened a cursor asks for (C `getpos`'s arguments).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetposAsk {
    /// C's `goal`, in the language of the game.
    pub goal: String,
    /// `goal` is pager.c's `what_is_a_location`: the four keys that pick differ.
    pub look: bool,
    /// Only monsters are of use (C `goal` is "a monster").
    pub monster: bool,
    /// A key that means nothing does not end the cursor.
    pub force: bool,
    /// C `iflags.getloc_travelmode`.
    pub travel: bool,
}

/// The pairs of the cursor's keys and what they step to.
pub(super) const PAIRS: [(char, char, Gloc); 5] = [
    ('m', 'M', Gloc::Mons),
    ('o', 'O', Gloc::Objs),
    ('d', 'D', Gloc::Door),
    ('x', 'X', Gloc::Explore),
    ('a', 'A', Gloc::Interesting),
];

impl SimulationWorld {
    /// `iflags.getloc_filter`.
    pub fn getloc_filter(&self) -> Gfilter {
        match self.options.getpos.filter {
            'v' => Gfilter::View,
            'a' => Gfilter::Area,
            _ => Gfilter::None,
        }
    }

    /// The window of `?` at a cursor; `marks`: the question takes some squares only.
    // C: getpos.c getpos_help
    pub fn getpos_help(&self, ask: &GetposAsk, marks: bool) -> Vec<String> {
        let mode = self.browsed().map_or(0, |view| view.ter_typ);
        let shows = |layer| mode == 0 || mode & layer != 0;
        let skip = self.options.getpos.moveskip;
        let mut lines = vec![
            Line::Move(&ask.goal),
            Line::FastMove { skip },
            Line::Prefix,
            Line::Symbol,
            Line::Yourself,
        ];
        let pairs = PAIRS.iter().filter(|(_, _, gloc)| match gloc {
            Gloc::Mons => shows(TER_MON),
            _ if ask.monster => false,
            Gloc::Objs => shows(TER_OBJ),
            _ => shows(TER_MAP),
        });
        lines.extend(pairs.map(|&(next, prev, gloc)| Line::Pair {
            keys: (next, prev),
            gloc,
            filter: self.getloc_filter(),
            menu: self.options.getpos.menu,
        }));
        if !ask.monster {
            lines.push(Line::Moveskip { skip: !skip });
            if !self.browsed().is_some_and(BrowseView::detects) {
                lines.extend([Line::Menu, Line::Filter]);
            }
            if mode == 0 {
                let valid = marks.then_some([Line::Valid, Line::Marks]);
                lines.extend(valid.into_iter().flatten());
                // C makes a line about `whatis_coord` here and never puts it in the window
                lines.push(Line::Describe);
            }
        }
        if mode == 0 || ask.monster {
            lines.push(Line::Pick { look: ask.look });
            if ask.look {
                let asks = self.options.help && !ask.force;
                lines.push(Line::PickVerbose);
                lines.push(Line::PickAsk { asks });
                lines.extend([Line::PickQuick, Line::PickOnce]);
            }
        }
        if !ask.force {
            lines.push(Line::Leave);
        }
        let pad = self.options.screen.number_pad;
        let text = |line: Line| named_keys(pad, &line.text(self.locale), true);
        let mut window: Vec<String> = lines.into_iter().map(text).collect();
        window.push(String::new());
        window
    }
}
