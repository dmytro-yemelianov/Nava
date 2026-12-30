//! Material and magic of a pack's item (which has no C id) are asked as those of
//! C's items are: by its definition. An item without a material is neither
//! organic nor metal.

use std::sync::Arc;

use nethacked_arena::{ActorId, ItemId, ItemLocation};
use nethacked_data::{ItemKindId as K, Material, WornMask};
use nethacked_sim::mgear::EatResult;
use nethacked_sim::mon_types::DogFood;
use nethacked_sim::obj_classes::ObjClasses;
use nethacked_sim::{ActionAst, Buc, Coord, Direction, SimulationWorld, Tile};
use nethacked_types::TrapType;

#[path = "support/gear.rs"]
mod gear;
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[allow(dead_code)]
#[path = "support/pack_hero.rs"]
mod pack_hero;

use crate::by_zap_tests::zap;
use crate::p1_pay_tests::store;
use gear::{give_worn, monster, said, tape};

const NAME: &str = "moon thing";

/// Adds to the rules of `w` a copy of `base` under [`NAME`], of `material`.
fn add_item(w: &mut SimulationWorld, base: K, material: Option<Material>) {
    let mut rules = (*w.ruleset).clone();
    let mut def = rules.item_by_id(base).unwrap().clone();
    (def.id, def.name, def.unique, def.material) = (None, NAME.into(), false, material);
    rules.items.push(def);
    rules.reindex();
    w.ruleset = Arc::new(rules);
    w.objects = ObjClasses::new(&w.ruleset);
    w.init_objects();
}

/// The material C's `base` has in this game.
fn material_of_kind(w: &SimulationWorld, base: K) -> Material {
    w.oc_material(base)
}

/// One new item, C's `base` or the pack's copy of it.
fn put(w: &mut SimulationWorld, base: Option<K>, at: ItemLocation) -> ItemId {
    let item = match base {
        Some(kind) => w
            .ruleset
            .create_item_record_by_id(kind, at, Buc::Uncursed)
            .unwrap(),
        None => w
            .ruleset
            .create_item_record(NAME, at, Buc::Uncursed)
            .unwrap(),
    };
    let id = w.arena.spawn_item(item);
    w.arena.items[id].obj.dknown = true;
    id
}

fn carried(w: &SimulationWorld) -> ItemLocation {
    ItemLocation::CarriedBy(w.player_id)
}

fn under(w: &SimulationWorld, mon: ActorId) -> ItemLocation {
    ItemLocation::Floor(w.arena.actors[mon].coord)
}

// C: mon.c meatmetal
#[test]
fn a_rust_monster_eats_a_packs_iron_item() {
    let mut w = pack_hero::hero();
    add_item(&mut w, K::LONG_SWORD, Some(Material::Iron));
    let mon = monster(&mut w, "rust monster", 11);
    let at = under(&w, mon);
    let blade = put(&mut w, None, at);
    let mut ate = EatResult::Nothing;
    said(&mut w, |w, ev| ate = w.meatmetal(mon, ev));
    assert_eq!(ate, EatResult::Ate);
    assert!(!w.arena.items.contains_key(blade));
}

// C: mon.c meatobj; objclass.h is_organic
#[test]
fn a_cube_eats_a_packs_wooden_item_and_engulfs_one_without_material() {
    for (material, eaten) in [(Some(Material::Wood), true), (None, false)] {
        let mut w = pack_hero::hero();
        add_item(&mut w, K::LONG_SWORD, material);
        let cube = monster(&mut w, "gelatinous cube", 11);
        let at = under(&w, cube);
        let thing = put(&mut w, None, at);
        said(&mut w, |w, ev| {
            let _ = w.meatobj(cube, ev);
        });
        let inside = w.minvent(cube).contains(&thing);
        assert_eq!(!w.arena.items.contains_key(thing), eaten, "{material:?}");
        assert_eq!(inside, !eaten, "{material:?}");
    }
}

