//! The lines of a ring dropped down a sink (do.c `dosinkring`).

use nethacked_types::Locale;

use crate::{Imagined, Messages};

/// What the sink does, in lines without a name in them. Those that name the
/// water are said with `hliquid`'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RingLine {
    /// What she notices without eyes.
    Regurgitated,
    Quivers,
    StaticElectricity,
    FlowFixed,
    /// The ring's charge is below zero.
    FlowStrength(bool),
    FlowConstitution(bool),
    FlowHits(bool),
    WaterForce(bool),
    FliesBuzz,
    /// For a moment only.
    Vanishes(bool),
    /// What needs eyes.
    FaucetsFlash,
    GoodAsNew,
    NothingHappens,
    Blends,
    HotFaucet,
    ColdFaucet,
    NoFountain,
    BeamedAboard,
    Geyser,
}

impl RingLine {
    // C: do.c dosinkring
    pub fn text(self, locale: Locale) -> &'static str {
        let (en, uk) = self.felt().unwrap_or_else(|| self.seen());
        match locale {
            Locale::En => en,
            Locale::Uk => uk,
        }
    }

    fn felt(self) -> Option<(&'static str, &'static str)> {
        Some(match self {
            Self::Regurgitated => ("The ring is regurgitated!", "Раковина відригує перстень!"),
            Self::Quivers => (
                "The sink quivers upward for a moment.",
                "Раковина на мить здригається й підводиться.",
            ),
            Self::StaticElectricity => (
                "Static electricity surrounds the sink.",
                "Раковину огортає статична електрика.",
            ),
            Self::FlowFixed => (
                "The water flow seems fixed.",
                "Потік води здається незмінним.",
            ),
            Self::FlowStrength(true) => (
                "The water flow seems weaker now.",
                "Потік води тепер здається слабшим.",
            ),
            Self::FlowStrength(false) => (
                "The water flow seems stronger now.",
                "Потік води тепер здається сильнішим.",
            ),
            Self::FlowConstitution(true) => (
                "The water flow seems lesser now.",
                "Потік води тепер здається меншим.",
            ),
            Self::FlowConstitution(false) => (
                "The water flow seems greater now.",
                "Потік води тепер здається більшим.",
            ),
            Self::FlowHits(true) => (
                "The water flow misses the drain.",
                "Потік води не влучає у стік.",
            ),
            Self::FlowHits(false) => (
                "The water flow hits the drain.",
                "Потік води влучає у стік.",
            ),
            Self::WaterForce(true) => (
                "The water's force seems smaller now.",
                "Сила води тепер здається меншою.",
            ),
            Self::WaterForce(false) => (
                "The water's force seems greater now.",
                "Сила води тепер здається більшою.",
            ),
            Self::FliesBuzz => (
                "Several flies buzz around the sink.",
                "Кілька мух дзижчать навколо раковини.",
            ),
            Self::Vanishes(true) => ("The sink momentarily vanishes.", "Раковина на мить зникає."),
            Self::Vanishes(false) => ("The sink vanishes.", "Раковина зникає."),
            _ => return None,
        })
    }

    fn seen(self) -> (&'static str, &'static str) {
        match self {
            Self::FaucetsFlash => (
                "The faucets flash brightly for a moment.",
                "Крани на мить яскраво спалахують.",
            ),
            Self::GoodAsNew => (
                "The sink looks as good as new.",
                "Раковина виглядає як нова.",
            ),
            Self::NothingHappens => (
                "You don't see anything happen to the sink.",
                "Ви не бачите, щоб із раковиною щось сталося.",
            ),
            Self::Blends => (
                "The sink seems to blend into the floor for a moment.",
                "Раковина на мить ніби зливається з підлогою.",
            ),
            Self::HotFaucet => (
                "The hot water faucet flashes brightly for a moment.",
                "Кран гарячої води на мить яскраво спалахує.",
            ),
            Self::ColdFaucet => (
                "The cold water faucet flashes brightly for a moment.",
                "Кран холодної води на мить яскраво спалахує.",
            ),
            Self::NoFountain => (
                "The sink looks nothing like a fountain.",
                "Раковина зовсім не схожа на фонтан.",
            ),
            Self::BeamedAboard => (
                "The sink looks like it is being beamed aboard somewhere.",
                "Раковина виглядає так, ніби її кудись телепортують на борт.",
            ),
            _ => (
                "The sink momentarily looks like a regularly erupting geyser.",
                "Раковина на мить схожа на гейзер, що регулярно вивергається.",
            ),
        }
    }
}

