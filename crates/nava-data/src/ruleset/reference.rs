//! How a save and a recording name the ruleset they were made with.

use serde::{Deserialize, Serialize};

/// Reference and integrity hash for a ruleset.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct RulesetRef {
    pub id: String,
    pub version: String,
    pub hash: String,
}

impl RulesetRef {
    pub fn vanilla() -> Self {
        Self {
            id: "vanilla".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            hash: "vanilla".to_string(),
        }
    }
}

impl Default for RulesetRef {
    fn default() -> Self {
        Self::vanilla()
    }
}