// C: monmove.c gelcube_digests
#[test]
fn a_cube_digests_a_packs_wooden_item_it_carries() {
    for (material, digested) in [(Some(Material::Wood), true), (None, false)] {
        let mut w = pack_hero::hero();
        add_item(&mut w, K::LONG_SWORD, material);
        let cube = monster(&mut w, "gelatinous cube", 12);
        w.arena.actors[cube].is_peaceful = true;
        let at = ItemLocation::CarriedBy(cube);
        let thing = put(&mut w, None, at);
        for _ in 0..30 {
            w.step_player_action(ActionAst::Wait);
        }
        assert_eq!(!w.arena.items.contains_key(thing), digested, "{material:?}");
    }
}

// C: dog.c dogfood; objclass.h is_organic
#[test]
fn a_pet_cube_takes_a_packs_item_for_food_only_if_it_is_organic() {
    for (material, organic) in [(Some(Material::Wood), true), (None, false)] {
        let mut w = pack_hero::hero();
        add_item(&mut w, K::LONG_SWORD, material);
        let cube = monster(&mut w, "gelatinous cube", 11);
        let at = under(&w, cube);
        let thing = put(&mut w, None, at);
        let food = w.dogfood(cube, thing);
        assert_eq!(food == DogFood::Accfood, organic, "{material:?} {food:?}");
    }
}

// C: trap.c lava_damage; objclass.h is_organic
#[test]
fn lava_does_not_burn_a_packs_item_without_material() {
    for (material, burns) in [(Some(Material::Wood), true), (None, false)] {
        let mut w = pack_hero::hero();
        add_item(&mut w, K::LONG_SWORD, material);
        for x in 11..=12 {
            w.level.set_tile(Coord::new_unchecked(x, 5), Tile::Lava);
        }
        let at = carried(&w);
        let thing = put(&mut w, None, at);
        let throw = ActionAst::Throw {
            item: pack_hero::index(&w, thing),
            count: None,
            shotlimit: None,
            dir: Some(Direction::East),
        };
        let told = pack_hero::lines(&w.step_player_action(throw));
        assert_eq!(!w.arena.items.contains_key(thing), burns, "{told:?}");
    }
}

// C: muse.c use_misc (MUSE_BULLWHIP): a monster that hates silver
#[test]
fn a_whip_does_not_hand_a_packs_silver_weapon_to_a_vampire() {
    let mut w = pack_hero::hero();
    add_item(&mut w, K::DAGGER, Some(Material::Silver));
    let vampire = monster(&mut w, "vampire", 11);
    let a = &mut w.arena.actors[vampire];
    (a.mon.mux, a.mon.muy) = (10, 5);
    let whip = give_worn(
        &mut w,
        vampire,
        K::BULLWHIP,
        Buc::Uncursed,
        0,
        WornMask::W_WEP,
    );
    let at = carried(&w);
    let dagger = put(&mut w, None, at);
    w.set_uwep(Some(dagger));
    (w.attack.muse.misc, w.attack.muse.has_misc) = (Some(whip), 8); // MUSE_BULLWHIP
    tape(&mut w, &[("rn2", 4, 3)]);
    said(&mut w, |w, ev| {
        w.use_misc(vampire, ev);
    });
    let hero = ItemLocation::Floor(w.hero_coord());
    assert_eq!(w.arena.items[dagger].location, hero);
}

// C: trap.c wearing_iron_shoes, trapeffect_pit
#[test]
fn a_packs_iron_shoes_keep_the_spikes_off() {
    for (material, spiked) in [(Some(Material::Iron), false), (None, true)] {
        let mut w = pack_hero::hero();
        add_item(&mut w, K::IRON_SHOES, material);
        let at = carried(&w);
        let shoes = put(&mut w, None, at);
        w.setworn(Some(shoes), WornMask::W_ARMF);
        let pit = Coord::new_unchecked(11, 5);
        w.maketrap(pit, TrapType::SpikedPit, &mut Vec::new());
        let told = pack_hero::lines(&w.step_player_action(ActionAst::Move(Direction::East)));
        let hurt = told.iter().any(|l| l.contains("set of sharp iron spikes"));
        assert_eq!(hurt, spiked, "{material:?}: {told:?}");
    }
}

