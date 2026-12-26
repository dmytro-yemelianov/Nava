//! C `list_vanquished` of the end of a game.

use nethacked_i18n::{an, makeplural, t_monster, Messages};
use nethacked_sim::SimulationWorld;
use nethacked_types::Locale;

/// C `vanqsort_cmp` for `VANQ_MLVL_MNDX` (the default): monster level high
/// to low, then `mons[]` order. `list` is in `mons[]` order.
fn by_level(w: &SimulationWorld, list: &mut [(String, u32)]) {
    let level = |n: &str| w.ruleset.monster(n).map_or(0, |d| d.level);
    list.sort_by_key(|(name, _)| std::cmp::Reverse(level(name)));
}

/// One line of C `list_vanquished`, with C's leading spaces.
fn vanquished_line(w: &SimulationWorld, name: &str, n: u32) -> String {
    let loc = w.locale;
    let def = w.ruleset.monster(name);
    let shown = t_monster(name, loc);
    let en = loc == Locale::En;
    let buf = if def.is_some_and(|d| d.is_unique) {
        let the = if en && !def.is_some_and(nethacked_data::mondata::type_is_pname) {
            "the "
        } else {
            ""
        };
        let times = if n > 1 {
            format!(" ({})", Messages::n_times(i64::from(n), loc))
        } else {
            String::new()
        };
        format!("{the}{shown}{times}")
    } else if n == 1 {
        if en {
            an(&shown)
        } else {
            shown
        }
    } else {
        let plural = if en { makeplural(&shown) } else { shown };
        format!("{n:3} {plural}")
    };
    let lower = buf.to_lowercase();
    let digit = buf.chars().nth(2).is_some_and(|c| c.is_ascii_digit());
    let pfx = if lower.starts_with("the ") {
        0
    } else if lower.starts_with("an ") {
        1
    } else if lower.starts_with("a ") {
        2
    } else if !digit {
        4
    } else {
        0
    };
    format!("{}{buf}", " ".repeat(pfx))
}

// C: insight.c list_vanquished (traditional order, no class headers)
pub(crate) fn vanquished_page(w: &SimulationWorld) -> Vec<String> {
    let mut list = w.vanquished();
    by_level(w, &mut list);
    let loc = w.locale;
    let mut out = vec![Messages::vanquished_title(loc).to_string(), String::new()];
    out.extend(list.iter().map(|(name, n)| vanquished_line(w, name, *n)));
    if list.len() > 1 {
        let total: u32 = list.iter().map(|(_, n)| n).sum();
        out.extend([
            String::new(),
            Messages::vanquished_total(i64::from(total), loc),
        ]);
    }
    out
}
