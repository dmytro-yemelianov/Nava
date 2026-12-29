//! The options the engine keeps (C `struct flag`, `iflags` and `a11y`), with C's defaults of
//! optlist.h, and the mode of play (C `flags.debug` and `flags.explore`). Both are saved with the
//! game. An option is read at the field, at each read, and is changed only by the setter
//! ([`SimulationWorld::set_option`], [`NewGameOptions::set`]), by C's name and text.
//!
//! The options of the start that C keeps elsewhere have no field here: blind, deaf, nudist,
//! pauper and reroll are [`Roleplay`](crate::history::Roleplay) of the game's history, and the
//! fruit is the history's `fruits.pl_fruit`.

mod compound;
#[cfg(test)]
mod drawn_tests;
mod end;
mod escapes;
mod exceptions;
mod getpos;
mod keep;
mod keypad;
mod paranoia;
mod patterns;
mod screen;
mod set;
mod shows;
mod toggle;
mod value;

pub use end::{EndOptions, DISCLOSURE_OPTIONS};
pub use exceptions::AutopickupException;
pub use getpos::GetposOptions;
pub(crate) use keep::BURDEN_LETTERS;
pub(crate) use keypad::named_keys;
pub use keypad::pad_key;
pub(crate) use patterns::MESSAGE_SHOWS;
pub use patterns::{MenuColor, MessageShow, MessageType, NO_COLOR};
pub use screen::{ScreenOptions, VI_BRANCH, VI_NAME, VI_NUMBER};
pub use set::{option_of, NewGameOptions, SetOutcome};
pub use shows::Shows;

use crate::world::SimulationWorld;
use nethacked_data::option_defaults as d;
use serde::{Deserialize, Serialize};

pub use d::{
    AUTOUNLOCK_APPLY_KEY, AUTOUNLOCK_FORCE, AUTOUNLOCK_KICK, AUTOUNLOCK_UNTRAP, PARANOID_AUTOALL,
    PARANOID_BONES, PARANOID_BREAKWAND, PARANOID_CONFIRM, PARANOID_DIE, PARANOID_EATING,
    PARANOID_HIT, PARANOID_PRAY, PARANOID_QUIT, PARANOID_REMOVE, PARANOID_SWIM, PARANOID_TRAP,
    PARANOID_WERECHANGE,
};

