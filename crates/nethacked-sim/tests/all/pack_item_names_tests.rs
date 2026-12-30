//! The lines that name a pack's item say the pack's Ukrainian name (card R0).

use std::sync::Arc;

use nethacked_arena::{ItemId, ItemLocation};
use nethacked_data::{ItemKindId as K, Material};
use nethacked_sim::elements::ErodeType;
use nethacked_sim::obj_classes::ObjClasses;
use nethacked_sim::MonsterSpeciesId;
use nethacked_sim::{ActionAst, Buc, Coord, EndHow, GameEvent, Killer, SimulationWorld, Tile};
use nethacked_types::Locale;

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/turn.rs"]
mod turn;

use crate::y1_form_tests::in_form;

const HERE: Coord = Coord::new_unchecked(10, 10);
const EAST: Coord = Coord::new_unchecked(11, 10);

/// Adds to the rules of `w` a copy of `base` under `name`, called `uk`, as a pack does.
fn add_item(w: &mut SimulationWorld, base: K, name: &str, uk: &str) {
    add_item_of(w, base, name, uk, None);
}

fn add_item_of(w: &mut SimulationWorld, base: K, name: &str, uk: &str, material: Option<Material>) {
    let mut rules = (*w.ruleset).clone();
    let mut def = rules.item_by_id(base).unwrap().clone();
    (def.id, def.name, def.unique) = (None, name.into(), false);
    def.material = material;
    rules.items.push(def);
    let names = rules.i18n.entry("uk".into()).or_default();
    names.insert(name.into(), uk.into());
    rules.reindex();
    w.ruleset = Arc::new(rules);
    w.objects = ObjClasses::new(&w.ruleset);
    w.set_locale(Locale::Uk);
}

/// One `name` in her pack; its id and inventory index.
fn carry(w: &mut SimulationWorld, name: &str) -> (ItemId, usize) {
    let at = ItemLocation::CarriedBy(w.player_id);
    let item = w
        .ruleset
        .create_item_record(name, at, Buc::Uncursed)
        .unwrap();
    let id = w.arena.spawn_item(item);
    let pack = w.arena.items_carried_by(w.player_id);
    (id, pack.iter().position(|&i| i == id).unwrap())
}

/// The hero alone in a lit room, with nothing in her pack.
fn world() -> SimulationWorld {
    let mut w = one_hero::new(413);
    w.arena.actors.retain(|id, _| id == w.player_id);
    w.arena.items.clear();
    w.set_uwep(None);
    w.level.traps.clear();
    for (x, y) in (6..=14).flat_map(|x| (6..=14).map(move |y| (x, y))) {
        w.level.set_tile(Coord::new_unchecked(x, y), Tile::Room);
    }
    w.arena.actors.get_mut(w.player_id).unwrap().coord = HERE;
    w.player_nutrition = 500;
    turn::quiet(&mut w);
    w
}

fn lines(events: &[GameEvent]) -> Vec<String> {
    let line = |e: &GameEvent| match e {
        GameEvent::LogMessage { text } => Some(text.clone()),
        _ => None,
    };
    events.iter().filter_map(line).collect()
}

/// Every line of `said` that names the item says `uk`, and `wanted` is one of them.
fn says(said: &[String], wanted: &str, en: &str) {
    assert!(said.iter().any(|l| l == wanted), "{wanted}: {said:?}");
    assert!(!said.iter().any(|l| l.contains(en)), "{said:?}");
}

// C: eat.c fprefx, done_eating; allmain.c stop_occupation
#[test]
fn a_packs_food_is_eaten_and_interrupted_in_ukrainian() {
    let mut w = world();
    add_item(&mut w, K::FOOD_RATION, "moon cake", "місячний коржик");
    let (_, index) = carry(&mut w, "moon cake");
    let said = lines(&w.step_player_action(ActionAst::Eat(index)));
    says(&said, "Місячний коржик: смачно!", "moon cake");
    says(&said, "Ви доїдаєте: місячний коржик.", "moon cake");

    let (_, index) = carry(&mut w, "moon cake");
    w.player_nutrition = 500;
    let id = w
        .spawn_monster_near(MonsterSpeciesId::JACKAL, EAST)
        .unwrap();
    let m = w.arena.actors.get_mut(id).unwrap();
    (m.coord, m.is_peaceful, m.is_tame, m.movement) = (EAST, false, false, 12);
    let said = lines(&w.step_player_action(ActionAst::Eat(index)));
    says(&said, "Ви перестаєте їсти: місячний коржик.", "moon cake");
}

