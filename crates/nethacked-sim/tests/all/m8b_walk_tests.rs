//! The options that speak or act on the way (M8b W1).

use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, Prop};
use nethacked_sim::{ActionAst, GameEvent, SimulationWorld};
use nethacked_types::{DbDir, DbUnder, Direction, DoorState, Tile};

#[path = "support/made.rs"]
mod made;
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack.rs"]
mod pack;
#[path = "support/walk.rs"]
mod walk;

use pack::{act, carry, floor, lines};
use walk::{at, room, spawn, HERO};

const EAST: ActionAst = ActionAst::Move(Direction::East);

/// The hero in her room, with the `options` set.
fn hero(options: &[&str]) -> SimulationWorld {
    let mut w = room();
    for option in options {
        assert!(w.set_option(option).accepted, "{option}");
    }
    w
}

fn asked(w: &SimulationWorld) -> String {
    w.pending_question().map_or(String::new(), |q| q.text)
}

fn told(events: &[String], words: &str) -> bool {
    events.iter().any(|line| line.contains(words))
}

// C: lock.c doopen_indir; pickup.c do_loot_cont
#[test]
fn autounlock_asks_only_for_what_it_names() {
    for (option, door, chest) in [
        ("!autounlock", "", ""),
        ("autounlock:untrap", "", "Check the chest for a trap?"),
        (
            "autounlock:untrap+apply-key",
            "Check this door for a trap?",
            "Check the chest for a trap?",
        ),
        ("autounlock:apply-key", "Unlock it with", "Unlock it with"),
    ] {
        let mut w = hero(&[option]);
        carry(&mut w, K::SKELETON_KEY, 1);
        let locked = Tile::Door {
            state: DoorState::Locked,
            trapped: false,
        };
        w.level.set_tile(at(HERO.0 + 1, HERO.1), locked);
        assert!(told(&act(&mut w, EAST), "This door is locked"), "{option}");
        assert!(asked(&w).contains(door), "{option}: {}", asked(&w));
        assert_eq!(asked(&w).is_empty(), door.is_empty(), "{option}");

        let mut w = hero(&[option]);
        carry(&mut w, K::SKELETON_KEY, 1);
        let id = floor(&mut w, K::CHEST, 1, at(HERO.0, HERO.1));
        w.arena.items[id].locked = true;
        w.step_player_action(ActionAst::Loot);
        assert!(asked(&w).contains(chest), "{option}: {}", asked(&w));
        assert_eq!(asked(&w).is_empty(), chest.is_empty(), "{option}");
    }
}

// C: do.c drop, goto_level; uhitm.c hmon_hitmon_msg_hit
#[test]
fn verbose_ties_the_lines_of_a_drop_and_a_hit() {
    for (option, verbose) in [("verbose", true), ("!verbose", false)] {
        let mut w = hero(&[option]);
        carry(&mut w, K::BANANA, 1);
        let dropped = act(&mut w, ActionAst::Drop(0));
        assert_eq!(told(&dropped, "You drop"), verbose, "{option}");
        let foe = spawn(&mut w, M::GRID_BUG, at(HERO.0 + 1, HERO.1));
        w.arena.actors[foe].hp = 500;
        let hit = (0..20).find_map(|_| {
            let said = act(&mut w, EAST);
            said.into_iter()
                .find(|l| l.starts_with("You hit") || l.starts_with("You strike"))
        });
        let hit = hit.expect("one of twenty blows hits");
        assert_eq!(hit.contains("grid bug"), verbose, "{option}: {hit}");
    }
}

// C: detect.c do_vicinity_map
#[test]
fn quick_farsight_shows_no_map_of_what_she_senses() {
    for (option, asks) in [("!quick_farsight", true), ("quick_farsight", false)] {
        let mut w = hero(&[option]);
        walk::grant(&mut w, Prop::Clairvoyant);
        // under water she sees no object
        w.level.set_tile(at(HERO.0 + 5, HERO.1), Tile::Pool);
        walk::drop_at(&mut w, at(HERO.0 + 5, HERO.1), K::BANANA);
        let mut sensed = false;
        for _ in 0..200 {
            sensed |= told(
                &act(&mut w, ActionAst::Wait),
                "You sense your surroundings.",
            );
            if w.pending_question().is_some() {
                break;
            }
        }
        assert_eq!(sensed, asks, "{option}");
    }
}

