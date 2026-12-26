//! The pages behind the DYWYPI questions (C `end.c disclose`): final
//! enlightenment, vanquished and genocided species, conduct and the dungeon
//! overview, each as C words it in its final (past tense) form.

mod attributes;
mod conduct;
mod vanquished;

pub(crate) use attributes::attributes_page;
pub(crate) use conduct::conduct_page;
pub(crate) use vanquished::vanquished_page;

use nethacked_sim::{EndHow, GameEnd, GameEvent, SimulationWorld};

/// The overview as the engine tells it at the end of a game.
// C: end.c disclose, dump_everything
pub(crate) fn overview_page(w: &mut SimulationWorld, end: &GameEnd) -> Vec<String> {
    let why = if end.how >= EndHow::Panicked { 1 } else { 2 };
    let mut events = Vec::new();
    w.show_overview(why, end.how as i32, &mut events);
    lines_of_events(events)
}

/// The lines the engine said.
pub(crate) fn lines_of_events(events: Vec<GameEvent>) -> Vec<String> {
    let text = |e| match e {
        GameEvent::LogMessage { text } => Some(text),
        _ => None,
    };
    events.into_iter().filter_map(text).collect()
}
