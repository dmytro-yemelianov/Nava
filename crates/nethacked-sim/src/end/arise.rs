//! C `u.ugrave_arise`: what the dead hero rises as, or how her body is left.

use nethacked_arena::ActorRecord;
use nethacked_data::{MonsterSpeciesId as M, RaceId};
use serde::{Deserialize, Serialize};

use super::EndHow;
use crate::monmove::aggress::makes_zombies;
use crate::mvitals::G_GENOD;
use crate::world::SimulationWorld;

/// C `u.ugrave_arise`: a monster's number, or `NON_PM` -1 a corpse, `LEAVESTATUE` -2, -3 nothing,
/// -4 no grave either.
// C: end.c really_done
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GraveArise(pub i16);

impl GraveArise {
    pub const NON_PM: Self = Self(-1);
    pub const LEAVESTATUE: Self = Self(-2);
    /// `NON_PM - 2`: no corpse is left.
    pub const NO_CORPSE: Self = Self(-3);
    /// `NON_PM - 3`: no corpse, no grave.
    pub const NO_GRAVE: Self = Self(-4);

    /// She rises as `species`.
    pub fn rises(species: M) -> Self {
        Self(species.0 as i16)
    }

    /// C `ismnum(u.ugrave_arise)`: the monster she rises as.
    pub fn species(self) -> Option<M> {
        u16::try_from(self.0).ok().map(M)
    }
}

impl Default for GraveArise {
    fn default() -> Self {
        Self::NON_PM
    }
}

/// C `urace.mnum`: the monster of the race.
// C: role.c races
pub(crate) fn race_mnum(race: RaceId) -> M {
    match race {
        RaceId::Human => M::HUMAN,
        RaceId::Elf => M::ELF,
        RaceId::Dwarf => M::DWARF,
        RaceId::Gnome => M::GNOME,
        RaceId::Orc => M::ORC,
    }
}

/// C `urace.mummynum` and `urace.zombienum`.
// C: role.c races
fn race_undead(race: RaceId) -> (M, M) {
    match race {
        RaceId::Human => (M::HUMAN_MUMMY, M::HUMAN_ZOMBIE),
        RaceId::Elf => (M::ELF_MUMMY, M::ELF_ZOMBIE),
        RaceId::Dwarf => (M::DWARF_MUMMY, M::DWARF_ZOMBIE),
        RaceId::Gnome => (M::GNOME_MUMMY, M::GNOME_ZOMBIE),
        RaceId::Orc => (M::ORC_MUMMY, M::ORC_ZOMBIE),
    }
}

impl SimulationWorld {
    /// The undead that killed her makes her one of its kind, unless that kind is genocided.
    // C: part of end.c done_in_by
    pub(super) fn killer_raises(&mut self, mon: &ActorRecord) {
        let Some(def) = self.ruleset.monster_for_actor(mon) else {
            return;
        };
        let (mummy, zombie) = race_undead(self.hero_race);
        let rises = match def.glyph {
            'W' => Some(M::WRAITH),
            'M' => Some(mummy),
            _ if !mon.is_cancelled && makes_zombies(def) => Some(zombie),
            'V' if self.hero_race == RaceId::Human => Some(M::VAMPIRE),
            _ if def.id == Some(M::GHOUL) => Some(M::GHOUL),
            _ => None,
        };
        if let Some(species) = rises {
            self.ending.ugrave_arise = GraveArise::rises(species);
        }
        // a high-end vampire may kill when ordinary vampires are genocided
        let now = self.ending.ugrave_arise.species();
        if now.is_some_and(|m| self.mvflags(m) & G_GENOD != 0) {
            self.ending.ugrave_arise = GraveArise::NON_PM;
        }
    }

    /// `u.ugrave_arise` by the way of death, bones or not.
    // C: part of end.c really_done
    pub(super) fn end_ugrave_arise(&mut self, how: EndHow) {
        self.ending.ugrave_arise = match how {
            EndHow::Panicked => GraveArise::NO_GRAVE,
            // the corpse burns up too
            EndHow::Burning | EndHow::Dissolved => GraveArise::NO_CORPSE,
            EndHow::Stoning => GraveArise::LEAVESTATUE,
            // slimes may be genocided after the hero is infected
            EndHow::TurnedSlime if self.mvflags(M::GREEN_SLIME) & G_GENOD == 0 => {
                GraveArise::rises(M::GREEN_SLIME)
            }
            _ => return,
        };
    }
}
