//! `?`, `&` and `^A` where no trace of the C game shows them.

use nethacked_core::Reply;
use nethacked_data::ItemKindId as K;
use nethacked_sim::{ActionAst, GameEvent, SimulationWorld};
use nethacked_types::Locale;

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack.rs"]
mod pack;

fn act(w: &mut SimulationWorld, action: ActionAst) -> Vec<GameEvent> {
    w.step_player_action(action)
}

fn pages(events: &[GameEvent]) -> Vec<&[String]> {
    fn page(e: &GameEvent) -> Option<&[String]> {
        match e {
            GameEvent::Page { lines, .. } => Some(lines),
            _ => None,
        }
    }
    events.iter().filter_map(page).collect()
}

/// Asks for help, and picks the row that has `words`.
fn help_about(w: &mut SimulationWorld, words: &str) -> Vec<GameEvent> {
    act(w, ActionAst::Help);
    let rows = w.pending_question().expect("the menu of help").rows;
    let row = rows.iter().position(|r| r.text.contains(words));
    let picks = vec![(row.expect(words), 0)];
    act(w, ActionAst::Answer(Reply::Picks(picks)))
}

fn what_does(w: &mut SimulationWorld, key: &str) -> String {
    act(w, ActionAst::WhatDoes);
    let events = act(w, ActionAst::Answer(Reply::Text(key.into())));
    pack::lines(&events).pop().expect(key)
}

// C: pager.c dohelp, display_file
#[test]
fn a_text_of_the_help_is_shown_by_its_name() {
    let mut w = pack::hero();
    let shown = help_about(&mut w, "Longer explanation of game options");
    let file = |e: &GameEvent| matches!(e, GameEvent::ShowFile { name } if name == "opthelp");
    assert!(shown.iter().any(file));
}

// C: cmd.c doextlist
#[test]
fn the_commands_of_debug_mode_are_not_listed() {
    let mut w = pack::hero();
    let events = help_about(&mut w, "extended commands");
    let pages = pages(&events);
    let names: Vec<_> = { pages[0].iter() }
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    assert!(names.contains(&"chat") && names.contains(&"repeat"));
    assert!(!names.iter().any(|n| n.starts_with("wiz")));
}

// C: pager.c dowhatdoes, whose `once` is the program's
#[test]
fn a_key_is_told_in_her_language_and_the_tip_comes_once() {
    let mut w = pack::hero();
    let first = pack::act(&mut w, ActionAst::WhatDoes);
    assert_eq!(first, ["Ask about '&' or '?' to get more info."]);
    act(&mut w, ActionAst::Answer(Reply::Quit));
    assert!(pack::act(&mut w, ActionAst::WhatDoes).is_empty());
    act(&mut w, ActionAst::Answer(Reply::Quit));
    let english = what_does(&mut w, "s");
    assert!(english.ends_with("(#search)."));
    w.set_locale(Locale::Uk);
    let ukrainian = what_does(&mut w, "s");
    assert!(ukrainian != english && ukrainian.ends_with("(#search)."));
}

/// `^A` names the object by its letter: another one in its place is not dropped.
// C: cmd.c do_repeat; invent.c getobj
#[test]
fn a_repeat_does_not_take_what_moved_into_the_place_of_the_old_object() {
    let mut w = pack::hero();
    let none = pack::act(&mut w, ActionAst::Repeat);
    assert_eq!(none, ["There is no command available to repeat."]);
    pack::carry(&mut w, K::APPLE, 1);
    let orange = pack::carry(&mut w, K::ORANGE, 1);
    act(&mut w, ActionAst::Drop(0));
    assert_eq!(w.invent(), [orange]);
    act(&mut w, ActionAst::Repeat);
    assert_eq!(w.invent(), [orange]);
}

// C: nhlua.c get_lua_version, which keeps what it found
#[test]
fn the_version_draws_only_when_it_is_first_asked_for() {
    let mut w = pack::hero();
    let draws = |w: &mut SimulationWorld| {
        let before = w.rng.clone();
        w.step_menu_requested(ActionAst::VersionShort);
        w.rng != before
    };
    assert!(draws(&mut w));
    assert!(!draws(&mut w));
}
