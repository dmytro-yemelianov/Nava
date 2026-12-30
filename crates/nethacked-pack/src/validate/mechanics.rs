//! The ranges of the numbers of `mechanics.toml`. What is refused would draw from nothing,
//! divide by zero, last a negative time or overflow.

use nethacked_data::ruleset::{
    DurationMechanics, Factor, GenerationMechanics, Lasting, MechanicsSection, PrayerMechanics,
    PriceMechanics, Ruleset,
};

use super::{Diagnostic, Report};

/// The largest `cost` of an item and `corpse_nutrition` of a monster.
const PRICED_MAX: u32 = 100_000;
/// The largest price factor, numerator or denominator, and the most added for a point of
/// enchantment. With these, and an item's `cost` and a monster's `corpse_nutrition` of at most
/// `PRICED_MAX`, one thing's list price is under 2*10^6 (a corpse with 3*10^5, times
/// hunger; arms with 127 points), a shopkeeper asks under 4*10^10 (two factors and Charisma's 2)
/// and an angry one under 5*10^12, which times `PRICE_FACTOR_MAX` still fits `i64`. A sum of
/// prices overflows only past a million of the dearest things, which no game makes.
const PRICE_FACTOR_MAX: i64 = 100;
const PER_ENCHANTMENT_MAX: i64 = 1000;
/// The largest number of the room box factor, numerator or denominator.
const FACTOR_MAX: i64 = 1000;
/// The largest number of points, turns or a chance.
const BIG: i64 = 1_000_000;

fn within(report: &mut Report, key: &str, value: i64, min: i64, max: i64) {
    if value < min || value > max {
        report.errors.push(Diagnostic {
            file: "mechanics.toml".into(),
            entry: key.to_string(),
            field: None,
            message: format!("{key} is {value}: it must be from {min} to {max}"),
        });
    }
}

fn factor(report: &mut Report, key: &str, f: Factor) {
    let max = PRICE_FACTOR_MAX;
    within(report, &format!("{key}.num"), f.num.into(), 0, max);
    within(report, &format!("{key}.den"), f.den.into(), 1, max);
}

fn prices(report: &mut Report, p: &PriceMechanics) {
    for (name, f) in [
        ("asked_from_dunce_or_tourist", p.asked_from_dunce_or_tourist),
        ("asked_for_unidentified", p.asked_for_unidentified),
        ("anger_surcharge", p.anger_surcharge),
        ("offered", p.offered),
        ("offered_to_dunce_or_tourist", p.offered_to_dunce_or_tourist),
    ] {
        factor(report, &format!("prices.{name}"), f);
    }
    let key = "prices.price_per_enchantment";
    let points = p.price_per_enchantment.into();
    within(report, key, points, 0, PER_ENCHANTMENT_MAX);
}

fn generation(report: &mut Report, g: &GenerationMechanics) {
    for (name, value, min) in [
        ("new_monster_one_in", g.new_monster_one_in, 1),
        (
            "new_monster_below_castle_one_in",
            g.new_monster_below_castle_one_in,
            1,
        ),
        (
            "new_monster_demigod_one_in",
            g.new_monster_demigod_one_in,
            1,
        ),
        ("room_sleeper_one_in", g.room_sleeper_one_in, 1),
        ("room_gold_one_in", g.room_gold_one_in, 1),
        ("room_object_one_in", g.room_object_one_in, 1),
        // one in one would add objects until C's own stop at 100
        (
            "room_another_object_one_in",
            g.room_another_object_one_in,
            2,
        ),
    ] {
        let key = format!("generation.{name}");
        within(report, &key, value.into(), min, BIG);
    }
    let boxes = g.room_box_one_in_per_room;
    let key = "generation.room_box_one_in_per_room";
    within(
        report,
        &format!("{key}.num"),
        boxes.num.into(),
        1,
        FACTOR_MAX,
    );
    within(
        report,
        &format!("{key}.den"),
        boxes.den.into(),
        1,
        FACTOR_MAX,
    );
}

