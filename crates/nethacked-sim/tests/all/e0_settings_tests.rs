//! The settings of the frontends in the engine's setter, and the menus of `O` for them and for
//! the lists of patterns.

use nethacked_core::Reply;
use nethacked_sim::options::{MenuColor, MessageShow, MessageType, NO_COLOR};
use nethacked_sim::{ActionAst, GameEvent, SimulationWorld};

fn world() -> SimulationWorld {
    SimulationWorld::new_with_seed(1)
}

fn row(w: &SimulationWorld, start: &str) -> usize {
    let rows = w.pending_question().expect("a menu").rows;
    let found = rows.iter().position(|r| r.text.starts_with(start));
    found.unwrap_or_else(|| panic!("no {start}: {rows:?}"))
}

/// Picks the row of the menu that starts with `start`, and gives the lines said.
fn pick(w: &mut SimulationWorld, start: &str) -> Vec<String> {
    let at = row(w, start);
    answer(w, Reply::Picks(vec![(at, 0)]))
}

fn answer(w: &mut SimulationWorld, reply: Reply) -> Vec<String> {
    let events = w.step_player_action(ActionAst::Answer(reply));
    let said = events.into_iter().filter_map(|e| match e {
        GameEvent::LogMessage { text } => Some(text),
        _ => None,
    });
    said.collect()
}

// C: options.c optfn_menu_objsyms, optfn_number_pad, optfn_perminv_mode, optfn_statuslines,
// optfn_versinfo
#[test]
fn a_setting_with_a_value_takes_c_s_spellings() {
    let version = env!("CARGO_PKG_VERSION");
    let number = format!("1: number ({version})");
    let both = format!("3: name+number (NetHackED {version})");
    let off = "all invent except for gold ('perm_invent' is Off)";
    let steps: [(&str, bool, &str); 27] = [
        ("menu_objsyms", true, "headers"),
        ("use_menu_glyphs", true, "entries"),
        ("menu_objsyms:5", true, "one-or-other"),
        ("menu_objsyms:6", false, "one-or-other"),
        ("menu_objsyms:cond", true, "conditional"),
        ("menu_objsyms:one-or-the-other", true, "one-or-other"),
        ("menu_objsyms:bo", true, "none"),
        ("menu_objsyms:both", true, "both"),
        ("!menu_objsyms", true, "none"),
        ("number_pad", true, "1=on"),
        ("number_pad:-1", true, "-1=off, y & z swapped"),
        ("number_pad:5", false, "-1=off, y & z swapped"),
        ("number_pad:x", false, "-1=off, y & z swapped"),
        ("number_pad:0", true, "0=off"),
        ("!number_pad", false, "0=off"),
        ("perminv_mode:in", true, "subset: items currently in use"),
        (
            "perminv_mode:on+grid",
            false,
            "no permanent inventory window",
        ),
        ("perm_invent", true, "true"),
        ("perminv_mode:1", true, "all inventory except for gold"),
        ("!perm_invent", true, "false"),
        ("statuslines:3", true, "3"),
        ("statuslines:4", false, "3"),
        ("versinfo:1", true, &number),
        ("versinfo:3", true, &both),
        ("versinfo:8", false, &both),
        ("versinfo", false, &both),
        ("!versinfo", false, &both),
    ];
    let mut w = world();
    for (statement, accepted, value) in steps {
        assert_eq!(w.set_option(statement).accepted, accepted, "{statement}");
        let name = nethacked_sim::options::option_of(statement).unwrap();
        assert_eq!(w.option_value(name).as_deref(), Some(value), "{statement}");
    }
    assert_eq!(w.option_value("perminv_mode").as_deref(), Some(off));
    // the window opened by its switch alone shows all but the gold
    w.set_option("perminv_mode:none");
    assert_eq!(w.options.screen.pack_window(), None);
    w.set_option("perm_invent");
    assert_eq!(w.options.screen.pack_window(), Some(1));
}

