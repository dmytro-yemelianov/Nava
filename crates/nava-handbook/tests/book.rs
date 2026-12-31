//! The handbook's pages in the terminal have the text of the web's: both are held to
//! `pages.sha256`, which `web/handbook/pages.test.mjs` writes. `PAGES_DUMP=<folder>` puts
//! the text itself there, for a diff of the two.

use nava_handbook::book::{Book, Kind, Page, Part, Section};
use nava_types::Locale;
use sha2::{Digest, Sha256};

fn line(parts: &[Part]) -> String {
    let part = |p: &Part| match &p.to {
        Some(to) => format!("[{}]({}/{})", p.text, to.kind.code(), to.id),
        None => p.text.clone(),
    };
    parts.iter().map(part).collect()
}

fn section(s: &Section, depth: usize, out: &mut Vec<String>) {
    out.push(format!("{} {}", "=".repeat(depth), s.title));
    out.extend(s.note.iter().map(|note| format!("! {note}")));
    let rows = s.rows.iter();
    out.extend(rows.map(|(label, parts)| format!("{label}: {}", line(parts))));
    out.extend(s.list.iter().map(|parts| format!("- {}", line(parts))));
    for inner in &s.sections {
        section(inner, depth + 1, out);
    }
}

fn page(p: &Page, out: &mut Vec<String>) {
    out.push(format!(
        "# {}/{}|{}|{}|{}|{}",
        p.kind.code(),
        p.id,
        p.title,
        p.other,
        p.glyph.as_deref().unwrap_or_default(),
        p.color.as_deref().unwrap_or_default()
    ));
    for s in &p.sections {
        section(s, 1, out);
    }
}

const QUERIES: [&str; 10] = [
    "",
    "long",
    "sword",
    "dragon scale",
    "меч",
    "м'яс",
    "М’ЯС",
    "of",
    "глибина 1",
    "xyzzy",
];

fn found(book: &Book, locale: Locale) -> Vec<String> {
    let kinds = [
        None,
        Some(Kind::Item),
        Some(Kind::Monster),
        Some(Kind::Artifact),
        Some(Kind::Level),
    ];
    let mut out = Vec::new();
    for query in QUERIES {
        for kind in kinds {
            let found = book.search(query, kind, locale);
            let ids = found.iter().map(|e| format!("{}/{}", e.kind.code(), e.id));
            let ids: Vec<String> = ids.collect();
            let kind = kind.map_or("", Kind::code);
            out.push(format!("{query}|{kind}: {}", ids.join(" ")));
        }
    }
    out
}

fn texts(book: &Book) -> Vec<(String, Vec<String>)> {
    let mut all = Vec::new();
    for locale in [Locale::En, Locale::Uk] {
        for kind in Kind::ALL {
            let mut lines = Vec::new();
            for e in book.entries().iter().filter(|e| e.kind == kind) {
                page(&book.page(kind, &e.id, locale).expect("a page"), &mut lines);
            }
            all.push((format!("{}.{}", kind.code(), locale.code()), lines));
        }
        all.push((format!("search.{}", locale.code()), found(book, locale)));
    }
    all
}

#[test]
fn the_pages_have_the_text_of_the_web() {
    let digest = |(name, lines): (String, Vec<String>)| {
        let text = lines.join("\n") + "\n";
        if let Ok(folder) = std::env::var("PAGES_DUMP") {
            std::fs::write(format!("{folder}/{name}.rs.txt"), &text).expect("a dump");
        }
        format!("{:x}  {name}", Sha256::digest(text.as_bytes()))
    };
    let made: Vec<String> = texts(&Book::new()).into_iter().map(digest).collect();
    let web: Vec<&str> = include_str!("pages.sha256").lines().collect();
    assert_eq!(made, web);
}

#[test]
fn what_is_not_in_the_book_has_no_page() {
    let book = Book::new();
    assert_eq!(book.page(Kind::Item, "NOTHING", Locale::En), None);
    assert_eq!(book.page(Kind::Depth, "99", Locale::Uk), None);
}
