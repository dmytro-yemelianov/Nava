//! An item that a rule pack adds has no C id (card R0): its price and its
//! cancelling come from its definition.

use std::sync::Arc;

use nethacked_arena::{ItemId, ItemLocation};
use nethacked_data::ItemKindId as K;
use nethacked_sim::obj_classes::ObjClasses;
use nethacked_sim::{Buc, Direction, SimulationWorld};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[allow(dead_code)]
#[path = "support/pack_hero.rs"]
mod pack_hero;

use crate::by_zap_tests::zap;
use crate::p1_pay_tests::store;

/// Adds to the rules of `w` a copy of `base` under `name`, as a pack does.
/// The object types start afresh, so that the new one has its row.
fn add_item(w: &mut SimulationWorld, base: K, name: &str) {
    let mut rules = (*w.ruleset).clone();
    let mut def = rules.item_by_id(base).unwrap().clone();
    (def.id, def.name, def.unique) = (None, name.into(), false);
    rules.items.push(def);
    rules.reindex();
    w.ruleset = Arc::new(rules);
    w.objects = ObjClasses::new(&w.ruleset);
}

/// One `name` at `at`, seen but with nothing else known of it.
fn put(w: &mut SimulationWorld, name: &str, at: ItemLocation, buc: Buc, spe: i8) -> ItemId {
    let mut item = w.ruleset.create_item_record(name, at, buc).unwrap();
    item.enchantment = spe;
    item.obj.dknown = true;
    w.arena.spawn_item(item)
}

// C: shk.c getprice, get_cost, set_cost, record_price_quote
#[test]
fn a_packs_item_is_asked_and_offered_the_price_of_its_definition() {
    let (mut w, shk) = store(0);
    add_item(&mut w, K::LONG_SWORD, "moon blade");
    let here = ItemLocation::Floor(w.hero_coord());
    let blade = put(&mut w, "moon blade", here.clone(), Buc::Uncursed, 0);
    let sword = put(&mut w, "long sword", here.clone(), Buc::Uncursed, 0);
    let asked = w.get_cost(sword, shk);
    assert!(asked > 5, "{asked}");
    assert_eq!(w.get_cost(blade, shk), asked);
    assert_eq!(w.set_cost(blade, shk), w.set_cost(sword, shk));
    assert!(w.set_cost(blade, shk) > 0);
    w.record_shown_price(blade, true);
    let row = w.obj_idx(blade).unwrap();
    let seen = w.objects.row(row).buy_seen;
    assert_eq!(seen, Some((asked as u64, asked as u64)));
}

// C: zap.c cancel_item: the general rule, for objects with no rule of their own
#[test]
fn cancellation_takes_the_magic_of_a_packs_items() {
    let mut w = pack_hero::hero();
    add_item(&mut w, K::WAN_COLD, "wand of rime");
    add_item(&mut w, K::SCR_IDENTIFY, "scroll of sorrow");
    add_item(&mut w, K::LONG_SWORD, "moon blade");
    let pack = ItemLocation::CarriedBy(w.player_id);
    let wand = put(&mut w, "wand of rime", pack.clone(), Buc::Blessed, 4);
    let scroll = put(&mut w, "scroll of sorrow", pack.clone(), Buc::Cursed, 0);
    let blade = put(&mut w, "moon blade", pack, Buc::Cursed, 3);
    let cancel = pack_hero::carry_spe(&mut w, K::WAN_CANCELLATION, Buc::Uncursed, 5);
    zap(&mut w, cancel, Direction::None);
    let item = |id: ItemId| &w.arena.items[id];
    assert_eq!(
        (item(wand).enchantment, item(wand).buc),
        (-1, Buc::Uncursed)
    );
    assert_eq!(w.otyp(scroll), Some(K::SCR_BLANK_PAPER));
    assert_eq!(item(scroll).buc, Buc::Uncursed);
    assert_eq!(
        (item(blade).enchantment, item(blade).buc),
        (0, Buc::Uncursed)
    );
}
