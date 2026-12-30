//! `explore`, a command of the comfort rules (`mechanics.toml`, `[comfort]`), which C has not:
//! the hero walks by herself to the nearest place she has not looked about, step by step with
//! C's own journey, until something new is in sight. It reads only what she knows of the map,
//! and it draws nothing of its own.

use std::collections::{BTreeSet, VecDeque};

use nethacked_arena::ActorId;
use nethacked_data::mondata::notake;
use nethacked_data::symbols::cmap::*;
use nethacked_data::ItemKindId as K;
use nethacked_dungeon::room::NO_ROOM;
use nethacked_dungeon::Posed;
use nethacked_i18n::Messages;
use nethacked_types::{Coord, ItemClass, COLNO, ROWNO};

use crate::actions::impaired::DIRS_ORD;
use crate::events::GameEvent;
use crate::getpos::is_door;
use crate::monmove::flags::nodiag;
use crate::monmove::isok;
use crate::run::{UDir, DOMOVE_RUSH};
use crate::travel::TEST_TRAV;
use crate::uhitm::Shown;
use crate::world::{say, SimulationWorld};

mod danger;
mod left;

/// The command at work: what it goes by from step to step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Exploring {
    /// The square of the step in hand.
    step_to: Coord,
    /// The squares she has stood on: no goal again.
    stood: BTreeSet<Coord>,
    /// Where she knew of a thing or a place as the command began.
    known: BTreeSet<Coord>,
    hp: u32,
    /// C `iflags.travelcc` and `u.tx`, `u.ty`, which the steps overwrite: the goal of `_`
    /// stays the player's.
    goal: Goal,
    /// The lines of the steps that do not stop her: of a pet she has changed places with.
    passing: usize,
    /// The hostile monsters she knows of.
    foes: Vec<ActorId>,
    /// How often in a row a pet has kept her from her step.
    waits: usize,
    /// The goods of a shop have been told of.
    goods: bool,
}

/// So many steps farther than the nearest unseen square she still goes for gold first.
const GOLD_FARTHER: usize = 6;

type Goal = ((i16, i16), (i16, i16));

/// The next step, and the way it is of.
enum Way {
    Step(Coord),
    /// She stands at a closed door, and nothing else is left.
    AtDoor(Coord),
    /// Nothing is left, which the search has told.
    Nowhere,
}

impl SimulationWorld {
    /// The command: its first step is here, those after it in `domove_turns`.
    pub(crate) fn explore(&mut self, u: &mut UDir, events: &mut Vec<GameEvent>) {
        if !self.ruleset.mechanics.comfort.explore {
            say(events, Messages::no_explore_in_these_rules(self.locale));
            return self.reset_cmd_vars();
        }
        if self.in_no_state_to_explore() {
            say(events, Messages::no_state_to_explore(self.locale));
            return self.reset_cmd_vars();
        }
        if self.tells_of_danger(events) {
            return self.reset_cmd_vars();
        }
        let here = self.hero_coord();
        self.move_ctx.explore = Some(Box::new(Exploring {
            step_to: here,
            stood: BTreeSet::new(),
            known: self.noted_squares(),
            hp: self.arena.actors[self.player_id].hp,
            goal: (
                self.move_ctx.travelcc,
                (self.hero_rooms.tx, self.hero_rooms.ty),
            ),
            passing: 0,
            foes: self.hostiles_seen(),
            waits: 0,
            goods: false,
        }));
        self.explores_further(events);
        if self.move_ctx.explore.is_some() {
            self.domove_u(u, events);
        }
    }

    /// Between two steps: the command goes on, or ends. `said`: all its lines so far.
    pub(crate) fn explore_on(&mut self, said: &mut Vec<GameEvent>) {
        let Some(at_work) = self.move_ctx.explore.as_deref() else {
            return;
        };
        let (step_to, hp, passing) = (at_work.step_to, at_work.hp, at_work.passing);
        let lines = |e: &&GameEvent| matches!(e, GameEvent::LogMessage { .. });
        let told = said
            .iter()
            .filter(lines)
            .filter(|e| !self.is_only_heard(e))
            .count()
            > passing;
        let stopped = !self.hero_in_play()
            || self.pending.is_some()
            || self.hero_helpless()
            || self.hero_coord() != step_to
            || self.arena.actors[self.player_id].hp < hp
            || told
            || self.in_no_state_to_explore();
        // what is in sight is told even when something else has stopped her
        let sees = self.hero_in_play() && self.pending.is_none() && self.tells_what_is_new(said);
        if stopped || sees {
            return self.explore_ends();
        }
        self.explores_further(said);
    }

