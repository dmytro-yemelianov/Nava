//! The words of the options, of the menus of an object and of a square, and
//! of the help (M8b U1). Each table is keyed by C's English text, with C's
//! `%s` left for the name the engine puts in. The names that go in are the
//! caller's to localize. The encyclopedia and the rumors stay English.

use nethacked_types::Locale;

/// One table of texts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Words {
    /// The name an option is shown by, keyed by C's name of it.
    OptionName,
    /// `optlist.h`'s description of an option.
    OptionDescription,
    /// A value of an option, a section of the menu, or a row of a choice.
    OptionValue,
    /// The rows and the title of `iactions.c itemactions`.
    ObjectMenu,
    /// The rows and the title of `cmd.c there_cmd_menu`.
    SquareMenu,
    /// The headings and prompts of the help and of the menus of options.
    HelpHeading,
    /// What the setter of an option says.
    Setter,
    /// The words of `botl.c weapon_status`, `armor_status` and `terrain_descr[]`.
    StatusField,
}

impl Words {
    fn table(self) -> &'static str {
        match self {
            Self::OptionName => include_str!("../data/words/option_names.tbl"),
            Self::OptionDescription => include_str!("../data/words/option_descriptions.tbl"),
            Self::OptionValue => include_str!("../data/words/option_values.tbl"),
            Self::ObjectMenu => include_str!("../data/words/object_menu.tbl"),
            Self::SquareMenu => include_str!("../data/words/square_menu.tbl"),
            Self::HelpHeading => include_str!("../data/words/help_headings.tbl"),
            Self::Setter => include_str!("../data/words/setter.tbl"),
            Self::StatusField => include_str!("../data/words/status_fields.tbl"),
        }
    }

    /// The `(key, Ukrainian)` rows of the table.
    pub fn rows(self) -> impl Iterator<Item = (&'static str, &'static str)> {
        self.table().lines().filter_map(|row| row.split_once('|'))
    }

    /// The Ukrainian of `en`; `None` when the table has no row for it.
    pub fn uk(self, en: &str) -> Option<&'static str> {
        self.rows().find(|(key, _)| *key == en).map(|(_, uk)| uk)
    }

    /// `en` in `locale`, or `en` itself when the table has no row for it. An
    /// option's name is C's own in English.
    pub fn say(self, en: &str, locale: Locale) -> &str {
        match locale {
            Locale::En => en,
            Locale::Uk => self.uk(en).unwrap_or(en),
        }
    }

    /// [`Words::say`] of the format `en`, with `args` in place of its `%s`,
    /// in order.
    pub fn fill(self, en: &str, args: &[&str], locale: Locale) -> String {
        let mut parts = self.say(en, locale).split("%s");
        let mut line = parts.next().unwrap_or_default().to_string();
        let mut args = args.iter();
        for part in parts {
            line.push_str(args.next().copied().unwrap_or_default());
            line.push_str(part);
        }
        line
    }
}

/// The help text that takes the place of C's `dat/<file>`, written for this
/// game; `None` for a file that stays C's.
pub fn help_text(file: &str, locale: Locale) -> Option<&'static str> {
    macro_rules! both {
        ($name:literal) => {
            (
                include_str!(concat!("../data/words/help/", $name, ".en.txt")),
                include_str!(concat!("../data/words/help/", $name, ".uk.txt")),
            )
        };
    }
    // typed: C's name of a help file, pager.c dispfile_help and its neighbours
    let (en, uk) = match file {
        "help" => both!("help"),
        "hh" => both!("hh"),
        "opthelp" => both!("opthelp"),
        "optmenu" => both!("optmenu"),
        _ => return None,
    };
    Some(match locale {
        Locale::En => en,
        Locale::Uk => uk,
    })
}
