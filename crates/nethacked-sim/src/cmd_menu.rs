//! The menus of the hero's square and of another one (cmd.c `here_cmd_menu`,
//! `there_cmd_menu`): what can be done there, each row under C's condition. What a row
//! does is in `act`.

mod act;

use nethacked_arena::ItemId;
use nethacked_core::Reply;
use nethacked_data::ItemKindId as K;
use nethacked_data::WornMask;
use nethacked_i18n::monnam::{x_monnam, Article, SUPPRESS_SADDLE};
use nethacked_i18n::words::Words;
use nethacked_i18n::Messages;
use nethacked_types::{Coord, DoorState, ItemClass, Tile, TrapType};
use serde::{Deserialize, Serialize};

use crate::cmdq::Cq;
use crate::events::GameEvent;
use crate::identify::is_container;
use crate::monmove::isok;
use crate::monmove::lined::Boulders;
use crate::pager::ObjGlyph;
use crate::props::effects::dist2;
use crate::question::{
    AskForm, PendingQuestion, PositionPurpose, PositionQuestion, QuestionRow, Said, Then,
};
use crate::travel::TEST_MOVE;
use crate::world::{say, SimulationWorld};

/// C `enum menucmd`: what a row of the menu does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MenuCmd {
    OpenDoor,
    LockDoor,
    Untrap,
    KickDoor,
    CloseDoor,
    Search,
    LookTrap,
    MoveDir,
    Ride,
    RemoveSaddle,
    ApplySaddle,
    Talk,
    Name,
    Quaff,
    Dip,
    Sit,
    Up,
    Down,
    Dismount,
    PickUp,
    Loot,
    Tip,
    Eat,
    Drop,
    Rest,
    LookHere,
    Attack,
    Offer,
    Inventory,
    CastSpell,
    Throw,
    Travel,
    Pray,
    Engrave,
    Attributes,
    PreviousMessages,
    Jump,
}

