//! The hands' row of an item list (C invent.c getobj_hands_txt).

use nethacked_i18n::{HandState, Messages};

use crate::trap::parts::Part;
use crate::SimulationWorld;

impl SimulationWorld {
    /// The text of the row `-` for the verb `word` of an item prompt.
    // C: invent.c getobj_hands_txt
    pub fn getobj_hands_row(&self, word: &str) -> String {
        let part = match word {
            "grease" => Part::Finger,
            "write with" => Part::Fingertip,
            _ => Part::Hand,
        };
        let hand = HandState {
            gloved: self.worn.uarmg.is_some(),
            wielded_nothing: self.worn.uwep.is_none(),
            quiver_empty: self.worn.uquiver.is_none(),
        };
        let part = self.body_part(self.player_id, part);
        Messages::hands_row(word, part, hand, self.locale)
    }
}
