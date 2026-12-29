//! A corpse's race in the save: its lower-case word.

use nethacked_types::RaceId;
use serde::{de::Error, Deserialize, Deserializer, Serialize, Serializer};

const WORDS: [(RaceId, &str); 5] = [
    (RaceId::Human, "human"),
    (RaceId::Elf, "elf"),
    (RaceId::Dwarf, "dwarf"),
    (RaceId::Gnome, "gnome"),
    (RaceId::Orc, "orc"),
];

pub(crate) fn serialize<S: Serializer>(race: &Option<RaceId>, s: S) -> Result<S::Ok, S::Error> {
    let word = race.and_then(|r| WORDS.iter().find(|w| w.0 == r));
    word.map(|w| w.1).serialize(s)
}

pub(crate) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<RaceId>, D::Error> {
    let Some(word) = Option::<String>::deserialize(d)? else {
        return Ok(None);
    };
    let found = WORDS.iter().find(|w| w.1 == word);
    let found = found.ok_or_else(|| D::Error::custom(format!("unknown race {word:?}")))?;
    Ok(Some(found.0))
}
