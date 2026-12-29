//! The options a session and a frontend keep for the next game.

use nethacked_agent::{AgentSession, KeptOptions};
use nethacked_sim::SimulationWorld;
use nethacked_types::Locale;

// C: options.c parseoptions, optfn_boulder, optfn_pile_limit, optfn_fruit
#[test]
fn a_statement_accepted_in_play_never_stops_a_reset() {
    let mut s = AgentSession::new(42).unwrap();
    for statement in ["pile_limit", "boulder:a", "fruit:plum, green"] {
        assert!(s.set_named_option(statement).accepted, "{statement}");
    }
    let (start, _) = s.next_options(&[]).expect("a game starts");
    assert_eq!(start.fruit.as_deref(), Some("plum, green"));
    let (_, named) = s
        .next_options(&["nudist".into()])
        .expect("a start's option");
    s.take_named(named);
    s.next_options(&[]).expect("the next one too");
    let refused = s.next_options(&["xyzzy".into()]).unwrap_err();
    assert_eq!(refused, "Unknown option 'xyzzy'.");
}

#[test]
fn a_later_statement_replaces_the_earlier_unless_it_adds_to_it() {
    let mut s = AgentSession::new(42).unwrap();
    for statement in [
        "pile_limit:3",
        "showexp",
        "paranoid_confirmation:+attack",
        "pile_limit:4",
        "!showexp",
        "paranoid_confirmation:+quit",
    ] {
        assert!(s.set_named_option(statement).accepted, "{statement}");
    }
    let (start, named) = s.next_options(&[]).unwrap();
    let both =
        "paranoid_confirmation:+attack\npile_limit:4\n!showexp\nparanoid_confirmation:+quit\n";
    assert_eq!(named.text(), both);
    let mut one = SimulationWorld::new_with_seed(1);
    one.set_option("paranoid_confirmation:+attack");
    one.set_option("paranoid_confirmation:+quit");
    assert_eq!(
        start.options.paranoid_confirmation,
        one.options.paranoid_confirmation
    );
}

// C: options.c parseoptions (the comma list is the start's)
#[test]
fn a_value_with_a_comma_is_kept_whole() {
    // a fruit's name ends at a comma in play (C `nmcpy`), a boulder's symbol may be one
    let mut s = AgentSession::new(1).unwrap();
    let mut kept = KeptOptions::default();
    kept.watch(&s);
    assert!(s.world_mut().set_option("boulder:,").accepted);
    assert!(kept.note(&s, &[]));
    assert_eq!(kept.text(), "boulder:,\n");
    let (start, said) = kept.new_game(Locale::En);
    assert_eq!(said, [""; 0]);
    assert_eq!(start.options.boulder, Some(','));
    assert_eq!(start.options.boulder, s.world().options.boulder);
}

// C: options.c optfn_* (get_cnf_val), all_options_menucolors, all_options_msgtypes
#[test]
fn the_settings_and_the_lists_are_kept_and_give_the_same_game() {
    let mut s = AgentSession::new(1).unwrap();
    let mut kept = KeptOptions::default();
    kept.watch(&s);
    for statement in [
        "number_pad:-1",
        "menu_objsyms:5",
        "versinfo:3",
        "statuslines:3",
        "perminv_mode:in-use",
        "!perm_invent",
        "armorstatus",
        "query_menu",
    ] {
        assert!(s.world_mut().set_option(statement).accepted, "{statement}");
    }
    assert!(
        s.world_mut()
            .add_menu_color("\"blessed\"=light green&bold")
            .accepted
    );
    assert!(s.world_mut().add_menu_color("cursed=red").accepted);
    assert!(
        s.world_mut()
            .add_message_type("norep \"You stop\"")
            .accepted
    );
    assert!(s.world_mut().add_message_type("hide \"apple\"").accepted);
    // a mode opens the window and a colour turns the colours on: off stays off
    s.world_mut().set_option("!menucolors");
    assert!(kept.note(&s, &[]));
    let (start, said) = KeptOptions::parse(&kept.text()).new_game(Locale::En);
    assert_eq!(said, [""; 0]);
    assert_eq!(start.options, s.world().options);
    assert!(kept
        .text()
        .contains("MENUCOLOR=\"blessed\"=light green&bold\n"));
    assert!(!kept.note(&s, &[]));

    // another colour, and the option still off
    assert!(s.world_mut().add_menu_color("ring=blue").accepted);
    s.world_mut().set_option("!menucolors");
    assert!(kept.note(&s, &[]));
    let (start, _) = kept.new_game(Locale::En);
    assert_eq!(start.options, s.world().options);
    s.world_mut().options = Default::default();
    kept.note(&s, &[]);
    assert_eq!(kept.text(), "");
}
