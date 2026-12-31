//! The fields of a pack's files: what each takes, from the schemas, and what the original has.

use nava_pack::{schema::schemas, vanilla_pack_files};
use serde_json::Value as Json;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use toml::Value;

/// The files that hold entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Table {
    Monsters,
    Items,
    Roles,
}

impl Table {
    pub const ALL: [Table; 3] = [Table::Monsters, Table::Items, Table::Roles];

    /// The name of the table in a diff and among the words.
    pub fn code(self) -> &'static str {
        match self {
            Table::Monsters => "monsters",
            Table::Items => "items",
            Table::Roles => "roles",
        }
    }

    pub fn file(self) -> &'static str {
        match self {
            Table::Monsters => "monsters.toml",
            Table::Items => "items.toml",
            Table::Roles => "roles.toml",
        }
    }

    /// The key of an entry: `[[monster]]`.
    pub fn key(self) -> &'static str {
        match self {
            Table::Monsters => "monster",
            Table::Items => "item",
            Table::Roles => "role",
        }
    }

    /// The fields to show first; the others follow in the order of their names.
    fn first(self) -> &'static [&'static str] {
        match self {
            Table::Monsters => &[
                "glyph",
                "color",
                "level",
                "speed",
                "ac",
                "mr",
                "base_hp",
                "max_hp",
                "attacks",
                "size",
                "alignment",
                "resists",
                "conveys",
                "frequency",
                "difficulty",
            ],
            Table::Items => &[
                "class",
                "cost",
                "weight",
                "generation_weight",
                "damage_small",
                "damage_large",
                "ac_bonus",
                "nutrition",
            ],
            Table::Roles => &["starting_items", "base_hp", "ac", "speed"],
        }
    }
}

/// What a field takes.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Kind {
    Flag,
    /// A whole number from one to another.
    Number(i64, i64),
    Choice(Vec<String>),
    Text,
    /// A list or a table, as TOML writes it.
    Toml,
}

#[derive(Debug, Clone)]
pub(super) struct Field {
    pub name: String,
    pub kind: Kind,
}

/// One number or switch of `mechanics.toml`: its parts, or itself alone.
#[derive(Debug, Clone)]
pub(super) struct Number {
    pub name: String,
    pub about: String,
    pub original: Value,
    /// Empty for a number or a switch that has no parts.
    pub parts: Vec<Field>,
    pub kind: Kind,
}

#[derive(Debug, Clone)]
pub(super) struct Group {
    pub name: String,
    pub about: String,
    pub numbers: Vec<Number>,
}

fn schema(file: &str) -> &'static Json {
    static SCHEMAS: OnceLock<BTreeMap<String, Json>> = OnceLock::new();
    let read = || {
        let of = |(name, s)| {
            let file = str::replace(name, ".schema.json", ".toml");
            (file, serde_json::to_value(s).expect("a schema"))
        };
        schemas().into_iter().map(of).collect()
    };
    &SCHEMAS.get_or_init(read)[file]
}

/// `property` as it is defined: behind references, and without its `null`.
fn defined<'a>(root: &'a Json, mut property: &'a Json) -> &'a Json {
    loop {
        if let Some(name) = property["$ref"].as_str() {
            let name = name.rsplit('/').next().expect("a name");
            property = &root["definitions"][name];
            continue;
        }
        let some = |v: &&Json| v["type"] != "null";
        let inner = property["anyOf"].as_array();
        let inner = inner.or_else(|| property["allOf"].as_array());
        match inner.and_then(|of| of.iter().find(some)) {
            Some(of) => property = of,
            None => return property,
        }
    }
}

/// The words of a choice, which the schema lists together or each with what it says of it.
fn choice(property: &Json) -> Option<Vec<String>> {
    let words = |v: &Json| -> Option<Vec<String>> {
        let list = v["enum"].as_array()?.iter();
        Some(list.filter_map(|w| w.as_str().map(String::from)).collect())
    };
    let each = || {
        let all: Option<Vec<_>> = property["oneOf"].as_array()?.iter().map(words).collect();
        all.map(|all| all.concat())
    };
    words(property).or_else(each)
}