/// What one game makes of `base` (`copy` false) or of the pack's copy of it:
/// the same seed, so the two answer alike.
fn outcome<T>(
    seed: u64,
    base: K,
    copy: bool,
    act: impl Fn(&mut SimulationWorld, ItemId) -> T,
) -> T {
    let mut w = pack_hero::hero();
    let material = material_of_kind(&w, base);
    add_item(&mut w, base, Some(material));
    let at = carried(&w);
    let thing = put(&mut w, (!copy).then_some(base), at);
    one_hero::dice(&mut w, seed);
    act(&mut w, thing)
}

fn alike<T: PartialEq + std::fmt::Debug>(
    base: K,
    act: impl Fn(&mut SimulationWorld, ItemId) -> T + Copy,
) {
    for seed in 0..40 {
        let own = outcome(seed, base, false, act);
        assert_eq!(outcome(seed, base, true, act), own, "{base:?} seed {seed}");
    }
}

/// Zaps polymorph down at a stack of `quantity` of the object: what lies there.
fn polymorphed(
    w: &mut SimulationWorld,
    base: K,
    thing: ItemId,
    quantity: u32,
) -> Vec<(String, u32)> {
    let here = w.hero_coord();
    w.arena.items[thing].location = ItemLocation::Floor(here);
    w.arena.items[thing].quantity = quantity;
    let wand = pack_hero::carry_spe(w, K::WAN_POLYMORPH, Buc::Uncursed, 5);
    zap(w, wand, Direction::Down);
    let pile = w.arena.items_at_floor(here);
    // the pack's copy and C's object count as one
    let zapped = |id: ItemId| w.otyp(id).is_none_or(|k| k == base);
    let line = |id: &ItemId| {
        let item = &w.arena.items[*id];
        let name = match zapped(*id) {
            true => NAME.to_string(),
            false => format!("{:?}", w.otyp(*id)),
        };
        (name, item.quantity)
    };
    pile.iter().map(line).collect()
}

// C: zap.c poly_obj: a magic object tries to become a magic one
#[test]
fn polymorph_takes_a_packs_magic_item_for_magic() {
    let base = K::CLOAK_OF_MAGIC_RESISTANCE;
    alike(base, move |w, id| polymorphed(w, base, id, 1));
}

// C: zap.c poly_obj: gems of mineral backfire into rocks
#[test]
fn polymorph_takes_a_packs_mineral_for_mineral() {
    alike(K::LOADSTONE, |w, id| polymorphed(w, K::LOADSTONE, id, 20));
}

// C: read.c seffect_enchant_armor: nonmagical armor is easier to enchant
#[test]
fn enchant_armor_takes_a_packs_magic_armor_for_magic() {
    alike(K::CLOAK_OF_MAGIC_RESISTANCE, |w, id| {
        w.setworn(Some(id), WornMask::W_ARMC);
        let scroll = pack_hero::carry_spe(w, K::SCR_ENCHANT_ARMOR, Buc::Uncursed, 0);
        w.step_player_action(ActionAst::Read(pack_hero::index(w, scroll)));
        w.arena.items[id].enchantment
    });
}

// C: apply.c / read.c: flipping the pages of a book
#[test]
fn applying_a_packs_magic_book_shows_magic_ink() {
    alike(K::SPE_FIREBALL, |w, id| {
        let act = ActionAst::Apply(pack_hero::index(w, id));
        pack_hero::lines(&w.step_player_action(act)).split_off(1)
    });
}

