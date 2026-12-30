//! The lines of a level on which a dead hero lies.

use nethacked_types::{Handedness, Locale};

use crate::Messages;

impl Messages {
    /// `which`: C's draw of four, the last of which says nothing.
    // C: do.c familiar_level_msg
    pub fn familiar_level(which: u32, dreams: bool, blind: bool, locale: Locale) -> Option<String> {
        let uk = locale == Locale::Uk;
        let looks = match (uk, blind) {
            (false, false) => "looks",
            (false, true) => "seems",
            (true, false) => "виглядає",
            (true, true) => "здається",
        };
        let line = match (which, dreams, uk) {
            (0, false, false) => "You have a sense of deja vu.".into(),
            (1, false, false) => "You feel like you've been here before.".into(),
            (2, false, false) => format!("This place {looks} familiar..."),
            (0, true, false) => format!("Whoa!  Everything {looks} different."),
            (1, true, false) => "You are surrounded by twisty little passages, all alike.".into(),
            (2, true, false) => format!("Gee, this {looks} like uncle Conan's place..."),
            (0, false, true) => "У вас відчуття дежавю.".into(),
            (1, false, true) => "Вам здається, ніби ви тут уже були.".into(),
            (2, false, true) => format!("Це місце {looks} знайомим..."),
            (0, true, true) => format!("Ого!  Усе {looks} інакшим."),
            (1, true, true) => "Навколо вас звивисті вузькі ходи, усі однакові.".into(),
            (2, true, true) => format!("Ой, це {looks} домівкою дядька Конана..."),
            _ => return None,
        };
        Some(line)
    }

    /// `name` is C's `the(xname)` of the bow.
    // C: bones.c fix_ghostly_obj
    pub fn adjusts_to_hand(name: &str, hand: Handedness, locale: Locale) -> String {
        let right = hand == Handedness::Right;
        match locale {
            Locale::En => {
                let hand = if right { "right" } else { "left" };
                format!("You make adjustments to {name} to suit your {hand} hand.")
            }
            Locale::Uk => {
                let hand = if right { "праву" } else { "ліву" };
                format!(
                    "Ви припасовуєте {name} під {hand} руку.",
                    name = crate::acc(name)
                )
            }
        }
    }

    // C: restore.c trickery
    pub fn trickery(locale: Locale) -> [&'static str; 3] {
        match locale {
            Locale::En => [
                "Strange, this map is not as I remember it.",
                "Somebody is trying some trickery here...",
                "This game is void.",
            ],
            Locale::Uk => [
                "Дивно, ця мапа не така, як я її пам'ятаю.",
                "Хтось тут намагається махлювати...",
                "Ця гра недійсна.",
            ],
        }
    }

    // C: bones.c getbones
    pub fn other_bones_level(old: &str, asked: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("This is bones level '{old}', not '{asked}'!"),
            Locale::Uk => format!("Це рівень кісток '{old}', а не '{asked}'!"),
        }
    }
}
