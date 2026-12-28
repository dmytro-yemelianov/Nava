//! Card Y4: what the audit of 5.0 found in the engine. The order of the engraving's questions,
//! the vibrating square under a runner, a forced fight with a hider, the coyote's Latin, a
//! landing beside her ball, the camera's light, the novel of the first bookshop and the hero
//! who drowns under a drawbridge.

use nethacked_arena::{ActorId, ItemLocation};
use nethacked_core::Reply;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, Prop};
use nethacked_dungeon::room::rtype::{BOOKSHOP, SHOPBASE};
use nethacked_sim::{ActionAst, RunMode, SimulationWorld};
use nethacked_types::{Buc, Coord, Direction, Locale, Tile, TrapRecord, TrapType};

use super::by_zap_tests::{drawbridge, wand, HERO, NEXT};
use super::level_shop_tests::{door, one_room};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[allow(dead_code)]
#[path = "support/pack_hero.rs"]
mod pack_hero;

use pack_hero::{act, carry_spe, hero, index};

fn asked(w: &SimulationWorld) -> String {
    w.pending_question().map(|q| q.text).unwrap_or_default()
}

fn east(w: &SimulationWorld, n: usize) -> Coord {
    let here = w.hero_coord();
    Coord::new_unchecked(here.x + n, here.y)
}

/// The hero's row is floor from her to `end`, the rows beside it stone.
fn corridor(w: &mut SimulationWorld, end: usize) {
    let here = w.hero_coord();
    for x in here.x..=20 {
        for y in here.y - 1..=here.y + 1 {
            let floor = y == here.y && x <= end;
            let tile = if floor { Tile::Room } else { Tile::Stone };
            w.level.set_tile(Coord::new_unchecked(x, y), tile);
        }
    }
}

/// A hostile monster that does not act.
fn still(w: &mut SimulationWorld, species: M, at: Coord) -> ActorId {
    let rec = nethacked_data::create_monster_record(species, at, &mut w.rng.clone());
    let id = w.arena.spawn_actor(rec);
    let a = &mut w.arena.actors[id];
    (a.hp, a.max_hp, a.speed, a.movement, a.is_peaceful) = (500, 500, 0, 0, false);
    id
}

fn seen_trap(w: &mut SimulationWorld, kind: TrapType, at: Coord) {
    let mut trap = TrapRecord::new(kind, at);
    trap.tseen = true;
    w.level.traps.insert(at, trap);
}

// C: engrave.c doengrave
#[test]
fn she_is_asked_to_add_before_she_is_asked_for_the_text() {
    let mut w = hero();
    act(&mut w, ActionAst::EngraveAsk(None));
    let said = act(&mut w, ActionAst::Answer(Reply::Text("Elbereth".into())));
    assert!(
        said.is_empty() || !said[0].contains("Do you want"),
        "{said:?}"
    );
    act(&mut w, ActionAst::EngraveAsk(None));
    assert_eq!(asked(&w), "Do you want to add to the current engraving?");
    let said = act(&mut w, ActionAst::Answer(Reply::Yes));
    assert_eq!(
        said,
        ["You add to the writing in the dust with your fingertip."]
    );
    assert_eq!(
        asked(&w),
        "What do you want to add to the writing in the dust here?"
    );
    act(&mut w, ActionAst::Answer(Reply::Text("x".into())));
    let text = &w.level.get_engraving(w.hero_coord()).unwrap().text;
    assert_eq!(text.len(), 9, "{text}");
}

// C: hack.c avoid_moving_on_trap, test_move
#[test]
fn a_runner_and_a_traveller_cross_the_vibrating_square() {
    let ends = |kind, action: &dyn Fn(Coord) -> ActionAst| {
        let mut w = hero();
        let (square, goal) = (east(&w, 2), east(&w, 4));
        corridor(&mut w, goal.x);
        seen_trap(&mut w, kind, square);
        w.options.mention_walls = true;
        let said = act(&mut w, action(goal));
        let told = said.iter().any(|l| l.starts_with("You stop in front of"));
        (w.hero_coord(), told, square)
    };
    let rush = |_| ActionAst::Run(Direction::East, RunMode::Rush);
    for action in [&rush as &dyn Fn(Coord) -> ActionAst, &ActionAst::Travel] {
        // a trap ends the way before it, and the vibrating square under her
        let (at, told, square) = ends(TrapType::SqueakyBoard, action);
        assert!(at.x < square.x && told, "{at:?} {told}");
        let (at, told, square) = ends(TrapType::VibratingSquare, action);
        assert_eq!((at, told), (square, false));
    }
}

