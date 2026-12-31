//! What the validator and the readers of a pack say, in Ukrainian: the rules of the web page
//! (`web/js/pack-messages.js`), which tells how a rule is written.

use super::words::exported;
use nava_i18n::Locale;
use regex_lite::{Captures, Regex};
use serde_json::Value as Json;
use std::sync::OnceLock;

type Pairs = Vec<(Regex, String)>;

struct Rules {
    rules: Pairs,
    types: Pairs,
    tables: &'static Json,
    /// `{1}`, `{word:1}` or `{word:1,2}` in what is said.
    slot: Regex,
    /// What stands in quotes is the author's own value.
    quoted: Regex,
    /// `file: entry.field: message`, one of the errors of a refused pack.
    at: Regex,
}

fn pairs(of: &Json) -> Pairs {
    let text = |v: &Json| v.as_str().expect("a rule").to_string();
    let pair = |r: &Json| (made(&text(&r[0])), text(&r[1]));
    of.as_array().expect("rules").iter().map(pair).collect()
}

fn made(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a pattern")
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let of = &exported()["messages"];
        Rules {
            rules: pairs(&of["rules"]),
            types: pairs(&of["types"]),
            tables: &of["tables"],
            slot: made(r"\{(?:(\w+):)?(\d+)(?:,(\d+))?\}"),
            quoted: made(r#""(?:[^"\\]|\\.)*"|`[^`]*`"#),
            at: made(r"^(\S+\.toml): (.*?): ([\s\S]*)$"),
        }
    })
}

impl Rules {
    fn typed(&self, text: &str) -> String {
        let said = |plain: &str| {
            let first = plain.to_string();
            let turn = |s: String, (from, to): &(Regex, String)| from.replace(&s, to).into_owned();
            self.types.iter().fold(first, turn)
        };
        let (mut out, mut after) = (String::new(), 0);
        for own in self.quoted.find_iter(text) {
            out += &said(&text[after..own.start()]);
            out += own.as_str();
            after = own.end();
        }
        out + &said(&text[after..])
    }

    fn word(&self, how: &str, of: &str, to: &str) -> String {
        match how {
            "say" => self.say(of),
            "each" => {
                let each: Vec<String> = of.split("; ").map(|m| self.say_at(m)).collect();
                each.join("; ")
            }
            "fields" => of.replacen(" and ", " і ", 1),
            "typed" => self.typed(of),
            "oneOf" => {
                let list = of.strip_prefix("one of ");
                let list = list.map_or(of.to_string(), |l| format!("одне з: {l}"));
                list.replace(" or ", " або ")
            }
            "ends" => of
                .replacen("newline", "новий рядок", 1)
                .replace(" or ", " або "),
            "range" if of == to => of.to_string(),
            "range" => format!("від {of} до {to}"),
            table => {
                let known = self.tables[table][of].as_str();
                known.unwrap_or(of).to_string()
            }
        }
    }

    fn filled(&self, template: &str, groups: &Captures) -> String {
        let group = |slot: &Captures, i: usize| {
            let at = slot.get(i).and_then(|n| n.as_str().parse().ok());
            let of = at.and_then(|n: usize| groups.get(n));
            of.map_or("", |m| m.as_str()).to_string()
        };
        let fill = |slot: &Captures| match slot.get(1) {
            None => group(slot, 2),
            Some(how) => self.word(how.as_str(), &group(slot, 2), &group(slot, 3)),
        };
        self.slot.replace_all(template, fill).into_owned()
    }

    fn say_one(&self, message: &str) -> Option<String> {
        let mut rules = self.rules.iter();
        rules.find_map(|(pattern, said)| Some(self.filled(said, &pattern.captures(message)?)))
    }

    fn say(&self, message: &str) -> String {
        let text = message.trim_end();
        let line = |l: &str| self.say_one(l).unwrap_or_else(|| l.to_string());
        self.say_one(text).unwrap_or_else(|| {
            let lines: Vec<String> = text.split('\n').map(line).collect();
            lines.join("\n")
        })
    }

    fn say_at(&self, line: &str) -> String {
        match self.at.captures(line) {
            Some(at) => format!("{}: {}: {}", &at[1], &at[2], self.say(&at[3])),
            None => self.say(line),
        }
    }
}

/// What a message of several lines says, on one: a mistake of TOML draws the line of the file.
pub(super) fn on_a_line(message: &str) -> String {
    let lines: Vec<&str> = message.lines().map(str::trim).collect();
    if lines.len() < 2 {
        return message.to_string();
    }
    let drawn = |l: &str| l.is_empty() || l.starts_with('|') || l.contains(" | ");
    let told: Vec<&str> = lines.into_iter().filter(|l| !drawn(l)).collect();
    told.join("; ")
}

/// `message` of the pack's crate in the language of the game; one without a rule as it is.
pub(super) fn said(message: &str, locale: Locale) -> String {
    match locale {
        Locale::Uk => rules().say(message),
        _ => message.trim_end().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nava_pack::{check_files, PackFiles};

    fn refusal(file: &str, text: &str) -> String {
        let pack = "id = \"a\"\nname = \"A\"\nversion = \"1\"\nbase = \"vanilla\"\n";
        let files = [("pack.toml", pack), (file, text)];
        let files = files.map(|(k, v)| (k.to_string(), v.to_string()));
        let report = check_files(&PackFiles(files.into()));
        said(&report.errors[0].message, Locale::Uk)
    }

    // the same sentences as in web/js/pack-messages.test.mjs
    #[test]
    fn the_terminal_says_what_the_page_says() {
        let one = "[generation]\nroom_another_object_one_in = 1\n";
        assert_eq!(
            refusal("mechanics.toml", one),
            "generation.room_another_object_one_in: 1, а має бути від 2 до 1000000"
        );
        assert_eq!(
            refusal("monsters.toml", "[[monster]]\nname = \"zork\"\nlevel = 2\n"),
            "змінити не можна: немає такого запису (чудовисько)"
        );
        let torn = "[[monster]]\nname = \"jackal\"\nflags = [\"animal\"]\nmindless = true\n";
        assert_eq!(
            refusal("monsters.toml", torn),
            "jackal: поля `flags` і `mindless` суперечать одне одному: \
             у `flags` немає `mindless`, але `mindless = true`"
        );
        let unread = refusal("mechanics.toml", "[prices]\nfoo = 1\n");
        assert!(unread.starts_with("mechanics.toml: помилка TOML, рядок 2, стовпець 1\n"));
        assert!(
            unread.contains("невідоме слово `foo`; має бути одне з: `"),
            "{unread}"
        );
        let typed = refusal(
            "monsters.toml",
            "[[monster]]\nname = \"jackal\"\nlevel = \"map\"\n",
        );
        assert!(
            typed.contains(
                "хибне значення: рядок \"map\"; має бути ціле число, не менше нуля (u32)"
            ),
            "{typed}"
        );
    }

    #[test]
    fn what_has_no_rule_and_the_english_stay() {
        assert_eq!(said("something new", Locale::Uk), "something new");
        let missing = "missing field `name`";
        assert_eq!(said(missing, Locale::En), missing);
        assert_eq!(said(missing, Locale::Uk), "немає поля `name`");
    }
}
