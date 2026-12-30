//! What the hero finds where she arrives (C pickup.c `pickup(1)`, `check_here`; engrave.c
//! `read_engr_at`): what lies there is picked up with the option `autopickup`, else looked at.

use nethacked_core::engraving::EngravingMedium;
use nethacked_data::mondata::notake;
use nethacked_i18n::Messages;
use nethacked_types::{Coord, Tile};

use super::AfterPickup;
use crate::engrave::place::engr_can_be_felt;
use crate::events::GameEvent;
use crate::invent::here::LookHere;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// C `pickup(1)`: the hero who arrives picks up what the options let her, or only looks at
    /// what lies here. Then comes `after`, once the questions of the pickup are answered.
    // C: pickup.c pickup
    pub(crate) fn autopickup(&mut self, after: AfterPickup, events: &mut Vec<GameEvent>) {
        self.move_ctx.told.window.clear();
        if self.hero_helpless() && self.unconscious() {
            self.move_ctx.told.prev_decor = Tile::Stone.typ();
            return self.after_pickup(after, events);
        }
        self.pickup_encumbrance = 0; // used by pickup_object()
        let gold = self.gold_of_journey();
        if !gold.is_empty() {
            return self.auto_pickup(gold, after, events);
        }
        if !self.plight.uswallow {
            if self.arrives_and_looks(events) {
                return self.after_pickup(after, events);
            }
            // if there's anything here, stop running
            if !matches!(self.move_ctx.run, 0 | 8) {
                self.nomul();
            }
        }
        let picks = self.autopick(&self.pickup_pile());
        if !picks.is_empty() {
            self.reset_justpicked();
        }
        self.auto_pickup(picks, after, events);
    }

    /// The `pickup(1)` at the hero's first square, and the `encumber_msg` after it. Its lines
    /// wait for those of the moon.
    // C: allmain.c moveloop_preamble
    pub(crate) fn first_pickup(&mut self) {
        let mut events = Vec::new();
        self.autopickup(AfterPickup::Nothing, &mut events);
        self.encumber_msg(&mut events);
        self.move_ctx.told.start = events;
    }

    /// C `pickup(1)` of a hero who picks nothing up here: she is told of the ground, the
    /// engraving or the pile. Whether that is all.
    // C: part of pickup.c pickup
    fn arrives_and_looks(&mut self, events: &mut Vec<GameEvent>) -> bool {
        let here = self.hero_coord();
        // no auto-pick if no-pick move, nothing there, or in a pool
        if self.move_ctx.nopick || self.arena.items_at_floor(here).is_empty() || self.sunk_at(here)
        {
            if self.mentions_decor() {
                self.describe_decor(events);
            }
            self.read_engr_at(here, events);
            return true;
        }
        // in the middle of some other action, or of one that she did not choose
        let busy = self.moveloop.multi > 0 || self.hero_helpless();
        let only_looks = (busy && self.move_ctx.run == 0) || !self.options.autopickup;
        // no pickup if levitating & not on air or water level
        if !self.can_reach_floor_here() {
            self.describe_decor(events); // even when !flags.mention_decor
            if only_looks || self.uteetering_at_seen_pit(here) || self.uescaped_shaft(here) {
                self.read_engr_at(here, events);
            }
            return true;
        }
        let unable = self.youmonst_data().is_some_and(notake);
        if only_looks || unable {
            self.check_here(false, events);
        }
        if unable {
            say(events, Messages::incapable_of_picking_up(self.locale));
        }
        only_looks || unable
    }

    /// Whether what lies at `at` is under lava, or under water that she is not in.
    // C: part of pickup.c pickup
    pub(crate) fn sunk_at(&self, at: Coord) -> bool {
        let tile = self.level.get_tile(at);
        tile.is_lava() || (tile.is_pool() && !self.plight.uinwater)
    }

    /// C `pickup(-count)` of a form that cannot pick up (`notake`): she only
    /// looks at what lies here. Whether she did.
    // C: pickup.c pickup
    pub(super) fn only_looks(&mut self, events: &mut Vec<GameEvent>) -> bool {
        let looks = self.youmonst_data().is_some_and(notake);
        if looks {
            self.pickup_encumbrance = 0;
            self.check_here(false, events);
        }
        looks
    }

    /// C `check_here(picked_some)`: a look at the ground, if the option `mention_decor` asks
    /// for it, and at the objects here, or at the engraving when there are none. The window of
    /// a pile is kept for the interface.
    // C: pickup.c check_here
    pub(crate) fn check_here(&mut self, picked_some: bool, events: &mut Vec<GameEvent>) {
        let skip_dfeature = self.mentions_decor() && self.describe_decor(events);
        let here = self.hero_coord();
        // count the objects here
        let pile = self.arena.items_at_floor(here).into_iter();
        let ct = pile.filter(|o| self.worn.uchain != Some(*o)).count();
        // If there are objects here, take a look.
        if ct == 0 {
            return self.read_engr_at(here, events);
        }
        if self.move_ctx.run != 0 {
            self.nomul();
        }
        let flags = LookHere {
            picked_some,
            skip_dfeature,
        };
        self.move_ctx.told.window = self.look_here(ct, flags, events);
    }

    /// C `read_engr_at(x, y)`: what is written at `c`. Blind, the hero feels
    /// only what is engraved or burned, and only on a floor in reach.
    // C: engrave.c read_engr_at
    pub fn read_engr_at(&mut self, c: Coord, events: &mut Vec<GameEvent>) {
        let eloc = self.surface(c);
        let Some(e) = self.engr_at(c).filter(|e| !e.text.is_empty()).cloned() else {
            return;
        };
        let felt = engr_can_be_felt(&e);
        let kind = match e.medium {
            EngravingMedium::Dust => "dust",
            EngravingMedium::Carved => "engrave",
            EngravingMedium::Burned => "burn",
            EngravingMedium::Marked => "mark",
            EngravingMedium::Blood => "blood",
            EngravingMedium::Headstone => "engrave",
        };
        let blind = self.blind();
        if blind && !(felt && self.can_reach_floor(true)) {
            return;
        }
        let ice = matches!(self.level.get_tile(c), Tile::Ice { .. });
        let loc = self.locale;
        say(events, &Messages::engraving_here(kind, eloc, ice, loc));
        say(
            events,
            &match blind {
                true => Messages::you_feel_the_words(&e.text, e.endpunct(), loc),
                false => Messages::you_read(&e.text, e.endpunct(), loc),
            },
        );
        if let Some(ep) = self.level.engravings.get_mut(&c) {
            ep.remembered_text = ep.text.clone();
            (ep.eread, ep.erevealed) = (true, true);
        }
    }
}
