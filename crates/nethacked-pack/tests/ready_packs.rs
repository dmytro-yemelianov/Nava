//! The packs of the repository: each builds without a word from the validator and is played.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nethacked_data::ruleset::{MechanicsSection, RulesetRef};
use nethacked_pack::build;
use nethacked_sim::{Alignment, CharacterConfig, Gender, RaceId, RoleId, SimulationWorld};

fn packs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/examples")
}

fn mechanics(id: &str) -> MechanicsSection {
    let (pack, _) = build(&packs().join(id)).expect("the pack");
    pack.ruleset.mechanics
}

#[test]
fn every_pack_builds_clean_and_begins_a_game() {
    let dirs = std::fs::read_dir(packs()).expect("the packs");
    let mut seen = 0;
    for dir in dirs.map(|d| d.expect("a folder").path()) {
        let (pack, report) = build(&dir).expect("the pack");
        assert!(report.errors.is_empty() && report.warnings.is_empty());
        assert_eq!(dir.file_name().unwrap().to_str(), Some(&*pack.manifest.id));
        let mut ruleset = pack.ruleset;
        ruleset.reindex();
        let of = RulesetRef {
            id: pack.manifest.id,
            version: pack.manifest.version,
            hash: pack.hash,
        };
        let hero = CharacterConfig {
            name: "Astrid".into(),
            role: RoleId::Valkyrie,
            race: RaceId::Human,
            gender: Gender::Female,
            alignment: Alignment::Neutral,
            pettype: Default::default(),
            fruit: String::new(),
        };
        SimulationWorld::new_with_character_and_ruleset(7, hero, Arc::new(ruleset), of);
        seen += 1;
    }
    assert_eq!(seen, 6);
}

/// What each promises, against the original's numbers.
#[test]
fn the_packs_do_what_they_say() {
    let original = MechanicsSection::default();
    let gentle = mechanics("gentle");
    assert!(gentle.comfort.explore && gentle.comfort.gold_at_journeys_end);
    // a prayer in great trouble is heard from the first turn
    assert!(gentle.prayer.timeout_at_start <= gentle.prayer.safe_timeout_major_trouble);
    assert!(original.prayer.timeout_at_start > original.prayer.safe_timeout_major_trouble);
    assert!(gentle.generation.new_monster_one_in > original.generation.new_monster_one_in);

    let crowded = mechanics("crowded").generation;
    assert!(crowded.new_monster_one_in * 2 < original.generation.new_monster_one_in);
    assert_eq!(mechanics("treasure").generation.room_gold_one_in, 1);
    let austere = mechanics("austere").generation;
    assert_eq!(
        austere.room_gold_one_in,
        2 * original.generation.room_gold_one_in
    );
}

/// The editor's form shows the schema's words for each number and switch.
#[cfg(feature = "schema")]
#[test]
fn every_number_is_described_in_the_schema() {
    let schema = serde_json::to_value(schemars::schema_for!(MechanicsSection)).expect("json");
    let mut rows = 0;
    for group in schema["properties"].as_object().expect("groups").values() {
        let of = group["$ref"].as_str().expect("a group's type");
        let name = of.rsplit('/').next().expect("its name");
        let of = &schema["definitions"][name];
        for (key, row) in of["properties"].as_object().expect("rows") {
            assert!(row["description"].is_string(), "{name}.{key}");
            assert!(!row["default"].is_null(), "{name}.{key}");
            rows += 1;
        }
    }
    assert_eq!(rows, 34 + 4);
}
