//! The menu of a level teleport's places (teleport.c `level_tele`, "levTport_menu").

use nethacked_arena::{DLevel, ItemId};
use nethacked_data::ItemKindId as K;
use nethacked_i18n::Messages;

use crate::dungeon::branch_level;
use crate::events::GameEvent;
use crate::question::{AskForm, QuestionRow, Said, TeleportAfter, Then};
use crate::sight::UTrapType;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// The places of all dungeons in a menu. One that cannot be reached has no letter, but its
    /// letter goes to no other.
    // C: dungeon.c print_dungeon, tport_menu
    pub(super) fn ask_level_port(&mut self, after: TeleportAfter) {
        let mut letters = ('a'..='z').chain('A'..='Z').cycle();
        let (mut rows, mut heads, mut levels) = (Vec::new(), Vec::new(), Vec::new());
        for row in self.dungeon_rows(true) {
            let letter = row.level.and_then(|_| letters.next());
            match (row.level, letter) {
                (Some(level), Some(letter)) if !row.cannotreach => {
                    levels.push(level);
                    rows.push(QuestionRow {
                        item: ItemId::default(),
                        letter,
                        text: row.text,
                    });
                }
                (Some(_), _) => heads.push((rows.len(), format!("    {}", row.text))),
                _ => heads.push((rows.len(), row.text)),
            }
        }
        let prompt = Messages::level_teleport_to_where(self.locale).to_string();
        let then = Then::LevelPort { levels, after };
        self.ask(prompt, AskForm::Menu { rows, heads }, then);
    }

    /// The place picked: she goes there, whatever forbids it.
    // C: teleport.c level_tele
    pub(crate) fn level_port_picked(
        &mut self,
        levels: &[DLevel],
        after: TeleportAfter,
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        if let Some(&(newlevel, _)) = said.picked(levels).first() {
            self.endgame_prerequisite(newlevel, events);
            self.level_port_to(newlevel, self.dungeon.depth(newlevel), events);
        }
        self.after_level_tele(after, events);
    }

    // C: part of teleport.c level_tele
    fn endgame_prerequisite(&mut self, newlevel: DLevel, events: &mut Vec<GameEvent>) {
        if self.lev_in_endgame(newlevel) && !self.in_endgame() && !self.hero_has_amulet() {
            let amu = self.mksobj(K::AMULET_OF_YENDOR, true, false);
            let amu = self.addinv(amu, events);
            let before = Messages::endgame_prerequisite(self.locale);
            let line = self.prinv(Some(before), amu, None, 0);
            say(events, &line);
        }
    }

    /// C's `force_dest`: she goes to `newlevel`, whatever forbids it. In the
    /// endgame `newlev`, C's depth of it, counts instead.
    // C: teleport.c level_tele
    pub(super) fn level_port_to(
        &mut self,
        mut newlevel: DLevel,
        newlev: i32,
        events: &mut Vec<GameEvent>,
    ) {
        if self.plight.utrap != 0 && self.plight.utraptype == UTrapType::BuriedBall {
            self.buried_ball_to_punishment(events);
        }
        let _ = self.next_to_u(events);
        let mut post = Some(Messages::materialize_on_level(self.locale));
        if self.in_endgame() {
            // she must already be a wizard
            newlevel.dnum = self.u_uz().dnum;
            let llimit = i32::from(self.dungeon.dungeons[newlevel.dnum as usize].num_dunlevs);
            if newlev >= 0 || newlev <= -llimit {
                return say(events, Messages::cant_get_there_from(false, self.locale));
            }
            newlevel.dlevel = (llimit + newlev) as i16;
            post = None;
        }
        let to = branch_level(newlevel);
        let post = post.filter(|_| self.options.verbose);
        self.schedule_goto((to.0 as i16, to.1 as i16), 0, None, post);
    }
}