/// The options, each named as C's `NHOPTB` or `NHOPTC` names it.
// C: options.c initoptions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    /// `a11y.accessiblemsg`: add the place to messages.
    pub accessiblemsg: bool,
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
    /// `iflags.cmdassist`: help for a bad direction.
    pub cmdassist: bool,
    /// What the options of the screen and of its messages say.
    pub shows: Shows,
    /// What the options of a frontend's screen, keys and menus say.
    pub screen: ScreenOptions,
    /// `flags.confirm`: ask before hitting the tame or peaceful.
    pub confirm: bool,
    /// `flags.nopick_dropped`: leave what she dropped.
    pub dropped_nopick: bool,
    /// `iflags.fireassist`: firing tries to help.
    pub fireassist: bool,
    /// `flags.invlet_constant`: objects keep their letters.
    pub fixinv: bool,
    /// `flags.goldX` (C `goldX`): gold is unknown or uncursed.
    pub gold_x: bool,
    /// `flags.help`: all there is in the look.
    pub help: bool,
    /// `flags.implicit_uncursed`: "uncursed" is left out.
    pub implicit_uncursed: bool,
    /// `flags.lootabc`: a, b, c rather than o, i, c when looting.
    pub lootabc: bool,
    /// `flags.mention_decor`: tell of features walked over.
    pub mention_decor: bool,
    /// `a11y.glyph_updates`: tell of changes on the map.
    pub mention_map: bool,
    /// `flags.mention_walls`: tell of walls walked into.
    pub mention_walls: bool,
    /// `a11y.mon_movement`: tell of monsters seen moving.
    pub mon_movement: bool,
    /// `flags.pickup_stolen`: autopickup takes what was stolen.
    pub pickup_stolen: bool,
    /// `flags.pickup_thrown`: autopickup takes what was thrown.
    pub pickup_thrown: bool,
    /// `iflags.pricequotes`: show prices once seen.
    pub price_quotes: bool,
    /// `flags.pushweapon`: the previous weapon becomes the alternate one.
    pub pushweapon: bool,
    /// `flags.quick_farsight`: no browsing of the map.
    pub quick_farsight: bool,
    /// `flags.rest_on_space`: space rests.
    pub rest_on_space: bool,
    /// `flags.safe_dog`: no hitting of pets.
    pub safe_pet: bool,
    /// `flags.safe_wait`: no waiting next to a hostile.
    pub safe_wait: bool,
    /// `flags.showrace`: show the race rather than the role.
    pub showrace: bool,
    /// `flags.sortpack`: group the inventory by type.
    pub sortpack: bool,
    /// `a11y.mon_notices`: tell of monsters spotted.
    pub spot_monsters: bool,
    /// `flags.tips`: show tips.
    pub tips: bool,
    /// `flags.travelcmd`: travel by a click.
    pub travel: bool,
    /// `flags.verbose`: the fuller messages.
    pub verbose: bool,
    /// `flags.legacy`: the introduction of a new game. Start only.
    pub legacy: bool,
    /// `flags.autounlock`: the `AUTOUNLOCK_*` bits.
    pub autounlock: u8,
    /// The symbol `boulder` sets, C `ov_primary_syms[SYM_BOULDER]`.
    pub boulder: Option<char>,
    /// `flags.inv_order`: the class symbols in the order of the pack.
    pub packorder: String,
    /// `flags.paranoia_bits`: the `PARANOID_*` bits.
    pub paranoid_confirmation: u32,
    /// `flags.pickup_burden`: the encumbrance (0 none to 5 overloaded) past which she is asked.
    pub pickup_burden: u8,
    /// `flags.pickup_types`: the class symbols autopickup takes, all when empty.
    pub pickup_types: String,
    /// `flags.pile_limit`: from how many objects a pile is not listed; 0 lists all.
    pub pile_limit: u32,
    /// `sortdiscoveries`, C `flags.discosort`: `o`, `s`, `c` or `a`.
    pub discosort: char,
    /// `flags.sortloot`: `n` none, `l` loot, `f` full.
    pub sortloot: char,
    /// `sortvanquished`, C `flags.vanq_sortmode` (`VANQ_*`, 0 is by monster level).
    pub vanq_sortmode: u8,
    /// What the keys of the cursor change.
    pub getpos: GetposOptions,
    /// `gc.catname`. Start only.
    pub catname: String,
    /// `gd.dogname`. Start only.
    pub dogname: String,
    /// `gh.horsename`. Start only.
    pub horsename: String,
    /// `flags.bones`: save and load bones files. Start only.
    pub bones: bool,
    /// What the end of a game shows.
    pub end: EndOptions,
    /// `flags.tutorial`. Start only.
    pub tutorial: bool,
    /// C `opt_set_in_config[opt_tutorial]`: it was set, and she is not asked.
    pub tutorial_set: bool,
    /// The mode a new game starts in (`playmode`). Start only.
    pub playmode: PlayMode,
    /// C `ga.apelist`, the newest first.
    pub autopickup_exceptions: Vec<AutopickupException>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            accessiblemsg: d::ACCESSIBLEMSG,
            acoustics: d::ACOUSTICS,
            autodig: d::AUTODIG,
            autoopen: d::AUTOOPEN,
            autopickup: d::AUTOPICKUP,
            autoquiver: d::AUTOQUIVER,
            cmdassist: d::CMDASSIST,
            shows: Shows::default(),
            screen: ScreenOptions::default(),
            confirm: d::CONFIRM,
            dropped_nopick: d::DROPPED_NOPICK,
            fireassist: d::FIREASSIST,
            fixinv: d::FIXINV,
            gold_x: d::GOLDX,
            help: d::HELP,
            implicit_uncursed: d::IMPLICIT_UNCURSED,
            lootabc: d::LOOTABC,
            mention_decor: d::MENTION_DECOR,
            mention_map: d::MENTION_MAP,
            mention_walls: d::MENTION_WALLS,
            mon_movement: d::MON_MOVEMENT,
            pickup_stolen: d::PICKUP_STOLEN,
            pickup_thrown: d::PICKUP_THROWN,
            price_quotes: d::PRICE_QUOTES,
            pushweapon: d::PUSHWEAPON,
            quick_farsight: d::QUICK_FARSIGHT,
            rest_on_space: d::REST_ON_SPACE,
            safe_pet: d::SAFE_PET,
            safe_wait: d::SAFE_WAIT,
            showrace: d::SHOWRACE,
            sortpack: d::SORTPACK,
            spot_monsters: d::SPOT_MONSTERS,
            tips: d::TIPS,
            travel: d::TRAVEL,
            verbose: d::VERBOSE,
            legacy: d::LEGACY,
            autounlock: d::AUTOUNLOCK,
            boulder: None,
            packorder: d::PACKORDER.into(),
            paranoid_confirmation: d::PARANOID_CONFIRMATION,
            pickup_burden: d::PICKUP_BURDEN,
            pickup_types: d::PICKUP_TYPES.into(),
            pile_limit: d::PILE_LIMIT,
            discosort: d::SORTDISCOVERIES,
            sortloot: d::SORTLOOT,
            vanq_sortmode: d::SORTVANQUISHED,
            getpos: GetposOptions::default(),
            catname: d::CATNAME.into(),
            dogname: d::DOGNAME.into(),
            horsename: d::HORSENAME.into(),
            bones: d::BONES,
            end: EndOptions::default(),
            tutorial: d::TUTORIAL,
            tutorial_set: false,
            playmode: PlayMode::Normal,
            autopickup_exceptions: Vec::new(),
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
    pub fn wizard(&self) -> bool {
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
    use nethacked_data::option_defaults as d;

    // C: include/optlist.h NHOPTB, include/flag.h explore, debug
    #[test]
    fn a_new_game_has_c_s_defaults_and_its_mode_is_saved() {
        let mut w = SimulationWorld::new_with_seed(1);
        assert!(w.options.verbose && !w.options.autopickup && w.options.sortpack);
        assert_eq!(w.options.discosort, 'o');
        let start = super::NewGameOptions::default();
        for (name, value) in [
            ("disclose", d::DISCLOSE),
            ("scores", d::SCORES),
            ("playmode", d::PLAYMODE),
        ] {
            assert_eq!(start.value(name).as_deref(), Some(value));
        }
        assert_eq!(w.play_mode, PlayMode::Normal);
        assert!(!w.wizard() && !w.discover());
        assert!(w.set_option("!verbose").accepted);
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
