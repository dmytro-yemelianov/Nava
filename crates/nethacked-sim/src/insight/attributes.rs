//! What a hero can and is, as magic shows it: resistances and senses.

use nethacked_data::mflags::{M2_DEMON, M2_ELF, M2_ORC};
use nethacked_data::props::intrinsic::{FROMOUTSIDE, TIMEOUT};
use nethacked_data::{ItemKindId as K, Prop};
use nethacked_i18n::imagined::Case;
use nethacked_i18n::{ordin, phrase};
use nethacked_types::DamageType;

use super::page::{Final, Mode};
use super::status::paren;
use super::Enlightenment;
use crate::events::GameEvent;
use crate::world::SimulationWorld;

/// C `hofe_titles[]`.
const HOFE_TITLES: [&str; 3] = [
    "the Hand of Elbereth",
    "the Envoy of Balance",
    "the Glory of Arioch",
];

/// C `piousness(TRUE, "aligned")` of an alignment `record`: "you are" up to
/// 0, "you have" below it.
// C: insight.c piousness
fn piousness(record: i32) -> &'static str {
    match record {
        20.. => "piously aligned",
        14.. => "devoutly aligned",
        9.. => "fervently aligned",
        4.. => "stridently aligned",
        3 => "aligned",
        1.. => "haltingly aligned",
        0 => "nominally aligned",
        -3.. => "strayed",
        -8.. => "sinned",
        _ => "transgressed",
    }
}

impl SimulationWorld {
    // C: insight.c attributes_enlightenment
    pub(super) fn attributes_enlightenment(
        &mut self,
        mode: Mode,
        en: &mut Enlightenment,
        events: &mut Vec<GameEvent>,
    ) {
        en.out("");
        en.plain(match en.past {
            false => "Attributes:",
            true => "Final Attributes:",
        });
        self.enl_faith(en);
        self.enl_resistances(en);
        self.enl_health(en);
        self.enl_sight(en);
        self.enl_warnings(en);
        self.enl_senses(en);
        self.enl_appearance(en);
        self.enl_transport(en);
        self.enl_elements(en);
        self.enl_combat(mode, en);
        self.enl_guard(mode, en);
        self.enl_changes(en);
        self.enl_shapes(mode, en);
        self.enl_quickness(en);
        self.enl_luck(en);
        self.enl_prayer(mode, en, events);
        // the lines of the named fruits are for the DEBUGFILES of a debug build
        self.enl_deaths(mode, en);
    }

    /// `You_are(attr)` with where `prop` comes from, if `has`.
    pub(super) fn enl_is(
        &mut self,
        has: bool,
        attr: &'static str,
        prop: Prop,
        en: &mut Enlightenment,
    ) {
        if has {
            let from = self.from_what(prop);
            en.you_are(attr, &from);
        }
    }

    /// `you_have(attr)` with where `prop` comes from, if `has`.
    pub(super) fn enl_has(
        &mut self,
        has: bool,
        attr: &'static str,
        prop: Prop,
        en: &mut Enlightenment,
    ) {
        if has {
            let from = self.from_what(prop);
            en.you_have(attr, &from);
        }
    }

    /// `you_can(attr)` with where `prop` comes from, if `has`.
    pub(super) fn enl_able(
        &mut self,
        has: bool,
        attr: &'static str,
        prop: Prop,
        en: &mut Enlightenment,
    ) {
        if has {
            let from = self.from_what(prop);
            en.you_can(attr, &from);
        }
    }

    // C: part of insight.c attributes_enlightenment
    fn enl_faith(&self, en: &mut Enlightenment) {
        let hand = usize::from(self.plight.uevent.uhand_of_elbereth);
        if let Some(title) = hand.checked_sub(1).and_then(|i| HOFE_TITLES.get(i)) {
            en.you_are(*title, "");
        }
        let record = self.alignment_record;
        match record >= 0 {
            true => en.you_are(piousness(record), ""),
            false => en.you_have(piousness(record), ""),
        }
        if self.wizard() {
            en.msg("Your alignment ", "is", "was", phrase!(" %s", record), "");
        }
    }

    /// "Your items are protected from fire by your cloak."
    // C: insight.c item_resistance_message
    fn item_resistance_message(
        &self,
        adtyp: DamageType,
        prot_message: &'static str,
        en: &mut Enlightenment,
    ) {
        let what = match self.u_adtyp_resistance_obj(adtyp) {
            0 => return,
            ..99 => ("are somewhat", "were somewhat"),
            _ => ("are", "were"),
        };
        en.msg(
            "Your items ",
            what.0,
            what.1,
            prot_message,
            &self.item_what(adtyp),
        );
    }

