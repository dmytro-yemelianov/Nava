//! The codes of a Ukrainian quest text: `{code,flag,...}` puts a name in, and
//! `{p?he|she}` chooses by a gender.

use super::names::{name_forms, rank_forms, Forms, Gender, NameKind};

/// What C's `convert_arg` reads of the game, in C's English words.
#[derive(Debug, Clone, Default)]
pub struct Facts<'a> {
    /// The hero's name (`%p`), which is not declined.
    pub player: &'a str,
    /// The role's name for her gender (`%c`).
    pub role: &'a str,
    /// Whether the hero is female.
    pub female: bool,
    /// The rank at her level (`%r`).
    pub rank: &'a str,
    /// The rank at the quest's lowest level (`%R`).
    pub quest_rank: &'a str,
    /// The leader, without "the".
    pub leader: &'a str,
    /// The nemesis, without "the".
    pub nemesis: &'a str,
    /// The guardians' species (`%g`).
    pub guardian: &'a str,
    /// The quest artifact.
    pub artifact: &'a str,
    /// The home (`%H`).
    pub home: &'a str,
    /// The intermediate place (`%i`).
    pub intermed: &'a str,
    /// The god of her original alignment (`%d`), and whether a goddess.
    pub god: std::borrow::Cow<'a, str>,
    /// Whether `%d` is a goddess.
    pub god_female: bool,
    /// The lawful god (`%D`).
    pub lawful_god: std::borrow::Cow<'a, str>,
    /// Whether `%D` is a goddess.
    pub lawful_female: bool,
    /// The leader's gender: 0 male, 1 female, 2 neuter.
    pub leader_gend: u8,
    /// The nemesis's gender, the same way.
    pub nemesis_gend: u8,
    /// The alignment she began with (`%a`): -1, 0 or 1.
    pub align_base: i32,
    /// Her alignment now (`%A`).
    pub align_now: i32,
    /// Whether she senses and does not see (`%x`).
    pub blind: bool,
}

/// What the flags after a code ask for.
#[derive(Default)]
struct Flags {
    case: usize,
    plural: bool,
    cap: bool,
    agree: Option<Gender>,
    pronoun: bool,
    after_preposition: bool,
    at: bool,
    verb: usize,
}

const CASES: [&str; 7] = ["nom", "gen", "dat", "acc", "ins", "loc", "voc"];

fn flags<'a>(words: impl Iterator<Item = &'a str>) -> Option<Flags> {
    let mut out = Flags::default();
    for word in words {
        if let Some(case) = CASES.iter().position(|c| *c == word) {
            out.case = case;
            continue;
        }
        match word {
            "pl" => out.plural = true,
            "cap" => out.cap = true,
            "m" => out.agree = Some(Gender::Masculine),
            "f" => out.agree = Some(Gender::Feminine),
            "n" => out.agree = Some(Gender::Neuter),
            "pron" => out.pronoun = true,
            "prep" => out.after_preposition = true,
            "at" => out.at = true,
            "ty" => out.verb = 1,
            "inf" => out.verb = 2,
            "past" => out.verb = 3,
            _ => return None,
        }
    }
    Some(out)
}

/// The pronoun of a name of `gender`, in one of the cases.
fn pronoun(gender: Gender, case: usize, after: bool) -> &'static str {
    let [plain, bound] = match gender {
        Gender::Masculine => [
            ["він", "його", "йому", "його", "ним", "ньому", "він"],
            ["він", "нього", "ньому", "нього", "ним", "ньому", "він"],
        ],
        Gender::Feminine => [
            ["вона", "її", "їй", "її", "нею", "ній", "вона"],
            ["вона", "неї", "ній", "неї", "нею", "ній", "вона"],
        ],
        Gender::Neuter => [
            ["воно", "його", "йому", "його", "ним", "ньому", "воно"],
            ["воно", "нього", "ньому", "нього", "ним", "ньому", "воно"],
        ],
        Gender::Plural => [
            ["вони", "їх", "їм", "їх", "ними", "них", "вони"],
            ["вони", "них", "ним", "них", "ними", "них", "вони"],
        ],
    };
    match after {
        true => bound[case],
        false => plain[case],
    }
}

fn of_gend(gend: u8) -> Gender {
    match gend {
        1 => Gender::Feminine,
        2 => Gender::Neuter,
        _ => Gender::Masculine,
    }
}

fn female_or(female: bool) -> Gender {
    of_gend(u8::from(female))
}

/// The forms of a person or a role whose name differs by gender.
fn gendered(kind: NameKind, en: &str, female: bool) -> Option<Forms> {
    let suffix = if female { "f" } else { "m" };
    name_forms(kind, &format!("{en}:{suffix}"), None).or_else(|| name_forms(kind, en, None))
}

fn align_name(alignment: i32) -> &'static str {
    match alignment {
        -1 => "chaotic",
        0 => "neutral",
        1 => "lawful",
        _ => "unaligned",
    }
}

