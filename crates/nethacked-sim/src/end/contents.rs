//! What her containers hold, for the disclosure, the dump and #loot's look inside.

use nethacked_arena::ItemId;
use nethacked_data::ItemKindId as K;
use nethacked_i18n::{capitalize_first, Messages};

use crate::events::GameEvent;
use crate::identify::is_container;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// C `container_contents(gi.invent, TRUE, TRUE, FALSE)`: a page for each container of her
    /// pack, each followed by those inside it, all identified; `dumping` for the dump's shape.
    // C: end.c container_contents
    pub fn pack_contents(&mut self, dumping: bool) -> Vec<(ItemId, Vec<String>)> {
        let mut pages = Vec::new();
        self.contents_known(&self.invent(), dumping, &mut pages);
        pages
    }

    /// The draws of the page of her pack, or of the container `bx`, as it is shown.
    // C: objnam.c doname, for display_inventory and container_contents
    pub fn tins_shown(&mut self, bx: Option<ItemId>) {
        let listed = match bx {
            None => self.invent(),
            Some(bx) => self.arena.items_in_container(bx),
        };
        for obj in listed {
            self.look_at_tin(obj);
        }
    }

    // C: end.c container_contents, identified and all_containers
    fn contents_known(
        &mut self,
        list: &[ItemId],
        dumping: bool,
        pages: &mut Vec<(ItemId, Vec<String>)>,
    ) {
        for &bx in list {
            if !self.holds_or_is_statue(bx) {
                continue;
            }
            let obj = &mut self.arena.items[bx].obj;
            (obj.cknown, obj.lknown) = (true, true);
            let inside = self.arena.items_in_container(bx);
            if self.otyp(bx) == Some(K::BAG_OF_TRICKS) || inside.is_empty() {
                continue; // wrong type of container
            }
            let mut page = vec![self.contents_heading(bx)];
            if !dumping {
                page.push(String::new());
            }
            if self.is_schroedingers_box(bx) {
                // a live cat: its corpse is not there
                let cat = Messages::schroedingers_cat(true, self.locale);
                page.push(format!("  {cat}"));
            } else {
                for item in self.sortloot(&inside, self.menu_sort(false)) {
                    self.disclose(item);
                    if self.holds_or_is_statue(item) {
                        let obj = &mut self.arena.items[item].obj;
                        (obj.cknown, obj.lknown) = (true, true);
                    }
                    page.push(format!("  {}", self.doname_with_price(item)));
                }
            }
            if dumping {
                page.push(String::new());
            }
            pages.push((bx, page));
            self.contents_known(&inside, dumping, pages);
        }
    }

    /// C `container_contents(obj, FALSE, FALSE, TRUE)`, its window as lines.
    // The cat of a SchroedingersBox is out, or dead, before she looks.
    // C: end.c container_contents
    pub(crate) fn container_contents(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) {
        self.arena.items[obj].obj.cknown = true; // we're looking at the contents now
        let inside = self.arena.items_in_container(obj);
        if inside.is_empty() {
            let who = capitalize_first(&self.thesimpleoname(obj));
            return say(events, &Messages::container_empty(&who, false, self.locale));
        }
        let heading = self.contents_heading(obj);
        say(events, &heading);
        for item in self.sortloot(&inside, self.menu_sort(false)) {
            let name = self.doname_observe(item);
            self.look_at_tin(item);
            let name = match self.is_unpaid(item) {
                true => name,
                false => {
                    self.record_shown_price(item, true);
                    self.doname_with_price(item)
                }
            };
            say(events, &format!("  {name}"));
        }
    }

    /// "Contents of the bag:".
    fn contents_heading(&mut self, bx: ItemId) -> String {
        let name = self.xname_observe(bx);
        Messages::container_holds(&name, self.locale)
    }

    fn holds_or_is_statue(&self, obj: ItemId) -> bool {
        self.otyp(obj)
            .is_some_and(|k| is_container(k) || k == K::STATUE)
    }
}