// C: potion.c potion_dip: how many of a stack a dip changes
#[test]
fn a_dip_counts_a_packs_potion_as_magic() {
    alike(K::POT_BLINDNESS, |w, id| {
        w.arena.items[id].quantity = 10;
        let into = pack_hero::carry_spe(w, K::POT_BOOZE, Buc::Uncursed, 0);
        let dip = ActionAst::Dip {
            item_index: Some(pack_hero::index(w, id)),
            potion: Some(pack_hero::index(w, into)),
        };
        w.step_player_action(dip);
        w.arena.items.get(id).map(|i| i.quantity)
    });
}

// C: shk.c oid_price_adjustment: never of a glass gem
#[test]
fn a_packs_glass_gem_has_no_surcharge() {
    let (mut w, shk) = store(0);
    add_item(&mut w, K::LUCKSTONE, Some(Material::Glass));
    let at = ItemLocation::Floor(w.hero_coord());
    let gem = put(&mut w, None, at);
    let price = |w: &mut SimulationWorld, o_id| {
        let obj = &mut w.arena.items[gem].obj;
        (obj.o_id, obj.dknown) = (o_id, false);
        w.get_cost(gem, shk)
    };
    assert_eq!(price(&mut w, 4), price(&mut w, 5));
}

// C: shknam.c veggy_item
#[test]
fn a_packs_vegetable_is_vegetarian() {
    for (material, veggy) in [(Material::Veggy, true), (Material::Flesh, false)] {
        let mut w = pack_hero::hero();
        add_item(&mut w, K::APPLE, Some(material));
        let at = carried(&w);
        let food = put(&mut w, None, at);
        assert_eq!(w.veggy_item(Some(food), None), veggy, "{material:?}");
    }
}

// C: mon.c mpickgold
#[test]
fn a_monster_picks_up_a_packs_gold_coin_as_gold() {
    let mut w = pack_hero::hero();
    add_item(&mut w, K::GOLD_PIECE, Some(Material::Gold));
    let orc = monster(&mut w, "hill orc", 11);
    let at = under(&w, orc);
    put(&mut w, None, at);
    let told = said(&mut w, |w, ev| w.mpickgold(orc, ev));
    assert_eq!(told, ["The hill orc picks up some gold."]);
}

// C: trap.c burnarmor: "Your <material> <hat> ..."
#[test]
fn a_fire_trap_names_the_material_of_a_packs_helmet() {
    let mut named = false;
    for seed in 0..40 {
        let mut w = pack_hero::hero();
        add_item(&mut w, K::ELVEN_LEATHER_HELM, Some(Material::Leather));
        let at = carried(&w);
        let helm = put(&mut w, None, at);
        w.setworn(Some(helm), WornMask::W_ARMH);
        let trap = Coord::new_unchecked(11, 5);
        w.maketrap(trap, TrapType::Fire, &mut Vec::new());
        one_hero::dice(&mut w, seed);
        let told = pack_hero::lines(&w.step_player_action(ActionAst::Move(Direction::East)));
        assert!(!told.iter().any(|l| l.contains("mysterious")), "{told:?}");
        named |= told.iter().any(|l| l.contains("leather hat"));
    }
    assert!(named);
}

// C: zap.c cancel_item: one answer for `oc_magic`, the ruleset's
#[test]
fn cancellation_asks_the_rules_for_the_magic_of_cs_item_too() {
    for (magic, after) in [(true, 0), (false, 3)] {
        let mut w = pack_hero::hero();
        let mut rules = (*w.ruleset).clone();
        let whistle = rules
            .items
            .iter_mut()
            .find(|d| d.id == Some(K::TIN_WHISTLE));
        whistle.unwrap().oc_magic = magic;
        rules.reindex();
        w.ruleset = Arc::new(rules);
        let tool = pack_hero::carry_spe(&mut w, K::TIN_WHISTLE, Buc::Uncursed, 3);
        let wand = pack_hero::carry_spe(&mut w, K::WAN_CANCELLATION, Buc::Uncursed, 5);
        zap(&mut w, wand, Direction::None);
        assert_eq!(w.arena.items[tool].enchantment, after, "{magic}");
    }
}
