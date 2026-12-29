//! `m` before `p`: the bill without its menu, each thing by a question of its own.

use nethacked_arena::ActorId;
use nethacked_core::energy::NORMAL_SPEED;
use nethacked_i18n::{objnam, Messages};
use serde::{Deserialize, Serialize};

use super::buy::Purchase;
use crate::events::GameEvent;
use crate::question::{AskForm, BillStatus, Said, SortBillItem, Then};
use crate::world::SimulationWorld;

/// How far `pay_billed_items` has come with the bill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PayEach {
    shkp: ActorId,
    ibill: Vec<SortBillItem>,
    /// The entry that is asked about.
    indx: usize,
    /// Each object is asked about.
    itemize: bool,
    paid: bool,
}

impl SimulationWorld {
    /// "Itemized billing?", which one thing alone does not need.
    // C: shk.c pay_billed_items
    pub(super) fn ask_itemized(
        &mut self,
        shkp: ActorId,
        ibill: Vec<SortBillItem>,
        (paid, more_than_one): (bool, bool),
        events: &mut Vec<GameEvent>,
    ) {
        let run = PayEach {
            shkp,
            ibill,
            indx: 0,
            itemize: true,
            paid,
        };
        if !more_than_one {
            return self.pay_each(run, events);
        }
        let prompt = Messages::itemized_billing(self.locale).to_string();
        self.ask(prompt, AskForm::YesNoQuitMenu, Then::PayItemized { run });
    }

    /// The answer to "Itemized billing?": `m` is the menu after all.
    // C: shk.c pay_billed_items
    pub(crate) fn itemized_answered(
        &mut self,
        mut run: PayEach,
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        run.itemize = match said {
            Said::Yes => true,
            Said::No => false,
            Said::Line(_) => return self.menu_pick_pay_items(run.shkp, run.ibill, run.paid),
            _ => return self.paid_each(run, true, events),
        };
        self.pay_each(run, events);
    }

    /// The answer to "`thing` for .. Pay?".
    // C: shk.c dopayobj
    pub(crate) fn thing_paid_answered(
        &mut self,
        mut run: PayEach,
        yes: bool,
        events: &mut Vec<GameEvent>,
    ) {
        let buy = self.pay_entry(run.shkp, run.indx, &mut run.ibill, (true, yes), events);
        run.paid |= buy == Purchase::Buy;
        run.indx += 1;
        self.pay_each(run, events);
    }

    /// The entries of the bill from `run.indx` on, up to the next question.
    // C: shk.c pay_billed_items
    fn pay_each(&mut self, mut run: PayEach, events: &mut Vec<GameEvent>) {
        while let Some(sbi) = run.ibill.get(run.indx) {
            let holds = sbi.usedup >= BillStatus::KnownContainer;
            if run.itemize && !holds {
                if self.insufficient_funds(run.shkp, sbi.obj, 0, events) {
                    run.paid = true; // PAY_BROKE
                    break;
                }
                let prompt = self.pay_prompt(run.shkp, sbi.clone());
                return self.ask(prompt, AskForm::YesNo, Then::PayThing { run });
            }
            let how = (run.itemize, true);
            match self.pay_entry(run.shkp, run.indx, &mut run.ibill, how, events) {
                Purchase::Cant => return self.paid_each(run, false, events),
                Purchase::Skip => {}
                Purchase::Buy => run.paid = true,
            }
            run.indx += 1;
        }
        self.paid_each(run, true, events);
    }

    /// "`thing` for `cost` zorkmids.  Pay?"
    // C: shk.c dopayobj
    fn pay_prompt(&mut self, shkp: ActorId, sbi: SortBillItem) -> String {
        let Some(bidx) = sbi.bidx else {
            return String::new();
        };
        let consumed = sbi.usedup <= BillStatus::PartlyUsedUp;
        let (quan, ltmp) = self.quantity_to_pay(shkp, bidx, sbi.obj, consumed);
        let save_quan = self.arena.items[sbi.obj].quantity;
        self.arena.items[sbi.obj].quantity = quan as u32;
        self.move_ctx.suppress_price += 1;
        let unit = self.currency(ltmp);
        let (suffix, last) = Messages::pay_for_thing(ltmp, &unit, quan == 1, self.locale);
        let name: objnam::NameFn = match quan == 1 {
            true => &objnam::doname2,
            false => &objnam::doname,
        };
        let short = Some(&objnam::ansimpleoname as _);
        let prompt = self.safe_qbuf_observe("", &suffix, sbi.obj, name, short, last);
        self.move_ctx.suppress_price -= 1;
        self.arena.items[sbi.obj].quantity = save_quan;
        prompt
    }

    /// The thanks, and the time that paying takes.
    // C: shk.c dopay
    fn paid_each(&mut self, run: PayEach, done: bool, events: &mut Vec<GameEvent>) {
        self.pay_thanks(run.shkp, done && run.paid, events);
        if run.paid {
            self.scheduler.hero_act(NORMAL_SPEED);
        }
    }
}
