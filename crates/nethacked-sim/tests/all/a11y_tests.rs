//! The options that put the map in words (C `a11y`), and the lists of what is in sight.

use nethacked_core::Reply;
use nethacked_data::{create_monster_record, ItemKindId as K, MonsterSpeciesId as Pm};
use nethacked_sim::{ActionAst, GameEvent, SimulationWorld};
use nethacked_types::{Coord, Direction, Locale};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack.rs"]
mod pack;

fn east(dx: usize) -> Coord {
    Coord::new_unchecked(pack::HERE.x + dx, pack::HERE.y)
}

// C: pline.c pline_mon, vpline (a11y.accessiblemsg)
#[test]
fn a_hit_says_where_the_monster_stands_only_with_accessiblemsg() {
    for on in [true, false] {
        let mut w = pack::hero();
        w.options.accessiblemsg = on;
        w.arena.actors[w.player_id].hp = 500;
        let mut jackal = create_monster_record(Pm::JACKAL, east(1), &mut w.rng.clone());
        (jackal.mon.mux, jackal.mon.muy) = (pack::HERE.x as i16, pack::HERE.y as i16);
        let jackal = w.arena.spawn_actor(jackal);
        w.update_memory();
        let mut events = Vec::new();
        for _ in 0..40 {
            w.mattacku(jackal, &mut events);
        }
        let said = pack::lines(&events);
        let bites = if on {
            "(east): The jackal bites!"
        } else {
            "The jackal bites!"
        };
        assert!(said.iter().any(|line| line == bites), "{on}: {said:?}");
    }
}

// C: display.c show_glyph (a11y.glyph_updates)
#[test]
fn what_comes_into_view_is_told_only_with_mention_map() {
    for on in [true, false] {
        let mut w = pack::hero();
        w.options.mention_map = on;
        w.level.lit = Some(vec![vec![false; 21]; 80]);
        pack::floor(&mut w, K::APPLE, 1, east(2));
        w.update_memory();
        let said = pack::act(&mut w, ActionAst::Move(Direction::East));
        let told = said.iter().any(|line| line == "(east): an apple.");
        assert_eq!(told, on, "{said:?}");
        let again = pack::act(&mut w, ActionAst::Search);
        assert!(
            !again.iter().any(|line| line.contains("apple")),
            "{again:?}"
        );
    }
}

// C: allmain.c newgame (a11y.glyph_updates)
#[test]
fn a_new_game_with_mention_map_begins_with_a_look_around() {
    let looks = |w: &mut SimulationWorld| {
        let said = pack::lines(&w.start_session(0));
        said.iter().any(|line| line.contains("area."))
    };
    let mut w = one_hero::new(3);
    w.set_locale(Locale::En);
    let mut plain = w.clone();
    assert!(!looks(&mut plain));
    w.options.mention_map = true;
    assert!(looks(&mut w));
    let text = serde_json::to_string(&w).unwrap();
    assert!(!looks(&mut w), "only once");
    let mut restored: SimulationWorld = serde_json::from_str(&text).unwrap();
    assert!(!looks(&mut restored), "not in a restored game");
}

// C: pager.c look_all, look_traps
#[test]
fn the_lists_speak_ukrainian() {
    let mut w = pack::hero();
    w.set_locale(Locale::Uk);
    pack::floor(&mut w, K::BOULDER, 1, east(2));
    w.update_memory();
    let mut list = |row| {
        w.step_player_action(ActionAst::WhatIs);
        let events = w.step_player_action(ActionAst::Answer(Reply::Picks(vec![(row, 0)])));
        let page = events.iter().find_map(|e| match e {
            GameEvent::Page { title, lines } => Some(format!("{title}\n{}", lines.join("\n"))),
            _ => None,
        });
        page.unwrap_or_else(|| pack::lines(&events).join("\n"))
    };
    let (objects, traps) = (list(5), list(7));
    assert!(
        objects.contains("<12,5>") && objects.contains("валун"),
        "{objects}"
    );
    for text in [objects, traps] {
        let latin = text.chars().any(|c| c.is_ascii_alphabetic());
        assert!(!latin && !text.is_empty(), "{text}");
    }
}
