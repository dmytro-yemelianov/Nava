//! The calculators: what each asks, and the query the engine's calculator takes.

use super::answers;
use super::book;
use super::form::{Field, Value};
use super::reader::Reader;
use nava_agent::calc::{prayer, price, spell};
use nava_handbook::book::Words;
use nava_i18n::Locale;
use serde_json::{Map, Value as Json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Calculator {
    Price,
    Spell,
    Pray,
}

const ALIGNMENTS: [&str; 3] = ["lawful", "neutral", "chaotic"];

/// What makes the fields of one calculator: its words and the language.
struct Asker {
    words: Words,
    locale: Locale,
}

impl Asker {
    fn field(&self, name: &'static str, value: Value) -> Field {
        Field {
            name,
            label: self.words.get(name).to_string(),
            hint: None,
            value,
        }
    }

    fn number(&self, name: &'static str, first: &str) -> Field {
        self.field(name, Value::Number(first.to_string()))
    }

    fn flag(&self, name: &'static str) -> Field {
        self.field(name, Value::Flag(false))
    }

    fn choice(&self, name: &'static str, options: Vec<(String, String)>, first: &str) -> Field {
        let at = options.iter().position(|(code, _)| code == first);
        let at = at.expect("a choice among its options");
        self.field(name, Value::Choice(options, at))
    }

    /// A choice among `codes`, their words under `group`.
    fn coded(&self, name: &'static str, codes: &[&str], group: &str, first: &str) -> Field {
        let words = match group {
            "" => self.words,
            group => self.words.part(group),
        };
        let option = |code: &&str| (code.to_string(), words.get(code).to_string());
        self.choice(name, codes.iter().map(option).collect(), first)
    }

    fn role(&self, first: &str) -> Field {
        self.choice("role", book().group("role", self.locale), first)
    }

    fn armour(&self, name: &'static str) -> Field {
        let nothing = (String::new(), self.words.get("nothing").to_string());
        let worn = book().armour(name, self.locale);
        self.choice(name, [nothing].into_iter().chain(worn).collect(), "")
    }

    fn price(&self) -> Vec<Field> {
        let hungers = ["satiated", "normal", "hungry", "weak", "fainting"];
        vec![
            self.number("price", ""),
            self.coded("keeper", &["sells", "buys"], "", "sells"),
            self.number("quantity", "1"),
            self.coded("per", &["stack", "each"], "", "stack"),
            self.number("charisma", ""),
            self.number("level", "1"),
            self.coded("hunger", &hungers, "hungers", "normal"),
            self.role("VALKYRIE").hinted(self.words.get("roleHint")),
            self.flag("angry"),
            self.flag("dunce_cap"),
            self.flag("shirt"),
        ]
    }

    fn spell(&self) -> Vec<Field> {
        let skills = ["unskilled", "basic", "skilled", "expert"];
        let armour = ["suit", "cloak", "shield", "helm", "gloves", "boots"];
        let mut fields = vec![
            self.role("WIZARD"),
            self.number("level", "1"),
            self.number("int", ""),
            self.number("wis", ""),
            self.coded("skill", &skills, "skills", "basic"),
        ];
        fields.extend(armour.map(|name| self.armour(name)));
        fields.push(self.flag("quarterstaff"));
        fields
    }

    fn pray(&self) -> Vec<Field> {
        let [lawful, neutral, chaotic] = ALIGNMENTS;
        let altars = ["none", lawful, neutral, chaotic, "unaligned"];
        let troubles = ["none", "minor", "major"];
        vec![
            self.coded("alignment", &ALIGNMENTS, "alignments", neutral),
            self.coded("altar", &altars, "altars", "none"),
            self.flag("temple"),
            self.flag("water"),
            self.flag("gehennom"),
            self.coded("trouble", &troubles, "troubles", "none"),
            self.number("record", "10")
                .hinted(self.words.get("recordHint")),
            self.number("luck", "0"),
            self.number("anger", "0"),
            self.number("timeout", "0")
                .hinted(self.words.get("timeoutHint")),
        ]
    }
}

impl Calculator {
    pub const ALL: [Calculator; 3] = [Calculator::Price, Calculator::Spell, Calculator::Pray];

    fn code(self) -> &'static str {
        match self {
            Calculator::Price => "price",
            Calculator::Spell => "spell",
            Calculator::Pray => "pray",
        }
    }

    pub fn words(self, locale: Locale) -> Words {
        Words::of(locale).part(self.code())
    }

    /// Its name in the list.
    pub fn title(self, locale: Locale) -> &'static str {
        Words::of(locale).get(match self {
            Calculator::Price => "priceLink",
            Calculator::Spell => "spellLink",
            Calculator::Pray => "prayLink",
        })
    }

    pub(super) fn fields(self, locale: Locale) -> Vec<Field> {
        let words = self.words(locale);
        let asker = Asker { words, locale };
        match self {
            Calculator::Price => asker.price(),
            Calculator::Spell => asker.spell(),
            Calculator::Pray => asker.pray(),
        }
    }

    /// The least and the most of each number, as the engine takes them.
    pub(super) fn limits(self) -> Json {
        let limits = match self {
            Calculator::Price => price::limits(),
            Calculator::Spell => spell::limits(),
            Calculator::Pray => prayer::limits(),
        };
        serde_json::from_str(&limits).expect("the limits of a calculator")
    }

    pub(super) fn answer(self, fields: &[Field], locale: Locale) -> Result<Reader, String> {
        let query = self.query(fields).to_string();
        let answer = match self {
            Calculator::Price => price::answer(&query),
            Calculator::Spell => spell::answer(&query),
            Calculator::Pray => prayer::answer(&query),
        }?;
        let answer = serde_json::from_str(&answer).map_err(|e| e.to_string())?;
        let ask = answers::Told {
            words: self.words(locale),
            locale,
        };
        Ok(match self {
            Calculator::Price => ask.price(&answer),
            Calculator::Spell => ask.spell(&answer),
            Calculator::Pray => ask.pray(&answer),
        })
    }

    fn query(self, fields: &[Field]) -> Json {
        let mut query = Map::new();
        for field in fields {
            query.insert(field.name.to_string(), field.value.json());
        }
        if self == Calculator::Price {
            let number = |key: &str| query[key].as_i64().unwrap_or(0);
            // the query holds the price of the whole stack
            let each = per_shown(fields) && query["per"] == "each";
            let whole = number("price") * if each { number("quantity") } else { 1 };
            query.insert("price".into(), whole.into());
            query.remove("per");
        }
        Json::Object(query)
    }

    /// Whether the form shows the field `name`.
    pub(super) fn shows(self, name: &str, fields: &[Field]) -> bool {
        self != Calculator::Price || name != "per" || per_shown(fields)
    }
}

/// A keeper asking for a stack may name the price of one: "each" or "per".
// C: shk.c addtobill
fn per_shown(fields: &[Field]) -> bool {
    let of = |name: &str| {
        fields
            .iter()
            .find(|f| f.name == name)
            .map(|f| f.value.json())
    };
    let many = of("quantity").and_then(|n| n.as_i64());
    of("keeper") == Some("sells".into()) && many.is_some_and(|n| n > 1)
}
