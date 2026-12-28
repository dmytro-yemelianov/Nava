//! What the hero reads of the tether of a thrown aklys (dothrow.c).

use nethacked_types::Locale;

use crate::grammar::s_suffix;
use crate::imagined::body_line;
use crate::Messages;

impl Messages {
    /// C `throwit`: "Your tethered aklys snaps back but the tether slips from
    /// your arm.", "Your tethered aklys returns and hits your arm!"
    // C: dothrow.c throwit
    pub fn tethered_missed_catch(name: &str, arm: &str, hits: bool, locale: Locale) -> String {
        let line = match (locale, hits) {
            (Locale::En, false) => {
                format!("Your tethered {name} snaps back but the tether slips from your {arm}.")
            }
            (Locale::En, true) => format!("Your tethered {name} returns and hits your {arm}!"),
            (Locale::Uk, false) => {
                format!("Зброя на ремені ({name}) відскакує назад, але ремінь зісковзує з руки.")
            }
            (Locale::Uk, true) => {
                format!("Зброя на ремені ({name}) повертається і влучає вам у руку!")
            }
        };
        body_line(line, locale, "arm", arm)
    }

    /// C `throwit`: "The tether comes off your arm.", "The aklys's tether
    /// comes off your arm."
    // C: dothrow.c throwit
    pub fn tether_comes_off(name: Option<&str>, arm: &str, locale: Locale) -> String {
        let line = match (locale, name) {
            (Locale::En, None) => format!("The tether comes off your {arm}."),
            (Locale::En, Some(name)) => {
                format!("The {} tether comes off your {arm}.", s_suffix(name))
            }
            (Locale::Uk, None) => "Ремінь зривається з руки.".into(),
            (Locale::Uk, Some(name)) => format!("Ремінь зброї ({name}) зривається з руки."),
        };
        body_line(line, locale, "arm", arm)
    }
}
