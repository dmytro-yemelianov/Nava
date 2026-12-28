//! `accessiblemsg` (C `a11y`): the lines C gives through `pline_mon`,
//! `pline_dir`, `pline_xy` or after `set_msg_xy`, a case for each C file.
//! `display.c` is in `a11y_tests.rs`.

use nethacked_arena::ActorId;
use nethacked_data::{create_monster_record, ItemKindId as K, MonsterSpeciesId as Pm};
use nethacked_sim::{ActionAst, GameEvent, SimulationWorld};
use nethacked_types::{
    Attack, AttackType, Buc, Coord, DamageType, Direction, DoorState, Locale, Tile, TrapType,
};

#[path = "support/gear.rs"]
mod gear;
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack.rs"]
mod pack;
#[path = "support/pack_hero.rs"]
#[allow(dead_code)]
mod pack_hero;
#[path = "support/walk.rs"]
mod walk;

fn east(dx: usize) -> Coord {
    Coord::new_unchecked(pack::HERE.x + dx, pack::HERE.y)
}

/// A monster of the species `pm` at `at`, which knows where the hero is.
fn spawn(w: &mut SimulationWorld, pm: Pm, at: Coord) -> ActorId {
    let mut rec = create_monster_record(pm, at, &mut w.rng.clone());
    (rec.mon.mux, rec.mon.muy) = (pack::HERE.x as i16, pack::HERE.y as i16);
    let id = w.arena.spawn_actor(rec);
    w.update_memory();
    id
}

type Scene = fn(&mut SimulationWorld, &mut Vec<GameEvent>);

/// The lines of the scene, with the option `on` or off.
fn told(scene: Scene, on: bool, locale: Locale) -> Vec<String> {
    let mut w = pack::hero();
    w.set_locale(locale);
    w.options.accessiblemsg = on;
    w.options.mention_walls = true;
    w.arena.actors[w.player_id].hp = 500;
    let mut events = Vec::new();
    scene(&mut w, &mut events);
    let door = events.iter().filter_map(|e| match e {
        GameEvent::DoorToggled { told, .. } => told.clone(),
        _ => None,
    });
    let mut lines = pack::lines(&events);
    lines.extend(door);
    lines
}

fn without_place(line: &str) -> &str {
    match line.starts_with('(') {
        true => line.split_once("): ").map_or(line, |(_, rest)| rest),
        false => line,
    }
}

/// With the option on the line `needle` has its place before it; no other
/// thing about the lines differs from the option off.
fn assert_placed(file: &str, scene: Scene, place: &str, needle: &str, locale: Locale) {
    let (on, off) = (told(scene, true, locale), told(scene, false, locale));
    let placed = |l: &String| l.starts_with(place) && l.contains(needle);
    assert!(on.iter().any(placed), "{file}: {needle}: {on:?}");
    let stripped: Vec<&str> = on.iter().map(|l| without_place(l)).collect();
    if file != "lock.c" {
        assert_eq!(stripped, off, "{file}");
    }
    assert!(!off.iter().any(|l| l.starts_with('(')), "{file}: {off:?}");
}

fn bites(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let jackal = spawn(w, Pm::JACKAL, east(1));
    for _ in 0..40 {
        w.mattacku(jackal, events);
    }
}

fn angers(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let gnome = spawn(w, Pm::GNOME, east(1));
    w.arena.actors[gnome].is_peaceful = true;
    w.setmangry(gnome, true, events);
}

fn flees(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let jackal = spawn(w, Pm::JACKAL, east(1));
    w.monflee(jackal, 0, true, true, events);
}

fn dresses(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let orc = spawn(w, Pm::HILL_ORC, east(1));
    gear::give(w, orc, K::ORCISH_HELM, Buc::Uncursed, 0);
    w.m_dowear(orc, false, events);
}

fn wields(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let orc = spawn(w, Pm::HILL_ORC, east(1));
    gear::give(w, orc, K::ORCISH_DAGGER, Buc::Uncursed, 0);
    w.arena.actors[orc].mon.weapon_check = 3; // C NEED_HTH_WEAPON
    w.mon_wield_item(orc, events);
}

