//! `#pay` (card P1, C shk.c `dopay`): whom the hero pays and what she owes him beside the bill.
//! The itemized bill is in `pay/itemized.rs`, what is bought from it in `pay/buy.rs`, the gold
//! that changes hands in `pay/money.rs` and the reports of credit and debt in `pay/report.rs`.

mod buy;
mod itemized;
mod money;
mod one_by_one;
mod report;

use nethacked_arena::ActorId;
use nethacked_core::energy::NORMAL_SPEED;
use nethacked_i18n::monnam::{monnam_cap, x_monnam, Article};
use nethacked_i18n::{Messages, NoGold, PayLine};
use nethacked_types::Coord;

pub use one_by_one::PayEach;

use super::keeper::Pronoun;
use super::query::after;
use crate::events::GameEvent;
use crate::question::{PendingQuestion, PositionPurpose, PositionQuestion};
use crate::world::{say, SimulationWorld};

/// The shopkeepers of the level as `dopay` counts them.
#[derive(Default)]
struct Keepers {
    /// C `sk`: all of them.
    sk: u32,
    /// C `seensk`: those she sees or senses.
    seensk: u32,
    /// C `nexttosk`: those next to her.
    nexttosk: u32,
    /// C `nxtm`: the one next to her, an angry one first.
    nxtm: Option<ActorId>,
    /// C `resident`: the keeper of the shop she is in.
    resident: Option<ActorId>,
}

impl SimulationWorld {
    /// `p`: pay the bill. The time passes here if she paid, or when the menu is answered.
    // C: shk.c dopay
    pub fn dopay(&mut self) -> Vec<GameEvent> {
        self.dopay_by(false)
    }

    /// `p`, with `m` before it if `one_by_one`: then no menu asks what to pay for.
    // C: shk.c dopay
    pub(crate) fn dopay_by(&mut self, one_by_one: bool) -> Vec<GameEvent> {
        let mut events = Vec::new();
        if self.dopay_core(one_by_one, &mut events) {
            self.scheduler.hero_act(NORMAL_SPEED);
        }
        events
    }

    /// C `dopay()`: whether it takes time. It may end in the menu of the bill, which
    /// [`Self::answer_pay`] goes on from.
    // C: shk.c dopay
    pub(crate) fn dopay_core(&mut self, one_by_one: bool, events: &mut Vec<GameEvent>) -> bool {
        self.moveloop.multi = 0;
        let keepers = self.count_keepers();
        let Some(shkp) = self.payee(&keepers, one_by_one, events) else {
            return false;
        };
        self.proceed_to_pay(shkp, (keepers.resident, one_by_one), events)
    }

    fn pay_say(&self, line: PayLine, events: &mut Vec<GameEvent>) {
        say(events, &Messages::pay_line(line, self.locale));
    }

    /// How many shopkeepers there are, how many are in sight, and whether she is in a shop
    /// with one.
    // C: shk.c dopay
    fn count_keepers(&mut self) -> Keepers {
        let mut k = Keepers::default();
        let fmon = self.fmon();
        let mut chain = &fmon[..];
        while let Some(shkp) = self.next_shkp(chain, false) {
            chain = after(chain, shkp);
            k.sk += 1;
            if self.m_next2u(shkp) {
                // next to an irate shopkeeper? prioritize that
                if k.nxtm.is_some_and(|m| self.shk_angry(m)) {
                    continue;
                }
                k.nexttosk += 1;
                k.nxtm = Some(shkp);
            }
            if self.canspotmon(&self.arena.actors[shkp]) {
                k.seensk += 1;
            }
            let shoproom = self.eshk(shkp).map_or(0, |e| e.shoproom as u8);
            if self.inhishop(shkp) && self.hero_rooms.ushops[0] == shoproom {
                k.resident = Some(shkp);
            }
        }
        k
    }

