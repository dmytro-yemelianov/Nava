//! The repairs of M8b's gate 1 in the lane of the pack: the commands of an object's menu,
//! the queue behind a question, `f`, `^A` and the start with `reroll` (Y1).

use nethacked_arena::{CorpseSpecies, ItemId, ItemLocation};
use nethacked_core::Reply;
use nethacked_data::props::intrinsic::FROMOUTSIDE;
use nethacked_data::ruleset::{Ruleset, RulesetRef};
use nethacked_data::{
    CharacterConfig, ItemKindId as K, MonsterSpeciesId as M, PetType, Prop, WornMask,
};
use nethacked_sim::cmdq::{Canned, Cq, Queued};
use nethacked_sim::world::Stream;
use nethacked_sim::{ActionAst, Buc, Coord, Direction, SimulationWorld, Tile};
use nethacked_types::Alignment;

use crate::y1_form_tests::{in_form, pack_hero};
use pack_hero::{act, carry_spe, hero, index, lines, new_object};

const HERE: Coord = Coord::new_unchecked(10, 5);

pub(crate) fn answer(w: &mut SimulationWorld, reply: Reply) -> Vec<String> {
    act(w, ActionAst::Answer(reply))
}

pub(crate) fn text(w: &mut SimulationWorld, line: &str) -> Vec<String> {
    answer(w, Reply::Text(line.into()))
}

/// The prompt of the question that waits; empty if there is none.
pub(crate) fn asked(w: &SimulationWorld) -> String {
    w.pending_question().map_or_else(String::new, |q| q.text)
}

/// Picks the row that has `word`, or `count` of it.
fn pick(w: &mut SimulationWorld, word: &str, count: u32) -> Vec<String> {
    let rows = w.pending_question().expect("a menu").rows;
    let row = rows.iter().position(|r| r.text.contains(word));
    let row = row.unwrap_or_else(|| panic!("{word}: {rows:?}"));
    answer(w, Reply::Picks(vec![(row, count)]))
}

fn deed(w: &mut SimulationWorld, id: ItemId, word: &str) -> Vec<String> {
    act(w, ActionAst::ItemMenu(index(w, id)));
    pick(w, word, 0)
}

pub(crate) fn known(w: &mut SimulationWorld, kind: K, buc: Buc, spe: i8) -> ItemId {
    let id = carry_spe(w, kind, buc, spe);
    w.set_oc_name_known(kind, true);
    w.arena.items[id].obj.bknown = true;
    id
}

pub(crate) fn loaded(w: &SimulationWorld) -> SimulationWorld {
    serde_json::from_str(&serde_json::to_string(w).unwrap()).unwrap()
}

// GR36-1. C: iactions.c itemactions_pushkeys; zap.c dozap
#[test]
fn a_zap_from_the_menu_that_gets_no_direction_is_a_zap() {
    for (reply, strange) in [(Reply::Quit, false), (Reply::Text("%".into()), true)] {
        let mut w = hero();
        w.set_option("!cmdassist");
        let wand = known(&mut w, K::WAN_STRIKING, Buc::Cursed, 1);
        let mut twin = w.clone();
        let expected = act(&mut twin, ActionAst::ZapNowhere { item_index: 0 });
        deed(&mut w, wand, "Zap this wand");
        assert_eq!(asked(&w), "In what direction?");
        let turn = w.scheduler.turn;
        let mut said = answer(&mut w, reply);
        if strange {
            assert_eq!(said.remove(0), "What a strange direction!");
        }
        assert_eq!(said, expected);
        assert!(said[0].contains("glows and fades"), "{said:?}");
        assert_eq!(w.arena.items[wand].enchantment, 0);
        assert_eq!(
            (w.scheduler.turn, twin.scheduler.turn),
            (turn + 1, turn + 1)
        );
        assert_eq!(w.rng, twin.rng, "the backfire's draw");
    }
}

