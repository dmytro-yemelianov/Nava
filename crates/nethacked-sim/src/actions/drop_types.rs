//! `D` (C `do.c doddrop`): the menu of kinds, the menu of things, and what of them is dropped.

use nethacked_arena::ItemId;
use nethacked_data::RoleId;
use nethacked_i18n::Messages;
use nethacked_types::ItemClass;

use super::drop_several::DropRest;
use crate::events::GameEvent;
use crate::menus::{CategoryFlags, CategoryMenu, Filter, MenuObj, ObjlistFlags, Pick};
use crate::options::{PARANOID_AUTOALL, PARANOID_CONFIRM};
use crate::question::{Said, Then};
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// `D`: asks what kinds of things to drop, then what things.
    // decided: C has the other styles of `menustyle`: the engine has the default menu style alone
    // C: do.c doddrop, menu_drop
    pub(crate) fn doddrop(&mut self, events: &mut Vec<GameEvent>) {
        let pack = self.menu_pack();
        if pack.is_empty() {
            say(events, Messages::nothing_to_drop(self.locale));
            return;
        }
        if self.hero_rooms.ushops[0] != 0 {
            self.sellobj_state(crate::shk::SELL_DELIBERATE);
        }
        self.cleric_knows(&pack);
        let verify_all = self.paranoid_auto_all();
        let flags = CategoryFlags {
            all_types: true,
            justpicked: true,
            venom: true,
            choose_all: true,
            hint: self.options.cmdassist || !self.move_ctx.told.hinted[usize::from(verify_all)],
            verify_all,
            ..CategoryFlags::default()
        };
        let lines = match self.category_menu(&pack, flags) {
            CategoryMenu::Only(kind) => {
                return self.drop_kinds(kind.map(|k| (k, 0)).into_iter().collect(), events);
            }
            CategoryMenu::Lines(lines) => lines,
        };
        // the hint is the line after `A`, where a blank one is without it
        if lines.get(1).is_some_and(|line| !line.text.is_empty()) {
            self.move_ctx.told.hinted[usize::from(verify_all)] = true;
        }
        let title = Messages::drop_what(true, self.locale);
        let then = |picks| Then::DropClasses { picks };
        self.ask_menu(title, lines, then, |_| ItemId::default());
    }

    /// `paranoid_confirmation:Autoall`.
    // C: flag.h ParanoidAutoAll
    pub(crate) fn paranoid_auto_all(&self) -> bool {
        self.options.paranoid_confirmation & PARANOID_AUTOALL != 0
    }

    /// A Cleric knows the curse of all that a menu counts.
    // C: invent.c count_buc
    fn cleric_knows(&mut self, objs: &[MenuObj]) {
        if !self.role_is(RoleId::Priest) {
            return;
        }
        for id in objs.iter().filter_map(|obj| obj.item()) {
            if self.arena.items[id].class != ItemClass::Coin {
                self.set_bknown(id, true);
            }
        }
    }

    /// The kinds picked, each row one of `kinds`. `A` is asked about once more with
    /// `paranoid_confirmation:Autoall`, and is nothing by itself without it.
    // C: pickup.c query_category (its end)
    pub(crate) fn drop_kinds_picked(
        &mut self,
        kinds: &[Pick],
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let mut picks = said.picked(kinds);
        if picks.first().is_some_and(|(kind, _)| *kind == Pick::Auto) {
            if self.paranoid_auto_all() {
                let confirm = self.options.paranoid_confirmation & PARANOID_CONFIRM != 0;
                let query = Messages::really_auto_select_all(self.locale);
                return self.paranoid_ynq(confirm, query, true, Then::DropAuto { picks });
            }
            if picks.len() == 1 {
                say(events, Messages::no_relevant_items(self.locale));
                picks.clear();
            }
        }
        self.drop_kinds(picks, events);
    }

    /// The answer to "Really autoselect All?": no takes `A` away, and leaves all kinds to pick
    /// from if it was alone.
    // C: pickup.c query_category (its end)
    pub(crate) fn drop_auto_answered(
        &mut self,
        mut picks: Vec<(Pick, u32)>,
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        match said {
            Said::Yes => {}
            Said::No if picks.len() > 1 => drop(picks.remove(0)),
            Said::No => picks = vec![(Pick::All, 0)],
            _ => picks.clear(),
        }
        self.drop_kinds(picks, events);
    }

    /// Drops the things of the picked kinds with `A`, or the one stack just picked up with
    /// `P`; else asks which of them. No kinds: `D` is over.
    // C: do.c menu_drop
    fn drop_kinds(&mut self, picks: Vec<(Pick, u32)>, events: &mut Vec<GameEvent>) {
        if picks.is_empty() {
            return self.drop_several(DropRest::default(), events);
        }
        let kinds: Vec<Pick> = picks.iter().map(|(kind, _)| *kind).collect();
        let pack = self.menu_pack();
        let filter = Filter::of(&kinds);
        let all = kinds.contains(&Pick::All) || kinds == [Pick::Auto];
        let mut allowed = pack.clone();
        allowed.retain(|obj| all || filter.allows(self, *obj));
        let took = false;
        if kinds.contains(&Pick::Auto) {
            let rest = allowed.into_iter().map(|obj| (obj, 0)).collect();
            return self.drop_several(DropRest { rest, took }, events);
        }
        if let Some(&(_, count)) = picks.iter().find(|(kind, _)| *kind == Pick::JustPicked) {
            let mut just = pack;
            just.retain(|obj| obj.justpicked(self));
            if let [one] = just[..] {
                let rest = vec![(one, count)];
                return self.drop_several(DropRest { rest, took }, events);
            }
        }
        if allowed.is_empty() {
            return self.drop_several(DropRest::default(), events);
        }
        let flags = ObjlistFlags {
            use_invlet: true,
            venom: true,
            ..ObjlistFlags::default()
        };
        let lines = self.objlist_lines(&allowed, flags);
        let title = Messages::drop_what(false, self.locale);
        let then = |items| Then::DropThings { items };
        self.ask_menu(title, lines, then, |obj| obj.item().unwrap_or_default());
    }
}
