//! What the replay makes a world do.

use nethacked_data::ItemKindId as K;
use nethacked_types::Coord;

use crate::events::GameEvent;
use crate::question::{TeleportAfter, TeleportStage};
use crate::world::SimulationWorld;

open! {
    /// The private commands and parts of commands of a world.
    MoveAccess for SimulationWorld {
        fn first_fruit(self: &mut Self, typed: &str);
        fn level_reached(self: &mut Self);
        fn livelog_new_level(self: &mut Self);
        fn reach_mine_town(self: &mut Self);
        fn newgame_goes_on(self: &mut Self);
        fn decor_settled(self: &mut Self);
        fn schedule_goto(
            self: &mut Self,
            dlev: (i16, i16),
            utotype_flags: u32,
            pre: Option<&str>,
            post: Option<&str>
        );
        fn ask_teleport(self: &mut Self, stage: TeleportStage, after: TeleportAfter);
        fn begin_hero_action(self: &mut Self, events: &mut Vec<GameEvent>) -> (u32, u64, u32);
        fn end_hero_action(
            self: &mut Self,
            before: (u32, u64, u32),
            movement_action: bool,
            events: &mut Vec<GameEvent>
        );
        fn dolook(self: &mut Self, events: &mut Vec<GameEvent>) -> (usize, Vec<String>);
        fn findit(self: &mut Self, events: &mut Vec<GameEvent>) -> i32;
        fn pluslvl(self: &mut Self, incr: bool, events: &mut Vec<GameEvent>);
        fn polyself(self: &mut Self, psflags: i32, events: &mut Vec<GameEvent>);
        fn prorate_movement(self: &mut Self, was: &mut u32);
        fn do_reqmenu(self: &mut Self, events: &mut Vec<GameEvent>);
        fn dowizcast(self: &mut Self, otyp: K, events: &mut Vec<GameEvent>) -> bool;
        fn newuhs(self: &mut Self, incr: bool, events: &mut Vec<GameEvent>);
    }
}

/// The hero's `teleds` without flags.
pub trait JumpAccess {
    fn teleds_with_no_flags(&mut self, at: Coord, events: &mut Vec<GameEvent>);
}

impl JumpAccess for SimulationWorld {
    fn teleds_with_no_flags(&mut self, at: Coord, events: &mut Vec<GameEvent>) {
        self.teleds_by(at, crate::props::effects::Teleds::NO_FLAGS, events);
    }
}
