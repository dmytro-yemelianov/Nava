//! The rest of a monster's turn after the hero's answer (C monmove.c `dochug`).

use std::sync::Arc;

use nethacked_arena::ActorId;

use super::chug::Moved;
use super::flee::Reach;
use crate::events::GameEvent;
use crate::mon_types::MMove;
use crate::question::{MonsterStage, Resume};
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// The rest of the turn of a monster that asked the hero a question,
    /// after the asking function returned `ret`. A bribe asked in phase two
    /// (`demon_talk`, monmove.c:823): paid off, the turn ends; else phase two
    /// goes on, then phases three and four. A seduction asked in `mattacku`,
    /// which C's `M_ATTK_AGR_DONE` has ended whatever the answer: the rest of
    /// phase four. True when it died (or was paid off).
    // C: monmove.c dochug
    pub(crate) fn dochug_resume(
        &mut self,
        mon: ActorId,
        stage: &MonsterStage,
        frames: &Resume,
        ret: i64,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        if let Some(status) = frames.moving {
            // it seduced her in `m_move`
            return self.move_goes_on(mon, frames.pet, status, events);
        }
        let Some((inrange, nearby, scared)) = frames.reach else {
            return false;
        };
        let reach = Reach {
            inrange,
            nearby,
            scared,
        };
        if !matches!(stage, MonsterStage::Bribe { .. }) {
            let alive = self.arena.actors.get(mon).is_some_and(|m| m.hp > 0);
            return alive && self.after_attacks(mon, reach, events);
        }
        let rules = Arc::clone(&self.ruleset);
        let mdat = self
            .arena
            .actors
            .get(mon)
            .and_then(|m| rules.monster_for_actor(m));
        let Some(mdat) = mdat.filter(|_| ret == 0) else {
            return true; // you paid it off
        };
        let reach = match self.special_actions_rest(mon, mdat, reach, events) {
            Ok(reach) => reach,
            Err(end) => return end,
        };
        let (moved, reach) = match self.movement_phase(mon, mdat, reach, events) {
            Ok(moved) => moved,
            Err(end) => return end,
        };
        self.standard_attacks(mon, mdat, reach, moved, events)
    }

    /// The rest of the turn of a monster whose attack inside `m_move`, which came to `status`,
    /// asked: how near it is now, then phase four. True when it died.
    // C: part of monmove.c dochug
    pub(crate) fn dochug_moved(
        &mut self,
        mon: ActorId,
        status: MMove,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let rules = Arc::clone(&self.ruleset);
        let m = self.arena.actors.get(mon);
        let Some(mdat) = m.and_then(|m| rules.monster_for_actor(m)) else {
            return true;
        };
        let moved = Moved {
            status,
            panicattk: false,
        };
        // `distfleeck` reckons its reach anew
        match self.has_moved(mon, mdat, Reach::default(), moved, events) {
            Ok((moved, reach)) => self.standard_attacks(mon, mdat, reach, moved, events),
            Err(end) => end,
        }
    }
}
