//! "it", "someone", "something": a monster the hero does not spot (C
//! do_name.c `x_monnam`).

use nethacked_types::Locale;

/// C `x_monnam`'s "it" (do_name.c:880): a monster the hero does not spot.
/// Ukrainian says "щось", which keeps its form as a subject and as an object.
pub fn unseen_monster(locale: Locale) -> &'static str {
    match locale {
        Locale::En => "it",
        Locale::Uk => "щось",
    }
}

/// [`unseen_monster`], or where that is `augmented` "someone" for a humanoid
/// with a mind and "something" for the rest.
// C: part of `x_monnam` (do_name.c)
pub(super) fn unseen(someone: bool, augmented: bool, locale: Locale) -> &'static str {
    match (locale, someone, augmented) {
        (_, _, false) => unseen_monster(locale),
        (Locale::En, true, true) => "someone",
        (Locale::En, false, true) => "something",
        (Locale::Uk, true, true) => "хтось",
        (Locale::Uk, false, true) => "щось",
    }
}