impl Facts<'_> {
    /// The forms that `code` puts in, and the English they were found by.
    fn forms(&self, code: &str, agree: Gender) -> Option<(Option<Forms>, &str)> {
        let named = |kind, en| (name_forms(kind, en, None), en);
        let god = |female| if female { "goddess" } else { "god" };
        let align = |en| (name_forms(NameKind::Align, en, Some(agree)), en);
        Some(match code {
            "c" => (gendered(NameKind::Role, self.role, self.female), self.role),
            "r" => (rank_forms(self.rank, self.female), self.rank),
            "R" => (rank_forms(self.quest_rank, self.female), self.quest_rank),
            "s" => named(
                NameKind::Word,
                if self.female { "sister" } else { "brother" },
            ),
            "S" => named(NameKind::Word, if self.female { "daughter" } else { "son" }),
            "l" => named(NameKind::Person, self.leader),
            "n" => {
                let female = self.nemesis_gend == 1;
                (
                    gendered(NameKind::Person, self.nemesis, female),
                    self.nemesis,
                )
            }
            "g" => named(NameKind::Person, self.guardian),
            "G" => named(NameKind::Word, god(self.god_female)),
            "o" => named(NameKind::Artifact, self.artifact),
            "O" => named(NameKind::Short, self.artifact),
            "i" => named(NameKind::Place, self.intermed),
            "H" => named(NameKind::Place, self.home),
            "Z" => named(NameKind::Place, "The Dungeons of Doom"),
            "d" => named(NameKind::God, &self.god),
            "D" => named(NameKind::God, &self.lawful_god),
            "a" => align(align_name(self.align_base)),
            "A" => align(align_name(self.align_now)),
            "C" => align("chaotic"),
            "N" => align("neutral"),
            "L" => align("lawful"),
            _ => return None,
        })
    }

    /// The gender a choice `{who?...}` hangs on.
    fn gender_of(&self, who: &str) -> Option<Gender> {
        Some(match who {
            "p" => female_or(self.female),
            "l" => of_gend(self.leader_gend),
            "n" => of_gend(self.nemesis_gend),
            "d" => female_or(self.god_female),
            "D" => female_or(self.lawful_female),
            "o" => name_forms(NameKind::Artifact, self.artifact, None)?.gender,
            _ => return None,
        })
    }

    /// The text between braces; `None` leaves it as it stands.
    fn code(&self, inside: &str) -> Option<String> {
        if let Some((who, forms)) = inside.split_once('?') {
            let at = match self.gender_of(who)? {
                Gender::Masculine => 0,
                Gender::Feminine => 1,
                Gender::Neuter => 2,
                Gender::Plural => 3,
            };
            let forms: Vec<&str> = forms.split('|').collect();
            let chosen = forms.get(at).or_else(|| forms.first())?;
            return (forms.len() >= 2).then(|| (*chosen).to_owned());
        }
        let mut words = inside.split(',');
        let code = words.next()?;
        let flags = flags(words)?;
        let text = match code {
            "p" => self.player.to_owned(),
            "x" => self.verb(flags.verb).to_owned(),
            _ => self.name(code, &flags)?,
        };
        Some(if flags.cap { capitalized(&text) } else { text })
    }

    fn name(&self, code: &str, flags: &Flags) -> Option<String> {
        let (forms, en) = self.forms(code, flags.agree.unwrap_or(Gender::Masculine))?;
        // a name the tables do not have stays English: a test covers them all
        let Some(forms) = forms else {
            return Some(en.to_owned());
        };
        if flags.pronoun {
            let gender = match code {
                "l" | "n" | "d" | "D" => self.gender_of(code)?,
                _ => forms.gender,
            };
            return Some(pronoun(gender, flags.case, flags.after_preposition).to_owned());
        }
        let list = if flags.plural {
            forms.plural
        } else {
            forms.singular
        };
        Some(match flags.at {
            true => format!("{} {}", forms.preposition, list[5]),
            false => list[flags.case].to_owned(),
        })
    }

    /// `%x`: бачите, бачиш, побачити, побачили.
    fn verb(&self, form: usize) -> &'static str {
        match self.blind {
            false => ["бачите", "бачиш", "побачити", "побачили"][form],
            true => ["відчуваєте", "відчуваєш", "відчути", "відчули"][form],
        }
    }
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    let first = chars.next().into_iter().flat_map(char::to_uppercase);
    first.chain(chars).collect()
}

/// One line of a Ukrainian text with its codes replaced.
// C: questpgr.c convert_line
pub fn render(line: &str, facts: &Facts) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('{') {
        let (before, from) = rest.split_at(open);
        out.push_str(before);
        let Some(close) = from.find('}') else {
            rest = from;
            break;
        };
        match facts.code(&from[1..close]) {
            Some(text) => out.push_str(&text),
            None => out.push_str(&from[..=close]),
        }
        rest = &from[close + 1..];
    }
    out + rest
}
