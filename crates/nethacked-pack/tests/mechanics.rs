//! Card B1: `mechanics.toml`, from its text to the ruleset.

use nethacked_data::ruleset::{Factor, MechanicsSection, Ruleset};
use nethacked_pack::{build_from_files, vanilla_pack_files, PackError, PackFiles};

fn pack(mechanics: &str) -> PackFiles {
    let manifest = "id = \"m\"\nname = \"M\"\nversion = \"1\"\nbase = \"vanilla\"\n";
    PackFiles(
        [("pack.toml", manifest), ("mechanics.toml", mechanics)]
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .into(),
    )
}

#[test]
fn a_name_left_out_has_the_originals_value() {
    let (built, _) = build_from_files(&pack("[prices]\noffered = { num = 2, den = 3 }\n")).unwrap();
    let mut expected = MechanicsSection::default();
    expected.prices.offered = Factor::new(2, 3);
    assert_eq!(built.ruleset.mechanics, expected);
}

#[test]
fn the_originals_values_are_not_written_and_move_no_hash() {
    let (built, _) = build_from_files(&vanilla_pack_files()).unwrap();
    assert!(vanilla_pack_files().0["mechanics.toml"].contains("price_per_enchantment = 10"));
    let json = serde_json::to_string(&Ruleset::vanilla().mechanics).unwrap();
    assert_eq!(json, "{}");
    assert_eq!(built.ruleset.mechanics, MechanicsSection::default());
}

/// The refusals of a pack whose `mechanics.toml` is `text`, joined.
fn refusals(text: &str) -> String {
    match build_from_files(&pack(text)) {
        Err(PackError::Invalid(report)) => report
            .errors
            .iter()
            .map(|e| e.message.clone())
            .collect::<Vec<_>>()
            .join("\n"),
        other => panic!("{text}: expected refusals, got {other:?}"),
    }
}

#[test]
fn a_number_out_of_range_is_refused_with_its_key_and_range() {
    for (text, expected) in [
        (
            "[prices]\noffered = { num = 1, den = 0 }\n",
            "prices.offered.den is 0: it must be from 1 to 1000",
        ),
        (
            "[prices]\nanger_surcharge = { num = 2000, den = 1 }\n",
            "prices.anger_surcharge.num is 2000: it must be from 0 to 1000",
        ),
        (
            "[prices]\nprice_per_enchantment = 2000000\n",
            "prices.price_per_enchantment is 2000000: it must be from 0 to 1000000",
        ),
        (
            "[generation]\nroom_another_object_one_in = 1\n",
            "generation.room_another_object_one_in is 1: it must be from 2 to 1000000",
        ),
        (
            "[generation]\nnew_monster_one_in = 0\n",
            "generation.new_monster_one_in is 0: it must be from 1 to 1000000",
        ),
        (
            "[durations]\nsleeping = { base = 25, spread = 10, per_blessing = -25 }\n",
            "durations.sleeping.per_blessing is -25: it must be from -24 to 24",
        ),
        (
            "[durations]\nsee_invisible = { base = 750, spread = 100, per_blessing = 1 }\n",
            "durations.see_invisible.per_blessing is 1: it must be from 0 to 0",
        ),
        (
            "[durations]\nprotection_layer_turns = 0\n",
            "durations.protection_layer_turns is 0: it must be from 1 to 255",
        ),
        (
            "[prayer]\ntimeout_after_gift = { base = 300, per_artifact = 2000000 }\n",
            "prayer.timeout_after_gift.per_artifact is 2000000: it must be from 0 to 1000000",
        ),
    ] {
        assert_eq!(refusals(text), expected);
    }
}

/// The table of docs/rule-packs.md says all the names and the original's values.
#[test]
fn the_documented_table_is_the_originals_values() {
    let docs = include_str!("../../../docs/rule-packs.md");
    let mut documented = toml::Table::new();
    for row in docs.lines().filter(|l| l.starts_with("| `")) {
        let mut cells = row.split('|').map(|c| c.trim().trim_matches('`'));
        let (Some(key), Some(value)) = (cells.nth(1), cells.next()) else {
            continue;
        };
        let Some((group, name)) = key.split_once('.') else {
            continue;
        };
        let parsed: toml::Table = toml::from_str(&format!("v = {value}")).unwrap();
        let group = documented
            .entry(group)
            .or_insert_with(|| toml::Value::Table(Default::default()));
        let group = group.as_table_mut().unwrap();
        group.insert(name.to_string(), parsed["v"].clone());
    }
    let exported: toml::Table = toml::from_str(&vanilla_pack_files().0["mechanics.toml"]).unwrap();
    assert_eq!(documented, exported);
}

#[test]
fn a_diff_names_the_numbers_that_a_pack_changes() {
    let (built, _) = build_from_files(&pack("[prayer]\ntimeout_at_start = 600\n")).unwrap();
    let diffs = nethacked_pack::diff(&Ruleset::vanilla(), &built.ruleset);
    let changed: Vec<_> = diffs
        .iter()
        .filter(|d| d.table == "mechanics")
        .map(|d| (d.entry.as_str(), d.field.as_str()))
        .collect();
    assert_eq!(changed, [("prayer", "timeout_at_start")]);
}
