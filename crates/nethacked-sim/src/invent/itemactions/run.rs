//! What the picked row of an object's menu runs (C `itemactions_pushkeys`), and what that
//! command still asks. The command waits in the canned queue, complete but for the answer.

use nethacked_arena::ItemId;
use nethacked_core::ast::RingHand;
use nethacked_core::energy::NORMAL_SPEED;
use nethacked_core::{ActionAst, GoldUse, Reply};
use nethacked_data::{ItemKindId as K, WandDir, WornMask};

use nethacked_i18n::{ApplyTo, ItemDeed, Messages, Stack};
use nethacked_types::{Direction, ItemClass};

mod stack;

use super::PURSE;
use crate::actions::equipment::resolve_item_def;
use crate::cmdq::{Cq, Queued};
use crate::events::GameEvent;
use crate::invent::{AdjustSlot, SplitAmount};
use crate::question::{way_of, Aim, AskForm, Chosen, Getobj, Said, Then};
use crate::untrap::GetobjOk;
use crate::world::{say, SimulationWorld};

/// The slot of `#adjust` that is not chosen yet.
const UNASKED: char = '\0';
/// What C's `doorganize_core` calls a cancel.
const ESC: char = '\u{1b}';
/// The energy of a zap: the engine does not read it.
const ZAP_ENERGY: u32 = 6;

/// `m` before the command.
fn requested(action: ActionAst) -> ActionAst {
    ActionAst::Request(Box::new(action))
}

impl SimulationWorld {
    /// The answer to the menu of `obj`, or to what its command asked.
    pub(crate) fn item_deed_answered(
        &mut self,
        obj: ItemId,
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        if let Said::Picks(picks) = said {
            // the menu asked the encyclopedia, which draws for a tin
            let rows = self.item_deeds(obj, true);
            let picked = picks
                .first()
                .and_then(|(row, _)| rows.into_iter().nth(*row));
            let Some((_, deed)) = picked else {
                return;
            };
            return match obj == PURSE() {
                true => self.run_gold_deed(deed),
                false => self.run_item_deed(obj, deed, events),
            };
        }
        let Some(action) = self.cmdq_pop_action() else {
            return; // the menu was left
        };
        match action {
            ActionAst::Quiver(_) | ActionAst::QuiverCount { .. } => {
                self.stack_answered(obj, action, said, events);
            }
            ActionAst::Wield(_) | ActionAst::WieldCount { .. } => {
                self.stack_answered(obj, action, said, events);
            }
            ActionAst::Adjust { from, to, count } => {
                self.adjust_answered(obj, (from, to, count), said, events);
            }
            ActionAst::Dip { potion, .. } => self.dip_answered(obj, potion, said, events),
            action => self.text_answered(obj, action, said),
        }
    }

    fn queue_action(&mut self, action: ActionAst) {
        self.cmdq_add(Cq::Canned, Queued::Action(action));
    }

    /// `action` waits for the answer of the question.
    fn queue_asking(&mut self, obj: ItemId, action: ActionAst, prompt: String, form: AskForm) {
        self.queue_action(action);
        self.ask(prompt, form, Then::ItemActions { obj });
    }

    /// `action` waits for its way.
    fn queue_aiming(&mut self, action: ActionAst) {
        self.queue_action(action);
        let prompt = Messages::in_what_direction(self.locale).to_string();
        self.ask_aim(prompt, None, Aim::Queued);
    }

    /// `getdir`'s answer for the waiting command.
    // C: part of `throw_obj` (dothrow.c); part of `dozap` (zap.c)
    pub(crate) fn queued_aim(&mut self, reply: Reply) {
        let dir = match reply {
            Reply::Text(key) => way_of(&key),
            _ => None,
        };
        let action = match (self.cmdq_pop_action(), dir) {
            (Some(ActionAst::ZapSelectedWand { .. }), None) => ActionAst::CancelZapSelection,
            (_, None) | (None, _) => return,
            (Some(mut action), Some(way)) => {
                match &mut action {
                    ActionAst::Throw { dir, .. } | ActionAst::Gold(GoldUse::Throw { dir, .. }) => {
                        *dir = Some(way)
                    }
                    ActionAst::Fire(dir) | ActionAst::ZapSelectedWand { dir, .. } => *dir = way,
                    _ => {}
                }
                action
            }
        };
        self.queue_action(action);
    }