    /// Resistances to troubles that harm the pack too.
    // C: part of insight.c attributes_enlightenment
    fn enl_resistances(&mut self, en: &mut Enlightenment) {
        let invulnerable = self.uprop(Prop::Invulnerable).intrinsic != 0;
        self.enl_is(invulnerable, "invulnerable", Prop::Invulnerable, en);
        self.enl_is(self.antimagic(), "magic-protected", Prop::Antimagic, en);
        self.enl_is(self.fire_resistance(), "fire resistant", Prop::FireRes, en);
        self.item_resistance_message(DamageType::Fire, " protected from fire", en);
        self.enl_is(self.cold_resistance(), "cold resistant", Prop::ColdRes, en);
        self.item_resistance_message(DamageType::Cold, " protected from cold", en);
        let asleep = self.sleep_resistance();
        self.enl_is(asleep, "sleep resistant", Prop::SleepRes, en);
        let disint = self.disint_resistance();
        self.enl_is(disint, "disintegration resistant", Prop::DisintRes, en);
        let what = " protected from disintegration";
        self.item_resistance_message(DamageType::Disintegrate, what, en);
        let shock = self.shock_resistance();
        self.enl_is(shock, "shock resistant", Prop::ShockRes, en);
        let what = " protected from electric shocks";
        self.item_resistance_message(DamageType::Elec, what, en);
        let poison = self.poison_resistance();
        self.enl_is(poison, "poison resistant", Prop::PoisonRes, en);
        let acid = match self.temp_resist(Prop::AcidRes) {
            0 => "acid resistant",
            _ => "temporarily acid resistant",
        };
        self.enl_is(self.acid_resistance(), acid, Prop::AcidRes, en);
        self.item_resistance_message(DamageType::Acid, " protected from acid", en);
    }

    // C: part of insight.c attributes_enlightenment
    fn enl_health(&mut self, en: &mut Enlightenment) {
        let drain = self.drain_resistance();
        self.enl_is(drain, "level-drain resistant", Prop::DrainRes, en);
        let sick = self.sick_resistance();
        self.enl_is(sick, "immune to sickness", Prop::SickRes, en);
        let stone = match self.temp_resist(Prop::StoneRes) {
            0 => "petrification resistant",
            _ => "temporarily petrification resistant",
        };
        self.enl_is(self.stone_resistance(), stone, Prop::StoneRes, en);
        if self.halluc_resistance() {
            let from = self.from_what(Prop::HallucRes);
            en.msg("You ", "resist", "resisted", " hallucinations", &from);
        }
        if self.hero.uedibility {
            en.you_can("recognize detrimental food", "");
        }
    }

    /// Vision.
    // C: part of insight.c attributes_enlightenment
    fn enl_sight(&mut self, en: &mut Enlightenment) {
        let blinded = self.uprop(Prop::Blinded);
        let timed = self.hero.afflictions.transient.blinded > 0;
        if (blinded.intrinsic != 0 || timed || blinded.extrinsic != 0) && blinded.blocked != 0 {
            // blind with blindness blocked: Eyes of the Overworld
            let by = self.what_blocks(Prop::Blinded);
            en.you_can("see", &self.because(" because of %s", by));
        }
        // skipped if no eyes or blindfolded
        let light = self.h_or_e(Prop::BlndRes) && !self.blind();
        let text = "not subject to light-induced blindness";
        self.enl_is(light, text, Prop::BlndRes, en);
        if self.see_invisible() {
            if !self.blind() {
                let from = self.from_what(Prop::SeeInvis);
                en.msg("You ", "see", "saw", " invisible", &from);
            } else if blinded.intrinsic & FROMOUTSIDE == 0 {
                let when = " invisible when not blind";
                en.msg("You ", "will see", "would have seen", when, "");
            } else {
                let when = " invisible if not blind";
                en.msg("You ", "would see", "would have seen", when, "");
            }
        }
        self.enl_is(self.blind_telepat(), "telepathic", Prop::Telepat, en);
        self.enl_is(self.warning(), "warned", Prop::Warning, en);
    }

