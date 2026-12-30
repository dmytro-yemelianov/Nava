//! The lines of the cursor (C getpos.c): its help, its menu and what a key of it answers.
//! The names of the keys are the same in both languages.

use nethacked_types::Locale;

use crate::{an, Messages};

/// C `enum gloctypes`: what a pair of keys of the cursor steps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gloc {
    /// `m`, `M`
    Mons,
    /// `o`, `O`
    Objs,
    /// `d`, `D`
    Door,
    /// `x`, `X`: a square next to an unexplored one.
    Explore,
    /// `a`, `A`
    Interesting,
    /// `z`, `Z`: a square the question takes.
    Valid,
}

/// C `enum getloc_filters`: which squares the cursor steps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gfilter {
    None,
    /// In sight.
    View,
    /// In the room or the corridor she is in.
    Area,
}

/// A line of the cursor's help.
// C: getpos.c getpos_help, getpos_help_keyxhelp
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GetposHelp<'a> {
    Move(&'a str),
    FastMove {
        skip: bool,
    },
    Prefix,
    Symbol,
    Yourself,
    /// A pair of keys: the next one, the one before.
    Pair {
        keys: (char, char),
        gloc: Gloc,
        filter: Gfilter,
        menu: bool,
    },
    /// `*`; `skip`: what it changes to.
    Moveskip {
        skip: bool,
    },
    Menu,
    Filter,
    Valid,
    Marks,
    Describe,
    /// The keys that pick; `look`: four of them do, each in its way.
    Pick {
        look: bool,
    },
    PickVerbose,
    /// `asks`: "more info" is offered.
    PickAsk {
        asks: bool,
    },
    PickQuick,
    PickOnce,
    Leave,
}

/// What the cursor says after a key.
// C: getpos.c getpos, getpos_toggle_*, getpos_menu
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GetposLine<'a> {
    Autodescribe {
        verbose: bool,
        on: bool,
    },
    Filter(Gfilter),
    Menu(bool),
    Moveskip(bool),
    NoSuchFeature(char),
    /// `force`: the cursor stays, and the line tells which keys there are.
    UnknownKey {
        key: &'a str,
        force: bool,
        /// The keys that walk west, south, north and east.
        ways: [&'a str; 4],
    },
    Done,
    /// The menu of the things has no row.
    NoTargets(Gloc, Gfilter),
}

impl Gfilter {
    // C: getpos.c gloc_filtertxt
    fn text(self, locale: Locale) -> &'static str {
        let (en, uk) = match self {
            Self::None => ("", ""),
            Self::View => (" in view", " у полі зору"),
            Self::Area => (" in this area", " у цій місцині"),
        };
        say(locale, en, uk)
    }
}

impl Gloc {
    /// C's four texts: all of them, one, the next or the one before, the menu's.
    // C: getpos.c gloc_descr
    fn english(self) -> [&'static str; 4] {
        match self {
            Self::Mons => [
                "any monsters",
                "monster",
                "next/previous monster",
                "monsters",
            ],
            Self::Objs => ["any items", "item", "next/previous object", "objects"],
            Self::Door => [
                "any doors",
                "door",
                "next/previous door or doorway",
                "doors or doorways",
            ],
            Self::Explore => [
                "any unexplored areas",
                "unexplored area",
                "unexplored location",
                "locations next to unexplored locations",
            ],
            Self::Interesting => [
                "anything interesting",
                "interesting thing",
                "anything interesting",
                "anything interesting",
            ],
            Self::Valid => [
                "any valid locations",
                "valid location",
                "valid location",
                "valid locations",
            ],
        }
    }

