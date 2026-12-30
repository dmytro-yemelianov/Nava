//! The numbers of play that a rule pack may change. A name left out has the original's value.

use serde::{Deserialize, Serialize};

/// A factor as numerator and denominator: the engine multiplies and divides where C does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Factor {
    pub num: u32,
    pub den: u32,
}

impl Factor {
    pub const fn new(num: u32, den: u32) -> Self {
        Self { num, den }
    }

    /// Adds the factor to a product that is divided once, at the end.
    pub fn stack(self, multiplier: &mut i64, divisor: &mut i64) {
        *multiplier *= i64::from(self.num);
        *divisor *= i64::from(self.den);
    }

    /// This share of `price`, rounded up: what a surcharge adds.
    pub fn share_of(self, price: i64) -> i64 {
        rounded_up(price, self.num, self.den)
    }

    /// What takes a surcharge off a price that holds it: n/(n+d) of it, rounded up.
    pub fn share_back_of(self, price: i64) -> i64 {
        rounded_up(price, self.num, self.num + self.den)
    }
}

fn rounded_up(price: i64, num: u32, den: u32) -> i64 {
    (price * i64::from(num) + i64::from(den) - 1) / i64::from(den)
}

/// What shops ask and offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
pub struct PriceMechanics {
    pub asked_from_dunce_or_tourist: Factor,
    pub asked_for_unidentified: Factor,
    pub anger_surcharge: Factor,
    pub offered: Factor,
    pub offered_to_dunce_or_tourist: Factor,
    pub price_per_enchantment: u32,
}

impl Default for PriceMechanics {
    // C: shk.c get_cost, set_cost, getprice, rile_shk
    fn default() -> Self {
        Self {
            asked_from_dunce_or_tourist: Factor::new(4, 3),
            asked_for_unidentified: Factor::new(4, 3),
            anger_surcharge: Factor::new(1, 3),
            offered: Factor::new(1, 2),
            offered_to_dunce_or_tourist: Factor::new(1, 3),
            price_per_enchantment: 10,
        }
    }
}

/// How often monsters and objects appear: each `_one_in` is one chance in so many.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
pub struct GenerationMechanics {
    pub new_monster_one_in: u32,
    pub new_monster_below_castle_one_in: u32,
    pub new_monster_demigod_one_in: u32,
    pub room_sleeper_one_in: u32,
    pub room_gold_one_in: u32,
    pub room_object_one_in: u32,
    pub room_another_object_one_in: u32,
    /// Times the rooms of the level.
    pub room_box_one_in_per_room: Factor,
}

impl Default for GenerationMechanics {
    // C: allmain.c maybe_generate_rnd_mon, mklev.c fill_ordinary_room
    fn default() -> Self {
        Self {
            new_monster_one_in: 70,
            new_monster_below_castle_one_in: 50,
            new_monster_demigod_one_in: 25,
            room_sleeper_one_in: 3,
            room_gold_one_in: 3,
            room_object_one_in: 3,
            room_another_object_one_in: 5,
            room_box_one_in_per_room: Factor::new(5, 2),
        }
    }
}

fn is_default<T: Default + PartialEq>(group: &T) -> bool {
    *group == T::default()
}

/// The numbers of `mechanics.toml`, in groups. A group with the original's values is not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
pub struct MechanicsSection {
    #[serde(skip_serializing_if = "is_default")]
    pub prices: PriceMechanics,
    #[serde(skip_serializing_if = "is_default")]
    pub generation: GenerationMechanics,
}
