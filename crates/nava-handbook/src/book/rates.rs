//! How often a thing turns up (`counts.json`): on its page, by depth; on a depth's, by thing.

use super::page::{link, plain, Asked, Part, Section};
use super::{order, Kind};
use nava_types::Locale;
use serde_json::Value;
use std::collections::HashMap;

/// A share of the levels and its margin of error.
#[derive(Debug, Clone, Copy)]
struct Rate {
    rate: f64,
    margin: f64,
}

/// What was found of one kind at a depth: the counted ones, commonest first, and those too
/// rare for a rate.
#[derive(Default)]
struct Found {
    rates: Vec<(String, Rate)>,
    rare: Vec<String>,
}

pub(super) struct Depth {
    depth: i64,
    hero_level: i64,
    found: HashMap<Kind, Found>,
}

/// `counts.json`, its things by their ids.
pub(super) struct Counts {
    pub depths: Vec<Depth>,
    role: String,
    branch: String,
    levels: String,
    rare_below: String,
}

const KINDS: [(Kind, &str); 3] = [
    (Kind::Monster, "monsters"),
    (Kind::Item, "items"),
    (Kind::Artifact, "artifacts"),
];

fn found(ids: &Value, here: &Value) -> Found {
    let id = |at: &Value| {
        let at = at.as_u64().expect("a place") as usize;
        ids[at].as_str().expect("an id").to_string()
    };
    let list = |key: &str| here[key].as_array().expect("a list");
    let rate = |r: &Value| {
        let share = |i: usize| r[i].as_f64().expect("a share");
        let rate = Rate {
            rate: share(1),
            margin: share(2),
        };
        (id(&r[0]), rate)
    };
    let mut rates: Vec<_> = list("rates").iter().map(rate).collect();
    rates.sort_by(|a, b| b.1.rate.total_cmp(&a.1.rate));
    Found {
        rates,
        rare: list("rare").iter().map(id).collect(),
    }
}

impl Counts {
    pub fn new(file: &Value) -> Counts {
        let depth = |d: &Value| Depth {
            depth: d["depth"].as_i64().expect("a depth"),
            hero_level: d["hero_level"].as_i64().expect("a level"),
            found: KINDS
                .iter()
                .map(|(kind, key)| (*kind, found(&file["ids"][key], &d[key])))
                .collect(),
        };
        let text = |key: &str| file[key].as_str().expect("a word").to_string();
        Counts {
            depths: file["depths"]
                .as_array()
                .expect("the depths")
                .iter()
                .map(depth)
                .collect(),
            role: text("role"),
            branch: text("branch"),
            levels: file["levels"].to_string(),
            rare_below: file["rare_below"].to_string(),
        }
    }

    pub fn depth(&self, id: &str) -> Option<&Depth> {
        self.depths.iter().find(|d| d.depth.to_string() == id)
    }

    pub fn ids(&self) -> impl Iterator<Item = String> + '_ {
        self.depths.iter().map(|d| d.depth.to_string())
    }

    pub fn branch(&self) -> &str {
        &self.branch
    }
}

/// A share as percents with one digit after the point, half a digit away from zero.
fn tenths(share: f64) -> String {
    let percent = share * 100.0;
    let tie = (percent * 10.0).fract() == 0.5 && (percent * 4.0).fract() == 0.0;
    match tie {
        true => format!("{:.1}", (percent * 10.0).ceil() / 10.0),
        false => format!("{percent:.1}"),
    }
}

/// Unbroken, so that no line parts a rate from its margin.
fn percent(locale: Locale, r: Rate) -> String {
    let text = format!("{}%\u{a0}±\u{a0}{}", tenths(r.rate), tenths(r.margin));
    match locale {
        Locale::Uk => text.replace('.', ","),
        Locale::En => text,
    }
}