    fn explore_ends(&mut self) {
        if let Some(ended) = self.move_ctx.explore.take() {
            self.move_ctx.travelcc = ended.goal.0;
            (self.hero_rooms.tx, self.hero_rooms.ty) = ended.goal.1;
            if !self.step_asks() {
                self.end_running(true);
            }
        }
    }

    /// She leaves the level, and the goal of the player's journey with it.
    pub(crate) fn explore_forgets_goal(&mut self) {
        if let Some(at_work) = self.move_ctx.explore.as_mut() {
            at_work.goal.0 = (0, 0);
        }
    }

    /// Sets the next step as a journey of one square, or tells that none is left.
    fn explores_further(&mut self, events: &mut Vec<GameEvent>) {
        let here = self.hero_coord();
        if let Some(at_work) = self.move_ctx.explore.as_mut() {
            if at_work.stood.insert(here) {
                at_work.waits = 0;
            }
        }
        self.move_ctx.run = 8; // `test_move` keeps a journey off the traps she knows
        let to = match self.way_to_unseen(events) {
            Way::Step(to) => to,
            Way::AtDoor(door) => {
                let place = self.place_from_her(door);
                say(
                    events,
                    &Messages::only_doors_to_explore(&place, self.locale),
                );
                return self.explore_ends();
            }
            Way::Nowhere => return self.explore_ends(),
        };
        if let Some(at_work) = self.move_ctx.explore.as_mut() {
            at_work.step_to = to;
        }
        (self.hero_rooms.tx, self.hero_rooms.ty) = (to.x as i16, to.y as i16);
        let ctx = &mut self.move_ctx;
        (ctx.travel, ctx.travel1, ctx.nopick) = (true, true, true);
        (ctx.mv, ctx.journey) = (true, true);
        ctx.domove_attempting |= DOMOVE_RUSH;
        self.moveloop.multi = COLNO as u32;
    }

    fn in_no_state_to_explore(&self) -> bool {
        let held = self.plight.ustuck.is_some() || self.plight.utrap != 0;
        let senses = self.blind() || self.hallucination() || self.stunned() || self.confusion();
        senses || held || self.plight.uswallow || self.plight.uinwater
    }

    /// Tells of a danger, or else of the things and places that have come into sight.
    fn tells_what_is_new(&mut self, events: &mut Vec<GameEvent>) -> bool {
        if self.tells_of_danger(events) {
            return true;
        }
        let now = self.noted_squares();
        let Some(at_work) = self.move_ctx.explore.as_mut() else {
            return false;
        };
        let new: Vec<Coord> = now.difference(&at_work.known).copied().collect();
        at_work.known.extend(&new);
        let mut goods = std::mem::take(&mut at_work.goods);
        let mut found: Vec<String> = Vec::new();
        for at in new {
            let creature = matches!(
                self.glyph_at(at),
                Shown::Monster(_) | Shown::Invisible | Shown::Warning
            );
            if creature || at == self.hero_coord() || self.is_gold_to_take(at) {
                continue;
            }
            let thing = if self.costly_spot(at) {
                if std::mem::replace(&mut goods, true) || self.was_in_shop(at) {
                    continue;
                }
                Messages::goods_of_a_shop(self.locale).to_string()
            } else {
                self.first_match(at)
            };
            if !found.contains(&thing) {
                found.push(thing);
            }
        }
        if let Some(at_work) = self.move_ctx.explore.as_mut() {
            at_work.goods = goods;
        }
        if !found.is_empty() {
            let line = Messages::explore_finds(&found.join(", "), self.locale);
            say(events, &line);
        }
        !found.is_empty()
    }

    /// The squares where she knows of a thing, furniture, stairs, a trap or an engraving, and
    /// those a monster hides.
    fn noted_squares(&self) -> BTreeSet<Coord> {
        let all = squares().filter(|&at| match self.glyph_at(at) {
            Shown::Object(id) => self.otyp(id) != Some(K::BOULDER),
            Shown::Monster(_) => true,
            Shown::Cmap(sym) if is_door(sym) || sym == S_ice => false,
            Shown::Posed(Posed::Furniture(sym)) if is_door(sym as usize) => false,
            Shown::Posed(posed) if poses_as(posed, K::BOULDER) => false,
            _ => at == self.hero_coord() || self.gather_locs_interesting(at),
        });
        all.collect()
    }

    fn known(&self, at: Coord) -> bool {
        self.level.seenv(at) != 0 || self.level.memory.contains_key(&at)
    }

