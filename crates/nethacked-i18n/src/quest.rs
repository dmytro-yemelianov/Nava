//! The quest's texts in Ukrainian (C questpgr.c, `dat/quest.lua`): one file
//! per section of `quest.lua` in `data/quest/`, the names that the codes put
//! in, the arrival messages of the Planes and the Wizard's insults.
//!
//! The engine picks the English text with C's draws; the translation is found
//! by the section, id and number where that text was found.

mod names;
mod render;
mod wizard;

pub use names::{name_forms, rank_forms, Forms, Gender, NameKind};
pub use render::{render, Facts};
pub use wizard::{insult_uk, malediction_uk};

/// The sections of `quest.lua` that hold texts, and their files.
pub const SECTIONS: [(&str, &str); 14] = [
    ("common", include_str!("../data/quest/common.txt")),
    ("Arc", include_str!("../data/quest/arc.txt")),
    ("Bar", include_str!("../data/quest/bar.txt")),
    ("Cav", include_str!("../data/quest/cav.txt")),
    ("Hea", include_str!("../data/quest/hea.txt")),
    ("Kni", include_str!("../data/quest/kni.txt")),
    ("Mon", include_str!("../data/quest/mon.txt")),
    ("Pri", include_str!("../data/quest/pri.txt")),
    ("Ran", include_str!("../data/quest/ran.txt")),
    ("Rog", include_str!("../data/quest/rog.txt")),
    ("Sam", include_str!("../data/quest/sam.txt")),
    ("Tou", include_str!("../data/quest/tou.txt")),
    ("Val", include_str!("../data/quest/val.txt")),
    ("Wiz", include_str!("../data/quest/wiz.txt")),
];

/// One translated text: its lines joined by `\n`, and its synopsis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The section of `quest.lua`.
    pub section: &'static str,
    /// The id of the text.
    pub id: &'static str,
    /// The line of an array, from 1.
    pub number: Option<usize>,
    /// What stands for a long text in `^P`, when C has one.
    pub synopsis: Option<&'static str>,
    /// The text.
    pub text: String,
}

/// The entries of one section's file.
pub fn entries(section: &str) -> Vec<Entry> {
    let Some(&(section, file)) = SECTIONS.iter().find(|s| s.0 == section) else {
        return Vec::new();
    };
    let mut found: Vec<(Entry, Vec<&'static str>)> = Vec::new();
    for line in file.lines() {
        if let Some(head) = line.strip_prefix("== ") {
            let mut words = head.split_whitespace();
            let id = words.next().unwrap_or_default();
            let number = words.next().and_then(|n| n.parse().ok());
            let entry = Entry {
                section,
                id,
                number,
                synopsis: None,
                text: String::new(),
            };
            found.push((entry, Vec::new()));
        } else if let Some((entry, lines)) = found.last_mut() {
            match line.strip_prefix("~ ") {
                Some(synopsis) if lines.is_empty() => entry.synopsis = Some(synopsis),
                _ => lines.push(line),
            }
        }
    }
    let joined = |(mut entry, mut lines): (Entry, Vec<&str>)| {
        while lines.last().is_some_and(|l| l.is_empty()) {
            lines.pop();
        }
        entry.text = lines.join("\n");
        entry
    };
    found.into_iter().map(joined).collect()
}

/// The translation of the text `id` of `section`, of line `number` of an array.
pub fn entry(section: &str, id: &str, number: Option<usize>) -> Option<Entry> {
    let same = |e: &Entry| e.id == id && e.number == number;
    entries(section).into_iter().find(same)
}

/// The arrival messages (`des.message`) by their English line.
static ARRIVAL: &str = include_str!("../data/quest/arrival.tbl");

/// The Ukrainian of the arrival message `en`, with its codes.
pub fn arrival_uk(en: &str) -> Option<&'static str> {
    let rows = ARRIVAL.lines().filter_map(|row| row.split_once('|'));
    rows.into_iter()
        .find(|(key, _)| *key == en)
        .map(|(_, uk)| uk)
}
