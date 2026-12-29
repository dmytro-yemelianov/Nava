//! `^A` asks what C asks again: a confirmation, a line of text and a square, but not a key
//! that C records (the last review before v0.18.0, Y4).

use nethacked_arena::{ItemId, ItemLocation};
use nethacked_core::engraving::EngravingMedium;
use nethacked_core::Reply;
use nethacked_data::{create_monster_record, ItemKindId as K, MonsterSpeciesId as M};
use nethacked_sim::options::{PlayMode, PARANOID_CONFIRM};
use nethacked_sim::{ActionAst, Buc, Coord, Direction, SimulationWorld, Tile};

use crate::m8b_gate1_pack_tests::{answer, asked, known, text};
use crate::y1_form_tests::pack_hero;
use pack_hero::{act, hero, index};

const HERE: Coord = Coord::new_unchecked(10, 5);
const SURE: &str = "Are you sure you want to pray?";

fn again(w: &mut SimulationWorld) -> String {
    act(w, ActionAst::Repeat);
    asked(w)
}

/// The turns until she can act.
fn wait(w: &mut SimulationWorld) {
    while w.hero.afflictions.transient.helpless > 0 {
        act(w, ActionAst::Wait);
    }
}

// GR37-1. C: pray.c dopray; cmd.c paranoid_query
#[test]
fn a_repeated_prayer_is_confirmed_again() {
    let mut w = hero();
    act(&mut w, ActionAst::Pray);
    wait(&mut w);
    let (turn, patience) = (w.scheduler.turn, w.gods.ublesscnt);
    for reply in [Reply::No, Reply::Quit] {
        assert_eq!(again(&mut w), SURE);
        answer(&mut w, reply);
        assert_eq!((w.scheduler.turn, asked(&w)), (turn, String::new()));
    }
    w.options.paranoid_confirmation |= PARANOID_CONFIRM;
    assert_eq!(again(&mut w), format!("{SURE} [yes|no]"));
    text(&mut w, "yes");
    wait(&mut w);
    assert!(w.scheduler.turn > turn);
    assert_ne!(w.gods.ublesscnt, patience);
}

// GR37-1. C: pray.c dopray, which hides both of its answers from `^A`
#[test]
fn the_gods_are_forced_only_by_a_new_answer() {
    let mut w = hero();
    w.play_mode = PlayMode::Debug;
    act(&mut w, ActionAst::Pray);
    assert_eq!(asked(&w), "Force the gods to be pleased?");
    answer(&mut w, Reply::Yes);
    wait(&mut w);
    assert_eq!(again(&mut w), SURE);
    answer(&mut w, Reply::Yes);
    assert_eq!(asked(&w), "Force the gods to be pleased?");
}

// GR37-1. C: uhitm.c attack_checks
#[test]
fn a_repeated_kick_at_a_peaceful_one_is_confirmed_again() {
    let mut w = hero();
    let next = Coord::new_unchecked(9, 5);
    let gnome = create_monster_record(M::GNOME, next, &mut w.rng.clone());
    let gnome = w.arena.spawn_actor(gnome);
    let calm = |w: &mut SimulationWorld| {
        let gnome = &mut w.arena.actors[gnome];
        (gnome.is_peaceful, gnome.hp, gnome.max_hp) = (true, 500, 500);
    };
    calm(&mut w);
    w.vision_recalc();
    let really = "Really attack the gnome?";
    act(&mut w, ActionAst::Kick(next));
    assert_eq!(asked(&w), really);
    answer(&mut w, Reply::Quit);
    assert_eq!(again(&mut w), really, "Escape is a no, the command stays");
    answer(&mut w, Reply::Yes);
    calm(&mut w);
    assert_eq!(again(&mut w), really);
}

