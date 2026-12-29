//! The hero's gold: C's one `$` stack of the pack, which the engine keeps as
//! the number `player_gold`, the purse. It becomes an object when it leaves
//! the pack. The commands whose object it is come here as `ActionAst::Gold`.

use nethacked_arena::{ItemId, ItemLocation, ItemRecord, ObjState};
use nethacked_core::energy::NORMAL_SPEED;
use nethacked_core::GoldUse;
use nethacked_data::{ItemKindId as K, Prop};
use nethacked_i18n::{objnam, Messages};

use super::itemactions::PURSE;
use crate::engrave::Stylus;
use crate::events::GameEvent;
use crate::world::{say, SimulationWorld};
use crate::Attr;

impl SimulationWorld {
    /// C `currency(amount)`: "zorkmid(s)", or for a hallucinating hero one
    /// of C's `currencies[]`, a `rn2(21)` (invent.c:1546-1553).
    // C: invent.c currency
    pub fn currency(&mut self, amount: i64) -> String {
        if self.hallucination() {
            let roll = self.rn2(nethacked_i18n::CURRENCIES.len() as u32) as usize;
            return nethacked_i18n::hallucinated_currency(roll, amount);
        }
        nethacked_i18n::currency(amount, self.locale).to_string()
    }

    /// Whether the hero carries nothing (C `!gi.invent`): her gold is a stack
    /// of the pack.
    pub fn pack_is_empty(&self) -> bool {
        self.player_gold == 0 && self.invent().is_empty()
    }

    /// C `money_cnt(gi.invent)`: the gold the hero carries, the purse.
    // C: hack.c money_cnt
    pub(crate) fn money_cnt(&self) -> i64 {
        i64::from(self.player_gold)
    }

    /// The inventory line of the gold, if there is any (C `doname` of the `$`
    /// stack).
    pub fn purse_name(&self) -> Option<String> {
        let name = |gold| objnam::doname(&self.gold_view(gold), self.locale);
        (self.player_gold > 0).then(|| name(self.player_gold))
    }

    /// C `yname` of the `$` stack: "your gold pieces".
    // C: objnam.c yname
    pub(crate) fn purse_yname_observe(&mut self) -> String {
        self.observe_purse();
        let whose = objnam::Whose {
            carried: true,
            ..Default::default()
        };
        objnam::yname(&self.gold_view(self.player_gold), whose, self.locale)
    }

    /// The hero sees her coins, as C's `xname` and `sortloot` do with every
    /// object they come to.
    // C: o_init.c observe_object
    pub(crate) fn observe_purse(&mut self) {
        if self.player_gold > 0 && self.observes() {
            self.ending.gold_dknown = true;
            self.discover_object_at(K::GOLD_PIECE.obj_index(), false, true, false);
        }
    }

    /// [`Self::purse_name`] where C names the object, and so observes it.
    // C: objnam.c doname
    pub(crate) fn purse_name_observe(&mut self) -> Option<String> {
        self.observe_purse();
        self.purse_name()
    }

    /// What a command does with the gold, once getobj has the answer `$`.
    pub(crate) fn use_gold(&mut self, gold: GoldUse, events: &mut Vec<GameEvent>) {
        if self.player_gold == 0 {
            return say(events, Messages::no_such_object(self.locale));
        }
        let time = match gold {
            GoldUse::Drop { count } => self.drop_gold(count, events),
            GoldUse::Throw { count, dir } => self.dothrow_gold(count, dir, events),
            GoldUse::Ready { count } => self.ready_gold(count, events),
            GoldUse::Fire { count } => {
                self.command_failed(); // C: dofire's `altres`, for the quiver stays empty
                self.ready_gold(count, events)
            }
            GoldUse::Read => self.read_coin(events),
            GoldUse::Flip => self.flip_coin(events),
            GoldUse::Menu => return self.itemactions(PURSE()),
            GoldUse::Eat => return self.eat_gold(events),
            GoldUse::Engrave { text } => {
                let took = self.doengrave(Stylus::Coins, text.as_deref(), events);
                return self.command_time(took);
            }
        };
        if time {
            self.scheduler.hero_act(NORMAL_SPEED);
        }
    }

    /// The gold of `obj`, an object no one holds, joins the purse: the one way
    /// in. `obj` is gone then.
    // C: part of `addinv_core0` and `merged` (invent.c); shk.c obfree
    pub(crate) fn fill_purse(&mut self, obj: ItemId) {
        let Some(coins) = self.arena.items.get(obj) else {
            return;
        };
        // the stack's o_id, or the dearer one of what joins it (C obfree), each
        // by its own `dknown`; the merged stack keeps its flag
        let oid = coins.obj.o_id;
        let dearer = |stack| {
            let mut held = coins.clone();
            held.obj.dknown = self.ending.gold_dknown;
            self.oid_price_adjustment(coins, oid) && !self.oid_price_adjustment(&held, stack)
        };
        if self.player_gold == 0 {
            self.ending.gold_oid = Some(oid);
            self.ending.gold_dknown = coins.obj.dknown;
        } else if self.ending.gold_oid.is_some_and(dearer) {
            self.ending.gold_oid = Some(oid);
        }
        self.progress.purse_picked |= coins.obj.pickup_prev;
        self.player_gold = self.player_gold.saturating_add(coins.quantity);
        self.arena.destroy_item(obj);
    }

