//! Every noun with its forms: `data/nouns.uk.tsv`, and the tables that have
//! forms of their own: ranks, body parts, what a hallucinating hero is told.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::imagined::{Case, UkGender};

pub(super) struct Entry {
    pub(super) gender: UkGender,
    pub(super) animate: bool,
    /// nom, gen, dat, acc, ins, loc; an empty one is not known.
    singular: [&'static str; 6],
    /// nom, gen, dat, acc, ins, loc.
    plural: [&'static str; 6],
}

impl Entry {
    pub(super) fn form(&self, case: Case, plural: bool) -> Option<&'static str> {
        let forms = if plural { &self.plural } else { &self.singular };
        Some(forms[case as usize]).filter(|f| !f.is_empty())
    }
}

static NOUNS: &str = include_str!("../../data/nouns.uk.tsv");
static RANKS: &str = include_str!("../../data/ranks.uk.tsv");
static BODY: &str = include_str!("../../data/body_parts.uk.tsv");
static BOGONS: &str = include_str!("../../data/imagined/bogusmons.uk.tsv");
static GODS: &str = include_str!("../../data/imagined/gods.uk.tsv");
static LIQUIDS: &str = include_str!("../../data/imagined/liquids.uk.tsv");
static TRAPS: &str = include_str!("../../data/imagined/traps.uk.tsv");

type Lexicon = HashMap<String, Entry>;

/// By the lower-cased nominative.
pub(super) fn entries() -> &'static Lexicon {
    static ENTRIES: LazyLock<Lexicon> = LazyLock::new(|| {
        let mut all = Lexicon::new();
        nouns(&mut all);
        ranks(&mut all);
        body_parts(&mut all);
        imagined(&mut all);
        all
    });
    &ENTRIES
}

/// By the lower-cased nominative plural: a stack is named in it.
pub(super) fn plurals() -> &'static HashMap<String, &'static Entry> {
    static PLURALS: LazyLock<HashMap<String, &'static Entry>> = LazyLock::new(|| {
        let mut all = HashMap::new();
        for entry in entries().values().filter(|e| !e.plural[0].is_empty()) {
            all.insert(entry.plural[0].to_lowercase(), entry);
        }
        all
    });
    &PLURALS
}

fn rows(table: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    let rows = table.lines().filter(|l| !l.starts_with('#'));
    rows.map(|row| row.split('\t').collect())
}

/// Up to six forms of a comma list, the rest unknown.
fn six(list: &'static str) -> [&'static str; 6] {
    let mut forms = list.split(',');
    std::array::from_fn(|_| forms.next().unwrap_or(""))
}

fn add(all: &mut Lexicon, entry: Entry) {
    let key = entry.singular[0].to_lowercase();
    all.entry(key).or_insert(entry);
}

fn nouns(all: &mut Lexicon) {
    for row in rows(NOUNS) {
        let [word, gender, animate, singular, plural] = row[..] else {
            continue;
        };
        let Some(gender) = UkGender::from_code(gender) else {
            continue;
        };
        // the plural of a creature is accused as it is owned
        let mut p = plural.split(',');
        let [nom, genitive, acc] = std::array::from_fn(|_| p.next().unwrap_or(""));
        let entry = Entry {
            gender,
            animate: animate == "a",
            singular: six(singular),
            plural: [nom, genitive, "", acc, "", ""],
        };
        // a noun with no singular has its six forms in the other column
        let entry = match gender {
            UkGender::Plural => Entry {
                plural: entry.singular,
                ..entry
            },
            _ => entry,
        };
        all.entry(word.to_string()).or_insert(entry);
    }
}

fn ranks(all: &mut Lexicon) {
    for row in rows(RANKS).filter(|r| r.len() == 6) {
        let forms = [
            (UkGender::Masculine, row[2], row[3]),
            (UkGender::Feminine, row[4], row[5]),
        ];
        for (gender, singular, plural) in forms {
            let entry = Entry {
                gender,
                animate: true,
                singular: six(singular),
                plural: six(plural),
            };
            add(all, entry);
        }
    }
}

fn body_parts(all: &mut Lexicon) {
    for row in rows(BODY) {
        let [_, gender, singular, plural] = row[..] else {
            continue;
        };
        if let Some(gender) = UkGender::from_code(gender) {
            let entry = Entry {
                gender,
                animate: false,
                singular: six(singular),
                plural: six(plural),
            };
            add(all, entry);
        }
    }
}

fn imagined(all: &mut Lexicon) {
    // nom, gen, acc and the plural's nom, gen
    for row in rows(BOGONS).filter(|r| r.len() == 3) {
        let Some(gender) = UkGender::from_code(row[1]) else {
            continue;
        };
        let f = six(row[2]);
        let entry = Entry {
            gender,
            animate: true,
            singular: [f[0], f[1], "", f[2], "", ""],
            plural: [f[3], f[4], "", f[4], "", ""],
        };
        // five forms only: a phrase on a known noun declines better by rule
        let last = f[0].rsplit_once(' ').map(|(_, head)| head.to_lowercase());
        if !last.is_some_and(|head| all.contains_key(&head)) {
            add(all, entry);
        }
    }
    for (table, animate) in [(GODS, true), (LIQUIDS, false), (TRAPS, false)] {
        for row in rows(table).filter(|r| r.len() == 3) {
            if let Some(gender) = UkGender::from_code(row[1]) {
                let entry = Entry {
                    gender,
                    animate,
                    singular: six(row[2]),
                    plural: [""; 6],
                };
                add(all, entry);
            }
        }
    }
}
