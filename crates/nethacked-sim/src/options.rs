//! The options the engine keeps (C `struct flag` and `a11y`), with C's
//! defaults of optlist.h, and the mode of play (C `flags.debug` and
//! `flags.explore`). Both are saved with the game. A field is here when the
//! engine reads it or has a marker that will; how the player sets one is the
//! interface's (M8c).

use crate::world::SimulationWorld;
use nethacked_data::option_defaults as d;
use serde::{Deserialize, Serialize};

/// The options, each named as C's `NHOPTB` or `NHOPTC` names it.
// C: options.c initoptions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    /// `flags.acoustics`: off counts as deaf.
    pub acoustics: bool,
    /// `flags.autodig`: moving while wielding a pick digs.
    pub autodig: bool,
    /// `flags.autoopen`: walking into a door tries to open it.
    pub autoopen: bool,
    /// `flags.pickup`: pick things up by walking on them.
    pub autopickup: bool,
    /// `flags.autoquiver`: fill an empty quiver when firing.
    pub autoquiver: bool,
    /// `flags.invlet_constant`: objects keep their letters.
    pub fixinv: bool,
    /// `flags.lootabc`: a, b, c rather than o, i, c when looting.
    pub lootabc: bool,
    /// `flags.mention_decor`: tell of features walked over.
    pub mention_decor: bool,
    /// `flags.mention_walls`: tell of walls walked into.
    pub mention_walls: bool,
    /// `a11y.mon_movement`: tell of monsters seen moving.
    pub mon_movement: bool,
    /// `flags.pickup_thrown`: autopickup takes what was thrown.
    pub pickup_thrown: bool,
    /// `flags.pushweapon`: the previous weapon becomes the alternate one.
    pub pushweapon: bool,
    /// `flags.sortpack`: group the inventory by type.
    pub sortpack: bool,
    /// `flags.verbose`: the fuller messages.
    pub verbose: bool,
    /// `flags.pickup_types`: the class symbols autopickup takes, all when empty.
    pub pickup_types: String,
    /// `flags.discosort`: the order of the `\` list, `o`, `s`, `c` or `a`.
    pub discosort: char,
    /// `flags.vanq_sortmode`: the order of the vanquished (`VANQ_*`, 0 is by
    /// monster level).
    pub vanq_sortmode: u8,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            acoustics: d::ACOUSTICS,
            autodig: d::AUTODIG,
            autoopen: d::AUTOOPEN,
            autopickup: d::AUTOPICKUP,
            autoquiver: d::AUTOQUIVER,
            fixinv: d::FIXINV,
            lootabc: d::LOOTABC,
            mention_decor: d::MENTION_DECOR,
            mention_walls: d::MENTION_WALLS,
            mon_movement: d::MON_MOVEMENT,
            pickup_thrown: d::PICKUP_THROWN,
            pushweapon: d::PUSHWEAPON,
            sortpack: d::SORTPACK,
            verbose: d::VERBOSE,
            pickup_types: String::new(),
            discosort: 'o',
            vanq_sortmode: 0,
        }
    }
}

/// C's mode of play.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayMode {
    #[default]
    Normal,
    /// C `flags.explore`, the discovery mode.
    Explore,
    /// C `flags.debug`, the debug mode.
    Debug,
}

impl SimulationWorld {
    /// C `wizard` (`flags.debug`): the debug mode.
    // C: flag.h wizard
    pub(crate) fn wizard(&self) -> bool {
        self.play_mode == PlayMode::Debug
    }

    /// C `discover` (`flags.explore`): the explore mode.
    // C: flag.h discover
    pub fn discover(&self) -> bool {
        self.play_mode == PlayMode::Explore
    }
}

#[cfg(test)]
mod tests {
    use super::PlayMode;
    use crate::sight::UTrapType;
    use crate::world::SimulationWorld;

    // C: include/optlist.h NHOPTB, include/flag.h explore, debug
    #[test]
    fn a_new_game_has_c_s_defaults_and_its_mode_is_saved() {
        let mut w = SimulationWorld::new_with_seed(1);
        assert!(w.options.verbose && !w.options.autopickup && w.options.sortpack);
        assert_eq!(w.options.discosort, 'o');
        assert_eq!(w.play_mode, PlayMode::Normal);
        assert!(!w.wizard() && !w.discover());
        w.options.verbose = false;
        w.play_mode = PlayMode::Explore;
        let saved = serde_json::to_string(&w).unwrap();
        let loaded: SimulationWorld = serde_json::from_str(&saved).unwrap();
        assert!(loaded.discover() && !loaded.wizard() && !loaded.options.verbose);
    }

    // C: trap.c climb_pit `else if (u.dz || flags.verbose)`
    #[test]
    fn without_verbose_a_struggle_in_a_pit_is_told_only_for_the_command() {
        let mut w = SimulationWorld::new_with_seed(1);
        w.options.verbose = false;
        w.plight.utraptype = UTrapType::Pit;
        w.plight.utrap = 9;
        let mut events = Vec::new();
        w.climb_pit(false, &mut events);
        assert!(events.is_empty(), "{events:?}");
        w.plight.utrap = 9;
        w.climb_pit(true, &mut events);
        assert!(!events.is_empty());
    }
}
