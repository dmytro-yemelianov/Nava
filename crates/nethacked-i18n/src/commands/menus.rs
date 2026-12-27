//! The Ukrainian descriptions of the commands of options, menus and help.

/// [`command_help_uk`] for the commands of M8b.
pub(super) fn command_help_uk_menus(name: &str) -> Option<&'static str> {
    Some(match name {
        "reqmenu" => "префікс: попросити меню для наступної команди",
        "options" => "показати та змінити налаштування",
        "autopickup" => "увімкнути або вимкнути автопідбирання",
        "droptype" => "викинути речі вибраних типів",
        "showgold" => "показати, скільки у вас золота",
        "wipe" => "витерти обличчя",
        "lookaround" => "описати, що видно навколо",
        "help" => "показати довідку",
        "whatdoes" => "сказати, що робить клавіша",
        "versionshort" => "показати версію гри",
        "history" => "показати довгу версію та історію гри",
        "repeat" => "повторити попередню команду",
        "exploremode" => "перейти в режим дослідження",
        "herecmdmenu" => "меню того, що можна зробити тут",
        "therecmdmenu" => "меню того, що можна зробити поруч",
        _ => return None,
    })
}
