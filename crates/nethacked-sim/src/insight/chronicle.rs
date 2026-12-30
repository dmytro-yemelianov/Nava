//! The chronicle: the notable deeds of the game with their turns, and its page.

use nethacked_data::achievements::{
    LL_ACHIEVE, LL_ARTIFACT, LL_DIVINEGIFT, LL_DUMP, LL_GENOCIDE, LL_LIFESAVE, LL_SPOILER,
    LL_UMONST, LL_WISH,
};
use nethacked_data::role_tables::{race_stats, role_stats};
use nethacked_i18n::{t_align, Messages};
use nethacked_types::{Alignment, Locale};

use crate::events::GameEvent;
use crate::history::ChronicleLine;
use crate::world::{say, SimulationWorld};

/// C `LL_majors`: what the end of the game tells.
const LL_MAJORS: u32 = LL_WISH
    | LL_ACHIEVE
    | LL_UMONST
    | LL_DIVINEGIFT
    | LL_LIFESAVE
    | LL_ARTIFACT
    | LL_GENOCIDE
    | LL_DUMP;

impl SimulationWorld {
    /// A line of the chronicle, on this turn. It is English in every locale:
    /// it is saved as told, and C builds it at each place it is told from.
    // decided: C writes livelog_add: the log file is outside the game
    // C: pline.c livelog_printf
    pub(crate) fn livelog_printf(&mut self, flags: u32, text: impl Into<String>) {
        let turn = self.scheduler.turn;
        self.progress.history.chronicle.push(ChronicleLine {
            turn,
            flags,
            text: text.into(),
        });
    }

    /// `#chronicle`.
    // C: insight.c do_gamelog
    pub(super) fn do_gamelog(&mut self, events: &mut Vec<GameEvent>) {
        if self.progress.history.chronicle.is_empty() {
            say(events, Messages::chronicle_empty(self.locale));
            return;
        }
        events.push(self.show_gamelog(false));
    }

    /// The chronicle's page; `last` is the game's end, which tells the major
    /// events only.
    // C: insight.c show_gamelog
    pub fn show_gamelog(&self, last: bool) -> GameEvent {
        let loc = self.locale;
        let shown = |l: &&ChronicleLine| match last {
            true => l.flags & LL_MAJORS != 0,
            false => self.wizard() || l.flags & LL_SPOILER == 0,
        };
        let told = self.progress.history.chronicle.iter().filter(shown);
        let row = |l: &ChronicleLine| {
            format!(
                "{:5}: {}",
                l.turn,
                Messages::chronicle_line(&l.text, self.hero_female(), loc)
            )
        };
        let mut lines: Vec<String> = told.map(row).collect();
        // an empty page has " none" in the place of the heading of the turns
        let heading = Messages::chronicle_heading(!lines.is_empty(), loc);
        lines.insert(0, heading.to_string());
        GameEvent::Page {
            title: Messages::chronicle_title(last, loc).to_string(),
            lines,
        }
    }

    /// The first line of every chronicle, which makes it never empty.
    // C: part of allmain.c welcome
    pub(crate) fn chronicle_of_a_new_game(&mut self) {
        let (name, align) = match self.arena.actors.get(self.player_id) {
            Some(hero) => (hero.name.clone(), hero.alignment),
            None => (String::new(), Alignment::Neutral),
        };
        let align = t_align(align, Locale::En).to_lowercase();
        let female = self.hero_female();
        let role = role_stats(self.role_name());
        let female_name = role.and_then(|r| r.name_female);
        let gender = match role.is_some_and(|r| r.name_female.is_none() && r.both_genders) {
            true if female => " female",
            true => " male",
            false => "",
        };
        let race = race_stats(self.hero_race).adjective;
        let role = female_name.filter(|_| female).unwrap_or(self.role_name());
        let who = format!("{name} the {align}{gender} {race} {role}");
        self.livelog_printf(LL_ACHIEVE, format!("{who} entered the dungeon"));
    }
}
