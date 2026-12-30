//! The verbs and count words of the lines of erosion and destruction (card S8):
//! C trap.c `erode_obj`, `grease_protect`, `acid_damage`, uhitm.c
//! `mhitm_ad_ench` and zap.c `maybe_destroy_item`. A verb handed to
//! `aobjnam` or `yobjnam2` comes localized (the rule of `wish_falls_verb`).

use nethacked_types::{ItemClass, Locale};

use super::Erosion;
use crate::declension::{decline, yours};
use crate::grammar::s_suffix;
use crate::imagined::Case;
use crate::monnam::{mon_nam, monnam_cap, MonsterView};
use crate::Messages;

impl Erosion {
    pub(super) fn uk(self) -> (&'static str, &'static str, &'static str) {
        [
            ("тліє", "спалений", "тліють"),
            ("іржавіє", "іржавий", "іржавіють"),
            ("гниє", "гнилий", "гниють"),
            ("роз'їдається", "роз'їдений", "роз'їдаються"),
            ("тріскається", "потрісканий", "тріскаються"),
        ][self as usize]
    }

    /// C `bythe[type]` (trap.c:177-181) in Ukrainian, as "від ...".
    pub(super) fn bythe_uk(self) -> &'static str {
        ["нагрівання", "окиснення", "гниття", "роз'їдання", "удару"][self as usize]
    }
}

impl Messages {
    /// C grease_protect (trap.c:375): the verb "are" of `Yobjnam2(otmp, "are")`.
    /// The Ukrainian line is impersonal, so the word agrees with nothing.
    pub fn verb_are(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "are",
            Locale::Uk => "захищено",
        }
    }

    /// C mhitm_ad_ench (uhitm.c:3642): the verb "seem" of `Yobjnam2(obj, "seem")`.
    pub fn verb_seem(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "seem",
            Locale::Uk => "ніби",
        }
    }

    /// C acid_damage (trap.c:4643): the verb "fade" of `aobjnam(obj, "fade")`;
    /// `plural` is C's `is_plural(obj)`.
    pub fn verb_fade(plural: bool, locale: Locale) -> &'static str {
        match (locale, plural) {
            (Locale::En, _) => "fade",
            (Locale::Uk, false) => "вицвітає",
            (Locale::Uk, true) => "вицвітають",
        }
    }

    /// C maybe_destroy_item (zap.c:5903-5908): `mult` of the line, from the
    /// number destroyed and the stack, in Ukrainian. The count words agree with
    /// the noun of `class`: зілля is neuter, a сувій and a жезл masculine, a
    /// книга, a каблучка and a грудка (the only food that bursts) feminine.
    pub(super) fn destroyed_count_uk(cnt: u32, quan: u32, class: ItemClass) -> &'static str {
        use ItemClass as C;
        let feminine = matches!(class, C::Spellbook | C::Ring | C::Food);
        match (cnt, quan) {
            (1, 1) => "",
            (1, _) if class == C::Potion => "одне з них ",
            (1, _) if feminine => "одна з них ",
            (1, _) => "один із них ",
            _ if cnt < quan => "деякі з них ",
            (_, 2) if feminine => "обидві ",
            (_, 2) => "обидва ",
            _ => "усі ",
        }
    }

    /// C `destroy_strings[dindx][cnt > 1]` (zap.c:5778) in Ukrainian.
    pub(crate) fn destroyed_how_uk(dindx: usize, plural: bool) -> &'static str {
        let both: [[&str; 2]; 7] = [
            ["замерзає й розбивається", "замерзають і розбиваються"],
            ["закипає й вибухає", "закипають і вибухають"],
            ["спалахує й вибухає", "спалахують і вибухають"],
            ["займається й горить", "займаються й горять"],
            ["займається й горить", "займаються й горять"],
            [
                "перетворюється на пил і зникає",
                "перетворюються на пил і зникають",
            ],
            ["розламується й вибухає", "розламуються й вибухають"],
        ];
        both[dindx][usize::from(plural)]
    }
}

/// Who holds an object a line of erosion names: the hero ("Your"), nobody
/// ("The") or a monster (its possessive name).
#[derive(Debug, Clone, Copy)]
pub enum Holder<'a> {
    /// The hero.
    You,
    /// Nobody: the object lies where the hero sees it.
    Nobody,
    /// A monster the hero sees.
    Mon(&'a MonsterView),
}

impl Holder<'_> {
    /// "Your", "The", "The gnome's".
    pub(super) fn cap(self, locale: Locale) -> String {
        match self {
            Holder::You => "Your".into(),
            Holder::Nobody => "The".into(),
            Holder::Mon(m) => s_suffix(&monnam_cap(m, locale)),
        }
    }

    /// "your", "the", "the gnome's".
    pub(super) fn low(self, locale: Locale) -> String {
        match self {
            Holder::You => "your".into(),
            Holder::Nobody => "the".into(),
            Holder::Mon(m) => s_suffix(&mon_nam(m, locale)),
        }
    }

    /// `ostr` with its owner, "ваш кинджал", "кинджал гнома", in `case`.
    pub(super) fn uk(self, ostr: &str, case: Case) -> String {
        match self {
            Holder::You => yours(ostr, case),
            Holder::Nobody => decline(ostr, case),
            Holder::Mon(m) => {
                let owner = crate::gnt(&mon_nam(m, Locale::Uk));
                format!("{} {owner}", decline(ostr, case))
            }
        }
    }
}
