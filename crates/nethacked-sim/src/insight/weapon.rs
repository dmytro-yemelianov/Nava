//! The status of a hero: what she wields, and how well.

use nethacked_core::skills::can_advance;
use nethacked_i18n::grammar::{an, makeplural};
use nethacked_i18n::{phrase, EmptyHands, Messages};
use nethacked_types::{Locale, Skill, SkillLevel};

use super::page::Mode;
use super::Enlightenment;
use crate::weapon::{is_ammo, weapon_type};
use crate::world::SimulationWorld;
use nethacked_data::ItemKindId as K;

/// A skill of the weapon she wields, or of two weapons.
struct Known {
    skill: Skill,
    level: SkillLevel,
    name: &'static str,
    /// C's `sklvlbuf`: "no", "basic".
    word: String,
}

impl Known {
    /// C `hav`: "you have basic skill with", not "you are skilled in".
    fn hav(&self) -> bool {
        !matches!(self.level, SkillLevel::Unskilled | SkillLevel::Skilled)
    }

    fn restricted(&self) -> bool {
        self.level == SkillLevel::Restricted
    }
}

impl SimulationWorld {
    // C: insight.c weapon_insight
    pub(super) fn weapon_insight(&mut self, _mode: Mode, en: &mut Enlightenment) {
        self.enl_wielded(en);
        let uwep = self.uwep().and_then(|w| self.weapon_obj(w));
        let ammo = uwep.as_ref().is_some_and(|w| is_ammo(w.class, w.skill));
        // bare hands have a skill too
        let wtype = match &uwep {
            Some(w) => weapon_type(Some(w)),
            None => Some(Skill::BareHanded),
        };
        let Some(wtype) = wtype.filter(|_| !ammo) else {
            return;
        };
        let first = self.enl_known(wtype);
        if self.worn.twoweap {
            return self.enl_two_weapons(first, en);
        }
        let text = match (can_advance(&self.hero.skills, wtype), en.past, first.hav()) {
            (false, _, true) => "%s skill with %s",
            (false, _, false) => "%s in %s",
            (true, false, true) => "%s skill with %s and can enhance that",
            (true, false, false) => "%s in %s and can enhance that",
            (true, true, true) => "%s skill with %s and could have enhanced that",
            (true, true, false) => "%s in %s and could have enhanced that",
        };
        tell(&first, phrase!(text, first.word, first.name), en);
    }

    /// Most weapons by their skill class, so a katana is a long sword, and
    /// any other thing by the class of the object.
    // C: part of insight.c weapon_insight
    fn enl_wielded(&self, en: &mut Enlightenment) {
        let Some((uwep, obj)) = self.uwep().and_then(|w| Some((w, self.weapon_obj(w)?))) else {
            return en.you_are(
                match self.empty_handed() {
                    EmptyHands::Gloved => "empty handed",
                    EmptyHands::Bare => "bare handed",
                    EmptyHands::Nothing => "not wielding anything",
                },
                "",
            );
        };
        if self.worn.twoweap {
            return en.you_are("wielding two weapons at once", "");
        }
        let descr = self.weapon_descr(&obj);
        let what = if obj.otyp == Some(K::SHIELD_OF_REFLECTION) {
            self.armor_simple_name(uwep) // silver|smooth shield
        } else if self.is_wet_towel(uwep) {
            "wet towel"
        } else {
            &descr
        };
        if self.locale == Locale::Uk {
            return en.you_are(phrase!("wielding %s", Messages::wielded_uk(what)), "");
        }
        // typed: C tells a class of no article by its name
        if ["armor", "food", "venom"].contains(&what) {
            en.you_are(phrase!("wielding some %s", what), "");
        } else if obj.quan == 1 {
            en.you_are(phrase!("wielding %s", an(what)), "");
        } else {
            en.you_are(phrase!("wielding %s", makeplural(what)), "");
        }
    }

