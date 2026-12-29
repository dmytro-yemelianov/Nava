//! The options with a value, each as its `optfn_` of options.c sets it.
//!
//! The values of a game in progress are taken too where C takes them only from a menu
//! (`string_for_env_opt`): the menu's pick is this setter's text.

use super::set::{bad_negation, Change, SetOutcome, Store};
use super::{Options, AUTOUNLOCK_APPLY_KEY};
use crate::fruit::sanitize_name;
use crate::naming::{mungspaces, PL_PSIZ};
use nethacked_data::option_defaults as d;

/// C `atoi`.
pub(super) fn atoi(text: &str) -> i64 {
    let text = text.trim_start();
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text.strip_prefix('+').unwrap_or(text)),
    };
    let digits = digits.chars().map_while(|c| c.to_digit(10));
    sign * digits.fold(0i64, |n, d| n.saturating_mul(10).saturating_add(d.into()))
}

/// The value, or C's line that it is missing.
// C: options.c string_for_opt
fn required<'a>(change: Change<'a>, out: &mut SetOutcome) -> Option<&'a str> {
    if change.value.is_none() {
        out.complain("Missing parameter for '%s'", &[change.opts]);
    }
    change.value
}

fn unknown(name: &str, value: &str, out: &mut SetOutcome) -> bool {
    out.complain("Unknown %s parameter '%s'", &[name, value]);
    false
}

/// The option's own function; false where C refuses.
pub(super) fn set(store: &mut Store, change: Change, out: &mut SetOutcome) -> bool {
    if !store.initial && change.info.start_only {
        return false;
    }
    let o = &mut *store.options;
    // typed: an option's name, options.c:489 parseoptions
    match change.info.name {
        "autounlock" => autounlock(o, change, out),
        "boulder" => boulder(o, change, out),
        "catname" => pet_name(&mut o.catname, change),
        "dogname" => pet_name(&mut o.dogname, change),
        "horsename" => pet_name(&mut o.horsename, change),
        "fruit" => fruit(store, change, out),
        "packorder" => change.value.is_some_and(|v| packorder(o, v, out)),
        "paranoid_confirmation" => super::paranoia::set(o, change, out),
        "pickup_burden" => pickup_burden(o, change, out),
        "pickup_types" => pickup_types(store, change, out),
        "pile_limit" => pile_limit(o, change, out),
        "sortdiscoveries" => sortdiscoveries(o, change, out),
        "sortloot" => sortloot(o, change, out),
        "sortvanquished" => sortvanquished(o, change, out),
        "whatis_coord" => whatis_coord(o, change, out),
        "whatis_filter" => whatis_filter(o, change, out),
        "disclose" => super::end::disclose(o, change, out),
        "scores" => super::end::scores(o, change, out),
        "playmode" => super::end::playmode(o, change, out),
        _ => super::screen::set(store, change, out),
    }
}

// C: options.c optfn_autounlock
fn autounlock(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    let mut negated = change.negated;
    let Some(value) = change.value else {
        o.autounlock = if negated { 0 } else { AUTOUNLOCK_APPLY_KEY };
        return true;
    };
    let sep = if value.contains('+') { '+' } else { ' ' };
    let value = value.trim_matches([' ', '\t']);
    let mut bits = 0;
    for word in value.split(sep).map(|w| w.trim_matches([' ', '\t'])) {
        if sep == ' ' && word.is_empty() {
            continue;
        }
        if starts_with("none", word) {
            negated = true;
            continue;
        }
        let squeezed = |s: &str| s.replace([' ', '-', '_'], "").to_ascii_lowercase();
        let found = d::UNLOCK_TYPES
            .iter()
            .position(|t| starts_with(t, word) || squeezed(t) == squeezed(word));
        // C's `switch` takes the lower-case letter only
        match found.filter(|_| word.starts_with(['u', 'a', 'k', 'f'])) {
            Some(i) => bits |= 1 << i,
            None => {
                let name = change.info.name;
                out.complain("Invalid value for \"%s\": \"%s\"", &[name, word]);
                return false;
            }
        }
    }
    if negated && bits != 0 {
        let name = change.info.name;
        out.complain(
            "Invalid value combination for \"%s\": 'none' with some",
            &[name],
        );
        return false;
    }
    o.autounlock = bits;
    true
}

/// C `str_start_is(word, start, TRUE)`.
fn starts_with(word: &str, start: &str) -> bool {
    word.get(..start.len())
        .is_some_and(|p| p.eq_ignore_ascii_case(start))
}

// C: options.c optfn_boulder
fn boulder(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    let Some(c) = required(change, out).and_then(|v| super::escapes::escapes(v).chars().next())
    else {
        return false;
    };
    let monster = nethacked_data::symbols::MONSTER_CLASS_SYMS
        .iter()
        .any(|m| m.symbol == c);
    let warning = ('1'..char::from(b'0' + d::WARNCOUNT)).contains(&c);
    if c < ' ' {
        out.complain("boulder symbol cannot be a control character", &[]);
    } else if monster || warning {
        let template = match monster {
            true => "Badoption - boulder symbol '%s' would conflict with a monster symbol",
            false => "Badoption - boulder symbol '%s' would conflict with a warning symbol",
        };
        out.complain(template, &[&c.to_string()]);
    } else {
        o.boulder = Some(c);
    }
    true
}

// C: options.c petname_optfn, nmcpy
fn pet_name(name: &mut String, change: Change) -> bool {
    let Some(value) = change.value else {
        return false;
    };
    let value = match value {
        "none" | "(none)" => "",
        other => other.split(',').next().unwrap_or_default(),
    };
    let cut: String = value.chars().take(PL_PSIZ - 1).collect();
    *name = sanitize_name(&cut);
    true
}

