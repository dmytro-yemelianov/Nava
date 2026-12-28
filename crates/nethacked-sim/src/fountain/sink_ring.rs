//! A ring dropped down a sink (do.c `dosinkring`).

use nethacked_arena::{ItemId, ItemLocation};
use nethacked_data::ItemKindId as K;
use nethacked_i18n::{makeplural, Messages, RingLine as Line};
use nethacked_types::{Coord, ItemClass, Tile, COLNO, ROWNO};

use crate::events::GameEvent;
use crate::props::effects::dist2;
use crate::world::{say, SimulationWorld};

/// What the ring has done, C's locals `ideed` and `nosink`.
struct SinkEffect {
    ideed: bool,
    nosink: bool,
}

impl SimulationWorld {
    /// Whether `drop` lets `obj` down a sink.
    // C: part of do.c drop
    pub(crate) fn goes_down_sink(&self, obj: ItemId) -> bool {
        let ring = self.arena.items[obj].class == ItemClass::Ring;
        (ring || self.otyp(obj) == Some(K::MEAT_RING))
            && matches!(self.level.get_tile(self.hero_coord()), Tile::Sink { .. })
    }

    /// C `dosinkring(obj)`: the sink tells what the ring is, and mostly
    /// keeps it.
    // C: do.c dosinkring
    pub(crate) fn dosinkring(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) {
        let loc = self.locale;
        let name = self.doname_observe(obj);
        say(events, &Messages::drop_down_drain(&name, loc));
        self.arena.items[obj].obj.in_use = true; // block free identification via interrupt
        let back = match self.otyp(obj) {
            Some(K::RIN_SEARCHING) => {
                Some(Messages::ring_there_it_is(&self.yname_observe(obj), loc))
            }
            Some(K::RIN_SLOW_DIGESTION) => Some(Line::Regurgitated.text(loc).into()),
            _ => None,
        };
        if let Some(line) = back {
            say(events, &line);
            self.arena.items[obj].obj.in_use = false;
            self.dropx(obj, events);
            return self.trycall(obj);
        }
        let mut done = self.sink_felt(obj, events);
        if !self.blind() && !done.ideed {
            done.ideed = true;
            self.sink_seen(obj, events);
        }
        if done.ideed {
            self.trycall(obj);
        } else if !done.nosink {
            // decided: C plays Soundeffect(se_ring_in_drain): the engine has no sound library
            if let Some(you) = self.you_hear() {
                say(events, &Messages::drain_sound(you, false, loc));
            }
        }
        if self.rn2(20) == 0 && !done.nosink {
            let name = self.doname_observe(obj);
            say(events, &Messages::sink_leaves_ring(&name, loc));
            self.arena.items[obj].obj.in_use = false;
            self.dropx(obj, events);
        } else if self.rn2(5) == 0 {
            self.freeinv(obj, events);
            self.arena.items[obj].obj.in_use = false;
            self.arena.items[obj].location = ItemLocation::Buried(self.hero_coord());
            self.add_to_buried(obj);
        } else {
            self.useup(obj);
        }
    }

    /// `dosinkring`'s effects that can be noticed without eyes.
    // C: part of do.c dosinkring
    fn sink_felt(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) -> SinkEffect {
        let (loc, less) = (self.locale, self.spe(obj) < 0);
        let mut done = SinkEffect {
            ideed: true,
            nosink: false,
        };
        match self.otyp(obj) {
            Some(K::RIN_LEVITATION) => say(events, Line::Quivers.text(loc)),
            Some(K::RIN_POISON_RESISTANCE) => {
                let fruits = makeplural(&self.progress.history.fruits.name(false));
                say(events, &Messages::smell_rotten(&fruits, loc));
            }
            Some(K::RIN_AGGRAVATE_MONSTER) => {
                let flies = match self.hallucination() {
                    true => makeplural(&self.rndmonnam()),
                    false => "flies".into(),
                };
                say(events, &Messages::buzz_angrily(&flies, loc));
            }
            Some(K::RIN_SHOCK_RESISTANCE) => say(events, Line::StaticElectricity.text(loc)),
            Some(K::RIN_CONFLICT) => {
                // decided: C plays Soundeffect(se_drain_noises): the engine has no sound library
                if let Some(you) = self.you_hear() {
                    say(events, &Messages::drain_sound(you, true, loc));
                }
            }
            Some(K::RIN_SUSTAIN_ABILITY) => self.sink_water(Line::FlowFixed, events),
            Some(K::RIN_GAIN_STRENGTH) => self.sink_water(Line::FlowStrength(less), events),
            Some(K::RIN_GAIN_CONSTITUTION) => self.sink_water(Line::FlowConstitution(less), events),
            Some(K::RIN_INCREASE_ACCURACY) => self.sink_water(Line::FlowHits(less), events),
            Some(K::RIN_INCREASE_DAMAGE) => say(events, Line::WaterForce(less).text(loc)),
            Some(K::RIN_HUNGER) => done.ideed = self.sink_swallows(events),
            // not the same as aggravate monster; besides, it's obvious
            Some(K::MEAT_RING) => say(events, Line::FliesBuzz.text(loc)),
            Some(K::RIN_TELEPORTATION) => {
                done.nosink = self.teleport_sink();
                // even if blind; she does not levitate, so she can feel the outcome
                say(events, Line::Vanishes(!done.nosink).text(loc));
                done.ideed = false;
            }
            Some(K::RIN_POLYMORPH) => {
                self.polymorph_sink(events);
                done.nosink = true;
                // for S_room case, same message as for teleportation is given
                done.ideed = !matches!(self.level.get_tile(self.hero_coord()), Tile::Room);
            }
            _ => done.ideed = false,
        }
        done
    }

