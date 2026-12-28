//! C's extended line of a game's end (`xlogfile`), of `key=value` fields parted by tabs.

use nethacked_data::achievements::*;
use nethacked_types::Locale;

use super::{clip, filecode, gender_code, TopTenEntry, DTHSZ};
use crate::end::{EndHow, Killer};
use crate::world::SimulationWorld;

/// C `encode_extended_achievements`' names; the ranks are named by the role.
const ACHIEVEMENTS: [(u8, &str); 21] = [
    (ACH_UWIN, "ascended"),
    (ACH_ASTR, "entered_astral_plane"),
    (ACH_ENDG, "entered_elemental_planes"),
    (ACH_AMUL, "obtained_the_amulet_of_yendor"),
    (ACH_INVK, "performed_the_invocation_ritual"),
    (ACH_BOOK, "obtained_the_book_of_the_dead"),
    (ACH_BELL, "obtained_the_bell_of_opening"),
    (ACH_CNDL, "obtained_the_candelabrum_of_invocation"),
    (ACH_HELL, "entered_gehennom"),
    (ACH_MEDU, "defeated_medusa"),
    (ACH_MINE_PRIZE, "obtained_the_luckstone_from_the_mines"),
    (ACH_SOKO_PRIZE, "obtained_the_sokoban_prize"),
    (ACH_ORCL, "consulted_the_oracle"),
    (ACH_NOVL, "read_a_discworld_novel"),
    (ACH_MINE, "entered_the_gnomish_mines"),
    (ACH_TOWN, "entered_mine_town"),
    (ACH_SHOP, "entered_a_shop"),
    (ACH_TMPL, "entered_a_temple"),
    (ACH_SOKO, "entered_sokoban"),
    (ACH_BGRM, "entered_bigroom"),
    (ACH_TUNE, "learned_castle_drawbridge_tune"),
];

/// The bits of `flags` that are on, the first flag being bit 0.
fn bits<const N: usize>(flags: [bool; N]) -> u64 {
    let set = flags.iter().enumerate().filter(|(_, on)| **on);
    set.fold(0, |bits, (i, _)| bits | 1 << i)
}

impl SimulationWorld {
    /// The extended line of the end `how`, its newline included. `killer` is the one that the
    /// entry `tt` has its death from.
    // C: topten.c writexlentry
    pub(super) fn writexlentry(&self, tt: &TopTenEntry, killer: &Killer, how: EndHow) -> String {
        let [major, minor, patch] = tt.version;
        let history = &self.progress.history;
        let endtime = self.ending.game.as_ref().and_then(|g| g.endtime);
        // C: calendar.c timet_to_seconds: the two times are UTC's, the clock is local
        let utc = |local: Option<i64>| local.map_or(0, |t| t - self.host.utc_offset);
        let align0 = super::align_code(self.ualignbase_original());
        let mut fields = vec![
            format!("version={major}.{minor}.{patch}"),
            format!("points={}", tt.points),
            format!("deathdnum={}", tt.deathdnum),
            format!("deathlev={}", tt.deathlev),
            format!("maxlvl={}", tt.maxlvl),
            format!("hp={}", tt.hp),
            format!("maxhp={}", tt.maxhp),
            format!("deaths={}", tt.deaths),
            format!("deathdate={}", tt.deathdate),
            format!("birthdate={}", tt.birthdate),
            format!("uid={}", tt.uid),
            format!("role={}", tt.plrole),
            format!("race={}", tt.plrace),
            format!("gender={}", tt.plgend),
            format!("align={}", tt.plalign),
            format!("name={}", self.plname()),
            // the reason of death without ", while helpless"
            format!("death={}", clip(&killer.text(how, Locale::En), DTHSZ)),
        ];
        fields.extend(self.helpless_reason(how).map(|why| format!("while={why}")));
        fields.extend([
            format!("conduct={:#x}", self.encodeconduct()),
            format!("turns={}", self.scheduler.turn),
            format!("achieve={:#x}", self.encodeachieve()),
            format!("achieveX={}", self.encode_extended_achievements()),
            format!("conductX={}", self.encode_extended_conducts()),
            format!("realtime={}", history.urealtime.realtime),
            format!("starttime={}", utc(history.birthday)),
            format!("endtime={}", utc(endtime)),
            format!("gender0={}", gender_code(history.started_female)),
            format!("align0={align0}"),
            format!("flags={:#x}", self.encodexlogflags()),
            format!(
                "gold={}",
                i64::from(self.player_gold) + self.hidden_gold(true)
            ),
            format!("wish_cnt={}", self.conducts.wishes),
            format!("arti_wish_cnt={}", self.conducts.wisharti),
            format!("bones={}", history.roleplay.numbones),
            format!("rerolls={}", history.roleplay.numrerolls),
        ]);
        fields.join("\t") + "\n"
    }

