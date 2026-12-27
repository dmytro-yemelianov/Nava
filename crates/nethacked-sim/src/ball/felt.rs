//! What a blind hero remembers under the ball and the chain that she feels (C `u.bglyph`,
//! `u.cglyph`, `u.bc_felt`).

use nethacked_arena::ItemId;
use nethacked_dungeon::{LastSeen, Posed};
use nethacked_types::Coord;
use serde::{Deserialize, Serialize};

use super::{BCPOS_BALL, BCPOS_CHAIN, BCPOS_DIFFER, BC_BALL, BC_CHAIN};
use crate::world::SimulationWorld;

/// C `levl[x][y].glyph`: all that the map shows of a square, but the monsters.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapGlyph {
    glyph: Option<(char, u8)>,
    posed: Option<Posed>,
    saw: Option<LastSeen>,
    /// `GLYPH_INVISIBLE`.
    unseen: bool,
}

impl SimulationWorld {
    /// Picks up the glyph at `at`.
    // C: part of ball.c move_bc
    pub(super) fn glyph_under(&self, at: Coord) -> MapGlyph {
        MapGlyph {
            glyph: self.remembered_glyph(at),
            posed: self.level.posed.get(&at).copied(),
            saw: self.level.last_seen.get(&at).cloned(),
            unseen: self.level.remembered_unseen.contains(&at),
        }
    }

    /// Drops `under` at `at`: the map is as it was before she felt the ball or the chain there.
    // C: part of ball.c move_bc
    fn drop_glyph(&mut self, at: Coord, under: MapGlyph) {
        let level = &mut self.level;
        match under.glyph {
            Some(glyph) => level.remember(at, glyph, under.posed),
            None => {
                level.memory.remove(&at);
                level.posed.remove(&at);
            }
        }
        // C's `lastseentyp` stays
        let ground = level.last_seen.get(&at).and_then(|saw| saw.ground);
        let mut saw = under.saw.unwrap_or_default();
        saw.ground = saw.ground.or(ground);
        level.last_seen.insert(at, saw);
        if under.unseen {
            level.remembered_unseen.insert(at);
        } else {
            level.remembered_unseen.remove(&at);
        }
    }

    /// `move_bc`, `unplacebc_core` and `drop_ball`: where she felt the ball, its glyph is
    /// dropped; she feels it no longer.
    // C: part of ball.c move_bc, unplacebc_core
    pub(super) fn drop_ball_glyph(&mut self) {
        if self.ball_chain.bc_felt & BC_BALL != 0 {
            let under = self.ball_chain.bglyph.clone();
            self.drop_glyph(self.ball_xy(), under);
        }
        self.ball_chain.bc_felt &= !BC_BALL;
    }

    /// [`Self::drop_ball_glyph`] of the chain.
    // C: part of ball.c move_bc, unplacebc_core, drop_ball
    pub(super) fn drop_chain_glyph(&mut self) {
        if self.ball_chain.bc_felt & BC_CHAIN != 0 {
            let under = self.ball_chain.cglyph.clone();
            self.drop_glyph(self.chain_xy(), under);
        }
        self.ball_chain.bc_felt &= !BC_CHAIN;
    }

    /// The ball alone leaves its square: under it is the chain, if she knows that it is there.
    // C: part of ball.c move_bc
    pub(super) fn ball_leaves(&mut self, chain: ItemId) {
        let knows = self.ball_chain.bc_felt & (BC_BALL | BC_CHAIN) == BC_BALL | BC_CHAIN;
        match self.ball_chain.bc_order {
            BCPOS_DIFFER => self.drop_ball_glyph(),
            BCPOS_BALL if knows => self.map_object(self.ball_xy(), chain),
            BCPOS_BALL => self.drop_ball_glyph(),
            _ => {} // the chain covers it
        }
        self.ball_chain.bc_felt &= !BC_BALL;
    }

    /// The chain alone leaves its square: under it is the ball, if she knows that it is there.
    // C: part of ball.c move_bc
    pub(super) fn chain_leaves(&mut self, ball: ItemId) {
        let knows = self.ball_chain.bc_felt & (BC_BALL | BC_CHAIN) == BC_BALL | BC_CHAIN;
        match self.ball_chain.bc_order {
            BCPOS_DIFFER => self.drop_chain_glyph(),
            BCPOS_CHAIN if knows => self.map_object(self.chain_xy(), ball),
            BCPOS_CHAIN => self.drop_chain_glyph(),
            _ => {} // the ball covers it
        }
        self.ball_chain.bc_felt &= !BC_CHAIN;
    }

    /// She feels the ball or the chain at `at` only where it is first on the pile: else what
    /// was dropped on it would go with it.
    // C: part of display.c feel_location
    pub(crate) fn feels_bc(&mut self, at: Coord) {
        if !self.punished() {
            return;
        }
        let top = self.arena.items_at_floor(at).first().copied();
        for (obj, bit) in [(self.worn.uchain, BC_CHAIN), (self.worn.uball, BC_BALL)] {
            match obj.is_some() && obj == top {
                true => self.ball_chain.bc_felt |= bit,
                false => self.ball_chain.bc_felt &= !bit,
            }
        }
    }

    /// C `newsym(x, y)` of the square of the ball or the chain, for what it leaves in her memory.
    // C: part of display.c newsym
    pub(super) fn bc_newsym(&mut self, at: Coord) {
        // a hero who goes blind has not looked round yet: C's `viz_array` is of before
        let sees = match self.sees_from_vision() {
            true => self.vision.cansee.contains(at),
            false => self.cansee(at),
        };
        if sees {
            self.map_location(at);
        } else if at == self.hero_coord() {
            self.feel_location(at, &mut Vec::new());
        }
    }
}
