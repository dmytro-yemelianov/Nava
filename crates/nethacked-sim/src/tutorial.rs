//! The tutorial: what it puts aside, the callbacks of its script and its two questions.
//! What `nh.gamestate` moves is in `aside`.

mod aside;

use crate::carry_over::utotype;
use crate::events::GameEvent;
use crate::question::{AskForm, QuestionRow, Said, Then};
use crate::whatdoes::cmd_from_ecname;
use crate::wish::Wished;
use crate::world::{say, SimulationWorld};
use nethacked_arena::{ActorRecord, ItemId};
use nethacked_data::{MonsterSpeciesId, ObjIdx};
use nethacked_i18n::Messages;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// C `NHCB_*` (hack.h): when a script's callback runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Nhcb {
    CmdBefore,
    LvlEnter,
    LvlLeave,
    EndTurn,
}

impl Nhcb {
    /// The one of the name.
    // C: nhlua.c nhcb_name
    fn of(hook: &str) -> Option<Self> {
        Some(match hook {
            "cmd_before" => Self::CmdBefore,
            "level_enter" => Self::LvlEnter,
            "level_leave" => Self::LvlLeave,
            "end_turn" => Self::EndTurn,
            _ => return None,
        })
    }
}

/// One callback a script registered: when, and the Lua function's name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Callback {
    pub when: Nhcb,
    pub func: String,
}

/// C `gg.gmst_*`: what `nh.gamestate` puts aside on the way in and gives back on the way out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PutAside {
    /// C `gmst_moves`.
    pub moves: u64,
    /// C `gmst_invent`: the pack in the order it is given back, each with the bits of what
    /// was worn; the things are on no list meanwhile.
    pub pack: Vec<(ItemId, u32)>,
    /// The `$` stack of `gmst_invent`: how much, and its `o_id`.
    pub gold: (u32, Option<u32>, bool),
    pub hero: HeroAside,
    /// C `gmst_disco`: each class's discoveries. C keeps no more of `objects[]`.
    pub discoveries: Vec<Vec<ObjIdx>>,
    pub vitals: Vitals,
    /// C `gmst_spl_book`.
    pub spells: Vec<crate::spell::Spell>,
}

/// C `gmst_ubak` (`struct u`), as the engine keeps it in fields. Her hunger is not here: she
/// comes back as sated as a new hero (`init_uhunger`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeroAside {
    pub actor: ActorRecord,
    pub hero: nethacked_types::Hero,
    pub props: crate::props::HeroProps,
    pub conducts: nethacked_types::ConductTracker,
    pub gods: crate::gods::HeroGods,
    pub plight: crate::sight::HeroPlight,
    pub ball_chain: crate::ball::BallChain,
    pub rooms: crate::world::HeroRooms,
    /// Of this the parts that are of `struct u` come back.
    pub progress: crate::progress::HeroProgress,
    pub luck: i32,
    /// C `u.ualign.record` and `u.ublessed`.
    pub alignment_record: i32,
    pub ublessed: i32,
    /// C `u.umovement`.
    pub umovement: u32,
    pub pw: u32,
    pub max_pw: u32,
    /// C `u.usptime` and `u.uspmtime`.
    pub spell_protection: (u8, u8),
    pub umoney0: u32,
    pub umortality: u32,
    pub ugrave_arise: crate::end::GraveArise,
}

/// C `gmst_mvitals` (`svm.mvitals`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vitals {
    pub born: BTreeMap<MonsterSpeciesId, u8>,
    pub flags: BTreeMap<MonsterSpeciesId, u8>,
    pub died: BTreeMap<MonsterSpeciesId, u8>,
    pub photographed: BTreeSet<MonsterSpeciesId>,
}

/// The tutorial's part of the game. It is saved, a decided difference: C disables saving
/// in the tutorial (nhlua.c nhl_gamestate).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TutorialState {
    pub aside: Option<Box<PutAside>>,
    pub callbacks: Vec<Callback>,
    /// `tutorial_turn` has given its ration.
    pub ration_given: bool,
    /// C `u.ucamefrom`: the branch and level she came from.
    pub came_from: Option<(i16, i16)>,
    /// C `iflags.nofollowers`: the level change leaves her pets.
    #[serde(skip)]
    pub nofollowers: bool,
    /// The host answers questions, so a new game may ask "Do you want a tutorial?"
    /// ([`crate::options::NewGameOptions::asks_tutorial`]). It is taken as the game begins, so
    /// a save has it only at the question of the reroll.
    pub asks: bool,
    /// [`crate::options::NewGameOptions::tutorial_key`], as `asks` is taken.
    pub skip_key: Option<char>,
    /// C disregards the option `mention_decor` until the question of the tutorial is settled
    /// and she stands where she begins (options.c initoptions_finish).
    pub decor_waits: bool,
    /// The options a level's script changed and she has not set since: they hold for this
    /// game only (C writes no configuration file by itself).
    pub script_options: BTreeSet<String>,
}

