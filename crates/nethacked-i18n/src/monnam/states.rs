//! The adjectives of a monster's name in Ukrainian.

/// An adjective C gives `x_monnam`, with a Ukrainian `name`: "бідолаха" before
/// it, the rest behind it in brackets.
pub(super) fn with_state_uk(name: &str, adjective: &str) -> String {
    let state = match adjective {
        "poor" => return format!("бідолаха {name}"),
        "angry" => "сердитий",
        "beautiful" => "прекрасний",
        "big" => "великий",
        "bite-covered" => "покусаний",
        "blind" | "blinded" => "засліплений",
        "guardian" => "охоронець",
        "falling" => "що падає",
        "hurtling" => "що летить",
        "immobile" => "нерухомий",
        "invisible" => "невидимий",
        "peaceful" => "мирний",
        "plain" => "непоказний",
        "renegade" => "відступник",
        "saddled" => "осідланий",
        "seemingly dead" => "на вигляд мертвий",
        "sleeping" => "спить",
        other => other,
    };
    // "на вигляд мертвий": the adjective is the last word
    let (before, adjective) = match state.strip_prefix("на вигляд ") {
        Some(adjective) => ("на вигляд ", adjective),
        None => ("", state),
    };
    let adjective = crate::declension::agreeing(adjective, name, false);
    format!("{name} ({before}{adjective})")
}
