//! A wish in Ukrainian as C's English wish text: the count, the states, the
//! enchantment, the object, its monster and its name, in the order
//! `readobjnam` reads them. The states are the words `doname` writes.

use super::{as_written, is_ukrainian, monster, normalize, Names};

/// The adjectives of `doname`'s marks and erosion, by their stems.
const STATES: [(&str, &str); 24] = [
    ("благословенн", "blessed"),
    ("непроклят", "uncursed"),
    ("проклят", "cursed"),
    ("іржав", "rusty"),
    ("обгоріл", "burnt"),
    ("тріснут", "cracked"),
    ("роз'їден", "corroded"),
    ("гнил", "rotted"),
    ("закріплен", "fixed"),
    ("загартован", "tempered"),
    ("захищен", "erodeproof"),
    ("змащен", "greased"),
    ("отруєн", "poisoned"),
    ("порожн", "empty"),
    ("замкнен", "locked"),
    ("незамкнен", "unlocked"),
    ("надкушен", "partly eaten"),
    ("розбавлен", "diluted"),
    ("волог", "wet"),
    ("історичн", "historic"),
    ("справжн", "real"),
    ("мал", "small"),
    ("середн", "medium"),
    ("велик", "large"),
];

const ENDINGS: [&str; 18] = [
    "ий", "ій", "а", "я", "е", "є", "і", "ого", "ього", "ої", "ьої", "у", "ю", "им", "ім", "их",
    "іх", "ими",
];

/// Words and phrases that are no adjective of the table above.
const PHRASES: [(&str, &str); 11] = [
    ("дуже", "very"),
    ("геть", "thoroughly"),
    ("з пасткою", "trapped"),
    ("зламаний замок", "broken"),
    ("горить", "lit"),
    ("отруєно", "poisoned"),
    ("шпинат", "spinach"),
    ("самець", "male"),
    ("самиця", "female"),
    ("величезна", "very large"),
    ("фальшивий", "fake"),
];

/// What "захищений від ..." proofs against.
const PROOFED: [(&str, &str); 4] = [
    ("іржі", "rustproof"),
    ("корозії", "corrodeproof"),
    ("вогню", "fireproof"),
    ("гниття", "rotproof"),
];

fn state_of(word: &str) -> Option<&'static str> {
    if let Some((adjective, from)) = word.split_once(" від ") {
        let proofed = state_of(adjective) == Some("erodeproof");
        let found = PROOFED.iter().find(|(uk, _)| *uk == from);
        return found.map(|(_, en)| *en).filter(|_| proofed);
    }
    if let Some((_, en)) = PHRASES.iter().find(|(uk, _)| *uk == word) {
        return Some(en);
    }
    let found = STATES.iter().find(|(stem, _)| {
        word.strip_prefix(stem)
            .is_some_and(|end| ENDINGS.contains(&end))
    });
    found.map(|(_, en)| *en)
}

/// What the parts of a wish come to.
#[derive(Debug, Default)]
struct Parts {
    count: Option<String>,
    states: Vec<String>,
    enchantment: Option<String>,
    charges: Option<String>,
    monster: Option<String>,
    variety: Option<String>,
}

/// The objects and artifacts a wish can name in this game.
#[derive(Debug, Default)]
pub struct Lexicon {
    objects: Names,
    artifacts: Names,
}

impl Lexicon {
    /// From `(english, ukrainian)` pairs, as the game shows them. "gold piece"
    /// is also "золото".
    pub fn new(objects: &[(String, String)], artifacts: &[(String, String)]) -> Self {
        let mut lexicon = Self {
            objects: Names::new(objects),
            artifacts: Names::new(artifacts),
        };
        lexicon.objects.add("золото".into(), "gold piece", false);
        lexicon
    }

    /// A fruit the player has named: it is read as it is shown, translated or
    /// not.
    pub fn add_fruit(&mut self, en: &str, uk: &str) {
        self.objects.add(normalize(uk), en, false);
    }

