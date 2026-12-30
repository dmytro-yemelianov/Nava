//! The starting kit a rule pack gives a role in place of C's fixed items.

use nethacked_data::{KitItem, ObjIdx, RoleId, StartingItem};
use nethacked_types::ItemClass;

use super::NoCreate;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// The role's `starting_items`, if a pack changed them.
    pub(super) fn pack_kit(&self, role: RoleId) -> Option<Vec<StartingItem>> {
        let def = self.ruleset.roles.iter().find(|r| r.id == role)?;
        let own = def.starting_items != nethacked_data::ruleset::vanilla_starting_items(role);
        own.then(|| def.starting_items.clone())
    }

    /// Gives the hero the pack's `items` in place of the entries of C's `kit`
    /// that name their type; the entries made at random stay. An item that C's
    /// kit has too comes in C's number and blessing, another one alone and
    /// uncursed. Without a `spe` it has the enchantment it was made with.
    pub(super) fn ini_inv_of_pack(
        &mut self,
        items: &[StartingItem],
        kit: &[KitItem],
        nc: &mut NoCreate,
    ) {
        for item in items {
            let Some(def) = self.ruleset.item(&item.item).cloned() else {
                continue; // the pack's check refuses such a name
            };
            let same = |k: &&KitItem| k.trotyp.is_some() && k.trotyp == def.id;
            let mut entry = kit.iter().find(same).copied().unwrap_or(KitItem {
                trotyp: def.id,
                trspe: KitItem::UNDEF_SPE,
                trclass: def.class,
                trquan_min: 1,
                trquan_max: 1,
                trbless: 0,
            });
            entry.trspe = item.spe.unwrap_or(KitItem::UNDEF_SPE);
            match (def.id, self.obj_index_of(&def)) {
                (None, Some(own)) => self.ini_inv_own_type(&entry, own),
                _ => self.ini_inv_with(&[entry], nc),
            }
        }
        let random: Vec<KitItem> = kit.iter().filter(|k| k.trotyp.is_none()).copied().collect();
        self.ini_inv_with(&random, nc);
    }

    /// One object of a type that only the pack has.
    fn ini_inv_own_type(&mut self, entry: &KitItem, otyp: ObjIdx) {
        let born = self.progress.history.roleplay;
        if born.pauper || (born.nudist && entry.trclass == ItemClass::Armor) {
            return;
        }
        let place = self.birthplace();
        let id = self.mksobj_at_index(otyp, false, place);
        self.ini_inv_adjust_obj(entry, id);
        self.kit_addinv(id);
    }
}
