//! The words of the menu of what can be done with a carried object (C
//! `iactions.c itemactions`), and of what its picks ask.

use nethacked_types::Locale;

use crate::body_parts::body_part_uk;
use crate::grammar::the;
use crate::imagined::Case;
use crate::monster_lines::surface_nom_uk;
use crate::{an, makeplural, Messages};

mod tools;

pub use tools::{ApplyTo, ReadWhat};

/// How an object is spoken of when it gets a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Unique,
    One,
    Stack,
}

/// What `R` takes off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WornKind {
    Amulet,
    Ring,
    Eyewear,
}

/// One row of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemDeed {
    Unwield {
        quivered: bool,
        plural: bool,
        weapon: bool,
    },
    Apply(ApplyTo),
    Name {
        named: bool,
        which: Which,
        name: String,
    },
    Call {
        called: bool,
        name: String,
    },
    Drop {
        stack: bool,
    },
    OpenTin {
        many: bool,
        opener: bool,
    },
    Eat {
        many: bool,
    },
    WipeFloor,
    Graffiti,
    Engrave {
        carves: bool,
        surface: &'static str,
        many: bool,
    },
    /// `launcher` is what she wields, when it shoots this.
    Fire {
        launcher: Option<String>,
        many: bool,
    },
    Adjust,
    Split,
    OfferCorpse,
    OfferAmulet,
    Buy {
        stack: bool,
    },
    PutAmulet,
    AmuletWorn,
    PutRing,
    RingsWorn {
        finger: &'static str,
    },
    EyewearWorn,
    PutLenses,
    PutOn {
        towel: bool,
    },
    Quaff {
        many: bool,
    },
    Quiver {
        stack: bool,
        shoots: bool,
    },
    Read(ReadWhat),
    Remove(WornKind),
    RubLamp(String),
    RubStone,
    /// `coins`: a stack of them. `same`: `f` does it too.
    Throw {
        shoots: bool,
        many: bool,
        coins: bool,
        same: bool,
    },
    TakeOffArmor,
    Tip,
    Invoke,
    WieldWeapon {
        stack: bool,
    },
    WieldOpener,
    WieldInHands {
        stack: bool,
        hand: &'static str,
    },
    WearArmor,
    ArmorWorn(&'static str),
    SwapAlternate,
    ReadyAlternate,
    SwapMain,
    TwoWeapon {
        on: bool,
    },
    Zap,
    LookUp {
        many: bool,
    },
}

fn pick(yes: bool, one: &'static str, other: &'static str) -> &'static str {
    match yes {
        true => one,
        false => other,
    }
}

fn unwield_en(quivered: bool, plural: bool, weapon: bool) -> String {
    let what = pick(weapon, "weapon", "item");
    let what = match plural {
        true => makeplural(what),
        false => what.into(),
    };
    let verb = pick(quivered, "Quiver '-' to un-ready", "Wield '-' to un-wield");
    format!("{verb} {} {what}", pick(plural, "these", "this"))
}

impl ItemDeed {
    /// The row's text.
    // C: iactions.c itemactions
    pub fn text(&self, locale: Locale) -> String {
        match (self, locale) {
            (Self::Apply(what), Locale::En) => what.en(),
            (Self::Apply(what), Locale::Uk) => what.uk(),
            (Self::Read(what), Locale::En) => what.text().0,
            (Self::Read(what), Locale::Uk) => what.text().1.into(),
            _ => match (self.fixed(), locale) {
                (Some((en, _)), Locale::En) => en.into(),
                (Some((_, uk)), Locale::Uk) => uk.into(),
                (None, Locale::En) => self.en(),
                (None, Locale::Uk) => self.uk(),
            },
        }
    }

    /// The rows that are always the same.
    fn fixed(&self) -> Option<(&'static str, &'static str)> {
        Some(match self {
            Self::WipeFloor => (
                "Wipe the floor with this towel",
                "Витерти підлогу цим рушником",
            ),
            Self::Graffiti => (
                "Scribble graffiti on the floor",
                "Намалювати графіті на підлозі",
            ),
            Self::Adjust => (
                "Adjust inventory by assigning new letter",
                "Дати речі іншу літеру",
            ),
            Self::Split => (
                "Adjust inventory by splitting this stack",
                "Розділити цю купку",
            ),
            Self::OfferCorpse => (
                "Offer this corpse as a sacrifice at this altar",
                "Принести цей труп у жертву на цьому вівтарі",
            ),
            Self::OfferAmulet => (
                "Offer this amulet as a sacrifice at this altar",
                "Принести цей амулет у жертву на цьому вівтарі",
            ),
            Self::PutAmulet => ("Put this amulet on", "Надіти цей амулет"),
            Self::AmuletWorn => ("[already wearing an amulet]", "[амулет уже на вас]"),
            Self::PutRing => ("Put this ring on", "Надіти цю каблучку"),
            Self::EyewearWorn => ("[already wearing eyewear]", "[на очах уже щось є]"),
            Self::PutLenses => ("Put these lenses on", "Надіти ці лінзи"),
            Self::RubStone => ("Rub something on this stone", "Потерти щось об цей камінь"),
            Self::TakeOffArmor => ("Take off this armor", "Зняти цей обладунок"),
            Self::Tip => (
                "Tip all the contents out of this container",
                "Висипати з цього вмістища все",
            ),
            Self::Invoke => (
                "Try to invoke a unique power of this object",
                "Спробувати викликати особливу силу цієї речі",
            ),
            Self::WieldOpener => (
                "Wield the tin opener to easily open tins",
                "Взяти в руки консервний ніж, щоб легко відкривати консерви",
            ),
            Self::WearArmor => ("Wear this armor", "Вдягти цей обладунок"),
            other => return other.fixed_arms(),
        })
    }