    /// C's text of the wish `typed`; `None` if any part of it is not read.
    pub fn wish(&self, typed: &str) -> Option<String> {
        if !is_ukrainian(typed) {
            return None;
        }
        let words: Vec<&str> = typed.split_whitespace().collect();
        let (head, name) = split_name(&words);
        let mut parts = Parts::default();
        let mut head = head.join(" ");
        let name = match name {
            Some((verb, name)) => {
                let (name, around) = peel_end(&name.join(" "));
                head = format!("{head} {around}");
                let name = match verb {
                    "called" => unquoted(&name).to_string(),
                    _ => name,
                };
                Some((verb, self.artifact_in_english(&name)))
            }
            None => None,
        };
        let head = parts.take_marks(&head)?;
        let (en, plural) = self.object(&mut parts, &head)?;
        parts.monster = parts.monster.map(|m| as_written(&m, typed).to_string());
        if plural && parts.count.is_none() {
            parts.count = Some("2".into());
        }
        Some(parts.say(&en, name))
    }

    fn artifact_in_english(&self, name: &str) -> String {
        let found = self.artifacts.get(&normalize(name));
        found.map_or_else(|| name.to_string(), |(en, _)| en.to_string())
    }

    /// The object of `head`, after the count and the states before it.
    fn object(&self, parts: &mut Parts, head: &str) -> Option<(String, bool)> {
        let normal = normalize(head);
        let mut words: Vec<&str> = normal.split(' ').collect();
        if words[0].parse::<u32>().is_ok() {
            parts.count = Some(words.remove(0).into());
        }
        while !words.is_empty() {
            if let Some(found) = self.named(parts, &words) {
                return Some(found);
            }
            let phrase = |n: usize| words.get(..n).and_then(|w| state_of(&w.join(" ")));
            let (n, state) = [3, 2, 1].into_iter().find_map(|n| Some((n, phrase(n)?)))?;
            parts.states.push(state.into());
            words.drain(..n);
        }
        None
    }

    /// The words as an object or artifact, or as an object "of" a monster.
    fn named(&self, parts: &mut Parts, words: &[&str]) -> Option<(String, bool)> {
        let all = words.join(" ");
        let whole = self.objects.get(&all).or_else(|| self.artifacts.get(&all));
        if let Some((en, many)) = whole {
            return Some((en.into(), many));
        }
        (1..words.len()).find_map(|at| {
            let (en, many) = self.objects.get(&words[..at].join(" "))?;
            if !takes_monster(en) {
                return None;
            }
            let mut rest = &words[at..];
            if en == "tin" && matches!(rest, ["зі" | "з", "шпинатом"]) {
                parts.variety = Some("spinach".into());
                return Some((en.into(), many));
            }
            if matches!(rest.first(), Some(&("з" | "із" | "зі"))) {
                rest = &rest[1..];
            }
            parts.monster = Some(monster(&rest.join(" "))?.into());
            Some((en.into(), many))
        })
    }
}

fn takes_monster(en: &str) -> bool {
    matches!(en, "corpse" | "statue" | "figurine" | "tin" | "egg")
}

/// The words before "на ім'я" (C's "named"), "під назвою" ("called") or "з
/// написом" ("labeled"), and what follows.
type Named<'a> = (Vec<&'a str>, Option<(&'static str, Vec<&'a str>)>);

fn split_name<'a>(words: &[&'a str]) -> Named<'a> {
    let at = words.windows(2).enumerate().find_map(|(at, pair)| {
        match (normalize(pair[0]).as_str(), normalize(pair[1]).as_str()) {
            ("на", "ім'я") => Some((at, "named")),
            ("під", "назвою") => Some((at, "called")),
            ("з", "написом") => Some((at, "labeled")),
            _ => None,
        }
    });
    match at {
        Some((at, verb)) => (words[..at].to_vec(), Some((verb, words[at + 2..].to_vec()))),
        None => (words.to_vec(), None),
    }
}

/// Takes the brackets and the enchantment that `doname` puts after a name off
/// the end of it.
fn peel_end(name: &str) -> (String, String) {
    let mut name = name.trim();
    let mut around = Vec::new();
    loop {
        let bracket = name.ends_with(')').then(|| name.rfind('(')).flatten();
        let last = name.rfind(' ').map_or(0, |at| at + 1);
        let at = match bracket {
            Some(at) => at,
            None if last > 0 && is_enchantment(&name[last..]) => last,
            None => break,
        };
        around.push(&name[at..]);
        name = name[..at].trim_end();
    }
    around.reverse();
    (name.into(), around.join(" "))
}