// C: eat.c eatspecial: a metallivore eats a ring
#[test]
fn a_metallivore_eats_a_packs_ring_under_its_ukrainian_name() {
    let mut w = in_form(MonsterSpeciesId::ROCK_MOLE, (50, 50));
    let (name, uk) = ("ring of tides", "каблучка припливів");
    add_item_of(&mut w, K::RIN_ADORNMENT, name, uk, Some(Material::Iron));
    let (ring, index) = carry(&mut w, name);
    let said = lines(&w.step_player_action(ActionAst::Eat(index)));
    assert!(!w.arena.items.contains_key(ring), "{said:?}");
    says(&said, "Каблучка припливів: смакота!", "ring of tides");
}

// C: objclass.h is_rustprone; trap.c erode_obj
#[test]
fn a_packs_iron_item_rusts_and_one_without_material_does_not() {
    for (material, eroded) in [(Some(Material::Iron), 1), (None, 0)] {
        let mut w = world();
        add_item_of(&mut w, K::LONG_SWORD, "moon blade", "клинок", material);
        let (blade, _) = carry(&mut w, "moon blade");
        w.erode_obj(blade, None, ErodeType::Rust, 0, &mut Vec::new());
        assert_eq!(w.arena.items[blade].erosion, eroded, "{material:?}");
    }
}

// C: o_init.c dodiscovered
#[test]
fn a_packs_amulet_is_in_the_discoveries_in_ukrainian() {
    let mut w = world();
    add_item(
        &mut w,
        K::AMULET_OF_ESP,
        "amulet of tides",
        "амулет припливів",
    );
    let (amulet, _) = carry(&mut w, "amulet of tides");
    w.observe_object(amulet);
    // a pack's type has no look of its own, so the list shows it once it is called something
    let row = w.obj_idx(amulet).unwrap();
    w.set_oc_uname_at(row, Some("tide".into()));
    let list = format!("{:?}", w.dodiscovered());
    assert!(list.contains("амулет припливів"), "{list}");
    assert!(!list.contains("of tides"), "{list}");
}

// C: objnam.c killer_xname; topten.c formatkiller
#[test]
fn a_death_by_a_packs_item_names_it_in_ukrainian() {
    let mut w = world();
    add_item(&mut w, K::LONG_SWORD, "moon blade", "місячний клинок");
    let (blade, _) = carry(&mut w, "moon blade");
    let name = w.killer_xname_observe(blade);
    assert_eq!(name, "a moon blade");
    for killer in [name.clone(), format!("kicking {name} barefoot")] {
        let killer = Killer::by(killer);
        let said = |locale| w.formatkiller(&killer, EndHow::Died, 200, locale);
        let uk = said(Locale::Uk);
        assert!(
            uk.contains("місячний клинок") && !uk.contains("moon"),
            "{uk}"
        );
        assert!(said(Locale::En).contains("a moon blade"));
    }
}

// C: topten.c formatkiller. Each name is put in once, the longest first
#[test]
fn a_name_put_into_a_death_is_not_looked_at_again() {
    let death = |names: &[(&str, &str)], killer: &str| {
        let mut w = world();
        for (en, uk) in names {
            add_item(&mut w, K::LONG_SWORD, en, uk);
        }
        w.formatkiller(&Killer::by(killer), EndHow::Died, 200, Locale::Uk)
    };
    let said = death(&[("rime", "паморозь (rime)")], "a rime");
    assert_eq!(said.matches("паморозь").count(), 1, "{said}");
    let both = [("moon blade", "клинок Moon (moon)"), ("moon", "місяць")];
    let said = death(&both, "a moon blade");
    assert!(said.contains("клинок Moon (moon)"), "{said}");
    assert!(!said.contains("місяць"), "{said}");
}
