//! Ukrainian lines the players of the comfort games found wrong.

use nethacked_i18n::{Hearing, JourneyShort, Messages};
use nethacked_types::Locale;

#[test]
fn a_clause_after_you_hear_has_its_comma() {
    let heard = Messages::you_hear_reveille(Hearing::Plainly, Locale::Uk);
    assert_eq!(heard, "Ви чуєте, як горн сурмить підйом!");
    let gear = Messages::you_hear_battle_gear(Hearing::Barely, Locale::Uk);
    assert_eq!(gear, "Ви ледь чуєте брязкіт бойового спорядження.");
    let cloud = Messages::clouds_dissipate("You see", 1, Locale::En);
    assert_eq!(cloud, "You see a gas cloud dissipate.");
}

#[test]
fn the_words_of_the_status_agree_with_the_sex() {
    let word = |c, female| Messages::status_condition(c, female, Locale::Uk);
    assert_eq!(word("Hungry", true), "Голодна");
    assert_eq!(word("Hungry", false), "Голодний");
    assert_eq!(word("Burdened", true), "Обтяжена");
    assert_eq!(word("Fly", true), "Летить");
    assert_eq!(
        Messages::status_condition("Hungry", true, Locale::En),
        "Hungry"
    );
}

#[test]
fn an_engraved_headstone_is_named() {
    let line = Messages::engraving_here("engrave", "headstone", false, Locale::Uk);
    assert_eq!(line, "Тут на надгробку щось вирізьблено.");
}

#[test]
fn a_journey_says_why_it_ended_in_both_languages() {
    for why in [
        JourneyShort::Wall,
        JourneyShort::Rock,
        JourneyShort::Unseen,
        JourneyShort::NoWay,
        JourneyShort::NoWayButTraps,
        JourneyShort::Foes("X"),
        JourneyShort::Unknown,
    ] {
        let uk = Messages::journey_short(why, Locale::Uk);
        let en = Messages::journey_short(why, Locale::En);
        assert!(
            en.is_ascii() && uk.chars().any(|c| ('а'..='я').contains(&c)),
            "{uk} / {en}"
        );
    }
}
