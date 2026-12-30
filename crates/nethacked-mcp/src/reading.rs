//! A client's answer read for the open question.

use nethacked_agent::{direction_for_key, yn_key, Answer, MenuItem, MenuMode, Prompt, PromptKind};
use nethacked_types::{Coord, Direction};

use crate::ask::picks;

/// What a text comes to.
pub(crate) enum Read {
    Answer(Answer),
    /// `?` at a direction: C shows its help and asks again.
    Help,
    /// The text does not fit; how to answer.
    Unfit(&'static str),
    /// A key of the cursor for which the map has nothing.
    Absent(char),
}

const NAMES: [(&str, Direction); 11] = [
    ("north", Direction::North),
    ("northeast", Direction::NorthEast),
    ("east", Direction::East),
    ("southeast", Direction::SouthEast),
    ("south", Direction::South),
    ("southwest", Direction::SouthWest),
    ("west", Direction::West),
    ("northwest", Direction::NorthWest),
    ("up", Direction::Up),
    ("down", Direction::Down),
    ("self", Direction::None),
];

pub(crate) const SQUARE: &str = "Answer with a square x,y, a key by which the cursor jumps \
                          (<, >, _, m, o, d, x, a or another symbol the map shows), or null.";

/// `None` is Escape.
pub(crate) fn read(prompt: &Prompt, text: Option<&str>) -> Read {
    let Some(text) = text else {
        return Read::Answer(Answer::Cancel);
    };
    let answer = match &prompt.kind {
        PromptKind::Item { .. } => item(text).ok_or(
            "Answer with a letter of the pack, a count before it if wanted (b, 5b), or null.",
        ),
        PromptKind::Direction => return direction(text),
        PromptKind::Position => square(text).ok_or(SQUARE),
        PromptKind::YesNo { choices, default } => single(text)
            .and_then(|key| yn_key(choices, *default, key))
            .ok_or("Answer with one of the keys of the choices, or null."),
        PromptKind::Menu { items, mode } => menu(items, mode, text).ok_or(
            "Answer with rows by their keys or numbers (a,c; 2:5 is five of row 2), \
             one row where the kind is menu, or null.",
        ),
        PromptKind::Text | PromptKind::Page { .. } => Ok(Answer::Text(text.to_string())),
    };
    match answer {
        Ok(answer) => Read::Answer(answer),
        Err(how) => Read::Unfit(how),
    }
}

/// `text` when it is one character.
pub(crate) fn single(text: &str) -> Option<char> {
    let mut chars = text.chars();
    chars.next().filter(|_| chars.next().is_none())
}

/// A letter with the count typed before it.
fn item(text: &str) -> Option<Answer> {
    let text = text.trim();
    let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let letter = single(&text[digits..])?;
    match digits {
        0 => Some(Answer::Item(letter)),
        _ => Some(Answer::ItemCount(letter, text[..digits].parse().ok()?)),
    }
}

/// A name, else a key; a key that names no direction is C's to refuse.
fn direction(text: &str) -> Read {
    let word = text.trim().to_ascii_lowercase();
    let named = NAMES.iter().find(|(name, _)| *name == word);
    if let Some(&(_, dir)) = named {
        return Read::Answer(Answer::Direction(dir));
    }
    match single(text) {
        Some('?') => Read::Help,
        Some(key) => Read::Answer(match direction_for_key(key) {
            Some(dir) => Answer::Direction(dir),
            None => Answer::Text(key.to_string()),
        }),
        None => Read::Unfit(
            "Answer with a direction (north, northeast, ..., up, down, self), its key, or null.",
        ),
    }
}

/// `x,y`; a `.` or `,` after it is the confirmation.
fn square(text: &str) -> Option<Answer> {
    let text = text.trim();
    let text = text.strip_suffix(['.', ',']).unwrap_or(text);
    let (x, y) = text.split_once(',')?;
    let at = Coord::new(x.trim().parse().ok()?, y.trim().parse().ok()?)?;
    Some(Answer::Position(at))
}

/// The rows `word` names: the first with that letter, else in a menu of many picks every row
/// of that group, else the row of that number.
fn rows_of(items: &[MenuItem], mode: &MenuMode, word: &str) -> Vec<usize> {
    let pickable = || items.iter().enumerate().filter(|(_, item)| picks(item));
    if let Some(key) = single(word) {
        let lettered = pickable().find(|(_, item)| item.keys.starts_with(key));
        if let Some((n, _)) = lettered {
            return vec![n];
        }
        let group = pickable().filter(|(_, item)| item.keys.contains(key));
        let group: Vec<usize> = group.map(|(n, _)| n).collect();
        if !group.is_empty() && (*mode == MenuMode::Any || group.len() == 1) {
            return group;
        }
    }
    let number = word.parse().ok();
    let number = number.filter(|&n: &usize| items.get(n).is_some_and(picks));
    number.into_iter().collect()
}

/// The words of `text`, parted by commas; a text of one key is that key, a comma too.
fn words(text: &str) -> Vec<&str> {
    let text = text.trim();
    if single(text).is_some() {
        return vec![text];
    }
    let words = text.split(',').map(str::trim);
    words.filter(|w| !w.is_empty()).collect()
}

/// The row and the count of a word. A single character is a key, `:` too; a longer word
/// ends in `:count` at its last colon, so that `::5` is five of row `:`.
fn counted(word: &str) -> Option<(&str, u32)> {
    let parted = word.rsplit_once(':').filter(|_| single(word).is_none());
    match parted {
        Some((row, count)) => Some((row.trim(), count.trim().parse().ok()?)),
        None => Some((word, 0)),
    }
}

/// Words `row` or `row:count`; no word picks nothing.
fn menu(items: &[MenuItem], mode: &MenuMode, text: &str) -> Option<Answer> {
    let mut picks: Vec<(usize, u32)> = Vec::new();
    for word in words(text) {
        let (row, count) = counted(word)?;
        let rows = rows_of(items, mode, row);
        if rows.is_empty() {
            return None;
        }
        picks.extend(rows.into_iter().map(|n| (n, count)));
    }
    if *mode == MenuMode::One && picks.len() > 1 {
        return None;
    }
    Some(match picks.iter().all(|&(_, count)| count == 0) {
        true => Answer::Menu(picks.into_iter().map(|(n, _)| n).collect()),
        false => Answer::MenuCounts(picks),
    })
}

#[cfg(test)]
mod tests {
    use super::{counted, words};

    /// GR46-4: `:` is a key of menus as well as what parts a row from its count.
    #[test]
    fn a_colon_or_a_comma_alone_is_a_key() {
        assert_eq!(words(","), [","]);
        assert_eq!(words("a, :"), ["a", ":"]);
        assert_eq!(counted(":"), Some((":", 0)));
        assert_eq!(counted("::5"), Some((":", 5)));
        assert_eq!(counted("2:5"), Some(("2", 5)));
        assert_eq!(counted("a:"), None);
    }
}