// C: options.c set_menuobjsyms_flags; win/tty/wintty.c process_menu_window
#[test]
fn the_symbols_of_a_menu_follow_the_mode() {
    let mut w = world();
    // the head's, the entries' with heads and without
    let modes = [
        [false, false, false],
        [true, false, false],
        [false, true, true],
        [true, true, true],
        [false, false, true],
        [true, false, true],
    ];
    for (mode, shown) in modes.into_iter().enumerate() {
        w.set_option(&format!("menu_objsyms:{mode}"));
        let s = &w.options.screen;
        let now = [
            s.head_symbols(),
            s.entry_symbols(true),
            s.entry_symbols(false),
        ];
        assert_eq!(now, shown, "{mode}");
    }
}

// C: options.c handler_perminv_mode, handler_versinfo, handler_number_pad
#[test]
fn the_menus_of_the_settings_set_them() {
    let mut w = world();
    w.ask_options(&[], true);
    pick(&mut w, "perminv_mode ");
    let said = pick(&mut w, "[ ] in-use");
    let line = "'perminv_mode' changed to 'in-use' (subset: items currently in use).";
    assert_eq!(said, [line]);
    assert!(w.options.screen.perm_invent);
    pick(&mut w, "altmeta ");
    assert!(w.options.screen.altmeta);
    pick(&mut w, "menu_objsyms ");
    pick(&mut w, "[ ] both");
    assert_eq!(w.options.screen.menu_objsyms, 3);
    answer(&mut w, Reply::Quit);
    w.ask_options(&[], false);
    pick(&mut w, "number_pad ");
    pick(&mut w, "[ ] -1 (off");
    assert_eq!(w.options.screen.number_pad, -1);
    pick(&mut w, "statuslines ");
    answer(&mut w, Reply::Text("3".into()));
    assert_eq!(w.options.screen.statuslines, 3);
}

// C: options.c optfn_versinfo (do_handler), handler_versinfo: one menu, and one line after it
#[test]
fn the_menu_of_versinfo_is_answered_once_and_says_one_line() {
    let mut w = world();
    w.ask_options(&[], true);
    let ticks = |picks: &[usize]| Reply::Picks(picks.iter().map(|&row| (row, 0)).collect());
    // n is the first row, g the second, b the third
    let answers: [(&[usize], Reply, u8, &str); 6] = [
        (&[0], Reply::Quit, 1, "not changed, still 1."),
        (&[0], ticks(&[0, 1, 2]), 7, "changed to 7."),
        (&[0, 1, 2], ticks(&[0, 2, 1]), 7, "not changed, still 7."),
        (&[0, 1, 2], ticks(&[1]), 2, "changed to 2."),
        (&[1], ticks(&[]), 2, "not changed, still 2."),
        (&[1], ticks(&[0, 9]), 1, "changed to 1."),
    ];
    for (on, reply, bits, line) in answers {
        assert_eq!(w.pending_question().unwrap().ticked, None);
        assert!(pick(&mut w, "versinfo ").is_empty());
        let menu = w.pending_question().expect("the menu");
        assert_eq!(menu.ticked.as_deref(), Some(on));
        assert_eq!(answer(&mut w, reply), [format!("'versinfo' {line}")]);
        assert_eq!(w.options.screen.versinfo, bits);
    }
    row(&w, "versinfo ");
}

// C: coloratt.c add_menu_coloring, match_str2clr, match_str2attr; windows.c get_menu_coloring
#[test]
fn a_menu_color_is_read_as_c_s_file_has_it() {
    let mut w = world();
    for (mapping, said) in [
        ("\" blessed \"=green&none", None),
        ("' cursed ' = Light-Blue & uline", None),
        ("holy=4", None),
        ("no equals", Some("Malformed MENUCOLOR.")),
        ("x=reed", Some("Unknown color 'reed'.")),
        ("x=16", Some("Unknown color '16'.")),
        ("x=red&loud", Some("Unknown text attribute 'loud'.")),
    ] {
        let out = w.add_menu_color(mapping);
        assert_eq!(out.accepted, said.is_none(), "{mapping}");
        assert_eq!(out.messages.first().map(String::as_str), said);
    }
    let bad = w.add_menu_color("\"(\"=red").messages;
    assert!(bad[0].starts_with("Menucolor regex error: "), "{bad:?}");
    assert!(w.options.screen.menucolors, "a colour turns the option on");
    let coloring = |w: &SimulationWorld, line| w.options.menu_coloring(line);
    // the newest is asked first
    assert_eq!(coloring(&w, "a - a holy or blessed apple"), Some((4, 0)));
    assert_eq!(coloring(&w, "a - a blessed apple"), Some((2, 0)));
    assert_eq!(coloring(&w, "a - a cursed apple"), Some((12, 4)));
    assert_eq!(coloring(&w, "a - an apple"), None);
    w.set_option("!menucolors");
    assert_eq!(coloring(&w, "a - a blessed apple"), None);
}

