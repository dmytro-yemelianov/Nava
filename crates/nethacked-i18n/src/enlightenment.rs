//! The words of enlightenment (C insight.c). C builds each line of an
//! English subject, verb and rest; the Ukrainian line is looked up by the
//! same three pieces with their `%s` left open.

mod uk;

use nethacked_types::Locale;

use crate::counts::uk_n;
use crate::ending::plur;
use crate::equipment::wear_word_uk;
use uk::{MORE_SENTENCES, PREDICATES, SENTENCES, WORDS};

/// A piece of a line: C's format and what goes in for each `%s`, already in
/// the hero's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phrase {
    fmt: String,
    args: Vec<String>,
}

impl Phrase {
    pub fn new(fmt: &str, args: Vec<String>) -> Self {
        let fmt = fmt.to_string();
        Self { fmt, args }
    }

    /// The English text.
    pub fn english(&self) -> String {
        fill(&self.fmt, &self.args)
    }
}

impl From<&str> for Phrase {
    fn from(text: &str) -> Self {
        Self::new(text, Vec::new())
    }
}

impl From<&String> for Phrase {
    fn from(text: &String) -> Self {
        Self::new(text, Vec::new())
    }
}

/// `phrase!("held by %s", who)`: a [`Phrase`](crate::Phrase).
#[macro_export]
macro_rules! phrase {
    ($fmt:expr $(, $arg:expr)* $(,)?) => {
        $crate::Phrase::new($fmt, vec![$($arg.to_string()),*])
    };
}

/// `fmt` with `args` for its `%s` in order, or for `%1$s` by number.
fn fill(fmt: &str, args: &[String]) -> String {
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let (mut out, mut rest, mut next) = (String::new(), fmt, 0);
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        if let Some(tail) = rest.strip_prefix('s') {
            out.push_str(arg(next));
            (next, rest) = (next + 1, tail);
        } else if let (Some(n), Some(tail)) = (
            rest.chars().next().and_then(|c| c.to_digit(10)),
            rest.get(1..).and_then(|r| r.strip_prefix("$s")),
        ) {
            out.push_str(arg(n as usize - 1));
            rest = tail;
        } else {
            out.push('%');
        }
    }
    out + rest
}

/// The row of `key`, in the tense asked for; `""` is a past like the present.
fn row(
    table: &[(&str, &'static str, &'static str)],
    key: &str,
    past: bool,
) -> Option<&'static str> {
    let (_, now, then) = table.iter().find(|(k, ..)| *k == key)?;
    Some(if past && !then.is_empty() { then } else { now })
}

/// What she is, has or can, after "Ви": the row's own past, or the verb
/// before what the present says.
fn predicate(verb: &str, rest: &str, past: bool) -> Option<String> {
    let (_, now, then) = PREDICATES
        .iter()
        .find(|(k, ..)| k.strip_prefix(verb) == Some(rest))?;
    if past && !then.is_empty() {
        return Some((*then).to_string());
    }
    let verb = match (verb, past) {
        ("are ", false) => "",
        ("are ", true) => "були ",
        ("have ", false) => "маєте ",
        ("have ", true) => "мали ",
        ("can ", false) => "можете ",
        ("can ", true) => "могли ",
        _ => return None,
    };
    Some(format!("{verb}{now}"))
}

/// C `enlght_line` of `prefix`, `present` (or its past) and `suffix`, in
/// Ukrainian; `None` when no row has it.
pub fn enlightenment_uk(
    prefix: &Phrase,
    present: &str,
    suffix: &Phrase,
    past: bool,
) -> Option<String> {
    let args = [prefix.args.as_slice(), suffix.args.as_slice()].concat();
    let key = format!("{}{present}{}", prefix.fmt, suffix.fmt);
    if let Some(line) = row(SENTENCES, &key, past).or_else(|| row(MORE_SENTENCES, &key, past)) {
        return Some(fill(line, &args));
    }
    let who = match prefix.fmt.as_str() {
        "You " => "Ви ".to_string(),
        "You and %s " => format!("Ви (і {}) ", prefix.args[0]),
        _ => return None,
    };
    let what = predicate(present, &suffix.fmt, past)?;
    Some(who + &fill(&what, &suffix.args))
}

/// A line C writes whole, or a word that goes into one.
pub fn enlightenment_word(en: &str, locale: Locale) -> &str {
    match locale {
        Locale::En => en,
        Locale::Uk => {
            let row = WORDS.iter().find(|(k, _)| *k == en);
            row.map_or_else(|| wear_word_uk(en), |(_, w)| w)
        }
    }
}

