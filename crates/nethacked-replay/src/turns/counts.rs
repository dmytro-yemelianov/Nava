//! A count typed to getobj: the keys that belong to it and the gold it splits off.

use nethacked_core::{ActionAst, GoldUse};

use super::keys::is_prefix;

/// Whether the next `key` still belongs to the command of `group`: after a prefix, or while
/// getobj reads a count.
pub(super) fn goes_on(group: &[String]) -> bool {
    let last = group.last().and_then(|g| g.strip_prefix("key "));
    last.is_some_and(is_prefix) || typing_count(group)
}

/// getobj is reading a count: the digit that answered its question, and the digits typed
/// after it; the next key ends it and names the object.
// C: invent.c getobj (get_count)
fn typing_count(group: &[String]) -> bool {
    let digit = |s: &str| s.len() == 1 && s.as_bytes()[0].is_ascii_digit();
    let typed = group.iter().rev();
    let typed = typed.take_while(|g| g.strip_prefix("key ").is_some_and(digit));
    let asked = group.len() - typed.count();
    let before = asked
        .checked_sub(1)
        .and_then(|i| group[i].strip_prefix("yn "));
    group.first().is_some_and(|g| g == "key d") && before.is_some_and(digit)
}

/// `d`, a count and `$`: the part of her gold that the count splits off.
// C: do.c doddrop; invent.c getobj (split_otmp)
pub(super) fn counted_gold(keys: &[&str], answers: &[&str]) -> Option<ActionAst> {
    let ["d", typed @ .., "$"] = keys else {
        return None;
    };
    let first = answers.first()?.strip_prefix("yn ")?;
    let count = format!("{first}{}", typed.concat()).parse().ok()?;
    Some(ActionAst::Gold(GoldUse::Drop { count: Some(count) }))
}
