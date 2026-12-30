//! A name typed in a Ukrainian game, put into C's English before C's parsers
//! read it (`nethacked_i18n::reading`). What is not read goes on as typed, and
//! an English game reads nothing but what C reads.

use std::borrow::Cow;

use nethacked_data::ObjIdx;
use nethacked_i18n::objnam::{class_words, type_words};
use nethacked_i18n::reading::{self, Lexicon};
use nethacked_i18n::t_item;
use nethacked_types::Locale;

use crate::world::SimulationWorld;

#[cfg(test)]
mod tests;

impl SimulationWorld {
    fn translated<'a>(
        &self,
        typed: &'a str,
        read: impl FnOnce(&str) -> Option<String>,
    ) -> Cow<'a, str> {
        match (self.locale == Locale::Uk).then(|| read(typed)).flatten() {
            Some(english) => english.into(),
            None => typed.into(),
        }
    }

    /// The answer to a question that takes a species (genocide).
    pub(crate) fn species_in_english<'a>(&self, typed: &'a str) -> Cow<'a, str> {
        self.translated(typed, |t| reading::monster(t).map(String::from))
    }

    /// The answer to "What class of monsters?": a class before a species, as C
    /// `name_to_monclass` takes them.
    pub(crate) fn class_in_english<'a>(&self, typed: &'a str) -> Cow<'a, str> {
        self.translated(typed, |t| {
            let class = reading::monster_class(t);
            class.or_else(|| reading::monster(t)).map(String::from)
        })
    }

    /// The answer to "Become what kind of monster?": a species before a class,
    /// as `polyself` asks them.
    pub(crate) fn form_in_english<'a>(&self, typed: &'a str) -> Cow<'a, str> {
        self.translated(typed, |t| {
            let species = reading::monster(t);
            species
                .or_else(|| reading::monster_class(t))
                .map(String::from)
        })
    }

    /// The text of a wish.
    pub(crate) fn wish_in_english<'a>(&self, typed: &'a str) -> Cow<'a, str> {
        self.translated(typed, |t| {
            reading::is_ukrainian(t).then(|| self.wish_lexicon().wish(t))?
        })
    }

    /// Every object type and artifact of the game, in both languages.
    fn wish_lexicon(&self) -> Lexicon {
        let packs = self.ruleset.items.iter().filter(|d| d.id.is_none()).count();
        let mut objects = Vec::new();
        let mut classes = Vec::new();
        for samurai in [false, true] {
            for idx in 0..ObjIdx::COUNT + packs {
                let view = self.type_view(ObjIdx(idx as u16));
                objects.extend(type_words(&view, samurai));
                let class = class_words(&view);
                classes.extend(class.map(|(en, uk)| (en.to_string(), uk.to_string())));
            }
        }
        // the three waters have one type
        for water in ["holy water", "unholy water"] {
            let en = format!("potion of {water}");
            let uk = t_item(&en, Locale::Uk);
            objects.push((en, uk));
        }
        objects.append(&mut classes); // after the types: a type's name wins
        let artifacts = self.ruleset.artifacts.iter();
        let artifacts: Vec<_> = artifacts
            .filter_map(|a| self.ruleset.item_by_id(a.item))
            .map(|d| (d.name.clone(), t_item(&d.name, Locale::Uk)))
            .collect();
        let mut lexicon = Lexicon::new(&objects, &artifacts);
        // a fruit with no name is shown as C's row of the table
        lexicon.add_fruit("fruit", "fruit");
        for fruit in &self.progress.history.fruits.list {
            lexicon.add_fruit(&fruit.name, &t_item(&fruit.name, Locale::Uk));
        }
        lexicon
    }
}
