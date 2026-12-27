//! The commands of M8b by their API names, the `m` prefix and their questions.

use nethacked_agent::{parse_action, ActionArgs, AgentSession, Answer, Command, PromptKind, Reply};
use nethacked_arena::ItemLocation;
use nethacked_data::{CharacterConfig, ItemKindId as K, WornMask};
use nethacked_sim::options::NewGameOptions;
use nethacked_sim::ActionAst;
use nethacked_types::{Buc, Locale};

#[test]
fn the_new_commands_have_their_c_names_and_m_prefixes_the_next_one() {
    let args = ActionArgs::default();
    assert_eq!(parse_action("options", &args), Ok(ActionAst::Options));
    assert_eq!(
        parse_action("m_pickup", &args),
        Ok(ActionAst::Request(Box::new(ActionAst::PickUp)))
    );
    let mut s = AgentSession::new(42).unwrap();
    // the prefix passes no time and holds for one command
    assert!(matches!(
        s.command(Command::Options, &[]),
        Reply::Done { .. }
    ));
    let has = |s: &AgentSession, start: &str| {
        let menu = s.pending_question().expect("the options menu");
        menu.rows.iter().any(|r| r.text.starts_with(start))
    };
    assert!(has(&s, "autopickup "));
    let done = s.command(Command::Answer, &[Answer::Cancel]);
    assert!(matches!(done, Reply::Done { .. }), "{done:?}");
    assert!(s.pending_question().is_none());
    // `m O` is C's `#optionsfull`, which closes when it is left (C `doset_simple`)
    s.command(Command::Reqmenu, &[]);
    s.command(Command::Options, &[]);
    assert!(has(&s, "safe_pet ") && !has(&s, "autopickup "));
    s.command(Command::Answer, &[Answer::Cancel]);
    assert!(s.pending_question().is_none());
}

// C: options.c doset_simple; cmd.c getdir
#[test]
fn a_drawn_option_is_in_the_menu_and_the_keys_that_mean_nothing_say_so() {
    let mut s = session("!autopickup");
    s.set_drawn(vec![("time".into(), false)]);
    s.command(Command::Options, &[]);
    let menu = s.pending_question().unwrap();
    let time = menu.rows.iter().position(|r| r.text.starts_with("time "));
    // a menu's answer counts the headings too
    let time = time.unwrap();
    let time = time + menu.heads.iter().filter(|(at, _)| *at <= time).count();
    s.command(Command::Answer, &[Answer::Menu(vec![time])]);
    assert_eq!(s.drawn(), [("time".to_string(), true)]);
    s.command(Command::Answer, &[Answer::Cancel]);

    let lines = s.status_lines(80, true, false);
    assert!(!lines[1].contains('@'), "{lines:?}");
    assert!(s.set_option("autopickup").accepted);
    let lines = s.status_lines(80, true, false);
    assert!(lines[1].ends_with(" @"), "{lines:?}");
    assert!(s.set_option("!time").accepted);
    assert_eq!(s.drawn(), [("time".to_string(), false)]);
    assert!(!s.set_option("nudist").accepted);

    let said = |reply: Reply| match reply {
        Reply::Done { messages, .. } => messages.join("|"),
        other => panic!("{other:?}"),
    };
    assert_eq!(said(s.space_key()), "Unknown command ' '.");
    let turn = s.world().scheduler.turn;
    assert!(s.set_option("rest_on_space").accepted);
    s.space_key();
    assert_eq!(s.world().scheduler.turn, turn + 1);
    assert!(s.set_option("!cmdassist").accepted);
    let stray = s.command(Command::Chat, &[Answer::Text("x".into())]);
    assert!(said(stray).contains("strange direction"));
    for key in ['?', 'O'] {
        assert!(nethacked_agent::command_for_key(key).is_some(), "{key}");
    }
}

fn session(options: &str) -> AgentSession {
    let mut s = AgentSession::new(42).unwrap();
    s.set_locale(Locale::En).unwrap();
    let set = s.world_mut().set_option(options);
    assert!(set.accepted, "{options}: {:?}", set.messages);
    s
}

fn asks(reply: Reply) -> (String, PromptKind) {
    match reply {
        Reply::Ask(prompt) => (prompt.text, prompt.kind),
        other => panic!("no question: {other:?}"),
    }
}

// C: pray.c dopray; cmd.c paranoid_query, paranoid_ynq
#[test]
fn a_prayer_is_confirmed_as_the_paranoid_list_says() {
    let query = "Are you sure you want to pray?";
    let mut s = session("paranoid_confirmation:pray");
    let (text, kind) = asks(s.command(Command::Pray, &[]));
    assert_eq!(text, query);
    assert!(matches!(kind, PromptKind::YesNo { .. }), "{kind:?}");

    let mut s = session("paranoid_confirmation:Confirm pray");
    let (text, kind) = asks(s.command(Command::Pray, &[]));
    assert_eq!(text, format!("{query} [yes|no]"));
    assert!(matches!(kind, PromptKind::Text), "{kind:?}");
    let typed = |words: &[&str]| -> Vec<Answer> {
        let line = |w: &&str| Answer::Text(w.to_string());
        words.iter().map(line).collect()
    };
    let (again, _) = asks(s.command(Command::Pray, &typed(&["y"])));
    assert!(again.starts_with("\"Yes\" or \"No\": "), "{again}");
    let turn = s.world().scheduler.turn;
    let no = s.command(Command::Pray, &typed(&["y", "no"]));
    assert!(!matches!(no, Reply::Ask(_)), "{no:?}");
    assert_eq!(s.world().scheduler.turn, turn);
    let yes = s.command(Command::Pray, &typed(&["yes"]));
    assert!(matches!(yes, Reply::Done { .. }), "{yes:?}");

    // without the bit C does not ask
    let mut s = session("paranoid_confirmation:trap");
    let done = s.command(Command::Pray, &[]);
    assert!(matches!(done, Reply::Done { .. }), "{done:?}");
}

