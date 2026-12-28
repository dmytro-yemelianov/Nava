//! The drawbridge goes up and down (dbridge.c `close_drawbridge`,
//! `open_drawbridge`).

use nethacked_dungeon::W_NONDIGGABLE;
use nethacked_i18n::{BridgeSound, Messages};
use nethacked_types::{Coord, DbDir, DoorState, Tile};

use super::entity::{BridgeMove, Occupants};
use crate::events::GameEvent;
use crate::props::effects::dist2;
use crate::question::{AfterDrown, PendingQuestion};
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// Raises the drawbridge whose span is at `at`.
    // C: dbridge.c close_drawbridge
    pub(crate) fn close_drawbridge(&mut self, at: Coord, events: &mut Vec<GameEvent>) {
        let Tile::Drawbridge { dir, under, .. } = *self.level.get_tile(at) else {
            return;
        };
        if !matches!(self.level.get_tile(at), Tile::Drawbridge { open: true, .. }) {
            return;
        }
        let (wall, hero) = (self.wall_for_db(at), self.hero_coord());
        let along = (hero.x == at.x || hero.y == at.y) && !self.plight.uinwater;
        let coming = along || dist2(wall, hero) < dist2(at, hero);
        self.bridge_seen_moving(at, wall, (true, coming), events);
        let view = self.viz_array();
        let open = false;
        self.level
            .set_tile(at, Tile::Drawbridge { open, dir, under });
        self.level.set_tile(wall, Tile::DrawbridgeWall);
        let horizontal = matches!(dir, DbDir::North | DbDir::South);
        self.level.sq.entry(wall).or_default().horizontal = horizontal;
        self.level.set_wall_info(wall, W_NONDIGGABLE);
        self.viz_array_stands(view);
        self.do_occupants(BridgeMove::new(at, wall, true), events);
    }

    /// The bridge is up: what lay on its two squares is gone.
    // C: part of dbridge.c close_drawbridge
    fn bridge_is_up(&mut self, at: Coord, wall: Coord, events: &mut Vec<GameEvent>) {
        if !self.arena.items_at_floor(at).is_empty() && !self.deaf() {
            if let Some(you) = self.you_hear() {
                let line = Messages::bridge_sound(you, BridgeSound::Smashing, self.locale);
                say(events, &line);
            }
        }
        self.revive_nasty(at, None, events);
        self.revive_nasty(wall, None, events);
        self.delallobj(at, events);
        self.delallobj(wall, events);
        self.clear_bridge_squares(at, wall, events);
        self.block_point(wall); // vision
    }

    /// Lowers the drawbridge whose span is at `at`.
    // C: dbridge.c open_drawbridge
    pub(crate) fn open_drawbridge(&mut self, at: Coord, events: &mut Vec<GameEvent>) {
        let Tile::Drawbridge { open, dir, under } = *self.level.get_tile(at) else {
            return;
        };
        if open {
            return;
        }
        let (wall, hero) = (self.wall_for_db(at), self.hero_coord());
        let coming = dist2(wall, hero) >= dist2(at, hero);
        self.bridge_seen_moving(at, wall, (false, coming), events);
        let view = self.viz_array();
        let open = true;
        self.level
            .set_tile(at, Tile::Drawbridge { open, dir, under });
        let (state, trapped) = (DoorState::NoDoor, false);
        self.level.set_tile(wall, Tile::Door { state, trapped });
        self.level.set_wall_info(wall, 0); // one field with C's doormask
        self.viz_array_stands(view);
        self.do_occupants(BridgeMove::new(at, wall, false), events);
    }

    /// The bridge is down: what lay under it is gone.
    // C: part of dbridge.c open_drawbridge
    fn bridge_is_down(&mut self, at: Coord, wall: Coord, events: &mut Vec<GameEvent>) {
        self.revive_nasty(at, None, events);
        self.delallobj(at, events);
        self.clear_bridge_squares(at, wall, events);
        self.unblock_point(wall); // vision
        if self.Is_stronghold() {
            self.plight.uevent.uopened_dbridge = true;
        }
    }

    /// The line of a bridge that goes `up` or down, `coming` or going, or
    /// what is heard of it.
    // C: part of dbridge.c close_drawbridge, open_drawbridge
    fn bridge_seen_moving(
        &self,
        at: Coord,
        wall: Coord,
        (up, coming): (bool, bool),
        events: &mut Vec<GameEvent>,
    ) {
        if self.cansee(at) || self.cansee(wall) {
            let line = Messages::bridge_moves(self.you_see(), up, coming, self.locale);
            say(events, &line);
        } else if let Some(you) = self.you_hear() {
            let sound = match up {
                true => BridgeSound::Raised,
                false => BridgeSound::Lowered,
            };
            say(events, &Messages::bridge_sound(you, sound, self.locale));
        }
    }

    /// Who is on the bridge, then who is under its portcullis, then the rest.
    // C: part of dbridge.c close_drawbridge, open_drawbridge
    fn do_occupants(&mut self, bridge: BridgeMove, events: &mut Vec<GameEvent>) {
        let mut occ = Occupants::default();
        self.set_entity(bridge.at, &mut occ, 0);
        self.set_entity(bridge.wall, &mut occ, 1);
        self.do_entity(&mut occ, 0, events); // do set_entity after first
        self.occupants_go_on(bridge, occ, events);
    }

    /// The bridge moves on once the hero who drowned under it told where she teleports.
    // C: part of dbridge.c close_drawbridge, open_drawbridge
    pub(crate) fn bridge_goes_on(&mut self, bridge: BridgeMove, events: &mut Vec<GameEvent>) {
        let occ = self.occupants_of(&bridge);
        self.occupants_go_on(bridge, occ, events);
    }

    /// What is left of [`Self::do_occupants`]. C is inside `getpos` while `drown` waits:
    /// the question keeps the rest, and the answer comes back here.
    // C: part of dbridge.c close_drawbridge, open_drawbridge
    fn occupants_go_on(
        &mut self,
        mut bridge: BridgeMove,
        mut occ: Occupants,
        events: &mut Vec<GameEvent>,
    ) {
        let (at, wall) = (bridge.at, bridge.wall);
        loop {
            if self.ending.game.is_some() {
                return; // C does not come back from the hero's death
            }
            if self.drown_waits() {
                if let Some(PendingQuestion::Position(q)) = &mut self.pending {
                    bridge.keep(occ);
                    q.after_drown = Some(AfterDrown::Bridge(bridge));
                }
                return;
            }
            if let Some(one) = occ.waiting.pop() {
                self.after_the_other(&mut occ, one, events);
            } else if !bridge.second {
                bridge.second = true;
                self.set_entity(wall, &mut occ, 1); // do_entity for worm tails
                self.do_entity(&mut occ, 1, events);
            } else {
                break;
            }
        }
        match bridge.up {
            true => self.bridge_is_up(at, wall, events),
            false => self.bridge_is_down(at, wall, events),
        }
    }

    /// The traps and the engravings of the bridge's two squares are gone.
    // C: part of dbridge.c close_drawbridge, open_drawbridge, destroy_drawbridge
    pub(super) fn clear_bridge_squares(
        &mut self,
        at: Coord,
        wall: Coord,
        events: &mut Vec<GameEvent>,
    ) {
        for c in [at, wall] {
            if self.level.traps.contains_key(&c) {
                self.deltrap(c, events);
            }
        }
        for c in [at, wall] {
            self.level.remove_engraving(c);
        }
    }

    /// C `delallobj(x, y)`: the bridge destroys all objects at `at`.
    // C: invent.c delallobj
    pub(crate) fn delallobj(&mut self, at: Coord, events: &mut Vec<GameEvent>) {
        for otmp in self.arena.items_at_floor(at) {
            if self.worn.uball == Some(otmp) {
                self.unpunish(events);
            }
            // the chain may be gone with it, or stays
            if self.worn.uchain == Some(otmp) || !self.arena.items.contains_key(otmp) {
                continue;
            }
            self.delobj(otmp, events);
        }
    }
}
