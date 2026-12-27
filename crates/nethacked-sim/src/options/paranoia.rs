//! `paranoid_confirmation`: the list of prompts that want more than a key.

use super::set::{Change, SetOutcome};
use super::Options;
use crate::naming::mungspaces;
use nethacked_data::option_defaults::PARANOIA;

/// The value of the statement, `prayconfirm`'s turned into `+pray` or `-pray`, and whether it is
/// negated. `Err` is C's answer for a statement with nothing to parse.
fn value_of(o: &mut Options, change: Change, out: &mut SetOutcome) -> Result<(String, bool), bool> {
    let name = change.info.name;
    let value = change.value.unwrap_or_default();
    let negated = change.negated;
    if change.alias {
        if !value.is_empty() {
            let not = if negated { "!" } else { "" };
            out.complain(
                "deprecated %sprayconfirm option takes no parameters (found '%s')",
                &[not, value],
            );
            return Err(false);
        }
        let sign = if negated { '-' } else { '+' };
        return Ok((format!("{sign}pray"), false));
    }
    match (negated, value.is_empty()) {
        (true, true) => {
            o.paranoid_confirmation = 0;
            Err(true)
        }
        (true, false) => {
            out.complain("!%s does not accept a value", &[name]);
            Err(false)
        }
        (false, true) => {
            out.complain("%s requires a value; use 'none' to cancel all", &[name]);
            Err(false)
        }
        (false, false) => Ok((value.to_string(), false)),
    }
}

/// C `match_optname(word, name, least, FALSE)`.
fn matches(word: &str, name: &str, least: usize) -> bool {
    word.len() >= least
        && name
            .get(..word.len())
            .is_some_and(|p| p.eq_ignore_ascii_case(word))
}

/// The word without its negation, and whether it had one: `!foo`, or `nofoo` but for "none".
fn negation(word: &str) -> (&str, bool) {
    if let Some(rest) = word.strip_prefix('!') {
        return (rest.strip_prefix(' ').unwrap_or(rest), true);
    }
    let lower = word.to_ascii_lowercase();
    // typed: options.c:2971
    match lower.starts_with("no") && !matches!(lower.as_bytes().get(2), None | Some(b'n')) {
        true => (&word[2..], true),
        false => (word, false),
    }
}

// C: options.c optfn_paranoid_confirmation
pub(super) fn set(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    let (value, mut negated) = match value_of(o, change, out) {
        Ok(found) => found,
        Err(accepted) => return accepted,
    };
    let value = mungspaces(&value);
    let mut op = value.as_str();
    let adds = op.starts_with(['+', '-']);
    if adds {
        negated = op.starts_with('-');
        op = op[1..].strip_prefix(' ').unwrap_or(&op[1..]);
    } else {
        o.paranoid_confirmation = 0;
    }
    let mut rest = Some(op);
    while let Some(left) = rest {
        let (word, not) = negation(left);
        let (word, after) = match word.split_once(' ') {
            Some((word, after)) => (word, Some(after)),
            None => (word, None),
        };
        rest = after;
        let found = PARANOIA.iter().find(|p| {
            matches(word, p.name, p.min_len)
                || !p.synonym.is_empty() && matches(word, p.synonym, p.syn_len)
        });
        let Some(found) = found else {
            // what was set before this word stays set
            let name = change.info.name;
            out.complain("Unknown %s parameter '%s'", &[name, word]);
            return false;
        };
        if found.mask == 0 {
            if !adds {
                o.paranoid_confirmation = 0;
            }
        } else if negated || not {
            o.paranoid_confirmation &= !found.mask;
        } else {
            o.paranoid_confirmation |= found.mask;
        }
    }
    true
}