    /// A line of the sink's water.
    fn sink_water(&self, line: Line, events: &mut Vec<GameEvent>) {
        self.say_hliquid(line.text(self.locale), "water", events);
    }

    /// `dosinkring`'s effects that need eyes.
    // C: part of do.c dosinkring
    fn sink_seen(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) {
        let loc = self.locale;
        let line = match self.otyp(obj) {
            Some(K::RIN_ADORNMENT) => Line::FaucetsFlash,
            Some(K::RIN_REGENERATION) => Line::GoodAsNew,
            Some(K::RIN_INVISIBILITY) => Line::NothingHappens,
            Some(K::RIN_STEALTH) => Line::Blends,
            Some(K::RIN_PROTECTION_FROM_SHAPE_CHAN) => Line::NoFountain,
            Some(K::RIN_TELEPORT_CONTROL) => Line::BeamedAboard,
            Some(K::RIN_POLYMORPH_CONTROL) => Line::Geyser,
            Some(K::RIN_FIRE_RESISTANCE) => return self.sink_water(Line::HotFaucet, events),
            Some(K::RIN_COLD_RESISTANCE) => return self.sink_water(Line::ColdFaucet, events),
            Some(K::RIN_FREE_ACTION) => {
                return say(events, &Messages::ring_slides_down(self.you_see(), loc))
            }
            Some(K::RIN_SEE_INVISIBLE) => {
                let line = Messages::air_in_sink(self.you_see(), self.hallucination(), loc);
                say(events, &line);
                return;
            }
            Some(K::RIN_PROTECTION) => {
                let below = self.spe(obj) < 0;
                let hue = self.hcolor(if below { "black" } else { "silver" });
                say(events, &Messages::sink_glows(hue, loc));
                return;
            }
            Some(K::RIN_WARNING) => {
                return say(events, &Messages::sink_glows(self.hcolor("white"), loc))
            }
            _ => return,
        };
        say(events, line.text(loc));
    }

    /// The ring of hunger's: what lies on the sink goes, but for her ball and
    /// chain; whether she saw something go.
    // C: part of do.c dosinkring
    fn sink_swallows(&mut self, events: &mut Vec<GameEvent>) -> bool {
        let mut seen = false;
        for otmp in self.arena.items_at_floor(self.hero_coord()) {
            let bound = [self.worn.uball, self.worn.uchain].contains(&Some(otmp));
            if bound || self.obj_resists(otmp, 1, 99) {
                continue;
            }
            if !self.blind() {
                let (name, plural) = (self.doname_observe(otmp), self.is_plural(otmp));
                let line = Messages::vanishes_from_sink(&name, plural, self.locale);
                say(events, &line);
                seen = true;
            }
            self.delobj(otmp, events);
        }
        seen
    }

    /// C `teleport_sink()`: the sink under the hero goes to a free spot of a
    /// room that she does not see; whether it has found one.
    // C: do.c teleport_sink
    fn teleport_sink(&mut self) -> bool {
        let here = self.hero_coord();
        let Tile::Sink {
            pudding,
            dishwasher,
            ring,
        } = *self.level.get_tile(here)
        else {
            return false;
        };
        for _ in 0..200 {
            let cx = 1 + self.rnd(COLNO as u32 - 1 - 2) as usize; // 2..COLNO-2
            let cy = 1 + self.rn2(ROWNO as u32 - 2) as usize; // 1..ROWNO-2
            let c = Coord::new_unchecked(cx, cy);
            let free = matches!(self.level.get_tile(c), Tile::Room)
                && self.trap_at(c).is_none()
                && self.engr_at(c).is_none();
            if free && (!self.cansee(c) || dist2(c, here) > 3 * 3) {
                self.set_levltyp(here, Tile::Room);
                // C `alreadylooted ? 1 : 0`
                let sink = Tile::Sink {
                    pudding: pudding || dishwasher || ring,
                    dishwasher: false,
                    ring: false,
                };
                self.set_levltyp(c, sink);
                return true;
            }
        }
        false
    }
}
