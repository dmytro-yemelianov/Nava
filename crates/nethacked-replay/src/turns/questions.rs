//! Whether the engine asks what C asked. A question that C has and the engine has not, or words
//! otherwise, is a difference; and where the log ends at a question, which tells nothing of the
//! rest of the command, it is the only proof that the engine stopped there too.

use crate::ending::{is_dump_core, is_end_question};
use nethacked_sim::world::SimulationWorld;

/// The difference of the questions of a command: C asked `asked`, and `actual` asked
/// `answered`, which C's answers took, besides what is pending. None where her game is over,
/// whose questions are the frontend's.
pub(super) fn not_asked(
    actual: &SimulationWorld,
    asked: &[String],
    mut answered: Vec<String>,
) -> Option<String> {
    if actual.ending.game.is_some() {
        return None;
    }
    answered.extend(actual.pending_question().map(|q| q.text));
    missing(asked, &answered, one_dungeon(actual))
}

/// [`not_asked`] of the command that ended the game: C asked `asked` before the disclosure. What
/// is pending is the disclosure's, and counts for nothing here.
pub(super) fn before_the_end(
    actual: &SimulationWorld,
    asked: &[String],
    answered: &[String],
) -> Option<String> {
    let asked: Vec<String> = asked.iter().filter(|q| !is_dump_core(q)).cloned().collect();
    missing(&asked, answered, one_dungeon(actual))
}

/// Whether she has reached no more than one dungeon.
fn one_dungeon(actual: &SimulationWorld) -> bool {
    let reached = actual.dungeon.dungeons.iter();
    reached.filter(|d| d.dunlev_ureached != 0).count() <= 1
}

/// The questions of C that a frontend asks before it gives the engine the action, by their whole
/// text: the agent's `confirmed` and `agreed`, its menus, and the client's two levels.
const FRONTENDS: [&str; 17] = [
    "Are you sure you want to pray?",              // C: pray.c dopray
    "Really quit without saving?",                 // C: end.c done2
    "Kick your steed?",                            // C: dokick.c dokick
    "Choose which spell to cast",                  // C: spell.c getspell
    "Cast which spell?",                           // C: spell.c getspell
    "What do you want to name?",                   // C: do_name.c docallcmd
    "View discoveries for which sort of objects?", // C: o_init.c doclassdisco
    "Ordering of discoveries",                     // C: o_init.c choose_disco_sort
    "Pick up what?",                               // C: pickup.c pickup
    "What would you like to drop?",                // C: do.c menu_drop, the replay's D of coins
    "Advance skills without practice?",            // C: weapon.c enhance_weapon_skill
    "Pick a skill to advance:",                    // C: weapon.c enhance_weapon_skill
    "To what experience level do you want to be set?", // C: wizcmds.c wiz_level_change
    "To what level do you want to teleport?",      // C: teleport.c level_tele
    "Level teleport to where:",                    // C: dungeon.c print_dungeon
    "Pick an interesting thing in view for travel destination", // C: getpos.c getpos_menu
    "Talk to whom? (in what direction)",           // C: sounds.c dochat, its getdir
];

/// Whether a frontend asks `q`: one of [`FRONTENDS`], or one of the kinds that C words with a
/// name in it.
fn of_the_frontend(q: &str) -> bool {
    // C: cmd.c paranoid_query, which may add `"Yes" or "No":` and "[yes|no]"
    let q = q.strip_prefix("\"Yes\" or \"No\": ").unwrap_or(q);
    let paranoid = FRONTENDS[..2]
        .iter()
        .any(|p| q.strip_prefix(p).is_some_and(|rest| rest.starts_with(" [")));
    let between = |start: &str, end: &str| q.starts_with(start) && q.ends_with(end);
    // C: invent.c getobj, "What do you want to drink? [fg or ?*]"
    let object = between("What do you want to ", "]") && q.contains("? [");
    let other = [
        between("Adjust letter to what [", "(? see used letters)?"), // C: invent.c doorganize
        between("Do what with ", "?"),                               // C: invent.c itemactions
        between("What do you want to call ", "?"), // C: do_name.c do_mgivenname; docall has "Call"
        between("What do you want to name this ", "?"), // C: do_name.c do_oname
        between("Which ", ", Right or Left?"),     // C: do_wear.c accessory_or_armor_on
        between("Dip ", "?") && q.contains(" into the "), // C: potion.c dodip
        q.starts_with("Current skills:"),          // C: weapon.c enhance_weapon_skill
    ];
    q == "In what direction?"
        || object
        || paranoid
        || other.contains(&true)
        || FRONTENDS.contains(&q)
}

/// The kinds of objects, which the frontend asks for once the engine has asked what to do with
/// the container.
// C: pickup.c menu_loot
fn kinds_of_loot(q: &str) -> bool {
    let kinds = [
        "Put what type of objects into ",
        "Take what type of objects out of ",
    ];
    kinds.iter().any(|k| q.starts_with(k))
}

fn of_a_container(q: &str) -> bool {
    let what = ["Take what out of ", "Put what into "];
    q.contains("Do what with ") || what.iter().any(|w| q.starts_with(w))
}