fn kind(root: &Json, property: &Json) -> Kind {
    let of = defined(root, property);
    if let Some(words) = choice(of) {
        return Kind::Choice(words);
    }
    let named = |t: &str| of["type"] == t || of["type"][0] == t;
    if named("boolean") {
        Kind::Flag
    } else if named("integer") {
        let (least, most) = match of["format"].as_str() {
            Some("uint8") => (0, u8::MAX.into()),
            Some("int8") => (i8::MIN.into(), i8::MAX.into()),
            Some("uint32") => (0, u32::MAX.into()),
            _ => (i32::MIN.into(), i32::MAX.into()),
        };
        let set = of["minimum"].as_f64().map(|n| n as i64);
        Kind::Number(set.unwrap_or(least), most)
    } else if named("string") {
        Kind::Text
    } else {
        Kind::Toml
    }
}

fn fields_of(root: &Json, table: &Json) -> Vec<Field> {
    let all = table["properties"].as_object().expect("fields").iter();
    let field = |(name, p): (&String, &Json)| Field {
        name: name.clone(),
        kind: kind(root, p),
    };
    all.map(field).collect()
}

/// The fields of an entry of `table`, without its name; `remove` is the last.
pub(super) fn fields(table: Table) -> Vec<Field> {
    let root = schema(table.file());
    let entry = defined(root, &root["properties"][table.key()]["items"]);
    let mut all = fields_of(root, entry);
    let fixed =
        |name: &str| matches!(name, "name" | "new") || (table == Table::Roles && name == "remove");
    all.retain(|f| !fixed(&f.name));
    let place = |f: &Field| {
        let first = table.first();
        let at = first.iter().position(|n| *n == f.name);
        (f.name == "remove", at.unwrap_or(first.len()))
    };
    all.sort_by_key(place);
    all
}

/// The groups of `mechanics.toml`.
pub(super) fn groups() -> &'static [Group] {
    static GROUPS: OnceLock<Vec<Group>> = OnceLock::new();
    GROUPS.get_or_init(|| {
        let root = schema("mechanics.toml");
        let all = root["properties"].as_object().expect("groups").iter();
        let about = |v: &Json| v["description"].as_str().unwrap_or_default().to_string();
        let number = |(name, p): (&String, &Json)| {
            let of = defined(root, p);
            let parted = of["properties"].is_object();
            Number {
                name: name.clone(),
                about: about(p),
                original: Value::try_from(&p["default"]).expect("a value"),
                parts: if parted {
                    fields_of(root, of)
                } else {
                    Vec::new()
                },
                kind: kind(root, p),
            }
        };
        let group = |(name, p): (&String, &Json)| {
            let of = defined(root, p);
            let numbers = of["properties"].as_object().expect("numbers").iter();
            Group {
                name: name.clone(),
                about: about(of),
                numbers: numbers.map(number).collect(),
            }
        };
        all.map(group).collect()
    })
}

type Entries = (Vec<String>, BTreeMap<String, toml::Table>);

/// The original's entries of `table`: the names in its order, and the fields by name.
pub(super) fn original(table: Table) -> &'static Entries {
    static ALL: OnceLock<Vec<Entries>> = OnceLock::new();
    let read = |table: Table| {
        let text = &vanilla_pack_files().0[table.file()];
        let file: toml::Table = text.parse().expect("the original");
        entries(&file, table)
    };
    let all = ALL.get_or_init(|| Table::ALL.into_iter().map(read).collect());
    &all[table as usize]
}

/// The entries of `table` in its `file`.
pub(super) fn entries(file: &toml::Table, table: Table) -> Entries {
    let list = file.get(table.key()).and_then(Value::as_array);
    let list = list.into_iter().flatten().filter_map(Value::as_table);
    let named = |e: &toml::Table| Some((e.get("name")?.as_str()?.to_string(), e.clone()));
    let list: Vec<_> = list.filter_map(named).collect();
    let names = list.iter().map(|(name, _)| name.clone()).collect();
    (names, list.into_iter().collect())
}
