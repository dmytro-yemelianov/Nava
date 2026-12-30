//! Card B1: play follows the numbers of a ruleset's mechanics, not only the original's.

use std::sync::Arc;

use nethacked_arena::ItemLocation;
use nethacked_core::ac::ArmorSlot;
use nethacked_core::ActionAst;
use nethacked_data::ruleset::RulesetRef;
use nethacked_data::ruleset::{Factor, Lasting, MechanicsSection};
use nethacked_data::{create_item_record, CharacterConfig, ItemKindId as K, Ruleset};
use nethacked_dungeon::{DungeonLevel, Rect, Room, RoomType};
use nethacked_sim::attributes::Attr;
use nethacked_sim::worn::armor_mask;
use nethacked_sim::SimulationWorld;
use nethacked_types::{Buc, Tile};

use crate::shop_bill_tests::{eshk, shop, unpaid};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;

/// The world with `change` made to its ruleset's numbers, as a pack makes it.
fn tune(w: &mut SimulationWorld, change: impl FnOnce(&mut MechanicsSection)) {
    let mut rules = (*w.ruleset).clone();
    change(&mut rules.mechanics);
    w.ruleset = Arc::new(rules);
}

// C: shk.c get_cost, set_cost, rile_shk, pacify_shk
#[test]
fn a_shop_follows_the_price_factors_and_takes_back_its_own_surcharge() {
    let (mut w, shk) = shop();
    let sword = unpaid(&mut w, shk, K::LONG_SWORD, 2);
    let base = i64::from(w.ruleset.item_by_id(K::LONG_SWORD).unwrap().cost);
    // Cha 10 asks 4/3 of the list price and its enchantment
    let asked = |list: i64| (list * 4 * 10 / 3 + 5) / 10;
    assert_eq!(w.get_cost(sword, shk), asked(base + 2 * 10));
    assert_eq!(w.set_cost(sword, shk), (base + 2 * 10 + 1) / 2);
    tune(&mut w, |m| {
        m.prices.price_per_enchantment = 50;
        m.prices.offered = Factor::new(3, 4);
        m.prices.anger_surcharge = Factor::new(1, 1);
    });
    assert_eq!(w.get_cost(sword, shk), asked(base + 2 * 50));
    assert_eq!(w.set_cost(sword, shk), ((base + 100) * 30 / 4 + 5) / 10);

    let price = eshk(&w, shk).bill[0].price;
    w.rile_shk(shk);
    assert_eq!(eshk(&w, shk).bill[0].price, 2 * price);
    w.pacify_shk(shk, true);
    assert_eq!(eshk(&w, shk).bill[0].price, price);
}

#[test]
fn a_third_taken_back_is_the_quarter_that_c_takes() {
    let anger = MechanicsSection::default().prices.anger_surcharge;
    for price in 0..100 {
        assert_eq!(anger.share_of(price), (price + 2) / 3);
        assert_eq!(anger.share_back_of(price), (price + 3) / 4);
    }
}

const NEVER: u32 = 1_000_000;

/// The monsters, gold piles, boxes and all the items that one ordinary room is filled with,
/// its sleeper, gold, objects and box at one chance in the given numbers.
fn filled([sleeper, gold, object, boxes]: [u32; 4]) -> [usize; 4] {
    let mut w = one_hero::new(3);
    w.level = DungeonLevel::new_solid(Tile::Room);
    let room = Room::new(Rect::new(10, 3, 12, 8), RoomType::Normal);
    w.level.set_rooms(vec![room]);
    w.level.nroom = 1;
    tune(&mut w, |m| {
        let g = &mut m.generation;
        g.room_sleeper_one_in = sleeper;
        g.room_gold_one_in = gold;
        g.room_object_one_in = object;
        g.room_another_object_one_in = NEVER;
        g.room_box_one_in_per_room = Factor::new(boxes, 1);
    });
    let before = tally(&w);
    w.fill_ordinary_room(0, false, &mut Vec::new());
    let after = tally(&w);
    std::array::from_fn(|i| after[i] - before[i])
}

/// The monsters, gold piles, boxes and items of the world.
fn tally(w: &SimulationWorld) -> [usize; 4] {
    let count = |names: &[&str]| {
        let all = w.arena.items.values();
        all.filter(|i| names.contains(&i.name.as_str())).count()
    };
    [
        w.arena.actors.len(),
        count(&["gold piece"]),
        count(&["chest", "large box"]),
        w.arena.items.len(),
    ]
}

// C: mklev.c fill_ordinary_room
#[test]
fn a_room_is_filled_by_the_chances_of_the_ruleset() {
    let none = filled([NEVER; 4]);
    assert_eq!(none[..3], [0, 0, 0]);
    let all = filled([1, 1, NEVER, 1]);
    assert!(all[..3].iter().all(|&made| made >= 1), "{all:?}");
    // the objects come last, so nothing else differs
    let with_object = filled([NEVER, NEVER, 1, NEVER]);
    assert!(with_object[3] > none[3], "{with_object:?} {none:?}");
}

