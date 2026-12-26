//! C `show_conduct` of the end of a game.

use nethacked_i18n::Messages;
use nethacked_sim::SimulationWorld;

// C: part of `show_conduct` (insight.c; final; only the conducts the sim tracks)
pub(crate) fn conduct_page(w: &SimulationWorld) -> Vec<String> {
    let loc = w.locale;
    let c = &w.conducts;
    let line = |k: &str| Messages::conduct_line(k, loc).to_string();
    let mut out = vec![line("title"), line("reroll")];
    let kept = [
        (c.vegan(), "food"),
        (c.atheist(), "atheist"),
        (c.pacifist(), "pacifist"),
        (c.illiterate(), "illiterate"),
    ];
    out.extend(kept.iter().filter(|(k, _)| *k).map(|(_, key)| line(key)));
    let genocides = w.num_genocides();
    if genocides == 0 {
        out.push(line("genocideless"));
    } else {
        out.push(Messages::genocided_types(genocides as i64, loc));
    }
    let more = [
        (c.polypileless(), "polypileless"),
        (c.wishless(), "wishless"),
    ];
    out.extend(more.iter().filter(|(k, _)| *k).map(|(_, key)| line(key)));
    out
}
