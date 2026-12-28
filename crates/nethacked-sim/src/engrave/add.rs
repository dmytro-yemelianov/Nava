//! What becomes of the engraving that is there already (engrave.c
//! `doengrave`): she is asked whether to add to it, or it goes.

use nethacked_core::Reply;
use nethacked_i18n::{EngraveLine, Messages};
use nethacked_types::BUFSZ;

use super::{script, wipes_out, Doengrave, BURN, ENGRAVE};
use crate::events::GameEvent;
use crate::question::MagicAsk;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// Whether she has the choice to add: the new writing is of the old one's
    /// kind, and she can tell it.
    // C: part of `doengrave` (engrave.c)
    pub(super) fn may_add(&self, de: &Doengrave) -> bool {
        de.oep.is_some_and(|old| {
            de.kind == old && old != super::HEADSTONE && self.tells_engraving(old)
        })
    }

    fn tells_engraving(&self, old: i32) -> bool {
        !self.blind() || matches!(old, BURN | ENGRAVE)
    }

    /// "Do you want to add to the current engraving?"
    // C: part of `doengrave` (engrave.c)
    pub(super) fn ask_to_add(&mut self, de: Doengrave, text: Option<&str>) {
        let ask = MagicAsk::AddToEngraving {
            writing: Box::new(de),
            text: text.map(str::to_string),
        };
        let prompt = Messages::add_to_engraving(self.locale).into();
        self.ask_magic(ask, prompt, Vec::new());
    }

    /// Her answer; the rest of `doengrave`.
    // C: part of `doengrave` (engrave.c)
    pub(crate) fn answer_add_to_engraving(
        &mut self,
        (de, text): (Doengrave, Option<&str>),
        reply: &Reply,
        events: &mut Vec<GameEvent>,
    ) {
        if *reply == Reply::Quit {
            return say(events, Messages::never_mind(self.locale));
        }
        let took = self.engrave_there(de, *reply == Reply::Yes, text, events);
        self.command_time(took);
    }

    /// The line she gave; Escape is an empty one.
    // C: part of `doengrave` (engrave.c), its getlin
    pub(crate) fn answer_engrave_what(
        &mut self,
        de: Doengrave,
        reply: &Reply,
        events: &mut Vec<GameEvent>,
    ) {
        let text = match reply {
            Reply::Text(text) => text,
            _ => "",
        };
        let took = self.engrave_text(de, text, events);
        self.command_time(took);
    }

    /// The rest of `doengrave` when what was there stays or goes: whether it
    /// takes the move.
    // C: engrave.c doengrave
    pub(super) fn engrave_there(
        &mut self,
        mut de: Doengrave,
        add: bool,
        text: Option<&str>,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        match self.add_or_wipe_out(&mut de, add, events) {
            Ok(eow) => {
                de.eow = eow;
                self.engrave_what(de, text, events)
            }
            Err(took) => took,
        }
    }

    /// She adds to the engraving here, or writes in its place: `Ok` of C's
    /// `eow`, or the end of the command and whether it took the move.
    // C: engrave.c doengrave
    fn add_or_wipe_out(
        &mut self,
        de: &mut Doengrave,
        add: bool,
        events: &mut Vec<GameEvent>,
    ) -> Result<bool, bool> {
        let Some(old) = de.oep else {
            return Ok(false);
        };
        let (blind, loc) = (self.blind(), self.locale);
        let surface = self.surface(de.at);
        if add && !blind {
            let there = self.engr_at(de.at);
            if there.is_some_and(|e| e.text.len() >= BUFSZ - 1) {
                say(events, EngraveLine::NoRoomToAdd.text(loc));
                return Err(true);
            }
            return Ok(false);
        }
        if wipes_out(old) {
            if blind {
                // defer deletion until after we *know* we're engraving
                return Ok(true);
            }
            let line = Messages::wipe_out_the_message(script(old), de.frosted, loc);
            say(events, &line);
            self.del_engr(de.at, events);
            de.oep = None;
            return Ok(false);
        }
        if wipes_out(de.kind) {
            let line = Messages::cannot_wipe_out(old == BURN, de.frosted, surface, loc);
            say(events, &line);
            return Err(true);
        }
        if de.kind != old || !add {
            if !blind || self.can_reach_floor(true) {
                say(events, EngraveLine::WillOverwrite.text(loc));
            }
            return Ok(true);
        }
        Ok(false)
    }
}