// C: allmain.c maybe_generate_rnd_mon
#[test]
fn a_new_monster_appears_as_often_as_the_ruleset_says() {
    let born = |one_in: u32| {
        let (mut w, _) = shop();
        tune(&mut w, |m| m.generation.new_monster_one_in = one_in);
        let before = w.arena.actors.len();
        for _ in 0..5 {
            w.step_player_action(ActionAst::Wait);
        }
        w.arena.actors.len() - before
    };
    assert_eq!(born(1_000_000), 0);
    assert!(born(1) >= 4);
}

/// The turns of confusion left after drinking a potion of that blessing.
fn confused_for(buc: Buc) -> u32 {
    let mut w = one_hero::new(3);
    tune(&mut w, |m| {
        m.durations.confusion = Lasting::new(500, 1, -100)
    });
    let hero = ItemLocation::CarriedBy(w.player_id);
    let potion = create_item_record(K::POT_CONFUSION, hero, buc);
    let potion = w.arena.spawn_item(potion);
    let carried = w.arena.items_carried_by(w.player_id);
    let slot = carried.iter().position(|&i| i == potion).unwrap();
    w.step_player_action(ActionAst::Quaff(Some(slot)));
    w.hero.afflictions.transient.confused
}

// C: potion.c peffect_confusion
#[test]
fn a_drink_lasts_as_long_as_the_ruleset_says() {
    let turns = [Buc::Blessed, Buc::Uncursed, Buc::Cursed].map(confused_for);
    // the turn of the drink has passed
    assert_eq!(turns, [399, 499, 599]);
}

/// A new world whose prayer timeout starts at 40, heard in major trouble up to `safe`.
fn praying(safe: u32) -> SimulationWorld {
    let mut rules = (*Ruleset::vanilla()).clone();
    rules.mechanics.prayer.timeout_at_start = 40;
    rules.mechanics.prayer.safe_timeout_major_trouble = safe;
    let config = CharacterConfig::default();
    let ruleset_ref = RulesetRef::vanilla();
    let mut w =
        SimulationWorld::new_with_character_and_ruleset(3, config, Arc::new(rules), ruleset_ref);
    // hit points critically low: major trouble
    let player = w.player_id;
    w.arena.actors[player].hp = 1;
    w
}

// C: u_init.c u_init_misc, pray.c can_pray
#[test]
fn prayer_follows_the_timeouts_of_the_ruleset() {
    assert_eq!(praying(30).gods.ublesscnt, 40);
    assert!(!praying(39).prayer_forecast().safe);
    assert!(praying(40).prayer_forecast().safe);
}

// The bound of `nethacked_pack`'s limits: every factor at its greatest, on the dearest thing.
// C: shk.c get_cost, rile_shk, pacify_shk, doinvbill
#[test]
fn the_greatest_prices_a_pack_may_ask_neither_overflow_nor_read_as_nothing() {
    let (mut w, shk) = shop();
    let mut rules = (*w.ruleset).clone();
    let kind = rules.item_by_id(K::LONG_SWORD).unwrap().name.clone();
    let def = rules.items.iter_mut().find(|i| i.name == kind).unwrap();
    def.cost = 100_000;
    rules.reindex();
    let prices = &mut rules.mechanics.prices;
    let most = Factor::new(100, 1);
    prices.asked_from_dunce_or_tourist = most;
    prices.asked_for_unidentified = most;
    prices.anger_surcharge = most;
    prices.price_per_enchantment = 1000;
    w.ruleset = Arc::new(rules);
    let hero = ItemLocation::CarriedBy(w.player_id);
    let shirt = create_item_record(K::HAWAIIAN_SHIRT, hero, Buc::Uncursed);
    let shirt = w.arena.spawn_item(shirt);
    w.setworn(Some(shirt), armor_mask(ArmorSlot::Shirt));
    w.progress.attr_base[Attr::Cha.index()] = 3;
    let sword = unpaid(&mut w, shk, K::LONG_SWORD, 127);
    // not seen, and an o_id that asks the surcharge for it
    let item = &mut w.arena.items[sword];
    (item.obj.dknown, item.obj.o_id) = (false, 4);
    let asked = (100_000 + 127 * 1000) * 100 * 100 * 2;
    assert_eq!(w.get_cost(sword, shk), asked);
    let bill = &mut w.arena.actors[shk].mon.eshk.as_mut().unwrap().bill;
    (bill[0].bo_id, bill[0].price) = (4, asked);

    w.rile_shk(shk);
    assert_eq!(eshk(&w, shk).bill[0].price, 101 * asked);
    w.pacify_shk(shk, true);
    assert_eq!(eshk(&w, shk).bill[0].price, asked);

    // five of them used up: more than 32 bits hold
    w.arena.actors[shk].mon.eshk.as_mut().unwrap().bill[0].bquan = 6;
    let window = w.used_up_window().join("\n");
    let total = (5 * asked).to_string();
    assert_eq!(window.matches(&total).count(), 2, "{window}");
}