// GR37-2. C: cmd.c dotravel; getpos.c getpos
#[test]
fn a_repeated_travel_asks_for_the_square() {
    let mut w = hero();
    let (first, second) = (Coord::new_unchecked(12, 5), Coord::new_unchecked(8, 5));
    act(&mut w, ActionAst::Travel(first));
    assert_eq!(w.hero_coord(), first);
    act(&mut w, ActionAst::Travel(HERE));
    assert_eq!(again(&mut w), "Where do you want to travel to?");
    answer(&mut w, Reply::Quit);
    assert_eq!(w.hero_coord(), HERE);
    assert_eq!(again(&mut w), "Where do you want to travel to?");
    answer(&mut w, Reply::Position(second));
    assert_eq!((w.hero_coord(), asked(&w)), (second, String::new()));
    assert_eq!(again(&mut w), "Where do you want to travel to?");
}

// GR37-2. C: engrave.c doengrave: getlin for the text, yn_function whether to add
#[test]
fn a_repeated_engraving_asks_for_the_text_and_keeps_the_yes() {
    let mut w = hero();
    let written = |w: &SimulationWorld| w.level.get_engraving(HERE).map(|e| e.text.clone());
    let write = ActionAst::Engrave {
        text: "ab".into(),
        medium: EngravingMedium::Dust,
    };
    act(&mut w, write.clone());
    act(&mut w, write);
    assert_eq!(asked(&w), "Do you want to add to the current engraving?");
    answer(&mut w, Reply::Yes);
    let before = written(&w).unwrap();
    let prompt = "What do you want to add to the writing in the dust here?";
    assert_eq!(again(&mut w), prompt);
    let after = crate::m8b_gate1_pack_tests::loaded(&w);
    text(&mut w, "xyz");
    assert_eq!(asked(&w), "");
    let now = written(&w).unwrap();
    assert_eq!(now.len(), before.len() + 3, "{now}");
    // the queue is not saved, the question is: the yes was replayed before it
    let mut w = after;
    text(&mut w, "xyz");
    assert_eq!(written(&w).unwrap().len(), before.len() + 3);
}

// C: windows.c getlin, cmdq_pop
#[test]
fn a_repeated_engraving_that_is_not_asked_to_add_writes_the_key() {
    let mut w = hero();
    let write = ActionAst::Engrave {
        text: "ab".into(),
        medium: EngravingMedium::Dust,
    };
    act(&mut w, write.clone());
    act(&mut w, write);
    answer(&mut w, Reply::No);
    w.level.engravings.clear();
    again(&mut w);
    assert_eq!(asked(&w), "");
    let now = w.level.get_engraving(HERE).map(|e| e.text.len());
    assert_eq!(now, Some(1), "the n of the question that was not asked");
}

// GR37-2. C: do_name.c do_oname, docall
#[test]
fn a_repeated_name_is_asked_for() {
    let mut w = hero();
    let dagger = known(&mut w, K::DAGGER, Buc::Uncursed, 0);
    let name = ActionAst::NameItem {
        item: index(&w, dagger),
        name: "Tooth".into(),
    };
    act(&mut w, name);
    let asks = "What do you want to name this dagger named Tooth?";
    assert_eq!(again(&mut w), asks);
    answer(&mut w, Reply::Quit);
    let called = |w: &SimulationWorld| w.arena.items[dagger].obj.oname.clone();
    assert_eq!(called(&w).as_deref(), Some("Tooth"));
    again(&mut w);
    text(&mut w, "Claw");
    assert_eq!(called(&w).as_deref(), Some("Claw"));
}

fn zap(w: &SimulationWorld, wand: ItemId, dir: Direction) -> ActionAst {
    ActionAst::ZapSelectedWand {
        item_index: index(w, wand) as u32,
        expected_item: None,
        dir,
        energy: 0,
    }
}

// GR37-3. C: invent.c getobj, by the letter
#[test]
fn a_repeated_zap_finds_its_wand_by_the_letter_and_keeps_the_way() {
    let mut w = hero();
    let dagger = known(&mut w, K::DAGGER, Buc::Uncursed, 0);
    let digging = known(&mut w, K::WAN_DIGGING, Buc::Uncursed, 5);
    let other = known(&mut w, K::WAN_STRIKING, Buc::Uncursed, 5);
    for (id, letter) in [(dagger, 'x'), (digging, 'y'), (other, 'z')] {
        w.arena.items[id].obj.invlet = letter;
    }
    let charges = |w: &SimulationWorld| {
        (
            w.arena.items[digging].enchantment,
            w.arena.items[other].enchantment,
        )
    };
    let action = zap(&w, digging, Direction::West);
    act(&mut w, action);
    assert_eq!(charges(&w), (4, 5));
    w.arena.items[dagger].location = ItemLocation::Floor(HERE);
    assert_eq!(again(&mut w), "");
    assert_eq!(charges(&w), (3, 5));
    assert_eq!(*w.level.get_tile(Coord::new_unchecked(13, 5)), Tile::Stone);
}

