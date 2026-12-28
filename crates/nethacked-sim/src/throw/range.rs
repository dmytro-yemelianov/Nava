//! How far the hero throws, and how far a throw sends a hero in the air
//! (C dothrow.c `throwit`).

use nethacked_arena::{ActorId, ActorRecord, ItemId};
use nethacked_core::ac::ArmorSlot;
use nethacked_data::ItemKindId as K;
use nethacked_i18n::Messages;
use nethacked_types::{ItemClass, Skill, BOLT_LIM};

use super::Shot;
use crate::attributes::Attr;
use crate::events::GameEvent;
use crate::sight::UTrapType;
use crate::weapon::{ammo_and_launcher, is_ammo, weapon_type, WeaponObj};
use crate::world::{say, SimulationWorld};

/// C `enum toss_types`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Toss {
    /// `hand_tossed_obj`
    HandObj,
    /// `hand_tossed_ammo`
    HandAmmo,
    /// `launcher_fired_ammo`
    Launched,
}

/// What [`othrow_ranges`] reads of the missile and of the hero.
#[derive(Debug, Clone, Copy)]
struct Throw {
    toss: Toss,
    /// She wields a crossbow.
    crossbow: bool,
    acurrstr: i32,
    gem: bool,
    owt: i32,
    iron_ball: bool,
    /// It is the ball she is chained to.
    own_ball: bool,
    /// C `u.ustuck`
    stuck: bool,
    /// C `u.utrap && u.utraptype == TT_INFLOOR`
    infloor: bool,
    boulder: bool,
    mjollnir: bool,
    tethered: bool,
    /// C `Is_airlevel(&u.uz) || Levitation`
    in_air: bool,
    underwater: bool,
}

/// C `calc_othrow_ranges`: the range of the missile, and that of a hero in
/// the air who flies the other way.
// C: dothrow.c calc_othrow_ranges
fn othrow_ranges(t: &Throw) -> (i32, i32) {
    let launched = t.toss == Toss::Launched;
    // crossbow range is independent of strength
    let crossbowing = launched && t.crossbow;
    let mut throw_units = if crossbowing { 18 } else { t.acurrstr } / 2;
    if crossbowing {
        throw_units = BOLT_LIM;
    } else if launched {
        throw_units += 1;
    } else if t.toss == Toss::HandAmmo && !t.gem {
        throw_units /= 2;
    }
    let mut range = throw_units - t.owt / if t.iron_ball { 100 } else { 40 };
    if t.own_ball {
        range = if t.stuck { 1 } else { range.min(5) };
    }
    if launched {
        range = throw_units;
    }
    range = range.max(1);
    if t.in_air {
        // action, reaction...
        range = (range - (throw_units - range).max(1)).max(1);
    }
    if t.boulder {
        throw_units = 20;
        range = if t.in_air { 10 } else { 20 }; // you must be giant
    } else if t.mjollnir {
        range = (range + 1) / 2; // it's heavy
    } else if t.tethered {
        range = range.min(BOLT_LIM / 2); // C isqrt(AKLYS_LIM * AKLYS_LIM)
    } else if t.own_ball && t.infloor {
        range = 1;
    }
    let urange = throw_units - range;
    if t.underwater {
        range = 1;
    }
    (range.max(1), urange.max(1))
}

impl SimulationWorld {
    /// `throwit` inside the engulfer `mon`: her own ball stays with her.
    // C: dothrow.c throwit
    pub(super) fn thrown_inside(&mut self, obj: ItemId, mon: ActorId, shot: &mut Shot) {
        if self.worn.uball == Some(obj) {
            self.bc_go_with_engulfer(self.player_id);
        }
        shot.bhitpos = self.arena.actors[mon].coord;
    }

    /// `thitmonst`'s heavy iron ball and boulder: whether the object is
    /// already placed, as her own ball is when its hit ends the engulfer.
    // C: dothrow.c thitmonst
    pub(super) fn thrown_heavy(
        &mut self,
        (mon, wobj): (ActorId, &WeaponObj),
        defender: &ActorRecord,
        (hit, dieroll): (bool, i32),
        shot: &mut Shot,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        self.exercise(Attr::Str, true, events);
        if !hit {
            self.tmiss(wobj, defender, shot, true, events);
            return false;
        }
        let was_swallowed = self.engulfing_u(mon);
        self.exercise(Attr::Dex, true, events);
        self.hmon_thrown(mon, wobj, dieroll, shot, events);
        let killed = self.arena.actors.get(mon).is_none_or(|m| m.is_dead);
        let own_ball = self.worn.uball == Some(wobj.id);
        killed && was_swallowed && !self.plight.uswallow && own_ball
    }

    /// Who throws in the air flies `range` squares the other way.
    // C: dothrow.c throwit
    pub(super) fn throw_recoil(&mut self, shot: &Shot, range: i32, events: &mut Vec<GameEvent>) {
        if self.is_airlevel() || self.levitation() {
            self.hurtle(-shot.dx as i32, -shot.dy as i32, range, true, events);
        }
    }

