//! The slot that the item menu's "adjust" and "split" ask for.

use nethacked_arena::ItemId;
use nethacked_core::ActionAst;
use nethacked_i18n::Messages;

use crate::events::GameEvent;
use crate::invent::{AdjustSlot, InvRow};
use crate::question::{AskForm, QuestionRow, Said, Then};
use crate::world::{say, SimulationWorld};

const ESC: char = '\x1b';
/// How often the slot is asked.
const TRIES: u32 = 5;

impl SimulationWorld {
    /// The slot for `obj`, or for `count` of it; asked for the `tries`th time.
    // C: part of `doorganize_core` (invent.c)
    pub(super) fn ask_slot(&mut self, obj: ItemId, count: Option<u32>, tries: u32) {
        let letters = self.adjust_letters(obj, count.is_some());
        let prompt = Messages::adjust_prompt(count, &letters, self.locale);
        self.ask(
            prompt,
            AskForm::Line,
            Then::AdjustSlot { obj, count, tries },
        );
    }

    // C: part of `doorganize_core` (invent.c)
    pub(crate) fn slot_answered(
        &mut self,
        obj: ItemId,
        (count, tries): (Option<u32>, u32),
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let to = match said {
            Said::Line(line) => line.chars().next().unwrap_or(ESC),
            _ => ESC,
        };
        if matches!(to, '?' | '*') {
            return self.ask_used_letter(obj, count, tries);
        }
        self.slot_chosen(obj, (count, tries), to, events);
    }

    /// The menu of the letters in use.
    // C: invent.c display_used_invlets
    fn ask_used_letter(&mut self, obj: ItemId, count: Option<u32>, tries: u32) {
        let shown = self.display_used_invlets(count.map(|_| self.inv_letter(obj)));
        self.observe_rows(&shown);
        let (mut rows, mut heads) = (Vec::new(), Vec::new());
        for row in shown {
            match row {
                InvRow::Heading(text) => heads.push((rows.len(), text)),
                InvRow::Item { letter, text, .. } => rows.push(QuestionRow {
                    item: ItemId::default(),
                    letter,
                    text,
                }),
            }
        }
        let prompt = Messages::inventory_letters_used(self.locale).to_string();
        let letters = rows.iter().map(|row| row.letter).collect();
        let then = Then::UsedLetter {
            obj,
            count,
            tries,
            letters,
        };
        self.ask(prompt, AskForm::Menu { rows, heads }, then);
    }

    /// The letter picked of `letters`; a menu closed without a pick takes a try.
    // C: part of `doorganize_core` (invent.c)
    pub(crate) fn used_letter_picked(
        &mut self,
        obj: ItemId,
        (count, tries): (Option<u32>, u32),
        letters: &[char],
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let to = match said {
            Said::Picks(picks) if picks.is_empty() => {
                return self.ask_slot(obj, count, tries + 1);
            }
            said => said.picked(letters).first().map_or(ESC, |(to, _)| *to),
        };
        self.slot_chosen(obj, (count, tries), to, events);
    }

    // C: part of `doorganize_core` (invent.c)
    fn slot_chosen(
        &mut self,
        obj: ItemId,
        (count, tries): (Option<u32>, u32),
        mut to: char,
        events: &mut Vec<GameEvent>,
    ) {
        if self.adjust_slot(obj, count.is_some(), to) == AdjustSlot::Again {
            if tries != TRIES {
                say(events, Messages::select_an_inventory_slot(self.locale));
                return self.ask_slot(obj, count, tries + 1);
            }
            to = ESC;
        }
        let from = self.inv_letter(obj);
        match count {
            Some(n) => self.adjust_part(obj, n, to, events),
            None => self.queue_action(ActionAst::Adjust { from, to, count }),
        }
    }
}
