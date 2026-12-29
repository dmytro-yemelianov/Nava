//! The achievements: the list `u.uachieved` and what is told of each.

use nethacked_data::achievements::*;
use nethacked_data::role_tables::{rank_of, role_stats};
use nethacked_i18n::{Achieved, Messages};
use nethacked_types::Locale;

use super::Enlightenment;
use crate::world::SimulationWorld;
use nethacked_data::ItemKindId as K;

/// C `achieve_msg[]`: what the chronicle has of each achievement, from 1. The
/// ranks' texts are made when they are gained.
const ACHIEVE_MSG: [(u32, &str); 31] = [
    (LL_ACHIEVE, "acquired the Bell of Opening"),
    (LL_ACHIEVE, "entered Gehennom"),
    (LL_ACHIEVE, "acquired the Candelabrum of Invocation"),
    (LL_ACHIEVE, "acquired the Book of the Dead"),
    (LL_ACHIEVE, "performed the invocation"),
    (LL_ACHIEVE, "acquired The Amulet of Yendor"),
    (LL_ACHIEVE, "entered the Elemental Planes"),
    (LL_ACHIEVE, "entered the Astral Plane"),
    (LL_ACHIEVE, "ascended"),
    // the name of the prize follows these two
    (LL_ACHIEVE | LL_SPOILER, "acquired the Mines' End"),
    (LL_ACHIEVE | LL_SPOILER, "acquired the Sokoban"),
    (LL_ACHIEVE | LL_UMONST, "killed Medusa"),
    (LL_NONE, "hero was always blond, no, blind"),
    (LL_NONE, "hero never wore armor"),
    (LL_MINORAC | LL_DUMP, "entered the Gnomish Mines"),
    (LL_ACHIEVE, "reached Mine Town"),
    (LL_MINORAC, "entered a shop"),
    (LL_MINORAC, "entered a temple"),
    (LL_ACHIEVE, "consulted the Oracle"),
    (LL_MINORAC | LL_DUMP, "read a Discworld novel"),
    (LL_ACHIEVE, "entered Sokoban"),
    (LL_ACHIEVE, "entered the Bigroom"),
    (LL_MINORAC | LL_DUMP, ""),
    (LL_MINORAC | LL_DUMP, ""),
    (LL_MINORAC | LL_DUMP, ""),
    (LL_ACHIEVE, ""),
    (LL_ACHIEVE, ""),
    (LL_ACHIEVE, ""),
    (LL_ACHIEVE, ""),
    (LL_ACHIEVE, ""),
    (LL_MINORAC, "learned castle drawbridge's tune"),
];

/// What `show_achievements` says after "You have" of those that need no other
/// words.
const DONE: [(u8, &str); 16] = [
    (ACH_MINE, "entered the Gnomish Mines"),
    (ACH_TOWN, "entered Minetown"),
    (ACH_SHOP, "entered a shop"),
    (ACH_TMPL, "entered a temple"),
    (ACH_ORCL, "consulted the Oracle of Delphi"),
    (ACH_NOVL, "read from a Discworld novel"),
    (ACH_SOKO, "entered Sokoban"),
    (ACH_SOKO_PRIZE, "completed Sokoban"),
    (ACH_MINE_PRIZE, "completed the Gnomish Mines"),
    (ACH_BGRM, "entered the Big Room"),
    (ACH_MEDU, "defeated Medusa"),
    (
        ACH_TUNE,
        "learned the tune to open and close the Castle's drawbridge",
    ),
    (ACH_HELL, "entered Gehennom"),
    (ACH_INVK, "gained access to Moloch's Sanctum"),
    (ACH_ENDG, "reached the Elemental Planes"),
    (ACH_ASTR, "reached the Astral Plane"),
];

impl SimulationWorld {
    /// Her achievement `achidx`, negative for a rank gained as a woman; a
    /// second time it is not recorded. The end of the game writes no line.
    // decided: C plays SoundAchievement: the engine has no sound library
    // C: insight.c record_achievement
    pub fn record_achievement(&mut self, achidx: i8) {
        let number = achidx.unsigned_abs();
        let rank = (ACH_RNK1..=ACH_RNK8).contains(&number);
        if (achidx < 1 && !rank) || number >= N_ACH {
            debug_assert!(false, "Achievement #{achidx} is out of range.");
            return;
        }
        let had = &mut self.progress.history.uachieved;
        if had.iter().any(|a| a.unsigned_abs() == number) {
            return;
        }
        had.push(achidx);
        if self.game_end().is_some() {
            return;
        }
        let (flags, msg) = ACHIEVE_MSG[usize::from(number) - 1];
        let text = match number {
            _ if rank => {
                let title = self.achieved_rank(achidx);
                let level = self.hero_level();
                format!("attained the rank of {title} (level {level})")
            }
            ACH_SOKO_PRIZE => format!("{msg} {}", self.prize_name(self.achieveo.soko_prize_otyp)),
            ACH_MINE_PRIZE => format!("{msg} {}", self.prize_name(self.achieveo.mines_prize_otyp)),
            _ => msg.to_string(),
        };
        self.livelog_printf(flags, text);
    }

    /// C `OBJ_NAME(objects[otyp])` of the prize; type 0 is "strange object".
    fn prize_name(&self, otyp: Option<K>) -> String {
        let def = otyp.and_then(|k| self.ruleset.item_by_id(k));
        def.map_or("strange object".into(), |d| d.name.clone())
    }

