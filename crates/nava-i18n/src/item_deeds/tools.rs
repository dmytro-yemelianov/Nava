//! What a tool is applied to and what is read, in the menu of an object's actions.

/// What `a` does with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyTo {
    FlipCoin,
    CreamPie,
    Bullwhip,
    Hook,
    BagOfTricks,
    Container,
    Grease,
    LockTool,
    TinningKit,
    /// The pet it is tied to, if it is.
    Leash {
        pet: Option<String>,
    },
    Saddle,
    Whistle,
    Leaf,
    Stethoscope,
    Mirror,
    Bell,
    Camera,
    Towel,
    CrystalBall,
    Marker,
    Figurine,
    UnicornHorn,
    HornOfPlenty,
    Instrument,
    Trap,
    Digger,
    BreakWand,
    Candelabrum {
        lit: bool,
    },
    /// Candles, with a candelabrum that has room for more.
    AttachCandles {
        lit: bool,
        many: bool,
    },
    Candles {
        lit: bool,
        many: bool,
        name: String,
    },
    LightSource {
        lit: bool,
    },
    Oil {
        lit: bool,
    },
    /// `#altdip`: `many` potions.
    DipInto {
        many: bool,
    },
}

impl ApplyTo {
    /// The rows that are always the same.
    fn fixed(&self) -> Option<(&'static str, &'static str)> {
        Some(match self {
            Self::FlipCoin => ("Flip a coin", "Підкинути монету"),
            Self::CreamPie => (
                "Hit yourself with this cream pie",
                "Вдарити себе цим пирогом",
            ),
            Self::Bullwhip => ("Lash out with this whip", "Хльоснути цим батогом"),
            Self::Hook => (
                "Grapple something with this hook",
                "Зачепити щось цим гаком",
            ),
            Self::BagOfTricks => ("Reach into this bag", "Сягнути в цей мішок"),
            Self::Container => ("Open this container", "Відкрити це вмістище"),
            Self::Grease => (
                "Use the can to grease an item",
                "Змастити якусь річ із цієї бляшанки",
            ),
            Self::LockTool => ("Use this tool to pick a lock", "Відімкнути цим замок"),
            Self::TinningKit => ("Use this kit to tin a corpse", "Законсервувати труп"),
            Self::Leash { pet: None } => (
                "Attach this leash to a pet",
                "Узяти улюбленця на цей повідець",
            ),
            Self::Saddle => ("Place this saddle on a pet", "Осідлати улюбленця"),
            Self::Whistle => ("Blow this whistle", "Свиснути в цей свисток"),
            Self::Leaf => ("Use this leaf as a whistle", "Свиснути крізь цей листок"),
            Self::Stethoscope => ("Listen through the stethoscope", "Послухати стетоскопом"),
            Self::Mirror => (
                "Show something its reflection",
                "Показати комусь його відображення",
            ),
            Self::Bell => ("Ring the bell", "Подзвонити у дзвіночок"),
            Self::Camera => ("Take a photograph", "Зробити знімок"),
            Self::Towel => (
                "Clean yourself off with this towel",
                "Витертися цим рушником",
            ),
            Self::CrystalBall => (
                "Peer into this crystal ball",
                "Зазирнути в цю кришталеву кулю",
            ),
            Self::Marker => (
                "Write on something with this marker",
                "Написати щось цим маркером",
            ),
            Self::Figurine => ("Make this figurine transform", "Оживити цю статуетку"),
            Self::UnicornHorn => ("Use this unicorn horn", "Скористатися цим рогом єдинорога"),
            Self::HornOfPlenty => ("Blow into the horn of plenty", "Засурмити в ріг достатку"),
            Self::Instrument => (
                "Play this musical instrument",
                "Заграти на цьому інструменті",
            ),
            Self::Trap => ("Arm this trap", "Спорядити цю пастку"),
            Self::Digger => ("Dig with this digging tool", "Копати цим знаряддям"),
            Self::BreakWand => ("Break this wand", "Зламати цей жезл"),
            _ => return None,
        })
    }

    pub(super) fn en(&self) -> String {
        let light = |lit: &bool| if *lit { "Extinguish" } else { "Light" };
        match self {
            Self::Candelabrum { lit } => format!("{} the candelabrum", light(lit)),
            Self::AttachCandles { lit, many } => {
                let these = if *many { "these" } else { "this" };
                let (light, them) = (light(lit).to_lowercase(), if *many { "them" } else { "it" });
                format!("Attach {these} to your candelabrum, or {light} {them}")
            }
            Self::Candles { lit, many, name } => {
                let these = if *many { "these" } else { "this" };
                format!("{} {these} {name}", light(lit))
            }
            Self::LightSource { lit } => format!("{} this light source", light(lit)),
            Self::Leash { pet: Some(pet) } => format!("Detach this leash from {pet}"),
            Self::Oil { lit } => format!("{} this oil", light(lit)),
            Self::DipInto { many: true } => "Dip something into one of these potions".into(),
            Self::DipInto { many: false } => "Dip something into this potion".into(),
            fixed => fixed.fixed().map_or(String::new(), |t| t.0.into()),
        }
    }

    pub(super) fn uk(&self) -> String {
        let light = |lit: &bool| {
            if *lit {
                "Погасити"
            } else {
                "Запалити"
            }
        };
        match self {
            Self::Candelabrum { lit } => format!("{} канделябр", light(lit)),
            Self::AttachCandles { lit, .. } => {
                let light = light(lit).to_lowercase();
                format!("Вставити в канделябр або {light}")
            }
            Self::Candles { lit, name, .. } => format!("{}: {name}", light(lit)),
            Self::LightSource { lit } => format!("{} це світло", light(lit)),
            Self::Leash { pet: Some(pet) } => format!("Відпустити з цього повідця: {pet}"),
            Self::Oil { lit } => format!("{} цю олію", light(lit)),
            Self::DipInto { many: true } => "Занурити щось в одне з цих зіль".into(),
            Self::DipInto { many: false } => "Занурити щось у це зілля".into(),
            fixed => fixed.fixed().map_or(String::new(), |t| t.1.into()),
        }
    }
}

/// What `r` reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadWhat {
    Cookie,
    Shirt,
    Apron,
    Pattern,
    /// `magic`: it may have some.
    Scroll {
        magic: bool,
    },
    BlankBook,
    Novel(String),
    Tome,
    Spellbook,
}

impl ReadWhat {
    pub(super) fn text(&self) -> (String, &'static str) {
        let (en, uk) = match self {
            Self::Novel(name) => return (format!("Read this {name}"), "Прочитати цей роман"),
            Self::Cookie => (
                "Read the message inside this cookie",
                "Прочитати записку в печиві",
            ),
            Self::Shirt => (
                "Read the slogan on the shirt",
                "Прочитати напис на футболці",
            ),
            Self::Apron => ("Read the slogan on the apron", "Прочитати напис на фартусі"),
            Self::Pattern => (
                "Look at the pattern on the shirt",
                "Роздивитися візерунок сорочки",
            ),
            Self::Scroll { magic: true } => (
                "Read this scroll to activate its magic",
                "Прочитати цей сувій і вивільнити його чари",
            ),
            Self::Scroll { magic: false } => ("Read this scroll", "Прочитати цей сувій"),
            Self::BlankBook => ("Read this spellbook", "Прочитати цю книгу чарів"),
            Self::Tome => ("Examine this tome", "Оглянути цей фоліант"),
            Self::Spellbook => ("Study this spellbook", "Вивчити цю книгу чарів"),
        };
        (en.into(), uk)
    }
}
