//! A monster's eye or cube freezes the monster that hit it (C mhitm.c
//! `passivemm`'s `AD_PLYS`).

use nethacked_arena::ActorId;
use nethacked_data::mondata::{haseyes, perceives};
use nethacked_data::{MonsterDef, MonsterSpeciesId as Pm};
use nethacked_i18n::Messages;

use crate::events::GameEvent;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// C `passivemm`'s `AD_PLYS`: a floating eye freezes the monster that
    /// sees it, a gelatinous cube the one that touches it. False when the
    /// attacker does not see the eye.
    // C: part of mhitm.c passivemm
    pub(super) fn passivemm_freezes(
        &mut self,
        magr: ActorId,
        mdef: ActorId,
        mddat: &MonsterDef,
        mut tmp: i32,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        tmp = tmp.min(127);
        let seen = |w: &Self| w.canseemon(&w.arena.actors[magr]);
        let (a, d) = (self.monster_view(magr), self.monster_view(mdef));
        let named = nethacked_i18n::monnam::monnam_cap;
        if mddat.id != Some(Pm::FLOATING_EYE) {
            let who = named(&a, self.locale);
            if seen(self) {
                say(events, &Messages::mon_frozen_by(&who, &d, self.locale));
            }
            self.paralyze_monst(magr, tmp);
            return true;
        }
        if self.rn2(4) == 0 {
            tmp = 127;
        }
        let (ra, rd) = (&self.arena.actors[magr], &self.arena.actors[mdef]);
        let madat = self.mdat(magr);
        if ra.mon.mcansee
            && madat.is_some_and(haseyes)
            && rd.mon.mcansee
            && (madat.is_some_and(perceives) || !rd.mon.minvis)
        {
            let eye = named(&d, self.locale);
            let reflects = match seen(self) {
                true => {
                    let line =
                        |o: &_, what: &str, loc| Messages::mon_gaze_reflected(&eye, o, what, loc);
                    self.mon_reflects_say(magr, line, events)
                }
                false => self.mon_reflects(magr).is_some(),
            };
            if !reflects {
                let who = named(&a, self.locale);
                if seen(self) {
                    say(events, &Messages::mon_frozen_by_gaze(&who, &d, self.locale));
                }
                self.paralyze_monst(magr, tmp);
            }
            return true;
        }
        false
    }
}
