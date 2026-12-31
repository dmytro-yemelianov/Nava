//! The fields of a monster that say one thing twice: `mindless` and a word of `flags`, the
//! resistances of `intrinsics` and those of `resists`. When one is changed its twin follows, as
//! a pack where they differ is not built (`nava_pack::species`).

use nava_pack::species::intrinsic_names;
use toml::{Table, Value};

/// A field, the list that says the same, and its word there.
const WORDS: [(&str, &str, &str); 5] = [
    ("mindless", "flags", "mindless"),
    ("always_hostile", "flags", "hostile"),
    ("peaceful_by_default", "flags", "peaceful"),
    ("is_human", "flags", "human"),
    ("is_unique", "gen_flags", "uniq"),
];

/// The races of `m2_race`, which are words of `flags` too.
const M2_RACES: [&str; 5] = ["Human", "Elf", "Dwarf", "Gnome", "Orc"];

fn has(entry: &Table, list: &str, word: &str) -> Option<bool> {
    let list = entry.get(list)?.as_array()?;
    Some(list.iter().any(|w| w.as_str() == Some(word)))
}

/// Puts `word` in the list, or out of it, when the entry has the list.
fn turn(entry: &mut Table, list: &str, word: &str, on: bool) {
    if has(entry, list, word) != Some(!on) {
        return;
    }
    if let Some(Value::Array(list)) = entry.get_mut(list) {
        match on {
            true => list.push(Value::String(word.into())),
            false => list.retain(|w| w.as_str() != Some(word)),
        }
    }
}

fn flag(entry: &Table, key: &str) -> Option<bool> {
    entry.get(key)?.as_bool()
}

fn set_flag(entry: &mut Table, key: &str, on: bool) {
    if entry.contains_key(key) {
        entry.insert(key.into(), Value::Boolean(on));
    }
}

fn intrinsic(entry: &Table, key: &str) -> Option<bool> {
    let set = entry.get("intrinsics")?.as_table()?;
    Some(set.get(key).and_then(Value::as_bool).unwrap_or(false))
}

fn set_intrinsic(entry: &mut Table, key: &str, on: bool) {
    if let Some(Value::Table(set)) = entry.get_mut("intrinsics") {
        set.insert(key.into(), Value::Boolean(on));
    }
}

/// `m2_race` is `race`, or not said for `None`.
fn set_race(entry: &mut Table, race: Option<&str>) {
    match race {
        _ if !entry.contains_key("m2_race") => {}
        Some(race) => {
            entry.insert("m2_race".into(), Value::String(race.into()));
        }
        None => {
            entry.remove("m2_race");
        }
    }
}

/// The words of `flags` and `is_human` as `m2_race` has them.
fn follow_race(entry: &mut Table) {
    let race = entry.get("m2_race").and_then(Value::as_str);
    let Some(race) = race.map(String::from) else {
        return;
    };
    for name in M2_RACES {
        turn(entry, "flags", &name.to_lowercase(), name == race);
    }
    set_flag(entry, "is_human", race == "Human");
}

/// Makes the twins of the field `changed` say what it says.
pub(super) fn agree(entry: &mut Table, changed: &str) {
    match changed {
        "flags" | "gen_flags" => {
            for (field, list, word) in WORDS.into_iter().filter(|w| w.1 == changed) {
                if let Some(on) = has(entry, list, word) {
                    set_flag(entry, field, on);
                }
            }
            if changed == "flags" && entry.contains_key("flags") {
                let on = has(entry, "flags", "see_invis") == Some(true);
                set_intrinsic(entry, "see_invisible", on);
                let is = |r: &&str| has(entry, "flags", &r.to_lowercase()) == Some(true);
                set_race(entry, M2_RACES.into_iter().find(is));
            }
        }
        "m2_race" => follow_race(entry),
        "intrinsics" => {
            for (field, word) in intrinsic_names() {
                if let Some(on) = intrinsic(entry, field) {
                    turn(entry, "resists", word, on);
                }
            }
            if let Some(on) = intrinsic(entry, "see_invisible") {
                turn(entry, "flags", "see_invis", on);
            }
        }
        "resists" => {
            for (field, word) in intrinsic_names() {
                if let Some(on) = has(entry, "resists", word) {
                    set_intrinsic(entry, field, on);
                }
            }
        }
        _ => {
            let twin = WORDS.into_iter().find(|w| w.0 == changed);
            let Some((twin, on)) = twin.zip(flag(entry, changed)) else {
                return;
            };
            turn(entry, twin.1, twin.2, on);
            if changed == "is_human" {
                let was = entry.get("m2_race").and_then(Value::as_str) == Some("Human");
                if was != on {
                    set_race(entry, on.then_some("Human"));
                }
                follow_race(entry);
            }
        }
    }
}