// GR37-2: a way (getdir) and a thing (getobj) are keys that C records. C: cmd.c getdir;
// invent.c getobj
#[test]
fn the_keys_of_a_way_and_of_a_thing_are_repeated() {
    let mut w = hero();
    let scrolls = known(&mut w, K::SCR_CHARGING, Buc::Uncursed, 0);
    let wand = known(&mut w, K::WAN_DIGGING, Buc::Uncursed, 0);
    let mirror = known(&mut w, K::MIRROR, Buc::Uncursed, 0);
    w.arena.items[scrolls].quantity = 2;
    for (id, letter) in [(scrolls, 'x'), (wand, 'y'), (mirror, 'z')] {
        w.arena.items[id].obj.invlet = letter;
    }
    let read = ActionAst::Read(index(&w, scrolls));
    act(&mut w, read);
    assert!(asked(&w).starts_with("What do you want to charge?"));
    text(&mut w, "y");
    let charged = w.arena.items[wand].enchantment;
    assert_eq!(again(&mut w), "");
    assert!(w.arena.items[wand].enchantment > charged);

    let look = ActionAst::Apply(index(&w, mirror));
    act(&mut w, look);
    assert_eq!(asked(&w), "In what direction?");
    text(&mut w, "h");
    let turn = w.scheduler.turn;
    assert_eq!(again(&mut w), "");
    assert!(w.scheduler.turn > turn);
}

// F119. C: do_name.c do_mgivenname: `^A` queues the `C` and the `m` of its menu; getpos
// and getlin ask anew
#[test]
fn a_repeated_naming_asks_for_the_monster_and_its_name() {
    let mut w = hero();
    let [first, second] = [9, 11].map(|x| {
        let at = Coord::new_unchecked(x, 5);
        let gnome = create_monster_record(M::GNOME, at, &mut w.rng.clone());
        w.arena.spawn_actor(gnome)
    });
    w.vision_recalc();
    let (turn, rng) = (w.scheduler.turn, w.rng.clone());
    let at = w.arena.actors[first].coord;
    let name = "Ann".to_string();
    act(&mut w, ActionAst::NameMonster { at, name });
    assert_eq!(w.arena.actors[first].mon.mgivenname.as_deref(), Some("Ann"));
    let where_to = "Move cursor to the monster you want to name:";
    assert_eq!(again(&mut w), where_to);
    let at = w.arena.actors[second].coord;
    answer(&mut w, Reply::Position(at));
    assert_eq!(asked(&w), "What do you want to call the gnome?");
    text(&mut w, "Bob");
    assert_eq!(
        w.arena.actors[second].mon.mgivenname.as_deref(),
        Some("Bob")
    );
    assert_eq!(w.scheduler.turn, turn);
    assert_eq!(w.rng, rng);
}

// F119: C asks both outside a turn, so neither takes time or draws. C: dungeon.c
// query_annotation; o_init.c choose_disco_sort
#[test]
fn a_levels_name_and_the_order_of_discoveries_are_actions() {
    let mut w = hero();
    let (turn, rng) = (w.scheduler.turn, w.rng.clone());
    act(&mut w, ActionAst::SortDiscoveries('a'));
    assert_eq!(w.options.discosort, 'a');
    let here = w.u_uz();
    let (dnum, dlevel) = (here.dnum, here.dlevel);
    act(&mut w, ActionAst::AnnotateLevel { dnum, dlevel });
    assert_eq!(asked(&w), "What do you want to call this dungeon level?");
    text(&mut w, "home");
    let rows = w.overview_rows(-1, 0);
    assert!(rows.iter().any(|r| r.text.contains("home")));
    assert_eq!((w.scheduler.turn, &w.rng), (turn, &rng));
}