// C: do.c dosinkring
impl Messages {
    /// `ring` is `doname`.
    pub fn drop_down_drain(ring: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("You drop {ring} down the drain."),
            Locale::Uk => format!("Ви кидаєте {ring} у стік.", ring = crate::acc(ring)),
        }
    }

    /// `ring` is `yname`.
    pub fn ring_there_it_is(ring: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("You thought {ring} got lost in the sink, but there it is!"),
            Locale::Uk => format!("Ви думали, що у раковині зникає {ring}, але ось він!"),
        }
    }

    /// `fruits` is `makeplural(fruitname(FALSE))`.
    pub fn smell_rotten(fruits: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("You smell rotten {fruits}."),
            Locale::Uk => format!("Ви чуєте запах гнилизни: {fruits}."),
        }
    }

    /// `flies`, or what a hallucinating hero has for them.
    pub fn buzz_angrily(flies: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Several {flies} buzz angrily around the sink."),
            Locale::Uk if flies == "flies" => {
                "Кілька мух сердито дзижчать навколо раковини.".into()
            }
            Locale::Uk => {
                let who = crate::t_monster(&crate::grammar::makesingular(flies), locale);
                format!("Навколо раковини сердито дзижчить {who}, і не один.")
            }
        }
    }

    /// `obj` is `doname`; `plural` for `otense`.
    pub fn vanishes_from_sink(obj: &str, plural: bool, locale: Locale) -> String {
        match locale {
            Locale::En => {
                let vanish = crate::grammar::otense(plural, "vanish");
                format!("Suddenly, {obj} {vanish} from the sink!")
            }
            Locale::Uk => format!("Раптом із раковини зникає {obj}!"),
        }
    }

    /// `you` is the opening of `You_hear`.
    pub fn drain_sound(you: &str, conflict: bool, locale: Locale) -> String {
        match (locale, conflict) {
            (Locale::En, true) => format!("{you} loud noises coming from the drain."),
            (Locale::En, false) => format!("{you} the ring bouncing down the drainpipe."),
            (Locale::Uk, true) => format!("{you} гучний шум зі стоку."),
            (Locale::Uk, false) => format!("{you}, як перстень підстрибує у зливній трубі."),
        }
    }

    /// `you` is the opening of `You_see`.
    pub fn ring_slides_down(you: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{you} the ring slide right down the drain!"),
            Locale::Uk => format!("{you}, як перстень ковзає просто у стік!"),
        }
    }

    /// `you` is the opening of `You_see`.
    pub fn air_in_sink(you: &str, hallucinating: bool, locale: Locale) -> String {
        match (locale, hallucinating) {
            (Locale::En, true) => format!("{you} some oxygen molecules in the sink."),
            (Locale::En, false) => format!("{you} some air in the sink."),
            (Locale::Uk, true) => format!("{you} у раковині молекули кисню."),
            (Locale::Uk, false) => format!("{you} у раковині трохи повітря."),
        }
    }

    pub fn sink_glows(hue: Imagined, locale: Locale) -> String {
        match locale {
            Locale::En => format!("The sink glows {} for a moment.", hue.en()),
            Locale::Uk => format!("Раковина на мить світиться {}.", hue.glow_uk()),
        }
    }

    /// `ring` is `doname`.
    pub fn sink_leaves_ring(ring: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("The sink backs up, leaving {ring}."),
            Locale::Uk => format!("Раковина виштовхує назад {ring}.", ring = crate::acc(ring)),
        }
    }
}