impl SimulationWorld {
    /// The menu "Do you want a tutorial?"; `again` after a pick of nothing.
    // C: options.c ask_do_tutorial
    pub fn ask_tutorial(&mut self, again: bool) {
        let loc = self.locale;
        let row = |yes, letter| QuestionRow {
            item: ItemId::default(),
            letter,
            text: Messages::tutorial_row(yes, loc).into(),
        };
        let rows = vec![row(true, 'y'), row(false, 'n')];
        let key = self.progress.tutorial.skip_key;
        let note = key.map_or_else(
            || Messages::tutorial_skip(loc).to_string(),
            |key| Messages::tutorial_skip_key(key, loc),
        );
        let mut heads = vec![(rows.len(), note)];
        if again {
            heads.push((rows.len(), Messages::tutorial_choose(loc).to_string()));
        }
        let prompt = Messages::tutorial_question(loc).to_string();
        self.ask(prompt, AskForm::Menu { rows, heads }, Then::Tutorial);
    }

    /// The answer of [`Self::ask_tutorial`]: asked again until she picks or leaves.
    // C: options.c ask_do_tutorial
    pub(crate) fn tutorial_answered(&mut self, said: Said, events: &mut Vec<GameEvent>) {
        match said {
            Said::Picks(picks) if picks.is_empty() => self.ask_tutorial(true),
            Said::Picks(picks) if picks[0].0 == 0 => self.enter_tutorial(events),
            _ => self.decor_settled(),
        }
    }

    /// Whether the ground is told of where she walks: the option `mention_decor`, once it is
    /// heeded.
    pub(crate) fn mentions_decor(&self) -> bool {
        self.options.mention_decor && !self.progress.tutorial.decor_waits
    }

    /// The option `mention_decor` holds from now on.
    // decided: C reads it from the configuration file again also when it loads a game or leaves
    // the tutorial by `#quit`, over what she set since; the host keeps what she sets as hers
    // C: cfgfiles.c rcfile_only_this_option; part of options.c optfn_boolean
    pub(crate) fn decor_settled(&mut self) {
        self.progress.tutorial.decor_waits = false;
        self.move_ctx.told.prev_decor = 0; // STONE
    }

    /// Before the first command of a new game. She is asked unless the option was set, and
    /// only by a host that can answer.
    // C: allmain.c maybe_do_tutorial; options.c ask_do_tutorial
    pub(crate) fn maybe_do_tutorial(&mut self, events: &mut Vec<GameEvent>) {
        let asks = std::mem::take(&mut self.progress.tutorial.asks);
        if self.find_level("tut-1").is_none() {
            return self.decor_settled();
        }
        match self.options.tutorial_set {
            true if self.options.tutorial => self.enter_tutorial(events),
            false if asks => self.ask_tutorial(false),
            _ => self.decor_settled(),
        }
    }

    /// Into the tutorial, without her pet.
    // C: allmain.c maybe_do_tutorial, moveloop
    fn enter_tutorial(&mut self, events: &mut Vec<GameEvent>) {
        let Some(tut) = self.find_level("tut-1").map(|sp| sp.dlevel) else {
            return;
        };
        let uz = self.u_uz();
        self.progress.tutorial.came_from = Some((uz.dnum, uz.dlevel));
        self.progress.tutorial.nofollowers = true;
        self.progress.tutorial.decor_waits = true;
        let line = Messages::entering_tutorial(self.locale);
        self.schedule_goto((tut.dnum, tut.dlevel), 0, Some(line), None);
        self.deferred_goto(events);
        self.look_round(events);
        self.progress.tutorial.nofollowers = false;
        self.decor_settled();
    }

    /// Whether a quit first asks "Switch from the tutorial back to regular play?".
    // C: part of `done2` (end.c)
    pub fn quit_leaves_tutorial(&self) -> bool {
        self.u_uz().dnum == self.dungeon.topology.tutorial_dnum
    }

