//! What a row of the menu of a square does (cmd.c `act_on_act`): it queues the command
//! with the keys that C gives it.

use nethacked_arena::ItemId;
use nethacked_core::ActionAst;
use nethacked_data::ItemKindId as K;
use nethacked_i18n::Messages;
use nethacked_types::{Coord, Direction};

use super::MenuCmd;
use crate::cmdq::{Canned, Cq, Queued};
use crate::events::GameEvent;
use crate::invent::{InvRow, InvView};
use crate::question::{AskForm, Said, Then};
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// Queues the command of `act` toward `at`.
    // C: cmd.c act_on_act
    pub(super) fn act_on_act(&mut self, act: MenuCmd, at: Coord, events: &mut Vec<GameEvent>) {
        use {ActionAst as A, MenuCmd as M, Queued as Q};
        let u = self.hero_coord();
        let (dx, dy) = (at.x as i8 - u.x as i8, at.y as i8 - u.y as i8);
        let dir = Q::Dir { dx, dy, dz: 0 };
        let way = Direction::all_compass()
            .into_iter()
            .find(|d| d.delta() == (isize::from(dx), isize::from(dy)))
            .unwrap_or(Direction::None);
        let yes = Q::Key('y');
        let queued = match act {
            M::Travel => {
                let to = (at.x as i16, at.y as i16);
                self.move_ctx.travelcc = to;
                (self.hero_rooms.tx, self.hero_rooms.ty) = to;
                vec![Q::Action(A::Retravel)]
            }
            M::Throw => vec![Q::Command(Canned::Throw), Q::UserInput, dir],
            M::OpenDoor => vec![Q::Action(A::OpenDoor(at))],
            M::LockDoor => {
                let tools = [K::SKELETON_KEY, K::LOCK_PICK, K::CREDIT_CARD];
                let tool = tools.into_iter().find_map(|kind| self.carrying(kind));
                self.applied_to(tool, [dir, yes])
            }
            M::ApplySaddle => self.applied_to(self.carrying(K::SADDLE), [dir]),
            M::Untrap => vec![Q::Action(A::Untrap(at))],
            M::KickDoor => vec![Q::Action(A::Kick(at))],
            M::CloseDoor => vec![Q::Action(A::CloseDoor(at))],
            M::Search => vec![Q::Action(A::Search)],
            M::LookTrap => vec![Q::Action(A::ShowTrap(way))],
            M::MoveDir | M::Attack => vec![Q::Action(A::Move(way))],
            M::Ride => vec![Q::Action(A::Ride(Some(way)))],
            // the m prefix: #loot passes over the containers of the floor
            M::RemoveSaddle => vec![Q::Action(A::Request(Box::new(A::Loot))), dir, yes],
            M::Talk => vec![Q::Action(A::Chat(way))],
            M::Quaff => vec![Q::Action(A::Quaff(None)), yes],
            M::Dip => vec![Q::Command(Canned::Dip), Q::UserInput, yes],
            M::Sit => vec![Q::Action(A::Sit)],
            M::Up => vec![Q::Action(A::Ascend)],
            M::Down => vec![Q::Action(A::Descend)],
            M::Dismount => vec![Q::Action(A::Ride(None))],
            M::PickUp => vec![Q::Action(A::PickUp)],
            M::Loot => vec![Q::Action(A::Loot)],
            M::Tip => vec![Q::Action(A::Tip), yes],
            M::Eat => vec![Q::Action(A::EatHere), yes],
            M::Drop => vec![Q::Action(A::DropTypes)],
            M::Pray => vec![Q::Action(A::Pray)],
            M::Engrave => vec![Q::Action(A::EngraveAsk(None))],
            M::Attributes => vec![Q::Action(A::Attributes)],
            M::Jump => vec![Q::Action(A::Jump)],
            M::Rest => vec![Q::Action(A::Wait)],
            // dosacrifice's floorfood asks for the corpse here first
            M::Offer => vec![Q::Action(A::OfferHere)],
            M::Name | M::Inventory | M::LookHere | M::CastSpell | M::PreviousMessages => {
                return self.show_or_ask(act, at, events);
            }
        };
        let later = queued.into_iter();
        later.for_each(|entry| self.cmdq_add(Cq::Canned, entry));
    }

    /// `#apply` of `tool` with `answers`; nothing without it.
    fn applied_to<const N: usize>(
        &self,
        tool: Option<ItemId>,
        answers: [Queued; N],
    ) -> Vec<Queued> {
        let Some(tool) = tool else {
            return Vec::new();
        };
        let letter = Queued::Key(self.inv_letter(tool));
        let apply = [Queued::Command(Canned::Apply), letter];
        apply.into_iter().chain(answers).collect()
    }

    /// The rows whose command has no action of the engine's: they only show or ask.
    // C: part of cmd.c act_on_act
    fn show_or_ask(&mut self, act: MenuCmd, at: Coord, events: &mut Vec<GameEvent>) {
        match act {
            MenuCmd::Name => self.ask_monster_name(at, events),
            MenuCmd::PreviousMessages => events.push(GameEvent::PrevMessages),
            MenuCmd::Inventory => {
                let lines = match self.display_inventory(None) {
                    InvView::Empty(line) | InvView::Line(line) => return say(events, &line),
                    InvView::Menu(rows) => rows.into_iter().map(inventory_line).collect(),
                };
                events.push(GameEvent::Page {
                    title: String::new(),
                    lines,
                });
            }
            MenuCmd::LookHere => {
                let (at, lines) = self.dolook(events);
                if !lines.is_empty() {
                    let title = String::new();
                    events.insert(at, GameEvent::Page { title, lines });
                }
            }
            _ => self.ask_spell_to_cast(events),
        }
    }

    /// What to call the monster at `at`; or why she cannot name it.
    // C: do_name.c do_mgivenname
    pub(crate) fn ask_monster_name(&mut self, at: Coord, events: &mut Vec<GameEvent>) {
        match self.mgivenname_prompt(at) {
            Some(prompt) => self.ask(prompt, AskForm::Line, Then::NameMonster { at }),
            None => self.do_mgivenname(at, "", events), // it says why not
        }
    }

    /// The name typed for the monster at `at`.
    // C: do_name.c do_mgivenname
    pub(crate) fn monster_named(&mut self, at: Coord, said: Said, events: &mut Vec<GameEvent>) {
        if let Said::Line(line) = said {
            self.do_mgivenname(at, &line, events);
        }
    }

    /// Which spell?
    // C: spell.c docast, getspell
    fn ask_spell_to_cast(&mut self, events: &mut Vec<GameEvent>) {
        if let Some(why) = self.casting_refused() {
            return say(events, Messages::caster_line(why, self.locale));
        }
        let form = AskForm::Menu {
            rows: self.spell_rows(),
            heads: vec![(0, Messages::spell_menu_heading(self.locale))],
        };
        let prompt = Messages::choose_spell(self.locale).to_string();
        self.ask(prompt, form, Then::SpellToCast);
    }

    /// The spell picked: the cast runs from the queue.
    // C: spell.c docast
    pub(crate) fn spell_to_cast_picked(&mut self, said: Said) {
        let Said::Picks(rows) = said else {
            return;
        };
        if let Some(&(row, _)) = rows.first() {
            let cast = ActionAst::CastAsk(row);
            self.cmdq_add(Cq::Canned, Queued::Action(cast));
        }
    }
}

/// A row of the pack on a page.
// C: invent.c display_pickinv
fn inventory_line(row: InvRow) -> String {
    match row {
        InvRow::Heading(heading) => heading,
        InvRow::Item { letter, text, .. } => format!("{letter} - {text}"),
    }
}