// C: options.c optfn_fruit
fn fruit(store: &mut Store, change: Change, out: &mut SetOutcome) -> bool {
    let value = match store.initial {
        true => required(change, out),
        false => change.value,
    };
    let Some(value) = value else {
        return false;
    };
    *store.fruit = Some(mungspaces(value));
    true
}

// C: options.c change_inv_order
fn packorder(o: &mut Options, value: &str, out: &mut SetOutcome) -> bool {
    let is_class = |c| {
        nethacked_data::symbols::OBJECT_CLASS_SYMS
            .iter()
            .any(|s| s.symbol == c)
    };
    let mut order = String::new();
    let mut ok = true;
    if !value.contains('$') {
        order.push('$');
    }
    for (at, c) in value.char_indices() {
        let complaint = if !is_class(c) {
            "Not an object class '%s'"
        } else if !o.packorder.contains(c) {
            "Object class '%s' not allowed"
        } else if value[at + c.len_utf8()..].contains(c) {
            "Duplicate object class '%s'"
        } else {
            order.push(c);
            continue;
        };
        out.complain(complaint, &[&c.to_string()]);
        ok = false;
    }
    let rest: String = o
        .packorder
        .chars()
        .filter(|c| !order.contains(*c))
        .collect();
    o.packorder = order + &rest;
    ok
}

// C: options.c optfn_pickup_burden
fn pickup_burden(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    let Some(value) = required(change, out) else {
        return false;
    };
    o.pickup_burden = match value.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('u') => 0,
        Some('b') => 1,
        Some('s') => 2,
        Some('n') => 3,
        Some('o' | 't') => 4,
        Some('l') => 5,
        _ => return unknown(change.info.name, value, out),
    };
    true
}

// The menu of classes that C opens for no value in a game is the menu of `O` (question/options.rs).
// C: options.c optfn_pickup_types
fn pickup_types(store: &mut Store, change: Change, out: &mut SetOutcome) -> bool {
    store.options.pickup_types.clear(); // all
    let Some(value) = change.value else {
        if store.initial {
            store.options.autopickup = !change.negated;
            return true;
        }
        if change.negated {
            bad_negation(change.info.name, out);
        }
        return !change.negated;
    };
    if change.negated {
        bad_negation(change.info.name, out);
        return false;
    }
    let value = value.trim_start_matches(' ');
    if value.starts_with(['a', 'A']) {
        return true;
    }
    let mut ok = true;
    for c in value.chars() {
        let class = nethacked_data::symbols::OBJECT_CLASS_SYMS
            .iter()
            .any(|s| s.symbol == c);
        match class && !store.options.pickup_types.contains(c) {
            true => store.options.pickup_types.push(c),
            false => ok = false,
        }
    }
    // C's `op` is at its end by then
    ok || unknown(change.info.name, "", out)
}

// C: options.c optfn_pile_limit
fn pile_limit(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    if !change.negated && change.value.is_none() {
        out.complain("Missing parameter for '%s'", &[change.opts]);
    }
    let limit = match (change.negated, change.value) {
        (true, None) => 0,
        (false, Some(v)) => atoi(v),
        (true, Some(_)) => {
            bad_negation(change.info.name, out);
            return false;
        }
        (false, None) => d::PILE_LIMIT_DFLT.into(),
    };
    o.pile_limit = u32::try_from(limit).unwrap_or(d::PILE_LIMIT_DFLT);
    true
}

// C: options.c optfn_sortdiscoveries
fn sortdiscoveries(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    let value = required(change, out);
    if change.negated {
        o.discosort = 'o';
        return true;
    }
    let Some(value) = value else {
        return false;
    };
    o.discosort = match value.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('0' | 'o') => 'o',
        Some('1' | 's') => 's',
        Some('2' | 'c') => 'c',
        Some('3' | 'a') => 'a',
        _ => return unknown(change.info.name, value, out),
    };
    true
}

// C: options.c optfn_sortloot
fn sortloot(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    let Some(value) = required(change, out) else {
        return false;
    };
    match value.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some(c @ ('n' | 'l' | 'f')) => o.sortloot = c,
        _ => return unknown(change.info.name, value, out),
    }
    true
}

// C: options.c optfn_sortvanquished
fn sortvanquished(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    let value = required(change, out);
    if change.negated {
        o.vanq_sortmode = 0;
        return true;
    }
    let Some(value) = value else {
        return false;
    };
    let first = value.chars().next().unwrap_or_default();
    let by_letter = "tdaACcnz".find(first).map(|i| i as u8);
    let mode = by_letter.or_else(|| first.to_digit(8).map(|n| n as u8));
    let Some(mode) = mode else {
        return unknown(change.info.name, value, out);
    };
    o.vanq_sortmode = mode;
    true
}

// C: options.c optfn_whatis_coord
fn whatis_coord(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    if change.negated {
        o.getpos.coord = 'n';
        return true;
    }
    let Some(value) = required(change, out) else {
        return false;
    };
    match value.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some(c @ ('n' | 'c' | 'f' | 'm' | 's')) => o.getpos.coord = c,
        _ => return unknown(change.info.name, value, out),
    }
    true
}

// C: options.c optfn_whatis_filter
fn whatis_filter(o: &mut Options, change: Change, out: &mut SetOutcome) -> bool {
    if change.negated {
        o.getpos.filter = 'n';
        return true;
    }
    let Some(value) = required(change, out) else {
        return false;
    };
    match value.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some(c @ ('n' | 'v' | 'a')) => o.getpos.filter = c,
        _ => return unknown(change.info.name, value, out),
    }
    true
}
