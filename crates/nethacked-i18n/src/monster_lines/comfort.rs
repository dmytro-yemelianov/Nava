//! The lines of the comfort rules (`mechanics.toml`, `[comfort]`). The original has none of them.

use nethacked_types::Locale;

use crate::Messages;

impl Messages {
    /// A journey that would take no step.
    pub fn no_way_there(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "You know of no way there.",
            Locale::Uk => "Ви не знаєте туди дороги.",
        }
    }

    /// The command `explore` in the help of the keys.
    pub fn explore_help(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "walk to what you have not seen (explore)",
            Locale::Uk => "іти туди, чого ще не бачили (досліджувати)",
        }
    }

    /// The command `explore` in a game whose rules have it not.
    pub fn no_explore_in_these_rules(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "These rules have no command to explore.",
            Locale::Uk => "У цих правилах немає команди «досліджувати».",
        }
    }

    /// The hero is blind, confused, held or the like.
    pub fn no_state_to_explore(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "You are in no state to explore.",
            Locale::Uk => "У такому стані ви не можете досліджувати.",
        }
    }

    /// Whom she sees: `who`, with commas between.
    pub fn explore_sees(who: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("In sight: {who}."),
            Locale::Uk => format!("Видно: {who}."),
        }
    }

    /// The things and places she has come to know: `what`, with commas between.
    pub fn explore_finds(what: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Found: {what}."),
            Locale::Uk => format!("Знайдено: {what}."),
        }
    }

    /// What `explore` names once for all that lies in a shop.
    pub fn goods_of_a_shop(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "the goods of a shop",
            Locale::Uk => "товари крамниці",
        }
    }

    /// Nothing is left that she can walk to.
    pub fn nothing_to_explore(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "There is nothing left here that you can walk to and explore.",
            Locale::Uk => "Тут більше немає куди піти досліджувати.",
        }
    }

    /// Nothing is left but closed doors; she stands by one, which is at `place`.
    pub fn only_doors_to_explore(place: &str, locale: Locale) -> String {
        match locale {
            Locale::En => {
                format!("Only what is behind closed doors is left. One is beside you ({place}).")
            }
            Locale::Uk => {
                format!("Лишилося тільки те, що за зачиненими дверима. Одні з них поруч ({place}).")
            }
        }
    }

    /// What keeps her from squares she has not seen: `what`, with places and commas between.
    pub fn explore_barred(what: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("In the way: {what}."),
            Locale::Uk => format!("Дорогу заступає: {what}."),
        }
    }

    /// She knows of no stairs down on the level.
    pub fn explore_no_way_down(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "You have found no stairs down here; a passage may be hidden.",
            Locale::Uk => "Сходів униз ви тут не знайшли; десь може бути прихований прохід.",
        }
    }

    /// Where a square is from hers: `dx` to the east, `dy` to the south.
    pub fn explore_place(dx: i32, dy: i32, locale: Locale) -> String {
        let (west, east, north, south) = match locale {
            Locale::En => ("west", "east", "north", "south"),
            Locale::Uk => ("на захід", "на схід", "на північ", "на південь"),
        };
        let part = |n: i32, less: &str, more: &str| {
            (n != 0).then(|| format!("{} {}", n.abs(), if n < 0 { less } else { more }))
        };
        let parts = [part(dx, west, east), part(dy, north, south)];
        parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
    }

    /// Why a journey ended short, for a host that tells it.
    pub fn journey_short(why: JourneyShort, locale: Locale) -> String {
        use JourneyShort::*;
        let (en, uk) = match why {
            Wall => ("the target is a wall", "ціль — стіна"),
            Rock => ("the target is rock", "ціль — скеля"),
            Unseen => ("the target has not been seen", "цілі ви ще не бачили"),
            NoWay => ("no way is known", "дороги туди ви не знаєте"),
            NoWayButTraps => (
                "no way is known; a journey does not cross a trap that you know",
                "дороги туди ви не знаєте; подорож не йде через відомі вам пастки",
            ),
            Foes(who) => {
                return match locale {
                    Locale::En => format!("it stopped with a hostile monster in sight: {who}"),
                    Locale::Uk => format!("її перервано, бо видно вороже чудовисько: {who}"),
                }
            }
            Unknown => ("something interrupted it", "її щось перервало"),
        };
        match locale {
            Locale::En => en.into(),
            Locale::Uk => uk.into(),
        }
    }
}

/// What a journey ended short for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JourneyShort<'a> {
    Wall,
    Rock,
    Unseen,
    NoWay,
    /// No way, and she knows of traps, which a journey keeps off.
    NoWayButTraps,
    /// Hostile monsters are in sight.
    Foes(&'a str),
    Unknown,
}