    /// The kinds of monster she is aware of.
    // C: part of insight.c attributes_enlightenment
    fn enl_warnings(&mut self, en: &mut Enlightenment) {
        let warned = self.h_or_e(Prop::WarnOfMon);
        let kinds = self.moveloop.glow.warntype_obj as u32;
        if warned && kinds != 0 {
            let whom = if kinds & M2_ORC != 0 {
                "aware of the presence of orcs"
            } else if kinds & M2_ELF != 0 {
                "aware of the presence of elves"
            } else if kinds & M2_DEMON != 0 {
                "aware of the presence of demons"
            } else {
                "aware of the presence of something"
            };
            self.enl_is(true, whom, Prop::WarnOfMon, en);
        }
        if warned && self.warned_polyd() {
            // of the kinds C has words for, a form is aware only of these two
            en.you_are("aware of the presence of humans and elves", "");
        }
        if let Some(species) = self.warned_species().filter(|_| warned) {
            let name = self.species_def(species).map(|d| d.name.clone());
            let whom = self.enl_plural(&name.unwrap_or_default());
            let from = self.from_what(Prop::WarnOfMon);
            en.you_are(phrase!("aware of the presence of %s", whom), &from);
        }
        let undead = self.uprop(Prop::WarnUndead).intrinsic != 0;
        self.enl_is(undead, "warned of undead", Prop::WarnUndead, en);
        self.enl_has(self.searching(), "automatic searching", Prop::Searching, en);
    }

    // C: part of insight.c attributes_enlightenment
    fn enl_senses(&mut self, en: &mut Enlightenment) {
        let vision = self.uprop(Prop::Clairvoyant);
        if self.clairvoyant() {
            self.enl_is(true, "clairvoyant", Prop::Clairvoyant, en);
        } else if self.h_or_e(Prop::Clairvoyant) && vision.blocked != 0 {
            let by = self.what_blocks(Prop::Clairvoyant);
            let by = self.because(" if not for %s", by);
            en.msg("You ", "could be", "could have been", " clairvoyant", &by);
        }
        self.enl_has(self.infravision(), "infravision", Prop::Infravision, en);
        if self.detect_monsters() {
            let left = self.uprop(Prop::DetectMonsters).intrinsic & TIMEOUT;
            let left = paren(self.wizard() && left != 0, left);
            en.you_are(phrase!("sensing the presence of monsters%s", left), "");
        }
        let umconf = self.hero.umconf;
        if umconf != 0 {
            let hits = match umconf {
                _ if !self.wizard() || en.past => String::new(),
                1 => self.enl_word(" (next hit only)").to_string(),
                n => format!(
                    " ({})",
                    self.enl_word("next %s hits").replace("%s", &n.to_string())
                ),
            };
            let what = phrase!(" monsters when hitting them%s", hits);
            en.msg("You ", "will confuse", "would have confused", what, "");
        }
    }

    /// Appearance and behavior.
    // C: part of insight.c attributes_enlightenment
    fn enl_appearance(&mut self, en: &mut Enlightenment) {
        // the sum might be 0: "you are charismatic" then
        let charm = match self.enl_ring_bonus(K::RIN_ADORNMENT) {
            1.. => "more charismatic",
            0 => "charismatic",
            _ => "less charismatic",
        };
        self.enl_is(self.adornment(), charm, Prop::Adorned, en);
        if self.invis() {
            let text = match self.invisible() {
                true => "invisible",
                false => "invisible to others",
            };
            self.enl_is(true, text, Prop::Invis, en);
        } else if self.h_or_e(Prop::Invis) && self.uprop(Prop::Invis).blocked != 0 {
            // ordinarily "visible" is redundant
            let by = self.what_blocks(Prop::Invis);
            en.you_are("visible", &self.because(" because of %s", by));
        }
        self.enl_is(self.displaced(), "displaced", Prop::Displaced, en);
        let quiet = self.uprop(Prop::Stealth).blocked;
        if self.stealth() {
            self.enl_is(true, "stealthy", Prop::Stealth, en);
        } else if quiet != 0 && self.h_or_e(Prop::Stealth) {
            let text = match quiet == FROMOUTSIDE {
                true => " stealthy if not mounted",
                false => " stealthy",
            };
            en.msg("You ", "would be", "would have been", text, "");
        }
        if self.aggravate_monster() {
            let from = self.from_what(Prop::AggravateMonster);
            en.msg("You aggravate", "", "d", " monsters", &from);
        }
        if self.conflict() {
            let from = self.from_what(Prop::Conflict);
            en.msg("You cause", "", "d", " conflict", &from);
        }
    }

