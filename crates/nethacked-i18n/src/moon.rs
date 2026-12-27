//! The moon, the night and Friday the 13th: C's lines at the start of a
//! session.

use nethacked_types::Locale;

use crate::Messages;

impl Messages {
    /// C `moveloop_preamble` (allmain.c:59): the session starts at full moon.
    pub fn full_moon_tonight(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "You are lucky!  Full moon tonight.",
            Locale::Uk => "Вам щастить!  Сьогодні повня.",
        }
    }

    /// C `moveloop_preamble` (allmain.c:62): the session starts at new moon.
    pub fn new_moon_tonight(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Be careful!  New moon tonight.",
            Locale::Uk => "Обережно!  Сьогодні новий місяць.",
        }
    }

    /// C `moveloop_preamble` (allmain.c:66): the session starts on a Friday the 13th.
    pub fn friday_the_13th(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Watch out!  Bad things can happen on Friday the 13th.",
            Locale::Uk => "Стережіться!  У п'ятницю, 13-го, може статися лихе.",
        }
    }
}
