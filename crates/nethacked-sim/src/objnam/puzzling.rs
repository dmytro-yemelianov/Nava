//! Corpses that look alike but do not merge, for their sexes differ: a list of
//! them tells the sexes.

use nethacked_arena::ItemId;
use nethacked_types::{CORPSTAT_FEMALE, CORPSTAT_MALE};

use crate::world::SimulationWorld;

/// C `invlet_basic` (hack.h).
const INVLET_BASIC: usize = 52;

/// C `gp.puzzling_ilets`: the inventory letters, A-Z before a-z, of the
/// corpses whose sex is told.
pub(crate) type PuzzlingLetters = [bool; INVLET_BASIC];

/// The place of `invlet` in C's `puzzling_ilets`.
// C: invent.c check_for_puzzling_nonmerge
fn puzzling_idx(invlet: char) -> Option<usize> {
    match invlet {
        'A'..='Z' => Some(invlet as usize - 'A' as usize),
        'a'..='z' => Some(invlet as usize - 'a' as usize + 26),
        _ => None,
    }
}

impl SimulationWorld {
    /// What `list` says while the names tell the sexes of the corpses of
    /// `chain`, a whole `nobj` chain, that look alike: C's
    /// `doname_with_cgender` and `doname_with_price_and_cgender`.
    // C: objnam.c doname_with_cgender; objnam.c doname_with_price_and_cgender
    pub fn telling_sexes<T>(&mut self, chain: &[ItemId], list: impl FnOnce(&mut Self) -> T) -> T {
        self.move_ctx.puzzling = self.check_for_puzzling_nonmerge(chain);
        let told = list(self);
        self.move_ctx.puzzling = None;
        told
    }

    /// C `check_for_puzzling_nonmerge(objchn)`: the letters of the corpses
    /// that need their sex told, if there are any. C's empty slots hold the
    /// species 0, a giant ant, of neither sex: the corpse of one always tells.
    // C: invent.c check_for_puzzling_nonmerge
    fn check_for_puzzling_nonmerge(&self, chain: &[ItemId]) -> Option<PuzzlingLetters> {
        let mut kinds = [(0, 0); INVLET_BASIC];
        let mut any = false;
        for &obj in chain {
            let item = &self.arena.items[obj];
            let species = self.corpsenm(obj).filter(|_| item.is_corpse());
            if let (Some(mnum), Some(idx)) = (species, puzzling_idx(item.obj.invlet)) {
                let male = item.enchantment & CORPSTAT_MALE != 0;
                let sex = if male { CORPSTAT_MALE } else { CORPSTAT_FEMALE };
                (kinds[idx], any) = ((mnum, sex), true);
            }
        }
        let puzzles = |a: (usize, i8)| kinds.iter().any(|b| a.0 == b.0 && a.1 != b.1);
        any.then(|| kinds.map(puzzles))
    }

    /// Whether `doname_base` adds the sex of the corpse `obj`.
    // C: part of objnam.c doname_base
    pub(super) fn tells_sex(&self, obj: ItemId) -> bool {
        let idx = puzzling_idx(self.arena.items[obj].obj.invlet);
        let letters = self.move_ctx.puzzling.as_ref();
        letters.zip(idx).is_some_and(|(letters, i)| letters[i])
    }
}