    /// The same in Ukrainian: after "не бачите", "оберіть", "навести курсор на", "меню:".
    fn ukrainian(self) -> [&'static str; 4] {
        match self {
            Self::Mons => [
                "жодного чудовиська",
                "чудовисько",
                "наступне чи попереднє чудовисько",
                "чудовиська",
            ],
            Self::Objs => [
                "жодного предмета",
                "предмет",
                "наступний чи попередній предмет",
                "предмети",
            ],
            Self::Door => [
                "жодних дверей",
                "двері",
                "наступні/попередні двері чи отвір",
                "двері й дверні отвори",
            ],
            Self::Explore => [
                "жодної недослідженої місцевості",
                "недосліджену місцевість",
                "місце поруч із недослідженим",
                "місця поруч із недослідженими",
            ],
            Self::Interesting => [
                "нічого цікавого",
                "щось цікаве",
                "щось цікаве",
                "усе цікаве",
            ],
            Self::Valid => [
                "жодного придатного місця",
                "придатне місце",
                "придатне місце",
                "придатні місця",
            ],
        }
    }
}

fn say(locale: Locale, en: &'static str, uk: &'static str) -> &'static str {
    match locale {
        Locale::En => en,
        Locale::Uk => uk,
    }
}

// C: getpos.c getpos_help, fastmovemode
fn fast_mode(skip: bool, locale: Locale) -> &'static str {
    match skip {
        false => say(locale, "8 units at a time", "по 8 клітинок"),
        true => say(locale, "skipping same glyphs", "минаючи однакові символи"),
    }
}

// C: getpos.c getpos_help_keyxhelp
fn pair_help(
    (next, prev): (char, char),
    gloc: Gloc,
    filter: Gfilter,
    menu: bool,
    locale: Locale,
) -> String {
    let filtertxt = filter.text(locale);
    match locale {
        Locale::En => {
            let explore = gloc == Gloc::Explore;
            let filtertxt = match explore && menu && filter == Gfilter::Area {
                true => " in area", // C shortens it to keep the line in 80 columns
                false => filtertxt,
            };
            let does = match (menu, explore) {
                (true, _) => "get a menu of ",
                (false, true) => "move the cursor next to an ",
                (false, false) => "move the cursor to ",
            };
            let what = gloc.english()[2 + usize::from(menu)];
            format!("Use '{next}'/'{prev}' to {does}{what}{filtertxt}.")
        }
        Locale::Uk => {
            let does = match menu {
                true => "меню:",
                false => "навести курсор на",
            };
            let what = gloc.ukrainian()[2 + usize::from(menu)];
            format!("'{next}'/'{prev}' — {does} {what}{filtertxt}.")
        }
    }
}

