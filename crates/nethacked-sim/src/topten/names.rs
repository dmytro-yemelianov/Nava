//! Names off the record: for the statues and the corpses of players, and for a doppelganger.

use nethacked_arena::{ActorId, ActorSex, ItemId};
use nethacked_data::choice_ok::stats_of;
use nethacked_data::ruleset::role_monster;
use nethacked_data::{MonsterSpeciesId as M, RoleId};

use super::{filecode, TopTenEntry};
use crate::mkobj::species::Mndx;
use crate::mkobj::CorpstatFlags;
use crate::world::SimulationWorld;

/// C `sysopt.tt_oname_maxrank`, as sys.c:70 sets it.
const TT_ONAME_MAXRANK: u32 = 10;

/// The species of the players of a role's `filecode`; "E" is the Elf of the 3.2 scores.
// C: topten.c classmon
fn classmon(plch: &str) -> M {
    let role = RoleId::ALL
        .into_iter()
        .find(|r| filecode(stats_of(*r).name) == plch);
    match role {
        Some(role) => role_monster(role),
        None if plch == "E" => M::RANGER,
        None => M::HUMAN_MUMMY,
    }
}

/// Her sex by the entry, none when it does not tell.
fn sex_of(tt: &TopTenEntry) -> Option<ActorSex> {
    match tt.plgend.as_bytes().first() {
        Some(b'F') => Some(ActorSex::Female),
        Some(b'M') => Some(ActorSex::Male),
        _ => None,
    }
}

impl SimulationWorld {
    /// A random one of the first entries of the record, the first of all when it has not so
    /// many; none of an empty record.
    // C: topten.c get_rnd_toptenentry
    fn get_rnd_toptenentry(&mut self) -> Option<TopTenEntry> {
        let rank = self.rnd(TT_ONAME_MAXRANK) as usize;
        let scores = &self.host.scores;
        scores.get(rank - 1).or_else(|| scores.first()).cloned()
    }

    /// Makes the corpse or statue `obj` one of a player of the record; false when the record is
    /// empty.
    // C: topten.c tt_oname
    pub(crate) fn tt_oname(&mut self, obj: ItemId) -> bool {
        let Some(tt) = self.get_rnd_toptenentry() else {
            return false;
        };
        let species = self.species_index(classmon(&tt.plrole));
        self.set_corpsenm(obj, species, self.birthplace());
        match sex_of(&tt) {
            Some(ActorSex::Female) => self.arena.items[obj].enchantment = CorpstatFlags::FEMALE,
            Some(ActorSex::Male) => self.arena.items[obj].enchantment = CorpstatFlags::MALE,
            _ => {}
        }
        self.oname(obj, &tt.name);
        true
    }

    /// The species of a player for the doppelganger `mon`: of the record, by whose sex and name it
    /// goes, or of any role.
    // C: topten.c tt_doppel
    pub(crate) fn tt_doppel(&mut self, mon: ActorId) -> Option<Mndx> {
        let looks = self.rn2(13) != 0;
        let Some(tt) = looks.then(|| self.get_rnd_toptenentry()).flatten() else {
            let roles = u32::from(M::WIZARD.0 - M::ARCHEOLOGIST.0) + 1;
            let pm = self.rn1(roles, i32::from(M::ARCHEOLOGIST.0));
            return self.species_index(M(pm as u16));
        };
        if let Some(sex) = sex_of(&tt) {
            self.arena.actors[mon].sex = Some(sex);
        }
        // a name out of her sight would tell what it is
        if self.canseemon(&self.arena.actors[mon]) {
            self.christen_monst(mon, &tt.name);
        }
        self.species_index(classmon(&tt.plrole))
    }
}
