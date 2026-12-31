//! What the calculators answer, in the words of the web handbook.

use super::book;
use super::reader::Reader;
use nava_handbook::book::{plain, Kind, Part, Section, Target, Words};
use nava_i18n::Locale;
use serde_json::Value as Json;

pub(super) struct Told {
    pub words: Words,
    pub locale: Locale,
}

fn list(of: &Json) -> &[Json] {
    of.as_array().map_or(&[], Vec::as_slice)
}

/// Ways of `of` as a whole percent, half up.
fn percent(ways: i64, of: i64) -> String {
    ((200 * ways + of) / (2 * of)).to_string()
}

impl Told {
    fn section(&self, key: &str, list: Vec<Vec<Part>>) -> Section {
        Section {
            title: self.words.get(key).to_string(),
            list,
            ..Default::default()
        }
    }

    /// The answer's page: what it says, its sections, and what is assumed.
    fn page(&self, status: String, mut sections: Vec<Section>, assumed: Vec<String>) -> Reader {
        let assumed = assumed.into_iter().map(|a| vec![plain(a)]).collect();
        sections.push(self.section("assumed", assumed));
        let title = self.words.get("title").to_string();
        Reader::answer(title, status, sections, self.locale)
    }

    /// A link to an item; `None` for C's spare looks, which have no name and no page.
    fn item(&self, id: &Json) -> Option<Part> {
        let id = id.as_str()?.to_string();
        let text = book().name(Kind::Item, &id, self.locale)?;
        let to = Target {
            kind: Kind::Item,
            id,
        };
        Some(Part { text, to: Some(to) })
    }

    fn cause(&self, cause: &Json) -> String {
        let w = self.words;
        let enchanted = cause["enchantment"].as_i64().map(|n| match n {
            1.. => w.with("enchant", &[&n.to_string()]),
            _ => w.get("enchantNone").to_string(),
        });
        let surcharge = cause["surcharge"].as_bool().map(|on| match on {
            true => w.get("surcharge").to_string(),
            false => w.get("noSurcharge").to_string(),
        });
        let flag = |field: &str, word: &str| {
            let on = cause[field].as_bool() == Some(true);
            on.then(|| w.get(word).to_string())
        };
        let said = [
            enchanted,
            surcharge,
            flag("priced_as_gem", "gem"),
            flag("holy_or_unholy", "holy"),
            flag("keepers", "someKeepers"),
        ];
        let said: Vec<String> = said.into_iter().flatten().collect();
        match said.is_empty() {
            true => w.get("plain").to_string(),
            false => said.join(", "),
        }
    }

    pub fn price(&self, answer: &Json) -> Reader {
        let fit = |m: &Json| {
            let link = self.item(&m["item"])?;
            let mut causes: Vec<String> = Vec::new();
            for cause in list(&m["causes"]) {
                let said = self.cause(cause);
                if !causes.contains(&said) {
                    causes.push(said);
                }
            }
            Some(vec![link, plain(format!(" — {}", causes.join("; ")))])
        };
        let fits: Vec<Vec<Part>> = list(&answer["matches"]).iter().filter_map(fit).collect();
        let status = match fits.len() {
            _ if answer["note"] == "angry" => self.words.get("angryPays").to_string(),
            0 => self.words.get("none").to_string(),
            n => self.words.with("fits", &[&n.to_string()]),
        };
        let found = Section {
            list: fits,
            ..Default::default()
        };
        let most = answer["max_enchantment"].to_string();
        self.page(
            status,
            vec![found],
            self.words.list("assumptions", &[&most]),
        )
    }

    pub fn spell(&self, answer: &Json) -> Reader {
        let spell = |s: &Json| {
            let numbers = (s["failure"].as_i64()?, s["level"].as_i64()?);
            Some((numbers, self.item(&s["item"])?))
        };
        let mut spells: Vec<_> = list(&answer["spells"]).iter().filter_map(spell).collect();
        spells.sort_by_cached_key(|((failure, level), link)| {
            (*failure, *level, nava_handbook::book::order_key(&link.text))
        });
        let status = self.words.with("listed", &[&spells.len().to_string()]);
        let (level_word, failure_word) = (self.words.get("spellLevel"), self.words.get("failure"));
        let line = |((failure, level), link): ((i64, i64), Part)| {
            let said = format!(" — {failure_word}: {failure}%, {level_word}: {level}");
            vec![link, plain(said.to_lowercase())]
        };
        let found = Section {
            list: spells.into_iter().map(line).collect(),
            ..Default::default()
        };
        self.page(status, vec![found], self.words.list("assumptions", &[]))
    }

    /// `chances` as lines: each thing, with its share where that is known.
    fn chances(&self, chances: &Json, names: &str) -> Vec<Vec<Part>> {
        let names = self.words.part(names);
        let of = chances["of"].as_i64().filter(|&of| of != 0);
        let line = |outcome: &Json| {
            let name = names.get(outcome[0].as_str().expect("an outcome"));
            let ways = outcome[1].as_i64().unwrap_or(0);
            let text = match of {
                None => name.to_string(),
                Some(of) => {
                    let values = [ways.to_string(), of.to_string(), percent(ways, of)];
                    let [ways, of, share] = &values;
                    self.words.with("share", &[name, ways, of, share])
                }
            };
            vec![plain(text)]
        };
        list(&chances["outcomes"]).iter().map(line).collect()
    }

    pub fn pray(&self, answer: &Json) -> Reader {
        let w = self.words;
        let on = |v: &Json| v.as_bool() == Some(true);
        let verdict = answer["verdict"].as_str().expect("a verdict");
        let mut notes = vec![
            w.get(if on(&answer["safe"]) {
                "safe"
            } else {
                "unsafe"
            }),
            w.part("follows").get(verdict),
        ];
        notes.extend(answer["water"].as_bool().map(|holy| match holy {
            true => w.get("waterHoly"),
            false => w.get("waterUnholy"),
        }));
        let mut sections = vec![Section {
            list: notes.into_iter().map(|n| vec![plain(n)]).collect(),
            ..Default::default()
        }];
        let (mend, favor, wrath) = (&answer["mend"], &answer["favor"], &answer["wrath"]);
        if !mend.is_null() {
            let known = mend["of"].as_i64().is_some_and(|of| of != 0);
            let title = if known { "mendTitle" } else { "mendByLuck" };
            sections.push(self.section(title, self.chances(mend, "mend")));
        }
        if !favor.is_null() {
            let share = |i: usize| answer["favor_share"][i].as_i64().unwrap_or(1);
            sections.push(Section {
                title: w.with("favorTitle", &[&percent(share(0), share(1))]),
                list: self.chances(favor, "favor"),
                ..Default::default()
            });
        }
        if !wrath.is_null() {
            let spares = on(&answer["wrath_may_spare"]);
            let title = if spares { "wrathMaybe" } else { "wrathTitle" };
            sections.push(self.section(title, self.chances(wrath, "wrath")));
        }
        let status = w.part("verdict").get(verdict).to_string();
        self.page(status, sections, w.list("assumptions", &[]))
    }
}
