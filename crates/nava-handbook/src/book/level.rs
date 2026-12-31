//! The page of a level: where it was seen, and what its files always put on it; and the
//! levels where a thing always is.

use super::page::{link, plain, text, Asked, Part, Section};
use super::{Kind, Row};
use serde_json::Value;

fn list<'a>(of: &'a Value, key: &str) -> &'a [Value] {
    of[key].as_array().map_or(&[], Vec::as_slice)
}

fn files(level: &Row) -> &[Value] {
    level["files"].as_array().expect("a list of files")
}

fn variant_name(ask: &Asked, files: &[Value], index: usize) -> String {
    match files[index]["role"].as_str() {
        Some(role) => ask.words.with("forRole", &[&ask.word("role", role)]),
        None => {
            let (at, of) = ((index + 1).to_string(), files.len().to_string());
            ask.words.with("variant", &[&at, &of])
        }
    }
}

fn at_least(ask: &Asked, count: i64) -> String {
    ask.words.with("atLeast", &[&count.to_string()])
}

/// The field of a level's file that lists a kind.
fn field(kind: Kind) -> &'static str {
    match kind {
        Kind::Item => "items",
        Kind::Monster => "monsters",
        _ => "artifacts",
    }
}

/// The levels where a thing always is.
pub(super) fn always(ask: &Asked, kind: Kind, id: &str) -> Option<Section> {
    let mut section = ask.section("where");
    for level in &ask.book.levels.rows {
        let all = files(level);
        let held = |(index, file): (usize, &Value)| {
            let here = list(file, field(kind)).iter().find(|t| t["id"] == id)?;
            Some((index, here["count"].as_i64()?))
        };
        let found: Vec<(usize, i64)> = all.iter().enumerate().filter_map(held).collect();
        let Some(least) = found.iter().map(|(_, count)| *count).min() else {
            continue;
        };
        let level = text(level, "level").expect("a level");
        let mut parts = vec![
            ask.link(Kind::Level, level),
            plain(format!(" — {}", at_least(ask, least))),
        ];
        if found.len() < all.len() {
            let names: Vec<String> = found
                .iter()
                .map(|(index, _)| variant_name(ask, all, *index))
                .collect();
            let only = ask.words.with("inVariants", &[&names.join(", ")]);
            parts.push(plain(format!(", {only}")));
        }
        section.list.push(parts);
    }
    if section.list.is_empty() {
        section.note = Some(ask.words.get("nothingAlways").to_string());
    }
    Some(section)
}

/// Each depth with the games that had it there; one that has counts links to them.
fn depths(ask: &Asked, depths: &Value) -> Vec<Vec<Part>> {
    let games = ask.book.ways["seeds"]["count"].to_string();
    let line = |d: &Value| {
        let depth = d["depth"].to_string();
        let said = ask.words.with("depth", &[&depth]);
        let at = match ask.book.counts.depth(&depth) {
            Some(_) => link(Kind::Depth, &depth, said),
            None => plain(said),
        };
        let seen = ask.words.with("seenIn", &[&d["seeds"].to_string(), &games]);
        vec![at, plain(format!(" — {seen}"))]
    };
    depths.as_array().into_iter().flatten().map(line).collect()
}

/// The branches that lead into the level's dungeon.
fn entrance(ask: &Asked, dungeon: &str) -> Option<Section> {
    let into = list(&ask.book.ways, "branches")
        .iter()
        .filter(|b| b["to"] == dungeon);
    let branch = |b: &Value| match b["from"].as_str() {
        None => Section {
            title: ask.word("dungeon", dungeon),
            note: Some(ask.words.get("noDepth").to_string()),
            ..Default::default()
        },
        Some(from) => Section {
            title: ask.words.with("from", &[&ask.word("dungeon", from)]),
            list: depths(ask, &b["depths"]),
            ..Default::default()
        },
    };
    let section = Section {
        sections: into.map(branch).collect(),
        ..ask.section("entrance")
    };
    section.filled()
}

/// What a file always puts on the level, by kind.
fn contents(ask: &Asked, file: &Value) -> Vec<Section> {
    let counted = |thing: &Value, part: Part| {
        let count = at_least(ask, thing["count"].as_i64().expect("a count"));
        match part.to {
            Some(_) => vec![part, plain(format!(" — {count}"))],
            None => vec![plain(format!("{} — {count}", part.text))],
        }
    };
    let id = |thing: &Value| thing["id"].as_str().expect("an id").to_string();
    let things = |key: &str, kind: Kind| Section {
        list: list(file, key)
            .iter()
            .map(|t| counted(t, ask.link(kind, &id(t))))
            .collect(),
        ..ask.section(key)
    };
    let named = |key: &str, group: &str| Section {
        list: list(file, key)
            .iter()
            .map(|t| counted(t, plain(ask.word(group, &id(t)))))
            .collect(),
        ..ask.section(key)
    };
    let all = [
        things("monsters", Kind::Monster),
        things("items", Kind::Item),
        things("artifacts", Kind::Artifact),
        named("features", "feature"),
        named("traps", "trap"),
    ];
    all.into_iter().filter_map(Section::filled).collect()
}

fn variants(ask: &Asked, files: &[Value]) -> Vec<Option<Section>> {
    let variant = |(i, file): (usize, &Value)| {
        Some(Section {
            title: match files.len() {
                1 => ask.sec.get("always").to_string(),
                _ => variant_name(ask, files, i),
            },
            note: Some(ask.words.with("loads", &[&file["loads"].to_string()])),
            sections: contents(ask, file),
            ..Default::default()
        })
    };
    files.iter().enumerate().map(variant).collect()
}

pub(super) fn sections(ask: &Asked, id: &str) -> Vec<Option<Section>> {
    let level = ask.book.levels.get(id).expect("a level");
    let dungeon = text(level, "dungeon").expect("a dungeon");
    let files = files(level);
    let seeds = &ask.book.ways["seeds"];
    let seen = [seeds["first"].to_string(), seeds["count"].to_string()];
    let depth = Section {
        list: depths(ask, &level["depths"]),
        note: Some(ask.words.with("seenAt", &[&seen[0], &seen[1]])),
        ..ask.section("depth")
    };
    let note = match files.len() {
        0 => Some("noFile"),
        1 => None,
        _ => Some("oneOf"),
    };
    let about = Section {
        note: note.map(|key| ask.words.get(key).to_string()),
        ..ask.section("files")
    };
    let place = [ask.row("dungeon", Some(ask.word("dungeon", dungeon)))];
    let mut out = vec![
        ask.rows("place", place),
        Some(depth),
        entrance(ask, dungeon),
        about.filled(),
    ];
    out.extend(variants(ask, files));
    out
}
