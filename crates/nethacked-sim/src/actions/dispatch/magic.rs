//! Potions, scrolls, spells, wands, wishes, prayer and the tools that act.

use nethacked_core::ActionAst;

use crate::engrave::Stylus;
use crate::events::GameEvent;
use crate::spell::cast::SpellAim;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// The commands of magic and of the gods.
    pub(super) fn dispatch_magic(
        &mut self,
        action: ActionAst,
        menu: bool,
        events: &mut Vec<GameEvent>,
    ) {
        match action {
            ActionAst::Quaff(Some(idx)) => self.dodrink(idx, events),
            ActionAst::Quaff(None) => self.dodrink_here(menu, events),
            ActionAst::Read(idx) => self.doread(idx, events),
            ActionAst::Cast { spell_index, dir } => {
                self.docast(spell_index, SpellAim::Toward(dir), events)
            }
            ActionAst::CastAt { spell_index, at } => {
                self.docast(spell_index, SpellAim::At(at), events)
            }
            ActionAst::CastAsk(spell_index) => self.docast(spell_index, SpellAim::Ask, events),
            ActionAst::ZapWand { dir, .. } => events.extend(self.handle_zap_wand(dir)),
            ActionAst::ZapSelectedWand {
                item_index,
                expected_item,
                dir,
                ..
            } => events.extend(self.handle_zap_selected_wand(item_index, expected_item, Some(dir))),
            ActionAst::ZapNowhere { item_index } => {
                events.extend(self.handle_zap_selected_wand(item_index, None, None))
            }
            ActionAst::CancelZapSelection => events.push(GameEvent::LogMessage {
                text: nethacked_i18n::Messages::never_mind(self.locale).into(),
            }),
            ActionAst::Wish(wish_str) => events.extend(self.handle_wish(wish_str)),
            ActionAst::Pray => self.dopray(events),
            ActionAst::Sacrifice(idx) => events.extend(self.handle_sacrifice(idx)),
            ActionAst::OfferHere => self.offer_here(menu, events),
            ActionAst::TurnUndead => self.doturn(events),
            ActionAst::Rub(idx) => events.extend(self.handle_rub(idx)),
            // C apply.c doapply
            ActionAst::Apply(idx) => self.handle_apply(idx, events),
            ActionAst::Dip { item_index, potion } => self.dodip(item_index, potion, menu, events),
            ActionAst::KnownSpells => self.dovspell(events),
            ActionAst::Jump => {
                let took = self.dojump(events);
                self.command_time(took);
            }
            ActionAst::EngraveWith { item_index, text } => {
                self.engraves_with(Some(item_index), Some(&text), events)
            }
            ActionAst::EngraveAsk(item) => self.engraves_with(item, None, events),
            ActionAst::BreakWand(index) => {
                if let Some(&wand) = self.invent().get(index) {
                    self.do_break_wand(wand, events);
                }
            }
            other => debug_assert!(false, "{other:?} is not a magic command"),
        }
    }

    /// `#engrave` with the thing at `item` of the pack, or with her fingers (`None`); a
    /// question asks for the `text` that is not given.
    fn engraves_with(
        &mut self,
        item: Option<usize>,
        text: Option<&str>,
        events: &mut Vec<GameEvent>,
    ) {
        let stylus = item.and_then(|i| self.invent().get(i).copied());
        if item.is_some() && stylus.is_none() {
            return;
        }
        let took = self.doengrave(stylus.map_or(Stylus::Fingers, Stylus::Thing), text, events);
        self.command_time(took);
    }
}
