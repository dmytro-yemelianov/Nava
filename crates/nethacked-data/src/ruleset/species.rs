//! Which definition a record's or a role's species is.

use nethacked_arena::{ActorRecord, ActorSpecies};

use super::{role_monster, MonsterDef, MonsterSpeciesId, RoleId, Ruleset, SpeciesKey};

impl Ruleset {
    /// Resolve persisted identity first. An explicit missing identity never
    /// falls back to a mutable display name. Old saves retain decorated lookup.
    pub fn monster_for_actor(&self, actor: &ActorRecord) -> Option<&MonsterDef> {
        match actor.species {
            Some(species) => self.species_def(species),
            None => self.monster(&actor.name),
        }
    }

    /// The definition of a record's species.
    pub fn species_def(&self, species: ActorSpecies) -> Option<&MonsterDef> {
        match species {
            ActorSpecies::Vanilla(id) => self.monster_by_id(id),
            ActorSpecies::Custom(slot) => self.own_species(slot),
        }
    }

    /// A pack's own species at `slot` of the monsters.
    pub fn own_species(&self, slot: u16) -> Option<&MonsterDef> {
        let def = self.monsters.get(usize::from(slot));
        def.filter(|def| def.id.is_none())
    }

    /// Resolve the text key that rules hold, without a display-name fallback.
    pub fn monster_for_species(&self, key: &SpeciesKey) -> Option<&MonsterDef> {
        match key {
            SpeciesKey::Vanilla(key) => self.monster_by_id(MonsterSpeciesId::from_c_name(key)?),
            SpeciesKey::Custom(key) => self
                .index
                .monsters_by_name
                .get(key)
                .and_then(|&i| self.monsters.get(i))
                .filter(|def| def.id.is_none()),
        }
    }

    /// Legacy absent role.mnum metadata uses only the canonical source role ID.
    pub fn original_monster_for_role(&self, id: RoleId) -> Option<&MonsterDef> {
        match &self.role(id)?.original_monster {
            Some(species) => self.monster_for_species(species),
            None => self.monster_by_id(role_monster(id)),
        }
    }
}