// C: mon.c wakeup; cmd.c do_fight
#[test]
fn a_forced_fight_finds_the_hider() {
    let mut w = hero();
    let at = east(&w, 1);
    let snake = still(&mut w, M::SNAKE, at);
    w.arena.actors[snake].mon.mundetected = true;
    act(&mut w, ActionAst::MeleeAttack(at));
    assert!(!w.arena.actors[snake].mon.mundetected);
    assert!(!w.attack.forcefight, "the prefix lasts for one command");
    // any other thing that wakes it leaves it where it hides
    w.arena.actors[snake].mon.mundetected = true;
    w.wakeup(snake, true, &mut Vec::new());
    assert!(w.arena.actors[snake].mon.mundetected);
    (w.attack.forcefight, w.attack.mon_moving) = (true, true);
    w.wakeup(snake, true, &mut Vec::new());
    assert!(w.arena.actors[snake].mon.mundetected);
}

// C: do_name.c coyotename; pager.c look_at_monster
#[test]
fn a_coyote_has_a_latin_name() {
    let mut w = hero();
    let at = east(&w, 1);
    let coyote = still(&mut w, M::COYOTE, at);
    w.arena.actors[coyote].mon.m_id = 21 + 5;
    let look = |w: &mut SimulationWorld| w.look_at_monster(coyote, at).0;
    assert_eq!(look(&mut w), "coyote - Eatius Birdius");
    w.locale = Locale::Uk;
    assert!(look(&mut w).ends_with(" - Eatius Birdius"));
    w.locale = Locale::En;
    w.arena.actors[coyote].is_cancelled = true;
    assert_eq!(look(&mut w), "coyote - Canis latrans");
    w.hero.afflictions.transient.hallucinating = 50;
    assert!(!look(&mut w).contains(" - "));
}

// C: trap.c float_down
#[test]
fn a_trap_under_her_ball_takes_the_line_of_the_landing() {
    let lands = |trap: bool| {
        let mut w = hero();
        let scroll = carry_spe(&mut w, K::SCR_PUNISHMENT, Buc::Uncursed, 0);
        let scroll = index(&w, scroll);
        act(&mut w, ActionAst::Read(scroll));
        assert!(w.punished());
        let ball = w.arena.items.iter();
        let is_ball = |i: &nethacked_arena::ItemRecord| i.weight == 480;
        let ball = ball.filter(|(_, i)| is_ball(i)).map(|(id, _)| id).next();
        let there = east(&w, 1);
        w.arena
            .set_location(ball.unwrap(), ItemLocation::Floor(there));
        if trap {
            seen_trap(&mut w, TrapType::SqueakyBoard, there);
        }
        w.set_itimeout(Prop::Levitation, 1);
        let said = act(&mut w, ActionAst::Wait);
        assert!(!w.levitation());
        said
    };
    let float = "You float gently to the floor.".to_string();
    assert!(lands(false).contains(&float));
    let said = lands(true);
    assert!(!said.contains(&float), "{said:?}");
    assert!(said.iter().any(|l| l.contains("squeak")), "{said:?}");
}

// C: light.c show_transient_light, transient_light_cleanup
#[test]
fn each_square_of_a_flash_is_lit_until_it_is_over() {
    let mut w = hero();
    corridor(&mut w, 18);
    w.level.is_dark = true;
    let (near, far) = (east(&w, 3), east(&w, 5));
    w.vision_recalc();
    assert!(!w.cansee(near) && !w.cansee(far));
    w.moveloop.glow.camera_flash = vec![near, far];
    w.vision_recalc();
    assert!(w.cansee(near) && w.cansee(far) && !w.cansee(east(&w, 4)));
    let camera = carry_spe(&mut w, K::EXPENSIVE_CAMERA, Buc::Uncursed, 5);
    let camera = index(&w, camera);
    act(&mut w, ActionAst::Apply(camera));
    act(&mut w, ActionAst::Answer(Reply::Text("l".into())));
    assert!(w.moveloop.glow.camera_flash.is_empty());
    assert!(!w.cansee(near) && !w.cansee(far));
}

