//! The encyclopedia (C pager.c `checkfile`, `ia_checkfile`, `do_supplemental_info`): which entry
//! of dat/data.base a name leads to, and the questions before its text is shown.

use nethacked_arena::ItemId;
use nethacked_data::texts::entries;
use nethacked_i18n::grammar::makesingular;
use nethacked_i18n::{objnam, Messages};
use nethacked_types::{Coord, Locale};
use serde::{Deserialize, Serialize};

use crate::events::GameEvent;
use crate::invent::itemactions::PURSE;
use crate::overview::strstri;
use crate::question::{AskForm, Then};
use crate::world::{say, SimulationWorld};

/// A text the hero may read, and the name she is asked about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InfoStep {
    /// Entry number `entry` of the encyclopedia.
    Entry { name: String, entry: usize },
    /// An orc of a horde, or its fence, with the name after "called".
    Orc { name: String },
}

/// What a name leads to.
struct Found {
    /// The entries, by C's alternate description and then by the name itself.
    entries: Vec<InfoStep>,
    /// What stands after "called" in the name as it was given.
    called: Option<String>,
}

/// `text` without the first of `prefixes` that it starts with.
fn without<'a>(text: &'a str, prefixes: &[&str]) -> &'a str {
    let rest = prefixes.iter().find_map(|p| text.strip_prefix(p));
    rest.unwrap_or(text)
}

/// `text` without the digits it starts with and a space after them.
fn without_number(text: &str) -> &str {
    without(
        text.trim_start_matches(|c: char| c.is_ascii_digit()),
        &[" "],
    )
}

/// `text` up to where `part` stands in it, unless it begins with it.
fn before<'a>(text: &'a str, part: &str) -> &'a str {
    match strstri(text, part) {
        Some(at) if at > 0 => &text[..at],
        _ => text,
    }
}

/// The name of an object or a monster without what tells of this one: its article or number,
/// blessing, state and enchantment. `name` is in lower case.
// C: part of pager.c checkfile
fn simplified(name: &str) -> String {
    let mut s = without(name, &["interior of "]);
    s = match s.starts_with(|c: char| c.is_ascii_digit()) {
        true => without_number(s), // "2 ya"
        false => without(s, &["a ", "an ", "the ", "some "]),
    };
    for prefixes in [
        &["pair of "][..],
        &["tame ", "peaceful "],
        &["invisible "],
        &["saddled "],
        &["blessed ", "uncursed ", "cursed "],
        &["empty "],
        &["partly used ", "partly eaten "],
    ] {
        s = without(s, prefixes);
    }
    if s.starts_with("statue of ") {
        return "statue".into();
    } else if s.starts_with("figurine of ") {
        return "figurine".into();
    }
    // remove enchantment ("+0 aklys")
    let signed = s.strip_prefix(['+', '-']);
    let signed = signed.filter(|n| n.starts_with(|c: char| c.is_ascii_digit()));
    s = signed.map_or(s, without_number);
    match s.strip_prefix("moist towel") {
        Some(rest) => format!("wet towel{rest}"), // they share one entry
        None => s.into(),
    }
}

/// C `pmatch(patrn, strng)`: `*` stands for any run of characters, `?` for one.
// C: strutil.c pmatch
pub(crate) fn pmatch(pattern: &str, text: &str) -> bool {
    let mut rest = pattern.chars();
    match rest.next() {
        None => text.is_empty(),
        Some('*') => {
            let rest = rest.as_str();
            let mut ends = text.char_indices().map(|(at, _)| at).chain([text.len()]);
            rest.is_empty() || ends.any(|at| pmatch(rest, &text[at..]))
        }
        Some(p) => {
            let mut text = text.chars();
            let c = text.next();
            c.is_some_and(|c| p == '?' || p == c) && pmatch(rest.as_str(), text.as_str())
        }
    }
}

/// The entry whose key fits `name`; a key with `~` that fits rules its entry out.
// C: part of pager.c checkfile
fn entry_of(name: &str) -> Option<usize> {
    entries().iter().position(|entry| {
        let fits = |key: &&&str| pmatch(key.trim_start_matches('~'), name);
        let key = entry.keys.iter().find(fits);
        key.is_some_and(|key| !key.starts_with('~'))
    })
}

