//! The prices of shk.c (card B1): what a shopkeeper asks for an object
//! (`get_cost`), what he offers for it (`set_cost`, in `price`), the price a
//! name shows (`get_cost_of_shop_item`, `doname_with_price`) and the prices
//! that change on a bill (`alter_cost`, `gem_learned`).

mod price;
mod usage;

use nava_arena::{ActorId, ItemId, ItemLocation};
use nava_data::{Material, ObjIdx};
use nava_dungeon::room::{rtype::SHOPBASE, ROOMOFFSET};
use nava_i18n::Messages;
use nava_types::{Coord, ItemClass, BUFSZ};

use crate::attributes::Attr;
use crate::events::GameEvent;
use crate::world::SimulationWorld;

/// C's `tmp = (tmp * multiplier) / divisor` with its roundoff tweak.
// C: shk.c get_cost
fn scaled(tmp: i64, multiplier: i64, divisor: i64) -> i64 {
    let tmp = tmp * multiplier;
    if divisor > 1 {
        // tmp = (((tmp * 10) / divisor) + 5) / 10
        (tmp * 10 / divisor + 5) / 10
    } else {
        tmp
    }
}

impl SimulationWorld {
    /// C `get_cost(obj, shkp)`: what `shkp` asks of the hero for one of
    /// `obj` (an angry one adds his surcharge).
    // C: shk.c get_cost
    pub fn get_cost(&self, obj: ItemId, shkp: ActorId) -> i64 {
        let prices = self.ruleset.mechanics.prices;
        let mut tmp = self.getprice(obj, false);
        let (mut multiplier, mut divisor) = (1, 1);
        if tmp == 0 {
            tmp = 5;
        }
        // shopkeeper may notice if the player isn't very knowledgeable -
        // especially when gem prices are concerned
        if let Some(otyp) = self.unknown_type(obj) {
            let item = &self.arena.items[obj];
            let glass = otyp.kind().filter(|_| {
                item.class == ItemClass::Gem && self.oc_material_at(otyp) == Material::Glass
            });
            if let Some(glass) = glass {
                tmp = self.glass_price(glass);
            } else if self.oid_price_adjustment(item, item.obj.o_id) {
                // unid'd, arbitrarily impose surcharge
                let surcharge = prices.asked_for_unidentified;
                surcharge.stack(&mut multiplier, &mut divisor);
            }
        }
        if self.wears_dunce_cap() || self.touristy() {
            let surcharge = prices.asked_from_dunce_or_tourist;
            surcharge.stack(&mut multiplier, &mut divisor);
        }
        let (m, d) = match self.acurr(Attr::Cha) {
            c if c > 18 => (1, 2),
            18 => (2, 3),
            c if c >= 16 => (3, 4),
            c if c <= 5 => (2, 1),
            c if c <= 7 => (3, 2),
            c if c <= 10 => (4, 3),
            _ => (1, 1),
        };
        tmp = scaled(tmp, multiplier * m, divisor * d);
        if tmp <= 0 {
            tmp = 1;
        }
        // the artifact prices in artilist[] are also used as a score bonus
        if self.arena.items[obj].artifact_id.is_some() {
            tmp *= 4;
        }
        // anger surcharge should match rile_shk's
        if self.eshk(shkp).is_some_and(|e| e.surcharge) || self.shk_angry(shkp) {
            tmp += prices.anger_surcharge.share_of(tmp);
        }
        tmp
    }

    /// C `get_pricing_units(obj)`: its quantity; a glob's, its weight in
    /// units of its type's weight, rounded up.
    // C: shk.c get_pricing_units
    pub fn get_pricing_units(&self, obj: ItemId) -> i64 {
        let item = &self.arena.items[obj];
        let mut units = i64::from(item.quantity);
        let otyp = self.otyp_of(item);
        if crate::mkobj::kinds::is_pudding(otyp) {
            let unit_weight = otyp
                .and_then(|k| self.ruleset.item_by_id(k))
                .map_or(0, |d| i64::from(d.weight));
            let wt = i64::from(if item.weight > 0 {
                item.weight
            } else {
                self.weight(obj)
            });
            if unit_weight != 0 {
                units = (wt + unit_weight - 1) / unit_weight;
            }
        }
        units
    }

    /// The outermost container of `obj` (C's walk up `ocontainer`).
    pub(crate) fn top_container(&self, obj: ItemId) -> ItemId {
        let mut top = obj;
        while let ItemLocation::InContainer(c) = self.arena.items[top].location {
            top = c;
        }
        top
    }

    /// C `get_obj_location(obj, &x, &y, CONTAINED_TOO)`.
    pub(crate) fn obj_location_contained(&self, obj: ItemId) -> Option<Coord> {
        self.get_obj_location(self.top_container(obj))
    }

