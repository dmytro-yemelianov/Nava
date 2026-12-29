//! The questions of the lists and pages: the Oracle's two offers and the menu
//! of the sort order.

use nethacked_arena::ActorId;
use nethacked_core::Reply;
use nethacked_i18n::LoreLine;
use serde::{Deserialize, Serialize};

use super::{PendingQuestion, QuestionKind, QuestionRow, QuestionView};
use crate::events::GameEvent;
use crate::world::SimulationWorld;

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
            default: match self.ask {
                PagesAsk::Consult { major: false, .. } => Some('q'),
                PagesAsk::Consult { major: true, .. } => Some('n'),
                PagesAsk::SortOrder { .. } => None,
            },
            browse: None,
            ticked: None,
        }
    }
}

impl SimulationWorld {
    /// The offer of `oracle`'s minor or `major` consultation, at C's price.
    // C: part of `doconsult` (rumors.c)
    pub fn ask_consultation(&mut self, oracle: ActorId, major: bool) {
        let cost = self.consultation_cost(major);
        let coin = &self.currency(cost);
        self.pending = Some(PendingQuestion::Pages(PagesQuestion {
            ask: PagesAsk::Consult { oracle, major },
            prompt: LoreLine::Offer { major, cost, coin }.text(self.locale),
            rows: Vec::new(),
        }));
    }

    /// The Oracle goes on, or the list in the order chosen.
    // C: insight.c set_vanq_order
    pub(crate) fn answer_pages(&mut self, reply: Reply) -> Vec<GameEvent> {
        let Some(PendingQuestion::Pages(q)) = self.pending.take() else {
            return Vec::new();
        };
        let mut events = Vec::new();
        match (q.ask, reply) {
            (PagesAsk::Consult { oracle, major }, reply) => {
                self.answer_consultation(oracle, major, &reply, &mut events);
            }
            (PagesAsk::SortOrder { modes }, Reply::Picks(picks)) => {
                return self.order_chosen(&modes, Some(picks));
            }
            (PagesAsk::SortOrder { modes }, _) => return self.order_chosen(&modes, None),
        }
        events
    }
}
