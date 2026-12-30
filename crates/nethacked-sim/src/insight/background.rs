//! The background of a hero: role, race, gods, place, time and experience.

use nethacked_data::mondata::{is_female, is_male, is_neuter, is_vampire};
use nethacked_data::role_tables::{race_stats, rank_of};
use nethacked_data::MonsterDef;
use nethacked_i18n::grammar::just_an;
use nethacked_i18n::imagined::Case;
use nethacked_i18n::{counted, phrase, t_monster, Messages};
use nethacked_types::{Alignment, Locale};

use super::page::{align_str, Final, Mode};
use super::Enlightenment;
use crate::gods::{A_CURRENT, A_ORIGINAL};
use crate::progress::newuexp;
use crate::world::SimulationWorld;

/// C `genders[female].adj` and its space.
fn gender_adj(female: bool) -> &'static str {
    match female {
        true => "female ",
        false => "male ",
    }
}

impl SimulationWorld {
    // C: insight.c background_enlightenment
    pub(super) fn background_enlightenment(&mut self, mode: Mode, en: &mut Enlightenment) {
        en.out("");
        en.plain("Background:");
        self.enl_shape(en);
        self.enl_rank(en);
        self.enl_gods(en);
        self.enl_started_out(en);
        self.enl_hand(en);
        self.enl_place(en);
        self.enl_time(mode, en);
        if !self.hero.upolyd() {
            self.enl_experience(mode, en);
        }
        // decided: C has botl_score's line: C's own build has no option showscore
    }

    /// C `vampshifted(&gy.youmonst)`: the vampire she is in another shape.
    // C: mondata.h vampshifted
    pub(super) fn hero_vampshifted(&self) -> Option<&MonsterDef> {
        let cham = self.hero.mcham?;
        if self.youmonst_data().is_none_or(is_vampire) {
            return None;
        }
        let mut defs = self.ruleset.monsters.iter();
        defs.find(|d| d.id.is_some_and(|i| usize::from(i.0) == cham))
    }

    /// C `pmname(ptr, flags.female ? FEMALE : MALE)` in her language.
    pub(super) fn enl_pmname(&self, ptr: &MonsterDef) -> String {
        t_monster(self.form_name(ptr), self.locale)
    }

    /// The shape she has now, before the role under it.
    // C: part of insight.c background_enlightenment
    fn enl_shape(&self, en: &mut Enlightenment) {
        let Some(uasmon) = self.youmonst_data().filter(|_| self.hero.upolyd()) else {
            return;
        };
        let told = is_male(uasmon) || is_female(uasmon) || is_neuter(uasmon);
        // here it is the current gender, not that of the role
        let gender = match told {
            true => "",
            false => gender_adj(self.hero_female()),
        };
        let form = self.enl_pmname(uasmon);
        let now = if en.past { "" } else { "currently " };
        let now = self.enl_word(now);
        let Some(vampire) = self.hero_vampshifted() else {
            let gender = self.enl_word(gender);
            return en.you_are(phrase!("%sin %s%s form", now, gender, form), "");
        };
        let vampire = self.enl_pmname(vampire);
        let article = match self.locale {
            Locale::En => just_an(&format!("{gender}{vampire} in ")),
            Locale::Uk => "",
        };
        let gender = self.enl_word(gender);
        let text = phrase!("%s%s%s%s in %s form", now, article, gender, vampire, form);
        en.you_are(text, "");
    }

    /// Her rank, level, race and role; the gender only where the name of the
    /// role does not tell it.
    // C: part of insight.c background_enlightenment
    fn enl_rank(&self, en: &mut Enlightenment) {
        let (loc, female) = (self.locale, self.innate_female());
        let Some(role) = self.enl_role_stats() else {
            return; // a test's hero of no role
        };
        let told = role.name_female.is_some()
            || (!role.both_genders && female == self.progress.history.started_female);
        let gender = self.enl_word(if told { "" } else { gender_adj(female) });
        let level = self.hero_level();
        let rank = rank_of(role, level, female);
        let role_titl = role.name_female.filter(|_| female).unwrap_or(role.name);
        let race = race_stats(self.hero_race);
        let actually = match self.hero.upolyd() {
            true => self.enl_word("actually "),
            false => "",
        };
        let title = self.enl_an(&Messages::rank_title_by(rank, female, loc));
        if rank.eq_ignore_ascii_case(role_titl) {
            // omit role when rank title matches it
            let noun = match loc {
                Locale::Uk => Messages::race_of(race.noun, female),
                Locale::En => race.noun.to_string(),
            };
            let text = phrase!("%s%s, level %s %s%s", actually, title, level, gender, noun);
            return en.you_are(text, "");
        }
        let adj = match loc {
            Locale::En => race.adjective.to_string(),
            Locale::Uk => Messages::race_of(race.noun, female),
        };
        let name = self.enl_role(female);
        let text = "%s%s, a level %s %s%s %s";
        let text = phrase!(text, actually, title, level, gender, adj, name);
        en.you_are(text, "");
    }

