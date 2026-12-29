//! M8a E1 and E2: the page of enlightenment, against C where a trace shows it
//! (`oracle_magic`), and here in what no trace compares: Ukrainian, the page
//! of the end, and what the replay cannot set.

use nethacked_core::ActionAst;
use nethacked_replay::{self as oracle, Loader};
use nethacked_sim::insight::Final;
use nethacked_sim::sight::UTrapType;
use nethacked_sim::world::SimulationWorld;
use nethacked_sim::GameEvent;
use nethacked_types::{Locale, TrapRecord, TrapType};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack_hero.rs"]
mod pack_hero;
use pack_hero::hero;

fn page(w: &mut SimulationWorld, fin: Final) -> Vec<String> {
    match w.enlightenment(true, true, fin, &mut Vec::new()) {
        GameEvent::Page { title, mut lines } => {
            lines.insert(0, title);
            lines
        }
        other => panic!("not a page: {other:?}"),
    }
}

/// The world that a trace leaves.
fn left_by(name: &str) -> SimulationWorld {
    let t = oracle::load(name);
    let mut l = Loader::new(&t);
    for e in &t.events {
        l.apply_event(e);
    }
    l.end_group();
    l.world
}

fn scenes() -> Vec<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/oracle/traces");
    let files = std::fs::read_dir(dir).expect("the traces");
    let names = files.filter_map(|f| f.ok()?.file_name().into_string().ok());
    let mut names: Vec<String> = names
        .filter_map(|n| Some(n.strip_suffix(".trace")?.to_string()))
        .filter(|n| n.starts_with("e1-") || n.starts_with("e2-"))
        .collect();
    names.sort();
    names
}

/// Every line has its Ukrainian row (the writer asserts it), in every state
/// that the traces of the two cards reach.
#[test]
fn every_line_is_told_in_ukrainian() {
    let (mut told, mut english) = (0, std::collections::BTreeSet::new());
    for name in scenes() {
        for fin in [Final::InProgress, Final::OverAlive, Final::OverDead] {
            let mut w = left_by(&name);
            w.set_locale(Locale::Uk);
            for line in page(&mut w, fin) {
                told += 1;
                if !line.is_empty() && !line.chars().any(|c| ('а'..='ї').contains(&c)) {
                    english.insert(format!("{name}: {line}"));
                }
            }
        }
    }
    assert!(told > 10_000, "{told}");
    assert!(english.is_empty(), "{english:#?}");
}

/// The page of the end tells what she died of apart from what she had besides.
// C: timeout.c done_timeout, insight.c status_enlightenment
#[test]
fn the_end_tells_what_she_died_of() {
    const TERMINAL: i32 = 2; // SICK_NONVOMITABLE
    let events = &mut Vec::new();
    let mut w = hero();
    w.make_stoned(20, None, 0, Some("a scene"), events);
    w.make_sick(1, Some("a scene"), false, TERMINAL, events);
    for _ in 0..3 {
        w.step_menu_requested(ActionAst::Wait);
    }
    assert!(w.game_end().is_some());
    let page = page(&mut w, Final::OverDead);
    let has = |line: &str| page.iter().any(|l| l == line);
    assert!(has(" You died from terminal illness."), "{page:#?}");
    assert!(has(" You were turning to stone."), "{page:#?}");
}

/// What holds her stands after her name when she looks at herself, and is
/// imagined anew at each look.
// C: pager.c self_lookat, insight.c trap_predicament
#[test]
fn she_sees_what_she_is_trapped_in() {
    let mut w = hero();
    let at = w.arena.actors[w.player_id].coord;
    assert_eq!(w.self_lookat(), "human valkyrie called wizard");
    w.level.traps.insert(at, TrapRecord::new(TrapType::Pit, at));
    w.plight.utrap = 3;
    w.plight.utraptype = UTrapType::Pit;
    assert_eq!(
        w.self_lookat(),
        "human valkyrie called wizard, trapped in a pit"
    );
    w.set_locale(Locale::Uk);
    assert_eq!(
        w.self_lookat(),
        "валькірія (людина) на ім'я wizard, у пастці: яма"
    );
    w.set_locale(Locale::En);
    w.plight.utraptype = UTrapType::Lava;
    let lava = "human valkyrie called wizard, sinking into lava";
    assert_eq!(w.self_lookat(), lava);
    w.make_hallucinated(100, false, &mut Vec::new());
    let looks: Vec<String> = (0..20).map(|_| w.self_lookat()).collect();
    assert!(looks.iter().all(|l| l.contains(", sinking into ")));
    assert!(looks.iter().any(|l| l != lava) && looks.iter().any(|l| *l != looks[0]));
    // the page of the end tells the truth
    let end = page(&mut w, Final::OverDead);
    assert!(end.iter().any(|l| l.contains("sinking into lava")));
}