/// A duration with a draw, whose shortest turns are at least `least` for every blessing.
fn lasting(report: &mut Report, name: &str, l: Lasting, least: i64, blessed: bool) {
    let key = format!("durations.{name}");
    let base = i64::from(l.base);
    within(report, &format!("{key}.base"), base, least, BIG);
    within(report, &format!("{key}.spread"), l.spread.into(), 1, BIG);
    let step = if blessed {
        (base - least).clamp(0, BIG)
    } else {
        0
    };
    let key = format!("{key}.per_blessing");
    within(report, &key, l.per_blessing.into(), -step, step);
}

fn durations(report: &mut Report, d: &DurationMechanics) {
    // a paralysis or a sleep of no turns is none
    lasting(report, "paralysis", d.paralysis, 1, true);
    lasting(report, "sleeping", d.sleeping, 1, true);
    for (name, l) in [
        ("hallucination", d.hallucination),
        ("confusion", d.confusion),
        ("speed", d.speed),
        ("blindness", d.blindness),
    ] {
        lasting(report, name, l, 0, true);
    }
    for (name, l) in [
        ("see_invisible", d.see_invisible),
        ("levitation_blessed", d.levitation_blessed),
        ("levitation_uncursed", d.levitation_uncursed),
        ("monster_detection", d.monster_detection),
        ("detect_monsters_spell", d.detect_monsters_spell),
    ] {
        lasting(report, name, l, 0, false);
    }
    // the engine counts a layer's turns in a byte, and 0 would wrap
    let layer = [
        ("protection_layer_turns", d.protection_layer_turns),
        (
            "protection_layer_turns_expert",
            d.protection_layer_turns_expert,
        ),
    ];
    for (name, turns) in layer {
        let key = format!("durations.{name}");
        within(report, &key, turns.into(), 1, u8::MAX.into());
    }
}

fn prayer(report: &mut Report, p: &PrayerMechanics) {
    let gift = p.timeout_after_gift;
    for (name, turns) in [
        ("timeout_at_start", p.timeout_at_start),
        (
            "timeout_after_answered_prayer",
            p.timeout_after_answered_prayer,
        ),
        (
            "timeout_added_for_praying_too_soon",
            p.timeout_added_for_praying_too_soon,
        ),
        (
            "timeout_after_god_is_angered",
            p.timeout_after_god_is_angered,
        ),
        ("timeout_after_gift.base", gift.base),
        ("timeout_after_gift.per_artifact", gift.per_artifact),
        ("safe_timeout_major_trouble", p.safe_timeout_major_trouble),
        ("safe_timeout_minor_trouble", p.safe_timeout_minor_trouble),
    ] {
        let key = format!("prayer.{name}");
        within(report, &key, turns.into(), 0, BIG);
    }
}

/// The items' and monsters' numbers that a price is made of.
pub(super) fn priced(rs: &Ruleset, report: &mut Report) {
    let items = rs
        .items
        .iter()
        .map(|i| ("items.toml", &i.name, "cost", i.cost));
    let monsters = rs.monsters.iter().map(|m| {
        let corpse = m.corpse_nutrition;
        ("monsters.toml", &m.name, "corpse_nutrition", corpse)
    });
    for (file, name, field, value) in items.chain(monsters) {
        if value > PRICED_MAX {
            report.errors.push(Diagnostic {
                file: file.into(),
                entry: name.clone(),
                field: Some(field.into()),
                message: format!("{field} out of range (0..={PRICED_MAX}): {value}"),
            });
        }
    }
}

/// A report that starts with what is out of range in `m`.
pub(super) fn check(m: &MechanicsSection) -> Report {
    let mut report = Report::new();
    prices(&mut report, &m.prices);
    generation(&mut report, &m.generation);
    durations(&mut report, &m.durations);
    prayer(&mut report, &m.prayer);
    report
}
