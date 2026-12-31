//! The encyclopedia (dat/data.base) and the help files of dat/, packed: unpacked once, at the
//! first read.

use std::sync::OnceLock;

static PACKED: &[u8] = include_bytes!("generated/texts.bin");

/// One entry of dat/data.base: its keys, a `~` one excluding what it matches, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub keys: Vec<&'static str>,
    pub lines: Vec<&'static str>,
}

/// The files of the pack, each with its lines.
fn files() -> &'static [(&'static str, Vec<&'static str>)] {
    static FILES: OnceLock<Vec<(&str, Vec<&str>)>> = OnceLock::new();
    static TEXT: OnceLock<String> = OnceLock::new();
    FILES.get_or_init(|| {
        let text = TEXT.get_or_init(|| {
            // the generator wrote it, so it unpacks and is UTF-8
            let bytes = miniz_oxide::inflate::decompress_to_vec(PACKED).unwrap_or_default();
            String::from_utf8(bytes).unwrap_or_default()
        });
        let mut files: Vec<(&str, Vec<&str>)> = Vec::new();
        for line in text.strip_suffix('\n').unwrap_or(text).split('\n') {
            match line.strip_prefix('\u{c}') {
                Some(name) => files.push((name, Vec::new())),
                None => {
                    if let Some((_, lines)) = files.last_mut() {
                        lines.push(line);
                    }
                }
            }
        }
        files
    })
}

/// The lines of a help file of dat/ (`help`, `hh`, `keyhelp`, `opthelp`, `optmenu`, `history`,
/// `license`).
// C: files.c, pager.c display_file
pub fn help_text(file: &str) -> Option<&'static [&'static str]> {
    let of = files().iter().find(|(name, _)| *name == file)?;
    Some(&of.1)
}

/// The entries of the encyclopedia, in C's order: a key starts a line at the margin, and its text
/// follows the last key.
// C: makedefs.c do_data
pub fn entries() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let mut entries: Vec<Entry> = Vec::new();
        for &line in help_text("data.base").unwrap_or_default() {
            let key = line.starts_with(|c| c > ' ');
            match entries.last_mut() {
                Some(e) if !key => e.lines.push(line),
                Some(e) if e.lines.is_empty() => e.keys.push(line),
                _ if key => entries.push(Entry {
                    keys: vec![line],
                    lines: Vec::new(),
                }),
                _ => {}
            }
        }
        entries
    })
}
