//! Moving, fighting, the doors, the stairs, and the turns that pass.

use nethacked_core::vertical::Vertical;
use nethacked_core::{ActionAst, Direction};

use crate::events::GameEvent;
use crate::world::SimulationWorld;
use nethacked_core::energy::NORMAL_SPEED;

impl SimulationWorld {
    /// The commands of moving about.
    // C: cmd.c rhack
    pub(super) fn dispatch_travel(
        &mut self,
        action: ActionAst,
        menu_requested: bool,
        events: &mut Vec<GameEvent>,
    ) {
        match action {
            ActionAst::OpenDoor(at) => self.dispatch_way(Vertical::Open, self.way_to(at), events),
            ActionAst::CloseDoor(at) => self.dispatch_way(Vertical::Close, self.way_to(at), events),
            ActionAst::Kick(at) => self.dispatch_way(Vertical::Kick, self.way_to(at), events),
            ActionAst::Untrap(at) => self.dispatch_way(Vertical::Untrap, self.way_to(at), events),
            ActionAst::Vertical(command, way) => self.dispatch_way(command, Some(way), events),
            ActionAst::MeleeAttack(coord) => events.extend(self.handle_melee_attack(coord)),
            ActionAst::Descend => events.extend(self.handle_descend()),
            ActionAst::Ascend => self.doup(events),
            ActionAst::Ride(dir) => self.doride(dir, events),
            ActionAst::Monster => self.domonability(events),
            ActionAst::Search => events.extend(self.handle_search()),
            ActionAst::Sit => {
                let took = self.dosit(events);
                self.command_time(took);
            }
            ActionAst::Force => {
                let took = self.doforce(events);
                self.command_time(took);
            }
            // the answers spend the time
            ActionAst::Loot => self.doloot(menu_requested, events),
            ActionAst::Tip => self.dotip(menu_requested, events),
            ActionAst::Teleport => {
                let took = self.dotelecmd(events);
                self.command_time(took);
            }
            ActionAst::Wait => {
                self.scheduler.hero_act(NORMAL_SPEED);
            }
            other => debug_assert!(false, "{other:?} is not a travel command"),
        }
    }

    /// C `ECMD_TIME`: the turn of a command that says it took one.
    pub(crate) fn command_time(&mut self, took: bool) {
        if took {
            self.scheduler.hero_act(NORMAL_SPEED);
        }
    }

    /// A command that asks its direction and has it.
    // C: lock.c doopen, doclose; dokick.c dokick; trap.c dountrap
    fn dispatch_way(
        &mut self,
        command: Vertical,
        way: Option<Direction>,
        events: &mut Vec<GameEvent>,
    ) {
        let took = match command {
            Vertical::Open => return events.extend(self.handle_open_door(way)),
            Vertical::Close => return events.extend(self.handle_close_door(way)),
            Vertical::Kick => self.dokick(way, events),
            Vertical::Untrap => self.dountrap(way, events),
        };
        self.command_time(took);
    }
}
