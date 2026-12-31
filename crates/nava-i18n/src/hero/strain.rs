//! What the hero says of a load too heavy.

use super::*;

impl Messages {
    /// C `carrying_too_much` (hack.c:2626, 2629): the step refused under
    /// the load, `overloaded` or too weak.
    pub fn too_much_to_move(overloaded: bool, locale: Locale) -> &'static str {
        match (locale, overloaded) {
            (Locale::En, false) => "You don't have enough stamina to move.",
            (Locale::En, true) => "You collapse under your load.",
            (Locale::Uk, false) => "У вас забракло сил, щоб рушити з місця.",
            (Locale::Uk, true) => "Ви падаєте під своєю ношею.",
        }
    }

    /// C `encumber_msg`: the report of a new burden `newcap` (0
    /// unencumbered .. 5 overloaded), `heavier` than the last one or not;
    /// `None` when C says nothing. `stagger()` is the plain "stagger".
    pub fn encumbrance(newcap: usize, heavier: bool, locale: Locale) -> Option<&'static str> {
        let i = match (heavier, newcap) {
            (true, 1..=4) => newcap - 1,
            (true, _) => 4,
            (false, 0..=3) => newcap + 5,
            (false, _) => return None,
        };
        let (en, uk) = ENCUMBER[i];
        Some(if locale == Locale::Uk { uk } else { en })
    }
}