/// A line of the text without its indentation, its other tabs as blanks.
// C: part of pager.c checkfile; hacklib.c tabexpand
fn text_line(line: &str) -> String {
    let spaces = line.bytes().take(8).take_while(|b| *b == b' ').count();
    let line = line.strip_prefix('\t').unwrap_or(&line[spaces..]);
    let mut out = String::new();
    let mut column = 0;
    for c in line.chars() {
        let width = if c == '\t' { 8 - column % 8 } else { 1 };
        column += width;
        match c {
            '\t' => out.extend(std::iter::repeat_n(' ', width)),
            c => out.push(c),
        }
    }
    out
}

/// Whether `name` tells of an orc of the horde that sacked Orcish Town, or of its fence.
// C: part of pager.c do_supplemental_info
fn tells_of_the_horde(name: &str) -> bool {
    strstri(name, " of ").is_some() || strstri(name, " the Fence").is_some()
}

impl SimulationWorld {
    /// The entries that `inp` leads to: by its alternate description (the name it was given, a
    /// fruit's kind, or the singular), then by itself, unless that is the same one. `None` of a
    /// name of which nothing is left to look up, "12", and of which C says nothing.
    // C: part of pager.c checkfile
    fn look_up(&self, inp: &str) -> Option<Found> {
        let lower = inp.to_ascii_lowercase();
        let mut base = simplified(&lower);
        let skipped = lower.len().saturating_sub(base.len());
        let mut found = Found {
            entries: Vec::new(),
            called: None,
        };
        if base.is_empty() {
            return None;
        }
        let mut alt = None;
        if let Some(at) = strstri(&base, " named ") {
            alt = Some(base[at + 7..].to_string());
            base = before(before(&base, " named "), " called ").to_string();
        } else if let Some(at) = strstri(&base, " called ") {
            alt = Some(base[at + 8..].to_string());
            found.called = strstri(inp, " called ").map(|at| inp[at + 8..].to_string());
            base = before(&base, " called ").to_string();
        } else {
            base = before(&base, ", ").to_string();
        }
        let alt = alt.map(|alt| without(&alt, &["a ", "an ", "the "]).to_string());
        base = before(&base, " (").to_string(); // charges, or "(lit)"
        let alt = match alt {
            Some(alt) => before(&alt, " (").to_string(),
            None if self
                .progress
                .history
                .fruits
                .from_name(&base, true)
                .is_some() =>
            {
                // C writes the kind over the start of the line that the name stands in
                const SLIME_MOLD: &str = "slime mold";
                if let Some(rest) = SLIME_MOLD.get(skipped..) {
                    base = rest.to_string();
                }
                SLIME_MOLD.to_string()
            }
            None => makesingular(&base),
        };
        let by_alt = entry_of(&alt).filter(|_| alt != base);
        let by_base = entry_of(&base).filter(|entry| by_alt != Some(*entry));
        let steps = [(alt, by_alt), (base, by_base)].into_iter();
        let steps = steps.filter_map(|(name, entry)| Some((name, entry?)));
        found.entries = steps
            .map(|(name, entry)| InfoStep::Entry { name, entry })
            .collect();
        Some(found)
    }

    /// Whether the encyclopedia has something of `obj`.
    // C: pager.c ia_checkfile
    pub(crate) fn ia_checkfile(&mut self, obj: ItemId) -> bool {
        let name = self.name_to_look_up(obj);
        { self.look_up(&name) }.is_some_and(|found| !found.entries.is_empty())
    }

    /// C `singular(otmp, xname)`, in English as the encyclopedia is.
    pub(crate) fn name_to_look_up(&mut self, obj: ItemId) -> String {
        let view = match obj == PURSE() {
            true => self.gold_view(1),
            false => {
                self.look_at_tin(obj);
                self.cxname_view(obj)
            }
        };
        objnam::cxname_singular(&view, Locale::En)
    }