// C: shknam.c stock_room, mkshobj_at
#[test]
fn only_the_first_bookshop_has_the_novel() {
    let closed = nethacked_types::DoorState::Closed;
    let (mut w, _) = one_room(door(closed, false));
    let novels = |w: &SimulationWorld| {
        let novel = |i: &nethacked_arena::ItemRecord| w.otyp_of(i) == Some(K::SPE_NOVEL);
        w.arena.items.values().filter(|i| novel(i)).count()
    };
    w.level.rooms[0].rtype = BOOKSHOP;
    let shop = i32::from(BOOKSHOP - SHOPBASE);
    w.stock_room(shop, 0, &mut Vec::new());
    assert_eq!((novels(&w), w.progress.history.bookstock), (1, true));
    // the shop and its keeper are gone, and no level tells of them
    let saved = serde_json::to_string(&w.progress.history).unwrap();
    let (mut w, _) = one_room(door(closed, false));
    w.progress.history = serde_json::from_str(&saved).unwrap();
    w.level.rooms[0].rtype = BOOKSHOP;
    w.stock_room(shop, 0, &mut Vec::new());
    assert_eq!(novels(&w), 0);
}

/// The hero, who teleports where she likes, falls from the bridge she raises: the world while
/// she is asked where to. `gate`: who stands under the portcullis.
fn drowning(gate: Option<M>) -> SimulationWorld {
    for seed in 0..60 {
        let mut w = super::by_zap_tests::hero();
        one_hero::dice(&mut w, seed);
        w.set_intrinsic(
            Prop::Teleport,
            nethacked_data::props::intrinsic::FROMOUTSIDE,
        );
        w.set_intrinsic(
            Prop::TeleportControl,
            nethacked_data::props::intrinsic::FROMOUTSIDE,
        );
        w.arena.actors[w.player_id].level = 14;
        w.player_pw = 100;
        let locking = wand(&mut w, K::WAN_LOCKING, true);
        drawbridge(&mut w, HERO, true);
        let left = pack_hero::carry_spe(&mut w, K::DAGGER, Buc::Uncursed, 0);
        w.arena.set_location(left, ItemLocation::Floor(HERO));
        if let Some(species) = gate {
            still(&mut w, species, NEXT);
        }
        super::by_zap_tests::zap(&mut w, locking, Direction::Down);
        if w.pending_question().is_some() {
            return w;
        }
    }
    panic!("she never drowns");
}

// C: dbridge.c close_drawbridge, e_died; trap.c drown
#[test]
fn the_bridge_waits_for_where_the_drowning_hero_teleports() {
    for gate in [None, Some(M::HILL_ORC)] {
        let mut w = drowning(gate);
        let on_span = |w: &SimulationWorld| w.arena.items_at_floor(HERO).len();
        assert_eq!(on_span(&w), 1, "the bridge has not come to it yet");
        let saved = serde_json::to_string(&w.pending).unwrap();
        w.pending = serde_json::from_str(&saved).unwrap();
        let to = Coord::new_unchecked(40, 12);
        let said = act(&mut w, ActionAst::Answer(Reply::Position(to)));
        assert_eq!((w.hero_coord(), on_span(&w)), (to, 0), "{said:?}");
        assert!(w.game_end().is_none() && w.pending.is_none());
        assert_eq!(*w.level.get_tile(NEXT), Tile::DrawbridgeWall);
        let orc = w.fmon();
        assert!(orc.iter().all(|&m| w.arena.actors[m].coord != NEXT));
    }
}

// C: mon.c mfndpos
#[test]
fn a_flyer_enters_lava_but_a_wall_of_it_only_through_walls() {
    let mut w = hero();
    let from = Coord::new_unchecked(40, 10);
    let (lava, wall) = (from.step(Direction::West), from.step(Direction::East));
    let (lava, wall) = (lava.unwrap(), wall.unwrap());
    w.level.set_tile(from, Tile::Room);
    w.level.set_tile(lava, Tile::Lava);
    w.level.set_tile(wall, Tile::LavaWall);
    for (species, passes) in [(M::BAT, false), (M::GHOST, true), (M::SALAMANDER, false)] {
        let mon = still(&mut w, species, from);
        let flag = w.mon_allowflags(mon);
        let squares = w.mfndpos(mon, flag);
        let to = |c| squares.iter().any(|s| s.at == c);
        assert_eq!((to(lava), to(wall)), (true, passes), "{species:?}");
        w.arena.actors.remove(mon);
    }
}