// GR36-2. C: iactions.c itemactions_pushkeys (IA_WEAR_OBJ); do_wear.c dowear
#[test]
fn a_form_without_hands_puts_nothing_on_from_the_menu() {
    for (kind, word) in [
        (K::AMULET_OF_LIFE_SAVING, "Put this amulet on"),
        (K::RIN_ADORNMENT, "Put this ring on"),
        (K::LENSES, "Put these lenses on"),
    ] {
        let mut w = in_form(M::JACKAL, (38, 40));
        let obj = known(&mut w, kind, Buc::Uncursed, 0);
        let turn = w.scheduler.turn;
        assert_eq!(deed(&mut w, obj, word), ["Don't even bother."], "{kind:?}");
        assert_eq!(asked(&w), "");
        assert_eq!(w.worn().owornmask(obj), WornMask(0));
        assert_eq!(w.scheduler.turn, turn);
    }
    // her own form is asked for the hand, and wears it
    let mut w = hero();
    let ring = known(&mut w, K::RIN_ADORNMENT, Buc::Uncursed, 0);
    deed(&mut w, ring, "Put this ring on");
    assert!(asked(&w).starts_with("Which ring-finger"), "{}", asked(&w));
    text(&mut w, "l");
    assert_eq!(w.worn().owornmask(ring), WornMask::W_RINGL);
}

// GR36-3. C: invent.c adjust_split
#[test]
fn the_menu_splits_a_welded_stack_and_cursed_loadstones() {
    for (kind, wields) in [(K::DAGGER, true), (K::LOADSTONE, false)] {
        for (letter, left) in [("z", 3), ("\u{1b}", 5)] {
            let mut w = hero();
            let stack = carry_spe(&mut w, kind, Buc::Cursed, 0);
            w.arena.items[stack].quantity = 5;
            if wields {
                w.setworn(Some(stack), WornMask::W_WEP);
            }
            deed(&mut w, stack, "splitting");
            text(&mut w, "2");
            text(&mut w, letter);
            assert_eq!(w.arena.items[stack].quantity, left, "{kind:?} {letter:?}");
            let z = w.invent().into_iter().find(|&o| w.inv_letter(o) == 'z');
            let part = z.map(|o| w.arena.items[o].quantity);
            assert_eq!(part, (left == 3).then_some(2));
            assert_eq!(w.uwep() == Some(stack), wields);
            assert_ne!(w.inv_letter(stack), 'z');
            assert!(!w.arena.items[stack].obj.bknown, "C learns nothing");
        }
    }
}

// GR36-5. C: invent.c display_minventory
#[test]
fn belongings_stand_under_headings_without_sortpack_too() {
    let mut w = hero();
    let at = Coord::new_unchecked(11, 5);
    w.spawn_monster_by_name("soldier", at);
    let mon = w
        .arena
        .actors
        .iter()
        .find(|(_, a)| a.coord == at)
        .unwrap()
        .0;
    for id in w.minvent(mon) {
        w.arena.items[id].location = ItemLocation::Limbo;
    }
    for kind in [K::APPLE, K::DAGGER, K::ORANGE, K::SHORT_SWORD] {
        new_object(&mut w, kind, ItemLocation::CarriedBy(mon), Buc::Uncursed, 0);
    }
    let with = w.clone().minventory_lines(mon);
    assert!(
        with.iter().any(|l| l == "Weapons") && with.len() == 6,
        "{with:?}"
    );
    w.set_option("!sortpack");
    let without = w.minventory_lines(mon);
    let heads = |lines: &[String]| -> Vec<usize> {
        let head = |l: &&str| lines.iter().position(|line| line == l);
        ["Weapons", "Comestibles"].iter().filter_map(head).collect()
    };
    assert_eq!(heads(&without), [0, 3], "{without:?}");
}

// GR36-6. C: cmd.c act_on_act; pray.c dosacrifice; eat.c floorfood
#[test]
fn the_menu_of_the_square_offers_the_corpse_on_the_altar() {
    let mut w = hero();
    w.level.set_tile(
        HERE,
        Tile::Altar {
            align: Alignment::Neutral,
            shrine: false,
            sanctum: false,
        },
    );
    let corpse = new_object(
        &mut w,
        K::CORPSE,
        ItemLocation::Floor(HERE),
        Buc::Uncursed,
        0,
    );
    w.arena.items[corpse].corpse_species = Some(CorpseSpecies::Vanilla(
        nethacked_data::MonsterSpeciesId::JACKAL,
    ));
    let sacrifice = |w: &mut SimulationWorld| {
        act(w, ActionAst::HereMenu);
        pick(w, "Sacrifice something", 0)
    };
    let mut confused = w.clone();
    sacrifice(&mut w);
    assert_eq!(asked(&w), "There is a jackal corpse here; sacrifice it?");
    answer(&mut w, Reply::Yes);
    assert!(!w.arena.items.contains_key(corpse), "it is burnt");
    confused.make_confused(20, false, &mut Vec::new());
    let said = sacrifice(&mut confused);
    assert_eq!(said, ["You are too impaired to perform the rite."]);
    assert_eq!(asked(&confused), "");
}