    /// The enchantments of her rings of kind `otyp` together.
    pub(super) fn enl_ring_bonus(&self, otyp: K) -> i32 {
        let rings = [self.worn.uleft, self.worn.uright].into_iter().flatten();
        let of_kind = rings.filter(|&r| self.otyp(r) == Some(otyp));
        of_kind
            .map(|r| i32::from(self.arena.items[r].enchantment))
            .sum()
    }

    // C: part of insight.c attributes_enlightenment
    fn enl_luck(&self, en: &mut Enlightenment) {
        let luck = self.luck();
        if luck != 0 {
            let text = match (luck.abs(), luck < 0) {
                (10.., false) => "extremely lucky%s",
                (10.., true) => "extremely unlucky%s",
                (5.., false) => "very lucky%s",
                (5.., true) => "very unlucky%s",
                (_, false) => "lucky%s",
                (_, true) => "unlucky%s",
            };
            en.you_are(phrase!(text, paren(self.wizard(), luck)), "");
        } else if self.wizard() {
            en.msg("Your luck ", "is", "was", " zero", "");
        }
        match self.gods.moreluck {
            1.. => en.you_have("extra luck", ""),
            0 => {}
            _ => en.you_have("reduced luck", ""),
        }
        if self.carrying(K::LUCKSTONE).is_some() || self.stone_luck(true) != 0 {
            let balance = self.stone_luck(false);
            let stays = " not time out for you";
            if balance <= 0 {
                en.msg("Bad luck ", "does", "did", stays, "");
            }
            if balance >= 0 {
                en.msg("Good luck ", "does", "did", stays, "");
            }
        }
    }

    /// Whether her god is angry, or she could pray. Not told of a game that
    /// is over: her death can change what `can_pray` finds.
    // C: part of insight.c attributes_enlightenment
    fn enl_prayer(&mut self, mode: Mode, en: &mut Enlightenment, events: &mut Vec<GameEvent>) {
        let ugangr = self.gods.ugangr;
        if ugangr != 0 {
            let text = match ugangr {
                7.. => " extremely angry with you%s",
                4.. => " very angry with you%s",
                _ => " angry with you%s",
            };
            let god = self.enl_god(self.hero_alignment(), Case::Nominative);
            let text = phrase!(text, paren(self.wizard(), ugangr));
            en.msg(phrase!("%s", god), " is", " was", text, "");
        } else if !mode.fin.over() {
            let text = match self.can_pray(false, events) {
                true => "safely pray%s",
                false => "not safely pray%s",
            };
            let left = paren(self.wizard(), self.gods.ublesscnt);
            en.you_can(phrase!(text, left), "");
        }
    }

    // C: part of insight.c attributes_enlightenment
    fn enl_deaths(&self, mode: Mode, en: &mut Enlightenment) {
        let deaths = i64::from(self.ending.umortality);
        let been = "have been killed ";
        if mode.fin == Final::OverDead {
            let times = match deaths {
                0 | 1 => String::new(), // just "are dead"
                n => {
                    let nth = match self.locale {
                        nethacked_types::Locale::En => format!("{n}{}", ordin(n)),
                        nethacked_types::Locale::Uk => n.to_string(),
                    };
                    let time = self.enl_word(" (%s time!)");
                    time.replace("%s", &nth)
                }
            };
            return en.msg("You ", "are dead", "are dead", phrase!("%s", times), "");
        }
        if deaths != 0 {
            let times = nethacked_i18n::n_times(deaths, self.locale);
            en.msg(
                "You ",
                been,
                "survived after being killed ",
                phrase!("%s", times),
                "",
            );
        } else if mode.fin.over() {
            en.plain(" You survived.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::piousness;

    #[test]
    fn piety_has_the_bounds_of_c() {
        let at = |r| piousness(r);
        assert_eq!([at(20), at(19)], ["piously aligned", "devoutly aligned"]);
        assert_eq!([at(13), at(8)], ["fervently aligned", "stridently aligned"]);
        assert_eq!([at(3), at(2)], ["aligned", "haltingly aligned"]);
        assert_eq!([at(0), at(-1)], ["nominally aligned", "strayed"]);
        assert_eq!([at(-4), at(-9)], ["sinned", "transgressed"]);
    }
}
