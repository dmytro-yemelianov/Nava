//! A trap's name (C trap.c `trapname`): the true one, or what a hallucinating
//! hero takes it for.

use nethacked_data::display_words::HALU_TRAPNAMES;
use nethacked_data::role_tables::{rank_of, role_stats};
use nethacked_i18n::monnam::display::Helper;
use nethacked_types::TrapType;

use crate::mklev::TRAPNUM;
use crate::world::SimulationWorld;

/// C `sizeof roletrap - sizeof " trap"`: how much of a title `trapname` keeps.
const ROLE_TRAP_CUT: usize = 33 - 6;

impl SimulationWorld {
    /// C `trapname(ttyp, FALSE)`. A hallucinating hero's name draws from the
    /// display's stream, and a trap of her role from the game's. For
    /// `override` TRUE use [`crate::memory::true_trapname`].
    // C: trap.c trapname
    pub(crate) fn trapname(&mut self, kind: TrapType) -> String {
        if !self.hallucination() {
            return crate::memory::true_trapname(kind).into();
        }
        if let Some(word) = self.display.recorded(Helper::TrapName) {
            // the replay drew no index: the word tells whether it was a trap
            // of the role, whose rn2(3) is the game's
            if self.role_traps().contains(&word.text) {
                self.rn2(3);
            }
            return word.text;
        }
        let traps = TRAPNUM as usize;
        let total = traps + HALU_TRAPNAMES.len();
        let index = self.display.rn2(total as u32 + 1) as usize;
        if index == total {
            let [role, rank] = self.role_traps();
            return if self.rn2(3) != 0 { role } else { rank };
        }
        if index >= traps {
            return HALU_TRAPNAMES[index - traps].into();
        }
        let ttyp = match index {
            0 => kind.ttyp(), // NO_TRAP
            _ => index as i32,
        };
        crate::memory::ttypname(ttyp).into()
    }

    /// "<role> trap" and "<rank> trap", in lower case.
    // C: part of `trapname` (trap.c)
    fn role_traps(&self) -> [String; 2] {
        let female = match self.hero.upolyd() {
            true => self.hero.mfemale,
            false => self.flags_female(),
        };
        let role = role_stats(self.role_name());
        let name = role.map_or("Player", |r| {
            r.name_female.filter(|_| female).unwrap_or(r.name)
        });
        let rank = role.map_or("Player", |r| rank_of(r, self.hero_level(), female));
        [name, rank].map(|title| {
            let cut: String = title.chars().take(ROLE_TRAP_CUT).collect();
            format!("{cut} trap").to_lowercase()
        })
    }
}

#[cfg(test)]
mod tests {
    use nethacked_data::{CharacterConfig, RoleId};
    use nethacked_i18n::monnam::display::{Helper, Word};
    use nethacked_types::TrapType;

    use crate::world::SimulationWorld;

    fn word(text: &str) -> (Helper, Word) {
        let text = text.into();
        (Helper::TrapName, Word { text, code: None })
    }

    /// trap.c trapname: the trap of her role takes `rn2(3)` of the game's
    /// stream, any other imagined name none.
    #[test]
    fn only_a_role_trap_draws_from_the_game() {
        let config = CharacterConfig {
            role: RoleId::Wizard,
            ..Default::default()
        };
        let mut w = SimulationWorld::new_with_character(3, config);
        assert_eq!(w.trapname(TrapType::Pit), "pit");
        w.hero.afflictions.transient.hallucinating = 100;
        w.display
            .replay_words(vec![word("rat trap"), word("wizard trap")]);
        let before = w.rng.clone();
        assert_eq!(w.trapname(TrapType::Pit), "rat trap");
        assert_eq!(w.rng, before);
        assert_eq!(w.trapname(TrapType::Pit), "wizard trap");
        assert_ne!(w.rng, before);
    }
}
