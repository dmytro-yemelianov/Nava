//! What the hero is told and what happens when she has come to a level: the last part of C
//! do.c `goto_level`.

use nethacked_data::achievements::{
    ACH_ASTR, ACH_BGRM, ACH_ENDG, ACH_HELL, ACH_MINE, ACH_SOKO, LL_ACHIEVE, LL_DEBUG,
};
use nethacked_data::MonsterSpeciesId as M;
use nethacked_data::RoleId;
use nethacked_i18n::{LevelPlace, Messages};
use nethacked_types::Locale;

use super::goto::Left;
use crate::end::Killer;
use crate::events::GameEvent;
use crate::pickup::AfterPickup;
use crate::world::{maybe_half_phys, say, SimulationWorld};

impl SimulationWorld {
    /// The end of `goto_level`: the lines of the arrival, a Tourist learns
    /// from a new level, the monsters in view are noticed, the room is
    /// entered, the shop of a level seen before is repaired, a fall hurts,
    /// and she looks at what lies here (`pickup(1)`; its window is the
    /// interface's, `here_window`).
    // C: do.c goto_level
    pub(super) fn arrived(
        &mut self,
        new: bool,
        left: &Left,
        falling: bool,
        events: &mut Vec<GameEvent>,
    ) {
        // each `u_on_newpos` on the way here, that of a bubble which took her along too, set
        // `u.ux0`: C's `u.uz0` was still the level she left
        self.plight.set_u0(self.hero_coord());
        self.carry.goto.arriving = false;
        self.see_monsters(events); // docrt
        self.maybe_lvltport_feedback(events);
        self.deliver_splev_message(events); // a special level's own
        self.enters_gehennom(left, events);
        if new && self.bones_include_name(&self.plname()) {
            self.familiar_level_msg(events);
        }
        self.special_arrival(new, left, events);
        self.temperature_change_msg(left.prev_temperature, left.uz0, events);
        if new {
            self.livelog_new_level();
        }
        if new && self.role_is(RoleId::Tourist) {
            let difficulty = self.hero_level_difficulty().max(0) as u64;
            crate::end::more_experienced(&mut self.progress, difficulty, 0);
            self.newexplevel(events);
        }
        self.save_currentstate();
        self.notice_mon_on();
        self.notice_all_mons(true, events);
        self.print_level_annotation(events);
        let here = self.hero_coord();
        events.extend(self.check_special_room(false, here, here));
        self.obj_delivery(true, events); // objects traveling with her
                                         // assume this will always return TRUE when changing level
        let _ = self.in_out_region(here, events);
        if !new {
            self.fix_shop_damage(events);
        }
        if falling {
            let dmg = self.d(left.dist.max(1) as u32, 6) as i32;
            let dmg = maybe_half_phys(dmg, self.half_physical_damage());
            self.losehp(dmg, Killer::by("falling down a mine shaft"), events);
        }
        if self.ending.game.is_none() {
            self.autopickup(AfterPickup::Nothing, events);
        }
    }

    /// C `maybe_lvltport_feedback()`: "You materialize on a different
    /// level!" before the other lines of the arrival.
    // C: do.c maybe_lvltport_feedback
    pub(crate) fn maybe_lvltport_feedback(&mut self, events: &mut Vec<GameEvent>) {
        let ours = Messages::materialize_on_level(self.locale);
        let post = &mut self.carry.goto.post_msg;
        if let Some(line) = post.take_if(|line| line == ours) {
            say(events, &line);
        }
    }

    /// She comes to Gehennom from outside it: the Valley's lines. Below the Valley she has
    /// passed its stairs by, and they no longer ask.
    // not modelled: a bones level's `familiar_level_msg` (M8c)
    // C: do.c goto_level
    fn enters_gehennom(&mut self, left: &Left, events: &mut Vec<GameEvent>) {
        let valley = self.at_level(self.dungeon.topology.valley_level);
        let inhell = self.in_hell(self.u_uz());
        if !self.in_hell(left.uz0) && inhell {
            if valley {
                say(events, Messages::arrive_at_valley(self.locale));
                say(events, Messages::odor_of_burnt_flesh(self.locale));
                if let Some(hear) = self.you_hear() {
                    say(events, &Messages::hear_groans_and_moans(hear, self.locale));
                }
            }
            self.record_achievement(ACH_HELL as i8); // reached Gehennom
        }
        if inhell && !valley {
            self.plight.uevent.gehennom_entered = true;
        }
    }

