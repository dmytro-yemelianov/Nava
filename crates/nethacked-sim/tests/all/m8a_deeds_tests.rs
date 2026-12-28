//! M8a A1: the chronicle, the conducts and the achievements by the commands
//! that tell of them. Their wording is compared by the scenes of `a1-*`.

use nethacked_core::ActionAst;
use nethacked_data::achievements::{ACH_BLND, ACH_MEDU, ACH_NUDE, ACH_TUNE};
use nethacked_sim::world::SimulationWorld;
use nethacked_sim::GameEvent;
use nethacked_types::Locale;

fn lines(page: GameEvent) -> Vec<String> {
    match page {
        GameEvent::Page { lines, .. } => lines,
        other => panic!("{other:?} is not a page"),
    }
}

/// The page `command` opens.
fn page(w: &mut SimulationWorld, command: ActionAst) -> Vec<String> {
    let mut events = w.step_player_action(command);
    events.retain(|e| matches!(e, GameEvent::Page { .. }));
    lines(events.remove(0))
}

#[test]
fn a_new_games_chronicle_opens_with_her_arrival() {
    let mut w = SimulationWorld::new_with_seed(5);
    let lines = page(&mut w, ActionAst::Chronicle);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[1].ends_with("entered the dungeon"), "{lines:?}");
}

#[test]
fn an_achievement_is_told_once() {
    let mut w = SimulationWorld::new_with_seed(5);
    w.record_achievement(ACH_MEDU as i8);
    let first = page(&mut w, ActionAst::Chronicle).len();
    w.record_achievement(ACH_MEDU as i8);
    assert_eq!(page(&mut w, ActionAst::Chronicle).len(), first);
    w.record_achievement(ACH_TUNE as i8);
    // in play the list would give the Amulet away
    let now = page(&mut w, ActionAst::Conduct);
    assert!(!now.iter().any(|l| l.contains("Medusa")), "{now:?}");
    let end = lines(w.show_conduct(true));
    assert!(end.iter().any(|l| l.contains("Medusa")), "{end:?}");
}

#[test]
fn the_conducts_are_told_in_the_present_and_at_the_end_in_the_past() {
    let mut w = SimulationWorld::new_with_seed(5);
    w.conducts.wishes = 0;
    let now = page(&mut w, ActionAst::Conduct);
    assert!(now.contains(&" You have used no wishes.".to_string()));
    let end = lines(w.show_conduct(true));
    assert!(end.contains(&" You used no wishes.".to_string()));
    assert_eq!(now.len(), end.len());
}

#[test]
fn the_ukrainian_conducts_have_no_english_line() {
    let mut w = SimulationWorld::new_with_seed(5);
    w.set_locale(Locale::Uk);
    for line in page(&mut w, ActionAst::Conduct) {
        assert!(!line.contains("You"), "{line}");
    }
}

// C: end.c really_done: blind and nude the whole game, once some progress was made
#[test]
fn a_blind_nudist_who_got_somewhere_has_both_achievements_at_the_end() {
    let mut w = SimulationWorld::new_with_seed(5);
    w.set_locale(Locale::En);
    w.progress.history.roleplay.blind = true;
    w.progress.history.roleplay.nudist = true;
    w.record_achievement(ACH_MEDU as i8);
    w.end_game(
        nethacked_sim::EndHow::Died,
        nethacked_sim::Killer::by("starvation"),
    );
    for got in [ACH_BLND, ACH_NUDE] {
        assert!(w.progress.history.uachieved.contains(&(got as i8)), "{got}");
    }
}
