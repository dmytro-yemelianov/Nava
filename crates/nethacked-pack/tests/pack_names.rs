//! A pack's names in other languages reach play (card R0): they travel with
//! the ruleset, outside its hash.

use std::collections::BTreeMap;

use nethacked_arena::ItemLocation;
use nethacked_pack::{
    build_from_files, load_nhpack_bytes, nhpack_to_bytes, ruleset_hash, Diagnostic, PackError,
    PackFiles,
};
use nethacked_sim::{Buc, SimulationWorld};
use nethacked_types::Locale;

const ITEMS: &str = r#"
[[item]]
name = "moon blade"
new = true
class = "Weapon"
material = "Iron"
weight = 40
cost = 15
damage_small = [1, 8]
damage_large = [1, 12]
ac_bonus = 0
is_container = false
is_bag_of_holding = false
oc_magic = false
nutrition = 0

[[item]]
name = "wand of rime"
new = true
class = "Wand"
material = "Glass"
weight = 7
cost = 150
damage_small = [0, 0]
damage_large = [0, 0]
ac_bonus = 0
is_container = false
is_bag_of_holding = false
oc_magic = true
nutrition = 0
"#;

const UK: &str = r#"
"moon blade" = "місячний клинок"
"wand of rime" = "жезл паморозі"
"#;

fn files() -> PackFiles {
    PackFiles(BTreeMap::from([
        (
            "pack.toml".into(),
            "id = 'names'\nname = 'Names'\nversion = '1.0.0'\nbase = 'vanilla'\n".into(),
        ),
        ("items.toml".into(), ITEMS.into()),
        ("i18n/uk.toml".into(), UK.into()),
    ]))
}

/// What the hero calls a `name` of her pack that she knows fully.
fn called(world: &mut SimulationWorld, name: &str) -> String {
    let at = ItemLocation::CarriedBy(world.player_id);
    let record = world.ruleset.create_item_record(name, at, Buc::Uncursed);
    let mut item = record.unwrap();
    (item.obj.known, item.obj.bknown, item.obj.dknown) = (true, true, true);
    let id = world.arena.spawn_item(item);
    world.doname(id)
}

#[test]
fn a_packs_item_is_named_in_the_packs_translation() {
    let (built, report) = build_from_files(&files()).unwrap();
    assert!(report.is_ok() && report.warnings.is_empty(), "{report:?}");
    let (rules, reference, _) = load_nhpack_bytes(&nhpack_to_bytes(&built)).unwrap();
    let mut world =
        SimulationWorld::new_with_character_and_ruleset(1, Default::default(), rules, reference);
    for (name, uk) in [
        ("moon blade", "місячний клинок"),
        ("wand of rime", "жезл паморозі"),
    ] {
        world.set_locale(Locale::Uk);
        let said = called(&mut world, name);
        assert!(said.contains(uk) && !said.contains(name), "{said}");
        world.set_locale(Locale::En);
        let said = called(&mut world, name);
        assert!(said.contains(name), "{said}");
    }
}

#[test]
fn translations_travel_with_the_ruleset_outside_its_hash() {
    let (built, _) = build_from_files(&files()).unwrap();
    let mut bare = files();
    bare.0.remove("i18n/uk.toml");
    let (without, _) = build_from_files(&bare).unwrap();
    assert_eq!(built.hash, without.hash);
    assert_eq!(ruleset_hash(&built.ruleset), built.hash);
}

#[test]
fn an_empty_translation_is_refused() {
    for empty in ["", "  "] {
        let mut files = files();
        let uk = files.0.get_mut("i18n/uk.toml").unwrap();
        *uk = uk.replace("місячний клинок", empty);
        let Err(PackError::Invalid(report)) = build_from_files(&files) else {
            panic!("{empty:?} is accepted");
        };
        let said = |d: &Diagnostic| d.message == "empty translation: moon blade";
        assert!(report.errors.iter().any(said), "{:?}", report.errors);
    }
}
