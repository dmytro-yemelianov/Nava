//! C `enlightenment` of the end of a game: background, basics and
//! characteristics.

use nethacked_data::get_pantheon_for_role;
use nethacked_data::roles::race_stats;
use nethacked_i18n::{t_align, Messages};
use nethacked_sim::progress::newuexp;
use nethacked_sim::{attr_text, Attr, EndHow, GameEnd, SimulationWorld};
use nethacked_types::{Alignment, Locale};

use crate::rip::{dnum, hero_name};
use crate::save::Greeting;

/// C `insight.c attrval`: the status line's text, but 18/** is "18/100".
fn attrval(a: Attr, value: i32) -> String {
    attr_text(a, value).replace("18/**", "18/100")
}

// C: insight.c one_characteristic (final, which shows the innate values
// unless polymorphed; the sim has no polymorph)
fn characteristic(w: &SimulationWorld, a: Attr) -> String {
    let i = a.index();
    let (current, base) = (w.acurr(a), w.progress.attr_base[i]);
    let (peak, limit) = (w.progress.attr_max[i], race_stats(w.hero_race).attr_max[i]);
    let text = |v| attrval(a, v);
    Messages::enl_attr_value(
        &text(current),
        (current != base).then(|| text(base)).as_deref(),
        (base != peak).then(|| text(peak)).as_deref(),
        (&text(limit), current > limit),
        w.locale,
    )
}

fn hero_align(w: &SimulationWorld) -> Alignment {
    let hero = w.arena.actors.get(w.player_id);
    hero.map_or(Alignment::Neutral, |p| p.alignment)
}

fn align_word(a: Alignment, loc: Locale) -> String {
    t_align(a, loc).to_lowercase()
}

// C: insight.c background_enlightenment (final; no rank title
// or the hour kept from the moment of the end)
fn background(w: &SimulationWorld, end: &GameEnd) -> Vec<String> {
    let loc = w.locale;
    let g = Greeting::of(w);
    let level = w.arena.actors.get(w.player_id).map_or(1, |p| p.level);
    let mut out = vec![Messages::enl_hero(level, &g.race, &g.role, loc)];
    if let Some(role) = w.pantheon_role() {
        let p = get_pantheon_for_role(role);
        let gods = [
            (Alignment::Lawful, p.lawful.name),
            (Alignment::Neutral, p.neutral.name),
            (Alignment::Chaotic, p.chaotic.name),
        ];
        let own = hero_align(w);
        let god = gods
            .iter()
            .find(|(a, _)| *a == own)
            .map_or("", |(_, n)| n.as_str());
        out.push(Messages::enl_mission(&align_word(own, loc), god, loc));
        let others: Vec<(String, String)> = gods
            .iter()
            .filter(|(a, _)| *a != own)
            .map(|(a, n)| (n.clone(), align_word(*a, loc)))
            .collect();
        if let [a, b] = others.as_slice() {
            out.push(Messages::enl_opposed((&a.0, &a.1), (&b.0, &b.1), loc));
        }
    }
    out.push(Messages::enl_handed(!w.is_handed(), w.lefty(), loc));
    let dungeon = Messages::dungeon_name(dnum(w.current_branch), loc);
    out.push(Messages::enl_location(dungeon, w.shown_level(), loc));
    out.push(Messages::enl_turns(end.turn, loc));
    if w.midnight() || w.night() {
        out.push(Messages::enl_night(w.midnight(), loc));
    }
    if w.clock.full_moon() || w.clock.new_moon() {
        out.push(Messages::enl_moon(w.clock.full_moon(), loc));
    }
    if w.clock.friday13 {
        out.push(Messages::enl_friday13(end.how >= EndHow::Panicked, loc));
    }
    let exp = w.progress.exp;
    let missing = (level < 30).then(|| newuexp(level) as i64 - exp as i64);
    out.push(Messages::enl_experience(exp, level, missing, loc));
    out
}

// C: insight.c enlightenment (final mode: background, basics and
// characteristics; the status and attribute sections are not modelled, M8)
pub(crate) fn attributes_page(w: &SimulationWorld, end: &GameEnd) -> Vec<String> {
    let loc = w.locale;
    let g = Greeting::of(w);
    let hero = w.arena.actors.get(w.player_id);
    let (hp, max_hp, ac) = hero.map_or((0, 0, 10), |p| (p.hp, p.max_hp, p.ac));
    let mut out = vec![
        Messages::attributes_title(&hero_name(w), &g.role, loc),
        String::new(),
    ];
    out.push(Messages::enl_section("background", loc).into());
    out.extend(background(w, end));
    out.extend([String::new(), Messages::enl_section("basics", loc).into()]);
    out.push(Messages::enl_points(hp, max_hp, false, loc));
    out.push(Messages::enl_points(
        w.player_pw,
        w.player_max_pw,
        true,
        loc,
    ));
    out.extend(Messages::enl_ac_gold(
        ac,
        w.player_gold,
        w.hidden_gold(true),
        loc,
    ));
    out.extend([String::new(), Messages::enl_section("final", loc).into()]);
    let order = [
        Attr::Str,
        Attr::Dex,
        Attr::Con,
        Attr::Int,
        Attr::Wis,
        Attr::Cha,
    ];
    for (i, a) in order.into_iter().enumerate() {
        out.push(Messages::enl_attribute(i, &characteristic(w, a), loc));
    }
    out
}