/// The rows of a menu, C's text with its `%s` and the name that goes in, and C's `act`: what
/// is done at once when its row is the only one.
#[derive(Default)]
struct Rows(
    Vec<(MenuCmd, &'static str, Option<String>)>,
    Option<MenuCmd>,
);

impl Rows {
    fn add(&mut self, cmd: MenuCmd, text: &'static str) {
        self.0.push((cmd, text, None));
    }

    fn of(&mut self, cmd: MenuCmd, text: &'static str, name: String) {
        self.0.push((cmd, text, Some(name)));
    }
}

impl SimulationWorld {
    /// `#herecmdmenu`.
    // C: cmd.c doherecmdmenu, here_cmd_menu
    pub(crate) fn doherecmdmenu(&mut self, events: &mut Vec<GameEvent>) {
        self.there_cmd_menu(self.hero_coord(), events);
    }

    /// `#therecmdmenu`: which square? [`Self::there_way_told`] goes on.
    // C: cmd.c dotherecmdmenu, getdir
    pub(crate) fn dotherecmdmenu(&mut self) {
        let prompt = Messages::in_what_direction(self.locale).to_string();
        self.ask(prompt, AskForm::Line, Then::ThereWay);
    }

    /// The way to the square; `_` asks for a far one with the cursor.
    // C: cmd.c getdir, dotherecmdmenu
    pub(crate) fn there_way_told(&mut self, said: Said, events: &mut Vec<GameEvent>) {
        let Said::Line(key) = said else {
            return self.cmdq_clear(Cq::Repeat);
        };
        if key.trim() != "_" {
            return self.there_clicked(Reply::Text(key), events);
        }
        let prompt = Messages::click_where(self.locale).to_string();
        say(events, &prompt);
        self.pending = Some(PendingQuestion::Position(PositionQuestion {
            prompt,
            purpose: PositionPurpose::Click,
            from: self.hero_coord(),
            spent: 0,
            after_drown: None,
        }));
    }

    /// The menu of the square named by `reply`, a direction or a click.
    // C: part of cmd.c dotherecmdmenu
    pub(crate) fn there_clicked(&mut self, reply: Reply, events: &mut Vec<GameEvent>) {
        let u = self.hero_coord();
        let way = self.getdir_click(reply, events);
        let at = way.and_then(|(dx, dy, ..)| isok(u.x as i32 + dx, u.y as i32 + dy));
        match at {
            Some(at) => self.there_cmd_menu(at, events),
            None => self.cmdq_clear(Cq::Repeat), // ECMD_CANCEL
        }
    }

    /// The menu of `at`. An attack or a step that is all there is to do happens at once, and
    /// with nothing to do she walks there.
    // decided: C's "Look at map symbol" is for a mouse without `clicklook`, which C binds to
    // the right button (cmd.c mousebtn_has_lookat); the port has no other binding
    // C: cmd.c there_cmd_menu
    fn there_cmd_menu(&mut self, at: Coord, events: &mut Vec<GameEvent>) {
        let u = self.hero_coord();
        let mut rows = Rows::default();
        if at == u {
            self.rows_self(at, &mut rows);
        } else if u.is_adjacent(at) {
            self.rows_next2u(at, &mut rows, events);
        } else {
            self.rows_far(at, &mut rows);
        }
        match (rows.0.len(), rows.1) {
            (0, _) => self.go_there(at, events),
            (1, Some(act)) => self.act_on_act(act, at, events),
            _ => self.ask_there(at, rows),
        }
    }

    /// Asks which of `rows`.
    // C: part of cmd.c there_cmd_menu
    fn ask_there(&mut self, at: Coord, rows: Rows) {
        let words = Words::SquareMenu;
        let picks = rows.0.iter().map(|row| row.0).collect();
        let row = |((_, text, name), letter): ((_, &str, Option<String>), char)| QuestionRow {
            item: ItemId::default(),
            letter,
            text: words.fill(text, &[name.as_deref().unwrap_or("")], self.locale),
        };
        let rows = rows.0.into_iter().zip(('a'..='z').chain('A'..='Z'));
        let form = AskForm::Menu {
            rows: rows.map(row).collect(),
            heads: Vec::new(),
        };
        let prompt = words.say("What do you want to do?", self.locale);
        let then = Then::SquareMenu { at, picks };
        self.ask(prompt.to_string(), form, then);
    }

    /// What she can do where she stands.
    // C: cmd.c there_cmd_menu_self
    fn rows_self(&mut self, at: Coord, rows: &mut Rows) {
        let tile = self.level.get_tile(at);
        let fountain = matches!(tile, Tile::Fountain { .. });
        let reaches = self.can_reach_floor(false);
        if fountain && reaches {
            rows.add(MenuCmd::Quaff, "Drink from the fountain");
            rows.add(MenuCmd::Dip, "Dip something into the fountain");
        }
        if matches!(tile, Tile::Sink { .. }) && reaches {
            rows.add(MenuCmd::Quaff, "Drink from the sink");
        }
        if matches!(tile, Tile::Throne { .. }) {
            rows.add(MenuCmd::Sit, "Sit on the throne");
        }
        if matches!(tile, Tile::Altar { .. }) {
            rows.add(MenuCmd::Offer, "Sacrifice something on the altar");
        }
        match self.stairway_at(at).map(|s| (s.up, s.isladder)) {
            Some((true, true)) => rows.add(MenuCmd::Up, "Go up the ladder"),
            Some((true, false)) => rows.add(MenuCmd::Up, "Go up the stairs"),
            Some((false, true)) => rows.add(MenuCmd::Down, "Go down the ladder"),
            Some((false, false)) => rows.add(MenuCmd::Down, "Go down the stairs"),
            None => {}
        }
        if let Some(steed) = self.usteed() {
            rows.of(MenuCmd::Dismount, "Dismount %s", self.unsaddled_name(steed));
        }
        self.rows_floor(at, rows);
        if !self.invent().is_empty() || self.player_gold > 0 {
            rows.add(MenuCmd::Inventory, "Inventory");
            rows.add(MenuCmd::Drop, "Drop items");
        }
        rows.add(MenuCmd::Rest, "Rest one turn");
        rows.add(MenuCmd::Search, "Search around you");
        rows.add(MenuCmd::LookHere, "Look at what is here");
        rows.add(MenuCmd::Pray, "Pray here");
        rows.add(MenuCmd::Engrave, "Engrave here");
        rows.add(MenuCmd::Attributes, "View attributes");
        rows.add(MenuCmd::PreviousMessages, "Access memories");
        if self.num_spells() > 0 {
            rows.add(MenuCmd::CastSpell, "Cast a spell");
        }
        if self.disarmable(at) == Some(true) {
            rows.add(MenuCmd::Untrap, "Attempt to disarm trap");
        }
        if self.jumping() {
            rows.add(MenuCmd::Jump, "Jump");
        }
    }

    /// The rows of the top object of the floor under her.
    // C: part of cmd.c there_cmd_menu_self
    fn rows_floor(&mut self, at: Coord, rows: &mut Rows) {
        let pile = self.arena.items_at_floor(at);
        let Some(&otmp) = pile.first() else {
            return;
        };
        let one = pile.len() == 1;
        let container = self.otyp(otmp).is_some_and(is_container);
        let food = self.arena.items[otmp].class == ItemClass::Food;
        // C: objnam.c xname_flags, which sees what it names
        if (one || container || food) && !self.blind() {
            self.observe_object(otmp);
        }
        let name = || self.doname(otmp);
        match pile.len() {
            1 => rows.of(MenuCmd::PickUp, "Pick up %s", name()),
            _ => rows.add(MenuCmd::PickUp, "Pick up items"),
        }
        if container {
            rows.of(MenuCmd::Loot, "Loot %s", name());
            rows.of(MenuCmd::Tip, "Tip %s", name());
        }
        if food {
            rows.of(MenuCmd::Eat, "Eat %s", name());
        }
    }

    /// Whether the trap she knows of at `at` can be disarmed; `None` without one.
    fn disarmable(&self, at: Coord) -> Option<bool> {
        let trap = self.level.traps.get(&at).filter(|t| t.tseen)?;
        Some(trap.trap_type != TrapType::VibratingSquare)
    }

    /// What she can do with a square next to her.
    // C: cmd.c there_cmd_menu_next2u
    fn rows_next2u(&mut self, at: Coord, rows: &mut Rows, events: &mut Vec<GameEvent>) {
        let tile = self.level.get_tile(at);
        if let Tile::Door { state, .. } = tile {
            self.rows_door(*state, rows);
        }
        // C `typ <= SCORR`
        if tile.typ() <= Tile::SecretCorr.typ() {
            rows.add(MenuCmd::Search, "Search for secret doors");
        }
        if let Some(disarm) = self.disarmable(at) {
            rows.add(MenuCmd::LookTrap, "Examine trap");
            if disarm {
                rows.add(MenuCmd::Untrap, "Attempt to disarm trap");
            }
            rows.add(MenuCmd::MoveDir, "Move on the trap");
        }
        // C `levl[x][y].glyph == objnum_to_glyph(BOULDER)`
        let remembered = self.remembered_object(at);
        if matches!(remembered, Some(ObjGlyph::Of(o)) if self.otyp(o) == Some(K::BOULDER)) {
            rows.add(MenuCmd::MoveDir, "Push the boulder");
        }
        self.rows_monster(at, rows);
        let u = self.hero_coord();
        let way = (at.x as i32 - u.x as i32, at.y as i32 - u.y as i32);
        if rows.1.is_none() && self.test_move(u, way, TEST_MOVE, events) {
            rows.add(MenuCmd::MoveDir, "Move here");
            rows.1 = Some(MenuCmd::MoveDir);
        }
    }

    // C: part of cmd.c there_cmd_menu_next2u
    fn rows_door(&self, door: DoorState, rows: &mut Rows) {
        match door {
            DoorState::Closed | DoorState::Locked => {
                rows.add(MenuCmd::OpenDoor, "Open the door");
                let has = |kind| self.carrying(kind).is_some();
                if has(K::SKELETON_KEY) || has(K::LOCK_PICK) {
                    rows.add(MenuCmd::LockDoor, "Lock or unlock the door");
                } else if has(K::CREDIT_CARD) {
                    rows.add(MenuCmd::LockDoor, "Unlock the door");
                }
                rows.add(MenuCmd::Untrap, "Search the door for a trap");
                rows.add(MenuCmd::KickDoor, "Kick the door");
            }
            DoorState::Open => {
                rows.add(MenuCmd::CloseDoor, "Close the door");
            }
            _ => {}
        }
    }

    /// The rows of the monster she perceives at `at`.
    // C: part of cmd.c there_cmd_menu_next2u
    fn rows_monster(&self, at: Coord, rows: &mut Rows) {
        let mtmp = self.m_at(at);
        let mtmp = mtmp.filter(|&m| self.canspotmon(&self.arena.actors[m]));
        let Some(mon) = mtmp else {
            if self.level.remembered_unseen.contains(&at) {
                rows.add(MenuCmd::Attack, "Attack unseen creature");
                rows.1 = Some(MenuCmd::Attack);
            }
            return;
        };
        let name = self.mon_nam(&self.arena.actors[mon]);
        if self.which_armor(mon, WornMask::W_SADDLE).is_some() {
            let plain = self.unsaddled_name(mon);
            if self.usteed().is_none() {
                rows.of(MenuCmd::Ride, "Ride %s", plain.clone());
            }
            rows.of(MenuCmd::RemoveSaddle, "Remove saddle from %s", plain);
        } else if self.can_saddle(mon) && self.carrying(K::SADDLE).is_some() {
            rows.of(MenuCmd::ApplySaddle, "Put saddle on %s", name.clone());
        }
        let mtmp = &self.arena.actors[mon];
        if !(mtmp.is_peaceful || mtmp.is_tame) {
            rows.of(MenuCmd::Attack, "Attack %s", name);
            rows.1 = Some(MenuCmd::Attack);
            return;
        }
        rows.of(MenuCmd::Talk, "Talk to %s", name.clone());
        rows.of(MenuCmd::MoveDir, "Swap places with %s", name.clone());
        match mtmp.mon.mgivenname.is_some() {
            true => rows.of(MenuCmd::Name, "Rename %s", name),
            false => rows.of(MenuCmd::Name, "Name %s", name),
        }
    }

    /// C `x_monnam(mon, ARTICLE_THE, (char *) 0, SUPPRESS_SADDLE, FALSE)`.
    fn unsaddled_name(&self, mon: nethacked_arena::ActorId) -> String {
        let view = self.monster_view(mon);
        x_monnam(
            &view,
            Article::The,
            None,
            SUPPRESS_SADDLE,
            false,
            self.locale,
        )
    }

    /// What she can do with a far square.
    // C: cmd.c there_cmd_menu_far
    fn rows_far(&mut self, at: Coord, rows: &mut Rows) {
        let u = self.hero_coord();
        if self.linedup(u, at, Boulders::Ignore) && dist2(u, at) < 18 * 18 {
            rows.add(MenuCmd::Throw, "Throw something");
        }
        rows.add(MenuCmd::Travel, "Travel here");
    }

    /// Nothing to choose: she walks to `at`, or travels there.
    // C: part of cmd.c there_cmd_menu
    fn go_there(&mut self, at: Coord, events: &mut Vec<GameEvent>) {
        let u = self.hero_coord();
        let way = (at.x as i32 - u.x as i32, at.y as i32 - u.y as i32);
        if u.is_adjacent(at) && self.test_move(u, way, TEST_MOVE, events) {
            self.act_on_act(MenuCmd::MoveDir, at, events);
        } else if self.options.travel {
            self.act_on_act(MenuCmd::Travel, at, events);
        }
    }

    /// The row picked from the menu of `at`.
    // C: part of cmd.c there_cmd_menu
    pub(crate) fn square_menu_picked(
        &mut self,
        (at, picks): (Coord, &[MenuCmd]),
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let Said::Picks(rows) = said else {
            return;
        };
        if let Some(&cmd) = rows.first().and_then(|&(row, _)| picks.get(row)) {
            self.act_on_act(cmd, at, events);
        }
    }
}