fn drops(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let orc = spawn(w, Pm::HILL_ORC, east(1));
    let obj = gear::give(w, orc, K::ORCISH_DAGGER, Buc::Uncursed, 0);
    w.mdrop_obj(orc, obj, true, events);
}

fn falls_asleep(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    walk::set_trap(w, east(1), TrapType::SleepingGas);
    let jackal = spawn(w, Pm::JACKAL, east(1));
    w.mintrap(jackal, 0, events);
}

fn teleports(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let jackal = spawn(w, Pm::JACKAL, east(1));
    w.rloc(jackal, 0x02, events); // C RLOC_MSG
}

fn grows(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let dog = spawn(w, Pm::LITTLE_DOG, east(1));
    w.arena.actors[dog].level = 8;
    w.grow_up(dog, None, events);
}

fn tames(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let dog = spawn(w, Pm::LITTLE_DOG, east(1));
    w.tamedog(dog, None, true, events);
}

fn heals(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let orc = spawn(w, Pm::HILL_ORC, east(1));
    gear::give(w, orc, K::POT_FULL_HEALING, Buc::Uncursed, 0);
    (w.arena.actors[orc].hp, w.arena.actors[orc].max_hp) = (1, 40);
    assert!(w.find_defensive(orc, false));
    w.use_defensive(orc, events);
}

fn throws(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let orc = spawn(w, Pm::HILL_ORC, east(3));
    let dagger = gear::give(w, orc, K::ORCISH_DAGGER, Buc::Uncursed, 0);
    w.arena.items[dagger].quantity = 5;
    for _ in 0..20 {
        w.thrwmu(orc, events);
    }
}

fn chills(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let jackal = spawn(w, Pm::JACKAL, east(1));
    let blob = spawn(w, Pm::BROWN_MOLD, east(2));
    w.arena.actors[jackal].hp = 500;
    w.arena.actors[blob].hp = 500;
    for _ in 0..40 {
        w.mattackm(jackal, blob, events);
    }
}

fn searches(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    walk::set_trap(w, east(1), TrapType::Arrow);
    w.update_memory();
    for _ in 0..60 {
        events.extend(w.step_player_action(ActionAst::Search));
    }
}

fn walks_into_rock(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    w.level.set_tile(east(1), Tile::Stone);
    w.update_memory();
    events.extend(w.step_player_action(ActionAst::Move(Direction::East)));
}

fn opens_a_door(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let door = Tile::Door {
        state: DoorState::Closed,
        trapped: false,
    };
    w.level.set_tile(east(1), door);
    w.update_memory();
    for _ in 0..30 {
        events.extend(w.step_player_action(ActionAst::Move(Direction::East)));
        if events
            .iter()
            .any(|e| matches!(e, GameEvent::DoorToggled { .. }))
        {
            return;
        }
    }
}

fn breathes_fire_at_her(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    // a monster's ray from the east, C ZT_BREATH(ZT_FIRE)
    w.dobuzz(-21, 6, east(3), -1, 0, true, false, false, events);
}

fn leashed_pet_turns_on_her(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let dog = spawn(w, Pm::LITTLE_DOG, east(1));
    w.arena.actors[dog].mon.mleashed = true;
    w.arena.actors[dog].tameness = 1;
    w.abuse_dog(dog, events);
}

fn curses(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let shaman = spawn(w, Pm::KOBOLD_SHAMAN, east(1));
    w.arena.actors[shaman].is_cancelled = true;
    let spell = Attack {
        at: AttackType::Magic,
        ad: DamageType::Spell,
        n: 0,
        d: 0,
    };
    for _ in 0..10 {
        w.castmu(shaman, &spell, true, true, events);
    }
}

fn pet_eats(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let dog = spawn(w, Pm::LITTLE_DOG, east(1));
    w.tamedog(dog, None, false, events);
    let food = pack::floor(w, K::TRIPE_RATION, 1, east(1));
    w.dog_eat(dog, food, east(1), false, true, events);
}