    /// Whether a square next to `at`, which she knows, has never been in her sight.
    fn unseen_beside(&self, at: Coord) -> bool {
        beside(at).any(|n| !self.known(n))
    }

    /// Gold on the map that a journey may pick up: none of a shop, none out of reach.
    fn is_gold_to_take(&mut self, at: Coord) -> bool {
        let gold = match self.glyph_at(at) {
            Shown::Object(id) => {
                (self.arena.items.get(id)).is_some_and(|i| i.class == ItemClass::Coin)
            }
            Shown::Posed(posed) => poses_as(posed, K::GOLD_PIECE),
            _ => false,
        };
        let able = !self.youmonst_data().is_some_and(notake);
        gold && able
            && self.ruleset.mechanics.comfort.gold_at_journeys_end
            && !self.levitation()
            && !self.costly_spot(at)
    }

    /// The gold where a journey of the comfort rules has come to its end.
    pub(crate) fn gold_of_journey(&mut self) -> Vec<(nethacked_arena::ItemId, u32)> {
        let here = self.hero_coord();
        let goal = (self.hero_rooms.tx, self.hero_rooms.ty);
        let ends = self.move_ctx.journey && goal == (here.x as i16, here.y as i16);
        let takes = ends
            && self.ruleset.mechanics.comfort.gold_at_journeys_end
            && !self.plight.uswallow
            && self.can_reach_floor_here()
            && !self.sunk_at(here)
            && !self.youmonst_data().is_some_and(notake)
            && !self.costly_spot(here);
        if !takes {
            return Vec::new();
        }
        let pile = self.arena.items_at_floor(here).into_iter();
        let coins = pile.filter_map(|id| {
            let item = &self.arena.items[id];
            (item.class == ItemClass::Coin).then_some((id, item.quantity))
        });
        coins.collect()
    }

    /// Whether `at` is in a shop that she has been in: she has seen its goods.
    fn was_in_shop(&mut self, at: Coord) -> bool {
        let room = self.inside_shop(at);
        let keeper = (room != NO_ROOM).then(|| self.shop_keeper(room)).flatten();
        let shop = keeper.and_then(|mon| self.eshk(mon));
        shop.is_some_and(|e| e.visitct > 0)
    }

    /// The first step to the nearest square that is worth a look: one beside squares never
    /// seen, or gold, which may be a little farther; else to the nearest closed door with such squares behind it.
    fn way_to_unseen(&mut self, events: &mut Vec<GameEvent>) -> Way {
        let here = self.hero_coord();
        let barred = self.squares_to_keep_off();
        let ways = if self.youmonst_data().is_some_and(nodiag) {
            4
        } else {
            8
        };
        // the first step that led to each square
        let mut first: Vec<Option<Coord>> = vec![None; COLNO * ROWNO];
        let mut steps = vec![0; COLNO * ROWNO];
        let slot = |at: Coord| at.x * ROWNO + at.y;
        first[slot(here)] = Some(here);
        let mut ring = VecDeque::from([here]);
        let (mut door, mut look) = (None, None);
        while let Some(at) = ring.pop_front() {
            let led = first[slot(at)].unwrap_or(here);
            let far = steps[slot(at)];
            if let Some((step, _)) = look.filter(|&(_, near)| far > near + GOLD_FARTHER) {
                return Way::Step(step);
            }
            if at != here && self.is_gold_to_take(at) && !self.has_stood(at) {
                return Way::Step(led);
            }
            if look.is_none() && at != here && self.worth_a_look(at) {
                look = Some((led, far));
            }
            if door.is_none() {
                door = self.unopened_door_at(at).map(|door| (led, door));
            }
            for dir in &DIRS_ORD[..ways] {
                let (dx, dy) = dir.delta();
                let step = (dx as i32, dy as i32);
                let Some(to) = isok(at.x as i32 + step.0, at.y as i32 + step.1) else {
                    continue;
                };
                let shut = first[slot(to)].is_some() || !self.known(to) || barred.contains(&to);
                if shut || !self.shown_open(to) || !self.test_move(at, step, TEST_TRAV, events) {
                    continue;
                }
                first[slot(to)] = Some(if at == here { to } else { led });
                steps[slot(to)] = far + 1;
                ring.push_back(to);
            }
        }
        match (look, door) {
            (Some((to, _)), _) => Way::Step(to),
            (None, Some((to, door))) if to == here => Way::AtDoor(door),
            (None, Some((to, _))) => Way::Step(to),
            (None, None) => {
                self.tells_what_is_left(&barred, |at| first[slot(at)].is_some(), events);
                Way::Nowhere
            }
        }
    }

