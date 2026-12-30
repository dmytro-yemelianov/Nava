//! The names in other languages that a rule pack gives what it adds. They
//! travel with the rules and are no part of their hash: no rule reads them.

use std::collections::BTreeMap;

use super::{ItemDef, Ruleset};

/// Language ("uk") to English name to the name in that language.
pub type Translations = BTreeMap<String, BTreeMap<String, String>>;

impl Ruleset {
    /// The pack's name in `lang` of an item that it adds; C's items keep the
    /// engine's table.
    pub fn pack_item_name(&self, lang: &str, def: &ItemDef) -> Option<&str> {
        let names = self.i18n.get(lang).filter(|_| def.id.is_none())?;
        names.get(&def.name).map(String::as_str)
    }
}
