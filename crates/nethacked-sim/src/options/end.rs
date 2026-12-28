//! The options of a game's end and start: what is disclosed, how much of the score list is
//! shown, and the mode of play.

use super::compound::atoi;
use super::set::{bad_negation, Change, SetOutcome};
use super::{Options, PlayMode};
use nethacked_data::option_defaults as d;
use serde::{Deserialize, Serialize};

/// The options of `disclose`, `scores` and the show of the end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndOptions {
    /// `flags.end_disclose`: one `DISCLOSE_*` letter for each of [`DISCLOSURE_OPTIONS`].
    pub disclose: String,
    /// `flags.end_top`: the top scores shown.
    pub top: u32,
    /// `flags.end_around`: the scores shown about one's rank.
    pub around: u32,
    /// `flags.end_own`: all of one's own scores are shown.
    pub own: bool,
    /// `flags.tombstone`: draw the tombstone at death.
    pub tombstone: bool,
    /// `iflags.toptenwin`: the score list is in a window.
    pub toptenwin: bool,
}

impl Default for EndOptions {
    fn default() -> Self {
        Self {
            disclose: "n".repeat(DISCLOSURE_OPTIONS.len()),
            top: 3,
            around: 2,
            own: false,
            tombstone: d::TOMBSTONE,
            toptenwin: d::TOPTENWIN,
        }
    }
}

/// C `disclosure_options` (decl.c): inventory, attributes, vanquished, genocided, conduct,
/// overview; `end_disclose` is in this order.
pub const DISCLOSURE_OPTIONS: &str = "iavgco";

// C: flag.h DISCLOSE_*
const ASK_YES: char = 'y';
const ASK_NO: char = 'n';
const ASK_SPECIAL: char = '?';
const YES: char = '+';
const NO: char = '-';
const SPECIAL: char = '#';

fn all(o: &mut Options, how: char) {
    o.end.disclose = std::iter::repeat_n(how, DISCLOSURE_OPTIONS.len()).collect();
}

// C: options.c optfn_disclose
pub(super) fn disclose(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    let mut negated = change.negated;
    if change.value.is_some() && negated {
        bad_negation(change.info.name, out);
        return false;
    }
    let value = change.value.unwrap_or_default();
    let none = value.eq_ignore_ascii_case("none");
    if value.is_empty() || none || value.eq_ignore_ascii_case("all") {
        negated |= none;
        all(o, if negated { NO } else { ASK_YES });
        return true;
    }
    let mut prefix = None;
    for typed in value.chars() {
        let c = match typed.to_ascii_lowercase() {
            'k' => 'v', // killed -> vanquished
            'd' => 'o', // dungeon -> overview
            c => c,
        };
        if let Some(at) = DISCLOSURE_OPTIONS.find(c) {
            let mut how = prefix.take().unwrap_or(YES);
            if c != 'v' && c != 'g' {
                how = match how {
                    ASK_SPECIAL => ASK_YES,
                    SPECIAL => YES,
                    how => how,
                };
            }
            let kept = o.end.disclose.chars().enumerate();
            o.end.disclose = kept.map(|(i, k)| if i == at { how } else { k }).collect();
        } else if [ASK_YES, ASK_NO, ASK_SPECIAL, YES, NO, SPECIAL].contains(&c) {
            prefix = Some(c);
        } else if c != ' ' {
            let (name, typed) = (change.info.name, typed.to_string());
            out.complain("Unknown %s parameter '%s'", &[name, &typed]);
            return false;
        }
    }
    true
}

/// C `get_val` of `disclose`: each letter behind its setting.
// C: options.c optfn_disclose
pub(super) fn disclose_value(o: &Options) -> String {
    let settings = o.end.disclose.chars().zip(DISCLOSURE_OPTIONS.chars());
    let words: Vec<String> = settings.map(|(how, c)| format!("{how}{c}")).collect();
    words.join(" ")
}

