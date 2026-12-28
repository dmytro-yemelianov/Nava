//! What lies under the hero (C invent.c `look_here`, `dfeature_at`), as `:`
//! and the check after a step or an arrival call it (F108). Its lines are
//! messages; the window C shows of a pile is returned, for the interface.

use nethacked_arena::{ActorId, ItemId};
use nethacked_core::energy::NORMAL_SPEED;
use nethacked_data::get_patron_deity;
use nethacked_data::mondata::digests;
use nethacked_data::symbols::{cmap::S_lava, MAP_SYMS};
use nethacked_i18n::{an, t_explain, Messages};
use nethacked_types::{Alignment, BranchId, Coord, DbUnder, DoorState, Locale, Tile};

use crate::attack_state::PlnMsg;
use crate::events::GameEvent;
use crate::world::{say, SimulationWorld};
use nethacked_arena::DLevel;
use nethacked_dungeon::Stairway;
use nethacked_i18n::stairs::StairsTo;

/// C's `LOOKHERE_*` flags of `look_here`.
#[derive(Debug, Clone, Copy, Default)]
pub struct LookHere {
    /// `LOOKHERE_PICKED_SOME`: what is here is what she left of the pile.
    pub picked_some: bool,
    /// `LOOKHERE_SKIP_DFEATURE`: `describe_decor` told of the ground.
    pub skip_dfeature: bool,
}

/// C `ICE` (rm.h).
const ICE: u8 = 33;

impl SimulationWorld {
    /// `:`: the look, which takes a blind hero who can feel about her a move. The lines of its
    /// window, and the place among `events` at which it opens.
    // C: invent.c dolook, look_here
    pub(crate) fn dolook(&mut self, events: &mut Vec<GameEvent>) -> (usize, Vec<String>) {
        let shown = self.look_with_window(0, LookHere::default(), events);
        if self.blind() && (self.engulfer().is_some() || self.can_reach_floor_here()) {
            self.scheduler.hero_act(NORMAL_SPEED);
        }
        shown
    }

    /// C `look_here(obj_cnt, flags)`: `obj_cnt` is 0 for `:`, else the
    /// objects the hero stepped onto. Its lines are messages in `events`; the
    /// lines of C's window (a pile, or the engulfer's stomach) are returned.
    // C: invent.c look_here
    pub fn look_here(
        &mut self,
        obj_cnt: usize,
        flags: LookHere,
        events: &mut Vec<GameEvent>,
    ) -> Vec<String> {
        self.look_with_window(obj_cnt, flags, events).1
    }

    /// [`Self::look_here`], and the place among `events` at which its window opens.
    // C: invent.c look_here
    fn look_with_window(
        &mut self,
        obj_cnt: usize,
        flags: LookHere,
        events: &mut Vec<GameEvent>,
    ) -> (usize, Vec<String>) {
        if let Some(mon) = self.engulfer() {
            let window = self.look_inside(mon, events);
            return (events.len(), window);
        }
        let (here, loc, blind) = (self.hero_coord(), self.locale, self.blind());
        let skip_objects = self.skips_pile(obj_cnt);
        let trap = (!skip_objects).then(|| self.trap_lookat(here));
        let trap = trap.unwrap_or_default();
        let cloud = self.visible_region_at(here).filter(|_| !skip_objects);
        if let Some(reg) = cloud {
            let poison = self.reg_damg(reg) != 0;
            say(events, &Messages::cloud_is_here(poison, &trap, loc));
        } else if !trap.is_empty() {
            say(events, &Messages::there_is_here(&trap, loc));
        }
        let under = self.plight.uinwater; // C `Underwater`
        let pool = self.level.get_tile(here).is_pool() && under;
        let mut feature = self.feature_here(here).filter(|_| !pool);
        let had_feature = feature.is_some();
        feature = feature.filter(|_| !flags.skip_dfeature);
        if blind && !self.feel_floor(here, &mut feature, events) {
            return (events.len(), Vec::new());
        }
        let fbuf = feature.map(|f| Messages::there_is_here(&f, loc));
        let tile = self.level.get_tile(here);
        let sunk = tile.is_lava() || (tile.is_pool() && !under);
        let pile = self.arena.items_at_floor(here);
        if pile.is_empty() || sunk {
            events.extend(fbuf.map(|text| GameEvent::LogMessage { text }));
            self.read_engr_at(here, events); // Eric Backus
            if !skip_objects && (blind || !had_feature) {
                say(events, no_objects_here(blind, loc));
            }
        } else if skip_objects {
            events.extend(fbuf.map(|text| GameEvent::LogMessage { text }));
            self.read_engr_at(here, events); // Eric Backus
            self.skipped_pile(here, obj_cnt, flags.picked_some, events);
        } else if pile.len() == 1 {
            events.extend(fbuf.map(|text| GameEvent::LogMessage { text }));
            self.read_engr_at(here, events); // Eric Backus
            self.only_object_here(pile[0], events);
        } else {
            let (window, felt) = self.pile_window(here, fbuf, flags.picked_some);
            let at = events.len();
            if let Some(felt) = felt {
                self.feel_cockatrice(felt, false, events);
            }
            self.read_engr_at(here, events); // Eric Backus
            return (at, window);
        }
        (events.len(), Vec::new())
    }

