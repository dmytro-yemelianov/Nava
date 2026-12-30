//! The cursor of `/` and `;` in a trace: the squares it picked, as the engine's answers.

use nethacked_i18n::{Locale, Messages};
use nethacked_sim::replay_access::WorldAccess;
use nethacked_types::Coord;

use super::super::loader::Loader;
use super::keys::{cursor_moved, PICK_KEYS};
use super::setup::{drawn, remember_seen};
use nethacked_sim::SimulationWorld;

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

/// C describes each square the cursor passes (`autodescribe`), which makes an object beside her
/// seen. A cursor of the engine's frontends changes nothing.
// C: getpos.c auto_describe; pager.c object_from_map
pub(super) fn describe_passed(w: &mut SimulationWorld, from: Coord, keys: &[String]) {
    drawn(w);
    for n in 1..keys.len() {
        let at = cursor_moved(from, &keys[..n]).and_then(|at| place_of(&at));
        let Some(at) = at.filter(|at| at.is_adjacent(w.hero_coord())) else {
            continue;
        };
        if w.m_at(at).is_none() {
            w.look_at_object(at);
        }
    }
}

/// Whether the group is `/`, `;`, `#lookaround` or one that leads there, which read the map.
// C: pager.c do_look; cmd.c dotherecmdmenu
pub(super) fn looks(group: &[String]) -> bool {
    group.iter().any(|g| {
        let looks = [
            "key /",
            "key ;",
            "key ?",
            "ext lookaround",
            "ext therecmdmenu",
        ];
        looks.contains(&g.as_str())
    })
}

/// Whether the line is the question of `/` and `;`, or of `#therecmdmenu`.
pub(super) fn asks_where_to_look(line: &str) -> bool {
    line == Messages::click_where(Locale::En)
        || [true, false]
            .map(|long| Messages::pick_location(long, Locale::En))
            .contains(&line)
}

/// A look needs the map that the hero has drawn: what she sees now, and the ground she has seen.
pub(super) fn draw_for_look(group: &[String], w: &mut SimulationWorld, exp: &Loader) {
    if looks(group) {
        drawn(w);
        remember_seen(w, &exp.squares_seen());
    }
}
