//! The lines of the tutorial's questions and of the Amulet's wish.

use crate::Messages;
use nethacked_types::Locale;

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
        "C `ask_do_tutorial`'s title.",
        tutorial_question,
        "Do you want a tutorial?",
        "Бажаєте пройти навчання?"
    );
    line!(
        "C `ask_do_tutorial`'s note.",
        tutorial_skip,
        "Put \"OPTIONS=!tutorial\" in your configuration file to skip this query.",
        "Додайте \"OPTIONS=!tutorial\" у файл налаштувань, щоб не бачити цього запитання."
    );
    line!(
        "C `ask_do_tutorial`'s second asking.",
        tutorial_choose,
        "(Please choose 'y' or 'n'.)",
        "(Оберіть 'y' або 'n'.)"
    );
    line!(
        "C `done2`'s question in the tutorial.",
        leave_tutorial,
        "Switch from the tutorial back to regular play?",
        "Повернутися з навчання до звичайної гри?"
    );
    line!(
        "C `done2`'s way back.",
        resuming_play,
        "Resuming regular play.",
        "Звичайна гра триває."
    );
    line!(
        "C `moveloop_core`'s line before the Amulet's wish.",
        amulet_wish,
        "The Amulet is bestowing a wish upon you!",
        "Амулет дарує вам бажання!"
    );

    /// C `ask_do_tutorial`'s two choices.
    pub fn tutorial_row(yes: bool, locale: Locale) -> &'static str {
        match (yes, locale) {
            (true, Locale::En) => "Yes, do a tutorial",
            (false, Locale::En) => "No, just start play",
            (true, Locale::Uk) => "Так, пройти навчання",
            (false, Locale::Uk) => "Ні, просто почати гру",
        }
    }
}
