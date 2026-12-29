//! The commands of an object's menu that want a direction: they wait in the question for it.

use nethacked_arena::ItemId;
use nethacked_core::{ActionAst, GoldUse, Reply};
use nethacked_data::WandDir;
use nethacked_i18n::Messages;
use nethacked_types::Direction;

use crate::actions::equipment::resolve_item_def;
use crate::cmdq::{Cq, Queued};
use crate::events::GameEvent;
use crate::question::way_of;
use crate::world::SimulationWorld;

/// The energy of a zap: the engine does not read it.
const ZAP_ENERGY: u32 = 6;

impl SimulationWorld {
    /// `action` waits for its way.
    pub(super) fn ask_way(&mut self, action: ActionAst) {
        let prompt = Messages::in_what_direction(self.locale).to_string();
        self.ask_queued_aim(prompt, action);
    }

    /// `getdir`'s answer for the waiting command. A zap goes on without a way: the wand's
    /// charge is spent, and it may explode.
    // C: part of `throw_obj` (dothrow.c); part of `dozap` (zap.c); cmd.c getdir
    pub(crate) fn queued_aim(
        &mut self,
        mut action: ActionAst,
        reply: Reply,
        events: &mut Vec<GameEvent>,
    ) {
        let way = match &reply {
            Reply::Text(key) => {
                let way = way_of(key);
                if way.is_none() {
                    self.no_direction(key, false, events);
                }
                way
            }
            _ => None,
        };
        match (&mut action, way) {
            (&mut ActionAst::ZapSelectedWand { item_index, .. }, None) => {
                action = ActionAst::ZapNowhere { item_index };
            }
            (_, None) => return self.command_failed(),
            (
                ActionAst::Throw { dir, .. } | ActionAst::Gold(GoldUse::Throw { dir, .. }),
                Some(way),
            ) => *dir = Some(way),
            (ActionAst::Fire(dir) | ActionAst::ZapSelectedWand { dir, .. }, Some(way)) => {
                *dir = way;
            }
            _ => {}
        }
        self.queue_action(action);
    }

    /// `f`: what helps her fire comes before she says where.
    // C: dothrow.c dofire
    pub(crate) fn fire_deed(&mut self, events: &mut Vec<GameEvent>) {
        if !self.ok_to_throw(events) {
            return;
        }
        let fire = ActionAst::Fire(Direction::None);
        if self.fire_applies().is_some() {
            return self.queue_action(fire); // the polearm finds its way
        }
        if self.wielded_returns() {
            return self.ask_way(fire);
        }
        let Some(mut steps) = self.fireassist(Direction::None) else {
            return self.ask_way(fire);
        };
        steps.pop(); // `f` itself
        for step in steps {
            self.queue_action(step);
        }
        self.cmdq_add(Cq::Canned, Queued::Fire);
    }

    // C: dothrow.c dothrow
    pub(super) fn throw_deed(&mut self, item: usize, events: &mut Vec<GameEvent>) {
        if self.ok_to_throw(events) {
            self.ask_way(ActionAst::Throw {
                item,
                count: None,
                shotlimit: None,
                dir: None,
            });
        }
    }

    // C: zap.c dozap
    pub(super) fn zap_deed(&mut self, obj: ItemId, idx: usize, events: &mut Vec<GameEvent>) {
        if self.check_capacity(events) {
            return;
        }
        let def = resolve_item_def(&self.arena.items[obj], &self.ruleset);
        let nodir = def.is_some_and(|d| self.wand_oc_dir(d) == Some(WandDir::NoDir));
        let action = ActionAst::ZapSelectedWand {
            item_index: idx as u32,
            expected_item: None,
            dir: Direction::East,
            energy: ZAP_ENERGY,
        };
        match nodir {
            true => self.queue_action(action),
            false => self.ask_way(action),
        }
    }
}
