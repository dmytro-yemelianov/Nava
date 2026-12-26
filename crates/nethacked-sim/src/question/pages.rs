//! The questions of the lists and pages: the Oracle's two offers and the menu
//! of the sort order.

use nethacked_arena::ActorId;
use nethacked_core::Reply;
use serde::{Deserialize, Serialize};

use super::{PendingQuestion, QuestionKind, QuestionRow, QuestionView};
use crate::events::GameEvent;
use crate::world::SimulationWorld;

/// C `doconsult`'s `minor_cost`, and the base and step of its `major_cost`.
const MINOR_COST: i64 = 50;
const MAJOR_BASE: i64 = 500;
const MAJOR_PER_LEVEL: i64 = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PagesAsk {
    /// `doconsult`'s offer of the minor or the major consultation.
    Consult { oracle: ActorId, major: bool },
    /// `set_vanq_order`'s menu; the mode of each row.
    SortOrder { modes: Vec<u8> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagesQuestion {
    pub ask: PagesAsk,
    pub prompt: String,
    pub rows: Vec<QuestionRow>,
}

impl PagesQuestion {
    pub(super) fn view(&self) -> QuestionView {
        QuestionView {
            text: self.prompt.clone(),
            kind: match self.ask {
                PagesAsk::Consult { major: false, .. } => QuestionKind::YesNoQuit,
                PagesAsk::Consult { major: true, .. } => QuestionKind::YesNo,
                PagesAsk::SortOrder { .. } => QuestionKind::Menu,
            },
            rows: self.rows.clone(),
            heads: Vec::new(),
            browse: None,
        }
    }
}

impl SimulationWorld {
    /// The offer of `oracle`'s minor or `major` consultation, at C's price.
    // C: rumors.c doconsult
    pub fn ask_consultation(&mut self, oracle: ActorId, major: bool) {
        let level = self.arena.actors.get(self.player_id).map_or(1, |p| p.level);
        let cost = if major {
            MAJOR_BASE + MAJOR_PER_LEVEL * i64::from(level)
        } else {
            MINOR_COST
        };
        let coin = self.currency(cost);
        let asked = if major {
            "\"Then dost thou desire a major one?\""
        } else {
            "\"Wilt thou settle for a minor consultation?\""
        };
        self.pending = Some(PendingQuestion::Pages(PagesQuestion {
            ask: PagesAsk::Consult { oracle, major },
            prompt: format!("{asked} ({cost} {coin})"),
            rows: Vec::new(),
        }));
    }

    /// The sort order is kept; the rest of a consultation is not ported.
    // not modelled: doconsult after its offers (M8)
    // C: insight.c set_vanq_order, rumors.c doconsult
    pub(crate) fn answer_pages(&mut self, reply: Reply) -> Vec<GameEvent> {
        let Some(PendingQuestion::Pages(q)) = self.pending.take() else {
            return Vec::new();
        };
        match (q.ask, reply) {
            (PagesAsk::Consult { .. }, _) => self.entered_stub("doconsult"),
            (PagesAsk::SortOrder { modes }, Reply::Picks(picks)) => {
                let current = self.options.vanq_sortmode;
                let mut picked = picks.iter().filter_map(|(row, _)| modes.get(*row));
                let first = picked.next().copied();
                // the preselected entry is skipped for a second pick
                let choice = match first {
                    Some(mode) if mode == current => picked.next().copied().or(first),
                    _ => first,
                };
                if let Some(mode) = choice {
                    self.options.vanq_sortmode = mode;
                }
            }
            (PagesAsk::SortOrder { .. }, _) => {}
        }
        Vec::new()
    }
}
