//! The hero of a trace's header.

use super::{draws, Trace};
use nethacked_sim::progress::{A_CHA, A_CON, A_DEX, A_INT, A_STR, A_WIS};
use nethacked_sim::world::SimulationWorld;

/// `St` as `^X` prints it, in the sim's encoding: `18/03` is 21, `18/**`
/// 118, `19`..`25` are 119..125.
pub(super) fn strength(s: &str) -> i32 {
    match s.split_once('/') {
        Some((_, "**")) => 118,
        Some((b, x)) => num::<i32>(b) + num::<i32>(x),
        None => match num::<i32>(s) {
            n if n > 18 => n + 100,
            n => n,
        },
    }
}

fn num<T: std::str::FromStr>(s: &str) -> T {
    s.parse()
        .unwrap_or_else(|_| panic!("not a number in a trace header: {s:?}"))
}

/// Sets the hero's HP, Pw, level, experience, attributes, nutrition, moves
/// and Luck from the trace header, C's debug flags (`mongen`, `hunger`) and
/// the seer turn, which C drew before the recording: the moves of the
/// trace's first `allmain.c:431` draw.
///
/// # Panics
///
/// Panics if a key is missing or not a number, or there is no player actor.
pub fn hero_from_header(world: &mut SimulationWorld, t: &Trace) {
    let h = |k: &str| {
        t.header
            .get(k)
            .map(String::as_str)
            .unwrap_or_else(|| panic!("no {k}"))
    };
    // the caller's generated level stands in for C's, whose flags the header does not tell
    // (a vault of its own would draw in dosounds)
    world.level.flags = Default::default();
    let (hp, hpmax): (u32, u32) = (num(h("hp")), num(h("hpmax")));
    let level: u32 = num(h("xl"));
    let player = world.arena.actors.get_mut(world.player_id).expect("player");
    (player.hp, player.max_hp, player.level) = (hp, hpmax, level);
    (world.hero.base_hp, world.hero.base_max_hp) = (hp as i32, hpmax as i32);
    (world.player_pw, world.player_max_pw) = (num(h("pw")), num(h("pwmax")));
    let p = &mut world.progress;
    (p.exp, p.level_max) = (num(h("exp")), level);
    let keys = [
        (A_INT, "In"),
        (A_WIS, "Wi"),
        (A_DEX, "Dx"),
        (A_CON, "Co"),
        (A_CHA, "Ch"),
    ];
    p.attr_base[A_STR] = strength(h("St"));
    for (i, k) in keys {
        p.attr_base[i] = num(h(k));
    }
    p.attr_max = p.attr_base;
    world.player_nutrition = num(h("nutrition"));
    world.scheduler.turn = num(h("moves"));
    world.player_luck = num(h("luck"));
    let flags = t.header.get("debug_flags").map_or("", String::as_str);
    world.moveloop.debug_mongen = flags.contains("mongen=off");
    world.moveloop.debug_hunger = flags.contains("hunger=off");
    world.moveloop.seer_turn = seer_turn(t, world.scheduler.turn);
}

/// The moves at the trace's first `seer_turn` draw (each turn draws once
/// at `maybe_generate_rnd_mon`); `u64::MAX` if it has none.
fn seer_turn(t: &Trace, mut moves: u64) -> u64 {
    for d in draws(t) {
        if d.site.starts_with("maybe_generate_rnd_mon ") {
            moves += 1;
        } else if d.site == "moveloop_core allmain.c:431" {
            return moves;
        }
    }
    u64::MAX
}
