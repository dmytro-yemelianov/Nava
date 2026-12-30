//! Texts of the end of the game: the DYWYPI questions and pages (C `end.c
//! disclose`, `insight.c`), the tombstone and summary (`rip.c`, `end.c
//! really_done`) and the score list (`topten.c`). Owned by the agent lane.

use crate::counts::uk_n;
use crate::{makeplural, t_item, Locale, Messages};

/// C `plur(n)`.
pub(crate) fn plur(n: i64) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

/// C `hacklib.c ordin`: "st", "nd", "rd" or "th".
pub fn ordin(n: i64) -> &'static str {
    let d = n % 10;
    if d == 0 || d > 3 || n % 100 / 10 == 1 {
        "th"
    } else if d == 1 {
        "st"
    } else if d == 2 {
        "nd"
    } else {
        "rd"
    }
}

/// C `end.c ends[]` ("when you %s") by `game_end_types` index.
fn ends(how: usize, locale: Locale) -> &'static str {
    const EN: [&str; 16] = [
        "died",
        "choked",
        "were poisoned",
        "starved",
        "drowned",
        "burned",
        "dissolved in the lava",
        "were crushed",
        "turned to stone",
        "turned into slime",
        "were genocided",
        "panicked",
        "were tricked",
        "quit",
        "escaped",
        "ascended",
    ];
    const UK: [&str; 16] = [
        "померли",
        "вдавилися",
        "отруїлися",
        "померли з голоду",
        "потонули",
        "згоріли",
        "розчинилися в лаві",
        "були розчавлені",
        "скам'яніли",
        "перетворилися на слиз",
        "були винищені",
        "запанікували",
        "були обдурені",
        "вийшли з гри",
        "втекли",
        "вознеслися",
    ];
    let table = if locale == Locale::Uk { UK } else { EN };
    table.get(how).copied().unwrap_or(table[0])
}

