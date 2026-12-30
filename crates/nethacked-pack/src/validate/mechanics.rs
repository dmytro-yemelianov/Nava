//! The ranges of the numbers of `mechanics.toml`. What is refused would draw from nothing,
//! divide by zero, last a negative time or overflow.

use nethacked_data::ruleset::{Factor, GenerationMechanics, MechanicsSection, PriceMechanics};

use super::{Diagnostic, Report};

/// The largest price factor, numerator or denominator.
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
    within(report, &format!("{key}.num"), f.num.into(), 0, FACTOR_MAX);
    within(report, &format!("{key}.den"), f.den.into(), 1, FACTOR_MAX);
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
    within(report, key, p.price_per_enchantment.into(), 0, BIG);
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

/// A report that starts with what is out of range in `m`.
pub(super) fn check(m: &MechanicsSection) -> Report {
    let mut report = Report::new();
    prices(&mut report, &m.prices);
    generation(&mut report, &m.generation);
    report
}
