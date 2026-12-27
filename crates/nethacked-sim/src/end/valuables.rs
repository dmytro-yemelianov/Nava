//! The valuables an escape or an ascension counts: C `end.c get_valuables` and
//! `sort_valuables`.

use std::collections::BTreeMap;

use nethacked_arena::ItemId;
use nethacked_data::ItemKindId as K;
use nethacked_types::ItemClass;
use serde::{Deserialize, Serialize};

use crate::world::SimulationWorld;

/// One kind of valuable she carried out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndValuable {
    /// The kind first seen in its slot (every glass gem shares one).
    pub typ: K,
    pub count: i64,
    /// The count times the kind's cost, the points it gives.
    pub worth: i64,
    /// C `currency(2L)`, empty for glass, whose worth is not told.
    #[serde(default)]
    pub unit: String,
}

/// C `gv.valuables`: the gems (every glass in one slot after the real
/// gems), then the amulets, each by slot in `objects[]` order.
#[derive(Default)]
struct Valuables {
    gems: BTreeMap<K, (K, i64)>,
    amulets: BTreeMap<K, (K, i64)>,
}

/// C `LAST_REAL_GEM + 1`: the one slot of every glass gem.
const GLASS_SLOT: K = K(K::JADE.0 + 1);

impl SimulationWorld {
    // C: end.c get_valuables
    fn get_valuables(&self, list: &[ItemId], out: &mut Valuables) {
        for &id in list {
            let Some(obj) = self.arena.items.get(id) else {
                continue;
            };
            let contents = self.arena.items_in_container(id);
            if !contents.is_empty() {
                self.get_valuables(&contents, out);
                continue;
            }
            if obj.artifact_id.is_some() {
                continue;
            }
            let Some(typ) = self.otyp_of(obj) else {
                continue;
            };
            let (slots, slot) = match obj.class {
                ItemClass::Amulet if (K::AMULET_OF_ESP..=K::AMULET_OF_YENDOR).contains(&typ) => {
                    (&mut out.amulets, typ)
                }
                ItemClass::Gem
                    if (K::DILITHIUM_CRYSTAL..=K::WORTHLESS_VIOLET_GLASS).contains(&typ) =>
                {
                    (&mut out.gems, typ.min(GLASS_SLOT))
                }
                _ => continue,
            };
            let quan = i64::from(obj.quantity);
            slots
                .entry(slot)
                .and_modify(|v| v.1 = v.1.saturating_add(quan))
                .or_insert((typ, quan));
        }
    }

    /// Her valuables, each list most first, ties in slot order.
    // C: end.c sort_valuables
    pub(super) fn sorted_valuables(&self) -> Vec<EndValuable> {
        let mut found = Valuables::default();
        self.get_valuables(&self.invent(), &mut found);
        let mut out = Vec::new();
        for list in [found.gems, found.amulets] {
            let mut v: Vec<(K, i64)> = list.into_values().collect();
            v.sort_by_key(|x| std::cmp::Reverse(x.1));
            out.extend(v.into_iter().map(|(typ, count)| {
                let cost = self
                    .ruleset
                    .item_by_id(typ)
                    .map_or(0, |d| i64::from(d.cost));
                let worth = count.saturating_mul(cost);
                EndValuable {
                    typ,
                    count,
                    worth,
                    unit: String::new(),
                }
            }));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use nethacked_arena::ItemLocation;
    use nethacked_data::ItemKindId as K;

    use crate::end::{EndHow, Killer};
    use crate::world::SimulationWorld;

    // C: end.c really_done and artifact_score: 5/2 of an artifact's price,
    // also in a bag, for one who got out
    #[test]
    fn an_artifact_carried_out_is_worth_points() {
        let points = |how| {
            let mut w = SimulationWorld::new_with_seed(1);
            for id in w.invent() {
                w.arena.items.remove(id);
            }
            // no pet comes along to count its hit points
            let hero = w.player_id;
            w.arena.actors.retain(|id, _| id == hero);
            let place = ItemLocation::CarriedBy(w.player_id);
            let mut bell = nethacked_data::create_item_record(
                K::BELL_OF_OPENING,
                place,
                nethacked_types::Buc::Uncursed,
            );
            bell.obj.dknown = true;
            w.arena.spawn_item(bell);
            w.end_game(how, Killer::by("starvation"));
            w.game_end().map_or(0, |e| e.score)
        };
        let died = points(EndHow::Died);
        assert_eq!(points(EndHow::Escaped), points(EndHow::Quit) + 12500);
        assert!(died < 12500);
    }
}
