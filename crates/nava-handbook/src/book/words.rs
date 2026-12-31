//! The page's own words, taken from `web/handbook/strings.js` by `scripts/handbook-words.mjs`.

use nava_types::Locale;
use serde_json::Value;
use std::sync::OnceLock;

/// The words of one language, or of a part of the page.
#[derive(Debug, Clone, Copy)]
pub struct Words(&'static Value);

impl Words {
    pub fn of(locale: Locale) -> Words {
        static ALL: OnceLock<Value> = OnceLock::new();
        let read = || super::parsed(include_str!("../../data/page-words.json"));
        Words(&ALL.get_or_init(read)[locale.code()])
    }

    /// The words under `key`.
    pub fn part(self, key: &str) -> Words {
        let part = &self.0[key];
        assert!(part.is_object(), "no words under {key}");
        Words(part)
    }

    pub fn get(self, key: &str) -> &'static str {
        self.0[key]
            .as_str()
            .unwrap_or_else(|| panic!("no page word {key}"))
    }

    /// The word `key` with `values` in the places `{0}`, `{1}` and so on.
    pub fn with(self, key: &str, values: &[&str]) -> String {
        filled(self.get(key), values)
    }

    /// The sentences under `key`, with `values` in their places.
    pub fn list(self, key: &str, values: &[&str]) -> Vec<String> {
        let list = self.0[key].as_array().expect("a list of words");
        let said = |v: &Value| filled(v.as_str().expect("a sentence"), values);
        list.iter().map(said).collect()
    }
}

/// One pass, so that a value with braces of its own stays as it is.
fn filled(template: &str, values: &[&str]) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        let place = rest[at + 1..].split('}').next().unwrap_or_default();
        match place.parse::<usize>().ok().and_then(|i| values.get(i)) {
            Some(value) => {
                out.push_str(value);
                rest = &rest[at + place.len() + 2..];
            }
            None => {
                out.push('{');
                rest = &rest[at + 1..];
            }
        }
    }
    out + rest
}

#[cfg(test)]
mod tests {
    #[test]
    fn values_go_to_their_places_once() {
        assert_eq!(super::filled("{1} of {0}{2}", &["{1}", "b"]), "b of {1}{2}");
    }
}
