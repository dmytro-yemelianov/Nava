//! What a restored game greets the hero with (C allmain.c `welcome`).

use nethacked_types::Alignment;

use crate::{t_align, DeadInside, Locale, Messages};

impl Messages {
    /// C `allmain.c welcome(FALSE)`: "%s %s, the%s, welcome back to NetHack!"
    /// with the race word and the role name; before them the alignment (whether she is adrift
    /// from her own, and the one she has) and the sex, where C tells them.
    pub fn welcome_back(
        hello: &str,
        name: &str,
        (align, female): (Option<(bool, Alignment)>, Option<bool>),
        race: &str,
        role: &str,
        locale: Locale,
    ) -> String {
        let align = align.map(|(adrift, a)| (adrift, t_align(a, locale).to_lowercase()));
        match locale {
            Locale::En => {
                let align = align.map_or(String::new(), |(adrift, a)| {
                    format!("{}{a} ", if adrift { "adrift " } else { "" })
                });
                let sex = female.map_or("", |f| if f { "female " } else { "male " });
                format!("{hello} {name}, the {align}{sex}{race} {role}, welcome back to NetHack!")
            }
            Locale::Uk => {
                let sex = female.map_or("", |f| {
                    if f {
                        ", жінка"
                    } else {
                        ", чоловік"
                    }
                });
                let align = align.map_or(String::new(), |(adrift, a)| {
                    let astray = if adrift { "тимчасовий " } else { "" };
                    format!(", {astray}світогляд: {a}")
                });
                format!("{hello}, {name} — {role} ({race}{sex}{align})! З поверненням до NetHack!")
            }
        }
    }

    /// C `reroll_menu`: the title of its menu, and the question a closed one leaves.
    pub fn reroll_this_character(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Reroll this character?",
            Locale::Uk => "Створити персонажа заново?",
        }
    }

    /// C `reroll_menu`'s two choices.
    pub fn reroll_row(again: bool, locale: Locale) -> &'static str {
        match (again, locale) {
            (false, Locale::En) => "start the game with this character",
            (true, Locale::En) => "reroll another character",
            (false, Locale::Uk) => "почати гру з цим персонажем",
            (true, Locale::Uk) => "створити іншого персонажа",
        }
    }

    /// C `reroll_menu`: "St:%s Dx:%d Co:%d In:%d Wi:%d Ch:%d", with the labels of the status line.
    pub fn reroll_attributes(values: [String; 6], locale: Locale) -> String {
        let labels = ["St", "Dx", "Co", "In", "Wi", "Ch"];
        let each = labels.into_iter().zip(values);
        let each = each.map(|(l, v)| format!("{}:{v}", Messages::status_label(l, locale)));
        each.collect::<Vec<_>>().join(" ")
    }

    /// C `welcome` (allmain.c:865), to a hero who dies with her present form:
    /// "You're back, but you still feel dead inside."
    pub fn back_but_dead_inside(how: DeadInside, locale: Locale) -> String {
        let feel = match locale {
            Locale::En => "You're back, but you still feel",
            Locale::Uk => "Ви повернулися, але досі відчуваєте",
        };
        Messages::dead_inside(feel, how, locale)
    }

    /// C `welcome` (allmain.c:870), to a hallucinating hero before the greeting.
    pub fn filmed_undead_audience(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "NetHack is filmed in front of an undead studio audience.",
            Locale::Uk => "NetHack знімають у студії перед глядачами-нежиттю.",
        }
    }
}
