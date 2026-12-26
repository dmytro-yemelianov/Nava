//! M8: what the parity audit of 2026-12-26 found (F216 to F221), by C's own
//! lines, where no trace goes. The flags of `teleds` (F222) are in
//! `props/effects/tele_tests.rs`.

use nethacked_arena::{ActorId, ItemId};
use nethacked_core::Reply;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, Prop, WornMask};
use nethacked_dungeon::room::{Rect, Room, RoomType, ROOMOFFSET};
use nethacked_sim::oracle::TapeMiss;
use nethacked_sim::progress::A_DEX;
use nethacked_sim::question::PendingQuestion;
use nethacked_sim::sight::UTrapType;
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::{Coord, DoorState, Tile, TrapType, COLNO, ROWNO};

use crate::elements_tests::draw;
#[path = "support/made.rs"]
mod made;
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[allow(dead_code)]
#[path = "support/pack_hero.rs"]
mod pack_hero;
#[path = "support/walk.rs"]
mod walk;

use pack_hero::{act, index};
use walk::{at, give, grant, room, set_trap, spawn, HERO};

const EAST: Coord = Coord::new_unchecked(HERO.0 + 1, HERO.1);

/// The first draws of `action`, each answered with its highest.
fn draws(w: &SimulationWorld, action: &ActionAst) -> Vec<String> {
    let (mut tape, mut seen) = (Vec::new(), Vec::new());
    for _ in 0..8 {
        let mut w = w.clone();
        w.attach_soft_tape(tape.clone());
        let acts = || act(&mut w, action.clone());
        let Err(miss) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(acts)) else {
            break;
        };
        let miss = miss.downcast::<TapeMiss>().expect("a draw").rust;
        let call = miss.split(" at ").next().unwrap().to_string();
        let (name, sides) = call.trim_end_matches(')').split_once('(').unwrap();
        let sides: i64 = sides.parse().expect("one argument");
        tape.push(draw(name, &[sides], sides - i64::from(name == "rn2")));
        seen.push(call);
    }
    seen
}

// C: dokick.c kick_monster: a bulky suit makes a kick clumsy, by a draw that
// only a bulky suit and a hero who does not fumble cost
#[test]
fn a_bulky_suit_makes_a_kick_clumsy() {
    let kicks = |suit: K, fumbles: bool| {
        let mut w = room();
        w.progress.attr_base[A_DEX] = 18;
        spawn(&mut w, M::WOODLAND_ELF, EAST);
        let me = w.player_id;
        let suit = give(&mut w, me, suit);
        w.setworn(Some(suit), WornMask::W_ARM);
        if fumbles {
            grant(&mut w, Prop::Fumbling);
        }
        draws(&w, &ActionAst::Kick(EAST))
    };
    let follows = |seen: &[String], a: &str, b: &str| seen.windows(2).any(|s| s == [a, b]);
    let has = |seen: &[String], call: &str| seen.iter().any(|s| s == call);
    // 25 is above her dexterity: the kick is clumsy, one in three is avoided
    let plate = kicks(K::PLATE_MAIL, false);
    assert!(follows(&plate, "rnd(25)", "rn2(3)"), "{plate:?}");
    let leather = kicks(K::LEATHER_ARMOR, false);
    assert!(!has(&leather, "rnd(25)"), "{leather:?}");
    assert!(has(&leather, "rn2(4)"), "{leather:?}");
    let fumbling = kicks(K::PLATE_MAIL, true);
    assert!(!has(&fumbling, "rnd(25)"), "{fumbling:?}");
    assert!(!has(&fumbling, "rn2(4)"), "{fumbling:?}");
}

/// The hero in a dark room, all of the floor, on the Rogue level, with a lamp
/// that does not burn.
fn dark_rogue_room() -> (SimulationWorld, ItemId) {
    let mut w = room();
    made::stand_at(&mut w, "rogue");
    w.level.lit = Some(vec![vec![false; ROWNO]; COLNO]);
    let mut dark = Room::new(Rect::new(4, 4, 27, 12), RoomType::Normal);
    (dark.is_dark, dark.rlit) = (true, 0);
    w.level.rooms = vec![dark];
    for (x, y) in (5..=30).flat_map(|x| (5..=15).map(move |y| (x, y))) {
        w.level.sq.entry(at(x, y)).or_default().roomno = ROOMOFFSET;
    }
    let me = w.player_id;
    let lamp = give(&mut w, me, K::OIL_LAMP);
    (w, lamp)
}