    /// The shopkeeper she pays, or the line that there is none.
    // C: shk.c dopay
    fn payee(
        &mut self,
        k: &Keepers,
        one_by_one: bool,
        events: &mut Vec<GameEvent>,
    ) -> Option<ActorId> {
        if k.nexttosk == 1 {
            return k.nxtm;
        }
        let blind = self.blind();
        if (k.sk == 0 && (!blind || self.blind_telepat())) || (!blind && k.seensk == 0) {
            self.pay_say(PayLine::NoShopkeeper, events);
            return None;
        }
        if k.seensk == 0 {
            self.pay_say(PayLine::CantSee, events);
            return None;
        }
        // the usual case: paying at a distance inside a tended shop
        if k.sk == 1 && k.resident.is_some() {
            return k.resident;
        }
        if k.seensk > 1 {
            // C: getpos "the creature you want to pay"
            let prompt = Messages::pay_line(PayLine::PayWhom, self.locale);
            say(events, &prompt);
            self.pending = Some(PendingQuestion::Position(PositionQuestion {
                prompt,
                purpose: PositionPurpose::PayWhom { one_by_one },
                from: self.hero_coord(),
                spent: 0,
                floats_down: false,
            }));
            return None;
        }
        let fmon = self.fmon();
        let spotted = |w: &Self, m: ActorId| w.canspotmon(&w.arena.actors[m]);
        let mut shkp = self.next_shkp(&fmon, false)?;
        while !spotted(self, shkp) {
            shkp = self.next_shkp(after(&fmon, shkp), false)?;
        }
        if Some(shkp) != k.resident && !self.m_next2u(shkp) {
            let shk = self.shknam_cap(shkp);
            self.pay_say(PayLine::NotNear(&shk), events);
            return None;
        }
        Some(shkp)
    }

    /// The square `at` picked for "Pay whom?", or Escape: the command goes on.
    // C: shk.c dopay
    pub(crate) fn whom_answered(
        &mut self,
        at: Option<Coord>,
        one_by_one: bool,
        events: &mut Vec<GameEvent>,
    ) {
        let Some(shkp) = at.and_then(|at| self.pay_whom(Some(at), events)) else {
            return;
        };
        let resident = self.count_keepers().resident;
        if self.proceed_to_pay(shkp, (resident, one_by_one), events) {
            self.scheduler.hero_act(NORMAL_SPEED);
        }
    }

    /// The square `at` picked for "Pay whom?": the shopkeeper there, or the line why she cannot
    /// pay there. `None` for `at` is a square off the map.
    // C: shk.c dopay
    pub fn pay_whom(&mut self, at: Option<Coord>, events: &mut Vec<GameEvent>) -> Option<ActorId> {
        let resident = self.count_keepers().resident;
        let Some(at) = at else {
            self.pay_say(PayLine::TryAgain, events);
            return None;
        };
        if at == self.hero_coord() {
            self.pay_say(PayLine::Generous, events);
            return None;
        }
        let mtmp = self.m_at(at);
        let spotted = mtmp.is_some_and(|m| self.canspotmon(&self.arena.actors[m]));
        if !self.cansee(at) && !spotted {
            self.pay_say(PayLine::CantSense(self.blind()), events);
            return None;
        }
        let Some(mtmp) = mtmp else {
            self.pay_say(PayLine::NoOneThere, events);
            return None;
        };
        if !self.arena.actors[mtmp].mon.isshk {
            let mon = monnam_cap(&self.monster_view(mtmp), self.locale);
            self.pay_say(PayLine::NotInterested(&mon), events);
            return None;
        }
        if Some(mtmp) != resident && !self.m_next2u(mtmp) {
            let shk = self.shknam_cap(mtmp);
            self.pay_say(PayLine::TooFar(&shk), events);
            return None;
        }
        Some(mtmp)
    }

