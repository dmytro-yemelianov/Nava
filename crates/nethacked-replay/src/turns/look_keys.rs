//! The cursor of `/` and `;` in a trace: the squares it picked, as the engine's answers.

use nethacked_dungeon::Shown;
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

/// Whether `m` asks a teleport's square, of the hero or of her and her steed.
pub(super) fn asks_where_to(m: &str) -> bool {
    let steed = m.strip_prefix("Where do you and ");
    let steed = steed.and_then(|m| m.strip_suffix(" want to be teleported?"));
    m == Messages::where_teleported(steed, Locale::En)
}

/// Whether a teleport took the square its cursor picked, so that she stands there after it.
// C: teleport.c scrolltele, its "Sorry..."
pub(super) fn lands_there(msgs: &[String]) -> bool {
    let sorry = |m: &String| m == Messages::tele_sorry(Locale::En);
    msgs.iter().any(|m| asks_where_to(m)) && !msgs.iter().any(sorry)
}

/// A look needs the map that the hero has drawn: what she sees now, and the ground she has seen.
pub(super) fn draw_for_look(
    (group, msgs): (&[String], &[String]),
    w: &mut SimulationWorld,
    exp: &Loader,
) {
    if looks(group) {
        drawn(w);
        remember_seen(w, &exp.squares_seen());
        imagine_as_told(group, w, msgs);
    }
}

/// The monster that a hallucination put on the map at the square she looks at: the display's
/// own numbers chose it, which no line of a trace has, but C's answer begins with its letter.
// C: display.c newsym, what_mon (display.h); pager.c do_look
fn imagine_as_told(group: &[String], w: &mut SimulationWorld, msgs: &[String]) {
    let at = group.iter().rev().find_map(|g| place_of(g));
    let shown = at.and_then(|at| Some((at, w.imagined_at(at)?)));
    let Some((at, Shown::Monster { female, .. })) = shown else {
        return;
    };
    let told = msgs.iter().rev().find_map(|m| {
        let (letter, _) = m.split_once("        ")?;
        letter.parse::<char>().ok()
    });
    let mut all = w.ruleset.monsters.iter();
    let species = told.and_then(|letter| all.position(|m| m.glyph == letter));
    if let Some(species) = species {
        let species = species as i32;
        w.level.show(at, Some(Shown::Monster { species, female }));
    }
}

#[cfg(test)]
mod tests {
    use super::lands_there;
    use nethacked_i18n::Messages;
    use nethacked_types::Locale;

    #[test]
    fn a_teleport_that_is_refused_answers_with_the_square_that_was_picked() {
        let asked = Messages::where_teleported(None, Locale::En).to_string();
        let sorry = Messages::tele_sorry(Locale::En).to_string();
        assert!(lands_there(&[asked.clone()]));
        assert!(!lands_there(&[asked, sorry]));
        assert!(!lands_there(&[]));
    }
}
