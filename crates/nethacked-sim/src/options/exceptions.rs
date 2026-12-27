//! The exceptions of autopickup: regular expressions of an object's name, `<` to take it and
//! `>`, or nothing, to leave it.

use super::set::{push_exception, SetOutcome};
use super::{NewGameOptions, Options};
use crate::world::SimulationWorld;
use nethacked_types::Locale;
use regex_lite::Regex;
use serde::{Deserialize, Serialize};

/// C `struct autopickup_exception`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutopickupException {
    pub pattern: String,
    /// `<`: autopickup takes it.
    pub grab: bool,
}

impl AutopickupException {
    /// C `regex_match(name, ape->regex)`: the pattern anywhere in the name.
    // C: pickup.c check_autopickup_exceptions
    pub fn matches(&self, name: &str) -> bool {
        Regex::new(&self.pattern).is_ok_and(|r| r.is_match(name))
    }
}

/// C `sscanf(mapping, "\"<%253[^\"]\" %c", ...)` past the literal `start`: the count of the
/// fields read, the text and the character after the closing quote.
fn scan<'a>(mapping: &'a str, start: &str) -> Option<(u8, &'a str, Option<char>)> {
    let rest = mapping.strip_prefix(start)?;
    let quote = rest.find('"').unwrap_or(rest.len());
    let length = rest[..quote].char_indices().nth(253).map_or(quote, |c| c.0);
    if length == 0 {
        return None;
    }
    let after = rest[length..].strip_prefix('"');
    let end = after.and_then(|a| a.trim_start().chars().next());
    Some((1 + u8::from(end.is_some()), &rest[..length], end))
}

/// The pattern of a quoted mapping and whether it takes; `None` for C's syntax error.
// C: options.c add_autopickup_exception
fn parse(mapping: &str) -> Option<(&str, bool)> {
    let comment = |found: &(u8, &str, Option<char>)| found.0 == 2 && found.2 == Some('#');
    if let Some(found) = scan(mapping, "\"<") {
        if found.0 == 1 || comment(&found) {
            return Some((found.1, true));
        }
    }
    if let Some((1, text, _)) = scan(mapping, "\">") {
        return Some((text, false));
    }
    let found = scan(mapping, "\"")?;
    (found.0 == 1 || comment(&found)).then_some((found.1, false))
}

// C: options.c add_autopickup_exception
fn add(options: &mut Options, mapping: &str, locale: Locale) -> SetOutcome {
    let mut out = SetOutcome::new(false, locale);
    let Some((text, grab)) = parse(mapping) else {
        out.complain("syntax error in AUTOPICKUP_EXCEPTION", &[]);
        return out;
    };
    // not modelled: C's own words for a bad expression, its library's (M8c)
    if let Err(error) = Regex::new(text) {
        out.complain(
            "regex error in AUTOPICKUP_EXCEPTION: %s",
            &[&error.to_string()],
        );
        return out;
    }
    let one = AutopickupException {
        pattern: text.to_string(),
        grab,
    };
    push_exception(options, one);
    out.accepted = true;
    out
}

impl NewGameOptions {
    /// Adds an exception, written as C's config has it: `"<pattern"`, the quotes too.
    pub fn add_exception(&mut self, mapping: &str) -> SetOutcome {
        self.add_exception_in(mapping, Locale::En)
    }

    /// [`Self::add_exception`] with the complaint in `locale`.
    pub fn add_exception_in(&mut self, mapping: &str, locale: Locale) -> SetOutcome {
        add(&mut self.options, mapping, locale)
    }
}

impl SimulationWorld {
    /// Adds an exception in front of the others: `"<pattern"`, the quotes too.
    pub fn add_exception(&mut self, mapping: &str) -> SetOutcome {
        add(&mut self.options, mapping, self.locale)
    }

    /// Removes the exception at `index` of `options.autopickup_exceptions`.
    // C: options.c remove_autopickup_exception
    pub fn remove_exception(&mut self, index: usize) {
        let list = &mut self.options.autopickup_exceptions;
        if index < list.len() {
            list.remove(index);
        }
    }
}
