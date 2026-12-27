//! Hit points, power, armor class, money and the characteristics.

use nethacked_arena::ItemId;
use nethacked_core::ac::AC_MAX;
use nethacked_data::role_tables::race_stats;
use nethacked_data::ItemKindId as K;
use nethacked_i18n::{counted, phrase};

use super::page::Mode;
use super::Enlightenment;
use crate::world::SimulationWorld;
use crate::{attr_text, Attr};

/// C `attrval(attrindx, attrvalue)`: "18/**" is "18/100".
// C: insight.c attrval
fn attrval(a: Attr, value: i32) -> String {
    attr_text(a, value).replace("18/**", "18/100")
}

impl SimulationWorld {
    // C: insight.c basics_enlightenment
    pub(super) fn basics_enlightenment(&mut self, mode: Mode, en: &mut Enlightenment) {
        en.out("");
        en.plain("Basics:");
        self.enl_points(en);
        if self.hero.upolyd() {
            match self.youmonst_data().map_or(0, |d| d.level) {
                // the status line shows "HD:0"
                0 => en.you_have("0 hit dice (actually 1/2)", ""),
                1 => en.you_have("1 hit die", ""),
                n => en.you_have(phrase!("%s hit dice", n), ""),
            }
        }
        self.find_ac(); // enforces AC_MAX cap
        let ac = self.arena.actors[self.player_id].ac;
        let text = match ac {
            AC_MAX => "%s, the worst possible",
            ac if ac == -AC_MAX => "%s, the best possible",
            _ => "%s",
        };
        en.msg("Your armor class ", "is ", "was ", phrase!(text, ac), "");
        self.enl_gold(mode, en);
        self.enl_autopickup(en);
    }

    // C: part of insight.c basics_enlightenment
    fn enl_points(&self, en: &mut Enlightenment) {
        let loc = self.locale;
        let you = &self.arena.actors[self.player_id]; // of the form she is in
        let (hp, hpmax) = (you.hp as i32, you.max_hp as i32);
        let hp = hp.max(0);
        let points = |of| counted(i64::from(hpmax), "hit point", of, loc);
        // "1 out of 1" rather than "all" if max is only 1
        if hp == hpmax && hpmax > 1 {
            en.you_have(phrase!("all %s", points(false)), "");
        } else {
            en.you_have(phrase!("%s out of %s", hp, points(true)), "");
        }
        let (pw, pwmax) = (self.player_pw, self.player_max_pw);
        match pwmax {
            0 => en.you_have("no energy points (spell power)", ""),
            2 if pw == 2 => en.you_have("both energy points (spell power)", ""),
            3.. if pw == pwmax => {
                en.you_have(phrase!("all %s energy points (spell power)", pwmax), "")
            }
            _ => {
                let text = "%s out of %s energy points (spell power)";
                en.you_have(phrase!(text, pw, pwmax), "")
            }
        }
    }

    /// The gold, that in her containers too, unlike the status line. A
    /// hallucinating hero's currency draws on the game's stream.
    // C: part of insight.c basics_enlightenment
    fn enl_gold(&mut self, mode: Mode, en: &mut Enlightenment) {
        let (umoney, hmoney) = (self.money_cnt(), self.hidden_gold(mode.fin.over()));
        let end = match (hmoney, umoney) {
            (0, _) => ".",
            (_, 0) => ", but",
            _ => ", and",
        };
        let end = self.enl_word(end);
        if umoney == 0 {
            en.plain(match en.past {
                false => phrase!(" Your wallet is empty%s", end),
                true => phrase!(" Your wallet was empty%s", end),
            });
        } else {
            let unit = self.currency(umoney);
            en.plain(match en.past {
                false => phrase!(" Your wallet contains %s %s%s", umoney, unit, end),
                true => phrase!(" Your wallet contained %s %s%s", umoney, unit, end),
            });
        }
        // on its own line to avoid excessive width; it goes on with that of
        // the wallet, so it has no capital
        if hmoney != 0 {
            let unit = match umoney {
                0 => self.currency(hmoney),
                _ => self.enl_word("more").to_string(),
            };
            let text = phrase!("%s %s stashed away in your pack", hmoney, unit);
            en.msg("you ", "have ", "had ", text, "");
        }
    }