    /// The messages and events of a special place.
    // C: do.c goto_level
    fn special_arrival(&mut self, new: bool, left: &Left, events: &mut Vec<GameEvent>) {
        let uz = self.u_uz();
        if self.in_endgame() {
            if left.newdungeon {
                self.record_achievement(ACH_ENDG as i8); // reached endgame
            }
            if new && self.at_level(self.dungeon.topology.astral_level) {
                self.final_level(events); // guardian angel, &c
                self.record_achievement(ACH_ASTR as i8); // reached Astral level
            } else if left.newdungeon && self.hero_has_amulet() {
                self.resurrect(events); // force confrontation with Wizard
            }
        } else if self.In_quest(uz) {
            self.onquest(new, left.uz0, events); // might be reaching locate|goal level
        } else if self.at_level(self.dungeon.topology.knox_level) {
            self.knox_alarm(new, events);
        } else if self.In_mines(uz) {
            if left.newdungeon {
                self.record_achievement(ACH_MINE as i8);
            }
        } else if uz.dnum == self.dungeon.topology.sokoban_dnum {
            if left.newdungeon {
                self.record_achievement(ACH_SOKO as i8);
            }
        } else {
            if new && self.is_rogue_level() {
                say(events, Messages::older_primitive_world(self.locale));
            } else if new && self.at_level(self.dungeon.topology.bigroom_level) {
                self.record_achievement(ACH_BGRM as i8);
            }
            self.quest_call(new, left, events);
        }
    }

    /// The chronicle's line of a level she is on for the first time; those of
    /// the quest and of the endgame are major, but for the Astral Plane's,
    /// which is an achievement.
    // C: part of `goto_level` (do.c), `describe_level` (botl.c)
    pub(crate) fn livelog_new_level(&mut self) {
        let (uz, depth) = (self.u_uz(), self.depth(self.u_uz()));
        let dungeon = Messages::dungeon_name(i32::from(uz.dnum), Locale::En);
        let (quest, endgame) = (self.In_quest(uz), self.in_endgame());
        let place = if self.at_level(self.dungeon.topology.knox_level) {
            LevelPlace::Knox(dungeon)
        } else if quest {
            LevelPlace::Home(self.shown_level(), Some(dungeon))
        } else if endgame {
            LevelPlace::Plane {
                depth,
                short: false,
            }
        } else {
            LevelPlace::Level(depth, Some(dungeon))
        };
        let astral = self.at_level(self.dungeon.topology.astral_level);
        let major = endgame && !astral || quest;
        let flags = if major { LL_ACHIEVE } else { LL_DEBUG };
        let line = format!("entered {}", Messages::level_with_dungeon(place));
        self.livelog_printf(flags, line);
    }

    /// Fort Ludios wakes; the alarm stops working once Croesus has died.
    // C: do.c goto_level
    fn knox_alarm(&mut self, new: bool, events: &mut Vec<GameEvent>) {
        let croesus = self.ending.died.get(&M::CROESUS).copied();
        if !new && croesus.unwrap_or(0) != 0 {
            return;
        }
        say(events, Messages::penetrated_high_security(self.locale));
        say(events, Messages::shk_alarm_sounds(self.locale));
        for mon in self.fmon() {
            let m = &mut self.arena.actors[mon];
            if m.hp > 0 {
                m.mon.msleeping = false;
            }
        }
    }

    /// The main dungeon's message from her quest leader. She has had it (C `u.uevent.qcalled`)
    /// when the level was made before.
    // C: do.c goto_level
    fn quest_call(&mut self, new: bool, left: &Left, events: &mut Vec<GameEvent>) {
        let quest = &self.quest_state;
        let over = quest.qcompleted || quest.leader_is_dead;
        if over || self.In_quest(left.uz0) || !self.at_dgn_entrance("The Quest") {
            return;
        }
        let msgid = match new {
            true => "quest_portal", // main "leader needs help" message
            false if self.role_is(RoleId::Rogue) => "quest_portal_demand",
            false => "quest_portal_again",
        };
        self.com_pager(msgid, events);
    }
}

impl SimulationWorld {
    /// What waits for the hero on the Astral Plane: the monsters at peace with her of old, some
    /// rival adventurers, and a guardian angel if she is worthy.
    // C: do.c final_level
    pub(crate) fn final_level(&mut self, events: &mut Vec<GameEvent>) {
        // reset monster hostility relative to player
        for mon in self.fmon() {
            self.reset_hostility(mon);
        }
        // create some player-monsters
        let num = self.rn1(4, 3) as u32;
        self.create_mplayers(num, true, events);
        self.gain_guardian_angel(events);
    }
}
