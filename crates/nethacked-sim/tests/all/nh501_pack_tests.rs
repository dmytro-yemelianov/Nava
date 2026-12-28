//! T2 of M8D: what NetHack 5.0.1 changed in the pack, containers, making and
//! naming, where no trace goes.

use nethacked_arena::{CorpseSpecies, ItemId, ItemLocation};
use nethacked_core::{ActionAst, Reply};
use nethacked_data::{corpses::rider_revival_time, ItemKindId as K, MonsterSpeciesId as M};
use nethacked_i18n::LootWhat;
use nethacked_sim::{Buc, SimulationWorld};
use nethacked_types::{Locale, CORPSTAT_FEMALE, CORPSTAT_MALE};

#[path = "support/one_hero.rs"]
#[allow(dead_code)]
mod one_hero;
#[path = "support/pack_hero.rs"]
#[allow(dead_code)]
mod pack_hero;

use pack_hero::{act, carry_spe, hero, new_object};

fn asked(w: &SimulationWorld) -> String {
    w.pending_question().map(|q| q.text).unwrap_or_default()
}

fn here(w: &SimulationWorld) -> ItemLocation {
    ItemLocation::Floor(w.hero_coord())
}

fn chest(w: &mut SimulationWorld) -> ItemId {
    let at = here(w);
    let chest = new_object(w, K::CHEST, at, Buc::Uncursed, 0);
    let item = &mut w.arena.items[chest];
    (item.locked, item.trapped) = (false, false);
    (item.obj.cknown, item.obj.lknown) = (false, false);
    chest
}

// C: pickup.c dotip, tipcontainer_gettarget
#[test]
fn a_chest_is_asked_where_to_tip_only_if_there_is_a_choice() {
    let mut w = hero();
    chest(&mut w);
    let sack = carry_spe(&mut w, K::SACK, Buc::Uncursed, 0);
    act(&mut w, ActionAst::Tip);
    assert_eq!(asked(&w), "There is a chest here, tip it?");
    act(&mut w, ActionAst::Answer(Reply::Yes));
    assert_eq!(asked(&w), "Where to tip the contents of a chest");
    let rows = w.pending_question().unwrap().rows;
    assert_eq!(rows[0].text, "on the floor");
    act(&mut w, ActionAst::Answer(Reply::Quit));
    // a sack that she knows to be locked takes nothing
    w.arena.items[sack].locked = true;
    w.arena.items[sack].obj.lknown = true;
    act(&mut w, ActionAst::Tip);
    assert_eq!(asked(&w), "There is a chest here, tip it onto the floor?");
    let turn = w.scheduler.turn;
    act(&mut w, ActionAst::Answer(Reply::Yes));
    assert!(w.pending.is_none() && w.scheduler.turn == turn + 1);
}

// C: pickup.c menu_loot; invent.c getobj
#[test]
fn the_questions_about_loot_name_the_container() {
    let mut w = hero();
    let sack = carry_spe(&mut w, K::SACK, Buc::Uncursed, 0);
    let name = w.doname_observe(sack);
    for (what, asks) in [
        (LootWhat::KindsOut, "Take what type of objects out of"),
        (LootWhat::KindsIn, "Put what type of objects into"),
        (LootWhat::Out, "Take what out of"),
        (LootWhat::In, "Put what into"),
        (LootWhat::Stash, "What do you want to stash in"),
    ] {
        assert_eq!(w.loot_what(sack, what), format!("{asks} {name}?"));
    }
}

fn corpse(w: &mut SimulationWorld, species: M, spe: i8, invlet: char) -> ItemId {
    let id = carry_spe(w, K::CORPSE, Buc::Uncursed, spe);
    let item = &mut w.arena.items[id];
    item.corpse_species = Some(CorpseSpecies::Vanilla(species.c_name().into()));
    item.obj.invlet = invlet;
    id
}

// C: invent.c display_pickinv
#[test]
fn the_pack_tells_the_sex_of_corpses_that_do_not_merge() {
    let mut w = hero();
    let he = corpse(&mut w, M::NEWT, CORPSTAT_MALE, 'a');
    corpse(&mut w, M::NEWT, CORPSTAT_FEMALE, 'b');
    let puzzling = w.puzzling_pack();
    let told = w.doname_with_cgender(he, puzzling.as_ref());
    assert!(told.contains("male newt corpse"), "{told}");
    let plain = w.doname_with_cgender(he, None);
    assert!(!plain.contains("male"), "{plain}");
}

