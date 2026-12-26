//! What stands for a monster's name in a line: C's `mhe`, `mhim` and `mhis`,
//! and their `noit_` kin (mondata.h).

use nethacked_arena::{ActorId, ActorSex};
use nethacked_data::mondata::{humanoid, is_neuter, type_is_pname};
use nethacked_i18n::monnam::Sex;

use crate::world::SimulationWorld;

impl SimulationWorld {
    /// C `pronoun_gender(mtmp, PRONOUN_HALLU)`, with `PRONOUN_NO_IT` for
    /// `no_it`: not "it" because it is unseen. Each call is one draw of a
    /// hallucinating hero, so a line asks once for each pronoun C has.
    // C: mondata.c pronoun_gender
    pub fn pronoun_gender(&mut self, mon: ActorId, no_it: bool) -> Sex {
        if self.hallucination() {
            return match self.rn2(4) {
                0 => Sex::Male,
                1 => Sex::Female,
                2 => Sex::Neuter,
                _ => Sex::Group,
            };
        }
        let m = &self.arena.actors[mon];
        let person = |d| !is_neuter(d) && (humanoid(d) || d.is_unique || type_is_pname(d)); // G_UNIQ
        let person = self.ruleset.monster_for_actor(m).is_some_and(person);
        match m.sex {
            _ if !person || !(no_it || self.canspotmon(m)) => Sex::Neuter,
            Some(ActorSex::Female) => Sex::Female,
            _ => Sex::Male,
        }
    }

    /// The entry of `genders[]` that C's `mhe`, `mhim` and `mhis` read.
    pub(crate) fn pronoun_sex(&mut self, mon: ActorId) -> Sex {
        self.pronoun_gender(mon, false)
    }

    /// The entry of `genders[]` that C's `noit_mhe` and its kin read.
    pub(crate) fn noit_sex(&mut self, mon: ActorId) -> Sex {
        self.pronoun_gender(mon, true)
    }

    /// C `mhis(mon)`.
    pub(crate) fn mhis(&mut self, mon: ActorId) -> &'static str {
        self.pronoun_sex(mon).his(self.locale)
    }

    /// C `mhe(mon)`.
    pub(crate) fn mhe(&mut self, mon: ActorId) -> &'static str {
        self.pronoun_sex(mon).he(self.locale)
    }
}