/// A type's called name without the quotes the game shows it in.
fn unquoted(name: &str) -> &str {
    let pairs = [('«', '»'), ('"', '"'), ('“', '”'), ('„', '“')];
    let inside = |(open, close)| name.strip_prefix(open)?.strip_suffix(close);
    pairs.into_iter().find_map(inside).unwrap_or(name)
}

fn is_enchantment(word: &str) -> bool {
    let digits = word.strip_prefix(['+', '-']);
    digits.is_some_and(|d| !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit()))
}

impl Parts {
    /// Takes the enchantment and every bracket out of `text`; the rest, or
    /// `None` when a bracket holds what is not read.
    fn take_marks(&mut self, text: &str) -> Option<String> {
        let mut rest = String::new();
        let mut left = text;
        while let Some(open) = left.find('(') {
            rest.push_str(&left[..open]);
            let close = open + left[open..].find(')')?;
            if self.bracket(&left[open + 1..close]).is_none() {
                // a bracket of the name itself: "я (японська стріла)"
                rest.push_str(&left[open..=close]);
            }
            left = &left[close + 1..];
        }
        rest.push_str(left);
        let (signs, words): (Vec<&str>, Vec<&str>) =
            rest.split_whitespace().partition(|w| is_enchantment(w));
        self.enchantment = signs.first().map(|s| s.to_string());
        Some(words.join(" "))
    }

    fn bracket(&mut self, inside: &str) -> Option<()> {
        let charges = |c: char| c.is_ascii_digit() || c == ':' || c == '-';
        if inside.chars().all(charges) || inside == "lit" {
            self.charges = Some(inside.into());
            return Some(());
        }
        inside
            .split([',', ';'])
            .try_for_each(|mark| self.mark(&normalize(mark)))
    }

    /// One mark of `doname`'s brackets.
    fn mark(&mut self, mark: &str) -> Option<()> {
        if let Some(n) = mark.strip_suffix(" шт.") {
            self.count = Some(n.into());
        } else if let Some(n) = mark.strip_prefix("свічок: ") {
            self.charges = Some(n.split(' ').next()?.into());
        } else if mark.starts_with("речей усередині") || mark.starts_with("знесен")
        {
            // nothing a wish can ask for
        } else if mark.starts_with("почат") {
        } else if let Some(name) = monster(mark) {
            self.monster = Some(name.into());
        } else if let Some(variety) = tin_variety(mark) {
            self.variety = Some(variety.into());
        } else {
            let (level, word) = match mark.split_once(' ') {
                Some((level @ ("дуже" | "геть"), word)) => (state_of(level), word),
                _ => (None, mark),
            };
            self.states.extend(level.map(String::from));
            self.states.push(state_of(word)?.into());
        }
        Some(())
    }

    /// C's text: "2 blessed +1 statue of orc named X".
    fn say(self, en: &str, name: Option<(&str, String)>) -> String {
        let spinach = self.variety.as_deref() == Some("spinach")
            || self.states.iter().any(|s| s == "spinach");
        let mut out: Vec<String> = self.count.into_iter().collect();
        out.extend(self.states.into_iter().filter(|s| s != "spinach"));
        out.extend(self.enchantment);
        let variety = self.variety.filter(|v| v != "spinach");
        out.push(match self.monster {
            _ if en == "tin" && spinach => "tin of spinach".into(),
            Some(m) if en == "egg" => format!("{m} egg"),
            Some(m) if en == "tin" => match variety {
                Some(v) => format!("tin of {v} {m}"),
                None => format!("tin of {m}"),
            },
            Some(m) if takes_monster(en) => format!("{en} of {m}"),
            _ => en.into(),
        });
        out.extend(self.charges.map(|c| format!("({c})")));
        if let Some((verb, name)) = name {
            out.push(format!("{verb} {name}"));
        }
        out.join(" ")
    }
}

/// `xname`'s words for C's `tintxts[]`.
fn tin_variety(mark: &str) -> Option<&'static str> {
    let row = nethacked_types::generated::grammar::TINTXTS
        .iter()
        .find(|t| crate::objnam::tin_variety_uk(t.txt) == mark);
    row.map(|t| t.txt).filter(|_| is_ukrainian(mark))
}
