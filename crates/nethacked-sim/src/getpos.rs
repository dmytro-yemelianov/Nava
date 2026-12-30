//! C `getpos.c`: where a square lies, in words, and what a square shows that is worth a stop.
//! The cursor itself is `GetposCursor` of the agent.

// C's map symbol names (`cmap::S_ndoor`).
#![allow(non_upper_case_globals)]

use nethacked_arena::ItemId;
use nethacked_core::Coord;
use nethacked_data::symbols::cmap::*;
use nethacked_i18n::{GetposLine, Messages};
use nethacked_types::TrapType;

use crate::events::GameEvent;
use crate::question::row_letter;
use crate::question::{AskForm, QuestionRow, Then};
use crate::trap::pits::xytodir;
use crate::uhitm::Shown;
use crate::world::{say, SimulationWorld};

mod gather;
mod help;
mod shown;
pub use gather::Within;
pub use help::GetposAsk;
pub use nethacked_i18n::{Gfilter, Gloc};
pub use shown::truncate_to_map;

/// C `dxdy_to_dist_descr(dx, dy, fulldir)`: "here", "northwest" or "2north,3east"; the short
/// form of the last is "2n,3e".
// C: getpos.c dxdy_to_dist_descr
pub(crate) fn dxdy_to_dist_descr(
    dx: i32,
    dy: i32,
    fulldir: bool,
    word: impl Fn(&'static str) -> String,
) -> String {
    let ns = if dy > 0 { "south" } else { "north" };
    let ew = if dx > 0 { "east" } else { "west" };
    if dx == 0 && dy == 0 {
        return word("here");
    }
    if xytodir(dx, dy).is_some() {
        // explicit direction; 'one step' is implicit
        return word(match (dx, dy) {
            (0, _) => ns,
            (_, 0) => ew,
            (1.., 1..) => "southeast",
            (1.., _) => "northeast",
            (_, 1..) => "southwest",
            _ => "northwest",
        });
    }
    let dir = |full: &'static str| word(if fulldir { full } else { &full[..1] });
    let part = |d: i32, full| (d != 0).then(|| format!("{}{}", d.abs(), dir(full)));
    let parts: Vec<String> = [part(dy, ns), part(dx, ew)].into_iter().flatten().collect();
    parts.join(",")
}

/// Whether `sym` is one of a door, whole or broken, or of a drawbridge.
// C: part of gather_locs_interesting (getpos.c), GLOC_DOOR
pub(crate) fn is_door(sym: usize) -> bool {
    (S_vodoor..=S_hcdoor).contains(&sym)
        || (S_vodbridge..=S_hcdbridge).contains(&sym)
        || sym == S_ndoor
}

/// Whether `sym` is of the ground that every level is full of.
// C: part of gather_locs_interesting (getpos.c), GLOC_INTERESTING
fn is_common(sym: usize) -> bool {
    (S_stone..=S_trwall).contains(&sym)
        || [S_tree, S_bars, S_ice, S_air, S_cloud].contains(&sym)
        || [S_lava, S_lavawall, S_pool, S_water, S_ndoor].contains(&sym)
        || (S_room..=S_darkroom).contains(&sym)
        || (S_corr..=S_litcorr).contains(&sym)
}

impl SimulationWorld {
    /// Where `at` is, in the form `cmode` of the option `whatis_coord`; "" with `n`.
    // C: getpos.c coord_desc
    pub fn coord_desc(&self, at: Coord, cmode: char) -> String {
        match cmode {
            'f' | 'c' => {
                let hero = self.hero_coord();
                let dx = at.x as i32 - hero.x as i32;
                let dy = at.y as i32 - hero.y as i32;
                let word = |en| Messages::way_word(en, self.locale).to_string();
                format!("({})", dxdy_to_dist_descr(dx, dy, cmode == 'f', word))
            }
            'm' => format!("<{},{}>", at.x, at.y),
            // map line 0 is screen row 2
            's' => format!("[{:02},{:02}]", at.y + 2, at.x),
            _ => String::new(),
        }
    }

    /// [`Self::coord_desc`] in the form of the option, or in `form` with none.
    pub(crate) fn told_place(&self, at: Coord, form: char) -> String {
        let cmode = match self.options.getpos.coord {
            'n' => form,
            told => told,
        };
        self.coord_desc(at, cmode)
    }

    /// The vibrating square, once she has seen it.
    // C: getpos.c known_vibrating_square_at
    pub fn known_vibrating_square_at(&self, at: Coord) -> bool {
        let is_it = |kind| kind == TrapType::VibratingSquare;
        self.invocation_pos(at)
            && (self.level.traps.get(&at)).is_some_and(|t| t.tseen && is_it(t.trap_type))
    }

    /// Whether what the map shows at `at` is no ground like any other (C `GLOC_INTERESTING`).
    /// The other kinds are [`Self::gather_locs`]'s.
    // C: getpos.c gather_locs_interesting
    pub(crate) fn gather_locs_interesting(&self, at: Coord) -> bool {
        let shown = match self.map_shows(at) {
            _ if self.shows_engraving(at).is_some() => true,
            Shown::Cmap(sym) => is_door(sym) || !is_common(sym),
            Shown::Unexplored => false,
            _ => true,
        };
        shown || self.known_vibrating_square_at(at)
    }

    /// The menu of the things of the kind `gloc`, each with its square, and its title; else
    /// what she is told when there is none. `travel`: she picks where to go. Each square is
    /// looked at.
    // C: getpos.c getpos_menu
    pub fn getpos_targets(
        &mut self,
        gloc: Gloc,
        within: Within,
        travel: bool,
    ) -> Result<(String, Vec<(Coord, String)>), String> {
        let filter = match within {
            Within::All => Gfilter::None,
            Within::View => Gfilter::View,
            Within::Area { .. } => Gfilter::Area,
        };
        // hers is the first
        let squares = self.gather_locs(gloc, within).split_off(1);
        if squares.is_empty() {
            return Err(GetposLine::NoTargets(gloc, filter).text(self.locale));
        }
        let rows = squares.into_iter().map(|at| {
            let what = self.describe_square(at).first;
            let place = self.coord_desc(at, self.options.getpos.coord);
            (at, format!("{what} {place}").trim_end().to_string())
        });
        let rows = rows.collect();
        let title = Messages::pick_target(gloc, filter, travel, self.locale);
        Ok((title, rows))
    }

    /// The menu of where to travel, for `m _`.
    // C: cmd.c dotravel; getpos.c getpos_menu
    pub(crate) fn getpos_menu(&mut self, events: &mut Vec<GameEvent>) {
        let (prompt, found) = match self.getpos_targets(Gloc::Interesting, Within::View, true) {
            Ok(menu) => menu,
            Err(line) => return say(events, &line),
        };
        let row = |(i, (_, text)): (usize, &(Coord, String))| QuestionRow {
            item: ItemId::default(),
            letter: row_letter(i),
            text: text.clone(),
        };
        let rows = found.iter().enumerate().map(row).collect();
        let goals = found.into_iter().map(|(at, _)| at).collect();
        let heads = Vec::new();
        self.ask(
            prompt,
            AskForm::Menu { rows, heads },
            Then::TravelGoal { goals },
        );
    }
}

#[cfg(test)]
mod tests {
    use nethacked_i18n::Locale;

    use super::*;

    #[test]
    fn the_way_is_long_or_short() {
        let way = |dx, dy, full| {
            dxdy_to_dist_descr(dx, dy, full, |en| Messages::way_word(en, Locale::En).into())
        };
        assert_eq!(way(0, 0, false), "here");
        assert_eq!(way(-1, 1, false), "southwest");
        assert_eq!(way(3, -2, false), "2n,3e");
        assert_eq!(way(3, -2, true), "2north,3east");
        assert_eq!(way(-4, 0, false), "4w");
    }
}