/// 1, 2, 3, 7 as "1–3, 7".
fn ranges(numbers: &[i64]) -> String {
    let mut runs: Vec<(i64, i64)> = Vec::new();
    for &n in numbers {
        match runs.last_mut() {
            Some(last) if last.1 == n - 1 => last.1 = n,
            _ => runs.push((n, n)),
        }
    }
    let run = |(a, b): &(i64, i64)| match a == b {
        true => a.to_string(),
        false => format!("{a}–{b}"),
    };
    runs.iter().map(run).collect::<Vec<_>>().join(", ")
}

/// What a rate is, in the words of the file's own numbers.
fn basis(ask: &Asked) -> String {
    let counts = &ask.book.counts;
    let at = |d: Option<&Depth>| d.expect("a depth").depth.to_string();
    let values = [
        counts.levels.clone(),
        ask.word("role", &counts.role),
        ask.word("dungeon", &counts.branch),
        at(counts.depths.first()),
        at(counts.depths.last()),
        counts.rare_below.clone(),
    ];
    let values: Vec<&str> = values.iter().map(String::as_str).collect();
    ask.words.with("basis", &values)
}

/// The section of a thing's page: its rate at each depth.
pub(super) fn of_thing(ask: &Asked, kind: Kind, id: &str) -> Option<Section> {
    let mut section = ask.section("rates");
    let mut rare = Vec::new();
    for d in &ask.book.counts.depths {
        let here = &d.found[&kind];
        if here.rare.iter().any(|r| r == id) {
            rare.push(d.depth);
        }
        let Some((_, rate)) = here.rates.iter().find(|(r, _)| r == id) else {
            continue;
        };
        let depth = d.depth.to_string();
        let hero = ask.words.with("heroLevel", &[&d.hero_level.to_string()]);
        let hero = match kind {
            Kind::Monster => format!(" ({hero})"),
            _ => String::new(),
        };
        section.list.push(vec![
            link(Kind::Depth, &depth, ask.words.with("depth", &[&depth])),
            plain(hero),
            plain(format!(" — {}", percent(ask.locale, *rate))),
        ]);
    }
    if !rare.is_empty() {
        let at = ask.words.with("rareAt", &[&ranges(&rare)]);
        section.list.push(vec![plain(at)]);
    }
    if section.list.is_empty() {
        let never = ask.words.get("neverSeen");
        section.list.push(vec![plain(never)]);
    }
    section.note = Some(basis(ask));
    Some(section)
}

/// The things of one kind found at a depth: the counted ones, then the rare ones in a line.
fn things(ask: &Asked, key: &str, kind: Kind, found: &Found) -> Option<Section> {
    let rate = |(id, rate): &(String, Rate)| {
        let share = percent(ask.locale, *rate);
        vec![ask.link(kind, id), plain(format!(" — {share}"))]
    };
    let mut list: Vec<Vec<Part>> = found.rates.iter().map(rate).collect();
    if !found.rare.is_empty() {
        let mut links: Vec<Part> = found.rare.iter().map(|id| ask.link(kind, id)).collect();
        links.sort_by_cached_key(|l| order::key(&l.text));
        let mut line = vec![plain(format!("{}: ", ask.words.get("rare")))];
        for (i, link) in links.into_iter().enumerate() {
            if i > 0 {
                line.push(plain(", "));
            }
            line.push(link);
        }
        list.push(line);
    }
    if list.is_empty() {
        list.push(vec![plain(ask.words.get("neverSeen"))]);
    }
    Some(Section {
        list,
        ..ask.section(key)
    })
}

/// The page of a depth.
pub(super) fn depth(ask: &Asked, id: &str) -> Vec<Option<Section>> {
    let d = ask.book.counts.depth(id).expect("a depth");
    let hero = [id, &d.hero_level.to_string()];
    let hero = ask.words.with("heroAt", &hero);
    let counted = Section {
        note: Some(format!("{} {hero}", basis(ask))),
        ..ask.section("counted")
    };
    let kinds = KINDS.iter();
    let found = kinds.map(|(kind, key)| things(ask, key, *kind, &d.found[kind]));
    std::iter::once(Some(counted)).chain(found).collect()
}