// C: vision.c vision_recalc: after rogue_vision come do_light_sources and the
// main loop
#[test]
fn a_lamp_lights_a_dark_room_of_the_rogue_level() {
    let (mut w, lamp) = dark_rogue_room();
    let (next, near, far) = (EAST, at(HERO.0 + 3, HERO.1), at(HERO.0 + 4, HERO.1));
    let sees = |w: &SimulationWorld| [next, near, far].map(|c| w.cansee(c));
    assert_eq!(sees(&w), [true, false, false]);
    w.arena.items[lamp].obj.lamplit = true;
    assert_eq!(sees(&w), [true, true, false]);
    // a lamp on the floor far off lights its own circle
    w.arena.items[lamp].location = nethacked_arena::ItemLocation::Floor(at(9, 7));
    assert_eq!(sees(&w), [true, false, false]);
    assert!(w.cansee(at(11, 7)) && !w.cansee(at(13, 7)));
    // no night vision there, though the rest of the dungeon has it
    w.plight.nv_range = 5;
    assert_eq!(sees(&w), [true, false, false]);
}

// C: vision.c vision_recalc: `Blind` comes before the Rogue level
#[test]
fn a_blind_hero_sees_no_lamp_on_the_rogue_level() {
    let (mut w, lamp) = dark_rogue_room();
    w.arena.items[lamp].obj.lamplit = true;
    w.hero.afflictions.transient.blinded = 100;
    let near = at(HERO.0 + 3, HERO.1);
    assert!(!w.cansee(EAST) && !w.cansee(near));
    assert!(w.couldsee(near), "the monsters see her");
}

/// A hero of level 14 who teleports where she likes, with a little dog on her
/// leash that stays at its meal.
fn teleporter() -> (SimulationWorld, ActorId) {
    let mut w = room();
    let me = w.player_id;
    w.arena.actors[me].level = 14;
    (w.player_pw, w.player_max_pw) = (100, 100);
    grant(&mut w, Prop::Teleport);
    grant(&mut w, Prop::TeleportControl);
    let dog = spawn(&mut w, M::LITTLE_DOG, EAST);
    w.tamedog(dog, None, false, &mut Vec::new());
    let leash = give(&mut w, me, K::LEASH);
    let m = &mut w.arena.actors[dog].mon;
    (m.m_id, m.mleashed, m.meating) = (77, true, 50);
    w.arena.items[leash].obj.leashmon = 77;
    (w, dog)
}

/// She answers `reply` to the question where to; how far off the dog is then,
/// and what the answer cost her in food.
fn goes(w: &mut SimulationWorld, dog: ActorId, reply: Reply) -> (usize, i32) {
    let asked = matches!(w.pending, Some(PendingQuestion::Position(_)));
    assert!(asked, "{:?}", w.pending);
    let fed = w.player_nutrition;
    act(w, ActionAst::Answer(reply));
    assert!(w.arena.actors[dog].mon.mleashed);
    let off = w.arena.actors[dog].coord.chebyshev_distance(w.hero_coord());
    (off, fed - w.player_nutrition)
}

// C: teleport.c dotele: next_to_u after tele, then the hunger
#[test]
fn a_leashed_pet_comes_along_to_the_place_she_chose() {
    let (mut w, dog) = teleporter();
    act(&mut w, ActionAst::Teleport);
    let (off, hunger) = goes(&mut w, dog, Reply::Position(at(7, 7)));
    assert_eq!((w.hero_coord(), off), (at(7, 7), 1));
    assert!(hunger >= 100, "{hunger}");
}

