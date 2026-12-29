//! `MSGTYPE` on the lines of a step, and the fields of the status that have an option.

use nethacked_agent::{AgentSession, Command, Reply};

#[path = "support/made.rs"]
mod support_made;

fn session(types: &[&str]) -> AgentSession {
    let mut s = support_made::dev_on_open_floor(5);
    s.world_mut().player_gold = 0;
    for line in types {
        assert!(s.world_mut().add_message_type(line).accepted);
    }
    s
}

/// The lines of `cmd`, and after which of them the game waits.
fn said(s: &mut AgentSession, cmd: Command) -> (Vec<String>, Vec<usize>) {
    match s.command(cmd, &[]) {
        Reply::Done {
            messages,
            observation,
            ..
        } => (messages, observation.stop_after),
        other => panic!("not done: {other:?}"),
    }
}

// C: pline.c vpline; options.c msgtype_type
#[test]
fn a_message_type_hides_stops_or_does_not_repeat_a_line() {
    let purse = || Command::Showgold;
    let line = vec!["Your wallet is empty.".to_string()];
    assert_eq!(said(&mut session(&[]), purse()), (line.clone(), vec![]));

    let mut s = session(&["hide \"wallet is\""]);
    let before = s.messages();
    assert_eq!(said(&mut s, purse()), (vec![], vec![]));
    assert_eq!(s.messages(), before, "`^P` has no hidden line");

    let mut s = session(&["stop \"wallet is\""]);
    assert_eq!(said(&mut s, purse()), (line.clone(), vec![1]));

    let mut s = session(&["norep \"wallet is\""]);
    assert_eq!(said(&mut s, purse()).0, line);
    assert_eq!(said(&mut s, purse()).0, Vec::<String>::new());
    said(&mut s, Command::Look);
    assert_eq!(said(&mut s, purse()).0, line, "another line came between");

    // the type given last is asked first
    let mut s = session(&["hide \"wallet\"", "show \"wallet is\""]);
    assert_eq!(said(&mut s, purse()).0, line);
}

// C: invent.c dolook, hide_unhide_msgtypes; pline.c urgent_pline
#[test]
fn a_look_and_an_urgent_line_are_never_hidden() {
    let mut s = session(&["hide \".\"", "stop \"^You see no\""]);
    let look = said(&mut s, Command::Look);
    assert_eq!(look, (vec!["You see no objects here.".into()], vec![1]));

    let mut s = session(&["hide \".\""]);
    let hero = s.world().player_id;
    s.world_mut().arena.actors[hero].hp = 1;
    let events = s.world_mut().damage_player(5, "test");
    let urgent = events
        .iter()
        .position(|e| *e == nethacked_sim::GameEvent::Urgent);
    let line = nethacked_sim::GameEvent::LogMessage {
        text: "You die...".into(),
    };
    assert_eq!(events.get(urgent.expect("urgent") + 1), Some(&line));
}

// C: botl.c weapon_status, armor_status, percentage; hack.c classify_terrain
#[test]
fn the_status_has_the_fields_whose_options_are_on() {
    let mut s = session(&[]);
    s.world_mut().set_uwep(None);
    let off = s.status();
    let none = [off.weapon, off.armor, off.terrain, off.version];
    assert_eq!((none, off.hp_bar), ([None, None, None, None], None));
    for name in [
        "weaponstatus",
        "armorstatus",
        "terrainstatus",
        "showvers",
        "hitpointbar",
    ] {
        assert!(s.set_option(name).accepted, "{name}");
    }
    let on = s.status();
    assert_eq!(on.terrain.as_deref(), Some("Floor"));
    assert_eq!(on.version.as_deref(), Some(env!("CARGO_PKG_VERSION")));
    assert!(on
        .weapon
        .is_some_and(|w| w.ends_with("-hnds") || w.ends_with("-hnd")));
    assert!(on.armor.is_some());
    let bar = |s: &AgentSession| s.status().hp_bar.map(|b| (b.percent, b.critical));
    assert_eq!(bar(&s), Some((100, false)));
    let hero = s.world().player_id;
    let body = &mut s.world_mut().arena.actors[hero];
    (body.hp, body.max_hp) = (1, 200);
    assert_eq!(bar(&s), Some((1, true)), "never 0 while she lives");
}

/// The lines of the rests of `foe`'s victim until one has `text`, with that line's number.
fn attacked(foe: &str, text: &str) -> (AgentSession, Vec<String>, usize) {
    for seed in 1..60 {
        let mut w = nethacked_sim::SimulationWorld::new_with_seed(seed);
        support_made::open_floor(&mut w);
        let mut east = w.hero_coord();
        east.x += 1;
        w.spawn_monster_by_name(foe, east).unwrap();
        let hero = w.player_id;
        w.arena.actors[hero].hp = 1;
        let mut s = AgentSession::new_with_world(w).unwrap();
        assert!(s.set_option("!safe_wait").accepted);
        for _ in 0..10 {
            let Reply::Done {
                messages: lines, ..
            } = s.command(Command::Wait, &[])
            else {
                break;
            };
            if let Some(n) = lines.iter().position(|l| l.contains(text)) {
                return (s, lines, n);
            }
        }
    }
    panic!("{foe} never made {text:?}");
}

// C: win/tty/topl.c update_topl, "You die"; pline.c urgent_pline; no message type is needed
#[test]
fn an_escape_at_more_still_shows_a_death_and_a_theft() {
    let theft = attacked("water nymph", " charms you.");
    let by_monster = attacked("soldier ant", "You die...");
    for (s, lines, n) in [theft, by_monster] {
        assert_eq!(s.after_escape(&lines), lines[n..], "{lines:?}");
    }
    let mut s = support_made::dev_on_open_floor(5);
    s.set_dev(false);
    let hero = s.world().player_id;
    let body = &mut s.world_mut().arena.actors[hero];
    (body.hp, body.max_hp) = (1, 1);
    let east = nethacked_types::Coord::new_unchecked(41, 10);
    let tree = nethacked_types::Tile::IronBars;
    s.world_mut().level.set_tile(east, tree);
    let way = nethacked_agent::Answer::Direction(nethacked_types::Direction::East);
    let Reply::Done { messages, .. } = s.command(Command::Kick, &[way]) else {
        panic!("she kicks");
    };
    let n = messages.iter().position(|l| l == "You die...").unwrap();
    assert_eq!(s.after_escape(&messages), messages[n..], "{messages:?}");
}

// C: invent.c hide_unhide_msgtypes: the look is not hidden, and is not urgent
#[test]
fn an_escape_at_more_drops_the_rest_of_a_look() {
    for types in [&[][..], &["hide \"wallet\""][..]] {
        let mut s = session(types);
        let (lines, _) = said(&mut s, Command::Look);
        assert_eq!(lines, ["You see no objects here."]);
        assert!(s.after_escape(&lines).is_empty(), "{types:?}");
    }
}
