//! What the challenges chosen at the start change in a new hero: the pauper's skills
//! (C `u_init.c`) and the hero made again (C `invent.c` `reroll_menu`).

use nethacked_arena::ItemId;
use nethacked_data::{ItemKindId as K, RoleId, SkillLevel};
use nethacked_i18n::objnam;
use nethacked_i18n::Messages;
use nethacked_types::Skill;

use crate::attributes::{attr_text, Attr};
use crate::events::GameEvent;
use crate::question::{AskForm, PendingQuestion, QuestionRow, Said, Then};
use crate::world::SimulationWorld;

/// The object a pauper of `role` recognizes at least, most often the book of a key spell.
// C: u_init.c pauper_reinit
fn preknown(role: RoleId) -> Option<K> {
    match role {
        RoleId::Healer => Some(K::SPE_HEALING),
        RoleId::Priest | RoleId::Knight | RoleId::Monk => Some(K::SPE_PROTECTION),
        RoleId::Wizard => Some(K::SPE_FORCE_BOLT),
        RoleId::Archaeologist => Some(K::TOUCHSTONE),
        RoleId::Caveman => Some(K::FLINT),
        RoleId::Rogue | RoleId::Tourist => Some(K::SACK),
        // the word "gunyoki" for a player who might not know what it is
        RoleId::Samurai => Some(K::FOOD_RATION),
        RoleId::Barbarian | RoleId::Ranger | RoleId::Valkyrie => None,
    }
}

impl SimulationWorld {
    /// A pauper has lost her first skills; some unspent slots make up for that.
    // C: u_init.c pauper_reinit
    pub(super) fn pauper_reinit(&mut self) {
        if !self.progress.history.roleplay.pauper {
            return;
        }
        let tree = &mut self.hero.skills;
        for skill in Skill::ALL {
            if tree.level(skill) > SkillLevel::Unskilled {
                tree.skills.insert(skill, SkillLevel::Unskilled);
                tree.advance.insert(skill, 0);
            }
        }
        tree.available_slots = 2;
        if let Some(kind) = self.role_id.and_then(preknown) {
            self.knows_object(kind, true);
        }
    }

    /// The new hero's things and attributes, and whether to make her again.
    // C: invent.c reroll_menu
    pub(crate) fn reroll_menu(&mut self) {
        let loc = self.locale;
        let abc = self.options.lootabc;
        let row = |letter, again| QuestionRow {
            item: ItemId::default(),
            letter,
            text: Messages::reroll_row(again, loc).into(),
        };
        let rows = vec![
            row(if abc { 'a' } else { 'p' }, false),
            row(if abc { 'b' } else { 'r' }, true),
        ];
        // she knows what they are, but discovers nothing by this
        let things = self.invent().into_iter().map(|id| {
            let mut view = self.obj_view_unobserved(id);
            view.override_id = true;
            objnam::doname(&view, loc)
        });
        let value = |a| attr_text(a, self.hero_attr(a as usize));
        let attributes = Messages::reroll_attributes(
            [
                Attr::Str,
                Attr::Dex,
                Attr::Con,
                Attr::Int,
                Attr::Wis,
                Attr::Cha,
            ]
            .map(value),
            loc,
        );
        let below = std::iter::once(String::new())
            .chain(things)
            .chain([String::new(), attributes]);
        let heads = below.map(|line| (rows.len(), line)).collect();
        let prompt = Messages::reroll_this_character(loc).to_string();
        self.ask(prompt, AskForm::Menu { rows, heads }, Then::Reroll);
    }

    /// The answer to `reroll_menu`; a menu closed without a pick is asked again as a question.
    // C: allmain.c newgame; invent.c reroll_menu
    pub(crate) fn reroll_answered(&mut self, said: Said, events: &mut Vec<GameEvent>) {
        let again = match &said {
            Said::Picks(picks) if !picks.is_empty() => picks[0].0 == 1,
            Said::Picks(_) | Said::Quit => {
                let prompt = Messages::reroll_this_character(self.locale).to_string();
                return self.ask(prompt, AskForm::YesNo, Then::Reroll);
            }
            _ => said == Said::Yes,
        };
        if again {
            self.progress.history.roleplay.numrerolls += 1;
            self.u_init_inventory_attrs();
            return self.reroll_menu();
        }
        self.newgame_goes_on();
        events.extend(self.welcome(true));
        self.first_look(events);
        events.append(&mut self.move_ctx.told.start); // the pickup of the new game
        self.maybe_do_tutorial(events);
    }

    /// The legend of the Amulet, which the greeting shows first.
    // C: allmain.c newgame
    pub(crate) fn tell_legend(&mut self) {
        let pauper = self.progress.history.roleplay.pauper;
        let msgid = if pauper { "pauper_legacy" } else { "legacy" };
        let mut told = Vec::new();
        self.com_pager(msgid, &mut told);
        for event in told {
            match event {
                GameEvent::Page { lines, .. } => self.move_ctx.legend = lines,
                GameEvent::MsgHistory { text } => self.move_ctx.legend_synopsis = Some(text),
                _ => {}
            }
        }
    }

    /// Whether the new hero may still be made again: the game has not begun.
    pub fn rerolling(&self) -> bool {
        matches!(&self.pending, Some(PendingQuestion::Ask(q)) if q.then == Then::Reroll)
    }
}
