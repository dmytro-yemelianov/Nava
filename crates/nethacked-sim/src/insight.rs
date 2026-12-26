//! The lists and pages the hero asks for (C insight.c): the writer of
//! enlightenment lines, the sort order's menu and the commands.

mod enlightenment;

pub use enlightenment::Enlightenment;

use nethacked_core::ActionAst;
use nethacked_data::achievements::VANQ_ORDERS;

use crate::events::GameEvent;
use crate::question::{PagesAsk, PagesQuestion, PendingQuestion, QuestionRow};
use crate::world::SimulationWorld;

/// C `enum vanq_order_modes` (hack.h) that the menu does not offer: the two
/// of its uppercase letters, and the two counts, which a menu for genocided
/// types leaves out.
const VANQ_ALPHA_SEP: u8 = 2;
const VANQ_ALPHA_MIX: u8 = 3;
const VANQ_MCLS_HTOL: u8 = 4;
const VANQ_COUNT_H_L: u8 = 6;

impl SimulationWorld {
    /// `#attributes`, `#conduct`, `#vanquished`, `#chronicle`: none takes
    /// time.
    // C: insight.c doattributes, doconduct, dovanquished, do_gamelog
    pub(crate) fn dispatch_pages(
        &mut self,
        action: ActionAst,
        menu: bool,
        events: &mut [GameEvent],
    ) {
        match action {
            ActionAst::Attributes => self.doattributes(events),
            ActionAst::Conduct => self.doconduct(events),
            ActionAst::Vanquished => self.dovanquished(menu, events),
            ActionAst::Chronicle => self.do_gamelog(events),
            other => debug_assert!(false, "{other:?} is not a page"),
        }
    }

    // not modelled: doattributes, the page of enlightenment (M8)
    fn doattributes(&mut self, _events: &mut [GameEvent]) {
        self.entered_stub("doattributes");
    }

    // not modelled: doconduct, the page of conducts (M8)
    fn doconduct(&mut self, _events: &mut [GameEvent]) {
        self.entered_stub("doconduct");
    }

    // not modelled: dovanquished, list_vanquished (M8)
    fn dovanquished(&mut self, _menu: bool, _events: &mut [GameEvent]) {
        self.entered_stub("dovanquished");
    }

    /// Her achievement `achidx`, negative for a rank title of a female hero.
    // not modelled: record_achievement, the list and its line in the chronicle (M8)
    pub fn record_achievement(&mut self, _achidx: i8) {
        self.entered_stub("record_achievement");
    }

    // not modelled: do_gamelog, the chronicle's page (M8)
    fn do_gamelog(&mut self, _events: &mut [GameEvent]) {
        self.entered_stub("do_gamelog");
    }

    /// The menu of the orders of vanquished and genocided types; the answer
    /// is `flags.vanq_sortmode`.
    // not modelled: the mark on the current order's row (M8)
    // C: insight.c set_vanq_order
    pub fn set_vanq_order(&mut self, for_vanq: bool) {
        let mut rows = Vec::new();
        let mut modes = Vec::new();
        for (mode, (letter, _, long)) in (0u8..).zip(VANQ_ORDERS) {
            let skipped = mode == VANQ_ALPHA_MIX
                || mode == VANQ_MCLS_HTOL
                || (!for_vanq && mode >= VANQ_COUNT_H_L);
            if skipped {
                continue;
            }
            let desc = if !for_vanq && mode == VANQ_ALPHA_SEP {
                "alphabetically"
            } else {
                long
            };
            modes.push(mode);
            rows.push(QuestionRow {
                item: Default::default(),
                letter: *letter,
                text: desc.to_string(),
            });
        }
        let prompt = if for_vanq {
            "Sort order for vanquished monster counts (also genocided types)"
        } else {
            "Sort order for genocided monster types (also vanquished counts)"
        };
        self.pending = Some(PendingQuestion::Pages(PagesQuestion {
            ask: PagesAsk::SortOrder { modes },
            prompt: prompt.to_string(),
            rows,
        }));
    }
}