fn on_an_altar() -> SimulationWorld {
    let mut w = hero();
    w.level.set_tile(
        HERE,
        Tile::Altar {
            align: Alignment::Neutral,
            shrine: false,
            sanctum: false,
        },
    );
    w
}

fn corpse(w: &mut SimulationWorld, kind: &str, at: ItemLocation) -> ItemId {
    let id = new_object(w, K::CORPSE, at, Buc::Uncursed, 0);
    w.arena.items[id].corpse_species = Some(CorpseSpecies::Vanilla(
        nethacked_data::MonsterSpeciesId::from_c_name(kind).expect("a C species"),
    ));
    w.arena.items[id].obj.invlet = 'x';
    id
}

// GR37-4. C: cmd.c act_on_act; pray.c dosacrifice; eat.c floorfood, its getobj
#[test]
fn the_menu_of_the_square_offers_the_corpse_of_the_pack() {
    let mut w = on_an_altar();
    let pack = ItemLocation::CarriedBy(w.player_id);
    let jackal = corpse(&mut w, "JACKAL", pack);
    let newt = corpse(&mut w, "NEWT", ItemLocation::Floor(HERE));
    let turn = w.scheduler.turn;
    act(&mut w, ActionAst::HereMenu);
    pick(&mut w, "Sacrifice something", 0);
    assert_eq!(asked(&w), "There is a newt corpse here; sacrifice it?");
    answer(&mut w, Reply::No);
    let what = "What do you want to sacrifice? [x or ?*]";
    assert_eq!(asked(&w), what);

    let mut left = loaded(&w);
    answer(&mut left, Reply::Quit);
    assert_eq!((asked(&left), left.scheduler.turn), (String::new(), turn));
    assert_eq!(left.moveloop.queue.peek(Cq::Canned), None);
    assert!(left.arena.items.contains_key(jackal));

    text(&mut w, "x");
    assert!(!w.arena.items.contains_key(jackal), "it is burnt");
    assert!(w.arena.items.contains_key(newt));
    assert!(w.scheduler.turn > turn);
}

// GR37-4. C: eat.c floorfood: "You can't sacrifice that!" takes no time
#[test]
fn an_empty_altar_asks_the_pack_at_once() {
    let mut w = on_an_altar();
    let pack = ItemLocation::CarriedBy(w.player_id);
    act(&mut w, ActionAst::OfferHere);
    assert_eq!(asked(&w), "");
    corpse(&mut w, "JACKAL", pack);
    let apple = carry_spe(&mut w, K::APPLE, Buc::Uncursed, 0);
    w.arena.items[apple].obj.invlet = 'y';
    let turn = w.scheduler.turn;
    act(&mut w, ActionAst::HereMenu);
    pick(&mut w, "Sacrifice something", 0);
    assert!(asked(&w).starts_with("What do you want to sacrifice?"));
    assert_eq!(text(&mut w, "y"), ["You can't sacrifice that!"]);
    assert_eq!((asked(&w), w.scheduler.turn), (String::new(), turn));
}

// GR36-7. C clears its queues in save.c, but cannot save inside a question
#[test]
fn a_command_that_asks_goes_on_after_a_load() {
    let mut w = hero();
    let wand = known(&mut w, K::WAN_DIGGING, Buc::Uncursed, 3);
    deed(&mut w, wand, "Zap this wand");
    let mut w = loaded(&w);
    text(&mut w, "h");
    assert_eq!(w.arena.items[wand].enchantment, 2);
    assert_ne!(*w.level.get_tile(Coord::new_unchecked(7, 5)), Tile::Stone);

    deed(&mut w, wand, "Name this");
    let mut w = loaded(&w);
    text(&mut w, "Spade");
    assert_eq!(w.arena.items[wand].obj.oname.as_deref(), Some("Spade"));

    let dagger = known(&mut w, K::DAGGER, Buc::Uncursed, 0);
    w.cmdq_add(Cq::Canned, Queued::Command(Canned::Throw));
    w.cmdq_add(Cq::Canned, Queued::UserInput);
    // C: cmd.c getdir: a throw at a square far off goes the way it lies
    w.cmdq_add(
        Cq::Canned,
        Queued::Dir {
            dx: 3,
            dy: 0,
            dz: 0,
        },
    );
    w.step_player_action(ActionAst::Search);
    let mut w = loaded(&w);
    pick(&mut w, "dagger", 0);
    assert_eq!(asked(&w), "", "its way was queued");
    let ItemLocation::Floor(at) = w.arena.items[dagger].location else {
        panic!("not thrown");
    };
    assert!(at.x > HERE.x && at.y == HERE.y, "{at:?}");

    // the answer behind the object: "Dip it into the fountain?"
    w.level.set_tile(
        HERE,
        Tile::Fountain {
            looted: false,
            warned: false,
            blessed: false,
        },
    );
    act(&mut w, ActionAst::HereMenu);
    pick(&mut w, "Dip something", 0);
    let mut w = loaded(&w);
    pick(&mut w, "wand", 0);
    assert_eq!(asked(&w), "", "the queue has the yes");
}

