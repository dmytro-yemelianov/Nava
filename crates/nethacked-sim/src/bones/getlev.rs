//! A bones level becomes a level of this game: C restore.c `getlev` with `ghostly` set, and
//! what it calls. Each monster and object gets a number of this game, and whatever names it
//! by the old one is told the new; ages, times and ways are this game's.

use std::collections::{HashMap, HashSet};

use nethacked_arena::{ActorId, DLevel, ItemId};
use nethacked_data::mondata::{hides_under, is_unicorn};
use nethacked_data::ItemKindId as K;
use nethacked_dungeon::region::{REG_HERO_INSIDE, REG_NOT_HEROS};
use nethacked_types::TrapType;

use super::{shift_ways, BonesBody};
use crate::dungeon::BranchType;
use crate::events::GameEvent;
use crate::fruit::Fruits;
use crate::object_timers::{ObjectTimer, ObjectTimerTarget};
use crate::world::SimulationWorld;

/// C's id mapping (restore.c `add_id_mapping`): the new number by the old one, of monsters
/// and objects alike.
pub(crate) type IdMap = HashMap<u32, u32>;

/// What the chains of a bones level are read with.
struct Reading {
    ids: IdMap,
    /// C `go.oldfruit`.
    fruits: Fruits,
    /// The turns between that game and this one; less than 0 when this one is younger.
    elapsed: i64,
}

impl SimulationWorld {
    /// C `getlev(nhfp, 0, 0)` of a bones file: its monsters, each with whether this game has
    /// no room for it (C's `DEFUNCT_MONSTER`), so that `getbones` takes it away.
    // C: restore.c getlev
    pub(super) fn getlev_ghostly(
        &mut self,
        body: BonesBody,
        events: &mut Vec<GameEvent>,
    ) -> Vec<(ActorId, bool)> {
        let stored = body.level;
        let now = self.scheduler.turn as i64;
        let mut read = Reading {
            ids: IdMap::new(),
            fruits: body.fruits,
            elapsed: now - stored.tmstamp as i64,
        };
        let uz = self.u_uz();
        self.level = stored.level;
        shift_ways(&mut self.level, uz.dnum, uz.dlevel);
        let stasis = &mut self.level.flags.stasis_until;
        *stasis = stasis.saturating_add(now); // rest_adjust_levelflags
        let level = &mut self.level;
        for room in level.rooms.iter_mut().chain(&mut level.subrooms) {
            room.resident = None; // rest_room
        }
        // they are read after the monsters have settled
        let regions = std::mem::take(&mut level.regions);
        let had = self.arena.artiexist.clone();
        let (actor_map, item_map) = self.level_is_back(stored.monsters, stored.items);
        self.arena.artiexist = had; // `resetobjs` tells which of them exist
        for old in &mut self.level.billobjs {
            *old = item_map.get(old).copied().unwrap_or(*old);
        }
        let theirs: HashSet<ActorId> = actor_map.into_values().collect();
        let fmon = self.fmon().into_iter().filter(|m| theirs.contains(m));
        let fmon: Vec<ActorId> = fmon.collect();
        let defunct = self.restmonchn(&fmon, &mut read);
        self.worms = body.worms;
        let ids = |chain: Vec<(ItemId, _)>| chain.into_iter().map(|(id, _)| id).collect();
        let chains: [Vec<ItemId>; 3] = [
            ids(self.fobj()),
            ids(self.buriedobjlist()),
            self.level.billobjs.clone(),
        ];
        for chain in &chains {
            self.restobjchn(chain, false, &mut read);
        }
        self.rest_engravings(now);
        self.monsters_settle(&fmon);
        for dam in &mut self.level.damagelist {
            dam.when += read.elapsed;
        }
        self.level.damagelist.reverse(); // restdamage puts each before the last
        self.level.regions = regions;
        self.rest_regions(0, Some(&read.ids));
        self.ways_fit_dungeon(uz, events);
        self.timers_are_back(body.timers, &item_map, read.elapsed);
        self.reset_oattached_mids(&read.ids);
        let gone = |m: ActorId| (m, defunct.contains(&m));
        fmon.into_iter().map(gone).collect()
    }