impl GetposHelp<'_> {
    pub fn text(self, locale: Locale) -> String {
        match (self, locale) {
            (Self::Move(goal), Locale::En) => {
                return format!("Use 'h', 'j', 'k', 'l' to move the cursor to {goal}.")
            }
            (Self::Move(goal), Locale::Uk) => {
                return format!("'h', 'j', 'k', 'l' — навести курсор на {goal}.")
            }
            (Self::FastMove { skip }, _) => {
                let (en, uk) = (
                    "Use 'H', 'J', 'K', 'L' to fast-move the cursor, ",
                    "'H', 'J', 'K', 'L' — швидко рухати курсор, ",
                );
                return format!("{}{}.", say(locale, en, uk), fast_mode(skip, locale));
            }
            (Self::Moveskip { skip }, _) => {
                let (en, uk) = (
                    "Use '*' to change fast-move mode to ",
                    "'*' — змінити швидкий рух на такий: ",
                );
                return format!("{}{}.", say(locale, en, uk), fast_mode(skip, locale));
            }
            (
                Self::Pair {
                    keys,
                    gloc,
                    filter,
                    menu,
                },
                _,
            ) => return pair_help(keys, gloc, filter, menu, locale),
            _ => {}
        }
        let (en, uk) = self.fixed();
        say(locale, en, uk).to_string()
    }

    /// The lines without a part that changes.
    fn fixed(self) -> (&'static str, &'static str) {
        match self {
            Self::Prefix => (
                "(or prefix normal move with 'G' or 'g' to fast-move)",
                "(або 'G' чи 'g' перед звичайним рухом — швидкий рух)",
            ),
            Self::Symbol => (
                "Or enter a background symbol (ex. '<').",
                "Або введіть символ місцевості (напр. '<').",
            ),
            Self::Yourself => (
                "Use '@' to move the cursor on yourself.",
                "'@' — навести курсор на себе.",
            ),
            Self::Menu => (
                "Use '!' to toggle menu listing for possible targets.",
                "'!' — увімкнути чи вимкнути меню можливих цілей.",
            ),
            Self::Filter => (
                "Use '\"' to change the mode of limiting possible targets.",
                "'\"' — змінити обмеження можливих цілей.",
            ),
            Self::Valid => (
                "Use 'z' or 'Z' to move to valid locations.",
                "'z' чи 'Z' — перейти до придатних місць.",
            ),
            Self::Marks => (
                "Use '$' to toggle marking of valid locations.",
                "'$' — змінити позначення придатних місць.",
            ),
            Self::Describe => (
                "Use '#' to toggle automatic description.",
                "'#' — увімкнути чи вимкнути автоматичний опис.",
            ),
            _ => self.picks(),
        }
    }

    /// The lines of the keys that end the cursor. [`Self::text`] has said the rest.
    fn picks(self) -> (&'static str, &'static str) {
        match self {
            Self::Pick { look: false } => (
                "Type a '.' when you are at the right place.",
                "Натисніть '.', коли курсор на потрібному місці.",
            ),
            Self::Pick { look: true } => (
                "Type a '.' or ',' or ';' or ':' when you are at the right place.",
                "Натисніть '.', ',', ';' чи ':', коли курсор на потрібному місці.",
            ),
            Self::PickVerbose => (
                "  ':' describe current spot, show 'more info', move to another spot.",
                "  ':' описати місце, показати «більше відомостей», перейти до іншого.",
            ),
            Self::PickAsk { asks: true } => (
                "  '.' describe current spot, prompt if 'more info', move to another spot;",
                "  '.' описати місце, запитати про «більше відомостей», перейти до іншого;",
            ),
            Self::PickAsk { asks: false } => (
                "  '.' describe current spot, move to another spot;",
                "  '.' описати місце, перейти до іншого;",
            ),
            Self::PickQuick => (
                "  ',' describe current spot, move to another spot;",
                "  ',' описати місце, перейти до іншого;",
            ),
            Self::PickOnce => (
                "  ';' describe current spot, stop looking at things;",
                "  ';' описати місце й більше не оглядати;",
            ),
            Self::Leave => (
                "Type Space or Escape when you're done.",
                "Натисніть пробіл чи Escape, коли закінчите.",
            ),
            _ => ("", ""),
        }
    }
}

// C: getpos.c getpos, NHKF_GETPOS_AUTODESC
fn describing(verbose: bool, on: bool, locale: Locale) -> String {
    let (en, uk) = match verbose {
        true => ("of features under cursor ", "того, що під курсором, "),
        false => ("", ""),
    };
    let what = say(locale, en, uk);
    match locale {
        Locale::En => {
            let state = if on { "on" } else { "off" };
            format!("Automatic description {what}is {state}.")
        }
        Locale::Uk => {
            let state = if on {
                "увімкнено"
            } else {
                "вимкнено"
            };
            format!("Автоматичний опис {what}{state}.")
        }
    }
}