    /// C `rank_of(rank_to_xlev(n), Role_switch, achidx < 0)`.
    pub(crate) fn achieved_rank(&self, achidx: i8) -> &'static str {
        let rank = achidx.unsigned_abs() - (ACH_RNK1 - 1);
        let role = role_stats(self.role_name());
        role.map_or("Player", |r| rank_of(r, rank_to_xlev(rank), achidx < 0))
    }

    /// Whether it was there to be taken out.
    // C: insight.c remove_achievement
    fn remove_achievement(&mut self, number: u8) -> bool {
        let had = &mut self.progress.history.uachieved;
        let at = had.iter().position(|a| a.unsigned_abs() == number);
        at.map(|i| had.remove(i)).is_some()
    }

    // C: insight.c count_achievements
    pub fn count_achievements(&self) -> usize {
        self.progress.history.uachieved.len()
    }

    /// The achievement of `rank` (1-8), negative for a woman.
    // C: insight.c achieve_rank
    pub(crate) fn achieve_rank(&self, rank: usize) -> i8 {
        let number = rank as i8 - 1 + ACH_RNK1 as i8;
        if self.hero_female() {
            -number
        } else {
            number
        }
    }

    /// The branch of Sokoban has been entered.
    // C: insight.c sokoban_in_play
    pub(crate) fn sokoban_in_play(&self) -> bool {
        let had = &self.progress.history.uachieved;
        had.contains(&(ACH_SOKO as i8))
    }

    /// The Amulet and the ascension come last, whenever they were recorded:
    /// they are taken out and recorded again.
    // C: part of insight.c show_achievements
    pub fn ascension_goes_last(&mut self) {
        if self.remove_achievement(ACH_UWIN) {
            if self.remove_achievement(ACH_AMUL) {
                self.record_achievement(ACH_AMUL as i8);
            }
            self.record_achievement(ACH_UWIN as i8);
        }
    }

    /// The list under the conducts. Before the end only the debug mode has it:
    /// it would give the identity of the prizes and of the Amulet away.
    // C: insight.c show_achievements
    pub(super) fn show_achievements(&self, page: &mut Enlightenment) {
        let count = self.count_achievements();
        if (!page.past && !self.wizard()) || count == 0 {
            return;
        }
        page.out("");
        page.out(Messages::achievements_title(count, self.locale));
        let mut had = self.progress.history.uachieved.clone();
        if had.contains(&(ACH_UWIN as i8)) {
            had.sort_by_key(|a| match a.unsigned_abs() {
                ACH_UWIN => 2,
                ACH_AMUL => 1,
                _ => 0,
            });
        }
        for achidx in had {
            self.show_achievement(achidx, page);
        }
    }

    fn show_achievement(&self, achidx: i8, page: &mut Enlightenment) {
        let number = achidx.unsigned_abs();
        let carries = |k: K| self.m_carrying(self.player_id, k).is_some();
        let rank = (ACH_RNK1..=ACH_RNK8).contains(&number);
        let achieved = Achieved {
            number,
            has: match number {
                ACH_BELL => carries(K::BELL_OF_OPENING),
                ACH_CNDL => carries(K::CANDELABRUM_OF_INVOCATION),
                ACH_BOOK => carries(K::SPE_BOOK_OF_THE_DEAD),
                ACH_AMUL => self.hero_has_amulet(),
                _ => false,
            },
            ascended: self.plight.uevent.ascended,
            rank: if rank { self.achieved_rank(achidx) } else { "" },
            female: achidx < 0,
        };
        if self.locale == Locale::Uk {
            page.out(&Messages::achievement_uk(achieved, page.past));
            return;
        }
        achievement_en(achieved, page);
    }
}

/// C `rank_to_xlev` (botl.c): the first experience level of a rank.
// C: botl.c rank_to_xlev
fn rank_to_xlev(rank: u8) -> u32 {
    match rank {
        0 => 1,
        1 => 3,
        2..=8 => u32::from(rank) * 4 - 2,
        _ => 30,
    }
}

// C: part of insight.c show_achievements
fn achievement_en(a: Achieved<'_>, page: &mut Enlightenment) {
    let you = "You ";
    let mut relic = |what: &str| match a.has {
        true => page.msg(you, "have", "had", what, ""),
        false => page.msg(you, "have handled", "handled", what, ""),
    };
    match a.number {
        ACH_BELL => relic(" the Bell of Opening"),
        ACH_CNDL => relic(" the Candelabrum of Invocation"),
        ACH_BOOK => relic(" the Book of the Dead"),
        ACH_BLND => {
            let blind = " without being able to see";
            page.msg(you, "are exploring", "explored", blind, "");
        }
        ACH_NUDE => page.msg(you, "have gone", "went", " without any armor", ""),
        ACH_AMUL => {
            let present = if a.has { "have" } else { "have obtained" };
            let past = match a.ascended {
                true => "delivered",
                false if a.has => "had",
                false => "had obtained",
            };
            page.msg(you, present, past, " the Amulet of Yendor", "");
        }
        ACH_UWIN => page.out(" You ascended!"),
        ACH_RNK1..=ACH_RNK8 => {
            page.you_have_x(&format!("attained the rank of {}", a.rank));
        }
        n => match DONE.iter().find(|(number, _)| *number == n) {
            Some((_, done)) => page.you_have_x(*done),
            None => page.out(&format!(" [Unexpected achievement #{n}.]")),
        },
    }
}
