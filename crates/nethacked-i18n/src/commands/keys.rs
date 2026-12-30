//! What the commands do that only `&` names: those a frontend answers itself.

use crate::{Locale, Messages};

impl Messages {
    /// C `cmd.c get_count`: `Sprintf(qbuf, "Count: %ld", cnt)`.
    pub fn count_prompt(count: u32, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Count: {count}"),
            Locale::Uk => format!("Кількість: {count}"),
        }
    }

    /// C `cmd.c get_count`: a count erased to nothing, `Sprintf(qbuf, "Count: ")`.
    pub fn count_erased(locale: Locale) -> String {
        match locale {
            Locale::En => "Count: ".to_string(),
            Locale::Uk => "Кількість: ".to_string(),
        }
    }

    /// C wintty.c `process_menu_window`: `tty_getlin("Search for:", ...)`.
    pub fn search_for(locale: Locale) -> String {
        match locale {
            Locale::En => "Search for:".to_string(),
            Locale::Uk => "Шукати:".to_string(),
        }
    }
}

/// [`super::command_help_uk`] of them.
pub(super) fn command_help_uk_keys(name: &str) -> Option<&'static str> {
    Some(match name {
        "#" => "увести й виконати розширену команду",
        "?" => "перелічити всі розширені команди",
        "exploremode" => "перейти в режим дослідження",
        "optionsfull" => "показати всі налаштування і, якщо треба, змінити їх",
        "perminv" => "прокрутити постійне вікно інвентаря",
        "redraw" => "перемалювати екран",
        "shell" => "вийти з гри в командну оболонку ('exit' поверне назад)",
        "suspend" => "відкласти гру на задній план ('fg' поверне назад)",
        "toggle" => "перемкнути опцію",
        "version" => "показати, з якими опціями зібрано цю версію NetHack",
        "wizdetect" => "виявити приховане поблизу",
        "wizgenesis" => "створити чудовисько",
        "wizidentify" => "розпізнати всі речі в інвентарі",
        "wizlevelport" => "телепортуватися на інший рівень",
        "wizmap" => "нанести рівень на мапу",
        "wizwish" => "загадати бажання",
        "rushwest" => "ривок на захід (ліворуч)",
        "rushnorthwest" => "ривок на північний захід (ліворуч угору)",
        "rushnorth" => "ривок на північ (угору)",
        "rushnortheast" => "ривок на північний схід (праворуч угору)",
        "rusheast" => "ривок на схід (праворуч)",
        "rushsoutheast" => "ривок на південний схід (праворуч униз)",
        "rushsouth" => "ривок на південь (униз)",
        "rushsouthwest" => "ривок на південний захід (ліворуч униз)",
        _ => return None,
    })
}
