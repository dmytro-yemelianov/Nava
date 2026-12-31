//! Search by name in either language.

use super::page::{said, text};
use super::{order, page, Book, Kind, Row};
use nava_types::Locale;
use serde_json::Value;

/// What the list and the search read of an entry.
#[derive(Debug, Clone)]
pub struct Entry {
    pub kind: Kind,
    pub id: String,
    /// The name and what it is one of, in English and in Ukrainian.
    name: [String; 2],
    sub: [String; 2],
    /// Every name of both languages, as the search compares them.
    names: Vec<String>,
}

fn at(locale: Locale) -> usize {
    match locale {
        Locale::En => 0,
        Locale::Uk => 1,
    }
}

const BOTH: [Locale; 2] = [Locale::En, Locale::Uk];

impl Entry {
    pub fn name(&self, locale: Locale) -> &str {
        &self.name[at(locale)]
    }

    /// The class of an item or a monster, an artifact's base, a level's dungeon.
    pub fn sub(&self, locale: Locale) -> &str {
        &self.sub[at(locale)]
    }
}

pub fn normal(text: &str) -> String {
    let same = |c| match c {
        '’' | 'ʼ' | '‘' | '`' => '\'',
        c => c,
    };
    let text: String = text.to_lowercase().chars().map(same).collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn entry(kind: Kind, id: &str, names: Vec<[String; 2]>, sub: [String; 2]) -> Entry {
    Entry {
        kind,
        id: id.to_string(),
        names: names.iter().flatten().map(|n| normal(n)).collect(),
        name: names.into_iter().next().expect("a name"),
        sub,
    }
}

pub(super) fn entries(book: &Book) -> Vec<Entry> {
    let word = |group: &str, code: &str| BOTH.map(|l| book.word(group, code, l).to_string());
    let field = |row: &Row, key: &str| text(row, key).expect("a field").to_string();
    let mut out = Vec::new();
    for it in &book.items.rows {
        let sub = word("item_class", &field(it, "class"));
        let names = vec![BOTH.map(|l| page::name(it, l))];
        out.push(entry(Kind::Item, &field(it, "id"), names, sub));
    }
    for m in &book.monsters.rows {
        let pair = |v: &Value| Some([said(v, Locale::En)?, said(v, Locale::Uk)?]);
        let keys = ["name", "name_male", "name_female"].iter();
        let names = keys.filter_map(|key| pair(m.get(*key)?)).collect();
        let sub = word("monster_class", &field(m, "class"));
        out.push(entry(Kind::Monster, &field(m, "id"), names, sub));
    }
    for a in &book.artifacts.rows {
        let base = book.items.get(&field(a, "base")).expect("a base");
        let names = vec![BOTH.map(|l| page::name(a, l))];
        let sub = BOTH.map(|l| page::name(base, l));
        out.push(entry(Kind::Artifact, &field(a, "id"), names, sub));
    }
    for l in &book.levels.rows {
        let id = field(l, "level");
        let sub = word("dungeon", &field(l, "dungeon"));
        out.push(entry(Kind::Level, &id, vec![word("level", &id)], sub));
    }
    for id in book.counts.ids() {
        let name = BOTH.map(|l| book.name(Kind::Depth, &id, l).expect("a depth"));
        let sub = word("dungeon", book.counts.branch());
        out.push(entry(Kind::Depth, &id, vec![name], sub));
    }
    out
}

/// Lower is better: the whole name, its start, the start of a word, anywhere.
fn rank(name: &str, query: &str) -> u8 {
    match name {
        _ if name == query => 0,
        _ if name.starts_with(query) => 1,
        _ if name.contains(&format!(" {query}")) => 2,
        _ => 3,
    }
}

impl Book {
    /// The entries that fit `query`, best first: every word of it is in one name. With no
    /// query, all of `kind` by name.
    pub fn search(&self, query: &str, kind: Option<Kind>, locale: Locale) -> Vec<&Entry> {
        let query = normal(query);
        let of_kind = |e: &&Entry| match kind {
            Some(Kind::Level) => matches!(e.kind, Kind::Level | Kind::Depth),
            Some(kind) => e.kind == kind,
            None => true,
        };
        let fits = |name: &&String| query.split(' ').all(|word| name.contains(word));
        let ranked = |e| {
            let e: &Entry = e;
            let names = e.names.iter().filter(fits);
            let best = names.map(|n| rank(n, &query)).min()?;
            Some((if query.is_empty() { 0 } else { best }, e))
        };
        let entries = self.entries.iter().filter(of_kind);
        let mut found: Vec<(u8, &Entry)> = entries.filter_map(ranked).collect();
        found.sort_by_cached_key(|(rank, e)| (*rank, order::key(e.name(locale))));
        found.into_iter().map(|(_, e)| e).collect()
    }
}