// C: do_wear.c dotakeoff, doremring
#[test]
fn under_remove_the_only_worn_thing_is_picked_too() {
    for (options, asked) in [
        ("paranoid_confirmation:pray", false),
        ("paranoid_confirmation:Remove", true),
    ] {
        for (command, kind, mask) in [
            (Command::TakeOff, K::LEATHER_GLOVES, WornMask::W_ARMG),
            (Command::Remove, K::RIN_ADORNMENT, WornMask::W_RINGL),
        ] {
            let mut s = session(options);
            let w = s.world_mut();
            w.setworn(None, nethacked_sim::ALL_WORN);
            let pack = ItemLocation::CarriedBy(w.player_id);
            let rec = w
                .ruleset
                .create_item_record_by_id(kind, pack, Buc::Uncursed);
            let id = w.arena.spawn_item(rec.unwrap());
            w.setworn(Some(id), mask);
            let reply = s.command(command, &[]);
            assert_eq!(
                matches!(reply, Reply::Ask(_)),
                asked,
                "{options}: {reply:?}"
            );
            let on = s.world().owornmask(id) != WornMask(0);
            assert_eq!(on, asked, "{options} {kind:?}");
        }
    }
}

// C: allmain.c newgame, welcome; invent.c reroll_menu
#[test]
fn the_legend_comes_before_the_greeting_and_the_greeting_after_the_reroll() {
    let start = |options: &str| {
        let mut chosen = NewGameOptions::default();
        assert!(chosen.set(options).accepted);
        AgentSession::new_with_options(42, CharacterConfig::default(), chosen).unwrap()
    };
    let told = start("legacy").welcome();
    assert!(
        told[0].starts_with("It is written in the Book of"),
        "{told:?}"
    );
    assert!(
        told.last().unwrap().contains("welcome to NetHack!"),
        "{told:?}"
    );

    let mut s = start("reroll");
    assert!(s.welcome().is_empty());
    assert!(s.pending_question().is_some());
    s.command(Command::Answer, &[Answer::Cancel]);
    let reply = s.command(Command::Answer, &[Answer::YesNo('n')]);
    let Reply::Done { messages, .. } = reply else {
        panic!("{reply:?}");
    };
    assert!(
        messages.iter().any(|l| l.contains("welcome to NetHack!")),
        "{messages:?}"
    );
}

// C: pickup.c query_objlist: INVORDER_SORT, and with it the headings, comes with `sortpack`
#[test]
fn a_pile_is_one_list_without_sortpack() {
    let menu = |options: &str| {
        let mut s = session(options);
        let w = s.world_mut();
        let here = ItemLocation::Floor(w.hero_coord());
        for kind in [K::DAGGER, K::APPLE, K::ORANGE, K::SHORT_SWORD] {
            let item = w
                .ruleset
                .create_item_record_by_id(kind, here.clone(), Buc::Uncursed);
            w.arena.spawn_item(item.unwrap());
        }
        match asks(s.command(Command::Pickup, &[])).1 {
            PromptKind::Menu { items, .. } => items,
            other => panic!("no menu: {other:?}"),
        }
    };
    let heads = |options: &str| menu(options).iter().filter(|row| row.heading).count();
    assert_eq!((heads("sortpack"), heads("!sortpack")), (2, 0));
    assert_eq!(menu("!sortpack").len(), 4);
}

// C: options.c parseoptions
#[test]
fn mcp_sets_an_option_by_name_and_a_reset_keeps_it() {
    let mut s = AgentSession::new(42).unwrap();
    let call = |s: &mut AgentSession, name: &str, args: serde_json::Value| {
        let request = serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": {"name": name, "arguments": args}});
        let reply = nethacked_agent::mcp::handle_mcp_request(s, &request.to_string());
        reply.unwrap().to_string()
    };
    let set = "nethacked_set_option";
    let told = call(&mut s, set, serde_json::json!({"option": "autopickup"}));
    assert!(!told.contains("\"error\""), "{told}");
    let told = call(&mut s, set, serde_json::json!({"option": "nudist"}));
    assert!(told.contains("\"error\""), "{told}");
    let options = serde_json::json!({"seed": 7, "options": ["nudist", "!time"]});
    call(&mut s, "nethacked_reset_game", options);
    assert!(s.world().options.autopickup && !s.draws("time"));
    assert!(s.world().option_value("nudist").as_deref() == Some("true"));
    call(
        &mut s,
        "nethacked_reset_game",
        serde_json::json!({"seed": 8}),
    );
    assert!(
        s.world().options.autopickup && s.world().option_value("nudist").as_deref() == Some("true")
    );
}