    /// Names the one object `iid` that lies here.
    // C: part of invent.c look_here
    fn only_object_here(&mut self, iid: ItemId, events: &mut Vec<GameEvent>) {
        let (name, loc) = (self.priced_name(iid), self.locale);
        let line = match self.blind() {
            true => Messages::you_feel_here(&name, loc),
            false => Messages::you_see_here(&name, loc),
        };
        self.say_flagged(events, &line, PlnMsg::OneItemHere);
        self.feel_cockatrice(iid, false, events);
    }

    /// Whether a pile of `obj_cnt` is too big to name: the option `pile_limit`, 0 for none.
    // C: part of invent.c look_here
    pub fn skips_pile(&self, obj_cnt: usize) -> bool {
        let limit = self.options.pile_limit as usize;
        limit > 0 && obj_cnt >= limit
    }

    /// The window of the pile that the last command's `check_here` showed at the hero's feet,
    /// once: the look's lines are the command's messages, its window is the interface's.
    pub fn here_window(&mut self) -> Vec<String> {
        std::mem::take(&mut self.move_ctx.told.window)
    }

    /// `look_here`'s window of a pile: the feature, the title, the names up
    /// to the cockatrice corpse the hero feels; that corpse.
    fn pile_window(
        &mut self,
        here: Coord,
        fbuf: Option<String>,
        picked_some: bool,
    ) -> (Vec<String>, Option<ItemId>) {
        let mut window = Vec::new();
        if let Some(f) = fbuf {
            window.extend([f, String::new()]);
        }
        window.push(Messages::things_here(self.blind(), picked_some, self.locale).into());
        let felt = self.list_pile(here, &mut window);
        (window, felt)
    }

    /// `look_here`'s name of an object: C `doname_with_price`, whose `xname` observes it.
    fn priced_name(&mut self, obj: ItemId) -> String {
        self.observe_for_name(obj);
        let asked = self.asked_price(obj);
        self.with_price(obj, self.doname(obj), &asked)
    }

    /// `look_here` of a pile too big to name: how many, and the cockatrice
    /// corpse the hero feels in it.
    fn skipped_pile(
        &mut self,
        here: Coord,
        obj_cnt: usize,
        picked_some: bool,
        events: &mut Vec<GameEvent>,
    ) {
        let pile = self.arena.items_at_floor(here);
        let one = obj_cnt == 1 && self.arena.items[pile[0]].quantity == 1;
        let line = Messages::objects_here(obj_cnt, one, picked_some, self.locale);
        say(events, line);
        if let Some((_, id)) = self.felt_corpse(here) {
            let article = nethacked_i18n::objnam::Cxn {
                article: true,
                ..Default::default()
            };
            let corpse = self.corpse_xname(id, "", article);
            let stack = self.arena.items[id].quantity > 1;
            let golem = self.u_poly_when_stoned();
            let line =
                Messages::felt_cockatrice_in_pile(obj_cnt, stack, &corpse, golem, self.locale);
            say(events, &line);
            self.feel_cockatrice(id, false, events);
        }
    }