// GR36-8. C: cmd.c do_repeat, whose rhack ends before the queued command asks
#[test]
fn a_command_of_a_repeated_menu_gets_its_answer() {
    let mut w = hero();
    let wand = known(&mut w, K::WAN_DIGGING, Buc::Uncursed, 3);
    deed(&mut w, wand, "Look up information");
    while w.pending_question().is_some() {
        answer(&mut w, Reply::No);
    }
    act(&mut w, ActionAst::Repeat);
    pick(&mut w, "Zap this wand", 0);
    assert_eq!(asked(&w), "In what direction?");
    text(&mut w, "h");
    assert_ne!(*w.level.get_tile(Coord::new_unchecked(7, 5)), Tile::Stone);
    assert_eq!(*w.level.get_tile(Coord::new_unchecked(13, 5)), Tile::Stone);
    // C's repeat queue has the zap now, not the menu
    act(&mut w, ActionAst::Repeat);
    assert_eq!(w.arena.items[wand].enchantment, 1);
}

// GR36-9. C: allmain.c moveloop_core; cmd.c do_repeat
#[test]
fn a_teleport_of_her_own_ends_what_is_repeated() {
    for by_repeat in [false, true] {
        let mut w = hero();
        w.set_intrinsic(Prop::Teleport, FROMOUTSIDE);
        w.step_player_action(ActionAst::Search);
        let mut turns = 0;
        while w.hero_coord() == HERE {
            w.step_player_action(match by_repeat {
                true => ActionAst::Repeat,
                false => ActionAst::Search,
            });
            turns += 1;
            assert!(turns < 5000);
        }
        let turn = w.scheduler.turn;
        let said = act(&mut w, ActionAst::Repeat);
        assert_eq!(said, ["There is no command available to repeat."]);
        assert_eq!(w.scheduler.turn, turn);
    }
}

// GR36-10. C: do.c dodrop; dothrow.c dothrow, throw_ok: gold is an object of the pack
#[test]
fn gold_is_among_the_things_to_drop_and_to_throw() {
    for (cmd, count, left) in [
        (Canned::Drop, 0, 0),
        (Canned::Drop, 20, 30),
        (Canned::Throw, 5, 45),
    ] {
        let mut w = hero();
        w.player_gold = 50;
        w.cmdq_add(Cq::Canned, Queued::Command(cmd));
        w.cmdq_add(Cq::Canned, Queued::UserInput);
        if cmd == Canned::Throw {
            w.cmdq_add(
                Cq::Canned,
                Queued::Dir {
                    dx: 1,
                    dy: 0,
                    dz: 0,
                },
            );
        }
        w.step_player_action(ActionAst::Search);
        let q = w.pending_question().expect("what to drop");
        assert!(q.text.ends_with("? [$ or ?*]"), "{}", q.text);
        assert_eq!((q.rows.len(), q.rows[0].letter), (1, '$'));
        pick(&mut w, "gold piece", count);
        assert_eq!(w.player_gold, left, "{cmd:?} {count}");
        assert_eq!(asked(&w), "");
    }
    // and beside the rest, with a count of a stack
    let mut w = hero();
    w.player_gold = 50;
    let darts = known(&mut w, K::DART, Buc::Uncursed, 0);
    w.arena.items[darts].quantity = 7;
    // the menu of the square asks for the types first
    let mut by_type = w.clone();
    act(&mut by_type, ActionAst::HereMenu);
    pick(&mut by_type, "Drop items", 0);
    assert_eq!(asked(&by_type), "Drop what type of items?");
    w.cmdq_add(Cq::Canned, Queued::Command(Canned::Drop));
    w.cmdq_add(Cq::Canned, Queued::UserInput);
    w.step_player_action(ActionAst::Search);
    assert_eq!(w.pending_question().unwrap().rows.len(), 2);
    let mut thrown = w.clone();
    pick(&mut w, "dart", 3);
    assert_eq!((w.arena.items[darts].quantity, w.player_gold), (4, 50));
    // but only gold is thrown by the count
    answer(&mut thrown, Reply::Quit);
    thrown.cmdq_add(Cq::Canned, Queued::Command(Canned::Throw));
    thrown.cmdq_add(Cq::Canned, Queued::UserInput);
    thrown.step_player_action(ActionAst::Search);
    let said = pick(&mut thrown, "dart", 3);
    assert_eq!(said, ["You can only throw one at a time."]);
    assert!(asked(&thrown).starts_with("What do you want to throw? [$"));
}