// C: monmove.c msg_mon_movement; hack.c notice_mon
#[test]
fn a_monster_she_notices_is_told_of_and_then_its_steps() {
    for (options, sees, moves) in [
        (&[][..], false, false),
        (&["mon_movement"], false, false),
        (&["spot_monsters"], true, false),
        (&["spot_monsters", "mon_movement"], true, true),
    ] {
        let mut w = hero(options);
        spawn(&mut w, M::JACKAL, at(HERO.0 + 6, HERO.1));
        let said: Vec<_> = (0..4).flat_map(|_| act(&mut w, ActionAst::Wait)).collect();
        assert_eq!(told(&said, "You see a"), sees, "{options:?}: {said:?}");
        assert_eq!(told(&said, "closer"), moves, "{options:?}: {said:?}");
    }
}

// C: hack.c test_move
#[test]
fn a_raised_bridge_is_named_with_and_without_mention_walls() {
    for option in ["mention_walls", "!mention_walls"] {
        let mut w = hero(&[option]);
        let bridge = Tile::Drawbridge {
            open: false,
            dir: DbDir::West,
            under: DbUnder::Moat,
        };
        w.level.set_tile(at(HERO.0 + 2, HERO.1), bridge);
        w.level
            .set_tile(at(HERO.0 + 1, HERO.1), Tile::DrawbridgeWall);
        let said = act(&mut w, EAST);
        assert_eq!(said, ["That drawbridge is up!"], "{option}");
    }
}

// C: hack.c handle_tip, swim_move_danger
#[test]
fn a_tip_is_told_once_in_a_game_and_never_without_tips() {
    for (option, first) in [("tips", true), ("!tips", false)] {
        let mut w = hero(&[option]);
        w.level.set_tile(at(HERO.0 + 1, HERO.1), Tile::Pool);
        w.vision_recalc();
        w.update_memory();
        let tip = "(Tip: use 'm' prefix";
        assert_eq!(told(&act(&mut w, EAST), tip), first, "{option}");
        let saved = serde_json::to_string(&w).unwrap();
        let mut w: SimulationWorld = serde_json::from_str(&saved).unwrap();
        assert!(!told(&act(&mut w, EAST), tip), "{option}");
    }
}

// C: sounds.c dosounds
#[test]
fn without_acoustics_a_level_draws_for_no_sound() {
    for (option, draws) in [("acoustics", true), ("!acoustics", false)] {
        let mut w = hero(&[option]);
        w.level.flags.nfountains = 1;
        let before = w.rng.clone();
        w.dosounds(&mut Vec::<GameEvent>::new());
        assert_eq!(w.rng != before, draws, "{option}");
    }
}

// C: do.c boulder_hits_pool; read.c do_genocide; zap.c makewish, wishcmdassist
#[test]
fn a_question_asked_again_helps_with_cmdassist() {
    for (option, hint) in [("cmdassist", "for assistance"), ("!cmdassist", "")] {
        let mut w = hero(&[option]);
        w.makewish(nethacked_sim::question::WishGiver::Debug, &mut Vec::new());
        assert_eq!(asked(&w), "For what do you wish?");
        let help = lines(&w.wish_for("help", false));
        assert_eq!(told(&help, "!cmdassist"), !hint.is_empty());
        w.wish_for("frobnicated thing", false);
        assert_eq!(
            asked(&w).contains("for assistance"),
            !hint.is_empty(),
            "{option}"
        );
    }
}

// C: do.c goto_level
#[test]
fn a_quiet_hero_is_not_told_of_the_stairs() {
    for (options, line) in [(&[][..], true), (&["!verbose"][..], false)] {
        let mut w = hero(options);
        made::made(&mut w);
        made::stairs_at(&mut w, at(HERO.0, HERO.1), false);
        let events = act(&mut w, ActionAst::Descend);
        assert_eq!(w.depth, 2, "{events:?}");
        assert_eq!(told(&events, "You descend the stairs."), line, "{events:?}");
    }
}
