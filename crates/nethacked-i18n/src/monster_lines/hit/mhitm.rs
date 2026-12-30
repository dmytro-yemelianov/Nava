//! The lines of a monster's attacks on another monster (card H2): C mhitm.c
//! `mattackm`, `missmm`, `hitmm`, `noises`, `mswingsm` and `explmm`.

use nethacked_types::Locale;

use super::SwingVerb;
use crate::grammar::s_suffix;
use crate::monnam::{monnam_cap, MonsterView, Sex};
use crate::Messages;

/// C `hitmm`'s verb of a blow seen between two monsters (mhitm.c:676-703).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmVerb {
    /// `AT_BITE`: "bites".
    Bites,
    /// `AT_STNG`: "stings".
    Stings,
    /// `AT_BUTT`: "butts".
    Butts,
    /// `AT_TUCH`: "touches".
    Touches,
    /// `AT_TENT`: "tentacles suck", after the possessive name.
    Tentacles,
    /// `AT_HUGS` of one that does not hold the hero: "squeezes".
    Squeezes,
    /// Any other blow: "hits".
    Hits,
}

impl MmVerb {
    fn en(self) -> &'static str {
        match self {
            MmVerb::Bites => "bites",
            MmVerb::Stings => "stings",
            MmVerb::Butts => "butts",
            MmVerb::Touches => "touches",
            MmVerb::Tentacles => "tentacles suck",
            MmVerb::Squeezes => "squeezes",
            MmVerb::Hits => "hits",
        }
    }

    fn uk(self) -> &'static str {
        match self {
            MmVerb::Bites => "кусає",
            MmVerb::Stings => "жалить",
            MmVerb::Butts => "б'є рогами",
            MmVerb::Touches => "торкається",
            MmVerb::Tentacles => "висмоктує щупальцями",
            MmVerb::Squeezes => "стискає",
            MmVerb::Hits => "б'є",
        }
    }
}

