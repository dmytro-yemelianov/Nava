//! Conducts and achievements (C insight.c `show_conduct`,
//! `show_achievements`): what there is to tell, and its Ukrainian lines.
//! English composes C's pieces through `enlght_line` in the engine.

use crate::counts::uk_n;
use crate::{Locale, Messages};

/// Something the hero did or held to; `u32` is how many times.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed {
    /// Rerolling was off, or the times the character was rerolled.
    Rerolled(Option<u32>),
    BornBlind,
    BornDeaf,
    /// She started with nothing, and whether she carries something now.
    Pauper {
        carrying: bool,
    },
    Nudist,
    Foodless,
    Vegan,
    Vegetarian,
    Atheist,
    WieldedHits(u32),
    Pacifist,
    Literate(u32),
    Petless,
    Genocides(u32),
    Polypiles(u32),
    Polyselfs(u32),
    Wishes {
        all: u32,
        artifacts: u32,
        failed: u32,
    },
    NoArtifactWished,
    SokobanCheats(u32),
}

/// What an achievement needs besides its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Achieved<'a> {
    /// C `ACH_`, without the sign of a woman's rank.
    pub number: u8,
    /// She has the thing it is about.
    pub has: bool,
    pub ascended: bool,
    /// The title of a rank.
    pub rank: &'a str,
    /// The rank was a woman's when it was attained.
    pub female: bool,
}

/// "Ви ще не ..." while the game goes on, "Ви так і не ..." once it is over.
fn never(past: bool, what: &str) -> String {
    let how = if past { "так і" } else { "ще" };
    format!("Ви {how} не {what}")
}

/// She has not hit with what she wields, not once.
fn never_hit(past: bool) -> String {
    let (how, hold) = match past {
        true => ("так і", "тримали"),
        false => ("ще", "тримаєте"),
    };
    format!("Ви {how} жодного разу не вдарили зброєю, яку {hold} в руках")
}

/// The present for a game that goes on, the past for one that is over.
fn now(past: bool, present: &str, over: &str) -> String {
    format!("Ви {}", if past { over } else { present })
}

fn times(n: u32) -> String {
    Messages::n_times(n.into(), Locale::Uk)
}

/// C's "attempted %ld wish%s" with how many were for artifacts and how many failed.
fn wishes(all: u32, artifacts: u32, failed: u32) -> String {
    let tried = uk_n(all.into(), "бажання", "бажання", "бажань");
    let forms = ("артефакт", "артефакти", "артефактів");
    let of = match artifacts {
        0 => String::new(),
        1 if all == 1 => " (на артефакт)".to_string(),
        2 if all == 2 => " (обидва на артефакти)".to_string(),
        n if n == all => " (усі на артефакти)".to_string(),
        n => format!(" ({})", uk_n(n.into(), forms.0, forms.1, forms.2)),
    };
    let failed = match failed {
        0 => String::new(),
        n => {
            let what = uk_n(n.into(), "невдале", "невдалі", "невдалих");
            format!(", {what}")
        }
    };
    format!("Ви пробували загадати {tried}{of}{failed}")
}

impl Messages {
    /// `logdeadmon`'s " (2nd time)", nothing for the first.
    // C: part of mon.c logdeadmon
    pub fn nth_time(n: i64) -> String {
        match n {
            1 => String::new(),
            _ => format!(" ({n}{} time)", crate::ending::ordin(n)),
        }
    }

    /// `maybe_finish_sokoban`'s "completed 2nd Sokoban level".
    // C: part of trap.c maybe_finish_sokoban
    pub fn completed_sokoban_level(n: i64) -> String {
        format!("completed {n}{} Sokoban level", crate::ending::ordin(n))
    }

