//! The replay of the `word` records: the display stream of a world answers C's
//! helpers from them.

use super::{Trace, TraceEvent};
use nethacked_sim::world::SimulationWorld;

/// Whether the trace was recorded with words: one without them does not
/// compare imagined words.
pub(super) fn has_words(t: &Trace) -> bool {
    t.events.iter().any(|e| matches!(e, TraceEvent::Word(..)))
}

/// What of the command's records `world` could not answer, or left unasked.
pub(super) fn words_left(world: &SimulationWorld) -> Option<String> {
    let (difference, left) = world.display.word_replay_state();
    difference.or_else(|| {
        (left > 0).then(|| format!("word records: C made {left} imagined words Rust did not"))
    })
}