/// A whole line of `phrase`.
pub fn enlightenment_plain(phrase: &Phrase, locale: Locale) -> String {
    fill(enlightenment_word(&phrase.fmt, locale), &phrase.args)
}

/// `n` of `what`, an English singular: "2 hit points". `of` is the genitive
/// Ukrainian takes after "з".
pub fn counted(n: i64, what: &str, of: bool, locale: Locale) -> String {
    if locale == Locale::En {
        return format!("{n} {what}{}", plur(n));
    }
    let (one, few, many) = match what {
        "hit point" if of => ("очка здоров'я", "очок здоров'я", "очок здоров'я"),
        "hit point" => ("очко здоров'я", "очки здоров'я", "очок здоров'я"),
        "experience point" => ("очко досвіду", "очки досвіду", "очок досвіду"),
        "turn" => ("хід", "ходи", "ходів"),
        "bones level" => (
            "рівень із кістками",
            "рівні з кістками",
            "рівнів із кістками",
        ),
        "day" => ("день", "дні", "днів"),
        "hour" => ("годину", "години", "годин"),
        "minute" => ("хвилину", "хвилини", "хвилин"),
        _ => ("секунду", "секунди", "секунд"),
    };
    uk_n(n, one, few, many)
}

/// The time played, with the space C puts before it: " 1 hour, 15 minutes
/// and 10 seconds", " none".
// C: insight.c fmt_elapsed_time
pub fn elapsed_time(realtime: i64, locale: Locale) -> String {
    let fields = [
        (realtime / 86_400, "day"),
        (realtime / 3600 % 24, "hour"),
        (realtime / 60 % 60, "minute"),
        (realtime % 60, "second"),
    ];
    let fields: Vec<String> = fields
        .iter()
        .filter(|(n, _)| *n != 0)
        .map(|(n, what)| counted(*n, what, false, locale))
        .collect();
    let and = enlightenment_word(" and ", locale);
    match fields.as_slice() {
        [] => enlightenment_word(" none", locale).to_string(),
        [one] => format!(" {one}"),
        // no comma before the "and", unlike most lists of the game
        [most @ .., last] => format!(" {}{and}{last}", most.join(", ")),
    }
}

/// C `N_times`: "once", "twice", "thrice" or "17 times".
// C: insight.c N_times
pub fn n_times(n: i64, locale: Locale) -> String {
    match (n, locale) {
        (1, Locale::En) => "once".into(),
        (2, Locale::En) => "twice".into(),
        (3, Locale::En) => "thrice".into(),
        (_, Locale::En) => format!("{n} times"),
        (_, Locale::Uk) => uk_n(n, "раз", "рази", "разів"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_played_has_its_fields_that_are_not_nought() {
        let en = |t| elapsed_time(t, Locale::En);
        assert_eq!(en(0), " none");
        assert_eq!(en(20), " 20 seconds");
        assert_eq!(en(4510), " 1 hour, 15 minutes and 10 seconds");
        assert_eq!(en(7201), " 2 hours and 1 second");
        assert_eq!(en(3 * 86_400 + 1540), " 3 days, 25 minutes and 40 seconds");
        assert_eq!(
            elapsed_time(3661, Locale::Uk),
            " 1 годину, 1 хвилину і 1 секунду"
        );
    }

    #[test]
    fn a_ukrainian_line_takes_the_open_pieces_in_its_own_order() {
        let held = phrase!("held by %s (%s)", "джаббервок", "північ");
        let you = Phrase::from("You ");
        let line = |past| enlightenment_uk(&you, "are ", &held, past).unwrap();
        assert_eq!(line(false), "Вас тримає джаббервок (північ)");
        assert_eq!(line(true), "Вас тримав джаббервок (північ)");
        assert_eq!(fill("%2$s, %1$s %", &["a".into(), "b".into()]), "b, a %");
    }

    #[test]
    fn no_row_is_there_twice_and_each_has_as_many_holes_as_its_english() {
        let holes = |s: &str| s.matches("%s").count() + s.matches("$s").count();
        let mut keys: Vec<&str> = Vec::new();
        for (key, now, then) in SENTENCES.iter().chain(MORE_SENTENCES).chain(PREDICATES) {
            keys.push(key);
            assert_eq!(holes(key), holes(now), "{key}");
            assert!(then.is_empty() || holes(key) == holes(then), "{key}");
        }
        let words = WORDS.iter().map(|(k, w)| {
            assert_eq!(holes(k), holes(w), "{k}");
            *k
        });
        for mut keys in [keys, words.collect()] {
            keys.sort_unstable();
            assert!(keys.windows(2).all(|w| w[0] != w[1]), "{keys:?}");
        }
    }
}
