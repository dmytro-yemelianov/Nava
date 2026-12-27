//! Texts of `;`, `/` and the encyclopedia (C pager.c `do_look`, `checkfile`,
//! `do_supplemental_info`, `add_quoted_engraving`). The encyclopedia itself is English.

use nethacked_types::Locale;

use crate::Messages;

impl Messages {
    /// A row of `/`'s menu, by the letter that picks it.
    pub fn look_row(pick: char, locale: Locale) -> &'static str {
        let (en, uk) = match pick {
            '/' => ("something on the map", "щось на мапі"),
            'i' => ("something you're carrying", "щось із того, що ви несете"),
            '?' => (
                "something else (by symbol or name)",
                "щось інше (за символом або назвою)",
            ),
            'm' => ("nearby monsters", "чудовиська поблизу"),
            'M' => ("all monsters shown on map", "усі чудовиська на мапі"),
            'o' => ("nearby objects", "предмети поблизу"),
            'O' => ("all objects shown on map", "усі предмети на мапі"),
            't' => ("nearby traps", "пастки поблизу"),
            'T' => (
                "all seen or remembered traps",
                "усі бачені або пам'ятні пастки",
            ),
            'e' => ("nearby engravings", "написи поблизу"),
            _ => (
                "all seen or remembered engravings",
                "усі бачені або пам'ятні написи",
            ),
        };
        match locale {
            Locale::En => en,
            Locale::Uk => uk,
        }
    }

    /// What a warning hides (C `do_screen_description`).
    pub fn with_a_boulder(locale: Locale) -> &'static str {
        match locale {
            Locale::En => " co-located with a boulder",
            Locale::Uk => " на місці валуна",
        }
    }

    /// C `add_quoted_engraving`: what follows the name of an engraving or a grave (`stone`);
    /// `read` is the text the hero remembers.
    pub fn quoted_engraving(read: Option<&str>, stone: bool, locale: Locale) -> String {
        match (locale, read, stone) {
            (Locale::En, Some(text), true) => format!(" with headstone reading: \"{text}\""),
            (Locale::En, Some(text), false) => format!(" with remembered text: \"{text}\""),
            (Locale::En, None, true) => " whose headstone you haven't read".into(),
            (Locale::En, None, false) => " that you haven't read".into(),
            (Locale::Uk, Some(text), true) => format!(", на надгробку: \"{text}\""),
            (Locale::Uk, Some(text), false) => format!(", ви пам'ятаєте: \"{text}\""),
            (Locale::Uk, None, true) => ", надгробок ви не читали".into(),
            (Locale::Uk, None, false) => ", який ви не читали".into(),
        }
    }

    /// C `checkfile`'s question before a text of the encyclopedia, in at most 127 characters.
    pub fn more_info(name: &str, locale: Locale) -> String {
        let prompt = match locale {
            Locale::En => "More info about \"",
            Locale::Uk => "Докладніше про \"",
        };
        let room = 127 - (prompt.chars().count() + 2);
        let name: String = name.chars().take(room).collect();
        format!("{prompt}{name}\"?")
    }

    /// C `checkfile`, of a word without an entry.
    pub fn no_information(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "You don't have any information on those things.",
            Locale::Uk => "У вас немає жодних відомостей про таке.",
        }
    }

    /// C `suptext1`: the orc `name` of the `gang` that sacked the Gnomish Mines' town.
    pub fn marauder(name: &str, gang: &str, locale: Locale) -> Vec<String> {
        match locale {
            Locale::En => vec![
                format!("{name} is a member of a marauding horde of orcs"),
                "rumored to have brutally attacked and plundered".into(),
                "the ordinarily sheltered town that is located ".into(),
                "deep within The Gnomish Mines.".into(),
                String::new(),
                "The members of that vicious horde proudly and ".into(),
                "defiantly acclaim their allegiance to their".into(),
                format!("leader {gang} in their names."),
            ],
            Locale::Uk => vec![
                format!("{name} належить до орди орків-мародерів,"),
                "яка, за чутками, жорстоко напала на зазвичай".into(),
                "спокійне містечко в глибині Гномських копалень".into(),
                "і розграбувала його.".into(),
                String::new(),
                "Члени цієї лютої орди гордо й зухвало".into(),
                "засвідчують у своїх іменах вірність".into(),
                format!("ватажкові, якого звати {gang}."),
            ],
        }
    }

    /// C `suptext2`: the orc `name` who sells what the horde stole.
    pub fn orc_fence(name: &str, locale: Locale) -> Vec<String> {
        let rest = match locale {
            Locale::En => [
                "a nefarious orc who is known to acquire property",
                "from thieves and sell it off for profit.",
                "",
                "The perpetrator was last seen hanging around the",
                "stairs leading to the Gnomish Mines.",
            ],
            Locale::Uk => [
                "лиходія-орка, який скуповує в злодіїв крадене",
                "й перепродує його з зиском.",
                "",
                "Востаннє зловмисника бачили біля сходів,",
                "що ведуть до Гномських копалень.",
            ],
        };
        let first = match locale {
            Locale::En => format!("\"{name}\" is the common dungeon name of"),
            Locale::Uk => format!("\"{name}\" — так у підземеллі називають"),
        };
        std::iter::once(first)
            .chain(rest.map(String::from))
            .collect()
    }
}
