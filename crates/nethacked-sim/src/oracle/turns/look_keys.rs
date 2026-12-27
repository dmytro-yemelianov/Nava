//! The cursor of `/` and `;` in a trace: the squares it picked, as the engine's answers.

use nethacked_i18n::{Locale, Messages};
use nethacked_types::Coord;

use super::keys::PICK_KEYS;

/// The key of a cursor that picks its square.
pub(super) fn pick_key(line: &str) -> Option<&str> {
    let picks = PICK_KEYS.contains(&line);
    picks.then(|| line.strip_prefix("key ")).flatten()
}

/// The square of an answer "at x y".
pub(super) fn place_of(answer: &str) -> Option<Coord> {
    let mut words = answer.strip_prefix("at ")?.split(' ');
    let mut number = || words.next()?.parse().ok();
    Coord::new(number()?, number()?)
}

/// Whether the group is `/` or `;`, which ask for a square with a cursor.
// C: pager.c do_look
pub(super) fn looks(group: &[String]) -> bool {
    group.iter().any(|g| g == "key /" || g == "key ;")
}

/// Whether the line is the question of `/` and `;`.
pub(super) fn asks_where_to_look(line: &str) -> bool {
    [true, false]
        .map(|long| Messages::pick_location(long, Locale::En))
        .contains(&line)
}