    // C: part of insight.c basics_enlightenment
    fn enl_autopickup(&mut self, en: &mut Enlightenment) {
        let here = self.hero_coord();
        let but = !self.options.autopickup_exceptions.is_empty();
        let types = self.options.pickup_types.clone();
        let text = if !self.options.autopickup {
            phrase!("off")
        } else if self.costly_spot(here) {
            // being in a shop inhibits autopickup, even 'pickup_thrown'
            phrase!("on, but temporarily disabled while inside the shop")
        } else {
            match (types.is_empty(), self.options.pickup_thrown, but) {
                (true, _, false) => phrase!("on for all types"),
                (true, _, true) => phrase!("on for all types, with exceptions"),
                (_, true, false) => phrase!("on for '%s' plus thrown", types),
                (_, true, true) => phrase!("on for '%s' plus thrown, with exceptions", types),
                (_, false, false) => phrase!("on for '%s'", types),
                (_, false, true) => phrase!("on for '%s', with exceptions", types),
            }
        };
        en.msg("Autopickup ", "is ", "was ", text, "");
    }

    // C: insight.c characteristics_enlightenment
    pub(super) fn characteristics_enlightenment(&mut self, mode: Mode, en: &mut Enlightenment) {
        en.out("");
        en.plain(match en.past {
            false => "Characteristics:",
            true => "Final Characteristics:",
        });
        // bottom line order
        for (a, name) in [
            (Attr::Str, "Your strength "),
            (Attr::Dex, "Your dexterity "),
            (Attr::Con, "Your constitution "),
            (Attr::Int, "Your intelligence "),
            (Attr::Wis, "Your wisdom "),
            (Attr::Cha, "Your charisma "),
        ] {
            let value = self.one_characteristic(mode, a);
            en.msg(name, "is ", "was ", phrase!("%s", value), "");
        }
    }

    /// Whether a form or a cursed thing keeps her from following how a
    /// characteristic of her own changes; magic shows it all the same.
    // C: part of insight.c one_characteristic
    fn hides_innate_value(&self, mode: Mode, a: Attr) -> bool {
        if self.hero.upolyd() {
            return true;
        }
        if mode.magic {
            return false;
        }
        let rings = [self.worn.uleft, self.worn.uright];
        let sustained = self.fixed_abil()
            && rings
                .into_iter()
                .any(|r| self.stuck_ring(r, K::RIN_SUSTAIN_ABILITY).is_some());
        let cursed = |id: Option<ItemId>, otyp| {
            self.otyp(id) == Some(otyp) && id.is_some_and(|i| self.is_cursed(i))
        };
        sustained
            || match a {
                Attr::Str => cursed(self.worn.uarmg, K::GAUNTLETS_OF_POWER),
                Attr::Con => {
                    self.u_wield_art("ART_OGRESMASHER")
                        && self.uwep().is_some_and(|w| self.is_cursed(w))
                }
                Attr::Int | Attr::Wis => cursed(self.worn.uarmh, K::DUNCE_CAP),
                Attr::Dex | Attr::Cha => false,
            }
    }

    /// The value, and in parentheses what it is made of where that differs:
    /// the base, the most it has been, and the limit where that is not a
    /// human's or the game is over.
    // C: insight.c one_characteristic
    fn one_characteristic(&self, mode: Mode, a: Attr) -> String {
        let acurrent = self.acurr(a);
        let value = attrval(a, acurrent);
        if self.hides_innate_value(mode, a) {
            return value;
        }
        let i = a.index();
        let (abase, apeak) = (self.progress.attr_base[i], self.progress.attr_max[i]);
        let alimit = race_stats(self.hero_race).attr_max[i];
        let human = if a == Attr::Str { 118 } else { 18 }; // STR18(100)
        let mut parts = Vec::new();
        let mut part = |word: &'static str, v| {
            parts.push(format!("{}{}", self.enl_word(word), attrval(a, v)));
        };
        if acurrent != abase {
            part("base:", abase);
        }
        if abase != apeak {
            part("peak:", apeak);
        }
        if mode.fin.over() || alimit != human {
            // more verbose if exceeding 'limit' due to magic bonus
            let over = acurrent > alimit;
            part(if over { "innate limit:" } else { "limit:" }, alimit);
        }
        if parts.is_empty() {
            return value;
        }
        let current = match mode.fin.over() {
            true => "",
            false => self.enl_word("current; "),
        };
        format!("{value} ({current}{})", parts.join(", "))
    }
}