    /// The first object of the pile at `here` that the hero feels to be a
    /// cockatrice corpse (C `otmp->otyp == CORPSE && will_feel_cockatrice`).
    fn felt_corpse(&self, here: Coord) -> Option<(usize, ItemId)> {
        let pile = self.arena.items_at_floor(here);
        (pile.into_iter().enumerate()).find(|&(_, id)| self.will_feel_cockatrice(id, false))
    }

    /// `look_here`'s window of a pile: the names, up to the corpse the hero
    /// feels, which ends in "..."; that corpse.
    fn list_pile(&mut self, here: Coord, window: &mut Vec<String>) -> Option<ItemId> {
        let felt = self.felt_corpse(here);
        let ids = self.arena.items_at_floor(here);
        let n = felt.map_or(ids.len(), |(at, _)| at + 1);
        let chain = ids.first().map_or(Vec::new(), |top| self.nobj_chain(*top));
        self.telling_sexes(&chain, |w| {
            for &id in &ids[..n] {
                window.push(match felt {
                    Some((_, f)) if f == id => format!("{}...", w.doname_observe(id)),
                    _ => w.priced_name(id),
                });
            }
        });
        felt.map(|(_, id)| id)
    }

    /// `look_here` of a hero inside an engulfer: what is lying in it, and
    /// the hero among its swallowed creatures (`display_minventory` with
    /// `INCLUDE_HERO`, a window).
    // C: invent.c look_here
    fn look_inside(&mut self, mon: ActorId, events: &mut Vec<GameEvent>) -> Vec<String> {
        let (loc, blind) = (self.locale, self.blind());
        let into = self.engulfer_stomach_name(mon);
        say(events, &Messages::look_around_inside(blind, &into, loc));
        let minvent = self.minvent(mon);
        if minvent.is_empty() {
            say(events, no_objects_here(blind, loc));
            return Vec::new();
        }
        for &id in &minvent {
            self.feel_cockatrice(id, false, events);
            if self.ending.game.is_some() {
                return Vec::new();
            }
        }
        let mut window = vec![Messages::engulfer_contents(&into, blind, loc)];
        window.extend(self.minventory_lines(mon));
        window.extend(self.herself_inside(mon));
        window
    }

    /// The heading and the row of the hero in the window of what `mon`, her engulfer, has.
    // C: pickup.c query_objlist (INCLUDE_HERO)
    pub(super) fn herself_inside(&mut self, mon: ActorId) -> [String; 2] {
        let ptr = self.ruleset.monster_for_actor(&self.arena.actors[mon]);
        let heading = Messages::swallowed_creatures(ptr.is_some_and(digests), self.locale);
        [heading.into(), an(&self.self_lookat())]
    }

    /// `look_here`, blind: the hero feels for the floor. `feature` is
    /// cleared when the line already names it; false when the floor is out
    /// of reach. The engine has no air or water level (C "floating here").
    fn feel_floor(
        &mut self,
        here: Coord,
        feature: &mut Option<String>,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let loc = self.locale;
        match self.level.get_tile(here) {
            // C: dfeature starts "altar "; a high altar's does not
            Tile::Altar { .. } => say(events, Messages::try_to_feel_here(loc)),
            Tile::Ice { .. } => {
                feature.take();
                let told = self.options.mention_decor && self.move_ctx.told.prev_decor != ICE;
                if !told {
                    self.force_decor(false, events);
                }
                say(events, Messages::try_to_feel_on_it(loc));
            }
            _ if self.is_airlevel() || self.is_waterlevel() => {
                say(events, Messages::try_to_feel_floating(loc))
            }
            tile => {
                let surf = self.surface(here);
                let on = self.can_reach_floor(true).then_some(surf);
                say(events, &Messages::try_to_feel(on, loc));
                // C: a dfeature equal to `surface`, the doorway, is not repeated
                let doorway = DoorState::NoDoor;
                if matches!(tile, Tile::Door { state, .. } if *state == doorway) {
                    *feature = None;
                }
            }
        }
        let reach = self.can_reach_floor_here();
        if !reach {
            say(events, Messages::cant_reach_it(loc));
        }
        reach
    }

