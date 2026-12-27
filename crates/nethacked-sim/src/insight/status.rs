//! The status of a hero: how she moves, what ails her body.

use nethacked_arena::MApType;
use nethacked_data::mondata::haseyes;
use nethacked_data::props::intrinsic::{FROMFORM, FROMOUTSIDE, I_SPECIAL, TIMEOUT};
use nethacked_data::Prop;
use nethacked_i18n::monnam::{x_monnam, Article, SUPPRESS_HALLUCINATION, SUPPRESS_SADDLE};
use nethacked_i18n::{phrase, DeadInside, Phrase};
use nethacked_types::ActorId;

use super::page::{Final, Mode};
use super::Enlightenment;
use crate::afflict::{SICK_NONVOMITABLE, SICK_VOMITABLE};
use crate::world::SimulationWorld;

/// C `" (%ld)"` of a debug mode's count.
pub(super) fn paren(shown: bool, n: impl std::fmt::Display) -> String {
    match shown {
        true => format!(" ({n})"),
        false => String::new(),
    }
}

impl SimulationWorld {
    // C: insight.c status_enlightenment
    pub(super) fn status_enlightenment(&mut self, mode: Mode, en: &mut Enlightenment) {
        let steed = self.enl_steed(mode.fin);
        en.out("");
        en.plain(match en.past {
            false => "Status:",
            true => "Final Status:",
        });
        self.enl_movement(mode, steed.as_deref(), en);
        self.enl_deadly(en);
        self.enl_dazed(en);
        self.enl_bonds(mode, steed.as_deref(), en);
        self.enl_limbs(mode, steed.as_deref(), en);
        self.enl_burdens(en);
        self.weapon_insight(mode, en);
        self.enl_dress(mode, en);
    }

    /// The name of the steed she rides. If she dies while dismounting,
    /// `u.usteed` is still set, and the steed is left out.
    // C: part of insight.c status_enlightenment
    fn enl_steed(&self, fin: Final) -> Option<String> {
        let steed = self.usteed()?;
        let end = self.ending.game.as_ref();
        // typed: C tells the death of a dismount by its killer's name
        let dismounts = end.is_some_and(|g| g.killer.name == "riding accident");
        if fin == Final::OverDead && dismounts {
            return None;
        }
        Some(self.enl_steedname(steed))
    }

    /// C `steedname`.
    fn enl_steedname(&self, steed: ActorId) -> String {
        let view = self.monster_view(steed);
        let article = match view.tame {
            true => Article::Your,
            false => Article::The,
        };
        let suppress = SUPPRESS_SADDLE | SUPPRESS_HALLUCINATION;
        x_monnam(&view, article, None, suppress, false, self.locale)
    }

    /// Her form, her steed and the element she moves in.
    // C: part of insight.c status_enlightenment
    fn enl_movement(&mut self, mode: Mode, steed: Option<&str>, en: &mut Enlightenment) {
        let upolyd = self.hero.upolyd();
        if upolyd && self.ugenocided() {
            let how = self.enl_word(match self.udeadinside() {
                DeadInside::Dead => "dead",
                DeadInside::Condemned => "condemned",
                DeadInside::Empty => "empty",
            });
            let text = match en.past {
                false => "transformed and feel %s inside",
                true => "transformed and felt %s inside",
            };
            en.you_are(phrase!(text, how), "");
        } else if upolyd {
            en.you_are("transformed", "");
        }
        let youtoo = match steed {
            None => Phrase::from("You "),
            Some(steed) => {
                en.you_are(phrase!("riding %s", steed), "");
                phrase!("You and %s ", steed)
            }
        };
        if self.levitation() {
            if self.lev_at_will() && mode.magic {
                en.you_are("levitating, at will", "");
            } else {
                let from = self.from_what(Prop::Levitation);
                en.msg(youtoo, "are ", "were ", "levitating", &from);
            }
        } else if self.flying() {
            // can only fly when not levitating
            let from = self.from_what(Prop::Flying);
            en.msg(youtoo, "are ", "were ", "flying", &from);
        }
        if self.plight.uinwater {
            en.you_are("underwater", "");
        } else if self.walking_on_water() {
            let on = match self.is_pool(self.hero_coord()) {
                true => "water",
                false => "lava",
            };
            let from = self.from_what(Prop::Wwalking);
            en.you_are(phrase!("walking on %s", self.enl_word(on)), &from);
        }
        if upolyd && (self.plight.uundetected || self.u_ap_type() != MApType::Nothing) {
            self.youhiding_enlightenment(en);
        }
    }

