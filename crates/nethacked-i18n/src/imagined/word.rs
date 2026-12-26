//! The colour or the liquid of a line, as a hallucinating hero has it (C
//! do_name.c `hcolor`, `hliquid`). The sim draws the word where C calls the
//! helper; the lines here are made from what it drew.

use std::borrow::Cow;

use nethacked_data::display_words::{HCOLORS, HLIQUIDS};
use nethacked_types::Locale;

use super::{hcolor_uk, hliquid_uk, line, Case, Noun, UkGender};
use crate::{capitalize_first, grammar::an};

/// Which of C's lists the word is from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum List {
    Colors,
    Liquids,
}

/// The true word, C's `colorpref` or `liquidpref`, and what she imagines
/// instead: an index of `hcolors[]` or `hliquids[]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Imagined<'a> {
    list: List,
    truth: &'a str,
    index: Option<usize>,
}

impl<'a> Imagined<'a> {
    pub fn color(truth: &'a str, index: Option<usize>) -> Self {
        let list = List::Colors;
        Self { list, truth, index }
    }

    pub fn liquid(truth: &'a str, index: Option<usize>) -> Self {
        let list = List::Liquids;
        Self { list, truth, index }
    }

    pub(crate) fn truth(&self) -> &'a str {
        self.truth
    }

    fn words(&self) -> &'static [&'static str] {
        match self.list {
            List::Colors => HCOLORS,
            List::Liquids => HLIQUIDS,
        }
    }

    /// C's word.
    pub fn en(&self) -> &'a str {
        let imagined = self.index.and_then(|i| self.words().get(i));
        imagined.copied().unwrap_or(self.truth)
    }

    /// The Ukrainian word; `truth` is the true one in the form that the line
    /// needs, and its ending tells the imagined one's.
    pub fn uk<'b>(&self, truth: &'b str) -> Cow<'b, str> {
        let imagined = self.index.map(|_| self.en());
        let word = imagined.and_then(|seen| match self.list {
            List::Colors => line::color_word(truth, seen),
            List::Liquids => line::liquid_word(truth, seen),
        });
        word.map_or(truth.into(), Cow::Owned)
    }

    /// A Ukrainian line written with the true word, with this one for it.
    pub(crate) fn line_uk(&self, line: impl Into<String>) -> String {
        let line = line.into();
        self.in_line(&line, Locale::Uk).into_owned()
    }

    /// The imagined color in a form; `None` where she sees the true one.
    pub(crate) fn color_form(&self, gender: UkGender, case: Case) -> Option<String> {
        self.index?;
        hcolor_uk(self.en(), gender, case)
    }

    /// The imagined liquid; `None` where she sees the true one.
    pub(crate) fn liquid_noun(&self) -> Option<Noun> {
        self.index.and_then(|_| hliquid_uk(self.en()))
    }

    /// The Ukrainian colour of what glows: "(світиться) чорним".
    pub(crate) fn glow_uk(&self) -> Cow<'a, str> {
        self.uk(match self.truth {
            "amber" => "бурштиновим",
            "black" => "чорним",
            "blue" => "синім",
            "brown" => "коричневим",
            "gray" => "сірим",
            "light blue" => "блакитним",
            "purple" => "пурпуровим",
            "red" => "червоним",
            "silver" => "сріблястим",
            "white" => "білим",
            other => other,
        })
    }

    /// C's word in an English line; a Ukrainian one is made from the truth.
    pub fn word(&self, locale: Locale) -> &'a str {
        match locale {
            Locale::En => self.en(),
            Locale::Uk => self.truth,
        }
    }

    /// C's word, or the Ukrainian one for `truth`, as [`Self::uk`].
    pub fn pick<'b>(&self, truth: &'b str, locale: Locale) -> Cow<'b, str>
    where
        'a: 'b,
    {
        match locale {
            Locale::En => self.en().into(),
            Locale::Uk => self.uk(truth),
        }
    }

    /// `line` with this word for the true one, which it names once.
    pub fn in_line<'l>(&self, line: &'l str, locale: Locale) -> Cow<'l, str> {
        self.replace(line, locale, self.truth, self.en())
    }

    /// `line` with this word and its article for the true ones: C's
    /// `an(hcolor(...))`.
    pub fn an_in_line<'l>(&self, line: &'l str, locale: Locale) -> Cow<'l, str> {
        self.replace(line, locale, &an(self.truth), &an(self.en()))
    }

    fn replace<'l>(&self, line: &'l str, locale: Locale, truth: &str, seen: &str) -> Cow<'l, str> {
        if self.index.is_none() {
            return line.into();
        }
        if locale == Locale::Uk {
            return match self.list {
                List::Colors => line::color_in_line(line, self.truth, self.en()),
                List::Liquids => line::liquid_in_line(line, self.truth, self.en()),
            };
        }
        if let Some(rest) = line.strip_prefix(&capitalize_first(truth)) {
            return format!("{}{rest}", capitalize_first(seen)).into();
        }
        debug_assert!(line.contains(truth), "{line:?} names no {truth:?}");
        line.replacen(truth, seen, 1).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_takes_the_word_and_its_article() {
        let ultraviolet = Imagined::color("golden", Some(0));
        let line = "You are surrounded by a golden glow.";
        let seen = ultraviolet.an_in_line(line, Locale::En);
        assert_eq!(seen, "You are surrounded by an ultraviolet glow.");
        assert_eq!(
            Imagined::color("black", Some(0)).an_in_line("A black glow.", Locale::En),
            "An ultraviolet glow."
        );
        assert_eq!(
            Imagined::color("golden", None).in_line(line, Locale::En),
            line
        );
        let water = Imagined::liquid("water", Some(0));
        let line = "The water glows for a moment.";
        assert_eq!(
            water.in_line(line, Locale::En),
            "The yoghurt glows for a moment."
        );
    }
}