    // C: topten.c encodexlogflags
    fn encodexlogflags(&self) -> u64 {
        let born = &self.progress.history.roleplay;
        bits([
            self.wizard(),
            self.discover(),
            born.numbones == 0,
            born.reroll,
        ])
    }

    /// One bit is not enough for the conduct of Sokoban: the bit of its achievement tells one
    /// who never entered it from one who broke its rules.
    // C: topten.c encodeconduct
    fn encodeconduct(&self) -> u64 {
        let u = &self.conducts;
        bits([
            u.food == 0,
            u.unvegan == 0,
            u.unvegetarian == 0,
            u.gnostic == 0,
            u.weaphit == 0,
            u.killer == 0,
            u.literate == 0,
            u.polypiles == 0,
            u.polyselfs == 0,
            u.wishes == 0,
            u.wisharti == 0,
            self.num_genocides() == 0,
            u.sokocheat == 0 && self.sokoban_in_play(),
            u.pets == 0,
        ])
    }

    /// The achievements 1 to 31, each the bit before its number; a rank gained as a woman, which
    /// is negative, has none.
    // C: topten.c encodeachieve
    fn encodeachieve(&self) -> u64 {
        let had = self.progress.history.uachieved.iter();
        let numbers = had.filter(|a| (1..32).contains(*a));
        numbers.fold(0, |bits, a| bits | 1 << (a - 1))
    }

    // C: topten.c encode_extended_achievements, add_achieveX
    fn encode_extended_achievements(&self) -> String {
        let name = |&achidx: &i8| {
            let number = achidx.unsigned_abs();
            if (ACH_RNK1..=ACH_RNK8).contains(&number) {
                let rank = self.achieved_rank(achidx).replace(' ', "_");
                return Some(format!("attained_the_rank_of_{}", rank.to_lowercase()));
            }
            let named = ACHIEVEMENTS.iter().find(|(n, _)| *n == number);
            named.map(|(_, name)| name.to_string())
        };
        let had = self.progress.history.uachieved.iter();
        had.filter_map(name).collect::<Vec<_>>().join(",")
    }

    // C: topten.c encode_extended_conducts, add_achieveX
    fn encode_extended_conducts(&self) -> String {
        let (u, born) = (&self.conducts, &self.progress.history.roleplay);
        let kept = [
            ("foodless", u.food == 0),
            ("vegan", u.unvegan == 0),
            ("vegetarian", u.unvegetarian == 0),
            ("atheist", u.gnostic == 0),
            ("weaponless", u.weaphit == 0),
            ("pacifist", u.killer == 0),
            ("illiterate", u.literate == 0),
            ("polyless", u.polypiles == 0),
            ("polyselfless", u.polyselfs == 0),
            ("wishless", u.wishes == 0),
            ("artiwishless", u.wisharti == 0),
            ("genocideless", self.num_genocides() == 0),
            ("sokoban", self.sokoban_in_play() && u.sokocheat == 0),
            ("blind", born.blind),
            ("deaf", born.deaf),
            ("nudist", born.nudist),
            ("pauper", born.pauper),
            ("bonesless", !self.options.bones),
            ("petless", u.pets == 0),
            ("unrerolled", !born.reroll),
        ];
        let kept = kept.iter().filter(|(_, kept)| *kept);
        kept.map(|(name, _)| *name).collect::<Vec<_>>().join(",")
    }

    /// The new entry of the record (C `t0`), at the end `how` by `killer`.
    // C: topten.c topten
    pub(super) fn new_entry(&self, killer: &Killer, how: EndHow) -> TopTenEntry {
        let end = self.ending.game.as_ref();
        let (hp, maxhp) = self.uhp();
        let day = crate::calendar::yyyymmdd;
        // the host's date, or that of its clock
        let died = end.and_then(|g| g.endtime).map(day);
        let deathdate = self.host.end_date.or(died).unwrap_or_default();
        let race = nethacked_data::roles::race_stats(self.hero_race);
        TopTenEntry {
            version: super::VERSION,
            points: self.progress.urexp,
            deathdnum: match self.ending.outside {
                Some(_) => 0,
                None => i32::from(self.u_uz().dnum),
            },
            deathlev: end.map_or(0, |g| g.depth),
            maxlvl: self.dungeon.deepest_lev_reached(true),
            hp,
            maxhp,
            deaths: i32::try_from(self.ending.umortality).unwrap_or(i32::MAX),
            deathdate,
            birthdate: self.progress.history.birthday.map_or(deathdate, day),
            uid: 0,
            plrole: filecode(self.role_name()),
            plrace: filecode(race.noun),
            plgend: gender_code(self.flags_female()).into(),
            plalign: super::align_code(crate::peace::alignment_type(self.hero_alignment())).into(),
            name: clip(&self.plname(), super::NAMSZ),
            death: self.formatkiller(killer, how, DTHSZ + 1, Locale::En),
        }
    }
}