    /// Back where she came from.
    // C: part of `done2` (end.c)
    pub(crate) fn abandon_tutorial(&mut self, events: &mut Vec<GameEvent>) {
        if let Some(back) = self.progress.tutorial.came_from {
            let line = Messages::resuming_play(self.locale);
            self.schedule_goto(back, utotype::ATSTAIRS, Some(line), None);
        } else {
            say(events, Messages::resuming_play(self.locale));
        }
    }

    /// C `nhl_callback`: the script's function `name` is to run at `when`, or, with `rm`, no
    /// more. An unknown `when` does nothing.
    // C: nhlua.c nhl_callback; dat/nhcore.lua nh_callback_set, nh_callback_rm
    pub(crate) fn nhl_callback(&mut self, when: &str, name: &str, rm: bool) {
        let Some(when) = Nhcb::of(when) else {
            return;
        };
        let callbacks = &mut self.progress.tutorial.callbacks;
        callbacks.retain(|c| (c.when, c.func.as_str()) != (when, name));
        if !rm {
            let func = name.into();
            callbacks.push(Callback { when, func });
        }
    }

    /// Runs the functions registered for `when`. The game's own scripts register two, the
    /// tutorial's, which are here: C's Lua state of the whole game (`gl.luacore`) has no other.
    // decided: C has `tutorial_cmd_before`, which refuses only `save`: the engine saves in the
    // tutorial, what is put aside with the game (a frontend's page may be closed at any time)
    // C: dat/nhcore.lua nh_callback_run
    pub(crate) fn nh_callback_run(&mut self, when: Nhcb, events: &mut Vec<GameEvent>) {
        let callbacks = &self.progress.tutorial.callbacks;
        let turns = |c: &Callback| c.when == when && c.func == "tutorial_turn";
        if callbacks.iter().any(turns) {
            self.tutorial_turn(events);
        }
    }

    /// The command is over: the level change that it scheduled, then the scripts of the turn's
    /// end. The movement that the way out of the tutorial gives back pays for the command:
    /// `start` is what she had before it.
    // C: part of allmain.c moveloop_core
    pub(crate) fn after_rhack(&mut self, start: &mut (u32, u64, u32), events: &mut Vec<GameEvent>) {
        let there = self.progress.tutorial.aside.is_some();
        let spent = start.0.saturating_sub(self.scheduler.hero_energy);
        self.goto_if_scheduled(events);
        if self.vision.full_recalc {
            self.look_round(events);
        }
        if there && self.progress.tutorial.aside.is_none() {
            let now = &mut self.scheduler;
            *start = (now.hero_energy, now.turn, now.hero_speed);
            now.hero_energy = now.hero_energy.saturating_sub(spent);
        }
        self.nh_callback_run(Nhcb::EndTurn, events);
    }

    /// `tutorial_turn` and its one event: a hungry hero is given a ration and told to eat.
    // C: dat/nhlib.lua tutorial_turn
    fn tutorial_turn(&mut self, events: &mut Vec<GameEvent>) {
        if self.progress.tutorial.ration_given || self.player_nutrition >= 148 {
            return;
        }
        // typed: the words of dat/nhlib.lua's `obj.new`
        if let Wished::Object(obj) = self.readobjnam(Some("blessed food ration"), self.wizard()) {
            self.place_object_with(obj, self.hero_coord(), events);
        }
        say(events, Messages::tutorial_hungry(self.locale));
        let key = cmd_from_ecname(self.options.screen.number_pad, "eat");
        say(events, &Messages::tutorial_eat(&key, self.locale));
        self.progress.tutorial.ration_given = true;
    }

    /// C `tutorial(entering)`, which runs dat/nhlib.lua's `tutorial_enter` or
    /// `tutorial_leave`. After the way out there is none back in: its levels are gone.
    // C: nhlua.c tutorial; dat/nhlib.lua tutorial_enter, tutorial_leave
    pub(crate) fn tutorial(&mut self, entering: bool, events: &mut Vec<GameEvent>) {
        self.nhl_callback("cmd_before", "tutorial_cmd_before", !entering);
        self.nhl_callback("end_turn", "tutorial_turn", !entering);
        self.nhl_gamestate(!entering, events);
        if entering {
            say(events, Messages::tutorial_armor_off(self.locale));
        }
    }
}
