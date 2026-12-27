//! The gloves that keep a petrifying corpse from her hands (do_wear.c
//! `better_not_take_that_off`; invent.c `carrying_stoning_corpse`).

use nethacked_arena::ItemId;
use nethacked_data::mondata::touch_petrifies;
use nethacked_data::ItemKindId as K;
use nethacked_i18n::Messages;

use crate::events::GameEvent;
use crate::question::{AskQuestion, PendingQuestion, Then};
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// The first corpse she carries whose touch petrifies.
    // C: invent.c carrying_stoning_corpse
    pub(crate) fn carrying_stoning_corpse(&self) -> Option<ItemId> {
        let stoning = |id: &ItemId| {
            let species = self.corpsenm(*id);
            self.otyp(*id) == Some(K::CORPSE)
                && species.is_some_and(|m| touch_petrifies(&self.ruleset.monsters[m]))
        };
        self.invent().into_iter().find(stoning)
    }

    /// Whether she is asked before `gloves` come off. Her resistance is no
    /// reason not to ask: she may lose it with the gloves off.
    // C: do_wear.c better_not_take_that_off
    pub(super) fn better_not_take_that_off(&mut self, gloves: ItemId) -> bool {
        let Some(corpse) = self.carrying_stoning_corpse() else {
            return false;
        };
        let what = self.gloves_simple_name(Some(gloves));
        let whose = self.obj_pmname_of(corpse);
        let prompt = Messages::gloves_off_despite(what, &whose, self.locale);
        let then = Then::GlovesOff { gloves, rest: None };
        self.paranoid_ynq(true, &prompt, false, then);
        true
    }

    /// Whether `A` waits for the word about the gloves, with `more` to select after it.
    pub(super) fn gloves_wait_with(&mut self, more: &[ItemId]) -> bool {
        let Some(PendingQuestion::Ask(AskQuestion {
            then: Then::GlovesOff { rest, .. },
            ..
        })) = &mut self.pending
        else {
            return false;
        };
        *rest = Some(more.to_vec());
        true
    }

    /// Her word: the gloves come off, or `A` goes on without them.
    // C: do_wear.c select_off, armor_or_accessory_off, menu_remarm
    pub(crate) fn gloves_off_answered(
        &mut self,
        gloves: ItemId,
        rest: Option<Vec<ItemId>>,
        yes: bool,
        events: &mut Vec<GameEvent>,
    ) {
        if yes {
            self.select_off_agreed(gloves, None, events);
        }
        match rest {
            Some(rest) => self.select_all_off(&rest, events),
            None => {
                let res = self.comes_off(gloves, events);
                self.spend(res);
            }
        }
    }
}