// C: options.c msgtype_parse_add, msgtype_type
#[test]
fn a_message_type_is_read_as_c_s_file_has_it() {
    let mut w = world();
    for (mapping, said) in [
        ("stop\"You swap", Some("Malformed MSGTYPE.")),
        ("hide \"", Some("Malformed MSGTYPE.")),
        ("st.op \"You swap\"", Some("Unknown message type 'st.op'.")),
        ("sto \"You swap\"", None),
        ("noshow \"^You see\"", None),
        ("show \"here\"", None),
    ] {
        let out = w.add_message_type(mapping);
        assert_eq!(out.messages.first().map(String::as_str), said, "{mapping}");
    }
    let show = |line: &str, norep| w.options.message_show(line, norep);
    assert_eq!(show("You swap places.", true), MessageShow::Stop);
    assert_eq!(show("You see an apple.", false), MessageShow::Hide);
    assert_eq!(show("You see here an apple.", false), MessageShow::Show);
    assert_eq!(show("You stop.", true), MessageShow::Norep);
    assert_eq!(show("You stop.", false), MessageShow::Show);
}

// C: options.c handler_menu_colors, handler_msgtype; coloratt.c query_color, query_attr
#[test]
fn the_menus_of_the_lists_add_and_remove() {
    let mut w = world();
    w.ask_options(&[], false);
    pick(&mut w, "menu colors ");
    pick(&mut w, "add new menucolor");
    answer(&mut w, Reply::Text("un;=cursed".into()));
    pick(&mut w, "[ ] light blue");
    pick(&mut w, "[ ] bold");
    let one = MenuColor {
        pattern: "un;=cursed".into(),
        color: 12,
        attr: 1,
    };
    assert_eq!(w.options.screen.menu_colors, [one.clone()]);

    // nothing picked is the marked one; Escape adds nothing
    pick(&mut w, "add new menucolor");
    answer(&mut w, Reply::Text("ring".into()));
    answer(&mut w, Reply::Picks(vec![]));
    answer(&mut w, Reply::Picks(vec![]));
    assert_eq!(w.options.screen.menu_colors[0].color, NO_COLOR);
    pick(&mut w, "add new menucolor");
    answer(&mut w, Reply::Text("wand".into()));
    answer(&mut w, Reply::Quit);
    pick(&mut w, "list menucolors");
    let heads = w.pending_question().unwrap().heads;
    let lines: Vec<&str> = heads.iter().map(|h| h.1.as_str()).collect();
    assert_eq!(
        lines,
        ["\"ring\"=no-color", "\"un;=cursed\"=light-blue&bold"]
    );
    answer(&mut w, Reply::Picks(vec![]));
    pick(&mut w, "remove existing menucolor");
    pick(&mut w, "\"ring\"");
    assert_eq!(w.options.screen.menu_colors, [one]);
    pick(&mut w, "add new menucolor");
    let said = answer(&mut w, Reply::Text("(".into()));
    assert!(said[0].starts_with("MENUCOLORS regex: "), "{said:?}");
    pick(&mut w, "exit this menu");
    answer(&mut w, Reply::Quit);

    w.ask_options(&[], true);
    pick(&mut w, "message types ");
    pick(&mut w, "add new message type");
    answer(&mut w, Reply::Text("You hear".into()));
    pick(&mut w, "Hide message");
    let hidden = MessageType {
        pattern: "You hear".into(),
        show: MessageShow::Hide,
    };
    assert_eq!(w.options.screen.message_types, [hidden]);
    pick(&mut w, "remove existing message type");
    pick(&mut w, "hide  \"You hear\"");
    assert!(w.options.screen.message_types.is_empty());
}
