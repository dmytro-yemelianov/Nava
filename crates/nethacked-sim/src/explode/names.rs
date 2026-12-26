//! C explode.c `explode`: what the blast is called.

use nethacked_i18n::grammar::s_suffix;
use nethacked_types::{DamageType, ItemClass};

use super::BURNING_OIL;
use crate::ray::c_oclass;
use crate::world::SimulationWorld;

/// C `explode`'s `switch (abs(type) % 10)` (explode.c:316-347): the kind
/// of damage and the name of the blast.
pub(super) fn boom_adtyp(kind: i32, olet: i32) -> Option<(DamageType, &'static str)> {
    let wand = olet == c_oclass(ItemClass::Wand);
    Some(match kind.abs() % 10 {
        0 => (DamageType::MagicMissile, "magical blast"),
        1 if olet == BURNING_OIL => (DamageType::Fire, "burning oil"),
        1 if olet == c_oclass(ItemClass::Scroll) => (DamageType::Fire, "tower of flame"),
        1 => (DamageType::Fire, "fireball"),
        2 => (DamageType::Cold, "ball of cold"),
        4 if wand => (DamageType::Disintegrate, "death field"),
        4 => (DamageType::Disintegrate, "disintegration field"),
        5 => (DamageType::Elec, "ball of lightning"),
        6 => (DamageType::DrainStr, "poison gas cloud"),
        7 => (DamageType::Acid, "splash of acid"),
        // impossible("explosion base type %d?")
        _ => return None,
    })
}

/// "gas spore's explosion" from the killer "... morphed into a gas spore":
/// the lines name the shape the hero sees.
// C: part of explode (explode.c)
pub(super) fn shape_explosion(killer: &str) -> Option<String> {
    let (_, shape) = ["morphed into an ", "morphed into a "]
        .iter()
        .find_map(|s| killer.split_once(s))?;
    Some(format!("{} explosion", s_suffix(shape)))
}

impl SimulationWorld {
    /// "gas spore's explosion" to a hallucinating hero: another name, and no
    /// personal one, for "the" stands before it. `tries` is C's `tryct`.
    // C: part of explode (explode.c)
    pub(super) fn imagined_explosion(&self, mut tries: Option<u32>) -> String {
        loop {
            let name = format!("{} explosion", s_suffix(&self.rndmonnam()));
            if let Some(left) = &mut tries {
                *left -= 1;
            }
            // typed: C compares the letter itself, *hallu_buf != lowc(*hallu_buf) (explode.c explode)
            if !name.starts_with(|c: char| c.is_ascii_uppercase()) || tries == Some(0) {
                return name;
            }
        }
    }
}