// C: pline.c pline_mon, pline_dir, set_msg_xy, vpline (a11y.accessiblemsg)
#[test]
fn every_file_says_where_only_with_accessiblemsg() {
    let cases: [(&str, Scene, &str, &str); 19] = [
        ("mhitu.c", bites, "(east): ", "bites"),
        ("mon.c", angers, "(east): ", "gets angry"),
        ("monmove.c", flees, "(east): ", "turns to flee"),
        ("worn.c", dresses, "(east): ", "puts on"),
        ("weapon.c", wields, "(east): ", "wields"),
        ("steal.c", drops, "(east): ", "drops"),
        ("trap.c", falls_asleep, "(east): ", "falls asleep"),
        ("teleport.c", teleports, "(", "jackal"),
        ("makemon.c", grows, "(east): ", "grows up"),
        ("dog.c", tames, "(east): ", "little dog"),
        ("muse.c", heals, "(east): ", "looks"),
        ("mthrowu.c", throws, "(3east): ", "throws"),
        ("uhitm.c, mhitm.c", chills, "(east): ", "cold"),
        ("detect.c", searches, "(east): ", "You find"),
        ("hack.c", walks_into_rock, "(east): ", "solid stone"),
        ("lock.c", opens_a_door, "(east): ", "door opens"),
        ("apply.c", leashed_pet_turns_on_her, "(east): ", "leash"),
        ("mcastu.c", curses, "(east): ", "points"),
        ("dogmove.c", pet_eats, "(east): ", "eats"),
    ];
    for (file, scene, place, needle) in cases {
        assert_placed(file, scene, place, needle, Locale::En);
    }
    assert_placed(
        "zap.c",
        breathes_fire_at_her,
        "(east): ",
        "hits you",
        Locale::En,
    );
    assert_placed("mhitu.c", bites, "(", "кусає", Locale::Uk);
}

fn spits_out(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let rust = spawn(w, Pm::RUST_MONSTER, east(1));
    w.tamedog(rust, None, false, events);
    let food = pack::floor(w, K::LONG_SWORD, 1, east(1));
    w.arena.items[food].proofed = true;
    w.options.verbose = true;
    w.dog_eat(rust, food, east(1), false, true, events);
}

fn stands_in_fire(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    walk::set_trap(w, east(1), TrapType::Fire);
    let ant = spawn(w, Pm::FIRE_ANT, east(1));
    w.arena.actors[ant].hp = 200;
    w.mintrap(ant, 0, events);
}

fn reaches_for_her_leg(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) {
    let rat = spawn(w, Pm::SEWER_RAT, east(1));
    w.hero_props
        .get_mut(nethacked_data::Prop::Levitation)
        .intrinsic = 1 << 26; // C FROMOUTSIDE
    let bite = Attack {
        at: AttackType::Bite,
        ad: DamageType::Legs,
        n: 1,
        d: 4,
    };
    w.mhitm_ad_legs(rat, &bite, w.player_id, &mut Default::default(), events);
}

// C: dogmove.c dog_eat (311), trap.c trapeffect_fire_trap (1761), uhitm.c mhitm_ad_legs (4451): plain `pline`
#[test]
fn a_line_c_says_plainly_has_no_place() {
    let cases: [(&str, Scene, &str); 3] = [
        ("dogmove.c", spits_out, "in disgust"),
        ("trap.c", stands_in_fire, "is uninjured"),
        ("uhitm.c", reaches_for_her_leg, "tries to reach your"),
    ];
    for (file, scene, needle) in cases {
        let on = told(scene, true, Locale::En);
        let line = on.iter().find(|l| l.contains(needle));
        let line = line.unwrap_or_else(|| panic!("{file}: {needle}: {on:?}"));
        assert!(!line.starts_with('('), "{file}: {line}");
    }
}

// C: cmd.c dolookaround, lookaround_known_room (pline_xy with a11y forced)
#[test]
fn the_look_around_says_where_each_thing_is() {
    let mut w = pack::hero();
    w.options.mention_map = true;
    pack::floor(&mut w, K::APPLE, 1, east(2));
    w.update_memory();
    let said = pack::lines(&w.start_session(0));
    assert!(said.iter().any(|l| l == "(2east): an apple."), "{said:?}");
}
