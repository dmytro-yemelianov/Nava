//! The question of a wielded or readied stack that goes to another use: a part of it, or all.

use nethacked_arena::ItemId;
use nethacked_core::ActionAst;
use nethacked_i18n::{Messages, Stack};

use crate::events::GameEvent;
use crate::invent::INVLET_BASIC;
use crate::question::{AskForm, Said};
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// Splits `part` off, or takes the `whole`?
    // C: part of `doquiver_core` and `dowield` (wield.c)
    pub(super) fn ask_stack(
        &mut self,
        obj: ItemId,
        stack: Stack,
        part: ActionAst,
        whole: ActionAst,
    ) {
        let (quan, loc) = (self.arena.items[obj].quantity, self.locale);
        let splits = quan > 1 && self.inv_cnt(false) < INVLET_BASIC && self.splittable(obj);
        let (prompt, action) = match splits {
            true => {
                let name = self.simpleonames(obj);
                (Messages::split_question(stack, &name, quan, loc), part)
            }
            false => {
                let plural = quan != 1 || self.pair_of(obj);
                (Messages::instead_question(stack, plural, loc), whole)
            }
        };
        self.queue_asking(obj, action, prompt, AskForm::YesNoQuit);
    }

    // C: part of `doquiver_core` and `dowield` (wield.c)
    pub(super) fn stack_answered(
        &mut self,
        obj: ItemId,
        action: ActionAst,
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let stack = match &action {
            ActionAst::Wield(_) | ActionAst::WieldCount { .. } => Stack::Readied,
            _ if self.uwep() == Some(obj) => Stack::Wielded,
            _ => Stack::Alternate(self.worn.twoweap),
        };
        let whole = match (said, &action) {
            (Said::Yes, _) => return self.queue_action(action),
            (Said::No, ActionAst::WieldCount { item, .. }) => ActionAst::Wield(*item),
            (Said::No, ActionAst::QuiverCount { item, .. }) => ActionAst::Quiver(*item),
            (_, ActionAst::WieldCount { .. } | ActionAst::QuiverCount { .. }) => return,
            _ => {
                let owner = self.is_unpaid(obj).then(|| self.shk_your_cap(obj));
                let (name, quan) = (self.simpleonames(obj), self.arena.items[obj].quantity);
                let line = Messages::stack_stays(stack, owner.as_deref(), &name, quan, self.locale);
                return say(events, &line);
            }
        };
        let prompt = Messages::all_instead(stack, self.locale).to_string();
        self.queue_asking(obj, whole, prompt, AskForm::YesNoQuit);
    }
}