    /// C `shop_keeper(rmno)` behind `&self`: the room's resident shopkeeper.
    /// C riles an angry one without his surcharge here; [`Self::riled_price`] and
    /// `get_cost` count it in, and `shop_keeper` of the next step keeps it.
    // C: shk.c shop_keeper
    pub(crate) fn resident_shk(&self, rmno: u8) -> Option<ActorId> {
        let room = self.svr_room(usize::from(rmno.checked_sub(ROOMOFFSET)?))?;
        room.resident.filter(|&m| self.eshk(m).is_some())
    }

    /// C `get_cost_of_shop_item(obj, &nochrg)`: the price of `obj` in the
    /// shop the hero is in, with its contents'; `nochrg` 1 for no charge,
    /// 0 for the shop's, -1 for an object outside any shop.
    // C: shk.c get_cost_of_shop_item
    pub fn get_cost_of_shop_item(&self, obj: ItemId, nochrg: &mut i32) -> i64 {
        *nochrg = -1; // assume 'not applicable'
        let ushops = self.hero_rooms.ushops[0];
        let item = &self.arena.items[obj];
        if ushops == 0 || item.class == ItemClass::Coin || self.is_bc(obj) {
            return 0;
        }
        let Some(at) = self.obj_location_contained(obj) else {
            return 0;
        };
        if self.in_rooms(at, SHOPBASE).first().copied().unwrap_or(0) != ushops {
            return 0;
        }
        let Some(shkp) = self
            .resident_shk(self.inside_shop(at))
            .filter(|&m| self.inhishop(m))
        else {
            return 0;
        };
        let top = self.top_container(obj);
        let shk = self.eshk(shkp).map(|e| e.shk);
        let top_floor = matches!(self.arena.items[top].location, ItemLocation::Floor(_));
        let freespot = top_floor && shk.is_some_and(|s| s.x == at.x as i16 && s.y == at.y as i16);
        // no_charge is only set for floor items inside shop proper; items on
        // freespot are implicitly 'no charge'
        *nochrg = i32::from(top_floor && (item.obj.no_charge || freespot));
        let carried = self.arena.items[top].location == ItemLocation::CarriedBy(self.player_id);
        let mut cost = 0;
        if if carried {
            item.obj.unpaid
        } else {
            *nochrg == 0
        } {
            cost = self.get_pricing_units(obj) * self.get_cost(obj, shkp);
        }
        if self.has_contents(obj) && !freespot {
            cost += self.contained_cost_of(obj, shkp, 0, false, true);
        }
        cost
    }

    /// C `alter_cost(obj, amt)`: a new price for `obj` on the bill it is on:
    /// `get_cost`'s if `amt` is 0, else `|amt|`; a lower one only if `amt`
    /// is negative.
    // C: shk.c alter_cost
    pub fn alter_cost(&mut self, obj: ItemId, amt: i64) {
        // C walks next_shkp(shkp, TRUE) on from the shopkeeper it tried,
        // which finds him again if obj is not on his bill (C loops there for
        // ever); here the walk goes on to the next one
        let Some(shkp) = self.bill_shk_of(obj) else {
            return;
        };
        let Some(bp) = self.onbill(obj, Some(shkp), true) else {
            return;
        };
        let new_price = match amt {
            0 => self.get_cost(obj, shkp),
            a => a.abs(),
        };
        let bill = self.bill_mut(shkp, bp);
        if new_price > bill.price || amt < 0 {
            bill.price = new_price;
            // update_inventory(): the clients redraw from the world
        }
    }

    /// C `gem_learned(oindx)`: the gems of type `oindx` (the engine's row of
    /// `objects[]`, [`nava_data::ObjIdx`]; every gem for C's
    /// `STRANGE_OBJECT`, a negative `oindx` here) on any bill take
    /// `get_cost`'s price again.
    // C: shk.c gem_learned
    #[allow(clippy::ptr_arg)] // C's `events` vector, kept where nothing is said yet
    pub fn gem_learned(&mut self, oindx: i32, _events: &mut Vec<GameEvent>) {
        for shkp in self.shks_with_bill() {
            let bill = self.eshk(shkp).map(|e| e.bill.clone()).unwrap_or_default();
            for (i, bp) in bill.iter().enumerate() {
                // C goes on without a step to the next entry: an object she used up, which
                // is on no list here, leaves the rest of the bill as it was
                let Some(obj) = self.find_oid(bp.bo_id) else {
                    break;
                };
                let otyp = self.otyp(obj).map(|k| i32::from(k.obj_index().0));
                let class = self.arena.items[obj].class;
                if (oindx >= 0 && otyp == Some(oindx)) || (oindx < 0 && class == ItemClass::Gem) {
                    let price = self.get_cost(obj, shkp);
                    self.arena.actors[shkp].mon.eshk.as_mut().unwrap().bill[i].price = price;
                }
            }
        }
    }

