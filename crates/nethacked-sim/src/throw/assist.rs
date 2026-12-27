//! What `f` does about its weapon and its quiver before the throw: the polearm it
//! applies, C's fire-assist and `autoquiver` (C `dothrow.c`).

use nethacked_arena::ItemId;
use nethacked_core::ActionAst;
use nethacked_data::{ItemKindId as K, Material, WornMask};
use nethacked_i18n::Messages;
use nethacked_types::{Direction, ItemClass, Skill};

use super::flight::throwing_weapon;
use crate::attributes::{Attr, STR19_25};
use crate::cmdq::{Cq, Queued};
use crate::events::GameEvent;
use crate::weapon::{ammo_and_launcher, is_ammo, is_missile, is_pole, WeaponObj};
use crate::world::{say, SimulationWorld};

/// What [`SimulationWorld::autoquiver_pick`] found of each kind: C keeps the last
/// match, except where it says otherwise.
#[derive(Default)]
struct Found {
    ammo: Option<ItemId>,
    missile: Option<ItemId>,
    altammo: Option<ItemId>,
    misc: Option<ItemId>,
}

impl SimulationWorld {
    /// The wielded polearm or bullwhip that `f` applies: with nothing
    /// quivered and the option `autoquiver` off, or, with `fireassist`, a
    /// polearm which reaches a monster while ammunition is quivered.
    // C: dothrow.c dofire
    pub fn fire_applies(&self) -> Option<ItemId> {
        let id = self.uwep().filter(|&w| !self.throw_and_return(w))?;
        let uwep = self.weapon_obj(id)?;
        let quiver = self.uquiver().and_then(|q| self.weapon_obj(q));
        let applied = match quiver {
            None => !self.options.autoquiver && (is_pole(&uwep) || uwep.otyp == Some(K::BULLWHIP)),
            Some(q) => {
                self.options.fireassist
                    && is_ammo(q.class, q.skill)
                    && is_pole(&uwep)
                    && self.could_pole_mon()
            }
        };
        applied.then_some(id)
    }

    /// C `dofire`'s fire-assist (`iflags.fireassist`): the commands C queues
    /// for `f` when the quivered ammunition's launcher is not wielded: `x` to
    /// the alternate weapon when it is the launcher, else `x` (when something
    /// is wielded, unless `pushweapon` will do it) and `w` of a carried
    /// launcher, then `f` again. `None`: `f` fires now.
    // C: dothrow.c dofire
    pub fn fireassist(&self, dir: Direction) -> Option<Vec<ActionAst>> {
        if !self.options.fireassist {
            return None;
        }
        let uwep = self.uwep().and_then(|w| self.weapon_obj(w));
        let swap = self.uswapwep().and_then(|w| self.weapon_obj(w));
        let again = || vec![ActionAst::Swap, ActionAst::Fire(dir)];
        let Some(quiver) = self.uquiver().and_then(|q| self.weapon_obj(q)) else {
            // C: the empty quiver's swap to a polearm not known to be cursed
            let applies =
                (uwep.as_ref()).is_some_and(|u| is_pole(u) || u.otyp == Some(K::BULLWHIP));
            let known_cursed = |w| self.is_cursed(w) && self.bknown(w);
            let pole =
                swap.as_ref().is_some_and(is_pole) && !self.uswapwep().is_some_and(known_cursed);
            return (!self.options.autoquiver && !applies && pole).then(again);
        };
        if !is_ammo(quiver.class, quiver.skill) || ammo_and_launcher(&quiver, uwep.as_ref()) {
            return None;
        }
        if ammo_and_launcher(&quiver, swap.as_ref()) {
            return Some(again());
        }
        let launcher = self.find_launcher(&quiver)?;
        let idx = self.invent().iter().position(|c| *c == launcher)?;
        let mut queue = Vec::new();
        if uwep.is_some() && !self.options.pushweapon {
            queue.push(ActionAst::Swap);
        }
        queue.extend([ActionAst::Wield(idx), ActionAst::Fire(dir)]);
        Some(queue)
    }

    /// Leaves fire-assist's plan, if it has one, to be done next.
    // C: dothrow.c dofire
    pub(super) fn queue_fireassist(&mut self, dir: Direction) -> bool {
        let plan = self.fireassist(dir);
        for action in plan.iter().flatten() {
            self.cmdq_add(Cq::Canned, Queued::Action(action.clone()));
        }
        plan.is_some()
    }

