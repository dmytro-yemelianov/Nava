//! What the hero is told of the ground she walks onto (C pickup.c `describe_decor`), by the
//! option `mention_decor` or where she cannot reach the floor.

use nethacked_data::props::intrinsic::TIMEOUT;
use nethacked_data::Prop;
use nethacked_i18n::{Messages, WaterPlace};
use nethacked_types::{Coord, DoorState, Tile};

use crate::attack_state::PlnMsg;
use crate::events::GameEvent;
use crate::world::{say, SimulationWorld};

/// C `POOL` to `DRAWBRIDGE_UP`, `LAVAPOOL`, `LAVAWALL` and `ICE` (rm.h): a hero who leaves
/// them is back on the ground.
const LIQUID_OR_ICE: [std::ops::RangeInclusive<u8>; 2] = [16..=21, 33..=33];
/// C `IS_POOL(typ)`.
const POOLS: std::ops::RangeInclusive<u8> = 16..=19;

impl SimulationWorld {
    /// C `force_decor(via_probing)`: the ground here is described whatever it was before.
    // C: pickup.c force_decor
    pub(crate) fn force_decor(&mut self, via_probing: bool, events: &mut Vec<GameEvent>) {
        let told = &mut self.move_ctx.told;
        (told.fumble_override, told.levitate_override) = (true, via_probing);
        told.prev_decor = Tile::Stone.typ();
        self.describe_decor(events);
        let told = &mut self.move_ctx.told;
        (told.fumble_override, told.levitate_override) = (false, false);
        let here = self.hero_coord();
        self.update_lastseentyp(here.x as i32, here.y as i32);
    }

    /// C `deferred_decor(setup)`: the description waits for her to trip, or is made up for.
    // C: pickup.c deferred_decor
    pub(crate) fn deferred_decor(&mut self, setup: bool, events: &mut Vec<GameEvent>) {
        if self.options.mention_decor && !setup {
            self.describe_decor(events);
        }
        self.move_ctx.told.defer_decor = self.options.mention_decor && setup;
    }

    /// C `describe_decor()`: the feature she walks onto, or that she is back on the ground.
    /// False when nothing here is worth a line.
    // C: pickup.c describe_decor
    pub(super) fn describe_decor(&mut self, events: &mut Vec<GameEvent>) -> bool {
        let told = &self.move_ctx.told;
        let slips = self.uprop(Prop::Fumbling).intrinsic & TIMEOUT == 1;
        if slips && !told.defer_decor && !told.fumble_override {
            self.deferred_decor(true, events);
            return false;
        }
        let (here, prev) = (self.hero_coord(), told.prev_decor);
        let ground = self.surface_at(here);
        let feature = self.feature_here(here);
        let skipped = self.plight.uinwater
            || self.is_ordinary_doorway(here)
            || (ground.is_ice() && POOLS.contains(&prev)); // pooleffects()
        let feature = feature.filter(|_| !skipped);
        let news = ground.typ() != prev || ground.is_furniture();
        if let (true, Some(feature)) = (news, &feature) {
            let line = self.decor_line(here, &ground, feature);
            match ground.is_ice() && self.options.mention_decor {
                true => self.norep(events, &line),
                false => say(events, &line),
            }
        } else if news && !self.plight.uinwater {
            let left = LIQUID_OR_ICE.iter().any(|typs| typs.contains(&prev));
            if left && self.last_msg(events) != PlnMsg::BackOnGround {
                self.back_on_ground(false, events);
            }
        }
        self.move_ctx.told.prev_decor = match self.options.mention_decor {
            true => ground.typ(),
            false => Tile::Stone.typ(),
        };
        news
    }

    /// `describe_decor`'s doors that it does not mention: the open ones and the doorways
    /// without a door.
    // C: part of pickup.c describe_decor
    fn is_ordinary_doorway(&self, at: Coord) -> bool {
        let Tile::Door { state, .. } = self.level.get_tile(at) else {
            return false;
        };
        let ordinary = matches!(state, DoorState::Open | DoorState::NoDoor);
        ordinary && self.is_drawbridge_wall(at).is_none()
    }

    /// `describe_decor`'s line of the `feature` at `at`; a pool has the name of its water.
    // C: part of pickup.c describe_decor
    fn decor_line(&self, at: Coord, ground: &Tile, feature: &str) -> String {
        let (verbose, loc) = (self.options.verbose, self.locale);
        if !self.level.get_tile(at).is_pool() {
            return Messages::decor_here(feature, ground.is_ice(), verbose, loc);
        }
        let water = self.waterbody_name(at);
        Messages::decor_here(&water.nom(loc), water == WaterPlace::Swamp, verbose, loc)
    }
}