    fn has_stood(&self, at: Coord) -> bool {
        (self.move_ctx.explore.as_ref()).is_some_and(|e| e.stood.contains(&at))
    }

    fn worth_a_look(&mut self, at: Coord) -> bool {
        !self.has_stood(at) && self.unseen_beside(at) && !self.was_in_shop(at)
    }

    /// The ground at `at` as the map shows it, a mimic's part among it: what has changed out of
    /// her sight she does not know. None where she remembers no ground.
    fn shown_ground(&self, at: Coord) -> Option<usize> {
        match self.glyph_at(at) {
            Shown::Posed(Posed::Furniture(sym)) => Some(sym as usize),
            _ if self.cansee(at) => Some(self.terrain_sym(at)),
            _ => {
                let ground = self.level.last_seen.get(&at)?.ground.as_ref()?;
                Some(ground.sym as usize)
            }
        }
    }

    /// Whether the map shows ground at `at` that she can walk: no rock, whatever her form can
    /// pass, and no water or lava, however she would cross it.
    #[allow(non_upper_case_globals)] // C's names of the symbols
    fn shown_open(&self, at: Coord) -> bool {
        self.shown_ground(at).is_some_and(|sym| {
            let shut = matches!(
                sym,
                S_vcdoor | S_hcdoor | S_vcdbridge | S_hcdbridge | S_tree | S_bars
            );
            let deep = matches!(sym, S_pool | S_water | S_lava | S_lavawall);
            !(S_stone..=S_trwall).contains(&sym) && !shut && !deep
        })
    }

    fn shown_closed_door(&self, at: Coord) -> bool {
        self.shown_ground(at)
            .is_some_and(|sym| sym == S_vcdoor || sym == S_hcdoor)
    }

    /// The closed door right by `at` behind which she has never looked.
    fn unopened_door_at(&self, at: Coord) -> Option<Coord> {
        [(0, -1), (0, 1), (-1, 0), (1, 0)]
            .iter()
            .find_map(|(dx, dy)| {
                let by = |n: i32| isok(at.x as i32 + n * dx, at.y as i32 + n * dy);
                let door = by(1).filter(|&d| self.known(d) && self.shown_closed_door(d));
                door.filter(|_| by(2).is_some_and(|beyond| !self.known(beyond)))
            })
    }

    /// The boulders she knows of, clouds of gas and steam, the monsters in her way but for pets that can
    /// change places with her, and what is beside a hostile one that stands still.
    #[allow(non_upper_case_globals)] // C's names of the symbols
    fn squares_to_keep_off(&self) -> BTreeSet<Coord> {
        let in_cloud = self.cloud_glyph_at(self.hero_coord()).is_some();
        let mut off: BTreeSet<Coord> = squares()
            .filter(|&at| match self.glyph_at(at) {
                Shown::Object(id) => self.otyp(id) == Some(K::BOULDER),
                Shown::Monster(_) => {
                    let gives_way = self.m_at(at).is_some_and(|m| {
                        let m = &self.arena.actors[m];
                        m.is_tame && !m.mon.mtrapped
                    });
                    at != self.hero_coord() && !gives_way
                }
                Shown::Invisible | Shown::Warning => true,
                Shown::Posed(posed) => poses_as(posed, K::BOULDER),
                Shown::Cmap(S_poisoncloud) => true,
                Shown::Cmap(S_cloud) => !in_cloud && self.cloud_glyph_at(at).is_some(),
                _ => false,
            })
            .collect();
        for foe in self.hostiles_seen() {
            if self.stands_still(foe) {
                off.extend(beside(self.arena.actors[foe].coord));
            }
        }
        off
    }
}

fn poses_as(posed: Posed, kind: K) -> bool {
    let played = u32::from(kind.obj_index().c_otyp());
    matches!(posed, Posed::Object { otyp, .. } if otyp == played)
}

/// The squares next to `at`.
fn beside(at: Coord) -> impl Iterator<Item = Coord> {
    DIRS_ORD.iter().filter_map(move |d| {
        let (dx, dy) = d.delta();
        isok(at.x as i32 + dx as i32, at.y as i32 + dy as i32)
    })
}

/// Every square of a level, column 0 left out as in C.
fn squares() -> impl Iterator<Item = Coord> {
    (1..COLNO).flat_map(|x| (0..ROWNO).map(move |y| Coord::new_unchecked(x, y)))
}
