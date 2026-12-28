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
    /// The note of a host whose own start screen turns the question off by `key`.
    pub fn tutorial_skip_key(key: char, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Press {key} on the start screen to skip this query."),
            Locale::Uk => {
                format!("Натисніть {key} на початковому екрані, щоб не бачити цього запитання.")
            }
        }
    }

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

    line!(
        "C `maybe_do_tutorial`'s line on the way in.",
        entering_tutorial,
        "Entering the tutorial.",
        "Починається навчання."
    );
    line!(
        "`tutorial` (nhlua.c) to a hero who comes in.",
        tutorial_armor_off,
        "Note that your AC changed because your armor has been removed for the tutorial.",
        "Зауважте, що ваш КБ змінився, бо на час навчання з вас зняли обладунки."
    );
    line!(
        "`tutorial_turn` (dat/nhlib.lua) to a hungry hero.",
        tutorial_hungry,
        "Looks like you're getting hungry.  You'll starve to death, unless you eat something.",
        "Схоже, ви зголодніли.  Ви помрете з голоду, якщо чогось не з'їсте."
    );

    /// `tutorial_turn` (dat/nhlib.lua): the key that eats.
    pub fn tutorial_eat(key: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Comestibles are eaten with '{key}'"),
            Locale::Uk => format!("Їстівне їдять клавішею '{key}'"),
        }
    }

    /// C `nhl_gamestate`'s line on the way out of the tutorial.
    pub fn resetting_time(moves: u64, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Resetting time to move #{moves}."),
            Locale::Uk => format!("Час повернуто до ходу №{moves}."),
        }
    }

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
