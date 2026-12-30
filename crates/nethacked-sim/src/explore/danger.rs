//! What stops the command `explore`: the hostile monsters in her sight, and the lines of a
//! step that say more than any step may.

use nethacked_arena::ActorId;
use nethacked_i18n::monnam::a_monnam;
use nethacked_i18n::{Hearing, Messages};

use crate::events::GameEvent;
use crate::uhitm::Shown;
use crate::world::{say, SimulationWorld};

/// A monster no faster than this comes at nobody: she walks round it.
const SLOW: u32 = 3;
/// So near a hostile monster she does not walk on by herself; a fast one's reach is longer.
const NEAR: usize = 3;
const NEAR_FAST: usize = 5;
/// How often in a row a pet may keep her from a step.
const PATIENCE: usize = 5;

impl SimulationWorld {
    /// The hostile monsters that she sees as what they are.
    pub(super) fn hostiles_seen(&self) -> Vec<ActorId> {
        let hostile = self.arena.actors.iter().filter(|&(id, m)| {
            id != self.player_id
                && !m.is_dead
                && !m.is_peaceful
                && !m.is_tame
                && self.canseemon(m)
                && matches!(self.glyph_at(m.coord), Shown::Monster(None))
        });
        hostile.map(|(id, _)| id).collect()
    }

    /// Whether `mon` hardly moves, or not at all.
    pub(super) fn stands_still(&self, mon: ActorId) -> bool {
        self.mdat(mon).is_none_or(|d| d.speed <= SLOW)
    }

    fn is_near(&self, mon: ActorId) -> bool {
        let reach = match self.mdat(mon).is_some_and(|d| d.speed > 12) {
            true => NEAR_FAST,
            false => NEAR,
        };
        let (me, at) = (self.hero_coord(), self.arena.actors[mon].coord);
        !self.stands_still(mon) && me.x.abs_diff(at.x).max(me.y.abs_diff(at.y)) <= reach
    }

    /// Names, with their places, the hostile monsters that are near her and those she has not
    /// been told of; whether there are any. The others she has seen, and explores on.
    pub(super) fn tells_of_danger(&mut self, events: &mut Vec<GameEvent>) -> bool {
        let seen = self.hostiles_seen();
        let told = self.move_ctx.explore.as_ref().map(|e| e.foes.clone());
        let fresh = |m: &ActorId| told.as_ref().is_some_and(|told| !told.contains(m));
        let tell: Vec<_> = (seen.iter().copied())
            .filter(|m| fresh(m) || self.is_near(*m))
            .collect();
        if let Some(at_work) = self.move_ctx.explore.as_mut() {
            at_work.foes.extend(&tell);
        }
        if tell.is_empty() {
            return false;
        }
        let line = Messages::explore_sees(&self.named_with_places(&tell), self.locale);
        say(events, &line);
        true
    }

    fn named_with_places(&self, mons: &[ActorId]) -> String {
        let one = |&m: &ActorId| {
            let who = a_monnam(&self.monster_view(m), self.locale);
            format!(
                "{who} ({})",
                self.place_from_her(self.arena.actors[m].coord)
            )
        };
        mons.iter().map(one).collect::<Vec<_>>().join(", ")
    }

    /// The hostile monsters in sight, with their places, for a host that tells why a journey
    /// ended short; `None` without any.
    pub fn hostiles_in_sight(&self) -> Option<String> {
        let seen = self.hostiles_seen();
        (!seen.is_empty()).then(|| self.named_with_places(&seen))
    }

    /// Whether a hostile monster that she sees is right beside her.
    pub fn hostile_beside(&self) -> bool {
        let me = self.hero_coord();
        let by = |m: &ActorId| {
            let at = self.arena.actors[*m].coord;
            me.x.abs_diff(at.x).max(me.y.abs_diff(at.y)) <= 1
        };
        self.hostiles_seen().iter().any(by)
    }

    /// Whether the line of a step says no more than a sound from afar.
    pub(super) fn is_only_heard(&self, event: &GameEvent) -> bool {
        let GameEvent::LogMessage { text } = event else {
            return false;
        };
        let opens = |how| text.starts_with(Messages::you_hear(how, self.locale));
        opens(Hearing::Plainly) || opens(Hearing::Barely)
    }

    /// The line just said is of a step like any other.
    pub(crate) fn explore_minds_no_line(&mut self) {
        if let Some(at_work) = self.move_ctx.explore.as_mut() {
            at_work.passing += 1;
        }
    }

    /// Her pet did not give way, and has said so in `lines` lines: she tries again.
    pub(crate) fn explore_waits_for_pet(&mut self, lines: usize) {
        let here = self.hero_coord();
        if let Some(at_work) = self.move_ctx.explore.as_mut() {
            at_work.waits += 1;
            if at_work.waits <= PATIENCE {
                at_work.step_to = here;
                at_work.passing += lines;
            }
        }
    }
}
