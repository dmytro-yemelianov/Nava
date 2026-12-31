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
    /// What a dunce or a tourist is asked, as a factor of the price.
    pub asked_from_dunce_or_tourist: Factor,
    /// What is asked, at times, for a thing the hero does not know, as a factor of the price.
    pub asked_for_unidentified: Factor,
    /// What an angry shopkeeper adds, as a share of the price; taken back when he is pacified.
    pub anger_surcharge: Factor,
    /// The share of the price that a shopkeeper offers.
    pub offered: Factor,
    /// The share of the price that a shopkeeper offers to a dunce or a tourist.
    pub offered_to_dunce_or_tourist: Factor,
    /// Added to the price of a weapon or armor for each point of enchantment.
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
    /// A random monster each turn: one chance in so many.
    pub new_monster_one_in: u32,
    /// A random monster each turn below the Castle: one chance in so many.
    pub new_monster_below_castle_one_in: u32,
    /// A random monster each turn for a demigod: one chance in so many.
    pub new_monster_demigod_one_in: u32,
    /// A sleeping monster in a new room: one chance in so many.
    pub room_sleeper_one_in: u32,
    /// Gold in a new room: one chance in so many.
    pub room_gold_one_in: u32,
    /// A first object in a new room: one chance in so many.
    pub room_object_one_in: u32,
    /// Each further object in a new room: one chance in so many, at least 2.
    pub room_another_object_one_in: u32,
    /// A box in a new room: one chance in this many times the rooms of the level.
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

/// How long an effect lasts: `base` to `base + spread - 1` turns, and `per_blessing` more for
/// a blessed source or fewer for a cursed one (the other way round when it is negative).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Lasting {
    pub base: u32,
    pub spread: u32,
    #[serde(default, skip_serializing_if = "is_default")]
    pub per_blessing: i32,
}

impl Lasting {
    pub const fn new(base: u32, spread: u32, per_blessing: i32) -> Self {
        Self {
            base,
            spread,
            per_blessing,
        }
    }

    /// The shortest turns for a source of blessing `sign`: 1, 0 or -1.
    pub fn least(self, sign: i32) -> i32 {
        self.base as i32 + self.per_blessing * sign
    }
}

/// How long what a drink or a spell gives lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
pub struct DurationMechanics {
    /// Hallucination from a potion.
    pub hallucination: Lasting,
    /// Seeing the invisible, from a potion.
    pub see_invisible: Lasting,
    /// Paralysis from a potion.
    pub paralysis: Lasting,
    /// Sleep from a potion.
    pub sleeping: Lasting,
    /// Confusion from a potion.
    pub confusion: Lasting,
    /// Speed from a potion or the spell of haste self.
    pub speed: Lasting,
    /// Blindness from a potion.
    pub blindness: Lasting,
    /// Levitation from a blessed potion, or from the spell of a skilled caster.
    pub levitation_blessed: Lasting,
    /// Levitation from an uncursed potion, or from the spell of an unskilled caster.
    pub levitation_uncursed: Lasting,
    /// Monster detection from a blessed potion.
    pub monster_detection: Lasting,
    /// Monster detection from the spell, for a skilled caster.
    pub detect_monsters_spell: Lasting,
    /// Turns that one layer of the spell of protection holds.
    pub protection_layer_turns: u32,
    /// Turns that one layer of the spell of protection holds for an expert.
    pub protection_layer_turns_expert: u32,
}

impl Default for DurationMechanics {
    // C: potion.c peffect_*, spell.c cast_protection
    fn default() -> Self {
        Self {
            hallucination: Lasting::new(600, 200, -300),
            see_invisible: Lasting::new(750, 100, 0),
            paralysis: Lasting::new(25, 10, -12),
            sleeping: Lasting::new(25, 10, -12),
            confusion: Lasting::new(16, 7, -8),
            speed: Lasting::new(100, 10, 60),
            blindness: Lasting::new(250, 200, -125),
            levitation_blessed: Lasting::new(250, 50, 0),
            levitation_uncursed: Lasting::new(10, 140, 0),
            monster_detection: Lasting::new(100, 100, 0),
            detect_monsters_spell: Lasting::new(21, 40, 0),
            protection_layer_turns: 10,
            protection_layer_turns_expert: 20,
        }
    }
}

/// The timeout of a god's gift: `base`, and `per_artifact` more for each artifact made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct GiftTimeout {
    pub base: u32,
    pub per_artifact: u32,
}

/// The prayer timeout, in turns. All but a new hero's and the safe limits are scaled at
/// random, as C's `rnz` does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
pub struct PrayerMechanics {
    /// The timeout of a new hero.
    pub timeout_at_start: u32,
    /// The timeout after an answered prayer.
    pub timeout_after_answered_prayer: u32,
    /// Added to the timeout for praying too soon.
    pub timeout_added_for_praying_too_soon: u32,
    /// An angry god's: it never shortens the one that is running.
    pub timeout_after_god_is_angered: u32,
    /// The timeout after a god's gift, more for each artifact made.
    pub timeout_after_gift: GiftTimeout,
    /// The longest timeout with which a prayer in major trouble is still heard.
    pub safe_timeout_major_trouble: u32,
    /// The longest timeout with which a prayer in minor trouble is still heard.
    pub safe_timeout_minor_trouble: u32,
}

impl Default for PrayerMechanics {
    // C: u_init.c u_init_misc, pray.c pleased, dopray, angrygods, bestow_artifact, can_pray
    fn default() -> Self {
        Self {
            timeout_at_start: 300,
            timeout_after_answered_prayer: 350,
            timeout_added_for_praying_too_soon: 250,
            timeout_after_god_is_angered: 300,
            timeout_after_gift: GiftTimeout {
                base: 300,
                per_artifact: 50,
            },
            safe_timeout_major_trouble: 200,
            safe_timeout_minor_trouble: 100,
        }
    }
}

/// Conveniences that the original has not. All are off in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
pub struct ComfortMechanics {
    /// The command `explore`: the hero walks by herself to what she has not seen.
    pub explore: bool,
    /// A journey that finds no way takes no turn.
    pub free_journey_to_nowhere: bool,
    /// A count goes on after a boulder has moved.
    pub push_boulders_by_count: bool,
    /// A journey, and `explore`, picks up the gold it comes to.
    pub gold_at_journeys_end: bool,
}

fn is_default<T: Default + PartialEq>(group: &T) -> bool {
    *group == T::default()
}

/// The numbers of `mechanics.toml`, in groups. A group with the original's values is not written.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
pub struct MechanicsSection {
    #[serde(skip_serializing_if = "is_default")]
    pub prices: PriceMechanics,
    #[serde(skip_serializing_if = "is_default")]
    pub generation: GenerationMechanics,
    #[serde(skip_serializing_if = "is_default")]
    pub durations: DurationMechanics,
    #[serde(skip_serializing_if = "is_default")]
    pub prayer: PrayerMechanics,
    #[serde(skip_serializing_if = "is_default")]
    pub comfort: ComfortMechanics,
}