    /// C's label `proceed`: she pays `shkp`. Whether it takes time.
    // C: shk.c dopay
    fn proceed_to_pay(
        &mut self,
        shkp: ActorId,
        (resident, one_by_one): (Option<ActorId>, bool),
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let stashed = self.hidden_gold(true) > 0;
        let owes = |w: &Self| {
            w.eshk(shkp)
                .map_or((0, 0, 0), |e| (e.robbed, e.billct(), e.debit))
        };
        let (robbed, billct, debit) = owes(self);
        // wake sleeping shk when someone who owes money offers payment
        if robbed != 0 || billct != 0 || debit != 0 {
            self.rouse_shk(shkp, true, events);
        }
        if self.mon_helpless(shkp) {
            // still asleep/paralyzed
            let (shk, naps) = (self.shknam_cap(shkp), self.rn2(2) != 0);
            self.pay_say(PayLine::Napping(&shk, naps), events);
            return false;
        }
        if Some(shkp) != resident && !self.shk_angry(shkp) {
            self.pay_away_from_shop(shkp, robbed, stashed, events);
            return true;
        }
        if billct == 0 && debit == 0 {
            self.pay_without_bill(shkp, robbed, stashed, events);
            return true;
        }
        if Some(shkp) != resident {
            // impossible("dopay: not to shopkeeper?")
            if let Some(resident) = resident {
                self.setpaid(resident, events);
            }
            return false;
        }
        // pay debt, if any, first
        if debit != 0 && !self.pay_debit(shkp, stashed, events) {
            return true;
        }
        let mut paid = debit != 0;
        // now check items on bill
        if billct != 0 && self.ask_for_items(shkp, (stashed, one_by_one), &mut paid, events) {
            return false; // the menu goes on
        }
        self.pay_thanks(shkp, paid, events);
        paid
    }

    /// She pays a peaceful shopkeeper out of his shop, or not hers, what was stolen from him.
    // C: shk.c dopay
    fn pay_away_from_shop(
        &mut self,
        shkp: ActorId,
        ltmp: i64,
        stashed: bool,
        events: &mut Vec<GameEvent>,
    ) {
        let umoney = self.money_cnt();
        if ltmp == 0 {
            let shk = self.shkname(shkp);
            return self.pay_say(PayLine::OweNothing(&shk), events);
        }
        if umoney == 0 {
            say(
                events,
                &Messages::no_gold(NoGold::NoGold, stashed, self.locale),
            );
            if stashed {
                self.pay_say(PayLine::GoldStashed, events);
            }
            return;
        }
        let shk = self.shkname(shkp);
        let asked = (umoney > ltmp).then(|| (ltmp, self.noit_pronoun(shkp, Pronoun::He)));
        say(
            events,
            &Messages::you_give_shk(&shk, asked, stashed, self.locale),
        );
        self.pay(umoney.min(ltmp), shkp, events);
        if asked.is_none() && stashed {
            self.pay_say(PayLine::GoldHidden, events);
        }
        if umoney < ltmp / 2 || (umoney < ltmp && stashed) {
            let he = self.noit_pronoun(shkp, Pronoun::He);
            self.pay_say(PayLine::NotSatisfied(he), events);
        } else {
            self.make_happy_shk(shkp, false, events);
        }
    }

    /// She owes neither for objects nor for their use; the shopkeeper may still be angry, or
    /// his shop robbed of `ltmp`.
    // C: shk.c dopay
    fn pay_without_bill(
        &mut self,
        shkp: ActorId,
        ltmp: i64,
        stashed: bool,
        events: &mut Vec<GameEvent>,
    ) {
        let umoney = self.money_cnt();
        if ltmp == 0 && !self.shk_angry(shkp) {
            let shk = self.shkname(shkp);
            self.pay_say(PayLine::OweNothing(&shk), events);
            if umoney == 0 {
                say(
                    events,
                    &Messages::no_gold(NoGold::Moreover, stashed, self.locale),
                );
            }
        } else if ltmp != 0 {
            let shk = self.shkname(shkp);
            self.pay_say(PayLine::AfterBlood(&shk), events);
            if umoney < ltmp / 2 || (umoney < ltmp && stashed) {
                return self.too_poor_for(shkp, stashed, events);
            }
            let his = self.noit_pronoun(shkp, Pronoun::His);
            self.pay_say(PayLine::ShopRobbed(his), events);
            let (shk, his) = (self.shkname(shkp), self.noit_pronoun(shkp, Pronoun::His));
            self.pay_say(PayLine::Compensate(umoney < ltmp, &shk, his), events);
            self.pay(umoney.min(ltmp), shkp, events);
            self.make_happy_shk(shkp, false, events);
        } else {
            // shopkeeper is angry, but has not been robbed --
            // door broken, attacked, etc.
            self.appease_shk(shkp, stashed, events);
        }
    }

