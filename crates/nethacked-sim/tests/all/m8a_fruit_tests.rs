//! Card R2 of M8a: the named fruits, where the replayed scenes `r2-*` end or
//! compare no name.

use nethacked_data::{CharacterConfig, ItemKindId as K, MonsterSpeciesId as M};
use nethacked_i18n::Locale;
use nethacked_sim::wish::Parsed;
use nethacked_sim::{ActionAst, Buc, SimulationWorld};
use nethacked_types::Direction;

use crate::y1_form_tests::pack_hero::{carry_spe, hero, index, lines};
use walk::{at, spawn};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

fn started(fruit: &str) -> SimulationWorld {
    let config = CharacterConfig {
        fruit: fruit.into(),
        ..Default::default()
    };
    SimulationWorld::new_with_character(7, config)
}

// C: options.c optfn_fruit, initoptions_finish, fruitadd; bones.c sanitize_name
#[test]
fn a_new_game_cleans_the_fruit_she_typed() {
    let cut = "abcdefghijklmnopqrstuvwxyzabcde";
    for (typed, name) in [
        ("", "slime mold"),
        ("  ripe   kiwis ", "ripe kiwi"),
        ("kiwi,lime", "kiwi"),
        ("kiwi\u{1}lime", "kiwi.lime"),
        ("абрикос", "абрикос"),
        ("abcdefghijklmnopqrstuvwxyzabcdefgh", cut),
        // no food's name is known yet, but the other tests hold
        ("apples", "apple"),
        ("cursed apple", "candied cursed apple"),
        ("12", "candied 12"),
        ("7up", "7up"),
        ("tin of newt", "candied tin of newt"),
        ("tin of kiwi", "tin of kiwi"),
        ("large glob", "candied large glob"),
        ("newt egg", "candied newt egg"),
        ("kiwi egg", "kiwi egg"),
    ] {
        let w = started(typed);
        let fruits = &w.progress.history.fruits;
        assert_eq!(fruits.pl_fruit, name, "{typed:?}");
        let list: Vec<_> = fruits.list.iter().map(|f| (f.fid, &*f.name)).collect();
        assert_eq!((list, fruits.current), (vec![(1, name)], 1), "{typed:?}");
    }
}

// C: options.c optfn_fruit, fruitadd; objnam.c xname, readobjnam, reorder_fruit
#[test]
fn each_object_keeps_the_fruit_it_was_made_of() {
    let mut w = hero();
    let list = |w: &SimulationWorld| {
        let list = w.progress.history.fruits.list.iter();
        list.map(|f| (f.fid, f.name.clone())).collect::<Vec<_>>()
    };
    w.progress.history.fruits.made = false;
    w.set_option("fruit:kiwi");
    assert_eq!(list(&w), [(1, "kiwi".into())], "none was made yet");
    let kiwi = carry_spe(&mut w, K::SLIME_MOLD, Buc::Uncursed, 1);
    w.progress.history.fruits.made = true;
    w.set_option("fruit:apples");
    let apple = (2, "candied apple".to_string());
    assert_eq!(list(&w), [apple, (1, "kiwi".into())]);
    let candied = carry_spe(&mut w, K::SLIME_MOLD, Buc::Uncursed, 2);
    assert!(w.xname_observe(kiwi).ends_with("kiwi"));
    assert!(w.xname_observe(candied).ends_with("candied apple"));
    w.locale = Locale::Uk;
    assert!(w.xname_observe(kiwi).ends_with("kiwi"));

    let mut asked = |text: &str| match w.parse_wish_text(text, false) {
        Parsed::Type(d) => (d.typ, d.ftype, d.cnt),
        other => panic!("{text}: {other:?}"),
    };
    let mold = Some(K::SLIME_MOLD.obj_index());
    assert_eq!(asked("3 kiwis"), (mold, 1, 3));
    assert_eq!(asked("candied apple"), (mold, 2, 0));
    // back to the first: it takes no new id
    w.set_option("fruit:kiwis");
    assert_eq!(w.progress.history.fruits.current, 1);
    assert_eq!(list(&w).len(), 2);
    w.progress.history.fruits.reorder_fruit(true);
    assert_eq!(list(&w)[0].0, 1);
    w.progress.history.fruits.reorder_fruit(false);
    assert_eq!(list(&w)[0].0, 2);
}

// C: objnam.c fruit_from_name
#[test]
fn a_name_finds_the_longest_fruit_it_starts_with() {
    let mut w = started("kiwi");
    for name in ["kiwi pie", "Berry"] {
        w.progress.history.fruits.made = true;
        w.set_option(&format!("fruit:{name}"));
    }
    let fruits = &w.progress.history.fruits;
    assert_eq!(fruits.list.len(), 2, "a kiwi pie is a kiwi");
    let find = |name: &str, exact| fruits.from_name(name, exact).map(|f| f.name.clone());
    assert_eq!(find("kiwi pie", false), Some("kiwi".into()));
    assert_eq!(find("kiwi pie", true), None);
    assert_eq!(find("kiwis", true), Some("kiwi".into()));
    assert_eq!(find("Berries old", false), Some("Berry".into()));
    assert_eq!(find("berry", false), None);
}

// C: objnam.c doname_base, the
#[test]
fn a_capitalized_fruit_is_no_proper_name() {
    for (fruit, one) in [
        ("Kiwi", "a Kiwi"),
        ("excalibur", "excalibur"),
        ("Orb of Detection", "the Orb of Detection"),
    ] {
        let mut w = started(fruit);
        let id = carry_spe(&mut w, K::SLIME_MOLD, Buc::Uncursed, 1);
        w.arena.items[id].obj.bknown = false;
        assert_eq!(w.doname_observe(id), one);
    }
    let mut w = hero();
    w.progress.history.fruits.made = false;
    w.set_option("fruit:Kiwi");
    let giant = spawn(&mut w, M::GIANT, at(12, 5));
    w.arena.actors[giant].hp = 5000;
    let mut said = Vec::new();
    for _ in 0..20 {
        let id = carry_spe(&mut w, K::SLIME_MOLD, Buc::Uncursed, 1);
        let item = index(&w, id);
        said.extend(lines(&w.step_player_action(ActionAst::Throw {
            item,
            count: None,
            shotlimit: None,
            dir: Some(Direction::East),
        })));
    }
    assert!(said.iter().any(|l| l.contains("he Kiwi ")), "{said:?}");
}
