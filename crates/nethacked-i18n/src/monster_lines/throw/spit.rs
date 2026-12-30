//! The dry rattle, the spit venom and the pole strike.

use super::*;

impl Messages {
    /// C `spitmm` (mthrowu.c:1023).
    pub fn dry_rattle(mon: &MonsterView, locale: Locale) -> String {
        let who = mon_nam(mon, locale);
        match locale {
            Locale::En => format!("A dry rattle comes from {} throat.", s_suffix(&who)),
            Locale::Uk => format!("З горла {who} чути сухе хрипіння.", who = crate::gnt(&who)),
        }
    }

    /// C `spitmm` (mthrowu.c:1027).
    /// `how` is the form of C `You_hear`.
    pub fn hear_dry_rattle(how: Hearing, locale: Locale) -> String {
        let you = Messages::you_hear(how, locale);
        let what = pick(locale, "a dry rattle nearby", "поблизу сухе хрипіння");
        format!("{you} {what}.")
    }

    /// C `spitmm` (mthrowu.c:1052).
    pub fn spits_venom(mon: &MonsterView, locale: Locale) -> String {
        let who = monnam_cap(mon, locale);
        match locale {
            Locale::En => format!("{who} spits venom!"),
            Locale::Uk => format!("{who} плює отрутою!"),
        }
    }

    /// C `thrwmu` (mthrowu.c:1222): "The orc thrusts a spear." `verb` is
    /// `mswings_verb`'s, `onm` the polearm with its article.
    pub fn pole_strike(mon: &MonsterView, verb: &str, onm: &str, locale: Locale) -> String {
        let who = monnam_cap(mon, locale);
        format!("{who} {verb} {onm}.")
    }
}