    /// C `record_price_quote(otyp, price, buyprice)`: the lowest and highest
    /// prices the hero saw for a type.
    // C: shk.c record_price_quote
    pub fn record_price_quote(&mut self, otyp: ObjIdx, price: u64, buyprice: bool) {
        let row = self.objects.row_mut(otyp);
        let seen = match buyprice {
            true => &mut row.buy_seen,
            false => &mut row.sell_seen,
        };
        let (min, max) = seen.unwrap_or((price, price));
        *seen = Some((min.min(price), max.max(price)));
    }

    /// C `append_price_quote(buf, &eos, otyp)`: " {buy 10-20 sell 5}", if the
    /// hero saw a price and the line has room for it.
    // C: shk.c append_price_quote
    pub fn append_price_quote(&self, buf: &mut String, otyp: ObjIdx) {
        let row = self.objects.row(otyp);
        let quote = Messages::price_quote_suffix(row.buy_seen, row.sell_seen, self.locale);
        if buf.chars().count() + quote.chars().count() < BUFSZ - 1 {
            buf.push_str(&quote);
        }
    }

    /// `doname_base`'s quote of `obj` with the option `price_quotes`: what the
    /// hero saw asked and offered for a type she does not know, if she saw the
    /// object (`dknown`).
    // C: part of `doname_base` (objnam.c)
    pub(crate) fn shown_quote(&self, obj: ItemId, dknown: bool) -> String {
        let mut quote = String::new();
        if !self.options.price_quotes || self.move_ctx.suppress_price != 0 {
            return quote;
        }
        let unknown = |i: &ObjIdx| dknown && !self.oc_name_known_at(*i);
        if let Some(otyp) = self.obj_idx(obj).filter(unknown) {
            self.append_price_quote(&mut quote, otyp);
        }
        quote
    }

    /// The price that `doname`, or `doname_with_price` (`with_price`), shows of
    /// `obj` is remembered for its type, with the option off, too. The names
    /// here read the world, so each `&mut` one calls this after it; a price
    /// on the bill was already remembered when it was put there.
    // C: part of `doname_base` (objnam.c)
    pub fn record_shown_price(&mut self, obj: ItemId, with_price: bool) {
        if self.move_ctx.suppress_price != 0 {
            return;
        }
        let price = match self.unpaid_quote(obj) {
            Some((_, price, _)) => price,
            None if with_price => match self.get_cost_of_shop_item(obj, &mut 0) {
                price if price > 0 => price,
                _ => return,
            },
            None => return,
        };
        let Some(otyp) = self.obj_idx(obj) else {
            return;
        };
        let quan = i64::from(self.arena.items[obj].quantity.max(1));
        self.record_price_quote(otyp, (price / quan).max(0) as u64, true);
    }

    /// C `doname_with_price(obj)`: `doname`, and the price an object in a
    /// shop shows.
    // C: objnam.c doname_with_price
    pub fn doname_with_price(&self, obj: ItemId) -> String {
        let suffix = self.shop_price_suffix(obj, |w, price| {
            nava_i18n::currency(price, w.locale).to_string()
        });
        self.with_price(obj, self.doname(obj), &suffix)
    }

    /// `name` of `obj` with the price `asked` for it, which takes the place
    /// of `price_quotes`' quote.
    // C: part of `doname_base` (objnam.c)
    pub(crate) fn with_price(&self, obj: ItemId, name: String, asked: &str) -> String {
        if asked.is_empty() {
            return name;
        }
        let dknown = self.arena.items[obj].obj.dknown || self.observes();
        let quote = self.shown_quote(obj, dknown);
        name.strip_suffix(quote.as_str())
            .unwrap_or(&name)
            .to_owned()
            + asked
    }

    /// `doname_base`'s price of an object not on a bill (objnam.c:1663):
    /// " (for sale, 5 zorkmids)", " (contents, ..)" or " (no charge)".
    /// `unit` is C's `currency(price)`. None while `iflags.suppress_price`
    /// is set (objnam.c:1652).
    // C: objnam.c doname_base
    pub(crate) fn shop_price_suffix(
        &self,
        obj: ItemId,
        unit: impl FnOnce(&Self, i64) -> String,
    ) -> String {
        if self.move_ctx.suppress_price != 0 {
            return String::new();
        }
        if self.is_unpaid(obj) {
            return String::new(); // doname's own " (unpaid, ..)"
        }
        let mut nochrg = 0;
        let price = self.get_cost_of_shop_item(obj, &mut nochrg);
        if price > 0 {
            let unit = unit(self, price);
            Messages::for_sale_suffix(nochrg != 0, price, &unit, self.locale)
        } else if nochrg > 0 {
            Messages::no_charge_suffix(self.locale).into()
        } else {
            String::new()
        }
    }
}
