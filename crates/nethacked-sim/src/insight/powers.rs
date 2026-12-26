//! What a hero can and is, as magic shows it: movement, combat and shape.

use nethacked_data::mondata::{is_clinger, lays_eggs};
use nethacked_data::props::intrinsic::{FROMOUTSIDE, INTRINSIC, I_SPECIAL};
use nethacked_data::{ItemKindId as K, MonsterDef, MonsterSpeciesId as M, Prop};
use nethacked_i18n::{phrase, Phrase};

use super::page::{Final, Mode};
use super::status::paren;
use super::Enlightenment;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// Transportation. Levitating and flying are told with the status.
    // C: part of insight.c attributes_enlightenment
    pub(super) fn enl_transport(&mut self, en: &mut Enlightenment) {
        self.enl_able(self.jumping(), "jump", Prop::Jumping, en);
        self.enl_able(self.teleportation(), "teleport", Prop::Teleport, en);
        let control = self.teleport_control();
        self.enl_has(control, "teleport control", Prop::TeleportControl, en);
        let floats = self.uprop(Prop::Levitation).blocked;
        if floats != 0 && self.h_or_e(Prop::Levitation) {
            // trapped in the floor, or inside solid rock, or both
            let text = match (floats & I_SPECIAL != 0, floats & FROMOUTSIDE != 0) {
                (true, true) => " if not trapped and if surroundings permitted",
                (true, false) => " if not trapped",
                (false, true) => " if surroundings permitted",
                (false, false) => "",
            };
            en.msg("You ", "would levitate", "would have levitated", text, "");
        }
        let flight = self.uprop(Prop::Flying).blocked;
        if flight != 0 && self.would_fly() {
            let text = match flight {
                _ if self.levitation() => " if you weren't levitating",
                I_SPECIAL => " if you weren't trapped",
                FROMOUTSIDE => " if surroundings permitted",
                _ => " if circumstances permitted",
            };
            en.msg("You ", "would fly", "would have flown", text, "");
        }
    }

    // C: part of insight.c attributes_enlightenment
    pub(super) fn enl_elements(&mut self, en: &mut Enlightenment) {
        let uinwater = self.plight.uinwater;
        if self.youmonst_data().is_some_and(is_clinger) {
            let text = match (self.has_ceiling(), uinwater) {
                (true, false) => {
                    en.you_can("cling to the ceiling", "");
                    None
                }
                (true, true) => Some(" to the ceiling if you weren't underwater"),
                (false, false) => Some(" to the ceiling if there was one"),
                (false, true) => {
                    Some(" to the ceiling if there was one and you weren't underwater")
                }
            };
            if let Some(text) = text {
                en.msg("You ", "could cling", "could have clung", text, "");
            }
        }
        // actively walking on water handled earlier as a status condition
        let walks = self.wwalking() && !self.walking_on_water();
        self.enl_able(walks, "walk on water", Prop::Wwalking, en);
        self.enl_able(self.swimming(), "swim", Prop::Swimming, en);
        if self.breathless() {
            self.enl_able(true, "survive without air", Prop::MagicalBreathing, en);
        } else if self.hero_amphibious() {
            self.enl_able(true, "breathe water", Prop::MagicalBreathing, en);
        }
        self.enl_able(
            self.passes_walls(),
            "walk through walls",
            Prop::PassesWalls,
            en,
        );
    }

    /// Physical attributes.
    // C: part of insight.c attributes_enlightenment
    pub(super) fn enl_combat(&mut self, mode: Mode, en: &mut Enlightenment) {
        if self.regeneration() {
            let from = self.from_what(Prop::Regeneration);
            en.msg("You regenerate", "", "d", "", &from);
        }
        let slow = self.slow_digestion();
        self.enl_has(slow, "slower digestion", Prop::SlowDigestion, en);
        let uhitinc = self.progress.uhitinc;
        if uhitinc != 0 {
            let bonus = self.enlght_combatinc("to hit", uhitinc, mode.fin);
            let penalty = self.role_spells().spelarmr;
            let text = match uhitinc {
                _ if !self.enl_tux_penalty() => "%s",
                ..0 => "%s increasing your suit's penalty",
                n if n < 4 * penalty / 5 => "%s partly offsetting your suit's penalty",
                n if n < penalty => "%s nearly offsetting your suit's penalty",
                _ => "%s overcoming your suit's penalty",
            };
            en.you_have(phrase!(text, bonus), "");
        }
        let udaminc = self.progress.udaminc;
        if udaminc != 0 {
            let bonus = self.enlght_combatinc("damage", udaminc, mode.fin);
            en.you_have(phrase!("%s", bonus), "");
        }
        let uspellprot = self.progress.uspellprot as i32;
        if uspellprot != 0 || self.protection() {
            let mut prot = self.enl_ring_bonus(K::RIN_PROTECTION) + uspellprot;
            if self.otyp(self.worn.uamul) == Some(K::AMULET_OF_GUARDING) {
                prot += 2;
            }
            if self.uprop(Prop::Protection).intrinsic & INTRINSIC != 0 {
                prot += self.divine_protection;
            }
            if prot != 0 {
                let bonus = self.enlght_combatinc("defense", prot, mode.fin);
                en.you_have(phrase!("%s", bonus), "");
            }
        }
    }

    /// What her armor does for her and for her spells.
    // C: part of insight.c attributes_enlightenment
    pub(super) fn enl_guard(&mut self, mode: Mode, en: &mut Enlightenment) {
        // magic cancellation factor, conferred by worn armor
        match self.magic_negation(self.player_id) {
            0 => {}
            1 => en.you_are("warded", ""),
            2 => en.you_are("guarded", ""),
            _ => en.you_are("protected", ""),
        }
        if self.half_physical_damage() {
            self.enlght_halfdmg(Prop::HalfPhdam, mode, en);
        }
        if self.half_spell_damage() {
            self.enlght_halfdmg(Prop::HalfSpdam, mode, en);
        }
        let towel = self.worn.ublindf;
        let towel = towel.filter(|&t| self.otyp(t) == Some(K::TOWEL));
        if towel.is_some_and(|t| self.arena.items[t].enchantment > 0) {
            en.msg("You ", "take", "took", " reduced poison gas damage", "");
        }
        if self.spells.spl_book.is_empty() {
            return; // no spells are known yet
        }
        // greatly simplified edition of percent_success()
        let suit = self.worn.uarm.is_some_and(|a| self.is_metallic(a));
        let robe = self.otyp(self.worn.uarmc) == Some(K::ROBE);
        let text = match (suit, robe) {
            (true, false) => " impaired by metallic armor",
            (true, true) => " impaired by metallic armor, mitigated by your robe",
            (false, true) => " enhanced by wearing a robe",
            (false, false) => return,
        };
        en.msg("Your spell casting ", "is", "was", text, "");
    }

    /// Half physical or half spell damage.
    // C: insight.c enlght_halfdmg
    fn enlght_halfdmg(&mut self, category: Prop, mode: Mode, en: &mut Enlightenment) {
        let half = mode.fin.over() || self.wizard();
        let text = match (half, category == Prop::HalfPhdam) {
            (true, true) => " half physical damage",
            (true, false) => " half spell damage",
            (false, true) => " reduced physical damage",
            (false, false) => " reduced spell damage",
        };
        let from = self.from_what(category);
        en.msg("You ", "take", "took", text, &from);
    }

    /// Polymorph and other shape change.
    // C: part of insight.c attributes_enlightenment
    pub(super) fn enl_changes(&mut self, en: &mut Enlightenment) {
        let shifters = self.protection_from_shape_changers();
        let text = "protected from shape changers";
        self.enl_is(shifters, text, Prop::ProtFromShapeChangers, en);
        if self.unchanging() {
            // the form of a polymorphed hero is told first
            let own = !self.hero.upolyd();
            let text = "not change from your current form";
            self.enl_able(own, text, Prop::Unchanging, en);
            let blocked = if self.polymorph() {
                Some(("would polymorph", "would have polymorphed"))
            } else if self.plight.ulycn.is_some() {
                Some(("would change shape", "would have changed shape"))
            } else {
                None
            };
            if let Some((now, then)) = blocked {
                let text = " periodically if not locked into your current form";
                en.msg("You ", now, then, text, "");
            }
        } else if self.polymorph() {
            self.enl_is(true, "polymorphing periodically", Prop::Polymorph, en);
        }
        let control = self.polymorph_control();
        self.enl_has(control, "polymorph control", Prop::PolymorphControl, en);
    }

    /// The form she has taken, or takes as a werecreature.
    // C: part of insight.c attributes_enlightenment
    pub(super) fn enl_shapes(&mut self, mode: Mode, en: &mut Enlightenment) {
        let upolyd = self.hero.upolyd();
        let Some(uasmon) = self.youmonst_data().cloned() else {
            return; // a test's hero of no role
        };
        let left = paren(self.wizard(), self.hero.mtimedone);
        let beast = self.enl_were();
        let were = beast.as_ref().map(|b| self.enl_an(&self.enl_pmname(b)));
        let in_beast = beast.is_some_and(|b| b.id == uasmon.id);
        // a hero dead of turning into slime is polymorphed right now
        let slimed =
            mode.fin == Final::OverDead && uasmon.id == Some(M::GREEN_SLIME) && !self.unchanging();
        if upolyd && !in_beast && !slimed {
            let form = self.enl_pmname(&uasmon);
            let text: Phrase = match self.hero_vampshifted() {
                None => phrase!("polymorphed into %s%s", self.enl_an(&form), left),
                Some(v) => {
                    let vampire = self.enl_an(&self.enl_pmname(v));
                    phrase!("polymorphed into %s in %s form%s", vampire, form, left)
                }
            };
            en.you_are(text, "");
        }
        if lays_eggs(&uasmon) && self.flags_female() {
            en.you_can("lay eggs", "");
        }
        match were {
            Some(were) if in_beast => en.you_are(phrase!("%s in beast form%s", were, left), ""),
            Some(were) => en.you_are(phrase!("%s", were), ""),
            None => {}
        }
        let locked = self.unchanging() && upolyd;
        let text = "not change from your current form";
        self.enl_able(locked, text, Prop::Unchanging, en);
        if self.hate_silver() {
            en.you_are("harmed by silver", "");
        }
    }

    /// C `&mons[u.ulycn]`.
    fn enl_were(&self) -> Option<MonsterDef> {
        self.ruleset.monsters.get(self.plight.ulycn?).cloned()
    }

    /// Movement and non-armor-based protection.
    // C: part of insight.c attributes_enlightenment
    pub(super) fn enl_quickness(&mut self, en: &mut Enlightenment) {
        let speed = match self.very_fast() {
            true => "very fast",
            false => "fast",
        };
        self.enl_is(self.fast(), speed, Prop::Fast, en);
        self.enl_has(self.reflecting(), "reflection", Prop::Reflecting, en);
        self.enl_has(self.free_action(), "free action", Prop::FreeAction, en);
        self.enl_has(self.fixed_abil(), "fixed abilities", Prop::FixedAbil, en);
        if self.lifesaved() {
            en.msg("Your life ", "will be", "would have been", " saved", "");
        }
    }
}
