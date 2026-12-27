//! Where a hero saved from the water or the lava finds herself (C trap.c
//! `back_on_ground`, `rescued_from_terrain`), card H0.

use nethacked_i18n::{Imagined, Messages, WaterPlace};
use nethacked_types::Coord;

use crate::attack_state::PlnMsg;
use crate::end::EndHow;
use crate::events::GameEvent;
use crate::memory::is_near;
use crate::object_timers::ObjectTimerKind;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// C `back_on_ground(rescued)`: "You are back on solid ground.", or for a
    /// hero just `rescued` "You find yourself on ...".
    // C: trap.c back_on_ground
    pub(crate) fn back_on_ground(&mut self, rescued: bool, events: &mut Vec<GameEvent>) {
        let over = self.levitation() || self.flying();
        let here = self.hero_coord();
        let (surf, frozen) = match self.level.get_tile(here).is_ice() {
            true => (self.ice_descr(here), self.frozen_liquid(here)),
            false => (self.surface(here), None),
        };
        let verbose = self.options.verbose;
        let line = Messages::back_on_ground(rescued, over, verbose, surf, frozen, self.locale);
        self.say_flagged(events, &line, PlnMsg::BackOnGround);
    }

    /// C `ice_descr(x, y)` of ice that the hero sees or stands on: how much
    /// of it has still to melt.
    // C: pager.c ice_descr
    pub(crate) fn ice_descr(&self, at: Coord) -> &'static str {
        let probed = self.move_ctx.told.levitate_override;
        let here = self.hero_coord();
        let far = !is_near(here, at, self.plight.xray_range);
        let unseen = !self.cansee(at) && (at != here || self.levitation());
        if (far || unseen) && !probed {
            return "ice";
        }
        match self.spot_time_left(at, ObjectTimerKind::MeltIceAway) {
            0 => "solid ice", // not melting
            1..=14 => "slushy ice",
            15..=50 => "thin ice",
            51..=100 => "unsteady ice",
            101..=1000 => "steady ice",
            _ => "sturdy ice",
        }
    }

    /// What the ice at `at` is frozen of, to a hallucinating hero: C's
    /// `waterbody_name` in `ice_descr`.
    // C: pager.c ice_descr
    pub(crate) fn frozen_liquid(&self, at: Coord) -> Option<Imagined<'static>> {
        match self.waterbody_name(at) {
            WaterPlace::Seen(_, liquid) => Some(liquid),
            _ => None,
        }
    }

    /// C `rescued_from_terrain(how)`: life-saving or divine rescue has
    /// attempted to get the hero out of hostile terrain and put her in an
    /// unexpected spot, or failed due to an overfull level and just prevented
    /// death so "back on solid ground" may be inappropriate.
    // C: trap.c rescued_from_terrain
    pub(crate) fn rescued_from_terrain(&mut self, how: EndHow, events: &mut Vec<GameEvent>) {
        let tile = self.level.get_tile(self.hero_coord());
        let l = self.locale;
        let plane = self.is_waterlevel();
        let seen = |truth: &str, line| self.hliquid(truth).in_line(line, l);
        let line = match how {
            EndHow::Drowning if tile.is_pool() => {
                let midst = plane || tile.is_waterwall();
                Some(seen("water", Messages::find_yourself_of_water(midst, l)))
            }
            EndHow::Drowning if tile.is_air() => {
                Some(Messages::find_yourself_in_air(plane, l).into())
            }
            EndHow::Burning | EndHow::Dissolved if tile.is_pool() => {
                let inside = self.plight.uinwater;
                Some(seen("water", Messages::find_yourself_water(inside, l)))
            }
            EndHow::Burning | EndHow::Dissolved if tile.is_lava() => {
                let lava = self.hliquid("molten lava");
                Some(Messages::find_yourself_on_lava(lava, l).into())
            }
            _ => None,
        };
        match line {
            // for describe_decor()
            Some(line) => self.say_flagged(events, &line, PlnMsg::BackOnGround),
            None => self.back_on_ground(true, events),
        }
        let here = self.hero_coord();
        self.update_lastseentyp(here.x as i32, here.y as i32);
        self.move_ctx.told.prev_decor = self.level.get_tile(here).typ();
    }
}