    /// `dfeature_at` as she sees it: ice has its thickness, and is a frozen liquid under a
    /// hallucinating hero, which every call draws.
    // C: invent.c dfeature_at; pager.c ice_descr
    pub fn feature_here(&self, c: Coord) -> Option<String> {
        if !self.level.get_tile(c).is_ice() {
            return self.dfeature_at(c);
        }
        let frozen = self.frozen_liquid(c);
        Some(Messages::seen_ice(self.ice_descr(c), frozen, self.locale))
    }

    /// C `dfeature_at(x, y, buf)`: the dungeon feature worth naming at `c`.
    // C: invent.c dfeature_at
    pub fn dfeature_at(&self, c: Coord) -> Option<String> {
        match self.level.get_tile(c) {
            Tile::Altar {
                align,
                sanctum: false,
                ..
            } => Some(self.altar_to(c, *align, false)),
            Tile::Altar {
                align,
                sanctum: true,
                ..
            } => Some(self.altar_to(c, *align, true)),
            Tile::Stairs { .. } | Tile::BranchStairs { .. } | Tile::Ladder { .. } => {
                let sway = self.stairway_at(c)?;
                Some(self.stairs_description(&sway))
            }
            // C `is_pool` names a moat "pool of water" too
            tile if tile.is_pool() => Some(t_explain("pool of water", self.locale)),
            Tile::LavaWall => Some(t_explain(MAP_SYMS[S_lava].explain, self.locale)),
            Tile::IronBars => Some(t_explain("set of iron bars", self.locale)),
            // override the door's description for an open drawbridge
            Tile::Door { .. } if self.is_drawbridge_wall(c).is_some() => {
                Some(Messages::portcullis(self.locale).into())
            }
            // C has no word for the floor under a raised drawbridge
            Tile::Drawbridge {
                open: false,
                under: DbUnder::Floor,
                ..
            } => None,
            Tile::Door { .. }
            | Tile::Drawbridge { .. }
            | Tile::Lava
            | Tile::Ice { .. }
            | Tile::Fountain { .. }
            | Tile::Throne { .. }
            | Tile::Sink { .. }
            | Tile::Grave { .. }
            | Tile::Tree { .. } => Some(self.terrain_lookat(c)),
            _ => None,
        }
    }

    /// `dfeature_at` of an altar, with `a_gname`.
    fn altar_to(&self, c: Coord, align: Alignment, high: bool) -> String {
        let god = match (align, self.pantheon_role()) {
            (Alignment::Unaligned, _) => "Moloch".to_string(),
            (_, Some(role)) => get_patron_deity(role, align).name,
            // a save that lost its role: the farlook name
            (_, None) => return self.terrain_lookat(c),
        };
        Messages::altar_to(&god, align, high, self.locale)
    }

    /// C `stairs_description(sway, outbuf, TRUE)`: what the hero knows of a stairway: the level,
    /// or the branch, it leads to when she has used it.
    // C: stairs.c stairs_description
    pub fn stairs_description(&self, sway: &Stairway) -> String {
        let top = &self.dungeon.topology;
        let (dnum, dlevel) = sway.tolev;
        let tolev = DLevel { dnum, dlevel };
        let to = if !sway.u_traversed {
            StairsTo::Unknown
        } else if dnum == self.u_uz().dnum {
            StairsTo::Level(
                match dnum == top.quest_dnum || self.single_level_branch(tolev) {
                    true => i32::from(dlevel),
                    false => self.depth(tolev),
                },
            )
        } else if self.on_first_level() && sway.up {
            let planes = [
                top.earth_level,
                top.air_level,
                top.fire_level,
                top.water_level,
            ];
            match self.hero_has_amulet() {
                false => StairsTo::OutOfDungeon,
                true if planes.contains(&tolev) => StairsTo::Planes,
                true => StairsTo::EndGame,
            }
        } else {
            StairsTo::Branch(BranchId::ALL[dnum as usize])
        };
        Messages::stairs_description(sway.isladder, sway.up, to, self.locale)
    }
}

/// C `look_here` "You %s no objects here." with "see" or "feel".
fn no_objects_here(blind: bool, loc: Locale) -> &'static str {
    match blind {
        true => Messages::feel_no_objects_here(loc),
        false => Messages::no_objects_here(loc),
    }
}