    /// Whether she uses her water walking now, on water or lava.
    // C: insight.c walking_on_water
    pub(super) fn walking_on_water(&self) -> bool {
        !(self.plight.uinwater || self.levitation() || self.flying())
            && self.wwalking()
            && self.is_pool_or_lava(self.hero_coord())
    }

    /// Internal troubles that kill, mostly in the order that prayer ranks
    /// them.
    // C: part of insight.c status_enlightenment
    fn enl_deadly(&mut self, en: &mut Enlightenment) {
        // the timeout that killed her (C `done_timeout`)
        let killed = |w: &Self, p| en.past && w.uprop(p).intrinsic & I_SPECIAL != 0;
        let [stone, slime, strangled, sick] =
            [Prop::Stoned, Prop::Slimed, Prop::Strangled, Prop::Sick].map(|p| killed(self, p));
        if stone {
            en.plain(" You turned into stone.");
        } else if self.stoned_left() > 0 {
            en.you_are("turning to stone", "");
        }
        if slime {
            en.plain(" You turned into slime.");
        } else if self.slimed_left() > 0 {
            en.you_are("turning into slime", "");
        }
        // u.uburied has no field: nothing buries the hero alive but dig.c
        if strangled {
            en.plain(" You died from strangulation.");
        } else if self.strangled() {
            let left = self.uprop(Prop::Strangled).intrinsic & TIMEOUT;
            let text = phrase!("being strangled%s", paren(self.wizard(), left));
            let from = self.from_what(Prop::Strangled);
            en.you_are(text, &from);
        }
        // one timeout for both sicknesses: death by it is told as that of the
        // illness if both are in effect, but alive the two are told apart,
        // for one can be cured without the other
        let kind = i32::from(self.plight.usick_type);
        let (ill, poisoned) = (kind & SICK_NONVOMITABLE != 0, kind & SICK_VOMITABLE != 0);
        if sick {
            en.plain(match ill {
                true => " You died from terminal illness.",
                false => " You died from food poisoning.",
            });
        } else if self.uprop(Prop::Sick).intrinsic != 0 {
            if ill {
                en.you_are("terminally sick from illness", "");
            }
            if poisoned {
                en.you_are("terminally sick from food poisoning", "");
            }
        }
    }

    /// Troubles of the head and the senses.
    // C: part of insight.c status_enlightenment
    fn enl_dazed(&mut self, en: &mut Enlightenment) {
        if self.vomiting_left() > 0 {
            en.you_are("nauseated", "");
        }
        if self.stunned() {
            en.you_are("stunned", "");
        }
        if self.hero.afflictions.transient.confused > 0 {
            en.you_are("confused", "");
        }
        if self.hallucination() {
            en.you_are("hallucinating", "");
        }
        if self.blind() {
            let lasting = self.uprop(Prop::Blinded).intrinsic;
            // check the reasons in same order as from_what()
            let text = if lasting & FROMOUTSIDE != 0 {
                "permanently blind%s"
            } else if lasting & FROMFORM != 0 {
                "innately blind%s"
            } else if self.blindfolded() && !self.blinded() {
                "deliberately blind%s"
            } else {
                "temporarily blind%s" // possibly combined with blindfold
            };
            let left = self.hero.afflictions.transient.blinded;
            let timed = self.wizard() && lasting == 0 && !self.blindfolded();
            // !haseyes: avoid "you are innately blind innately"
            let from = match self.youmonst_data().is_none_or(haseyes) {
                true => self.from_what(Prop::Blinded),
                false => String::new(),
            };
            en.you_are(phrase!(text, paren(timed, left)), &from);
        }
        if self.deaf() {
            let from = self.from_what(Prop::Deaf);
            en.you_are("deaf", &from);
        }
    }
}