    /// Her alignment and her god, whom the other two oppose. The adverb tells
    /// a helm's change from a conversion.
    // C: part of insight.c background_enlightenment
    fn enl_gods(&self, en: &mut Enlightenment) {
        let own = self.hero_alignment();
        let base = self.gods.ualignbase;
        let atheist = self.conducts.gnostic == 0 && self.scheduler.turn > 1000;
        let adverb = match en.past {
            _ if own == base[A_CURRENT] && own == base[A_ORIGINAL] => match atheist {
                true => "nominally ",
                false => "",
            },
            false if own != base[A_CURRENT] => "currently ",
            true if own != base[A_CURRENT] => "temporarily ",
            false => "now ",
            true => "belatedly ",
        };
        let female = self.hero_female();
        let (adverb, god) = (self.enl_word(adverb), self.enl_god(own, Case::Genitive));
        let mission = match en.past {
            false => " You are %s, %son a mission for %s",
            true => " You were %s, %son a mission for %s",
        };
        en.plain(phrase!(mission, self.enl_aligned(own, female), adverb, god));
        let others = [Alignment::Lawful, Alignment::Neutral, Alignment::Chaotic];
        let mut others = others.into_iter().filter(|a| *a != own);
        let (Some(a), Some(b)) = (others.next(), others.next()) else {
            return;
        };
        let opposed = match (en.past, self.enl_goddess(own)) {
            (false, false) => " who is opposed by %s (%s) and %s (%s).",
            (true, false) => " who was opposed by %s (%s) and %s (%s).",
            (false, true) => " she who is opposed by %s (%s) and %s (%s).",
            (true, true) => " she who was opposed by %s (%s) and %s (%s).",
        };
        let [god_a, god_b] = [a, b].map(|a| self.enl_god(a, Case::Nominative));
        let [word_a, word_b] = [a, b].map(|a| self.enl_aligned(a, self.enl_goddess(a)));
        en.plain(phrase!(opposed, god_a, word_a, god_b, word_b));
    }

    /// Is the god of `align` one a Ukrainian line calls "she".
    fn enl_goddess(&self, align: Alignment) -> bool {
        self.locale == Locale::Uk && Messages::is_goddess(&self.align_gname(Some(align)))
    }

    /// The word of `align`, as it agrees with a woman where one is meant.
    fn enl_aligned(&self, align: Alignment, woman: bool) -> String {
        let word = self.enl_word(align_str(align));
        match self.locale == Locale::Uk && woman {
            true => Messages::of_a_woman(word),
            false => word.to_string(),
        }
    }

    /// What she began as, if that has changed.
    // C: part of insight.c background_enlightenment
    fn enl_started_out(&self, en: &mut Enlightenment) {
        let [current, original] = [A_CURRENT, A_ORIGINAL].map(|i| self.gods.ualignbase[i]);
        if self.hero_alignment() != current {
            let word = self.enl_aligned(current, self.hero_female());
            en.you_are(phrase!("actually %s", word), "");
        }
        let began = self.progress.history.started_female;
        let difgend = self.innate_female() != began;
        let gender = self.enl_word(gender_adj(began).trim_end());
        let align = self.enl_aligned(original, self.hero_female());
        match (difgend, current != original) {
            (true, true) => en.plain(phrase!(" You started out %s and %s.", gender, align)),
            (true, false) => en.plain(phrase!(" You started out %s.", gender)),
            (false, true) => en.plain(phrase!(" You started out %s.", align)),
            (false, false) => {}
        }
    }

    // C: part of insight.c background_enlightenment
    fn enl_hand(&self, en: &mut Enlightenment) {
        let handed = match (self.is_handed(), self.lefty()) {
            (true, false) => "right-handed",
            (true, true) => "left-handed",
            (false, false) => "normally right-handed",
            (false, true) => "normally left-handed",
        };
        en.you_are(handed, "");
    }