    /// C `skill_name`, `P_SKILL` and `skill_level_name` of `skill`.
    fn enl_known(&self, skill: Skill) -> Known {
        let level = self.hero.skills.level(skill);
        let word = match level {
            SkillLevel::Restricted => self.enl_word("no").to_string(),
            _ => Messages::skill_level_name(level, self.locale).to_lowercase(),
        };
        Known {
            skill,
            level,
            name: Messages::skill_name(skill, self.martial_bonus(), self.locale),
            word,
        }
    }

    /// A weapon in each hand: the lower of its skill and that in two weapons
    /// limits the other.
    // C: part of insight.c weapon_insight
    fn enl_two_weapons(&self, first: Known, en: &mut Enlightenment) {
        let mut two = self.enl_known(Skill::TwoWeaponCombat);
        if two.restricted() {
            // a form of many weapon attacks; restricted is the same as
            // unskilled as far as bonus or penalty goes
            two.level = SkillLevel::Unskilled;
            two.word = self.enl_word("restricted").to_string();
        }
        limits(&first, &two, false, en);
        let uswapwep = self.uswapwep().and_then(|w| self.weapon_obj(w));
        let second = weapon_type(uswapwep.as_ref());
        // skipped if it would be the same comparison
        let second = second
            .filter(|s| *s != first.skill)
            .map(|s| self.enl_known(s));
        if let Some(second) = &second {
            let same = two.level.cmp(&first.level) == two.level.cmp(&second.level);
            limits(second, &two, same, en);
        }
        self.enl_can_enhance(&first, second.as_ref(), en);
    }

    /// What of the three could be enhanced now, each taken for itself.
    // C: part of insight.c weapon_insight
    fn enl_can_enhance(&self, first: &Known, second: Option<&Known>, en: &mut Enlightenment) {
        let can = |s| can_advance(&self.hero.skills, s);
        let mut names = Vec::new();
        for known in [Some(first), second].into_iter().flatten() {
            if can(known.skill) {
                names.push(known.name);
            }
        }
        if can(Skill::TwoWeaponCombat) {
            names.push(self.enl_word("two weapons"));
        }
        let with = match names[..] {
            [] => return,
            [a] => phrase!(" skill with %s", a),
            [a, b] => phrase!(" skills with %s and also with %s", a, b),
            [a, b, c, ..] => phrase!(" skills with %s, %s, and %s", a, b, c),
        };
        en.msg("You ", "can enhance", "could have enhanced", with, "");
    }
}

/// "You have basic skill with" or "you are skilled in".
fn tell(known: &Known, text: nethacked_i18n::Phrase, en: &mut Enlightenment) {
    match known.hav() {
        true => en.you_have(text, ""),
        false => en.you_are(text, ""),
    }
}

/// Which of the skills `known` and `two` limits the other; `also` when the
/// weapon of the other hand came out alike.
// C: part of insight.c weapon_insight
fn limits(known: &Known, two: &Known, also: bool, en: &mut Enlightenment) {
    use std::cmp::Ordering::*;
    match two.level.cmp(&known.level) {
        Less => {
            let text = match also {
                false => " limited by being %s with two weapons",
                true => " also limited by being %s with two weapons",
            };
            let whose = phrase!("Your skill in %s ", known.name);
            en.msg(whose, "is", "was", phrase!(text, two.word), "");
        }
        Greater => {
            let text = match (known.restricted(), also) {
                (true, false) => phrase!(" limited by having no skill with %s", known.name),
                (true, true) => phrase!(" also limited by having no skill with %s", known.name),
                (false, false) => phrase!(" limited by being %s with %s", known.word, known.name),
                (false, true) => {
                    phrase!(" also limited by being %s with %s", known.word, known.name)
                }
            };
            en.msg("Your two weapon skill ", "is", "was", text, "");
        }
        Equal => {
            let text = match known.hav() {
                true => "%s skill with %s and two weapons",
                false => "%s in %s and two weapons",
            };
            let text = phrase!(text, known.word, known.name);
            match (also, known.hav()) {
                (false, _) => tell(known, text, en),
                (true, true) => en.msg("You also ", "have ", "had ", text, ""),
                (true, false) => en.msg("You also ", "are ", "were ", text, ""),
            }
        }
    }
}