impl Messages {
    /// C `mattackm` (mhitm.c:340): the hero, asleep, dreams of the monster
    /// that came out of hiding; `what` is C's `montype`.
    pub fn you_dream_of(what: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("You dream of {what}."),
            Locale::Uk => format!("Вам сниться: {what}."),
        }
    }

    /// C `mattackm` (mhitm.c:344): the monster that just hid comes out.
    pub fn emerges_from_hiding(mon: &MonsterView, locale: Locale) -> String {
        let who = monnam_cap(mon, locale);
        match locale {
            Locale::En => format!("{who} emerges from hiding."),
            Locale::Uk => format!("{who} виходить зі схованки."),
        }
    }

    /// C `mattackm` (mhitm.c:348): a hidden monster is attacked; `whom` is
    /// C's `a_monnam`.
    pub fn suddenly_notice(whom: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Suddenly, you notice {whom}."),
            Locale::Uk => format!("Раптом ви помічаєте {whom}.", whom = crate::acc(whom)),
        }
    }

    /// C `mattackm` (mhitm.c:465): a pudding hit with iron divides; `magr`
    /// is C's `mon_nam`.
    pub fn divides_as_hits(who: &str, magr: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{who} divides as {magr} hits it!"),
            Locale::Uk => format!(
                "{who} розділяється від удару {magr}!",
                magr = crate::gnt(magr)
            ),
        }
    }

    /// C `mattackm` (mhitm.c:513): a shade cannot be engulfed.
    pub fn engulf_futile(who: &str, mdef: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{} attempt to engulf {mdef} is futile.", s_suffix(who)),
            Locale::Uk => format!(
                "{who} марно намагається поглинути {mdef}.",
                mdef = crate::acc(mdef)
            ),
        }
    }

    /// C `missmm` (mhitm.c:84): "The jackal misses the newt."; `friendly`
    /// for a seducer's miss, `whom` is C's `mon_nam_too`.
    pub fn mon_misses_mon(who: &str, friendly: bool, whom: &str, locale: Locale) -> String {
        match (locale, friendly) {
            (Locale::En, false) => format!("{who} misses {whom}."),
            (Locale::En, true) => format!("{who} pretends to be friendly to {whom}."),
            (Locale::Uk, false) => {
                format!("{who} не влучає в {whom}.", whom = crate::acc(whom))
            }
            (Locale::Uk, true) => {
                format!("{who} вдає з себе друга {whom}.", whom = crate::gnt(whom))
            }
        }
    }

    /// C `noises` (mhitm.c:34): a fight the hero does not see; `you` is the
    /// opening of C `You_hear`.
    pub fn you_hear_a_fight(you: &str, explosion: bool, far: bool, locale: Locale) -> String {
        let what = match (locale, explosion, far) {
            (Locale::En, false, false) => "some noises",
            (Locale::En, false, true) => "some noises in the distance",
            (Locale::En, true, false) => "an explosion",
            (Locale::En, true, true) => "an explosion in the distance",
            (Locale::Uk, false, false) => "якийсь шум",
            (Locale::Uk, false, true) => "якийсь шум удалині",
            (Locale::Uk, true, false) => "вибух",
            (Locale::Uk, true, true) => "вибух удалині",
        };
        format!("{you} {what}.")
    }

    /// C `hitmm` (mhitm.c:670): a seducer's hit on a monster; `sees` is the
    /// defender's `mcansee`, `engagingly` C's `compat == 2`, `whom` its
    /// `mon_nam`.
    pub fn seducer_hits_mon(
        who: &str,
        sees: bool,
        whom: &str,
        engagingly: bool,
        locale: Locale,
    ) -> String {
        match locale {
            Locale::En => {
                let verb = if sees { "smiles at" } else { "talks to" };
                let how = if engagingly {
                    "engagingly"
                } else {
                    "seductively"
                };
                format!("{who} {verb} {whom} {how}.")
            }
            Locale::Uk => {
                let said = if sees {
                    format!("усміхається {}", crate::dat(whom))
                } else {
                    format!("розмовляє з {}", crate::ins(whom))
                };
                let how = if engagingly {
                    "привабливо"
                } else {
                    "спокусливо"
                };
                format!("{who} {how} {said}.")
            }
        }
    }

    /// C `hitmm` (mhitm.c:704): "The jackal bites the newt."; `whom` is
    /// C's `mon_nam_too`.
    pub fn mon_blow_at_mon(who: &str, verb: MmVerb, whom: &str, locale: Locale) -> String {
        match locale {
            Locale::En if verb == MmVerb::Tentacles => {
                format!("{} {} {whom}.", s_suffix(who), verb.en())
            }
            Locale::En => format!("{who} {} {whom}.", verb.en()),
            Locale::Uk => {
                let said = match verb {
                    MmVerb::Touches => format!("торкається {}", crate::gnt(whom)),
                    MmVerb::Tentacles => format!("б'є щупальцями {}", crate::acc(whom)),
                    _ => format!("{} {}", verb.uk(), crate::acc(whom)),
                };
                format!("{who} {said}.")
            }
        }
    }

    /// C `hitmm` (mhitm.c:724): "The jackal's silver saber sears the
    /// imp's flesh!"; `weapon` is C's `simpleonames`, `whom` its
    /// `mon_nam_too`; `flesh` unless the defender is noncorporeal or
    /// amorphous, `itself` when it struck itself.
    pub fn silver_sears_mon(
        who: &str,
        weapon: &str,
        whom: &str,
        (flesh, itself): (bool, bool),
        locale: Locale,
    ) -> String {
        match locale {
            Locale::En => {
                let whose = match (flesh, itself) {
                    (false, _) => whom.to_string(),
                    (true, false) => format!("{} flesh", s_suffix(whom)),
                    (true, true) => {
                        let own = whom
                            .replace("himself", "his own")
                            .replace("herself", "her own")
                            .replace("itself", "its own");
                        format!("{own} flesh")
                    }
                };
                format!("{} {weapon} sears {whose}!", s_suffix(who))
            }
            Locale::Uk if flesh => format!(
                "{weapon} ({who}) пече плоть {whom}!",
                whom = crate::gnt(whom)
            ),
            Locale::Uk => format!("{weapon} ({who}) пече {whom}!", whom = crate::acc(whom)),
        }
    }

    /// C `mswingsm` (mhitm.c:1293): "The kobold thrusts her orcish dagger
    /// at the newt."; `one_of` for a stack, `his` is C's `mhis`.
    pub fn mon_swings_at_mon(
        who: &str,
        verb: SwingVerb,
        one_of: bool,
        his: Sex,
        obj: &str,
        whom: &str,
        locale: Locale,
    ) -> String {
        let verb = verb.text(locale);
        match locale {
            Locale::En => {
                let one_of = if one_of { "one of " } else { "" };
                format!(
                    "{who} {verb} {one_of}{} {obj} at {whom}.",
                    his.his(Locale::En)
                )
            }
            Locale::Uk => {
                let _ = one_of;
                format!(
                    "{who} {verb} {} на {whom}.",
                    crate::ins(obj),
                    whom = crate::acc(whom)
                )
            }
        }
    }

    /// C `explmm` (mhitm.c:978): a monster explodes by another.
    pub fn mon_explodes(mon: &MonsterView, locale: Locale) -> String {
        let who = monnam_cap(mon, locale);
        match locale {
            Locale::En => format!("{who} explodes!"),
            Locale::Uk => format!("{who} вибухає!"),
        }
    }

    /// C `explmm` (mhitm.c:1007, `brief_feeling` of mhitm.c:9): a pet
    /// exploded.
    pub fn melancholy_feeling(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "You have a melancholy feeling for a moment, then it passes.",
            Locale::Uk => "На мить вам стає сумно, та це минає.",
        }
    }
}
