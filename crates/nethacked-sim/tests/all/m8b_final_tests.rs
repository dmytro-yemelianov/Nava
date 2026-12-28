//! The repairs of the last review before v0.18.0 in the lane of the pack (Y4): the menus of
//! the options, cream, a tipped container, a probed engulfer.

use nethacked_arena::ItemLocation;
use nethacked_core::Reply;
use nethacked_data::{ItemKindId as K, WornMask};
use nethacked_sim::{ActionAst, Buc, Coord, GameEvent, SimulationWorld};
use nethacked_types::Locale;

use crate::y1_form_tests::pack_hero;
use pack_hero::{act, carry_spe, hero, new_object};

const HERE: Coord = Coord::new_unchecked(10, 5);

/// Opens the menu of the values of the option `name`: the letter and the text of each row.
fn values(w: &mut SimulationWorld, name: &str) -> Vec<(char, String)> {
    w.ask_options(&[], !matches!(name, "autounlock" | "pickup_types"));
    take(w, &format!("{name} "));
    let rows = w.pending_question().expect("the values").rows;
    rows.into_iter().map(|r| (r.letter, r.text)).collect()
}

/// Picks the row whose text has `word`.
fn take(w: &mut SimulationWorld, word: &str) {
    let rows = w.pending_question().expect("a menu").rows;
    let row = rows.iter().position(|r| r.text.contains(word));
    let row = row.unwrap_or_else(|| panic!("{word}: {rows:?}"));
    act(w, ActionAst::Answer(Reply::Picks(vec![(row, 0)])));
}

// GR37-7. C: options.c handler_*; o_init.c choose_disco_sort; insight.c set_vanq_order
#[test]
fn the_values_of_an_option_stand_under_c_s_letters() {
    for (name, letters) in [
        ("autounlock", "uakf"),
        ("paranoid_confirmation", "CqdaweWptAsR"),
        ("pickup_burden", "ubsntl"),
        ("sortdiscoveries", "osca"),
        ("sortloot", "nlf"),
        ("sortvanquished", "tdacnz"),
        ("whatis_coord", "cfmsn"),
        ("whatis_filter", "nva"),
    ] {
        let mut w = hero();
        let rows = values(&mut w, name);
        let shown: String = rows.iter().map(|(letter, _)| *letter).collect();
        assert_eq!(shown, letters, "{name}: {rows:?}");
    }
}

// GR37-7. C: options.c handler_whatis_coord; insight.c set_vanq_order
#[test]
fn the_ways_to_tell_a_place_and_the_orders_of_the_dead_are_told_in_full() {
    let mut w = hero();
    let rows = values(&mut w, "whatis_coord");
    let texts: Vec<&str> = rows.iter().map(|(_, t)| &t[4..]).collect();
    assert_eq!(
        texts,
        [
            "compass ('east' or '3s' or '2n,4w')",
            "full compass ('east' or '3south' or '2north,4west')",
            "map <x,y>",
            "screen [row,column]",
            "none (no coordinates displayed)",
        ]
    );
    take(&mut w, "map <x,y>");
    assert_eq!(w.option_value("whatis_coord").as_deref(), Some("map"));
    let rows = values(&mut w, "sortvanquished");
    assert_eq!(
        rows[5].1,
        "[ ] by count, low to high, by internal index within tied count"
    );

    w.ask_options(&[], true);
    w.set_locale(Locale::Uk);
    take(&mut w, "whatis_coord ");
    let map = &w.pending_question().unwrap().rows[2].text;
    assert_eq!(map, "[X] карта <x,y>");
}

// GR37-8. C: options.c optfn_pickup_types; windows.c choose_classes_menu
#[test]
fn the_classes_to_pick_up_are_kept_in_the_order_of_the_pack() {
    let mut w = hero();
    assert!(w.set_option("pickup_types:$").accepted);
    values(&mut w, "pickup_types");
    for class in ["!", "\""] {
        take(&mut w, &format!("] {class} "));
    }
    assert_eq!(w.options.pickup_types, "$\"!");
    take(&mut w, "] $ ");
    assert_eq!(w.options.pickup_types, "\"!");
}