    /// `checkfile` of what the player typed or picked from her pack: the texts at once.
    // C: pager.c checkfile, chkfilUsrTyped | chkfilDontAsk
    pub(crate) fn checkfile_typed(&self, name: &str, events: &mut Vec<GameEvent>) {
        let Some(found) = self.look_up(name) else {
            return;
        };
        if found.entries.is_empty() {
            return say(events, Messages::no_information(self.locale));
        }
        self.show_infos(&found.entries, events);
    }

    /// `checkfile` and `do_supplemental_info` of what she looked at: with `verbose` the texts
    /// at once, else a question before each. Whether it asks one; `again` is where the cursor
    /// goes on from.
    // C: part of pager.c do_look
    pub(super) fn tell_more(
        &mut self,
        (name, orc): (&str, bool),
        verbose: bool,
        again: Option<Coord>,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let Some(found) = self.look_up(name) else {
            return false;
        };
        if verbose {
            // C has not asked about the orc, and so says nothing of it
            self.show_infos(&found.entries, events);
            return false;
        }
        let mut steps = found.entries;
        let called = found.called.filter(|name| orc && tells_of_the_horde(name));
        steps.extend(called.map(|name| InfoStep::Orc { name }));
        self.ask_more(steps, again)
    }

    /// Asks about the first of `steps`; false when none is left.
    fn ask_more(&mut self, steps: Vec<InfoStep>, again: Option<Coord>) -> bool {
        let Some(InfoStep::Entry { name, .. } | InfoStep::Orc { name }) = steps.first() else {
            return false;
        };
        let prompt = Messages::more_info(name, self.locale);
        self.ask(prompt, AskForm::YesNo, Then::MoreInfo { steps, again });
        true
    }

    /// The answer to "More info about ...?"; then the next question, or the cursor again.
    // C: part of pager.c checkfile, do_supplemental_info
    pub(crate) fn answer_more_info(
        &mut self,
        mut steps: Vec<InfoStep>,
        again: Option<Coord>,
        yes: bool,
        events: &mut Vec<GameEvent>,
    ) {
        let asked = steps.remove(0);
        if yes {
            self.show_infos(&[asked], events);
        }
        if !self.ask_more(steps, again) {
            if let Some(from) = again {
                self.ask_what_to_look_at(from, false, false, events);
            }
        }
    }

    fn show_infos(&self, steps: &[InfoStep], events: &mut Vec<GameEvent>) {
        for step in steps {
            let lines = match step {
                InfoStep::Entry { entry, .. } => {
                    let text = entries().get(*entry).map(|entry| entry.lines.as_slice());
                    let lines = text.unwrap_or_default().iter();
                    lines.map(|line| text_line(line)).collect()
                }
                InfoStep::Orc { name } => match strstri(name, " of ") {
                    Some(at) => Messages::marauder(name, &name[at + 4..], self.locale),
                    None => Messages::orc_fence(name, self.locale),
                },
            };
            events.push(GameEvent::Page {
                title: String::new(),
                lines,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{entry_of, pmatch, simplified, text_line};

    #[test]
    fn a_name_loses_what_tells_of_this_one() {
        for (name, key) in [
            ("interior of the dust vortex", "dust vortex"),
            ("2 ya", "ya"),
            ("a pair of blessed boots", "boots"),
            // C takes "pair of " off before the enchantment, and not after it
            ("a blessed +1 pair of boots", "pair of boots"),
            ("peaceful invisible saddled pony", "pony"),
            ("the uncursed -12 aklys", "aklys"),
            ("a partly eaten apple", "apple"),
            ("statue of a newt", "statue"),
            ("a moist towel", "wet towel"),
        ] {
            assert_eq!(simplified(name), key, "{name}");
        }
    }

    #[test]
    fn a_pattern_fits_as_in_c() {
        assert!(pmatch("*ngel", "archangel") && pmatch("a?t", "ant"));
        assert!(!pmatch("*ngel", "angels") && !pmatch("a?t", "at"));
        // "~orc ??*" rules out what "*orc" would take
        assert!(entry_of("hill orc").is_some());
        assert_eq!(entry_of("no such thing at all"), None);
    }

    #[test]
    fn a_line_loses_one_tab_and_widens_the_others() {
        assert_eq!(text_line("\tone\t[two]"), "one     [two]");
        assert_eq!(text_line("          x"), "  x");
        assert_eq!(text_line(""), "");
    }
}