    /// Those of the weapons and of the wand.
    fn fixed_arms(&self) -> Option<(&'static str, &'static str)> {
        Some(match self {
            Self::SwapAlternate => (
                "Swap this with your alternate weapon",
                "Поміняти місцями із запасною зброєю",
            ),
            Self::ReadyAlternate => (
                "Ready this as an alternate weapon",
                "Зробити це запасною зброєю",
            ),
            Self::SwapMain => (
                "Swap this with your main weapon",
                "Поміняти місцями з основною зброєю",
            ),
            Self::Zap => (
                "Zap this wand to release its magic",
                "Змахнути цим жезлом і вивільнити його чари",
            ),
            _ => return None,
        })
    }

    fn en(&self) -> String {
        let these = |many: &bool| pick(*many, "one of these", "this");
        let stack = |many: &bool| pick(*many, "stack", "item");
        match self {
            Self::Unwield {
                quivered,
                plural,
                weapon,
            } => unwield_en(*quivered, *plural, *weapon),
            Self::Name { named, which, name } => {
                let verb = pick(*named, "Rename or un-name", "Name");
                let which = match which {
                    Which::Unique => "the",
                    Which::One => "this specific",
                    Which::Stack => "this stack of",
                };
                format!("{verb} {which} {name}")
            }
            Self::Call { called, name } => {
                let verb = pick(*called, "Re-call or un-call", "Call");
                format!("{verb} the type for {name}")
            }
            Self::Drop { stack: many } => format!("Drop this {}", stack(many)),
            Self::OpenTin { many, opener } => {
                let tin = pick(*many, "one of these tins", "this tin");
                let with = pick(*opener, " with your tin opener", "");
                format!("Open {tin}{with} and eat the contents")
            }
            Self::Eat { many } => format!("Eat {}", these(many)),
            Self::Engrave {
                carves,
                surface,
                many,
            } => {
                let verb = pick(*carves, "Engrave", "Write");
                let with = pick(*many, "one of these items", "this item");
                format!("{verb} on the {surface} with {with}")
            }
            Self::Fire {
                launcher: Some(with),
                many,
            } => {
                format!("Shoot {} with your wielded {with}", these(many))
            }
            Self::Fire {
                launcher: None,
                many,
            } => format!("Throw {}", these(many)),
            Self::Buy { stack: many } => format!("Buy this unpaid {}", stack(many)),
            Self::RingsWorn { finger } => format!("[both ring {} in use]", makeplural(finger)),
            Self::PutOn { towel } => {
                format!("Put this on{}", pick(*towel, " to blindfold yourself", ""))
            }
            Self::Quaff { many } => {
                let what = pick(*many, "one of these potions", "this potion");
                format!("Quaff (drink) {what}")
            }
            other => other.en_arms(),
        }
    }

    /// The rows of the weapons and of the end of the menu.
    fn en_arms(&self) -> String {
        let stack = |many: &bool| pick(*many, "stack", "item");
        match self {
            Self::Quiver {
                stack: many,
                shoots,
            } => {
                let how = pick(*shoots, "shooting", "throwing");
                format!("Quiver this {} for easy {how} with 'f'ire", stack(many))
            }
            Self::Remove(what) => {
                let what = match what {
                    WornKind::Amulet => "amulet",
                    WornKind::Ring => "ring",
                    WornKind::Eyewear => "eyewear",
                };
                format!("Remove this {what}")
            }
            Self::RubLamp(name) => format!("Rub this {name}"),
            Self::Throw {
                shoots,
                many,
                coins,
                same,
            } => {
                let verb = pick(*shoots, "Shoot", "Throw");
                let what = match (many, coins) {
                    (false, _) => "this item",
                    (true, true) => "them",
                    (true, false) => "one of these",
                };
                format!("{verb} {what}{}", pick(*same, " (same as 'f')", ""))
            }
            Self::WieldWeapon { stack: many } => {
                format!("Wield this {} as your weapon", stack(many))
            }
            Self::WieldInHands { stack: many, hand } => {
                format!("Wield this {} in your {}", stack(many), makeplural(hand))
            }
            Self::ArmorWorn(name) => format!("[already wearing {}]", an(name)),
            Self::TwoWeapon { on } => {
                format!("Toggle two-weapon combat {}", pick(*on, "off", "on"))
            }
            Self::LookUp { many } => {
                format!("Look up information about {}", pick(*many, "these", "this"))
            }
            _ => String::new(),
        }
    }