// C: pickup.c autopick_testobj
#[test]
fn a_bag_that_blows_up_is_not_picked_up() {
    for (in_use, taken) in [(false, true), (true, false)] {
        let mut w = hero();
        assert!(w.set_option("autopickup").accepted);
        assert!(w.set_option("pickup_types:(").accepted);
        let mut to = w.hero_coord();
        to.x += 1;
        let bag = new_object(&mut w, K::SACK, ItemLocation::Floor(to), Buc::Uncursed, 0);
        w.arena.items[bag].obj.in_use = in_use;
        act(&mut w, ActionAst::Move(nethacked_types::Direction::East));
        assert_eq!(w.invent().contains(&bag), taken);
    }
}

// C: mkobj.c rider_revival_time
#[test]
fn a_rider_rests_longer() {
    let first = |death, retry| rider_revival_time(death, retry, |_| 0);
    assert_eq!((first(false, false), first(true, false)), (18, 12));
    assert_eq!((first(false, true), first(true, true)), (3, 3));
    let mut sides = Vec::new();
    let last = rider_revival_time(false, false, |n| {
        sides.push(n);
        1
    });
    assert_eq!((last, sides), (67, vec![4; 67 - 18]));
}

// C: lock.c maybe_reset_magic_key
#[test]
fn the_master_key_that_is_cursed_opens_no_more_by_magic() {
    let mut w = hero();
    let key = carry_spe(&mut w, K::SKELETON_KEY, Buc::Uncursed, 0);
    let artifact = "ART_MASTER_KEY_OF_THIEVERY";
    w.arena.items[key].artifact_id = Some(artifact.into());
    w.carry.xlock.picktyp = i32::from(K::SKELETON_KEY.0);
    w.bless(key);
    assert!(w.carry.xlock.magic_key);
    w.curse(key);
    assert!(!w.carry.xlock.magic_key);
}

// C: do_name.c do_oname
#[test]
fn an_artifact_that_resists_a_name_is_found_out() {
    let mut w = hero();
    let sting = carry_spe(&mut w, K::ELVEN_DAGGER, Buc::Uncursed, 0);
    w.arena.items[sting].artifact_id = Some("ART_STING".into());
    assert!(w.undiscovered_artifact("ART_STING"));
    let item = pack_hero::index(&w, sting);
    let name = "Biter".to_string();
    let said = act(&mut w, ActionAst::NameItem { item, name });
    assert!(said.iter().any(|l| l.contains("resists")), "{said:?}");
    assert!(!w.undiscovered_artifact("ART_STING"));
}

// C: eat.c eatcorpse; mondata.h's noncorporeal is of ghosts, so a wraith tastes
// as before
#[test]
fn a_ghost_has_a_taste_of_its_own() {
    let mut w = hero();
    let id = corpse(&mut w, M::GHOST, 0, 'a');
    w.arena.items[id].obj.age = w.scheduler.turn as i64;
    let item = pack_hero::index(&w, id);
    let said = act(&mut w, ActionAst::Eat(item));
    let taste = "This tastes remarkable!";
    assert!(said.iter().any(|l| l == taste), "{said:?}");
}

// C: apply.c light_cocktail; iactions.c itemactions
#[test]
fn lit_potions_are_counted_and_a_leash_is_attached() {
    use nethacked_i18n::{ApplyTo, ItemDeed, Messages};
    let snuffed = |n| Messages::you_snuff_the_potion(n, Locale::En);
    assert_eq!(snuffed(1), "You snuff the lit potion.");
    assert_eq!(snuffed(3), "You snuff the 3 lit potions.");
    let leash = |pet: Option<&str>| {
        let pet = pet.map(str::to_string);
        ItemDeed::Apply(ApplyTo::Leash { pet }).text(Locale::En)
    };
    assert_eq!(leash(None), "Attach this leash to a pet");
    assert_eq!(leash(Some("Hachi")), "Detach this leash from Hachi");
}