    /// The dungeon and the level she is on.
    // C: part of insight.c background_enlightenment
    fn enl_place(&self, en: &mut Enlightenment) {
        let loc = self.locale;
        if let Some(level) = self.ending.outside {
            // C: teleport.c level_tele, `u.uz` of her death in heaven or on the surface
            let place = phrase!("in %s, on level %s", self.enl_dungeon(0), level);
            return en.you_are(place, "");
        }
        if self.in_endgame() {
            let indx = self.observable_depth();
            let name = Messages::endgame_level_name(indx, loc);
            // the four planes below the Astral one
            let text = match (-4..=-1).contains(&indx) {
                true => "in the endgame, on the Elemental %s",
                false => "in the endgame, on the %s",
            };
            return en.you_are(phrase!(text, name), "");
        }
        let dname = Messages::dungeon_name(self.current_branch as i32, loc);
        if self.at_level(self.dungeon.topology.knox_level) {
            return en.you_are(phrase!("on the %s level", dname), "");
        }
        let dname = self.enl_dungeon(self.current_branch as i32);
        let bigroom = self.at_level(self.dungeon.topology.bigroom_level);
        let text = if self.is_rogue_level() {
            "in %s, on level %s, a primitive area"
        } else if bigroom && !self.blind() {
            "in %s, on level %s, a very big room"
        } else {
            "in %s, on level %s"
        };
        en.you_are(phrase!(text, dname, self.shown_level()), "");
    }

    /// The name of the dungeon `dnum` within a sentence.
    // C: part of insight.c background_enlightenment
    fn enl_dungeon(&self, dnum: i32) -> String {
        if self.locale == Locale::Uk {
            return Messages::dungeon_name_in(dnum).into();
        }
        let dname = Messages::dungeon_name(dnum, self.locale);
        match dname.strip_prefix("The ") {
            Some(rest) => format!("the {rest}"),
            None => dname.to_string(),
        }
    }

    /// How long she has been here, the hour, the moon and an unlucky day.
    // C: part of insight.c background_enlightenment
    fn enl_time(&self, mode: Mode, en: &mut Enlightenment) {
        let moves = self.scheduler.turn as i64;
        if moves <= 1 {
            en.you_have("just started your adventure", "");
        } else {
            let turns = counted(moves, "turn", false, self.locale);
            // the same for current and final: "entered" is unconditional
            let text = phrase!("the dungeon %s ago", turns);
            en.msg("You ", "entered ", "entered ", text, "");
        }
        if self.midnight() {
            en.msg("It ", "is ", "was ", "the midnight hour", "");
        } else if self.night() {
            en.msg("It ", "is ", "was ", "nighttime", "");
        }
        let moon = match (self.clock.full_moon(), self.clock.new_moon(), en.past) {
            (true, _, false) => Some("a full moon in effect"),
            (true, _, true) => Some("a full moon in effect when your adventure ended"),
            (_, true, false) => Some("a new moon in effect"),
            (_, true, true) => Some("a new moon in effect when your adventure ended"),
            _ => None,
        };
        if let Some(moon) = moon {
            en.msg("There ", "is ", "was ", moon, "");
        }
        if self.clock.friday13 {
            en.plain(match mode.fin {
                Final::InProgress => " Bad things can happen on Friday the 13th.",
                Final::OverAlive => " Bad things could have happened on Friday the 13th.",
                Final::OverDead => " Bad things happened on Friday the 13th.",
            });
        }
    }

    // C: part of insight.c background_enlightenment
    fn enl_experience(&self, mode: Mode, en: &mut Enlightenment) {
        let exp = self.progress.exp;
        let ulvl = self.hero_level();
        let points = counted(exp as i64, "experience point", false, self.locale);
        if ulvl >= 30 || !(mode.fin.over() || self.wizard()) {
            return en.you_have(phrase!("%s", points), "");
        }
        let delta = newuexp(ulvl) as i64 - exp as i64;
        let more = self.enl_word(if exp > 0 { "more " } else { "" });
        let were = match (en.past, delta) {
            (false, _) => "",
            (true, 1) => "was ",
            (true, _) => "were ",
        };
        let to = self.enl_word(if ulvl < 18 { "to attain" } else { "for" });
        let were = self.enl_word(were);
        let text = "%s, %s %s%sneeded %s level %s";
        en.you_have(phrase!(text, points, delta, more, were, to, ulvl + 1), "");
    }
}

impl SimulationWorld {
    /// C `observable_depth(&u.uz)`: the elemental planes keep the order of
    /// their depths.
    // C: topten.c observable_depth
    fn observable_depth(&self) -> i32 {
        self.cur_depth()
    }
}
