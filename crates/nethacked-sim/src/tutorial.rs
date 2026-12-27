//! The tutorial: what it puts aside, the callbacks of its script and its two questions.
//! Card T1 ports `ask_do_tutorial`, `maybe_do_tutorial` and nhlua.c's part.

use crate::events::GameEvent;
use crate::obj_classes::ObjClasses;
use crate::question::{AskForm, QuestionRow, Said, Then};
use crate::world::{say, SimulationWorld};
use nethacked_arena::{ActorRecord, ItemId};
use nethacked_data::MonsterSpeciesId;
use nethacked_i18n::Messages;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// C `NHCB_*` (hack.h): when a script's callback runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Nhcb {
    CmdBefore,
    LvlEnter,
    LvlLeave,
    EndTurn,
}

/// One callback a script registered: when, and the Lua function's name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Callback {
    pub when: Nhcb,
    pub name: String,
}

/// C `gg.gmst_*`: what `nh.gamestate` puts aside on the way in and gives back on the way out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PutAside {
    /// C `gmst_moves`.
    pub moves: u64,
    /// C `gmst_invent`: the pack, each with the bits of what was worn.
    pub pack: Vec<(ItemId, u32)>,
    pub hero: HeroAside,
    /// C `gmst_disco` and the types' given names.
    pub discoveries: ObjClasses,
    pub vitals: Vitals,
    /// C `gmst_spl_book`.
    pub spells: crate::spell::HeroSpells,
}

/// What of C `gmst_ubak` (`struct u`) the engine keeps in fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeroAside {
    pub actor: ActorRecord,
    pub hero: nethacked_types::Hero,
    pub props: crate::props::HeroProps,
    pub conducts: nethacked_types::ConductTracker,
    pub gods: crate::gods::HeroGods,
    pub luck: i32,
    pub nutrition: i32,
    pub hunger: nethacked_core::HungerState,
    pub pw: u32,
    pub max_pw: u32,
}

/// C `gmst_mvitals` (`svm.mvitals`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vitals {
    pub born: BTreeMap<MonsterSpeciesId, u8>,
    pub flags: BTreeMap<MonsterSpeciesId, u8>,
    pub died: BTreeMap<MonsterSpeciesId, u8>,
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
        let mut heads = vec![(rows.len(), Messages::tutorial_skip(loc).to_string())];
        if again {
            heads.push((rows.len(), Messages::tutorial_choose(loc).to_string()));
        }
        let prompt = Messages::tutorial_question(loc).to_string();
        self.ask(prompt, AskForm::Menu { rows, heads }, Then::Tutorial);
    }

    /// The answer of [`Self::ask_tutorial`]: asked again until she picks or leaves.
    // C: options.c ask_do_tutorial
    pub(crate) fn tutorial_answered(&mut self, said: Said) {
        match said {
            Said::Picks(picks) if picks.is_empty() => self.ask_tutorial(true),
            Said::Picks(picks) => self.enter_tutorial(picks[0].0 == 0),
            _ => self.enter_tutorial(false),
        }
    }

    /// What `maybe_do_tutorial` does with a yes: card T1.
    // C: allmain.c maybe_do_tutorial
    fn enter_tutorial(&mut self, _yes: bool) {}

    /// "Switch from the tutorial back to regular play?" at a quit; card E1's `done2` asks it.
    // C: part of `done2` (end.c)
    #[allow(dead_code)] // card E1
    pub(crate) fn ask_leave_tutorial(&mut self) {
        let prompt = Messages::leave_tutorial(self.locale).to_string();
        self.ask(prompt, AskForm::YesNo, Then::LeaveTutorial);
    }

    /// Yes sends her back where she came from; no leaves the rest of `done2` (card E1).
    // C: part of `done2` (end.c)
    pub(crate) fn leave_tutorial_answered(&mut self, yes: bool, events: &mut Vec<GameEvent>) {
        if let Some(back) = self.progress.tutorial.came_from.filter(|_| yes) {
            let line = Messages::resuming_play(self.locale);
            self.schedule_goto(back, crate::carry_over::utotype::ATSTAIRS, Some(line), None);
        } else if yes {
            say(events, Messages::resuming_play(self.locale));
        }
    }

    /// C `nhl_callback`: registers or removes a callback. Card T1.
    pub(crate) fn nhl_callback(&mut self) {
        self.entered_stub("nhl_callback");
    }

    /// C `nhl_gamestate`: puts the game aside or back. Card T1.
    pub(crate) fn nhl_gamestate(&mut self) {
        self.entered_stub("nhl_gamestate");
    }

    /// C `tutorial(entering)`: the way into and out of the branch. Card T1.
    // C: nhlua.c tutorial
    pub(crate) fn tutorial(&mut self, _entering: bool) {
        self.entered_stub("tutorial");
    }
}
