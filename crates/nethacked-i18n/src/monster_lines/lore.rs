//! The Oracle of Delphi and the novels (M8a R1: C rumors.c `doconsult`,
//! `outrumor`, `outoracle`; files.c `read_tribute`). The rumors, the oracles
//! and the passages themselves are C's data and English in every game.

use crate::{Locale, Messages};

/// How the Oracle tells a rumor (C `outrumor`, `BY_ORACLE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Telling {
    Offhandedly,
    Casually,
    Nonchalantly,
    Plainly,
}

/// The lines around a consultation and a novel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoreLine<'a> {
    /// `doconsult` of an angry Oracle: `Monnam`.
    InNoMood(&'a str),
    NoGold,
    NotEnoughGold,
    /// The question of the minor, or the `major`, consultation.
    Offer {
        major: bool,
        cost: i64,
        coin: &'a str,
    },
    /// `outrumor`: the rumor follows; the hero may be `deaf`.
    TrueToHerWord {
        how: Telling,
        deaf: bool,
    },
    /// `outoracle`: over an oracle, or the `special` one of a cheapskate.
    Intones {
        special: bool,
    },
    /// `read_tribute` without a passage of this title.
    ForeignTranslation(&'a str),
}

impl LoreLine<'_> {
    pub fn text(self, locale: Locale) -> String {
        match locale {
            Locale::En => self.en(),
            Locale::Uk => self.uk(),
        }
    }

    fn en(self) -> String {
        match self {
            Self::InNoMood(who) => format!("{who} is in no mood for consultations."),
            Self::NoGold => "You have no gold.".into(),
            Self::NotEnoughGold => "You don't even have enough gold for that!".into(),
            Self::Offer { major, cost, coin } => {
                let asked = match major {
                    false => "Wilt thou settle for a minor consultation?",
                    true => "Then dost thou desire a major one?",
                };
                format!("\"{asked}\" ({cost} {coin})")
            }
            Self::TrueToHerWord { how, deaf } => {
                let how = match how {
                    Telling::Offhandedly => "offhandedly ",
                    Telling::Casually => "casually ",
                    Telling::Nonchalantly => "nonchalantly ",
                    Telling::Plainly => "",
                };
                let says = Messages::says(deaf, Locale::En);
                format!("True to her word, the Oracle {how}{says}: ")
            }
            Self::Intones { special: true } => {
                "The Oracle scornfully takes all your gold and says:".into()
            }
            Self::Intones { special: false } => {
                "The Oracle meditates for a moment and then intones:".into()
            }
            Self::ForeignTranslation(title) => {
                format!("It seems to be an incomprehensible foreign translation of \"{title}\"!")
            }
        }
    }

    fn uk(self) -> String {
        match self {
            Self::InNoMood(who) => format!("{who} не в настрої давати поради."),
            Self::NoGold => "У вас немає золота.".into(),
            Self::NotEnoughGold => "Вам навіть на це не вистачить золота!".into(),
            Self::Offer { major, cost, coin } => {
                let asked = match major {
                    false => "Чи вдовольнишся ти малою порадою?",
                    true => "То, може, бажаєш великої?",
                };
                format!("«{asked}» ({cost} {coin})")
            }
            Self::TrueToHerWord { how, deaf } => {
                let how = match how {
                    Telling::Offhandedly => "мимохідь ",
                    Telling::Casually => "невимушено ",
                    Telling::Nonchalantly => "байдуже ",
                    Telling::Plainly => "",
                };
                let says = Messages::says(deaf, Locale::Uk);
                format!("Вірна своєму слову, пророчиця {how}{says}: ")
            }
            Self::Intones { special: true } => {
                "Пророчиця зневажливо забирає все ваше золото й каже:".into()
            }
            Self::Intones { special: false } => {
                "Пророчиця хвилину розмірковує, а тоді виголошує:".into()
            }
            Self::ForeignTranslation(title) => {
                format!("Схоже, це незбагненний іноземний переклад «{title}»!")
            }
        }
    }
}
