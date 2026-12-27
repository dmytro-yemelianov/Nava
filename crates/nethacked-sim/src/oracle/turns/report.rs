//! What [`super::replay_turns`] reports.

use std::collections::BTreeSet;

use super::super::calls::DiffKind;
use super::super::TraceEvent;
use crate::world::SimulationWorld;

/// The first difference of a replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnDiff {
    /// The command, from 0: a group of keys (`m`, `s`) is one.
    pub command: usize,
    /// The game turn (`moves`) the command began in.
    pub turn: i64,
    /// The C `m_id` of the first monster that differs, if one does.
    pub monster: Option<u32>,
    pub kind: DiffKind,
    pub text: String,
    /// The first stub of another card the command entered before the difference (as
    /// `replay_calls` reads it with `take_entered_stubs_at`): the card that owns it owns
    /// the stop. `None`: no stub was entered, so the difference is the engine's own.
    pub stub: Option<&'static str>,
}

/// The result of [`replay_turns`].
#[derive(Debug, Clone, Default)]
pub struct TurnReport {
    /// The commands of the trace (debug commands included).
    pub commands: usize,
    /// The hero's commands played and compared.
    pub played: usize,
    /// Those that agreed in everything.
    pub agreed: usize,
    pub difference: Option<TurnDiff>,
    /// Why the replay stopped without a difference: a key the table has no
    /// action for.
    pub stopped: Option<String>,
    /// The command, from 0, in which C's debug hero outlived her death: the
    /// trace has commands after it, which are not played.
    pub outlived: Option<usize>,
    /// The C function of the command it stopped at, when the engine does not
    /// have it yet (`magic_keys`).
    pub not_ported: Option<&'static str>,
    /// The fields of the trace the engine cannot hold.
    pub skipped: BTreeSet<String>,
}

impl TurnReport {
    /// The report as text.
    pub fn summary(&self) -> String {
        let mut s = format!(
            "{} commands, {} played, {} agreed\n",
            self.commands, self.played, self.agreed
        );
        if let Some(d) = &self.difference {
            s += &format!(
                "  first difference: command {} (turn {}) monster {:?} {:?}: {}\n",
                d.command, d.turn, d.monster, d.kind, d.text
            );
        }
        if let Some(why) = &self.stopped {
            s += &format!("  stopped: {why}\n");
        }
        s + &format!("  skipped fields: {:?}\n", self.skipped)
    }
}

/// What plays the rest of a command that ended the game: given the world as the end
/// waits, the lines the command said so far, and C's events of the command; the
/// difference it finds.
pub type Ending<'a> =
    dyn Fn(&mut SimulationWorld, &[String], &[TraceEvent]) -> Option<(DiffKind, String)> + 'a;
