//! What a monster has, as C's window lists it (C `display_minventory`).

use nethacked_arena::{ActorId, ItemId};
use nethacked_data::{ItemKindId, WornMask};
use nethacked_i18n::monnam::noit_monnam_cap;
use nethacked_i18n::objnam::WornPhrase;
use nethacked_i18n::Messages;
use nethacked_types::ItemClass;

use crate::events::GameEvent;
use crate::trap::parts::Part;
use crate::weapon::{is_ammo, is_missile, is_weptool};
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// The window of what `mon` has.
    // C: invent.c display_minventory
    pub(crate) fn display_minventory(&mut self, mon: ActorId, events: &mut Vec<GameEvent>) {
        let who = noit_monnam_cap(&self.monster_view(mon), self.locale);
        let title = Messages::possessions(&who, self.locale);
        let mut lines = self.minventory_lines(mon);
        if self.engulfing_u(mon) {
            lines.extend(self.herself_inside(mon));
        }
        events.push(GameEvent::Page { title, lines });
    }

    /// The rows: under the headings of their classes, whatever `sortpack` says, and without
    /// the prices of a shop.
    // C: part of `display_minventory` (invent.c); pickup.c query_objlist
    pub fn minventory_lines(&mut self, mon: ActorId) -> Vec<String> {
        let minvent = self.minvent(mon);
        self.move_ctx.suppress_price += 1;
        let lines = self.lines_by_class(&minvent, |w, id| {
            let name = w.doname_observe(id);
            let phrase = w.monster_phrase(mon, id);
            let quan = w.arena.items[id].quantity;
            let phrase = Messages::worn_phrase(phrase, quan, w.locale);
            format!("{name}{phrase}")
        });
        self.move_ctx.suppress_price -= 1;
        lines
    }

    /// The things `objs`, each in the words of `row`, under the headings of their classes.
    // C: pickup.c query_objlist (INVORDER_SORT)
    pub(crate) fn lines_by_class(
        &mut self,
        objs: &[ItemId],
        row: impl Fn(&mut Self, ItemId) -> String,
    ) -> Vec<String> {
        let mut ids = self.sortloot(objs, self.menu_sort(false));
        self.group_by_class(&mut ids);
        let mut lines = Vec::new();
        let mut class = None;
        for id in ids {
            let now = self.oclass(id);
            if now != class {
                class = now;
                lines.push(Messages::let_to_name(class, false, self.locale));
            }
            lines.push(self.telling_sexes(objs, |w| row(w, id)));
        }
        lines
    }

    /// What `mon` does with `id`, in the words of the hero's own list.
    // C: part of `doname_base` (objnam.c)
    fn monster_phrase(&self, mon: ActorId, id: ItemId) -> WornPhrase {
        let mask = WornMask(self.arena.items[id].obj.owornmask);
        let worn = WornMask::W_ARMOR | WornMask::W_AMUL | WornMask::W_TOOL | WornMask::W_SADDLE;
        if mask.intersects(worn) {
            return WornPhrase::BeingWorn;
        }
        let Some(obj) = self
            .weapon_obj(id)
            .filter(|_| mask.intersects(WornMask::W_WEP))
        else {
            return WornPhrase::None;
        };
        let (class, skill) = (obj.class, obj.skill);
        let plain = match class {
            ItemClass::Weapon => is_ammo(class, skill) || is_missile(class, skill),
            _ => !is_weptool(class, skill),
        };
        match obj.quan != 1 || plain {
            true => WornPhrase::Wielded,
            false => WornPhrase::InHand {
                hands: obj.bimanual,
                left: self.lefty(),
                twoweap: false,
                tethered: obj.otyp == Some(ItemKindId::AKLYS),
                hand: self.body_part(mon, Part::Hand),
            },
        }
    }
}
