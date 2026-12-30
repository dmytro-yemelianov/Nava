//! Who is caught in an explosion, and what it does.

use super::*;

impl Messages {
    /// C `explode` (explode.c:508): "%s is caught in the %s!".
    pub fn caught_in_explosion(mon: &str, what: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{mon} is caught in the {what}!"),
            Locale::Uk => format!("{mon} потрапляє у {}!", zap_uk(what)),
        }
    }

    /// C `explode` (explode.c:537): "%s resists the %s!".
    pub fn resists_explosion(mon: &str, what: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{mon} resists the {what}!"),
            Locale::Uk => format!("{mon} опирається: {}!", zap_uk(what)),
        }
    }

    /// C `explode` (explode.c:572): "%s is %s!", `how` "burned completely",
    /// "destroyed" or "killed".
    pub fn explosion_kills(mon: &str, how: &str, locale: Locale) -> String {
        let uk = match how {
            "burned completely" => "згорає вщент",
            "destroyed" => "знищено",
            _ => "гине",
        };
        match locale {
            Locale::En => format!("{mon} is {how}!"),
            Locale::Uk => format!("{mon}: {uk}!"),
        }
    }

    /// C `explode` (explode.c:602): `You("are caught in the %s!")`.
    pub fn you_caught_in_explosion(what: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("You are caught in the {what}!"),
            Locale::Uk => format!("Ви потрапляєте у {}!", zap_uk(what)),
        }
    }

    /// C `explode` (explode.c:670-672): "It is fatal." after "You are
    /// caught", else `pline_The("%s is fatal.")`.
    pub fn explosion_is_fatal(it: bool, what: &str, locale: Locale) -> String {
        match (locale, it) {
            (Locale::En, true) => "It is fatal.".into(),
            (Locale::En, false) => format!("The {what} is fatal."),
            (Locale::Uk, true) => "Це смертельно.".into(),
            (Locale::Uk, false) => format!("{} смертельний.", capitalize_first(&zap_uk(what))),
        }
    }

    /// C `engulfer_explosion_msg` (explode.c:149, 177): "%s gets %s!" of a
    /// digesting engulfer, else "%s gets slightly %s!"; `adj` is C's.
    pub fn engulfer_gets(mon: &str, digests: bool, adj: &str, locale: Locale) -> String {
        match (locale, digests) {
            (Locale::En, true) => format!("{mon} gets {adj}!"),
            (Locale::En, false) => format!("{mon} gets slightly {adj}!"),
            (Locale::Uk, _) => format!("{mon} дістає: {adj}!"),
        }
    }
}
