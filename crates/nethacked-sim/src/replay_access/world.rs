//! What the replay reads and stages of a world.

use nethacked_arena::{ActorId, DLevel, ItemId, ItemRecord};
use nethacked_data::WornMask;
use nethacked_data::{ItemKindId as K, MonsterDef, MonsterSpeciesId as M};
use nethacked_types::{BranchId, Coord};

use crate::bones::BonesBody;
use crate::events::GameEvent;
use crate::invent::SortLoot;
use crate::object_timers::{ObjectTimerError, ObjectTimerKind, ObjectTimerTarget};
use crate::world::SimulationWorld;
use crate::world::StoredLevel;
use crate::worn::Worn;
use nethacked_data::Prop;

/// The private field `worn`, and what the replay asks of it.
pub trait WornAccess {
    fn worn(&self) -> &Worn;
    /// Every slot empty.
    fn clear_worn(&mut self);
    /// The slots of the worn and wielded things, each from `at` of its mask; no second
    /// weapon without both.
    fn set_slots(&mut self, at: &dyn Fn(WornMask) -> Option<ItemId>);
    /// C `owornmask` of the slot that holds `id`.
    fn worn_mask_of(&self, id: ItemId) -> WornMask;
    /// C `uball` and `uchain`.
    fn uball(&self) -> Option<ItemId>;
    fn uchain(&self) -> Option<ItemId>;
    fn set_uball(&mut self, ball: Option<ItemId>);
    fn set_uchain(&mut self, chain: Option<ItemId>);
    /// Whether what she wields is a polearm.
    fn wields_a_pole(&self) -> bool;
    /// Whether the map shows a monster at `at`.
    fn map_shows_monster(&self, at: Coord) -> bool;
    /// A "no" to the next "Die?", at the time of the host: of a call replayed alone, which
    /// no step holds.
    fn expect_die_no(&mut self);
}

impl WornAccess for SimulationWorld {
    fn worn(&self) -> &Worn {
        &self.worn
    }

    fn clear_worn(&mut self) {
        self.worn = Worn::default();
    }

    fn set_slots(&mut self, at: &dyn Fn(WornMask) -> Option<ItemId>) {
        let worn = &mut self.worn;
        worn.uarm = at(WornMask::W_ARM);
        worn.uarmc = at(WornMask::W_ARMC);
        worn.uarmh = at(WornMask::W_ARMH);
        worn.uarms = at(WornMask::W_ARMS);
        worn.uarmg = at(WornMask::W_ARMG);
        worn.uarmf = at(WornMask::W_ARMF);
        worn.uarmu = at(WornMask::W_ARMU);
        worn.uleft = at(WornMask::W_RINGL);
        worn.uright = at(WornMask::W_RINGR);
        worn.uwep = at(WornMask::W_WEP);
        worn.uswapwep = at(WornMask::W_SWAPWEP);
        worn.uquiver = at(WornMask::W_QUIVER);
        worn.uamul = at(WornMask::W_AMUL);
        worn.ublindf = at(WornMask::W_TOOL);
        worn.twoweap &= worn.uwep.is_some() && worn.uswapwep.is_some();
    }

    fn worn_mask_of(&self, id: ItemId) -> WornMask {
        self.worn.owornmask(id)
    }

    fn uball(&self) -> Option<ItemId> {
        self.worn.uball
    }

    fn uchain(&self) -> Option<ItemId> {
        self.worn.uchain
    }

    fn set_uball(&mut self, ball: Option<ItemId>) {
        self.worn.uball = ball;
    }

    fn set_uchain(&mut self, chain: Option<ItemId>) {
        self.worn.uchain = chain;
    }

    fn wields_a_pole(&self) -> bool {
        let uwep = self.uwep().and_then(|id| self.weapon_obj(id));
        uwep.as_ref().is_some_and(crate::weapon::is_pole)
    }

    fn map_shows_monster(&self, at: Coord) -> bool {
        matches!(self.glyph_at(at), crate::uhitm::Shown::Monster(_))
    }

    fn expect_die_no(&mut self) {
        let answer = crate::end::DieAnswer::no(self);
        self.host.dies.push_back(answer);
    }
}

open! {
    /// The private queries and steps of a world.
    WorldAccess for SimulationWorld {
        fn luck(self: &Self) -> i32;
        fn hero_level(self: &Self) -> u32;
        fn u_uhs(self: &Self) -> i64;
        fn hero_is_weak(self: &Self) -> bool;
        fn hero_helpless(self: &Self) -> bool;
        fn hero_in_play(self: &Self) -> bool;
        fn youmonst_data(self: &Self) -> Option<&MonsterDef>;
        fn start_object_timer_at(
            self: &mut Self,
            target: ObjectTimerTarget,
            kind: ObjectTimerKind,
            due: Option<u64>
        ) -> Result<u64, ObjectTimerError>;
        fn cache_object_timers(self: &mut Self, branch: BranchId, depth: usize, items: &[ItemId]);
        fn put_aside(self: &Self) -> Vec<ItemId>;
        fn visible_region_at(self: &Self, at: Coord) -> Option<usize>;
        fn at_level(self: &Self, z: DLevel) -> bool;
        fn is_waterlevel(self: &Self) -> bool;
        fn is_airlevel(self: &Self) -> bool;
        fn has_questart(self: &Self) -> bool;
        fn oartifact(self: &Self, o: ItemId) -> Option<K>;
        fn bones_body(self: &Self) -> BonesBody;
        fn pack_current_level(self: &mut Self, mydogs: &[ActorId]);
        fn restore_stored_level(
            self: &mut Self,
            branch: BranchId,
            depth: usize,
            stored: StoredLevel
        );
        fn unlink_pack(self: &mut Self, mon: ActorId) -> Vec<ItemId>;
        fn plain_record(self: &Self, otyp: K) -> ItemRecord;
        fn put_corpsenm(self: &mut Self, id: ItemId, m: Option<usize>);
        fn set_own_weight(self: &mut Self, id: ItemId);
        fn corpsenm(self: &Self, id: ItemId) -> Option<usize>;
        fn species_index(self: &Self, pm: M) -> Option<usize>;
        fn monsndx(self: &Self, mon: ActorId) -> Option<usize>;
        fn m_at(self: &Self, c: Coord) -> Option<ActorId>;
        fn mdat(self: &Self, mon: ActorId) -> Option<&MonsterDef>;
        fn loot_order(self: &Self, ids: &[ItemId], by: SortLoot) -> Vec<ItemId>;
        fn wizcast_rows(self: &Self) -> impl Iterator<Item = (K, &str)>;
        fn pole_starts_at(self: &Self) -> Coord;
        fn set_body_timer(self: &mut Self, p: Prop, t: i64);
        fn set_mcham(self: &mut Self, mdat: &MonsterDef);
        fn begin_replay_stubs(self: &mut Self);
        fn take_replay_stubs(self: &mut Self) -> Vec<(&'static str, usize)>;
        fn hero_stands_in_rooms(self: &mut Self);
        fn set_wear(self: &mut Self, obj: Option<ItemId>, events: &mut Vec<GameEvent>);
    }
}