// C: teleport.c dotele: by a trap, also into the vault that is not there,
// without the hunger
#[test]
fn a_leashed_pet_comes_along_by_a_trap() {
    for once in [false, true] {
        let (mut w, dog) = teleporter();
        let here = w.hero_coord();
        set_trap(&mut w, here, TrapType::Teleport);
        let trap = w.level.traps.get_mut(&here).unwrap();
        (trap.tseen, trap.once) = (true, once);
        act(&mut w, ActionAst::Teleport);
        if once {
            act(&mut w, ActionAst::Answer(Reply::Yes)); // Jump in?
        }
        let (off, hunger) = goes(&mut w, dog, Reply::Position(at(7, 7)));
        assert_eq!((w.hero_coord(), off), (at(7, 7), 1), "{once}");
        assert!(hunger < 100, "{once} {hunger}");
    }
}

// C: dothrow.c throwit: the limit of the weak is 5 of u.mh in another form,
// 10 of u.uhp in her own, and none on the Plane of Air
#[test]
fn a_weak_hero_drops_what_is_too_heavy_to_throw() {
    let drops = |form: Option<M>, hp: u32, plane: bool| {
        let mut w = room();
        if plane {
            made::stand_at(&mut w, "air");
        }
        let me = w.player_id;
        if let Some(form) = form {
            w.hero.set_form(usize::from(form.0), 30, 500);
        }
        (w.arena.actors[me].hp, w.arena.actors[me].max_hp) = (hp, 30);
        let chain = give(&mut w, me, K::IRON_CHAIN);
        w.arena.items[chain].weight = 1500;
        let throw = ActionAst::Throw {
            item: index(&w, chain),
            count: Some(1),
            shotlimit: None,
            dir: Some(nethacked_sim::Direction::East),
        };
        let said = act(&mut w, throw);
        assert!(!w.invent().contains(&chain), "{said:?}");
        said.iter().any(|l| l.contains("so little stamina"))
    };
    assert!(drops(None, 7, false));
    assert!(!drops(None, 7, true));
    assert!(!drops(Some(M::HILL_ORC), 7, false));
    assert!(drops(Some(M::HILL_ORC), 4, false));
}

// C: dokick.c dokick: `default: break;`, no line for the floor, lava and a
// buried ball
#[test]
fn a_hero_held_by_the_floor_kicks_without_a_word() {
    let kicks = |held: UTrapType| {
        let mut w = room();
        (w.plight.utrap, w.plight.utraptype) = (5, held);
        let before = (w.scheduler.turn, w.scheduler.hero_energy);
        let said = act(&mut w, ActionAst::Kick(EAST));
        assert_eq!((w.scheduler.turn, w.scheduler.hero_energy), before);
        assert_eq!(w.plight.utrap, 5);
        said
    };
    for held in [UTrapType::InFloor, UTrapType::Lava, UTrapType::BuriedBall] {
        assert!(kicks(held).is_empty(), "{held:?}");
    }
    for held in [UTrapType::Web, UTrapType::BearTrap] {
        assert_eq!(kicks(held), ["You can't move your leg!"], "{held:?}");
    }
}

// C: dig.c dig: feel_newsym before the line of what gave way
#[test]
fn a_blind_hero_feels_the_opening_she_dug() {
    let closed = Tile::Door {
        state: DoorState::Closed,
        trapped: false,
    };
    for tile in [Tile::VWALL, closed] {
        let mut w = room();
        let me = w.player_id;
        let pick = give(&mut w, me, K::PICK_AXE);
        w.set_uwep(Some(pick));
        w.level.set_tile(EAST, tile.clone());
        w.hero.afflictions.transient.blinded = 500;
        w.feel_location(EAST, &mut Vec::new());
        let map = |w: &SimulationWorld| w.level.last_seen.get(&EAST).cloned();
        let before = map(&w);
        let item = index(&w, pick);
        act(&mut w, ActionAst::Apply(item));
        act(&mut w, ActionAst::Answer(Reply::Text("l".into())));
        assert_ne!(*w.level.get_tile(EAST), tile, "dug through");
        let after = map(&w);
        assert_ne!(after, before, "{tile:?}");
        w.feel_location(EAST, &mut Vec::new());
        assert_eq!(map(&w), after, "{tile:?}");
    }
}