    pub fn conduct_title(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Voluntary challenges:",
            Locale::Uk => "Добровільні обітниці:",
        }
    }

    // C: insight.c show_conduct
    pub fn conduct_uk(deed: Deed, past: bool) -> String {
        let line = match deed {
            Deed::Rerolled(None) => "Повторне створення персонажа було вимкнене".into(),
            Deed::Rerolled(Some(0)) => "Персонажа не створювали повторно".into(),
            Deed::Rerolled(Some(n)) => format!("Персонажа створювали повторно {}", times(n)),
            Deed::BornBlind => now(past, "сліпі від народження", "були сліпі від народження"),
            Deed::BornDeaf => now(past, "глухі від народження", "були глухі від народження"),
            Deed::Pauper { carrying: false } if !past => "Ви не маєте жодного майна".into(),
            Deed::Pauper { .. } => "Ви почали без жодного майна".into(),
            Deed::Nudist => now(past, "віддано ходите голяка", "віддано ходили голяка"),
            Deed::Foodless => now(past, "обходитеся без їжі", "обходилися без їжі"),
            Deed::Vegan => {
                let diet = "суворої веганської дієти";
                now(past, "дотримуєтеся ", "дотримувалися ") + diet
            }
            Deed::Vegetarian => now(
                past,
                "дотримуєтеся вегетаріанства",
                "дотримувалися вегетаріанства",
            ),
            Deed::Atheist => now(past, "дотримуєтеся атеїзму", "дотримувалися атеїзму"),
            Deed::WieldedHits(0) => never_hit(past),
            Deed::WieldedHits(n) => format!("Ви вдарили зброєю, яку тримали в руках, {}", times(n)),
            Deed::Pacifist => now(past, "дотримуєтеся пацифізму", "дотримувалися пацифізму"),
            Deed::Literate(0) => now(past, "не володієте грамотою", "не володіли грамотою"),
            Deed::Literate(n) => format!("Ви читали чи гравіювали {}", times(n)),
            Deed::Petless => never(past, "мали улюбленця"),
            Deed::Genocides(0) => "Ви ніколи не винищували чудовиськ".into(),
            Deed::Genocides(n) => {
                format!("Ви винищили {}", uk_n(n.into(), "вид", "види", "видів"))
            }
            Deed::Polypiles(0) => "Ви ніколи не перетворювали предметів".into(),
            Deed::Polypiles(n) => {
                let items = uk_n(n.into(), "предмет", "предмети", "предметів");
                format!("Ви перетворили {items}")
            }
            Deed::Polyselfs(0) => "Ви ніколи не змінювали подоби".into(),
            Deed::Polyselfs(n) => format!("Ви змінили подобу {}", times(n)),
            Deed::Wishes { all: 0, .. } => "Ви не пробували загадати жодного бажання".into(),
            Deed::Wishes {
                all,
                artifacts,
                failed,
            } => wishes(all, artifacts, failed),
            Deed::NoArtifactWished => "Ви не бажали жодного артефакту".into(),
            Deed::SokobanCheats(0) => "Ви не порушили жодного особливого правила Сокобану".into(),
            Deed::SokobanCheats(n) => {
                format!("Ви порушили особливі правила Сокобану {}", times(n))
            }
        };
        format!(" {line}.")
    }

    pub fn achievements_title(n: usize, locale: Locale) -> &'static str {
        match (locale, n) {
            (Locale::En, 1) => "Achievement:",
            (Locale::En, _) => "Achievements:",
            (Locale::Uk, _) => "Досягнення:",
        }
    }

    // C: insight.c show_achievements
    pub fn achievement_uk(a: Achieved<'_>, past: bool) -> String {
        use nethacked_data::achievements::*;
        let relic = |what: &str| match (a.has, past) {
            (true, false) => format!("Ви маєте {what}"),
            (true, true) => format!("Ви мали {what}"),
            (false, _) => format!("Ви тримали в руках {what}"),
        };
        let line = match a.number {
            ACH_BLND => now(past, "досліджуєте наосліп", "досліджували наосліп"),
            ACH_NUDE => now(
                past,
                "обходитеся без обладунків",
                "обходилися без обладунків",
            ),
            ACH_MINE => "Ви ввійшли до Гном'ячих Копалень".into(),
            ACH_TOWN => "Ви ввійшли до Шахтарського містечка".into(),
            ACH_SHOP => "Ви ввійшли до крамниці".into(),
            ACH_TMPL => "Ви ввійшли до храму".into(),
            ACH_ORCL => "Ви порадилися з Дельфійським Оракулом".into(),
            ACH_NOVL => "Ви читали роман про Дискосвіт".into(),
            ACH_SOKO => "Ви ввійшли до Сокобану".into(),
            ACH_SOKO_PRIZE => "Ви пройшли Сокобан".into(),
            ACH_MINE_PRIZE => "Ви пройшли Гном'ячі Копальні".into(),
            ACH_BGRM => "Ви ввійшли до Великої зали".into(),
            ACH_MEDU => "Ви перемогли Медузу".into(),
            ACH_TUNE => "Ви вивчили мелодію, що відчиняє й зачиняє звідний міст Замку".into(),
            ACH_BELL => relic("Дзвін Відкриття"),
            ACH_HELL => "Ви ввійшли до Геєни".into(),
            ACH_CNDL => relic("Свічник Поклику"),
            ACH_BOOK => relic("Книгу Мертвих"),
            ACH_INVK => "Ви здобули доступ до Святилища Молоха".into(),
            ACH_AMUL if past && a.ascended => "Ви доправили Амулет Єндора".into(),
            ACH_AMUL if a.has => relic("Амулет Єндора"),
            ACH_AMUL => "Ви здобули Амулет Єндора".into(),
            ACH_ENDG => "Ви досягли Стихійних Планів".into(),
            ACH_ASTR => "Ви досягли Астрального Плану".into(),
            ACH_UWIN => return " Ви вознеслися!".into(),
            ACH_RNK1..=ACH_RNK8 => {
                let title = Messages::rank_title_by(a.rank, a.female, Locale::Uk);
                format!("Ви здобули звання «{title}»")
            }
            n => return format!(" [Неочікуване досягнення №{n}.]"),
        };
        format!(" {line}.")
    }

    pub fn chronicle_empty(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "No chronicled events.",
            Locale::Uk => "У літописі нічого немає.",
        }
    }

    /// C `show_gamelog`: `last` at the end of the game.
    pub fn chronicle_title(last: bool, locale: Locale) -> &'static str {
        match (locale, last) {
            (Locale::En, true) => "Major events:",
            (Locale::En, false) => "Logged events:",
            (Locale::Uk, true) => "Головні події:",
            (Locale::Uk, false) => "Записані події:",
        }
    }

    /// The heading above the turns, or what an empty page says.
    pub fn chronicle_heading(any: bool, locale: Locale) -> &'static str {
        match (locale, any) {
            (Locale::En, true) => " Turn",
            (Locale::En, false) => " none",
            (Locale::Uk, true) => " Хід",
            (Locale::Uk, false) => " немає",
        }
    }
}

