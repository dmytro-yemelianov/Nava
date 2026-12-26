//! Where a property of hers comes from, told in debug mode only.

use nethacked_arena::ItemId;
use nethacked_data::mondata::haseyes;
use nethacked_data::props::intrinsic::{FROMFORM, FROMOUTSIDE, TIMEOUT};
use nethacked_data::role_tables::{race_stats, LevelAbility};
use nethacked_data::{Prop, WornMask};
use nethacked_i18n::{enlightenment_plain, phrase, Phrase};
use nethacked_types::DamageType;

use crate::artifact::intrinsic::{abil_to_adtyp, abil_to_spfx};
use crate::elements::destroy::adtyp_to_prop;
use crate::props::prop_named;
use crate::trap::parts::Part;
use crate::world::SimulationWorld;
use crate::RoleId;

/// C's reasons for an innate ability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Innate {
    /// `FROM_ROLE`: from experience at level 1.
    Role,
    Race,
    /// `FROM_INTR`: eating some corpse or prayer reward.
    Intr,
    /// `FROM_EXP`: from experience for some level > 1.
    Exp,
    Form,
    Lycn,
}

impl SimulationWorld {
    /// The row of `prop` in `abilities` (C `role_abil(r)` or a race's) that
    /// her level has reached.
    // C: attrib.c check_innate_abil, role_abil
    fn check_innate_abil(
        &self,
        prop: Prop,
        abilities: &'static [LevelAbility],
    ) -> Option<&'static LevelAbility> {
        let mut rows = abilities.iter();
        rows.find(|a| prop_named(a.property) == Some(prop) && self.hero_level() >= a.level)
    }

    // C: attrib.c innately
    fn innately(&self, prop: Prop) -> Option<Innate> {
        let role = self.enl_role_stats().map_or(&[][..], |r| r.abilities);
        if let Some(row) = self.check_innate_abil(prop, role) {
            return Some(match row.level {
                1 => Innate::Role,
                _ => Innate::Exp,
            });
        }
        let race = race_stats(self.hero_race).abilities;
        if self.check_innate_abil(prop, race).is_some() {
            return Some(Innate::Race);
        }
        let bits = self.uprop(prop).intrinsic;
        if bits & FROMOUTSIDE != 0 {
            return Some(Innate::Intr);
        }
        (bits & FROMFORM != 0).then_some(Innate::Form)
    }

    // C: attrib.c is_innate
    fn is_innate(&self, prop: Prop) -> Option<Innate> {
        // innately() would report the form for this
        if prop == Prop::DrainRes && self.plight.ulycn.is_some() {
            return Some(Innate::Lycn);
        }
        if prop == Prop::Fast && self.very_fast() {
            return None; // can't become very fast innately
        }
        if let Some(innate) = self.innately(prop) {
            return Some(innate);
        }
        // knight has intrinsic jumping, but extrinsic is more versatile
        let knight = prop == Prop::Jumping && self.role_is(RoleId::Knight);
        if knight && self.uprop(prop).extrinsic == 0 {
            return Some(Innate::Role);
        }
        let eyeless = prop == Prop::Blinded && !self.youmonst_data().is_none_or(haseyes);
        eyeless.then_some(Innate::Form)
    }

    /// Why she has `prop`, to go after what the page says of it: empty but in
    /// debug mode. Of many sources the most significant one is named.
    // C: attrib.c from_what
    #[allow(clippy::wrong_self_convention)] // C's name
    pub(crate) fn from_what(&mut self, prop: Prop) -> String {
        if !self.wizard() {
            return String::new();
        }
        let born = self.progress.history.roleplay;
        let phrase: Phrase = match self.is_innate(prop) {
            _ if prop == Prop::Blinded && born.blind || prop == Prop::Deaf && born.deaf => {
                " from birth".into()
            }
            Some(Innate::Role | Innate::Race) => " innately".into(),
            Some(Innate::Intr) => " intrinsically".into(),
            Some(Innate::Exp) => " because of your experience".into(),
            Some(Innate::Lycn) => " due to your lycanthropy".into(),
            Some(Innate::Form) => " from your creature form".into(),
            None => match self.gives(prop) {
                Some(what) => phrase!(" because of %s", what),
                None => self.goop(prop),
            },
        };
        let mut text = enlightenment_plain(&phrase, self.locale);
        // remove some verbosity and/or redundancy; typed: C cuts the text
        if text.contains(" pair of ") {
            text = text.replacen("pair of ", "", 1);
        } else if prop == Prop::Strangled {
            if let Some(at) = text.find(" of strangulation") {
                text.truncate(at);
            }
        }
        text
    }

    /// The spell, the potion or the thing that gives `prop`.
    // C: part of attrib.c from_what
    fn gives(&mut self, prop: Prop) -> Option<String> {
        if prop == Prop::Fast && self.very_fast() {
            let fast = self.uprop(prop);
            let boots = self
                .worn
                .uarmf
                .filter(|&b| fast.extrinsic & WornMask::W_ARMF.bits() != 0 && self.type_seen(b));
            return Some(match boots {
                _ if fast.intrinsic & TIMEOUT != 0 => self.enl_word("a potion or spell").into(),
                Some(boots) => self.ysimple_name(boots), // speed boots
                None if fast.extrinsic != 0 => self.enl_word("worn equipment").into(),
                None => self.enl_word("something").into(),
            });
        }
        if let Some(obj) = self.what_gives(prop) {
            return Some(match self.arena.items[obj].artifact_id.is_some() {
                true => self.bare_artifactname_observe(obj),
                false => self.ysimple_name(obj),
            });
        }
        let only_folded = prop == Prop::Blinded && self.blindfolded() && !self.blinded();
        let fold = self.worn.ublindf.filter(|_| only_folded)?;
        Some(self.ysimple_name(fold))
    }

    /// A pie in the face, told without a space before it as C tells it.
    // C: part of attrib.c from_what
    fn goop(&self, prop: Prop) -> Phrase {
        let creamed = u64::from(self.plight.ucreamed);
        let left = u64::from(self.hero.afflictions.transient.blinded);
        let blinded = self.uprop(Prop::Blinded);
        let only = blinded.extrinsic == 0 && blinded.intrinsic & !TIMEOUT == 0;
        if prop != Prop::Blinded || creamed == 0 || left != creamed || !only {
            return "".into();
        }
        let face = self.body_part(self.player_id, Part::Face);
        phrase!("due to goop covering your %s", self.enl_word(face))
    }

    /// What blocks `prop` (C a negative index), in debug mode.
    // C: part of attrib.c from_what
    pub(super) fn what_blocks(&mut self, prop: Prop) -> Option<String> {
        if !self.wizard() {
            return None;
        }
        let blocked = self.uprop(prop).blocked;
        let by = |mask: WornMask| blocked & mask.bits() != 0;
        match prop {
            // wearing the Eyes of the Overworld overrides blindness
            Prop::Blinded => {
                let eyes = self.worn.ublindf;
                let eyes = eyes
                    .filter(|_| blocked != 0 && self.is_art(eyes, "ART_EYES_OF_THE_OVERWORLD"))?;
                Some(self.bare_artifactname_observe(eyes))
            }
            Prop::Invis => {
                let wrapping = self.worn.uarmc.filter(|_| by(WornMask::W_ARMC))?;
                Some(self.ysimple_name(wrapping))
            }
            _ => {
                let cornuthaum = self.worn.uarmh.filter(|_| by(WornMask::W_ARMH))?;
                Some(self.ysimple_name(cornuthaum))
            }
        }
    }

    /// The first item that conveys the extrinsic of `prop`.
    // C: artifact.c what_gives
    pub(crate) fn what_gives(&self, prop: Prop) -> Option<ItemId> {
        let mut wornmask = WornMask::W_ARMOR
            | WornMask::W_AMUL
            | WornMask::W_RINGL
            | WornMask::W_RINGR
            | WornMask::W_TOOL
            | WornMask::W_ART
            | WornMask::W_ARTI;
        if self.worn.twoweap {
            wornmask = wornmask | WornMask::W_SWAPWEP;
        }
        let abil = self.uprop(prop).extrinsic;
        let (dtyp, spfx) = (abil_to_adtyp(prop), abil_to_spfx(prop));
        let wornbits = wornmask.bits() & abil;
        let warns = prop != Prop::WarnOfMon || self.moveloop.glow.warntype_obj != 0;
        self.invent().into_iter().find(|&obj| {
            let worn = self.owornmask(obj).bits();
            let Some(art) = self.arti(obj).filter(|_| warns) else {
                return wornbits != 0 && wornbits == wornmask.bits() & worn;
            };
            let held = worn & !(WornMask::W_ART | WornMask::W_ARTI).bits() != 0;
            // carried, or defends while worn
            let defends = dtyp.is_some_and(|d| art.cary == d || (art.defn == d && held));
            // conferred when carried, or when wielded or worn
            let confers =
                spfx.is_some_and(|s| art.cspfx & s == s || (art.spfx & s == s && worn != 0));
            let sunsword = prop == Prop::BlndRes
                && self.uwep() == Some(obj)
                && abil & WornMask::W_WEP.bits() != 0;
            defends || confers || sunsword
        })
    }

    /// Whether she wears something she knows to give `prop`: seen, and of a
    /// type she has discovered. Artifacts and wielded things do not count.
    // C: insight.c cause_known
    pub(super) fn cause_known(&self, prop: Prop) -> bool {
        let mask = WornMask::W_ARMOR
            | WornMask::W_AMUL
            | WornMask::W_RINGL
            | WornMask::W_RINGR
            | WornMask::W_TOOL;
        self.invent().into_iter().any(|o| {
            self.owornmask(o).bits() & mask.bits() != 0
                && self.oc_oprop(o) == Some(prop)
                && self.type_seen(o)
        })
    }

    /// C `objects[obj->otyp].oc_name_known && obj->dknown`.
    fn type_seen(&self, id: ItemId) -> bool {
        self.arena.items[id].obj.dknown && self.otyp(id).is_some_and(|k| self.oc_name_known(k))
    }

    /// " by your cloak": what of hers protects the pack from `dmgtyp`, in
    /// debug mode.
    // C: zap.c item_what
    pub(super) fn item_what(&self, dmgtyp: DamageType) -> String {
        let Some(prop) = adtyp_to_prop(dmgtyp).filter(|_| self.wizard()) else {
            return String::new();
        };
        let by = self.uprop(prop).extrinsic;
        let has = |mask: WornMask| by & mask.bits() != 0;
        let w = &self.worn;
        let armor = [
            (WornMask::W_ARMC, w.uarmc),
            (WornMask::W_ARM, w.uarm),
            (WornMask::W_ARMU, w.uarmu),
            (WornMask::W_ARMH, w.uarmh),
            (WornMask::W_ARMG, w.uarmg),
            (WornMask::W_ARMF, w.uarmf),
            (WornMask::W_ARMS, w.uarms),
        ];
        let others = [
            (WornMask::W_AMUL, w.uamul),
            (WornMask::W_TOOL, w.ublindf),
            (WornMask::W_RINGL, w.uleft),
            (WornMask::W_RINGR, w.uright),
            (WornMask::W_WEP, self.uwep()),
        ];
        let first = |of: &[(WornMask, Option<ItemId>)]| {
            of.iter()
                .find(|(m, _)| has(*m))
                .and_then(|(m, id)| Some((*m, (*id)?)))
        };
        let what = match (first(&armor), first(&others)) {
            (Some((_, id)), _) => self.enl_word(self.armor_simple_name(id)).to_string(),
            (_, Some((WornMask::W_RINGL, _))) if has(WornMask::W_RINGR) => {
                self.enl_word("rings").to_string()
            }
            (_, Some((_, id))) => self.simpleonames(id),
            _ => return String::new(),
        };
        let what: String = what.chars().take(40).collect();
        enlightenment_plain(&phrase!(" by your %s", what), self.locale)
    }

    /// The timeout of `prop` if nothing else gives it, 0 otherwise.
    // C: eat.c temp_resist
    pub(super) fn temp_resist(&self, prop: Prop) -> u32 {
        let p = self.uprop(prop);
        let timeout = p.intrinsic & TIMEOUT;
        match p.intrinsic & !TIMEOUT == 0 && p.extrinsic == 0 && p.blocked == 0 {
            true => timeout,
            false => 0,
        }
    }

    /// " because of %s" of a blocker, in her language.
    pub(super) fn because(&self, fmt: &'static str, what: Option<String>) -> String {
        what.map_or(String::new(), |w| {
            enlightenment_plain(&phrase!(fmt, w), self.locale)
        })
    }
}