    /// A carried launcher for `ammo`, never one known to be cursed; one
    /// known not to be goes before one of unknown state.
    // C: dothrow.c find_launcher
    fn find_launcher(&self, ammo: &WeaponObj) -> Option<ItemId> {
        let carried = self.invent();
        let mut unknown = None; // C's oX
        for c in carried {
            let bknown = self.bknown(c);
            if self.is_cursed(c) && bknown {
                continue;
            }
            if ammo_and_launcher(ammo, self.weapon_obj(c).as_ref()) {
                if bknown {
                    return Some(c);
                }
                unknown = unknown.or(Some(c));
            }
        }
        unknown
    }

    /// C `uwep_Throw_and_Return` of `dofire`: the wielded `id` returns when
    /// thrown, and she is strong enough to throw it.
    // C: dothrow.c dofire
    pub fn throw_and_return(&self, id: ItemId) -> bool {
        self.auto_return(id, WornMask::W_WEP)
            && (!self.is_art(Some(id), "ART_MJOLLNIR") || self.acurr(Attr::Str) >= STR19_25)
    }

    /// `f` with the option `autoquiver` and an empty quiver: fills it and says so.
    // C: dothrow.c dofire
    pub(super) fn autoquiver(&mut self, events: &mut Vec<GameEvent>) {
        let Some(obj) = self.autoquiver_pick() else {
            let line = Messages::nothing_for_your_quiver(self.locale);
            return say(events, line);
        };
        // named before it is worn: less verbose
        let line = self.prinv(Some(Messages::you_ready(self.locale)), obj, None, 0);
        self.set_uquiver(Some(obj));
        say(events, &line);
    }

    /// What C readies by itself when the quiver is empty.
    // C: dothrow.c autoquiver
    pub fn autoquiver_pick(&self) -> Option<ItemId> {
        let mut found = Found::default();
        for id in self.invent() {
            let item = &self.arena.items[id];
            let skip =
                self.owornmask(id).bits() != 0 || item.artifact_id.is_some() || !item.obj.dknown;
            if let Some(obj) = self.weapon_obj(id).filter(|_| !skip) {
                self.weigh_for_quiver(&obj, &mut found);
            }
        }
        (found.ammo)
            .or(found.missile)
            .or(found.altammo)
            .or(found.misc)
    }

    /// One object of `autoquiver`'s scan.
    // C: dothrow.c autoquiver
    fn weigh_for_quiver(&self, obj: &WeaponObj, found: &mut Found) {
        let id = Some(obj.id);
        let fits =
            |w: Option<ItemId>| ammo_and_launcher(obj, w.and_then(|w| self.weapon_obj(w)).as_ref());
        let gem = obj.class == ItemClass::Gem;
        let known = obj.otyp.is_some_and(|k| self.oc_name_known(k));
        let stone = obj.otyp == Some(K::ROCK)
            || known && (obj.otyp == Some(K::FLINT) || gem && obj.material == Material::Glass);
        if stone {
            if self.uslinging() {
                found.ammo = id;
            } else if fits(self.uswapwep()) {
                found.altammo = id;
            } else {
                found.misc = found.misc.or(id);
            }
        } else if gem {
            // ammunition too, but the player selects it herself
        } else if is_ammo(obj.class, obj.skill) {
            if fits(self.uwep()) {
                found.ammo = id;
            } else if fits(self.uswapwep()) {
                found.altammo = id;
            } else {
                found.misc = id; // no better than an ordinary weapon
            }
        } else if is_missile(obj.class, obj.skill) {
            found.missile = id;
        } else if obj.class == ItemClass::Weapon && throwing_weapon(obj) {
            let dagger = obj.skill == Some((Skill::Dagger, false));
            if dagger && found.missile.is_none() {
                found.missile = id;
            } else if obj.otyp != Some(K::AKLYS) {
                found.misc = id;
            }
        }
    }

    /// `hold_another_object` with the option `autoquiver`: what she can shoot or
    /// throw goes into an empty quiver.
    // C: invent.c hold_another_object
    pub(crate) fn quiver_held(&mut self, id: ItemId) {
        let free = self.uquiver().is_none() && self.owornmask(id).bits() == 0;
        if !self.options.autoquiver || !free {
            return;
        }
        let Some(obj) = self.weapon_obj(id) else {
            return;
        };
        let fits = |w: Option<ItemId>| {
            ammo_and_launcher(&obj, w.and_then(|w| self.weapon_obj(w)).as_ref())
        };
        if is_missile(obj.class, obj.skill) || fits(self.uwep()) || fits(self.uswapwep()) {
            self.set_uquiver(Some(id));
        }
    }
}