/// A menu's title that the driver logs and that asks nothing: C shows the window of a
/// monster's things, and picks the only dungeon of a portal itself.
// C: invent.c display_minventory; artifact.c invoke_create_portal
fn asks_nothing(q: &str, one_dungeon: bool) -> bool {
    q.ends_with(" possessions:") || one_dungeon && q == "Open a portal to which dungeon?"
}

/// C's first question of `asked` that the engine, which asked `ours` in this order, has not.
/// A frontend's questions come before the action: after the engine's first none is excused,
/// but the kinds of things after that what to do with a container. What a row of the menu of a
/// square asks (C: cmd.c here_cmd_menu, there_cmd_menu) is the engine's to ask.
fn missing(asked: &[String], ours: &[String], one_dungeon: bool) -> Option<String> {
    let mut next = 0;
    let mut last = "";
    for c in asked.iter().map(|q| q.trim_end()) {
        match ours[next..].iter().position(|q| q.trim_end() == c) {
            Some(at) => {
                next += at + 1;
                last = c;
            }
            None if asks_nothing(c, one_dungeon) => {}
            None if last.is_empty() && of_the_frontend(c) => {}
            // C: pickup.c use_container, "Do what with it?" comes first, or the other half
            None if kinds_of_loot(c) && of_a_container(last) => {}
            None => return Some(format!("C asks {c:?}, Rust asks {:?}", &ours[next..])),
        }
    }
    None
}

/// The difference where the log ends at C's question `q` and the engine, which has `asked` in
/// this command, waits at `pending`: another one, or none.
pub(super) fn stops_elsewhere(q: &str, pending: Option<&str>, asked: bool) -> Option<String> {
    let same = pending.map(str::trim_end) == Some(q.trim_end());
    // the disclosure's questions are the agent's (its `oracle_end_replay` answers them)
    let frontends = pending.is_none() && (!asked && q != "Die?" || is_end_question(q));
    (!same && !frontends).then(|| format!("C stops at {q:?}, Rust at {pending:?}"))
}

#[cfg(test)]
mod tests {
    use super::{before_the_end, missing, stops_elsewhere};
    use nethacked_sim::world::SimulationWorld;
    use nethacked_sim::{EndHow, Killer};

    fn texts(of: &[&str]) -> Vec<String> {
        of.iter().map(|q| q.to_string()).collect()
    }

    fn differs(asked: &[&str], ours: &[&str]) -> bool {
        missing(&texts(asked), &texts(ours), false).is_some()
    }

    #[test]
    fn a_scene_cut_at_a_question_passes_only_when_that_question_is_pending() {
        let dry = "Dry up fountain?";
        assert!(!differs(&[dry], &[dry]));
        assert!(differs(&[dry], &[]));
        assert!(differs(&[dry], &["Die?"]));
    }

    #[test]
    fn an_answered_question_must_be_asked_in_cs_words_and_order() {
        assert!(differs(&["Really attack?", "Die?"], &["Die?"]));
        assert!(differs(
            &["Die?", "Really attack?"],
            &["Really attack?", "Die?"]
        ));
    }

    #[test]
    fn only_a_frontends_question_before_the_engines_is_excused() {
        let zap = "What do you want to zap? [a or ?*]";
        assert!(!differs(&[zap, "In what direction?"], &[]));
        assert!(!differs(&[zap, "Die?"], &["Die?"]));
        assert!(differs(&["Die?", zap], &["Die?"]));
        assert!(differs(&["Call a scroll labeled ZELGO MER:"], &[]));
        let (what, kinds) = (
            "Your sack is empty.  Do what with it?",
            "Put what type of objects into your sack?",
        );
        let put = "Put what into your sack?";
        assert!(!differs(&[what, kinds, put], &[what, put]));
        assert!(differs(&["Die?", kinds], &["Die?"]));
        let (menu, spell) = ("What do you want to do?", "Choose which spell to cast");
        assert!(differs(&[menu, spell], &[menu]));
    }

    #[test]
    fn the_command_that_ends_the_game_asks_what_c_asked_before_the_disclosure() {
        let mut w = SimulationWorld::new_with_seed(1);
        w.set_end_waits(true);
        w.end_game(EndHow::Quit, Killer::default());
        assert!(w.game_end().is_some());
        let asked = texts(&["What do you want to zap? [a or ?*]", "Die?"]);
        assert!(before_the_end(&w, &asked, &[]).is_some());
        assert!(before_the_end(&w, &asked, &texts(&["Die?"])).is_none());
        // C: end.c done2
        let quit = texts(&["Really quit without saving?", "Dump core?"]);
        assert!(before_the_end(&w, &quit, &quit[..1]).is_none());
    }

    #[test]
    fn a_scene_that_ends_at_a_question_ends_there_for_the_engine_too() {
        let (die, dry) = ("Die?", "Dry up fountain?");
        let elsewhere = |pending, asked| stops_elsewhere(dry, pending, asked).is_some();
        assert!(!elsewhere(Some(dry), true));
        assert!(elsewhere(Some(die), true));
        assert!(elsewhere(None, true), "asked and answered");
        assert!(!elsewhere(None, false), "a frontend's");
        let ending = |q, asked| stops_elsewhere(q, None, asked).is_some();
        assert!(ending(die, false), "the engine asks it");
        let disclosed = "Do you want your possessions identified?";
        assert!(!ending(disclosed, true), "after the end of the game");
    }
}
