//! `#wipe`: the hero wipes her face, four turns of cream at a time.

use nethacked_i18n::{Messages, ToolLine};

use crate::events::GameEvent;
use crate::occupation::Occupation;
use crate::trap::parts::Part;
use crate::world::{say, SimulationWorld};

/// What one turn of wiping takes off.
const AT_ONCE: u32 = 4;

impl SimulationWorld {
    /// Clean or not, it takes a turn.
    // C: do.c dowipe
    pub(crate) fn dowipe(&mut self, events: &mut Vec<GameEvent>) {
        let face = self.body_part(self.player_id, Part::Face);
        if self.plight.ucreamed != 0 {
            self.moveloop.occupation = Some(Occupation::Wiping(face.into()));
            return;
        }
        say(events, &Messages::face_already_clean(face, self.locale));
    }

    /// One turn of it; whether she is still busy.
    // C: do.c wipeoff
    pub(crate) fn wipeoff(&mut self, events: &mut Vec<GameEvent>) -> bool {
        self.plight.ucreamed -= self.plight.ucreamed.min(AT_ONCE);
        let blinded = self.hero.afflictions.transient.blinded;
        self.hero.afflictions.transient.blinded = blinded.saturating_sub(AT_ONCE);
        if !self.hblinded() {
            say(events, ToolLine::GlopOff.text(self.locale));
            self.plight.ucreamed = 0;
            if !self.gulp_blnd_check(events) {
                self.hero.afflictions.transient.blinded = 1;
                self.make_blinded(0, true, events);
            }
            return false;
        }
        if self.plight.ucreamed == 0 {
            let face = self.body_part(self.player_id, Part::Face);
            say(events, &Messages::face_feels_clean(face, self.locale));
            return false;
        }
        true
    }
}
