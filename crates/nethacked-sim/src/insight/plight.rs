//! The status of a hero: what holds, hampers and burdens her, and what she
//! wears.

use nethacked_core::inventory::EncumbranceTier;
use nethacked_core::nutrition::HungerState;
use nethacked_data::mondata::digests;
use nethacked_data::props::intrinsic::TIMEOUT;
use nethacked_data::{Prop, WornMask};
use nethacked_i18n::grammar::{an, s_suffix, the};
use nethacked_i18n::monnam::a_monnam;
use nethacked_i18n::{capitalize_first, phrase, Phrase, WoundedLeg};
use nethacked_types::{ActorId, Buc, Locale};

use super::page::Mode;
use super::status::paren;
use super::Enlightenment;
use crate::sight::UTrapType;
use crate::trap::parts::{mbodypart, Part};
use crate::trap::pits::xytodir;
use crate::world::SimulationWorld;

/// C `dxdy_to_dist_descr(dx, dy, TRUE)`: "here", "northwest" or "2north,3east".
// C: getpos.c dxdy_to_dist_descr
fn dxdy_to_dist_descr(dx: i32, dy: i32, word: impl Fn(&'static str) -> String) -> String {
    let ns = if dy > 0 { "south" } else { "north" };
    let ew = if dx > 0 { "east" } else { "west" };
    if dx == 0 && dy == 0 {
        return word("here");
    }
    if xytodir(dx, dy).is_some() {
        // explicit direction; 'one step' is implicit
        return word(match (dx, dy) {
            (0, _) => ns,
            (_, 0) => ew,
            (1.., 1..) => "southeast",
            (1.., _) => "northeast",
            (_, 1..) => "southwest",
            _ => "northwest",
        });
    }
    let part = |d: i32, dir| (d != 0).then(|| format!("{}{}", d.abs(), word(dir)));
    let parts: Vec<String> = [part(dy, ns), part(dx, ew)].into_iter().flatten().collect();
    parts.join(",")
}

impl SimulationWorld {
    /// External troubles: a ball, a trap, a monster, a cursed saddle.
    // C: part of insight.c status_enlightenment
    pub(super) fn enl_bonds(&mut self, mode: Mode, steed: Option<&str>, en: &mut Enlightenment) {
        if let Some(uball) = self.worn.uball.filter(|_| self.punished()) {
            let ball = self.ansimpleoname(uball);
            en.you_are(phrase!("chained to %s", ball), "");
        }
        if self.plight.utrap != 0 {
            let anchored = self.plight.utraptype == UTrapType::BuriedBall;
            let predicament = self.trap_predicament(mode.fin.over(), self.wizard());
            // not `Riding' here
            match (self.usteed().is_some(), anchored) {
                (false, _) => en.you_are(predicament, ""),
                (true, true) => {
                    let who = phrase!("You and %s ", steed.unwrap_or_default());
                    en.msg(who, "are ", "were ", predicament, "");
                }
                (true, false) => {
                    let who = capitalize_first(steed.unwrap_or_default());
                    en.msg(phrase!("%s ", who), "is ", "was ", predicament, "");
                }
            }
        }
        if let Some(ustuck) = self.plight.ustuck {
            self.enl_holder(ustuck, en);
        }
        let saddle = self.usteed().filter(|_| steed.is_some());
        let saddle = saddle.and_then(|s| self.which_armor(s, WornMask::W_SADDLE));
        if let (Some(saddle), Some(steed)) = (saddle, steed) {
            if self.arena.items[saddle].buc == Buc::Cursed {
                let whose = match self.locale {
                    Locale::En => s_suffix(steed),
                    Locale::Uk => steed.to_string(),
                };
                let what = self.simpleonames(saddle);
                en.you_are(phrase!("stuck to %s %s", whose, what), "");
            }
        }
    }

    /// What holds her by the feet (C `u.utraptype`); the caller has seen
    /// `u.utrap`.
    // C: insight.c trap_predicament
    pub(crate) fn trap_predicament(&mut self, fin: bool, wizxtra: bool) -> Phrase {
        let here = self.hero_coord();
        // an escape attempt counter rather than a turn timer
        let extra = match wizxtra {
            true => format!(" {{{}}}", self.plight.utrap),
            false => String::new(),
        };
        match self.plight.utraptype {
            UTrapType::BuriedBall => phrase!("tethered to something buried%s", extra),
            UTrapType::Lava => {
                let lava = self.enl_word("lava");
                let liquid = match fin {
                    true => lava.into(),
                    false => self.hliquid("lava").pick(lava, self.locale),
                };
                phrase!("sinking into %s%s", liquid, extra)
            }
            UTrapType::InFloor => {
                let surface = self.surface(here);
                let what = match self.locale {
                    Locale::En => the(surface),
                    Locale::Uk => self.enl_word(surface).to_string(),
                };
                phrase!("stuck in %s%s", what, extra)
            }
            _ => match self.trap_at(here) {
                Some(kind) => {
                    let name = self.trapname(kind);
                    let what = match self.locale {
                        Locale::En => an(&name),
                        Locale::Uk => nethacked_i18n::t_explain(&name, Locale::Uk),
                    };
                    phrase!("trapped in %s%s", what, extra)
                }
                None => phrase!("trapped%s", extra), // should never be
            },
        }
    }

    /// The monster that has swallowed her, holds her or is held by her.
    // C: part of insight.c status_enlightenment
    fn enl_holder(&mut self, ustuck: ActorId, en: &mut Enlightenment) {
        let view = self.monster_view(ustuck);
        let mut heldmon = a_monnam(&view, self.locale);
        // x_monnam says "it" of what she does not make out; asked again, it
        // would imagine another name
        let known = view.spotted || view.steed || view.engulfer || view.game_over;
        // typed: C tells a monster that is named "it" from one not seen (insight.c)
        if !known && view.given_name.as_deref() != Some("it") {
            heldmon = self.enl_word("an unseen creature").to_string();
        }
        if !self.plight.uswallow {
            let at = self.arena.actors[ustuck].coord;
            let here = self.hero_coord();
            let (dx, dy) = (at.x as i32 - here.x as i32, at.y as i32 - here.y as i32);
            let word = |w: &'static str| self.enl_word(w).to_string();
            let dist = dxdy_to_dist_descr(dx, dy, word);
            let text = match self.hero.upolyd() && self.hero_sticks() {
                true => "holding %s (%s)",
                false => "held by %s (%s)",
            };
            return en.you_are(phrase!(text, heldmon, dist), "");
        }
        // what digests does so by engulfing: C's `digests` and its
        // dmgtype(AD_DGST) are of the same species
        let swallowed = self.mdat(ustuck).is_some_and(digests);
        let left = self.plight.uswldtim;
        // death via digestion is known by u.uswldtim having come to 0
        let text = match (swallowed, en.past) {
            (false, _) => "engulfed by %s%s",
            (true, false) => "swallowed by %s and are being digested%s",
            (true, true) if left == 0 => "swallowed by %s and got totally digested%s",
            (true, true) => "swallowed by %s and were being digested%s",
        };
        en.you_are(phrase!(text, heldmon, paren(self.wizard(), left)), "");
    }

    /// Her legs, her fingers and what worn things do to her.
    // C: part of insight.c status_enlightenment
    pub(super) fn enl_limbs(&mut self, mode: Mode, steed: Option<&str>, en: &mut Enlightenment) {
        let wizard = self.wizard();
        if self.wounded_legs() {
            // the wounded legs are the steed's when mounted, not `Riding'
            // here; we only report them in wizard mode
            let usteed = self.usteed();
            let bp = match usteed.and_then(|s| self.mdat(s)) {
                Some(ptr) => mbodypart(ptr, Part::Leg),
                None => self.body_part(self.player_id, Part::Leg),
            };
            let (text, bp) = match self.wounded_side() {
                WoundedLeg::Both => ("wounded %s", self.enl_plural(bp)),
                WoundedLeg::Left => ("a wounded left %s", self.enl_word(bp).to_string()),
                _ => ("a wounded right %s", self.enl_word(bp).to_string()),
            };
            let text = phrase!(text, bp);
            match (usteed, steed) {
                (None, _) => en.you_have(text, ""),
                (Some(_), Some(steed)) if wizard => {
                    let who = phrase!("%s", capitalize_first(steed));
                    en.msg(who, " has ", " had ", text, "");
                }
                _ => {}
            }
        }
        if self.glib() {
            let left = self.uprop(Prop::Glib).intrinsic & TIMEOUT;
            let what = self.fingers_or_gloves();
            let what = self.enl_word(&what);
            en.you_have(phrase!("slippery %s%s", what, paren(wizard, left)), "");
        }
        if self.fumbling() && (mode.magic || self.cause_known(Prop::Fumbling)) {
            let from = self.from_what(Prop::Fumbling);
            en.msg("You ", "fumble", "fumbled", "", &from);
        }
        if self.sleepy() && (mode.magic || self.cause_known(Prop::Sleepy)) {
            let left = self.uprop(Prop::Sleepy).intrinsic & TIMEOUT;
            let from = self.from_what(Prop::Sleepy) + &paren(wizard, left);
            en.msg("You ", "fall", "fell", " asleep uncontrollably", &from);
        }
        if self.hunger() && (mode.magic || self.cause_known(Prop::Hunger)) {
            let from = self.from_what(Prop::Hunger);
            en.msg("You ", "hunger", "hungered", " rapidly", &from);
        }
    }

    /// Hunger and encumbrance, told even where neither troubles her.
    // C: part of insight.c status_enlightenment
    pub(super) fn enl_burdens(&mut self, en: &mut Enlightenment) {
        let wizard = self.wizard();
        let amount = |n: i64| match wizard {
            true => format!(" <{n}>"),
            false => String::new(),
        };
        let hunger = match self.uhs {
            HungerState::Satiated => "satiated%s",
            HungerState::Normal => "not hungry%s",
            HungerState::Hungry => "hungry%s",
            HungerState::Weak => "weak from severe hunger%s",
            HungerState::Fainting => "fainting due to starvation%s",
            HungerState::Fainted => "fainted due to starvation%s",
            HungerState::Starved => "starved%s",
        };
        let left = amount(self.player_nutrition.into());
        en.you_are(phrase!(hunger, left), "");
        let burden = match (self.hero_encumbrance(), en.past) {
            (EncumbranceTier::Unencumbered, _) => "unencumbered%s",
            (EncumbranceTier::Burdened, false) => "burdened%s; movement is slightly slowed",
            (EncumbranceTier::Burdened, true) => "burdened%s; movement was slightly slowed",
            (EncumbranceTier::Stressed, false) => "stressed%s; movement is moderately slowed",
            (EncumbranceTier::Stressed, true) => "stressed%s; movement was moderately slowed",
            (EncumbranceTier::Strained, false) => "strained%s; movement is very slowed",
            (EncumbranceTier::Strained, true) => "strained%s; movement was very slowed",
            (EncumbranceTier::Overtaxed, false) => "overtaxed%s; movement is extremely slowed",
            (EncumbranceTier::Overtaxed, true) => "overtaxed%s; movement was extremely slowed",
            (EncumbranceTier::Overloaded, false) => "overloaded%s; movement is not possible",
            (EncumbranceTier::Overloaded, true) => "overloaded%s; movement was not possible",
        };
        let weight = amount(self.inv_weight());
        en.you_are(phrase!(burden, weight), "");
    }

    /// The monk's penalty for a suit, too blatant to be only for magic, and
    /// a hero without any armor.
    // C: part of insight.c status_enlightenment
    pub(super) fn enl_dress(&mut self, mode: Mode, en: &mut Enlightenment) {
        let w = &self.worn;
        let armor = [w.uarm, w.uarmu, w.uarmc, w.uarms, w.uarmg, w.uarmf, w.uarmh];
        if let Some(uarm) = w.uarm.filter(|_| self.enl_tux_penalty()) {
            let penalty = -self.role_spells().spelarmr;
            let penalty = self.enlght_combatinc("to hit", penalty, mode.fin);
            let suit = self.enl_word(self.suit_simple_name(uarm));
            en.you_have(phrase!("%s due to your %s", penalty, suit), "");
        }
        if armor.iter().all(Option::is_none) {
            match self.progress.history.roleplay.nudist {
                true => en.msg("You ", "do", "did", " not wear any armor", ""),
                false => en.you_are("not wearing any armor", ""),
            }
        }
    }

    /// C `iflags.tux_penalty && !Upolyd`.
    pub(super) fn enl_tux_penalty(&self) -> bool {
        self.progress.history.tux_penalty && !self.hero.upolyd()
    }

    /// A bonus or a penalty "to hit", to "damage" or to "defense".
    // C: insight.c enlght_combatinc
    pub(super) fn enlght_combatinc(
        &self,
        inctyp: &'static str,
        incamt: i32,
        fin: super::Final,
    ) -> String {
        // a protection is typically larger than the others: a third less, to
        // stretch the ranges
        let absamt = match inctyp {
            "defense" => incamt.abs() * 2 / 3,
            _ => incamt.abs(),
        };
        let modif = self.enl_word(match absamt {
            _ if incamt == 0 => "no",
            ..=3 => "a small",
            4..=6 => "a moderate",
            7..=12 => "a large",
            _ => "a huge",
        });
        let bonus = self.enl_word(if incamt >= 0 { "bonus" } else { "penalty" });
        let what = self.enl_word(inctyp);
        let amount = match fin.over() || self.wizard() {
            true => format!(" ({incamt:+})"),
            false => String::new(),
        };
        match (self.locale, inctyp) {
            // "bonus to hit" but "damage bonus"
            (Locale::En, "damage" | "defense") => format!("{modif} {what} {bonus}{amount}"),
            _ => format!("{modif} {bonus} {what}{amount}"),
        }
    }
}
