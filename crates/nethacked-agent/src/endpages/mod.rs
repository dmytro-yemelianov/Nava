//! The pages behind the DYWYPI questions (C `end.c disclose`): final
//! enlightenment, vanquished and genocided species, conduct and the dungeon
//! overview, each as C words it in its final (past tense) form.

mod attributes;

pub(crate) use attributes::attributes_page;

use nethacked_sim::{EndHow, GameEnd, GameEvent, SimulationWorld};

/// The overview as the engine tells it at the end of a game.
// C: end.c disclose, dump_everything
pub(crate) fn overview_page(w: &mut SimulationWorld, end: &GameEnd) -> Vec<String> {
    let why = if end.how >= EndHow::Panicked { 1 } else { 2 };
    let mut events = Vec::new();
    w.show_overview(why, end.how as i32, &mut events);
    lines_of_events(events)
}

/// The conducts and the achievements at the end of a game.
// C: insight.c show_conduct (final)
pub(crate) fn conduct_page(w: &SimulationWorld) -> Vec<String> {
    lines_of_events(vec![w.show_conduct(true)])
}

/// The dead monsters in her order; `dumping` for the dumplog.
// C: insight.c list_vanquished
pub(crate) fn vanquished_page(w: &SimulationWorld, dumping: bool) -> Vec<String> {
    lines_of_events(w.vanquished_page(dumping).into_iter().collect())
}

/// The species that are gone, the extinct ones too.
// C: insight.c list_genocided
pub(crate) fn genocided_page(w: &SimulationWorld, dumping: bool) -> Vec<String> {
    lines_of_events(w.genocided_page(false, dumping).into_iter().collect())
}

/// The lines the engine said, and those of its pages.
pub(crate) fn lines_of_events(events: Vec<GameEvent>) -> Vec<String> {
    let lines = |e| match e {
        GameEvent::LogMessage { text } => vec![text],
        GameEvent::Page { title, mut lines } => {
            lines.insert(0, title);
            lines
        }
        _ => Vec::new(),
    };
    events.into_iter().flat_map(lines).collect()
}
