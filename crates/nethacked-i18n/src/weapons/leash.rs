//! The lines about a leash tied to a pet, the whistle leaf and the opener.

use nethacked_types::Locale;

use crate::{Imagined, Messages};

impl Messages {
    /// C `canletgo` (do.c:702): a leash tied to a pet.
    pub fn leash_tied(hand: &str, locale: Locale) -> String {
        let line = {
            match locale {
                Locale::En => format!("The leash is tied around your {hand}."),
                Locale::Uk => "Повідець обвʼязано навколо вашої руки.".into(),
            }
        };
        crate::imagined::body_line(line, locale, "hand", hand)
    }

    /// C `in_container` (pickup.c:2592): `tobj` is `Tobjnam(obj, "are")`.
    pub fn attached_to_your_pet(tobj: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{tobj} attached to your pet."),
            Locale::Uk => format!("{tobj} прив\u{2bc}язаний до вашого улюбленця."),
        }
    }

    /// C `doapply` of a eucalyptus leaf: `glows` is `Yobjnam2(obj, "glow")`.
    pub fn glows_brown(glows: &str, brown: Imagined, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{glows} {}.", brown.en()),
            Locale::Uk => format!("{glows} {}.", brown.glow_uk()),
        }
    }

    /// C `use_tin_opener`: `obj` is `doname` of the cursed opener.
    pub fn really_wield(obj: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Really wield {obj}?"),
            Locale::Uk => format!("Справді взяти в руки {obj}?", obj = crate::acc(obj)),
        }
    }
}
