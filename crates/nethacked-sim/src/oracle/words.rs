//! The `word` records of a trace: what C's helpers returned when they drew an
//! imagined word (`scripts/oracle/orcword.h`).

use nethacked_data::display_words::BOGUSMONS;
use nethacked_i18n::monnam::display::{Helper, Word};

const HELPERS: [Helper; 7] = [
    Helper::HColor,
    Helper::HLiquid,
    Helper::RndMonNam,
    Helper::HaluGname,
    Helper::TrapName,
    Helper::NameFloorObj,
    Helper::DoOname,
];

/// `<helper> "<result>"[ code=<c>] @ <caller>(<file.c>:<line>)`; in the
/// result `"` and `\` are escaped by `\`.
pub(super) fn parse_word(s: &str) -> Option<(Helper, Word)> {
    let (name, rest) = s.split_once(' ')?;
    let helper = HELPERS.into_iter().find(|h| h.name() == name)?;
    let mut chars = rest.strip_prefix('"')?.chars();
    let mut text = String::new();
    loop {
        match chars.next()? {
            '"' => break,
            '\\' => text.push(chars.next()?),
            c => text.push(c),
        }
    }
    let code = chars.as_str().strip_prefix(" code=");
    // the trace writes `-` for no code, which is the code of some men too
    let code = code
        .and_then(|c| c.chars().next())
        .filter(|c| *c != '-' || own_name(&text));
    Some((helper, Word { text, code }))
}

/// Whether the made-up monster `text` has the code `-`; the lines of the file
/// are padded.
fn own_name(text: &str) -> bool {
    let mut lines = BOGUSMONS.iter().map(|line| line.trim_end_matches('_'));
    lines.any(|line| line.strip_prefix('-') == Some(text))
}