impl Messages {
    /// C `end.c disclose` and `insight.c list_vanquished`: the questions by
    /// `disclose` option letter (`i a v o`).
    pub fn disclose_question(key: char, locale: Locale) -> &'static str {
        match (key, locale) {
            ('i', Locale::En) => "Do you want your possessions identified?",
            ('i', Locale::Uk) => "Бажаєте розпізнати свої речі?",
            ('a', Locale::En) => "Do you want to see your attributes?",
            ('a', Locale::Uk) => "Бажаєте переглянути свої характеристики?",
            ('v', Locale::En) => "Do you want an account of creatures vanquished?",
            ('v', Locale::Uk) => "Бажаєте переглянути перелік переможених істот?",
            (_, Locale::En) => "Do you want to see the dungeon overview?",
            (_, Locale::Uk) => "Бажаєте переглянути огляд підземелля?",
        }
    }

    /// The question for her pack when a shopkeeper took it at the end.
    // C: part of end.c disclose
    pub fn what_you_had(quit: bool, locale: Locale) -> &'static str {
        match (quit, locale) {
            (true, Locale::En) => "Do you want to see what you had when you quit?",
            (true, Locale::Uk) => "Бажаєте переглянути, що ви мали, коли вийшли з гри?",
            (false, Locale::En) => "Do you want to see what you had when you died?",
            (false, Locale::Uk) => "Бажаєте переглянути, що ви мали перед смертю?",
        }
    }

    /// The question before her conducts, which names the achievements when she
    /// has one.
    // C: part of end.c disclose
    pub fn conduct_question(achieved: bool, locale: Locale) -> &'static str {
        match (achieved, locale) {
            (false, Locale::En) => "Do you want to see your conduct?",
            (false, Locale::Uk) => "Бажаєте переглянути свої обітниці?",
            (true, Locale::En) => "Do you want to see your conduct and achievements?",
            (true, Locale::Uk) => "Бажаєте переглянути свої обітниці й досягнення?",
        }
    }

    /// The end of a game that has lasted a billion turns.
    // C: allmain.c moveloop_core
    pub fn dungeon_capitulates(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "The dungeon capitulates.",
            Locale::Uk => "Підземелля здається.",
        }
    }

    /// C `end.c done2`.
    pub fn really_quit(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Really quit without saving?",
            Locale::Uk => "Справді вийти без збереження?",
        }
    }

    /// C `do.c doup` on the first level.
    pub fn no_return(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Beware, there will be no return!  Still climb?",
            Locale::Uk => "Обережно, повернення не буде!  Все одно піднятися?",
        }
    }

    /// The three words carved at the top of C's tombstone (`rip.c rip_txt`).
    pub fn rip_words(locale: Locale) -> [&'static str; 3] {
        match locale {
            Locale::En => ["REST", "IN", "PEACE"],
            Locale::Uk => ["СПОЧИВАЙ", "З", "МИРОМ"],
        }
    }

    /// C `role.c Goodbye`.
    pub fn goodbye(role: &str, locale: Locale) -> &'static str {
        match (role, locale) {
            ("Knight", Locale::En) => "Fare thee well",
            ("Knight", Locale::Uk) => "Бувай здоров",
            ("Samurai", _) => "Sayonara",
            ("Tourist", _) => "Aloha",
            ("Valkyrie", _) => "Farvel",
            (_, Locale::En) => "Goodbye",
            (_, Locale::Uk) => "Прощавай",
        }
    }

    /// C `really_done`: the title after an ascension.
    pub fn demigod(female: bool, locale: Locale) -> &'static str {
        match (female, locale) {
            (true, Locale::En) => "Demigoddess",
            (false, Locale::En) => "Demigod",
            (true, Locale::Uk) => "Напівбогиня",
            (false, Locale::Uk) => "Напівбог",
        }
    }

    /// C `really_done`: "%s %s the %s...".
    pub fn farewell(bye: &str, name: &str, role: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{bye} {name} the {role}..."),
            Locale::Uk => format!("{bye}, {name}, {role}..."),
        }
    }

    /// C `really_done` for an end that is neither an escape nor an
    /// ascension: "You died in X on dungeon level N with P points,".
    /// `level` is `None` where C names no level.
    pub fn ended_in(
        how: usize,
        dungeon: &str,
        level: Option<i32>,
        points: i64,
        locale: Locale,
    ) -> String {
        let verb = ends(how, locale);
        match locale {
            Locale::En => {
                let on = level.map_or(String::new(), |l| format!(" on dungeon level {l}"));
                format!(
                    "You {verb} in {dungeon}{on} with {points} point{},",
                    plur(points)
                )
            }
            Locale::Uk => {
                let on = level.map_or(String::new(), |l| format!(" на рівні {l}"));
                let pts = uk_n(points, "очком", "очками", "очками");
                let at = Self::into_place_uk(dungeon);
                format!("Ви {verb} {at} {dungeon}{on} з {pts},")
            }
        }
    }

    /// A death out of the dungeon, `in_heaven` or on the surface.
    // C: end.c really_done
    pub fn ended_beyond(how: usize, in_heaven: bool, points: i64, locale: Locale) -> String {
        match locale {
            Locale::En => {
                let verb = if in_heaven {
                    "passed away"
                } else {
                    ends(how, locale)
                };
                let s = plur(points);
                format!("You {verb} beyond the confines of the dungeon with {points} point{s},")
            }
            Locale::Uk => {
                let verb = if in_heaven {
                    "відійшли у вічність"
                } else {
                    ends(how, locale)
                };
                let pts = uk_n(points, "очком", "очками", "очками");
                format!("Ви {verb} за межами підземелля з {pts},")
            }
        }
    }

    /// C `really_done` for an escape or an ascension: who goes with her on a line of its own,
    /// `pets` and `cat` for Schroedinger's cat, then the points.
    // C: end.c really_done
    pub fn escaped_with(
        ascended: bool,
        points: i64,
        (pets, cat): (&[String], bool),
        locale: Locale,
    ) -> Vec<String> {
        let mut you = match locale {
            Locale::En => "You".to_string(),
            Locale::Uk => "Ви".to_string(),
        };
        let and = match locale {
            Locale::En => " and ",
            Locale::Uk => " і ",
        };
        let cat = cat.then(|| Self::schroedingers_cat(false, locale));
        for who in pets.iter().map(String::as_str).chain(cat) {
            you.push_str(and);
            you.push_str(who);
        }
        let end = Self::went_with(ascended, points, locale);
        match pets.is_empty() && cat.is_none() {
            true => vec![format!("{you} {end}")],
            false => vec![you, end],
        }
    }

    /// "Schroedinger's cat", alone in its box `boxed`.
    // C: end.c really_done, container_contents
    pub fn schroedingers_cat(boxed: bool, locale: Locale) -> &'static str {
        match (boxed, locale) {
            (true, Locale::En) => "Schroedinger's cat!",
            (false, Locale::En) => "Schroedinger's cat",
            (true, Locale::Uk) => "Кіт Шредінгера!",
            (false, Locale::Uk) => "кіт Шредінгера",
        }
    }

    /// "Your body rises from the dead as a wraith..."; a green slime's `slime` is a revenant.
    /// `name` is the kind's in English.
    // C: end.c really_done
    pub fn body_rises(name: &str, slime: bool, locale: Locale) -> String {
        match (slime, locale) {
            (false, Locale::En) => {
                format!("Your body rises from the dead as {}...", crate::an(name))
            }
            (true, Locale::En) => format!("Your revenant persists as {}...", crate::an(name)),
            (false, Locale::Uk) => {
                let name = crate::t_monster(name, locale);
                format!("Ваше тіло постає з мертвих: тепер це {name}...")
            }
            (true, Locale::Uk) => {
                let name = crate::t_monster(name, locale);
                format!("Ви не зникаєте: тепер ви {name}...")
            }
        }
    }

    /// One line of the artifacts carried out: "The Bell of Opening (worth 5000 zorkmids and
    /// 12500 points)".
    // C: end.c artifact_score
    pub fn artifact_worth(
        (the, name): (bool, &str),
        (value, unit): (i64, &str),
        points: i64,
        locale: Locale,
    ) -> String {
        match locale {
            Locale::En => {
                let the = if the { "The " } else { "" };
                format!("{the}{name} (worth {value} {unit} and {points} points)")
            }
            Locale::Uk => {
                let points = uk_n(points, "очко", "очки", "очок");
                format!(
                    "{} (вартістю {value} {unit} і {points})",
                    t_item(name, locale)
                )
            }
        }
    }

    fn went_with(ascended: bool, points: i64, locale: Locale) -> String {
        match (ascended, locale) {
            (true, Locale::En) => {
                format!("went to your reward with {points} point{},", plur(points))
            }
            (false, Locale::En) => format!(
                "escaped from the dungeon with {points} point{},",
                plur(points)
            ),
            (true, Locale::Uk) => format!(
                "отримали свою нагороду з {},",
                uk_n(points, "очком", "очками", "очками")
            ),
            (false, Locale::Uk) => format!(
                "втекли з підземелля з {},",
                uk_n(points, "очком", "очками", "очками")
            ),
        }
    }

    /// C `really_done`: "and %ld piece%s of gold, after %ld move%s.".
    pub fn gold_and_moves(gold: i64, moves: i64, locale: Locale) -> String {
        match locale {
            Locale::En => format!(
                "and {gold} piece{} of gold, after {moves} move{}.",
                plur(gold),
                plur(moves)
            ),
            Locale::Uk => format!(
                "і {} золота, після {}.",
                uk_n(gold, "монетою", "монетами", "монетами"),
                uk_n(moves, "ходу", "ходів", "ходів")
            ),
        }
    }

    /// C `really_done`: "You were level %d with a maximum of %d hit
    /// point%s when you %s.".
    pub fn level_and_hp(level: u32, maxhp: u32, how: usize, locale: Locale) -> String {
        let verb = ends(how, locale);
        let hp = i64::from(maxhp);
        match locale {
            Locale::En => format!(
                "You were level {level} with a maximum of {maxhp} hit point{} when you {verb}.",
                plur(hp)
            ),
            Locale::Uk => format!(
                "Ви мали рівень {level} і максимум {}, коли {verb}.",
                uk_n(hp, "очко здоров'я", "очки здоров'я", "очок здоров'я")
            ),
        }
    }

    /// C `dungeon.lua` names by dungeon number (`svd.dungeons[].dname`).
    pub fn dungeon_name_in(dnum: i32) -> &'static str {
        const UK: [&str; 9] = [
            "Підземеллі Загибелі",
            "Геєнні",
            "Гном'ячих Копальнях",
            "Завданні Героя",
            "Сокобані",
            "Форті Лудіос",
            "Вежі Влада",
            "Стихійних Планах",
            "Навчанні",
        ];
        let at = usize::try_from(dnum).ok().and_then(|i| UK.get(i));
        at.copied().unwrap_or(UK[0])
    }

    /// A branch's Ukrainian name after "до": the genitive.
    pub fn dungeon_name_of(name: &str) -> &str {
        match name {
            "Геєнна" => "Геєнни",
            "Гном'ячі Копальні" => "Гном'ячих Копалень",
            "Сокобан" => "Сокобана",
            "Форт Лудіос" => "Форту Лудіос",
            "Вежа Влада" => "Вежі Влада",
            "Стихійні Плани" => "Стихійних Планів",
            "Астральний План" => "Астрального Плану",
            other => other,
        }
    }

    pub fn dungeon_name(dnum: i32, locale: Locale) -> &'static str {
        const EN: [&str; 9] = [
            "The Dungeons of Doom",
            "Gehennom",
            "The Gnomish Mines",
            "The Quest",
            "Sokoban",
            "Fort Ludios",
            "Vlad's Tower",
            "The Elemental Planes",
            "The Tutorial",
        ];
        const UK: [&str; 9] = [
            "Підземелля Загибелі",
            "Геєнна",
            "Гном'ячі Копальні",
            "Завдання Героя",
            "Сокобан",
            "Форт Лудіос",
            "Вежа Влада",
            "Стихійні Плани",
            "Навчання",
        ];
        let table = if locale == Locale::Uk { UK } else { EN };
        usize::try_from(dnum)
            .ok()
            .and_then(|i| table.get(i))
            .copied()
            .unwrap_or(table[0])
    }

    /// C `insight.c list_vanquished`: the title and the total.
    pub fn vanquished_title(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Vanquished creatures:",
            Locale::Uk => "Переможені істоти:",
        }
    }

    pub fn vanquished_total(n: i64, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{n} creatures vanquished."),
            Locale::Uk => format!("Переможено {}.", uk_n(n, "істоту", "істоти", "істот")),
        }
    }

    /// C `hacklib.c N_times`: "once", "twice", "thrice" or "N times".
    pub fn n_times(n: i64, locale: Locale) -> String {
        match (n, locale) {
            (1, Locale::En) => "once".into(),
            (2, Locale::En) => "twice".into(),
            (3, Locale::En) => "thrice".into(),
            (_, Locale::En) => format!("{n} times"),
            (_, Locale::Uk) => uk_n(n, "раз", "рази", "разів"),
        }
    }

    /// C `really_done`: "%8ld %s (worth %ld %s)," for a valuable carried out
    /// of the dungeon: C `xname` of `count` of it, fully known, its value
    /// and its unit, `currency(2L)`. `name` is C's `actualn`; `stone` is C `GemStone`
    /// (" stone" after the name).
    pub fn valuable_worth(
        count: i64,
        name: &str,
        stone: bool,
        (worth, unit): (i64, &str),
        locale: Locale,
    ) -> String {
        match locale {
            Locale::En => {
                let mut name = name.to_string();
                if stone {
                    name.push_str(" stone");
                }
                if count != 1 {
                    name = makeplural(&name);
                }
                format!("{count:8} {name} (worth {worth} {unit}),")
            }
            Locale::Uk => format!(
                "{count:8} шт. {} (вартістю {worth} {unit}),",
                t_item(name, locale)
            ),
        }
    }

    /// C `really_done`: "%8ld worthless piece%s of colored glass,".
    pub fn glass_pieces(count: i64, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{count:8} worthless piece{} of colored glass,", plur(count)),
            Locale::Uk => format!("{count:8} шт. нікчемного кольорового скла,"),
        }
    }
}