impl GetposLine<'_> {
    pub fn text(self, locale: Locale) -> String {
        let en = locale == Locale::En;
        match self {
            Self::Autodescribe { verbose, on } => describing(verbose, on, locale),
            Self::NoSuchFeature(sym) if en => format!("Can't find dungeon feature '{sym}'."),
            Self::NoSuchFeature(sym) => format!("Такої місцевості, як '{sym}', не знайдено."),
            Self::UnknownKey { key, force, ways } => {
                let [w, s, n, e] = ways;
                let note = match (force, en) {
                    (true, true) => format!("use '{w}', '{s}', '{n}', '{e}' or '.'"),
                    (true, false) => format!("є '{w}', '{s}', '{n}', '{e}' чи '.'"),
                    (false, _) => say(locale, "aborted", "скасовано").to_string(),
                };
                let opening = say(locale, "Unknown direction", "Невідомий напрямок");
                format!("{opening}: '{key}' ({note}).")
            }
            Self::NoTargets(gloc, filter) => {
                let seen = filter == Gfilter::View;
                match locale {
                    Locale::En => {
                        let verb = if seen { "see" } else { "detect" };
                        format!("You cannot {verb} {}.", gloc.english()[0])
                    }
                    Locale::Uk => {
                        let verb = if seen {
                            "бачите"
                        } else {
                            "знаходите"
                        };
                        format!("Ви не {verb} {}.", gloc.ukrainian()[0])
                    }
                }
            }
            Self::Filter(_) | Self::Menu(_) | Self::Moveskip(_) | Self::Done => {
                let (en, uk) = self.fixed();
                say(locale, en, uk).to_string()
            }
        }
    }

    // C: getpos.c getpos_toggle_*, view_filters
    fn fixed(self) -> (&'static str, &'static str) {
        match self {
            Self::Filter(Gfilter::None) => ("Not limiting targets.", "Цілі не обмежено."),
            Self::Filter(Gfilter::View) => (
                "Limiting targets to those in sight.",
                "Цілі обмежено тими, що в полі зору.",
            ),
            Self::Filter(Gfilter::Area) => (
                "Limiting targets to those in same area.",
                "Цілі обмежено тими, що в тій самій місцевості.",
            ),
            Self::Menu(true) => (
                "Using a menu to show possible targets for 'm|M', 'o|O', 'd|D', and 'x|X'.",
                "Можливі цілі для 'm|M', 'o|O', 'd|D' та 'x|X' показує меню.",
            ),
            Self::Menu(false) => (
                "Not using a menu to show possible targets.",
                "Можливі цілі показано без меню.",
            ),
            Self::Moveskip(true) => (
                "Skipping over similar terrain when fastmoving the cursor.",
                "Швидкий рух курсора минає однакову місцевість.",
            ),
            Self::Moveskip(false) => (
                "Not skipping over similar terrain when fastmoving the cursor.",
                "Швидкий рух курсора не минає однакової місцевості.",
            ),
            _ => ("Done.", "Готово."),
        }
    }
}

impl Messages {
    /// The goal that a line of [`Self::move_cursor_to`] names.
    // C: getpos.c getpos, its argument `goal`
    pub fn cursor_goal(line: &str, locale: Locale) -> Option<&str> {
        let opening = say(locale, "Move cursor to ", "Наведіть курсор на ");
        line.strip_prefix(opening)?.strip_suffix(':')
    }

    /// The title of the menu of the cursor's things; `travel`: she picks where to go.
    // C: getpos.c getpos_menu
    pub fn pick_target(gloc: Gloc, filter: Gfilter, travel: bool, locale: Locale) -> String {
        let (what, of) = match locale {
            Locale::En => (
                format!("Pick {}", an(gloc.english()[1])),
                " for travel destination",
            ),
            Locale::Uk => (
                format!("Оберіть {}", gloc.ukrainian()[1]),
                " як мету подорожі",
            ),
        };
        let of = if travel { of } else { "" };
        format!("{what}{}{of}", filter.text(locale))
    }

    /// What follows the description of a square the question does not take.
    // C: getpos.c auto_describe
    pub fn invalid_target(locale: Locale) -> &'static str {
        say(locale, " (invalid target)", " (непридатна ціль)")
    }

    // C: getpos.c auto_describe
    pub fn no_travel_path(locale: Locale) -> &'static str {
        say(locale, " (no travel path)", " (туди немає шляху)")
    }
}