// C: options.c optfn_scores
pub(super) fn scores(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    let name = change.info.name;
    let Some(value) = change.value else {
        out.complain("Missing parameter for '%s'", &[change.opts]);
        return false;
    };
    (o.end.top, o.end.around, o.end.own) = (0, 0, false);
    let mut op = if change.negated { "" } else { value };
    while !op.is_empty() {
        let mut negated = op.starts_with('!');
        if negated {
            op = &op[1..];
        } else if op.get(..2).is_some_and(|p| p.eq_ignore_ascii_case("no")) {
            negated = true;
            op = &op[2..];
            op = op.strip_prefix('-').unwrap_or(op);
        }
        let mut number = 1;
        if op.starts_with(|c: char| c.is_ascii_digit()) {
            number = u32::try_from(atoi(op)).unwrap_or(u32::MAX);
            op = op.trim_start_matches(|c: char| c.is_ascii_digit());
        }
        op = op.trim_start_matches(' ');
        let shown = if negated { 0 } else { number };
        match op.chars().next().map(|c| c.to_ascii_lowercase()) {
            Some('t') => o.end.top = shown,
            Some('a') => o.end.around = shown,
            Some('o') => o.end.own = !negated && number != 0,
            Some('n') => (o.end.top, o.end.around, o.end.own) = (0, 0, false),
            Some('-') if op[1..].starts_with(|c: char| c.is_ascii_digit()) => {
                let line = "Values for %s:top and %s:around must not be negative";
                out.complain(line, &[name, name]);
                return false;
            }
            _ => {
                out.complain("Unknown %s parameter '%s'", &[name, op]);
                return false;
            }
        }
        op = op.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        op = op.trim_start_matches(' ');
        op = op.strip_prefix('/').unwrap_or(op);
    }
    true
}

// C: options.c optfn_scores
pub(super) fn scores_value(o: &Options) -> String {
    let mut words = Vec::new();
    if o.end.top > 0 {
        words.push(format!("{} top", o.end.top));
    }
    if o.end.around > 0 {
        words.push(format!("{} around", o.end.around));
    }
    if o.end.own {
        words.push("own".to_string());
    }
    match words.is_empty() {
        true => "none".to_string(),
        false => words.join("/"),
    }
}

// C: options.c optfn_playmode
pub(super) fn playmode(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    let Some(value) = change.value.filter(|_| !change.negated) else {
        return false;
    };
    let starts = |word: &str| {
        value
            .get(..word.len())
            .is_some_and(|p| p.eq_ignore_ascii_case(word))
    };
    o.playmode = if starts("normal") || value.eq_ignore_ascii_case("play") {
        PlayMode::Normal
    } else if starts("explor") || starts("discov") {
        PlayMode::Explore
    } else if starts("debug") || starts("wizard") {
        PlayMode::Debug
    } else {
        out.complain("Invalid value for \"%s\":%s", &[change.info.name, value]);
        return false;
    };
    true
}

// C: options.c optfn_playmode
pub(super) fn playmode_value(mode: PlayMode) -> &'static str {
    match mode {
        PlayMode::Debug => "debug",
        PlayMode::Explore => "explore",
        PlayMode::Normal => "normal",
    }
}

#[cfg(test)]
mod tests {
    use crate::options::{NewGameOptions, PlayMode};

    fn after(statement: &str) -> NewGameOptions {
        let mut o = NewGameOptions::default();
        assert!(o.set_statement_in(statement, Default::default()).accepted);
        o
    }

    // C: options.c optfn_disclose
    #[test]
    fn the_prefixes_of_disclose_are_c_s() {
        let value = |s: &str| after(s).value("disclose").unwrap();
        assert_eq!(value("tombstone"), "ni na nv ng nc no");
        assert_eq!(value("disclose"), "yi ya yv yg yc yo");
        assert_eq!(value("!disclose"), "-i -a -v -g -c -o");
        assert_eq!(value("disclose:yi ?k #a d -g"), "yi +a ?v -g nc +o");
    }

    // C: options.c optfn_scores, optfn_playmode
    #[test]
    fn scores_and_playmode_read_c_s_words() {
        let value = |s: &str| after(s).value("scores").unwrap();
        assert_eq!(value("scores:5t 1around/own"), "5 top/1 around/own");
        assert_eq!(value("scores:own"), "own");
        assert_eq!(value("scores:none"), "none");
        assert_eq!(
            after("playmode:discovery").options.playmode,
            PlayMode::Explore
        );
        let mut o = NewGameOptions::default();
        let said = o.set("scores:-2top").messages;
        assert_eq!(
            said,
            ["Values for scores:top and scores:around must not be negative."]
        );
        assert!(!o.set("playmode:easy").accepted);
        // GR39-5: C compares the first six letters
        for word in ["discover", "explor", "DISCOV", "discoverX"] {
            let mode = after(&format!("playmode:{word}")).options.playmode;
            assert_eq!(mode, PlayMode::Explore, "{word}");
        }
        assert!(!o.set("playmode:explo").accepted);
    }
}
