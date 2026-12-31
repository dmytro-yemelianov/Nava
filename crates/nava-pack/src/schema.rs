//! The JSON schemas of a pack's files: for the editors and for `nava-pack schema`.

use crate::format::{ItemsToml, MonstersToml, PackToml, RolesToml};
use nava_data::ruleset::MechanicsSection;
use schemars::{schema::RootSchema, schema_for};

/// The schema of each file, by the name it is written under.
pub fn schemas() -> [(&'static str, RootSchema); 5] {
    [
        ("pack.schema.json", schema_for!(PackToml)),
        ("monsters.schema.json", schema_for!(MonstersToml)),
        ("items.schema.json", schema_for!(ItemsToml)),
        ("roles.schema.json", schema_for!(RolesToml)),
        ("mechanics.schema.json", schema_for!(MechanicsSection)),
    ]
}