    /// C `restmonchn` of a bones level: a number and a birth in this game for each monster,
    /// then its pack.
    // C: restore.c restmonchn, restmon
    fn restmonchn(&mut self, fmon: &[ActorId], read: &mut Reading) -> HashSet<ActorId> {
        let mut defunct = HashSet::new();
        for &mon in fmon {
            let nid = self.next_ident();
            let m = &mut self.arena.actors[mon].mon;
            read.ids.insert(m.m_id, nid);
            m.m_id = nid;
            if let Some(dog) = &mut m.edog {
                // the bones held a relative time
                dog.droptime += read.elapsed;
                dog.hungrytime += read.elapsed;
                dog.apport = dog.apport.max(1); // to prevent rn2(0)
            }
            let cham = m.cham.as_ref();
            let cham = cham.and_then(|c| self.ruleset.monster_for_species(c)?.id);
            let mndx = cham.and_then(|c| self.species_index(c));
            let mndx = mndx.or_else(|| self.monsndx(mon));
            if mndx.is_some_and(|m| !self.propagate(m, true, true)) {
                defunct.insert(mon);
            }
            self.restobjchn(&self.minvent(mon), false, read);
            self.restore_wielded_by_monsters(std::iter::once(mon), true);
        }
        defunct
    }

    /// C `restobjchn(nhfp, frozen)` of a bones level: a number in this game for each object,
    /// then for its contents, and its age by this game's clock.
    // C: restore.c restobjchn
    fn restobjchn(&mut self, chain: &[ItemId], frozen: bool, read: &mut Reading) {
        for &otmp in chain {
            let nid = self.next_ident();
            let otyp = self.otyp(otmp);
            read.ids.insert(self.arena.items[otmp].obj.o_id, nid);
            self.arena.items[otmp].obj.o_id = nid;
            if otyp == Some(K::SLIME_MOLD) {
                self.ghostfruit(otmp, &read.fruits);
            }
            let obj = &mut self.arena.items[otmp].obj;
            // the new hero has come as if right after the old one's death
            if !frozen && !age_is_relative(otyp) {
                obj.age += read.elapsed;
            }
            obj.bypass = false;
            let contents = self.arena.items_in_container(otmp);
            self.restobjchn(&contents, otyp == Some(K::ICE_BOX), read);
        }
    }

    /// C `ghostfruit(otmp)`: the fruit of the old game's list is one of this game's.
    // C: restore.c ghostfruit
    fn ghostfruit(&mut self, otmp: ItemId, oldfruit: &Fruits) {
        let spe = self.arena.items[otmp].enchantment;
        // C: impossible("no old fruit?")
        if let Some(oldf) = oldfruit.list.iter().find(|f| f.fid == spe) {
            self.arena.items[otmp].enchantment = self.fruitadd(&oldf.name);
        }
    }

    /// C `rest_engravings`: finished, and without the blanks before the text.
    // C: engrave.c rest_engravings
    fn rest_engravings(&mut self, now: i64) {
        for ep in self.level.engravings.values_mut() {
            for text in [&mut ep.text, &mut ep.remembered_text] {
                *text = text.trim_start_matches(' ').to_string();
            }
            ep.engr_time = now;
        }
    }

    /// The monsters take their places; what they think of this hero is theirs to find out
    /// anew. No time has passed for them.
    // C: part of `getlev` (restore.c)
    fn monsters_settle(&mut self, fmon: &[ActorId]) {
        // the hero is not there: nothing is seen
        let quiet = &mut Vec::new();
        for &mon in fmon {
            self.set_residency(mon, false);
            let Some(def) = self.mdat(mon).cloned() else {
                continue;
            };
            let m = &self.arena.actors[mon].mon;
            if m.mundetected && hides_under(&def) {
                self.hideunder_seen(mon, false, quiet);
            }
            // shopkeepers will reset based on name
            if !self.arena.actors[mon].mon.isshk {
                let hers = crate::peace::alignment_type(self.hero_alignment()).signum();
                let kin = is_unicorn(&def) && hers == i32::from(def.maligntyp).signum();
                self.arena.actors[mon].is_peaceful = kin || self.peace_minded(&def);
            }
            self.set_malign(mon);
            self.restore_cham(mon, quiet);
            self.hide_monst(mon, quiet);
        }
    }