    /// C `unsplitobj(obj)` of gold split off the purse: a throw that did
    /// not happen puts it back.
    // C: mkobj.c unsplitobj
    pub(crate) fn unsplit_purse(&mut self, obj: ItemId) {
        self.fill_purse(obj);
    }

    /// `coins` of the purse as an object that no one holds. If gold is left
    /// there, C splits them off its stack: a new object, with one draw for its
    /// `o_id`, as dear as the stack's. Both have the stack's `dknown`.
    // C: part of `splitobj` (mkobj.c)
    pub(super) fn out_of_purse(&mut self, mut coins: ItemRecord) -> ItemId {
        self.player_gold -= coins.quantity;
        coins.obj.pickup_prev = self.progress.purse_picked;
        coins.obj.dknown = self.ending.gold_dknown;
        if self.player_gold > 0 {
            coins.obj.o_id = match self.ending.gold_oid {
                Some(stack) => {
                    let dear = self.oid_price_adjustment(&coins, stack);
                    self.nextoid(dear, &coins)
                }
                None => self.next_ident(),
            };
        } else {
            coins.obj.o_id = self.ending.gold_oid.take().unwrap_or(coins.obj.o_id);
            self.progress.purse_picked = false;
            self.ending.gold_dknown = false;
        }
        coins.location = ItemLocation::Limbo;
        let gold = self.arena.spawn_item(coins);
        self.set_own_weight(gold);
        gold
    }

    /// getobj's answer `$`: the whole purse, or the part that its `count`
    /// splits off. `None`: a count of 0, getobj's cancel.
    // C: invent.c getobj (split_otmp)
    pub(crate) fn getobj_gold(&mut self, count: Option<u32>) -> Option<ItemId> {
        let quantity = count.unwrap_or(u32::MAX).min(self.player_gold);
        if quantity == 0 {
            return None;
        }
        Some(self.purse_coins(quantity))
    }

    /// `quantity` coins of the purse as an object that no one holds: C's
    /// `splitobj` of the gold, or `freeinv` of all of it.
    // C: mkobj.c splitobj, invent.c freeinv
    pub(crate) fn purse_coins(&mut self, quantity: u32) -> ItemId {
        let mut coins = self.plain_record(K::GOLD_PIECE);
        coins.quantity = quantity;
        // C's gold is of the hero's start (u_init.c, `unknow_object`)
        coins.obj = ObjState {
            known: true,
            age: 1,
            invlet: super::letters::GOLD_SYM,
            bknown: false,
            rknown: false,
            cknown: false,
            lknown: false,
            ..ObjState::default()
        };
        self.out_of_purse(coins)
    }

    /// `Q$`, and `f$` with nothing quivered: a part of the gold cannot be
    /// readied. Whether time passes.
    // C: part of `doquiver_core` (wield.c)
    fn ready_gold(&mut self, count: Option<u32>, events: &mut Vec<GameEvent>) -> bool {
        let line = if count.is_none_or(|n| n >= self.player_gold) {
            // decided: C puts all the gold in the quiver (wield.c:555-562, setuqwep), and `f` then
            // throws it a coin at a time (dothrow.c:112): the purse is a number, no object that a
            // slot can hold, and `t$` throws gold.
            Messages::not_yet(self.locale)
        } else if let Some(gold) = self.getobj_gold(count) {
            self.fill_purse(gold);
            Messages::ready_part_of_gold(self.locale)
        } else {
            return false;
        };
        say(events, line);
        false
    }

    /// `r$`: what is written on a coin. The gold is no longer just picked up.
    // C: part of `doread` (read.c)
    fn read_coin(&mut self, events: &mut Vec<GameEvent>) -> bool {
        if self.check_capacity(events) {
            return false;
        }
        self.progress.purse_picked = false;
        for line in Messages::zorkmid_reads(self.blind(), self.locale) {
            say(events, line);
        }
        self.became_literate("reading a coin's engravings");
        true
    }

    /// `a$`: the hero flips a coin, and may lose it.
    // C: apply.c flip_coin
    pub(crate) fn flip_coin(&mut self, events: &mut Vec<GameEvent>) -> bool {
        if self.cannot_apply(events) {
            return false; // C doapply
        }
        self.observe_purse(); // xname
        let coin = self.gold_view(1);
        say(events, &Messages::you_flip(&coin, self.locale));
        let clumsy = self.h_or_e(Prop::Glib) || self.h_or_e(Prop::Fumbling);
        let dex = self.acurr(Attr::Dex);
        let lost = if self.plight.uinwater {
            Some(Messages::coin_tumbles_away(self.locale))
        } else if clumsy || (dex < 10 && self.rn2(dex as u32) == 0) {
            Some(Messages::coin_slips(self.locale))
        } else {
            None
        };
        if let Some(line) = lost {
            say(events, line);
            if let Some(coin) = self.getobj_gold(Some(1)) {
                self.dropx(coin, events);
            }
            return true;
        }
        let line = if self.hallucination() {
            Messages::coin_hallucinated(self.rn2(100) == 0, self.locale)
        } else {
            Messages::coin_comes_up(self.rn2(2) != 0, self.locale)
        };
        say(events, line);
        true
    }
}