/// Wipes a face with `cream`, blind for `timer` turns, behind the Eyes of the Overworld: what
/// is said, the turns it took and what is left of the timer.
fn wiped(cream: u32, timer: u32) -> (Vec<String>, u32, u32) {
    let mut w = hero();
    let eyes = carry_spe(&mut w, K::LENSES, Buc::Uncursed, 0);
    w.arena.items[eyes].artifact_id = Some("ART_EYES_OF_THE_OVERWORLD".into());
    w.setworn(Some(eyes), WornMask::W_TOOL);
    w.plight.ucreamed = cream as _;
    w.hero.afflictions.transient.blinded = timer as _;
    let turn = w.scheduler.turn;
    let said = act(&mut w, ActionAst::Wipe);
    let left = w.hero.afflictions.transient.blinded;
    ((said), (w.scheduler.turn - turn) as u32, left as u32)
}

// GR37-5. C: do.c wipeoff: `HBlinded`, which the artifact doesn't block
#[test]
fn cream_is_wiped_off_behind_the_eyes_of_the_overworld_too() {
    let (said, turns, left) = wiped(20, 20);
    let brighter = "Your vision seems to brighten for a moment but is normal now.";
    assert_eq!(said, ["You've got the glop off.", brighter]);
    assert_eq!((turns, left), (5, 0));
    let (said, turns, left) = wiped(20, 120);
    assert_eq!(said, ["Your face feels clean now."]);
    // the blindness that is not of cream stays, less the last turn's nh_timeout
    assert_eq!((turns, left), (5, 99));
}

// GR37-6. C: pickup.c tipcontainer, autopick_testobj
#[test]
fn what_she_tips_out_is_dropped_by_her() {
    for (option, taken) in [("dropped_nopick", false), ("!dropped_nopick", true)] {
        let mut w = hero();
        assert!(w.set_option("autopickup").accepted && w.set_option(option).accepted);
        assert!(w.set_option("pickup_types:a").accepted);
        let sack = carry_spe(&mut w, K::SACK, Buc::Uncursed, 0);
        let inside = ItemLocation::InContainer(sack);
        let apple = new_object(&mut w, K::APPLE, inside, Buc::Uncursed, 0);
        act(&mut w, ActionAst::Tip);
        let rows = w.pending_question().expect("what to tip").rows;
        let row = rows.iter().position(|r| r.item == sack).unwrap();
        act(&mut w, ActionAst::Answer(Reply::Picks(vec![(row, 0)])));
        if w.pending_question().is_some() {
            take(&mut w, "on the floor");
        }
        assert_eq!(w.arena.items[apple].location, ItemLocation::Floor(HERE));
        for way in [
            nethacked_sim::Direction::East,
            nethacked_sim::Direction::West,
        ] {
            act(&mut w, ActionAst::Move(way));
        }
        assert_eq!(w.invent().contains(&apple), taken, "{option}");
    }
}

// GR37-9. C: invent.c display_minventory (`incl_hero`); pickup.c query_objlist
#[test]
fn a_probed_engulfer_has_her_among_its_belongings() {
    let mut w = hero();
    w.spawn_monster_by_name("ochre jelly", HERE);
    let mon = w.arena.actors.iter().find(|(id, _)| *id != w.player_id);
    let mon = mon.unwrap().0;
    new_object(
        &mut w,
        K::APPLE,
        ItemLocation::CarriedBy(mon),
        Buc::Uncursed,
        0,
    );
    w.arena.actors[mon].coord = HERE;
    w.set_ustuck(Some(mon));
    w.plight.uswallow = true;
    w.plight.uswldtim = 20;
    w.attack.bhitpos = Some(HERE); // as its attack leaves it
    carry_spe(&mut w, K::WAN_PROBING, Buc::Uncursed, 5);
    let events = w.step_player_action(ActionAst::ZapSelectedWand {
        item_index: 0,
        energy: 0,
        expected_item: None,
        dir: nethacked_sim::Direction::East,
    });
    let page = events.iter().find_map(|e| match e {
        GameEvent::Page { lines, .. } => Some(lines),
        _ => None,
    });
    let page = page.unwrap_or_else(|| panic!("{events:?}"));
    let end = &page[page.len() - 2..];
    assert_eq!(end[0], "Engulfed Creatures");
    assert!(end[1].contains("called wizard"), "{page:?}");
}