    /// What `getlin` or a `yn` of one key gave the waiting command.
    fn text_answered(&mut self, obj: ItemId, mut action: ActionAst, said: Said) {
        let line = match said {
            Said::Line(line) => Some(line),
            _ => None,
        };
        match (&mut action, line) {
            // C goes on with no text: a wand has spent its charge
            (ActionAst::EngraveWith { text, .. }, line) => *text = line.unwrap_or_default(),
            (_, None) => return,
            (ActionAst::NameItem { name, .. } | ActionAst::CallType { name, .. }, Some(line)) => {
                if line.starts_with(ESC) {
                    return;
                }
                *name = line;
            }
            (ActionAst::PutOn { hand, .. }, Some(line)) => {
                *hand = match line.trim() {
                    "l" | "L" => Some(RingHand::Left),
                    "r" | "R" => Some(RingHand::Right),
                    _ => return self.ask_ring_hand(obj, action),
                };
            }
            _ => {}
        }
        self.queue_action(action);
    }

    // C: part of `accessory_or_armor_on` (do_wear.c)
    fn ask_ring_hand(&mut self, obj: ItemId, action: ActionAst) {
        let (ring, finger) = self.ring_finger();
        let prompt = Messages::which_ring_finger(ring, finger, self.locale);
        self.queue_asking(obj, action, prompt, AskForm::Line);
    }

    /// The commands of the gold.
    // C: iactions.c itemactions_pushkeys
    fn run_gold_deed(&mut self, deed: ItemDeed) {
        let gold = |gold| ActionAst::Gold(gold);
        match deed {
            ItemDeed::Apply(_) => self.queue_action(gold(GoldUse::Flip)),
            ItemDeed::Drop { .. } => self.queue_action(gold(GoldUse::Drop { count: None })),
            ItemDeed::Adjust => self.queue_action(ActionAst::Adjust {
                from: '$',
                to: '$',
                count: None,
            }),
            ItemDeed::Throw { .. } => {
                let (count, dir) = (None, None);
                self.queue_aiming(gold(GoldUse::Throw { count, dir }));
            }
            // getobj's wield_ok leaves coins out: nothing is wielded
            _ => {}
        }
    }

    /// The command of the row, with the object in it.
    // C: iactions.c itemactions_pushkeys
    fn run_item_deed(&mut self, obj: ItemId, deed: ItemDeed, events: &mut Vec<GameEvent>) {
        let Some(idx) = self.invent().iter().position(|o| *o == obj) else {
            return;
        };
        let action = match deed {
            ItemDeed::Unwield { .. } => return self.unwield_deed(obj, events),
            ItemDeed::Apply(ApplyTo::DipInto { .. }) => return self.dip_into(obj, idx),
            ItemDeed::Apply(_) => ActionAst::Apply(idx),
            ItemDeed::Name { .. } => return self.name_deed(obj, idx, events),
            ItemDeed::Call { .. } => return self.call_deed(obj, idx),
            ItemDeed::Drop { .. } => ActionAst::Drop(idx),
            ItemDeed::OpenTin { .. } | ItemDeed::Eat { .. } => requested(ActionAst::Eat(idx)),
            ItemDeed::WipeFloor | ItemDeed::Graffiti | ItemDeed::Engrave { .. } => {
                return self.engrave_deed(obj, idx, events);
            }
            ItemDeed::Fire { .. } => return self.fire_deed(events),
            ItemDeed::Adjust => return self.ask_slot(obj, None),
            ItemDeed::Split => return self.split_deed(obj, None, events),
            ItemDeed::OfferCorpse | ItemDeed::OfferAmulet => ActionAst::Sacrifice(idx),
            // C's letter behind dopay is no answer of it, and rhack drops it
            ItemDeed::Buy { .. } => ActionAst::Pay,
            ItemDeed::PutAmulet
            | ItemDeed::AmuletWorn
            | ItemDeed::PutRing
            | ItemDeed::RingsWorn { .. }
            | ItemDeed::EyewearWorn
            | ItemDeed::PutLenses
            | ItemDeed::PutOn { .. } => return self.puton_item(obj, idx),
            ItemDeed::Quaff { .. } => requested(ActionAst::Quaff(Some(idx))),
            ItemDeed::Quiver { .. } => return self.quiver_deed(obj),
            ItemDeed::Read(_) => ActionAst::Read(idx),
            ItemDeed::RubLamp(_) | ItemDeed::RubStone => ActionAst::Rub(idx),
            ItemDeed::Throw { .. } => return self.throw_deed(idx, events),
            // C: do_wear.c ia_dotakeoff, `T` for armor and for the rest
            ItemDeed::Remove(_) | ItemDeed::TakeOffArmor => ActionAst::TakeOff(idx),
            ItemDeed::Tip => {
                self.queue_action(requested(ActionAst::Tip));
                // its row in "Tip what?", where the whole pack is offered
                let row = Reply::Picks(vec![(idx, 0)]);
                return self.cmdq_add(Cq::Canned, Queued::Reply(row));
            }
            ItemDeed::Invoke => ActionAst::Invoke(idx),
            ItemDeed::WieldWeapon { .. }
            | ItemDeed::WieldOpener
            | ItemDeed::WieldInHands { .. } => return self.wield_deed(obj, idx),
            ItemDeed::WearArmor | ItemDeed::ArmorWorn(_) => ActionAst::Wear(idx),
            ItemDeed::SwapAlternate | ItemDeed::ReadyAlternate | ItemDeed::SwapMain => {
                ActionAst::Swap
            }
            ItemDeed::TwoWeapon { .. } => ActionAst::TwoWeapon,
            ItemDeed::Zap => return self.zap_deed(obj, idx, events),
            ItemDeed::LookUp { .. } => return self.look_up_deed(obj, events),
        };
        self.queue_action(action);
    }