    /// The missile's range, and how far a hero in the air flies the other way;
    /// one who throws ammunition without its launcher is told so.
    // C: dothrow.c throwit
    pub(super) fn throw_range(
        &mut self,
        wobj: &WeaponObj,
        tethered: bool,
        events: &mut Vec<GameEvent>,
    ) -> (i32, i32) {
        let toss = self.toss_type(wobj);
        if toss == Toss::HandAmmo && wobj.class != ItemClass::Gem {
            // C skill_name(weapon_type(obj)), weapon_descr(obj)
            let (launcher, descr) = match wobj.skill {
                Some((Skill::Bow, _)) => ("bow", "arrow"),
                Some((Skill::Crossbow, _)) => ("crossbow", "bolt"),
                _ => ("sling", "weapon"),
            };
            let line = Messages::throw_by_hand(launcher, descr, self.locale);
            say(events, &line);
        }
        let uwep = self.uwep().and_then(|w| self.weapon_obj(w));
        let own_ball = self.worn.uball == Some(wobj.id);
        let infloor = self.plight.utrap != 0 && self.plight.utraptype == UTrapType::InFloor;
        othrow_ranges(&Throw {
            toss,
            crossbow: weapon_type(uwep.as_ref()) == Some(Skill::Crossbow),
            acurrstr: self.acurrstr(),
            gem: wobj.class == ItemClass::Gem,
            owt: wobj.owt as i32,
            iron_ball: wobj.otyp == Some(K::HEAVY_IRON_BALL),
            own_ball,
            stuck: self.plight.ustuck.is_some(),
            infloor,
            boulder: wobj.otyp == Some(K::BOULDER),
            mjollnir: self.is_art(Some(wobj.id), "ART_MJOLLNIR"),
            tethered,
            in_air: self.is_airlevel() || self.levitation(),
            underwater: self.plight.uinwater,
        })
    }

    /// C's `toss_type` of the missile.
    // C: dothrow.c throwit
    fn toss_type(&self, wobj: &WeaponObj) -> Toss {
        let uwep = self.uwep().and_then(|w| self.weapon_obj(w));
        if !is_ammo(wobj.class, wobj.skill) {
            Toss::HandObj
        } else if ammo_and_launcher(wobj, uwep.as_ref()) {
            Toss::Launched
        } else {
            Toss::HandAmmo
        }
    }

    /// Gauntlets on a bow hand (dothrow.c:2057-2071).
    pub(super) fn bow_glove_penalty(&self) -> i32 {
        let bow = self
            .uwep()
            .and_then(|w| self.weapon_obj(w))
            .is_some_and(|w| w.skill == Some((Skill::Bow, false)));
        let gloves = self
            .worn_in(ArmorSlot::Gloves)
            .and_then(|g| self.weapon_obj(g));
        match gloves.and_then(|g| g.otyp) {
            Some(K::GAUNTLETS_OF_POWER) if bow => -2,
            Some(K::GAUNTLETS_OF_FUMBLING) if bow => -3,
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (range, urange) on the ground, levitating and under water.
    fn ranges(t: Throw) -> [(i32, i32); 3] {
        [(false, false), (true, false), (false, true)].map(|(in_air, underwater)| {
            othrow_ranges(&Throw {
                in_air,
                underwater,
                ..t
            })
        })
    }

    /// An object of weight 1 thrown by hand.
    const OBJ: Throw = Throw {
        toss: Toss::HandObj,
        crossbow: false,
        acurrstr: 18,
        gem: false,
        owt: 1,
        iron_ball: false,
        own_ball: false,
        stuck: false,
        infloor: false,
        boulder: false,
        mjollnir: false,
        tethered: false,
        in_air: false,
        underwater: false,
    };

    // C: dothrow.c calc_othrow_ranges, worked by hand for a strength of 18
    #[test]
    fn every_kind_of_throw_has_c_s_ranges() {
        let ammo = |toss| Throw { toss, ..OBJ };
        // an arrow by hand: 9 / 2
        assert_eq!(ranges(ammo(Toss::HandAmmo)), [(4, 1), (3, 1), (1, 1)]);
        let gem = Throw {
            gem: true,
            ..ammo(Toss::HandAmmo)
        };
        assert_eq!(ranges(gem), [(9, 1), (8, 1), (1, 1)]);
        // launched: 9 + 1, whatever it weighs
        let launched = Throw {
            owt: 400,
            ..ammo(Toss::Launched)
        };
        assert_eq!(ranges(launched), [(10, 1), (9, 1), (1, 1)]);
        let bolt = Throw {
            crossbow: true,
            acurrstr: 3,
            ..launched
        };
        assert_eq!(ranges(bolt), [(8, 1), (7, 1), (1, 1)]);
        let boulder = Throw {
            boulder: true,
            owt: 6000,
            ..OBJ
        };
        assert_eq!(ranges(boulder), [(20, 1), (10, 10), (1, 1)]);
        let mjollnir = Throw {
            mjollnir: true,
            owt: 50,
            ..OBJ
        };
        assert_eq!(ranges(mjollnir), [(4, 5), (4, 5), (1, 5)]);
        let aklys = Throw {
            tethered: true,
            owt: 15,
            ..OBJ
        };
        assert_eq!(ranges(aklys), [(4, 5), (4, 5), (1, 5)]);
    }

    // C: dothrow.c calc_othrow_ranges, of the ball she is chained to
    #[test]
    fn the_iron_ball_flies_as_far_as_it_is_free() {
        let ball = Throw {
            iron_ball: true,
            own_ball: true,
            owt: 480,
            ..OBJ
        };
        assert_eq!(ranges(ball), [(5, 4), (1, 8), (1, 4)]);
        let held = Throw {
            stuck: true,
            ..ball
        };
        assert_eq!(ranges(held)[0], (1, 8));
        let infloor = Throw {
            infloor: true,
            ..ball
        };
        assert_eq!(ranges(infloor)[0], (1, 8));
    }
}
