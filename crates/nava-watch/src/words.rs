//! The words of the window itself. Those of the game are the game's.

use nava_types::Locale;

pub struct Words {
    pub window: &'static str,
    pub does: &'static str,
    pub reasons: &'static str,
    pub live: &'static str,
    pub paused: &'static str,
    pub plays: &'static str,
    pub over: &'static str,
    pub turn: &'static str,
    pub start: &'static str,
    pub silent: &'static str,
    pub waits: &'static str,
    pub keys: &'static str,
}

const EN: Words = Words {
    window: "Nava: watching",
    does: "DOES",
    reasons: "REASONS",
    live: "LIVE",
    paused: "PAUSED",
    plays: "REPLAY",
    over: "THE END",
    turn: "turn",
    start: "the game begins",
    silent: "(no reason given)",
    waits: "No game yet. It shows here as soon as an agent begins one.",
    keys: "Space stop/go  \u{2190}\u{2192} step  Tab reason  \u{2191}\u{2193} speed  End live  [ ] turn round",
};

const UK: Words = Words {
    window: "Нава: перегляд гри",
    does: "РОБИТЬ",
    reasons: "ПОЯСНЕННЯ",
    live: "НАЖИВО",
    paused: "ПАУЗА",
    plays: "ЗАПИС",
    over: "КІНЕЦЬ",
    turn: "хід",
    start: "гра починається",
    silent: "(без пояснення)",
    waits: "Гри ще немає. Вона з'явиться тут, щойно агент її почне.",
    keys: "Пробіл пауза  \u{2190}\u{2192} крок  Tab пояснення  \u{2191}\u{2193} швидкість  End наживо  [ ] оберт",
};

pub fn words(locale: Locale) -> &'static Words {
    match locale {
        Locale::En => &EN,
        Locale::Uk => &UK,
    }
}

/// Where a movement goes: C describes the other commands only.
pub fn way(command: &str, locale: Locale) -> Option<&'static str> {
    let (en, uk) = match command {
        "north" => ("a step north", "крок на північ"),
        "northeast" => ("a step north-east", "крок на північний схід"),
        "east" => ("a step east", "крок на схід"),
        "southeast" => ("a step south-east", "крок на південний схід"),
        "south" => ("a step south", "крок на південь"),
        "southwest" => ("a step south-west", "крок на південний захід"),
        "west" => ("a step west", "крок на захід"),
        "northwest" => ("a step north-west", "крок на північний захід"),
        "answer" => ("answers the question", "відповідає на питання"),
        _ => return None,
    };
    Some(match locale {
        Locale::En => en,
        Locale::Uk => uk,
    })
}