    /// The entry of `obj` in the encyclopedia: C queues `/`, `i` and the letter.
    // C: part of `itemactions_pushkeys` (iactions.c)
    fn look_up_deed(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) {
        let name = self.name_to_look_up(obj);
        self.checkfile_typed(&name, events);
    }

    // C: iactions.c itemactions_pushkeys
    fn unwield_deed(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) {
        if self.uwep() == Some(obj) {
            self.queue_action(ActionAst::WieldHands);
        } else if self.uswapwep() == Some(obj) {
            if self.remarm_swapwep(events) {
                self.scheduler.hero_act(NORMAL_SPEED);
            }
        } else {
            self.queue_action(ActionAst::QuiverEmpty);
        }
    }

    /// The alternate weapon is put away; whether it takes time.
    // C: do_wear.c remarm_swapwep
    fn remarm_swapwep(&mut self, events: &mut Vec<GameEvent>) -> bool {
        let Some(swap) = self.uswapwep() else {
            return false;
        };
        let bknown = self.arena.items[swap].obj.bknown;
        self.worn.reset_remarm();
        self.worn.takeoff.what = WornMask::W_SWAPWEP.bits();
        self.worn.takeoff.mask = WornMask::W_SWAPWEP.bits();
        self.do_takeoff(events);
        (self.uswapwep()).is_none_or(|o| self.arena.items[o].obj.bknown != bknown)
    }

    // C: do_name.c docallcmd, do_oname
    fn name_deed(&mut self, obj: ItemId, item: usize, events: &mut Vec<GameEvent>) {
        match self.do_oname_prompt(obj) {
            Err(refusal) => say(events, &refusal),
            Ok(prompt) => {
                let name = String::new();
                let action = ActionAst::NameItem { item, name };
                self.queue_asking(obj, action, prompt, AskForm::Line);
            }
        }
    }

    // C: do_name.c docallcmd, docall
    fn call_deed(&mut self, obj: ItemId, item: usize) {
        let name = String::new();
        let action = ActionAst::CallType { item, name };
        match self.docall_prompt(obj) {
            Some(prompt) => self.queue_asking(obj, action, prompt, AskForm::Line),
            None => self.queue_action(action),
        }
    }

    // C: engrave.c doengrave
    fn engrave_deed(&mut self, obj: ItemId, item_index: usize, events: &mut Vec<GameEvent>) {
        if self.check_capacity(events) {
            return;
        }
        let prompt = self.engrave_prompt(Some(obj));
        let text = String::new();
        let action = ActionAst::EngraveWith { item_index, text };
        self.queue_asking(obj, action, prompt, AskForm::Line);
    }

    // not modelled: fire-assist runs before the direction is asked, here after it (M8)
    // C: dothrow.c dofire
    fn fire_deed(&mut self, events: &mut Vec<GameEvent>) {
        if self.ok_to_throw(events) {
            self.queue_aiming(ActionAst::Fire(Direction::None));
        }
    }

    // C: dothrow.c dothrow
    fn throw_deed(&mut self, item: usize, events: &mut Vec<GameEvent>) {
        if self.ok_to_throw(events) {
            self.queue_aiming(ActionAst::Throw {
                item,
                count: None,
                shotlimit: None,
                dir: None,
            });
        }
    }

