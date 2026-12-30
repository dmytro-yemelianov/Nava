//! Questions and lines of the commands that ask before they go on (M8c R1).

use crate::Messages;
use nethacked_types::Locale;

/// Under what `display_binventory` finds the buried things.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beneath {
    Here,
    UnderThem,
    BeneathIt,
    BeneathThem,
}

macro_rules! line {
    ($doc:literal, $name:ident, $en:literal, $uk:literal) => {
        #[doc = $doc]
        pub fn $name(locale: Locale) -> &'static str {
            match locale {
                Locale::En => $en,
                Locale::Uk => $uk,
            }
        }
    };
}

impl Messages {
    line!(
        "C `dodown` in the Valley of the Dead.",
        gate_to_gehennom,
        "You are standing at the gate to Gehennom.",
        "Ви стоїте біля брами Геєни."
    );
    line!(
        "C `dodown` in the Valley of the Dead.",
        cruelty_down_there,
        "Unspeakable cruelty and harm lurk down there.",
        "Там, унизу, чигають невимовна жорстокість і зло."
    );
    line!(
        "C `dodown` in the Valley of the Dead.",
        sure_to_enter,
        "Are you sure you want to enter?",
        "Ви справді хочете увійти?"
    );
    line!(
        "C `dodown`, once she is sure.",
        so_be_it,
        "So be it.",
        "Хай буде так."
    );

    line!(
        "C `pay_billed_items`.",
        itemized_billing,
        "Itemized billing?",
        "Платити за кожну річ окремо?"
    );
    line!(
        "C `print_dungeon`, the title of its menu.",
        level_teleport_to_where,
        "Level teleport to where:",
        "Телепорт рівнями, куди:"
    );
    line!(
        "C `level_tele`, before the Amulet that the endgame wants.",
        endgame_prerequisite,
        "Endgame prerequisite:",
        "Умова ендшпілю:"
    );

    /// C `dopayobj`: what follows the name of the thing, `one` or more, and the name when it
    /// is too long.
    pub fn pay_for_thing(
        cost: i64,
        unit: &str,
        one: bool,
        locale: Locale,
    ) -> (String, &'static str) {
        match locale {
            Locale::En => (
                format!(" for {cost} {unit}.  Pay?"),
                if one { "that" } else { "those" },
            ),
            Locale::Uk => (
                format!(": {cost} {unit}.  Заплатити?"),
                if one { "це" } else { "ці речі" },
            ),
        }
    }

    /// C `accessory_or_armor_on` of a helm of opposite alignment in the quest's dungeon.
    pub fn helm_refused_in_quest(converted: bool, locale: Locale) -> &'static str {
        match (converted, locale) {
            (false, Locale::En) => "You narrowly avoid losing all chance at your goal.",
            (false, Locale::Uk) => "Ви ледь не втрачаєте всяку надію досягти своєї мети.",
            (true, Locale::En) => "You are suddenly overcome with shame and change your mind.",
            (true, Locale::Uk) => "Вас раптом охоплює сором, і ви передумуєте.",
        }
    }

    /// Where the things lie that `display_binventory` names, with the word that `hliquid`
    /// gives in place of "water" or "lava".
    pub fn under_the_liquid(pool: bool, locale: Locale) -> &'static str {
        match (pool, locale) {
            (true, Locale::En) => "under the water here",
            (true, Locale::Uk) => "тут під водою",
            (false, Locale::En) => "under the lava here",
            (false, Locale::Uk) => "тут під лавою",
        }
    }

    /// C `display_binventory` of one thing, where [`Self::under_the_liquid`] says.
    pub fn thing_under_liquid(name: &str, plural: bool, under: &str, locale: Locale) -> String {
        match locale {
            Locale::En => {
                let are = if plural { "are" } else { "is" };
                format!("There {are} {name} {under}.")
            }
            Locale::Uk => {
                let lies = if plural {
                    "лежать"
                } else {
                    "лежить"
                };
                format!("{} {lies} {name}.", crate::capitalize_first(under))
            }
        }
    }

    /// C `display_binventory`, the title of several.
    pub fn things_under_liquid(under: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Things that are {under}:"),
            Locale::Uk => format!("Речі, що лежать {under}:"),
        }
    }

    /// C `display_binventory`, the title of what is buried.
    pub fn things_buried(under: Beneath, locale: Locale) -> &'static str {
        match (under, locale) {
            (Beneath::Here, Locale::En) => "Things that are buried here:",
            (Beneath::Here, Locale::Uk) => "Речі, що закопані тут:",
            (Beneath::UnderThem, Locale::En) => "Things that are buried under them:",
            (Beneath::BeneathIt, Locale::En) => "Things that are buried beneath it:",
            (Beneath::BeneathThem, Locale::En) => "Things that are buried beneath them:",
            (_, Locale::Uk) => "Речі, що закопані ще нижче:",
        }
    }
}
