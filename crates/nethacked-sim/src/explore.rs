//! `explore`, a command of the comfort rules (`mechanics.toml`, `[comfort]`), which C has not:
//! the hero walks by herself to the nearest place she has not looked about, step by step with
//! C's own journey, until something new is in sight. It reads only what she knows of the map,
//! and it draws nothing of its own.

use std::collections::{BTreeSet, VecDeque};

use nethacked_data::ItemKindId as K;
use nethacked_i18n::monnam::a_monnam;
use nethacked_i18n::Messages;
use nethacked_types::{Coord, ItemClass, COLNO, ROWNO};

use crate::actions::impaired::DIRS_ORD;
use crate::events::GameEvent;
use crate::monmove::flags::nodiag;
use crate::monmove::isok;
use crate::run::{UDir, DOMOVE_RUSH};
use crate::throw::closed_door;
use crate::travel::TEST_TRAV;
use crate::uhitm::Shown;
use crate::world::{say, SimulationWorld};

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
    /// C `iflags.travelcc`, which the steps overwrite: the goal of `_` stays the player's.
    travelcc: (i16, i16),
}

/// The next step, and the way it is of.
enum Way {
    Step(Coord),
    /// She stands at a closed door, and nothing else is left.
    AtDoor,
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
            travelcc: self.move_ctx.travelcc,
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
        let (step_to, hp) = (at_work.step_to, at_work.hp);
        let stopped = !self.hero_in_play()
            || self.pending.is_some()
            || self.hero_helpless()
            || self.hero_coord() != step_to
            || self.arena.actors[self.player_id].hp < hp
            || (said.iter()).any(|e| matches!(e, GameEvent::LogMessage { .. }))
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
            self.move_ctx.travelcc = ended.travelcc;
            if !self.step_asks() {
                self.end_running(true);
            }
        }
    }

    /// Sets the next step as a journey of one square, or tells that none is left.
    fn explores_further(&mut self, events: &mut Vec<GameEvent>) {
        let here = self.hero_coord();
        if let Some(at_work) = self.move_ctx.explore.as_mut() {
            at_work.stood.insert(here);
        }
        self.move_ctx.run = 8; // `test_move` keeps a journey off the traps she knows
        let to = match self.way_to_unseen(events) {
            Way::Step(to) => to,
            end => {
                let door = matches!(end, Way::AtDoor);
                say(events, Messages::nothing_to_explore(door, self.locale));
                return self.explore_ends();
            }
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

    /// Names the hostile monsters in sight that can come at her; whether there are any.
    fn tells_of_danger(&self, events: &mut Vec<GameEvent>) -> bool {
        let seen = self.hostiles_seen(true);
        let names: Vec<_> = seen
            .iter()
            .map(|&m| a_monnam(&self.monster_view(m), self.locale))
            .collect();
        if !names.is_empty() {
            let line = Messages::explore_sees(&names.join(", "), self.locale);
            say(events, &line);
        }
        !names.is_empty()
    }

    fn hostiles_seen(&self, that_walk: bool) -> Vec<nethacked_arena::ActorId> {
        let hostile = self.arena.actors.iter().filter(|&(id, m)| {
            let walks = self.mdat(id).is_some_and(|d| d.speed > 0);
            id != self.player_id
                && !m.is_dead
                && !m.is_peaceful
                && !m.is_tame
                && walks == that_walk
                && self.canseemon(m)
                && matches!(self.glyph_at(m.coord), Shown::Monster(None))
        });
        hostile.map(|(id, _)| id).collect()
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
        let mut names: Vec<String> = Vec::new();
        for at in new {
            let hidden = matches!(self.glyph_at(at), Shown::Monster(_)) || at == self.hero_coord();
            if hidden || self.is_gold_to_take(at) {
                continue;
            }
            let name = self.first_match(at);
            if !names.contains(&name) {
                names.push(name);
            }
        }
        if !names.is_empty() {
            let line = Messages::explore_finds(&names.join(", "), self.locale);
            say(events, &line);
        }
        !names.is_empty()
    }

    /// The squares where she knows of a thing, furniture, stairs, a trap or an engraving, and
    /// those a monster hides.
    fn noted_squares(&self) -> BTreeSet<Coord> {
        let all = squares().filter(|&at| match self.glyph_at(at) {
            Shown::Object(id) => self.otyp(id) != Some(K::BOULDER),
            Shown::Monster(_) => true,
            Shown::Cmap(sym) if crate::getpos::is_door(sym) => false,
            _ => at == self.hero_coord() || self.gather_locs_interesting(at),
        });
        all.collect()
    }

    fn known(&self, at: Coord) -> bool {
        self.level.seenv(at) != 0 || self.level.memory.contains_key(&at)
    }

    /// Whether a square next to `at`, which she knows, has never been in her sight.
    fn unseen_beside(&self, at: Coord) -> bool {
        let beside = DIRS_ORD.iter().filter_map(|d| {
            let (dx, dy) = d.delta();
            isok(at.x as i32 + dx as i32, at.y as i32 + dy as i32)
        });
        beside.into_iter().any(|n| !self.known(n))
    }

    /// Gold on the map that a journey may pick up: none of a shop, none out of reach.
    fn is_gold_to_take(&mut self, at: Coord) -> bool {
        let gold = match self.glyph_at(at) {
            Shown::Object(id) => {
                (self.arena.items.get(id)).is_some_and(|i| i.class == ItemClass::Coin)
            }
            _ => false,
        };
        gold && self.ruleset.mechanics.comfort.gold_at_journeys_end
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

    /// The first step to the nearest square that is worth a look: one beside squares never
    /// seen, or gold; else to the nearest closed door with such squares behind it.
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
        let slot = |at: Coord| at.x * ROWNO + at.y;
        first[slot(here)] = Some(here);
        let mut ring = VecDeque::from([here]);
        let mut door = None;
        while let Some(at) = ring.pop_front() {
            let led = first[slot(at)].unwrap_or(here);
            if at != here && self.worth_a_look(at) {
                return Way::Step(led);
            }
            if door.is_none() && self.at_unopened_door(at) {
                door = Some(led);
            }
            for dir in &DIRS_ORD[..ways] {
                let (dx, dy) = dir.delta();
                let step = (dx as i32, dy as i32);
                let Some(to) = isok(at.x as i32 + step.0, at.y as i32 + step.1) else {
                    continue;
                };
                let shut = first[slot(to)].is_some() || !self.known(to) || barred.contains(&to);
                if shut
                    || closed_door(self.level.get_tile(to))
                    || !self.test_move(at, step, TEST_TRAV, events)
                {
                    continue;
                }
                first[slot(to)] = Some(if at == here { to } else { led });
                ring.push_back(to);
            }
        }
        match door {
            Some(to) if to == here => Way::AtDoor,
            Some(to) => Way::Step(to),
            None => Way::Nowhere,
        }
    }

    fn worth_a_look(&mut self, at: Coord) -> bool {
        let stood = (self.move_ctx.explore.as_ref()).is_some_and(|e| e.stood.contains(&at));
        !stood && (self.unseen_beside(at) || self.is_gold_to_take(at))
    }

    /// Whether `at` is right before a closed door behind which she has never looked.
    fn at_unopened_door(&self, at: Coord) -> bool {
        [(0, -1), (0, 1), (-1, 0), (1, 0)].iter().any(|(dx, dy)| {
            let by = |n: i32| isok(at.x as i32 + n * dx, at.y as i32 + n * dy);
            let door = by(1).filter(|&d| self.known(d) && closed_door(self.level.get_tile(d)));
            door.is_some() && by(2).is_some_and(|beyond| !self.known(beyond))
        })
    }

    /// The boulders she knows of, the monsters in her way that are no pets, and what is beside
    /// a hostile one that stands still.
    fn squares_to_keep_off(&self) -> BTreeSet<Coord> {
        let mut off: BTreeSet<Coord> = squares()
            .filter(|&at| match self.glyph_at(at) {
                Shown::Object(id) => self.otyp(id) == Some(K::BOULDER),
                Shown::Monster(_) => {
                    let tame = self.m_at(at).is_some_and(|m| self.arena.actors[m].is_tame);
                    at != self.hero_coord() && !tame
                }
                Shown::Invisible | Shown::Warning | Shown::Posed(_) => true,
                _ => false,
            })
            .collect();
        for still in self.hostiles_seen(false) {
            let at = self.arena.actors[still].coord;
            let beside = DIRS_ORD.iter().filter_map(|d| {
                let (dx, dy) = d.delta();
                isok(at.x as i32 + dx as i32, at.y as i32 + dy as i32)
            });
            off.extend(beside);
        }
        off
    }
}

/// Every square of a level, column 0 left out as in C.
fn squares() -> impl Iterator<Item = Coord> {
    (1..COLNO).flat_map(|x| (0..ROWNO).map(move |y| Coord::new_unchecked(x, y)))
}
