//! The material of an item (card R0): a pack names it for an item it adds.

use std::collections::BTreeMap;

use nethacked_data::items::Material;
use nethacked_pack::{build_from_files, PackError, PackFiles};

const BLADE: &str = r#"
[[item]]
name = "moon blade"
new = true
class = "Weapon"
weight = 40
cost = 15
damage_small = [1, 8]
damage_large = [1, 12]
ac_bonus = 0
is_container = false
is_bag_of_holding = false
oc_magic = false
nutrition = 0
"#;

fn files(items: &str) -> PackFiles {
    let manifest = "id = 'm'\nname = 'M'\nversion = '1.0.0'\nbase = 'vanilla'\n";
    PackFiles(BTreeMap::from([
        ("pack.toml".into(), manifest.into()),
        ("items.toml".into(), items.into()),
    ]))
}

#[test]
fn a_new_item_has_the_material_it_names_and_warns_without_one() {
    let iron = format!("{BLADE}material = \"Iron\"\n");
    let (pack, report) = build_from_files(&files(&iron)).unwrap();
    assert!(report.warnings.is_empty(), "{report:?}");
    let blade = pack.ruleset.item("moon blade").unwrap();
    assert_eq!(blade.material(), Material::Iron);

    let (_, report) = build_from_files(&files(BLADE)).unwrap();
    let warned = |w: &nethacked_pack::Diagnostic| {
        w.entry == "moon blade" && w.field.as_deref() == Some("material")
    };
    assert!(report.warnings.iter().any(warned), "{report:?}");
}

#[test]
fn the_material_of_a_c_item_cannot_be_changed() {
    let patch = "[[item]]\nname = \"long sword\"\nmaterial = \"Silver\"\n";
    let Err(PackError::Invalid(report)) = build_from_files(&files(patch)) else {
        panic!("accepted");
    };
    let said = |e: &nethacked_pack::Diagnostic| {
        e.entry == "long sword" && e.message == "the material of a C item cannot be changed"
    };
    assert!(report.errors.iter().any(said), "{report:?}");
}