/// The lists of the vanquished and the genocided (C insight.c).
impl Messages {
    pub fn none_vanquished(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "No creatures have been vanquished.",
            Locale::Uk => "Жодної істоти не переможено.",
        }
    }

    pub fn rider_heading(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Rider",
            Locale::Uk => "Вершник",
        }
    }

    /// C `set_vanq_order`: the question over its menu.
    pub fn vanq_order_prompt(for_vanq: bool, locale: Locale) -> &'static str {
        match (locale, for_vanq) {
            (Locale::En, true) => "Sort order for vanquished monster counts (also genocided types)",
            (Locale::En, false) => {
                "Sort order for genocided monster types (also vanquished counts)"
            }
            (Locale::Uk, true) => "Порядок списку переможених істот (і винищених видів)",
            (Locale::Uk, false) => "Порядок списку винищених видів (і переможених істот)",
        }
    }

    /// C `vanqorders[][2]` in the hero's language.
    pub fn vanq_order(en: &'static str, locale: Locale) -> &'static str {
        if locale == Locale::En {
            return en;
        }
        let uk = VANQ_ORDERS_UK.iter().find(|(order, _)| *order == en);
        uk.map_or(en, |(_, uk)| uk)
    }
}

/// The orders the menu offers.
const VANQ_ORDERS_UK: [(&str, &str); 7] = [
    (
        "traditional: by monster level, by internal monster index",
        "звичайний: за рівнем істоти, далі за внутрішнім номером",
    ),
    (
        "by monster difficulty rating, by internal monster index",
        "за складністю істоти, далі за внутрішнім номером",
    ),
    (
        "alphabetically, first unique monsters, then others",
        "за абеткою: спершу унікальні істоти, далі решта",
    ),
    ("alphabetically", "за абеткою"),
    (
        "by monster class, low to high level within class",
        "за класом істоти, у класі від нижчого рівня до вищого",
    ),
    (
        "by count, high to low, by internal index within tied count",
        "за кількістю, від більшої до меншої, за рівної за внутрішнім номером",
    ),
    (
        "by count, low to high, by internal index within tied count",
        "за кількістю, від меншої до більшої, за рівної за внутрішнім номером",
    ),
];
