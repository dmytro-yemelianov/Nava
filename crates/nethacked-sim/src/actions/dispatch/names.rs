//! Names, the letters of the pack, writing, and the answer to a question.

use nethacked_arena::DLevel;
use nethacked_core::ActionAst;

use crate::engrave::Stylus;
use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// The commands of naming and writing, and the answer.
    pub(super) fn dispatch_names(&mut self, action: ActionAst, events: &mut Vec<GameEvent>) {
        match action {
            ActionAst::CallType { item, name } => self.call_type(item, &name, events),
            ActionAst::NameItem { item, name } => self.name_item(item, &name, events),
            ActionAst::NameMonster { at, name } => self.do_mgivenname(at, &name, events),
            ActionAst::AnnotateLevel { dnum, dlevel } => {
                self.query_annotation(Some(DLevel { dnum, dlevel }));
            }
            ActionAst::SortDiscoveries(order) => self.set_discosort(order),
            ActionAst::CallFloor { name, at } => self.namefloorobj(at, &name, events),
            ActionAst::RenameDiscovery { number, name } => {
                self.rename_disco_number(usize::from(number), &name, events);
            }
            ActionAst::Adjust { from, to, count } => {
                events.extend(self.doorganize(from, to, count))
            }
            // with her fingers; what they write in is C's to say
            ActionAst::Engrave { text, .. } => {
                let took = self.doengrave(Stylus::Fingers, Some(&text), events);
                self.command_time(took);
            }
            ActionAst::Answer(reply) => events.extend(self.handle_answer(reply)),
            ActionAst::Overview => {
                let took = self.dooverview(events);
                self.command_time(took);
            }
            ActionAst::Annotate => {
                let took = self.donamelevel(events);
                self.command_time(took);
            }
            other => debug_assert!(false, "{other:?} is not a naming command"),
        }
    }
}