/// A hero who wields a halberd in reach of a newt, with arrows, a bow and `autoquiver`.
fn halberdier() -> (SimulationWorld, [ItemId; 2]) {
    let mut w = hero();
    w.set_option("autoquiver");
    let halberd = known(&mut w, K::HALBERD, Buc::Uncursed, 0);
    let arrows = known(&mut w, K::ARROW, Buc::Uncursed, 0);
    w.arena.items[arrows].quantity = 6;
    known(&mut w, K::BOW, Buc::Uncursed, 0);
    w.setworn(Some(halberd), WornMask::W_WEP);
    w.spawn_monster_by_name("newt", Coord::new_unchecked(12, 5));
    (w, [halberd, arrows])
}

// GR36-12. C: dothrow.c dofire: the polearm is tested once the quiver is filled
#[test]
fn f_that_fills_the_quiver_applies_the_polearm() {
    let (w, [halberd, arrows]) = halberdier();
    // and so does the row of quivered arrows, which asks no way
    let mut quivered = w.clone();
    quivered.setworn(Some(arrows), WornMask::W_QUIVER);
    let said = deed(&mut quivered, arrows, "Throw one of these");
    assert_eq!(asked(&quivered), "");
    assert!(said.iter().any(|l| l.contains("the newt")), "{said:?}");
    let refill = ActionAst::FireRefill {
        item: arrows,
        count: 0,
        shotlimit: None,
        dir: None,
    };
    for action in [ActionAst::Fire(Direction::East), refill] {
        let mut w = w.clone();
        let turn = w.scheduler.turn;
        let said = act(&mut w, action);
        assert!(said[0].starts_with("You ready: "), "{said:?}");
        assert!(said[1..].iter().any(|l| l.contains("the newt")), "{said:?}");
        assert_eq!((w.uwep(), w.uquiver()), (Some(halberd), Some(arrows)));
        assert_eq!(w.arena.items[arrows].quantity, 6, "none is thrown");
        assert_eq!(w.scheduler.turn, turn + 1);
    }
}

// GR36-13. C: allmain.c moveloop_preamble, after newgame's reroll
#[test]
fn the_first_pickup_of_a_rerolled_hero_is_told() {
    let mut stream = Stream::from(7);
    let set = "reroll,autopickup,pickup_types:!,mention_decor";
    assert!(stream.start.set(set).accepted);
    let config = CharacterConfig {
        pettype: PetType::None,
        ..Default::default()
    };
    let (ruleset, of) = (Ruleset::vanilla(), RulesetRef::vanilla());
    let mut w = SimulationWorld::new_with_character_and_ruleset(stream, config, ruleset, of);
    let here = ItemLocation::Floor(w.hero_coord());
    let potion = new_object(&mut w, K::POT_WATER, here, Buc::Uncursed, 0);
    w.start_session(0);
    answer(&mut w, Reply::Quit);
    let said = answer(&mut w, Reply::No);
    assert!(w.invent().contains(&potion));
    let greeted = said.iter().position(|l| l.contains("welcome to NetHack!"));
    let taken = said
        .iter()
        .position(|l| l.contains(" - ") && l.contains("potion"));
    assert!(greeted.is_some() && greeted < taken, "{said:?}");
    assert!(
        lines(&w.start_session(0))
            .iter()
            .all(|l| !l.contains("potion")),
        "once"
    );
}
