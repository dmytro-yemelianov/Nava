//! The lines of `$`, of a monster's belongings, of `#wipe` and of the prefix `m`.

use nethacked_types::Locale;

use crate::grammar::s_suffix;
use crate::imagined::your_part_uk;
use crate::Messages;

impl Messages {
    /// `$` with `verbose`: what is in the purse (`gold`, its unit) and, as far as she
    /// knows, in her containers (`hidden`, its unit where the purse is empty).
    // C: invent.c doprgold
    pub fn your_wallet(gold: (i64, &str), hidden: (i64, &str), locale: Locale) -> String {
        let ((gold, unit), (hidden, other)) = (gold, hidden);
        let (empty, stashed) = (gold == 0, hidden != 0);
        match locale {
            Locale::En => {
                let wallet = match empty {
                    true => "Your wallet is empty".to_string(),
                    false => format!("Your wallet contains {gold} {unit}"),
                };
                let (but, what) = if empty {
                    ("but", other)
                } else {
                    ("and", "more")
                };
                match stashed {
                    true => format!(
                        "{wallet}, {but} you have {hidden} {what} stashed away in your pack."
                    ),
                    false => format!("{wallet}."),
                }
            }
            Locale::Uk => {
                let wallet = match empty {
                    true => "Ваш гаманець порожній".to_string(),
                    false => format!("У вашому гаманці {gold} {unit}"),
                };
                match (stashed, empty) {
                    (false, _) => format!("{wallet}."),
                    (_, true) => format!("{wallet}, але в торбі сховано {hidden} {other}."),
                    (_, false) => format!("{wallet}, і ще {hidden} сховано в торбі."),
                }
            }
        }
    }

    /// `$` without `verbose`.
    // C: invent.c doprgold
    pub fn carrying_in_all(total: i64, unit: &str, locale: Locale) -> String {
        match (locale, total) {
            (Locale::En, 0) => "You have no money.".into(),
            (Locale::En, _) => format!("You are carrying a total of {total} {unit}."),
            (Locale::Uk, 0) => "У вас немає грошей.".into(),
            (Locale::Uk, _) => format!("Усього ви несете {total} {unit}."),
        }
    }

    /// The title of the list of what `who` has.
    // C: invent.c display_minventory
    pub fn possessions(who: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{} possessions:", s_suffix(who)),
            Locale::Uk => format!("Речі ({who}):"),
        }
    }

    /// `#wipe` with no cream on her `face`.
    // C: do.c dowipe
    pub fn face_already_clean(face: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Your {face} is already clean."),
            Locale::Uk => {
                let your = your_part_uk(face).unwrap_or_else(|| "ваше обличчя".into());
                format!("{} вже чисте.", crate::capitalize_first(&your))
            }
        }
    }

    /// She is interrupted while she wipes her `face`.
    // C: do.c dowipe; allmain.c stop_occupation
    pub fn stop_wiping(face: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("You stop wiping off your {face}."),
            Locale::Uk => "Ви перестаєте витиратися.".into(),
        }
    }

    /// `m` typed twice.
    // C: cmd.c do_reqmenu
    pub fn double_m_prefix(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Double m prefix, canceled.",
            Locale::Uk => "Префікс m двічі: скасовано.",
        }
    }

    /// `m` before the command `name` typed after `#`, which then runs without it.
    // C: cmd.c doextcmd
    pub fn m_prefix_no_effect(name: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("'m' prefix has no effect for the {name} command."),
            Locale::Uk => format!("Префікс 'm' не діє на команду {name}."),
        }
    }

    /// `m` before the command `name`, which does not take it.
    // C: cmd.c rhack
    pub fn no_m_prefix(name: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("The {name} command does not accept 'm' prefix."),
            Locale::Uk => format!("Команда {name} не приймає префікса 'm'."),
        }
    }
}
