//! What moves by itself on the elemental planes: the bubbles, the clouds and the storms.

use nethacked_data::Prop;
use nethacked_i18n::Messages;

use crate::events::GameEvent;
use crate::helpless::MultiReason;
use crate::mcastu::bz_m_spell;
use crate::ray::bz_ofs_ad;
use crate::world::{say, SimulationWorld};
use nethacked_types::{Coord, DamageType, Tile, COLNO, ROWNO};

impl SimulationWorld {
    /// The bubbles of the Plane of Water and the clouds of the Plane of Air move, and a level
    /// with fumaroles puffs: at the end of a turn and as the hero arrives.
    // C: allmain.c moveloop_core; do.c goto_level
    pub(crate) fn planes_move(&mut self, events: &mut Vec<GameEvent>) {
        if self.is_waterlevel() || self.is_airlevel() {
            self.movebubbles(events);
        } else if self.level.flags.fumaroles {
            self.fumaroles(events);
        }
    }

    /// C `do_storms()`: lightning strikes from the clouds of a stormy level.
    // C: timeout.c do_storms
    pub(super) fn do_storms(&mut self, events: &mut Vec<GameEvent>) {
        // no lightning if not stormy level or too often, even then
        if !self.level.flags.stormy || self.rn2(8) != 0 {
            return;
        }
        // the number of strikes is 8-log2(nstrike)
        let mut nstrike = self.rnd(64);
        while nstrike <= 64 {
            self.lightning_strikes(events);
            if self.hero_gone() {
                return;
            }
            nstrike *= 2;
        }
        if *self.level.get_tile(self.hero_coord()) == Tile::Cloud {
            // the thunder's vibrations reach a deaf hero too
            say(events, Messages::kaboom(self.locale));
            let deafness = self.rn1(20, 30);
            self.incr_itimeout(Prop::Deaf, deafness);
            if self.gods.uinvulnerable {
                return;
            }
            self.stop_occupation(events);
            self.nomul_wake(3, true);
            self.moveloop.multi_reason = Some(MultiReason::HidingFromThunderstorm);
        } else if let Some(hears) = self.you_hear() {
            say(events, &Messages::rumbling_noise(hears, self.locale));
        }
    }

    /// One strike of `do_storms`: from a cloud, if one is found, any way.
    // C: timeout.c do_storms
    fn lightning_strikes(&mut self, events: &mut Vec<GameEvent>) {
        let mut count = 0;
        let at = loop {
            let (x, y) = (self.rnd(COLNO as u32 - 1), self.rn2(ROWNO as u32));
            let at = Coord::new_unchecked(x as usize, y as usize);
            count += 1;
            if count >= 100 {
                return;
            }
            if *self.level.get_tile(at) == Tile::Cloud {
                break at;
            }
        };
        let (dx, dy) = (self.rn2(3) as i32 - 1, self.rn2(3) as i32 - 1);
        if dx == 0 && dy == 0 {
            return;
        }
        if let Some(elec) = bz_ofs_ad(DamageType::Elec) {
            self.attack.buzzer = None; // unspecified attacker
            self.buzz(bz_m_spell(elec), 8, at, dx, dy, events);
        }
    }
}
