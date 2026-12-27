//! C `dbridge.c`: the drawbridge that opens, closes or falls with someone at it, by the traces.

use nethacked_arena::ItemLocation;
use nethacked_data::{create_item_record, create_monster_record};
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M};
use nethacked_sim::oracle::{load, replay_turns};
use nethacked_sim::{ActionAst, GameEvent, Tile, WornMask};
use nethacked_types::{Buc, Coord, Direction};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use super::by_zap_tests::{drawbridge, hero, wand, zap, HERO, NEXT};

/// The traces of the bridge.
fn traces() -> Vec<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/oracle/traces");
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("the traces")
        .filter_map(|e| {
            let name = e.ok()?.file_name().to_string_lossy().into_owned();
            let stem = name.strip_suffix(".trace")?.to_string();
            stem.starts_with("db-").then_some(stem)
        })
        .collect();
    names.sort();
    names
}

/// Every scene agrees with C draw by draw, line by line and square by square,
/// those too that go on after the hero's `Die?`.
// C: dbridge.c do_entity, open_drawbridge, close_drawbridge, destroy_drawbridge
#[test]
fn every_scene_of_the_bridge_replays() {
    let names = traces();
    assert_eq!(names.len(), 33);
    let mut wrong = Vec::new();
    for name in &names {
        let r = replay_turns(&load(name));
        let whole = r.agreed == r.commands;
        let ok = r.difference.is_none() && r.stopped.is_none() && whole;
        if !ok {
            wrong.push(format!("{name}: {:?} {:?}", r.difference, r.stopped));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn said<'a>(events: &'a [GameEvent]) -> Vec<&'a str> {
    let line = |e: &'a GameEvent| match e {
        GameEvent::LogMessage { text } => Some(text.as_str()),
        _ => None,
    };
    events.iter().filter_map(line).collect()
}

/// The portcullis comes down on the hero in the gateway; her amulet saves her, and she can not
/// stay in the wall.
// C: dbridge.c e_died, "A %s force teleports you away..."
#[test]
fn a_hero_saved_from_the_portcullis_is_teleported_away() {
    let span = HERO.step(Direction::West).unwrap();
    let mut saved = 0;
    for seed in 0..20 {
        let mut w = hero();
        w.rng = ChaCha8Rng::seed_from_u64(seed);
        let locking = wand(&mut w, K::WAN_LOCKING, true);
        let amulet = wand(&mut w, K::AMULET_OF_LIFE_SAVING, true);
        w.setworn(Some(amulet), WornMask::W_AMUL);
        assert_eq!(drawbridge(&mut w, span, true), HERO);
        let events = zap(&mut w, locking, Direction::Down);
        assert_eq!(*w.level.get_tile(HERO), Tile::DrawbridgeWall);
        assert!(w.game_end().is_none());
        assert_ne!(w.arena.actors[w.player_id].coord, HERO);
        let lines = said(&events);
        let at = |line: &str| lines.iter().position(|l| *l == line);
        if let Some(away) = at("A strange force teleports you away...") {
            assert!(at("The medallion crumbles to dust!").unwrap() < away);
            assert!(w.uamul().is_none());
            saved += 1;
        }
    }
    assert!(saved > 0);
}

// C: zap.c zap_map, SPE_FORCE_BOLT
#[test]
fn a_force_bolt_breaks_the_raised_bridge() {
    let mut w = hero();
    let span = Coord::new_unchecked(NEXT.x + 1, NEXT.y);
    let gate = drawbridge(&mut w, span, false);
    w.spells.spl_book.push(nethacked_sim::spell::Spell {
        sp_id: nethacked_data::ItemKindId::SPE_FORCE_BOLT,
        sp_lev: 1,
        sp_know: 20_000,
    });
    (w.player_pw, w.player_max_pw) = (100, 100);
    for _ in 0..50 {
        w.step_player_action(ActionAst::Cast {
            spell_index: 0,
            dir: Direction::East,
        });
        if *w.level.get_tile(span) == Tile::Moat {
            assert!(matches!(w.level.get_tile(gate), Tile::Door { .. }));
            return;
        }
    }
    panic!("the bridge stands");
}

/// An orc in the gateway's line zaps striking at the hero over the lowered bridge.
// C: muse.c mbhit, WAN_STRIKING
#[test]
fn a_monsters_wand_of_striking_breaks_the_bridge() {
    let mut w = hero();
    let gate = drawbridge(&mut w, NEXT, true);
    let beyond = Coord::new_unchecked(gate.x + 1, gate.y);
    let orc = create_monster_record(M::HILL_ORC, beyond, &mut w.rng.clone());
    let orc = w.arena.spawn_actor(orc);
    let m = &mut w.arena.actors[orc].mon;
    (m.mux, m.muy) = (HERO.x as _, HERO.y as _);
    let rec = create_item_record(K::WAN_STRIKING, ItemLocation::CarriedBy(orc), Buc::Uncursed);
    let striking = w.arena.spawn_item(rec);
    w.arena.items[striking].enchantment = 4;
    w.attack.muse.has_offense = 7; // MUSE_WAN_STRIKING, muse.c:1278
    w.attack.muse.offensive = Some(striking);
    w.use_offensive(orc, &mut Vec::new());
    assert_eq!(*w.level.get_tile(NEXT), Tile::Moat);
    assert!(matches!(w.level.get_tile(gate), Tile::Door { .. }));
}