    // C: zap.c dozap
    fn zap_deed(&mut self, obj: ItemId, idx: usize, events: &mut Vec<GameEvent>) {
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
            false => self.queue_aiming(action),
        }
    }

    // C: do_wear.c doputon, accessory_or_armor_on
    fn puton_item(&mut self, obj: ItemId, item: usize) {
        let action = ActionAst::PutOn { item, hand: None };
        let ring =
            self.oclass(obj) == Some(ItemClass::Ring) || self.otyp(obj) == Some(K::MEAT_RING);
        let free = self.worn.uleft.is_none() && self.worn.uright.is_none();
        match ring && free && self.form_wears_rings() {
            true => self.ask_ring_hand(obj, action),
            false => self.queue_action(action),
        }
    }

    // C: wield.c dowieldquiver, doquiver_core
    fn quiver_deed(&mut self, obj: ItemId) {
        let stack = match () {
            _ if self.uwep() == Some(obj) && !self.welded(Some(obj)) => Stack::Wielded,
            _ if self.uswapwep() == Some(obj) => Stack::Alternate(self.worn.twoweap),
            _ => return self.queue_action(ActionAst::Quiver(obj)),
        };
        let count = self.arena.items[obj].quantity.saturating_sub(1);
        let part = ActionAst::QuiverCount { item: obj, count };
        self.ask_stack(obj, stack, part, ActionAst::Quiver(obj));
    }

    // C: wield.c dowield
    fn wield_deed(&mut self, obj: ItemId, item: usize) {
        let whole = ActionAst::Wield(item);
        if self.uquiver() != Some(obj) || self.welded(self.uwep()) {
            return self.queue_action(whole);
        }
        let part = ActionAst::WieldCount { item, count: 1 };
        self.ask_stack(obj, Stack::Readied, part, whole);
    }

    /// The slot for `obj`, or for `count` of it.
    // C: part of `doorganize_core` (invent.c)
    fn ask_slot(&mut self, obj: ItemId, count: Option<u32>) {
        let letters = self.adjust_letters(obj, count.is_some());
        let prompt = Messages::adjust_prompt(count, &letters, self.locale);
        let from = self.inv_letter(obj);
        let action = ActionAst::Adjust {
            from,
            to: UNASKED,
            count,
        };
        self.queue_asking(obj, action, prompt, AskForm::Line);
    }

    /// How many of the stack go, once `amount` is typed.
    // C: invent.c adjust_split
    fn split_deed(&mut self, obj: ItemId, amount: Option<u32>, events: &mut Vec<GameEvent>) {
        match self.adjust_split(obj, amount) {
            SplitAmount::Nothing => {}
            SplitAmount::Refused(line) => say(events, &line),
            SplitAmount::Count(n) => self.ask_slot(obj, Some(n)),
            SplitAmount::Ask(prompt) => {
                let action = ActionAst::Adjust {
                    from: self.inv_letter(obj),
                    to: UNASKED,
                    count: Some(0), // the amount itself is asked
                };
                self.queue_asking(obj, action, prompt, AskForm::Line);
            }
        }
    }

    // C: invent.c adjust_split, doorganize_core
    fn adjust_answered(
        &mut self,
        obj: ItemId,
        (from, _, count): (char, char, Option<u32>),
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let line = match said {
            Said::Line(line) => line,
            _ => String::new(),
        };
        if count == Some(0) {
            let digits: String = line
                .trim()
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            if digits.is_empty() {
                return say(events, Messages::never_mind(self.locale));
            }
            let amount = digits.parse().unwrap_or(u32::MAX);
            return self.split_deed(obj, Some(amount), events);
        }
        let to = line.chars().next().unwrap_or(ESC);
        // not modelled: the list that `?` shows, and the end after five tries (M8)
        if self.adjust_slot(obj, count.is_some(), to) == AdjustSlot::Again {
            say(events, Messages::select_an_inventory_slot(self.locale));
            return self.ask_slot(obj, count);
        }
        self.queue_action(ActionAst::Adjust { from, to, count });
    }

    /// What goes into the potion `obj`?
    // C: potion.c dip_into
    fn dip_into(&mut self, obj: ItemId, idx: usize) {
        let word = self.dip_word(obj);
        let prompt = self.getobj_question(&dip_query(&word));
        let action = ActionAst::Dip {
            item_index: None,
            potion: Some(idx),
        };
        self.queue_asking(obj, action, prompt, AskForm::Line);
    }

    fn dip_word(&self, potion: ItemId) -> String {
        let name = self.thesimpleoname(potion);
        Messages::dip_into_word(&name, self.is_plural(potion), self.locale)
    }

    // C: potion.c dip_into
    fn dip_answered(
        &mut self,
        obj: ItemId,
        potion: Option<usize>,
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let reply = match said {
            Said::Line(line) => Reply::Text(line),
            _ => Reply::Quit,
        };
        let word = self.dip_word(obj);
        let dipped = match self.getobj_answer(&dip_query(&word), &reply, events) {
            Chosen::Object(dipped) => dipped,
            Chosen::Again => return potion.map_or((), |idx| self.dip_into(obj, idx)),
            Chosen::Gold | Chosen::Hands | Chosen::Nothing => return,
        };
        let item_index = self.invent().iter().position(|o| *o == dipped);
        if item_index.is_some() && !self.inaccessible_equipment(Some(dipped), "dip", events) {
            self.queue_action(ActionAst::Dip { item_index, potion });
        }
    }
}

/// C `getobj(qbuf, dip_ok, GETOBJ_PROMPT)`.
fn dip_query(word: &str) -> Getobj<'_> {
    Getobj {
        word,
        ok: |w, o| w.dip_ok(Some(o)),
        gold: GetobjOk::Exclude,
        hands: GetobjOk::Exclude,
        allowcnt: false,
    }
}
