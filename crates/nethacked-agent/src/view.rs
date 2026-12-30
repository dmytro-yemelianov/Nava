//! What a frontend reads of the game, in the hero's terms: no method gives out the world,
//! the arena or an engine id.

use nethacked_i18n::{JourneyShort, Messages};
use nethacked_sim::question::{MagicAsk, PendingQuestion, PositionPurpose};
use nethacked_sim::{ActionAst, Coord, Unreached, COST_CONTENTS};
use nethacked_types::Locale;

use crate::command::Command;
use crate::naming::InventoryRow;
use crate::screen::Screen;
use crate::session::AgentSession;

/// A row of the pack with what a shopkeeper is owed for it.
#[derive(Debug, Clone)]
pub struct PackRow {
    pub row: InventoryRow,
    /// The price of an unpaid object with what it holds; none for a paid one, a heading
    /// and the purse.
    pub unpaid_cost: Option<i64>,
}

/// A borrowed look at a session's game ([`AgentSession::view`]).
#[derive(Clone, Copy)]
pub struct View<'a> {
    session: &'a AgentSession,
}

impl AgentSession {
    /// What a frontend may read of the game.
    pub fn view(&self) -> View<'_> {
        View { session: self }
    }
}

impl<'a> View<'a> {
    /// The hero among the actors of the events.
    pub fn hero_id(self) -> nethacked_arena::ActorId {
        self.session.world().player_id
    }

    /// The level the hero is on, to tell one from another.
    pub fn level_key(self) -> String {
        let world = self.session.world();
        format!("{:?} {}", world.current_branch, world.depth)
    }

    /// Whether the engine waits on the square of a journey, as after `^A` of one.
    pub fn asks_travel_goal(self) -> bool {
        let pending = &self.session.world().pending;
        matches!(pending, Some(PendingQuestion::Position(q)) if q.purpose == PositionPurpose::Travel)
    }

    /// Whether the engine waits on C's list of known spells, which only shows: leaving it
    /// loses nothing.
    pub fn shows_spells(self) -> bool {
        let pending = &self.session.world().pending;
        matches!(pending, Some(PendingQuestion::Magic(q)) if q.ask == MagicAsk::SpellList)
    }

    /// Where `cmd` goes on a journey that asks nothing: `retravel`, or `^A` of a journey.
    pub fn journey_goal(self, cmd: &Command) -> Option<Coord> {
        let world = self.session.world();
        // C isok: x >= 1; unset is (0, 0) or (-1, -1)
        let cached = || {
            let (x, y) = world.move_ctx.travelcc;
            (x > 0).then(|| Coord::new_unchecked(x as usize, y as usize))
        };
        match cmd {
            Command::Retravel => cached(),
            Command::Repeat => match world.repeated_action() {
                Some(&ActionAst::Travel(at)) => Some(at),
                Some(ActionAst::Retravel) => cached(),
                _ => None,
            },
            _ => None,
        }
    }

    /// Why a journey to `to` ended short, as far as she knows: a monster beside her comes
    /// before what the map tells of the square.
    pub fn why_short(self, to: Coord) -> String {
        let world = self.session.world();
        let foes = world.hostiles_in_sight();
        let foes = foes.as_deref();
        let beside = foes.filter(|_| world.hostile_beside());
        let traps = world.level.traps.values().any(|trap| trap.tseen);
        let why = match (beside, world.why_unreached(to)) {
            (Some(who), _) => JourneyShort::Foes(who),
            (None, Some(Unreached::Wall)) => JourneyShort::Wall,
            (None, Some(Unreached::Rock)) => JourneyShort::Rock,
            (None, Some(Unreached::Unseen)) => JourneyShort::Unseen,
            (None, Some(Unreached::NoWay)) if traps => JourneyShort::NoWayButTraps,
            (None, Some(Unreached::NoWay)) => JourneyShort::NoWay,
            (None, None) => foes.map_or(JourneyShort::Unknown, JourneyShort::Foes),
        };
        Messages::journey_short(why, world.locale)
    }

    pub fn hero_coord(self) -> Coord {
        self.session.world().hero_coord()
    }

    /// Her name; empty without a hero.
    pub fn hero_name(self) -> &'a str {
        let w = self.session.world();
        w.arena.actors.get(w.player_id).map_or("", |p| &p.name)
    }

    /// The name of her role, as C's `urole.name.m`.
    pub fn role_name(self) -> &'static str {
        self.session.world().role_name()
    }

    pub fn nutrition(self) -> i32 {
        self.session.world().player_nutrition
    }

    pub fn turn(self) -> u64 {
        self.session.world().scheduler.turn
    }

    /// The gold in her purse.
    pub fn purse(self) -> u32 {
        self.session.world().player_gold
    }

    pub fn locale(self) -> Locale {
        self.session.world().locale
    }

    /// Whether the game has ended.
    pub fn game_over(self) -> bool {
        self.session.world().game_end().is_some()
    }

    /// Whether C's "Die?" waits for its answer.
    pub fn asks_die(self) -> bool {
        self.session.world().asks_die()
    }

    /// Whether she is dead. While "Die?" waits she may still live (C `end.c done`).
    pub fn is_dead(self) -> bool {
        let w = self.session.world();
        !w.asks_die() && w.arena.actors.get(w.player_id).is_none_or(|p| p.is_dead)
    }

    /// Whether the game is in explore mode (C `discover`).
    pub fn discover(self) -> bool {
        self.session.world().discover()
    }

    /// C `statuslines`: how many lines the status has.
    pub fn statuslines(self) -> u8 {
        self.session.world().options.screen.statuslines
    }

    /// C `perminv_mode` where `perm_invent` asks for the window; none without it.
    pub fn pack_window(self) -> Option<u8> {
        self.session.world().options.screen.pack_window()
    }

    /// The id of the rule pack (`vanilla` or a pack's).
    pub fn ruleset_id(self) -> &'a str {
        &self.session.world().ruleset_ref.id
    }

    pub fn ruleset_hash(self) -> &'a str {
        &self.session.world().ruleset_ref.hash
    }

    /// The map as the hero sees and remembers it.
    pub fn map(self) -> Screen {
        self.session.screen()
    }

    /// The number of the level as the status line shows it.
    pub fn shown_level(self) -> i32 {
        self.session.world().shown_level()
    }

    /// The pack's rows in the order of the list, each with what is owed for it.
    pub fn pack(self) -> Vec<PackRow> {
        let w = self.session.world();
        let ids = w.invent();
        let owed = |row: &InventoryRow| {
            let Some(index) = row.index else {
                return Some(None);
            };
            let id = *ids.get(index)?;
            let item = w.arena.items.get(id)?;
            Some(item.obj.unpaid.then(|| w.unpaid_cost(id, COST_CONTENTS)))
        };
        let rows = self.session.inventory_rows().into_iter();
        rows.filter_map(|row| {
            let unpaid_cost = owed(&row)?;
            Some(PackRow { row, unpaid_cost })
        })
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_tells_the_hero() {
        let s = AgentSession::new(42).unwrap();
        let view = s.view();
        let w = s.world();
        assert_eq!(view.hero_coord(), w.hero_coord());
        assert_eq!(view.turn(), 1);
        assert_eq!(view.purse(), w.player_gold);
        assert_eq!(view.ruleset_id(), "vanilla");
        assert!(!view.game_over() && !view.asks_die() && !view.is_dead());
        assert!(view.pack().iter().all(|p| p.unpaid_cost.is_none()));
        assert_eq!(view.pack().len(), s.inventory_rows().len());
    }
}
