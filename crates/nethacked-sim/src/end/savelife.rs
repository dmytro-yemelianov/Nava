//! C end.c `done`'s life-saving block and `savelife`.

use nethacked_data::achievements::{LL_DUMP, LL_LIFESAVE};
use nethacked_data::props::intrinsic::TIMEOUT;
use nethacked_data::{ItemKindId as K, Prop};
use nethacked_i18n::Messages;
use nethacked_types::{Locale, BUFSZ};

use super::{say, EndHow, Killer};
use crate::afflict::SICK_ALL;
use crate::helpless::{MultiReason, NoMoveMsg};
use crate::mdeath::sticks;
use crate::progress::A_CON;
use crate::sight::UTrapType;
use crate::world::SimulationWorld;
use crate::GameEvent;

impl SimulationWorld {
    /// C `done`'s life-saving block (end.c): the messages, the amulet made
    /// known and used up, Con down one (`adjattrib(A_CON, -1, TRUE)`),
    /// then `savelife`.
    // C: end.c done
    pub(super) fn use_up_lifesaver(&mut self, how: EndHow, events: &mut Vec<GameEvent>) {
        let blind = self.blind();
        // assumes that only one type of item confers LifeSaved property
        self.makeknown(K::AMULET_OF_LIFE_SAVING);
        for line in Messages::lifesaved(blind, how == EndHow::Choking, self.locale) {
            say(events, line);
        }
        if let Some(id) = self.uamul() {
            self.useup(id);
        }
        self.adjattrib_into(crate::attributes::Attr::Con, -1, 1, events);
        self.savelife(how, events);
    }

    /// The chronicle's line of the death that the amulet kept off.
    // C: part of end.c done
    pub(super) fn livelog_death_averted(&mut self, killer: &Killer, how: EndHow) {
        let death = killer.text(how, Locale::En);
        self.livelog_printf(LL_LIFESAVE, format!("averted death ({death})"));
    }

    /// The chronicle's last line, for the dumplog: how it ended.
    // C: part of end.c really_done
    pub(super) fn livelog_end(&mut self) {
        let Some(end) = self.ending.game.clone() else {
            return;
        };
        let death = self.formatkiller(&end.killer, end.how, BUFSZ, Locale::En);
        self.livelog_printf(LL_DUMP, death);
    }

    /// C `savelife(how)` (end.c): HP back to `50 + 10 * (Con / 2)` within a
    /// maximum of at least `minuhpmax(10)`, both forms when polymorphed,
    /// `init_uhunger` below 500 nutrition or after choking, the last turn
    /// of a sickness cured, the hero helpless for the rest of the turn
    /// (`multi = -1`) with its `nomovemsg` and `multi_reason`, and out of
    /// her engulfer or holder.
    // `endmultishot(FALSE)` is the volley's (throw/volley.rs volley), and `context.move = 0`
    // the helpless turn's: `multi = -1` ends her move
    // decided: C sets disp.botl and calls curs_on_u: the status line, the terminal
    // C: end.c savelife
    pub(super) fn savelife(&mut self, how: EndHow, events: &mut Vec<GameEvent>) {
        let givehp = 50 + 10 * (self.hero_attr(A_CON) / 2);
        if let Some(p) = self.arena.actors.get_mut(self.player_id) {
            // life-drain/level-loss to experience level 0 kills without
            // actually reducing ulevel below 1, but include this for
            // bulletproofing
            p.level = p.level.max(1);
            p.is_dead = false;
        }
        let uhpmin = self.minuhpmax(10);
        if self.uhp().1 < uhpmin {
            self.setuhpmax(uhpmin, true);
        }
        let uhpmax = self.uhp().1;
        self.set_uhp(uhpmax.min(givehp), uhpmax);
        if self.hero.upolyd() {
            // Unchanging, or death which bypasses losing hit points
            let (_, mhmax) = self.form_hp();
            self.set_form_hp(mhmax.min(givehp), mhmax);
        }
        if self.player_nutrition < 500 || how == EndHow::Choking {
            self.init_uhunger(events);
        }
        // cure impending doom of sickness hero won't have time to fix
        if self.uprop(Prop::Sick).intrinsic & TIMEOUT == 1 {
            self.make_sick(0, None, false, SICK_ALL, events);
        }
        let why = if self.role_id == Some(nethacked_data::RoleId::Tourist) {
            MultiReason::ToyedWithByFate
        } else {
            MultiReason::CheatDeath
        };
        // can't move again during the current turn
        self.nomul_helpless(1, NoMoveMsg::Survived, why);
        if self.plight.utrap != 0 && self.plight.utraptype == UTrapType::Lava {
            self.reset_utrap(false, events);
        }
        self.ending.ugrave_arise = super::GraveArise::NON_PM;
        self.hero_props.get_mut(Prop::Unchanging).intrinsic = 0;
        self.savelife_frees(events);
    }

    /// The end of C `savelife`: a swallowed hero is expelled (which might
    /// drop her onto a trap that kills her all over again), a held one
    /// released.
    // C: end.c savelife
    fn savelife_frees(&mut self, events: &mut Vec<GameEvent>) {
        let Some(stuck) = self.plight.ustuck else {
            return;
        };
        if self.plight.uswallow {
            self.expels(stuck, None, true, events);
            return;
        }
        let view = self.monster_view(stuck);
        let line = match self.hero.upolyd() && self.youmonst_data().is_some_and(sticks) {
            true => Messages::you_release(&view, self.locale),
            false => Messages::savelife_releases_you(&view, self.locale),
        };
        say(events, &line);
        self.unstuck(stuck, events);
    }
}