    fn uk(&self) -> String {
        let one_of = |many: &bool| pick(*many, "одне з цього", "це");
        match self {
            Self::Unwield { quivered: true, .. } => "Q-: прибрати це з напоготові".into(),
            Self::Unwield { .. } => "w-: випустити це з рук".into(),
            Self::Name { named, name, .. } => match *named {
                true => format!("Змінити чи забрати ім'я {}", crate::gnt(name)),
                false => format!("Дати ім'я {}", crate::dat(name)),
            },
            Self::Call { called, name } => {
                let verb = pick(*called, "Змінити чи забрати назву виду", "Назвати вид");
                format!("{verb}: {name}")
            }
            Self::Drop { stack } => pick(*stack, "Кинути цю купку", "Кинути цю річ").into(),
            Self::OpenTin { many, opener } => {
                let tin = pick(*many, "одну з цих консерв", "цю консерву");
                let with = pick(*opener, " консервним ножем", "");
                format!("Відкрити {tin}{with} і з'їсти вміст")
            }
            Self::Eat { many } => format!("З'їсти {}", one_of(many)),
            Self::Engrave {
                carves, surface, ..
            } => {
                let verb = pick(*carves, "Вирізьбити напис", "Написати");
                format!(
                    "{verb} цим: поверхня — {surface}",
                    surface = surface_nom_uk(surface)
                )
            }
            Self::Fire {
                launcher: Some(with),
                many,
            } => {
                let this = pick(*many, "одним із них", "цим");
                format!("Вистрілити {this} (у руках: {with})")
            }
            Self::Fire {
                launcher: None,
                many,
            } => format!("Метнути {}", one_of(many)),
            Self::Buy { stack } => pick(
                *stack,
                "Купити цю неоплачену купку",
                "Купити цю неоплачену річ",
            )
            .into(),
            Self::RingsWorn { finger } => {
                let fingers =
                    body_part_uk(finger).map_or("пальці", |p| p.plural(Case::Nominative));
                format!("[каблучки вже на обох руках: {fingers} зайняті]")
            }
            Self::PutOn { towel } => pick(*towel, "Зав'язати цим собі очі", "Надіти це").into(),
            Self::Quaff { many } => pick(*many, "Випити одне з цих зіль", "Випити це зілля").into(),
            other => other.uk_arms(),
        }
    }

    /// The rows of the weapons and of the end of the menu.
    fn uk_arms(&self) -> String {
        match self {
            Self::Quiver { stack, shoots } => {
                let what = pick(*stack, "цю купку", "цю річ");
                let how = pick(*shoots, "стріляти", "метати");
                format!("Тримати {what} напоготові, щоб легко {how} командою 'f'")
            }
            Self::Remove(WornKind::Amulet) => "Зняти цей амулет".into(),
            Self::Remove(WornKind::Ring) => "Зняти цю каблучку".into(),
            Self::Remove(WornKind::Eyewear) => "Зняти це з очей".into(),
            Self::RubLamp(name) => format!("Потерти {name}", name = crate::acc(name)),
            Self::Throw {
                shoots,
                many,
                coins,
                same,
            } => {
                // the thing that is shot is the means, the thing that is thrown the object
                let deed = match (shoots, many, coins) {
                    (true, false, _) => "Вистрілити цією річчю",
                    (true, true, true) => "Вистрілити ними",
                    (true, true, false) => "Вистрілити одним із них",
                    (false, false, _) => "Метнути цю річ",
                    (false, true, true) => "Метнути їх",
                    (false, true, false) => "Метнути одну з цих речей",
                };
                format!("{deed}{}", pick(*same, " (як і 'f')", ""))
            }
            Self::WieldWeapon { stack } => {
                let what = pick(*stack, "цю купку", "цю річ");
                format!("Взяти {what} як зброю", what = crate::acc(what))
            }
            Self::WieldInHands { stack, hand } => {
                let what = pick(*stack, "цю купку", "цю річ");
                let hands = body_part_uk(hand).map_or("руки", |p| p.plural(Case::Accusative));
                format!("Взяти {what} в {hands}", what = crate::acc(what))
            }
            Self::ArmorWorn(_) => "[на цьому місці вже щось вдягнено]".into(),
            Self::TwoWeapon { on } => {
                pick(*on, "Перестати битися двома руками", "Битися двома руками").into()
            }
            Self::LookUp { .. } => "Пошукати відомості про це".into(),
            _ => String::new(),
        }
    }
}

impl Messages {
    /// getobj's word for what goes into the potion `name` (`thesimpleoname`).
    // C: potion.c dip_into
    pub fn dip_into_word(name: &str, many: bool, locale: Locale) -> String {
        match locale {
            Locale::En => format!("dip into {}{name}", pick(many, "one of ", "")),
            Locale::Uk => {
                let what = pick(many, "в одне з цих", "в це");
                format!("занурити {what} ({name})", what = crate::acc(what))
            }
        }
    }

    /// The title of the menu; `name` is `cxname`.
    // C: iactions.c itemactions
    pub fn do_what_with_item(name: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Do what with {}?", the(name)),
            Locale::Uk => format!("Що зробити ({name})?"),
        }
    }
}
