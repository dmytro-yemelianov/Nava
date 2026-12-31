//! The words of the pack editor: those of the web page's editor, exported from it by
//! `scripts/pack-words.mjs`, and the names of the game. The terminal's own are
//! `nava_i18n::PackLine`.

use nava_i18n::{role_choice::role_title, t_item, t_monster, Locale};
use serde_json::Value as Json;
use std::sync::OnceLock;

use super::fields::Table;

pub(super) fn exported() -> &'static Json {
    static WORDS: OnceLock<Json> = OnceLock::new();
    let read = || serde_json::from_str(include_str!("../../data/pack-words.json"));
    WORDS.get_or_init(|| read().expect("the words"))
}

fn of(locale: Locale) -> &'static Json {
    match locale {
        Locale::Uk => &exported()["uk"],
        _ => &exported()["en"],
    }
}

/// A word of the page by its key.
pub(super) fn word(key: &str, locale: Locale) -> &'static str {
    of(locale)[key].as_str().unwrap_or_default()
}

fn plain(name: &str) -> String {
    name.replace('_', " ")
}

/// The label of a field of an entry, or of a part of a number.
pub(super) fn field(name: &str, locale: Locale) -> String {
    let of = of(locale);
    let known = of["column"][name]
        .as_str()
        .or_else(|| of["parts"][name].as_str());
    known.map_or_else(|| plain(name), String::from)
}

/// A value of a choice, such as an alignment.
pub(super) fn value(code: &str, locale: Locale) -> String {
    let known = of(locale)["value"][code].as_str();
    known.unwrap_or(code).to_string()
}

pub(super) fn table(code: &str, locale: Locale) -> String {
    let known = of(locale)["table"][code].as_str();
    let mut chars = known.unwrap_or(code).chars();
    let first = chars.next().into_iter().flat_map(char::to_uppercase);
    first.chain(chars).collect()
}

/// The title of a group of numbers and what it says of itself; `about` is the schema's.
pub(super) fn group(name: &str, about: &str, locale: Locale) -> (String, String) {
    match &of(locale)["groups"][name] {
        Json::Array(said) => {
            let part = |i: usize| said[i].as_str().unwrap_or_default().to_string();
            (part(0), part(1))
        }
        _ => (table(name, locale), about.to_string()),
    }
}

/// What the number `group.row` is; `about` is the schema's.
pub(super) fn number(group: &str, row: &str, about: &str, locale: Locale) -> String {
    let known = of(locale)["rows"][format!("{group}.{row}")].as_str();
    known.unwrap_or(about).to_string()
}

/// The name of a ready pack and what it is, where the language has its own.
pub(super) fn ready(id: &str, locale: Locale) -> Option<(&'static str, &'static str)> {
    let pack = &of(locale)["packs"][id];
    Some((pack["name"].as_str()?, pack["about"].as_str()?))
}

/// The name of an entry of the original in the language of the game.
pub(super) fn entry(table: Table, name: &str, locale: Locale) -> String {
    match table {
        Table::Monsters => t_monster(name, locale),
        Table::Items => t_item(name, locale),
        Table::Roles => role_title(name, locale),
    }
}
