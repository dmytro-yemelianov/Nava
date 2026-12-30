//! What the hero is told of herself when she looks at her own square (C
//! pager.c `self_lookat` and its part of `lookat`).

use nethacked_arena::MApType;
use nethacked_data::mondata::hides_under;
use nethacked_data::role_tables::race_stats;
use nethacked_data::symbols::MAP_SYMS;
use nethacked_data::{pmname, MonGender, ObjIdx};
use nethacked_i18n::monnam::look::{Hidden, SeenBy, SelfLook};
use nethacked_i18n::monnam::y_monnam;
use nethacked_i18n::{an, enlightenment_plain, t_explain, Messages};
use nethacked_types::Locale;

use super::ObjGlyph;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// C `self_lookat`: her race and form, what she rides, where she hides,
    /// and what holds her.
    // C: pager.c self_lookat
    pub fn self_lookat(&mut self) -> String {
        let loc = self.locale;
        let gender = match self.hero_female() {
            true => MonGender::Female,
            false => MonGender::Male,
        };
        let hero = &self.arena.actors[self.player_id];
        let (plname, here) = (hero.name.clone(), hero.coord);
        let data = self.youmonst_data();
        let form = data.map_or(plname.clone(), |d| match d.id {
            Some(id) => pmname(id, gender).into(),
            None => d.name.clone(),
        });
        // being blinded may hide invisibility from self
        let invisible = self.invis() && (self.senseself() || !self.blind());
        let race = (!self.hero.upolyd()).then(|| race_stats(self.hero_race));
        let steed = self.usteed();
        let steed = steed.map(|steed| y_monnam(&self.monster_view(steed), loc));
        let in_cloud = self.cloud_at(here);
        let posing = self.hero.upolyd() && self.u_ap_type() != MApType::Nothing;
        let hides = self.plight.uundetected || posing || in_cloud.is_some();
        let hidden = hides.then(|| self.hero_hidden()).flatten();
        let ball = self.worn.uball.filter(|_| self.punished());
        let ball = ball.map(|ball| self.ansimpleoname(ball));
        let held = (self.plight.utrap != 0).then(|| {
            let predicament = self.trap_predicament(false, false);
            enlightenment_plain(&predicament, loc)
        });
        let look = SelfLook {
            invisible,
            race: race.map(|race| (race.adjective, race.noun)),
            female: self.hero_female(),
            form,
            plname,
            steed,
            hidden,
            in_cloud,
            ball,
            held,
        };
        Messages::self_lookat(&look, loc)
    }

    /// C `mhidden_description(&gy.youmonst, ...)`: what she poses as or where
    /// she hides. The map shows herself, so it has no object to name but the
    /// one she poses as.
    // C: pager.c mhidden_description
    fn hero_hidden(&mut self) -> Option<Hidden> {
        let (loc, here) = (self.locale, self.hero_coord());
        let look = self.arena.actors[self.player_id].mon.mappearance;
        match self.u_ap_type() {
            MApType::Furniture => {
                let what = t_explain(MAP_SYMS[look as usize].explain, loc);
                return Some(Hidden::Mimicking(match loc {
                    Locale::En => an(&what),
                    Locale::Uk => what,
                }));
            }
            MApType::Object => {
                let otyp = u16::try_from(look).ok().and_then(ObjIdx::from_c_otyp);
                return Some(Hidden::Mimicking(match otyp {
                    Some(otyp) => self.name_from_map(ObjGlyph::Type(otyp, None), here),
                    None => an(&self.strange_object()),
                }));
            }
            MApType::Monster => return None, // told only with MHID_ALTMON
            MApType::Nothing => {}
        }
        let def = self.youmonst_data().filter(|_| self.plight.uundetected)?;
        Some(match hides_under(def) {
            true => Hidden::Under(None),
            false => self.hidden_openly(def, here),
        })
    }

    /// C `senseself()`.
    // C: display.h senseself
    pub(crate) fn senseself(&self) -> bool {
        self.unblind_telepat() || self.detect_monsters()
    }

    /// C `lookat`'s " [seen: ...]" of the hero, as its `monbuf` is for a
    /// monster: how she perceives herself when she cannot see herself; "" by
    /// normal sight.
    // C: part of `lookat` (pager.c)
    pub fn self_seen(&self) -> String {
        let unseen = self.invisible() || self.plight.uundetected;
        if !unseen || self.blind() || self.plight.uswallow {
            return String::new();
        }
        let ways = [
            (self.infravision(), SeenBy::Infravision),
            (self.unblind_telepat(), SeenBy::Telepathy),
            (self.detect_monsters(), SeenBy::Detection),
        ];
        let how: Vec<_> = ways.into_iter().filter(|w| w.0).map(|w| w.1).collect();
        Messages::seen_by(&how, self.locale)
    }
}
