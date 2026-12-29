//! M8b I1: the order and the words of the pack under the options, against the lists
//! that C showed for `i`.

#[path = "support/pack.rs"]
mod support;

use nethacked_data::ItemKindId as K;
use nethacked_replay as oracle;
use nethacked_sim::{ActionAst, InvView, SimulationWorld};
use nethacked_types::Direction;
use support::{act, carry, floor, hero, letters, pack, steps, texts, HERE};
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;

fn listed(w: &mut SimulationWorld) -> Vec<nethacked_sim::InvRow> {
    match w.display_pickinv_observe(None, None) {
        InvView::Menu(rows) => rows,
        other => panic!("no menu: {other:?}"),
    }
}

// C: invent.c display_pickinv, sortloot; objnam.c doname
#[test]
fn the_pack_is_listed_as_c_lists_it_under_each_option() {
    for scene in [
        "i1-packorder",
        "i1-sortpack-off",
        "i1-uncursed",
        "i1-uncursed-on",
        "i1-sortloot-full",
        "i1-sortloot-none",
    ] {
        let trace = oracle::load(scene);
        let mut w = oracle::world_from_trace(&trace);
        for id in w.invent() {
            let kind = w.otyp(id).expect(scene);
            w.set_oc_name_known(kind, true);
        }
        let mut rows = texts(&listed(&mut w));
        // the purse is no object of the engine's pack
        rows.retain(|row| row != "Coins" && !row.ends_with("gold pieces"));
        let mut c = steps(&trace).remove(0).menu;
        c.retain(|row| row != "Coins" && !row.ends_with("gold pieces"));
        assert_eq!(rows, c, "{scene}");
    }
}

// C: invent.c reassign, addinv_core0
#[test]
fn without_fixinv_the_letters_close_up_and_a_new_object_is_the_last() {
    let mut w = hero();
    w.set_option("!fixinv");
    let apple = carry(&mut w, K::APPLE, 1);
    carry(&mut w, K::DAGGER, 1);
    carry(&mut w, K::ORANGE, 1);
    act(&mut w, ActionAst::Drop(0));
    assert_eq!(pack(&w), [('a', 1), ('b', 1)]);
    let dart = floor(&mut w, K::DART, 2, HERE);
    w.arena.destroy_item(apple);
    act(&mut w, ActionAst::PickUp);
    assert_eq!(pack(&w), [('a', 1), ('b', 1), ('c', 2)]);
    assert_eq!(w.inv_letter(dart), 'c');
    assert_eq!(letters(&listed(&mut w)), "acb"); // the weapons, then the food
                                                 // on again, the letters stay what they are
    w.set_option("fixinv");
    act(&mut w, ActionAst::Drop(0));
    assert_eq!(pack(&w), [('b', 1), ('c', 2)]);
}

// C: dothrow.c dofire: a wield that fails ends the queue
#[test]
fn a_welded_weapon_ends_the_plan_of_fire_assist() {
    let mut w = hero();
    let sword = carry(&mut w, K::LONG_SWORD, 1);
    carry(&mut w, K::BOW, 1);
    let arrows = carry(&mut w, K::ARROW, 5);
    w.arena.items[sword].buc = nethacked_types::Buc::Cursed;
    w.set_uwep(Some(sword));
    w.set_uquiver(Some(arrows));
    act(&mut w, ActionAst::Fire(Direction::East));
    assert_eq!(w.uwep(), Some(sword));
    assert_eq!(w.arena.items[arrows].quantity, 5);
}