    /// C's `no_money` or `not_enough_money`.
    // C: shk.c dopay
    fn too_poor_for(&mut self, shkp: ActorId, stashed: bool, events: &mut Vec<GameEvent>) {
        let what = match self.money_cnt() {
            0 => NoGold::Moreover,
            _ => NoGold::NotEnoughFor(self.noit_pronoun(shkp, Pronoun::Him)),
        };
        say(events, &Messages::no_gold(what, stashed, self.locale));
    }

    /// A thousand gold pieces for a shopkeeper who is after her hide.
    // C: shk.c dopay
    fn appease_shk(&mut self, shkp: ActorId, stashed: bool, events: &mut Vec<GameEvent>) {
        let shk = self.shknam_cap(shkp);
        self.pay_say(PayLine::AfterYourHide(&shk), events);
        if self.money_cnt() < 1000 {
            return self.too_poor_for(shkp, stashed, events);
        }
        let shk = if self.canspotmon(&self.arena.actors[shkp]) {
            let view = self.monster_view(shkp);
            x_monnam(&view, Article::The, Some("angry"), 0, false, self.locale)
        } else {
            self.shkname(shkp)
        };
        let him = self.noit_pronoun(shkp, Pronoun::Him);
        self.pay_say(PayLine::Appease(&shk, him), events);
        self.pay(1000, shkp, events);
        let customer = self.eshk(shkp).is_some_and(|e| e.customer == self.plname());
        if !customer || self.rn2(3) != 0 {
            self.make_happy_shk(shkp, false, events);
        } else {
            let shk = self.shkname(shkp);
            self.pay_say(PayLine::AngryAsEver(&shk), events);
        }
    }

    /// The debt for gold picked up and goods used, from the credit first. False if she cannot.
    // C: shk.c dopay
    fn pay_debit(&mut self, shkp: ActorId, stashed: bool, events: &mut Vec<GameEvent>) -> bool {
        let Some((debit, loan, credit)) = self.eshk(shkp).map(|e| (e.debit, e.loan, e.credit))
        else {
            return false;
        };
        let (umoney, shk) = (self.money_cnt(), self.shkname(shkp));
        let unit = self.currency(debit);
        let gold = (loan != 0).then_some(loan == debit);
        let line = Messages::you_owe_debt(&shk, (debit, &unit), gold, self.locale);
        say(events, &line);
        if umoney + credit < debit {
            self.pay_say(PayLine::DebtTooDear(stashed, credit != 0), events);
            return false;
        }
        let by_credit = credit.min(debit);
        if debit > by_credit {
            self.money2mon(shkp, debit - by_credit, events);
        }
        let eshkp = self.eshk_mut(shkp).expect("a shopkeeper");
        eshkp.credit -= by_credit;
        (eshkp.debit, eshkp.loan) = (0, 0);
        if credit >= debit {
            self.pay_say(PayLine::DebtCovered, events);
        } else if credit == 0 {
            self.pay_say(PayLine::DebtPaid, events);
        } else {
            self.pay_say(PayLine::DebtOffset, events);
            self.pay_say(PayLine::RemainderPaid, events);
        }
        true
    }

    /// The thanks of a shopkeeper who was paid: a mute one, or one the hero cannot hear, nods.
    // decided: C calls SetVoice: the engine has no sound library
    // C: shk.c dopay
    pub(crate) fn pay_thanks(&mut self, shkp: ActorId, paid: bool, events: &mut Vec<GameEvent>) {
        if !paid || self.shk_angry(shkp) {
            return;
        }
        let Some((shoptype, surcharge)) = self.eshk(shkp).map(|e| (e.shoptype, e.surcharge)) else {
            return;
        };
        let shop = Self::shtype_name(shoptype);
        let (shk, nods) = if !self.deaf() && !self.muteshk(shkp) {
            (self.shkname(shkp), None)
        } else {
            let shk = self.shknam_cap(shkp);
            (shk, Some(self.noit_pronoun(shkp, Pronoun::His)))
        };
        say(
            events,
            &Messages::shk_thanks(&shk, shop, nods, surcharge, self.locale),
        );
    }
}