    /// The stairs and the portal to another dungeon lead where this game's do; a portal goes
    /// from a level where this game has no branch.
    // C's stairs down below Medusa (`mazexy`) are never made: `getbones` gives `getlev` the
    // level 0
    // C: part of `getlev` (restore.c)
    fn ways_fit_dungeon(&mut self, uz: DLevel, events: &mut Vec<GameEvent>) {
        let is_portal = |t: TrapType| t == TrapType::MagicPortal;
        let Some(br) = self.Is_branchlev(uz) else {
            // remove any dangling portals
            let traps = self.level.traps.iter();
            let portals = traps.filter(|(_, t)| is_portal(t.trap_type));
            let portals: Vec<_> = portals.map(|(at, _)| *at).collect();
            return portals.into_iter().for_each(|at| self.deltrap(at, events));
        };
        if uz.dlevel != 1 {
            return;
        }
        let to = if uz == br.end1 { br.end2 } else { br.end1 };
        let to = (to.dnum, to.dlevel);
        if br.typ == BranchType::Portal {
            let mut traps = self.level.traps.values_mut();
            // C: panic("getlev: need portal but none found")
            if let Some(trap) = traps.find(|t| is_portal(t.trap_type)) {
                trap.dst = Some(to);
            }
        } else if let Some(way) = (self.level.stairs.iter_mut()).find(|s| s.tolev.0 != uz.dnum) {
            way.tolev = to;
        }
    }

    /// The timers of the level's objects and squares, by this game's clock.
    // C: timeout.c restore_timers, relink_timers
    fn timers_are_back(
        &mut self,
        timers: Vec<ObjectTimer>,
        item_map: &HashMap<ItemId, ItemId>,
        elapsed: i64,
    ) {
        for timer in timers {
            let target = match timer.target {
                ObjectTimerTarget::Active(old) => match item_map.get(&old) {
                    Some(&new) => ObjectTimerTarget::Active(new),
                    None => continue, // C: panic("can't find o_id %d")
                },
                other => other,
            };
            let due = timer.due.saturating_add_signed(elapsed);
            let queue = &mut self.object_timers;
            // one that is there twice, which no game writes, counts once
            let _ = queue.start_at_preserving(target, timer.kind, Some(due), true);
        }
    }

    /// C `reset_oattached_mids(TRUE)`: a body's monster is no one's pet, and the monster it
    /// was the body of has its new number or none.
    // C: restore.c reset_oattached_mids
    fn reset_oattached_mids(&mut self, ids: &IdMap) {
        for (otmp, _) in self.fobj() {
            let item = &mut self.arena.items[otmp];
            let traits = item.saved_monster_traits.as_mut().map(|t| &mut t.actor);
            for m in traits.into_iter().chain(item.obj.omonst.as_deref_mut()) {
                m.mon.m_id = 0;
                // pet's owner died!
                (m.is_peaceful, m.is_tame, m.tameness) = (false, false, 0);
            }
            if let Some(old) = item.obj.omid {
                match ids.get(&old) {
                    Some(nid) => item.obj.omid = Some(*nid),
                    None => item.obj.free_omid(),
                }
            }
        }
    }

    /// C `reset_region_mids(reg)`: those inside have new numbers; who is missing leaves.
    // C: region.c reset_region_mids
    pub(crate) fn reset_region_mids(&mut self, region: usize, ids: &IdMap) {
        let monsters = &mut self.level.regions[region].monsters;
        let mut i = 0;
        while i < monsters.len() {
            if let Some(nid) = ids.get(&monsters[i]) {
                monsters[i] = *nid;
                i += 1;
            } else {
                // order doesn't matter
                monsters.swap_remove(i);
            }
        }
    }

    /// A cloud of the dead hero's is no fault of this one's.
    // C: part of `rest_regions` (region.c)
    pub(crate) fn regions_forget_hero(&mut self) {
        for reg in &mut self.level.regions {
            reg.player_flags &= !REG_HERO_INSIDE;
            reg.player_flags |= REG_NOT_HEROS;
        }
    }
}

/// C `age_is_relative(otmp)`: its age is the fuel left.
// C: obj.h age_is_relative
fn age_is_relative(otyp: Option<K>) -> bool {
    matches!(
        otyp,
        Some(
            K::BRASS_LANTERN
                | K::OIL_LAMP
                | K::CANDELABRUM_OF_INVOCATION
                | K::TALLOW_CANDLE
                | K::WAX_CANDLE
                | K::POT_OIL
        )
    )
}
