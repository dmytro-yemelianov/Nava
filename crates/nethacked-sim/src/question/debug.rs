//! What C asks the hero of the debug mode in the middle of a command, and what goes on
//! with her answer; and cmd.c `enter_explore_mode`.

use nethacked_arena::ItemRecord;
use nethacked_core::energy::NORMAL_SPEED;
use nethacked_i18n::{DebugLine, Messages};
use nethacked_types::Coord;
use serde::{Deserialize, Serialize};

use super::{AskForm, PositionPurpose, Said, Then};
use crate::events::GameEvent;
use crate::options::{PlayMode, PARANOID_QUIT};
use crate::world::{say, SimulationWorld};

/// The question, with what the function that asks still needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DebugAsk {
    /// fountain.c `dryup`.
    DryUp { at: Coord },
    /// sit.c `throne_sit_effect`: the effect drawn, unless she names another.
    ThroneEffect { effect: u32 },
    /// sit.c `throne_sit_effect`: the throne at `at` goes.
    ThroneVanish { at: Coord },
    /// pray.c `dopray`.
    ForceGods,
    /// pray.c `bestow_artifact` for an offering of `value`.
    Gift { value: i32 },
    /// steed.c `doride`: on the monster at `at`.
    ForceMount { at: Coord },
    /// steed.c `mount_steed`.
    HealLegs { at: Coord },
    /// teleport.c `scrolltele`.
    Override {
        scroll: Option<Box<ItemRecord>>,
        purpose: PositionPurpose,
    },
}

impl SimulationWorld {
    /// C `y_n(query)`, which only the debug mode's hero is asked.
    pub(crate) fn debug_asks(&mut self, line: DebugLine, ask: DebugAsk) {
        let form = match ask {
            DebugAsk::ThroneEffect { .. } => AskForm::Line,
            _ => AskForm::YesNo,
        };
        let prompt = line.text(self.locale).to_string();
        self.ask(prompt, form, Then::Debug(ask));
    }

    /// The function that asked goes on.
    pub(super) fn debug_answered(
        &mut self,
        ask: DebugAsk,
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let yes = said == Said::Yes;
        match ask {
            DebugAsk::DryUp { at } if yes => self.fountain_dries_up(at, true, events),
            DebugAsk::ThroneVanish { at } if yes => self.throne_vanishes(at, events),
            DebugAsk::DryUp { .. } | DebugAsk::ThroneVanish { .. } => {}
            DebugAsk::ThroneEffect { effect } => {
                if self.throne_effect_named(effect, said, events) {
                    self.scheduler.hero_act(NORMAL_SPEED);
                }
            }
            DebugAsk::ForceGods => {
                if yes {
                    self.gods_are_pleased();
                }
                self.prayer_begins(events);
            }
            DebugAsk::Gift { value } => self.gift_answered(value, yes, events),
            DebugAsk::ForceMount { at } => self.rides(at, yes, events),
            DebugAsk::HealLegs { at } => {
                if yes {
                    self.heal_legs(0, events);
                    self.rides(at, true, events);
                }
            }
            DebugAsk::Override { scroll, purpose } => {
                let asked = yes && self.scrolltele_goes_on(scroll.as_deref(), purpose, events);
                if !asked {
                    self.after_the_place(purpose, events);
                }
            }
        }
    }

    /// C `enter_explore_mode()`. The engine has no list of who may explore (C
    /// `authorize_explore_mode`, sys.c): everyone may.
    // C: cmd.c enter_explore_mode
    pub(crate) fn enter_explore_mode(&mut self, events: &mut Vec<GameEvent>) {
        if self.discover() {
            say(events, DebugLine::AlreadyExploring.text(self.locale));
            return;
        }
        let beware = DebugLine::ExploreBeware(self.wizard());
        say(events, beware.text(self.locale));
        let prompt = DebugLine::EnterExplore.text(self.locale);
        self.paranoid_query(self.paranoid(PARANOID_QUIT), prompt, Then::Explore);
    }

    // C: cmd.c enter_explore_mode
    pub(super) fn explore_mode_answered(&mut self, yes: bool, events: &mut Vec<GameEvent>) {
        let line = match yes {
            true => DebugLine::NowExploring,
            false => DebugLine::Continuing(self.wizard()),
        };
        if yes {
            self.play_mode = PlayMode::Explore;
        }
        say(events, line.text(self.locale));
        events.append(&mut self.move_ctx.told.start); // where a restored game asked first
    }

    /// C's effect of the throne: the number she typed, or the one drawn.
    // C: part of sit.c throne_sit_effect
    fn throne_effect_named(&mut self, drawn: u32, said: Said, events: &mut Vec<GameEvent>) -> bool {
        let Said::Line(line) = said else {
            say(events, Messages::never_mind(self.locale));
            return true; // caller will still cause a move to elapse
        };
        // C atoi: the digits in front
        let digits: String = (line.trim_start().chars())
            .take_while(char::is_ascii_digit)
            .collect();
        let which = digits.parse().unwrap_or(0);
        let effect = match (1..=13).contains(&which) {
            true => which,
            false => drawn,
        };
        self.throne_acts(effect, events)
    }
}
