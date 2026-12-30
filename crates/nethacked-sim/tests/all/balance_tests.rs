//! Card B1: play follows the numbers of a ruleset's mechanics, not only the original's.

use std::sync::Arc;

use nethacked_data::ruleset::{Factor, MechanicsSection};
use nethacked_data::ItemKindId as K;
use nethacked_sim::SimulationWorld;

use crate::shop_bill_tests::{eshk, shop, unpaid};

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
